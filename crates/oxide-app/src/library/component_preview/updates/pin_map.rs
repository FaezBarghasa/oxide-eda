//! Pin-map override edits for a Component Preview row.
//!
//! The pin map defaults to a 1:1 symbol-pin → footprint-pad mapping by
//! number; this module owns the inline override editor that lets a user
//! pin specific pads, plus the toolbar actions that clear or auto-match
//! the overrides.

use crate::library::ComponentPreviewState;

/// Clear every override, reverting to the default number-based match,
/// and collapse the inline override editor.
pub(super) fn clear_overrides(state: &mut ComponentPreviewState) {
    state.row.pin_map_overrides.clear();
    state.pin_map_state.expanded_row = None;
    state.pin_map_state.override_buf.clear();
    state.dirty = true;
}

/// Auto-match by pin name (F6 heuristic): map a symbol pin's **name**
/// onto the footprint pad whose **number** equals it
/// (case-insensitive, trimmed) — the harness/connector-style footprint
/// whose pads carry signal names. Pins without a name match keep the
/// default number-based mapping (no override). Unresolved primitives
/// log a warning and leave overrides untouched.
pub(super) fn auto_match_by_name(state: &mut ComponentPreviewState) {
    let (Some(symbol), Some(footprint)) = (state.symbol.as_ref(), state.footprint.as_ref()) else {
        tracing::warn!(
            target: "oxide::library",
            "Pin Map: Auto-Match by Name needs the symbol + footprint resolved; open the Preview tab first"
        );
        return;
    };
    let mut overrides: Vec<oxide_library::PinPadOverride> = Vec::new();
    for pin in &symbol.pins {
        let pin_name = pin.name.trim();
        if pin_name.is_empty() {
            continue;
        }
        if let Some(pad) = footprint
            .pads
            .iter()
            .find(|p| p.number.trim().eq_ignore_ascii_case(pin_name))
        {
            overrides.push(oxide_library::PinPadOverride::new(
                pin.number.clone(),
                pad.number.clone(),
            ));
        }
    }
    let matched = overrides.len();
    state.row.pin_map_overrides = overrides;
    state.pin_map_state.expanded_row = None;
    state.pin_map_state.override_buf.clear();
    state.dirty = true;
    tracing::info!(
        target: "oxide::library",
        matched,
        "Pin Map: Auto-Match by Name applied"
    );
}

/// Expand the inline override editor for `pin`, seeding the edit buffer
/// with that pin's current pad number (empty when unset).
pub(super) fn open_override_edit(state: &mut ComponentPreviewState, pin: String) {
    let seed = state
        .row
        .pin_map_overrides
        .iter()
        .find(|o| o.symbol_pin_number == pin)
        .map(|o| o.footprint_pad_number.clone())
        .unwrap_or_default();
    state.pin_map_state.expanded_row = Some(pin);
    state.pin_map_state.override_buf = seed;
}

/// Live-update the override edit buffer, but only while `pin`'s row is
/// the one currently expanded.
pub(super) fn set_override_buf(state: &mut ComponentPreviewState, pin: String, value: String) {
    if state.pin_map_state.expanded_row.as_deref() == Some(pin.as_str()) {
        state.pin_map_state.override_buf = value;
    }
}

/// Commit an override for `pin`: an empty pad clears it, otherwise the
/// existing entry is updated in place or a new one is pushed. Collapses
/// the inline editor afterwards.
pub(super) fn add_override(state: &mut ComponentPreviewState, pin: String, pad: String) {
    let trimmed = pad.trim();
    if trimmed.is_empty() {
        state
            .row
            .pin_map_overrides
            .retain(|o| o.symbol_pin_number != pin);
    } else if let Some(existing) = state
        .row
        .pin_map_overrides
        .iter_mut()
        .find(|o| o.symbol_pin_number == pin)
    {
        existing.footprint_pad_number = trimmed.to_string();
    } else {
        state
            .row
            .pin_map_overrides
            .push(oxide_library::PinPadOverride::new(pin, trimmed));
    }
    state.pin_map_state.expanded_row = None;
    state.pin_map_state.override_buf.clear();
    state.dirty = true;
}

