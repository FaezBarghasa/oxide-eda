//! Gerber RS-274X / X2 layer parser (CAMtastic-grade reverse engineering).
//!
//! Parses extended-code blocks (`%FS…%` coordinate format, `%ADD…%`
//! apertures, `%MO…%` units) and the regular command stream (D01 draw /
//! D02 stroke / D03 flash, G01 linear / G02-G03 arc interpolation) into
//! flashes, draws, and a total wire length — the geometry a CAM system
//! needs before layer assignment.
//!
//! Arc interpolation is chord-approximated (the `arc` flag on each Draw
//! records that a full arc subdivision is a refinement, not a gap).

use std::collections::HashMap;

use oxide_types::{CamLayerType, CoordinatePrecision};
use serde::{Deserialize, Serialize};

use crate::{CamReError, detect_layer_type};

/// An aperture definition from a `%ADD` extended code. Sizes in nanometres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Aperture {
    /// Round aperture — `C<diameter>`.
    Circle { diameter_nm: i64 },
    /// Oval aperture — `O<width>x<height>`.
    Oval { width_nm: i64, height_nm: i64 },
    /// Rectangle aperture — `R<width>x<height>`.
    Rect { width_nm: i64, height_nm: i64 },
    /// Polygonal aperture — `P<vertices>,<rotation>,…` (macro body vertices
    /// are not expanded; the vertex count and rotation are kept).
    Polygon {
        vertex_count: usize,
        rotation_deg: f64,
    },
}

/// A D03 flash (exposure of one aperture at one position).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flash {
    pub aperture_dcode: u32,
    pub x_nm: i64,
    pub y_nm: i64,
}

/// A D01 draw segment between two positions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Draw {
    pub aperture_dcode: u32,
    pub from_nm: (i64, i64),
    pub to_nm: (i64, i64),
    /// True when the segment came from a G02/G03 arc (chord approximation).
    pub arc: bool,
}

/// A parsed Gerber layer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GerberLayer {
    pub name: String,
    pub layer_type: CamLayerType,
    pub precision: CoordinatePrecision,
    pub apertures: HashMap<u32, Aperture>,
    pub flashes: Vec<Flash>,
    pub draws: Vec<Draw>,
    /// Sum of straight-segment lengths of all draws (arc chords counted).
    pub total_wire_length_nm: i64,
}

/// Coordinate-format state from `%FS:` (e.g. `FS:LAX23Y23*` → leading-zero
/// suppression, absolute, X/Y 2 integer / 3 decimal digits).
#[derive(Debug, Clone, Copy)]
struct FsState {
    x_int: usize,
    x_dec: usize,
    y_int: usize,
    y_dec: usize,
    leading_zero: bool,
    trailing_zero: bool,
    absolute: bool,
}

impl Default for FsState {
    fn default() -> Self {
        Self {
            x_int: 6,
            x_dec: 0,
            y_int: 6,
            y_dec: 0,
            leading_zero: false,
            trailing_zero: false,
            absolute: true,
        }
    }
}

/// Parse Gerber RS-274X/X2 text into a [`GerberLayer`].
///
/// `name` is the file name — it also drives [`detect_layer_type`].
pub fn parse_gerber(name: &str, text: &str) -> Result<GerberLayer, CamReError> {
    let mut fs = FsState::default();
    let mut unit_nm_per_raw = 1e6; // metric default: raw units are mm
    let mut apertures: HashMap<u32, Aperture> = HashMap::new();
    let mut flashes = Vec::new();
    let mut draws = Vec::new();

    let mut current_dcode: Option<u32> = None;
    let mut last_pos: Option<(i64, i64)> = None;
    let mut mode_linear = true;
    let mut arc_cw = false;

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let line_no = line_no + 1;

        // Extended code block: %…% (may hold several *-separated codes).
        if line.starts_with('%') {
            let inner = line.trim_start_matches('%').trim_end_matches('%');
            for part in inner.split('*') {
                let part = part.trim();
                if let Some(rest) = part.strip_prefix("FS") {
                    fs = parse_fs(rest).ok_or(CamReError::Parse {
                        format: "gerber",
                        line: line_no,
                        message: format!("malformed FS code `{rest}`"),
                    })?;
                } else if let Some(rest) = part.strip_prefix("MO") {
                    // Standard `%MOIN*%`; tolerate the `%MO:IN*%` variant.
                    let rest = rest.trim().trim_start_matches(':');
                    unit_nm_per_raw = if rest.eq_ignore_ascii_case("IN") {
                        25.4e6
                    } else {
                        1e6
                    };
                } else if let Some(rest) = part.strip_prefix("ADD")
                    && let Some((dcode, aperture)) = parse_add(rest)
                {
                    apertures.insert(dcode, aperture);
                }
                // TF/LP/AM codes: not needed for geometry.
            }
            continue;
        }

        // Regular command block: split on '*'.
        for part in line.split('*') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            parse_command(
                part,
                &fs,
                unit_nm_per_raw,
                &mut current_dcode,
                &mut last_pos,
                &mut mode_linear,
                &mut arc_cw,
                &mut flashes,
                &mut draws,
            );
        }
    }

    let total_wire_length_nm: i64 = draws
        .iter()
        .map(|d| {
            let dx = d.to_nm.0 - d.from_nm.0;
            let dy = d.to_nm.1 - d.from_nm.1;
            ((dx * dx + dy * dy) as f64).sqrt() as i64
        })
        .sum();

    Ok(GerberLayer {
        name: name.to_string(),
        layer_type: detect_layer_type(name),
        precision: CoordinatePrecision::Format2_3,
        apertures,
        flashes,
        draws,
        total_wire_length_nm,
    })
}

