use uuid::Uuid;

use oxide_types::pcb::{Footprint, LayerDef, NetDef, PcbBoard, Point, Segment, Via, ViaType};

use crate::cfb::CfbContainer;
use crate::error::AltiumImportError;
use crate::record::{AltiumRecord, parse_record_stream};

mod binary;
use binary::{
    parse_binary_pad_parts, parse_binary_pads6, parse_binary_texts6, parse_binary_tracks,
    parse_binary_vias,
};

/// Import an Altium `.PcbDoc` file from raw binary (CFB/OLE) or ASCII Protel v5.00 pipe-record bytes.
pub fn import_pcbdoc_bytes(bytes: &[u8]) -> Result<PcbBoard, AltiumImportError> {
    if bytes.starts_with(b"|RECORD=") || bytes.starts_with(b"|HEADER=") {
        let text = String::from_utf8_lossy(bytes);
        let records: Vec<AltiumRecord> = text
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.starts_with('|') {
                    Some(AltiumRecord::from_pipe_str(trimmed))
                } else {
                    None
                }
            })
            .collect();
        let mut board = default_altium_board();
        parse_board_metadata(&records, &mut board)?;
        parse_polygons(&records, &mut board);
        parse_all_pcb_records(&records, &mut board);
        if board.outline.is_empty() {
            for rec in &records {
                if rec.get("KIND") == Some("Protel_Advanced_PCB") || rec.get("VX0").is_some() {
                    let mut pts = Vec::new();
                    let mut idx = 0usize;
                    while let (Some(x), Some(y)) = (
                        rec.get_coord_mm(&format!("VX{idx}")),
                        rec.get_coord_mm(&format!("VY{idx}")),
                    ) {
                        pts.push(Point::new(x, y));
                        idx += 1;
                    }
                    if pts.len() >= 3 && rec.get("POLYGONTYPE").is_none() {
                        board.outline = pts;
                        break;
                    }
                }
            }
        }
        return Ok(board);
    }

    let cfb = CfbContainer::parse(bytes)?;
    let mut board = default_altium_board();

    // 1. Process Board stream if available (outline, layers, nets)
    if let Ok(board_data) = cfb
        .get_stream("Board")
        .or_else(|_| cfb.get_stream("Board6"))
        && let Ok(records) = parse_record_stream(&board_data)
    {
        parse_board_metadata(&records, &mut board)?;
        // Pour/polygon primitives live inside the Board stream's pipe records
        // (`POLYGONTYPE=Polygon` + `VX{n}`/`VY{n}` vertex keys), not in the
        // (often empty) Polygons6 stream — parse them here so zones survive.
        // Board6 carries the PCB outline (`VX0..` / `VY0..` on `Protel_Advanced_PCB`)
        // alongside pour/polygon records.
        if board.outline.is_empty() {
            for rec in &records {
                if rec.get("KIND") == Some("Protel_Advanced_PCB") || rec.get("VX0").is_some() {
                    let mut pts = Vec::new();
                    let mut idx = 0usize;
                    while let (Some(x), Some(y)) = (
                        rec.get_coord_mm(&format!("VX{idx}")),
                        rec.get_coord_mm(&format!("VY{idx}")),
                    ) {
                        pts.push(Point::new(x, y));
                        idx += 1;
                    }
                    if pts.len() >= 3
                        && (rec.get("KIND") == Some("Protel_Advanced_PCB")
                            || rec.get("POLYGONTYPE").is_none())
                    {
                        board.outline = pts;
                        break;
                    }
                }
            }
        }
        parse_polygons(&records, &mut board);
    }

    // 1c. Process BoardRegions (binary cutout / keepout / layer-stack regions)
    if let Ok(regions_data) = cfb.get_stream("BoardRegions") {
        parse_board_regions(&regions_data, &mut board);
    }

    // 1b. Process Nets stream if available
    if let Ok(nets_data) = cfb.get_stream("Nets").or_else(|_| cfb.get_stream("Nets6"))
        && let Ok(records) = parse_record_stream(&nets_data)
    {
        parse_board_metadata(&records, &mut board)?;
    }

    // 2. Process Tracks stream (text records or PCB 6 54-byte binary records)
    if let Ok(tracks_data) = cfb
        .get_stream("Tracks")
        .or_else(|_| cfb.get_stream("Tracks6"))
    {
        if let Ok(records) = parse_record_stream(&tracks_data)
            && !records.is_empty()
        {
            parse_tracks(&records, &mut board);
        }
        if tracks_data.len() >= 54 && tracks_data.len() % 54 == 0 {
            parse_binary_tracks(&tracks_data, &mut board);
        }
    }

    // 3. Process Vias stream (binary Vias6 starts with 0x03; check before ASCII pipe parser!)
    if let Ok(vias_data) = cfb.get_stream("Vias").or_else(|_| cfb.get_stream("Vias6")) {
        if vias_data.first() == Some(&0x03) {
            parse_binary_vias(&vias_data, &mut board);
        } else if let Ok(records) = parse_record_stream(&vias_data)
            && !records.is_empty()
        {
            parse_vias(&records, &mut board);
        } else if vias_data.len() >= 31 {
            parse_binary_vias(&vias_data, &mut board);
        }
    }

    // 4. Process Components & Pads stream
    if let Ok(comp_data) = cfb
        .get_stream("Components")
        .or_else(|_| cfb.get_stream("Components6"))
        && let Ok(records) = parse_record_stream(&comp_data)
    {
        parse_components(&records, &mut board);
    }

    // 4b. Process Pads stream if separate (PCB6 binary Pads6 starts with 0x02; check before ASCII pipe parser!)
    if let Ok(pads_data) = cfb.get_stream("Pads").or_else(|_| cfb.get_stream("Pads6")) {
        if pads_data.first() == Some(&0x02) {
            parse_binary_pads6(&pads_data, &mut board);
        } else if let Ok(records) = parse_record_stream(&pads_data)
            && !records.is_empty()
        {
            parse_pads(&records, &mut board);
        } else if pads_data.windows(3).any(|w| w == b"|&|") {
            parse_binary_pad_parts(&pads_data, &mut board);
        }
    }

    // 4c. Process Texts6 stream (binary silkscreen/annotation strings)
    if let Ok(texts_data) = cfb.get_stream("Texts6")
        && texts_data.first() == Some(&0x05)
    {
        parse_binary_texts6(&texts_data, &mut board);
    }

    // 5. Process Polygons / Polygons6 stream
    if let Ok(poly_data) = cfb
        .get_stream("Polygons")
        .or_else(|_| cfb.get_stream("Polygons6"))
        && let Ok(records) = parse_record_stream(&poly_data)
    {
        parse_polygons(&records, &mut board);
    }

    // 5. Check FileHeader stream for all records combined
    if let Ok(header_data) = cfb
        .get_stream("FileHeader")
        .or_else(|_| cfb.get_stream("FileHeaderSix"))
        && let Ok(records) = parse_record_stream(&header_data)
    {
        parse_all_pcb_records(&records, &mut board);
    }

    Ok(board)
}

