//! Harness Designer (H2H-PLAN F1) widget-tree + behaviour gates.
//!
//! Gates:
//! 1. The panel mounts the designer surface — header, summary line,
//!    draft inputs, Add button, empty-state copy (widget-tree).
//! 2. The draft → Add → toggle → Remove flow mutates the design at
//!    the single update site and clears drafts on commit.
//! 3. Bad gauge strings report honestly (never silently dropped).

use oxide_app::app::{Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

#[test]
fn test_harness_panel_mounts_designer_rows() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(panels::view_panel(
        PanelKind::Harness,
        &app.document_state.panel_ctx,
    ));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree

    assert!(
        sim.find("HARNESS DESIGNER").is_ok(),
        "the panel must mount the designer header (section titles \
         render uppercased by `section_title`)"
    );
    assert!(
        sim.find("Add Entry").is_ok(),
        "the panel must mount the draft commit button"
    );
    assert!(
        sim.find("0 entries · 0 twisted · 0 shielded").is_ok(),
        "the summary line must render real counts (zero state)"
    );
    assert!(
        sim.find("No harness entries — draft one above (Altium harness parity).")
            .is_ok(),
        "the empty design must show honest empty-state copy"
    );
}

#[test]
fn test_draft_add_toggle_remove_flow() {
    let (mut app, _) = Oxide::new();

    // Empty draft: Add reports the missing fields, adds nothing.
    dispatch(&mut app, PanelMsg::AddHarnessEntry);
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .status_message
            .contains("required"),
        "empty draft must report required fields, got: {}",
        app.document_state.panel_ctx.harness_state.status_message
    );
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .design
            .entries
            .is_empty()
    );

    // Draft a CAN entry.
    dispatch(
        &mut app,
        PanelMsg::SetHarnessDraftConnector("J1".to_string()),
    );
    dispatch(
        &mut app,
        PanelMsg::SetHarnessDraftSignal("CAN_H".to_string()),
    );
    dispatch(&mut app, PanelMsg::SetHarnessDraftGauge("0.35".to_string()));
    dispatch(&mut app, PanelMsg::AddHarnessEntry);

    let state = &app.document_state.panel_ctx.harness_state;
    assert_eq!(state.design.entries.len(), 1, "the entry must commit");
    assert_eq!(state.design.entries[0].connector, "J1");
    assert_eq!(state.design.entries[0].signal, "CAN_H");
    assert!((state.design.entries[0].wire_gauge_mm2 - 0.35).abs() < 1e-12);
    assert!(
        state.draft_connector.is_empty()
            && state.draft_signal.is_empty()
            && state.draft_gauge.is_empty(),
        "drafts clear on commit"
    );

    // Toggle flags.
    dispatch(&mut app, PanelMsg::ToggleHarnessTwist(0));
    dispatch(&mut app, PanelMsg::ToggleHarnessShield(0));
    assert!(app.document_state.panel_ctx.harness_state.design.entries[0].twist_pair);
    assert!(app.document_state.panel_ctx.harness_state.design.entries[0].shielded);

    // Remove.
    dispatch(&mut app, PanelMsg::RemoveHarnessEntry(0));
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .design
            .entries
            .is_empty()
    );
    // Out-of-range index is a no-op, never a panic.
    dispatch(&mut app, PanelMsg::RemoveHarnessEntry(7));
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .design
            .entries
            .is_empty()
    );
}

#[test]
fn test_bad_gauge_reports_honestly() {
    let (mut app, _) = Oxide::new();
    dispatch(
        &mut app,
        PanelMsg::SetHarnessDraftConnector("J1".to_string()),
    );
    dispatch(&mut app, PanelMsg::SetHarnessDraftSignal("PWR".to_string()));

    dispatch(&mut app, PanelMsg::SetHarnessDraftGauge("abc".to_string()));
    dispatch(&mut app, PanelMsg::AddHarnessEntry);
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .status_message
            .contains("not a SPICE value"),
        "unparseable gauge must report, got: {}",
        app.document_state.panel_ctx.harness_state.status_message
    );

    dispatch(&mut app, PanelMsg::SetHarnessDraftGauge("0".to_string()));
    dispatch(&mut app, PanelMsg::AddHarnessEntry);
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .status_message
            .contains("> 0"),
        "zero gauge must report, got: {}",
        app.document_state.panel_ctx.harness_state.status_message
    );
    assert!(
        app.document_state
            .panel_ctx
            .harness_state
            .design
            .entries
            .is_empty()
    );

    // A SPICE-suffixed gauge parses (k convention).
    dispatch(&mut app, PanelMsg::SetHarnessDraftGauge("10k".to_string()));
    dispatch(&mut app, PanelMsg::AddHarnessEntry);
    assert_eq!(
        app.document_state
            .panel_ctx
            .harness_state
            .design
            .entries
            .len(),
        1,
        "SPICE-value gauge must commit"
    );
}
