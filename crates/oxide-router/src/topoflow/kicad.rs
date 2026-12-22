//! D4 — `.kicad_pcb` export for the TopoFlow verification bar.
//!
//! The D4 judge is "export to KiCad `.kicad_pcb` and run
//! `kicad-cli pcb drc --severity-all`". This module produces the KiCad
//! S-expression board so an *independent* auditor (kicad-cli, not Oxide's
//! own DRC) can confirm the inflated traces are DRC-clean.
//!
//! Layer naming follows KiCad conventions (F.Cu / InN.Cu / B.Cu) with the
//! KiCad layer index scheme (F.Cu=0, B.Cu=2, InN.Cu=4+4k); Oxide layer
//! names ("Top", "GND", …) are mapped onto them deterministically.

use oxide_types::pcb::{PadShape, PadType, PcbBoard};
use oxide_types::schematic::{LabelType, PinDirection, SchematicSheet};

/// Serialise a [`PcbBoard`] to KiCad `.kicad_pcb` S-expression text.
pub fn to_kicad_pcb(board: &PcbBoard) -> String {
    let layers = kicad_layers(board);

    let mut out = String::new();
    out.push_str("(kicad_pcb\n\t(version 20241111)\n\t(generator \"oxide-eda\")\n");
    out.push_str(&format!(
        "\t(general\n\t\t(thickness {})\n\t)\n",
        board.thickness
    ));

    // Layers — KiCad index scheme: F.Cu=0, B.Cu=2, InN.Cu=4+4k.
    // KiCad 10 syntax: `(layers (0 "F.Cu" signal) ...)` — no `layer` keyword,
    // and entries must appear in ascending index order.
    let mut sorted = layers.clone();
    sorted.sort_by_key(|l| l.index);
    out.push_str("\t(layers\n");
    for l in &sorted {
        out.push_str(&format!("\t\t({} \"{}\" {})\n", l.index, l.name, l.kind));
    }
    // Edge.Cuts is always declared so the outline can be drawn on it.
    out.push_str("\t\t(25 \"Edge.Cuts\" user)\n");
    out.push_str("\t)\n");

    // Board outline as Edge.Cuts graphics (closes the loop).
    if board.outline.len() >= 2 {
        let pts = &board.outline;
        let edges = if pts.len() >= 3 {
            pts.len()
        } else {
            pts.len() - 1
        };
        for i in 0..edges {
            let a = &pts[i];
            let b = &pts[(i + 1) % pts.len()];
            out.push_str(&format!(
                "\t(gr_line (start {} {}) (end {} {})\n\t\t(stroke (width 0.05) (type default))\n\t\t(layer \"Edge.Cuts\")\n\t\t(uuid \"{}\")\n\t)\n",
                a.x, a.y, b.x, b.y, uuid::Uuid::now_v7()
            ));
        }
    }

    // Nets — KiCad convention: `(net 0 "")` is the unconnected net, then
    // every named net renumbered from 1. Items reference nets by NAME.
    out.push_str("\t(net 0 \"\")\n");
    let mut next_code = 1u32;
    for n in &board.nets {
        if n.name.is_empty() {
            continue; // unconnected
        }
        out.push_str(&format!("\t(net {} \"{}\")\n", next_code, n.name));
        next_code += 1;
    }

    // Net classes: a single "Default" class with the board's design rules.
    // KiCad 10 keys: clearance / trace_width / via_dia / via_drill, and the
    // class carries BOTH a name and a description string.
    let (clearance, via_d, via_drill) = board
        .setup
        .as_ref()
        .map(|s| (s.clearance, s.via_diameter, s.via_drill))
        .unwrap_or((0.2, 0.6, 0.3));
    let clearance = if clearance > 0.0 { clearance } else { 0.2 };
    let via_d = if via_d > 0.0 { via_d } else { 0.6 };
    let via_drill = if via_drill > 0.0 { via_drill } else { 0.3 };
    out.push_str(&format!(
        "\t(net_class \"Default\" \"Oxide default\"\n\t\t(clearance {clearance})\n\t\t(trace_width {clearance})\n\t\t(via_dia {via_d})\n\t\t(via_drill {via_drill})\n\t)\n"
    ));

    // Footprints + pads.
    for fp in &board.footprints {
        let fp_layer = map_layer_name(fp.layer.as_str(), &layers);
        out.push_str(&format!(
            "\t(footprint \"{}\"\n\t\t(layer \"{}\")\n\t\t(uuid \"{}\")\n\t\t(at {} {})\n\t\t(property \"Reference\" \"{}\")\n\t\t(property \"Value\" \"{}\")\n",
            fp.footprint_id, fp_layer, fp.uuid, fp.position.x, fp.position.y, fp.reference, fp.value
        ));
        for pad in &fp.pads {
            let at_x = pad.position.x - fp.position.x;
            let at_y = pad.position.y - fp.position.y;
            // KiCad 10 references nets by name: `(net "SIG")`.
            let net_ref = pad
                .net
                .as_ref()
                .map(|n| format!("\n\t\t\t(net \"{}\")", n.name));
            match pad.pad_type {
                PadType::Thru | PadType::NpThru => {
                    let drill = pad.drill.as_ref().map(|d| d.diameter).unwrap_or(0.3);
                    out.push_str(&format!(
                        "\t\t(pad \"{}\" thru_hole {} (at {} {})\n\t\t\t(size {} {})\n\t\t\t(drill {drill})\n\t\t\t(layers \"*.Cu\"){}\n\t\t)\n",
                        pad.number,
                        pad_shape_name(pad.shape),
                        at_x,
                        at_y,
                        pad.size.x,
                        pad.size.y,
                        net_ref.unwrap_or_default()
                    ));
                }
                _ => {
                    let pad_layer = pad
                        .layers
                        .first()
                        .map(|l| map_layer_name(l, &layers))
                        .unwrap_or_else(|| fp_layer.clone());
                    out.push_str(&format!(
                        "\t\t(pad \"{}\" smd {} (at {} {})\n\t\t\t(size {} {})\n\t\t\t(layers \"{}\"){}\n\t\t)\n",
                        pad.number,
                        pad_shape_name(pad.shape),
                        at_x,
                        at_y,
                        pad.size.x,
                        pad.size.y,
                        pad_layer,
                        net_ref.unwrap_or_default()
                    ));
                }
            }
        }
        out.push_str("\t)\n");
    }

    // Segments (traces). KiCad 10 references nets by name.
    for s in &board.segments {
        out.push_str(&format!(
            "\t(segment (start {} {}) (end {} {})\n\t\t(width {})\n\t\t(layer \"{}\")\n\t\t(net \"{}\")\n\t\t(uuid \"{}\")\n\t)\n",
            s.start.x,
            s.start.y,
            s.end.x,
            s.end.y,
            s.width,
            map_layer_name(&s.layer, &layers),
            net_name(board, s.net),
            s.uuid
        ));
    }

    // Vias.
    for v in &board.vias {
        let via_layers = if v.layers.is_empty() {
            vec!["F.Cu".to_string(), "B.Cu".to_string()]
        } else {
            v.layers
                .iter()
                .map(|l| map_layer_name(l, &layers))
                .collect()
        };
        let layer_list = via_layers
            .iter()
            .map(|l| format!("\"{l}\""))
            .collect::<Vec<_>>()
            .join(" ");
        out.push_str(&format!(
            "\t(via (at {} {})\n\t\t(size {})\n\t\t(drill {})\n\t\t(layers {})\n\t\t(net \"{}\")\n\t\t(uuid \"{}\")\n\t)\n",
            v.position.x,
            v.position.y,
            v.diameter,
            v.drill,
            layer_list,
            net_name(board, v.net),
            v.uuid
        ));
    }

    out.push_str(")\n");
    out
}

