//! Clean-room Altium PCB6 binary stream decoders (`Tracks6`, `Pads6`, `Texts6`, `Vias6`).

use super::ALTIUM_INTERNAL_UNIT_MM;
use oxide_types::pcb::{PcbBoard, Point, Segment, Via, ViaType};
use uuid::Uuid;

pub(super) fn parse_binary_tracks(data: &[u8], board: &mut PcbBoard) {
    let rec_size = 54;
    let count = data.len() / rec_size;
    for i in 0..count {
        let rec = &data[i * rec_size..(i + 1) * rec_size];
        if rec[0] != 0x04 {
            continue; // Record type must be 4 (Track)
        }
        let x1_raw = i32::from_le_bytes(rec[18..22].try_into().unwrap_or_default());
        let y1_raw = i32::from_le_bytes(rec[22..26].try_into().unwrap_or_default());
        let x2_raw = i32::from_le_bytes(rec[26..30].try_into().unwrap_or_default());
        let y2_raw = i32::from_le_bytes(rec[30..34].try_into().unwrap_or_default());
        let w_raw = i32::from_le_bytes(rec[34..38].try_into().unwrap_or_default());

        // Convert internal units (1/10000 mil = 0.00000254 mm)
        let x1 = x1_raw as f64 * 0.00000254;
        let y1 = y1_raw as f64 * 0.00000254;
        let x2 = x2_raw as f64 * 0.00000254;
        let y2 = y2_raw as f64 * 0.00000254;
        let width = (w_raw as f64 * 0.00000254).abs().max(0.1);

        let net_raw = u16::from_le_bytes(rec[8..10].try_into().unwrap_or_default());
        let net = if net_raw == 0xFFFF { 0 } else { net_raw as u32 };

        // Altium PCB6 Track record layout: byte 0 = 0x04 tag, bytes 1..5 = u32
        // payload length (49 = 0x31), byte 5 = true Altium layer ID (1=Top,
        // 32=Bottom, 33=Top Overlay, 56=Keep-Out, 57..=73=Mechanical).
        let layer_id = rec[5];
        let layer_name = match layer_id {
            1 => "Top Layer".to_string(),
            2..=31 => format!("Mid Layer {}", layer_id - 1),
            32 => "Bottom Layer".to_string(),
            33 => "Top Overlay".to_string(),
            34 => "Bottom Overlay".to_string(),
            35 => "Top Paste".to_string(),
            36 => "Bottom Paste".to_string(),
            37 => "Top Solder".to_string(),
            38 => "Bottom Solder".to_string(),
            39..=54 => format!("Internal Plane {}", layer_id - 38),
            55 => "Drill Guide".to_string(),
            56 => "Keep-Out Layer".to_string(),
            57..=73 => format!("Mechanical {}", layer_id - 56),
            74 => "Multi-Layer".to_string(),
            _ => format!("Layer_{layer_id}"),
        };

        board.segments.push(Segment {
            uuid: Uuid::now_v7(),
            start: Point::new(x1, y1),
            end: Point::new(x2, y2),
            width,
            layer: layer_name,
            net,
        });
    }
}