fn default_altium_board() -> PcbBoard {
    PcbBoard {
        uuid: Uuid::now_v7(),
        version: 1,
        generator: "Oxide Altium Importer".to_string(),
        thickness: 1.6,
        outline: Vec::new(),
        layers: vec![
            LayerDef {
                id: 0,
                name: "Top Layer".to_string(),
                layer_type: "signal".to_string(),
            },
            LayerDef {
                id: 1,
                name: "Bottom Layer".to_string(),
                layer_type: "signal".to_string(),
            },
            LayerDef {
                id: 2,
                name: "Top Solder".to_string(),
                layer_type: "mask".to_string(),
            },
            LayerDef {
                id: 3,
                name: "Bottom Solder".to_string(),
                layer_type: "mask".to_string(),
            },
            LayerDef {
                id: 4,
                name: "Top Overlay".to_string(),
                layer_type: "silkscreen".to_string(),
            },
            LayerDef {
                id: 5,
                name: "Bottom Overlay".to_string(),
                layer_type: "silkscreen".to_string(),
            },
        ],
        setup: None,
        nets: Vec::new(),
        footprints: Vec::new(),
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        texts: Vec::new(),
        flex_substacks: Vec::new(),
        flex_notes: Vec::new(),
        rooms: Vec::new(),
        xsignals: Vec::new(),
        pad_via_templates: Vec::new(),
        unions: Vec::new(),
        board_insight: oxide_types::pcb::BoardInsightSettings::default(),
    }
}