/// Serialise a [`SchematicSheet`] to KiCad `.kicad_sch` S-expression
/// text (KiCad 10 syntax — the shape `oxide-sexpr-importer` reads
/// back). I1 — the KiCad export, schematic side, mirroring
/// [`to_kicad_pcb`].
///
/// Documented round-trip losses (the importer's read surface): symbol
/// mirror flags, `is_power`, `dnp`/`in_bom`/`on_board`/
/// `exclude_from_sim`/`locked`, `custom_properties`, `pin_uuids`,
/// `instances`, child-sheet pins/instances, `LabelType::Power` (KiCad
/// has no separate power-label tag — reads back as Net), non-KiCad pin
/// directions (ThreeStatable/GroundReference/Differential/Clock/… read
/// back as Passive), and every UUID (re-minted on import).
pub fn to_kicad_sch(sheet: &SchematicSheet) -> String {
    let mut out = String::new();
    out.push_str("(kicad_sch\n\t(version 20241111)\n\t(generator \"oxide-eda\")\n");

    // Library symbols with pins (the importer reads id + pins).
    if !sheet.lib_symbols.is_empty() {
        out.push_str("\t(lib_symbols\n");
        // Deterministic order regardless of HashMap iteration.
        let mut syms: Vec<_> = sheet.lib_symbols.values().collect();
        syms.sort_by(|a, b| a.id.cmp(&b.id));
        for ls in syms {
            out.push_str(&format!("\t\t(symbol \"{}\"\n", esc_kicad(&ls.id)));
            for (key, val) in [
                ("Reference", &ls.reference),
                ("Value", &ls.value),
                ("Footprint", &ls.footprint),
                ("Datasheet", &ls.datasheet),
            ] {
                if !val.is_empty() {
                    out.push_str(&format!(
                        "\t\t\t(property \"{key}\" \"{}\")\n",
                        esc_kicad(val)
                    ));
                }
            }
            for lp in &ls.pins {
                let dir = pin_direction_atom(lp.pin.direction);
                out.push_str(&format!(
                    "\t\t\t(pin {} (at {} {} {}) (length {})",
                    dir, lp.pin.position.x, lp.pin.position.y, lp.pin.rotation, lp.pin.length
                ));
                if !lp.pin.name.is_empty() {
                    out.push_str(&format!(" (name \"{}\")", esc_kicad(&lp.pin.name)));
                }
                if !lp.pin.number.is_empty() {
                    out.push_str(&format!(" (number \"{}\")", esc_kicad(&lp.pin.number)));
                }
                out.push_str(")\n");
            }
            out.push_str("\t\t)\n");
        }
        out.push_str("\t)\n");
    }

    // Placed symbols — the importer reads lib_id, at (pos+rotation),
    // unit, and the Reference/Value/Footprint/Datasheet + extra
    // properties.
    for sym in &sheet.symbols {
        out.push_str(&format!(
            "\t(symbol\n\t\t(lib_id \"{}\")\n\t\t(at {} {} {})\n\t\t(unit {})\n",
            esc_kicad(&sym.lib_id),
            sym.position.x,
            sym.position.y,
            sym.rotation,
            sym.unit
        ));
        for (key, val) in [
            ("Reference", &sym.reference),
            ("Value", &sym.value),
            ("Footprint", &sym.footprint),
            ("Datasheet", &sym.datasheet),
        ] {
            out.push_str(&format!(
                "\t\t(property \"{key}\" \"{}\")\n",
                esc_kicad(val)
            ));
        }
        // Extra user properties — deterministic key order.
        let mut extra: Vec<_> = sym.fields.iter().collect();
        extra.sort_by(|a, b| a.0.cmp(b.0));
        for (k, v) in extra {
            out.push_str(&format!(
                "\t\t(property \"{}\" \"{}\")\n",
                esc_kicad(k),
                esc_kicad(v)
            ));
        }
        out.push_str(&format!("\t\t(uuid \"{}\")\n\t)\n", sym.uuid));
    }

    // Wires — `(wire (pts (xy x y) (xy x y)) (stroke …) (uuid …))`.
    for w in &sheet.wires {
        out.push_str(&format!(
            "\t(wire\n\t\t(pts (xy {} {}) (xy {} {}))\n\t\t(stroke (width {}) (type default))\n\t\t(uuid \"{}\")\n\t)\n",
            w.start.x, w.start.y, w.end.x, w.end.y, w.stroke_width, w.uuid
        ));
    }

    // Junctions.
    for j in &sheet.junctions {
        out.push_str(&format!(
            "\t(junction (at {} {}) (diameter {}) (color 0 0 0 0) (uuid \"{}\"))\n",
            j.position.x, j.position.y, j.diameter, j.uuid
        ));
    }

    // No-connect flags.
    for nc in &sheet.no_connects {
        out.push_str(&format!(
            "\t(no_connect (at {} {}) (uuid \"{}\"))\n",
            nc.position.x, nc.position.y, nc.uuid
        ));
    }

    // Labels — tag by type. `LabelType::Power` emits as a plain label
    // (documented loss: KiCad has no separate power-label tag).
    for l in &sheet.labels {
        let tag = match l.label_type {
            LabelType::Net => "label",
            LabelType::Global => "global_label",
            LabelType::Hierarchical => "hierarchical_label",
            LabelType::Power => "label",
        };
        out.push_str(&format!(
            "\t({} \"{}\" (at {} {} {}))\n",
            tag,
            esc_kicad(&l.text),
            l.position.x,
            l.position.y,
            l.rotation
        ));
    }

    // Child sheets — name/filename ride as Sheetname/Sheetfile
    // properties (the importer's read surface).
    for cs in &sheet.child_sheets {
        out.push_str(&format!(
            "\t(sheet\n\t\t(at {} {})\n\t\t(size {} {})\n\t\t(property \"Sheetname\" \"{}\")\n\t\t(property \"Sheetfile\" \"{}\")\n\t\t(uuid \"{}\")\n\t)\n",
            cs.position.x,
            cs.position.y,
            cs.size.0,
            cs.size.1,
            esc_kicad(&cs.name),
            esc_kicad(&cs.filename),
            cs.uuid
        ));
    }

    out.push(')');
    out
}

