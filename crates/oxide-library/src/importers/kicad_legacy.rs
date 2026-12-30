//! Clean-room KiCad legacy `.mod` footprint library parser (`$MODULE`/`$PAD`/`$SHAPE3D`).

use std::collections::BTreeMap;

use crate::importers::{
    ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, Model3DRef, Model3DSource, sha256_hex,
};

#[derive(Debug, Default)]
pub struct KicadLegacyModImporter;

pub fn parse_kicad_legacy_mod(text: &str) -> Result<Vec<ImportedPart>, String> {
    let mut parts = Vec::new();
    let mut cur: Option<ImportedPart> = None;
    let mut cur_pad: Option<ImportedPad> = None;
    let mut in_shape3d = false;
    let mut cur_model: Option<Model3DRef> = None;
    let mut unit_scale = 0.00254_f64; // legacy decimil (0.1 mil) → mm

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("Units mm") {
            unit_scale = 1.0;
            continue;
        }
        if let Some(name) = line.strip_prefix("$MODULE ") {
            cur = Some(ImportedPart {
                name: name.trim().to_string(),
                package: Some(name.trim().to_string()),
                attributes: BTreeMap::new(),
                ..ImportedPart::default()
            });
            continue;
        }
        if line.starts_with("$EndMODULE") {
            if let Some(p) = cur.take() {
                parts.push(p);
            }
            continue;
        }
        if line.starts_with("$PAD") {
            cur_pad = Some(ImportedPad {
                number: String::new(),
                x_mm: 0.0,
                y_mm: 0.0,
                w_mm: 0.0,
                h_mm: 0.0,
                drill_mm: None,
            });
            continue;
        }
        if line.starts_with("$EndPAD") {
            if let (Some(part), Some(pad)) = (cur.as_mut(), cur_pad.take()) {
                part.pads.push(pad);
            }
            continue;
        }
        if line.starts_with("$SHAPE3D") {
            in_shape3d = true;
            cur_model = Some(Model3DRef::default());
            continue;
        }
        if line.starts_with("$EndSHAPE3D") {
            in_shape3d = false;
            if let (Some(part), Some(m)) = (cur.as_mut(), cur_model.take()) {
                part.models_3d.push(m);
            }
            continue;
        }

        let toks: Vec<&str> = line.split_whitespace().collect();
        if in_shape3d {
            if let Some(m) = cur_model.as_mut() {
                if toks.len() >= 2 && toks[0] == "Na" {
                    m.source = Model3DSource::ExternalUri(toks[1].trim_matches('"').to_string());
                } else if toks.len() >= 4 && toks[0] == "Of" {
                    m.offset_mm = [
                        toks[1].parse().unwrap_or(0.0) * 25.4,
                        toks[2].parse().unwrap_or(0.0) * 25.4,
                        toks[3].parse().unwrap_or(0.0) * 25.4,
                    ];
                } else if toks.len() >= 4 && toks[0] == "Ro" {
                    m.rotate_deg = [
                        toks[1].parse().unwrap_or(0.0),
                        toks[2].parse().unwrap_or(0.0),
                        toks[3].parse().unwrap_or(0.0),
                    ];
                } else if toks.len() >= 4 && toks[0] == "Sc" {
                    m.scale = [
                        toks[1].parse().unwrap_or(1.0),
                        toks[2].parse().unwrap_or(1.0),
                        toks[3].parse().unwrap_or(1.0),
                    ];
                }
            }
        } else if let Some(pad) = cur_pad.as_mut() {
            match toks.first().copied() {
                Some("Sh") if toks.len() >= 5 => {
                    pad.number = toks[1].trim_matches('"').to_string();
                    pad.w_mm = toks[3].parse::<f64>().unwrap_or(0.0) * unit_scale;
                    pad.h_mm = toks[4].parse::<f64>().unwrap_or(0.0) * unit_scale;
                }
                Some("Po") if toks.len() >= 3 => {
                    pad.x_mm = toks[1].parse::<f64>().unwrap_or(0.0) * unit_scale;
                    pad.y_mm = toks[2].parse::<f64>().unwrap_or(0.0) * unit_scale;
                }
                Some("Dr") if toks.len() >= 2 => {
                    let d = toks[1].parse::<f64>().unwrap_or(0.0) * unit_scale;
                    if d > 0.0 {
                        pad.drill_mm = Some(d);
                    }
                }
                _ => {}
            }
        }
    }
    if parts.is_empty() {
        return Err("no $MODULE entries found in KiCad legacy .mod".into());
    }
    Ok(parts)
}

impl ImporterPlugin for KicadLegacyModImporter {
    fn id(&self) -> &'static str {
        "kicad-legacy-mod"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["mod"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let parts = parse_kicad_legacy_mod(text)?;
        Ok(ImportBundle {
            source_format: "kicad_mod_legacy".into(),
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
    fn parses_legacy_module_pads_and_shape3d() {
        let src = "\
Units mm
$MODULE R_0805
$PAD
Sh \"1\" R 1.0 1.2 0 0 0
Po -0.95 0
$EndPAD
$PAD
Sh \"2\" R 1.0 1.2 0 0 0
Po 0.95 0
$EndPAD
$SHAPE3D
Na \"r_0805.wrl\"
Sc 1 1 1
Of 0 0 0
Ro 0 0 90
$EndSHAPE3D
$EndMODULE R_0805
";
        let parts = parse_kicad_legacy_mod(src).expect("parse mod");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "R_0805");
        assert_eq!(parts[0].pads.len(), 2);
        assert!((parts[0].pads[0].x_mm + 0.95).abs() < 1e-6);
        assert_eq!(parts[0].models_3d.len(), 1);
        assert_eq!(parts[0].models_3d[0].rotate_deg[2], 90.0);
    }
}
