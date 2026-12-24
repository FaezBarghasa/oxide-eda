//! Phase 1 Switcher Shell primitives (S1.2 9-zone layout, S1.3 4-mode docking,
//! S1.6 first-run switcher profile & gesture sandbox).

/// The 9 canonical layout zones of the Oxide EDA switcher shell (S1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShellZone {
    QuickAccessBar,
    ContextualMenuBar,
    DocumentTabs,
    LeftDock,
    TopCenterActiveBar,
    RightDock,
    Canvas,
    BottomDock,
    StatusBar,
}

/// All 9 shell zones in deterministic render order.
pub const NINE_ZONES: [ShellZone; 9] = [
    ShellZone::QuickAccessBar,
    ShellZone::ContextualMenuBar,
    ShellZone::DocumentTabs,
    ShellZone::LeftDock,
    ShellZone::TopCenterActiveBar,
    ShellZone::RightDock,
    ShellZone::Canvas,
    ShellZone::BottomDock,
    ShellZone::StatusBar,
];

/// Document tab metadata with dirty marker formatting (S1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentTab {
    pub id: String,
    pub title: String,
    pub dirty: bool,
}

impl DocumentTab {
    pub fn display_title(&self) -> String {
        if self.dirty {
            format!("{}*", self.title)
        } else {
            self.title.clone()
        }
    }
}

/// 4-mode panel docking behavior (S1.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DockMode {
    /// Pinned vertically to a dock edge.
    Docked,
    /// Pinned horizontally as a slim rail tab; slides out on hover/click.
    PopOut { expanded: bool },
    /// Undocked floating panel with proximity-aware opacity.
    Floating { opacity: f32, visible: bool },
    /// Tabbed or fractal-split inside a shared dock container.
    TabbedSplit { tab_index: usize },
}

/// Default proximity/routing fade opacity for floating panels (S1.3).
pub const FLOATING_FADE_OPACITY: f32 = 0.25;

impl DockMode {
    /// Updates floating panel opacity when the cursor approaches or during active routing.
    pub fn with_proximity_fade(self, near_or_routing: bool) -> Self {
        match self {
            Self::Floating { visible, .. } => Self::Floating {
                opacity: if near_or_routing {
                    FLOATING_FADE_OPACITY
                } else {
                    1.0
                },
                visible,
            },
            other => other,
        }
    }

    /// Toggles floating panel visibility (`F4`).
    pub fn toggle_floating_visibility(self) -> Self {
        match self {
            Self::Floating { opacity, visible } => Self::Floating {
                opacity,
                visible: !visible,
            },
            other => other,
        }
    }
}

/// First-run keymap & UX profile selector (S1.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitcherProfile {
    #[default]
    AltiumFamiliar,
    KiCadFamiliar,
    OxideNative,
}

/// 60-second onboarding gesture sandbox items (S1.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SandboxGesture {
    RightDragPan,
    CtrlWheelZoom,
    BoxSelectLeftToRight,
    BoxSelectRightToLeft,
    TabPauseEdit,
}

/// Tracks completion of the optional 60-second gesture sandbox.
#[derive(Debug, Clone, Default)]
pub struct GestureSandbox {
    pub profile: SwitcherProfile,
    pub skipped: bool,
    pub completed: [bool; 5],
}

impl GestureSandbox {
    fn index(gesture: SandboxGesture) -> usize {
        match gesture {
            SandboxGesture::RightDragPan => 0,
            SandboxGesture::CtrlWheelZoom => 1,
            SandboxGesture::BoxSelectLeftToRight => 2,
            SandboxGesture::BoxSelectRightToLeft => 3,
            SandboxGesture::TabPauseEdit => 4,
        }
    }

    pub fn mark_done(&mut self, gesture: SandboxGesture) {
        self.completed[Self::index(gesture)] = true;
    }

    pub fn is_complete(&self) -> bool {
        self.skipped || self.completed.iter().all(|&done| done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_zones_are_complete_and_unique() {
        assert_eq!(NINE_ZONES.len(), 9);
        assert_eq!(NINE_ZONES[0], ShellZone::QuickAccessBar);
        assert_eq!(NINE_ZONES[8], ShellZone::StatusBar);
    }

    #[test]
    fn document_tab_dirty_marker() {
        let clean = DocumentTab {
            id: "1".into(),
            title: "Main.PcbDoc".into(),
            dirty: false,
        };
        let dirty = DocumentTab {
            dirty: true,
            ..clean.clone()
        };
        assert_eq!(clean.display_title(), "Main.PcbDoc");
        assert_eq!(dirty.display_title(), "Main.PcbDoc*");
    }

    #[test]
    fn floating_panel_proximity_fade_and_f4_toggle() {
        let mode = DockMode::Floating {
            opacity: 1.0,
            visible: true,
        };
        let faded = mode.with_proximity_fade(true);
        assert_eq!(
            faded,
            DockMode::Floating {
                opacity: FLOATING_FADE_OPACITY,
                visible: true,
            }
        );
        let hidden = faded.toggle_floating_visibility();
        assert_eq!(
            hidden,
            DockMode::Floating {
                opacity: FLOATING_FADE_OPACITY,
                visible: false,
            }
        );
    }

    #[test]
    fn gesture_sandbox_completion_and_skip() {
        let mut sb = GestureSandbox::default();
        assert_eq!(sb.profile, SwitcherProfile::AltiumFamiliar);
        assert!(!sb.is_complete());
        for g in [
            SandboxGesture::RightDragPan,
            SandboxGesture::CtrlWheelZoom,
            SandboxGesture::BoxSelectLeftToRight,
            SandboxGesture::BoxSelectRightToLeft,
            SandboxGesture::TabPauseEdit,
        ] {
            sb.mark_done(g);
        }
        assert!(sb.is_complete());

        let skipped = GestureSandbox {
            skipped: true,
            ..GestureSandbox::default()
        };
        assert!(skipped.is_complete());
    }
}
