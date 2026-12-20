//! `oxide-doc` — Token-oriented `.doc*` file format codec with gzip compression.
//!
//! Part E of `OXIDE_UPGRADE_PLAN.md`. Five document extensions:
//! `.docsch` (schematic), `.docpcb` (PCB), `.docprj` (project),
//! `.docbom` (BOM), `.docrule` (design rules).
//!
//! The on-disk form is the token-oriented, line-oriented, tabular text
//! described in Part E: sections are declared once (`@B`, `@D`,
//! `@P[n]{cols}`, …), every concept is one line, defaults are omitted
//! at board level, and IDs are compact (`u1.VIN`). Every `.doc*` file is
//! gzip-compressed before it touches disk; read path gunzips then parses.
//!
//! # Format grammar (line-oriented)
//!
//! ```text
//! @B name=sensor-node rev=1.0 layers=4 size=50x30 r=2 thick=1.6
//! @D trace=0.15 space=0.15 drill=0.3 clr=0.2 unit=mm layer=F
//!
//! @P[4]{id,type,val,pkg,mpn,note}:
//! u1,LDO,3.3V,SOT23-5,AP2112K-3.3,600mA
//! c1,C,10u/16V,0805,-,in_decoup
//!
//! @N[3]{net,pins,class}:
//! VBUS,u1.VIN c1.1 r1.1,pwr(0.4)
//!
//! @N+:
//! u1.EN,r1.2
//!
//! @C[3]{rule}:
//! u1.VIN<=6V
//!
//! @L[4]{id,x,y,rot}:
//! u1,10.0,5.0,0
//!
//! @T[2]{net,w,path}:
//! VBUS,0.4,"7.2,4.1 8.5,4.1 9.1,4.1"
//! ```
//!
//! Section order is fixed: `@B → @D → @P → @N → @C → @L → @T`.

use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use thiserror::Error;

/// A parsed `@B` board/project header (line-oriented key=value fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocHeader {
    /// Raw key→value pairs from `@B` / `@D` lines, preserving order.
    pub fields: Vec<(String, String)>,
}

impl DocHeader {
    /// Look up a field by key (first match).
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// A tabular section header: `@P[4]{id,type,val}` or `@P:` or `@P+`.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionHeader {
    /// Section tag: `B`, `D`, `P`, `N`, `C`, `L`, `T`.
    pub tag: char,
    /// Declared row count `[n]`, or `None` when the header omits it.
    pub row_count: Option<usize>,
    /// Declared column schema `{a,b,c}`, or empty when omitted.
    pub columns: Vec<String>,
    /// Continuation marker (`@N+` appends to a prior section).
    pub continuation: bool,
}

/// One data row: the raw cell strings in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub cells: Vec<String>,
}

/// A parsed section: its header plus its data rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub header: SectionHeader,
    pub rows: Vec<Row>,
}

/// A parsed `.doc*` document: header/default block plus ordered sections.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocDocument {
    /// The `@B` header (board/project metadata), or empty.
    pub header: DocHeader,
    /// The `@D` defaults block, or empty.
    pub defaults: DocHeader,
    /// All tabular sections in document order (P/N/C/L/T and any others).
    pub sections: Vec<Section>,
}

/// Which `.doc*` extension a document is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    /// `.docsch` — schematic.
    Schematic,
    /// `.docpcb` — PCB.
    Pcb,
    /// `.docprj` — project.
    Project,
    /// `.docbom` — BOM.
    Bom,
    /// `.docrule` — design rules.
    Rule,
}

impl DocKind {
    /// Map a file extension (with or without the leading dot) to a kind.
    pub fn from_extension(ext: &str) -> Option<Self> {
        let ext = ext.trim_start_matches('.');
        match ext {
            "docsch" => Some(Self::Schematic),
            "docpcb" => Some(Self::Pcb),
            "docprj" => Some(Self::Project),
            "docbom" => Some(Self::Bom),
            "docrule" => Some(Self::Rule),
            _ => None,
        }
    }

    /// The canonical file extension for this kind (without leading dot).
    pub fn extension(self) -> &'static str {
        match self {
            Self::Schematic => "docsch",
            Self::Pcb => "docpcb",
            Self::Project => "docprj",
            Self::Bom => "docbom",
            Self::Rule => "docrule",
        }
    }
}

#[derive(Debug, Error)]
pub enum DocError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("utf-8 error: {0}")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("section `{tag}` row {row}: expected {expected} cells, got {got}")]
    CellCount {
        tag: char,
        row: usize,
        expected: usize,
        got: usize,
    },
    #[error("section `{tag}` declares [{count}] rows but has {actual}")]
    RowCount {
        tag: char,
        count: usize,
        actual: usize,
    },
    #[error("extension `{0}` is not a known .doc* type")]
    UnknownExtension(String),
}

