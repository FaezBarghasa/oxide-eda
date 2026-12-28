//! Rule: a net with real connectivity but no driving source.
//!
//! Altium's classic "Error: Net has no driving source". A net with two or
//! more connected pins and no Output / PowerOutput / ThreeStatable /
//! OpenDrain pin is driven by nothing on this sheet — either an off-sheet
//! driver or a genuine mistake. Surfaced as a Warning so the user can
//! decide, not an Error that blocks the board.
//!
//! B4 (Product parity) expansion step 1: ERC rule count 12 → 13.

use crate::RuleKind;
use crate::context::ErcContext;
use crate::diagnostic::Diagnostic;

pub(crate) fn net_no_driver(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    for net in &ctx.nets {
        // Only nets with real connectivity (>= 2 pins) can be undriven;
        // a single-pin net has nothing to drive against.
        if net.pin_types.len() < 2 {
            continue;
        }
        if net.has_driver {
            continue;
        }
        // Bidirectional pins (e.g. MCU GPIOs) can drive the net, and named
        // global power rails (`GND`, `+3V3`, `VCC`, etc.) are sourced off-sheet
        // or by regulators.
        let has_bidi = net
            .pin_types
            .iter()
            .any(|p| matches!(p, oxide_types::schematic::PinDirection::Bidirectional));
        let is_power_rail = {
            let n = net.name.trim();
            n.starts_with('+')
                || n.starts_with('-')
                || matches!(
                    n.to_ascii_uppercase().as_str(),
                    "GND" | "AGND" | "DGND" | "PGND" | "VCC" | "VDD" | "VSS" | "VBUS" | "VBAT"
                )
        };
        if has_bidi || is_power_rail {
            continue;
        }
        // Passive-only nets (RC filters, decoupling caps) and KiCad
        // `#PWR` power-symbol stubs (`power_in` + `power_in` with no separate
        // `PWR_FLAG`) do not require a logic output driver.
        let needs_driver = net
            .pin_types
            .iter()
            .any(|p| matches!(p, oxide_types::schematic::PinDirection::Input));
        if !needs_driver {
            continue;
        }
        let name = if net.name.is_empty() {
            "<unnamed>".to_string()
        } else {
            net.name.clone()
        };
        out.push(Diagnostic::new(
            RuleKind::NetNoDriver,
            format!(
                "Net '{name}' has {} pins but no driving source — add an output or power-output pin",
                net.pin_types.len(),
            ),
            net.representative_position,
        ));
    }
}