fn parse_board_metadata(
    records: &[AltiumRecord],
    board: &mut PcbBoard,
) -> Result<(), AltiumImportError> {
    let mut v9_layers: Vec<(usize, oxide_types::pcb::LayerDef)> = Vec::new();
    let mut legacy_copper_layers: Vec<oxide_types::pcb::LayerDef> = Vec::new();
    let mut has_explicit_layer_records = false;

    for rec in records {
        // P25 write-back records: outline, layer stack. Polygon records
        // carry a NAME (the zone's net name) and must not leak into
        // the net list — parse_polygons owns those.
        let record_type = rec.get("RECORD").unwrap_or("");
        if record_type == "BoardOutline" {
            let mut pts = Vec::new();
            let mut idx = 0usize;
            while let (Some(x), Some(y)) = (
                rec.get_coord_mm(&format!("VX{idx}")),
                rec.get_coord_mm(&format!("VY{idx}")),
            ) {
                pts.push(Point::new(x, y));
                idx += 1;
            }
            if pts.len() >= 3 {
                board.outline = pts;
            }
            continue;
        }
        if record_type == "Layer" {
            has_explicit_layer_records = true;
            let id = rec.get_i64("ID").unwrap_or(0).clamp(0, u8::MAX as i64) as u8;
            if let Some(name) = rec.get("NAME") {
                board.layers.push(oxide_types::pcb::LayerDef {
                    id,
                    name: name.to_string(),
                    layer_type: rec.get("LAYERTYPE").unwrap_or("Signal").to_string(),
                });
            }
            continue;
        }
        // Altium Board6 real stackup: V9_STACK_LAYER{n}_NAME / _LAYERID / _DIELTYPE
        if rec.get("V9_STACK_LAYER0_NAME").is_some() {
            let mut idx = 0usize;
            while let Some(raw_name) = rec.get(&format!("V9_STACK_LAYER{idx}_NAME")) {
                let diel = rec.get_i64(&format!("V9_STACK_LAYER{idx}_DIELTYPE"));
                let (name, layer_type) = classify_altium_stack_layer(raw_name, diel);
                v9_layers.push((
                    idx,
                    oxide_types::pcb::LayerDef {
                        id: idx.min(u8::MAX as usize) as u8,
                        name,
                        layer_type,
                    },
                ));
                idx += 1;
            }
        } else if v9_layers.is_empty() && rec.get("LAYER1NAME").is_some() {
            // Classic Altium Board6 linked-list layers (`LAYER{1..54}NAME` + `PREV`/`NEXT`).
            for lid in 1usize..=54 {
                let Some(raw_name) = rec.get(&format!("LAYER{lid}NAME")) else {
                    continue;
                };
                let prev = rec.get_i64(&format!("LAYER{lid}PREV")).unwrap_or(0);
                let next = rec.get_i64(&format!("LAYER{lid}NEXT")).unwrap_or(0);
                let in_stack = lid == 1 || lid == 32 || prev > 0 || next > 0;
                if !in_stack {
                    continue;
                }
                let is_copper = (1..=32).contains(&lid) || (39..=54).contains(&lid);
                if is_copper {
                    let (name, layer_type) = classify_altium_stack_layer(raw_name, None);
                    legacy_copper_layers.push(oxide_types::pcb::LayerDef {
                        id: lid as u8,
                        name,
                        layer_type,
                    });
                }
            }
        }
        if rec.get("POLYGONTYPE").is_some() {
            continue;
        }
        if let Some(net_name) = rec.get("NETNAME").or_else(|| rec.get("NAME")) {
            let net_id = rec
                .get_i64("NETID")
                .or_else(|| rec.get_i64("ID"))
                .unwrap_or(board.nets.len() as i64) as u32;
            if !board.nets.iter().any(|n| n.name == net_name) {
                board.nets.push(NetDef {
                    number: net_id,
                    name: net_name.to_string(),
                });
            }
        }
    }

    if !has_explicit_layer_records {
        if !v9_layers.is_empty() {
            v9_layers.sort_by_key(|(idx, _)| *idx);
            let parsed: Vec<_> = v9_layers
                .into_iter()
                .map(|(_, l)| l)
                .filter(|l| l.layer_type != "dielectric")
                .collect();
            if parsed
                .iter()
                .any(|l| l.layer_type == "signal" || l.layer_type == "plane")
            {
                board.layers = parsed;
            }
        } else if legacy_copper_layers.len() > 2 {
            // Replace only the default Top/Bottom placeholders while preserving mask/silkscreen.
            let mut merged = legacy_copper_layers;
            for default_layer in &board.layers {
                if !matches!(default_layer.layer_type.as_str(), "signal" | "plane") {
                    merged.push(default_layer.clone());
                }
            }
            for (i, l) in merged.iter_mut().enumerate() {
                l.id = i.min(u8::MAX as usize) as u8;
            }
            board.layers = merged;
        }
    }

    Ok(())
}

