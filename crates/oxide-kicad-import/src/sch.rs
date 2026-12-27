//! `.kicad_sch` reader — hierarchical sheets, labels, symbols, wires, buses,
//! text notes, and embedded symbol libraries → [`SchematicSheet`] (the
//! `.oxsch` / `.snxsch` in-memory schema) plus a per-file report.
//!
//! Import-only: the companion never writes `.kicad_sch` back (the
//! reverse-export decision in the crate README defers that to 2028).

use std::collections::HashMap;
use std::path::Path;

use oxide_types::schematic::{
    Bus, BusEntry, ChildSheet, FillType, HAlign, Junction, Label, LabelType, LibPin, LibSymbol,
    NoConnect, Pin, PinDirection, PinShapeStyle, Point, SchematicSheet, Symbol, TextNote, VAlign,
    Wire,
};
use uuid::Uuid;

use crate::report::{FileReport, SourceKind};
use crate::sexpr::{self, Node};
use crate::{KiCadImportError, MIN_SEXPR_SCH, PINNED_SEXPR_SCH, VersionClass, classify_version};

/// One `(sheet_instances (path … (page …)))` entry — the sheet's place in the
/// document hierarchy KiCad resolved at save time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetInstance {
    /// KiCad sheet path, `"/"` for the root sheet.
    pub path: String,
    /// Page number as written (a string in KiCad).
    pub page: String,
}

/// A fully read `.kicad_sch`: the Oxide sheet model, the resolved sheet
/// hierarchy, and the honesty report.
pub struct SchRead {
    pub sheet: SchematicSheet,
    pub sheet_instances: Vec<SheetInstance>,
    pub report: FileReport,
}

impl SchRead {
    /// Canonical `.oxsch` text — the AEDA v2.0 projection of the sheet
    /// (`oxide_aeda::migration::sheet_to_aeda`).
    pub fn to_oxsch(&self) -> String {
        oxide_aeda::emit_aeda(&oxide_aeda::migration::sheet_to_aeda(&self.sheet, &self.report.source))
    }
}

/// Read a `.kicad_sch` file from disk.
pub fn read_sch(path: &Path) -> Result<SchRead, KiCadImportError> {
    let text = std::fs::read_to_string(path).map_err(|e| KiCadImportError::Io {
        path: path.display().to_string(),
        err: e,
    })?;
    read_sch_str(&text, &path.display().to_string())
}

