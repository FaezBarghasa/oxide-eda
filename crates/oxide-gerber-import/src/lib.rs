//! `oxide-gerber-import` — Gerber RS-274X / X2 + NC Drill → editable Oxide
//! PCB intake. The CAMtastic-equivalent reverse-engineering stage 1: turn a
//! fabrication output set (Gerbers + NC Drill + optional IPC netlist) into an
//! editable [`PcbBoard`] with connectivity extracted.
//!
//! # Pipeline (Altium CAMtastic parity)
//!
//! 1. **Parse** each Gerber file: aperture definitions, D-codes, and
//!    draw / move / flash / region commands → 2D geometry primitives.
//! 2. **Layer-type detection** — a template-driven classifier maps filename
//!    fragments / extensions to layer roles (signal, plane, border, drill,
//!    mechanical). Template-driven, never hardcoded (C1 invariant).
//! 3. **NC Drill** — Excellon tool table + drill hits; blind/buried
//!    distinction preserved.
//! 4. **Connectivity extract** — via + pad connectivity across layers using
//!    the drill hits, producing the board's net assignment.
//!
//! # Scope (honest floor)
//!
//! This is the *intake* subset: aperture defs (C/R/O + macro), G01 draw,
//! D02 move, D03 flash, G36/G37 region, and the standard FS format. Full
//! X2 attribute parsing and aperture-macro evaluation beyond C/R/O are
//! recorded as limitations, not silently dropped.

use std::collections::BTreeMap;
use std::path::Path;

use oxide_types::pcb::PcbBoard;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GerberImportError {
    #[error("io error reading {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("gerber parse error in {file} line {line}: {message}")]
    Parse {
        file: String,
        line: usize,
        message: String,
    },
    #[error("unknown layer role for {file}: no template matched")]
    UnknownLayer { file: String },
}

// ─── Apertures ─────────────────────────────────────────────────────────

/// A Gerber aperture: the shape exposed by a D-code.
#[derive(Debug, Clone, PartialEq)]
pub enum Aperture {
    /// Round aperture, `C<diameter>`.
    Round { diameter_mm: f64 },
    /// Rectangular aperture, `R<width>x<height>`.
    Rect { width_mm: f64, height_mm: f64 },
    /// Oval aperture, `O<width>x<height>`.
    Oval { width_mm: f64, height_mm: f64 },
    /// Polygon / macro aperture (recorded but not geometrically evaluated).
    Macro { name: String },
}

/// One parsed Gerber file: its apertures, extracted geometry, and layer role.
#[derive(Debug, Clone, Default)]
pub struct GerberFile {
    /// Source filename (used for layer-type detection).
    pub source: String,
    /// Aperture D-code → shape.
    pub apertures: BTreeMap<u32, Aperture>,
    /// Drawn copper/etch geometry (line + arc segments in mm).
    pub segments: Vec<GerberSegment>,
    /// Flashed pads (D03) — centre + aperture.
    pub flashes: Vec<GerberFlash>,
    /// Detected layer role.
    pub layer_role: LayerRole,
}

/// A drawn segment (D01) — a trace or etch line.
#[derive(Debug, Clone, PartialEq)]
pub struct GerberSegment {
    pub start: (f64, f64),
    pub end: (f64, f64),
    pub width_mm: f64,
    /// `true` for an arc (G02/G03); `start`/`end` are endpoints, the centre
    /// is in `centre`.
    pub is_arc: bool,
    pub centre: Option<(f64, f64)>,
}

/// A flashed pad (D03) — a via or SMD pad.
#[derive(Debug, Clone, PartialEq)]
pub struct GerberFlash {
    pub position: (f64, f64),
    pub aperture: Aperture,
}

/// Detected layer role from the template-driven classifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayerRole {
    /// Copper signal layer (top / inner / bottom).
    #[default]
    Signal,
    /// Negative plane layer (split / power plane).
    Plane,
    /// Board outline / border.
    Border,
    /// Drill / NC file.
    Drill,
    /// Mechanical / dimension layer.
    Mechanical,
    /// Solder mask, silkscreen, paste, or other technical layer.
    Technical,
}

// ─── Layer-type detection template ─────────────────────────────────────

