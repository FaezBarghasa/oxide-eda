//! Pure layer/rule helpers extracted from `canvas/clicked.rs` (ADR-0001).

pub(super) fn board_layer_name(layer_id: u8) -> String {
    match layer_id {
        0 => "F.Cu".to_string(),
        1 | 31 => "B.Cu".to_string(),
        n => format!("In{n}.Cu"),
    }
}

/// Phase 6.2 — whether a stored layer-name string belongs to the PCB
/// canvas's current routing layer. The codebase carries three naming
/// families for the same layer (engine `"F.Cu"`, fixture
/// `"TopCopper"`, UI `"F.Cu (Top)"`), so the match is by semantic
/// family, not exact string.
pub(super) fn layer_name_matches(name: &str, current: &str) -> bool {
    let family = |s: &str| -> (u8, u64) {
        if s.contains("Top") || s.contains("F.Cu") || s.contains("Front") {
            (0, 0)
        } else if s.contains("Bottom") || s.contains("B.Cu") || s.contains("Back") {
            (1, 0)
        } else {
            (
                2,
                s.trim_start_matches("In")
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .unwrap_or(0),
            )
        }
    };
    family(name) == family(current)
}

pub(super) fn rules_from_board(
    board: &oxide_types::pcb::PcbBoard,
) -> std::sync::Arc<oxide_rules::ConstraintManager> {
    let mut cm = oxide_rules::ConstraintManager::standard_default();
    if let Some(setup) = &board.setup {
        if setup.clearance > 0.0 {
            let clr_um = (setup.clearance * 1000.0).round() as i64;
            cm.add_rule(oxide_rules::DesignRule::Clearance(
                oxide_rules::ClearanceRule::new(oxide_rules::RuleScope::Global, clr_um),
            ));
        }
        if setup.trace_width > 0.0 || setup.track_min_width > 0.0 {
            let min_w = ((setup.track_min_width.max(0.1)) * 1000.0).round() as i64;
            let pref_w = ((setup.trace_width.max(0.25)) * 1000.0).round() as i64;
            cm.add_rule(oxide_rules::DesignRule::Width(oxide_rules::WidthRule::new(
                oxide_rules::RuleScope::Global,
                min_w,
                pref_w,
                2000,
            )));
        }
    }
    std::sync::Arc::new(cm)
}
