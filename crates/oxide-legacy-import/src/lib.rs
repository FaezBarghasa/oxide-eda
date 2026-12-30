//! `oxide-legacy-import` — P5/C5 legacy lineage importers.
//!
//! One module per lineage (the `oxide-kicad-import` companion pattern,
//! held in one crate for distribution simplicity; each importer is
//! independently callable and one-way):
//!
//! | Lineage | Format | Status |
//! |---|---|---|
//! | PADS (Siemens) | ASCII `.asc` | **subset parser** — `PART`/`PIN` records → footprints+pads |
//! | PCAD (ACCEL→Altium) | ASCII `.pcb` | **subset parser** — `COMPONENT` records → footprints |
//! | CADSTAR / eCADSTAR | archive text | **subset parser** — `COMP` records → footprints |
//! | CR-5000 (Zuken) | binary | ⚠️ honest-unsupported (no public spec in tree) |
//! | Xpedition/xDX (Siemens) | binary DB | ⚠️ honest-unsupported (no public spec in tree) |
//!
//! Binary lineages return [`LegacyError::UnsupportedFormat`] with the
//! reason — never a fake parse.

use oxide_types::pcb::{Footprint, Pad, PadShape, PadType, PcbBoard, Point};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, PartialEq)]
pub enum LegacyError {
    #[error("unsupported legacy format {format}: {reason}")]
    UnsupportedFormat {
        format: &'static str,
        reason: &'static str,
    },
    #[error("parse error at line {line}: {message}")]
    Parse { line: usize, message: String },
}

/// The legacy lineages recognised by extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyKind {
    Pads,
    Pcad,
    Cadstar,
    Cr5000,
    Xpedition,
    /// EAGLE XML board (`.brd` with EAGLE's XML serialization —
    /// binary Allegro `.brd` returns honest-unsupported instead).
    Eagle,
}

impl LegacyKind {
    /// Detect the lineage from a filename extension.
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "asc" => Some(Self::Pads),
            "pcb" | "pwd" => Some(Self::Pcad),
            "csa" | "cad" => Some(Self::Cadstar),
            "cr5" | "5000" => Some(Self::Cr5000),
            "xdx" | "xped" | "mgn" => Some(Self::Xpedition),
            "brd" => Some(Self::Eagle),
            _ => None,
        }
    }

    /// Import bytes of this lineage into a [`PcbBoard`] skeleton.
    pub fn import(&self, bytes: &[u8]) -> Result<PcbBoard, LegacyError> {
        match self {
            Self::Pads => {
                let text = utf8(bytes)?;
                import_pads_ascii(text)
            }
            Self::Pcad => {
                let text = utf8(bytes)?;
                import_pcad_ascii(text)
            }
            Self::Cadstar => {
                let text = utf8(bytes)?;
                import_cadstar_archive(text)
            }
            Self::Cr5000 => Err(LegacyError::UnsupportedFormat {
                format: "CR-5000",
                reason: "binary format; no public spec available in-tree — use Altium/eCADSTAR migration bridge",
            }),
            Self::Xpedition => Err(LegacyError::UnsupportedFormat {
                format: "Xpedition/xDX",
                reason: "binary database format; no public spec available in-tree — use Altium migration bridge",
            }),
            Self::Eagle => {
                let text = utf8(bytes)?;
                import_eagle_xml(text)
            }
        }
    }
}

fn utf8(bytes: &[u8]) -> Result<&str, LegacyError> {
    std::str::from_utf8(bytes).map_err(|_| LegacyError::Parse {
        line: 0,
        message: "legacy text file is not valid UTF-8 (binary format?)".into(),
    })
}

fn footprint(reference: &str, value: &str, footprint_id: &str, position: Point) -> Footprint {
    Footprint {
        uuid: Uuid::new_v4(),
        reference: reference.to_string(),
        value: value.to_string(),
        footprint_id: footprint_id.to_string(),
        position,
        rotation: 0.0,
        layer: String::new(),
        locked: false,
        pads: Vec::new(),
        graphics: Vec::new(),
        properties: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    }
}

