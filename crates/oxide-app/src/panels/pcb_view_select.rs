//! Altium-parity PCB View Modes (`1`/`2`/`3`) and selection utilities
//! (`Ctrl+H` select connected copper, `Ctrl+B` select inside board outline).
//! Uses exact Shewchuk `orient2d_f64` winding test from `pcb_geom`.

use oxide_types::pcb::PcbBoard;

/// Altium Designer view modes toggled by keys `1`, `2`, and `3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PcbViewMode {
    /// Key `1` — Board Planning Mode (outline, rigid-flex bends, split regions).
    BoardPlanning,
    /// Key `2` — 2D Layout Mode.
    #[default]
    Layout2D,
    /// Key `3` — 3D Layout Mode.
    Layout3D,
}

impl PcbViewMode {
    pub fn from_shortcut_key(ch: char) -> Option<Self> {
        match ch {
            '1' => Some(Self::BoardPlanning),
            '2' => Some(Self::Layout2D),
            '3' => Some(Self::Layout3D),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BoardPlanning => "Board Planning (1)",
            Self::Layout2D => "2D Layout (2)",
            Self::Layout3D => "3D Layout (3)",
        }
    }
}

/// Selected entity IDs returned by `Ctrl+H` / `Ctrl+B`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PcbSelectionSet {
    pub footprints: Vec<String>,
    pub tracks: Vec<String>,
    pub vias: Vec<String>,
}

/// Altium `Ctrl+H`: select all tracks, vias, and footprints electrically
/// connected to `net_id`.
pub fn select_connected_copper(board: &PcbBoard, net_id: u32) -> PcbSelectionSet {
    let mut set = PcbSelectionSet::default();
    for seg in &board.segments {
        if seg.net == net_id {
            set.tracks.push(seg.uuid.to_string());
        }
    }
    for via in &board.vias {
        if via.net == net_id {
            set.vias.push(via.uuid.to_string());
        }
    }
    for fp in &board.footprints {
        if fp.pads.iter().any(|p| p.net.as_ref().is_some_and(|n| n.number == net_id)) {
            set.footprints.push(fp.reference.clone());
        }
    }
    set
}

/// Exact winding-number point-in-polygon using `pcb_geom::exact_predicates::orient2d_f64`.
fn point_in_outline(px: f64, py: f64, outline: &[oxide_types::pcb::Point]) -> bool {
    let n = outline.len();
    if n < 3 {
        return false;
    }
    let mut wn = 0i32;
    for i in 0..n {
        let a = outline[i];
        let b = outline[(i + 1) % n];
        if a.y <= py {
            if b.y > py
                && pcb_geom::exact_predicates::orient2d_f64([a.x, a.y], [b.x, b.y], [px, py]) > 0.0
            {
                wn += 1;
            }
        } else if b.y <= py
            && pcb_geom::exact_predicates::orient2d_f64([a.x, a.y], [b.x, b.y], [px, py]) < 0.0
        {
            wn -= 1;
        }
    }
    wn != 0
}

/// Altium `Ctrl+B`: select every footprint, track midpoint, and via strictly
/// inside `board.outline`.
pub fn select_inside_board_shape(board: &PcbBoard) -> PcbSelectionSet {
    let mut set = PcbSelectionSet::default();
    for fp in &board.footprints {
        if point_in_outline(fp.position.x, fp.position.y, &board.outline) {
            set.footprints.push(fp.reference.clone());
        }
    }
    for seg in &board.segments {
        let mx = (seg.start.x + seg.end.x) * 0.5;
        let my = (seg.start.y + seg.end.y) * 0.5;
        if point_in_outline(mx, my, &board.outline) {
            set.tracks.push(seg.uuid.to_string());
        }
    }
    for via in &board.vias {
        if point_in_outline(via.position.x, via.position.y, &board.outline) {
            set.vias.push(via.uuid.to_string());
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{Footprint, Pad, Point, Segment, Via};

    #[test]
    fn view_mode_shortcuts_map_1_2_3() {
        assert_eq!(
            PcbViewMode::from_shortcut_key('1'),
            Some(PcbViewMode::BoardPlanning)
        );
        assert_eq!(PcbViewMode::from_shortcut_key('2'), Some(PcbViewMode::Layout2D));
        assert_eq!(PcbViewMode::from_shortcut_key('3'), Some(PcbViewMode::Layout3D));
        assert_eq!(PcbViewMode::from_shortcut_key('9'), None);
    }

    #[test]
    fn ctrl_h_and_ctrl_b_select_expected_entities() {
        let mut board = PcbBoard::default();
        board.outline = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 50.0, y: 0.0 },
            Point { x: 50.0, y: 50.0 },
            Point { x: 0.0, y: 50.0 },
        ];
        board.footprints.push(Footprint {
            reference: "U1".into(),
            position: Point { x: 20.0, y: 20.0 },
            pads: vec![Pad {
                net: Some(oxide_types::pcb::PadNet {
                    number: 7,
                    name: "SIG".into(),
                }),
                ..Default::default()
            }],
            ..Default::default()
        });
        board.footprints.push(Footprint {
            reference: "OUT1".into(),
            position: Point { x: 90.0, y: 90.0 },
            ..Default::default()
        });
        board.segments.push(Segment {
            net: 7,
            start: Point { x: 10.0, y: 10.0 },
            end: Point { x: 30.0, y: 10.0 },
            ..Default::default()
        });
        board.vias.push(Via {
            net: 7,
            position: Point { x: 25.0, y: 25.0 },
            ..Default::default()
        });

        let conn = select_connected_copper(&board, 7);
        assert_eq!(conn.footprints, vec!["U1"]);
        assert_eq!(conn.tracks.len(), 1);
        assert_eq!(conn.vias.len(), 1);

        let inside = select_inside_board_shape(&board);
        assert_eq!(inside.footprints, vec!["U1"]);
        assert_eq!(inside.tracks.len(), 1);
        assert_eq!(inside.vias.len(), 1);
    }
}
