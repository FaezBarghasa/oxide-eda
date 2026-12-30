//! Clean-room Footprint Expert (`.fpx`) neutral library parser & exporter.
//!
//! Reads/writes neutral component dimension records (package family, body
//! L/W/H tolerances, lead pitch/width/length, pin count, thermal pad, MPN,
//! manufacturer, datasheet, IPC density preference) so parametric data feeds
//! both 2D land-pattern generation and matching 3D body extrusion via
//! `oxide_bake::ipc7351`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::harvester::PackageDimensions;
use crate::importers::{ImportBundle, ImportedPart, ImporterPlugin, sha256_hex};

/// One neutral component entry from a Footprint Expert `.fpx` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FpxPart {
    pub name: String,
    pub mpn: Option<String>,
    pub manufacturer: Option<String>,
    pub datasheet: Option<String>,
    pub description: Option<String>,
    pub density: Option<String>,
    pub dimensions: PackageDimensions,
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
}

impl FpxPart {
    /// Convert to normalized [`ImportedPart`] with dimensional metadata preserved.
    pub fn to_imported_part(&self) -> ImportedPart {
        let mut attributes = self.attributes.clone();
        if let Some(mfg) = &self.manufacturer {
            attributes.insert("manufacturer".into(), mfg.clone());
        }
        if let Some(ds) = &self.datasheet {
            attributes.insert("datasheet".into(), ds.clone());
        }
        if let Some(desc) = &self.description {
            attributes.insert("description".into(), desc.clone());
        }
        if let Some(d) = &self.density {
            attributes.insert("ipc_density".into(), d.clone());
        }
        attributes.insert("package_class".into(), self.dimensions.package_class.clone());
        attributes.insert("pin_count".into(), self.dimensions.pin_count.to_string());
        attributes.insert(
            "body_length_nom_mm".into(),
            format!("{:.4}", self.dimensions.body_length_mm[1]),
        );
        attributes.insert(
            "body_width_nom_mm".into(),
            format!("{:.4}", self.dimensions.body_width_mm[1]),
        );
        attributes.insert(
            "seated_height_max_mm".into(),
            format!("{:.4}", self.dimensions.seated_height_mm[2]),
        );
        attributes.insert(
            "lead_pitch_mm".into(),
            format!("{:.4}", self.dimensions.lead_pitch_mm),
        );
        ImportedPart {
            name: self.name.clone(),
            mpn: self.mpn.clone(),
            supplier_code: None,
            package: Some(self.dimensions.package_class.clone()),
            pins: (1..=self.dimensions.pin_count)
                .map(|i| i.to_string())
                .collect(),
            pads: Vec::new(),
            attributes,
            ..ImportedPart::default()
        }
    }
}

/// Clean-room `.fpx` importer plugin.
#[derive(Debug, Default)]
pub struct FpxImporter;

fn extract_attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(xml_unescape(&rest[..end]))
}

fn parse_f64_or(tag: &str, key: &str, fallback: f64) -> f64 {
    extract_attr(tag, key)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(fallback)
}

fn parse_triple(tag: &str, prefix: &str, fallback: f64) -> [f64; 3] {
    let nom = parse_f64_or(tag, &format!("{prefix}Nom"), fallback);
    let min = parse_f64_or(tag, &format!("{prefix}Min"), nom);
    let max = parse_f64_or(tag, &format!("{prefix}Max"), nom);
    [min, nom, max]
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

/// Parse one or more `<FpxPart .../>` records from a neutral `.fpx` XML string.
pub fn parse_fpx(content: &str) -> Result<Vec<FpxPart>, String> {
    let mut parts = Vec::new();
    let mut rest = content;
    while let Some(pos) = rest.find("<FpxPart") {
        let after = &rest[pos..];
        let end = after
            .find("/>")
            .ok_or_else(|| "unterminated <FpxPart .../> element".to_string())?;
        let tag = &after[..end + 2];
        let name = extract_attr(tag, "name")
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "FpxPart missing required 'name' attribute".to_string())?;
        let pkg = extract_attr(tag, "packageClass").unwrap_or_else(|| "CHIP".into());
        let pin_count = extract_attr(tag, "pinCount")
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(2);
        let pitch = parse_f64_or(tag, "leadPitch", 1.27);
        let thermal_w = extract_attr(tag, "thermalPadW").and_then(|v| v.parse::<f64>().ok());
        let thermal_l = extract_attr(tag, "thermalPadL").and_then(|v| v.parse::<f64>().ok());
        let thermal_pad_mm = match (thermal_w, thermal_l) {
            (Some(w), Some(l)) if w > 0.0 && l > 0.0 => Some([w, l]),
            _ => None,
        };
        parts.push(FpxPart {
            name,
            mpn: extract_attr(tag, "mpn"),
            manufacturer: extract_attr(tag, "manufacturer"),
            datasheet: extract_attr(tag, "datasheet"),
            description: extract_attr(tag, "description"),
            density: extract_attr(tag, "density"),
            dimensions: PackageDimensions {
                package_class: pkg,
                pin_count,
                body_length_mm: parse_triple(tag, "bodyLength", 2.0),
                body_width_mm: parse_triple(tag, "bodyWidth", 1.25),
                seated_height_mm: parse_triple(tag, "bodyHeight", 0.6),
                lead_pitch_mm: pitch,
                lead_width_mm: parse_triple(tag, "leadWidth", 0.4),
                lead_length_mm: parse_triple(tag, "leadLength", 0.5),
                thermal_pad_mm,
            },
            attributes: BTreeMap::new(),
        });
        rest = &after[end + 2..];
    }
    if parts.is_empty() {
        return Err("no <FpxPart .../> records found in FPX input".to_string());
    }
    Ok(parts)
}

