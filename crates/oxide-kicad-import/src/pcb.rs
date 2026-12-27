//! `.kicad_pcb` reader — stackup, nets, footprints, tracks, vias, zones →
//! [`PcbBoard`] (the `.oxpcb` / `.snxpcb` in-memory schema) plus a per-file
//! report. Task 3 of the Phase 6 plan: *dropped features must be LISTED,
//! never silent* — teardrop settings, filled-polygon geometry, and 3D model
//! paths have no `.ox*` home yet; each is counted and reasoned in the report.
//!
//! Import-only: the companion never writes `.kicad_pcb` back (the
//! reverse-export decision in the crate README defers that to 2028).

use std::path::Path;

use oxide_types::pcb::{
    BoardGraphic, BoardText, DrillDef, Footprint, LayerDef, NetDef, Pad, PadNet, PadShape,
    PadType, PcbBoard, Point, Segment, Via, ViaSpan, ViaType, Zone,
};
use oxide_types::property::PcbProperty;
use oxide_types::{MAX_PLANE_LAYERS, MAX_SIGNAL_LAYERS};
use uuid::Uuid;

use crate::report::{FileReport, SourceKind};
use crate::sch::parse_uuid;
use crate::sexpr::{self, Node};
use crate::{KiCadImportError, MIN_SEXPR_PCB, PINNED_SEXPR_PCB, VersionClass, classify_version};

/// A fully read `.kicad_pcb`: the Oxide board model and the honesty report.
pub struct PcbRead {
    pub board: PcbBoard,
    pub report: FileReport,
}

impl PcbRead {
    /// Canonical `.oxpcb` text — the AEDA v2.0 projection of the board
    /// (`oxide_aeda::migration::board_to_aeda`).
    pub fn to_oxpcb(&self) -> String {
        oxide_aeda::emit_aeda(&oxide_aeda::migration::board_to_aeda(&self.board, &self.report.source))
    }
}

/// Read a `.kicad_pcb` file from disk.
pub fn read_pcb(path: &Path) -> Result<PcbRead, KiCadImportError> {
    let text = std::fs::read_to_string(path).map_err(|e| KiCadImportError::Io {
        path: path.display().to_string(),
        err: e,
    })?;
    read_pcb_str(&text, &path.display().to_string())
}

