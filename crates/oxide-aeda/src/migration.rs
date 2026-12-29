use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use oxide_types::pcb::{Footprint, NetDef, PcbBoard, Point as PcbPoint, Segment};
use oxide_types::schematic::{Label, LabelType, Point, SchematicSheet, Symbol, Wire};

use crate::canonical::{canonicalize, emit_aeda};
use crate::model::{
    AedaDocument, AedaError, AspectKind, BoardHeader, GridScalar, NetEntry, PartEntry,
    PlacementEntry, RouteEntry,
};
use crate::parser::parse_aeda_bytes;

/// Convert an `oxide_types::schematic::SchematicSheet` (`.snxsch` / in-memory)
/// into a canonical [`AedaDocument`] (`#!aeda/2 u=100um`).
pub fn sheet_to_aeda(sheet: &SchematicSheet, name: &str) -> AedaDocument {
    let mut doc = AedaDocument {
        board: BoardHeader {
            name: name.to_string(),
            revision: "1.0".to_string(),
            layers: 2,
            size_u: "500x300".to_string(),
            corner_radius: "r10".to_string(),
            thickness: "th16".to_string(),
            stackup: String::new(),
        },
        ..Default::default()
    };

    for sym in &sheet.symbols {
        doc.parts.push(PartEntry {
            id: sym.reference.clone(),
            fp: if sym.footprint.is_empty() {
                sym.lib_id.clone()
            } else {
                sym.footprint.clone()
            },
            val: sym.value.clone(),
            mpn: "-".to_string(),
            spec: "-".to_string(),
            grp: "SCH".to_string(),
        });
        let x_u = GridScalar::from_nm((sym.position.x * 1_000_000.0).round() as i64, doc.unit_um);
        let y_u = GridScalar::from_nm((sym.position.y * 1_000_000.0).round() as i64, doc.unit_um);
        doc.placement.push(PlacementEntry {
            id: sym.reference.clone(),
            x: x_u.format_grid(),
            y: y_u.format_grid(),
            rot: sym.rotation.round() as i32,
            side: "F".to_string(),
            locked: false,
        });
    }

    for lbl in &sheet.labels {
        doc.nets.push(NetEntry {
            net: lbl.text.clone(),
            class: "sig".to_string(),
            pins: Vec::new(),
        });
    }

    for wire in &sheet.wires {
        let sx = GridScalar::from_nm((wire.start.x * 1_000_000.0).round() as i64, doc.unit_um);
        let sy = GridScalar::from_nm((wire.start.y * 1_000_000.0).round() as i64, doc.unit_um);
        let ex = GridScalar::from_nm((wire.end.x * 1_000_000.0).round() as i64, doc.unit_um);
        let ey = GridScalar::from_nm((wire.end.y * 1_000_000.0).round() as i64, doc.unit_um);
        doc.routes.push(RouteEntry {
            net: "-".to_string(),
            width: "0".to_string(),
            path: format!(
                "{},{} {},{}",
                sx.format_grid(),
                sy.format_grid(),
                ex.format_grid(),
                ey.format_grid()
            ),
        });
    }

    canonicalize(&mut doc);
    doc
}