/// Map Altium `V9_STACK_LAYER` / `LAYER{n}NAME` entries to canonical Oxide names & types.
fn classify_altium_stack_layer(raw_name: &str, diel_type: Option<i64>) -> (String, String) {
    let trimmed = raw_name.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("paste") {
        return (trimmed.to_string(), "paste".to_string());
    }
    if lower.contains("overlay") || lower.contains("silk") {
        return (trimmed.to_string(), "silkscreen".to_string());
    }
    if lower.contains("solder") {
        return (trimmed.to_string(), "mask".to_string());
    }
    if matches!(diel_type, Some(1 | 2))
        || lower.starts_with("core")
        || lower.starts_with("prepreg")
        || lower.contains("dielectric")
    {
        return (trimmed.to_string(), "dielectric".to_string());
    }
    if let Some(rest) = lower.strip_prefix("midlayer") {
        let num = rest.trim().replace('-', "");
        return (format!("Mid Layer {num}"), "signal".to_string());
    }
    if let Some(rest) = lower.strip_prefix("mid-layer") {
        let num = rest.trim();
        return (format!("Mid Layer {num}"), "signal".to_string());
    }
    if let Some(rest) = lower.strip_prefix("mid layer") {
        let num = rest.trim();
        return (format!("Mid Layer {num}"), "signal".to_string());
    }
    if let Some(rest) = lower.strip_prefix("plane") {
        let num = rest.trim();
        return (format!("Internal Plane {num}"), "plane".to_string());
    }
    if lower.starts_with("internal plane") {
        return (trimmed.to_string(), "plane".to_string());
    }
    (trimmed.to_string(), "signal".to_string())
}

/// Altium internal coordinate unit: 1e-7 inch, expressed in mm.
const ALTIUM_INTERNAL_UNIT_MM: f64 = 2.54e-6;

/// Parse the `BoardRegions` stream: binary records carrying board cutout,
/// keepout, and layer-stack regions.
///
/// Record layout (observed on `LcdKey2V1.PcbDoc`, Altium 21-era files):
/// `[binary header][pipe-delimited text][NUL][i32 vertex count]`
/// `[count × 2 f64 vertices in internal units (1e-7 inch)]`.
///
/// Each region with ≥3 vertices becomes a `Zone` so cutouts and stack
/// regions survive the import instead of vanishing into an unread stream.
fn parse_board_regions(data: &[u8], board: &mut PcbBoard) {
    // Text payloads in this format start with a `V7_`-prefixed key; scan for
    // them rather than trusting a fixed header length.
    let mut cursor = 0usize;
    while cursor < data.len() {
        let Some(rel) = data[cursor..].windows(3).position(|w| w == b"V7_") else {
            break;
        };
        let text_start = cursor + rel;
        let Some(text_end) = data[text_start..].iter().position(|&b| b == 0) else {
            break;
        };
        let text = String::from_utf8_lossy(&data[text_start..text_start + text_end]).to_string();
        cursor = text_start + text_end + 1;

        let is_cutout = text.contains("ISBOARDCUTOUT=TRUE");
        let name = text
            .split('|')
            .find_map(|kv| kv.strip_prefix("NAME="))
            .unwrap_or("Board region")
            .to_string();

        if cursor + 4 > data.len() {
            break;
        }
        let count =
            u32::from_le_bytes(data[cursor..cursor + 4].try_into().unwrap_or_default()) as usize;
        cursor += 4;

        let mut pts = Vec::new();
        for _ in 0..count {
            if cursor + 16 > data.len() {
                break;
            }
            let x = f64::from_le_bytes(data[cursor..cursor + 8].try_into().unwrap_or_default())
                * ALTIUM_INTERNAL_UNIT_MM;
            let y =
                f64::from_le_bytes(data[cursor + 8..cursor + 16].try_into().unwrap_or_default())
                    * ALTIUM_INTERNAL_UNIT_MM;
            pts.push(Point::new(x, y));
            cursor += 16;
        }

        if pts.len() >= 3 {
            board.zones.push(oxide_types::pcb::Zone {
                uuid: Uuid::now_v7(),
                net: 0,
                net_name: name,
                layer: if is_cutout { "Board" } else { "Top Layer" }.to_string(),
                outline: pts,
                clearance: 0.2,
                min_thickness: 0.2,
                fill_type: Default::default(),
                priority: 0,
                thermal_relief: true,
                thermal_gap: 0.3,
                thermal_width: 0.3,
            });
        }
    }
}