/// Read a `.kicad_pcb` from an in-memory string — used by unit tests with
/// synthetic boards, and by [`read_pcb`] after the file read.
pub fn read_pcb_str(text: &str, source: &str) -> Result<PcbRead, KiCadImportError> {
    let nodes = sexpr::parse(text)
        .map_err(|e| KiCadImportError::Sexpr { file: source.to_string(), error: e })?;
    let root = nodes
        .into_iter()
        .next()
        .ok_or_else(|| KiCadImportError::UnexpectedRoot {
            file: source.to_string(),
            found: "(empty file)".to_string(),
        })?;
    let root_items = root.as_list().ok_or_else(|| KiCadImportError::UnexpectedRoot {
        file: source.to_string(),
        found: "not a list".to_string(),
    })?;
    if root_items.first().and_then(|n| n.head()) != Some("kicad_pcb") {
        return Err(KiCadImportError::UnexpectedRoot {
            file: source.to_string(),
            found: root_items
                .first()
                .and_then(|n| n.head())
                .unwrap_or("(atom)")
                .to_string(),
        });
    }

    let mut report = FileReport::new(source, SourceKind::Pcb);
    let mut board = PcbBoard {
        uuid: Uuid::nil(),
        version: 0,
        generator: String::new(),
        thickness: 0.0,
        outline: Vec::new(),
        layers: Vec::new(),
        setup: None,
        nets: Vec::new(),
        footprints: Vec::new(),
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        texts: Vec::new(),
        flex_substacks: Vec::new(),
        flex_notes: Vec::new(),
        rooms: Vec::new(),
        xsignals: Vec::new(),
        pad_via_templates: Vec::new(),
        unions: Vec::new(),
        board_insight: Default::default(),
    };
    let mut unknown = crate::report::DropCounter::new();

    // Header facts.
    if let Some(v) = root.u32_child("version") {
        board.version = v;
        report.file_version = Some(v);
        let class = classify_version(v, MIN_SEXPR_PCB, PINNED_SEXPR_PCB);
        report.version_era = Some(class.as_str().to_string());
        if class == VersionClass::Legacy {
            report.add_degraded(
                "file version",
                "legacy version below the accepted baseline; best-effort read",
                1,
            );
        } else if class == VersionClass::Future {
            report.add_degraded(
                "file version",
                "newer than the pinned 10.0.9 baseline; forward-compatible read",
                1,
            );
        }
    }
    if let Some(g) = root.first_atom("generator") {
        report.generator = g.into_owned();
    }
    if let Some(gv) = root.first_atom("generator_version") {
        report.generator_version = gv.into_owned();
    }
    board.generator = report.generator.clone();
    if let Some(uuid_text) = root.first_atom("uuid") {
        board.uuid = parse_uuid(&uuid_text);
    }
    if let Some(gen_node) = root.child("general") {
        board.thickness = gen_node.f64_child("thickness").unwrap_or(0.0);
        if let Some(legacy) = gen_node.child("legacy_teardrops") {
            let on = legacy
                .tail_atoms()
                .first()
                .map(|a| *a == "yes")
                .unwrap_or(false);
            report.add_converted(
                "legacy teardrop flag",
                usize::from(on),
            );
            if !on {
                report.add_dropped(
                    "legacy teardrops",
                    "board saves legacy teardrops off — KiCad regenerates on demand",
                    1,
                );
            }
        }
    }
    if let Some(tb) = root.child("title_block") {
        if let Some(list) = tb.child("title") {
            if let Some(value) = list.as_list().and_then(|items| items.get(1)) {
                if let Some(text) = value.atom_text() {
                    report.title = Some(text.into_owned());
                }
            }
        }
    }

    // Stackup: the `(layers …)` block is the file's layer table. KiCad marks
    // every copper layer `signal` — the plane/signal split is an Oxide-side
    // concept, so plane count stays 0 on import (README §Stackup).
    if let Some(layers) = root.child("layers") {
        // Layer entries are bare lists `(0 "F.Cu" signal)` — no head keyword.
        for entry in layers.as_list().unwrap_or_default().iter().skip(1) {
            if let Some(items) = entry.as_list() {
                let id = items.first().and_then(|n| n.atom_raw()).and_then(|s| s.parse::<u8>().ok());
                let name = items.get(1).and_then(|n| n.atom_raw()).unwrap_or_default();
                let layer_type = items.get(2).and_then(|n| n.atom_raw()).unwrap_or_default();
                if let (Some(id), true) = (id, !name.is_empty()) {
                    board.layers.push(LayerDef {
                        id: id as u8,
                        name: name.to_string(),
                        layer_type: layer_type.to_string(),
                    });
                }
            }
        }
        report.add_converted("layers", board.layers.len());
        check_stackup_ceiling(&board, &mut report);
    }

    // Nets.
    for net_node in root.children("net") {
        let atoms = net_node.tail_atoms();
        let number = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0);
        let name = atoms.get(1).map(|s| (*s).to_string()).unwrap_or_default();
        board.nets.push(NetDef { number, name });
    }
    report.add_converted("nets", board.nets.len());

    // Body items.
    for item in root_items.iter().skip(1) {
        let Some(head) = item.head() else { continue };
        match head {
            "footprint" => board.footprints.push(read_footprint(item, &mut unknown)),
            "segment" => {
                if let Some(seg) = read_segment(item) {
                    board.segments.push(seg);
                }
            }
            "arc" => {
                // Arc tracks: the Oxide Segment has no mid point, so the arc
                // degrades to its chord. Listed, never silent.
                if let Some(seg) = read_segment(item) {
                    board.segments.push(seg);
                    report.add_degraded(
                        "arc tracks",
                        "arc flattened to chord — .ox* Segment carries no mid point",
                        1,
                    );
                }
            }
            "via" => {
                if let Some(via) = read_via(item, &board) {
                    board.vias.push(via);
                }
            }
            "zone" => board.zones.push(read_zone(item, &mut unknown)),
            "graphic" => {
                if let Some(g) = read_graphic(item) {
                    board.graphics.push(g);
                }
            }
            "text" => {
                if let Some(t) = read_board_text(item) {
                    board.texts.push(t);
                }
            }
            _ => unknown.bump(head),
        }
    }
    report.add_converted("footprints", board.footprints.len());
    report.add_converted("segments", board.segments.len());
    report.add_converted("vias", board.vias.len());
    report.add_converted("zones", board.zones.len());
    report.add_converted("graphics", board.graphics.len());
    report.add_converted("texts", board.texts.len());
    unknown.flush(&mut report, "unread item kind — listed, never silent");

    Ok(PcbRead { board, report })
}

