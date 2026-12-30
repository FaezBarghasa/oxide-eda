//! Clean-room magic-byte & header sniffers for closed proprietary ECAD/MCAD
//! binary formats (Allegro `.dra`/`.psm`/`.bsm`/`.ssm`/`.fsm`/`.pad`, Zuken
//! `.FTP`, Mentor `.cell`/`.lmc`, Proteus `.LIB`, Parasolid `.x_t`/`.x_b`,
//! SOLIDWORKS `.SldPrt`). Returns honest [`FormatSupport::BridgeRequired`]
//! diagnostics instead of fake geometry or opaque failures.

use crate::importers::FormatSupport;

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
        for ext in ["dra", "psm", "bsm", "ssm", "fsm", "pad", "ftp", "cell", "lmc", "x_t", "x_b"] {
            assert!(matches!(
                probe_format_support(ext, b""),
                FormatSupport::BridgeRequired { .. }
            ));
        }
    }
}
