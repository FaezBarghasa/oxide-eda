//! C4 proof bar — MCU firmware co-simulation (Proteus VSM parity).
//!
//! A headless test flashes a real firmware image onto the virtual Thumb-1
//! core, runs it against simulated peripherals, and observes behaviour
//! through the pin bridge and virtual UART. The E-invariant under test:
//! co-simulation is deterministic — two runs of the same image produce
//! byte-identical observable state, because nothing depends on a wall clock.

use oxide_cosim::CoSimOrchestrator;
use oxide_mcu::firmware::{FirmwareImage, McuTarget};
use oxide_mcu::pin_bridge::{LogicLevel, PinFunction};
use std::path::PathBuf;

/// LED firmware: `LDR R0,=GPIOA_BSRR ; MOVS R1,#(1<<5) ; STR R1,[R0] ; B .`
///
/// Hand-assembled Thumb-1 (see `oxide_mcu::cpu` docs for the encoding table).
const LED_FIRMWARE: &[u8] = &[
    0x01, 0x48, // LDR R0, [PC, #4]  → literal at +8
    0x20, 0x21, // MOVS R1, #0x20    (bit 5)
    0x00, 0x61, // STR R1, [R0, #0] → GPIOA BSRR write
    0xFE, 0xE7, // B .               (infinite loop, offset -4)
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

fn write_temp_firmware(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join("oxide_cosim_c4_test");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("write firmware");
    path
}

#[test]
fn test_firmware_runs_against_simulated_gpio_and_output_asserted() {
    let path = write_temp_firmware("led.bin", LED_FIRMWARE);
    let image =
        FirmwareImage::inspect(&path, McuTarget::Stm32F4).expect("inspect LED firmware image");

    let mut orch = CoSimOrchestrator::new(1e-6);
    orch.pin_bridge
        .register_pin("PA5", PinFunction::GpioOutput, Some("NET_LED".to_string()));

    // Flash + run: the core really executes the instructions.
    orch.flash_firmware(&image).expect("flash firmware");
    let executed = orch.run_firmware(64);
    assert!(
        executed >= 4,
        "firmware must execute its instructions (executed {executed})"
    );

    // Observe: firmware drove GPIOA BSRR bit 5 → pin bridge sees PA5 High.
    orch.sync_gpio_to_pin_bridge();
    let pin = orch.pin_bridge.pins.get("PA5").expect("PA5 registered");
    assert_eq!(pin.level, LogicLevel::High, "firmware must drive PA5 High");

    // The next co-sim step propagates the level to the analog domain.
    orch.step();
    let pin = orch.pin_bridge.pins.get("PA5").unwrap();
    assert!(
        (pin.analog_voltage - 3.3).abs() < 1e-9,
        "GpioOutput pin voltage must follow the firmware-driven level"
    );
}

#[test]
fn test_firmware_uart_output_reaches_virtual_terminal() {
    let path = write_temp_firmware("uart.bin", UART_FIRMWARE);
    let image =
        FirmwareImage::inspect(&path, McuTarget::Stm32F4).expect("inspect UART firmware image");

    let mut orch = CoSimOrchestrator::new(1e-6);
    orch.flash_firmware(&image).expect("flash firmware");
    orch.run_firmware(64);
    orch.sync_uart_from_cpu();

    let bytes: Vec<u8> = orch.virtual_uart.tx_buffer.iter().copied().collect();
    assert_eq!(
        bytes,
        vec![b'H', b'I'],
        "USART DR writes must reach the virtual UART"
    );
}

#[test]
fn test_cosimulation_is_deterministic_no_wall_clock() {
    // The E-invariant: identical image + identical budget ⇒ identical state.
    let path = write_temp_firmware("det.bin", LED_FIRMWARE);
    let image = FirmwareImage::inspect(&path, McuTarget::Stm32F4).unwrap();

    let run = || {
        let mut orch = CoSimOrchestrator::new(1e-6);
        orch.pin_bridge
            .register_pin("PA5", PinFunction::GpioOutput, None);
        orch.flash_firmware(&image).unwrap();
        orch.run_firmware(32);
        orch.sync_gpio_to_pin_bridge();
        orch.step();
        orch.step();
        (
            orch.stats.total_steps,
            orch.stats.mcu_cycles,
            orch.pin_bridge
                .pins
                .get("PA5")
                .map(|p| (p.level, p.analog_voltage)),
        )
    };

    let first = run();
    let second = run();
    assert_eq!(first, second, "co-simulation must be deterministic");
    assert_eq!(first.2.unwrap().0, LogicLevel::High);
}

#[test]
fn test_flash_and_reset_lifecycle() {
    let path = write_temp_firmware("life.bin", LED_FIRMWARE);
    let image = FirmwareImage::inspect(&path, McuTarget::Stm32F4).unwrap();

    let mut orch = CoSimOrchestrator::new(1e-6);
    assert_eq!(
        orch.run_firmware(16),
        0,
        "no firmware flashed → nothing executes"
    );

    orch.flash_firmware(&image).unwrap();
    assert!(orch.cpu.is_some(), "flash must install the virtual core");
    orch.run_firmware(8);
    assert!(orch.cpu.as_ref().unwrap().gpio_a().pins[5].output_data == LogicLevel::High);

    orch.reset();
    assert!(orch.cpu.is_none(), "reset clears the flashed core");
    assert_eq!(orch.run_firmware(16), 0);
}