/// 128/16 ceiling mapping (Phase 6 task 3): KiCad copper layers map onto
/// Oxide signal layers ([`MAX_SIGNAL_LAYERS`] = 128). A board over the
/// ceiling degrades rather than failing — the overflow layers stay in the
/// model but the report says so. KiCad files mark every copper layer
/// `signal`; the plane ceiling ([`MAX_PLANE_LAYERS`] = 16) applies to
/// Oxide-native plane layers, of which an import has none.
fn check_stackup_ceiling(board: &PcbBoard, report: &mut FileReport) {
    let copper = board
        .layers
        .iter()
        .filter(|l| l.name.ends_with(".Cu"))
        .count();
    if copper > MAX_SIGNAL_LAYERS {
        report.add_degraded(
            "stackup",
            &format!(
                "{copper} copper layers exceed the {MAX_SIGNAL_LAYERS}-layer signal ceiling; overflow layers kept in the model"
            ),
            copper - MAX_SIGNAL_LAYERS,
        );
    }
}

// ─── Item readers ───────────────────────────────────────────────────────

fn read_footprint(node: &Node, unknown: &mut crate::report::DropCounter) -> Footprint {
    let footprint_id = node
        .payload_text(1)
        .map(|s| s.into_owned())
        .unwrap_or_default();
    let mut fp = Footprint {
        uuid: Uuid::nil(),
        reference: String::new(),
        value: String::new(),
        footprint_id,
        position: Point { x: 0.0, y: 0.0 },
        rotation: 0.0,
        layer: String::new(),
        locked: false,
        pads: Vec::new(),
        graphics: Vec::new(),
        properties: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    };
    if let Some(layer) = node.first_atom("layer") {
        fp.layer = layer.into_owned();
    }
    if let Some(uuid_text) = node.first_atom("uuid") {
        fp.uuid = parse_uuid(&uuid_text);
    }
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        fp.position.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        fp.position.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        fp.rotation = atoms.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    if let Some(descr) = node.first_atom("descr") {
        fp.properties.push(PcbProperty {
            key: "Description".to_string(),
            value: descr.into_owned(),
            position: None,
            rotation: 0.0,
            layer: None,
            font_size: None,
            hidden: false,
        });
    }
    for prop in node.children("property") {
        let Some(items) = prop.as_list() else { continue };
        let key = items.get(1).and_then(|n| n.atom_raw()).unwrap_or_default();
        let value = items
            .get(2)
            .and_then(|n| n.atom_text())
            .map(|s| s.into_owned())
            .unwrap_or_default();
        let position = prop.child("at").and_then(|at| {
            let atoms = at.tail_atoms();
            Some(Point {
                x: atoms.first().and_then(|s| s.parse().ok())?,
                y: atoms.get(1).and_then(|s| s.parse().ok())?,
            })
        });
        let layer = prop.first_atom("layer").map(|s| s.into_owned());
        let rotation = prop
            .child("at")
            .and_then(|at| at.tail_atoms().get(2).and_then(|s| s.parse().ok()))
            .unwrap_or(0.0);
        match key {
            "Reference" => fp.reference = value.clone(),
            "Value" => fp.value = value.clone(),
            _ => {}
        }
        fp.properties.push(PcbProperty {
            key: key.to_string(),
            value,
            position,
            rotation,
            layer,
            font_size: None,
            hidden: false,
        });
    }
    for pad_node in node.children("pad") {
        fp.pads.push(read_pad(pad_node, unknown));
    }
    for child in node.as_list().unwrap_or_default().iter().skip(1) {
        if let Some(head) = child.head() {
            match head {
                "layer" | "uuid" | "at" | "property" | "pad" | "descr" => {}
                "model" => unknown.bump("3D model"),
                _ => unknown.bump("footprint sub-item"),
            }
        }
    }
    fp
}

