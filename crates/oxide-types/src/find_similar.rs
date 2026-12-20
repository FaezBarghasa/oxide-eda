//! Find Similar Objects — Altium `Shift+F` / UX_REFERENCE §11.3.
//!
//! Pure engine over the live `SchematicSheet`: the first selected item is
//! the pivot; every object that matches the pivot's checked properties
//! (object kind, value, footprint, text) is returned as the new
//! selection. Reference designator is deliberately never a match facet —
//! it is unique per symbol, so matching it could only ever return the
//! pivot itself.
//!
//! Honest scope: one sheet only (the active schematic snapshot). The
//! cross-sheet scope from the reference dialog is not implemented because
//! the canvas renders a single sheet at a time.

use crate::schematic::{Aabb, SchematicSheet, SelectedItem, SelectedKind};

/// Which properties of the pivot object must match. Modelled on the
/// "Find Similar Objects" dialog's Match column. `match_kind` is the
/// object class gate (symbols always match symbols, labels always match
/// labels); it additionally separates schematic power ports from
/// components — Altium treats them as distinct object kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimilarityCriteria {
    pub match_kind: bool,
    pub match_value: bool,
    pub match_footprint: bool,
    pub match_text: bool,
}

impl Default for SimilarityCriteria {
    /// Altium's dialog defaults: all property facets checked. The
    /// reference designator is never matched (see module docs).
    fn default() -> Self {
        Self {
            match_kind: true,
            match_value: true,
            match_footprint: true,
            match_text: true,
        }
    }
}

impl SimilarityCriteria {
    /// Kind-only match: every other object of the same class (and for
    /// symbols, the same power-port vs component distinction).
    pub fn kind_only() -> Self {
        Self {
            match_kind: true,
            match_value: false,
            match_footprint: false,
            match_text: false,
        }
    }
}

/// Result of one Find Similar Objects pass: the new selection and the
/// pivot that produced it (so the UI can report "N objects like U3").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimilarMatch {
    pub pivot: SelectedItem,
    pub matches: Vec<SelectedItem>,
}

