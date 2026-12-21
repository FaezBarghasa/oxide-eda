//! Hybrid Continuous-Discrete Co-Simulation Orchestrator.

use oxide_mcu::ThumbCpu;
use oxide_mcu::firmware::{FirmwareError, FirmwareImage};
use oxide_mcu::pin_bridge::{LogicLevel, PinBridge, PinFunction};
use oxide_mcu::uart::VirtualUart;
use oxide_proto::ethernet::VirtualEthernetBus;
use oxide_proto::mqtt::EmbeddedMqttBroker;
use oxide_types::sim::WaveformDataset;

use crate::session::{CoSimStats, CoSimStatus};

/// Master Co-Simulation Orchestrator tying SPICE analog, QEMU MCU, and virtual network protocol engines.
pub struct CoSimOrchestrator {
    pub status: CoSimStatus,
    pub stats: CoSimStats,
    pub step_time_s: f64,
    pub pin_bridge: PinBridge,
    pub virtual_uart: VirtualUart,
    pub mqtt_broker: EmbeddedMqttBroker,
    pub ethernet_bus: VirtualEthernetBus,
    pub analog_dataset: WaveformDataset,
    /// Flashed firmware executing on the virtual Thumb-1 core (C4).
    pub cpu: Option<ThumbCpu>,
}

impl CoSimOrchestrator {
    pub fn new(step_time_s: f64) -> Self {
        Self {
            status: CoSimStatus::Idle,
            stats: CoSimStats::default(),
            step_time_s,
            pin_bridge: PinBridge::new(3.3),
            virtual_uart: VirtualUart::new(115200),
            mqtt_broker: EmbeddedMqttBroker::new(),
            ethernet_bus: VirtualEthernetBus::new(),
            analog_dataset: WaveformDataset::empty("Co-Simulation Analog Waveforms"),
            cpu: None,
        }
    }

    /// Flashes a firmware image (ELF32 / Intel HEX / raw bin) onto the virtual
    /// core and resets it to the entry point (C4 — Proteus VSM parity).
    ///
    /// Deterministic: loading and execution depend only on the image bytes,
    /// never on a wall clock.
    pub fn flash_firmware(&mut self, image: &FirmwareImage) -> Result<(), FirmwareError> {
        let mut cpu = ThumbCpu::new();
        let first_seg = image.segments.first().map(|s| s.addr).unwrap_or(0);
        let fallback = if image.entry_point != 0 {
            image.entry_point
        } else if first_seg != 0 {
            first_seg
        } else {
            0x0800_0000
        };
        cpu.load_image(&image.path, fallback)?;
        let start = if image.entry_point != 0 {
            image.entry_point
        } else {
            fallback
        };
        cpu.reset(start);
        self.cpu = Some(cpu);
        self.stats.mcu_cycles = 0;
        Ok(())
    }

    /// Executes up to `budget` firmware instructions on the virtual core.
    /// Returns the number actually executed (fewer when the core halts on an
    /// unmapped `BX` or an undefined encoding).
    pub fn run_firmware(&mut self, budget: u64) -> u64 {
        match &mut self.cpu {
            Some(cpu) => cpu.run_instructions(budget),
            None => 0,
        }
    }

    /// Copies GPIO port pin levels driven by firmware into the pin bridge,
    /// matching bridge pin names `PA<n>` / `PB<n>` against the virtual ports.
    pub fn sync_gpio_to_pin_bridge(&mut self) {
        let Some(cpu) = &self.cpu else { return };
        let mut updates: Vec<(String, LogicLevel)> = Vec::new();
        for name in self.pin_bridge.pins.keys().cloned().collect::<Vec<_>>() {
            let Some(prefix) = name.get(..2) else {
                continue;
            };
            let digits = &name[2..];
            let Ok(idx) = digits.parse::<usize>() else {
                continue;
            };
            let level = match prefix {
                "PA" => cpu.gpio_a().pins.get(idx).map(|p| p.output_data),
                "PB" => cpu.gpio_b().pins.get(idx).map(|p| p.output_data),
                _ => None,
            };
            if let Some(level) = level {
                updates.push((name, level));
            }
        }
        for (name, level) in updates {
            if let Some(pin) = self.pin_bridge.pins.get_mut(&name) {
                pin.level = level;
                pin.analog_voltage = level.to_voltage(self.pin_bridge.vdd_voltage);
            }
        }
    }

    /// Drains bytes the firmware emitted through `USART1_DR` into the virtual
    /// UART terminal (visible in the MCU console panel).
    pub fn sync_uart_from_cpu(&mut self) {
        let Some(cpu) = &mut self.cpu else { return };
        for byte in cpu.take_uart_bytes() {
            self.virtual_uart.push_from_mcu(byte);
        }
    }

    /// Advances the co-simulation timeline by one hybrid step $\Delta t$.
    pub fn step(&mut self) {
        self.stats.sim_time_s += self.step_time_s;
        self.stats.total_steps += 1;

        // 1. Advance the virtual core: with firmware flashed, each step
        //    executes one clock-domain worth of real instructions (the
        //    168 MHz Cortex-M4 estimate for a 1 µs step); without firmware
        //    the cycle estimate alone is recorded. Deterministic either way —
        //    no wall-clock dependence (E-invariant).
        let mcu_clock_hz = 168_000_000.0;
        let cycles_this_step = (mcu_clock_hz * self.step_time_s).round() as u64;
        match &mut self.cpu {
            Some(cpu) => {
                let executed = cpu.run_instructions(cycles_this_step);
                self.stats.mcu_cycles += executed;
            }
            None => self.stats.mcu_cycles += cycles_this_step,
        }

        // 2. Synchronize boundary pins:
        // Update virtual analog voltages and digital GPIO pin levels
        for pin in self.pin_bridge.pins.values_mut() {
            if pin.function == PinFunction::GpioOutput {
                pin.analog_voltage = pin.level.to_voltage(3.3);
            }
        }
    }

    /// Starts or resumes co-simulation.
    pub fn start(&mut self) {
        self.status = CoSimStatus::Running;
    }

    /// Pauses co-simulation.
    pub fn pause(&mut self) {
        self.status = CoSimStatus::Paused;
    }

    /// Resets co-simulation timeline and virtual peripheral states.
    pub fn reset(&mut self) {
        self.status = CoSimStatus::Idle;
        self.stats = CoSimStats::default();
        self.cpu = None;
        self.virtual_uart.clear();
        self.mqtt_broker.clear_log();
        self.ethernet_bus.clear();
    }
}
