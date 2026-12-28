//! Clean-room S-expression schematic sheet importer.

use anyhow::{Result, bail};
use oxide_types::schematic::{
    ChildSheet, FillType, Graphic, HAlign, Junction, Label, LabelType, LibGraphic, LibPin,
    LibSymbol, NoConnect, Pin, PinDirection, PinShapeStyle, Point, SchematicSheet, Symbol,
    TextNote, VAlign, Wire,
};
use std::collections::HashMap;
use uuid::Uuid;

use crate::sexpr::{SExpr, parse};

pub fn parse_sexpr_schematic(input: &str) -> Result<SchematicSheet> {
    let root = parse(input)?;
    let tag = root.tag().unwrap_or("");
    if !tag.ends_with("_sch") {
        bail!("expected S-expression schematic root, found '{tag}'");
    }

    let mut symbols = Vec::new();
    let mut wires = Vec::new();
    let mut junctions = Vec::new();
    let mut labels = Vec::new();
    let mut no_connects = Vec::new();
    let mut child_sheets = Vec::new();
    let mut lib_symbols = HashMap::new();

    if let Some(lib_syms_node) = root.find("lib_symbols") {
        for sym_node in lib_syms_node.find_all("symbol") {
            if let Some(lib_sym) = parse_lib_symbol(sym_node) {
                lib_symbols.insert(lib_sym.id.clone(), lib_sym);
            }
        }
    }

    for sheet_node in root.find_all("sheet") {
        if let Some(cs) = parse_child_sheet(sheet_node) {
            child_sheets.push(cs);
        }
    }

    for wire_node in root.find_all("wire") {
        if let Some(pts) = wire_node.find("pts") {
            let mut coords = pts.find_all("xy").filter_map(|n| parse_xy(Some(n)));
            if let (Some(a), Some(b)) = (coords.next(), coords.next()) {
                wires.push(Wire {
                    uuid: Uuid::new_v4(),
                    start: a,
                    end: b,
                    stroke_width: 0.15,
                });
            }
        }
    }

    for junc_node in root.find_all("junction") {
        if let Some(position) = parse_xy(junc_node.find("at")) {
            junctions.push(Junction {
                uuid: Uuid::new_v4(),
                position,
                diameter: 0.0,
                minted: false,
            });
        }
    }

    for nc_node in root.find_all("no_connect") {
        if let Some(position) = parse_xy(nc_node.find("at")) {
            no_connects.push(NoConnect {
                uuid: Uuid::new_v4(),
                position,
            });
        }
    }

    for (tag_name, label_type) in [
        ("label", LabelType::Net),
        ("global_label", LabelType::Global),
        ("hierarchical_label", LabelType::Hierarchical),
    ] {
        for lbl_node in root.find_all(tag_name) {
            if let Some(text) = lbl_node.items().get(1).and_then(SExpr::as_atom)
                && let Some(position) = parse_xy(lbl_node.find("at"))
            {
                let rotation = lbl_node
                    .find("at")
                    .and_then(|n| n.items().get(3))
                    .and_then(SExpr::as_f64)
                    .unwrap_or(0.0);
                labels.push(Label {
                    uuid: Uuid::new_v4(),
                    text: normalize_overbar_text(text),
                    position,
                    rotation,
                    label_type,
                    shape: String::new(),
                    font_size: 1.27,
                    justify: HAlign::Left,
                    justify_v: VAlign::Bottom,
                });
            }
        }
    }

    for sym_node in root.find_all("symbol") {
        if let Some(sym) = parse_symbol(sym_node) {
            symbols.push(sym);
        }
    }

    let paper_size = root
        .find("paper")
        .and_then(|p| p.items().get(1))
        .and_then(SExpr::as_atom)
        .unwrap_or("A4")
        .to_string();

    let mut title_block = HashMap::new();
    if let Some(tb) = root.find("title_block") {
        for key in ["title", "date", "rev", "company"] {
            if let Some(val) = tb
                .find(key)
                .and_then(|n| n.items().get(1))
                .and_then(SExpr::as_atom)
            {
                title_block.insert(key.to_string(), val.to_string());
            }
        }
    }

    let mut text_notes = Vec::new();
    for t in root.find_all("text") {
        if let Some(raw) = t.items().get(1).and_then(SExpr::as_atom)
            && let Some(position) = parse_xy(t.find("at"))
        {
            let rotation = t
                .find("at")
                .and_then(|n| n.items().get(3))
                .and_then(SExpr::as_f64)
                .unwrap_or(0.0);
            let font_size = t
                .find("effects")
                .and_then(|e| e.find("font"))
                .and_then(|f| f.find("size"))
                .and_then(|s| s.items().get(1))
                .and_then(SExpr::as_f64)
                .unwrap_or(1.27);
            text_notes.push(TextNote {
                uuid: Uuid::new_v4(),
                text: normalize_overbar_text(raw),
                position,
                rotation,
                font_size,
                justify_h: HAlign::Left,
                justify_v: VAlign::Bottom,
            });
        }
    }

    Ok(SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide-sexpr-importer".to_string(),
        generator_version: "1.5.0".to_string(),
        paper_size,
        root_sheet_page: "1".to_string(),
        symbols,
        wires,
        junctions,
        labels,
        child_sheets,
        no_connects,
        text_notes,
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block,
        lib_symbols,
    })
}