/// Find every object on `sheet` similar to `pivot` under `criteria`.
/// Returns `None` when the pivot itself is no longer present on the
/// sheet (stale selection), so the caller can leave the selection alone.
pub fn find_similar(
    sheet: &SchematicSheet,
    pivot: SelectedItem,
    criteria: SimilarityCriteria,
) -> Option<SimilarMatch> {
    let matches = match pivot.kind {
        SelectedKind::Symbol | SelectedKind::SymbolRefField | SelectedKind::SymbolValField => {
            let seed = sheet.symbols.iter().find(|s| s.uuid == pivot.uuid)?;
            let mut out = Vec::new();
            for sym in &sheet.symbols {
                if criteria.match_kind && sym.is_power != seed.is_power {
                    continue;
                }
                if criteria.match_value && sym.value != seed.value {
                    continue;
                }
                if criteria.match_footprint && sym.footprint != seed.footprint {
                    continue;
                }
                if pivot.kind == SelectedKind::SymbolRefField && sym.ref_text.is_none() {
                    continue;
                }
                if pivot.kind == SelectedKind::SymbolValField && sym.val_text.is_none() {
                    continue;
                }
                out.push(SelectedItem::new(sym.uuid, pivot.kind));
            }
            out
        }
        SelectedKind::Label => {
            let seed = sheet.labels.iter().find(|l| l.uuid == pivot.uuid)?;
            let mut out = Vec::new();
            for label in &sheet.labels {
                if criteria.match_text && label.text != seed.text {
                    continue;
                }
                if criteria.match_kind && label.label_type != seed.label_type {
                    continue;
                }
                out.push(SelectedItem::new(label.uuid, SelectedKind::Label));
            }
            out
        }
        SelectedKind::TextNote => {
            let seed = sheet.text_notes.iter().find(|t| t.uuid == pivot.uuid)?;
            let mut out = Vec::new();
            for note in &sheet.text_notes {
                if criteria.match_text && note.text != seed.text {
                    continue;
                }
                out.push(SelectedItem::new(note.uuid, SelectedKind::TextNote));
            }
            out
        }
        SelectedKind::Wire => {
            if !sheet.wires.iter().any(|w| w.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .wires
                .iter()
                .map(|w| SelectedItem::new(w.uuid, SelectedKind::Wire))
                .collect()
        }
        SelectedKind::Bus => {
            if !sheet.buses.iter().any(|b| b.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .buses
                .iter()
                .map(|b| SelectedItem::new(b.uuid, SelectedKind::Bus))
                .collect()
        }
        SelectedKind::BusEntry => {
            if !sheet.bus_entries.iter().any(|b| b.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .bus_entries
                .iter()
                .map(|b| SelectedItem::new(b.uuid, SelectedKind::BusEntry))
                .collect()
        }
        SelectedKind::Junction => {
            if !sheet.junctions.iter().any(|j| j.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .junctions
                .iter()
                .map(|j| SelectedItem::new(j.uuid, SelectedKind::Junction))
                .collect()
        }
        SelectedKind::NoConnect => {
            if !sheet.no_connects.iter().any(|n| n.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .no_connects
                .iter()
                .map(|n| SelectedItem::new(n.uuid, SelectedKind::NoConnect))
                .collect()
        }
        SelectedKind::ChildSheet => {
            if !sheet.child_sheets.iter().any(|c| c.uuid == pivot.uuid) {
                return None;
            }
            sheet
                .child_sheets
                .iter()
                .map(|c| SelectedItem::new(c.uuid, SelectedKind::ChildSheet))
                .collect()
        }
        SelectedKind::SheetPin => {
            let mut out = Vec::new();
            let mut found = false;
            for child in &sheet.child_sheets {
                for pin in &child.pins {
                    if pin.uuid == pivot.uuid {
                        found = true;
                    }
                    out.push(SelectedItem::new(pin.uuid, SelectedKind::SheetPin));
                }
            }
            if !found {
                return None;
            }
            out
        }
        SelectedKind::Drawing => {
            let uuid_of = |d: &crate::schematic::SchDrawing| match d {
                crate::schematic::SchDrawing::Line { uuid, .. }
                | crate::schematic::SchDrawing::Rect { uuid, .. }
                | crate::schematic::SchDrawing::Circle { uuid, .. }
                | crate::schematic::SchDrawing::Arc { uuid, .. }
                | crate::schematic::SchDrawing::Polyline { uuid, .. } => *uuid,
            };
            if !sheet.drawings.iter().any(|d| uuid_of(d) == pivot.uuid) {
                return None;
            }
            sheet
                .drawings
                .iter()
                .map(|d| SelectedItem::new(uuid_of(d), SelectedKind::Drawing))
                .collect()
        }
    };
    Some(SimilarMatch { pivot, matches })
}

/// Bounding box covering every matched item, so the caller can zoom to
/// the result set. `None` when the result is empty or has no geometry.
pub fn matches_aabb(sheet: &SchematicSheet, items: &[SelectedItem]) -> Option<Aabb> {
    let mut acc: Option<Aabb> = None;
    for item in items {
        let bounds = item_bounds(sheet, item)?;
        acc = Some(match acc {
            None => bounds,
            Some(a) => Aabb::new(
                a.min_x.min(bounds.min_x),
                a.min_y.min(bounds.min_y),
                a.max_x.max(bounds.max_x),
                a.max_y.max(bounds.max_y),
            ),
        });
    }
    acc
}

fn item_bounds(sheet: &SchematicSheet, item: &SelectedItem) -> Option<Aabb> {
    let point = |p: crate::schematic::Point| Aabb::new(p.x, p.y, p.x, p.y);
    match item.kind {
        SelectedKind::Symbol | SelectedKind::SymbolRefField | SelectedKind::SymbolValField => sheet
            .symbols
            .iter()
            .find(|s| s.uuid == item.uuid)
            .map(|s| point(s.position)),
        SelectedKind::Wire => sheet
            .wires
            .iter()
            .find(|w| w.uuid == item.uuid)
            .map(|w| Aabb::new(w.start.x, w.start.y, w.end.x, w.end.y)),
        SelectedKind::Bus => sheet
            .buses
            .iter()
            .find(|b| b.uuid == item.uuid)
            .map(|b| Aabb::new(b.start.x, b.start.y, b.end.x, b.end.y)),
        SelectedKind::BusEntry => sheet
            .bus_entries
            .iter()
            .find(|b| b.uuid == item.uuid)
            .map(|b| Aabb::new(b.position.x, b.position.y, b.position.x, b.position.y)),
        SelectedKind::Junction => sheet
            .junctions
            .iter()
            .find(|j| j.uuid == item.uuid)
            .map(|j| point(j.position)),
        SelectedKind::NoConnect => sheet
            .no_connects
            .iter()
            .find(|n| n.uuid == item.uuid)
            .map(|n| point(n.position)),
        SelectedKind::Label => sheet
            .labels
            .iter()
            .find(|l| l.uuid == item.uuid)
            .map(|l| point(l.position)),
        SelectedKind::TextNote => sheet
            .text_notes
            .iter()
            .find(|t| t.uuid == item.uuid)
            .map(|t| point(t.position)),
        SelectedKind::ChildSheet => sheet
            .child_sheets
            .iter()
            .find(|c| c.uuid == item.uuid)
            .map(|c| Aabb::new(c.position.x, c.position.y, c.position.x, c.position.y)),
        SelectedKind::SheetPin => sheet
            .child_sheets
            .iter()
            .flat_map(|c| c.pins.iter())
            .find(|p| p.uuid == item.uuid)
            .map(|p| point(p.position)),
        SelectedKind::Drawing => sheet.drawings.iter().find_map(|d| match d {
            crate::schematic::SchDrawing::Line {
                uuid, start, end, ..
            } if *uuid == item.uuid => Some(Aabb::new(start.x, start.y, end.x, end.y)),
            crate::schematic::SchDrawing::Rect {
                uuid, start, end, ..
            } if *uuid == item.uuid => Some(Aabb::new(start.x, start.y, end.x, end.y)),
            crate::schematic::SchDrawing::Circle {
                uuid,
                center,
                radius,
                ..
            } if *uuid == item.uuid => Some(Aabb::new(
                center.x - radius,
                center.y - radius,
                center.x + radius,
                center.y + radius,
            )),
            crate::schematic::SchDrawing::Arc {
                uuid,
                start,
                mid,
                end,
                ..
            } if *uuid == item.uuid => Some(Aabb::new(
                start.x.min(mid.x).min(end.x),
                start.y.min(mid.y).min(end.y),
                start.x.max(mid.x).max(end.x),
                start.y.max(mid.y).max(end.y),
            )),
            crate::schematic::SchDrawing::Polyline { uuid, points, .. } if *uuid == item.uuid => {
                points.iter().map(|p| (p.x, p.y)).fold(None, |acc, p| {
                    Some(match acc {
                        None => Aabb::new(p.0, p.1, p.0, p.1),
                        Some(a) => Aabb::new(
                            a.min_x.min(p.0),
                            a.min_y.min(p.1),
                            a.max_x.max(p.0),
                            a.max_y.max(p.1),
                        ),
                    })
                })
            }
            _ => None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schematic::{Label, LabelType, Point, Symbol};
    use std::collections::HashMap;
    use uuid::Uuid;

    fn sym(reference: &str, value: &str, footprint: &str, is_power: bool) -> Symbol {
        Symbol {
            uuid: Uuid::new_v4(),
            lib_id: "Device:R".to_string(),
            reference: reference.to_string(),
            value: value.to_string(),
            footprint: footprint.to_string(),
            datasheet: String::new(),
            position: Point::new(10.0, 10.0),
            rotation: 0.0,
            mirror_x: false,
            mirror_y: false,
            unit: 1,
            is_power,
            ref_text: None,
            val_text: None,
            fields_autoplaced: false,
            fields_user_placed: false,
            dnp: false,
            in_bom: true,
            on_board: true,
            exclude_from_sim: false,
            locked: false,
            fields: HashMap::new(),
            custom_properties: Vec::new(),
            pin_uuids: HashMap::new(),
            instances: Vec::new(),
            library_id: None,
            row_id: None,
            library_version: String::new(),
        }
    }

    fn label(text: &str, label_type: LabelType) -> Label {
        Label {
            uuid: Uuid::new_v4(),
            text: text.to_string(),
            position: Point::new(5.0, 5.0),
            rotation: 0.0,
            label_type,
            shape: String::new(),
            font_size: 1.27,
            justify: crate::schematic::HAlign::Left,
            justify_v: crate::schematic::VAlign::Bottom,
        }
    }

    fn sheet(symbols: Vec<Symbol>, labels: Vec<Label>) -> SchematicSheet {
        SchematicSheet {
            uuid: Uuid::new_v4(),
            version: 1,
            generator: "oxide".to_string(),
            generator_version: "1".to_string(),
            paper_size: "A4".to_string(),
            root_sheet_page: "1".to_string(),
            symbols,
            wires: Vec::new(),
            junctions: Vec::new(),
            labels,
            child_sheets: Vec::new(),
            no_connects: Vec::new(),
            text_notes: Vec::new(),
            buses: Vec::new(),
            bus_entries: Vec::new(),
            drawings: Vec::new(),
            no_erc_directives: Vec::new(),
            title_block: HashMap::new(),
            lib_symbols: HashMap::new(),
        }
    }

    #[test]
    fn find_similar_matches_same_value_and_footprint() {
        let r1 = sym("R1", "10k", "0603", false);
        let r2 = sym("R2", "10k", "0603", false);
        let r3 = sym("R3", "22k", "0603", false);
        let r4 = sym("R4", "10k", "0805", false);
        let p1 = sym("P1", "10k", "0603", true);
        let s = sheet(
            vec![r1.clone(), r2.clone(), r3.clone(), r4.clone(), p1.clone()],
            vec![],
        );

        let result = find_similar(
            &s,
            SelectedItem::new(r1.uuid, SelectedKind::Symbol),
            SimilarityCriteria::default(),
        )
        .expect("pivot exists");
        let uuids: Vec<Uuid> = result.matches.iter().map(|m| m.uuid).collect();
        assert_eq!(
            uuids,
            vec![r1.uuid, r2.uuid],
            "only the identical resistors match"
        );
        assert_eq!(result.pivot.uuid, r1.uuid);
    }

    #[test]
    fn find_similar_kind_only_returns_all_components_not_power() {
        let r1 = sym("R1", "10k", "0603", false);
        let r2 = sym("R2", "22k", "0805", false);
        let p1 = sym("P1", "+5V", "", true);
        let s = sheet(vec![r1.clone(), r2.clone(), p1.clone()], vec![]);

        let result = find_similar(
            &s,
            SelectedItem::new(r1.uuid, SelectedKind::Symbol),
            SimilarityCriteria::kind_only(),
        )
        .unwrap();
        let uuids: Vec<Uuid> = result.matches.iter().map(|m| m.uuid).collect();
        assert_eq!(
            uuids,
            vec![r1.uuid, r2.uuid],
            "power ports are a different kind"
        );
    }

    #[test]
    fn find_similar_labels_matches_text() {
        let a = label("GND", LabelType::Net);
        let b = label("GND", LabelType::Global);
        let c = label("VCC", LabelType::Net);
        let s = sheet(vec![], vec![a.clone(), b.clone(), c.clone()]);
        let result = find_similar(
            &s,
            SelectedItem::new(a.uuid, SelectedKind::Label),
            SimilarityCriteria::default(),
        )
        .unwrap();
        let uuids: Vec<Uuid> = result.matches.iter().map(|m| m.uuid).collect();
        assert_eq!(
            uuids,
            vec![a.uuid],
            "same text but different label type is not a match"
        );
        let relaxed = SimilarityCriteria {
            match_kind: false,
            ..SimilarityCriteria::default()
        };
        let result =
            find_similar(&s, SelectedItem::new(a.uuid, SelectedKind::Label), relaxed).unwrap();
        assert_eq!(
            result.matches.len(),
            2,
            "relaxed kind matches both GND labels"
        );
    }

    #[test]
    fn find_similar_stale_pivot_returns_none() {
        let s = sheet(vec![], vec![]);
        assert!(
            find_similar(
                &s,
                SelectedItem::new(Uuid::new_v4(), SelectedKind::Symbol),
                SimilarityCriteria::default(),
            )
            .is_none()
        );
    }

    #[test]
    fn matches_aabb_spans_the_result() {
        let r1 = sym("R1", "10k", "0603", false);
        let r2 = sym("R2", "10k", "0603", false);
        let s = sheet(vec![r1.clone(), r2.clone()], vec![]);
        let items = vec![
            SelectedItem::new(r1.uuid, SelectedKind::Symbol),
            SelectedItem::new(r2.uuid, SelectedKind::Symbol),
        ];
        let bbox = matches_aabb(&s, &items).expect("geometry exists");
        assert_eq!(
            (bbox.min_x, bbox.min_y, bbox.max_x, bbox.max_y),
            (10.0, 10.0, 10.0, 10.0)
        );
    }
}