/// Escape a string for KiCad S-expression atoms/strings.
fn esc_kicad(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// KiCad pin-direction atom for a [`PinDirection`]. The importer reads
/// six atoms back; the rest collapse to `passive` (documented loss).
fn pin_direction_atom(dir: PinDirection) -> &'static str {
    match dir {
        PinDirection::Input => "input",
        PinDirection::Output => "output",
        PinDirection::Bidirectional => "bidirectional",
        PinDirection::PowerInput => "power_in",
        PinDirection::PowerOutput => "power_out",
        PinDirection::OpenDrainLow => "open_collector",
        PinDirection::Passive => "passive",
        _ => "passive",
    }
}

/// Look up a net's name by board net number (empty for unknown/unconnected).
fn net_name(board: &PcbBoard, number: u32) -> String {
    board
        .nets
        .iter()
        .find(|n| n.number == number)
        .map(|n| n.name.clone())
        .unwrap_or_default()
}

/// One KiCad-convention layer: index + name + type.
#[derive(Clone)]
struct KiCadLayer {
    index: u32,
    name: String,
    kind: &'static str,
}

/// Map board layers onto KiCad layer names/indices.
///
/// - "Top"/"F.Cu"/"Top Layer" → `F.Cu` (index 0)
/// - "Bottom"/"B.Cu"/"Bottom Layer" → `B.Cu` (index 2)
/// - everything else → `In1.Cu`, `In2.Cu`, … (indices 4, 8, …) in board order
fn kicad_layers(board: &PcbBoard) -> Vec<KiCadLayer> {
    let mut out = Vec::with_capacity(board.layers.len());
    let mut inner_n = 0u32;
    for l in &board.layers {
        let lower = l.name.to_ascii_lowercase();
        if lower == "top" || lower == "top layer" || lower == "f.cu" {
            out.push(KiCadLayer {
                index: 0,
                name: "F.Cu".into(),
                kind: "signal",
            });
        } else if lower == "bottom" || lower == "bottom layer" || lower == "b.cu" {
            out.push(KiCadLayer {
                index: 2,
                name: "B.Cu".into(),
                kind: "signal",
            });
        } else {
            inner_n += 1;
            out.push(KiCadLayer {
                index: 4 + 4 * (inner_n - 1),
                name: format!("In{inner_n}.Cu"),
                kind: if l.layer_type.eq_ignore_ascii_case("plane") {
                    "plane"
                } else {
                    "signal"
                },
            });
        }
    }
    out
}

