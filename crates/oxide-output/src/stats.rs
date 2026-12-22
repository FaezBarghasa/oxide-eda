//! Board statistics report (H2H-PLAN G5: the `stats` output KiCad's
//! job handler also exports). One function, zero per-format code
//! paths — the report is the table's evidence row.

use oxide_types::pcb::PcbBoard;

/// A rendered statistics report: counts, extents, and drill summary —
/// every number derived from the board, none invented.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardStats {
    pub layer_count: usize,
    pub footprint_count: usize,
    pub via_count: usize,
    pub segment_count: usize,
    pub zone_count: usize,
    pub pad_count: usize,
    pub net_count: usize,
    pub outline_width_mm: f64,
    pub outline_height_mm: f64,
    pub thickness_mm: f64,
    pub total_hole_count: usize,
}

impl BoardStats {
    pub fn from_board(board: &PcbBoard) -> Self {
        let (w, h) = outline_extents(board);
        Self {
            layer_count: board.layers.len(),
            footprint_count: board.footprints.len(),
            via_count: board.vias.len(),
            segment_count: board.segments.len(),
            zone_count: board.zones.len(),
            pad_count: board.footprints.iter().map(|f| f.pads.len()).sum(),
            net_count: board.nets.len(),
            outline_width_mm: w,
            outline_height_mm: h,
            thickness_mm: board.thickness,
            total_hole_count: crate::draftsman::DrillTable::from_board(board).total_hole_count,
        }
    }

    /// The human-readable report text (CLI + outjob package).
    pub fn render(&self) -> String {
        let mut out = String::with_capacity(512);
        out.push_str("Oxide EDA Board Statistics\n");
        out.push_str(&format!("  layers:      {}\n", self.layer_count));
        out.push_str(&format!("  nets:        {}\n", self.net_count));
        out.push_str(&format!("  footprints:  {}\n", self.footprint_count));
        out.push_str(&format!("  pads:        {}\n", self.pad_count));
        out.push_str(&format!("  vias:        {}\n", self.via_count));
        out.push_str(&format!("  segments:    {}\n", self.segment_count));
        out.push_str(&format!("  zones:       {}\n", self.zone_count));
        out.push_str(&format!(
            "  outline:     {:.2} x {:.2} mm\n",
            self.outline_width_mm, self.outline_height_mm
        ));
        out.push_str(&format!("  thickness:   {:.2} mm\n", self.thickness_mm));
        out.push_str(&format!("  holes:       {}\n", self.total_hole_count));
        out
    }
}

/// Outline extents `(w, h)` in mm — `(0.0, 0.0)` on an outlineless
/// board (the same honest failure mode the flex preview documents).
fn outline_extents(board: &PcbBoard) -> (f64, f64) {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut any = false;
    for p in &board.outline {
        any = true;
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    if !any {
        return (0.0, 0.0);
    }
    (max_x - min_x, max_y - min_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{Point, Via};

    #[test]
    fn stats_derive_every_number_from_the_board() {
        let board = PcbBoard {
            thickness: 1.6,
            outline: vec![
                Point { x: 0.0, y: 0.0 },
                Point { x: 40.0, y: 0.0 },
                Point { x: 40.0, y: 25.0 },
                Point { x: 0.0, y: 25.0 },
            ],
            vias: vec![Via {
                uuid: uuid::Uuid::nil(),
                position: Point { x: 1.0, y: 1.0 },
                diameter: 0.6,
                drill: 0.3,
                layers: vec!["F.Cu".into(), "B.Cu".into()],
                net: 0,
                via_type: Default::default(),
                back_drill_depth_um: None,
                via_span: None,
            }],
            ..PcbBoard::default()
        };
        let stats = BoardStats::from_board(&board);
        assert_eq!(stats.outline_width_mm, 40.0);
        assert_eq!(stats.outline_height_mm, 25.0);
        assert_eq!(stats.via_count, 1);
        assert_eq!(stats.thickness_mm, 1.6);
        let rendered = stats.render();
        assert!(rendered.contains("layers:"));
        assert!(rendered.contains("40.00 x 25.00 mm"));
    }

    #[test]
    fn outlineless_board_reports_zero_extents_honestly() {
        let board = PcbBoard::default();
        let stats = BoardStats::from_board(&board);
        assert_eq!(stats.outline_width_mm, 0.0);
        assert_eq!(stats.outline_height_mm, 0.0);
    }
}
