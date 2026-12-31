//! Pure headless-testable Altium Designer 26 interactive routing session state
//! machine (Round 18, Phase 2). Zero `iced` dependency.
//!
//! Covers:
//! - Routing mode cycle (`Shift+R`): `Ignore` → `Walkaround` → `Push` → `Hug`
//! - Corner style cycle (`Shift+Space`): `Miter45` (default) → `Arc45` → `Ortho90` → `Arc90` → `AnyAngle`
//! - Gloss effort cycle (`Ctrl+Shift+G`): `Off` → `Weak` → `Strong`
//! - Auto-remove loops (`Shift+D`), Length gauge (`Shift+G`), Unit toggle (`Q`), Measure (`Ctrl+M`)
//! - Segment unwind (`Backspace`), Layer swap + auto-via (`*` / `Shift+Ctrl+Wheel`)

/// Altium `Shift+R` interactive routing conflict-resolution mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RoutingMode {
    Ignore,
    #[default]
    Walkaround,
    Push,
    Hug,
}

impl RoutingMode {
    pub fn next(self) -> Self {
        match self {
            Self::Ignore => Self::Walkaround,
            Self::Walkaround => Self::Push,
            Self::Push => Self::Hug,
            Self::Hug => Self::Ignore,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ignore => "Ignore Obstacles",
            Self::Walkaround => "Walkaround Obstacles",
            Self::Push => "Push Obstacles",
            Self::Hug => "Hug and Push",
        }
    }
}

/// Altium `Shift+Space` track corner style (default `Miter45`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CornerStyle {
    #[default]
    Miter45,
    Arc45,
    Ortho90,
    Arc90,
    AnyAngle,
}

impl CornerStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Miter45 => Self::Arc45,
            Self::Arc45 => Self::Ortho90,
            Self::Ortho90 => Self::Arc90,
            Self::Arc90 => Self::AnyAngle,
            Self::AnyAngle => Self::Miter45,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Miter45 => "45° Miter",
            Self::Arc45 => "45° Arc",
            Self::Ortho90 => "90°",
            Self::Arc90 => "90° Arc",
            Self::AnyAngle => "Any Angle",
        }
    }
}

/// Altium `Ctrl+Shift+G` gloss effort level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlossEffort {
    Off,
    Weak,
    #[default]
    Strong,
}

impl GlossEffort {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Weak,
            Self::Weak => Self::Strong,
            Self::Strong => Self::Off,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Weak => "Weak",
            Self::Strong => "Strong",
        }
    }
}

/// Display unit toggle (`Q`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayUnit {
    #[default]
    Mm,
    Mil,
}

impl DisplayUnit {
    pub fn toggle(self) -> Self {
        match self {
            Self::Mm => Self::Mil,
            Self::Mil => Self::Mm,
        }
    }

    pub fn format_len(self, mm: f64) -> String {
        match self {
            Self::Mm => format!("{mm:.3}mm"),
            Self::Mil => format!("{:.2}mil", mm / 0.0254),
        }
    }
}

/// Live committed segment within an active interactive routing pass.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteStep {
    pub p0: [f64; 2],
    pub p1: [f64; 2],
    pub layer: String,
    pub via_inserted: bool,
}

/// Full Altium AD26 interactive routing session state.
#[derive(Debug, Clone)]
pub struct RoutingSession {
    pub mode: RoutingMode,
    pub corner_style: CornerStyle,
    pub gloss_effort: GlossEffort,
    pub auto_remove_loops: bool,
    pub show_length_gauge: bool,
    pub display_unit: DisplayUnit,
    pub measure_active: bool,
    pub active_layer: String,
    pub layers: Vec<String>,
    pub steps: Vec<RouteStep>,
    pub cursor_anchor: Option<[f64; 2]>,
}

impl Default for RoutingSession {
    fn default() -> Self {
        Self {
            mode: RoutingMode::default(),
            corner_style: CornerStyle::default(),
            gloss_effort: GlossEffort::default(),
            auto_remove_loops: true,
            show_length_gauge: false,
            display_unit: DisplayUnit::Mm,
            measure_active: false,
            active_layer: "F.Cu".into(),
            layers: vec!["F.Cu".into(), "B.Cu".into()],
            steps: Vec::new(),
            cursor_anchor: None,
        }
    }
}

impl RoutingSession {
    pub fn cycle_mode(&mut self) -> RoutingMode {
        self.mode = self.mode.next();
        self.mode
    }

    pub fn cycle_corner_style(&mut self) -> CornerStyle {
        self.corner_style = self.corner_style.next();
        self.corner_style
    }

    pub fn cycle_gloss_effort(&mut self) -> GlossEffort {
        self.gloss_effort = self.gloss_effort.next();
        self.gloss_effort
    }

    pub fn toggle_auto_remove_loops(&mut self) -> bool {
        self.auto_remove_loops = !self.auto_remove_loops;
        self.auto_remove_loops
    }

    pub fn toggle_length_gauge(&mut self) -> bool {
        self.show_length_gauge = !self.show_length_gauge;
        self.show_length_gauge
    }