fn read_pad(node: &Node, unknown: &mut crate::report::DropCounter) -> Pad {
    // `(pad "1" <type> (at x y) (size w h) (drill …) (layers …) (net N "name")
    //   (pintype …) (teardrops …) (uuid …))`
    let number = node
        .payload_text(1)
        .map(|s| s.into_owned())
        .unwrap_or_default();
    let type_atom = node.payload_raw(2).unwrap_or("smd");
    // `(pad "1" thru_hole oval (at …) …)` — the shape atom is items[3] when
    // KiCad writes one explicitly; otherwise the shape is implied by the
    // size pair (see `infer_pad_shape`).
    let shape_atom = node.payload_raw(3);
    let mut pad = Pad {
        uuid: Uuid::nil(),
        number,
        pad_type: pad_type(type_atom),
        shape: match shape_atom {
            Some("oval") => PadShape::Oval,
            Some("rect") => PadShape::Rect,
            Some("roundrect") => PadShape::RoundRect,
            Some("trapezoid") => PadShape::Trapezoid,
            Some("custom") => PadShape::Custom,
            // `circle` / `round` / absent → resolved after the size is read.
            _ => PadShape::Circle,
        },
        position: Point { x: 0.0, y: 0.0 },
        size: Point { x: 0.0, y: 0.0 },
        drill: None,
        layers: Vec::new(),
        net: None,
        roundrect_ratio: 0.0,
        testpoint: Default::default(),
    };
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        pad.position.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        pad.position.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    if let Some(size) = node.child("size") {
        let atoms = size.tail_atoms();
        pad.size.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        pad.size.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    // No explicit shape atom → infer from the size pair.
    if shape_atom.is_none() || matches!(shape_atom, Some("circle") | Some("round")) {
        pad.shape = infer_pad_shape(&pad);
    }
    if let Some(drill) = node.child("drill") {
        // Two shapes: `(drill <diameter>)` (KiCad ≤ 9.99) and
        // `(drill (diameter d) …)` (KiCad 10+).
        let tail = drill.tail_atoms();
        let direct = tail.first().and_then(|s| s.parse().ok());
        let nested = drill.f64_child("diameter");
        if let Some(diameter) = direct.or(nested) {
            pad.drill = Some(DrillDef {
                diameter,
                shape: String::new(),
            });
        }
    }
    if let Some(layers) = node.child("layers") {
        pad.layers = layers
            .as_list()
            .map(|items| {
                items
                    .iter()
                    .skip(1)
                    .filter_map(|n| n.atom_text())
                    .map(|s| s.into_owned())
                    .collect()
            })
            .unwrap_or_default();
    }
    if let Some(net) = node.child("net") {
        let atoms = net.tail_atoms();
        let number_net = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0);
        let name = atoms.get(1).map(|s| (*s).to_string()).unwrap_or_default();
        pad.net = Some(PadNet {
            number: number_net,
            name,
        });
    }
    if let Some(uuid_text) = node.first_atom("uuid") {
        pad.uuid = parse_uuid(&uuid_text);
    }
    // Teardrop settings: parsed, counted, unhomed (Phase 5 pour work).
    if node.child("teardrops").is_some() {
        unknown.bump("pad teardrop settings");
    }
    for child in node.as_list().unwrap_or_default().iter().skip(2) {
        if let Some(head) = child.head() {
            match head {
                "at" | "size" | "drill" | "layers" | "net" | "uuid" | "teardrops" => {}
                _ => unknown.bump("pad sub-item"),
            }
        }
    }
    pad
}

fn pad_type(atom: &str) -> PadType {
    match atom {
        "thru_hole" => PadType::Thru,
        "smd" => PadType::Smd,
        "npth" => PadType::NpThru,
        "connector" => PadType::Connect,
        _ => PadType::Smd,
    }
}