/// Convert an [`AedaDocument`] back to an `oxide_types::schematic::SchematicSheet`.
pub fn aeda_to_sheet(doc: &AedaDocument) -> SchematicSheet {
    let mut sheet = SchematicSheet {
        uuid: crate::canonical::deterministic_uuid_v5(&doc.board.name, "sheet", "root"),
        version: 2,
        generator: "oxide-aeda".to_string(),
        generator_version: "2.0".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols: Vec::new(),
        wires: Vec::new(),
        junctions: Vec::new(),
        labels: Vec::new(),
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: Default::default(),
        lib_symbols: Default::default(),
    };

    let mut placements = std::collections::HashMap::new();
    for pl in &doc.placement {
        let x = GridScalar::parse_grid(&pl.x)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        let y = GridScalar::parse_grid(&pl.y)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        placements.insert(pl.id.as_str(), (x, y, pl.rot as f64));
    }

    for p in &doc.parts {
        let (x, y, rot) = placements
            .get(p.id.as_str())
            .copied()
            .unwrap_or((0.0, 0.0, 0.0));
        let mut sym = Symbol::empty();
        sym.uuid = crate::canonical::deterministic_uuid_v5(&doc.board.name, "sym", &p.id);
        sym.lib_id = p.fp.clone();
        sym.reference = p.id.clone();
        sym.value = p.val.clone();
        sym.footprint = p.fp.clone();
        sym.position = Point { x, y };
        sym.rotation = rot;
        sheet.symbols.push(sym);
    }

    for n in &doc.nets {
        sheet.labels.push(Label {
            uuid: crate::canonical::deterministic_uuid_v5(&doc.board.name, "lbl", &n.net),
            text: n.net.clone(),
            position: Point { x: 0.0, y: 0.0 },
            rotation: 0.0,
            label_type: LabelType::Net,
            shape: String::new(),
            font_size: 1.27,
            justify: Default::default(),
            justify_v: Default::default(),
        });
    }

    for r in &doc.routes {
        let pts: Vec<&str> = r.path.split_whitespace().collect();
        if pts.len() >= 2
            && let (Some((x1s, y1s)), Some((x2s, y2s))) =
                (pts[0].split_once(','), pts[1].split_once(','))
            && let (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) = (
                GridScalar::parse_grid(x1s),
                GridScalar::parse_grid(y1s),
                GridScalar::parse_grid(x2s),
                GridScalar::parse_grid(y2s),
            )
        {
            sheet.wires.push(Wire {
                uuid: crate::canonical::deterministic_uuid_v5(
                    &doc.board.name,
                    "wire",
                    &format!("{}:{}", r.net, r.path),
                ),
                start: Point {
                    x: x1.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                    y: y1.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                },
                end: Point {
                    x: x2.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                    y: y2.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                },
                stroke_width: 0.0,
            });
        }
    }

    sheet
}

/// Migrate a legacy `oxide_types::pcb::PcbBoard` (`.snxpcb`) into [`AedaDocument`].
pub fn board_to_aeda(board: &PcbBoard, name: &str) -> AedaDocument {
    let mut doc = AedaDocument {
        board: BoardHeader {
            name: name.to_string(),
            revision: "1.0".to_string(),
            layers: 4,
            size_u: "500x300".to_string(),
            corner_radius: "r10".to_string(),
            thickness: "th16".to_string(),
            stackup: String::new(),
        },
        ..Default::default()
    };

    for fp in &board.footprints {
        doc.parts.push(PartEntry {
            id: fp.reference.clone(),
            fp: fp.footprint_id.clone(),
            val: fp.value.clone(),
            mpn: "-".to_string(),
            spec: "-".to_string(),
            grp: "PCB".to_string(),
        });
        let x_u = GridScalar::from_nm((fp.position.x * 1_000_000.0).round() as i64, doc.unit_um);
        let y_u = GridScalar::from_nm((fp.position.y * 1_000_000.0).round() as i64, doc.unit_um);
        doc.placement.push(PlacementEntry {
            id: fp.reference.clone(),
            x: x_u.format_grid(),
            y: y_u.format_grid(),
            rot: fp.rotation.round() as i32,
            side: fp.layer.clone(),
            locked: fp.locked,
        });
    }

    // F1 — AEDA is the canonical source of truth, so the board netlist
    // must survive migration. `NetDef.number` is a 1-based index into
    // `board.nets`; routes reference nets by name (`@N` rows), because
    // `canonicalize` sorts `doc.nets` and index refs would go stale.
    for net in &board.nets {
        doc.nets.push(NetEntry {
            net: net.name.clone(),
            class: "sig".to_string(),
            pins: Vec::new(),
        });
    }

    for tr in &board.segments {
        let sx = GridScalar::from_nm((tr.start.x * 1_000_000.0).round() as i64, doc.unit_um);
        let sy = GridScalar::from_nm((tr.start.y * 1_000_000.0).round() as i64, doc.unit_um);
        let ex = GridScalar::from_nm((tr.end.x * 1_000_000.0).round() as i64, doc.unit_um);
        let ey = GridScalar::from_nm((tr.end.y * 1_000_000.0).round() as i64, doc.unit_um);
        let w_u = GridScalar::from_nm((tr.width * 1_000_000.0).round() as i64, doc.unit_um);
        // `Segment.net` is a 1-based `NetDef.number` (the `.snxpcb`
        // fixture convention); routes reference nets by name so the
        // name survives `canonicalize`'s sort.
        let net_name = board
            .nets
            .iter()
            .find(|n| n.number == tr.net)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| format!("N{}", tr.net));
        doc.routes.push(RouteEntry {
            net: net_name,
            width: w_u.format_grid(),
            path: format!(
                "{},{} {},{}",
                sx.format_grid(),
                sy.format_grid(),
                ex.format_grid(),
                ey.format_grid()
            ),
        });
    }

    canonicalize(&mut doc);
    doc
}

