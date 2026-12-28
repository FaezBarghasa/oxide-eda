//! B4 (Product parity) ERC expansion: rules 14–20, bringing the count
//! from 13 to Altium's common top-20.
//!
//! Each rule here fills a gap in Altium's *common* ERC rule set that the
//! original 13 did not cover. Every rule has a fixture that fails without
//! it and passes with it (red-then-green), per the B4 invariant.
//!
//! | # | RuleKind | Altium analogue |
//! |---|----------|-----------------|
//! | 14 | `NetMultipleDrivers` | "Net has multiple driving sources" |
//! | 15 | `SinglePinSignalNet` | single-pin signal net (unused signal pin) |
//! | 16 | `NetNoSink` | driven net with no input sink |
//! | 17 | `BusEntryOrphan` | bus entry connecting to nothing |
//! | 18 | `DuplicateNetName` | two distinct nets sharing one name |
//! | 19 | `MalformedDesignator` | designator not `<letters><digits>` |
//! | 20 | `SimilarLabelCaseTypo` | two labels differing only in case |

use oxide_types::schematic::PinDirection;

use crate::RuleKind;
use crate::context::ErcContext;
use crate::diagnostic::Diagnostic;
use crate::rules::{on_any_wire, wire_pairs};

/// The driving pin types, mirroring `ErcContext`'s private `DRIVING` set.
/// Kept local so this file stays independent of context internals.
const DRIVING: &[PinDirection] = &[
    PinDirection::Output,
    PinDirection::PowerOutput,
    PinDirection::ThreeStatable,
    PinDirection::OpenDrainLow,
    PinDirection::OpenDrainHigh,
];

/// Pin types that *consume* a signal (can be a sink for a driver).
const SINKING: &[PinDirection] = &[
    PinDirection::Input,
    PinDirection::Passive,
    PinDirection::Bidirectional,
    PinDirection::Differential,
];

/// Rule 14 — a net with two or more driving sources. Altium's classic
/// "Net has multiple driving sources": two outputs fight over one net.
pub(crate) fn net_multiple_drivers(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    for net in &ctx.nets {
        let drivers = net.pin_types.iter().filter(|t| DRIVING.contains(t)).count();
        if drivers >= 2 {
            let name = if net.name.is_empty() {
                "<unnamed>".to_string()
            } else {
                net.name.clone()
            };
            out.push(Diagnostic::new(
                RuleKind::NetMultipleDrivers,
                format!("Net '{name}' has {drivers} driving sources — outputs will conflict"),
                net.representative_position,
            ));
        }
    }
}

/// Rule 15 — a named signal net with exactly one pin. A single-pin net is
/// normal for power/ground and DoNotConnect pins, but a *signal* net with
/// one pin is almost always a forgotten connection.
pub(crate) fn single_pin_signal_net(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    for net in &ctx.nets {
        if net.pin_types.len() != 1 {
            continue;
        }
        // Unnamed nets and power/ground nets legitimately have one pin.
        if net.name.is_empty() {
            continue;
        }
        let only = &net.pin_types[0];
        let is_power_like = matches!(
            only,
            PinDirection::PowerInput | PinDirection::PowerOutput | PinDirection::GroundReference
        );
        if is_power_like
            || matches!(
                only,
                PinDirection::DoNotConnect | PinDirection::Unclassified
            )
        {
            continue;
        }
        out.push(Diagnostic::new(
            RuleKind::SinglePinSignalNet,
            format!(
                "Signal net '{}' has a single pin — likely a missing connection",
                net.name
            ),
            net.representative_position,
        ));
    }
}

/// Rule 16 — a net with a driving source but no sink. The driver has
/// nothing to drive: every pin on the net is itself a driver or unclassified.
pub(crate) fn net_no_sink(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    for net in &ctx.nets {
        // Single-pin driven nets (e.g. intentionally no-connected outputs)
        // are not multi-pin driver/sink mismatches.
        if !net.has_driver || net.pin_types.len() < 2 {
            continue;
        }
        let has_sink = net.pin_types.iter().any(|t| SINKING.contains(t));
        if has_sink {
            continue;
        }
        let name = if net.name.is_empty() {
            "<unnamed>".to_string()
        } else {
            net.name.clone()
        };
        out.push(Diagnostic::new(
            RuleKind::NetNoSink,
            format!("Net '{name}' is driven but has no input/passive sink"),
            net.representative_position,
        ));
    }
}