/// Read a `.kicad_sch` from an in-memory string — used by unit tests with
/// synthetic sheets, and by [`read_sch`] after the file read.
pub fn read_sch_str(text: &str, source: &str) -> Result<SchRead, KiCadImportError> {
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
    if root_items.first().and_then(|n| n.head()) != Some("kicad_sch") {
        return Err(KiCadImportError::UnexpectedRoot {
            file: source.to_string(),
            found: root_items
                .first()
                .and_then(|n| n.head())
                .unwrap_or("(atom)")
                .to_string(),
        });
    }

    let mut report = FileReport::new(source, SourceKind::Sch);
    let mut sheet = SchematicSheet {
        uuid: Uuid::nil(),
        version: 0,
        generator: String::new(),
        generator_version: String::new(),
        paper_size: String::new(),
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
    let mut sheet_instances = Vec::new();
    let mut unknown = crate::report::DropCounter::new();

    // Header facts.
    if let Some(v) = root.u32_child("version") {
        sheet.version = v;
        report.file_version = Some(v);
        let class = classify_version(v, MIN_SEXPR_SCH, PINNED_SEXPR_SCH);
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
    sheet.generator = report.generator.clone();
    sheet.generator_version = report.generator_version.clone();
    if let Some(uuid_text) = root.first_atom("uuid") {
        sheet.uuid = parse_uuid(&uuid_text);
    }
    if let Some(paper) = root.first_atom("paper") {
        sheet.paper_size = paper.into_owned();
    }
    if let Some(tb) = root.child("title_block") {
        for key in ["title", "date", "rev", "company"] {
            if let Some(list) = tb.child(key) {
                if let Some(value) = list.as_list().and_then(|items| items.get(1)) {
                    if let Some(text) = value.atom_text() {
                        sheet.title_block.insert(key.to_string(), text.into_owned());
                    }
                }
            }
        }
        if let Some(t) = sheet.title_block.get("title") {
            report.title = Some(t.clone());
        }
    }

    // Body items.
    for item in root_items.iter().skip(1) {
        let Some(head) = item.head() else { continue };
        match head {
            "lib_symbols" => {
                let mut libs = HashMap::new();
                for lib in item.children("symbol") {
                    if let Some(ls) = read_lib_symbol(lib) {
                        libs.insert(ls.id.clone(), ls);
                    }
                }
                report.add_converted("lib_symbols", libs.len());
                sheet.lib_symbols = libs;
            }
            "symbol" => {
                sheet.symbols.push(read_symbol(item));
            }
            "sheet" => {
                sheet.child_sheets.push(read_sheet(item));
            }
            "sheet_instances" => {
                for path_node in item.children("path") {
                    let path = path_node
                        .as_list()
                        .and_then(|items| items.get(1))
                        .and_then(|n| match n {
                            Node::Atom(a) => Some(a.text().into_owned()),
                            Node::List(_) => None,
                        })
                        .unwrap_or_default();
                    let page = path_node
                        .first_atom("page")
                        .map(|p| p.into_owned())
                        .unwrap_or_else(|| "1".to_string());
                    sheet_instances.push(SheetInstance { path, page });
                }
                report.add_converted("sheet_instances", sheet_instances.len());
            }
            "wire" => {
                if let Some(w) = read_wire(item) {
                    sheet.wires.push(w);
                }
            }
            "junction" => {
                if let Some(j) = read_junction(item) {
                    sheet.junctions.push(j);
                }
            }
            "no_connect" => {
                if let Some(n) = read_no_connect(item) {
                    sheet.no_connects.push(n);
                }
            }
            "label" | "global_label" | "HierarchicalLabel" => {
                let label_type = match head {
                    "label" => LabelType::Net,
                    "global_label" => LabelType::Global,
                    _ => LabelType::Hierarchical,
                };
                if let Some(l) = read_label(item, label_type) {
                    sheet.labels.push(l);
                }
            }
            "bus" => {
                if let Some(b) = read_bus(item) {
                    sheet.buses.push(b);
                }
            }
            "bus_entry" => {
                if let Some(be) = read_bus_entry(item) {
                    sheet.bus_entries.push(be);
                }
            }
            "text" => {
                if let Some(t) = read_text_note(item) {
                    sheet.text_notes.push(t);
                }
            }
            _ => unknown.bump(head),
        }
    }
    report.add_converted("symbols", sheet.symbols.len());
    report.add_converted("child_sheets", sheet.child_sheets.len());
    report.add_converted("wires", sheet.wires.len());
    report.add_converted("junctions", sheet.junctions.len());
    report.add_converted("labels", sheet.labels.len());
    report.add_converted("buses", sheet.buses.len());
    report.add_converted("bus_entries", sheet.bus_entries.len());
    report.add_converted("text_notes", sheet.text_notes.len());
    report.add_converted("no_connects", sheet.no_connects.len());
    unknown.flush(&mut report, "unread item kind — listed, never silent");

    Ok(SchRead {
        sheet,
        sheet_instances,
        report,
    })
}

// ─── Item readers ───────────────────────────────────────────────────────

fn read_symbol(node: &Node) -> Symbol {
    let lib_id = node
        .first_atom("lib_id")
        .map(|s| s.into_owned())
        .unwrap_or_default();
    let mut symbol = Symbol {
        uuid: Uuid::nil(),
        lib_id,
        reference: String::new(),
        value: String::new(),
        footprint: String::new(),
        datasheet: String::new(),
        position: Point::ZERO,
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
        fields: HashMap::new(),
        custom_properties: Vec::new(),
        pin_uuids: HashMap::new(),
        instances: Vec::new(),
        library_id: None,
        row_id: None,
        library_version: String::new(),
    };
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        if let Some(x) = atoms.first().and_then(|s| s.parse().ok()) {
            symbol.position.x = x;
        }
        if let Some(y) = atoms.get(1).and_then(|s| s.parse().ok()) {
            symbol.position.y = y;
        }
        if let Some(r) = atoms.get(2).and_then(|s| s.parse().ok()) {
            symbol.rotation = r;
        }
    }
    if let Some(u) = node.u32_child("unit") {
        symbol.unit = u.max(1);
    }
    if let Some(m) = node.child("mirror") {
        let atoms = m.tail_atoms();
        if atoms.first() == Some(&"x") {
            symbol.mirror_x = true;
        }
        if atoms.first() == Some(&"y") {
            symbol.mirror_y = true;
        }
    }
    if let Some(uuid_text) = node.first_atom("uuid") {
        symbol.uuid = parse_uuid(&uuid_text);
    }
    // Property sublists: `(property "Reference" "R1" (at …) (effects …))`.
    for prop in node.children("property") {
        let Some(items) = prop.as_list() else { continue };
        let Some(name) = items.get(1).and_then(|n| n.atom_raw()) else {
            continue;
        };
        let value = items
            .get(2)
            .and_then(|n| match n {
                Node::Atom(a) => Some(a.text().into_owned()),
                Node::List(_) => None,
            })
            .unwrap_or_default();
        match name {
            "Reference" => symbol.reference = value,
            "Value" => symbol.value = value,
            "Footprint" => symbol.footprint = value,
            "Datasheet" => symbol.datasheet = value,
            _ => {
                symbol.fields.insert(name.to_string(), value);
            }
        }
    }
    symbol.is_power = symbol.lib_id.starts_with("power:");
    symbol.fields_autoplaced = node
        .child("fields_autoplaced")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(false);
    symbol.dnp = node
        .child("dnp")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(false);
    symbol.in_bom = node
        .child("in_bom")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(true);
    symbol.on_board = node
        .child("on_board")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(true);
    symbol.exclude_from_sim = node
        .child("exclude_from_sim")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(false);
    symbol
}

fn read_sheet(node: &Node) -> ChildSheet {
    let mut position = Point::ZERO;
    let mut size = (0.0, 0.0);
    let mut name = String::new();
    let mut filename = String::new();
    let mut stroke_width = 0.0;
    let mut stroke_color = None;
    let mut fill = FillType::None;
    let mut uuid = Uuid::nil();
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        position.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        position.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    if let Some(sz) = node.child("size") {
        let atoms = sz.tail_atoms();
        size.0 = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        size.1 = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    if let Some(uuid_text) = node.first_atom("uuid") {
        uuid = parse_uuid(&uuid_text);
    }
    for prop in node.children("property") {
        let Some(items) = prop.as_list() else { continue };
        let prop_name = items.get(1).and_then(|n| n.atom_raw()).unwrap_or_default();
        let value = items
            .get(2)
            .and_then(|n| match n {
                Node::Atom(a) => Some(a.text().into_owned()),
                Node::List(_) => None,
            })
            .unwrap_or_default();
        match prop_name {
            "Sheetname" => name = value,
            "Sheetfile" => filename = value,
            _ => {}
        }
    }
    if let Some(stroke) = node.child("stroke") {
        stroke_width = stroke.f64_child("width").unwrap_or(0.0);
        if let Some(color) = stroke.child("color") {
            let atoms = color.tail_atoms();
            if atoms.len() >= 4 {
                stroke_color = Some(oxide_types::schematic::StrokeColor {
                    r: atoms[0].parse().unwrap_or(0),
                    g: atoms[1].parse().unwrap_or(0),
                    b: atoms[2].parse().unwrap_or(0),
                    a: (atoms[3].parse::<f64>().unwrap_or(1.0) * 255.0).round() as u8,
                });
            }
        }
    }
    if let Some(fill_node) = node.child("fill") {
        if let Some(color) = fill_node.child("color") {
            let atoms = color.tail_atoms();
            if atoms.len() >= 4 {
                let alpha: f64 = atoms[3].parse().unwrap_or(0.0);
                fill = if alpha > 0.0 { FillType::Background } else { FillType::None };
            }
        }
    }
    ChildSheet {
        uuid,
        name,
        filename,
        position,
        size,
        stroke_width,
        fill,
        stroke_color,
        fill_color: None,
        fields_autoplaced: false,
        pins: Vec::new(),
        instances: Vec::new(),
    }
}

fn read_wire(node: &Node) -> Option<Wire> {
    let pts = node.child("pts")?;
    let xys: Vec<_> = pts.children("xy").collect();
    if xys.len() < 2 {
        return None;
    }
    let start = xy_point(xys[0])?;
    let end = xy_point(xys[1])?;
    let stroke_width = node
        .child("stroke")
        .and_then(|s| s.f64_child("width"))
        .unwrap_or(0.0);
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("wire", "wire", &format!("{start:?}-{end:?}")));
    Some(Wire {
        uuid,
        start,
        end,
        stroke_width,
    })
}

fn read_junction(node: &Node) -> Option<Junction> {
    let position = xy_from_at(node)?;
    let diameter = node.f64_child("diameter").unwrap_or(0.0);
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("junction", "junction", &format!("{position:?}")));
    Some(Junction {
        uuid,
        position,
        diameter,
        minted: false,
    })
}