/// Export neutral [`FpxPart`] records back to clean-room `.fpx` XML.
pub fn export_fpx(parts: &[FpxPart]) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<FpxLibrary version=\"1.0\">\n");
    for p in parts {
        let d = &p.dimensions;
        out.push_str(&format!(
            "  <FpxPart name=\"{}\" packageClass=\"{}\" pinCount=\"{}\" leadPitch=\"{:.4}\" \
             bodyLengthMin=\"{:.4}\" bodyLengthNom=\"{:.4}\" bodyLengthMax=\"{:.4}\" \
             bodyWidthMin=\"{:.4}\" bodyWidthNom=\"{:.4}\" bodyWidthMax=\"{:.4}\" \
             bodyHeightMin=\"{:.4}\" bodyHeightNom=\"{:.4}\" bodyHeightMax=\"{:.4}\" \
             leadWidthMin=\"{:.4}\" leadWidthNom=\"{:.4}\" leadWidthMax=\"{:.4}\" \
             leadLengthMin=\"{:.4}\" leadLengthNom=\"{:.4}\" leadLengthMax=\"{:.4}\"",
            xml_escape(&p.name),
            xml_escape(&d.package_class),
            d.pin_count,
            d.lead_pitch_mm,
            d.body_length_mm[0],
            d.body_length_mm[1],
            d.body_length_mm[2],
            d.body_width_mm[0],
            d.body_width_mm[1],
            d.body_width_mm[2],
            d.seated_height_mm[0],
            d.seated_height_mm[1],
            d.seated_height_mm[2],
            d.lead_width_mm[0],
            d.lead_width_mm[1],
            d.lead_width_mm[2],
            d.lead_length_mm[0],
            d.lead_length_mm[1],
            d.lead_length_mm[2],
        ));
        if let Some([tw, tl]) = d.thermal_pad_mm {
            out.push_str(&format!(" thermalPadW=\"{tw:.4}\" thermalPadL=\"{tl:.4}\""));
        }
        if let Some(mpn) = &p.mpn {
            out.push_str(&format!(" mpn=\"{}\"", xml_escape(mpn)));
        }
        if let Some(mfg) = &p.manufacturer {
            out.push_str(&format!(" manufacturer=\"{}\"", xml_escape(mfg)));
        }
        if let Some(ds) = &p.datasheet {
            out.push_str(&format!(" datasheet=\"{}\"", xml_escape(ds)));
        }
        if let Some(desc) = &p.description {
            out.push_str(&format!(" description=\"{}\"", xml_escape(desc)));
        }
        if let Some(den) = &p.density {
            out.push_str(&format!(" density=\"{}\"", xml_escape(den)));
        }
        out.push_str(" />\n");
    }
    out.push_str("</FpxLibrary>\n");
    out
}

impl ImporterPlugin for FpxImporter {
    fn id(&self) -> &'static str {
        "footprint-expert-fpx"
    }

    fn supported_extensions(&self) -> &'static [&'static str] {
        &["fpx"]
    }

    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8 in FPX: {e}"))?;
        let parsed = parse_fpx(text)?;
        Ok(ImportBundle {
            source_format: "fpx".to_string(),
            source_sha256: sha256_hex(bytes),
            parts: parsed.iter().map(FpxPart::to_imported_part).collect(),
            warnings: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fpx_export_and_import_roundtrip_preserves_dimensions_and_mpn() {
        let part = FpxPart {
            name: "QFN16_3X3_P0.5".into(),
            mpn: Some("STM32G031K8U6".into()),
            manufacturer: Some("STMicroelectronics".into()),
            datasheet: Some("https://example.invalid/ds.pdf".into()),
            description: Some("16-pin QFN 3x3mm".into()),
            density: Some("Nominal".into()),
            dimensions: PackageDimensions {
                package_class: "QFN".into(),
                pin_count: 16,
                body_length_mm: [2.9, 3.0, 3.1],
                body_width_mm: [2.9, 3.0, 3.1],
                seated_height_mm: [0.8, 0.9, 1.0],
                lead_pitch_mm: 0.5,
                lead_width_mm: [0.18, 0.25, 0.30],
                lead_length_mm: [0.30, 0.40, 0.50],
                thermal_pad_mm: Some([1.6, 1.6]),
            },
            attributes: BTreeMap::new(),
        };

        let xml = export_fpx(&[part.clone()]);
        let imported = parse_fpx(&xml).expect("parse exported fpx");
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].name, part.name);
        assert_eq!(imported[0].mpn, part.mpn);
        assert_eq!(imported[0].manufacturer, part.manufacturer);
        assert_eq!(imported[0].density, part.density);
        assert_eq!(imported[0].dimensions, part.dimensions);

        let bundle = FpxImporter
            .import_bytes("test.fpx", xml.as_bytes())
            .expect("plugin import");
        assert_eq!(bundle.source_format, "fpx");
        assert_eq!(bundle.parts.len(), 1);
        assert_eq!(bundle.parts[0].pins.len(), 16);
    }
}