/// Resolve an Oxide layer name to its KiCad name.
///
/// Handles Oxide aliases ("Top", "Bottom", "Top Layer", …) directly, then
/// falls back to the mapped KiCad layer list, then F.Cu.
fn map_layer_name(name: &str, layers: &[KiCadLayer]) -> String {
    let lower = name.to_ascii_lowercase();
    if lower == "top" || lower == "top layer" || lower == "f.cu" {
        return "F.Cu".to_string();
    }
    if lower == "bottom" || lower == "bottom layer" || lower == "b.cu" {
        return "B.Cu".to_string();
    }
    layers
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(name))
        .map(|l| l.name.clone())
        .unwrap_or_else(|| "F.Cu".to_string())
}

fn pad_shape_name(shape: PadShape) -> &'static str {
    match shape {
        PadShape::Circle => "circle",
        PadShape::Rect => "rect",
        PadShape::Oval => "oval",
        PadShape::RoundRect => "roundrect",
        PadShape::Trapezoid => "trapezoid",
        PadShape::Custom => "custom",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{Footprint, LayerDef, NetDef, Pad, PadNet, Point};
    use oxide_types::schematic::{FillType, HAlign, VAlign};
    use uuid::Uuid;

    fn mini_board() -> PcbBoard {
        PcbBoard {
            uuid: uuid::Uuid::now_v7(),
            version: 1,
            generator: "d4-test".to_string(),
            thickness: 1.6,
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(100.0, 80.0),
                Point::new(0.0, 80.0),
            ],
            layers: vec![
                LayerDef {
                    id: 0,
                    name: "Top".to_string(),
                    layer_type: "signal".to_string(),
                },
                LayerDef {
                    id: 1,
                    name: "GND".to_string(),
                    layer_type: "plane".to_string(),
                },
            ],
            nets: vec![
                NetDef {
                    number: 0,
                    name: "GND".to_string(),
                },
                NetDef {
                    number: 1,
                    name: "SIG".to_string(),
                },
            ],
            footprints: vec![Footprint {
                uuid: uuid::Uuid::now_v7(),
                reference: "U1".to_string(),
                value: "IC".to_string(),
                footprint_id: "SOIC8".to_string(),
                position: Point::new(50.0, 40.0),
                rotation: 0.0,
                layer: "Top".to_string(),
                locked: false,
                pads: vec![Pad {
                    uuid: uuid::Uuid::now_v7(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(45.0, 40.0),
                    size: Point::new(0.5, 1.0),
                    drill: None,
                    layers: vec!["Top".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "SIG".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: oxide_types::pcb::TestpointKind::None,
                }],
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
            }],
                    uuid: uuid::Uuid::now_v7(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(45.0, 40.0),
                    size: Point::new(0.5, 1.0),
                    drill: None,
                    layers: vec!["Top".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "SIG".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: oxide_types::pcb::TestpointKind::None,
                }],
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
            }],
            segments: vec![oxide_types::pcb::Segment {
                uuid: uuid::Uuid::now_v7(),
                start: Point::new(45.0, 40.0),
                end: Point::new(60.0, 40.0),
                width: 0.25,
                layer: "Top".to_string(),
                net: 1,
            }],
            vias: vec![oxide_types::pcb::Via {
                uuid: uuid::Uuid::now_v7(),
                position: Point::new(50.0, 20.0),
                diameter: 0.6,
                drill: 0.3,
                layers: vec!["Top".to_string(), "Bottom".to_string()],
                net: 0,
                via_type: oxide_types::pcb::ViaType::Through,
                back_drill_depth_um: None,
                via_type: oxide_types::pcb::ViaType::Through,
                via_span: None,
                back_drill_depth_um: None,
            }],
            zones: Vec::new(),
            graphics: Vec::new(),
            texts: Vec::new(),
            flex_substacks: Vec::new(),
            flex_notes: Vec::new(),
            setup: None,
        }
    }

    #[test]
    fn kicad_pcb_export_contains_all_sections() {
        let text = to_kicad_pcb(&mini_board());
        assert!(text.starts_with("(kicad_pcb"));
        assert!(text.contains("(thickness 1.6)"));
        assert!(text.contains("(0 \"F.Cu\" signal)"));
        assert!(text.contains("(4 \"In1.Cu\" plane)"));
        // Nets: `(net 0 "")` unconnected, then named nets renumbered from 1.
        assert!(text.contains("(net 0 \"\")"));
        assert!(text.contains("(net 1 \"GND\")"));
        assert!(text.contains("(net 2 \"SIG\")"));
        assert!(text.contains("(net_class \"Default\""));
        assert!(text.contains("(footprint \"SOIC8\""));
        assert!(text.contains("(pad \"1\" smd rect"));
        // Items reference nets by name (KiCad 10 convention).
        assert!(text.contains("(net \"SIG\")"));
        assert!(text.contains("(segment (start 45 40)"));
        assert!(text.contains("(via (at 50 20)"));
        assert!(text.trim_end().ends_with(')'));
    }

    /// D4 judge: the routed TopoFlow board exports to `.kicad_pcb` and the
    /// *independent* auditor `kicad-cli pcb drc --severity-all` accepts it.
    /// D4.2 bar: 0 errors, 0 unconnected. D4.5 timing bar: <60 s.
    ///
    /// The fixture uses thru-hole pads so every pad connects on every copper
    /// layer regardless of which layer TopoFlow's homotopy routes a net on.
    #[test]
    fn d4_judge_kicad_cli_drc_on_routed_board() {
        let started = std::time::Instant::now();

        let mut board = d4_board();
        let engine = crate::RoutingEngine::new(
            std::sync::Arc::new(oxide_rules::ConstraintManager::standard_default()),
            &board,
        );
        let written = engine
            .route_topoflow(&mut board, &super::super::phase1::Phase1Config::default())
            .expect("topoflow route");
        assert!(written > 0, "traces written");

        let text = to_kicad_pcb(&board);
        let path = std::env::temp_dir().join("oxide_d4_judge.kicad_pcb");
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, &text).expect("write kicad_pcb");

        let rpt = path.with_extension("drc.rpt");
        let output = std::process::Command::new("kicad-cli")
            .args([
                "pcb",
                "drc",
                "--severity-all",
                "--output",
                rpt.to_str().unwrap(),
                path.to_str().unwrap(),
            ])
            .output();
        let output = match output {
            Ok(o) => o,
            Err(e) => {
                // The judge binary is optional on machines without KiCad.
                eprintln!("D4 judge skipped: kicad-cli unavailable ({e})");
                return;
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        assert!(
            !stderr.contains("Failed to load"),
            "kicad-cli failed to load the board:\n{stderr}"
        );

        // Unconnected items come straight from stdout.
        let unconnected: usize = stdout
            .lines()
            .find_map(|l| {
                l.strip_prefix("Found ")
                    .and_then(|r| r.split(" unconnected").next())
                    .and_then(|n| n.trim().parse().ok())
            })
            .unwrap_or(usize::MAX);

        // Errors vs warnings: parse the severity of each violation in the report.
        let report = std::fs::read_to_string(&rpt).unwrap_or_default();
        let errors = report.matches("; error").count();
        let warnings = report.matches("; warning").count();

        assert_eq!(
            errors, 0,
            "kicad-cli DRC found {errors} error(s) ({warnings} warning(s))\n{report}"
        );
        assert_eq!(
            unconnected, 0,
            "kicad-cli found {unconnected} unconnected item(s)\n{stdout}"
        );

        // D4.5 — the whole export + external DRC must stay under 60 s.
        let elapsed = started.elapsed();
        assert!(
            elapsed.as_secs() < 60,
            "D4.5 timing bar: export + kicad-cli DRC took {:?} (>= 60 s)",
            elapsed
        );
    }

    /// D4 fixture board: 3-layer stackup (Top signal / GND plane / Bottom
    /// signal), two footprints with thru-hole pads, one high-speed net
    /// (DDR_DQ0) and one power net (GND).
    fn d4_board() -> PcbBoard {
        use oxide_types::pcb::DrillDef;

        fn tht_pad(number: &str, at: (f64, f64), net: (u32, &str)) -> Pad {
            Pad {
                uuid: uuid::Uuid::now_v7(),
                number: number.to_string(),
                pad_type: PadType::Thru,
                shape: PadShape::Rect,
                position: Point::new(at.0, at.1),
                size: Point::new(1.0, 1.0),
                drill: Some(DrillDef {
                    diameter: 0.3,
                    shape: String::new(),
                }),
                layers: vec!["*.Cu".to_string()],
                net: Some(PadNet {
                    number: net.0,
                    name: net.1.to_string(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            }
            Pad {
                uuid: uuid::Uuid::now_v7(),
                number: number.to_string(),
                pad_type: PadType::Thru,
                shape: PadShape::Rect,
                position: Point::new(at.0, at.1),
                size: Point::new(1.0, 1.0),
                drill: Some(DrillDef {
                    diameter: 0.3,
                    shape: String::new(),
                }),
                layers: vec!["*.Cu".to_string()],
                net: Some(PadNet {
                    number: net.0,
                    name: net.1.to_string(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            }
        }
                uuid: uuid::Uuid::now_v7(),
                number: number.to_string(),
                pad_type: PadType::Thru,
                shape: PadShape::Rect,
                position: Point::new(at.0, at.1),
                size: Point::new(1.0, 1.0),
                drill: Some(DrillDef {
                    diameter: 0.3,
                    shape: String::new(),
                }),
                layers: vec!["*.Cu".to_string()],
                net: Some(PadNet {
                    number: net.0,
                    name: net.1.to_string(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            }
        }

        PcbBoard {
            uuid: uuid::Uuid::now_v7(),
            version: 1,
            generator: "d4-judge".to_string(),
            thickness: 1.6,
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(100.0, 80.0),
                Point::new(0.0, 80.0),
            ],
            layers: vec![
                LayerDef {
                    id: 0,
                    name: "Top".to_string(),
                    layer_type: "signal".to_string(),
                },
                LayerDef {
                    id: 1,
                    name: "GND".to_string(),
                    layer_type: "plane".to_string(),
                },
                LayerDef {
                    id: 2,
                    name: "Bottom".to_string(),
                    layer_type: "signal".to_string(),
                },
            ],
            nets: vec![
                NetDef {
                    number: 0,
                    name: "GND".to_string(),
                },
                NetDef {
                    number: 1,
                    name: "DDR_DQ0".to_string(),
                },
            ],
            footprints: vec![
                Footprint {
                    uuid: uuid::Uuid::now_v7(),
                    reference: "U1".to_string(),
                    value: "MCU".to_string(),
                    footprint_id: "QFP48".to_string(),
                    position: Point::new(40.0, 40.0),
                    rotation: 0.0,
                    layer: "Top".to_string(),
                    locked: false,
                    pads: vec![
                        tht_pad("1", (35.0, 40.0), (1, "DDR_DQ0")),
                        tht_pad("2", (35.0, 30.0), (0, "GND")),
                    ],
                    graphics: Vec::new(),
                    properties: Vec::new(),
                    bodies: Vec::new(),
                },
                Footprint {
                    uuid: uuid::Uuid::now_v7(),
                    reference: "U2".to_string(),
                    value: "DDR".to_string(),
                    footprint_id: "SOIC8".to_string(),
                    position: Point::new(60.0, 40.0),
                    rotation: 0.0,
                    layer: "Top".to_string(),
                    locked: false,
                    pads: vec![
                        tht_pad("1", (65.0, 40.0), (1, "DDR_DQ0")),
                        tht_pad("2", (65.0, 30.0), (0, "GND")),
                    ],
                    graphics: Vec::new(),
                    properties: Vec::new(),
                    bodies: Vec::new(),
                },
            ],
            segments: Vec::new(),
            vias: Vec::new(),
            zones: Vec::new(),
            graphics: Vec::new(),
            texts: Vec::new(),
            flex_substacks: Vec::new(),
            flex_notes: Vec::new(),
            setup: None,
        }
    }

    /// I1 judge — schematic round-trip: `.kicad_sch` export →
    /// `oxide-sexpr-importer` parse → the read surface survives: the
    /// symbol with all four standard properties plus an extra user
    /// property, wires, net/global/hierarchical labels, junctions,
    /// no-connects, child sheets, and lib-symbol pins. Losses are
    /// documented on `to_kicad_sch`.
    #[test]
    fn kicad_sch_round_trip_survives_the_read_surface() {
        use oxide_types::schematic::{
            ChildSheet, Junction, Label, LabelType, LibPin, LibSymbol, NoConnect, Pin,
            PinDirection, PinShapeStyle, SchematicSheet, Symbol, Wire,
        };

        let mut sheet = SchematicSheet::empty();
        // Lib symbol with two pins (one survives the direction atoms).
        sheet.lib_symbols.insert(
            "Device:R".to_string(),
            LibSymbol {
                id: "Device:R".to_string(),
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
                graphics: Vec::new(),
                pins: vec![
                    LibPin {
                        unit: 1,
                        body_style: 1,
                        pin: Pin {
                            direction: PinDirection::Passive,
                            shape_style: PinShapeStyle::Plain,
                            position: Point::new(0.0, -2.54),
                            rotation: 90.0,
                            length: 2.54,
                            name: String::new(),
                            number: "1".to_string(),
                            visible: true,
                            name_visible: true,
                            number_visible: true,
                        },
                    },
                    LibPin {
                        unit: 1,
                        body_style: 1,
                        pin: Pin {
                            direction: PinDirection::Input,
                            shape_style: PinShapeStyle::Plain,
                            position: Point::new(0.0, 2.54),
                            rotation: 270.0,
                            length: 2.54,
                            name: "EN".to_string(),
                            number: "2".to_string(),
                            visible: true,
                            name_visible: true,
                            number_visible: true,
                        },
                    },
                ],
                show_pin_numbers: true,
                show_pin_names: true,
                pin_name_offset: 0.0,
            },
        );
        // Placed symbol with every property the importer reads.
        let mut sym = Symbol::empty();
        sym.lib_id = "Device:R".to_string();
        sym.reference = "R1".to_string();
        sym.value = "10k".to_string();
        sym.footprint = "Resistor_SMD:R_0603_1608Metric".to_string();
        sym.datasheet = "~".to_string();
        sym.position = Point::new(50.0, 40.0);
        sym.rotation = 90.0;
        sym.unit = 1;
        sym.fields
            .insert("Manufacturer".to_string(), "Yageo".to_string());
        sheet.symbols.push(sym);
        // Wire, junction, no-connect.
        sheet.wires.push(Wire {
            uuid: Uuid::now_v7(),
            start: Point::new(10.0, 20.0),
            end: Point::new(30.0, 20.0),
            stroke_width: 0.15,
        });
        sheet.junctions.push(Junction {
            uuid: Uuid::now_v7(),
            position: Point::new(20.0, 20.0),
            diameter: 0.0,
            minted: false,
        });
        sheet.no_connects.push(NoConnect {
            uuid: Uuid::now_v7(),
            position: Point::new(70.0, 60.0),
        });
        // Three label types (Power emits as a plain label — documented).
        for (label_type, text) in [
            (LabelType::Net, "SIG_A"),
            (LabelType::Global, "VCC"),
            (LabelType::Hierarchical, "SUB"),
        ] {
            sheet.labels.push(Label {
                uuid: Uuid::now_v7(),
                text: text.to_string(),
                position: Point::new(40.0, 30.0),
                rotation: 0.0,
                label_type,
                shape: String::new(),
                font_size: 1.27,
                justify: HAlign::Left,
                justify_v: VAlign::Bottom,
            });
        }
        // Child sheet.
        sheet.child_sheets.push(ChildSheet {
            uuid: Uuid::now_v7(),
            name: "Power Tree".to_string(),
            filename: "power.kicad_sch".to_string(),
            position: Point::new(60.0, 50.0),
            size: (30.0, 20.0),
            stroke_width: 0.15,
            fill: FillType::None,
            stroke_color: None,
            fill_color: None,
            fields_autoplaced: false,
            pins: Vec::new(),
            instances: Vec::new(),
        });

        let text = to_kicad_sch(&sheet);
        assert!(text.starts_with("(kicad_sch"), "KiCad 10 root");
        assert!(text.contains("(version 20241111)"));

        let back = oxide_sexpr_importer::parse_sexpr_schematic(&text)
            .expect("parse_sexpr_schematic must read the export");

        // Symbol: every property the exporter wrote survives.
        assert_eq!(back.symbols.len(), 1);
        let s = &back.symbols[0];
        assert_eq!(s.lib_id, "Device:R");
        assert_eq!(s.reference, "R1");
        assert_eq!(s.value, "10k");
        assert_eq!(s.footprint, "Resistor_SMD:R_0603_1608Metric");
        assert_eq!(s.datasheet, "~");
        assert!((s.position.x - 50.0).abs() < 1e-9 && (s.position.y - 40.0).abs() < 1e-9);
        assert!((s.rotation - 90.0).abs() < 1e-9);
        assert_eq!(s.unit, 1);
        assert_eq!(
            s.fields.get("Manufacturer").map(|v| v.as_str()),
            Some("Yageo"),
            "extra user properties round-trip"
        );

        // Wire / junction / no-connect.
        assert_eq!(back.wires.len(), 1);
        assert!((back.wires[0].start.x - 10.0).abs() < 1e-9);
        assert!((back.wires[0].end.x - 30.0).abs() < 1e-9);
        assert_eq!(back.junctions.len(), 1);
        assert!((back.junctions[0].position.x - 20.0).abs() < 1e-9);
        assert_eq!(back.no_connects.len(), 1);
        assert!((back.no_connects[0].position.x - 70.0).abs() < 1e-9);

        // Labels: net / global / hierarchical survive by type.
        assert_eq!(back.labels.len(), 3);
        let find = |t: LabelType| {
            back.labels
                .iter()
                .find(|l| l.label_type == t)
                .unwrap_or_else(|| panic!("label {t:?} must survive"))
        };
        assert_eq!(find(LabelType::Net).text, "SIG_A");
        assert_eq!(find(LabelType::Global).text, "VCC");
        assert_eq!(find(LabelType::Hierarchical).text, "SUB");

        // Child sheet: name/filename/position/size.
        assert_eq!(back.child_sheets.len(), 1);
        let cs = &back.child_sheets[0];
        assert_eq!(cs.name, "Power Tree");
        assert_eq!(cs.filename, "power.kicad_sch");
        assert!((cs.position.x - 60.0).abs() < 1e-9);
        assert!((cs.size.0 - 30.0).abs() < 1e-9 && (cs.size.1 - 20.0).abs() < 1e-9);

        // Lib symbol: id + pins (direction atoms that KiCad names).
        let ls = back.lib_symbols.get("Device:R").expect("lib symbol");
        assert_eq!(ls.pins.len(), 2);
        let pin1 = ls.pins.iter().find(|p| p.pin.number == "1").expect("pin 1");
        assert_eq!(pin1.pin.direction, PinDirection::Passive);
        let pin2 = ls.pins.iter().find(|p| p.pin.number == "2").expect("pin 2");
        assert_eq!(pin2.pin.direction, PinDirection::Input);
        assert_eq!(pin2.pin.name, "EN");
    }

    /// I1 judge — PCB round-trip: `.kicad_pcb` export →
    /// `parse_sexpr_pcb` → thickness, layers, nets (by name — KiCad's
    /// net-0 convention shifts numbers, documented), footprints with
    /// pads (net by name), segments and vias survive.
    #[test]
    fn kicad_pcb_round_trip_survives_the_read_surface() {
        let board = mini_board();
        let text = to_kicad_pcb(&board);
        let back = oxide_sexpr_importer::parse_sexpr_pcb(&text)
            .expect("parse_sexpr_pcb must read the export");

        assert!((back.thickness - 1.6).abs() < 1e-9, "thickness");
        // Layers: names + types survive the KiCad mapping (the exporter
        // writes KiCad's own layer names — F.Cu / In1.Cu / Edge.Cuts).
        assert!(
            back.layers
                .iter()
                .any(|l| l.name == "F.Cu" && l.layer_type == "signal"),
            "F.Cu signal layer: {:?}",
            back.layers
        );
        assert!(
            back.layers
                .iter()
                .any(|l| l.name == "In1.Cu" && l.layer_type == "plane"),
            "In1.Cu plane layer"
        );
        // Nets: by name. (Numbers shift: KiCad reserves net 0 for
        // unconnected, so GND 0 → 1, SIG 1 → 2 — documented loss.)
        assert!(back.nets.iter().any(|n| n.name == "GND"));
        assert!(back.nets.iter().any(|n| n.name == "SIG"));
        // Footprint + pad (net referenced by name).
        assert_eq!(back.footprints.len(), 1);
        let fp = &back.footprints[0];
        assert_eq!(fp.reference, "U1");
        assert_eq!(fp.value, "IC");
        assert_eq!(fp.footprint_id, "SOIC8");
        assert!((fp.position.x - 50.0).abs() < 1e-6 && (fp.position.y - 40.0).abs() < 1e-6);
        assert_eq!(fp.pads.len(), 1);
        let pad = &fp.pads[0];
        assert_eq!(pad.number, "1");
        assert_eq!(pad.pad_type, PadType::Smd);
        assert_eq!(pad.shape, PadShape::Rect);
        assert!((pad.size.x - 0.5).abs() < 1e-6 && (pad.size.y - 1.0).abs() < 1e-6);
        assert_eq!(
            pad.net.as_ref().map(|n| n.name.as_str()),
            Some("SIG"),
            "pad net survives by name"
        );
        // Segment.
        assert_eq!(back.segments.len(), 1);
        let seg = &back.segments[0];
        assert!((seg.start.x - 45.0).abs() < 1e-6 && (seg.end.x - 60.0).abs() < 1e-6);
        assert!((seg.width - 0.25).abs() < 1e-6);
        // Via.
        assert_eq!(back.vias.len(), 1);
        let via = &back.vias[0];
        assert!((via.position.x - 50.0).abs() < 1e-6 && (via.position.y - 20.0).abs() < 1e-6);
        assert!((via.diameter - 0.6).abs() < 1e-6 && (via.drill - 0.3).abs() < 1e-6);
    }
}
