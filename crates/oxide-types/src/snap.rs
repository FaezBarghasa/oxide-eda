//! Altium `SnapGrid*` / `SnappingOptions` cursor snap system
//! (H2H-PLAN C13): which snap targets are active — grid points,
//! segment endpoints, segment midpoints, component centres — and
//! the pure resolution of a raw cursor point to a snapped point.
//!
//! Resolution order (Altium parity): the nearest *enabled geometry
//! target* within `tolerance_mm` wins over the grid; with no target
//! governed geometry nearby, the point snaps to the grid when the
//! grid target is enabled. Pure geometry over mm [`Point`]s — the
//! app builds the candidate list from the active sheet/board.

use serde::{Deserialize, Serialize};

use crate::schematic::Point;

/// Which snap targets are active (Altium `SnappingOptions`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapTargets {
    /// Snap to the regular grid (the pre-C13 behaviour).
    pub grid: bool,
    /// Snap to wire/track segment endpoints.
    pub endpoint: bool,
    /// Snap to segment midpoints.
    pub midpoint: bool,
    /// Snap to component/footprint centres.
    pub center: bool,
}

impl Default for SnapTargets {
    /// Pre-C13 behaviour: grid only.
    fn default() -> Self {
        Self {
            grid: true,
            endpoint: false,
            midpoint: false,
            center: false,
        }
    }
}

impl SnapTargets {
    /// Named presets for the Preferences selector.
    pub const GRID_ONLY: SnapTargets = SnapTargets {
        grid: true,
        endpoint: false,
        midpoint: false,
        center: false,
    };
    pub const GRID_AND_ENDPOINTS: SnapTargets = SnapTargets {
        grid: true,
        endpoint: true,
        midpoint: false,
        center: false,
    };
    pub const ALL_TARGETS: SnapTargets = SnapTargets {
        grid: true,
        endpoint: true,
        midpoint: true,
        center: true,
    };

    /// The preset this set matches exactly (for the selector's
    /// current value), or `None` for a mixed set.
    pub fn preset(self) -> Option<SnapPreset> {
        match self {
            Self::GRID_ONLY => Some(SnapPreset::GridOnly),
            Self::GRID_AND_ENDPOINTS => Some(SnapPreset::GridAndEndpoints),
            Self::ALL_TARGETS => Some(SnapPreset::AllTargets),
            _ => None,
        }
    }
}

/// Named snap presets shown in Preferences ▸ Appearance ▸ Snapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SnapPreset {
    #[default]
    GridOnly,
    GridAndEndpoints,
    AllTargets,
}

impl SnapPreset {
    pub const ALL: &'static [SnapPreset] = &[
        SnapPreset::GridOnly,
        SnapPreset::GridAndEndpoints,
        SnapPreset::AllTargets,
    ];

    pub fn targets(self) -> SnapTargets {
        match self {
            Self::GridOnly => SnapTargets::GRID_ONLY,
            Self::GridAndEndpoints => SnapTargets::GRID_AND_ENDPOINTS,
            Self::AllTargets => SnapTargets::ALL_TARGETS,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GridOnly => "Grid only",
            Self::GridAndEndpoints => "Grid + endpoints",
            Self::AllTargets => "All targets",
        }
    }

    /// Persisted token.
    pub fn token(self) -> &'static str {
        match self {
            Self::GridOnly => "grid_only",
            Self::GridAndEndpoints => "grid_and_endpoints",
            Self::AllTargets => "all_targets",
        }
    }

    pub fn from_token(token: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|p| p.token() == token)
            .unwrap_or_default()
    }
}

impl std::fmt::Display for SnapPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// The scope of object-hotspot snapping (Altium's Snapping layer
/// buttons, cycled with **Shift+E** or via View ▸ Grids ▸ Toggle
/// Object Hotspot Snapping — `pcb/cursor-snap-system.md`).
///
/// The status bar reflects the mode: `(Hotspot Snap)` for the current
/// layer, `(Hotspot Snap (All Layers))` for all layers, nothing for
/// Off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HotspotSnapMode {
    /// Object snapping disabled — the cursor snaps to the grid only.
    Off,
    /// Snap to hotspots on the current routing layer only (Altium's
    /// default: the mode the old `snap_hotspots: true` bool meant).
    #[default]
    CurrentLayer,
    /// Snap to hotspots on any visible layer.
    AllLayers,
}

impl HotspotSnapMode {
    /// Off → Current Layer → All Layers → Off (Altium's cycle order).
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::CurrentLayer,
            Self::CurrentLayer => Self::AllLayers,
            Self::AllLayers => Self::Off,
        }
    }

    /// The status-bar indicator text. Empty string = the status bar
    /// shows nothing about hotspot snapping (Altium's Off mode).
    pub fn status_label(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::CurrentLayer => "Hotspot Snap",
            Self::AllLayers => "Hotspot Snap (All Layers)",
        }
    }

    /// `true` when object snapping attracts the cursor at all — the
    /// legacy `snap_hotspots` bool meaning, kept for the Preferences
    /// checkbox.
    pub fn is_on(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// The on/off round-trip: `Off` toggles to [`Self::CurrentLayer`]
    /// (the legacy default-on), anything else toggles to `Off`.
    pub fn toggled(self) -> Self {
        if self.is_on() {
            Self::Off
        } else {
            Self::CurrentLayer
        }
    }
}

