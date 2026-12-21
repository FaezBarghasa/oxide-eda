//! Excellon NC-drill parser (CAMtastic-grade reverse engineering).
//!
//! Parses the `%`-header (unit `METRIC`/`INCH`/`LCH`, `FMAT`, `TZ`/`LZ`
//! zero variants, `T…F…S…C…` tool definitions), `;FILE_FORMAT=a:b`
//! comments, and the body (tool selects `T{n}`, `G90`/`G91` modes, `G05`
//! drill / `G85` rout cycles, `X/Y` coordinates, `M30` end) into drill
//! tools and hit positions in nanometres.
//!
//! Coordinate digit splits follow KiCad's gerbview defaults: metric 3:3,
//! inch 2:4 (integer:mantissa digits), overridable per file.

use oxide_types::{CamLayerType, CoordinatePrecision};
use serde::{Deserialize, Serialize};

use crate::{CamReError, detect_layer_type};

/// A drill tool defined in the header (`T{n}F{feed}S{speed}C{comment}`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrillTool {
    pub number: u32,
    /// Drill diameter in nanometres (from the `C` comment when present).
    pub diameter_nm: i64,
    /// Feed rate (`F`) as written, in file units per minute.
    pub feed: Option<f64>,
    /// Spindle speed (`S`) as written, in RPM.
    pub speed: Option<f64>,
}

/// One drill/rout hit at the currently selected tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrillHit {
    pub tool_number: u32,
    pub x_nm: i64,
    pub y_nm: i64,
    /// True for `G85` rout cycles (vs `G05` drill cycles).
    pub rout: bool,
}

/// A parsed Excellon drill file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcellonDrill {
    pub name: String,
    pub layer_type: CamLayerType,
    pub precision: CoordinatePrecision,
    pub tools: Vec<DrillTool>,
    pub hits: Vec<DrillHit>,
}

/// Coordinate/unit state derived from the header.
#[derive(Debug, Clone, Copy)]
struct DrillState {
    unit_nm_per_raw: f64,
    int_digits: usize,
    dec_digits: usize,
    leading_zero: bool,
    trailing_zero: bool,
    absolute: bool,
}

impl Default for DrillState {
    fn default() -> Self {
        Self {
            unit_nm_per_raw: 1e6, // metric default
            int_digits: 3,
            dec_digits: 3,
            leading_zero: false,
            trailing_zero: false,
            absolute: true,
        }
    }
}

