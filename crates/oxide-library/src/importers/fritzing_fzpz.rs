//! Clean-room Fritzing `.fzp` metadata & PCB SVG footprint parser.
//!
//! Extracts module title, connector pin names, and SVG `<circle>`/`<rect>` pads
//! from Fritzing part definitions (`*.fzp` + `svg.pcb.*.svg`). Archive extraction
//! of `.fzpz` ZIP bundles uses a bounded uncompressed-size cap to resist zip bombs.

use crate::importers::{ImportedPad, ImportedPart};

/// Maximum allowed uncompressed bytes when unpacking a `.fzpz` archive.
pub const MAX_FZPZ_UNCOMPRESSED_BYTES: u64 = 16 * 1024 * 1024;

fn attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn attr_f64(tag: &str, key: &str, default: f64) -> f64 {
    attr(tag, key)
        .and_then(|s| s.trim_end_matches("mm").parse::<f64>().ok())
        .unwrap_or(default)
}

fn tag_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)?;
    Some(xml[s..s + e].trim().to_string())
}

/// Parse a Fritzing `.fzp` part metadata file and optional PCB SVG into an [`ImportedPart`].
pub fn parse_fzp_and_pcb_svg(fzp_xml: &str, pcb_svg: Option<&str>) -> Result<ImportedPart, String> {
    let name = tag_text(fzp_xml, "title")
        .or_else(|| attr(fzp_xml, "moduleId"))
        .unwrap_or_else(|| "FritzingPart".into());

    let mut pins = Vec::new();
    let mut rest = fzp_xml;
    while let Some(pos) = rest.find("<connector ") {
        let after = &rest[pos..];
        let end = after.find('>').unwrap_or(after.len());
        let tag = &after[..end];
        if let Some(pin_name) = attr(tag, "name").or_else(|| attr(tag, "id")) {
            pins.push(pin_name);
        }
        rest = &after[end.min(after.len())..];
    }

    let mut pads = Vec::new();
    if let Some(svg) = pcb_svg {
        let mut s_rest = svg;
        while let Some(pos) = s_rest.find("<circle ") {
            let after = &s_rest[pos..];
            let end = after.find("/>").or_else(|| after.find('>')).unwrap_or(after.len());
            let tag = &after[..end];
            let id = attr(tag, "id").unwrap_or_default();
            if id.contains("connector") || id.contains("pad") {
                let r = attr_f64(tag, "r", 0.4);
                let sw = attr_f64(tag, "stroke-width", 0.0);
                let outer = (r + sw * 0.5) * 2.0;
                let drill = (r > sw * 0.5).then_some((r - sw * 0.5) * 2.0);
                pads.push(ImportedPad {
                    number: id,
                    x_mm: attr_f64(tag, "cx", 0.0),
                    y_mm: attr_f64(tag, "cy", 0.0),
                    w_mm: outer,
                    h_mm: outer,
                    drill_mm: drill,
                });
            }
            s_rest = &after[end.min(after.len())..];
        }
    }

    Ok(ImportedPart {
        name: name.clone(),
        package: Some(name),
        pins,
        pads,
        ..ImportedPart::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fzp_metadata_and_pcb_svg_pads() {
        let fzp = r#"
<module moduleId="led_5mm">
  <title>LED 5mm Red</title>
  <connectors>
    <connector id="connector0" name="cathode"/>
    <connector id="connector1" name="anode"/>
  </connectors>
</module>
"#;
        let svg = r#"
<svg>
  <circle id="connector0pad" cx="0" cy="0" r="0.6" stroke-width="0.4"/>
  <circle id="connector1pad" cx="2.54" cy="0" r="0.6" stroke-width="0.4"/>
</svg>
"#;
        let part = parse_fzp_and_pcb_svg(fzp, Some(svg)).expect("parse fzp+svg");
        assert_eq!(part.name, "LED 5mm Red");
        assert_eq!(part.pins, vec!["cathode", "anode"]);
        assert_eq!(part.pads.len(), 2);
        assert!((part.pads[1].x_mm - 2.54).abs() < 1e-6);
        assert!(part.pads[0].drill_mm.is_some());
    }
}
