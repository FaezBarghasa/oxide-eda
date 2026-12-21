use oxide_types::pcb::{Footprint, LayerId, PcbBoard, Point as PcbPoint, Segment};
use oxide_types::schematic::{Label, LabelKind, Point, SchematicSheet, Symbol, Wire};

use crate::canonical::canonicalize;
use crate::model::{
    AedaDocument, BoardHeader, GridScalar, NetEntry, PartEntry, PlacementEntry, RouteEntry,
};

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

/// Convert an [`AedaDocument`] into an `oxide_types::pcb::PcbBoard` (deterministic UUIDv5).
pub fn aeda_to_board(doc: &AedaDocument) -> PcbBoard {
    let mut board = PcbBoard {
        uuid: crate::canonical::deterministic_uuid_v5(&doc.board.name, "board", "root"),
        version: 2,
        generator: "oxide-aeda".to_string(),
        thickness: 1.6,
        outline: Vec::new(),
        layers: Vec::new(),
        setup: None,
        nets: Vec::new(),
        footprints: Vec::new(),
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        differential_pairs: Vec::new(),
        net_classes: Vec::new(),
        variants: Vec::new(),
        active_variant: None,
        is_rigid_flex: false,
        flex_zones: Vec::new(),
        teardrops: None,
        design_blocks: Vec::new(),
        custom_rules: Vec::new(),
        xsignals: Vec::new(),
        active_rooms: Vec::new(),
        harnesses: Vec::new(),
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
            LayerId::BCu
        } else {
            LayerId::FCu
        };
        placements.insert(pl.id.as_str(), (x, y, pl.rot as f64, layer, pl.locked));
    }

    for p in &doc.parts {
        let (x, y, rot, layer, locked) =
            placements
                .get(p.id.as_str())
                .copied()
                .unwrap_or((0.0, 0.0, 0.0, LayerId::FCu, false));
        let mut fp = Footprint::empty();
        fp.uuid = crate::canonical::deterministic_uuid_v5(&doc.board.name, "fp", &p.id);
        fp.footprint_id = p.fp.clone();
        fp.reference = p.id.clone();
        fp.value = p.val.clone();
        fp.position = PcbPoint { x, y };
        fp.rotation = rot;
        fp.layer = layer;
        fp.locked = locked;
        board.footprints.push(fp);
    }

    for r in &doc.routes {
        let pts: Vec<&str> = r.path.split_whitespace().collect();
        let w_mm = GridScalar::parse_grid(&r.width)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.15);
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
                layer: LayerId::FCu,
                net: 0,
            });
        }
    }

    board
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
            kind: LabelKind::Net,
            shape: Default::default(),
            justify: Default::default(),
            font_size: None,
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
            side: format!("{:?}", fp.layer),
            locked: fp.locked,
        });
    }

    for tr in &board.segments {
        let sx = GridScalar::from_nm((tr.start.x * 1_000_000.0).round() as i64, doc.unit_um);
        let sy = GridScalar::from_nm((tr.start.y * 1_000_000.0).round() as i64, doc.unit_um);
        let ex = GridScalar::from_nm((tr.end.x * 1_000_000.0).round() as i64, doc.unit_um);
        let ey = GridScalar::from_nm((tr.end.y * 1_000_000.0).round() as i64, doc.unit_um);
        let w_u = GridScalar::from_nm((tr.width * 1_000_000.0).round() as i64, doc.unit_um);
        doc.routes.push(RouteEntry {
            net: format!("N{}", tr.net),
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
        thickness: 1.6,
        outline: Vec::new(),
        layers: Vec::new(),
        setup: None,
        nets: Vec::new(),
        footprints: Vec::new(),
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        differential_pairs: Vec::new(),
        net_classes: Vec::new(),
        variants: Vec::new(),
        active_variant: None,
        is_rigid_flex: false,
        flex_zones: Vec::new(),
        teardrops: None,
        design_blocks: Vec::new(),
        custom_rules: Vec::new(),
        xsignals: Vec::new(),
        active_rooms: Vec::new(),
        harnesses: Vec::new(),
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
            LayerId::BCu
        } else {
            LayerId::FCu
        };
        placements.insert(pl.id.as_str(), (x, y, pl.rot as f64, layer, pl.locked));
    }

    for p in &doc.parts {
        let (x, y, rot, layer, locked) =
            placements
                .get(p.id.as_str())
                .copied()
                .unwrap_or((0.0, 0.0, 0.0, LayerId::FCu, false));
        let mut fp = Footprint::empty();
        fp.uuid = crate::canonical::deterministic_uuid_v5(&doc.board.name, "fp", &p.id);
        fp.footprint_id = p.fp.clone();
        fp.reference = p.id.clone();
        fp.value = p.val.clone();
        fp.position = PcbPoint { x, y };
        fp.rotation = rot;
        fp.layer = layer;
        fp.locked = locked;
        board.footprints.push(fp);
    }

    for r in &doc.routes {
        let pts: Vec<&str> = r.path.split_whitespace().collect();
        let w_mm = GridScalar::parse_grid(&r.width)
            .map(|g| g.to_nm(doc.unit_um) as f64 / 1_000_000.0)
            .unwrap_or(0.15);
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
                layer: LayerId::FCu,
                net: 0,
            });
        }
    }

    board
}