/// Parse Excellon NC-drill text into an [`ExcellonDrill`].
pub fn parse_excellon(name: &str, text: &str) -> Result<ExcellonDrill, CamReError> {
    // Pre-scan `;FILE_FORMAT=a:b` overrides: they apply AFTER the unit
    // headers (which may come later and would otherwise reset the digits).
    let mut file_format: Option<(usize, usize)> = None;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if let Some(fmt) = line.strip_prefix(";FILE_FORMAT=") {
            if let Some((a, b)) = fmt.trim_end_matches('%').trim().split_once(':')
                && let (Some(i), Some(m)) = (a.trim().parse().ok(), b.trim().parse().ok())
            {
                file_format = Some((i, m));
            }
        }
    }

    let mut tools: Vec<DrillTool> = Vec::new();
    let mut hits: Vec<DrillHit> = Vec::new();
    let mut st = DrillState::default();
    let mut current_tool: Option<u32> = None;
    let mut rout_mode = false;
    let mut last_pos: Option<(i64, i64)> = None;
    let mut ended = false;
    let mut body_started = false;

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || ended {
            continue;
        }
        let line_no = line_no + 1;

        // `;FILE_FORMAT=4:4` comment: applied once, before the first body
        // command (headers may reset the digit defaults; the override wins).
        if line.starts_with(";FILE_FORMAT=") {
            continue;
        }

        // Header block(s): %…%-wrapped (may span lines).
        if line.starts_with('%') {
            let inner = line.trim_start_matches('%').trim_end_matches('%');
            parse_excellon_header(inner, &mut tools, &mut st, line_no)?;
            continue;
        }

        // First body line: apply the pending FILE_FORMAT override.
        if !body_started {
            body_started = true;
            if let Some((i, m)) = file_format {
                st.int_digits = i;
                st.dec_digits = m;
            }
        }

        // Body: '*' and newline separated command tokens.
        for token in line.split('*') {
            let token = token.trim();
            if token.is_empty() {
                continue;
            }
            let mut x: Option<i64> = None;
            let mut y: Option<i64> = None;
            let bytes = token.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                match bytes[i] {
                    b'T' => {
                        let mut num = String::new();
                        i += 1;
                        while i < bytes.len() && bytes[i].is_ascii_digit() {
                            num.push(bytes[i] as char);
                            i += 1;
                        }
                        let n: u32 = num.parse().unwrap_or(0);
                        current_tool = if n == 0 { None } else { Some(n) };
                    }
                    b'G' if token[i..].starts_with("G90") => {
                        st.absolute = true;
                        i += 3;
                    }
                    b'G' if token[i..].starts_with("G91") => {
                        st.absolute = false;
                        i += 3;
                    }
                    b'G' if token[i..].starts_with("G05") => {
                        rout_mode = false;
                        i += 3;
                    }
                    b'G' if token[i..].starts_with("G85") => {
                        rout_mode = true;
                        i += 3;
                    }
                    b'M' if token[i..].starts_with("M30") || token[i..].starts_with("M02") => {
                        ended = true;
                        i += 2;
                    }
                    b'X' | b'Y' => {
                        let is_x = bytes[i] == b'X';
                        // Collect sign + digits + dot following the axis letter.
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
                        let nm = decode_coord(&buf, &st) * st.unit_nm_per_raw;
                        let prev = last_pos.unwrap_or((0, 0));
                        let val = if st.absolute {
                            nm as i64
                        } else if is_x {
                            prev.0 + nm as i64
                        } else {
                            prev.1 + nm as i64
                        };
                        if is_x {
                            x = Some(val);
                        } else {
                            y = Some(val);
                        }
                    }
                    _ => i += 1,
                }
            }
            // Emit one hit per coordinate-bearing token.
            if x.is_some() || y.is_some() {
                let base = last_pos.unwrap_or((0, 0));
                let nx = x.unwrap_or(base.0);
                let ny = y.unwrap_or(base.1);
                last_pos = Some((nx, ny));
                if let Some(tool) = current_tool {
                    hits.push(DrillHit {
                        tool_number: tool,
                        x_nm: nx,
                        y_nm: ny,
                        rout: rout_mode,
                    });
                }
            }
        }
    }

    Ok(ExcellonDrill {
        name: name.to_string(),
        layer_type: detect_layer_type(name),
        precision: CoordinatePrecision::Format2_3,
        tools,
        hits,
    })
}

/// Decode one coordinate token with the digit-split + zero-suppression rules.
fn decode_coord(token: &str, st: &DrillState) -> f64 {
    let (sign, digits) = if let Some(r) = token.strip_prefix('-') {
        (-1.0f64, r)
    } else if let Some(r) = token.strip_prefix('+') {
        (1.0, r)
    } else {
        (1.0, token)
    };
    let total = st.int_digits + st.dec_digits;
    let mut d = digits.to_string();
    if st.leading_zero && d.len() < total {
        d.insert_str(0, &"0".repeat(total - d.len()));
    } else if !st.trailing_zero && d.len() < total {
        d.push_str(&"0".repeat(total - d.len()));
    }
    let split = st.int_digits.min(d.len());
    let int_part: f64 = d[..split].parse().unwrap_or(0.0);
    let dec_part: f64 = if split < d.len() {
        d[split..].parse::<f64>().unwrap_or(0.0) / 10f64.powi((d.len() - split) as i32)
    } else {
        0.0
    };
    sign * (int_part + dec_part)
}

