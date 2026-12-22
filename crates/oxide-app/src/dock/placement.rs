//! Default dock placement — one home region per panel kind.

use super::types::PanelPosition;
use crate::panels::PanelKind;

impl PanelPosition {
    /// The region `kind` opens into when it is not already on screen.
    ///
    /// Every "open panel X" gesture routes through here — the View
    /// menu, the status-bar panel list, an ERC run surfacing its
    /// results, TAB during placement surfacing Properties, re-docking
    /// a floating panel, closing a detached panel window. Before #641
    /// each of those picked its own region, so the same kind could be
    /// docked in all three at once: Signal booted Left, the View menu
    /// added a second one Bottom, and the panel list a third Right.
    ///
    /// The values match the first-run layout seeded in
    /// `app/bootstrap/new.rs` for the kinds it seeds. Kinds reachable
    /// only from the panel list default to `Right`, which is where
    /// that list used to send everything.
    pub fn default_for(kind: PanelKind) -> Self {
        match kind {
            PanelKind::Projects
            | PanelKind::Components
            | PanelKind::Library
            | PanelKind::Signal => PanelPosition::Left,
            PanelKind::Erc
            | PanelKind::Waveform
            | PanelKind::Telecom
            | PanelKind::McuConsole
            | PanelKind::SimulationDashboard
            // Phase 5.1 — Altium docks Messages at the bottom of the
            // design space (DesignSpace_ADD.webp), not the right.
            | PanelKind::Messages => PanelPosition::Bottom,
            PanelKind::Harness => PanelPosition::Right,
            PanelKind::Repl => PanelPosition::Bottom,
            PanelKind::Navigator
            | PanelKind::QuickNav
            | PanelKind::Properties
            | PanelKind::Filter
            | PanelKind::SchFilter
            | PanelKind::SchList
            | PanelKind::Drc
            | PanelKind::LayerStack
            | PanelKind::ViewConfig
            | PanelKind::NetClasses
            | PanelKind::Variants
            | PanelKind::OutputJobs
            | PanelKind::BomStudio
            | PanelKind::Favorites
            | PanelKind::Snippets
            | PanelKind::Todo
            | PanelKind::Wiki
            | PanelKind::SchLibrary
            | PanelKind::FootprintLibrary
            | PanelKind::Copilot
            | PanelKind::AiDiff
            | PanelKind::History
            // S2/S3/S4 — AD docks the PCB panel, the undo surface, the
            // multi-board system and the testpoint manager on the right
            // of the design space.
            | PanelKind::Pcb
            | PanelKind::UndoList
            | PanelKind::MultiBoard
            | PanelKind::TestpointManager => PanelPosition::Right,
        }
    }
}
