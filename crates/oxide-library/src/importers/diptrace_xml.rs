//! Clean-room DipTrace XML pattern library importer (`<Pattern>`, `<Pad>`, `<Model3D>`).

use crate::importers::{
    ImportBundle, ImportedPad, ImportedPart, ImporterPlugin, Model3DRef, Model3DSource, sha256_hex,
};

#[derive(Debug, Default)]
pub struct DipTraceXmlImporter;

fn attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn attr_f64(tag: &str, key: &str, default: f64) -> f64 {
    attr(tag, key)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(default)
}

pub fn parse_diptrace_xml(xml: &str) -> Result<Vec<ImportedPart>, String> {
    let mut parts = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<Pattern ") {
        let after = &rest[pos..];
        let end = after
            .find("</Pattern>")
            .ok_or_else(|| "unterminated <Pattern> block in DipTrace XML".to_string())?;
        let block = &after[..end];
        let header_end = block.find('>').unwrap_or(block.len());
        let header = &block[..header_end];
        let name = attr(header, "Name")
            .or_else(|| attr(header, "name"))
            .unwrap_or_else(|| "Unnamed".into());

        let mut pads = Vec::new();
        let mut p_rest = block;
        while let Some(p_pos) = p_rest.find("<Pad ") {
            let p_after = &p_rest[p_pos..];
            let p_end = p_after.find("/>").or_else(|| p_after.find('>')).unwrap_or(p_after.len());
            let p_tag = &p_after[..p_end];
            let num = attr(p_tag, "Number")
                .or_else(|| attr(p_tag, "Id"))
                .unwrap_or_default();
            let drill = attr_f64(p_tag, "Hole", 0.0);
            pads.push(ImportedPad {
                number: num,
                x_mm: attr_f64(p_tag, "X", 0.0),
                y_mm: attr_f64(p_tag, "Y", 0.0),
                w_mm: attr_f64(p_tag, "Width", 0.5),
                h_mm: attr_f64(p_tag, "Height", 0.5),
                drill_mm: (drill > 0.0).then_some(drill),
            });
            p_rest = &p_after[p_end.min(p_after.len())..];
        }

        let mut models_3d = Vec::new();
        if let Some(m_pos) = block.find("<Model3D ") {
            let m_after = &block[m_pos..];
            let m_end = m_after.find("/>").or_else(|| m_after.find('>')).unwrap_or(m_after.len());
            let m_tag = &m_after[..m_end];
            if let Some(file) = attr(m_tag, "FileName").or_else(|| attr(m_tag, "File")) {
                models_3d.push(Model3DRef {
                    source: Model3DSource::ExternalUri(file),
                    offset_mm: [
                        attr_f64(m_tag, "ShiftX", 0.0),
                        attr_f64(m_tag, "ShiftY", 0.0),
                        attr_f64(m_tag, "ShiftZ", 0.0),
                    ],
                    rotate_deg: [
                        attr_f64(m_tag, "RotateX", 0.0),
                        attr_f64(m_tag, "RotateY", 0.0),
                        attr_f64(m_tag, "RotateZ", 0.0),
                    ],
                    scale: [
                        attr_f64(m_tag, "ZoomX", 1.0),
                        attr_f64(m_tag, "ZoomY", 1.0),
                        attr_f64(m_tag, "ZoomZ", 1.0),
                    ],
                });
            }
        }

        parts.push(ImportedPart {
            name: name.clone(),
            package: Some(name),
            pads,
            models_3d,
            ..ImportedPart::default()
        });
        rest = &after[end + 10..];
    }
    if parts.is_empty() {
        return Err("no <Pattern> records found in DipTrace XML".into());
    }
    Ok(parts)
}

impl ImporterPlugin for DipTraceXmlImporter {
    fn id(&self) -> &'static str {
        "diptrace-xml-pattern"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["xml"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let parts = parse_diptrace_xml(text)?;
        Ok(ImportBundle {
            source_format: "diptrace_xml".into(),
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
    fn parses_diptrace_pattern_pads_and_model3d_trs() {
        let xml = r#"
<Library Type="DipTrace-PatternLibrary">
  <Pattern Name="SOIC-8">
    <Pads>
      <Pad Number="1" X="-2.7" Y="-1.905" Width="1.5" Height="0.6" />
      <Pad Number="2" X="-2.7" Y="-0.635" Width="1.5" Height="0.6" Hole="0.8" />
    </Pads>
    <Model3D FileName="${DIPTRACE_3D}/soic8.step" ShiftZ="0.05" RotateZ="90" ZoomX="1.0" ZoomY="1.0" ZoomZ="1.0" />
  </Pattern>
</Library>
"#;
        let parts = parse_diptrace_xml(xml).expect("parse diptrace");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].pads.len(), 2);
        assert_eq!(parts[0].pads[1].drill_mm, Some(0.8));
        assert_eq!(parts[0].models_3d.len(), 1);
        assert_eq!(parts[0].models_3d[0].rotate_deg[2], 90.0);
        assert!((parts[0].models_3d[0].offset_mm[2] - 0.05).abs() < 1e-6);
    }
}
