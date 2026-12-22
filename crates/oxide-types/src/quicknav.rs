//! QuickNav — per-object-class navigation (H2H-PLAN J3, Altium QuickNav parity).
//!
//! Altium's QuickNav is an A-Z reference of every design object class;
//! Oxide's QuickNav panel turns that into *navigation*: one section per
//! object class of the active document, each listing its instances, and
//! clicking an instance selects it in the canvas.
//!
//! The class derivation lives here (not in the panel) because three
//! surfaces read the same list — the GUI panel (`oxide-app`), the MCP
//! `quicknav` tool (`oxide-ai`), and the `oxide-cli quicknav` op — and
//! one spec feeding N surfaces is the G5 rule. `SchematicSheet` and
//! `PcbBoard` both live in this crate, so the derivation has no upward
//! dependency.
//!
//! Honest scope: only **uuid-bearing, selectable** object classes are
//! listed. `BoardGraphic` (regions/keepouts/arcs) carries no uuid, so
//! graphics are not navigable yet; board `texts` have no
//! `SelectedPcbKind`, so they are listed by neither surface.

use crate::pcb::PcbBoard;
use crate::schematic::SchematicSheet;
use uuid::Uuid;

/// One navigable instance inside a QuickNav class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickNavItem {
    /// The object's uuid — the selection key the canvas/engine reads.
    pub uuid: Uuid,
    /// Human-readable row label (reference designator, net name, …).
    pub label: String,
}

/// One object class with its instances, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickNavClass {
    /// Stable class key the select handler maps back to a
    /// `SelectedKind` / `SelectedPcbKind`.
    pub key: &'static str,
    /// Human-readable class label ("Components", "Tracks", …).
    pub label: &'static str,
    /// Instances of this class, in document order.
    pub instances: Vec<QuickNavItem>,
}

/// The schematic class keys, in Altium's schematic QuickNav order.
const SCHEMATIC_CLASSES: &[(&str, &str)] = &[
    ("symbol", "Components"),
    ("wire", "Wires"),
    ("bus", "Buses"),
    ("bus_entry", "Bus Entries"),
    ("junction", "Junctions"),
    ("no_connect", "No-DC"),
    ("label", "Net Labels"),
    ("text_note", "Text Notes"),
    ("child_sheet", "Sheet Symbols"),
    ("drawing", "Drawings"),
];

/// The PCB class keys, in Altium's PCB QuickNav order.
const PCB_CLASSES: &[(&str, &str)] = &[
    ("footprint", "Components"),
    ("pad", "Pads"),
    ("segment", "Tracks"),
    ("via", "Vias"),
    ("zone", "Polygon Pours"),
];

/// Build the QuickNav class list for the active document.
///
/// Schematic wins when both are present (the schematic is the source of
/// truth the PCB is generated from); when only a PCB is open, the PCB
/// classes are listed. Empty when neither is open.
pub fn build_classes(
    sheet: Option<&SchematicSheet>,
    board: Option<&PcbBoard>,
) -> Vec<QuickNavClass> {
    if let Some(sheet) = sheet {
        let mut classes = Vec::with_capacity(SCHEMATIC_CLASSES.len());
        for (key, label) in SCHEMATIC_CLASSES {
            let instances = sheet_instances(sheet, key);
            classes.push(QuickNavClass {
                key,
                label,
                instances,
            });
        }
        return classes;
    }
    if let Some(board) = board {
        let mut classes = Vec::with_capacity(PCB_CLASSES.len());
        for (key, label) in PCB_CLASSES {
            let instances = board_instances(board, key);
            classes.push(QuickNavClass {
                key,
                label,
                instances,
            });
        }
        return classes;
    }
    Vec::new()
}

fn short_uuid(uuid: Uuid) -> String {
    uuid.as_hyphenated().to_string()[..8].to_string()
}

