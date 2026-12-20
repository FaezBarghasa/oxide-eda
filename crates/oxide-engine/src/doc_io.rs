//! E2 — `.docsch` (token-oriented) schematic interchange subset.
//!
//! Maps the agent-editable core of a [`SchematicSheet`] onto the `.doc*`
//! grammar: symbols → `@P`, placements → `@L`, wires → `@T` paths,
//! labels → `@N` rows. Rich fields with no `.doc*` analogue (junction
//! minting flags, bus entries, child-sheet pins, text-note styling) are
//! **not** carried — this is an interchange subset, and the canonical
//! save remains `.snxsch`. Honest floor, per plan Part E.

use oxide_doc::{DocDocument, Row, Section, SectionHeader};
use oxide_types::schematic::{Point, SchematicSheet, Symbol, Wire};

fn section(tag: char, columns: &[&str], rows: Vec<Row>) -> Section {
    Section {
        header: SectionHeader {
            tag,
            row_count: Some(rows.len()),
            columns: columns.iter().map(|s| s.to_string()).collect(),
            continuation: false,
        },
        rows,
    }
}

/// Convert a sheet to the `.doc*` interchange document.
pub fn sheet_to_doc(sheet: &SchematicSheet) -> DocDocument {
    let mut doc = DocDocument::default();
    doc.header.fields = vec![
        ("name".into(), "schematic".into()),
        ("unit".into(), "mm".into()),
    ];
    let parts: Vec<Row> = sheet
        .symbols
        .iter()
        .map(|s| Row {
            cells: vec![
                s.reference.clone(),
                s.lib_id.clone(),
                s.value.clone(),
                s.footprint.clone(),
            ],
        })
        .collect();
    doc.sections
        .push(section('P', &["id", "type", "val", "pkg"], parts));

    let nets: Vec<Row> = sheet
        .labels
        .iter()
        .map(|l| Row {
            cells: vec![l.text.clone(), "-".into(), "signal".into()],
        })
        .collect();
    if !nets.is_empty() {
        doc.sections
            .push(section('N', &["net", "pins", "class"], nets));
    }

    let layout: Vec<Row> = sheet
        .symbols
        .iter()
        .map(|s| Row {
            cells: vec![
                s.reference.clone(),
                format!("{}", s.position.x),
                format!("{}", s.position.y),
                format!("{}", s.rotation),
            ],
        })
        .collect();
    doc.sections
        .push(section('L', &["id", "x", "y", "rot"], layout));

    let traces: Vec<Row> = sheet
        .wires
        .iter()
        .map(|w| Row {
            cells: vec![
                "-".into(),
                "0".into(),
                format!("{},{} {},{}", w.start.x, w.start.y, w.end.x, w.end.y),
            ],
        })
        .collect();
    if !traces.is_empty() {
        doc.sections
            .push(section('T', &["net", "w", "path"], traces));
    }
    doc
}