fn read_no_connect(node: &Node) -> Option<NoConnect> {
    let position = xy_from_at(node)?;
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("noconnect", "no_connect", &format!("{position:?}")));
    Some(NoConnect { uuid, position })
}

fn read_label(node: &Node, label_type: LabelType) -> Option<Label> {
    let text = node.payload_text(1)?.into_owned();
    let position = xy_from_at(node)?;
    let rotation = node
        .child("at")
        .and_then(|at| at.tail_atoms().get(2).and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);
    let mut shape = String::new();
    let mut font_size = 0.0;
    let mut justify = HAlign::Center;
    let mut justify_v = VAlign::Bottom;
    if let Some(shape_node) = node.child("shape") {
        shape = shape_node.tail_atoms().first().map(|s| s.to_string()).unwrap_or_default();
    }
    if let Some(effects) = node.child("effects") {
        if let Some(font) = effects.child("font") {
            font_size = font.f64_child("size").unwrap_or(0.0);
        }
        if let Some(just) = effects.child("justify") {
            let atoms = just.tail_atoms();
            if let Some(h) = atoms.first() {
                justify = match *h {
                    "left" => HAlign::Left,
                    "right" => HAlign::Right,
                    _ => HAlign::Center,
                };
            }
            if let Some(v) = atoms.get(1) {
                justify_v = match *v {
                    "top" => VAlign::Top,
                    "bottom" => VAlign::Bottom,
                    _ => VAlign::Center,
                };
            }
        }
    }
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("label", "label", &text));
    Some(Label {
        uuid,
        text,
        position,
        rotation,
        label_type,
        shape,
        font_size,
        justify,
        justify_v,
    })
}

