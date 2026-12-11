//! Clean-room S-expression schematic sheet importer.

use anyhow::{Result, bail};
use oxide_types::schematic::{
    HAlign, Junction, Label, LabelType, NoConnect, Point, SchematicSheet, Symbol, VAlign, Wire,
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
                    text: text.to_string(),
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

    Ok(SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide-sexpr-importer".to_string(),
        generator_version: "1.5.0".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols,
        wires,
        junctions,
        labels,
        child_sheets: Vec::new(),
        no_connects,
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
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
        fields,
        custom_properties: Vec::new(),
        pin_uuids: HashMap::new(),
        instances: Vec::new(),
        library_id: None,
        row_id: None,
        library_version: String::new(),
    })
}