/// Convert a `.doc*` interchange document back to a sheet (subset).
pub fn doc_to_sheet(doc: &DocDocument) -> SchematicSheet {
    let mut sheet = SchematicSheet {
        uuid: uuid::Uuid::new_v4(),
        version: 0,
        generator: String::new(),
        generator_version: String::new(),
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
    let mut placements: std::collections::HashMap<String, (f64, f64, f64)> =
        std::collections::HashMap::new();
    for sec in &doc.sections {
        if sec.header.tag == 'L' {
            for row in &sec.rows {
                if row.cells.len() >= 4 {
                    let x = row.cells[1].parse().unwrap_or(0.0);
                    let y = row.cells[2].parse().unwrap_or(0.0);
                    let r = row.cells[3].parse().unwrap_or(0.0);
                    placements.insert(row.cells[0].clone(), (x, y, r));
                }
            }
        }
    }
    for sec in &doc.sections {
        match sec.header.tag {
            'P' => {
                for row in &sec.rows {
                    if row.cells.len() < 4 {
                        continue;
                    }
                    let reference = row.cells[0].clone();
                    let (x, y, rot) = placements
                        .get(&reference)
                        .copied()
                        .unwrap_or((0.0, 0.0, 0.0));
                    let mut sym = Symbol::empty();
                    sym.lib_id = row.cells[1].clone();
                    sym.reference = reference;
                    sym.value = row.cells[2].clone();
                    sym.footprint = row.cells[3].clone();
                    sym.position = Point::new(x, y);
                    sym.rotation = rot;
                    sheet.symbols.push(sym);
                }
            }
            'T' => {
                for row in &sec.rows {
                    if row.cells.len() < 3 {
                        continue;
                    }
                    let pts: Vec<(f64, f64)> = row.cells[2]
                        .split_whitespace()
                        .filter_map(|tok| {
                            let (x, y) = tok.split_once(',')?;
                            Some((x.parse().ok()?, y.parse().ok()?))
                        })
                        .collect();
                    for w in pts.windows(2) {
                        sheet.wires.push(Wire {
                            uuid: uuid::Uuid::new_v4(),
                            start: Point::new(w[0].0, w[0].1),
                            end: Point::new(w[1].0, w[1].1),
                            stroke_width: 0.0,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::schematic::Label;

    #[test]
    fn doc_subset_round_trip_preserves_core() {
        let mut sheet = SchematicSheet {
            uuid: uuid::Uuid::new_v4(),
            version: 0,
            generator: String::new(),
            generator_version: String::new(),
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
        {
            let mut sym = Symbol::empty();
            sym.lib_id = "LDO".into();
            sym.reference = "U1".into();
            sym.value = "3.3V".into();
            sym.footprint = "SOT23-5".into();
            sym.position = Point::new(10.0, 5.0);
            sheet.symbols.push(sym);
        }
        sheet.wires.push(Wire {
            uuid: uuid::Uuid::new_v4(),
            start: Point::new(0.0, 0.0),
            end: Point::new(5.0, 0.0),
            stroke_width: 0.0,
        });
        sheet.labels.push(Label {
            uuid: uuid::Uuid::new_v4(),
            text: "VBUS".into(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            label_type: oxide_types::schematic::LabelType::Net,
            shape: String::new(),
            font_size: 0.0,
            justify: oxide_types::schematic::HAlign::Left,
            justify_v: oxide_types::schematic::VAlign::Bottom,
        });

        let doc = sheet_to_doc(&sheet);
        let text = oxide_doc::emit(&doc);
        let gz = oxide_doc::gzip(&text).expect("gzip");
        let back_text = oxide_doc::gunzip_to_text(&gz).expect("gunzip");
        let back_doc = oxide_doc::parse(&back_text).expect("parse");
        let back = doc_to_sheet(&back_doc);

        assert_eq!(back.symbols.len(), 1);
        assert_eq!(back.symbols[0].reference, "U1");
        assert_eq!(back.symbols[0].value, "3.3V");
        assert_eq!(back.symbols[0].footprint, "SOT23-5");
        assert_eq!(back.symbols[0].position, Point::new(10.0, 5.0));
        assert_eq!(back.wires.len(), 1);
        assert_eq!(back.wires[0].end, Point::new(5.0, 0.0));
    }
}

#[cfg(test)]
mod engine_doc_tests {
    use super::*;
    use oxide_types::schematic::Point as SchPoint;

    #[test]
    fn engine_open_save_docsch_round_trip() {
        let mut sheet = crate::test_support::test_sheet();
        let mut sym = Symbol::empty();
        sym.lib_id = "LDO".into();
        sym.reference = "U1".into();
        sym.value = "3.3V".into();
        sym.footprint = "SOT23-5".into();
        sym.position = SchPoint::new(10.0, 5.0);
        sheet.symbols.push(sym);
        let mut engine = crate::Engine::new(sheet).expect("engine");

        let dir = std::env::temp_dir().join("oxide-e2-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("roundtrip.docsch");
        engine.save_as(&path).expect("save .docsch");
        // On disk it is gzip, not plain text.
        let bytes = std::fs::read(&path).expect("read");
        assert_eq!(bytes[0], 0x1f);
        assert_eq!(bytes[1], 0x8b);

        let reopened = crate::Engine::open(&path).expect("open .docsch");
        assert_eq!(reopened.document().symbols.len(), 1);
        assert_eq!(reopened.document().symbols[0].reference, "U1");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
