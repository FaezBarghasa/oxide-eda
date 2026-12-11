use oxide_sexpr_importer::{parse_sexpr_pcb, parse_sexpr_project, parse_sexpr_schematic};

#[test]
fn parses_sexpr_pcb_board() {
    let src = r#"(oxide_pcb (version 20240101)
      (general (thickness 1.6))
      (layers (0 "F.Cu" signal) (31 "B.Cu" signal))
      (net 0 "")
      (net 1 "GND")
      (gr_rect (start 0 0) (end 50 40) (layer "Edge.Cuts"))
      (footprint "Package_SO:SOIC-8" (layer "F.Cu") (at 20 15 90)
        (property "Reference" "U1")
        (property "Value" "LM358")
        (pad "1" smd roundrect (at -2.0 -1.5) (size 1.2 0.6) (layers "F.Cu") (net 1 "GND") (roundrect_rratio 0.25))
      )
      (segment (start 18 13.5) (end 25 13.5) (width 0.25) (layer "F.Cu") (net 1))
      (via (at 25 13.5) (size 0.6) (drill 0.3) (layers "F.Cu" "B.Cu") (net 1))
    )"#;

    let board = parse_sexpr_pcb(src).expect("parse sexpr pcb");
    assert_eq!(board.thickness, 1.6);
    assert_eq!(board.layers.len(), 2);
    assert_eq!(board.nets.len(), 2);
    assert_eq!(board.outline.len(), 4);
    assert_eq!(board.footprints.len(), 1);
    assert_eq!(board.footprints[0].reference, "U1");
    assert_eq!(board.footprints[0].rotation, 90.0);
    assert_eq!(board.footprints[0].pads.len(), 1);
    assert_eq!(board.segments.len(), 1);
    assert_eq!(board.vias.len(), 1);
}

#[test]
fn parses_sexpr_schematic_sheet() {
    let src = r#"(oxide_sch (version 20240101)
      (symbol (lib_id "Device:R") (at 100 100 0) (unit 1)
        (property "Reference" "R1")
        (property "Value" "10k")
        (property "Footprint" "R_0603")
        (property "MPN" "RC0603FR-0710KL")
      )
      (wire (pts (xy 100 105) (xy 120 105)))
      (junction (at 120 105))
      (label "VCC" (at 120 105 0))
    )"#;

    let sheet = parse_sexpr_schematic(src).expect("parse sexpr schematic");
    assert_eq!(sheet.symbols.len(), 1);
    assert_eq!(sheet.symbols[0].reference, "R1");
    assert_eq!(
        sheet.symbols[0].fields.get("MPN").map(String::as_str),
        Some("RC0603FR-0710KL")
    );
    assert_eq!(sheet.wires.len(), 1);
    assert_eq!(sheet.junctions.len(), 1);
    assert_eq!(sheet.labels.len(), 1);
}

#[test]
fn parses_lib_symbols_child_sheets_and_project() {
    let sch_src = r#"(oxide_sch (version 20240101)
      (lib_symbols
        (symbol "Device:R"
          (symbol "Device:R_1_1"
            (pin passive line (at 0 3.81 270) (length 1.27) (name "~") (number "1"))
            (pin passive line (at 0 -3.81 90) (length 1.27) (name "~") (number "2"))
          )
        )
      )
      (sheet (at 50 50) (size 30 20)
        (property "Sheetname" "Power")
        (property "Sheetfile" "power.oxide_sch")
      )
    )"#;
    let sheet = parse_sexpr_schematic(sch_src).expect("parse schematic with lib_symbols");
    assert_eq!(sheet.lib_symbols.len(), 1);
    assert_eq!(sheet.lib_symbols["Device:R"].pins.len(), 2);
    assert_eq!(sheet.child_sheets.len(), 1);
    assert_eq!(sheet.child_sheets[0].name, "Power");

    let pro_src = r#"{
      "meta": { "filename": "controller.oxide_pro" },
      "sheets": [["uuid1", "root.oxide_sch"], ["uuid2", "power.oxide_sch"]],
      "net_settings": { "classes": [{ "name": "Default", "clearance": 0.2, "track_width": 0.25 }] }
    }"#;
    let pro = parse_sexpr_project(pro_src).expect("parse project json");
    assert_eq!(pro.title, "controller.oxide_pro");
    assert_eq!(pro.sheets.len(), 2);
    assert_eq!(pro.netclasses.len(), 1);
}