/// What a point snapped to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapKind {
    Grid,
    Endpoint,
    Midpoint,
    Center,
}

/// A geometry point a cursor can snap to, tagged with its kind.
/// Callers build these from the active sheet/board (wire/track
/// endpoints + midpoints, component centres).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapCandidate {
    pub point: Point,
    pub kind: SnapKind,
}

impl SnapCandidate {
    pub fn enabled_by(self, targets: SnapTargets) -> bool {
        match self.kind {
            SnapKind::Grid => targets.grid,
            SnapKind::Endpoint => targets.endpoint,
            SnapKind::Midpoint => targets.midpoint,
            SnapKind::Center => targets.center,
        }
    }
}

/// Resolve a raw cursor point to its snapped point.
///
/// * The nearest enabled geometry candidate within `tolerance_mm`
///   wins (ties keep the first candidate — callers order candidates
///   by preference).
/// * Otherwise, with the grid target enabled and `grid_mm > 0`, the
///   point rounds to the nearest grid intersection.
/// * Otherwise the point passes through unchanged with `None`.
pub fn snap_point(
    raw: Point,
    targets: SnapTargets,
    grid_mm: f64,
    candidates: &[SnapCandidate],
    tolerance_mm: f64,
) -> (Point, Option<SnapKind>) {
    let mut best: Option<(f64, SnapCandidate)> = None;
    for cand in candidates {
        if !cand.enabled_by(targets) {
            continue;
        }
        let d = ((cand.point.x - raw.x).powi(2) + (cand.point.y - raw.y).powi(2)).sqrt();
        if d <= tolerance_mm && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
            best = Some((d, *cand));
        }
    }
    if let Some((_, cand)) = best {
        return (cand.point, Some(cand.kind));
    }
    if targets.grid && grid_mm > 0.0 {
        return (
            Point::new(
                (raw.x / grid_mm).round() * grid_mm,
                (raw.y / grid_mm).round() * grid_mm,
            ),
            Some(SnapKind::Grid),
        );
    }
    (raw, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn grid_snap_rounds_to_intersection() {
        let (snapped, kind) = snap_point(p(1.3, 2.8), SnapTargets::GRID_ONLY, 1.27, &[], 0.5);
        assert_eq!(kind, Some(SnapKind::Grid));
        assert!((snapped.x - 1.27).abs() < 1e-9);
        assert!((snapped.y - 2.54).abs() < 1e-9);
    }

    #[test]
    fn endpoint_within_tolerance_beats_grid() {
        let candidates = [SnapCandidate {
            point: p(5.0, 5.0),
            kind: SnapKind::Endpoint,
        }];
        // Raw point is closest to grid (0,0) corner region but the
        // endpoint at (5,5) is within tolerance of the raw point.
        let (snapped, kind) = snap_point(
            p(4.8, 5.1),
            SnapTargets::GRID_AND_ENDPOINTS,
            1.27,
            &candidates,
            0.5,
        );
        assert_eq!(kind, Some(SnapKind::Endpoint));
        assert_eq!(snapped, p(5.0, 5.0));
    }

    #[test]
    fn disabled_target_kinds_are_ignored() {
        let candidates = [SnapCandidate {
            point: p(5.0, 5.0),
            kind: SnapKind::Endpoint,
        }];
        // Grid-only: the endpoint candidate must not attract.
        let (snapped, kind) =
            snap_point(p(4.8, 5.1), SnapTargets::GRID_ONLY, 1.27, &candidates, 0.5);
        assert_eq!(kind, Some(SnapKind::Grid));
        assert_ne!(snapped, p(5.0, 5.0));
    }

    #[test]
    fn nearest_enabled_candidate_wins() {
        let candidates = [
            SnapCandidate {
                point: p(5.0, 5.0),
                kind: SnapKind::Endpoint,
            },
            SnapCandidate {
                point: p(5.3, 5.0),
                kind: SnapKind::Center,
            },
        ];
        let (snapped, kind) = snap_point(
            p(5.1, 5.0),
            SnapTargets::ALL_TARGETS,
            1.27,
            &candidates,
            0.5,
        );
        assert_eq!(kind, Some(SnapKind::Endpoint), "5.0 is nearer than 5.3");
        assert_eq!(snapped, p(5.0, 5.0));
    }

    #[test]
    fn no_targets_passes_point_through() {
        let off = SnapTargets {
            grid: false,
            endpoint: false,
            midpoint: false,
            center: false,
        };
        let (snapped, kind) = snap_point(p(1.3, 2.8), off, 1.27, &[], 0.5);
        assert_eq!(kind, None);
        assert_eq!(snapped, p(1.3, 2.8));
    }

    #[test]
    fn preset_tokens_roundtrip() {
        for preset in SnapPreset::ALL {
            assert_eq!(SnapPreset::from_token(preset.token()), *preset);
            assert_eq!(preset.targets().preset(), Some(*preset));
        }
        assert_eq!(SnapPreset::from_token("bogus"), SnapPreset::GridOnly);
    }
}
