//! Clean-room magic-byte & header sniffers for closed proprietary ECAD/MCAD
//! binary formats (Allegro `.dra`/`.psm`/`.bsm`/`.ssm`/`.fsm`/`.pad`, Zuken
//! `.FTP`, Mentor `.cell`/`.lmc`, Proteus `.LIB`, Parasolid `.x_t`/`.x_b`,
//! SOLIDWORKS `.SldPrt`). Returns honest [`FormatSupport::BridgeRequired`]
//! diagnostics instead of fake geometry or opaque failures.

use std::collections::BTreeMap;
use std::path::Path;

use crate::importers::{FormatSupport, ImportBundle, ImportedPart, sha256_hex};

/// Probe any closed proprietary ECAD/MCAD file into an honest [`ImportBundle`]
/// carrying SHA-256 provenance, detected version, sidecar hint, and zero
/// fabricated geometry.
pub fn probe_file_to_bundle(path: &Path, bytes: &[u8]) -> ImportBundle {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unnamed")
        .to_string();
    let support = probe_format_support(ext, bytes);
    let mut warnings = Vec::new();
    if let FormatSupport::BridgeRequired {
        ref format,
        ref sidecar_hint,
        ..
    } = support
    {
        warnings.push(format!(
            "{format} is a closed proprietary binary format; {sidecar_hint}"
        ));
    }
    ImportBundle {
        source_format: ext.to_ascii_lowercase(),
        source_sha256: sha256_hex(bytes),
        parts: vec![ImportedPart {
            name: stem,
            format_support: support,
            ..ImportedPart::default()
        }],
        warnings,
    }
}

/// Parse an Allegro/OrCAD `Setup → Step Package Mapping` table (CSV/TSV/whitespace
/// `PACKAGE_NAME,model.step` or `PACKAGE_NAME=model.step`).
pub fn parse_allegro_step_map(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let pair = line
            .split_once('=')
            .or_else(|| line.split_once(','))
            .or_else(|| line.split_once('\t'))
            .or_else(|| line.split_once(' '));
        if let Some((pkg, step)) = pair {
            let k = pkg.trim().trim_matches('"');
            let v = step.trim().trim_matches('"');
            if !k.is_empty() && !v.is_empty() {
                map.insert(k.to_string(), v.to_string());
            }
        }
    }
    map
}

pub fn probe_format_support(ext: &str, bytes: &[u8]) -> FormatSupport {
    let e = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let is_ole_cfb = bytes.len() >= 8 && bytes[..8] == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    match e.as_str() {
        "dra" | "psm" | "bsm" | "ssm" | "fsm" | "pad" => FormatSupport::BridgeRequired {
            format: format!("Cadence Allegro/OrCAD (.{e})"),
            detected_version: sniff_ascii_version(bytes),
            sidecar_hint: "Export padstack/symbol ASCII or attach a STEP Package Mapping table."
                .into(),
        },
        "ftp" => FormatSupport::BridgeRequired {
            format: "Zuken CR-5000/CR-8000 binary (.FTP)".into(),
            detected_version: None,
            sidecar_hint: "Use the companion ASCII .FTF footprint export.".into(),
        },
        "cell" | "lmc" => FormatSupport::BridgeRequired {
            format: format!("Mentor Graphics (.{e})"),
            detected_version: None,
            sidecar_hint: "Export ASCII .hkp or PADS ASCII (*PCBDECAL*).".into(),
        },
        "lib" => FormatSupport::BridgeRequired {
            format: "Proteus library (.LIB)".into(),
            detected_version: None,
            sidecar_hint: "Export KiCad/STEP sidecar or ASCII netlist/footprint exchange.".into(),
        },
        "x_t" | "x_b" => FormatSupport::BridgeRequired {
            format: format!("Parasolid (.{e})"),
            detected_version: sniff_ascii_version(bytes),
            sidecar_hint: "Convert to STEP AP214/AP242 via paired CAD worker or external kernel."
                .into(),
        },
        "sldprt" => FormatSupport::BridgeRequired {
            format: "SOLIDWORKS Part (.SldPrt)".into(),
            detected_version: is_ole_cfb.then(|| "OLE/CFB container".to_string()),
            sidecar_hint: "Convert to STEP AP214/AP242 via SOLIDWORKS bridge or sibling .step."
                .into(),
        },
        _ => FormatSupport::Native,
    }
}

fn sniff_ascii_version(bytes: &[u8]) -> Option<String> {
    let head = &bytes[..bytes.len().min(128)];
    let s = String::from_utf8_lossy(head);
    s.lines()
        .find(|l| l.contains("SCH") || l.contains("TRANSMIT") || l.contains("VERSION"))
        .map(|l| l.trim().chars().take(48).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_proprietary_formats_honestly() {
        let cfb_magic = [0xD0u8, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        match probe_format_support("SldPrt", &cfb_magic) {
            FormatSupport::BridgeRequired {
                format,
                detected_version,
                ..
            } => {
                assert!(format.contains("SOLIDWORKS"));
                assert_eq!(detected_version.as_deref(), Some("OLE/CFB container"));
            }
            other => panic!("expected BridgeRequired, got {other:?}"),
        }
        for ext in [
            "dra", "psm", "bsm", "ssm", "fsm", "pad", "ftp", "cell", "lmc", "lib", "x_t", "x_b",
            "sldprt",
        ] {
            let bundle = probe_file_to_bundle(Path::new(&format!("sample.{ext}")), b"");
            assert!(matches!(
                bundle.parts[0].format_support,
                FormatSupport::BridgeRequired { .. }
            ));
            assert_eq!(bundle.source_sha256.len(), 64);
            assert_eq!(bundle.warnings.len(), 1);
            assert!(bundle.parts[0].pads.is_empty(), "never fabricate geometry");
        }
    }

    #[test]
    fn parses_allegro_step_package_mapping_table() {
        let src = "# comment\nSOIC8,soic8.step\nQFN16=qfn16.stp\nDIP8\tdip8.step\n";
        let map = parse_allegro_step_map(src);
        assert_eq!(map.get("SOIC8").map(String::as_str), Some("soic8.step"));
        assert_eq!(map.get("QFN16").map(String::as_str), Some("qfn16.stp"));
        assert_eq!(map.get("DIP8").map(String::as_str), Some("dip8.step"));
    }
}
