//! Altium-parity PCB Filter, PCB List, Polygon Pour Manager, and Hole Size
//! Editor state/query engines. Pure, headless-testable (zero `iced` coupling)
//! so UI views, CLI commands, and unit tests share one canonical implementation.

use std::collections::BTreeMap;

use oxide_types::pcb::{PadType, PcbBoard};

/// One unified object row for the **PCB List** bulk-edit spreadsheet and
/// **PCB Filter** query engine.
#[derive(Debug, Clone, PartialEq)]
pub struct PcbListRow {
    pub object_kind: &'static str,
    pub id: String,
    pub name: String,
    pub layer: String,
    pub net: u32,
    pub net_name: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub size_mm: f64,
    pub selected: bool,
}

/// Build the complete PCB List table from a live [`PcbBoard`].
pub fn build_pcb_list(board: &PcbBoard) -> Vec<PcbListRow> {
    let net_map: BTreeMap<u32, &str> = board
        .nets
        .iter()
        .map(|n| (n.number, n.name.as_str()))
        .collect();
    let net_name = |id: u32| -> String { net_map.get(&id).copied().unwrap_or("").to_string() };

    let mut rows = Vec::new();
    for fp in &board.footprints {
        rows.push(PcbListRow {
            object_kind: "Component",
            id: fp.uuid.to_string(),
            name: fp.reference.clone(),
            layer: fp.layer.clone(),
            net: 0,
            net_name: String::new(),
            x_mm: fp.position.x,
            y_mm: fp.position.y,
            size_mm: fp.pads.len() as f64,
            selected: false,
        });
        for pad in &fp.pads {
            let (pad_net, pad_net_name) = match &pad.net {
                Some(pn) => (pn.number, pn.name.clone()),
                None => (0, String::new()),
            };
            rows.push(PcbListRow {
                object_kind: "Pad",
                id: format!("{}:{}", fp.reference, pad.number),
                name: format!("{}-{}", fp.reference, pad.number),
                layer: pad.layers.first().cloned().unwrap_or_else(|| fp.layer.clone()),
                net: pad_net,
                net_name: if pad_net_name.is_empty() {
                    net_name(pad_net)
                } else {
                    pad_net_name
                },
                x_mm: fp.position.x + pad.position.x,
                y_mm: fp.position.y + pad.position.y,
                size_mm: pad.size.x.max(pad.size.y),
                selected: false,
            });
        }
    }
    for seg in &board.segments {
        rows.push(PcbListRow {
            object_kind: "Track",
            id: seg.uuid.to_string(),
            name: "Track".into(),
            layer: seg.layer.clone(),
            net: seg.net,
            net_name: net_name(seg.net),
            x_mm: (seg.start.x + seg.end.x) * 0.5,
            y_mm: (seg.start.y + seg.end.y) * 0.5,
            size_mm: seg.width,
            selected: false,
        });
    }
    for via in &board.vias {
        rows.push(PcbListRow {
            object_kind: "Via",
            id: via.uuid.to_string(),
            name: "Via".into(),
            layer: via.layers.join("-"),
            net: via.net,
            net_name: net_name(via.net),
            x_mm: via.position.x,
            y_mm: via.position.y,
            size_mm: via.diameter,
            selected: false,
        });
    }
    for (idx, zone) in board.zones.iter().enumerate() {
        rows.push(PcbListRow {
            object_kind: "Zone",
            id: format!("zone_{idx}"),
            name: if zone.net_name.is_empty() {
                format!("Poly_{idx}")
            } else {
                format!("{}_{idx}", zone.net_name)
            },
            layer: zone.layer.clone(),
            net: zone.net,
            net_name: net_name(zone.net),
            x_mm: 0.0,
            y_mm: 0.0,
            size_mm: zone.clearance,
            selected: false,
        });
    }
    rows
}