/// KiCad carries no explicit pad-shape atom on most pads; the shape is
/// implied by the size pair (equal → round). Roundrect pads carry an
/// explicit ratio. Documented heuristic, deterministic per pad.
fn infer_pad_shape(pad: &Pad) -> PadShape {
    if (pad.size.x - pad.size.y).abs() < f64::EPSILON {
        PadShape::Circle
    } else {
        PadShape::Rect
    }
}

fn read_segment(node: &Node) -> Option<Segment> {
    let start = xy_point(node.child("start")?)?;
    let end = xy_point(node.child("end")?)?;
    let width = node.f64_child("width").unwrap_or(0.0);
    let layer = node.first_atom("layer").map(|s| s.into_owned()).unwrap_or_default();
    let net = node.u32_child("net").unwrap_or(0);
    let uuid = node
        .first_atom("uuid")
        .or_else(|| node.first_atom("tstamp"))
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| {
            oxide_aeda::deterministic_uuid_v5("segment", "segment", &format!("{start:?}-{end:?}"))
        });
    Some(Segment {
        uuid,
        start,
        end,
        width,
        layer,
        net,
    })
}

fn read_via(node: &Node, board: &PcbBoard) -> Option<Via> {
    // `(via [blind|micro] (at x y) (size s) (drill d) (layers …) (net N) …)`
    let tail = node.tail_atoms();
    let type_atom = tail.first().copied();
    let mut via = Via {
        uuid: Uuid::nil(),
        position: Point { x: 0.0, y: 0.0 },
        diameter: 0.0,
        drill: 0.0,
        layers: Vec::new(),
        net: 0,
        via_type: ViaType::Through,
        via_span: None,
        back_drill_depth_um: None,
    };
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        via.position.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        via.position.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    via.diameter = node.f64_child("size").unwrap_or(0.0);
    // `(drill <d>)` or `(drill (diameter d) …)`.
    if let Some(drill) = node.child("drill") {
        via.drill = drill
            .tail_atoms()
            .first()
            .and_then(|s| s.parse().ok())
            .or_else(|| drill.f64_child("diameter"))
            .unwrap_or(0.0);
    }
    if let Some(layers) = node.child("layers") {
        via.layers = layers
            .as_list()
            .map(|items| {
                items
                    .iter()
                    .skip(1)
                    .filter_map(|n| n.atom_text())
                    .map(|s| s.into_owned())
                    .collect()
            })
            .unwrap_or_default();
    }
    via.net = node.u32_child("net").unwrap_or(0);
    if let Some(uuid_text) = node.first_atom("uuid")
        .or_else(|| node.first_atom("tstamp"))
    {
        via.uuid = parse_uuid(&uuid_text);
    }
    match type_atom {
        Some("blind") => via.via_type = ViaType::Blind,
        Some("micro") => via.via_type = ViaType::Micro,
        _ => {}
    }
    // Via span: map the layer names onto board layer indices.
    if via.layers.len() >= 2 {
        let indices: Option<Vec<u8>> = via
            .layers
            .iter()
            .map(|name| {
                board
                    .layers
                    .iter()
                    .position(|l| l.name == *name)
                    .map(|p| p as u8)
            })
            .collect();
        if let Some(indices) = indices {
            if let (Some(first), Some(last)) = (indices.first(), indices.last()) {
                via.via_span = Some(ViaSpan::new(*first, *last));
            }
        }
    }
    Some(via)
}