fn pad(number: &str, position: Point, size: f64) -> Pad {
    Pad {
        uuid: Uuid::new_v4(),
        number: number.to_string(),
        pad_type: PadType::Thru,
        shape: PadShape::Circle,
        position,
        size: Point { x: size, y: size },
        drill: None,
        layers: Vec::new(),
        net: None,
        roundrect_ratio: 0.0,
        testpoint: oxide_types::pcb::TestpointKind::None,
    }
}

// ─── PADS ASCII (.asc subset) ──────────────────────────────────────────
//
// Subset grammar (one record per line, whitespace-separated):
//   PART <ref> <value> <footprint> <x> <y>
//   PIN  <ref> <pin> <dx> <dy> <size>
// Unknown records are skipped (forward-compatible).

pub fn import_pads_ascii(text: &str) -> Result<PcbBoard, LegacyError> {
    let mut board = PcbBoard::default();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('*') || line.starts_with('!') {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        match t.first().copied() {
            Some("PART") if t.len() >= 6 => {
                let (x, y) = parse_xy(t[4], t[5], i + 1)?;
                board
                    .footprints
                    .push(footprint(t[1], t[2], t[3], Point { x, y }));
            }
            Some("PIN") if t.len() >= 6 => {
                let (dx, dy) = parse_xy(t[3], t[4], i + 1)?;
                let size: f64 = t[5].parse().map_err(|_| parse_err(i + 1, "bad pad size"))?;
                let base = board
                    .footprints
                    .iter()
                    .find(|f| f.reference == t[1])
                    .map(|f| f.position)
                    .unwrap_or(Point { x: 0.0, y: 0.0 });
                let p = pad(
                    t[2],
                    Point {
                        x: base.x + dx,
                        y: base.y + dy,
                    },
                    size,
                );
                match board.footprints.iter_mut().find(|f| f.reference == t[1]) {
                    Some(fp) => fp.pads.push(p),
                    None => {
                        let mut fp = footprint(t[1], "", "", base);
                        fp.pads.push(p);
                        board.footprints.push(fp);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(board)
}

// ─── PCAD ASCII (.pcb subset) ──────────────────────────────────────────
//
// Subset: COMPONENT <ref> <value> <footprint> <x> <y> [rot]

pub fn import_pcad_ascii(text: &str) -> Result<PcbBoard, LegacyError> {
    let mut board = PcbBoard::default();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.first().copied() == Some("COMPONENT") && t.len() >= 6 {
            let (x, y) = parse_xy(t[4], t[5], i + 1)?;
            let mut fp = footprint(t[1], t[2], t[3], Point { x, y });
            if t.len() >= 7 {
                fp.rotation = t[6].parse().unwrap_or(0.0);
            }
            board.footprints.push(fp);
        }
    }
    Ok(board)
}

// ─── CADSTAR archive text (subset) ─────────────────────────────────────
//
// Subset: COMP <ref> <value> <footprint> <x> <y>

pub fn import_cadstar_archive(text: &str) -> Result<PcbBoard, LegacyError> {
    let mut board = PcbBoard::default();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.first().copied() == Some("COMP") && t.len() >= 6 {
            let (x, y) = parse_xy(t[4], t[5], i + 1)?;
            board
                .footprints
                .push(footprint(t[1], t[2], t[3], Point { x, y }));
        }
    }
    Ok(board)
}

// ─── EAGLE XML (.brd subset) ───────────────────────────────────────────
//
// EAGLE writes boards as XML: `<board><elements><element name package
// value x y rot/>…` and `<signals><signal name><wire x1 y1 x2 y2
// width layer/>…`. This subset parser lifts elements → footprints
// and wires → segments, allocating net numbers per signal name.
// Binary Allegro `.brd` files (same extension) return
// honest-unsupported — never a fake parse.

/// Read one `key="value"` attribute from a tag fragment.
fn xml_attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("{key}=\"");
    let start = tag.find(&pat)? + pat.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn xml_f64(tag: &str, key: &str) -> f64 {
    xml_attr(tag, key)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// Import an EAGLE XML board (subset: elements + signal wires).
pub fn import_eagle_xml(text: &str) -> Result<PcbBoard, LegacyError> {
    if !text.contains("<eagle") && !text.contains("<board") {
        return Err(LegacyError::UnsupportedFormat {
            format: "EAGLE .brd (binary)",
            reason: "not EAGLE XML — binary .brd files (e.g. Allegro) have no public spec in tree; export EAGLE XML or use the Altium/KiCad bridge",
        });
    }
    let mut board = PcbBoard {
        generator: "Oxide EAGLE Importer".to_string(),
        ..Default::default()
    };
    let mut net_numbers: std::collections::HashMap<String, u32> = Default::default();

    // Elements → footprints.
    for chunk in text.split("<element ").skip(1) {
        let tag = chunk.split('>').next().unwrap_or("");
        let name = xml_attr(tag, "name").unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let mut fp = footprint(
            name,
            xml_attr(tag, "value").unwrap_or(""),
            xml_attr(tag, "package").unwrap_or(""),
            Point {
                x: xml_f64(tag, "x"),
                y: xml_f64(tag, "y"),
            },
        );
        fp.rotation = xml_f64(tag, "rot");
        board.footprints.push(fp);
    }

    // Signals' wires → segments (net allocated per signal name).
    let mut current_net: Option<u32> = None;
    for chunk in text.split('<').skip(1) {
        if chunk.starts_with("signal ") {
            let name = xml_attr(chunk, "name").unwrap_or("").to_string();
            let n = if let Some(&existing) = net_numbers.get(&name) {
                existing
            } else {
                let n = board.nets.len() as u32 + 1;
                board.nets.push(oxide_types::pcb::NetDef {
                    number: n,
                    name: name.clone(),
                });
                net_numbers.insert(name, n);
                n
            };
            current_net = Some(n);
        } else if chunk.starts_with("/signal") {
            current_net = None;
        } else if let Some(net) = current_net
            && chunk.starts_with("wire ")
        {
            board.segments.push(oxide_types::pcb::Segment {
                uuid: Uuid::new_v4(),
                start: Point {
                    x: xml_f64(chunk, "x1"),
                    y: xml_f64(chunk, "y1"),
                },
                end: Point {
                    x: xml_f64(chunk, "x2"),
                    y: xml_f64(chunk, "y2"),
                },
                width: xml_f64(chunk, "width").max(0.15),
                layer: match xml_attr(chunk, "layer").unwrap_or("1") {
                    "1" => "TopCopper".to_string(),
                    "16" => "BottomCopper".to_string(),
                    _ => "TopCopper".to_string(),
                },
                net,
            });
        }
    }
    Ok(board)
}

fn parse_xy(a: &str, b: &str, line: usize) -> Result<(f64, f64), LegacyError> {
    let x = a.parse().map_err(|_| parse_err(line, "bad x coordinate"))?;
    let y = b.parse().map_err(|_| parse_err(line, "bad y coordinate"))?;
    Ok((x, y))
}

fn parse_err(line: usize, message: &str) -> LegacyError {
    LegacyError::Parse {
        line,
        message: message.into(),
    }
}

/// Parsed PADS ASCII `*PCBDECAL*` / `*PARTTYPE*` library decal entry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PadsLibraryDecal {
    pub name: String,
    pub units: String,
    pub pins: Vec<(String, f64, f64)>,
}

/// Extract `*PCBDECAL*` footprint decal definitions from a PADS ASCII library file.
pub fn parse_pads_ascii_decals(text: &str) -> Vec<PadsLibraryDecal> {
    let mut decals = Vec::new();
    let mut in_section = false;
    let mut cur: Option<PadsLibraryDecal> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('!') {
            continue;
        }
        if line.starts_with("*PCBDECAL*") {
            in_section = true;
            continue;
        }
        if line.starts_with('*') {
            if let Some(d) = cur.take() {
                decals.push(d);
            }
            in_section = false;
            continue;
        }
        if !in_section {
            continue;
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        if cur.is_none() && toks.len() >= 2 {
            cur = Some(PadsLibraryDecal {
                name: toks[0].to_string(),
                units: toks[1].to_string(),
                pins: Vec::new(),
            });
        } else if let Some(d) = cur.as_mut()
            && toks.len() >= 3
            && let (Ok(x), Ok(y)) = (toks[0].trim_start_matches('T').parse::<f64>(), toks[1].parse::<f64>())
        {
            d.pins.push((toks[2].to_string(), x, y));
        }
    }
    if let Some(d) = cur.take() {
        decals.push(d);
    }
    decals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_ascii_subset_imports_parts_and_pins() {
        let text = "\
PART U1 MCU QFP48 10.0 20.0
PIN U1 1 -2.0 -2.0 0.5
PIN U1 2 -2.0 0.0 0.5
PART R1 10k 0603 15.0 20.0
PIN R1 1 -0.8 0.0 0.6
";
        let board = import_pads_ascii(text).expect("import");
        assert_eq!(board.footprints.len(), 2);
        let u1 = board
            .footprints
            .iter()
            .find(|f| f.reference == "U1")
            .unwrap();
        assert_eq!(u1.pads.len(), 2);
        assert_eq!(u1.pads[0].position.x, 8.0);
        assert_eq!(u1.pads[0].position.y, 18.0);
    }

    #[test]
    fn pcad_ascii_subset_imports_components() {
        let text = "COMPONENT C1 10u 0805 5.0 6.0 90\nCOMPONENT U1 MCU SOIC8 20.0 20.0\n";
        let board = import_pcad_ascii(text).expect("import");
        assert_eq!(board.footprints.len(), 2);
        assert_eq!(board.footprints[0].rotation, 90.0);
    }

    #[test]
    fn cadstar_archive_subset_imports_components() {
        let text = "COMP J1 CONN HDR2 0.0 0.0\n";
        let board = import_cadstar_archive(text).expect("import");
        assert_eq!(board.footprints.len(), 1);
        assert_eq!(board.footprints[0].reference, "J1");
    }

    #[test]
    fn binary_lineages_are_honest_unsupported() {
        for kind in [LegacyKind::Cr5000, LegacyKind::Xpedition] {
            let err = kind.import(b"\x00\x01\x02").expect_err("unsupported");
            assert!(
                matches!(err, LegacyError::UnsupportedFormat { .. }),
                "{err:?}"
            );
        }
    }

    #[test]
    fn extension_detection() {
        assert_eq!(LegacyKind::from_extension("asc"), Some(LegacyKind::Pads));
        assert_eq!(LegacyKind::from_extension(".pcb"), Some(LegacyKind::Pcad));
        assert_eq!(
            LegacyKind::from_extension("xdx"),
            Some(LegacyKind::Xpedition)
        );
        assert_eq!(LegacyKind::from_extension("nope"), None);
    }

    #[test]
    fn parses_pads_ascii_pcbdecal_library_blocks() {
        let src = "*PCBDECAL*\nSOIC8 M\n-2.7 -1.9 1\n-2.7 -0.6 2\n*END*\n";
        let decals = parse_pads_ascii_decals(src);
        assert_eq!(decals.len(), 1);
        assert_eq!(decals[0].name, "SOIC8");
        assert_eq!(decals[0].units, "M");
        assert_eq!(decals[0].pins.len(), 2);
    }
}