fn eval_atom(expr: &str, row: &PcbListRow) -> bool {
    let e = expr.trim();
    if let Some(rest) = e.strip_prefix("InNet(").and_then(|s| s.strip_suffix(')')) {
        let target = rest.trim().trim_matches('\'').trim_matches('"');
        return row.net_name.eq_ignore_ascii_case(target);
    }
    if let Some(rest) = e.strip_prefix("OnLayer(").and_then(|s| s.strip_suffix(')')) {
        let target = rest.trim().trim_matches('\'').trim_matches('"');
        return row.layer.to_ascii_lowercase().contains(&target.to_ascii_lowercase());
    }
    match e.to_ascii_lowercase().as_str() {
        "ispad" => row.object_kind == "Pad",
        "isvia" => row.object_kind == "Via",
        "istrack" => row.object_kind == "Track",
        "iszone" | "ispolygon" => row.object_kind == "Zone",
        "iscomponent" => row.object_kind == "Component",
        _ => {
            if let Some(v) = e.strip_prefix("Width>=") {
                v.trim().parse::<f64>().is_ok_and(|min| row.size_mm >= min)
            } else {
                let q = e.to_ascii_lowercase();
                row.name.to_ascii_lowercase().contains(&q)
                    || row.net_name.to_ascii_lowercase().contains(&q)
                    || row.layer.to_ascii_lowercase().contains(&q)
            }
        }
    }
}

/// Evaluate an Altium-style PCB Filter query (`AND`, `OR`, `NOT`, `InNet(...)`,
/// `OnLayer(...)`, `IsPad`, `IsVia`, `IsTrack`, `IsPolygon`, `IsComponent`, `Width>=`).
pub fn apply_pcb_filter<'a>(rows: &'a [PcbListRow], query: &str) -> Vec<&'a PcbListRow> {
    let q = query.trim();
    if q.is_empty() {
        return rows.iter().collect();
    }
    rows.iter()
        .filter(|row| {
            q.split(" OR ").any(|or_clause| {
                or_clause.split(" AND ").all(|term| {
                    let t = term.trim();
                    if let Some(inner) = t.strip_prefix("NOT ") {
                        !eval_atom(inner, row)
                    } else {
                        eval_atom(t, row)
                    }
                })
            })
        })
        .collect()
}

/// One row in the **Polygons Mode / Polygon Pour Manager**.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonManagerEntry {
    pub index: usize,
    pub name: String,
    pub layer: String,
    pub net: u32,
    pub pour_order: usize,
    pub shelved: bool,
    pub clearance_mm: f64,
}

pub fn build_polygon_manager(board: &PcbBoard) -> Vec<PolygonManagerEntry> {
    board
        .zones
        .iter()
        .enumerate()
        .map(|(i, z)| PolygonManagerEntry {
            index: i,
            name: if z.net_name.is_empty() {
                format!("Poly_{i}")
            } else {
                format!("{}_{i}", z.net_name)
            },
            layer: z.layer.clone(),
            net: z.net,
            pour_order: i,
            shelved: false,
            clearance_mm: z.clearance,
        })
        .collect()
}

/// One grouped row in the **Hole Size Editor**.
#[derive(Debug, Clone, PartialEq)]
pub struct HoleSizeRow {
    pub diameter_nm: i64,
    pub diameter_mm: f64,
    pub plated: bool,
    pub count: usize,
}

/// Group all drilled pads & vias (ignoring `< 0.05 mm` stub markers) by `(diameter_nm, plated)`.
pub fn build_hole_size_table(board: &PcbBoard) -> Vec<HoleSizeRow> {
    let mut map: BTreeMap<(i64, bool), usize> = BTreeMap::new();
    for fp in &board.footprints {
        for pad in &fp.pads {
            if let Some(drill) = &pad.drill
                && drill.diameter >= 0.05
            {
                let plated = pad.pad_type != PadType::NpThru;
                let nm = (drill.diameter * 1_000_000.0).round() as i64;
                *map.entry((nm, plated)).or_insert(0) += 1;
            }
        }
    }
    for via in &board.vias {
        if via.drill >= 0.05 {
            let nm = (via.drill * 1_000_000.0).round() as i64;
            *map.entry((nm, true)).or_insert(0) += 1;
        }
    }
    map.into_iter()
        .map(|((nm, plated), count)| HoleSizeRow {
            diameter_nm: nm,
            diameter_mm: nm as f64 / 1_000_000.0,
            plated,
            count,
        })
        .collect()
}