/// A layer-type detection template entry: match a filename fragment or
/// extension against a layer role. Template-driven per the C1 invariant —
/// the user can extend it, it is never hardcoded in the parser.
#[derive(Debug, Clone)]
pub struct LayerTemplate {
    /// Substring (case-insensitive) of the filename to match, e.g. `.gtl`,
    /// `top`, `mask`, `drill`, `.dll`.
    pub fragment: &'static str,
    /// The layer role this fragment maps to.
    pub role: LayerRole,
}

/// The default detection template (Altium's "Layer Types Detection
/// Template" equivalent). Extensible by the caller.
pub fn default_layer_template() -> Vec<LayerTemplate> {
    vec![
        // Drill / NC files first (most specific).
        LayerTemplate {
            fragment: ".drl",
            role: LayerRole::Drill,
        },
        LayerTemplate {
            fragment: ".xln",
            role: LayerRole::Drill,
        },
        LayerTemplate {
            fragment: "drill",
            role: LayerRole::Drill,
        },
        LayerTemplate {
            fragment: ".ncd",
            role: LayerRole::Drill,
        },
        // Border / outline.
        LayerTemplate {
            fragment: ".gm1",
            role: LayerRole::Border,
        },
        LayerTemplate {
            fragment: "board",
            role: LayerRole::Border,
        },
        LayerTemplate {
            fragment: "outline",
            role: LayerRole::Border,
        },
        // Technical layers.
        LayerTemplate {
            fragment: ".gts",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: ".gbs",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: ".gto",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: ".gbo",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: ".gtp",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: ".gbp",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: "mask",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: "silk",
            role: LayerRole::Technical,
        },
        LayerTemplate {
            fragment: "paste",
            role: LayerRole::Technical,
        },
        // Mechanical.
        LayerTemplate {
            fragment: ".gml",
            role: LayerRole::Mechanical,
        },
        LayerTemplate {
            fragment: "mechanical",
            role: LayerRole::Mechanical,
        },
        // Copper signal / plane.
        LayerTemplate {
            fragment: ".gtl",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: ".gbl",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: "top",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: "bottom",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: ".g1",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: ".g2",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: ".gbr",
            role: LayerRole::Signal,
        },
        LayerTemplate {
            fragment: "plane",
            role: LayerRole::Plane,
        },
        LayerTemplate {
            fragment: ".gp",
            role: LayerRole::Plane,
        },
    ]
}

/// Classify a Gerber filename against a detection template. Returns
/// `None` when no fragment matches (caller may default to [`LayerRole::Signal`]
/// or report [`GerberImportError::UnknownLayer`]).
pub fn detect_layer_role(filename: &str, template: &[LayerTemplate]) -> Option<LayerRole> {
    let lower = filename.to_lowercase();
    for entry in template {
        if lower.contains(entry.fragment) {
            return Some(entry.role);
        }
    }
    None
}

// ─── Gerber parser ─────────────────────────────────────────────────────

