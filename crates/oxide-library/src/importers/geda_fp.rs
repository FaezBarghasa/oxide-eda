//! Clean-room gEDA / Lepton EDA `.fp` footprint parser (`Element[...]`, `Pad[...]`, `Pin[...]`).

use crate::importers::{ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, sha256_hex};

#[derive(Debug, Default)]
pub struct GedaFpImporter;

fn parse_dim_mm(tok: &str) -> f64 {
    let t = tok.trim();
    if let Some(v) = t.strip_suffix("mm") {
        v.parse().unwrap_or(0.0)
    } else if let Some(v) = t.strip_suffix("mil") {
        v.parse::<f64>().unwrap_or(0.0) * 0.0254
    } else {
        // gEDA legacy centimil (0.01 mil) → mm
        t.parse::<f64>().unwrap_or(0.0) * 0.000254
    }
}

fn tokenize_bracketed(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut saw_q = false;
    for ch in inner.chars() {
        match ch {
            '"' => {
                in_q = !in_q;
                saw_q = true;
            }
            c if c.is_whitespace() && !in_q => {
                if !cur.is_empty() || saw_q {
                    out.push(std::mem::take(&mut cur));
                    saw_q = false;
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() || saw_q {
        out.push(cur);
    }
    out
}

pub fn parse_geda_fp(text: &str) -> Result<ImportedPart, String> {
    let mut part = ImportedPart::default();
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(rest) = line.strip_prefix("Element[") {
            let inner = rest.trim_end_matches('(').trim_end_matches(']').trim();
            let toks = tokenize_bracketed(inner);
            if toks.len() >= 2 {
                part.name = toks[1].clone();
                part.package = Some(toks[1].clone());
            }
        } else if let Some(rest) = line.strip_prefix("Pad[") {
            let inner = rest.trim_end_matches(']').trim();
            let toks = tokenize_bracketed(inner);
            if toks.len() >= 9 {
                let x1 = parse_dim_mm(&toks[0]);
                let y1 = parse_dim_mm(&toks[1]);
                let x2 = parse_dim_mm(&toks[2]);
                let y2 = parse_dim_mm(&toks[3]);
                let thick = parse_dim_mm(&toks[4]);
                let dx = (x2 - x1).abs();
                let dy = (y2 - y1).abs();
                part.pads.push(ImportedPad {
                    number: toks[8].clone(),
                    x_mm: (x1 + x2) * 0.5,
                    y_mm: (y1 + y2) * 0.5,
                    w_mm: dx + thick,
                    h_mm: dy + thick,
                    drill_mm: None,
                });
            }
        } else if let Some(rest) = line.strip_prefix("Pin[") {
            let inner = rest.trim_end_matches(']').trim();
            let toks = tokenize_bracketed(inner);
            if toks.len() >= 8 {
                let diam = parse_dim_mm(&toks[2]);
                let drill = parse_dim_mm(&toks[5]);
                part.pads.push(ImportedPad {
                    number: toks[7].clone(),
                    x_mm: parse_dim_mm(&toks[0]),
                    y_mm: parse_dim_mm(&toks[1]),
                    w_mm: diam,
                    h_mm: diam,
                    drill_mm: (drill > 0.0).then_some(drill),
                });
            }
        }
    }
    if part.name.is_empty() && part.pads.is_empty() {
        return Err("no Element/Pad/Pin records found in gEDA .fp".into());
    }
    Ok(part)
}

impl ImporterPlugin for GedaFpImporter {
    fn id(&self) -> &'static str {
        "geda-lepton-fp"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["fp"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let part = parse_geda_fp(text)?;
        Ok(ImportBundle {
            source_format: "geda_fp".into(),
            source_sha256: sha256_hex(bytes),
            parts: vec![part],
            warnings: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_geda_fp_pad_and_pin() {
        let src = r#"
Element["" "R0805" "R?" "" 0 0 0 0 0 100 ""]
(
  Pad[-1.0mm 0mm -0.8mm 0mm 1.2mm 0.5mm 1.4mm "1" "1" "square"]
  Pin[5.0mm 0mm 1.6mm 0.5mm 1.8mm 0.8mm "2" "2" ""]
)
"#;
        let p = parse_geda_fp(src).expect("parse fp");
        assert_eq!(p.name, "R0805");
        assert_eq!(p.pads.len(), 2);
        assert_eq!(p.pads[0].number, "1");
        assert!((p.pads[0].x_mm + 0.9).abs() < 1e-4);
        assert_eq!(p.pads[1].drill_mm, Some(0.8));
    }
}
