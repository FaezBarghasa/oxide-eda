//! Panel docking system — wraps PaneGrid regions with tabbed panels.
//!
//! Oxide has 3 dock regions (left, right, bottom) plus a center canvas.
//! Each region can hold multiple panels as tabs.

mod placement;
mod state;
pub mod switcher_shell;
mod types;
mod view;

pub use state::DockPreset;
pub use types::{DockArea, DockMessage, FloatingPanel, PanelPosition, PanelSite};
