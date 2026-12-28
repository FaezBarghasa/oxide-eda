//! Real post-route optimization handlers backed by `oxide_router::optimization`
//! (`LoopRemovalOptimizer` + `GlossingOptimizer`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use oxide_router::geometry::Point2D;
use oxide_router::optimization::{glossing::GlossingOptimizer, loop_removal::LoopRemovalOptimizer};
use oxide_router::{RouteSegment, RoutingPath, SegmentType};
use oxide_rules::ConstraintManager;
use oxide_types::pcb::{Point, Segment};
use uuid::Uuid;

use super::super::super::*;

impl Oxide {
    /// Gloss and de-loop selected PCB tracks (or all board tracks when nothing
    /// is selected) using `oxide_router`'s real `LoopRemovalOptimizer` and
    /// `GlossingOptimizer`, committed as a single undoable `ReplaceBoard`.
    pub(crate) fn gloss_selected_routes_real(&mut self) {
        let (mut board, selected_ids): (oxide_types::pcb::PcbBoard, HashSet<Uuid>) = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let sel = engine
                .selected_items()
                .iter()
                .filter(|i| i.kind == oxide_engine::SelectedPcbKind::Segment)
                .map(|i| i.uuid)
                .collect();
            (engine.board().clone(), sel)
        };

        let target_all = selected_ids.is_empty();
        let mut by_group: HashMap<(String, u32), Vec<Segment>> = HashMap::new();
        let mut untouched: Vec<Segment> = Vec::new();
        for seg in board.segments.drain(..) {
            if target_all || selected_ids.contains(&seg.uuid) {
                by_group
                    .entry((seg.layer.clone(), seg.net))
                    .or_default()
                    .push(seg);
            } else {
                untouched.push(seg);
            }
        }

        let rules = Arc::new(ConstraintManager::standard_default());
        let loop_opt = LoopRemovalOptimizer::new(Arc::clone(&rules));
        let gloss_opt = GlossingOptimizer::new(rules);

        let mut total_loops_removed = 0usize;
        let mut total_corners_removed = 0usize;
        let mut orig_len_um = 0i64;
        let mut new_len_um = 0i64;
        let mut optimized: Vec<Segment> = Vec::new();

        for ((layer, net), segs) in by_group {
            for chain in chain_connected_segments(segs) {
                let width_mm = chain.first().map(|s| s.width).unwrap_or(0.25);
                let mut r_segs: Vec<RouteSegment> = chain
                    .iter()
                    .map(|s| RouteSegment {
                        start_point: Point2D::from_mm(s.start.x, s.start.y),
                        end_point: Point2D::from_mm(s.end.x, s.end.y),
                        width: (s.width * 1000.0).round() as i64,
                        layer: 0,
                        net_id: net,
                        segment_type: SegmentType::Straight,
                    })
                    .collect();
                let start_len: i64 = r_segs.iter().map(|s| s.length()).sum();
                orig_len_um += start_len;

                let mut path = RoutingPath {
                    net_id: net,
                    segments: std::mem::take(&mut r_segs),
                    vias: Vec::new(),
                    total_length: start_len,
                    layer_transitions: Vec::new(),
                };
                let lres = loop_opt.remove_loops(&mut path);
                let gres = gloss_opt.gloss_path(&mut path);
                total_loops_removed += lres.loops_removed;
                total_corners_removed += gres.corners_removed;
                new_len_um += gres.new_length;

                if lres.loops_removed == 0 && gres.corners_removed == 0 {
                    optimized.extend(chain);
                } else {
                    for rs in path.segments {
                        optimized.push(Segment {
                            uuid: Uuid::now_v7(),
                            start: Point::new(
                                rs.start_point.x as f64 / 1000.0,
                                rs.start_point.y as f64 / 1000.0,
                            ),
                            end: Point::new(
                                rs.end_point.x as f64 / 1000.0,
                                rs.end_point.y as f64 / 1000.0,
                            ),
                            width: width_mm,
                            layer: layer.clone(),
                            net,
                        });
                    }
                }
            }
        }

        untouched.extend(optimized);
        board.segments = untouched;

        if total_loops_removed == 0 && total_corners_removed == 0 {
            crate::diagnostics::log_info(
                "Gloss Routes: paths already optimal (0 loops, 0 redundant corners).",
            );
            return;
        }

        if let Some(engine) = self.active_pcb_engine_mut() {
            drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                board: Box::new(board),
            }));
        }
        self.sync_pcb_canvas_from_visible_board();
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.refresh_panel_ctx();
        let saved_mm = (orig_len_um - new_len_um) as f64 / 1000.0;
        crate::diagnostics::log_info(format!(
            "Gloss Routes: removed {total_loops_removed} loop(s), {total_corners_removed} corner(s), saved {saved_mm:.3} mm."
        ));
    }
}

/// Group unordered segments into end-to-end connected chains (0.002 mm tolerance).
fn chain_connected_segments(mut segs: Vec<Segment>) -> Vec<Vec<Segment>> {
    const EPS_MM: f64 = 0.002;
    let close = |a: Point, b: Point| (a.x - b.x).hypot(a.y - b.y) <= EPS_MM;
    let mut chains = Vec::new();
    while let Some(seed) = segs.pop() {
        let mut chain = vec![seed];
        loop {
            let tail = chain.last().map(|s| s.end).unwrap();
            let head = chain.first().map(|s| s.start).unwrap();
            if let Some(idx) = segs.iter().position(|s| close(s.start, tail)) {
                chain.push(segs.swap_remove(idx));
            } else if let Some(idx) = segs.iter().position(|s| close(s.end, tail)) {
                let mut s = segs.swap_remove(idx);
                std::mem::swap(&mut s.start, &mut s.end);
                chain.push(s);
            } else if let Some(idx) = segs.iter().position(|s| close(s.end, head)) {
                chain.insert(0, segs.swap_remove(idx));
            } else if let Some(idx) = segs.iter().position(|s| close(s.start, head)) {
                let mut s = segs.swap_remove(idx);
                std::mem::swap(&mut s.start, &mut s.end);
                chain.insert(0, s);
            } else {
                break;
            }
        }
        chains.push(chain);
    }
    chains
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_collinear_segments_end_to_end() {
        let mk = |x1, y1, x2, y2| Segment {
            uuid: Uuid::now_v7(),
            start: Point::new(x1, y1),
            end: Point::new(x2, y2),
            width: 0.25,
            layer: "F.Cu".to_string(),
            net: 1,
        };
        let chains = chain_connected_segments(vec![
            mk(0.0, 0.0, 5.0, 0.0),
            mk(10.0, 0.0, 5.0, 0.0), // reversed
            mk(10.0, 0.0, 15.0, 0.0),
        ]);
        assert_eq!(chains.len(), 1);
        assert_eq!(chains[0].len(), 3);
    }
}