/// Parse an `FS` code body (e.g. `LAX23Y23`, `TAI34`).
///
/// KiCad's rs274x.cpp convention: after each axis letter, the FIRST digit
/// is the integer-digit count and the SECOND is the decimal-digit count
/// (`X23` → 2 integer / 3 decimal digits).
fn parse_fs(rest: &str) -> Option<FsState> {
    let mut fs = FsState::default();
    let mut i = 0;
    let chars: Vec<char> = rest.chars().collect();
    while i < chars.len() {
        match chars[i] {
            'L' => fs.leading_zero = true,
            'T' => fs.trailing_zero = true,
            'A' => fs.absolute = true,
            'I' => fs.absolute = false,
            'X' | 'Y' => {
                let int_digits =
                    chars.get(i + 1).and_then(|c| c.to_digit(10)).unwrap_or(6) as usize;
                let dec_digits =
                    chars.get(i + 2).and_then(|c| c.to_digit(10)).unwrap_or(0) as usize;
                if chars[i] == 'X' {
                    fs.x_int = int_digits;
                    fs.x_dec = dec_digits;
                } else {
                    fs.y_int = int_digits;
                    fs.y_dec = dec_digits;
                }
                i += 2;
            }
            _ => {}
        }
        i += 1;
    }
    Some(fs)
}

/// Parse an `ADD` code body (e.g. `10C,0.015`, `11R,0.06X0.06`, `C,0.5`).
fn parse_add(rest: &str) -> Option<(u32, Aperture)> {
    let rest = rest.trim();
    // Leading digits = D-code (may be absent when the file omits them).
    let dcode_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
    let dcode: u32 = rest[..dcode_end].parse().unwrap_or(0);
    let spec = &rest[dcode_end..];
    let shape = spec.chars().next()?;
    let body = &spec[1..];
    let nums: Vec<f64> = body
        .split(['X', 'x', ',', '*'])
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();
    let ap = match shape {
        'C' => Aperture::Circle {
            diameter_nm: (nums.first().copied()? * 1e6) as i64,
        },
        'O' => Aperture::Oval {
            width_nm: (nums.first().copied()? * 1e6) as i64,
            height_nm: (nums.get(1).copied()? * 1e6) as i64,
        },
        'R' => Aperture::Rect {
            width_nm: (nums.first().copied()? * 1e6) as i64,
            height_nm: (nums.get(1).copied()? * 1e6) as i64,
        },
        'P' => Aperture::Polygon {
            vertex_count: nums.first().copied()? as usize,
            rotation_deg: nums.get(1).copied().unwrap_or(0.0),
        },
        _ => return None,
    };
    Some((dcode, ap))
}

