//! S2 judge — firmware co-simulation in the GUI: the user loads a
//! firmware image, starts the co-sim, and observes the behaviour
//! (GPIO pin levels, UART bytes) inside the MCU Console panel —
//! no external scope, no CLI.
//!
//! Gates:
//! 1. "Load Firmware…" mounts; `FlashFirmware` records the image and
//!    logs it to the console.
//! 2. `RunCoSimulation` flashes the image onto the virtual core, runs
//!    it, and mirrors the driven GPIO level into panel state — the
//!    LED firmware's BSRR write must surface as `PA5=High`.
//! 3. Firmware UART writes reach the virtual terminal tab.
//! 4. The observation strip renders in the widget tree.

use oxide_app::app::{Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};

/// LED firmware: `LDR R0,=GPIOA_BSRR ; MOVS R1,#(1<<5) ; STR R1,[R0] ; B .`
/// (same hand-assembled Thumb-1 image as `oxide-cosim`'s C4 proof).
const LED_FIRMWARE: &[u8] = &[
    0x01, 0x48, // LDR R0, [PC, #4]  → literal at +8
    0x20, 0x21, // MOVS R1, #0x20    (bit 5)
    0x00, 0x61, // STR R1, [R0, #0] → GPIOA BSRR write
    0xFE, 0xE7, // B .               (infinite loop)
    0x10, 0x00, 0x02, 0x40, // .word 0x4002_0010 (GPIOA BSRR), LE
];

/// UART firmware: emits 'H' then 'I' through USART1_DR.
const UART_FIRMWARE: &[u8] = &[
    0x02, 0x48, // LDR R0, [PC, #8] → literal at +12
    0x48, 0x21, // MOVS R1, #0x48 ('H')
    0x00, 0x61, // STR R1, [R0, #0]  → USART1 DR write
    0x49, 0x21, // MOVS R1, #0x49 ('I')
    0x00, 0x61, // STR R1, [R0, #0]
    0xFE, 0xE7, // B .
    0x04, 0x10, 0x01, 0x40, // .word 0x4001_1004 (USART1 DR)
];

fn write_temp_firmware(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("oxide_mcu_gui_test");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("write firmware");
    path
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn mount_mcu_console(app: &Oxide) -> iced_test::Simulator<'_, PanelMsg> {
    let mut sim = iced_test::simulator(panels::view_panel(
        PanelKind::McuConsole,
        &app.document_state.panel_ctx,
    ));
    let theme = app.theme(win_id(app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree
    sim
}

#[test]
fn test_load_firmware_button_mounts() {
    let (app, _) = Oxide::new();
    let mut sim = mount_mcu_console(&app);
    assert!(
        sim.find("Load Firmware…").is_ok(),
        "the MCU console must mount the firmware load button"
    );
}

#[test]
fn test_gui_flashes_firmware_and_observes_gpio() {
    let (mut app, _) = Oxide::new();
    let path = write_temp_firmware("gui_led.bin", LED_FIRMWARE);

    // 1. Load the firmware: recorded on panel state, logged to console.
    dispatch(&mut app, PanelMsg::FlashFirmware(path.clone()));
    assert_eq!(
        app.document_state
            .panel_ctx
            .mcu_console_state
            .firmware_path
            .as_deref(),
        Some(path.as_path()),
        "FlashFirmware must record the image path on the panel state"
    );
    assert!(
        app.document_state
            .panel_ctx
            .mcu_console_state
            .uart_output
            .iter()
            .any(|l| l.contains("Firmware loaded")),
        "the console must log the load: {:?}",
        app.document_state.panel_ctx.mcu_console_state.uart_output
    );

    // 2. Run co-sim: the firmware flashes, executes, and the driven
    //    GPIO level mirrors into panel state (PA5 High).
    dispatch(&mut app, PanelMsg::RunCoSimulation);
    let mcu = &app.document_state.panel_ctx.mcu_console_state;
    assert!(
        mcu.gpio_levels
            .iter()
            .any(|(pin, lvl)| pin == "PA5" && lvl == "High"),
        "firmware-driven PA5 High must appear in the panel state: {:?}",
        mcu.gpio_levels
    );
    assert!(
        mcu.uart_output
            .iter()
            .any(|l| l.contains("Flashed & ran firmware") && l.contains("PA5")),
        "the console must log the flash+run with the High pins: {:?}",
        mcu.uart_output
    );

    // 3. The observation strip renders the level in the widget tree.
    let mut sim = mount_mcu_console(&app);
    assert!(
        sim.find("PA5=High").is_ok(),
        "the GPIO strip must render PA5=High (firmware observation)"
    );
    assert!(
        sim.find("Reload Firmware").is_ok(),
        "after loading, the button must switch to Reload Firmware"
    );
}

#[test]
fn test_gui_uart_output_reaches_terminal() {
    let (mut app, _) = Oxide::new();
    let path = write_temp_firmware("gui_uart.bin", UART_FIRMWARE);
    dispatch(&mut app, PanelMsg::FlashFirmware(path));
    dispatch(&mut app, PanelMsg::RunCoSimulation);

    let mcu = &app.document_state.panel_ctx.mcu_console_state;
    assert!(
        mcu.uart_output.iter().any(|l| l.contains("HI")),
        "firmware UART bytes must reach the virtual terminal: {:?}",
        mcu.uart_output
    );
}

#[test]
fn test_gui_bad_firmware_path_reports_honestly() {
    let (mut app, _) = Oxide::new();
    dispatch(
        &mut app,
        PanelMsg::FlashFirmware(std::path::PathBuf::from("/nonexistent/gui.bin")),
    );
    let mcu = &app.document_state.panel_ctx.mcu_console_state;
    assert!(
        mcu.firmware_path.is_none(),
        "a missing file must not be recorded as loaded"
    );
    assert!(
        mcu.uart_output
            .iter()
            .any(|l| l.contains("Firmware load failed")),
        "the console must report the failed load honestly: {:?}",
        mcu.uart_output
    );
}