/// Convert an [`AedaDocument`] into an `oxide_types::pcb::PcbBoard` (deterministic UUIDv5).
pub fn aeda_to_board(doc: &AedaDocument) -> PcbBoard {
    let mut board = PcbBoard {
        uuid: crate::canonical::deterministic_uuid_v5(&doc.board.name, "board", "root"),
        version: 2,
        generator: "oxide-aeda".to_string(),
        ..Default::default()
    };

    let mut placements = std::collections::HashMap::new();
    for pl in &doc.placement {
        let x = GridScalar::parse_grid(&pl.x)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        let y = GridScalar::parse_grid(&pl.y)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.0);
        let layer = if pl.side.starts_with('B') {
            "B.Cu".to_string()
        } else {
            "F.Cu".to_string()
        };
        placements.insert(pl.id.as_str(), (x, y, pl.rot as f64, layer, pl.locked));
    }

    for p in &doc.parts {
        let (x, y, rot, layer, locked) = placements.get(p.id.as_str()).cloned().unwrap_or((
            0.0,
            0.0,
            0.0,
            "F.Cu".to_string(),
            false,
        ));
        board.footprints.push(Footprint {
            uuid: crate::canonical::deterministic_uuid_v5(&doc.board.name, "fp", &p.id),
            reference: p.id.clone(),
            value: p.val.clone(),
            footprint_id: p.fp.clone(),
            position: PcbPoint { x, y },
            rotation: rot,
            layer,
            locked,
            pads: Vec::new(),
            graphics: Vec::new(),
            properties: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
    }

    // F1 — rebuild the board netlist from the `@N` rows so a board
    // round-trips through AEDA v2.0 without losing connectivity.
    // `NetDef.number` stays a 1-based index into `board.nets`, matching
    // the legacy `.snxpcb` convention.
    for n in &doc.nets {
        board.nets.push(NetDef {
            number: board.nets.len() as u32 + 1,
            name: n.net.clone(),
        });
    }

    for r in &doc.routes {
        let pts: Vec<&str> = r.path.split_whitespace().collect();
        let w_mm = GridScalar::parse_grid(&r.width)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.15);
        // Routes reference nets by name; resolve back to the 1-based
        // NetDef index (0 = unassigned) against the rebuilt netlist.
        let net_idx = board
            .nets
            .iter()
            .position(|n| n.name == r.net)
            .map(|i| i as u32 + 1)
            .unwrap_or(0);
        if pts.len() >= 2
            && let (Some((x1s, y1s)), Some((x2s, y2s))) =
                (pts[0].split_once(','), pts[1].split_once(','))
            && let (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) = (
                GridScalar::parse_grid(x1s),
                GridScalar::parse_grid(y1s),
                GridScalar::parse_grid(x2s),
                GridScalar::parse_grid(y2s),
            )
        {
            board.segments.push(Segment {
                uuid: crate::canonical::deterministic_uuid_v5(
                    &doc.board.name,
                    "seg",
                    &format!("{}:{}", r.net, r.path),
                ),
                start: PcbPoint {
                    x: x1.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                    y: y1.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                },
                end: PcbPoint {
                    x: x2.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                    y: y2.to_nm(doc.unit_um) as f64 / 1_000_000.0,
                },
                width: w_mm,
                layer: "F.Cu".to_string(),
                net: net_idx,
            });
        }
    }

    board
}

