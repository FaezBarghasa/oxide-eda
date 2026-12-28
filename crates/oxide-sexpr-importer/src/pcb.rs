//! Clean-room S-expression PCB board importer.

use anyhow::{Result, bail};
use oxide_types::pcb::{
    BoardText, DrillDef, Footprint, LayerDef, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard,
    Point, Segment, TestpointKind, Via, ViaType, Zone,
};
use uuid::Uuid;

use crate::sexpr::{SExpr, parse};

pub fn parse_sexpr_pcb(input: &str) -> Result<PcbBoard> {
    let root = parse(input)?;
    let tag = root.tag().unwrap_or("");
    if !tag.ends_with("_pcb") {
        bail!("expected S-expression PCB root, found '{tag}'");
    }

    let mut board = PcbBoard {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide-sexpr-importer".to_string(),
        thickness: 1.6,
        ..PcbBoard::default()
    };

    if let Some(general) = root.find("general")
        && let Some(t) = general
            .find("thickness")
            .and_then(|n| n.items().get(1))
            .and_then(SExpr::as_f64)
    {
        board.thickness = t;
    }

    if let Some(layers_node) = root.find("layers") {
        for item in layers_node.items().iter().skip(1) {
            if let [id_s, name_s, kind_s, ..] = item.items()
                && let (Some(id), Some(name), Some(kind)) =
                    (id_s.as_u32(), name_s.as_atom(), kind_s.as_atom())
            {
                board.layers.push(LayerDef {
                    id: id as u8,
                    name: name.to_string(),
                    layer_type: kind.to_string(),
                });
            }
        }
    }

    for net_node in root.find_all("net") {
        if let [_, id_s, name_s, ..] = net_node.items()
            && let (Some(number), Some(name)) = (id_s.as_u32(), name_s.as_atom())
        {
            board.nets.push(NetDef {
                number,
                name: name.to_string(),
            });
        }
    }

    for fp_node in root.find_all("footprint") {
        board.footprints.push(parse_footprint(fp_node));
    }

    for seg_node in root.find_all("segment") {
        if let Some(seg) = parse_segment(seg_node) {
            board.segments.push(seg);
        }
    }

    for via_node in root.find_all("via") {
        if let Some(via) = parse_via(via_node) {
            board.vias.push(via);
        }
    }

    for zone_node in root.find_all("zone") {
        if let Some(zone) = parse_zone(zone_node) {
            board.zones.push(zone);
        }
    }

    for text_node in root.find_all("gr_text") {
        if let Some(text) = text_node.items().get(1).and_then(SExpr::as_atom) {
            let (position, rotation) = parse_at(text_node.find("at"));
            let layer = text_node
                .find("layer")
                .and_then(|n| n.items().get(1))
                .and_then(SExpr::as_atom)
                .unwrap_or("F.SilkS")
                .to_string();
            let font_size = text_node
                .find("effects")
                .and_then(|e| e.find("font"))
                .and_then(|f| f.find("size"))
                .and_then(|s| s.items().get(1))
                .and_then(SExpr::as_f64)
                .unwrap_or(1.0);
            board.texts.push(BoardText {
                uuid: Uuid::new_v4(),
                text: text.to_string(),
                position,
                layer,
                font_size,
                rotation,
            });
        }
    }

    // Extract Edge.Cuts outline lines/rects into board.outline
    for gr_rect in root.find_all("gr_rect") {
        let layer = gr_rect
            .find("layer")
            .and_then(|n| n.items().get(1))
            .and_then(SExpr::as_atom)
            .unwrap_or("");
        if layer == "Edge.Cuts"
            && let (Some(s), Some(e)) = (
                parse_xy(gr_rect.find("start")),
                parse_xy(gr_rect.find("end")),
            )
        {
            board.outline = vec![s, Point::new(e.x, s.y), e, Point::new(s.x, e.y)];
        }
    }
    if board.outline.is_empty() {
        let mut edge_segs: Vec<(Point, Point)> = Vec::new();
        for gr_line in root.find_all("gr_line") {
            let layer = gr_line
                .find("layer")
                .and_then(|n| n.items().get(1))
                .and_then(SExpr::as_atom)
                .unwrap_or("");
            if layer == "Edge.Cuts"
                && let (Some(s), Some(e)) = (
                    parse_xy(gr_line.find("start")),
                    parse_xy(gr_line.find("end")),
                )
            {
                edge_segs.push((s, e));
            }
        }
        if !edge_segs.is_empty() {
            let mut loop_pts: Vec<Point> = Vec::with_capacity(edge_segs.len());
            let (first_s, first_e) = edge_segs.remove(0);
            loop_pts.push(first_s);
            let mut cur = first_e;
            while !edge_segs.is_empty() {
                let mut best_idx = None;
                let mut best_dist = 0.05_f64;
                let mut flip = false;
                for (i, (s, e)) in edge_segs.iter().enumerate() {
                    let ds = ((s.x - cur.x).powi(2) + (s.y - cur.y).powi(2)).sqrt();
                    let de = ((e.x - cur.x).powi(2) + (e.y - cur.y).powi(2)).sqrt();
                    if ds < best_dist {
                        best_dist = ds;
                        best_idx = Some(i);
                        flip = false;
                    }
                    if de < best_dist {
                        best_dist = de;
                        best_idx = Some(i);
                        flip = true;
                    }
                }
                if let Some(i) = best_idx {
                    let (s, e) = edge_segs.remove(i);
                    loop_pts.push(cur);
                    cur = if flip { s } else { e };
                } else {
                    break;
                }
            }
            if loop_pts.len() >= 3 {
                board.outline = loop_pts;
            }
        }
    }

    Ok(board)
}

