use std::collections::BTreeMap;
use std::fmt::Write as _;

use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::model::{AedaDocument, MerkleDigests, ParametricGeom};

/// Fixed UUIDv5 namespace for deterministic Oxide-EDA / AEDA entity IDs (zero diff churn).
const OXIDE_UUID_NAMESPACE: Uuid = Uuid::from_bytes([
    0x6f, 0x78, 0x69, 0x64, 0x65, 0x2d, 0x61, 0x65, 0x64, 0x61, 0x2d, 0x76, 0x32, 0x00, 0x00, 0x01,
]);

/// Derive a deterministic UUIDv5 from `(board_name, entity_type, canonical_id)`.
pub fn deterministic_uuid_v5(board_name: &str, entity_type: &str, canonical_id: &str) -> Uuid {
    let key = format!("{board_name}\0{entity_type}\0{canonical_id}");
    Uuid::new_v5(&OXIDE_UUID_NAMESPACE, key.as_bytes())
}

/// Truncated 8-hex SHA-256 digest matching AEDA v2.0 `@H` specification.
pub fn short_sha256_hex(data: &[u8]) -> String {
    let full = full_sha256_hex(data);
    full[..8].to_string()
}

/// Full lowercase 64-hex SHA-256 digest for per-shard Merkle ledger entries.
pub fn full_sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Sort all sections canonically (`@F` by id, `@P`/`@L` by refdes, `@N`/`@T` by net)
/// and recompute `@H` per-group and root Merkle digests.
pub fn canonicalize(doc: &mut AedaDocument) {
    doc.footprints.sort_by(|a, b| a.id.cmp(&b.id));
    doc.modules.sort_by(|a, b| a.name.cmp(&b.name));
    doc.parts.sort_by(|a, b| a.id.cmp(&b.id));
    doc.nets.sort_by(|a, b| a.net.cmp(&b.net));
    for net in &mut doc.nets {
        net.pins.sort();
    }
    doc.placement.sort_by(|a, b| a.id.cmp(&b.id));
    doc.routes.sort_by(|a, b| a.net.cmp(&b.net));
    doc.zones
        .sort_by(|a, b| a.layer.cmp(&b.layer).then_with(|| a.net.cmp(&b.net)));
    doc.aspects
        .sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.target.cmp(&b.target)));
    doc.hashes = compute_merkle_digests(doc);
}

/// Compute per-group (`F`, `SIM`, and each `@P` `grp`) and overall `root` 8-hex digests.
pub fn compute_merkle_digests(doc: &AedaDocument) -> MerkleDigests {
    let mut groups: BTreeMap<String, String> = BTreeMap::new();

    if !doc.footprints.is_empty() {
        let mut buf = String::new();
        for fp in &doc.footprints {
            let _ = writeln!(buf, "{}|{:?}", fp.id, fp.pins);
        }
        groups.insert("F".to_string(), short_sha256_hex(buf.as_bytes()));
    }

    let mut by_grp: BTreeMap<&str, String> = BTreeMap::new();
    for p in &doc.parts {
        let grp = if p.grp.is_empty() {
            "CORE"
        } else {
            p.grp.as_str()
        };
        let entry = by_grp.entry(grp).or_default();
        let _ = writeln!(entry, "{}|{}|{}|{}|{}", p.id, p.fp, p.val, p.mpn, p.spec);
    }
    for (grp, payload) in by_grp {
        groups.insert(grp.to_string(), short_sha256_hex(payload.as_bytes()));
    }

    if !doc.sim.is_empty() {
        let mut buf = String::new();
        for s in &doc.sim {
            let _ = writeln!(buf, "{}|{}|{}", s.kind, s.target, s.expr);
        }
        groups.insert("SIM".to_string(), short_sha256_hex(buf.as_bytes()));
    }

    if !doc.aspects.is_empty() {
        let mut buf = String::new();
        for a in &doc.aspects {
            let _ = writeln!(
                buf,
                "{}|{}|{:?}|{:?}|{:?}",
                a.kind.as_str(),
                a.target,
                a.params,
                a.geometry,
                a.rules
            );
        }
        groups.insert("ASP".to_string(), short_sha256_hex(buf.as_bytes()));
    }

    let mut root_buf = String::new();
    let _ = writeln!(
        root_buf,
        "{}|{}|{}|{}",
        doc.board.name, doc.board.revision, doc.board.layers, doc.board.size_u
    );
    for (k, v) in &groups {
        let _ = writeln!(root_buf, "{k}={v}");
    }
    for n in &doc.nets {
        let _ = writeln!(root_buf, "N|{}|{}|{}", n.net, n.class, n.pins.join(" "));
    }
    for l in &doc.placement {
        let _ = writeln!(
            root_buf,
            "L|{}|{}|{}|{}|{}|{}",
            l.id, l.x, l.y, l.rot, l.side, l.locked
        );
    }
    for t in &doc.routes {
        let _ = writeln!(root_buf, "T|{}|{}|{}", t.net, t.width, t.path);
    }

    MerkleDigests {
        root: short_sha256_hex(root_buf.as_bytes()),
        groups,
    }
}