/// Split an [`AedaDocument`] into orthogonal `.ox*` aspect shards under `root_dir`,
/// keeping compact documents inline when total aspect count is small (`<= split_threshold_lines`).
pub fn shard_document(
    doc: &AedaDocument,
    root_dir: &Path,
    split_threshold_lines: usize,
) -> Result<Vec<PathBuf>, AedaError> {
    let mut canonical = doc.clone();
    canonicalize(&mut canonical);
    let rendered = emit_aeda(&canonical);
    let line_count = rendered.lines().count();
    let name = if canonical.board.name.is_empty() {
        "module"
    } else {
        canonical.board.name.as_str()
    };

    if line_count <= split_threshold_lines || canonical.aspects.is_empty() {
        let out_path = root_dir.join(format!("{name}.oxmod"));
        oxide_types::atomic_io::atomic_write(&out_path, rendered.as_bytes())?;
        return Ok(vec![out_path]);
    }

    let mut by_ext: BTreeMap<&'static str, AedaDocument> = BTreeMap::new();
    for aspect in &canonical.aspects {
        let ext = match aspect.kind {
            AspectKind::Stackup => "oxmat",
            AspectKind::Interface | AspectKind::Topology => "oxmod",
            AspectKind::Schematic => "oxsch",
            AspectKind::PcbGeometry => "oxpcb",
            AspectKind::Footprint => "oxfpt",
            AspectKind::Symbol => "oxsym",
            AspectKind::Spice => "spice.oxsim",
            AspectKind::Thermal => "therm.oxsim",
            AspectKind::EmFea => "em.oxsim",
            AspectKind::Contracts => "oxrul",
            AspectKind::Test => "oxtst",
        };
        let entry = by_ext.entry(ext).or_insert_with(|| AedaDocument {
            version: canonical.version,
            unit_um: canonical.unit_um,
            ..Default::default()
        });
        entry.aspects.push(aspect.clone());
    }

    let mut written = Vec::new();
    for (ext, mut shard) in by_ext {
        canonicalize(&mut shard);
        let text = emit_aeda(&shard);
        let path = root_dir.join(format!("{name}.{ext}"));
        oxide_types::atomic_io::atomic_write(&path, text.as_bytes())?;
        written.push(path);
    }
    Ok(written)
}

