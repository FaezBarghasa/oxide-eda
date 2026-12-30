//! Clean-room XAO XML wrapper reader (BREP geometry reference + named groups/colors).

use std::path::Path;

use crate::resolver::has_parent_traversal;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XaoGroup {
    pub name: String,
    pub dimension: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XaoDocument {
    pub geometry_name: String,
    pub brep_file: Option<String>,
    pub groups: Vec<XaoGroup>,
}

fn attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!("{key}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Parse an XAO XML document, rejecting any parent-directory traversal (`..`)
/// in the referenced BREP `file="..."` attribute.
pub fn parse_xao(xml: &str) -> Result<XaoDocument, String> {
    if !xml.contains("<XAO") && !xml.contains("<xao") {
        return Err("missing <XAO> root element".into());
    }
    let mut doc = XaoDocument::default();
    if let Some(gpos) = xml.find("<geometry ") {
        let after = &xml[gpos..];
        let end = after.find('>').unwrap_or(after.len());
        let tag = &after[..end];
        doc.geometry_name = attr(tag, "name").unwrap_or_default();
        if let Some(spos) = after.find("<shape ") {
            let s_after = &after[spos..];
            let s_end = s_after.find("/>").or_else(|| s_after.find('>')).unwrap_or(s_after.len());
            let s_tag = &s_after[..s_end];
            if let Some(file) = attr(s_tag, "file") {
                if has_parent_traversal(Path::new(&file)) {
                    return Err(format!("XAO brep path escapes root: {file}"));
                }
                doc.brep_file = Some(file);
            }
        }
    }
    let mut rest = xml;
    while let Some(pos) = rest.find("<group ") {
        let after = &rest[pos..];
        let end = after.find("/>").or_else(|| after.find('>')).unwrap_or(after.len());
        let tag = &after[..end];
        doc.groups.push(XaoGroup {
            name: attr(tag, "name").unwrap_or_default(),
            dimension: attr(tag, "dimension").unwrap_or_default(),
            color: attr(tag, "color"),
        });
        rest = &after[end.min(after.len())..];
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_xao_and_rejects_brep_traversal() {
        let xml = r##"
<XAO version="1.0">
  <geometry name="QFN16">
    <shape format="BREP" file="qfn16.brep"/>
  </geometry>
  <groups>
    <group name="Body" dimension="solid" color="#222222"/>
    <group name="Leads" dimension="face" color="#C0C0C0"/>
  </groups>
</XAO>
"##;
        let doc = parse_xao(xml).expect("parse xao");
        assert_eq!(doc.geometry_name, "QFN16");
        assert_eq!(doc.brep_file.as_deref(), Some("qfn16.brep"));
        assert_eq!(doc.groups.len(), 2);

        let evil = r#"<XAO><geometry name="X"><shape format="BREP" file="../etc/passwd"/></geometry></XAO>"#;
        assert!(parse_xao(evil).is_err());
    }
}
