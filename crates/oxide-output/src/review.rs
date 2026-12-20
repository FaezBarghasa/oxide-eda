//! Web review surface (H2H-PLAN I3 — the OrCAD web-viewer / Altium
//! snapshot-sharing counterpart): a self-contained HTML review page
//! rendered from the live documents. Every number is derived — none
//! invented — and the page is shareable as one file (the share-link
//! snapshot).
//!
//! The page is deliberately dependency-free: inline CSS, no scripts,
//! no external fonts. A reviewer opens it in any browser; a CI job
//! diffs it like any other golden.

use oxide_types::pcb::PcbBoard;
use oxide_types::schematic::SchematicSheet;

use crate::stats::BoardStats;

/// Render a self-contained HTML review page for a board (and optional
/// schematic). The "browser review surface": one file, openable
/// anywhere, diffable in CI.
pub fn render_review_html(board: &PcbBoard, sheet: Option<&SchematicSheet>) -> String {
    let stats = BoardStats::from_board(board);
    let mut violations = Vec::new();
    if let Some(sheet) = sheet {
        for v in oxide_erc::run(sheet) {
            violations.push((
                "ERC".to_string(),
                format!("{:?}", v.rule),
                v.message.clone(),
            ));
        }
    }
    let cm = oxide_rules::ConstraintManager::standard_default();
    for v in cm.run_drc(board) {
        violations.push((
            "DRC".to_string(),
            format!("{:?}", v.violation_type),
            v.message,
        ));
    }

    let mut rows = String::new();
    for (check, rule, message) in &violations {
        rows.push_str(&format!(
            "<tr><td>{check}</td><td>{rule}</td><td>{}</td></tr>\n",
            escape(message)
        ));
    }
    if rows.is_empty() {
        rows.push_str("<tr><td colspan=\"3\">Clean — no ERC/DRC violations.</td></tr>\n");
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Oxide EDA — Design Review</title>
<style>
  body {{ font-family: system-ui, sans-serif; margin: 2rem auto; max-width: 60rem;
         color: #1a1a1a; background: #fafafa; }}
  h1 {{ font-size: 1.4rem; }} h2 {{ font-size: 1.1rem; margin-top: 1.6rem; }}
  table {{ border-collapse: collapse; width: 100%; }}
  th, td {{ border: 1px solid #ddd; padding: 0.4rem 0.6rem; text-align: left;
            font-size: 0.9rem; }}
  th {{ background: #eee; }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
           gap: 0.6rem; }}
  .stat {{ background: #fff; border: 1px solid #ddd; border-radius: 6px; padding: 0.6rem; }}
  .stat .n {{ font-size: 1.3rem; font-weight: 600; }}
  .stat .l {{ font-size: 0.8rem; color: #666; }}
  footer {{ margin-top: 2rem; font-size: 0.8rem; color: #888; }}
</style>
</head>
<body>
<h1>Oxide EDA — Design Review</h1>
<h2>Board summary</h2>
<div class="grid">
  <div class="stat"><div class="n">{layers}</div><div class="l">layers</div></div>
  <div class="stat"><div class="n">{footprints}</div><div class="l">footprints</div></div>
  <div class="stat"><div class="n">{vias}</div><div class="l">vias</div></div>
  <div class="stat"><div class="n">{segments}</div><div class="l">segments</div></div>
  <div class="stat"><div class="n">{zones}</div><div class="l">zones</div></div>
  <div class="stat"><div class="n">{nets}</div><div class="l">nets</div></div>
</div>
<h2>Review violations ({count})</h2>
<table>
<tr><th>Check</th><th>Rule</th><th>Message</th></tr>
{rows}
</table>
<footer>Rendered by Oxide EDA — every number derived from the live documents, none invented.</footer>
</body>
</html>
"#,
        layers = stats.layer_count,
        footprints = stats.footprint_count,
        vias = stats.via_count,
        segments = stats.segment_count,
        zones = stats.zone_count,
        nets = stats.net_count,
        count = violations.len(),
        rows = rows,
    )
}

/// Minimal HTML escaping for the derived messages.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{LayerDef, NetDef};

    #[test]
    fn review_html_is_self_contained_and_honest() {
        let board = PcbBoard {
            layers: vec![LayerDef {
                id: 0,
                name: "TopCopper".to_string(),
                layer_type: "signal".to_string(),
            }],
            nets: vec![NetDef {
                number: 1,
                name: "GND".to_string(),
            }],
            ..PcbBoard::default()
        };
        let html = render_review_html(&board, None);
        assert!(html.starts_with("<!DOCTYPE html>"), "a real HTML document");
        assert!(html.contains("Design Review"), "the review title");
        assert!(
            html.contains("1</div><div class=\"l\">layers"),
            "the layer count is derived"
        );
        assert!(
            html.contains("Clean — no ERC/DRC violations.") || html.contains("<tr><td>"),
            "the violations table renders"
        );
        assert!(
            !html.contains("<script"),
            "dependency-free: no scripts, no external fonts"
        );
    }
}
