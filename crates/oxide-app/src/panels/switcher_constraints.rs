//! Phase 5 Switcher Constraint Manager v2 & Interactive Routing HUD (S5.2, S5.3).

/// Unified Constraint Manager v2 document tabs (S5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConstraintManagerTab {
    #[default]
    Clearances,
    Physical,
    Electrical,
}

/// Interactive routing corner style cycled via `Shift+Space` (S5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RouteCornerStyle {
    #[default]
    Mitered45,
    Rounded45,
    Orthogonal90,
    Rounded90,
    AnyAngle,
}

impl RouteCornerStyle {
    pub fn cycle(self) -> Self {
        match self {
            Self::Mitered45 => Self::Rounded45,
            Self::Rounded45 => Self::Orthogonal90,
            Self::Orthogonal90 => Self::Rounded90,
            Self::Rounded90 => Self::AnyAngle,
            Self::AnyAngle => Self::Mitered45,
        }
    }
}

/// Interactive routing conflict mode cycled via `Shift+R` (S5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RouteConflictMode {
    #[default]
    Push,
    Walkaround,
    HugAndPush,
    Stop,
    Ignore,
}

impl RouteConflictMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Push => Self::Walkaround,
            Self::Walkaround => Self::HugAndPush,
            Self::HugAndPush => Self::Stop,
            Self::Stop => Self::Ignore,
            Self::Ignore => Self::Push,
        }
    }
}

/// Live interactive routing HUD chip state (S5.3).
#[derive(Debug, Clone, PartialEq)]
pub struct RoutingHudChips {
    pub width_nm: i64,
    pub via_drill_nm: i64,
    pub layer_name: String,
    pub mode: RouteConflictMode,
    pub corner: RouteCornerStyle,
    pub length_mm: f64,
    pub delay_ps: f64,
    pub impedance_ohm: Option<f64>,
}

impl Default for RoutingHudChips {
    fn default() -> Self {
        Self {
            width_nm: 150_000,
            via_drill_nm: 300_000,
            layer_name: "Top Layer".into(),
            mode: RouteConflictMode::Push,
            corner: RouteCornerStyle::Mitered45,
            length_mm: 0.0,
            delay_ps: 0.0,
            impedance_ohm: Some(50.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_modes_and_corners_cycle() {
        assert_eq!(
            RouteConflictMode::Push
                .cycle()
                .cycle()
                .cycle()
                .cycle()
                .cycle(),
            RouteConflictMode::Push
        );
        assert_eq!(
            RouteCornerStyle::Mitered45
                .cycle()
                .cycle()
                .cycle()
                .cycle()
                .cycle(),
            RouteCornerStyle::Mitered45
        );
    }

    #[test]
    fn constraint_manager_default_tab_is_clearances() {
        assert_eq!(
            ConstraintManagerTab::default(),
            ConstraintManagerTab::Clearances
        );
        let hud = RoutingHudChips::default();
        assert_eq!(hud.width_nm, 150_000);
        assert_eq!(hud.impedance_ohm, Some(50.0));
    }
}
