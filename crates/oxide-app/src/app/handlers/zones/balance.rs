//! Copper-balance calculation extracted from `zones/mod.rs` (ADR-0001).

use super::{AppliedZone, LayerBalance, polygon_area_mm2};

/// Copper-balance report (task 6): per layer, copper area (poured zone
/// islands + track strips + pad footprints) as a percentage of the
/// board area. Board area = the board outline's polygon area when one
/// exists, else the copper bbox — the documented approximation for
/// outline-less boards.
pub(super) fn copper_balance(
    board: &oxide_types::pcb::PcbBoard,
    applied: &[AppliedZone],
) -> Vec<LayerBalance> {
    let mut copper_by_layer: std::collections::BTreeMap<String, f64> =
        std::collections::BTreeMap::new();

    // Poured zone copper (the re-poured result — the report reflects
    // the pour, not the stale stored outline).
    for applied_zone in applied {
        for zone in &applied_zone.zones {
            let area = polygon_area_mm2(&zone.outline);
            *copper_by_layer.entry(zone.layer.clone()).or_insert(0.0) += area;
        }
    }
    // Track copper on the live board.
    for seg in &board.segments {
        let len = ((seg.end.x - seg.start.x).powi(2) + (seg.end.y - seg.start.y).powi(2)).sqrt();
        if len > 1e-9 && seg.width > 0.0 {
            *copper_by_layer.entry(seg.layer.clone()).or_insert(0.0) += seg.width * len;
        }
    }
    // Pad copper (bbox approximation — pads are small vs zones/tracks).
    for fp in &board.footprints {
        for pad in &fp.pads {
            if pad.size.x > 0.0 && pad.size.y > 0.0 {
                let layer = if pad.layers.is_empty() {
                    fp.layer.clone()
                } else {
                    pad.layers.first().cloned().unwrap_or_default()
                };
                if !layer.is_empty() {
                    *copper_by_layer.entry(layer).or_insert(0.0) += pad.size.x * pad.size.y;
                }
            }
        }
    }

    let board_area_mm2 = if board.outline.len() >= 3 {
        polygon_area_mm2(&board.outline)
    } else {
        // Outline-less fallback: the copper bbox area — coverage of the
        // copper's own extent.
        copper_bbox_area_mm2(board, applied)
    };
    let denominator = board_area_mm2.max(1e-9);

    copper_by_layer
        .into_iter()
        .map(|(layer, copper)| LayerBalance {
            layer,
            copper_pct: (100.0 * copper / denominator).min(999.0),
        })
        .collect()
}

/// Bbox area (mm²) of every copper point on the board + poured zones —
/// the outline-less denominator for [`copper_balance`].
fn copper_bbox_area_mm2(board: &oxide_types::pcb::PcbBoard, applied: &[AppliedZone]) -> f64 {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut push = |x: f64, y: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    };
    for applied_zone in applied {
        for zone in &applied_zone.zones {
            for p in &zone.outline {
                push(p.x, p.y);
            }
        }
    }
    for seg in &board.segments {
        push(seg.start.x, seg.start.y);
        push(seg.end.x, seg.end.y);
    }
    if max_x <= min_x || max_y <= min_y {
        return 0.0;
    }
    (max_x - min_x) * (max_y - min_y)
}
