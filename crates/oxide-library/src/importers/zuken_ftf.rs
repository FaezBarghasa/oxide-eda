//! Clean-room Zuken CR-5000 / CR-8000 ASCII `.FTF` footprint parser.

use crate::importers::{ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, sha256_hex};

#[derive(Debug, Default)]
pub struct ZukenFtfImporter;

pub fn parse_zuken_ftf(text: &str) -> Result<Vec<ImportedPart>, String> {
    let mut parts = Vec::new();
    let mut cur: Option<ImportedPart> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("FOOTPRINT ") {
            let name = rest.trim().trim_matches('"').to_string();
            cur = Some(ImportedPart {
                name: name.clone(),
                package: Some(name),
                ..ImportedPart::default()
            });
        } else if line.starts_with("END_FOOTPRINT") {
            if let Some(p) = cur.take() {
                parts.push(p);
            }
        } else if let Some(part) = cur.as_mut()
            && line.starts_with("PAD ")
        {
            let toks: Vec<&str> = line.split_whitespace().collect();
            if toks.len() >= 6 {
                let drill = toks.get(6).and_then(|v| v.parse::<f64>().ok()).filter(|&d| d > 0.0);
                part.pads.push(ImportedPad {
                    number: toks[1].trim_matches('"').to_string(),
                    x_mm: toks[2].parse().unwrap_or(0.0),
                    y_mm: toks[3].parse().unwrap_or(0.0),
                    w_mm: toks[4].parse().unwrap_or(0.5),
                    h_mm: toks[5].parse().unwrap_or(0.5),
                    drill_mm: drill,
                });
            }
        }
    }
    if parts.is_empty() {
        return Err("no FOOTPRINT records found in Zuken .FTF".into());
    }
    Ok(parts)
}

impl ImporterPlugin for ZukenFtfImporter {
    fn id(&self) -> &'static str {
        "zuken-ftf"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["ftf"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let parts = parse_zuken_ftf(text)?;
        Ok(ImportBundle {
            source_format: "zuken_ftf".into(),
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
    fn parses_zuken_ftf_footprint_and_pads() {
        let src = "FOOTPRINT DIP8\nPAD 1 0.0 0.0 1.6 1.6 0.8\nPAD 2 2.54 0.0 1.6 1.6 0.8\nEND_FOOTPRINT\n";
        let parts = parse_zuken_ftf(src).expect("parse ftf");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "DIP8");
        assert_eq!(parts[0].pads.len(), 2);
        assert_eq!(parts[0].pads[0].drill_mm, Some(0.8));
    }
}
