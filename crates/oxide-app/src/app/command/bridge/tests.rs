
    use super::*;
    use std::collections::HashSet;
    use crate::keymap::metadata_for;

    /// `core_to_message`'s own source, embedded at compile time so the
    /// guard below scans the exact arms it checks instead of a
    /// hand-kept duplicate list ("kept in step" copies are banned).
    const BRIDGE_SRC: &str = include_str!("mod.rs");

    /// The `core_to_message` match block alone, cut out of `src`.
    ///
    /// Load-bearing: `BRIDGE_SRC` is the WHOLE file, tests included, and
    /// this module now holds `UNMAPPED_CATALOG_IDS` — 59 string literals
    /// on lines that start with `"`. Scanning the whole file would read
    /// every one of them as a bridge arm and quietly invert the ratchet.
    fn match_block(src: &str) -> &str {
        let start = src
            .find("let message = match command.as_str() {")
            .expect("core_to_message's match block moved — update match_block");
        let rest = &src[start..];
        // Ends at an explicit marker rather than at the fallthrough arm's
        // text, which has already changed shape once. Everything after it
        // — `log_unmapped`'s message literals, the pinned id list — must
        // stay out of the scan.
        let end = rest
            .find("BRIDGE_ARMS_END")
            .expect("the BRIDGE_ARMS_END marker is gone — restore it in core_to_message");
        &rest[..end]
    }

    /// Pull every quoted command-id literal out of `src`'s match-arm
    /// lines (each starts, once trimmed, with `"` or — on a wrapped
    /// multi-id arm — with `|`). Deliberately tiny, no regex dependency
    /// — mirrors `keymap::menu_command_tests`'s `ids_from_call`.
    /// Every id `core_to_message` can resolve: the match arms it names
    /// literally, plus the Active Bar table its fallthrough consults.
    /// A source scan alone would miss the table and report all 59 Active
    /// Bar commands as dead.
    fn resolvable_command_ids(src: &str) -> HashSet<String> {
        let mut ids: HashSet<String> = bridged_command_ids(src).into_iter().collect();
        ids.extend(crate::app::command::active_bar::command_ids().map(str::to_string));
        ids
    }

    fn bridged_command_ids(src: &str) -> Vec<String> {
        let mut ids = Vec::new();
        for line in match_block(src).lines() {
            // Once an arm lists enough ids to pass the width limit,
            // rustfmt puts each one on its own line starting with `|`.
            // Reading only `"`-lines drops those ids, and the ratchet
            // then reports live commands as dead — it fails loudly
            // rather than silently, but it still fails.
            let trimmed = line.trim_start();
            if !trimmed.starts_with('"') && !trimmed.starts_with('|') {
                continue;
            }
            // Only the pattern side of an arm can name a command id.
            // Everything past `=>` is the body — a trailing comment or a
            // `&str` argument there is not an id, and scanning it would
            // mark a command bridged that has no arm. That failure is
            // SILENT: the ratchet would pass while the shortcut stays
            // dead, which is the one thing it exists to prevent.
            let mut rest = trimmed.split_once("=>").map_or(trimmed, |(head, _)| head);
            while let Some(open) = rest.find('"') {
                let after = &rest[open + 1..];
                match after.find('"') {
                    Some(close) => {
                        ids.push(after[..close].to_string());
                        rest = &after[close + 1..];
                    }
                    None => break,
                }
            }
        }
        ids
    }

    /// Drift guard: every id `core_to_message` matches must resolve in
    /// the command catalog via [`metadata_for`]. `menu_command_tests`
    /// guards the menu *views*; this is the analogous guard for the
    /// bridge itself, which nothing scanned before this slice.
    #[test]
    fn every_bridged_command_id_resolves_in_the_catalog() {
        let ids = bridged_command_ids(BRIDGE_SRC);
        assert!(
            ids.len() >= 59,
            "bridge scan found only {} command ids — core_to_message's \
             match arms may have drifted from this source scan",
            ids.len()
        );

        let orphans: Vec<String> = ids
            .into_iter()
            .filter(|id| {
                AppCommandId::new(id.as_str())
                    .ok()
                    .and_then(|command| metadata_for(&command))
                    .is_none()
            })
            .collect();

        assert!(
            orphans.is_empty(),
            "core_to_message maps command ids with no CommandMetadata \
             entry (add them to keymap/catalog): {orphans:?}"
        );
    }

    /// Catalog ids that `core_to_message` has no arm for, as measured on
    /// `trunk` @ `f211e7d1` (2026-07-25). Every one of them is bound to a
    /// trigger in the shipped `assets/keyboard-shortcuts/{altium,classic}.toml`
    /// — 72 by a key sequence, 3 by a pointer gesture — so the user presses
    /// the key, `take_keymap_match` consumes the stroke, and nothing happens.
    ///
    /// This list may only SHRINK. Adding a catalog entry without a bridge
    /// arm, or deleting an arm, fails `unmapped_command_ids_only_shrink`.
    /// Wiring one up means deleting its line here, in the same commit.
    ///
    /// The 64 are a mix, and the distinction decides the fix:
    /// - **unimplemented** — the catalog entry and the binding are the only
    ///   occurrences in the tree (`measure_distance`, `break_wire`,
    ///   `place_global_label`, `place_hierarchical_label`,
    ///   `repeat_last_item`, `rubber_stamp_copy`). A feature, not an arm.
    ///   This is most of what is left. It also covers ids whose obvious
    ///   target turns out to be a STUB: `next_grid` looks wirable to
    ///   `Ui(GridCycle)`, but that handler only calls `clear_bg_cache()`
    ///   and cycles nothing, so the arm would trade a logged warning for
    ///   a silent no-op. Read the handler body, not just its existence.
    /// - **needs an argument** — the target `Message` carries data this
    ///   entry point cannot supply. `select_expand_connection` wants
    ///   `SelectionRequest::SelectConnected { world_x, world_y }`, and a
    ///   bare id has no cursor. Unblocked by `dispatch(id, args)` (#367),
    ///   not by a match arm.
    /// - **not addressable from a bare id** — the operation exists but
    ///   only in a form this entry point cannot name. `DockMessage` does
    ///   have `ClosePanel` and `ToggleCollapse`, but both are addressed
    ///   by `(PanelPosition, index)`, and no kind-addressed toggle
    ///   exists — so every `toggle_*_panel` id could only ever open,
    ///   never toggle. `unselect_all` is stranded for the neighbouring
    ///   reason: every `selected.clear()` in the tree is a step inside
    ///   some larger operation, never a message of its own.
    ///
    /// Full analysis:
    /// `docs/audit/command-registry-action-surface-2026-07-25.md` §5.
    #[rustfmt::skip]
    const UNMAPPED_CATALOG_IDS: &[&str] = &[
        "align_components",
        "autoplace_fields",
        "close_active_document", "copy_attributes_or_add_vertex", "cycle_fast_grid",
        "cycle_snap_grid_backward", "cycle_wiring_mode", "drag_keep_connections",
        "draw_hierarchical_sheet", "edit_footprint_field",
        "edit_library_symbol", "edit_object_properties", "edit_reference_designator",
        "edit_selected_symbol_in_symbol_editor",
        "edit_text_in_place", "edit_value", "fast_grid_1", "fast_grid_2", "find_next",
        "find_previous", "import_graphics", "leave_sheet",
        // B3: OrCAD X `Manage Bends` — now has a real arm above (the
        // Layer Stack panel); the engines already exist
        // (`oxide_renderer::rigid_flex` IPC-2223 rules +
        // `oxide_physics::kinematics` folding solver).
        "navigate_up_hierarchy", "next_document_tab",
        "next_grid", "next_sheet", "open_datasheet",
        "place_design_block",
        "place_global_label", "place_hierarchical_label", "place_ieee_symbol",
        "place_junction",
        "place_power_symbol",
        "place_probe",
        "previous_document_tab", "previous_grid",
        "previous_sheet", "refresh_view", "repeat_last_item",
        "reset_local_coordinates", "rubber_stamp_copy", "select_expand_connection",
        "select_node_or_connection_item", "select_overlapped",
        "sheet_navigation_back", "sheet_navigation_forward",
        "switch_segment_posture", "toggle_floating_panels",
        "toggle_properties_panel", "toggle_schematic_filter_panel",
        "toggle_schematic_list_panel", "toggle_search_panel",
        "undo_last_segment", "unselect_all", "zoom_in_at_cursor", "zoom_out_at_cursor",
        "zoom_to_selection_area",
    ];

    /// Coverage ratchet: the set of catalog ids with no dispatch arm may
    /// only shrink.
    ///
    /// The bridge's `_ => return None` fallthrough makes an unmapped id
    /// indistinguishable from a mapped one at the call site — the keymap
    /// resolves it, consumes the stroke, and no-ops. Nothing measured that
    /// gap before this test, so it grew to 75 of 134 unnoticed before anything measured it.
    ///
    /// Deliberately two assertions rather than one set equality: the
    /// "no longer unmapped" direction is a fix and gets its own message
    /// telling you to update the list, while the "newly unmapped"
    /// direction is the regression this exists to catch.
    #[test]
    fn unmapped_command_ids_only_shrink() {
        let bridged = resolvable_command_ids(BRIDGE_SRC);
        let pinned: HashSet<&str> = UNMAPPED_CATALOG_IDS.iter().copied().collect();

        let newly_unmapped: Vec<&'static str> = crate::keymap::all_command_ids()
            .filter(|id| !bridged.contains(*id) && !pinned.contains(id))
            .collect();
        assert!(
            newly_unmapped.is_empty(),
            "these command ids are in the catalog with no core_to_message \
             arm, and are not pinned: {newly_unmapped:?}. A catalog entry \
             whose key binding silently no-ops is a dead shortcut — add the \
             dispatch arm, or add the id to UNMAPPED_CATALOG_IDS with a note \
             saying why it cannot be wired yet."
        );

        let now_mapped: Vec<&str> = UNMAPPED_CATALOG_IDS
            .iter()
            .copied()
            .filter(|id| bridged.contains(*id))
            .collect();
        assert!(
            now_mapped.is_empty(),
            "these ids now have a dispatch arm but are still pinned as \
             unmapped: {now_mapped:?}. Delete them from \
             UNMAPPED_CATALOG_IDS in the same commit that wires them up — \
             the ratchet only means anything if it tightens."
        );
    }

    /// The ratchet proves the seven ids this slice drained now *resolve*;
    /// it cannot tell a right arm from a wrong one. A typo that sent
    /// `place_no_connect` to `Tool::Wire` would leave the ratchet green
    /// and the shortcut quietly drawing wires, so pin each target here.
    #[test]
    fn the_newly_wired_ids_reach_their_named_messages() {
        fn resolve(id: &str) -> Message {
            let command = AppCommandId::new(id).expect("a catalog id is a valid AppCommandId");
            core_to_message(&command).unwrap_or_else(|| panic!("'{id}' no longer resolves"))
        }

        assert!(matches!(
            resolve("draw_graphic_line"),
            Message::Tool(ToolMessage::SelectTool(Tool::Line))
        ));
        assert!(matches!(
            resolve("edit_selected_object_properties"),
            Message::Menu(MenuMessage::OpenPropertiesPanel)
        ));
        assert!(matches!(
            resolve("open_schematic_preferences"),
            Message::Preferences(PreferencesMsg::Open)
        ));
        assert!(matches!(
            resolve("place_no_connect"),
            Message::Tool(ToolMessage::SelectTool(Tool::NoConnect))
        ));
        assert!(matches!(
            resolve("place_wire_to_bus_entry"),
            Message::Tool(ToolMessage::SelectTool(Tool::BusEntry))
        ));
        // `ExportBom`, not the `GenerateBom` stub — pinned because the
        // two are one variant apart and the wrong one is silent.
        assert!(matches!(
            resolve("report_manager_bom"),
            Message::Menu(MenuMessage::ExportBom)
        ));
        assert!(matches!(
            resolve("zoom_to_all_objects"),
            Message::CanvasEvent(CanvasEvent::FitAll)
        ));
        // Phase 8 parity: center-on-cursor and move-object now resolve.
        assert!(matches!(
            resolve("center_on_cursor"),
            Message::CanvasEvent(CanvasEvent::FitAll)
        ));
        assert!(matches!(
            resolve("move_object"),
            Message::Selection(crate::app::selection_request::SelectionRequest::ArmDrag)
        ));
        // J4 — Find Similar Objects (Shift+F) and selection-memory cycling.
        assert!(matches!(
            resolve("find_similar_objects"),
            Message::Selection(crate::app::selection_request::SelectionRequest::FindSimilar)
        ));
        assert!(matches!(
            resolve("selection_memory"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::CycleSelectionMemory
            )
        ));
        // J5 — net highlight + related objects + clear + stepping + cross-select.
        assert!(matches!(
            resolve("highlight_net_under_cursor"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::HighlightNetUnderCursor
            )
        ));
        assert!(matches!(
            resolve("highlight_related_net_objects"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::HighlightRelatedNetObjects
            )
        ));
        assert!(matches!(
            resolve("clear_net_highlighting"),
            Message::Selection(crate::app::selection_request::SelectionRequest::ClearNetHighlight)
        ));
        assert!(matches!(
            resolve("next_highlighted_net_item"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::NextHighlightedNetItem
            )
        ));
        assert!(matches!(
            resolve("previous_highlighted_net_item"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::PreviousHighlightedNetItem
            )
        ));
        assert!(matches!(
            resolve("toggle_cross_select_mode"),
            Message::Selection(
                crate::app::selection_request::SelectionRequest::ToggleCrossSelectMode
            )
        ));
    }

    /// The pinned ids must still exist in the catalog, so the list cannot
    /// rot into a set of names that no longer mean anything.
    #[test]
    fn pinned_unmapped_ids_still_exist_in_the_catalog() {
        let catalog: HashSet<&str> = crate::keymap::all_command_ids().collect();
        let stale: Vec<&str> = UNMAPPED_CATALOG_IDS
            .iter()
            .copied()
            .filter(|id| !catalog.contains(id))
            .collect();
        assert!(
            stale.is_empty(),
            "UNMAPPED_CATALOG_IDS names ids that are no longer in the \
             catalog: {stale:?}. Remove them from the pinned list."
        );
    }

    /// The diagnostics ring is one process-wide `Mutex<VecDeque<_>>`
    /// (`diagnostics.rs`), and cargo runs the `oxide-app --lib` tests in
    /// parallel threads. The two reporting tests below both read it around
    /// an action, so they have to take turns — otherwise one sees the
    /// other's record land between its `before` and its assert.
    ///
    /// Poison is recovered rather than propagated: a panic in one of these
    /// two is a real failure to report, not a reason to fail the other one
    /// for an unrelated reason.
    fn serial() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Records currently in the ring that name this command id.
    ///
    /// Counting *total* entries instead would make these tests depend on
    /// whatever else the binary happened to log in a neighbouring thread —
    /// which is exactly how the first version of
    /// `asking_whether_a_command_resolves_reports_nothing` failed in CI
    /// (`left: 2, right: 1`). The claim under test is about records naming
    /// this id, so count those.
    fn records_naming(id: &str) -> usize {
        let needle = format!("command '{id}'");
        crate::diagnostics::recent_entries()
            .iter()
            .filter(|entry| entry.message.contains(&needle))
            .count()
    }

    /// #619 — a query must not narrate. The palette filters its rows by
    /// asking whether each catalog id resolves; routing that through the
    /// dispatch entry point put one warning per unmapped id into the
    /// Messages panel on every rebuild — 2432 records in one observed
    /// session, against a 200-entry ring buffer, so every real
    /// diagnostic was evicted before it could be read.
    #[test]
    fn asking_whether_a_command_resolves_reports_nothing() {
        // Arrange — an id the catalog carries with no dispatch arm, i.e.
        // exactly what the palette filters out.
        let _guard = serial();
        let _ = crate::diagnostics::init_logging();
        let id: &str = UNMAPPED_CATALOG_IDS
            .first()
            .expect("the pinned list is non-empty while any id is unmapped");
        let command = AppCommandId::new(id).expect("a pinned id is a valid command id");
        let before = records_naming(id);

        // Act — the query, run as often as a few palette rebuilds would.
        for _ in 0..25 {
            assert!(
                !is_dispatchable(&command),
                "{id} is pinned as unmapped, so it must not resolve"
            );
        }

        // Assert
        assert_eq!(
            records_naming(id),
            before,
            "asking whether `{id}` resolves must leave the Messages panel untouched"
        );
    }

    /// The other half: dispatching an unmapped command still reports, so
    /// the split silenced the query and not the failure.
    #[test]
    fn dispatching_an_unmapped_command_still_reports_it() {
        // Arrange
        let _guard = serial();
        let _ = crate::diagnostics::init_logging();
        let id: &str = UNMAPPED_CATALOG_IDS
            .first()
            .expect("the pinned list is non-empty while any id is unmapped");
        let command = AppCommandId::new(id).expect("a pinned id is a valid command id");
        let before = records_naming(id);

        // Act
        assert!(core_to_message(&command).is_none());

        // Assert — exactly one new record, so a future change that reports
        // the same failure twice is caught too.
        assert_eq!(
            records_naming(id),
            before + 1,
            "dispatching `{id}` must still say it did nothing"
        );
    }