fn read_bus(node: &Node) -> Option<Bus> {
    let pts = node.child("pts")?;
    let xys: Vec<_> = pts.children("xy").collect();
    if xys.len() < 2 {
        return None;
    }
    let start = xy_point(xys[0])?;
    let end = xy_point(xys[1])?;
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("bus", "bus", &format!("{start:?}-{end:?}")));
    Some(Bus { uuid, start, end })
}

fn read_bus_entry(node: &Node) -> Option<BusEntry> {
    let position = xy_from_at(node)?;
    let size = node
        .child("size")
        .map(|sz| {
            let atoms = sz.tail_atoms();
            (
                atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0),
                atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0),
            )
        })
        .unwrap_or((0.0, 0.0));
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("busentry", "bus_entry", &format!("{position:?}")));
    Some(BusEntry { uuid, position, size })
}

fn read_text_note(node: &Node) -> Option<TextNote> {
    let text = node.payload_text(1)?.into_owned();
    let position = xy_from_at(node)?;
    let rotation = node
        .child("at")
        .and_then(|at| at.tail_atoms().get(2).and_then(|s| s.parse().ok()))
        .unwrap_or(0.0);
    let mut font_size = 0.0;
    let mut justify_h = HAlign::Center;
    let mut justify_v = VAlign::Bottom;
    if let Some(effects) = node.child("effects") {
        if let Some(font) = effects.child("font") {
            font_size = font.f64_child("size").unwrap_or(0.0);
        }
        if let Some(just) = effects.child("justify") {
            let atoms = just.tail_atoms();
            if let Some(h) = atoms.first() {
                justify_h = match *h {
                    "left" => HAlign::Left,
                    "right" => HAlign::Right,
                    _ => HAlign::Center,
                };
            }
            if let Some(v) = atoms.get(1) {
                justify_v = match *v {
                    "top" => VAlign::Top,
                    "bottom" => VAlign::Bottom,
                    _ => VAlign::Center,
                };
            }
        }
    }
    let uuid = node
        .first_atom("uuid")
        .map(|u| parse_uuid(&u))
        .unwrap_or_else(|| oxide_aeda::deterministic_uuid_v5("text", "text_note", &text));
    Some(TextNote {
        uuid,
        text,
        position,
        rotation,
        font_size,
        justify_h,
        justify_v,
    })
}

// ─── Symbol libraries ───────────────────────────────────────────────────

