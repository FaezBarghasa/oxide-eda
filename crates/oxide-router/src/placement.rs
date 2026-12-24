//! Precision placement and multi-channel room layout replication helpers.

use crate::homotopy::PointNm;

/// Lightweight placed component pose in exact nanometers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacementItem {
    pub id: u32,
    pub pos: PointNm,
    pub rotation_mdeg: i32,
}

/// Arranges items in a grid inside `[origin_x..origin_x+width, origin_y..]` with fixed spacing.
pub fn arrange_in_room(
    items: &mut [PlacementItem],
    origin: PointNm,
    room_width_nm: i64,
    pitch_x_nm: i64,
    pitch_y_nm: i64,
) {
    let cols = (room_width_nm / pitch_x_nm.max(1)).max(1) as usize;
    for (idx, item) in items.iter_mut().enumerate() {
        let col = (idx % cols) as i64;
        let row = (idx / cols) as i64;
        item.pos = PointNm {
            x: origin.x + col * pitch_x_nm,
            y: origin.y + row * pitch_y_nm,
        };
    }
}

/// Replicates a source room's relative component layout into a target room origin.
pub fn replicate_room_layout(
    source_origin: PointNm,
    target_origin: PointNm,
    source_items: &[PlacementItem],
) -> Vec<PlacementItem> {
    let dx = target_origin.x - source_origin.x;
    let dy = target_origin.y - source_origin.y;
    source_items
        .iter()
        .map(|it| PlacementItem {
            id: it.id,
            pos: PointNm {
                x: it.pos.x + dx,
                y: it.pos.y + dy,
            },
            rotation_mdeg: it.rotation_mdeg,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrange_and_replicate_preserve_relative_geometry() {
        let mut items = vec![
            PlacementItem {
                id: 1,
                pos: PointNm { x: 0, y: 0 },
                rotation_mdeg: 0,
            },
            PlacementItem {
                id: 2,
                pos: PointNm { x: 0, y: 0 },
                rotation_mdeg: 90_000,
            },
        ];
        arrange_in_room(
            &mut items,
            PointNm { x: 1_000, y: 2_000 },
            10_000,
            5_000,
            4_000,
        );
        assert_eq!(items[1].pos, PointNm { x: 6_000, y: 2_000 });

        let copy = replicate_room_layout(
            PointNm { x: 1_000, y: 2_000 },
            PointNm {
                x: 21_000,
                y: 12_000,
            },
            &items,
        );
        assert_eq!(
            copy[0].pos,
            PointNm {
                x: 21_000,
                y: 12_000
            }
        );
        assert_eq!(
            copy[1].pos,
            PointNm {
                x: 26_000,
                y: 12_000
            }
        );
        assert_eq!(copy[1].rotation_mdeg, 90_000);
    }
}
