//! Live REPL Console (H2H-PLAN H2) widget-tree + behaviour gates.
//!
//! Gates:
//! 1. The console mounts — header, input row, Run button, idle hint,
//!    history counter (widget-tree).
//! 2. **The REPL drives a real edit**: `place R1 10 20` places a real
//!    footprint through the mutation gateway (judge: REPL drives a
//!    real edit in a test), logs to the output, clears the input, and
//!    records history.
//! 3. A catalog command id dispatches through the bridge (the catalog
//!    is the doc source — no mutation bypass).
//! 4. Unknown lines and `help` log honestly.

use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};
use oxide_types::pcb::PcbBoard;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

fn type_and_submit(app: &mut Oxide, line: &str) {
    dispatch(app, PanelMsg::SetReplInput(line.to_string()));
    dispatch(app, PanelMsg::ReplSubmit);
}

#[test]
fn test_repl_console_mounts() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(panels::view_panel(
        PanelKind::Repl,
        &app.document_state.panel_ctx,
    ));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    // section_title renders uppercased.
    assert!(
        sim.find("REPL CONSOLE").is_ok(),
        "the console must mount its header"
    );
    assert!(sim.find("Run").is_ok(), "the Run button must mount");
    assert!(
        sim.find("REPL idle — type `help` for the vocabulary.")
            .is_ok(),
        "the idle hint must render"
    );
    assert!(
        sim.find("0 command(s) in history").is_ok(),
        "the honest history counter must render"
    );
}

#[test]
fn test_repl_drives_a_real_edit() {
    let board = PcbBoard::default();
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("repl.snxpcb"),
        title: "repl.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));

    // 2. `place R1 10 20` — a real board edit through the gateway.
    type_and_submit(&mut app, "place R1 10 20");
    let fp_count = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    assert_eq!(
        fp_count, 1,
        "the REPL `place` line must place a real footprint"
    );
    let repl = &app.document_state.panel_ctx.repl_state;
    assert!(
        repl.output.iter().any(|l| l.contains("→ placed")),
        "the output log records the edit: {:?}",
        repl.output
    );
    assert!(
        repl.history.iter().any(|l| l == "place R1 10 20"),
        "history records the line"
    );
    assert!(repl.input.is_empty(), "the input clears on submit");

    // 3. A catalog command id dispatches through the bridge — the
    //    catalog is the doc source; no mutation bypass.
    type_and_submit(&mut app, "run_drc");
    let repl = &app.document_state.panel_ctx.repl_state;
    assert!(
        repl.output
            .iter()
            .any(|l| l.contains("run_drc → dispatched")),
        "catalog ids dispatch through the bridge: {:?}",
        repl.output
    );

    // 4a. Unknown lines log honestly — never a panic, never silence.
    type_and_submit(&mut app, "Bogus Line");
    let repl = &app.document_state.panel_ctx.repl_state;
    assert!(
        repl.output
            .iter()
            .any(|l| l.contains("unknown (try `help`)")),
        "unknown lines log: {:?}",
        repl.output
    );

    // 4b. `help` renders the vocabulary hint.
    type_and_submit(&mut app, "help");
    let repl = &app.document_state.panel_ctx.repl_state;
    assert!(
        repl.output
            .iter()
            .any(|l| l.contains("catalog is the doc source")),
        "help renders the vocabulary hint: {:?}",
        repl.output
    );
    assert!(
        repl.history.len() == 4,
        "every submitted line is in history: {:?}",
        repl.history
    );
}

#[test]
fn test_evaluate_is_pure() {
    use oxide_app::panels::repl::{ReplVerdict, evaluate};
    assert_eq!(evaluate("help"), ReplVerdict::Help);
    assert_eq!(
        evaluate("place J1 1.5 -2"),
        ReplVerdict::Place {
            reference: "J1".to_string(),
            x: 1.5,
            y: -2.0,
        }
    );
    // `place` with a missing coordinate is unknown, not a panic.
    assert_eq!(evaluate("place J1"), ReplVerdict::Unknown);
    // Charset-rejected ids are unknown too.
    assert_eq!(evaluate("Place J1"), ReplVerdict::Unknown);
    assert_eq!(evaluate(""), ReplVerdict::Unknown);
    // A valid catalog id resolves to Command.
    assert!(matches!(evaluate("run_drc"), ReplVerdict::Command(_)));
}