fn read_lib_symbol(node: &Node) -> Option<LibSymbol> {
    // `(symbol "NAME" (pin_names …) (exclude_from_sim …) … (property …)
    //   (symbol "NAME_0_0" (pin …) …))` — units are nested `(symbol …)`
    // children whose first payload is the unit symbol name.
    let id = node.payload_text(1)?.into_owned();
    let mut reference = String::new();
    let mut value = String::new();
    let mut footprint = String::new();
    let mut datasheet = String::new();
    let mut pin_name_offset = 0.0;
    let mut in_bom = true;
    let mut on_board = true;
    let mut pins = Vec::new();
    if let Some(names) = node.child("pin_names") {
        pin_name_offset = names.f64_child("offset").unwrap_or(0.0);
    }
    for prop in node.children("property") {
        let Some(items) = prop.as_list() else { continue };
        let name = items.get(1).and_then(|n| n.atom_raw()).unwrap_or_default();
        let value_text = items
            .get(2)
            .and_then(|n| match n {
                Node::Atom(a) => Some(a.text().into_owned()),
                Node::List(_) => None,
            })
            .unwrap_or_default();
        match name {
            "Reference" => reference = value_text,
            "Value" => value = value_text,
            "Footprint" => footprint = value_text,
            "Datasheet" => datasheet = value_text,
            _ => {}
        }
    }
    in_bom = node
        .child("in_bom")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(true);
    on_board = node
        .child("on_board")
        .and_then(|n| n.tail_atoms().first().copied())
        .map(|a| a == "yes")
        .unwrap_or(true);
    for unit in node.children("symbol") {
        let unit_number = unit
            .payload_text(1)
            .and_then(|name| unit_from_symbol_name(&id, &name))
            .unwrap_or(0);
        for pin_node in unit.children("pin") {
            if let Some(pin) = read_pin(pin_node) {
                pins.push(LibPin {
                    unit: unit_number,
                    body_style: 1,
                    pin,
                });
            }
        }
    }
    Some(LibSymbol {
        id,
        reference,
        value,
        footprint,
        datasheet,
        description: String::new(),
        keywords: String::new(),
        fp_filters: String::new(),
        in_bom,
        on_board,
        in_pos_files: true,
        duplicate_pin_numbers_are_jumpers: false,
        graphics: Vec::new(),
        pins,
        show_pin_numbers: true,
        show_pin_names: true,
        pin_name_offset,
    })
}

fn read_pin(node: &Node) -> Option<Pin> {
    // `(pin <type> <shape> (at x y [rot]) (length l) (name "…" …) (number "1") …)`
    let type_atom = node.payload_raw(1)?;
    let shape_atom = node.payload_raw(2)?;
    let mut position = Point::ZERO;
    let mut rotation = 0.0;
    if let Some(at) = node.child("at") {
        let atoms = at.tail_atoms();
        position.x = atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        position.y = atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        rotation = atoms.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    }
    let length = node.f64_child("length").unwrap_or(0.0);
    let name = node.first_atom("name").map(|n| n.into_owned()).unwrap_or_default();
    let number = node.first_atom("number").map(|n| n.into_owned()).unwrap_or_default();
    let visible = node
        .child("effects")
        .and_then(|e| e.child("hide"))
        .map(|h| h.tail_atoms().first().copied() == Some("yes"))
        .unwrap_or(false);
    Some(Pin {
        direction: pin_direction(type_atom),
        shape_style: pin_shape(shape_atom),
        position,
        rotation,
        length,
        name,
        number,
        visible: !visible,
        name_visible: true,
        number_visible: true,
    })
}

/// KiCad pin electrical type → Oxide [`PinDirection`]. Unknown atoms
/// collapse to `Unclassified` (the reader tallies them as degraded).
fn pin_direction(atom: &str) -> PinDirection {
    match atom {
        "input" => PinDirection::Input,
        "output" => PinDirection::Output,
        "bidirectional" => PinDirection::Bidirectional,
        "tri_state" => PinDirection::ThreeStatable,
        "passive" => PinDirection::Passive,
        "power_in" => PinDirection::PowerInput,
        "power_out" => PinDirection::PowerOutput,
        "open_collector" => PinDirection::OpenDrainLow,
        "open_emitter" => PinDirection::OpenDrainHigh,
        "no_connect" => PinDirection::DoNotConnect,
        // KiCad's `free` / `unspecified` / `unconnected` all mean "the
        // author has not classified this pin" — Oxide collapses them.
        "free" | "unspecified" | "unconnected" => PinDirection::Unclassified,
        _ => PinDirection::Unclassified,
    }
}

