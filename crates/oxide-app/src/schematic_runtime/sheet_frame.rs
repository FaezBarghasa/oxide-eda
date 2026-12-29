//! Schematic sheet frame, zone grid (`1–6`, `A–D`), title block, and
//! active-low overbar (`~{...}` / `/...`) stroke helpers.

use oxide_renderer::schematic::{PolygonInput, TextInput, WireInput};
use oxide_types::schematic::{HAlign, VAlign};

fn push_line(
    out: &mut Vec<WireInput>,
    id: u64,
    p0: [f32; 2],
    p1: [f32; 2],
    width_mm: f32,
    color: [f32; 4],
) {
    out.push(WireInput {
        id,
        p0,
        p1,
        width_mm,
        explicit_color: Some(color),
    });
}

/// Paper dimensions `(width_mm, height_mm)` for standard ISO sheet sizes.
pub(crate) fn paper_dimensions_mm(paper_size: &str) -> (f32, f32) {
    match paper_size.to_ascii_uppercase().as_str() {
        "A3" => (420.0, 297.0),
        "A2" => (594.0, 420.0),
        "A1" => (841.0, 594.0),
        _ => (297.0, 210.0),
    }
}

/// Emits the outer sheet border, inner frame, `1–6` × `A–D` zone ticks/labels,
/// and bottom-right title block.
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_sheet_frame(
    paper_size: &str,
    title_block: &std::collections::HashMap<String, String>,
    border_rgba: [f32; 4],
    fill_rgba: [f32; 4],
    meta_rgba: [f32; 4],
    wire_lines: &mut Vec<WireInput>,
    polygons: &mut Vec<PolygonInput>,
    texts: &mut Vec<TextInput>,
) {
    let (pw, ph) = paper_dimensions_mm(paper_size);
    let m_out = 4.0_f32;
    let m_in = 9.0_f32;
    let frame_w = 0.25_f32;
    let thin_w = 0.14_f32;
    let mut next_id = 0x5F00_0000_0000_0000_u64;
    let mut line = |wires: &mut Vec<WireInput>, p0: [f32; 2], p1: [f32; 2], w: f32| {
        next_id += 1;
        push_line(wires, next_id, p0, p1, w, border_rgba);
    };

    let mut push_rect = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32| {
        line(wire_lines, [x0, y0], [x1, y0], w);
        line(wire_lines, [x1, y0], [x1, y1], w);
        line(wire_lines, [x1, y1], [x0, y1], w);
        line(wire_lines, [x0, y1], [x0, y0], w);
    };

    // Double-line sheet border.
    push_rect(m_out, m_out, pw - m_out, ph - m_out, thin_w);
    push_rect(m_in, m_in, pw - m_in, ph - m_in, frame_w);

    // Zone grid: 6 columns (1..=6) along top & bottom margins.
    let cols = 6usize;
    let inner_w = pw - 2.0 * m_in;
    let col_w = inner_w / cols as f32;
    for i in 0..cols {
        let cx = m_in + (i as f32 + 0.5) * col_w;
        let lbl = (i + 1).to_string();
        for ly in [m_out + 2.5, ph - m_out - 2.5] {
            texts.push(TextInput {
                content: lbl.clone(),
                position: [cx, ly],
                size_mm: 1.8,
                color: border_rgba,
                bold: false,
                italic: false,
                rotation_rad: 0.0,
                h_align: HAlign::Center,
                v_align: VAlign::Center,
            });
        }
        if i > 0 {
            let tx = m_in + i as f32 * col_w;
            line(wire_lines, [tx, m_out], [tx, m_in], thin_w);
            line(wire_lines, [tx, ph - m_in], [tx, ph - m_out], thin_w);
        }
    }

    // Zone grid: 4 rows (A..=D) along left & right margins.
    let rows = ['A', 'B', 'C', 'D'];
    let inner_h = ph - 2.0 * m_in;
    let row_h = inner_h / rows.len() as f32;
    for (i, ch) in rows.iter().enumerate() {
        let cy = m_in + (i as f32 + 0.5) * row_h;
        let lbl = ch.to_string();
        for lx in [m_out + 2.5, pw - m_out - 2.5] {
            texts.push(TextInput {
                content: lbl.clone(),
                position: [lx, cy],
                size_mm: 1.8,
                color: border_rgba,
                bold: false,
                italic: false,
                rotation_rad: 0.0,
                h_align: HAlign::Center,
                v_align: VAlign::Center,
            });
        }
        if i > 0 {
            let ty = m_in + i as f32 * row_h;
            line(wire_lines, [m_out, ty], [m_in, ty], thin_w);
            line(wire_lines, [pw - m_in, ty], [pw - m_out, ty], thin_w);
        }
    }

    // Bottom-right title block — always drawn on sheets using Oxide's frame
    // (even when `title_block` has no explicit entries, matching KiCad's
    // standard sheet footer).
    let bw = 88.0_f32;
    let bh = 22.0_f32;
    let x0 = pw - m_in - bw;
    let y0 = ph - m_in - bh;
    polygons.push(PolygonInput {
        vertices: vec![[x0, y0], [x0 + bw, y0], [x0 + bw, y0 + bh], [x0, y0 + bh]],
        fill_color: [fill_rgba[0], fill_rgba[1], fill_rgba[2], 0.0],
        stroke_color: Some(border_rgba),
        stroke_width_mm: frame_w,
    });
    line(wire_lines, [x0, y0 + 10.5], [x0 + bw, y0 + 10.5], thin_w);
    let title = title_block
        .get("title")
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("Untitled Schematic");
    let rev = title_block.get("rev").map(String::as_str).unwrap_or("");
    let date = title_block.get("date").map(String::as_str).unwrap_or("");
    let company = title_block.get("company").map(String::as_str).unwrap_or("");
    texts.push(TextInput {
        content: title.to_string(),
        position: [x0 + 3.0, y0 + 4.2],
        size_mm: 2.2,
        color: border_rgba,
        bold: true,
        italic: false,
        rotation_rad: 0.0,
        h_align: HAlign::Left,
        v_align: VAlign::Top,
    });
    let mut meta_parts = Vec::new();
    meta_parts.push(format!("Size: {paper_size}"));
    if !company.is_empty() {
        meta_parts.push(company.to_string());
    }
    if !rev.is_empty() {
        meta_parts.push(format!("Rev: {rev}"));
    }
    if !date.is_empty() {
        meta_parts.push(date.to_string());
    }
    let meta = meta_parts.join("  •  ");
    texts.push(TextInput {
        content: meta,
        position: [x0 + 3.0, y0 + 13.5],
        size_mm: 1.4,
        color: meta_rgba,
        bold: false,
        italic: false,
        rotation_rad: 0.0,
        h_align: HAlign::Left,
        v_align: VAlign::Top,
    });
}