/// Discard the edit buffer and collapse the inline override editor
/// without touching the stored overrides.
pub(super) fn cancel_override_edit(state: &mut ComponentPreviewState) {
    state.pin_map_state.expanded_row = None;
    state.pin_map_state.override_buf.clear();
}

/// Remove `pin`'s override entry and collapse the inline editor.
pub(super) fn remove_override(state: &mut ComponentPreviewState, pin: String) {
    state
        .row
        .pin_map_overrides
        .retain(|o| o.symbol_pin_number != pin);
    state.pin_map_state.expanded_row = None;
    state.pin_map_state.override_buf.clear();
    state.dirty = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_library::{
        ComponentClass, ComponentRow, Footprint, ManufacturerPart, Pad, PadKind, PadShape, Symbol,
        SymbolPin,
    };

    fn fixture_pad(num: &str) -> Pad {
        Pad {
            number: num.into(),
            kind: PadKind::Smd,
            shape: PadShape::Rect,
            ..Pad::default()
        }
    }

    fn test_state(pins: Vec<SymbolPin>, pads: Vec<Pad>) -> ComponentPreviewState {
        let now = chrono::Utc::now();
        let row = ComponentRow {
            row_id: uuid::Uuid::now_v7(),
            internal_pn: oxide_library::InternalPn::new("TEST-1"),
            class: ComponentClass::new(""),
            datasheet: oxide_library::DatasheetRef::default(),
            state: oxide_library::LifecycleState::Draft,
            symbol_ref: oxide_library::PrimitiveRef::new(uuid::Uuid::nil(), uuid::Uuid::nil()),
            footprint_ref: None,
            sim_ref: None,
            pin_map_overrides: Vec::new(),
            primary_mpn: ManufacturerPart::draft("", ""),
            alternates: Vec::new(),
            supply: Vec::new(),
            parameters: oxide_library::ParamMap::new(),
            plm: oxide_library::PlmReserved::default(),
            version: "0.0.1".into(),
            released: false,
            symbol_version: String::new(),
            footprint_version: String::new(),
            sim_version: String::new(),
            created: now,
            updated: now,
            content_hash: [0u8; 32],
        };
        let mut state = ComponentPreviewState::from_row(std::path::PathBuf::new(), "t".into(), row);
        let mut symbol = Symbol::empty("test-symbol");
        symbol.pins = pins;
        state.symbol = Some(symbol);
        let mut footprint = Footprint::empty("test-footprint");
        footprint.pads = pads;
        state.footprint = Some(footprint);
        state
    }

    #[test]
    fn auto_match_by_name_maps_signal_named_pads() {
        let mut state = test_state(
            vec![
                SymbolPin::new("1", "CAN_H"),
                SymbolPin::new("2", "CAN_L"),
                SymbolPin::new("3", "MISSING"),
            ],
            vec![fixture_pad("CAN_H"), fixture_pad("can_l")],
        );
        auto_match_by_name(&mut state);
        // CAN_H matches exactly; CAN_L matches case-insensitively;
        // MISSING has no pad → keeps the default (no override).
        let overrides = &state.row.pin_map_overrides;
        assert_eq!(overrides.len(), 2, "two name matches: {overrides:?}");
        assert!(
            overrides
                .iter()
                .any(|o| o.symbol_pin_number == "1" && o.footprint_pad_number == "CAN_H")
        );
        assert!(
            overrides
                .iter()
                .any(|o| o.symbol_pin_number == "2" && o.footprint_pad_number == "can_l")
        );
        assert!(state.dirty, "the row must be marked dirty");
    }

    #[test]
    fn auto_match_by_name_warns_without_resolved_primitives() {
        let mut state = test_state(vec![SymbolPin::new("1", "X")], vec![fixture_pad("X")]);
        state.symbol = None; // unresolved — the warning path
        auto_match_by_name(&mut state);
        assert!(
            state.row.pin_map_overrides.is_empty(),
            "unresolved primitives leave overrides untouched"
        );
        assert!(!state.dirty, "the warning path must not dirty the row");
    }
}
