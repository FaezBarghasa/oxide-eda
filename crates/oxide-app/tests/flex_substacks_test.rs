//! Flex substacks / fabrication notes GUI wiring (H2H-PLAN B3).
//!
//! OrCAD's `Manage Bends` consolidates bend management into one
//! command; the Oxide surface for its data is the Layer Stackup
//! Manager panel: rigid-flex substacks (layer groups that flex
//! together, with IPC-2223 bend parameters) and fab-facing flex
//! notes must render from the active board through `PanelContext`.
//! The catalog command `manage_bends` pins the consolidated entry
//! (keymap golden ratchet 199 → 200).

use iced_test::simulator;
use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::panels::{self, PanelKind};
use oxide_types::pcb::{FlexSubstack, PcbBoard};

#[test]
fn flex_substacks_and_notes_render_in_the_layer_stack_panel() {
    let mut board = PcbBoard::default();
    board.flex_substacks.push(FlexSubstack {
        name: "Hinge A".to_string(),
        layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
        min_bend_radius_mm: 1.2,
        is_dynamic: true,
    });
    board
        .flex_notes
        .push("Adhesive tail required at bend root".to_string());

    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("flex_hinge.snxpcb"),
        title: "flex_hinge.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));

    // The panel ctx syncs during update (same contract as the Burn
    // NetClasses panel test) — the substacks must be carried.
    assert!(
        !app.document_state.panel_ctx.flex_substacks.is_empty(),
        "opening a flex board must carry its substacks into PanelContext"
    );

    let mut ui = simulator(panels::view_panel(
        PanelKind::LayerStack,
        &app.document_state.panel_ctx,
    ));
    assert!(
        ui.find("Flex substack: Hinge A").is_ok(),
        "the Flex Substacks section must render the substack name"
    );
    assert!(
        ui.find("2 layer(s)").is_ok(),
        "the substack row must show its layer count"
    );
    assert!(
        ui.find("R ≥ 1.2 mm (dynamic)").is_ok(),
        "the substack row must show its IPC-2223 bend radius + mode"
    );
    assert!(
        ui.find("Fab note: Adhesive tail required at bend root")
            .is_ok(),
        "flex fabrication notes must render in the panel"
    );
}

#[test]
fn empty_flex_state_renders_no_substack_section() {
    let (app, _) = Oxide::new();
    let mut ui = simulator(panels::view_panel(
        PanelKind::LayerStack,
        &app.document_state.panel_ctx,
    ));
    assert!(
        ui.find("Flex substack:").is_err(),
        "a board without substacks must not render the section"
    );
}
