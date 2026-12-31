//! Altium Designer Schematic (.SchDoc) importer.

use std::collections::HashMap;
use uuid::Uuid;

use oxide_types::schematic::{
    Bus, BusEntry, ChildSheet, FillType, Graphic, HAlign, Junction, Label, LabelType, LibGraphic,
    LibPin, LibSymbol, Pin, PinDirection, PinShapeStyle, Point, SchDrawing, SchematicSheet, Symbol,
    TextNote, VAlign, Wire,
};

use crate::cfb::CfbContainer;
use crate::error::AltiumImportError;
use crate::record::{AltiumRecord, parse_record_stream};

/// Import an Altium `.SchDoc` file from raw binary bytes.
pub fn import_schdoc_bytes(bytes: &[u8]) -> Result<SchematicSheet, AltiumImportError> {
    let cfb = CfbContainer::parse(bytes)?;
    let stream_data = cfb.get_stream("FileHeader")?;
    let records = parse_record_stream(&stream_data)?;
    parse_schdoc_records(&records)
}

/// Convert parsed Altium schematic records into an Oxide [`SchematicSheet`].
pub fn parse_schdoc_records(records: &[AltiumRecord]) -> Result<SchematicSheet, AltiumImportError> {
    let mut sheet = SchematicSheet {
        uuid: Uuid::now_v7(),
        version: 1,
        generator: "Oxide Altium Importer".to_string(),
        generator_version: "1.0".to_string(),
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
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    };

    // Pre-scan RECORD=31 for custom/non-A4 sheet height so Y-flip never goes negative.
    let (sheet_w_mm, sheet_h_mm, paper_size) = records
        .iter()
        .find(|r| r.get_i64("RECORD") == Some(31))
        .map(|r| {
            let use_custom = r.get_bool("USECUSTOMSHEET");
            let w = if use_custom {
                r.get_sch_coord_mm("CUSTOMX").unwrap_or(297.0)
            } else {
                297.0
            };
            let h = if use_custom {
                r.get_sch_coord_mm("CUSTOMY").unwrap_or(210.0)
            } else {
                210.0
            };
            let size = if w > 420.0 || h > 297.0 {
                "A2"
            } else if w > 297.0 || h > 210.0 {
                "A3"
            } else {
                "A4"
            };
            (w, h.max(210.0), size.to_string())
        })
        .unwrap_or((297.0, 210.0, "A4".to_string()));
    let _ = sheet_w_mm;
    sheet.paper_size = paper_size;

    // Track parent components to link parameters/designators (OwnerIndex -> Symbol).
    let mut component_indices: HashMap<usize, usize> = HashMap::new();
    // Deduplicate lib_symbols across multiple instances of the same LIBREFERENCE.
    let mut first_instance_lib_ids: std::collections::HashSet<String> =
        std::collections::HashSet::new();
    let mut is_first_instance: HashMap<usize, bool> = HashMap::new();
    // Altium `OwnerIndex` is 0-based relative to the first record *after* the
    // leading `HEADER=` stream preamble (which carries no `RECORD=` key).
    let owner_offset = usize::from(
        records
            .first()
            .is_some_and(|r| r.get("HEADER").is_some() && r.get("RECORD").is_none()),
    );

    for (rec_idx, rec) in records.iter().enumerate() {
        let logical_idx = rec_idx.saturating_sub(owner_offset);
        let record_type = rec.get_i64("RECORD").unwrap_or(-1);

        match record_type {
            // RECORD=31: Sheet header & Title Block
            31 => {
                if let Some(title) = rec.get("TITLE") {
                    sheet
                        .title_block
                        .insert("title".to_string(), title.to_string());
                }
                if let Some(rev) = rec.get("REVISION") {
                    sheet.title_block.insert("rev".to_string(), rev.to_string());
                }
                if let Some(doc_num) = rec.get("DOCUMENTNUMBER") {
                    sheet
                        .title_block
                        .insert("doc_number".to_string(), doc_num.to_string());
                }
            }

            // RECORD=1: Component instance
            1 => {
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let lib_ref = rec.get("LIBREFERENCE").unwrap_or("").to_string();
                let designator = rec.get("DESIGNATOR").unwrap_or("").to_string();
                let rotation = rec
                    .get_f64("ROTATION")
                    .or_else(|| rec.get_i64("ORIENTATION").map(|o| (o & 3) as f64 * 90.0))
                    .unwrap_or(0.0);
                let mirrored = rec.get_bool("MIRRORED") || rec.get_bool("ISMIRRORED");
                let unit = rec.get_i64("CURRENTPARTID").unwrap_or(1).max(1) as u32;

                let mut symbol = Symbol::empty();
                symbol.uuid = Uuid::now_v7();
                symbol.lib_id = lib_ref.clone();
                symbol.reference = designator;
                symbol.position = Point::new(x, y);
                symbol.rotation = rotation;
                symbol.mirror_x = mirrored;
                symbol.unit = unit;

                let symbol_idx = sheet.symbols.len();
                sheet.symbols.push(symbol);
                component_indices.insert(logical_idx, symbol_idx);
                let first = first_instance_lib_ids.insert(lib_ref);
                is_first_instance.insert(logical_idx, first);
            }

            // RECORD=34 (Designator) & RECORD=41 (Parameter) linked to Component or Sheet
            34 | 41 => {
                let name = rec.get("NAME").unwrap_or("");
                let text = rec.get("TEXT").unwrap_or("");

                if let Some(owner_idx) = rec.get_i64("OWNERINDEX")
                    && let Some(&sym_idx) = component_indices.get(&(owner_idx as usize))
                    && let Some(sym) = sheet.symbols.get_mut(sym_idx)
                {
                    if name.eq_ignore_ascii_case("Comment") {
                        // Preserve explicit Value if Comment is an `=Parameter` indirection.
                        if text.starts_with('=') {
                            sym.fields.insert(name.to_string(), text.to_string());
                            if sym.value.is_empty() {
                                sym.value = text.to_string();
                            }
                        } else {
                            sym.value = text.to_string();
                        }
                    } else if name.eq_ignore_ascii_case("Value") {
                        sym.fields.insert(name.to_string(), text.to_string());
                        if !text.is_empty() {
                            sym.value = text.to_string();
                        }
                    } else if name.eq_ignore_ascii_case("Footprint") {
                        sym.footprint = text.to_string();
                    } else if name.eq_ignore_ascii_case("Designator") {
                        if sym.reference.is_empty() {
                            sym.reference = text.to_string();
                        }
                    } else if !name.is_empty() {
                        sym.fields.insert(name.to_string(), text.to_string());
                    }
                } else if record_type == 41 && !name.is_empty() && !text.is_empty() {
                    // Sheet-level parameter (e.g. Title, Revision, DocumentNumber, SheetNumber)
                    sheet
                        .title_block
                        .insert(name.to_ascii_lowercase(), text.to_string());
                }
            }

            // RECORD=27: Wire segment
            27 => {
                let count = rec.get_i64("LOCATIONCOUNT").unwrap_or(2) as usize;
                let mut points = Vec::new();

                if count >= 2 {
                    for i in 1..=count {
                        let x_key = format!("X{i}");
                        let y_key = format!("Y{i}");
                        if let (Some(x), Some(y)) =
                            (rec.get_sch_coord_mm(&x_key), rec.get_sch_coord_mm(&y_key))
                        {
                            points.push(Point::new(x, sheet_h_mm - y));
                        }
                    }
                }

                if points.len() < 2 {
                    // Legacy fallback for records without X{i}/Y{i}
                    // points (LOCATION.X/Y + CORNER.X/Y). Operate in
                    // raw coords and flip once — the previous version
                    // fell back to the already-flipped y1, double-
                    // flipping the second endpoint.
                    let x1 = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                    let raw_y1 = rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                    let x2 = rec.get_sch_coord_mm("CORNER.X").unwrap_or(x1 + 10.0);
                    let raw_y2 = rec.get_sch_coord_mm("CORNER.Y").unwrap_or(raw_y1);
                    points = vec![
                        Point::new(x1, sheet_h_mm - raw_y1),
                        Point::new(x2, sheet_h_mm - raw_y2),
                    ];
                }

                for w in points.windows(2) {
                    sheet.wires.push(Wire {
                        uuid: Uuid::now_v7(),
                        start: w[0],
                        end: w[1],
                        stroke_width: 0.0,
                    });
                }
            }

            // RECORD=29: Junction
            29 => {
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                sheet.junctions.push(Junction {
                    uuid: Uuid::now_v7(),
                    position: Point::new(x, y),
                    diameter: 0.0,
                    minted: false,
                });
            }

            // RECORD=4: Net Label
            4 => {
                let text = rec.get("TEXT").unwrap_or("").to_string();
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let rotation = rec.get_f64("ROTATION").unwrap_or(0.0);

                sheet.labels.push(Label {
                    uuid: Uuid::now_v7(),
                    text,
                    position: Point::new(x, y),
                    rotation,
                    label_type: LabelType::Net,
                    shape: String::new(),
                    font_size: 0.0,
                    justify: HAlign::Left,
                    justify_v: VAlign::Bottom,
                });
            }

            // RECORD=17: Power Port (mapped to Power label in Oxide)
            17 => {
                let text = rec.get("TEXT").unwrap_or("GND").to_string();
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let rotation = rec
                    .get_f64("ROTATION")
                    .or_else(|| rec.get_i64("ORIENTATION").map(|o| (o & 3) as f64 * 90.0))
                    .unwrap_or(0.0);

                sheet.labels.push(Label {
                    uuid: Uuid::now_v7(),
                    text,
                    position: Point::new(x, y),
                    rotation,
                    label_type: LabelType::Power,
                    shape: String::new(),
                    font_size: 0.0,
                    justify: HAlign::Left,
                    justify_v: VAlign::Bottom,
                });
            }

            // RECORD=26: Bus
            26 => {
                let count = rec.get_i64("LOCATIONCOUNT").unwrap_or(2) as usize;
                let mut points = Vec::new();
                for i in 1..=count {
                    let x_key = format!("X{i}");
                    let y_key = format!("Y{i}");
                    if let (Some(x), Some(y)) =
                        (rec.get_sch_coord_mm(&x_key), rec.get_sch_coord_mm(&y_key))
                    {
                        points.push(Point::new(x, sheet_h_mm - y));
                    }
                }
                for w in points.windows(2) {
                    sheet.buses.push(Bus {
                        uuid: Uuid::now_v7(),
                        start: w[0],
                        end: w[1],
                    });
                }
            }

            // RECORD=25: Bus Entry
            25 => {
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let raw_y = rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let y = sheet_h_mm - raw_y;
                let cx = rec.get_sch_coord_mm("CORNER.X").unwrap_or(x + 2.54);
                let raw_cy = rec.get_sch_coord_mm("CORNER.Y").unwrap_or(raw_y - 2.54);
                let cy = sheet_h_mm - raw_cy;

                sheet.bus_entries.push(BusEntry {
                    uuid: Uuid::now_v7(),
                    position: Point::new(x, y),
                    size: (cx - x, cy - y),
                });
            }

            // RECORD=15: Hierarchical Sheet Symbol (Child Sheet)
            15 => {
                let sheet_name = rec.get("SHEETNAME").unwrap_or("").to_string();
                let file_name = rec.get("FILENAME").unwrap_or("").to_string();
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let xs = rec.get_sch_coord_mm("XSIZE").unwrap_or(50.0);
                let ys = rec.get_sch_coord_mm("YSIZE").unwrap_or(30.0);

                sheet.child_sheets.push(ChildSheet {
                    uuid: Uuid::now_v7(),
                    name: sheet_name,
                    filename: file_name,
                    position: Point::new(x, y),
                    size: (xs, ys),
                    stroke_width: 0.0,
                    fill: oxide_types::schematic::FillType::None,
                    stroke_color: None,
                    fill_color: None,
                    fields_autoplaced: false,
                    pins: Vec::new(),
                    instances: Vec::new(),
                });
            }

            // RECORD=14: Rectangle (only treat as ChildSheet if it explicitly carries SHEETNAME/FILENAME;
            // owned rectangles belong to component bodies, not purple hierarchical sheet symbols).
            14 if rec.get("SHEETNAME").is_some() || rec.get("FILENAME").is_some() => {
                let sheet_name = rec.get("SHEETNAME").unwrap_or("").to_string();
                let file_name = rec.get("FILENAME").unwrap_or("").to_string();
                let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let xs = rec.get_sch_coord_mm("XSIZE").unwrap_or(50.0);
                let ys = rec.get_sch_coord_mm("YSIZE").unwrap_or(30.0);

                sheet.child_sheets.push(ChildSheet {
                    uuid: Uuid::now_v7(),
                    name: sheet_name,
                    filename: file_name,
                    position: Point::new(x, y),
                    size: (xs, ys),
                    stroke_width: 0.0,
                    fill: oxide_types::schematic::FillType::None,
                    stroke_color: None,
                    fill_color: None,
                    fields_autoplaced: false,
                    pins: Vec::new(),
                    instances: Vec::new(),
                });
            }
            // RECORD=2: Component Pin (populate each shared lib_symbol only once, preserving OWNERPARTID)
            2 => {
                if let Some(owner_idx) = rec.get_i64("OWNERINDEX")
                    && is_first_instance
                        .get(&(owner_idx as usize))
                        .copied()
                        .unwrap_or(false)
                    && let Some(&sym_idx) = component_indices.get(&(owner_idx as usize))
                    && let Some(sym) = sheet.symbols.get(sym_idx)
                {
                    let lib_id = sym.lib_id.clone();
                    let wx = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                    let wy = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                    let local_pos = world_to_symbol_local(
                        Point::new(wx, wy),
                        sym.position,
                        sym.rotation,
                        sym.mirror_x,
                    );
                    let part_id = rec.get_i64("OWNERPARTID").unwrap_or(1).max(0) as u32;
                    let length = rec.get_sch_coord_mm("PINLENGTH").unwrap_or(2.54);
                    let conglom = rec.get_i64("PINCONGLOMERATE").unwrap_or(0);
                    let world_rotation = ((conglom & 0x03) as f64) * 90.0;
                    let rotation = (world_rotation - sym.rotation).rem_euclid(360.0);
                    let visible = (conglom & 0x04) == 0;
                    let name_visible = (conglom & 0x08) != 0;
                    let number_visible = (conglom & 0x10) != 0;
                    let direction = match rec.get_i64("ELECTRICAL").unwrap_or(4) {
                        0 => PinDirection::Input,
                        1 => PinDirection::Bidirectional,
                        2 => PinDirection::Output,
                        3 => PinDirection::ThreeStatable,
                        _ => PinDirection::Passive,
                    };
                    let pin = Pin {
                        direction,
                        shape_style: PinShapeStyle::Plain,
                        position: local_pos,
                        rotation,
                        length,
                        name: rec.get("NAME").unwrap_or("").to_string(),
                        number: rec.get("DESIGNATOR").unwrap_or("").to_string(),
                        visible,
                        name_visible,
                        number_visible,
                    };
                    ensure_lib_symbol(&mut sheet, &lib_id).pins.push(LibPin {
                        unit: part_id,
                        body_style: 1,
                        pin,
                    });
                }
            }

            // RECORD=6 (Polyline) & RECORD=7 (Polygon)
            6 | 7 => {
                let count = rec.get_i64("LOCATIONCOUNT").unwrap_or(0) as usize;
                let mut pts = Vec::with_capacity(count);
                for i in 1..=count {
                    if let (Some(x), Some(y)) = (
                        rec.get_sch_coord_mm(&format!("X{i}")),
                        rec.get_sch_coord_mm(&format!("Y{i}")),
                    ) {
                        pts.push(Point::new(x, sheet_h_mm - y));
                    }
                }
                if record_type == 7
                    && pts.len() >= 3
                    && pts.first() != pts.last()
                    && let Some(first) = pts.first().copied()
                {
                    pts.push(first);
                }
                if pts.len() >= 2 {
                    let fill = if record_type == 7 && rec.get_bool("ISSOLID") {
                        FillType::Background
                    } else {
                        FillType::None
                    };
                    let width = rec.get_sch_coord_mm("LINEWIDTH").unwrap_or(0.15);
                    if let Some((lib_id, origin, sym_rot, sym_mirror)) =
                        owner_symbol_info(rec, &component_indices, &sheet)
                    {
                        let owner_idx = rec.get_i64("OWNERINDEX").unwrap_or(0) as usize;
                        let part_id = rec.get_i64("OWNERPARTID").unwrap_or(1).max(0) as u32;
                        if is_first_instance.get(&owner_idx).copied().unwrap_or(false) {
                            let local_pts = pts
                                .into_iter()
                                .map(|p| world_to_symbol_local(p, origin, sym_rot, sym_mirror))
                                .collect();
                            ensure_lib_symbol(&mut sheet, &lib_id)
                                .graphics
                                .push(LibGraphic {
                                    unit: part_id,
                                    body_style: 1,
                                    graphic: Graphic::Polyline {
                                        points: local_pts,
                                        width,
                                        fill,
                                    },
                                });
                        }
                    } else {
                        sheet.drawings.push(SchDrawing::Polyline {
                            uuid: Uuid::now_v7(),
                            points: pts,
                            width,
                            fill,
                            stroke_color: None,
                        });
                    }
                }
            }

            // RECORD=8 (Ellipse/Circle) & RECORD=12 (Arc)
            8 | 12 => {
                let cx = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let cy = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let radius = rec.get_sch_coord_mm("RADIUS").unwrap_or(1.0).max(0.05);
                let width = rec.get_sch_coord_mm("LINEWIDTH").unwrap_or(0.15);
                let fill = if rec.get_bool("ISSOLID") {
                    FillType::Background
                } else {
                    FillType::None
                };
                if let Some((lib_id, origin, sym_rot, sym_mirror)) =
                    owner_symbol_info(rec, &component_indices, &sheet)
                {
                    let local_center =
                        world_to_symbol_local(Point::new(cx, cy), origin, sym_rot, sym_mirror);
                    let graphic = if record_type == 12 {
                        let start_deg = rec.get_f64("STARTANGLE").unwrap_or(0.0);
                        let end_deg = rec.get_f64("ENDANGLE").unwrap_or(180.0);
                        let mid_deg = (start_deg + end_deg) * 0.5;
                        let pt = |deg: f64| {
                            let r = deg.to_radians();
                            Point::new(
                                local_center.x + radius * r.cos(),
                                local_center.y - radius * r.sin(),
                            )
                        };
                        Graphic::Arc {
                            start: pt(start_deg),
                            mid: pt(mid_deg),
                            end: pt(end_deg),
                            width,
                            fill,
                        }
                    } else {
                        Graphic::Circle {
                            center: local_center,
                            radius,
                            width,
                            fill,
                        }
                    };
                    let owner_idx = rec.get_i64("OWNERINDEX").unwrap_or(0) as usize;
                    let part_id = rec.get_i64("OWNERPARTID").unwrap_or(1).max(0) as u32;
                    if is_first_instance.get(&owner_idx).copied().unwrap_or(false) {
                        ensure_lib_symbol(&mut sheet, &lib_id)
                            .graphics
                            .push(LibGraphic {
                                unit: part_id,
                                body_style: 1,
                                graphic,
                            });
                    }
                } else if record_type == 12 {
                    let start_deg = rec.get_f64("STARTANGLE").unwrap_or(0.0);
                    let end_deg = rec.get_f64("ENDANGLE").unwrap_or(180.0);
                    let mid_deg = (start_deg + end_deg) * 0.5;
                    let pt = |deg: f64| {
                        let r = deg.to_radians();
                        Point::new(cx + radius * r.cos(), cy - radius * r.sin())
                    };
                    sheet.drawings.push(SchDrawing::Arc {
                        uuid: Uuid::now_v7(),
                        start: pt(start_deg),
                        mid: pt(mid_deg),
                        end: pt(end_deg),
                        width,
                        fill,
                        stroke_color: None,
                    });
                } else {
                    sheet.drawings.push(SchDrawing::Circle {
                        uuid: Uuid::now_v7(),
                        center: Point::new(cx, cy),
                        radius,
                        width,
                        fill,
                        stroke_color: None,
                    });
                }
            }

            // RECORD=13: Line
            13 => {
                let x1 = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let raw_y1 = rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let x2 = rec.get_sch_coord_mm("CORNER.X").unwrap_or(x1);
                let raw_y2 = rec.get_sch_coord_mm("CORNER.Y").unwrap_or(raw_y1);
                let y1 = sheet_h_mm - raw_y1;
                let y2 = sheet_h_mm - raw_y2;
                let width = rec.get_sch_coord_mm("LINEWIDTH").unwrap_or(0.15);
                if let Some((lib_id, origin, sym_rot, sym_mirror)) =
                    owner_symbol_info(rec, &component_indices, &sheet)
                {
                    let owner_idx = rec.get_i64("OWNERINDEX").unwrap_or(0) as usize;
                    let part_id = rec.get_i64("OWNERPARTID").unwrap_or(1).max(0) as u32;
                    if is_first_instance.get(&owner_idx).copied().unwrap_or(false) {
                        ensure_lib_symbol(&mut sheet, &lib_id)
                            .graphics
                            .push(LibGraphic {
                                unit: part_id,
                                body_style: 1,
                                graphic: Graphic::Polyline {
                                    points: vec![
                                        world_to_symbol_local(
                                            Point::new(x1, y1),
                                            origin,
                                            sym_rot,
                                            sym_mirror,
                                        ),
                                        world_to_symbol_local(
                                            Point::new(x2, y2),
                                            origin,
                                            sym_rot,
                                            sym_mirror,
                                        ),
                                    ],
                                    width,
                                    fill: FillType::None,
                                },
                            });
                    }
                } else {
                    sheet.drawings.push(SchDrawing::Line {
                        uuid: Uuid::now_v7(),
                        start: Point::new(x1, y1),
                        end: Point::new(x2, y2),
                        width,
                        stroke_color: None,
                    });
                }
            }

            // RECORD=28: TextFrame
            28 => {
                if let Some(text) = rec.get("TEXT")
                    && !text.is_empty()
                {
                    let x = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                    let y = sheet_h_mm - rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                    sheet.text_notes.push(TextNote {
                        uuid: Uuid::now_v7(),
                        text: text.to_string(),
                        position: Point::new(x, y),
                        rotation: 0.0,
                        font_size: 0.0,
                        justify_h: HAlign::Left,
                        justify_v: VAlign::Top,
                    });
                }
            }

            // RECORD=14: Rectangle without sheet markers → component body or sheet drawing.
            14 => {
                let raw_x1 = rec.get_sch_coord_mm("LOCATION.X").unwrap_or(0.0);
                let raw_y1 = rec.get_sch_coord_mm("LOCATION.Y").unwrap_or(0.0);
                let raw_x2 = rec.get_sch_coord_mm("CORNER.X").unwrap_or(raw_x1);
                let raw_y2 = rec.get_sch_coord_mm("CORNER.Y").unwrap_or(raw_y1);
                let p1 = Point::new(raw_x1, sheet_h_mm - raw_y1);
                let p2 = Point::new(raw_x2, sheet_h_mm - raw_y2);
                let fill = if rec.get_bool("ISSOLID") {
                    FillType::Background
                } else {
                    FillType::None
                };
                let width = rec.get_sch_coord_mm("LINEWIDTH").unwrap_or(0.15);
                if let Some((lib_id, origin, sym_rot, sym_mirror)) =
                    owner_symbol_info(rec, &component_indices, &sheet)
                {
                    let owner_idx = rec.get_i64("OWNERINDEX").unwrap_or(0) as usize;
                    let part_id = rec.get_i64("OWNERPARTID").unwrap_or(1).max(0) as u32;
                    if is_first_instance.get(&owner_idx).copied().unwrap_or(false) {
                        let lp1 = world_to_symbol_local(p1, origin, sym_rot, sym_mirror);
                        let lp2 = world_to_symbol_local(p2, origin, sym_rot, sym_mirror);
                        ensure_lib_symbol(&mut sheet, &lib_id)
                            .graphics
                            .push(LibGraphic {
                                unit: part_id,
                                body_style: 1,
                                graphic: Graphic::Rectangle {
                                    start: Point::new(lp1.x.min(lp2.x), lp1.y.min(lp2.y)),
                                    end: Point::new(lp1.x.max(lp2.x), lp1.y.max(lp2.y)),
                                    width,
                                    fill,
                                },
                            });
                    }
                } else {
                    sheet.drawings.push(SchDrawing::Rect {
                        uuid: Uuid::now_v7(),
                        start: Point::new(p1.x.min(p2.x), p1.y.min(p2.y)),
                        end: Point::new(p1.x.max(p2.x), p1.y.max(p2.y)),
                        width,
                        fill,
                        stroke_color: None,
                    });
                }
            }

            _ => {}
        }
    }

    expand_special_strings(&mut sheet);
    Ok(sheet)
}

