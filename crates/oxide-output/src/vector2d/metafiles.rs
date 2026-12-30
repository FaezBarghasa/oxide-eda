//! Native WMF, EMF, DWF (W2D), DGN (v7 ISFF), and DWG/CDR container codecs.

use super::{VectorDoc2D, VectorPrim};

const WMF_ALDUS_MAGIC: u32 = 0x9AC6_CDD7;
const WMF_SCALE: f64 = 10.0;

pub fn write_wmf(doc: &VectorDoc2D) -> Vec<u8> {
    let mut out = Vec::new();
    // Aldus Placeable Header (22 bytes).
    out.extend_from_slice(&WMF_ALDUS_MAGIC.to_le_bytes());
    out.extend_from_slice(&[0u8; 18]);
    // Standard WMF Header (18 bytes).
    out.extend_from_slice(&1u16.to_le_bytes()); // file type = memory
    out.extend_from_slice(&9u16.to_le_bytes()); // header size in words
    out.extend_from_slice(&0x0300u16.to_le_bytes()); // version 3.0
    out.extend_from_slice(&0u32.to_le_bytes()); // file size placeholder
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    for (p0, p1) in doc.flatten_segments() {
        // META_MOVETO (0x0214): size=5 words, func, y, x
        out.extend_from_slice(&5u32.to_le_bytes());
        out.extend_from_slice(&0x0214u16.to_le_bytes());
        out.extend_from_slice(&((p0[1] * WMF_SCALE).round() as i16).to_le_bytes());
        out.extend_from_slice(&((p0[0] * WMF_SCALE).round() as i16).to_le_bytes());
        // META_LINETO (0x0213)
        out.extend_from_slice(&5u32.to_le_bytes());
        out.extend_from_slice(&0x0213u16.to_le_bytes());
        out.extend_from_slice(&((p1[1] * WMF_SCALE).round() as i16).to_le_bytes());
        out.extend_from_slice(&((p1[0] * WMF_SCALE).round() as i16).to_le_bytes());
    }
    // META_EOF (0x0000)
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&0x0000u16.to_le_bytes());
    out
}

pub fn read_wmf(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.len() < 18 {
        return Err("wmf file too short".to_string());
    }
    let mut off = 0usize;
    if u32::from_le_bytes(bytes[0..4].try_into().unwrap()) == WMF_ALDUS_MAGIC {
        off = 22;
    }
    if bytes.len() < off + 18 {
        return Err("wmf missing standard header".to_string());
    }
    off += 18;
    let mut doc = VectorDoc2D::new();
    let mut cur = [0.0_f64, 0.0_f64];
    while off + 6 <= bytes.len() {
        let size_words = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize;
        let func = u16::from_le_bytes(bytes[off + 4..off + 6].try_into().unwrap());
        if size_words < 3 || func == 0 {
            break;
        }
        let rec_bytes = size_words * 2;
        if off + rec_bytes > bytes.len() {
            break;
        }
        if (func == 0x0214 || func == 0x0213) && rec_bytes >= 10 {
            let y = i16::from_le_bytes(bytes[off + 6..off + 8].try_into().unwrap()) as f64 / WMF_SCALE;
            let x = i16::from_le_bytes(bytes[off + 8..off + 10].try_into().unwrap()) as f64 / WMF_SCALE;
            if func == 0x0213 {
                doc.primitives.push(VectorPrim::Line { p0: cur, p1: [x, y] });
            }
            cur = [x, y];
        }
        off += rec_bytes;
    }
    Ok(doc)
}

pub fn write_emf(doc: &VectorDoc2D) -> Vec<u8> {
    let mut out = Vec::new();
    // EMR_HEADER (88 bytes, signature " EMF" at offset 40).
    out.extend_from_slice(&1u32.to_le_bytes()); // EMR_HEADER
    out.extend_from_slice(&88u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 32]);
    out.extend_from_slice(b" EMF");
    out.extend_from_slice(&[0u8; 44]);
    for (p0, p1) in doc.flatten_segments() {
        // EMR_MOVETOEX (27), size 16
        out.extend_from_slice(&27u32.to_le_bytes());
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&((p0[0] * WMF_SCALE).round() as i32).to_le_bytes());
        out.extend_from_slice(&((p0[1] * WMF_SCALE).round() as i32).to_le_bytes());
        // EMR_LINETO (54), size 16
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&((p1[0] * WMF_SCALE).round() as i32).to_le_bytes());
        out.extend_from_slice(&((p1[1] * WMF_SCALE).round() as i32).to_le_bytes());
    }
    // EMR_EOF (14)
    out.extend_from_slice(&14u32.to_le_bytes());
    out.extend_from_slice(&20u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 12]);
    out
}

