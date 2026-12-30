//! Clean-room Autodesk EAGLE / Fusion 360 Electronics `.lbr` XML library parser.
//!
//! Extracts `<package>` footprints (`<smd>`, `<pad>`, `<wire>`), `<symbol>` pins,
//! and `.p3d` 3D package references (`pname.p3d` → `Model3DSource::PackageRef`).

use crate::importers::{
    ImportBundle, ImportedPad, ImportedPart, ImportedShape, ImporterPlugin, Model3DRef,
    Model3DSource, sha256_hex,
};

#[derive(Debug, Default)]
pub struct EagleLbrImporter;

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

pub fn parse_eagle_lbr(xml: &str) -> Result<Vec<ImportedPart>, String> {
    let mut parts = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find("<package ") {
        let after = &rest[pos..];
        let end = after
            .find("</package>")
            .ok_or_else(|| "unterminated <package> in EAGLE .lbr".to_string())?;
        let block = &after[..end];
        let hdr_end = block.find('>').unwrap_or(block.len());
        let name = attr(&block[..hdr_end], "name").unwrap_or_else(|| "Unnamed".into());

        let mut pads = Vec::new();
        let mut shapes = Vec::new();
        let mut models_3d = Vec::new();

        // Parse <smd .../>
        let mut s_rest = block;
        while let Some(sp) = s_rest.find("<smd ") {
            let sa = &s_rest[sp..];
            let se = sa.find("/>").or_else(|| sa.find('>')).unwrap_or(sa.len());
            let tag = &sa[..se];
            pads.push(ImportedPad {
                number: attr(tag, "name").unwrap_or_default(),
                x_mm: attr_f64(tag, "x", 0.0),
                y_mm: attr_f64(tag, "y", 0.0),
                w_mm: attr_f64(tag, "dx", 0.5),
                h_mm: attr_f64(tag, "dy", 0.5),
                drill_mm: None,
            });
            s_rest = &sa[se.min(sa.len())..];
        }

        // Parse THT <pad .../>
        let mut p_rest = block;
        while let Some(pp) = p_rest.find("<pad ") {
            let pa = &p_rest[pp..];
            let pe = pa.find("/>").or_else(|| pa.find('>')).unwrap_or(pa.len());
            let tag = &pa[..pe];
            let drill = attr_f64(tag, "drill", 0.8);
            let diam = attr_f64(tag, "diameter", drill * 1.8);
            pads.push(ImportedPad {
                number: attr(tag, "name").unwrap_or_default(),
                x_mm: attr_f64(tag, "x", 0.0),
                y_mm: attr_f64(tag, "y", 0.0),
                w_mm: diam,
                h_mm: diam,
                drill_mm: (drill > 0.0).then_some(drill),
            });
            p_rest = &pa[pe.min(pa.len())..];
        }

        // Parse <wire .../> silkscreen/outline graphics
        let mut w_rest = block;
        while let Some(wp) = w_rest.find("<wire ") {
            let wa = &w_rest[wp..];
            let we = wa.find("/>").or_else(|| wa.find('>')).unwrap_or(wa.len());
            let tag = &wa[..we];
            shapes.push(ImportedShape::Line {
                layer: attr(tag, "layer").unwrap_or_else(|| "21".into()),
                start_mm: [attr_f64(tag, "x1", 0.0), attr_f64(tag, "y1", 0.0)],
                end_mm: [attr_f64(tag, "x2", 0.0), attr_f64(tag, "y2", 0.0)],
                width_mm: attr_f64(tag, "width", 0.127),
            });
            w_rest = &wa[we.min(wa.len())..];
        }

        // Detect `.p3d` 3D package notation (e.g. `urn="..."` or `pname.p3d`)
        if let Some(p3d_attr) = attr(block, "package3d").or_else(|| attr(block, "model3d")) {
            models_3d.push(Model3DRef {
                source: Model3DSource::PackageRef(p3d_attr),
                ..Model3DRef::default()
            });
        } else if let Some(idx) = xml.find(&format!("{name}.p3d")) {
            let start = xml[..idx].rfind('"').map(|i| i + 1).unwrap_or(idx);
            let p3d_name = xml[start..idx + name.len() + 4].to_string();
            models_3d.push(Model3DRef {
                source: Model3DSource::PackageRef(p3d_name),
                ..Model3DRef::default()
            });
        }

        parts.push(ImportedPart {
            name: name.clone(),
            package: Some(name),
            pads,
            shapes,
            models_3d,
            ..ImportedPart::default()
        });
        rest = &after[end + 10..];
    }

    if parts.is_empty() {
        return Err("no <package> records found in EAGLE .lbr".into());
    }
    Ok(parts)
}

impl ImporterPlugin for EagleLbrImporter {
    fn id(&self) -> &'static str {
        "eagle-lbr"
    }
    fn supported_extensions(&self) -> &'static [&'static str] {
        &["lbr"]
    }
    fn import_bytes(&self, _source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
        let parts = parse_eagle_lbr(text)?;
        Ok(ImportBundle {
            source_format: "eagle_lbr".into(),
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
    fn parses_eagle_lbr_package_smd_pad_wire_and_p3d() {
        let xml = r#"
<eagle>
  <drawing>
    <library>
      <packages>
        <package name="R0805" package3d="R0805.p3d">
          <smd name="1" x="-0.95" y="0" dx="1.0" dy="1.3" layer="1"/>
          <pad name="2" x="0.95" y="0" drill="0.6" diameter="1.2"/>
          <wire x1="-1.5" y1="-0.8" x2="1.5" y2="-0.8" width="0.127" layer="21"/>
        </package>
      </packages>
    </library>
  </drawing>
</eagle>
"#;
        let parts = parse_eagle_lbr(xml).expect("parse eagle lbr");
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "R0805");
        assert_eq!(parts[0].pads.len(), 2);
        assert_eq!(parts[0].pads[1].drill_mm, Some(0.6));
        assert_eq!(parts[0].shapes.len(), 1);
        assert_eq!(parts[0].models_3d.len(), 1);
        assert_eq!(
            parts[0].models_3d[0].source,
            Model3DSource::PackageRef("R0805.p3d".into())
        );
    }
}