fn read_zone(node: &Node, unknown: &mut crate::report::DropCounter) -> Zone {
    // `(zone (net N) (net_name "…") (layer "X") | (layers "A" "B" …)
    //   (uuid …) (hatch style gap) (priority N) (connect_pads (clearance c))
    //   (min_thickness t) (filled_areas_thickness no)
    //   (fill yes|no (thermal_gap g) (thermal_bridge_width w))
    //   (polygon (pts (xy …) …)) (filled_polygon (layer …) (pts …)))`
    let mut zone = Zone {
        uuid: Uuid::nil(),
        net: 0,
        net_name: String::new(),
        layer: String::new(),
        outline: Vec::new(),
        priority: 0,
        fill_type: String::new(),
        thermal_relief: false,
        thermal_gap: 0.0,
        thermal_width: 0.0,
        clearance: 0.0,
        min_thickness: 0.0,
    };
    zone.net = node.u32_child("net").unwrap_or(0);
    zone.net_name = node
        .first_atom("net_name")
        .map(|s| s.into_owned())
        .unwrap_or_default();
    if let Some(layer) = node.first_atom("layer") {
        zone.layer = layer.into_owned();
    } else if let Some(layers) = node.child("layers") {
        // Multi-layer zone: the .ox* Zone carries one layer — first wins,
        // the rest are listed as degraded.
        let names: Vec<String> = layers
            .as_list()
            .map(|items| {
                items
                    .iter()
                    .skip(1)
                    .filter_map(|n| n.atom_text())
                    .map(|s| s.into_owned())
                    .collect()
            })
            .unwrap_or_default();
        zone.layer = names.first().cloned().unwrap_or_default();
        if names.len() > 1 {
            unknown.bump("multi-layer zones");
        }
    }
    if let Some(uuid_text) = node.first_atom("uuid") {
        zone.uuid = parse_uuid(&uuid_text);
    }
    zone.priority = node.u32_child("priority").unwrap_or(0);
    if let Some(connect) = node.child("connect_pads") {
        zone.clearance = connect.f64_child("clearance").unwrap_or(0.0);
    }
    zone.min_thickness = node.f64_child("min_thickness").unwrap_or(0.0);
    if let Some(fill) = node.child("fill") {
        let tail = fill.tail_atoms();
        let first = tail.first().copied().unwrap_or("no");
        zone.fill_type = first.to_string();
        zone.thermal_relief = first == "yes";
        if let Some(gap) = fill.f64_child("thermal_gap") {
            zone.thermal_gap = gap;
        }
        if let Some(width) = fill.f64_child("thermal_bridge_width") {
            zone.thermal_width = width;
        }
    }
    if let Some(polygon) = node.child("polygon") {
        if let Some(pts) = polygon.child("pts") {
            zone.outline = pts
                .children("xy")
                .filter_map(xy_point)
                .collect();
        }
    }
    // Sub-items with no .ox* home — listed, never silent.
    if node.child("hatch").is_some() {
        unknown.bump("zone hatch styles");
    }
    if node.children("filled_polygon").next().is_some() {
        unknown.bump("filled polygons");
    }
    for child in node.as_list().unwrap_or_default().iter().skip(1) {
        if let Some(head) = child.head() {
            match head {
                "net" | "net_name" | "layer" | "layers" | "uuid" | "priority" | "connect_pads"
                | "min_thickness" | "fill" | "polygon" | "hatch" | "filled_polygon" => {}
                _ => unknown.bump("zone sub-item"),
            }
        }
    }
    zone
}

fn read_graphic(node: &Node) -> Option<BoardGraphic> {
    // `(graphic polyline (pts (xy …) …) (width w) (layer l) …)` /
    // `(graphic circle (center …) (radius r) …)` / `(graphic arc …)`.
    let items = node.as_list()?;
    let kind = items.get(1)?.atom_raw()?;
    let layer = node.first_atom("layer").map(|s| s.into_owned()).unwrap_or_default();
    let width = node.f64_child("width").unwrap_or(0.0);
    let mut graphic = BoardGraphic {
        graphic_type: kind.to_string(),
        layer,
        width,
        start: None,
        end: None,
        center: None,
        radius: 0.0,
        points: Vec::new(),
    };
    match kind {
        "polyline" => {
            if let Some(pts) = node.child("pts") {
                graphic.points = pts.children("xy").filter_map(xy_point).collect();
            }
        }
        "circle" => {
            graphic.center = node.child("center").and_then(xy_point);
            graphic.radius = node.f64_child("radius").unwrap_or(0.0);
        }
        "arc" => {
            graphic.start = node.child("start").and_then(xy_point);
            graphic.end = node.child("end").and_then(xy_point);
            graphic.center = node.child("center").and_then(xy_point);
        }
        _ => return None,
    }
    Some(graphic)
}