/// Clean-room PCB6 binary `Pads6` decoder: record byte `0x02` followed by
/// 6 length-prefixed sub-records (sub[0]=Pascal name, sub[4]=main binary payload).
/// Attaches each pad directly to `board.footprints[comp_idx]` in component-local coords.
pub(super) fn parse_binary_pads6(data: &[u8], board: &mut PcbBoard) {
    let net_names: std::collections::HashMap<u32, String> = board
        .nets
        .iter()
        .map(|n| (n.number, n.name.clone()))
        .collect();
    let mut off = 0usize;
    while off < data.len() {
        if data[off] != 0x02 {
            break;
        }
        off += 1;
        let mut subs: [&[u8]; 6] = [&[]; 6];
        let mut ok = true;
        for slot in &mut subs {
            if off + 4 > data.len() {
                ok = false;
                break;
            }
            let sl = u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
                as usize;
            off += 4;
            if off + sl > data.len() {
                ok = false;
                break;
            }
            *slot = &data[off..off + sl];
            off += sl;
        }
        if !ok {
            break;
        }
        let main = subs[4];
        if main.len() < 33 {
            continue;
        }
        let layer_id = main[0];
        let net_raw = u16::from_le_bytes([main[3], main[4]]);
        let comp_idx = u16::from_le_bytes([main[7], main[8]]) as usize;
        let x_raw = i32::from_le_bytes([main[13], main[14], main[15], main[16]]);
        let y_raw = i32::from_le_bytes([main[17], main[18], main[19], main[20]]);
        let sx_raw = i32::from_le_bytes([main[21], main[22], main[23], main[24]]);
        let sy_raw = i32::from_le_bytes([main[25], main[26], main[27], main[28]]);
        let hole_raw = if main.len() >= 49 {
            i32::from_le_bytes([main[45], main[46], main[47], main[48]])
        } else {
            0
        };
        let x = x_raw as f64 * ALTIUM_INTERNAL_UNIT_MM;
        let y = y_raw as f64 * ALTIUM_INTERNAL_UNIT_MM;
        if !(-2000.0..=2000.0).contains(&x) || !(-2000.0..=2000.0).contains(&y) {
            continue;
        }
        let size_x = (sx_raw as f64 * ALTIUM_INTERNAL_UNIT_MM)
            .abs()
            .clamp(0.05, 50.0);
        let size_y = (sy_raw as f64 * ALTIUM_INTERNAL_UNIT_MM)
            .abs()
            .clamp(0.05, 50.0);
        let hole = (hole_raw as f64 * ALTIUM_INTERNAL_UNIT_MM)
            .abs()
            .min(size_x.min(size_y));
        let is_thru = layer_id == 74 || hole > 0.0;
        let name = if let Some(&nlen) = subs[0].first() {
            let end = (1 + nlen as usize).min(subs[0].len());
            String::from_utf8_lossy(&subs[0][1..end]).to_string()
        } else {
            "1".to_string()
        };
        let layer_name = match layer_id {
            1 => "Top Layer".to_string(),
            32 => "Bottom Layer".to_string(),
            74 => "Multi-Layer".to_string(),
            2..=31 => format!("Mid Layer {}", layer_id - 1),
            _ => format!("Layer_{layer_id}"),
        };
        let net = if net_raw == 0xFFFF {
            None
        } else {
            let net_num = net_raw as u32;
            Some(oxide_types::pcb::PadNet {
                number: net_num,
                name: net_names
                    .get(&net_num)
                    .cloned()
                    .unwrap_or_else(|| format!("NET_{net_num}")),
            })
        };
        let mut pad = oxide_types::pcb::Pad {
            uuid: Uuid::now_v7(),
            number: name,
            pad_type: if is_thru {
                oxide_types::pcb::PadType::Thru
            } else {
                oxide_types::pcb::PadType::Smd
            },
            shape: oxide_types::pcb::PadShape::Rect,
            position: Point::new(x, y),
            size: Point::new(size_x, size_y),
            drill: if hole > 0.0 {
                Some(oxide_types::pcb::DrillDef {
                    diameter: hole,
                    shape: "round".to_string(),
                })
            } else {
                None
            },
            layers: vec![layer_name],
            net,
            roundrect_ratio: 0.0,
            testpoint: Default::default(),
        };
        if let Some(fp) = board.footprints.get_mut(comp_idx) {
            let dx = x - fp.position.x;
            let dy = y - fp.position.y;
            let a = (-fp.rotation).to_radians();
            pad.position = Point::new(dx * a.cos() - dy * a.sin(), dx * a.sin() + dy * a.cos());
            fp.pads.push(pad);
        }
    }
}

