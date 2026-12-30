//! Clean-room Mentor Xpedition ASCII `.hkp` cell/padstack parser.

use crate::importers::{ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, sha256_hex};

#[derive(Debug, Default)]
pub struct MentorHkpImporter;

pub fn parse_mentor_hkp(text: &str) -> Result<Vec<ImportedPart>, String> {
    let mut parts = Vec::new();
    let mut cur: Option<ImportedPart> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('!') || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix(".CELL ") {
            let name = rest.trim().trim_matches('"').to_string();
            cur = Some(ImportedPart {
                name: name.clone(),
                package: Some(name),
                ..ImportedPart::default()
            });
        } else if line.starts_with(".ENDCELL") {
            if let Some(p) = cur.take() {
                parts.push(p);
            }
        } else if let Some(part) = cur.as_mut()
            && line.starts_with("PIN ")
        {
            let toks: Vec<&str> = line.split_whitespace().collect();
            if toks.len() >= 6 {
                let x = toks[2].parse().unwrap_or(0.0);
                let y = toks[3].parse().unwrap_or(0.0);
                let w = toks[4].parse().unwrap_or(0.5);
                let h = toks[5].parse().unwrap_or(w);
                let drill = toks.get(6).and_then(|v| v.parse::<f64>().ok()).filter(|&d| d > 0.0);
                part.pads.push(ImportedPad {
                    number: toks[1].trim_matches('"').to_string(),
                    x_mm: x,
                    y_mm: y,
                    w_mm: w,
                    h_mm: h,
                    drill_mm: drill,
                });
            }
        }
    }
    if parts.is_empty() {
        return Err("no .CELL records found in Mentor .hkp".into());
    }
    Ok(parts)
}

impl ImporterPlugin for MentorHkpImporter {
    fn id(&self) -> &'static str {
        "mentor-xpedition-hkp"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["hkp"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let parts = parse_mentor_hkp(text)?;
        Ok(ImportBundle {
            source_format: "mentor_hkp".into(),
            source_sha256: sha256_hex(bytes),
            parts,
            warnings: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mentor_hkp_cell_and_pins() {
        let src = ".CELL QFN16\nPIN 1 -1.5 0.75 0.8 0.3\nPIN 2 -1.5 0.25 0.8 0.3 0.0\n.ENDCELL\n";
        let parts = parse_mentor_hkp(src).expect("parse hkp");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "QFN16");
        assert_eq!(parts[0].pads.len(), 2);
    }
}