fn sheet_instances(sheet: &SchematicSheet, key: &str) -> Vec<QuickNavItem> {
    let item = |uuid: Uuid, label: String| QuickNavItem { uuid, label };
    match key {
        "symbol" => sheet
            .symbols
            .iter()
            .map(|s| item(s.uuid, s.reference.clone()))
            .collect(),
        "wire" => sheet
            .wires
            .iter()
            .map(|w| item(w.uuid, format!("Wire {}", short_uuid(w.uuid))))
            .collect(),
        "bus" => sheet
            .buses
            .iter()
            .map(|b| item(b.uuid, format!("Bus {}", short_uuid(b.uuid))))
            .collect(),
        "bus_entry" => sheet
            .bus_entries
            .iter()
            .map(|b| item(b.uuid, format!("Bus entry {}", short_uuid(b.uuid))))
            .collect(),
        "junction" => sheet
            .junctions
            .iter()
            .map(|j| item(j.uuid, format!("Junction {}", short_uuid(j.uuid))))
            .collect(),
        "no_connect" => sheet
            .no_connects
            .iter()
            .map(|n| item(n.uuid, format!("No-DC {}", short_uuid(n.uuid))))
            .collect(),
        "label" => sheet
            .labels
            .iter()
            .map(|l| item(l.uuid, l.text.clone()))
            .collect(),
        "text_note" => sheet
            .text_notes
            .iter()
            .map(|t| {
                let first_line = t.text.lines().next().unwrap_or("").to_string();
                item(t.uuid, first_line)
            })
            .collect(),
        "child_sheet" => sheet
            .child_sheets
            .iter()
            .map(|c| item(c.uuid, c.name.clone()))
            .collect(),
        "drawing" => sheet
            .drawings
            .iter()
            .map(|d| {
                let (uuid, kind) = match d {
                    crate::schematic::SchDrawing::Line { uuid, .. } => (*uuid, "Line"),
                    crate::schematic::SchDrawing::Rect { uuid, .. } => (*uuid, "Rect"),
                    crate::schematic::SchDrawing::Circle { uuid, .. } => (*uuid, "Circle"),
                    crate::schematic::SchDrawing::Arc { uuid, .. } => (*uuid, "Arc"),
                    crate::schematic::SchDrawing::Polyline { uuid, .. } => (*uuid, "Polyline"),
                };
                item(uuid, format!("{kind} {}", short_uuid(uuid)))
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn board_instances(board: &PcbBoard, key: &str) -> Vec<QuickNavItem> {
    let item = |uuid: Uuid, label: String| QuickNavItem { uuid, label };
    let net_name = |net: u32| -> String {
        board
            .nets
            .iter()
            .find(|n| n.number == net)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| format!("#{net}"))
    };
    match key {
        "footprint" => board
            .footprints
            .iter()
            .map(|f| item(f.uuid, f.reference.clone()))
            .collect(),
        "pad" => board
            .footprints
            .iter()
            .flat_map(|f| {
                f.pads
                    .iter()
                    .map(move |p| item(p.uuid, format!("{}.{}", f.reference, p.number)))
            })
            .collect(),
        "segment" => board
            .segments
            .iter()
            .map(|s| item(s.uuid, format!("Track ({})", net_name(s.net))))
            .collect(),
        "via" => board
            .vias
            .iter()
            .map(|v| item(v.uuid, format!("Via ({})", net_name(v.net))))
            .collect(),
        "zone" => board
            .zones
            .iter()
            .map(|z| {
                let label = if z.net_name.is_empty() {
                    format!("Zone ({})", net_name(z.net))
                } else {
                    z.net_name.clone()
                };
                item(z.uuid, label)
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcb::{Footprint, Pad, PadNet, PadShape, PadType, Segment, Via, Zone};
    use crate::schematic::{Point, Symbol};

    fn symbol(reference: &str) -> Symbol {
        Symbol {
            uuid: Uuid::new_v4(),
            lib_id: "Device:R".into(),
            reference: reference.into(),
            value: "10k".into(),
            footprint: "0603".into(),
            datasheet: String::new(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            mirror_x: false,
            mirror_y: false,
            unit: 1,
            is_power: false,
            ref_text: None,
            val_text: None,
            fields_autoplaced: false,
            fields_user_placed: false,
            dnp: false,
            in_bom: true,
            on_board: true,
            exclude_from_sim: false,
            locked: false,
            fields: std::collections::HashMap::new(),
            custom_properties: Vec::new(),
            pin_uuids: std::collections::HashMap::new(),
            instances: Vec::new(),
            library_id: None,
            row_id: None,
            library_version: String::new(),
        }
    }

    #[test]
    fn empty_when_no_document() {
        assert!(build_classes(None, None).is_empty());
    }

    #[test]
    fn schematic_wins_over_pcb() {
        let sym = symbol("R1");
        let sym_uuid = sym.uuid;
        let sheet = SchematicSheet {
            uuid: Uuid::new_v4(),
            version: 1,
            generator: "oxide-test".into(),
            generator_version: "0.0.0".into(),
            paper_size: "A4".into(),
            root_sheet_page: "1".into(),
            symbols: vec![sym],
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
            title_block: std::collections::HashMap::new(),
            lib_symbols: std::collections::HashMap::new(),
        };
        let board = PcbBoard::default();
        let classes = build_classes(Some(&sheet), Some(&board));
        assert_eq!(classes[0].key, "symbol");
        assert_eq!(classes[0].instances.len(), 1);
        assert_eq!(classes[0].instances[0].uuid, sym_uuid);
        assert_eq!(classes[0].instances[0].label, "R1");
    }

    #[test]
    fn pcb_classes_list_footprints_pads_tracks_vias_zones() {
        let fp_uuid = Uuid::new_v4();
        let pad_uuid = Uuid::new_v4();
        let board = PcbBoard {
            nets: vec![crate::pcb::NetDef {
                number: 1,
                name: "GND".into(),
            }],
            footprints: vec![Footprint {
                uuid: fp_uuid,
                reference: "R1".into(),
                pads: vec![Pad {
                    uuid: pad_uuid,
                    number: "1".into(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(0.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".into()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".into(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: crate::pcb::TestpointKind::None,
                }],
                ..Footprint::default()
            }],
            segments: vec![Segment {
                uuid: Uuid::new_v4(),
                start: Point::new(0.0, 0.0),
                end: Point::new(1.0, 0.0),
                width: 0.2,
                layer: "TopCopper".into(),
                net: 1,
            }],
            vias: vec![Via {
                uuid: Uuid::new_v4(),
                position: Point::new(1.0, 0.0),
                diameter: 0.6,
                drill: 0.3,
                layers: vec!["TopCopper".into(), "BottomCopper".into()],
                net: 1,
                via_type: crate::pcb::ViaType::default(),
                via_span: None,
                back_drill_depth_um: None,
            }],
            zones: vec![Zone {
                uuid: Uuid::new_v4(),
                net: 1,
                net_name: "GND".into(),
                layer: "TopCopper".into(),
                outline: vec![Point::new(0.0, 0.0), Point::new(1.0, 0.0)],
                priority: 0,
                fill_type: "solid".into(),
                thermal_relief: true,
                thermal_gap: 0.25,
                thermal_width: 0.5,
                clearance: 0.2,
                min_thickness: 0.1,
            }],
            ..PcbBoard::default()
        };
        let classes = build_classes(None, Some(&board));
        let keys: Vec<&str> = classes.iter().map(|c| c.key).collect();
        assert_eq!(keys, vec!["footprint", "pad", "segment", "via", "zone"]);
        assert_eq!(classes[0].instances[0].label, "R1");
        assert_eq!(classes[1].instances[0].label, "R1.1");
        assert_eq!(classes[2].instances[0].label, "Track (GND)");
        assert_eq!(classes[3].instances[0].label, "Via (GND)");
        assert_eq!(classes[4].instances[0].label, "GND");
    }
}