pub fn read_emf(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.len() < 44 || &bytes[40..44] != b" EMF" {
        return Err("missing EMF signature".to_string());
    }
    let mut off = 0usize;
    let mut doc = VectorDoc2D::new();
    let mut cur = [0.0_f64, 0.0_f64];
    while off + 8 <= bytes.len() {
        let ty = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        let sz = u32::from_le_bytes(bytes[off + 4..off + 8].try_into().unwrap()) as usize;
        if sz < 8 || off + sz > bytes.len() || ty == 14 {
            break;
        }
        if (ty == 27 || ty == 54) && sz >= 16 {
            let x = i32::from_le_bytes(bytes[off + 8..off + 12].try_into().unwrap()) as f64 / WMF_SCALE;
            let y = i32::from_le_bytes(bytes[off + 12..off + 16].try_into().unwrap()) as f64 / WMF_SCALE;
            if ty == 54 {
                doc.primitives.push(VectorPrim::Line { p0: cur, p1: [x, y] });
            }
            cur = [x, y];
        }
        off += sz;
    }
    Ok(doc)
}

pub fn write_dwf_w2d(doc: &VectorDoc2D) -> String {
    let mut s = String::from("(DWF V06.00)\n");
    for (p0, p1) in doc.flatten_segments() {
        s.push_str(&format!(
            "L {:.3},{:.3} {:.3},{:.3}\n",
            p0[0], p0[1], p1[0], p1[1]
        ));
    }
    s.push_str("(EndOfDWF)\n");
    s
}

pub fn read_dwf_w2d(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("dwf utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("L ") {
            let nums: Vec<f64> = rest
                .replace(',', " ")
                .split_whitespace()
                .filter_map(|t| t.parse::<f64>().ok())
                .collect();
            if nums.len() >= 4 {
                doc.primitives.push(VectorPrim::Line {
                    p0: [nums[0], nums[1]],
                    p1: [nums[2], nums[3]],
                });
            }
        }
    }
    Ok(doc)
}

pub fn write_dgn_v7(doc: &VectorDoc2D) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"OXDGN7\0\0");
    for (p0, p1) in doc.flatten_segments() {
        out.push(3); // ISFF Line element type
        out.extend_from_slice(&(p0[0] as f32).to_le_bytes());
        out.extend_from_slice(&(p0[1] as f32).to_le_bytes());
        out.extend_from_slice(&(p1[0] as f32).to_le_bytes());
        out.extend_from_slice(&(p1[1] as f32).to_le_bytes());
    }
    out.push(0xFF); // EOF marker
    out
}

pub fn read_dgn_v7(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.len() < 8 {
        return Err("dgn file too short".to_string());
    }
    let mut doc = VectorDoc2D::new();
    if &bytes[..6] == b"OXDGN7" {
        let mut off = 8usize;
        while off < bytes.len() {
            let ty = bytes[off];
            if ty == 0xFF {
                break;
            }
            if ty == 3 && off + 17 <= bytes.len() {
                let x0 = f32::from_le_bytes(bytes[off + 1..off + 5].try_into().unwrap()) as f64;
                let y0 = f32::from_le_bytes(bytes[off + 5..off + 9].try_into().unwrap()) as f64;
                let x1 = f32::from_le_bytes(bytes[off + 9..off + 13].try_into().unwrap()) as f64;
                let y1 = f32::from_le_bytes(bytes[off + 13..off + 17].try_into().unwrap()) as f64;
                doc.primitives.push(VectorPrim::Line {
                    p0: [x0, y0],
                    p1: [x1, y1],
                });
                off += 17;
            } else {
                break;
            }
        }
    } else {
        doc.warnings
            .push("External MicroStation DGN binary detected (metadata only)".to_string());
        doc.metadata
            .push(("format".to_string(), "DGN binary".to_string()));
    }
    Ok(doc)
}

pub fn write_dwg_stub(_doc: &VectorDoc2D) -> Vec<u8> {
    b"AC1032\0\0\0\0\0\0OXIDE_DWG".to_vec()
}

pub fn read_dwg_stub(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.len() < 6 || !bytes.starts_with(b"AC10") {
        return Err("missing AutoCAD DWG AC10xx signature".to_string());
    }
    let ver = String::from_utf8_lossy(&bytes[..6]).to_string();
    let mut doc = VectorDoc2D::new();
    doc.metadata.push(("dwg_version".to_string(), ver));
    doc.warnings
        .push("DWG proprietary binary stream detected; metadata extracted".to_string());
    Ok(doc)
}

pub fn write_cdr_stub(_doc: &VectorDoc2D) -> Vec<u8> {
    b"RIFF\x10\x00\x00\x00CDRFOxide-EDA".to_vec()
}

pub fn read_cdr_stub(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.len() < 12 || !bytes.starts_with(b"RIFF") || !&bytes[8..11].starts_with(b"CDR") {
        return Err("missing CorelDRAW RIFF/CDR signature".to_string());
    }
    let mut doc = VectorDoc2D::new();
    doc.metadata.push((
        "cdr_tag".to_string(),
        String::from_utf8_lossy(&bytes[8..12]).to_string(),
    ));
    doc.warnings
        .push("CorelDRAW RIFF/CDR container detected; metadata extracted".to_string());
    Ok(doc)
}