fn parse_tracks(records: &[AltiumRecord], board: &mut PcbBoard) {
    for rec in records {
        let x1 = rec
            .get_coord_mm("X1")
            .or_else(|| rec.get_coord_mm("LOCATION.X"))
            .unwrap_or(0.0);
        let y1 = rec
            .get_coord_mm("Y1")
            .or_else(|| rec.get_coord_mm("LOCATION.Y"))
            .unwrap_or(0.0);
        let x2 = rec
            .get_coord_mm("X2")
            .or_else(|| rec.get_coord_mm("CORNER.X"))
            .unwrap_or(x1);
        let y2 = rec
            .get_coord_mm("Y2")
            .or_else(|| rec.get_coord_mm("CORNER.Y"))
            .unwrap_or(y1);
        let width = rec.get_coord_mm("WIDTH").unwrap_or(0.25);
        let layer = rec.get("LAYER").unwrap_or("Top Layer").to_string();
        let net = rec.get_i64("NET").unwrap_or(0) as u32;

        board.segments.push(Segment {
            uuid: Uuid::now_v7(),
            start: Point::new(x1, y1),
            end: Point::new(x2, y2),
            width,
            layer,
            net,
        });
    }
}

fn parse_vias(records: &[AltiumRecord], board: &mut PcbBoard) {
    for rec in records {
        let x = rec
            .get_coord_mm("LOCATION.X")
            .or_else(|| rec.get_coord_mm("X"))
            .unwrap_or(0.0);
        let y = rec
            .get_coord_mm("LOCATION.Y")
            .or_else(|| rec.get_coord_mm("Y"))
            .unwrap_or(0.0);
        let diameter = rec.get_coord_mm("DIAMETER").unwrap_or(0.6);
        let drill = rec.get_coord_mm("HOLESIZE").unwrap_or(0.3);
        let net = rec.get_i64("NET").unwrap_or(0) as u32;
        // P25 write-back: via type + HDI layer span round-trip when
        // the exporter wrote them (real Altium files carry neither —
        // the defaults keep those files behaving exactly as before).
        let via_type = match rec.get_i64("VIATYPE").unwrap_or(0) {
            1 => ViaType::Blind,
            2 => ViaType::Buried,
            3 => ViaType::Micro,
            _ => ViaType::Through,
        };
        let via_span = match (rec.get_i64("VIAFROM"), rec.get_i64("VIATO")) {
            (Some(from), Some(to)) if from > 0 || to > 0 => Some(oxide_types::pcb::ViaSpan::new(
                from.clamp(0, u8::MAX as i64) as u8,
                to.clamp(0, u8::MAX as i64) as u8,
            )),
            _ => None,
        };

        board.vias.push(Via {
            uuid: Uuid::now_v7(),
            position: Point::new(x, y),
            diameter,
            drill,
            layers: vec!["Top Layer".to_string(), "Bottom Layer".to_string()],
            net,
            via_type,
            via_span,
            back_drill_depth_um: None,
        });
    }
}

fn parse_components(records: &[AltiumRecord], board: &mut PcbBoard) {
    for rec in records {
        let mut designator = rec
            .get("SOURCEDESIGNATOR")
            .or_else(|| rec.get("SOURCECOMPONENTNAME"))
            .or_else(|| rec.get("NAME"))
            .unwrap_or("")
            .to_string();
        let footprint_id = rec.get("PATTERN").unwrap_or("").to_string();
        let comment = rec
            .get("COMMENT")
            .or_else(|| rec.get("SOURCEDESCRIPTION"))
            .unwrap_or("")
            .to_string();
        let x = rec
            .get_coord_mm("LOCATION.X")
            .or_else(|| rec.get_coord_mm("X"))
            .unwrap_or(0.0);
        let y = rec
            .get_coord_mm("LOCATION.Y")
            .or_else(|| rec.get_coord_mm("Y"))
            .unwrap_or(0.0);
        let rotation = rec.get_f64("ROTATION").unwrap_or(0.0);
        let layer = rec.get("LAYER").unwrap_or("Top Layer").to_string();

        if designator.is_empty() && !footprint_id.is_empty() {
            designator = format!("U{}", board.footprints.len() + 1);
        }

        if !designator.is_empty() || !footprint_id.is_empty() {
            board.footprints.push(Footprint {
                uuid: Uuid::now_v7(),
                reference: designator,
                value: comment,
                footprint_id,
                position: Point::new(x, y),
                rotation,
                layer,
                locked: false,
                pads: Vec::new(),
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            });
        }
    }
}