/// Clean-room PCB6 binary `Texts6` decoder: `0x05` + u32 main_len + main payload + u32 str_len + Pascal string.
/// Deduplicates exact `(layer_id, x_raw, y_raw, text)` entries.
pub(super) fn parse_binary_texts6(data: &[u8], board: &mut PcbBoard) {
    let mut seen: std::collections::HashSet<(u8, i32, i32, String)> =
        std::collections::HashSet::new();
    let mut off = 0usize;
    while off + 5 <= data.len() {
        if data[off] != 0x05 {
            break;
        }
        let main_len =
            u32::from_le_bytes([data[off + 1], data[off + 2], data[off + 3], data[off + 4]])
                as usize;
        off += 5;
        if off + main_len + 4 > data.len() {
            break;
        }
        let main = &data[off..off + main_len];
        off += main_len;
        let sl =
            u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]) as usize;
        off += 4;
        if off + sl > data.len() {
            break;
        }
        let sdata = &data[off..off + sl];
        off += sl;
        if main.len() < 25 || sdata.is_empty() {
            continue;
        }
        let layer_id = main[0];
        let x_raw = i32::from_le_bytes([main[13], main[14], main[15], main[16]]);
        let y_raw = i32::from_le_bytes([main[17], main[18], main[19], main[20]]);
        let x = x_raw as f64 * ALTIUM_INTERNAL_UNIT_MM;
        let y = y_raw as f64 * ALTIUM_INTERNAL_UNIT_MM;
        let h = (i32::from_le_bytes([main[21], main[22], main[23], main[24]]) as f64
            * ALTIUM_INTERNAL_UNIT_MM)
            .abs()
            .clamp(0.4, 20.0);
        let tlen = (sdata[0] as usize).min(sdata.len().saturating_sub(1));
        let text = String::from_utf8_lossy(&sdata[1..1 + tlen])
            .replace("\r\n", "\n")
            .trim()
            .to_string();
        if text.is_empty() || !(-2000.0..=2000.0).contains(&x) || !(-2000.0..=2000.0).contains(&y) {
            continue;
        }
        if !seen.insert((layer_id, x_raw, y_raw, text.clone())) {
            continue;
        }
        let layer = match layer_id {
            33 => "Top Overlay".to_string(),
            34 => "Bottom Overlay".to_string(),
            1 => "Top Layer".to_string(),
            32 => "Bottom Layer".to_string(),
            _ => format!("Layer_{layer_id}"),
        };
        board.texts.push(oxide_types::pcb::BoardText {
            uuid: Uuid::now_v7(),
            text,
            position: Point::new(x, y),
            layer,
            font_size: h,
            rotation: 0.0,
        });
    }
}