fn parse_child_sheet(node: &SExpr) -> Option<ChildSheet> {
    let position = parse_xy(node.find("at"))?;
    let size = parse_xy(node.find("size"))
        .map(|p| (p.x, p.y))
        .unwrap_or((20.0, 20.0));
    let mut name = String::new();
    let mut filename = String::new();
    for prop in node.find_all("property") {
        if let [_, k, v, ..] = prop.items()
            && let (Some(key), Some(val)) = (k.as_atom(), v.as_atom())
        {
            match key {
                "Sheetname" => name = val.to_string(),
                "Sheetfile" => filename = val.to_string(),
                _ => {}
            }
        }
    }
    Some(ChildSheet {
        uuid: Uuid::new_v4(),
        name,
        filename,
        position,
        size,
        stroke_width: 0.15,
        fill: FillType::None,
        stroke_color: None,
        fill_color: None,
        fields_autoplaced: false,
        pins: Vec::new(),
        instances: Vec::new(),
    })
}

fn normalize_overbar_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("~{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find('}') {
            out.push('/');
            out.push_str(&after[..end]);
            rest = &after[end + 1..];
        } else {
            out.push_str("~{");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn parse_lib_symbol(node: &SExpr) -> Option<LibSymbol> {
    let id = node.items().get(1)?.as_atom()?.to_string();
    let mut pins = Vec::new();
    let mut graphics = Vec::new();

    let parse_stroke_width = |g: &SExpr| -> f64 {
        g.find("stroke")
            .and_then(|s| s.find("width"))
            .and_then(|w| w.items().get(1))
            .and_then(SExpr::as_f64)
            .unwrap_or(0.254)
    };
    let parse_fill = |g: &SExpr| -> FillType {
        match g
            .find("fill")
            .and_then(|f| f.find("type"))
            .and_then(|t| t.items().get(1))
            .and_then(SExpr::as_atom)
        {
            Some("background") => FillType::Background,
            Some("outline") => FillType::Outline,
            _ => FillType::None,
        }
    };
    let collect_graphics = |unit_node: &SExpr, out: &mut Vec<LibGraphic>| {
        for r in unit_node.find_all("rectangle") {
            if let (Some(start), Some(end)) = (parse_xy(r.find("start")), parse_xy(r.find("end"))) {
                out.push(LibGraphic {
                    unit: 1,
                    body_style: 1,
                    graphic: Graphic::Rectangle {
                        start,
                        end,
                        width: parse_stroke_width(r),
                        fill: parse_fill(r),
                    },
                });
            }
        }
        for pl in unit_node.find_all("polyline") {
            if let Some(pts_node) = pl.find("pts") {
                let points: Vec<Point> = pts_node
                    .find_all("xy")
                    .into_iter()
                    .filter_map(|xy| parse_xy(Some(xy)))
                    .collect();
                if points.len() >= 2 {
                    out.push(LibGraphic {
                        unit: 1,
                        body_style: 1,
                        graphic: Graphic::Polyline {
                            points,
                            width: parse_stroke_width(pl),
                            fill: parse_fill(pl),
                        },
                    });
                }
            }
        }
        for c in unit_node.find_all("circle") {
            if let Some(center) = parse_xy(c.find("center"))
                && let Some(radius) = c
                    .find("radius")
                    .and_then(|r| r.items().get(1))
                    .and_then(SExpr::as_f64)
            {
                out.push(LibGraphic {
                    unit: 1,
                    body_style: 1,
                    graphic: Graphic::Circle {
                        center,
                        radius,
                        width: parse_stroke_width(c),
                        fill: parse_fill(c),
                    },
                });
            }
        }
        for a in unit_node.find_all("arc") {
            if let (Some(start), Some(mid), Some(end)) = (
                parse_xy(a.find("start")),
                parse_xy(a.find("mid")),
                parse_xy(a.find("end")),
            ) {
                out.push(LibGraphic {
                    unit: 1,
                    body_style: 1,
                    graphic: Graphic::Arc {
                        start,
                        mid,
                        end,
                        width: parse_stroke_width(a),
                        fill: parse_fill(a),
                    },
                });
            }
        }
    };
    let collect_pins = |unit_node: &SExpr, out: &mut Vec<LibPin>| {
        for pin_node in unit_node.find_all("pin") {
            let dir = match pin_node.items().get(1).and_then(SExpr::as_atom) {
                Some("input") => PinDirection::Input,
                Some("output") => PinDirection::Output,
                Some("bidirectional") => PinDirection::Bidirectional,
                Some("power_in") => PinDirection::PowerInput,
                Some("power_out") => PinDirection::PowerOutput,
                Some("open_collector") => PinDirection::OpenDrainLow,
                _ => PinDirection::Passive,
            };
            let pos = parse_xy(pin_node.find("at")).unwrap_or(Point::new(0.0, 0.0));
            let rot = pin_node
                .find("at")
                .and_then(|n| n.items().get(3))
                .and_then(SExpr::as_f64)
                .unwrap_or(0.0);
            let length = pin_node
                .find("length")
                .and_then(|n| n.items().get(1))
                .and_then(SExpr::as_f64)
                .unwrap_or(2.54);
            let name = normalize_overbar_text(
                pin_node
                    .find("name")
                    .and_then(|n| n.items().get(1))
                    .and_then(SExpr::as_atom)
                    .unwrap_or(""),
            );
            let number = pin_node
                .find("number")
                .and_then(|n| n.items().get(1))
                .and_then(SExpr::as_atom)
                .unwrap_or("")
                .to_string();
            out.push(LibPin {
                unit: 1,
                body_style: 1,
                pin: Pin {
                    number,
                    name,
                    direction: dir,
                    shape_style: PinShapeStyle::Plain,
                    position: pos,
                    rotation: rot,
                    length,
                    visible: true,
                    name_visible: true,
                    number_visible: true,
                },
            });
        }
    };
    collect_pins(node, &mut pins);
    collect_graphics(node, &mut graphics);
    for sub in node.find_all("symbol") {
        collect_pins(sub, &mut pins);
        collect_graphics(sub, &mut graphics);
    }
    Some(LibSymbol {
        id,
        reference: String::new(),
        value: String::new(),
        footprint: String::new(),
        datasheet: String::new(),
        description: String::new(),
        keywords: String::new(),
        fp_filters: String::new(),
        in_bom: true,
        on_board: true,
        in_pos_files: true,
        duplicate_pin_numbers_are_jumpers: false,
        graphics,
        pins,
        show_pin_numbers: true,
        show_pin_names: true,
        pin_name_offset: 0.508,
    })
}

fn parse_xy(node: Option<&SExpr>) -> Option<Point> {
    let items = node?.items();
    let x = items.get(1)?.as_f64()?;
    let y = items.get(2)?.as_f64()?;
    Some(Point::new(x, y))
}

fn parse_symbol(node: &SExpr) -> Option<Symbol> {
    let lib_id = node
        .find("lib_id")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_atom)?
        .to_string();
    let position = parse_xy(node.find("at")).unwrap_or(Point::new(0.0, 0.0));
    let rotation = node
        .find("at")
        .and_then(|n| n.items().get(3))
        .and_then(SExpr::as_f64)
        .unwrap_or(0.0);
    let unit = node
        .find("unit")
        .and_then(|n| n.items().get(1))
        .and_then(SExpr::as_u32)
        .unwrap_or(1);

    let mut reference = String::new();
    let mut value = String::new();
    let mut footprint = String::new();
    let mut datasheet = String::new();
    let mut fields = HashMap::new();

    for prop in node.find_all("property") {
        if let [_, k, v, ..] = prop.items()
            && let (Some(key), Some(val)) = (k.as_atom(), v.as_atom())
        {
            match key {
                "Reference" => reference = val.to_string(),
                "Value" => value = val.to_string(),
                "Footprint" => footprint = val.to_string(),
                "Datasheet" => datasheet = val.to_string(),
                other => {
                    fields.insert(other.to_string(), val.to_string());
                }
            }
        }
    }

    let is_power = reference.starts_with('#') || lib_id.starts_with("power:");
    Some(Symbol {
        uuid: Uuid::new_v4(),
        lib_id,
        reference,
        value,
        footprint,
        datasheet,
        position,
        rotation,
        mirror_x: false,
        mirror_y: false,
        unit,
        is_power,
        ref_text: None,
        val_text: None,
        fields_autoplaced: false,
        fields_user_placed: false,
        dnp: false,
        in_bom: !is_power,
        on_board: !is_power,
        exclude_from_sim: false,
        locked: false,
        fields,
        custom_properties: Vec::new(),
        pin_uuids: HashMap::new(),
        instances: Vec::new(),
        library_id: None,
        row_id: None,
        library_version: String::new(),
    })
}
