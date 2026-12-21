//! Off-board footprint detection (`alplabai/signex:trunk` #4098 / #4111):
//! flags footprints whose pad bounding box or origin falls outside the board outline.

use oxide_types::pcb::{Footprint, PcbBoard};
use oxide_types::schematic::Point;
use uuid::Uuid;

/// Returns UUIDs of footprints whose pad extents (or origin if padless) fall outside `board.outline`.
/// Returns `None` when `board.outline` has fewer than 3 vertices.
pub fn off_board_footprints(board: &PcbBoard) -> Option<Vec<Uuid>> {
    if board.outline.len() < 3 {
        return None;
    }
    let mut off = Vec::new();
    for fp in &board.footprints {
        if footprint_outside_outline(fp, &board.outline) {
            off.push(fp.uuid);
        }
    }
    Some(off)
}

fn footprint_outside_outline(fp: &Footprint, outline: &[Point]) -> bool {
    if fp.pads.is_empty() {
        return !point_in_polygon(fp.position, outline);
    }
    for pad in &fp.pads {
        let half_w = pad.size.x * 0.5;
        let half_h = pad.size.y * 0.5;
        let cx = fp.position.x + pad.position.x;
        let cy = fp.position.y + pad.position.y;
        let corners = [
            Point::new(cx - half_w, cy - half_h),
            Point::new(cx + half_w, cy - half_h),
            Point::new(cx + half_w, cy + half_h),
            Point::new(cx - half_w, cy + half_h),
        ];
        if corners.iter().any(|&c| !point_in_polygon(c, outline)) {
            return true;
        }
    }
    false
}

/// Ray-casting point-in-polygon (inclusive of boundary within `1e-9` mm).
fn point_in_polygon(p: Point, poly: &[Point]) -> bool {
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if point_on_segment(p, a, b) {
            return true;
        }
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = poly[i];
        let pj = poly[j];
        let intersects = ((pi.y > p.y) != (pj.y > p.y))
            && (p.x < (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y) + pi.x);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn point_on_segment(p: Point, a: Point, b: Point) -> bool {
    let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    if cross.abs() > 1e-9 {
        return false;
    }
    let dot = (p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y);
    if dot < -1e-9 {
        return false;
    }
    let len_sq = (b.x - a.x).powi(2) + (b.y - a.y).powi(2);
    dot <= len_sq + 1e-9
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::Pad;

    #[test]
    fn off_board_detects_pad_outside_outline() {
        let mut board = PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(50.0, 0.0),
                Point::new(50.0, 50.0),
                Point::new(0.0, 50.0),
            ],
            ..Default::default()
        };
        let fp_in = Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".into(),
            position: Point::new(10.0, 10.0),
            pads: vec![Pad {
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                ..Default::default()
            }],
            ..Default::default()
        };
        let fp_out = Footprint {
            uuid: Uuid::new_v4(),
            reference: "U2".into(),
            position: Point::new(49.8, 10.0),
            pads: vec![Pad {
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                ..Default::default()
            }],
            ..Default::default()
        };
        let out_id = fp_out.uuid;
        board.footprints.push(fp_in);
        board.footprints.push(fp_out);

        let off = off_board_footprints(&board).unwrap();
        assert_eq!(off, vec![out_id]);
    }
}
