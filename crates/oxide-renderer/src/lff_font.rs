//! SPDX-License-Identifier: GPL-3.0-or-later
//!
//! LibreCAD LFF single-line stroke-font parser and tessellator, selectively ported
//! from `reference/OpenCADStudio/crates/ocs_text/src/lff.rs` (zero external deps).
//!
//! Intended for crisp infinite-zoom PCB silkscreen designators, DXF/Gerber vector
//! text, and annotations using the embedded `standard.lff` stroke font (11 KB).

use std::collections::HashMap;
use std::sync::OnceLock;

/// Embedded single-line stroke font (`standard.lff`, cap height = 9 glyph units).
pub const STANDARD_LFF_SRC: &str = include_str!("../assets/fonts/standard.lff");

/// One polyline stroke in glyph-local coordinates (`[x, y]`).
pub type Stroke = Vec<[f32; 2]>;

/// Parsed LFF font table.
#[derive(Debug, Clone)]
pub struct LffFont {
    pub name: String,
    pub letter_spacing: f32,
    pub word_spacing: f32,
    pub line_spacing_factor: f32,
    glyphs: HashMap<char, Vec<Stroke>>,
    composites: HashMap<char, Vec<char>>,
}

impl LffFont {
    /// Parse an LFF font file from UTF-8 text.
    pub fn parse(src: &str) -> Self {
        let mut name = String::new();
        let mut letter_spacing = 3.0_f32;
        let mut word_spacing = 6.75_f32;
        let mut line_spacing_factor = 1.0_f32;
        let mut glyphs: HashMap<char, Vec<Stroke>> = HashMap::new();
        let mut composites: HashMap<char, Vec<char>> = HashMap::new();
        let mut current: Option<char> = None;

        for raw in src.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix('#') {
                if let Some((k, v)) = rest.split_once(':') {
                    let key = k.trim().to_ascii_lowercase();
                    let val = v.trim();
                    match key.as_str() {
                        "name" => name = val.to_string(),
                        "letterspacing" => {
                            if let Ok(n) = val.parse::<f32>() {
                                letter_spacing = n;
                            }
                        }
                        "wordspacing" => {
                            if let Ok(n) = val.parse::<f32>() {
                                word_spacing = n;
                            }
                        }
                        "linespacingfactor" => {
                            if let Ok(n) = val.parse::<f32>() {
                                line_spacing_factor = n;
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }
            if line.starts_with('[')
                && let Some(end) = line.find(']')
            {
                let hex = line[1..end].trim();
                current = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
                if let Some(ch) = current {
                    glyphs.entry(ch).or_default();
                }
                continue;
            }
            let Some(ch) = current else {
                continue;
            };
            if let Some(hex) = line.strip_prefix('C') {
                if let Some(ref_ch) = u32::from_str_radix(hex.trim(), 16)
                    .ok()
                    .and_then(char::from_u32)
                {
                    composites.entry(ch).or_default().push(ref_ch);
                }
                continue;
            }
            let stroke = parse_stroke_line(line);
            if stroke.len() >= 2 {
                glyphs.entry(ch).or_default().push(stroke);
            }
        }

        Self {
            name,
            letter_spacing,
            word_spacing,
            line_spacing_factor,
            glyphs,
            composites,
        }
    }

    /// Return all strokes for `ch`, resolving single-level composite references (`C<hex>`).
    pub fn glyph_strokes(&self, ch: char) -> Vec<Stroke> {
        let mut out = self.glyphs.get(&ch).cloned().unwrap_or_default();
        if let Some(refs) = self.composites.get(&ch) {
            for r in refs {
                if let Some(base) = self.glyphs.get(r) {
                    out.extend(base.iter().cloned());
                }
            }
        }
        out
    }

    /// Return the horizontal advance width of `ch` in glyph units (cap height = 9.0).
    pub fn glyph_advance(&self, ch: char) -> f32 {
        if ch == ' ' {
            return self.word_spacing;
        }
        let strokes = self.glyph_strokes(ch);
        let mut max_x = 0.0_f32;
        for s in &strokes {
            for p in s {
                if p[0] > max_x {
                    max_x = p[0];
                }
            }
        }
        if max_x <= 0.0 {
            self.letter_spacing
        } else {
            max_x + self.letter_spacing
        }
    }

    /// Number of loaded glyphs.
    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }
}

/// Global cached `standard.lff` font instance.
pub fn standard_font() -> &'static LffFont {
    static FONT: OnceLock<LffFont> = OnceLock::new();
    FONT.get_or_init(|| LffFont::parse(STANDARD_LFF_SRC))
}

/// Tessellate a single-line text string into world-space 2D polyline strokes.
///
/// Cap height is 9 glyph units, scaled by `height / 9.0`.
pub fn tessellate_text_run(
    font: &LffFont,
    origin: [f32; 2],
    height: f32,
    rotation_rad: f32,
    width_factor: f32,
    text: &str,
) -> Vec<Stroke> {
    let scale = height / 9.0;
    let wf = if width_factor.is_finite() && width_factor > 0.0 {
        width_factor
    } else {
        1.0
    };
    let (sin_r, cos_r) = rotation_rad.sin_cos();
    let mut cursor_x = 0.0_f32;
    let mut out = Vec::new();

    for ch in text.chars() {
        let strokes = font.glyph_strokes(ch);
        for s in strokes {
            let transformed: Stroke = s
                .into_iter()
                .map(|p| {
                    let lx = (cursor_x + p[0]) * scale * wf;
                    let ly = p[1] * scale;
                    [
                        origin[0] + lx * cos_r - ly * sin_r,
                        origin[1] + lx * sin_r + ly * cos_r,
                    ]
                })
                .collect();
            if transformed.len() >= 2 {
                out.push(transformed);
            }
        }
        cursor_x += font.glyph_advance(ch);
    }

    out
}

fn parse_stroke_line(line: &str) -> Stroke {
    let mut raw_pts: Vec<([f32; 2], f32)> = Vec::new();
    for seg in line.split(';') {
        let parts: Vec<&str> = seg.split(',').collect();
        if parts.len() < 2 {
            continue;
        }
        let (Ok(x), Ok(y)) = (parts[0].trim().parse::<f32>(), parts[1].trim().parse::<f32>()) else {
            continue;
        };
        let bulge = parts
            .get(2)
            .and_then(|s| s.trim().strip_prefix('A'))
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(0.0);
        raw_pts.push(([x, y], bulge));
    }

    let mut out = Vec::with_capacity(raw_pts.len());
    for i in 0..raw_pts.len() {
        let (p0, bulge) = raw_pts[i];
        out.push(p0);
        if i + 1 < raw_pts.len() && bulge.abs() > 1e-4 {
            let p1 = raw_pts[i + 1].0;
            append_bulge_arc(&mut out, p0, p1, bulge, 8);
        }
    }
    out
}

fn append_bulge_arc(out: &mut Stroke, p0: [f32; 2], p1: [f32; 2], bulge: f32, steps: usize) {
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let chord = (dx * dx + dy * dy).sqrt();
    if chord < 1e-6 {
        return;
    }
    let theta = 4.0 * bulge.atan();
    let radius = chord / (2.0 * (theta * 0.5).sin().abs().max(1e-6));
    let mid = [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1])];
    let nx = -dy / chord;
    let ny = dx / chord;
    let dist_sq = (radius * radius - 0.25 * chord * chord).max(0.0);
    let h = dist_sq.sqrt() * bulge.signum() * if theta.abs() > std::f32::consts::PI { -1.0 } else { 1.0 };
    let cx = mid[0] + nx * h;
    let cy = mid[1] + ny * h;
    let a0 = (p0[1] - cy).atan2(p0[0] - cx);
    for s in 1..steps {
        let t = s as f32 / steps as f32;
        let a = a0 + theta * t;
        out.push([cx + radius * a.cos(), cy + radius * a.sin()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_embedded_standard_lff_and_tessellates_designators() {
        let font = standard_font();
        assert!(font.glyph_count() > 50, "expected > 50 glyphs, got {}", font.glyph_count());
        let strokes = tessellate_text_run(font, [10.0, 20.0], 1.5, 0.0, 1.0, "R1 U2 VCC");
        assert!(!strokes.is_empty(), "silkscreen text must produce strokes");
        // All emitted vertices should be anchored near/right of origin [10, 20].
        assert!(strokes.iter().flatten().all(|p| p[0] >= 9.0 && p[1] >= 18.0));
    }
}