/// Emit canonical `#!aeda/2` pipe-delimited text.
pub fn emit_aeda(doc: &AedaDocument) -> String {
    let mut out = String::with_capacity(2048);
    let _ = writeln!(out, "#!aeda/{} u={}um", doc.version, doc.unit_um);

    let b = &doc.board;
    if !b.name.is_empty() {
        let _ = writeln!(
            out,
            "@B {}|{}|{}|{}|{}|{}|{}",
            b.name, b.revision, b.layers, b.size_u, b.corner_radius, b.thickness, b.stackup
        );
    }

    if !doc.defaults.fields.is_empty() {
        let pairs: Vec<String> = doc
            .defaults
            .fields
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let _ = writeln!(out, "@D {}", pairs.join("|"));
    }

    if !doc.footprints.is_empty() {
        let _ = writeln!(out, "@F[{}]{{id|pins}}:", doc.footprints.len());
        for fp in &doc.footprints {
            let pins: Vec<String> = fp
                .pins
                .iter()
                .map(|(p, r)| format!("{p}:{}", r.as_str()))
                .collect();
            let _ = writeln!(out, "{}|{}", fp.id, pins.join(" "));
        }
    }

    for m in &doc.modules {
        let _ = writeln!(out, "@M {}({}) {{", m.name, m.ports.join(","));
        for line in &m.body_lines {
            let _ = writeln!(out, "  {line}");
        }
        let _ = writeln!(out, "}}");
    }

    if !doc.parts.is_empty() {
        let _ = writeln!(out, "@P[{}]{{id|fp|val|mpn|spec|grp}}:", doc.parts.len());
        for p in &doc.parts {
            let _ = writeln!(
                out,
                "{}|{}|{}|{}|{}|{}",
                p.id, p.fp, p.val, p.mpn, p.spec, p.grp
            );
        }
    }

    if !doc.nets.is_empty() {
        let _ = writeln!(out, "@N[{}]{{net|class|pins}}:", doc.nets.len());
        for n in &doc.nets {
            let _ = writeln!(out, "{}|{}|{}", n.net, n.class, n.pins.join(" "));
        }
    }

    if !doc.constraints.is_empty() {
        let _ = writeln!(out, "@C[{}]{{kind|expr}}:", doc.constraints.len());
        for c in &doc.constraints {
            let _ = writeln!(out, "{}|{}", c.kind, c.expr);
        }
    }

    if !doc.sim.is_empty() {
        let _ = writeln!(out, "@S[{}]{{kind|target|expr}}:", doc.sim.len());
        for s in &doc.sim {
            let _ = writeln!(out, "{}|{}|{}", s.kind, s.target, s.expr);
        }
    }

    if !doc.placement.is_empty() {
        let _ = writeln!(out, "@L[{}]{{id|x|y|rot|s|lk}}:", doc.placement.len());
        for l in &doc.placement {
            let lk = if l.locked { 1 } else { 0 };
            let _ = writeln!(out, "{}|{}|{}|{}|{}|{}", l.id, l.x, l.y, l.rot, l.side, lk);
        }
    }

    if !doc.routes.is_empty() {
        let _ = writeln!(out, "@T[{}]{{net|w|path}}:", doc.routes.len());
        for t in &doc.routes {
            let _ = writeln!(out, "{}|{}|{}", t.net, t.width, t.path);
        }
    }

    if !doc.zones.is_empty() {
        let _ = writeln!(out, "@Z[{}]{{net|layer|bounds|prio}}:", doc.zones.len());
        for z in &doc.zones {
            let _ = writeln!(out, "{}|{}|{}|{}", z.net, z.layer, z.bounds, z.priority);
        }
    }

    for a in &doc.aspects {
        let _ = writeln!(out, "aspect {} for {} {{", a.kind.as_str(), a.target);
        for (k, v) in &a.params {
            let _ = writeln!(out, "  {k} = {v}");
        }
        for g in &a.geometry {
            let _ = writeln!(out, "  {}", emit_parametric_geom(g));
        }
        for r in &a.rules {
            let _ = writeln!(out, "  {} {}", r.op.as_str(), r.expr);
        }
        for line in &a.body_lines {
            let _ = writeln!(out, "  {line}");
        }
        let _ = writeln!(out, "}}");
    }

    if !doc.hashes.root.is_empty() {
        let mut h = format!("@H root={}", doc.hashes.root);
        for (k, v) in &doc.hashes.groups {
            let _ = write!(h, " {k}={v}");
        }
        let _ = writeln!(out, "{h}");
    }

    out
}

fn emit_parametric_geom(g: &ParametricGeom) -> String {
    match g {
        ParametricGeom::RoundRect {
            id,
            w_mm,
            h_mm,
            radius_mm,
        } => format!("round_rect id={id} w={w_mm} h={h_mm} r={radius_mm}"),
        ParametricGeom::ChamferRect {
            id,
            w_mm,
            h_mm,
            chamfer_mm,
        } => format!("chamfer_rect id={id} w={w_mm} h={h_mm} c={chamfer_mm}"),
        ParametricGeom::Polyline {
            id,
            width_mm,
            points,
        } => {
            let pts: Vec<String> = points.iter().map(|(x, y)| format!("{x},{y}")).collect();
            format!("polyline id={id} w={width_mm} pts={}", pts.join(";"))
        }
        ParametricGeom::ViaArray {
            id,
            rows,
            cols,
            pitch_mm,
            drill_mm,
            pad_mm,
        } => format!(
            "via_array id={id} rows={rows} cols={cols} pitch={pitch_mm} drill={drill_mm} pad={pad_mm}"
        ),
        ParametricGeom::Extrude {
            id,
            w_mm,
            h_mm,
            height_mm,
            offset_z_mm,
            material,
        } => format!(
            "extrude id={id} w={w_mm} h={h_mm} height={height_mm} offset_z={offset_z_mm} mat={material}"
        ),
        ParametricGeom::CsgOp { op, lhs, rhs } => format!("csg op={op} lhs={lhs} rhs={rhs}"),
        ParametricGeom::DieRegion {
            id,
            w_mm,
            h_mm,
            thickness_mm,
            power_expr,
        } => format!("die_region id={id} w={w_mm} h={h_mm} t={thickness_mm} power={power_expr}"),
    }
}