/// Rule 17 — a bus entry whose position sits on no wire segment. A bus
/// entry that connects to nothing carries no signal.
pub(crate) fn bus_entry_orphan(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    let wires = wire_pairs(ctx);
    for entry in &ctx.bus_entries {
        if !on_any_wire(&entry.position, &wires) {
            out.push(Diagnostic::new(
                RuleKind::BusEntryOrphan,
                "Bus entry connects to no wire segment".to_string(),
                entry.position,
            ));
        }
    }
}

/// Rule 18 — two distinct nets sharing the same non-empty name. Either a
/// label typo split one net in two, or two nets were deliberately named
/// alike; either way the user should confirm.
pub(crate) fn duplicate_net_name(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    use std::collections::HashMap;
    let mut by_name: HashMap<&str, Vec<&ErcNet>> = HashMap::new();
    for net in &ctx.nets {
        if !net.name.is_empty() {
            by_name.entry(&net.name).or_default().push(net);
        }
    }
    for (name, nets) in by_name {
        if nets.len() >= 2 {
            // Report on the first net's anchor so the message has a location.
            out.push(Diagnostic::new(
                RuleKind::DuplicateNetName,
                format!("Net name '{name}' is used by {} distinct nets", nets.len()),
                nets[0].representative_position,
            ));
        }
    }
}

/// Rule 19 — a reference designator that is not `<letters><digits>` (e.g.
/// `R1`, `C12`, `U3A`). Malformed designators break annotation, BOM
/// grouping, and cross-probing.
pub(crate) fn malformed_designator(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    for sym in &ctx.symbols {
        // KiCad power/flag pseudo-symbols (`#PWR01`, `#FLG01`) use a leading
        // `#` by convention and are never placed as physical BOM designators.
        if sym.is_power || sym.reference.starts_with('#') {
            continue;
        }
        let ok = well_formed_designator(&sym.reference);
        if !ok {
            out.push(Diagnostic::new(
                RuleKind::MalformedDesignator,
                format!(
                    "Designator '{}' is not <letters><digits> (e.g. R1, C12, U3A)",
                    sym.reference
                ),
                sym.position,
            ));
        }
    }
}

fn well_formed_designator(reference: &str) -> bool {
    let mut saw_letter = false;
    let mut saw_digit = false;
    for c in reference.chars() {
        if c.is_ascii_alphabetic() {
            saw_letter = true;
        } else if c.is_ascii_digit() {
            saw_digit = true;
        }
        // Any other character (space, punctuation) makes it malformed.
        else {
            return false;
        }
    }
    saw_letter && saw_digit
}

/// Rule 20 — two labels whose text matches case-insensitively but differs
/// in case (e.g. `VCC` vs `Vcc`). Almost always a typo; Altium surfaces it
/// as a comparator-class warning.
pub(crate) fn similar_label_case_typo(ctx: &ErcContext, out: &mut Vec<Diagnostic>) {
    use std::collections::HashMap;
    let mut by_lower: HashMap<String, Vec<&ErcLabel>> = HashMap::new();
    for lbl in &ctx.labels {
        if lbl.text.is_empty() {
            continue;
        }
        by_lower
            .entry(lbl.text.to_lowercase())
            .or_default()
            .push(lbl);
    }
    for (_lower, labels) in by_lower {
        if labels.len() < 2 {
            continue;
        }
        // Only fire when the distinct originals actually differ in case.
        let distinct: std::collections::BTreeSet<&str> =
            labels.iter().map(|l| l.text.as_str()).collect();
        if distinct.len() >= 2 {
            let first = labels[0];
            let others: Vec<&str> = distinct.iter().copied().collect();
            out.push(Diagnostic::new(
                RuleKind::SimilarLabelCaseTypo,
                format!("Labels {:?} differ only in case — likely a typo", others),
                first.position,
            ));
        }
    }
}

// Local type aliases so the `by_name` / `by_lower` maps read cleanly.
use crate::context::{ErcLabel, ErcNet};