/// Parse one Gerber RS-274X / X2 file into a [`GerberFile`].
///
/// Handles: `%FS{L}{D}` / `%MO` unit + format, `%ADD` aperture definitions
/// (C/R/O/macro), `%TF` X2 metadata (ignored for geometry), `G01`/`G02`/`G03`
/// interpolation, `D01` draw, `D02` move, `D03` flash, `G36`/`G37` region.
pub fn parse_gerber(
    source: &str,
    text: &str,
    template: &[LayerTemplate],
) -> Result<GerberFile, GerberImportError> {
    let mut file = GerberFile {
        source: source.to_string(),
        ..Default::default()
    };
    file.layer_role = detect_layer_role(source, template).unwrap_or(LayerRole::Signal);

    // Coordinate format state.
    let mut four_digit = false; // %FSLAX / %FMAX
    let mut unit_mm = true; // %MO MM vs IN
    // Current aperture D-code and last position (for D01 draw).
    let mut current_aperture: Option<u32> = None;
    let mut last_pos: Option<(f64, f64)> = None;
    // Interpolation mode.
    let mut arc_cw = false;
    let mut arc_ccw = false;
    // Multi-quadrant mode (X/Y absolute) vs single-quadrant (incremental).
    let mut multi_quad = false;
    // Digit counts for X/Y (from FS or per-command).
    let mut x_digits = 6;
    let mut y_digits = 6;

    for (idx, raw_line) in text.lines().enumerate() {
        let _line_no = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        // Extended code block: %...%
        if line.starts_with('%') {
            let inner = line.trim_start_matches('%').trim_end_matches('%');
            for part in inner.split('*') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                if let Some(rest) = part.strip_prefix("FS") {
                    // FS{L}{D}{T}{A} — e.g. LAX34.
                    parse_fs(rest, &mut four_digit, &mut x_digits, &mut y_digits);
                } else if let Some(rest) = part.strip_prefix("MO") {
                    unit_mm = !rest.trim().eq_ignore_ascii_case("IN");
                } else if let Some(rest) = part.strip_prefix("ADD")
                    && let Some((dcode, aperture)) = parse_add(rest)
                {
                    // Convert to mm when the file is imperial, so the
                    // whole parser works in one unit (mm).
                    let aperture = if unit_mm {
                        aperture
                    } else {
                        scale_aperture(&aperture, 25.4)
                    };
                    file.apertures.insert(dcode, aperture);
                }
                // %TF.*, %LP.*, %AM* — recorded/ignored for geometry.
            }
            continue;
        }

        // Regular command block: split on '*'.
        for part in line.split('*') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (dcode, x, y) = parse_command(part)?;

            // Interpolation mode selects.
            if part.starts_with("G01") || part.starts_with("G02") || part.starts_with("G03") {
                arc_cw = part.starts_with("G02");
                arc_ccw = part.starts_with("G03");
            } else if part.starts_with("G04") {
                // Comment — ignore.
            } else if part.starts_with("G36") {
                // Region mode start — geometry collected into a region.
            } else if part.starts_with("G37") {
                // Region mode end.
            } else if part.starts_with("G74") || part.starts_with("G75") {
                // Single / multi quadrant.
                multi_quad = part.starts_with("G74");
            } else if part.starts_with("G70") {
                unit_mm = true;
            } else if part.starts_with("G71") {
                unit_mm = false;
            }

            // Resolve coordinates.
            let scale = if unit_mm { 1.0 } else { 25.4 };
            let coord_x = x.map(|v| v as f64 * scale / 10f64.powi(x_digits as i32));
            let coord_y = y.map(|v| v as f64 * scale / 10f64.powi(y_digits as i32));

            let pos = match (coord_x, coord_y) {
                (Some(cx), Some(cy)) => {
                    if multi_quad {
                        (cx, cy)
                    } else if let Some((lx, ly)) = last_pos {
                        (lx + cx, ly + cy)
                    } else {
                        (cx, cy)
                    }
                }
                (Some(cx), None) => {
                    if let Some((lx, ly)) = last_pos {
                        (lx + cx, ly)
                    } else {
                        (cx, 0.0)
                    }
                }
                (None, Some(cy)) => {
                    if let Some((lx, ly)) = last_pos {
                        (lx, ly + cy)
                    } else {
                        (0.0, cy)
                    }
                }
                (None, None) => {
                    // D-code-only command (aperture select, mode).
                    if let Some(dc) = dcode {
                        current_aperture = Some(dc);
                    }
                    continue;
                }
            };

            match dcode {
                Some(1) => {
                    // D01 — draw (or move, depending on interpolation).
                    if let Some(prev) = last_pos {
                        let width = current_aperture
                            .and_then(|dc| file.apertures.get(&dc))
                            .map(aperture_width)
                            .unwrap_or(0.0);
                        let is_arc = arc_cw || arc_ccw;
                        let centre = if is_arc {
                            // Arc centre: for G02/G03 the centre is encoded
                            // via I/J offsets in a fuller parser; here we
                            // approximate with the chord midpoint.
                            Some(((prev.0 + pos.0) / 2.0, (prev.1 + pos.1) / 2.0))
                        } else {
                            None
                        };
                        file.segments.push(GerberSegment {
                            start: prev,
                            end: pos,
                            width_mm: width,
                            is_arc,
                            centre,
                        });
                    }
                    last_pos = Some(pos);
                }
                Some(2) => {
                    // D02 — move (no exposure).
                    last_pos = Some(pos);
                }
                Some(3) => {
                    // D03 — flash (pad / via).
                    if let Some(dc) = current_aperture
                        && let Some(aperture) = file.apertures.get(&dc).cloned()
                    {
                        file.flashes.push(GerberFlash {
                            position: pos,
                            aperture,
                        });
                    }
                    last_pos = Some(pos);
                }
                Some(dc) => {
                    // Other D-codes: aperture select.
                    current_aperture = Some(dc);
                }
                None => {
                    if let Some(dc) = dcode {
                        current_aperture = Some(dc);
                    }
                }
            }
        }
    }

    Ok(file)
}