/// Bulk-resize every pad/via drill matching `(old_diameter_mm, plated)` to `new_diameter_mm`.
/// Returns the total number of updated holes.
pub fn resize_hole_group(
    board: &mut PcbBoard,
    old_diameter_mm: f64,
    plated: bool,
    new_diameter_mm: f64,
) -> usize {
    if new_diameter_mm < 0.05 {
        return 0;
    }
    let target_nm = (old_diameter_mm * 1_000_000.0).round() as i64;
    let mut updated = 0usize;
    for fp in &mut board.footprints {
        for pad in &mut fp.pads {
            let pad_plated = pad.pad_type != PadType::NpThru;
            if pad_plated == plated
                && let Some(drill) = pad.drill.as_mut()
                && (drill.diameter * 1_000_000.0).round() as i64 == target_nm
            {
                drill.diameter = new_diameter_mm;
                updated += 1;
            }
        }
    }
    if plated {
        for via in &mut board.vias {
            if (via.drill * 1_000_000.0).round() as i64 == target_nm {
                via.drill = new_diameter_mm;
                updated += 1;
            }
        }
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{DrillDef, Footprint, NetDef, Pad, Point, Segment, Via, Zone};

    fn sample_board() -> PcbBoard {
        let mut board = PcbBoard::default();
        board.nets.push(NetDef {
            number: 1,
            name: "GND".into(),
        });
        board.nets.push(NetDef {
            number: 2,
            name: "VCC".into(),
        });
        board.footprints.push(Footprint {
            reference: "U1".into(),
            layer: "F.Cu".into(),
            pads: vec![Pad {
                number: "1".into(),
                net: Some(oxide_types::pcb::PadNet {
                    number: 1,
                    name: "GND".into(),
                }),
                pad_type: PadType::Thru,
                size: Point { x: 1.6, y: 1.6 },
                drill: Some(DrillDef {
                    diameter: 0.8,
                    shape: "circle".into(),
                }),
                ..Default::default()
            }],
            ..Default::default()
        });
        board.segments.push(Segment {
            layer: "F.Cu".into(),
            width: 0.4,
            net: 1,
            ..Default::default()
        });
        board.vias.push(Via {
            diameter: 0.6,
            drill: 0.3,
            net: 1,
            layers: vec!["F.Cu".into(), "B.Cu".into()],
            ..Default::default()
        });
        board.zones.push(Zone {
            uuid: uuid::Uuid::nil(),
            net: 1,
            net_name: "GND_POUR".into(),
            layer: "B.Cu".into(),
            outline: Vec::new(),
            priority: 0,
            fill_type: "solid".into(),
            thermal_relief: true,
            thermal_gap: 0.25,
            thermal_width: 0.3,
            clearance: 0.25,
            min_thickness: 0.2,
        });
        board
    }

    #[test]
    fn pcb_filter_and_list_query_all_object_kinds() {
        let board = sample_board();
        let rows = build_pcb_list(&board);
        assert_eq!(rows.len(), 5);
        assert_eq!(
            apply_pcb_filter(&rows, "InNet('GND') AND IsTrack").len(),
            1
        );
        assert_eq!(apply_pcb_filter(&rows, "IsVia OR IsPolygon").len(), 2);
        assert_eq!(apply_pcb_filter(&rows, "OnLayer('B.Cu')").len(), 2);
        assert_eq!(
            apply_pcb_filter(&rows, "IsTrack AND NOT Width>=0.5").len(),
            1
        );
    }

    #[test]
    fn polygon_manager_and_hole_size_editor_bulk_resize() {
        let mut board = sample_board();
        let polys = build_polygon_manager(&board);
        assert_eq!(polys.len(), 1);
        assert_eq!(polys[0].name, "GND_POUR_0");

        let holes = build_hole_size_table(&board);
        assert_eq!(holes.len(), 2);
        let changed = resize_hole_group(&mut board, 0.8, true, 1.0);
        assert_eq!(changed, 1);
        let holes_after = build_hole_size_table(&board);
        assert!(holes_after.iter().any(|h| (h.diameter_mm - 1.0).abs() < 1e-6));
    }
}
