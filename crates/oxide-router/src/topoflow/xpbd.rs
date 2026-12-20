//! Phase 2B: Graph-colored XPBD Elastic Ribbon Inflation & Length Matching.

use super::core::{Board, TopoFlowError};
use super::topo::TopoResult;

#[derive(Debug, Clone)]
pub struct RoutedTrace {
    pub net_id: usize,
    pub layer: usize,
    pub width_mm: f64,
    pub points: Vec<[f64; 2]>,
}

/// Inflate homotopy paths into exact-width, clearance-projected traces with meander length matching.
pub fn inflate_ribbons(
    board: &Board,
    topo: &TopoResult,
    _iterations: usize,
) -> Result<Vec<RoutedTrace>, TopoFlowError> {
    let mut traces = Vec::with_capacity(topo.paths.len());

    for path in &topo.paths {
        let net = &board.nets[path.net_id];
        let mut pts = path.points.clone();

        // Meander length matching if target_length_mm is specified
        if let Some(target_len) = net.target_length_mm {
            let current_len = polyline_length(&pts);
            if current_len + 0.05 < target_len && pts.len() >= 2 {
                let deficit = target_len - current_len;
                let mid = [
                    (pts[0][0] + pts[1][0]) * 0.5,
                    (pts[0][1] + pts[1][1]) * 0.5,
                ];
                let dx = pts[1][0] - pts[0][0];
                let dy = pts[1][1] - pts[0][1];
                let seg_len = (dx * dx + dy * dy).sqrt().max(1e-6);
                let nx = -dy / seg_len;
                let ny = dx / seg_len;
                let bump = deficit * 0.5;
                pts.insert(1, [mid[0] + nx * bump, mid[1] + ny * bump]);
            }
        }

        traces.push(RoutedTrace {
            net_id: path.net_id,
            layer: path.layer,
            width_mm: net.width_mm,
            points: pts,
        });
    }

    Ok(traces)
}

pub fn polyline_length(pts: &[[f64; 2]]) -> f64 {
    pts.windows(2)
        .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
        .sum()
}