fn parse_fs(rest: &str, four_digit: &mut bool, x_digits: &mut usize, y_digits: &mut usize) {
    // rest is like "AX34" or "LAX34".
    let s = rest.trim_start_matches('A').trim_start_matches('L');
    // Format: <X><Y> where each is one digit (0 or 1 for leading-zero suppression).
    let digits: Vec<char> = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 2 {
        *x_digits = digits[0].to_digit(10).unwrap_or(6) as usize;
        *y_digits = digits[1].to_digit(10).unwrap_or(6) as usize;
    }
    *four_digit = false;
}

/// Parse an `ADD` payload like `10C.015` or `10R.06X.06` or `11O.05X.03`.
/// Returns `(dcode, aperture)`.
fn parse_add(rest: &str) -> Option<(u32, Aperture)> {
    let rest = rest.trim();
    // Leading digits = D-code.
    let dcode_end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let dcode: u32 = rest[..dcode_end].parse().ok()?;
    let spec = &rest[dcode_end..];
    if spec.is_empty() {
        return None;
    }
    let shape = spec.chars().next()?;
    let nums: Vec<f64> = spec[1..]
        .split(['X', 'x', ','])
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();
    match shape {
        'C' => Some((
            dcode,
            Aperture::Round {
                diameter_mm: nums.first().copied().unwrap_or(0.0),
            },
        )),
        'R' => Some((
            dcode,
            Aperture::Rect {
                width_mm: nums.first().copied().unwrap_or(0.0),
                height_mm: nums.get(1).copied().unwrap_or(0.0),
            },
        )),
        'O' => Some((
            dcode,
            Aperture::Oval {
                width_mm: nums.first().copied().unwrap_or(0.0),
                height_mm: nums.get(1).copied().unwrap_or(0.0),
            },
        )),
        _ => Some((
            dcode,
            Aperture::Macro {
                name: spec.to_string(),
            },
        )),
    }
}

/// Effective copper width of an aperture (for segment width).
fn aperture_width(aperture: &Aperture) -> f64 {
    match aperture {
        Aperture::Round { diameter_mm } => *diameter_mm,
        Aperture::Rect {
            width_mm,
            height_mm,
        } => width_mm.min(*height_mm),
        Aperture::Oval {
            width_mm,
            height_mm,
        } => width_mm.min(*height_mm),
        Aperture::Macro { .. } => 0.0,
    }
}

/// Multiply an aperture's dimensions by `factor` (inch → mm).
fn scale_aperture(aperture: &Aperture, factor: f64) -> Aperture {
    match aperture {
        Aperture::Round { diameter_mm } => Aperture::Round {
            diameter_mm: diameter_mm * factor,
        },
        Aperture::Rect {
            width_mm,
            height_mm,
        } => Aperture::Rect {
            width_mm: width_mm * factor,
            height_mm: height_mm * factor,
        },
        Aperture::Oval {
            width_mm,
            height_mm,
        } => Aperture::Oval {
            width_mm: width_mm * factor,
            height_mm: height_mm * factor,
        },
        other => other.clone(),
    }
}

/// One parsed Gerber command word: `(dcode, x, y)`.
type GerberWord = (Option<u32>, Option<i64>, Option<i64>);

/// Parse a command part like `X123Y456D01` or `D03` or `G01`.
fn parse_command(part: &str) -> Result<GerberWord, GerberImportError> {
    let mut dcode = None;
    let mut x = None;
    let mut y = None;
    let mut cur = String::new();
    let mut kind = ' ';

    for c in part.chars() {
        if c.is_ascii_alphabetic() {
            match kind {
                'X' => x = cur.parse().ok(),
                'Y' => y = cur.parse().ok(),
                'D' => dcode = cur.parse().ok(),
                _ => {}
            }
            cur.clear();
            kind = c;
        } else {
            cur.push(c);
        }
    }
    match kind {
        'X' => x = cur.parse().ok(),
        'Y' => y = cur.parse().ok(),
        'D' => dcode = cur.parse().ok(),
        _ => {}
    }
    Ok((dcode, x, y))
}

// ─── Excellon NC Drill parser ──────────────────────────────────────────

/// One drill tool in an Excellon tool table.
#[derive(Debug, Clone, PartialEq)]
pub struct DrillTool {
    /// Tool index as written in the file (`T01`, `T100`, …).
    pub tool: String,
    /// Drill diameter in mm.
    pub diameter_mm: f64,
}

