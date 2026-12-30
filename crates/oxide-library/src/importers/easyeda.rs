//! Clean-room EasyEDA Std / Pro JSON component & footprint importer.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, sha256_hex};

/// Native EasyEDA importer plugin.
#[derive(Debug, Default)]
pub struct EasyEdaImporter;

impl ImporterPlugin for EasyEdaImporter {
    fn id(&self) -> &'static str {
        "easyeda"
    }

    fn supported_extensions(&self) -> &'static [&'static str] {
        &["json", "esym", "efoo"]
    }

    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        parse_easyeda_json(bytes)
    }
}

/// Parse an EasyEDA Std/Pro JSON component document into a canonical [`ImportBundle`].
///
/// EasyEDA Std uses `head.c_para` metadata plus `shape` tilde-delimited strings
/// (`PAD~...`, `P~...`); coordinates are converted from 10-mil units to mm
/// (`1 unit = 0.254 mm`).
pub fn parse_easyeda_json(bytes: &[u8]) -> Result<ImportBundle, String> {
    let val: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid EasyEDA JSON: {e}"))?;
    let source_sha256 = sha256_hex(bytes);

    let mut attributes = BTreeMap::new();
    let mut name = val
        .get("title")
        .or_else(|| val.pointer("/head/c_para/name"))
        .and_then(Value::as_str)
        .unwrap_or("easyeda_part")
        .to_string();
    let mut mpn = None;
    let mut supplier_code = None;
    let mut package = None;

    if let Some(c_para) = val.pointer("/head/c_para").and_then(Value::as_object) {
        for (k, v) in c_para {
            let s = v.as_str().unwrap_or("").to_string();
            if k.eq_ignore_ascii_case("Manufacturer Part") && !s.is_empty() {
                mpn = Some(s.clone());
            } else if k.eq_ignore_ascii_case("Supplier Part") && !s.is_empty() {
                supplier_code = Some(s.clone());
            } else if k.eq_ignore_ascii_case("package") && !s.is_empty() {
                package = Some(s.clone());
            } else if k.eq_ignore_ascii_case("name") && !s.is_empty() {
                name = s.clone();
            }
            if !s.is_empty() {
                attributes.insert(k.clone(), s);
            }
        }
    }

    let mut pins = Vec::new();
    let mut pads = Vec::new();
    let mut warnings = Vec::new();

    if let Some(shapes) = val.get("shape").and_then(Value::as_array) {
        for shape in shapes {
            let Some(raw) = shape.as_str() else {
                continue;
            };
            let fields: Vec<&str> = raw.split('~').collect();
            match fields.first().copied().unwrap_or("") {
                "PAD" => {
                    // PAD~shape~x~y~w~h~layer~net~number~hole~...
                    let x = parse_easyeda_mm(fields.get(2).copied().unwrap_or("0"));
                    let y = parse_easyeda_mm(fields.get(3).copied().unwrap_or("0"));
                    let w = parse_easyeda_mm(fields.get(4).copied().unwrap_or("0"));
                    let h = parse_easyeda_mm(fields.get(5).copied().unwrap_or("0"));
                    let num = fields.get(8).copied().unwrap_or("1").to_string();
                    let hole = fields
                        .get(9)
                        .and_then(|s| s.parse::<f64>().ok())
                        .filter(|&d| d > 0.0)
                        .map(|d| d * 0.254);
                    pads.push(ImportedPad {
                        number: num,
                        x_mm: x,
                        y_mm: y,
                        w_mm: w,
                        h_mm: h,
                        drill_mm: hole,
                    });
                }
                "P" => {
                    // Symbol pin record (`P~show~type~num~...`)
                    if let Some(num) = fields.get(3)
                        && !num.is_empty()
                    {
                        pins.push((*num).to_string());
                    }
                }
                _ => {}
            }
        }
    } else {
        warnings.push("no `shape` array present in EasyEDA JSON".to_string());
    }

    Ok(ImportBundle {
        source_format: "easyeda".to_string(),
        source_sha256,
        parts: vec![ImportedPart {
            name,
            mpn,
            supplier_code,
            package,
            pins,
            pads,
            attributes,
            ..ImportedPart::default()
        }],
        warnings,
    })
}

fn parse_easyeda_mm(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(0.0) * 0.254
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_easyeda_std_json_with_pads_and_pins() {
        let sample = serde_json::json!({
            "head": {
                "c_para": {
                    "name": "R0805",
                    "package": "R0805",
                    "Manufacturer Part": "RC0805FR-0710KL",
                    "Supplier Part": "C17414"
                }
            },
            "shape": [
                "PAD~RECT~-4~0~4~5~1~~1~0~",
                "PAD~RECT~4~0~4~5~1~~2~0~",
                "P~show~0~1~0~0~",
                "P~show~0~2~0~0~"
            ]
        });
        let bundle = parse_easyeda_json(sample.to_string().as_bytes()).expect("parse ok");
        assert_eq!(bundle.source_format, "easyeda");
        assert_eq!(bundle.source_sha256.len(), 64);
        assert_eq!(bundle.parts.len(), 1);
        let p = &bundle.parts[0];
        assert_eq!(p.mpn.as_deref(), Some("RC0805FR-0710KL"));
        assert_eq!(p.supplier_code.as_deref(), Some("C17414"));
        assert_eq!(p.pads.len(), 2);
        assert_eq!(p.pins, vec!["1", "2"]);
    }
}
