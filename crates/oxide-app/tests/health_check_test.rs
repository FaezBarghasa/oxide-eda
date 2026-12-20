//! Board Insight / Health Check section (H2H-PLAN F5): the Properties
//! panel's PCB branch carries the live verdict + re-run control
//! (Altium `Pnl_Properties_Board_HCM_RunCheck` counterpart).
//!
//! Gates:
//! 1. The section mounts with the PASS verdict + Run Check control
//!    (widget-tree) on a clean board.
//! 2. `RunHealthCheck` re-runs both engines and leaves the DRC
//!    verdict state coherent (the re-entrant handlers are the single
//!    mutation sites).

use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};
use oxide_types::pcb::PcbBoard;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

#[test]
fn test_health_check_section_mounts_and_reruns() {
    let board = PcbBoard::default();
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("health_check.snxpcb"),
        title: "health_check.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));

    // 1. The section mounts with the live verdict + control.
    let mut ui = iced_test::simulator(panels::view_panel(
        PanelKind::Properties,
        &app.document_state.panel_ctx,
    ));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = ui.snapshot(&theme);
    assert!(
        ui.find("Health Check").is_ok(),
        "the Properties panel must mount the Health Check section"
    );
    assert!(
        ui.find("Run Check").is_ok(),
        "the Health Check section must mount its re-run control"
    );
    assert!(
        ui.find("PASS — 0 DRC violations").is_ok(),
        "a clean board must show the PASS verdict, got tree without it"
    );
    drop(ui); // release the panel_ctx borrow before the re-entrant update

    // 2. RunHealthCheck re-runs both engines; the DRC verdict state
    //    stays coherent (the board has no violations → PASS again).
    drop(app.update(Message::Dock(DockMessage::Panel(PanelMsg::RunHealthCheck))));
    assert!(
        app.document_state.panel_ctx.drc_violations.is_empty(),
        "RunHealthCheck on a clean board leaves zero DRC violations"
    );
}