#[allow(clippy::too_many_arguments)]
fn parse_command(
    part: &str,
    fs: &FsState,
    unit_nm_per_raw: f64,
    current_dcode: &mut Option<u32>,
    last_pos: &mut Option<(i64, i64)>,
    mode_linear: &mut bool,
    arc_cw: &mut bool,
    flashes: &mut Vec<Flash>,
    draws: &mut Vec<Draw>,
) {
    // Scan the token for X/Y coordinate runs and G/D code runs in order —
    // real Gerber blocks mix them (`X10000Y0D01*`, `G54D10*`).
    let bytes = part.as_bytes();
    let mut i = 0;
    let mut x_tok: Option<String> = None;
    let mut y_tok: Option<String> = None;
    while i < bytes.len() {
        match bytes[i] {
            b'X' | b'Y' => {
                let is_x = bytes[i] == b'X';
                let mut buf = String::new();
                i += 1;
                if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                    buf.push(bytes[i] as char);
                    i += 1;
                }
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    buf.push(bytes[i] as char);
                    i += 1;
                }
                if !buf.is_empty() {
                    if is_x {
                        x_tok = Some(buf);
                    } else {
                        y_tok = Some(buf);
                    }
                }
            }
            b'G' => {
                let code: String = part[i + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                match code.as_str() {
                    "01" => *mode_linear = true,
                    "02" => {
                        *mode_linear = false;
                        *arc_cw = true;
                    }
                    "03" => {
                        *mode_linear = false;
                        *arc_cw = false;
                    }
                    _ => {}
                }
                i += 1 + code.len();
            }
            b'D' => {
                let mut num = String::new();
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    num.push(bytes[i] as char);
                    i += 1;
                }
                let dcode: u32 = num.parse().unwrap_or(0);
                match dcode {
                    1 => {
                        // D01: expose at the current position. After a
                        // previous position this is a DRAW segment; without
                        // one it is a flash.
                        let (x, y) = parse_coords(
                            x_tok.as_deref(),
                            y_tok.as_deref(),
                            fs,
                            unit_nm_per_raw,
                            last_pos.as_ref(),
                        );
                        if let Some(code) = *current_dcode {
                            if let Some((px, py)) = *last_pos {
                                if px != x || py != y {
                                    draws.push(Draw {
                                        aperture_dcode: code,
                                        from_nm: (px, py),
                                        to_nm: (x, y),
                                        arc: !*mode_linear,
                                    });
                                }
                            } else {
                                flashes.push(Flash {
                                    aperture_dcode: code,
                                    x_nm: x,
                                    y_nm: y,
                                });
                            }
                        }
                        *last_pos = Some((x, y));
                    }
                    2 => {
                        // D02: stroke to the current position (no geometry).
                        let (x, y) = parse_coords(
                            x_tok.as_deref(),
                            y_tok.as_deref(),
                            fs,
                            unit_nm_per_raw,
                            last_pos.as_ref(),
                        );
                        *last_pos = Some((x, y));
                    }
                    3 => {
                        // D03: flash at the current position. The position
                        // is recorded — subsequent D01s draw from here.
                        let (x, y) = parse_coords(
                            x_tok.as_deref(),
                            y_tok.as_deref(),
                            fs,
                            unit_nm_per_raw,
                            last_pos.as_ref(),
                        );
                        if let Some(code) = *current_dcode {
                            flashes.push(Flash {
                                aperture_dcode: code,
                                x_nm: x,
                                y_nm: y,
                            });
                        }
                        *last_pos = Some((x, y));
                    }
                    10..=99 => {
                        // Aperture select: no coordinates; reset position.
                        *current_dcode = Some(dcode);
                        *last_pos = None;
                    }
                    _ => {}
                }
                // Coordinates belong to this D code — consumed.
                x_tok = None;
                y_tok = None;
            }
            _ => i += 1,
        }
    }
}