/// Parse Altium PCB 6 54-byte fixed-size binary track records.
pub fn parse_pads(records: &[AltiumRecord], board: &mut PcbBoard) {
    for rec in records {
        let record_type = rec
            .get("RECORD")
            .or_else(|| rec.get("OBJECTTYPE"))
            .unwrap_or("");
        if !record_type.eq_ignore_ascii_case("Pad") && record_type != "4" {
            continue;
        }

        let name = rec
            .get("NAME")
            .or_else(|| rec.get("PADNAME"))
            .unwrap_or("1")
            .to_string();
        let x = rec
            .get_coord_mm("LOCATION.X")
            .or_else(|| rec.get_coord_mm("X"))
            .unwrap_or(0.0);
        let y = rec
            .get_coord_mm("LOCATION.Y")
            .or_else(|| rec.get_coord_mm("Y"))
            .unwrap_or(0.0);
        let size_x = rec
            .get_coord_mm("TOPXSIZE")
            .or_else(|| rec.get_coord_mm("XSIZE"))
            .unwrap_or(1.5);
        let size_y = rec
            .get_coord_mm("TOPYSIZE")
            .or_else(|| rec.get_coord_mm("YSIZE"))
            .unwrap_or(1.5);
        let hole_size = rec.get_coord_mm("HOLESIZE").unwrap_or(0.0);
        let layer_str = rec.get("LAYER").unwrap_or("Multi-Layer");
        let net_id = rec.get_i64("NET").unwrap_or(0) as u32;

        let pad_type = if layer_str.eq_ignore_ascii_case("Multi-Layer") || hole_size > 0.0 {
            oxide_types::pcb::PadType::Thru
        } else {
            oxide_types::pcb::PadType::Smd
        };

        // Determine shape and corner radius
        let shape_raw = rec
            .get("TOPSHAPE")
            .or_else(|| rec.get("SHAPE"))
            .unwrap_or("Round");
        let (shape, ratio) = match shape_raw {
            "0" | "Round" | "Circle" => (oxide_types::pcb::PadShape::Circle, 0.0),
            "1" | "Rectangular" | "Rectangle" => (oxide_types::pcb::PadShape::Rect, 0.0),
            "2" | "Oval" => (oxide_types::pcb::PadShape::Oval, 0.0),
            "3" | "RoundedRectangle" | "RoundRect" => {
                let r_pct = rec.get_f64("ROUNDRECTANGULARRADIUS").unwrap_or(25.0) / 100.0;
                (oxide_types::pcb::PadShape::RoundRect, r_pct)
            }
            "4" | "ChamferedRectangle" | "Custom" | "5" => {
                (oxide_types::pcb::PadShape::Custom, 0.0)
            }
            _ => (oxide_types::pcb::PadShape::Rect, 0.0),
        };

        let drill_def = if hole_size > 0.0 {
            Some(oxide_types::pcb::DrillDef {
                diameter: hole_size,
                shape: "circle".to_string(),
            })
        } else {
            None
        };

        let pad = oxide_types::pcb::Pad {
            uuid: Uuid::now_v7(),
            number: name,
            pad_type,
            shape,
            position: Point::new(x, y),
            size: Point::new(size_x, size_y),
            drill: drill_def,
            layers: vec![layer_str.to_string()],
            // P25 write-back: NETNAME carries the real net name when
            // the exporter wrote it; real Altium files fall back to
            // the synthesised `NET_{id}` name (unchanged behaviour).
            net: if net_id > 0 {
                Some(oxide_types::pcb::PadNet {
                    number: net_id,
                    name: rec
                        .get("NETNAME")
                        .filter(|s| !s.is_empty())
                        .unwrap_or(&format!("NET_{net_id}"))
                        .to_string(),
                })
            } else {
                None
            },
            roundrect_ratio: ratio,
            testpoint: Default::default(),
        };

        // Attach the pad to its owning footprint (FOOTPRINT key) when
        // present; otherwise fall back to the last footprint (the
        // pre-P25 behaviour real Altium files rely on).
        let owner = rec.get("FOOTPRINT").filter(|s| !s.is_empty());
        let owner_idx = owner.and_then(|ref_des| {
            board
                .footprints
                .iter()
                .position(|fp| fp.reference == ref_des)
        });
        let target_idx = owner_idx.or_else(|| board.footprints.len().checked_sub(1));
        if let Some(idx) = target_idx {
            board.footprints[idx].pads.push(pad);
        }
    }
}

