//! Phase 3 Core Canvas Surfaces (S3.2 sticky Active Bar, S3.3 Layer Sets,
//! S3.4 View Configuration / 3-state Single Layer Mode, S3.5 Board Insight HUD
//! & Insight Lens, S3.6 `1`/`2`/`3` Layout Mode Switching).

/// Contextual Active Bar group with sticky last-used tool memory (S3.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveBarSlot {
    pub group_id: &'static str,
    pub active_tool: &'static str,
    pub tools: &'static [&'static str],
}

impl ActiveBarSlot {
    /// Selects a tool in this slot and keeps it sticky for subsequent clicks.
    pub fn select_tool(&mut self, tool: &'static str) -> bool {
        if self.tools.contains(&tool) {
            self.active_tool = tool;
            true
        } else {
            false
        }
    }
}

/// Built-in PCB Layer Sets (`LS` popup) (S3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerSetKind {
    AllLayers,
    SignalLayers,
    PlaneLayers,
    NonSignal,
    Mechanical,
}

/// Returns the default visibility bitmask (layers 0..32) for a built-in layer set.
pub fn layer_set_mask(kind: LayerSetKind) -> u32 {
    match kind {
        LayerSetKind::AllLayers => u32::MAX,
        LayerSetKind::SignalLayers => 0b0000_0000_0000_0000_0000_0000_0011_1111,
        LayerSetKind::PlaneLayers => 0b0000_0000_0000_0000_0000_0011_1100_0000,
        LayerSetKind::NonSignal => 0b0000_0000_0000_0000_1111_1100_0000_0000,
        LayerSetKind::Mechanical => 0b0000_0000_1111_1111_0000_0000_0000_0000,
    }
}

/// 3-state Single Layer Mode cycled via `Shift+S` (S3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SingleLayerMode {
    #[default]
    Normal,
    Grayscale,
    Hide,
}

impl SingleLayerMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Normal => Self::Grayscale,
            Self::Grayscale => Self::Hide,
            Self::Hide => Self::Normal,
        }
    }
}

/// View Configuration panel tabs (`L` and `Ctrl+D`) (S3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewConfigTab {
    #[default]
    LayersAndColors,
    ViewOptions,
}

/// View Configuration state supporting `Ctrl+Click` permanent-eye lock (S3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewConfigState {
    pub tab: ViewConfigTab,
    pub single_layer_mode: SingleLayerMode,
    pub view_from_bottom: bool,
    pub visible_mask: u32,
    pub locked_visible_mask: u32,
}

impl Default for ViewConfigState {
    fn default() -> Self {
        Self {
            tab: ViewConfigTab::LayersAndColors,
            single_layer_mode: SingleLayerMode::Normal,
            view_from_bottom: false,
            visible_mask: u32::MAX,
            locked_visible_mask: 0,
        }
    }
}

impl ViewConfigState {
    /// Applies a layer eye toggle; `ctrl_click` locks the layer permanently visible in SLM.
    pub fn toggle_layer_eye(&mut self, layer_bit: u32, ctrl_click: bool) {
        let bit = 1u32 << (layer_bit % 32);
        if ctrl_click {
            self.locked_visible_mask ^= bit;
            if self.locked_visible_mask & bit != 0 {
                self.visible_mask |= bit;
            }
        } else {
            self.visible_mask ^= bit;
        }
    }

    /// Computes effective visible mask for the active layer in the current SLM mode.
    pub fn effective_mask(&self, active_layer: u32) -> u32 {
        let active_bit = 1u32 << (active_layer % 32);
        match self.single_layer_mode {
            SingleLayerMode::Normal => self.visible_mask | self.locked_visible_mask,
            SingleLayerMode::Grayscale => self.visible_mask | self.locked_visible_mask,
            SingleLayerMode::Hide => active_bit | self.locked_visible_mask,
        }
    }
}

/// Board Insight HUD & Lens state (`Shift+H`, `Shift+G`, `Shift+M`) (S3.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardInsightHud {
    pub visible: bool,
    pub anchored: bool,
    pub delta_origin_nm: (i64, i64),
    pub lens_enabled: bool,
    pub lens_zoom: f32,
    pub lens_slm_only: bool,
}

impl Default for BoardInsightHud {
    fn default() -> Self {
        Self {
            visible: true,
            anchored: false,
            delta_origin_nm: (0, 0),
            lens_enabled: false,
            lens_zoom: 2.0,
            lens_slm_only: false,
        }
    }
}

impl BoardInsightHud {
    pub fn delta_nm(&self, cursor_nm: (i64, i64)) -> (i64, i64) {
        (
            cursor_nm.0.saturating_sub(self.delta_origin_nm.0),
            cursor_nm.1.saturating_sub(self.delta_origin_nm.1),
        )
    }

    pub fn set_lens_zoom(&mut self, zoom: f32) {
        self.lens_zoom = zoom.clamp(2.0, 10.0);
    }
}

/// Seamless `1` / `2` / `3` layout mode inside one unified viewport (S3.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayoutMode {
    BoardPlanning1,
    #[default]
    Layout2D,
    Layout3D,
}

/// 3D view preset actions (`0`, `9`, `Shift+Z`, `Num5`) (S3.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View3DState {
    TopFlat,
    Tilted90,
    FreeOrbit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportModeState {
    pub mode: LayoutMode,
    pub view_3d: View3DState,
    pub show_3d_bodies: bool,
    pub rigid_flex_folded: bool,
}

impl Default for ViewportModeState {
    fn default() -> Self {
        Self {
            mode: LayoutMode::Layout2D,
            view_3d: View3DState::TopFlat,
            show_3d_bodies: true,
            rigid_flex_folded: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_bar_sticky_tool_selection() {
        let mut slot = ActiveBarSlot {
            group_id: "route",
            active_tool: "route.single",
            tools: &["route.single", "route.diff_pair", "route.multi"],
        };
        assert!(slot.select_tool("route.diff_pair"));
        assert_eq!(slot.active_tool, "route.diff_pair");
        assert!(!slot.select_tool("unknown.tool"));
        assert_eq!(slot.active_tool, "route.diff_pair");
    }

    #[test]
    fn slm_cycle_and_ctrl_click_eye_lock() {
        let mut vc = ViewConfigState::default();
        vc.toggle_layer_eye(5, true); // lock layer 5 permanently visible
        vc.single_layer_mode = SingleLayerMode::Normal.cycle().cycle(); // Hide
        assert_eq!(vc.single_layer_mode, SingleLayerMode::Hide);
        let mask = vc.effective_mask(0);
        assert_ne!(mask & (1 << 0), 0);
        assert_ne!(mask & (1 << 5), 0);
        assert_eq!(mask & (1 << 2), 0);
    }

    #[test]
    fn board_insight_delta_and_lens_clamp() {
        let mut hud = BoardInsightHud {
            delta_origin_nm: (1_000_000, -500_000),
            ..BoardInsightHud::default()
        };
        assert_eq!(hud.delta_nm((2_500_000, 500_000)), (1_500_000, 1_000_000));
        hud.set_lens_zoom(25.0);
        assert_eq!(hud.lens_zoom, 10.0);
        hud.set_lens_zoom(0.5);
        assert_eq!(hud.lens_zoom, 2.0);
    }
}