// ─── gzip compress / decompress (Part E hard invariant) ────────────

/// Gzip-compress `text` into bytes for writing to disk.
pub fn gzip(text: &str) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes())?;
    encoder.finish()
}

/// Gunzip `bytes` (as read from disk) back to text, then parse.
pub fn gunzip_to_text(bytes: &[u8]) -> Result<String, DocError> {
    let mut decoder = GzDecoder::new(bytes);
    let mut out = String::new();
    decoder.read_to_string(&mut out)?;
    Ok(out)
}

/// Write a `.doc*` document (gzipped) to `path` atomically.
///
/// Mirrors `oxide_types::atomic_io` semantics: write to a sibling `.tmp`,
/// then rename — a crash mid-save leaves the prior file intact.
pub fn write_doc_atomic(path: &std::path::Path, doc: &DocDocument) -> Result<(), DocError> {
    let text = emit(doc);
    let bytes = gzip(&text)?;
    let tmp = sibling_tmp(path);
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Read a `.doc*` document from `path` (gunzip then parse).
pub fn read_doc(path: &std::path::Path) -> Result<DocDocument, DocError> {
    let bytes = std::fs::read(path)?;
    let text = gunzip_to_text(&bytes)?;
    parse(&text)
}

fn sibling_tmp(path: &std::path::Path) -> std::path::PathBuf {
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    std::path::PathBuf::from(tmp)
}

// ─── parser ────────────────────────────────────────────────────────

/// Parse token-oriented `.doc*` text into a [`DocDocument`].
pub fn parse(text: &str) -> Result<DocDocument, DocError> {
    let mut doc = DocDocument::default();
    let mut current: Option<Section> = None;
    // When a continuation (`@N+`) is active, rows append to the last
    // matching section at this index instead of starting a new one.
    let mut continuation_target: Option<usize> = None;

    for (idx, raw_line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim_end();
        if line.trim().is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix('@') {
            // Section header line. Flush any open section first.
            if let Some(sec) = current.take() {
                doc.sections.push(sec);
            }
            continuation_target = None;
            let (header, remainder) = parse_header(rest, line_no)?;
            let tag = header.tag;
            if tag == 'B' {
                doc.header = parse_key_value(&remainder);
            } else if tag == 'D' {
                doc.defaults = parse_key_value(&remainder);
            } else if header.continuation {
                // `@N+` appends to the last matching section.
                continuation_target = doc.sections.iter().rposition(|s| s.header.tag == tag);
            } else {
                current = Some(Section {
                    header,
                    rows: Vec::new(),
                });
            }
            continue;
        }

        // Data row line.
        let cells = split_cells(line);
        if let Some(sec) = current.as_mut() {
            sec.rows.push(Row { cells });
        } else if let Some(pos) = continuation_target {
            if let Some(sec) = doc.sections.get_mut(pos) {
                sec.rows.push(Row { cells });
            }
        } else {
            return Err(DocError::Parse {
                line: line_no,
                message: "data row before any section header".to_string(),
            });
        }
    }

    if let Some(sec) = current {
        doc.sections.push(sec);
    }

    Ok(doc)
}

/// Parse `@<tag>[n]{cols}:` returning the header and any trailing
/// `key=value` remainder (used by `@B` / `@D`).
fn parse_header(rest: &str, line_no: usize) -> Result<(SectionHeader, String), DocError> {
    let mut row_count = None;
    let mut columns = Vec::new();
    let mut continuation = false;

    let mut chars = rest.chars().peekable();
    let tag = match chars.next() {
        Some(c) if c.is_ascii_alphabetic() => c,
        Some(c) => {
            return Err(DocError::Parse {
                line: line_no,
                message: format!("expected section tag, got {c:?}"),
            });
        }
        None => {
            return Err(DocError::Parse {
                line: line_no,
                message: "empty section header".to_string(),
            });
        }
    };

    if chars.peek() == Some(&'+') {
        chars.next();
        continuation = true;
    }

    if chars.peek() == Some(&'[') {
        chars.next();
        let mut num = String::new();
        for c in chars.by_ref() {
            if c == ']' {
                break;
            }
            num.push(c);
        }
        row_count = num.parse::<usize>().ok();
    }

    if chars.peek() == Some(&'{') {
        chars.next();
        let mut col = String::new();
        let mut cols = Vec::new();
        for c in chars.by_ref() {
            if c == '}' {
                break;
            }
            if c == ',' {
                cols.push(col.trim().to_string());
                col.clear();
            } else {
                col.push(c);
            }
        }
        cols.push(col.trim().to_string());
        columns = cols;
    }

    // Remainder after the header: everything up to and including an
    // optional trailing ':' — that's the `key=value` payload for @B/@D.
    let remainder: String = chars.collect();
    let remainder = remainder
        .trim_start()
        .trim_end_matches(':')
        .trim()
        .to_string();

    Ok((
        SectionHeader {
            tag,
            row_count,
            columns,
            continuation,
        },
        remainder,
    ))
}

/// Parse a `key=value key=value …` remainder into a [`DocHeader`].
fn parse_key_value(remainder: &str) -> DocHeader {
    let fields = remainder
        .split_whitespace()
        .filter_map(|token| {
            let (k, v) = token.split_once('=')?;
            Some((k.to_string(), v.to_string()))
        })
        .collect();
    DocHeader { fields }
}

/// Split a data row into cells, honouring quoted spans.
fn split_cells(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for c in line.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
        } else if c == ',' && !in_quotes {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

// ─── emitter ───────────────────────────────────────────────────────

/// Serialize a [`DocDocument`] back to token-oriented text.
///
/// `@B` and `@D` emit as key=value header lines; tabular sections emit
/// their `[n]{cols}:` header followed by comma-separated rows. Section
/// order is whatever the document holds (the fixed order is a caller
/// responsibility).
pub fn emit(doc: &DocDocument) -> String {
    let mut out = String::new();

    if !doc.header.fields.is_empty() {
        out.push_str("@B");
        for (k, v) in &doc.header.fields {
            out.push(' ');
            out.push_str(k);
            out.push('=');
            out.push_str(v);
        }
        out.push('\n');
    }
    if !doc.defaults.fields.is_empty() {
        out.push_str("@D");
        for (k, v) in &doc.defaults.fields {
            out.push(' ');
            out.push_str(k);
            out.push('=');
            out.push_str(v);
        }
        out.push('\n');
    }
    if !doc.header.fields.is_empty() || !doc.defaults.fields.is_empty() {
        out.push('\n');
    }

    for section in &doc.sections {
        let mut header = String::new();
        header.push('@');
        header.push(section.header.tag);
        if section.header.continuation {
            header.push('+');
        }
        if let Some(n) = section.header.row_count {
            header.push_str(&format!("[{n}]"));
        }
        if !section.header.columns.is_empty() {
            header.push('{');
            header.push_str(&section.header.columns.join(","));
            header.push('}');
        }
        header.push(':');
        out.push_str(&header);
        out.push('\n');
        for row in &section.rows {
            out.push_str(&row.cells.join(","));
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

/// Validate a document: row counts match `[n]`, cell counts match the
/// declared schema. Returns short `ERR` lines for an agent to fix.
pub fn validate(doc: &DocDocument) -> Vec<String> {
    let mut errors = Vec::new();
    for section in &doc.sections {
        if let Some(tag) = section
            .header
            .tag_is_tabular()
            .then_some(section.header.tag)
        {
            if let Some(count) = section.header.row_count
                && section.rows.len() != count
            {
                errors.push(format!(
                    "ERR {tag} declares [{count}] rows but has {}",
                    section.rows.len()
                ));
            }
            if !section.header.columns.is_empty() {
                for (i, row) in section.rows.iter().enumerate() {
                    if row.cells.len() != section.header.columns.len() {
                        errors.push(format!(
                            "ERR {tag} row {i}: expected {} cells, got {}",
                            section.header.columns.len(),
                            row.cells.len()
                        ));
                    }
                }
            }
        }
    }
    errors
}

impl SectionHeader {
    fn tag_is_tabular(&self) -> bool {
        matches!(self.tag, 'P' | 'N' | 'C' | 'L' | 'T')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The USB-to-3.3V example from Part E, in token-oriented form.
    const EXAMPLE: &str = "@B name=sensor-node rev=1.0 layers=4 size=50x30 r=2 thick=1.6
@D trace=0.15 space=0.15 drill=0.3 clr=0.2 unit=mm layer=F

@P[4]{id,type,val,pkg,mpn,note}:
u1,LDO,3.3V,SOT23-5,AP2112K-3.3,600mA
c1,C,10u/16V,0805,-,in_decoup
c2,C,10u/10V,0805,-,out_decoup
r1,R,10k,0603,-,en_pullup

@N[3]{net,pins,class}:
VBUS,u1.VIN c1.1 r1.1,pwr(0.4)
V3V3,u1.VOUT c2.1,pwr(0.4)
GND,u1.GND c1.2 c2.2,gnd

@N+:
u1.EN,r1.2

@C[3]{rule}:
u1.VIN<=6V
near(c1,u1.VIN)<=3
near(c2,u1.VOUT)<=3

@L[4]{id,x,y,rot}:
u1,10.0,5.0,0
c1,7.2,5.0,90
c2,12.8,5.0,90
r1,7.2,7.5,0

@T[2]{net,w,path}:
VBUS,0.4,\"7.2,4.1 8.5,4.1 9.1,4.1\"
V3V3,0.4,\"10.9,4.1 12.8,4.1\"
";

    #[test]
    fn parses_full_example() {
        let doc = parse(EXAMPLE).expect("parse example");
        // @P has 4 rows.
        let p = doc
            .sections
            .iter()
            .find(|s| s.header.tag == 'P')
            .expect("P section");
        assert_eq!(p.rows.len(), 4);
        assert_eq!(p.rows[0].cells[0], "u1");
        // @N has 3 declared rows + 1 continuation row (@N+).
        let n = doc
            .sections
            .iter()
            .find(|s| s.header.tag == 'N')
            .expect("N section");
        assert_eq!(
            n.rows.len(),
            4,
            "3 declared + 1 @N+ continuation: {:?}",
            n.rows
        );
        assert_eq!(n.rows[3].cells[0], "u1.EN");
        // @C has 3 rows.
        let c = doc
            .sections
            .iter()
            .find(|s| s.header.tag == 'C')
            .expect("C section");
        assert_eq!(c.rows.len(), 3);
        // @T preserves quoted path cells.
        let t = doc
            .sections
            .iter()
            .find(|s| s.header.tag == 'T')
            .expect("T section");
        assert_eq!(t.rows[0].cells.len(), 3);
        assert!(t.rows[0].cells[2].contains("7.2,4.1"));
        // @B header key=value parsed.
        assert_eq!(doc.header.get("name"), Some("sensor-node"));
        assert_eq!(doc.header.get("layers"), Some("4"));
        // @D defaults key=value parsed.
        assert_eq!(doc.defaults.get("trace"), Some("0.15"));
        assert_eq!(doc.defaults.get("unit"), Some("mm"));
    }

    #[test]
    fn gzip_round_trip_lossless() {
        let text = EXAMPLE.to_string();
        let gz = gzip(&text).expect("gzip");
        let back = gunzip_to_text(&gz).expect("gunzip");
        assert_eq!(back, text);
    }

    #[test]
    fn emit_preserves_rows_and_order() {
        let doc = parse(EXAMPLE).expect("parse");
        let emitted = emit(&doc);
        let reparsed = parse(&emitted).expect("reparse");
        // Row counts survive the round trip.
        let p = reparsed
            .sections
            .iter()
            .find(|s| s.header.tag == 'P')
            .unwrap();
        assert_eq!(p.rows.len(), 4);
        let t = reparsed
            .sections
            .iter()
            .find(|s| s.header.tag == 'T')
            .unwrap();
        assert_eq!(t.rows.len(), 2);
    }

    #[test]
    fn validate_flags_row_count_mismatch() {
        let mut doc = parse(EXAMPLE).expect("parse");
        let p = doc
            .sections
            .iter_mut()
            .find(|s| s.header.tag == 'P')
            .unwrap();
        p.rows.pop();
        let errors = validate(&doc);
        assert!(
            errors
                .iter()
                .any(|e| e.contains("declares [4] rows but has 3"))
        );
    }

    #[test]
    fn doc_kind_extension_routing() {
        assert_eq!(DocKind::from_extension("docsch"), Some(DocKind::Schematic));
        assert_eq!(DocKind::from_extension(".docpcb"), Some(DocKind::Pcb));
        assert_eq!(DocKind::from_extension("docprj"), Some(DocKind::Project));
        assert_eq!(DocKind::from_extension("docbom"), Some(DocKind::Bom));
        assert_eq!(DocKind::from_extension("docrule"), Some(DocKind::Rule));
        assert_eq!(DocKind::from_extension("nope"), None);
        assert_eq!(DocKind::Schematic.extension(), "docsch");
    }

    #[test]
    fn write_and_read_doc_atomic_round_trip() {
        let dir = std::env::temp_dir().join("oxide-doc-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.docsch");
        let doc = parse(EXAMPLE).expect("parse");
        write_doc_atomic(&path, &doc).expect("write");
        // On-disk bytes are gzip, not plain text.
        let bytes = std::fs::read(&path).expect("read");
        assert_eq!(bytes[0], 0x1f, "gzip magic byte");
        assert_eq!(bytes[1], 0x8b, "gzip magic byte");
        let back = read_doc(&path).expect("read_doc");
        let p = back.sections.iter().find(|s| s.header.tag == 'P').unwrap();
        assert_eq!(p.rows.len(), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