/// Strip KiCad active-low overbar markup (`~{RESET}` → `RESET`, `/CS` → `CS`)
/// and return `(clean_text, overbar_char_ranges)` where each range is
/// `(start_char, end_char)` in `clean_text`.
pub(crate) fn parse_overbar_text(raw: &str) -> (String, Vec<(usize, usize)>) {
    let mut clean = String::with_capacity(raw.len());
    let mut spans = Vec::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '~' && chars.peek() == Some(&'{') {
            chars.next();
            let start = clean.chars().count();
            for inner in chars.by_ref() {
                if inner == '}' {
                    break;
                }
                clean.push(inner);
            }
            let end = clean.chars().count();
            if end > start {
                spans.push((start, end));
            }
        } else {
            clean.push(ch);
        }
    }
    // Single-token leading-slash active-low convention (`/RESET`, `/CS`).
    if spans.is_empty()
        && let Some(stripped) = clean.strip_prefix('/')
        && stripped.len() >= 2
        && stripped
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        let out = stripped.to_string();
        let len = out.chars().count();
        return (out, vec![(0, len)]);
    }
    (clean, spans)
}

/// Emit crisp horizontal overbar line segments above each active-low span.
pub(crate) fn emit_overbar_strokes(
    clean_text: &str,
    spans: &[(usize, usize)],
    origin: [f32; 2],
    size_mm: f32,
    h_align: HAlign,
    color: [f32; 4],
    wire_lines: &mut Vec<WireInput>,
) {
    if spans.is_empty() || clean_text.is_empty() {
        return;
    }
    let char_w = size_mm * 0.62;
    let total_w = clean_text.chars().count() as f32 * char_w;
    let base_x = match h_align {
        HAlign::Left => origin[0],
        HAlign::Center => origin[0] - total_w * 0.5,
        HAlign::Right => origin[0] - total_w,
    };
    let bar_y = origin[1] - size_mm * 0.85;
    let bar_w = (size_mm * 0.11).clamp(0.10, 0.28);
    for (idx, &(start, end)) in spans.iter().enumerate() {
        if end > start {
            push_line(
                wire_lines,
                0x5E00_0000_0000_0000_u64 + wire_lines.len() as u64 + idx as u64,
                [base_x + start as f32 * char_w, bar_y],
                [base_x + end as f32 * char_w, bar_y],
                bar_w,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_overbar_kicad_tilde_and_leading_slash() {
        let (clean, spans) = parse_overbar_text("~{RESET}_IN");
        assert_eq!(clean, "RESET_IN");
        assert_eq!(spans, vec![(0, 5)]);

        let (clean2, spans2) = parse_overbar_text("/CS");
        assert_eq!(clean2, "CS");
        assert_eq!(spans2, vec![(0, 2)]);

        let (clean3, spans3) = parse_overbar_text("VCC_3V3");
        assert_eq!(clean3, "VCC_3V3");
        assert!(spans3.is_empty());
    }

    #[test]
    fn sheet_frame_emits_zone_labels_and_border() {
        let mut lines = Vec::new();
        let mut polys = Vec::new();
        let mut texts = Vec::new();
        let mut tb = std::collections::HashMap::new();
        tb.insert("title".to_string(), "Easyduino ESP32".to_string());
        emit_sheet_frame(
            "A4",
            &tb,
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0, 1.0],
            [0.2, 0.2, 0.2, 1.0],
            &mut lines,
            &mut polys,
            &mut texts,
        );
        assert!(lines.len() >= 20);
        assert_eq!(polys.len(), 1);
        // 6*2 col labels + 4*2 row labels + 1 title = 21 texts
        assert_eq!(texts.len(), 21);
    }
}