/// Parse one header block body (`METRIC*`, `T1F300S5000C0.3*`, …).
fn parse_excellon_header(
    inner: &str,
    tools: &mut Vec<DrillTool>,
    st: &mut DrillState,
    line_no: usize,
) -> Result<(), CamReError> {
    for part in inner.split('*') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let upper = part.to_ascii_uppercase();
        if upper.starts_with("METRIC") {
            st.unit_nm_per_raw = 1e6;
            st.int_digits = 3;
            st.dec_digits = 3;
            if upper.contains(",TZ") {
                st.trailing_zero = true;
            }
            if upper.contains(",LZ") {
                st.leading_zero = true;
            }
        } else if upper.starts_with("INCH") {
            st.unit_nm_per_raw = 25.4e6;
            st.int_digits = 2;
            st.dec_digits = 4;
            if upper.contains(",TZ") {
                st.trailing_zero = true;
            }
            if upper.contains(",LZ") {
                st.leading_zero = true;
            }
        } else if upper.starts_with("LCH") {
            // Leading-zero-channel variant of metric.
            st.unit_nm_per_raw = 1e6;
            st.leading_zero = true;
        } else if let Some(rest) = part.strip_prefix('T') {
            // Tool definition: T{n}[F{feed}][S{speed}][C{comment}]
            let mut number = String::new();
            let mut feed = None;
            let mut speed = None;
            let mut diameter = None;
            let mut chars = rest.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    'F' => feed = Some(read_number(&mut chars)),
                    'S' => speed = Some(read_number(&mut chars)),
                    'C' => {
                        let comment: String = chars.collect();
                        diameter = comment
                            .split(|c: char| !c.is_ascii_digit() && c != '.')
                            .find_map(|n| n.parse::<f64>().ok());
                        break;
                    }
                    c if c.is_ascii_digit() => number.push(c),
                    _ => {}
                }
            }
            let Ok(number) = number.parse::<u32>() else {
                return Err(CamReError::Parse {
                    format: "excellon",
                    line: line_no,
                    message: format!("malformed tool definition `{part}`"),
                });
            };
            tools.push(DrillTool {
                number,
                diameter_nm: (diameter.unwrap_or(0.0) * st.unit_nm_per_raw) as i64,
                feed,
                speed,
            });
        }
        // FMAT and friends: recorded by callers when needed.
    }
    Ok(())
}

/// Read a number from the front of a char iterator.
fn read_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> f64 {
    let mut buf = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            buf.push(c);
            chars.next();
        } else {
            break;
        }
    }
    buf.parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tools_and_hits() {
        let text = "%METRIC*\n%FMAT,2*\n%T1F300S5000C0.3*\n%T2C0.35*\n%\n\
                      T1*\nX001000Y002000G05*\nX002000Y002000G05*\n\
                      T2*\nX001500Y002500G85*\nM30*\n";
        let drill = parse_excellon("board.drl", text).expect("parse");
        assert_eq!(drill.layer_type, CamLayerType::Drill);
        assert_eq!(drill.tools.len(), 2);
        assert_eq!(drill.tools[0].number, 1);
        assert_eq!(drill.tools[0].diameter_nm, 300_000);
        assert_eq!(drill.tools[0].feed, Some(300.0));
        assert_eq!(drill.tools[1].diameter_nm, 350_000);
        assert_eq!(drill.hits.len(), 3);
        assert_eq!(drill.hits[0].tool_number, 1);
        // Metric 3:3 — "001000" → 1.000 mm = 1 000 000 nm.
        assert_eq!(drill.hits[0].x_nm, 1_000_000);
        assert_eq!(drill.hits[0].y_nm, 2_000_000);
        assert!(!drill.hits[0].rout);
        assert!(drill.hits[2].rout, "G85 cycle is a rout");
    }

    #[test]
    fn imperial_and_incremental_hits() {
        let text = "%INCH*\n%T1C0.012*\n%\nT1*\nG91*\nX+001000Y+000000G05*\nM30*\n";
        let drill = parse_excellon("imperial.drl", text).expect("parse");
        assert_eq!(drill.hits.len(), 1);
        // Inch 2:4 — "+001000" → 0.1000 in incremental from (0,0).
        assert_eq!(drill.hits[0].x_nm, 2_540_000);
    }

    #[test]
    fn file_format_comment_overrides_digits() {
        let text = ";FILE_FORMAT=4:6\n%METRIC*\n%T1C0.3*\n%\nT1*\nX0001000000G05*\nM30*\n";
        let drill = parse_excellon("fmt.drl", text).expect("parse");
        assert_eq!(drill.hits.len(), 1);
        // 4:6 — "0001000000" → 0001.000000 mm = 1 000 000 nm.
        assert_eq!(drill.hits[0].x_nm, 1_000_000);
    }
}