fn world_to_symbol_local(world: Point, origin: Point, rotation_deg: f64, mirror_x: bool) -> Point {
    let dx = world.x - origin.x;
    let dy = world.y - origin.y;
    let a = (-rotation_deg).to_radians();
    let rx = dx * a.cos() - dy * a.sin();
    let ry = dx * a.sin() + dy * a.cos();
    Point::new(if mirror_x { -rx } else { rx }, ry)
}

fn owner_symbol_info(
    rec: &AltiumRecord,
    component_indices: &HashMap<usize, usize>,
    sheet: &SchematicSheet,
) -> Option<(String, Point, f64, bool)> {
    let owner_idx = rec.get_i64("OWNERINDEX")?;
    let &sym_idx = component_indices.get(&(owner_idx as usize))?;
    let sym = sheet.symbols.get(sym_idx)?;
    Some((sym.lib_id.clone(), sym.position, sym.rotation, sym.mirror_x))
}

fn ensure_lib_symbol<'a>(sheet: &'a mut SchematicSheet, lib_id: &str) -> &'a mut LibSymbol {
    sheet
        .lib_symbols
        .entry(lib_id.to_string())
        .or_insert_with(|| LibSymbol {
            id: lib_id.to_string(),
            reference: String::new(),
            value: lib_id.to_string(),
            footprint: String::new(),
            datasheet: String::new(),
            description: String::new(),
            keywords: String::new(),
            fp_filters: String::new(),
            in_bom: true,
            on_board: true,
            in_pos_files: true,
            duplicate_pin_numbers_are_jumpers: false,
            graphics: Vec::new(),
            pins: Vec::new(),
            show_pin_numbers: true,
            show_pin_names: true,
            pin_name_offset: 0.0,
        })
}