/// KiCad pin graphic shape → Oxide [`PinShapeStyle`].
fn pin_shape(atom: &str) -> PinShapeStyle {
    match atom {
        "inverted" | "input_low" | "output_low" => PinShapeStyle::InvertedBubble,
        "clock" => PinShapeStyle::ClockTriangle,
        _ => PinShapeStyle::Plain,
    }
}

/// Unit number from a nested unit-symbol name: KiCad writes
/// `<lib-id>_<unit>_<variant>` (e.g. `GND_0_0` → unit 0). Returns `None`
/// when the suffix does not parse.
fn unit_from_symbol_name(lib_id: &str, unit_name: &str) -> Option<u32> {
    let suffix = unit_name.strip_prefix(&format!("{lib_id}_"))?;
    suffix.split('_').next()?.parse().ok()
}

// ─── Small helpers ──────────────────────────────────────────────────────

fn xy_point(node: &Node) -> Option<Point> {
    let atoms = node.tail_atoms();
    Some(Point {
        x: atoms.first().and_then(|s| s.parse().ok()).unwrap_or(0.0),
        y: atoms.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.0),
    })
}

fn xy_from_at(node: &Node) -> Option<Point> {
    xy_point(node.child("at")?)
}

/// Parse a KiCad UUID; on anything else, derive a deterministic UUIDv5 so
/// re-imports of the same file agree.
pub(crate) fn parse_uuid(text: &str) -> Uuid {
    Uuid::parse_str(text).unwrap_or_else(|_| {
        oxide_aeda::deterministic_uuid_v5("kicad-import", "uuid", text)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNTHETIC_SCH: &str = r##"
(kicad_sch
    (version 20250114)
    (generator "eeschema")
    (generator_version "9.0")
    (uuid "203cc2bf-f6fc-43f5-9a16-6804dfef98e8")
    (paper "A4")
    (title_block (title "Synthetic") (date "2026-12-26") (rev "1") (company "Oxide"))
    (lib_symbols
        (symbol "power_GND"
            (pin_names (offset 1.016))
            (in_bom yes)
            (on_board yes)
            (property "Reference" "#PWR" (at 0 0 0) (effects (font (size 1.27 1.27))))
            (property "Value" "GND" (at 0 0 0) (effects (font (size 1.27 1.27))))
            (symbol "power_GND_0_1"
                (pin power_in line (at 0 0 0) (length 2.54) (name "GND") (number "1") (effects (font (size 1.27 1.27))))
            )
        )
    )
    (symbol
        (lib_id "power:GND")
        (at 86.36 146.05 0)
        (unit 1)
        (uuid "083e79a4-747f-48eb-89ec-497063fa3806")
        (property "Reference" "#PWR03" (at 86.36 152.4 0) (effects (font (size 1.27 1.27)) (hide yes)))
        (property "Value" "GND" (at 86.36 151.13 0) (effects (font (size 1.27 1.27))))
        (fields_autoplaced yes)
    )
    (sheet
        (at 74.93 68.58)
        (size 40.64 5.08)
        (uuid "28f12a69-adb8-432e-b16f-23450e62f642")
        (property "Sheetname" "CH2" (at 74.93 67.8684 0) (effects (font (size 1.27 1.27)) (justify left bottom)))
        (property "Sheetfile" "channel_strip.kicad_sch" (at 74.93 73.66 0) (effects (font (size 1.27 1.27)) (justify left top)))
        (stroke (width 0.1524) (type solid))
        (fill (color 0 0 0 0.0000))
    )
    (sheet_instances (path "/" (page "1")))
    (wire (pts (xy 97.79 134.62) (xy 86.36 134.62)) (stroke (width 0) (type solid)) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000001"))
    (junction (at 50 50) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000002"))
    (no_connect (at 161.29 162.56) (uuid "03c2e5dd-7fb1-48fe-917d-e132c4bc099b"))
    (label "NET1" (at 10 10 0) (effects (font (size 1.27 1.27))))
    (global_label "VCC" (shape input) (at 20 20 0) (effects (font (size 1.27 1.27))))
    (HierarchicalLabel "HIER" (at 30 30 0) (effects (font (size 1.27 1.27))))
    (bus (pts (xy 1 1) (xy 2 2)) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000003"))
    (bus_entry (at 55.88 86.36) (size 2.54 2.54) (stroke (width 0) (type solid)) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000004"))
    (text "note" (at 5 5 0) (effects (font (size 1.27 1.27))) (uuid "aaaabbbb-cccc-dddd-eeee-ffff00000005"))
    (mystery_item (at 1 1))
)
"##;

    #[test]
    fn reads_every_item_family() {
        let read = read_sch_str(SYNTHETIC_SCH, "synthetic.kicad_sch").unwrap();
        let s = &read.sheet;
        assert_eq!(s.version, 20250114);
        assert_eq!(s.generator, "eeschema");
        assert_eq!(s.paper_size, "A4");
        assert_eq!(s.title_block.get("title").map(String::as_str), Some("Synthetic"));
        assert_eq!(s.symbols.len(), 1);
        assert_eq!(s.symbols[0].reference, "#PWR03");
        assert!(s.symbols[0].is_power); // lib_id "power:GND"
        assert_eq!(s.child_sheets.len(), 1);
        assert_eq!(s.child_sheets[0].name, "CH2");
        assert_eq!(s.child_sheets[0].filename, "channel_strip.kicad_sch");
        assert_eq!(s.wires.len(), 1);
        assert_eq!(s.junctions.len(), 1);
        assert_eq!(s.no_connects.len(), 1);
        assert_eq!(s.labels.len(), 3);
        assert!(s.labels.iter().any(|l| l.label_type == LabelType::Net && l.text == "NET1"));
        assert!(s.labels.iter().any(|l| l.label_type == LabelType::Global && l.shape == "input"));
        assert!(s.labels.iter().any(|l| l.label_type == LabelType::Hierarchical));
        assert_eq!(s.buses.len(), 1);
        assert_eq!(s.bus_entries.len(), 1);
        assert_eq!(s.text_notes.len(), 1);
        assert_eq!(read.sheet_instances.len(), 1);
        assert_eq!(read.sheet_instances[0].path, "/");
        // Unknown items are listed, never silent.
        assert_eq!(read.report.dropped_count("mystery_item"), 1);
    }

    #[test]
    fn lib_symbol_pins_are_read() {
        let read = read_sch_str(SYNTHETIC_SCH, "synthetic.kicad_sch").unwrap();
        let lib = read.sheet.lib_symbols.get("power_GND").expect("lib symbol");
        assert_eq!(lib.reference, "#PWR");
        assert_eq!(lib.value, "GND");
        assert_eq!(lib.pins.len(), 1);
        assert_eq!(lib.pins[0].pin.direction, PinDirection::PowerInput);
        assert_eq!(lib.pins[0].unit, 1); // "power_GND_0_1" → unit 1
        assert_eq!(lib.pins[0].pin.name, "GND");
        assert!((lib.pin_name_offset - 1.016).abs() < 1e-9);
    }

    #[test]
    fn version_classification() {
        // Legacy (below baseline) → degraded.
        let legacy = read_sch_str(
            &(SYNTHETIC_SCH.replace("(version 20250114)", "(version 20230819)")),
            "legacy.kicad_sch",
        )
        .unwrap();
        assert_eq!(legacy.report.degraded_count("file version"), 1);
        // Future (above pinned) → degraded.
        let future = read_sch_str(
            &(SYNTHETIC_SCH.replace("(version 20250114)", "(version 20260629)")),
            "future.kicad_sch",
        )
        .unwrap();
        assert_eq!(future.report.degraded_count("file version"), 1);
        // Pinned → clean.
        let pinned = read_sch_str(
            &(SYNTHETIC_SCH.replace("(version 20250114)", "(version 20260306)")),
            "pinned.kicad_sch",
        )
        .unwrap();
        assert_eq!(pinned.report.degraded_count("file version"), 0);
    }

    #[test]
    fn oxsch_projection_emits_aeda() {
        let read = read_sch_str(SYNTHETIC_SCH, "synthetic.kicad_sch").unwrap();
        let text = read.to_oxsch();
        assert!(text.starts_with("#!aeda/2"), "got: {}", &text[..text.len().min(40)]);
        assert!(text.contains("@P"));
    }

    #[test]
    fn wrong_root_is_an_error() {
        assert!(read_sch_str("(kicad_pcb (version 1))", "x").is_err());
        assert!(read_sch_str("", "x").is_err());
    }
}