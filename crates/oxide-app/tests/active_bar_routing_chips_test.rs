//! Phase 4.2 — the routing chip row on the PCB Active Bar.
//!
//! Altium keeps net / width / layer / corner-mode on the interactive
//! routing controls (Tab, `3`, Shift+Spacebar). Oxide surfaces them as
//! clickable chips under the PCB Active Bar while routing is armed.
//! Tests: the chips render with live values when the Wire tool is
//! active, and the width chip cycles the preferred width on click.

use iced_test::simulator;
use oxide_app::app::{FileMsg, Message, Oxide, Tool};
use oxide_types::format::SnxPcb;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn pcb_armed_app(tool: Tool) -> Oxide {
    let (mut app, _) = Oxide::new();
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&path).expect("read PCB fixture");
    let snx = SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path,
        title: "real_analog_synth_2layer".to_string(),
        result: Ok(Box::new(snx.board)),
    })));
    app.interaction_state.current_tool = tool;
    app
}

#[test]
fn wire_tool_arms_the_routing_chip_row() {
    let app = pcb_armed_app(Tool::Wire);
    let mut ui = simulator(app.view(win_id(&app)));
    // Idle routing: the net chip reads "No Net" until a session starts.
    assert!(
        ui.find("No Net").is_ok(),
        "the routing chip row must show the net chip while routing is armed"
    );
    assert!(
        ui.find("0.250 mm").is_ok(),
        "the width chip must show the preferred routing width (0.25 mm default)"
    );
    assert!(
        ui.find("F.Cu").is_ok(),
        "the layer chip must show the routing layer"
    );
    assert!(
        ui.find("45°").is_ok(),
        "the corner chip must show the corner style (45° default)"
    );
}

#[test]
fn select_tool_hides_the_routing_chip_row() {
    let app = pcb_armed_app(Tool::Select);
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(
        ui.find("No Net").is_err(),
        "the chip row is routing context — hidden when Select is armed"
    );
}

#[test]
fn width_chip_cycles_the_preferred_width_on_click() {
    let mut app = pcb_armed_app(Tool::Wire);
    let mut ui = simulator(app.view(win_id(&app)));
    ui.click("0.250 mm").ok();
    // Deliver the chip's message through the app (same pattern as
    // `keyboard_mouse_test.rs`: messages live in the simulator until
    // `into_messages` drains them — and consume the simulator).
    let messages: Vec<_> = ui.into_messages().collect();
    for msg in messages {
        drop(app.update(msg));
    }
    let mut ui2 = simulator(app.view(win_id(&app)));
    assert!(
        ui2.find("0.300 mm").is_ok(),
        "clicking the width chip must cycle to the next preferred width"
    );
}

#[test]
fn corner_chip_cycles_the_corner_style_on_click() {
    let mut app = pcb_armed_app(Tool::Wire);
    let mut ui = simulator(app.view(win_id(&app)));
    ui.click("45°").ok();
    let messages: Vec<_> = ui.into_messages().collect();
    for msg in messages {
        drop(app.update(msg));
    }
    let mut ui2 = simulator(app.view(win_id(&app)));
    assert!(
        ui2.find("45° Arc").is_ok(),
        "clicking the corner chip must cycle to the 45° Arc style"
    );
}