/// Parse `X<val>Y<val>` tokens (either may be omitted — an omitted axis
/// keeps the previous position) into nanometre coordinates, applying the
/// FS digit counts, zero-suppression rules, and absolute/incremental mode.
fn parse_coords(
    x: Option<&str>,
    y: Option<&str>,
    fs: &FsState,
    unit_nm_per_raw: f64,
    last: Option<&(i64, i64)>,
) -> (i64, i64) {
    // Decode one axis token: pad per the zero-suppression rules, then split
    // into integer/decimal parts at the FS digit counts.
    let decode = |token: &str, int: usize, dec: usize| -> f64 {
        let (sign, digits) = if let Some(r) = token.strip_prefix('-') {
            (-1.0f64, r)
        } else if let Some(r) = token.strip_prefix('+') {
            (1.0, r)
        } else {
            (1.0, token)
        };
        let total = int + dec;
        let mut d = digits.to_string();
        if fs.leading_zero && d.len() < total {
            d.insert_str(0, &"0".repeat(total - d.len()));
        } else if !fs.trailing_zero && d.len() < total {
            d.push_str(&"0".repeat(total - d.len()));
        }
        let split = int.min(d.len());
        let int_part: f64 = d[..split].parse().unwrap_or(0.0);
        let dec_part: f64 = if split < d.len() {
            d[split..].parse::<f64>().unwrap_or(0.0) / 10f64.powi((d.len() - split) as i32)
        } else {
            0.0
        };
        sign * (int_part + dec_part)
    };
    let prev = last.copied().unwrap_or((0, 0));
    let axis = |tokens: Option<&str>, int: usize, dec: usize, prev_nm: i64| -> i64 {
        let Some(tokens) = tokens else {
            return prev_nm; // omitted axis keeps the previous position
        };
        let raw_nm = decode(tokens, int, dec) * unit_nm_per_raw;
        if fs.absolute {
            raw_nm as i64
        } else {
            prev_nm + raw_nm as i64
        }
    };
    (
        axis(x, fs.x_int, fs.x_dec, prev.0),
        axis(y, fs.y_int, fs.y_dec, prev.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_format_apertures_and_geometry() {
        // X3.4 format: "10000" (leading-zero suppressed) pads to "0010000"
        // → 1.0000 mm = 1 000 000 nm.
        let text = "%MO:MM*\n%FS:LAX34Y34*\n%ADD10C,0.5*\n%ADD11R,1.0X0.5*\n%\n\
                      D10*\nX0Y0D03*\nX10000Y0D03*\n%\n\
                      D11*\nX0Y0D02*\nX10000Y0D01*\n";
        let layer = parse_gerber("top.gtl", text).expect("parse");
        assert_eq!(layer.layer_type, CamLayerType::Signal);
        assert_eq!(layer.apertures.len(), 2);
        assert!(matches!(
            layer.apertures.get(&10),
            Some(Aperture::Circle {
                diameter_nm: 500_000
            })
        ));
        assert!(matches!(
            layer.apertures.get(&11),
            Some(Aperture::Rect {
                width_nm: 1_000_000,
                height_nm: 500_000
            })
        ));
        // Two D03 flashes (0 and 1.0 mm) + one D01 draw (the D01 after a
        // D02 is a segment, not a flash).
        assert_eq!(layer.flashes.len(), 2);
        assert_eq!(layer.flashes[0].x_nm, 0);
        assert_eq!(layer.flashes[1].x_nm, 1_000_000);
        assert_eq!(layer.draws.len(), 1);
        assert_eq!(layer.draws[0].from_nm, (0, 0));
        assert_eq!(layer.draws[0].to_nm, (1_000_000, 0));
        assert_eq!(layer.total_wire_length_nm, 1_000_000);
    }

    #[test]
    fn imperial_units_and_incremental_mode() {
        // MOIN + FS:I (incremental): X+100 with X2.3 → 0.100 in = 2.54 mm.
        let text = "%MO:IN*\n%FS:ILX23Y23*\n%ADD10C,0.015*\n%\nD10*\nX0Y0D03*\nX+100Y0D01*\n";
        let layer = parse_gerber("bottom.gbl", text).expect("parse");
        assert_eq!(layer.flashes.len(), 1);
        assert_eq!(layer.flashes[0].x_nm, 0);
        // Incremental D01 from (0,0): +0.100 in = 2 540 000 nm.
        assert_eq!(layer.draws.len(), 1);
        assert_eq!(layer.draws[0].to_nm, (2_540_000, 0));
    }

    #[test]
    fn aperture_parsing_covers_oval_and_polygon() {
        let (code, ap) = parse_add("12O,0.3X0.6").expect("oval");
        assert_eq!(code, 12);
        assert!(matches!(
            ap,
            Aperture::Oval {
                width_nm: 300_000,
                height_nm: 600_000
            }
        ));
        let (_, ap) = parse_add("13P,16,90").expect("polygon");
        assert!(matches!(
            ap,
            Aperture::Polygon {
                vertex_count: 16,
                rotation_deg: 90.0
            }
        ));
    }

    #[test]
    fn leading_zero_suppression_is_padded() {
        // FS:LAX34 — "X1Y0" must pad to 7 digits (3 int / 4 dec) →
        // "0000001" → 0.0001 mm = 100 nm.
        let text = "%FS:LAX34Y34*\n%ADD10C,0.5*\n%\nD10*\nX1Y0D03*\n";
        let layer = parse_gerber("pad.gtl", text).expect("parse");
        assert_eq!(layer.flashes.len(), 1);
        assert_eq!(layer.flashes[0].x_nm, 100);
    }
}
