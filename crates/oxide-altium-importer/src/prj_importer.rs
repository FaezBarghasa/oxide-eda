//! Clean-room Altium `.PrjPcb` INI project manifest parser.

/// One document referenced inside a `.PrjPcb` project file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AltiumProjectDoc {
    pub index: usize,
    pub path: String,
    pub annotate_enabled: bool,
}

/// Parsed `.PrjPcb` project manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AltiumProjectManifest {
    pub documents: Vec<AltiumProjectDoc>,
    pub variants: Vec<String>,
    pub output_jobs: Vec<String>,
}

/// Parse an Altium `.PrjPcb` INI text manifest.
pub fn parse_prjpcb(text: &str) -> AltiumProjectManifest {
    let mut manifest = AltiumProjectManifest::default();
    let mut section = String::new();
    let mut current_doc_idx: Option<usize> = None;
    let mut current_doc_path = String::new();
    let mut current_annotate = true;

    let flush = |manifest: &mut AltiumProjectManifest,
                 idx: &mut Option<usize>,
                 path: &mut String,
                 annotate: &mut bool| {
        if let Some(i) = idx.take()
            && !path.is_empty()
        {
            manifest.documents.push(AltiumProjectDoc {
                index: i,
                path: std::mem::take(path),
                annotate_enabled: *annotate,
            });
            *annotate = true;
        }
    };

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(hdr) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            flush(
                &mut manifest,
                &mut current_doc_idx,
                &mut current_doc_path,
                &mut current_annotate,
            );
            section = hdr.to_string();
            if let Some(num) = section.strip_prefix("Document")
                && let Ok(i) = num.parse::<usize>()
            {
                current_doc_idx = Some(i);
            }
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if current_doc_idx.is_some() {
            match key {
                "DocumentPath" => current_doc_path = val.to_string(),
                "AnnotateEnabled" => current_annotate = val != "0",
                _ => {}
            }
        } else if section.starts_with("ProjectVariant") && key == "Description" {
            if !val.is_empty() {
                manifest.variants.push(val.to_string());
            }
        } else if section.starts_with("OutputGroup") && key.starts_with("OutputDocumentPath") {
            if !val.is_empty() {
                manifest.output_jobs.push(val.to_string());
            }
        }
    }
    flush(
        &mut manifest,
        &mut current_doc_idx,
        &mut current_doc_path,
        &mut current_annotate,
    );
    manifest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prjpcb_documents_and_variants() {
        let ini = "\
[Document1]
DocumentPath=Power.SchDoc
AnnotateEnabled=1
[Document2]
DocumentPath=Main.PcbDoc
[ProjectVariant1]
Description=LowCost
";
        let m = parse_prjpcb(ini);
        assert_eq!(m.documents.len(), 2);
        assert_eq!(m.documents[0].path, "Power.SchDoc");
        assert_eq!(m.documents[1].path, "Main.PcbDoc");
        assert_eq!(m.variants, vec!["LowCost"]);
    }
}