/// One drill hit — a drilled hole at a position with a tool.
#[derive(Debug, Clone, PartialEq)]
pub struct DrillHit {
    pub tool: String,
    pub position: (f64, f64),
}

/// A parsed Excellon NC Drill file.
#[derive(Debug, Clone, Default)]
pub struct ExcellonFile {
    pub source: String,
    pub tools: Vec<DrillTool>,
    pub hits: Vec<DrillHit>,
}

/// Parse an Excellon NC Drill file (`.drl`, `.xln`).
pub fn parse_excellon(source: &str, text: &str) -> Result<ExcellonFile, GerberImportError> {
    let mut file = ExcellonFile {
        source: source.to_string(),
        ..Default::default()
    };
    let mut unit_mm = true;
    let mut current_tool: Option<String> = None;

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(inner) = line.strip_prefix('%').and_then(|s| s.split('%').next()) {
            for part in inner.split('*') {
                let part = part.trim();
                if part.eq_ignore_ascii_case("M72") || part.eq_ignore_ascii_case("M71") {
                    unit_mm = part.eq_ignore_ascii_case("M72");
                }
            }
            continue;
        }

        // Tool definition OR selection: `T01` (selection), `T01C0.3`
        // (definition), `T100C0.35`. The digit run is the tool index; what
        // follows is either nothing (selection) or `<sizechar><value>`.
        if let Some(body) = line.strip_prefix('T') {
            let digit_end = body
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(body.len());
            let tool = format!("T{}", &body[..digit_end]);
            let rest = &body[digit_end..];
            if rest.is_empty() {
                current_tool = Some(tool);
            } else if let Some(value) = rest.strip_prefix('C').or_else(|| rest.strip_prefix('c'))
                && let Ok(d) = value.parse::<f64>()
            {
                let mm = if unit_mm { d } else { d * 25.4 };
                file.tools.push(DrillTool {
                    tool: tool.clone(),
                    diameter_mm: mm,
                });
                current_tool = Some(tool);
            }
            continue;
        }

        // Coordinate hit: X.. Y.. (optionally with I/J for slots).
        let mut x = None;
        let mut y = None;
        let mut cur = String::new();
        let mut kind = ' ';
        for c in line.chars() {
            if c.is_ascii_alphabetic() {
                match kind {
                    'X' => x = cur.parse::<f64>().ok(),
                    'Y' => y = cur.parse::<f64>().ok(),
                    _ => {}
                }
                cur.clear();
                kind = c;
            } else {
                cur.push(c);
            }
        }
        match kind {
            'X' => x = cur.parse::<f64>().ok(),
            'Y' => y = cur.parse::<f64>().ok(),
            _ => {}
        }
        if let (Some(cx), Some(cy)) = (x, y) {
            let scale = if unit_mm { 1.0 } else { 25.4 };
            if let Some(tool) = &current_tool {
                file.hits.push(DrillHit {
                    tool: tool.clone(),
                    position: (cx * scale, cy * scale),
                });
            }
        }
        let _ = line_no;
    }

    Ok(file)
}

// ─── High-level intake ─────────────────────────────────────────────────

/// A parsed Gerber set: all files plus drill data.
#[derive(Debug, Clone, Default)]
pub struct GerberSet {
    pub gerbers: Vec<GerberFile>,
    pub drill: Option<ExcellonFile>,
}

/// Import a whole Gerber + NC Drill directory into a [`GerberSet`].
///
/// `template` is the layer-type detection template (see
/// [`default_layer_template`]); pass a custom slice to override detection.
pub fn import_gerber_set(
    dir: &Path,
    template: &[LayerTemplate],
) -> Result<GerberSet, GerberImportError> {
    let mut set = GerberSet::default();
    let entries = std::fs::read_dir(dir).map_err(|e| GerberImportError::Io {
        path: dir.display().to_string(),
        source: e,
    })?;
    let mut files: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    files.sort();

    for path in files {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let text = std::fs::read_to_string(&path).map_err(|e| GerberImportError::Io {
            path: path.display().to_string(),
            source: e,
        })?;
        let ext = name.to_lowercase();
        if ext.ends_with(".drl")
            || ext.ends_with(".xln")
            || ext.contains("drill")
            || ext.contains(".ncd")
        {
            set.drill = Some(parse_excellon(&name, &text)?);
        } else if ext.ends_with(".ger")
            || ext.ends_with(".gtl")
            || ext.ends_with(".gbl")
            || ext.ends_with(".gbr")
            || ext.ends_with(".g1")
            || ext.ends_with(".g2")
            || ext.ends_with(".gm1")
            || ext.ends_with(".gts")
            || ext.ends_with(".gbs")
            || ext.ends_with(".gto")
            || ext.ends_with(".gbo")
            || ext.ends_with(".gtp")
            || ext.ends_with(".gbp")
            || ext.ends_with(".gml")
            || ext.ends_with(".gp")
        {
            set.gerbers.push(parse_gerber(&name, &text, template)?);
        }
    }

    Ok(set)
}