fn parse_all_pcb_records(records: &[AltiumRecord], board: &mut PcbBoard) {
    parse_pads(records, board);

    for rec in records {
        let record_type = rec
            .get("RECORD")
            .or_else(|| rec.get("OBJECTTYPE"))
            .unwrap_or("");
        if record_type.eq_ignore_ascii_case("Track") || record_type == "1" {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                rec.get_coord_mm("X1"),
                rec.get_coord_mm("Y1"),
                rec.get_coord_mm("X2"),
                rec.get_coord_mm("Y2"),
            ) {
                let width = rec.get_coord_mm("WIDTH").unwrap_or(0.25);
                let layer = rec.get("LAYER").unwrap_or("Top Layer").to_string();
                let net = rec.get_i64("NET").unwrap_or(0) as u32;
                board.segments.push(Segment {
                    uuid: Uuid::now_v7(),
                    start: Point::new(x1, y1),
                    end: Point::new(x2, y2),
                    width,
                    layer,
                    net,
                });
            }
        } else if (record_type.eq_ignore_ascii_case("Via") || record_type == "2")
            && let (Some(x), Some(y)) = (
                rec.get_coord_mm("X")
                    .or_else(|| rec.get_coord_mm("LOCATION.X")),
                rec.get_coord_mm("Y")
                    .or_else(|| rec.get_coord_mm("LOCATION.Y")),
            )
        {
            let diameter = rec.get_coord_mm("DIAMETER").unwrap_or(0.6);
            let drill = rec.get_coord_mm("HOLESIZE").unwrap_or(0.3);
            let net = rec.get_i64("NET").unwrap_or(0) as u32;
            board.vias.push(Via {
                uuid: Uuid::now_v7(),
                position: Point::new(x, y),
                diameter,
                drill,
                layers: vec!["Top Layer".to_string(), "Bottom Layer".to_string()],
                net,
                via_type: ViaType::Through,
                via_span: None,
                back_drill_depth_um: None,
            });
        }
    }
}

fn parse_polygons(records: &[AltiumRecord], board: &mut PcbBoard) {
    for rec in records {
        // P25: only true polygon records — the Board stream also
        // carries `RECORD=BoardOutline` (VX/VY vertices, no
        // POLYGONTYPE), which parse_board_metadata owns.
        if rec
            .get("POLYGONTYPE")
            .map(|t| t.eq_ignore_ascii_case("Polygon"))
            != Some(true)
        {
            continue;
        }
        let mut pts = Vec::new();
        let mut idx = 0usize;
        while let (Some(x), Some(y)) = (
            rec.get_coord_mm(&format!("VX{idx}")),
            rec.get_coord_mm(&format!("VY{idx}")),
        ) {
            pts.push(Point::new(x, y));
            idx += 1;
        }
        if pts.len() < 3 {
            continue;
        }
        let layer = rec.get("LAYER").unwrap_or("Top Layer").to_string();
        let net = rec.get_i64("NET").unwrap_or(0) as u32;
        let name = rec.get("NAME").unwrap_or("Polygon").to_string();
        board.zones.push(oxide_types::pcb::Zone {
            uuid: Uuid::now_v7(),
            net,
            net_name: name,
            layer,
            outline: pts,
            clearance: rec.get_coord_mm("TRACKWIDTH").unwrap_or(0.2),
            min_thickness: 0.2,
            fill_type: Default::default(),
            priority: rec.get_i64("POURINDEX").unwrap_or(0) as u32,
            thermal_relief: true,
            thermal_gap: 0.3,
            thermal_width: 0.3,
        });
    }
}