/// Expand Altium `=Key` special strings in sheet text notes, labels, and component values.
fn expand_special_strings(sheet: &mut SchematicSheet) {
    for sym in &mut sheet.symbols {
        if let Some(key) = sym.value.trim().strip_prefix('=') {
            let key_lc = key.to_ascii_lowercase();
            if let Some((_, v)) = sym
                .fields
                .iter()
                .find(|(k, _)| k.to_ascii_lowercase() == key_lc)
            {
                sym.value = v.clone();
            } else if let Some(v) = sheet.title_block.get(&key_lc) {
                sym.value = v.clone();
            }
        }
    }
    if sheet.title_block.is_empty() {
        return;
    }
    let resolve = |s: &str| -> Option<String> {
        let key = s.trim().strip_prefix('=')?.to_ascii_lowercase();
        let val = sheet.title_block.get(&key).or_else(|| match key.as_str() {
            "revision" => sheet.title_block.get("rev"),
            "documentnumber" => sheet.title_block.get("doc_number"),
            _ => None,
        })?;
        Some(val.clone())
    };
    for note in &mut sheet.text_notes {
        if let Some(val) = resolve(&note.text) {
            note.text = val;
        }
    }
    for label in &mut sheet.labels {
        if let Some(val) = resolve(&label.text) {
            label.text = val;
        }
    }
}