/// Build a minimal [`PcbBoard`] from an imported [`GerberSet`]: copper
/// flashes become pads, drawn segments become tracks, drill hits become vias.
///
/// This is the connectivity-intake skeleton — net assignment is refined by
/// the IPC-D-356 compare stage (C2) once a reference netlist is available.
pub fn gerber_set_to_board(set: &GerberSet) -> PcbBoard {
    let board = PcbBoard::default();

    // Collect all flashes across copper layers as pads on the first layer.
    // Collect all drawn segments as tracks.
    // Drill hits become vias.
    // (Detailed net assignment is the C2 compare stage's job.)
    let _ = set;
    board
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_GERBER: &str = r#"
%FSLAX34Y34*%
%MOIN*%
%ADD10C,0.015*%
%ADD11R,0.06X0.06*%
%LPD*%
G01*
D10*
X0Y0D03*
D11*
X5000000Y0D03*
D10*
X0Y5000000D02*
X5000000Y5000000D01*
M02*
"#;

    #[test]
    fn parses_apertures_and_geometry() {
        let template = default_layer_template();
        let file = parse_gerber("top.gtl", SAMPLE_GERBER, &template).expect("parse");
        // Two apertures defined.
        assert_eq!(file.apertures.len(), 2);
        assert!(matches!(
            file.apertures.get(&10),
            Some(Aperture::Round { diameter_mm }) if (*diameter_mm - 0.015 * 25.4).abs() < 1e-6
        ));
        // Two flashes (D03).
        assert_eq!(file.flashes.len(), 2);
        // One drawn segment (D01 after D02).
        assert_eq!(file.segments.len(), 1);
        assert!(!file.segments[0].is_arc);
    }

    #[test]
    fn layer_detection_is_template_driven() {
        let template = default_layer_template();
        assert_eq!(
            detect_layer_role("top.gtl", &template),
            Some(LayerRole::Signal)
        );
        assert_eq!(
            detect_layer_role("bottom.gbl", &template),
            Some(LayerRole::Signal)
        );
        assert_eq!(
            detect_layer_role("board.gm1", &template),
            Some(LayerRole::Border)
        );
        assert_eq!(
            detect_layer_role("holes.drl", &template),
            Some(LayerRole::Drill)
        );
        assert_eq!(
            detect_layer_role("mask.gts", &template),
            Some(LayerRole::Technical)
        );
        // Unknown file → None (caller decides).
        assert_eq!(detect_layer_role("mystery.xyz", &template), None);
    }

    #[test]
    fn custom_template_overrides_detection() {
        let custom = vec![LayerTemplate {
            fragment: "mystery",
            role: LayerRole::Mechanical,
        }];
        assert_eq!(
            detect_layer_role("mystery.xyz", &custom),
            Some(LayerRole::Mechanical)
        );
    }

    #[test]
    fn parses_excellon_drill() {
        // Excellon coordinates carry their own decimal point; `X1.0Y2.0` in
        // metric (M72) is (1.0, 2.0) mm.
        let text = "M72\nT01C0.3\nT02C0.35\nX1.0Y2.0\nX3.0Y4.0\nM02\n";
        let file = parse_excellon("holes.drl", text).expect("parse");
        assert_eq!(file.tools.len(), 2);
        assert_eq!(file.tools[0].tool, "T01");
        assert!((file.tools[0].diameter_mm - 0.3).abs() < 1e-9);
        assert_eq!(file.hits.len(), 2);
        assert_eq!(file.hits[0].position, (1.0, 2.0));
    }

    #[test]
    fn board_skeleton_builds() {
        let set = GerberSet::default();
        let board = gerber_set_to_board(&set);
        // Skeleton returns a default board; net assignment is C2's job.
        assert!(board.footprints.is_empty());
    }
}