fn read_board_text(node: &Node) -> Option<BoardText> {
    let text = node.payload_text(1)?.into_owned();
    let position = xy_point(node.child("at")?)?;
    let layer = node.first_atom("layer").map(|s| s.into_owned()).unwrap_or_default();
    let font_size = node
        .child("effects")
        .and_then(|e| e.child("font"))
        .and_then(|f| f.f64_child("size"))
        .unwrap_or(0.0);
    let rotation = node
        .child("at")
        .and_then(|at| at.tail_atoms().get(2).and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);
    let uuid = node
        .first_atom("uuid")
        .or_else(|| node.first_atom("tstamp"))
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("boardtext", "text", &text));
    Some(BoardText {
        uuid,
        text,
        position,
        layer,
        font_size,
        rotation,
    })
}

fn xy_point(node: &Node) -> Option<Point> {
    let atoms = node.tail_atoms();
    Some(Point {
        x: atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0),
        y: atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNTHETIC_PCB: &str = r##"
(kicad_pcb
    (version 20241229)
    (generator "pcbnew")
    (generator_version "9.0")
    (general (thickness 1.6) (legacy_teardrops no))
    (layers
        (0 "F.Cu" signal)
        (2 "B.Cu" signal)
        (9 "F.Adhes" user "F.Adhesive")
    )
    (net 0 "")
    (net 1 "GND")
    (footprint "Lib:Part"
        (layer "F.Cu")
        (uuid "2604d701-45e1-40f6-8515-62646733a8ee")
        (at 191.285 87.385 90)
        (property "Reference" "J5" (at 0 -8.209 270) (layer "F.SilkS") (effects (font (size 1 1))))
        (property "Value" "DC-JACK" (at 0 0 0) (layer "F.Fab") (effects (font (size 1 1))))
        (pad "1" thru_hole circle (at 0 0) (size 2 2) (drill 1) (layers "*.Cu" "*.Mask") (net 1 "GND") (pintype "passive")
            (teardrops (best_length_ratio 0.5) (enabled yes))
            (uuid "167d05a0-6199-44b5-8e47-2c934de59f15"))
        (pad "2" smd round (at 15 0) (size 1 2) (layers "F.Cu" "F.Paste" "F.Mask") (net 1 "GND")
            (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000002"))
        (model "${KICAD6_3DMODEL_DIR}/Part.wrl" (offset (xyz 0 0 0)) (scale (xyz 1 1 1)))
    )
    (segment (start 126.27 81.4) (end 127.2 81.4) (width 0.5) (layer "B.Cu") (net 1) (uuid "07d995d8-e75d-402e-badf-d753726feca4"))
    (arc (start 1 1) (mid 2 2) (end 3 1) (width 0.25) (layer "F.Cu") (net 1))
    (via (at 172.4 112.6) (size 1.5) (drill 0.6) (layers "F.Cu" "B.Cu") (net 1) (uuid "06ef9cac-4084-483f-b9a5-01f5af4ce4cd"))
    (via blind (at 5 5) (size 0.6) (drill 0.3) (layers "F.Cu" "In1.Cu") (net 1))
    (zone
        (net 1) (net_name "GND") (layer "F.Cu")
        (uuid "2ac68700-4aa9-4420-a0e1-76004e618e09")
        (hatch edge 0.5)
        (priority 2)
        (connect_pads (clearance 0))
        (min_thickness 0.25)
        (fill yes (thermal_gap 0.5) (thermal_bridge_width 0.5))
        (polygon (pts (xy 191.46 108.66) (xy 99.46 82.16)))
        (filled_polygon (layer "F.Cu") (pts (xy 191.46 108.66) (xy 99.46 82.16)))
    )
    (zone
        (net 1) (net_name "GND") (layers "F.Cu" "B.Cu")
        (uuid "2a2e83ed-a77d-476f-8432-6de9bc7f83ed")
        (priority 1)
        (polygon (pts (xy 0 0) (xy 1 1)))
    )
    (text "hello" (at 10 10 0) (layer "F.SilkS") (effects (font (size 1 1))) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000003"))
    (group "g1" (members a b))
)
"##;

    #[test]
    fn reads_board_facts() {
        let read = read_pcb_str(SYNTHETIC_PCB, "synthetic.kicad_pcb").unwrap();
        let b = &read.board;
        assert_eq!(b.version, 20241229);
        assert_eq!(b.thickness, 1.6);
        assert_eq!(b.layers.len(), 3);
        assert_eq!(b.nets.len(), 2);
        assert_eq!(b.nets[1].name, "GND");
        assert_eq!(b.footprints.len(), 1);
        let fp = &b.footprints[0];
        assert_eq!(fp.reference, "J5");
        assert_eq!(fp.value, "DC-JACK");
        assert_eq!(fp.footprint_id, "Lib:Part");
        assert_eq!(fp.rotation, 90.0);
        assert_eq!(fp.pads.len(), 2);
        assert_eq!(fp.pads[0].pad_type, PadType::Thru);
        assert_eq!(fp.pads[0].drill.as_ref().map(|d| d.diameter), Some(1.0));
        assert_eq!(fp.pads[1].pad_type, PadType::Smd);
        assert_eq!(b.segments.len(), 2); // segment + arc-as-chord
        assert_eq!(b.vias.len(), 2);
        assert_eq!(b.vias[0].via_type, ViaType::Through);
        assert_eq!(b.vias[1].via_type, ViaType::Blind);
        assert_eq!(b.zones.len(), 2);
        assert_eq!(b.zones[0].outline.len(), 2);
        assert_eq!(b.zones[0].thermal_gap, 0.5);
        assert!(b.zones[0].thermal_relief);
        assert_eq!(b.texts.len(), 1);
        assert_eq!(b.texts[0].text, "hello");
    }

    #[test]
    fn dropped_and_degraded_features_are_listed() {
        let read = read_pcb_str(SYNTHETIC_PCB, "synthetic.kicad_pcb").unwrap();
        let r = &read.report;
        // Teardrop settings: parsed, unhomed → dropped.
        assert_eq!(r.dropped_count("pad teardrop settings"), 1);
        // 3D model paths: unhomed → dropped.
        assert_eq!(r.dropped_count("3D model"), 1);
        // Hatch + filled polygon: unhomed → dropped.
        assert_eq!(r.dropped_count("zone hatch styles"), 1);
        assert_eq!(r.dropped_count("filled polygons"), 1);
        // Multi-layer zone → degraded.
        assert_eq!(r.degraded_count("multi-layer zones"), 1);
        // Arc → chord → degraded.
        assert_eq!(r.degraded_count("arc tracks"), 1);
        // Unknown item kind → dropped, never silent.
        assert_eq!(r.dropped_count("group"), 1);
        // Legacy teardrops flag off → noted.
        assert_eq!(r.dropped_count("legacy teardrops"), 1);
    }

    #[test]
    fn via_span_maps_layer_names_to_table_positions() {
        let read = read_pcb_str(SYNTHETIC_PCB, "synthetic.kicad_pcb").unwrap();
        // F.Cu is position 0 and B.Cu position 1 in the board's layer table.
        let span = read.board.vias[0].via_span.expect("span");
        assert_eq!((span.start_layer, span.end_layer), (0, 1));
    }

    #[test]
    fn stackup_ceiling_degrades_over_128() {
        let mut layers = String::new();
        for i in 0..130 {
            layers.push_str(&format!("    ({i} \"L{i}.Cu\" signal)\n"));
        }
        let src = format!(
            "(kicad_pcb (version 20241229) (layers\n{layers}) (net 0 \"\"))"
        );
        let read = read_pcb_str(&src, "big.kicad_pcb").unwrap();
        assert_eq!(read.report.degraded_count("stackup"), 2); // 130 − 128
    }

    #[test]
    fn oxpcb_projection_emits_aeda() {
        let read = read_pcb_str(SYNTHETIC_PCB, "synthetic.kicad_pcb").unwrap();
        let text = read.to_oxpcb();
        assert!(text.starts_with("#!aeda/2"));
        assert!(text.contains("@P"));
        assert!(text.contains("J5"));
    }

    #[test]
    fn wrong_root_is_an_error() {
        assert!(read_pcb_str("(kicad_sch (version 1))", "x").is_err());
        assert!(read_pcb_str("", "x").is_err());
    }
}