    pub fn toggle_unit(&mut self) -> DisplayUnit {
        self.display_unit = self.display_unit.toggle();
        self.display_unit
    }

    pub fn toggle_measure(&mut self) -> bool {
        self.measure_active = !self.measure_active;
        self.measure_active
    }

    /// Commit a routed segment from `cursor_anchor` to `pt`.
    pub fn push_point(&mut self, pt: [f64; 2]) {
        if let Some(prev) = self.cursor_anchor {
            let dx = pt[0] - prev[0];
            let dy = pt[1] - prev[1];
            if dx * dx + dy * dy > 1e-9 {
                self.steps.push(RouteStep {
                    p0: prev,
                    p1: pt,
                    layer: self.active_layer.clone(),
                    via_inserted: false,
                });
                if self.auto_remove_loops {
                    self.prune_exact_backtrack_loop();
                }
            }
        }
        self.cursor_anchor = Some(pt);
    }

    /// Altium `Backspace`: unwind the most recent segment without cancelling the session.
    pub fn pop_last_segment(&mut self) -> Option<RouteStep> {
        let popped = self.steps.pop()?;
        self.cursor_anchor = Some(popped.p0);
        Some(popped)
    }

    /// Altium `*` / `Shift+Ctrl+Wheel`: cycle to the next signal layer and mark a via.
    pub fn swap_layer_with_via(&mut self) -> Option<String> {
        if self.layers.len() < 2 {
            return None;
        }
        let cur = self
            .layers
            .iter()
            .position(|l| l == &self.active_layer)
            .unwrap_or(0);
        let next_idx = (cur + 1) % self.layers.len();
        self.active_layer = self.layers[next_idx].clone();
        if let Some(last) = self.steps.last_mut() {
            last.via_inserted = true;
        }
        Some(self.active_layer.clone())
    }

    /// Total committed routed length in mm.
    pub fn total_length_mm(&self) -> f64 {
        self.steps
            .iter()
            .map(|s| ((s.p1[0] - s.p0[0]).powi(2) + (s.p1[1] - s.p0[1]).powi(2)).sqrt())
            .sum()
    }

    /// Compact status label for the floating Altium HUD readout.
    pub fn hud_mode_summary(&self) -> String {
        format!(
            "[{}] [{}] Gloss:{}",
            self.mode.label(),
            self.corner_style.label(),
            self.gloss_effort.label()
        )
    }

    fn prune_exact_backtrack_loop(&mut self) {
        if self.steps.len() >= 2 {
            let n = self.steps.len();
            let a = &self.steps[n - 2];
            let b = &self.steps[n - 1];
            if a.layer == b.layer
                && (a.p0[0] - b.p1[0]).abs() < 1e-6
                && (a.p0[1] - b.p1[1]).abs() < 1e-6
            {
                self.steps.pop();
                self.steps.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_modes_corners_gloss_and_units() {
        let mut s = RoutingSession::default();
        assert_eq!(s.corner_style, CornerStyle::Miter45);
        assert_eq!(s.cycle_corner_style(), CornerStyle::Arc45);
        assert_eq!(s.cycle_corner_style(), CornerStyle::Ortho90);
        assert_eq!(s.cycle_corner_style(), CornerStyle::Arc90);
        assert_eq!(s.cycle_corner_style(), CornerStyle::AnyAngle);
        assert_eq!(s.cycle_corner_style(), CornerStyle::Miter45);

        assert_eq!(s.mode, RoutingMode::Walkaround);
        assert_eq!(s.cycle_mode(), RoutingMode::Push);
        assert_eq!(s.cycle_mode(), RoutingMode::Hug);
        assert_eq!(s.cycle_mode(), RoutingMode::Ignore);
        assert_eq!(s.cycle_mode(), RoutingMode::Walkaround);

        assert_eq!(s.cycle_gloss_effort(), GlossEffort::Off);
        assert_eq!(s.cycle_gloss_effort(), GlossEffort::Weak);
        assert_eq!(s.cycle_gloss_effort(), GlossEffort::Strong);

        assert_eq!(s.toggle_unit(), DisplayUnit::Mil);
        assert_eq!(s.display_unit.format_len(2.54), "100.00mil");
    }

    #[test]
    fn backspace_unwind_via_swap_and_loop_pruning() {
        let mut s = RoutingSession::default();
        s.push_point([0.0, 0.0]);
        s.push_point([10.0, 0.0]);
        s.push_point([10.0, 5.0]);
        assert_eq!(s.steps.len(), 2);
        assert!((s.total_length_mm() - 15.0).abs() < 1e-9);

        let next = s.swap_layer_with_via();
        assert_eq!(next.as_deref(), Some("B.Cu"));
        assert!(s.steps.last().unwrap().via_inserted);

        let popped = s.pop_last_segment().expect("pop last segment");
        assert_eq!(popped.p1, [10.0, 5.0]);
        assert_eq!(s.cursor_anchor, Some([10.0, 0.0]));

        // Backtrack on same layer auto-prunes the redundant loop.
        s.active_layer = "F.Cu".into();
        s.push_point([0.0, 0.0]);
        assert!(s.steps.is_empty());
    }
}