fn parse_xy(node: Option<&SExpr>) -> Option<Point> {
    let items = node?.items();
    let x = items.get(1)?.as_f64()?;
    let y = items.get(2)?.as_f64()?;
    Some(Point::new(x, y))
}

fn parse_at(node: Option<&SExpr>) -> (Point, f64) {
    let Some(items) = node.map(SExpr::items) else {
        return (Point::new(0.0, 0.0), 0.0);
    };
    let x = items.get(1).and_then(SExpr::as_f64).unwrap_or(0.0);
    let y = items.get(2).and_then(SExpr::as_f64).unwrap_or(0.0);
    let rot = items.get(3).and_then(SExpr::as_f64).unwrap_or(0.0);
    (Point::new(x, y), rot)
}

fn parse_footprint(node: &SExpr) -> Footprint {
    let footprint_id = node
        .items()
        .get(1)
        .and_then(SExpr::as_atom)
        .unwrap_or("Imported:Footprint")
        .to_string();
    let layer = node
        .find("layer")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_atom)
        .unwrap_or("F.Cu")
        .to_string();
    let (position, rotation) = parse_at(node.find("at"));

    let mut reference = String::new();
    let mut value = String::new();
    for prop in node.find_all("property") {
        if let [_, k, v, ..] = prop.items() {
            match k.as_atom() {
                Some("Reference") => reference = v.as_atom().unwrap_or("").to_string(),
                Some("Value") => value = v.as_atom().unwrap_or("").to_string(),
                _ => {}
            }
        }
    }
    for fp_text in node.find_all("fp_text") {
        if let [_, kind, text, ..] = fp_text.items() {
            match kind.as_atom() {
                Some("reference") if reference.is_empty() => {
                    reference = text.as_atom().unwrap_or("").to_string()
                }
                Some("value") if value.is_empty() => {
                    value = text.as_atom().unwrap_or("").to_string()
                }
                _ => {}
            }
        }
    }

    if reference.starts_with("kibuzzard-") {
        reference.clear();
    }

    let pads = node.find_all("pad").map(parse_pad).collect();
    let bodies: Vec<oxide_types::bodies::Body3D> = node
        .find_all("model")
        .filter_map(|m| {
            let path = m.items().get(1)?.as_atom()?.to_string();
            Some(oxide_types::bodies::Body3D {
                model_path: Some(path),
                ..Default::default()
            })
        })
        .collect();

    Footprint {
        uuid: Uuid::new_v4(),
        reference,
        value,
        footprint_id,
        position,
        rotation,
        layer,
        locked: false,
        pads,
        properties: Vec::new(),
        graphics: Vec::new(),
        bodies,
        cavity: None,
    }
}