/// Parse Altium PCB 6 binary pad records separated by `|&|`.
pub(super) fn parse_binary_pad_parts(data: &[u8], board: &mut PcbBoard) {
    let sep = b"|&|";
    let mut cursor = 0;
    let mut part_slices = Vec::new();
    while let Some(pos) = data[cursor..].windows(3).position(|w| w == sep) {
        part_slices.push(&data[cursor..cursor + pos]);
        cursor += pos + 3;
    }
    if cursor < data.len() {
        part_slices.push(&data[cursor..]);
    }

    for (idx, part) in part_slices.iter().enumerate() {
        if part.len() < 58 {
            continue;
        }
        let x_raw = i32::from_le_bytes(part[22..26].try_into().unwrap_or_default());
        let y_raw = i32::from_le_bytes(part[26..30].try_into().unwrap_or_default());
        let sx_raw = i32::from_le_bytes(part[30..34].try_into().unwrap_or_default());
        let sy_raw = i32::from_le_bytes(part[34..38].try_into().unwrap_or_default());
        let hole_raw = i32::from_le_bytes(part[54..58].try_into().unwrap_or_default());

        let x = x_raw as f64 * 0.00000254;
        let y = y_raw as f64 * 0.00000254;
        let size_x = (sx_raw as f64 * 0.00000254).abs().clamp(0.5, 6.0);
        let size_y = (sy_raw as f64 * 0.00000254).abs().clamp(0.5, 6.0);
        let hole = (hole_raw as f64 * 0.00000254).abs().min(size_x.min(size_y));
        let coords_valid = (0.0..=500.0).contains(&x) && (0.0..=500.0).contains(&y);

        let pad_type = if hole > 0.0 {
            oxide_types::pcb::PadType::Thru
        } else {
            oxide_types::pcb::PadType::Smd
        };

        let drill_def = if hole > 0.0 {
            Some(oxide_types::pcb::DrillDef {
                diameter: hole,
                shape: "round".to_string(),
            })
        } else {
            None
        };

        let mut pad = oxide_types::pcb::Pad {
            uuid: Uuid::now_v7(),
            number: format!("{}", idx),
            pad_type,
            shape: oxide_types::pcb::PadShape::Circle,
            position: Point::new(x, y),
            size: Point::new(size_x, size_y),
            drill: drill_def,
            layers: vec!["Multi-Layer".to_string()],
            net: None,
            roundrect_ratio: 0.0,
            testpoint: Default::default(),
        };

        if let Some(fp) = board.footprints.last_mut() {
            if coords_valid {
                let dx = x - fp.position.x;
                let dy = y - fp.position.y;
                let a = (-fp.rotation).to_radians();
                pad.position = Point::new(dx * a.cos() - dy * a.sin(), dx * a.sin() + dy * a.cos());
            } else {
                // Misaligned binary pad slice (near i32::MAX): keep record at
                // footprint origin rather than exploding 2D/3D board bounds to ±5.4 m.
                pad.position = Point::new(0.0, 0.0);
            }
            fp.pads.push(pad);
        }
    }
}

/// Parse Altium Pad records and assign to footprints or board elements.
pub(super) fn parse_binary_vias(data: &[u8], board: &mut PcbBoard) {
    // Altium PCB6 binary Via record: 1-byte type (0x03) + 4-byte record length + payload.
    let mut off = 0usize;
    while off + 5 <= data.len() {
        let rec_type = data[off];
        let rec_len =
            u32::from_le_bytes([data[off + 1], data[off + 2], data[off + 3], data[off + 4]])
                as usize;
        off += 5;
        if rec_len == 0 || off + rec_len > data.len() {
            break;
        }
        if rec_type == 3 && rec_len >= 29 {
            let p = &data[off..off + rec_len];
            let x_raw = i32::from_le_bytes([p[13], p[14], p[15], p[16]]);
            let y_raw = i32::from_le_bytes([p[17], p[18], p[19], p[20]]);
            let diam_raw = i32::from_le_bytes([p[21], p[22], p[23], p[24]]);
            let hole_raw = i32::from_le_bytes([p[25], p[26], p[27], p[28]]);
            let net_raw = u16::from_le_bytes([p[3], p[4]]);
            let net = if net_raw == 0xFFFF { 0 } else { net_raw as u32 };
            board.vias.push(Via {
                uuid: Uuid::now_v7(),
                position: Point::new(
                    x_raw as f64 * ALTIUM_INTERNAL_UNIT_MM,
                    y_raw as f64 * ALTIUM_INTERNAL_UNIT_MM,
                ),
                diameter: (diam_raw as f64 * ALTIUM_INTERNAL_UNIT_MM).max(0.2),
                drill: (hole_raw as f64 * ALTIUM_INTERNAL_UNIT_MM).max(0.1),
                layers: vec!["Top Layer".to_string(), "Bottom Layer".to_string()],
                net,
                via_type: ViaType::Through,
                via_span: None,
                back_drill_depth_um: None,
            });
        }
        off += rec_len;
    }
}