/// Pack all `.ox*` aspect shards in `module_dir` inline into a single `.oxmod` bundle.
pub fn pack_module_inline(module_dir: &Path, out_path: &Path) -> Result<AedaDocument, AedaError> {
    let mut merged = AedaDocument::default();
    let mut entries: Vec<PathBuf> = std::fs::read_dir(module_dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    entries.sort();

    for path in entries {
        let bytes = std::fs::read(&path)?;
        if let Ok(doc) = parse_aeda_bytes(&bytes) {
            merged.aspects.extend(doc.aspects);
            merged.parts.extend(doc.parts);
            merged.nets.extend(doc.nets);
            merged.placement.extend(doc.placement);
            merged.routes.extend(doc.routes);
            merged.zones.extend(doc.zones);
            merged.constraints.extend(doc.constraints);
            merged.sim.extend(doc.sim);
        }
    }
    canonicalize(&mut merged);
    let text = emit_aeda(&merged);
    oxide_types::atomic_io::atomic_write(out_path, text.as_bytes())?;
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{NetDef, PcbBoard};

    fn sample_board() -> PcbBoard {
        let mut board = PcbBoard::default();
        board.nets.push(NetDef {
            number: 1,
            name: "GND".into(),
        });
        board.nets.push(NetDef {
            number: 2,
            name: "VCO_OUT".into(),
        });
        board.footprints.push(Footprint {
            uuid: uuid::Uuid::new_v4(),
            reference: "U1".into(),
            value: "TL074".into(),
            footprint_id: "SOIC-14".into(),
            position: PcbPoint { x: 40.0, y: 40.0 },
            rotation: 0.0,
            layer: "F.Cu".into(),
            locked: false,
            pads: Vec::new(),
            graphics: Vec::new(),
            properties: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
        board.segments.push(Segment {
            uuid: uuid::Uuid::new_v4(),
            start: PcbPoint { x: 0.0, y: 0.0 },
            end: PcbPoint { x: 10.0, y: 0.0 },
            width: 0.35,
            layer: "F.Cu".into(),
            net: 2, // 1-based NetDef.number → VCO_OUT
        });
        board
    }

    /// F1 — a board round-trips through AEDA v2.0 without losing its
    /// netlist, placements, or track-to-net references.
    #[test]
    fn board_round_trip_preserves_nets_parts_and_routes() {
        let board = sample_board();
        let doc = board_to_aeda(&board, "rt-board");
        let back = aeda_to_board(&doc);

        assert_eq!(back.nets.len(), 2);
        let names: Vec<&str> = back.nets.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains(&"GND"));
        assert!(names.contains(&"VCO_OUT"));

        assert_eq!(back.footprints.len(), 1);
        assert_eq!(back.footprints[0].reference, "U1");
        assert_eq!(back.footprints[0].value, "TL074");
        assert_eq!(back.footprints[0].footprint_id, "SOIC-14");
        assert_eq!(back.footprints[0].position.x, 40.0);

        assert_eq!(back.segments.len(), 1);
        // The segment's net reference resolves against the rebuilt
        // netlist back to the right net name (1-based convention).
        let seg_net = &back.nets[back.segments[0].net as usize - 1];
        assert_eq!(seg_net.name, "VCO_OUT");
        assert_eq!(back.segments[0].width, 0.35);
    }

    /// F1 — a schematic round-trips through AEDA v2.0 preserving
    /// symbols, net labels, and wires.
    #[test]
    fn sheet_round_trip_preserves_symbols_labels_and_wires() {
        let mut sheet = SchematicSheet {
            uuid: uuid::Uuid::new_v4(),
            version: 1,
            generator: "oxide-test".into(),
            generator_version: "1.0".into(),
            paper_size: "A4".into(),
            root_sheet_page: "1".into(),
            symbols: Vec::new(),
            wires: Vec::new(),
            junctions: Vec::new(),
            labels: Vec::new(),
            child_sheets: Vec::new(),
            no_connects: Vec::new(),
            text_notes: Vec::new(),
            buses: Vec::new(),
            bus_entries: Vec::new(),
            drawings: Vec::new(),
            no_erc_directives: Vec::new(),
            title_block: Default::default(),
            lib_symbols: Default::default(),
        };
        let mut sym = Symbol::empty();
        sym.lib_id = "LDO".into();
        sym.reference = "U1".into();
        sym.value = "3.3V".into();
        sym.footprint = "SOT23-5".into();
        sym.position = Point { x: 10.0, y: 5.0 };
        sheet.symbols.push(sym);
        sheet.wires.push(Wire {
            uuid: uuid::Uuid::new_v4(),
            start: Point { x: 0.0, y: 0.0 },
            end: Point { x: 5.0, y: 0.0 },
            stroke_width: 0.0,
        });
        sheet.labels.push(Label {
            uuid: uuid::Uuid::new_v4(),
            text: "VBUS".into(),
            position: Point { x: 0.0, y: 0.0 },
            rotation: 0.0,
            label_type: LabelType::Net,
            shape: String::new(),
            font_size: 0.0,
            justify: Default::default(),
            justify_v: Default::default(),
        });

        let doc = sheet_to_aeda(&sheet, "rt-sheet");
        let back = aeda_to_sheet(&doc);

        assert_eq!(back.symbols.len(), 1);
        assert_eq!(back.symbols[0].reference, "U1");
        assert_eq!(back.symbols[0].value, "3.3V");
        assert_eq!(back.symbols[0].footprint, "SOT23-5");
        assert_eq!(back.symbols[0].position.x, 10.0);
        assert_eq!(back.labels.len(), 1);
        assert_eq!(back.labels[0].text, "VBUS");
        assert_eq!(back.wires.len(), 1);
        assert_eq!(back.wires[0].end.x, 5.0);
    }
}