fn parse_pad(node: &SExpr) -> Pad {
    let items = node.items();
    let number = items
        .get(1)
        .and_then(SExpr::as_atom)
        .unwrap_or("")
        .to_string();
    let pad_type = match items.get(2).and_then(SExpr::as_atom) {
        Some("thru_hole") => PadType::Thru,
        Some("np_thru_hole") => PadType::NpThru,
        _ => PadType::Smd,
    };
    let shape = match items.get(3).and_then(SExpr::as_atom) {
        Some("circle") => PadShape::Circle,
        Some("oval") => PadShape::Oval,
        Some("roundrect") => PadShape::RoundRect,
        Some("trapezoid") => PadShape::Trapezoid,
        _ => PadShape::Rect,
    };
    let (position, _) = parse_at(node.find("at"));
    let size = parse_xy(node.find("size")).unwrap_or(Point::new(1.0, 1.0));
    let drill = node
        .find("drill")
        .and_then(|d| d.items().get(1))
        .and_then(SExpr::as_f64)
        .map(|diameter| DrillDef {
            diameter,
            shape: String::new(),
        });
    let layers = node
        .find("layers")
        .map(|l| {
            l.items()
                .iter()
                .skip(1)
                .filter_map(SExpr::as_atom)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_else(|| vec!["F.Cu".to_string()]);
    let net = node.find("net").and_then(|n| {
        let items = n.items();
        let first = items.get(1)?.as_atom()?;
        // Classic `(net <id> <name>)` writes the id as an integer;
        // KiCad 10 references nets by name: `(net <name>)`.
        if let Ok(num) = first.parse::<u32>() {
            let name = items
                .get(2)
                .and_then(SExpr::as_atom)
                .unwrap_or("")
                .to_string();
            Some(PadNet { number: num, name })
        } else {
            Some(PadNet {
                number: 0,
                name: first.to_string(),
            })
        }
    });
    let roundrect_ratio = node
        .find("roundrect_rratio")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_f64)
        .unwrap_or(0.0);

    Pad {
        uuid: Uuid::new_v4(),
        number,
        pad_type,
        shape,
        position,
        size,
        drill,
        layers,
        net,
        roundrect_ratio,
        testpoint: TestpointKind::None,
    }
}

fn parse_segment(node: &SExpr) -> Option<Segment> {
    let start = parse_xy(node.find("start"))?;
    let end = parse_xy(node.find("end"))?;
    let width = node
        .find("width")
        .and_then(|w| w.items().get(1))
        .and_then(SExpr::as_f64)
        .unwrap_or(0.25);
    let layer = node
        .find("layer")
        .and_then(|l| l.items().get(1))
        .and_then(SExpr::as_atom)
        .unwrap_or("F.Cu")
        .to_string();
    let net = node
        .find("net")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_u32)
        .unwrap_or(0);
    Some(Segment {
        uuid: Uuid::new_v4(),
        start,
        end,
        width,
        layer,
        net,
    })
}

fn parse_via(node: &SExpr) -> Option<Via> {
    let (position, _) = parse_at(node.find("at"));
    let diameter = node
        .find("size")
        .and_then(|s| s.items().get(1))
        .and_then(SExpr::as_f64)
        .unwrap_or(0.6);
    let drill = node
        .find("drill")
        .and_then(|d| d.items().get(1))
        .and_then(SExpr::as_f64)
        .unwrap_or(0.3);
    let layers = node
        .find("layers")
        .map(|l| {
            l.items()
                .iter()
                .skip(1)
                .filter_map(SExpr::as_atom)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_else(|| vec!["F.Cu".to_string(), "B.Cu".to_string()]);
    let net = node
        .find("net")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_u32)
        .unwrap_or(0);
    Some(Via {
        uuid: Uuid::new_v4(),
        position,
        diameter,
        drill,
        layers,
        net,
        via_type: ViaType::Through,
        via_span: None,
        back_drill_depth_um: None,
    })
}

fn parse_zone(node: &SExpr) -> Option<Zone> {
    let net = node
        .find("net")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_u32)
        .unwrap_or(0);
    let net_name = node
        .find("net_name")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_atom)
        .unwrap_or("")
        .to_string();
    let layer = node
        .find("layer")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_atom)
        .unwrap_or("F.Cu")
        .to_string();
    // Prefer KiCad's pre-clipped `(filled_polygon ...)` outline when present
    // so imported copper pours carry clearance cutouts instead of raw
    // board-covering polygons (B9).
    let poly_pts = node
        .find("filled_polygon")
        .or_else(|| node.find("polygon"))
        .and_then(|p| p.find("pts"))?;
    let outline: Vec<Point> = poly_pts
        .find_all("xy")
        .filter_map(|xy| parse_xy(Some(xy)))
        .collect();
    if outline.len() < 3 {
        return None;
    }
    Some(Zone {
        uuid: Uuid::new_v4(),
        net,
        net_name,
        layer,
        outline,
        priority: 0,
        fill_type: "solid".to_string(),
        thermal_relief: true,
        thermal_gap: 0.25,
        thermal_width: 0.25,
        clearance: 0.2,
        min_thickness: 0.2,
    })
}
