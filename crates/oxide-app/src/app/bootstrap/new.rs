//! `Oxide::new` — initial application state + boot Task. Split from
//! `app/bootstrap.rs` as pure code motion.

use super::super::*;

use crate::canvas::CanvasSlot;
use crate::dock::{DockArea, PanelPosition};
use crate::panels::PanelKind;

impl Oxide {
    pub fn new() -> (Self, Task<Message>) {
        // Default panel layout — restored from disk if a previous
        // session persisted one, otherwise seeded with the Altium-ish
        // defaults: Projects + Components + Signal on the left,
        // Properties + Messages on the right, ERC on the bottom
        // (user's request — bottom is reserved for future log tails).
        let mut dock = match crate::fonts::read_dock_layout() {
            Some(saved) => saved,
            None => {
                // Which panels open, in tab order. *Where* each one
                // goes is `PanelPosition::default_for`, so the boot
                // layout and every later "open panel X" agree on one
                // home per kind (#641).
                let mut d = DockArea::new();
                // Phase 5.1 — the fresh-config layout is Altium's:
                // Projects pinned left, Properties right, Messages
                // bottom, editor centre (DesignSpace_ADD.webp). The
                // remaining boot panels follow `default_for` — one
                // home per kind, shared with every later "open panel X".
                d.seed_preset(crate::dock::DockPreset::Altium);
                for kind in [
                    PanelKind::Components,
                    PanelKind::Library,
                    PanelKind::Signal,
                    PanelKind::Erc,
                ] {
                    d.add_panel(PanelPosition::default_for(kind), kind);
                }
                d
            }
        };
        // Silence unused-mut when read_dock_layout returns Some.
        let _ = &mut dock;

        let sch_canvas = CanvasSlot::new();
        let mut pcb_canvas = crate::pcb_canvas::PcbCanvas::new();
        // Read the persisted GPU-render preference ONCE — each read is a full
        // `prefs.json` parse and three consumers need the same value: the
        // widget's effective flag (so the very first PCB frame honours the
        // saved toggle before the user opens Preferences) plus the
        // `ui_state.pcb_gpu_render` saved mirror and its Preferences draft.
        let pcb_gpu_render = crate::fonts::read_pcb_gpu_render_pref();
        pcb_canvas.gpu_render = pcb_gpu_render;
        // #629 — same shape for the three Symbol Editor settings: one read
        // each, feeding both the committed field and its Preferences draft.
        // Reading twice would be harmless today but invites the two to be
        // seeded from different parses of a file edited mid-launch.
        let symbol_grid_size_mm = crate::fonts::read_symbol_grid_size_mm_pref();
        let symbol_grid_style = crate::fonts::read_symbol_grid_style_pref();
        let symbol_pin_selection = crate::fonts::read_symbol_pin_selection_pref();
        // Default to the 50-mil Altium grid; user-set value overrides
        // through the prefs file (UX §1.5 — last-used grid persists).
        let grid_size_mm =
            crate::fonts::read_grid_size_mm_pref().unwrap_or(crate::canvas::grid::GRID_SIZES_MM[1]);
        let standard_lib_dir = helpers::find_standard_symbols_dir();
        let mut standard_libraries = standard_lib_dir
            .as_deref()
            .map(helpers::list_standard_libraries)
            .unwrap_or_default();
        if !standard_libraries.is_empty() {
            standard_libraries.insert(0, helpers::ALL_LIBRARIES.to_string());
        }

        // Keyboard shortcut profiles: prefer the user's saved set from
        // the OS config dir, else fall back to the bundled Altium /
        // Classic built-ins (which must always parse). The active
        // profile is compiled once here into a fast lookup table.
        //
        // An `Err` here never means "no shortcuts file" — `load_profile_set`
        // returns `Ok` when the path does not exist. It always means a file
        // IS there and could not be honoured, so the fallback set is missing
        // custom profiles the user still has on disk. Booting with working
        // keys is right, but the reason has to survive: it raises the
        // Preferences banner and arms the backup-before-save guard that stops
        // the next Apply from writing the fallback over their file (#595).
        let (keymap_profiles, keymap_load_error) = match crate::keymap::load_profile_set() {
            Ok(set) => (set, None),
            Err(error) => (
                crate::keymap::ShortcutProfileSet::built_ins()
                    .expect("bundled keyboard shortcut profiles must parse"),
                Some(error.to_string()),
            ),
        };
        // Reported at `Error` level, once: the default filter is
        // `LevelFilter::Info` (`crate::diagnostics`), so `warn!` / `debug!`
        // would never reach the user's Messages panel — and this is one step
        // away from losing every shortcut they have customised.
        if let Some(error) = keymap_load_error.as_deref() {
            tracing::error!(
                target: "oxide::keymap",
                path = %crate::keymap::config_path()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "<no config directory>".to_string()),
                error = error,
                "saved keyboard shortcuts could not be loaded; the bundled built-in \
                 profiles are in use for this session and the file on disk was left \
                 untouched — repair or delete it to load your own profiles again"
            );
        }
        // The prefs file's own health (#602). Every `read_*_pref` above
        // has just swallowed this same failure with `.ok()` and handed
        // back its default, so by this line the whole UI is already
        // showing factory settings — and `update_prefs_json` will refuse
        // every write for the rest of the session to keep the bytes
        // repairable. Neither half is visible without asking, so ask
        // once and carry the answer to the Preferences banner.
        //
        // `main.rs` installs the logger and takes the first prefs read
        // (which is what runs `migrate_legacy_prefs`) before `Oxide::new`
        // is called, so this probe sees the post-migration file and its
        // log line is not emitted into a missing subscriber.
        let prefs_load_error = crate::fonts::check_prefs_file()
            .err()
            .map(|error| error.to_string());
        // `Error` level for the same reason as the keymap report above:
        // the default filter is `LevelFilter::Info` (`crate::diagnostics`),
        // so `warn!` / `debug!` would never reach the user's Messages
        // panel — and this is every preference they have, not saving.
        if let Some(error) = prefs_load_error.as_deref() {
            tracing::error!(
                target: "oxide::prefs",
                path = %crate::fonts::prefs_file_path().display(),
                error = error,
                "the preferences file could not be loaded; every preference is showing \
                 its default and no change will be saved while it stays that way — the \
                 file itself was left untouched, so repair it by hand or use \
                 Preferences to start a fresh one beside it"
            );
        }
        let active_keymap = keymap_profiles.compile_active();
        // Working copy for the Preferences ▸ Keyboard Shortcuts pane.
        // Re-seeded from `keymap_profiles` every time the window opens,
        // so this initial clone just keeps the pane renderable before
        // the first open.
        let keymap_editor = crate::keymap::KeymapEditorModel::new(keymap_profiles.clone());

        // Phase 5 task 2 — the BOUNDED re-pour job channel. Copper-edit
        // sites `try_send` re-pour jobs here; `finish_update` drains
        // them into `Task::perform` + `spawn_blocking` pours. The cap
        // coalesces edit bursts; the dirty-zone set stays the source of
        // truth, so a dropped job is re-queued, never lost.
        let (repour_tx, repour_rx) =
            tokio::sync::mpsc::channel(crate::app::handlers::zones::REPOUR_QUEUE_CAP);

        let mut app = Self {
            ui_state: UiState {
                // Persisted user-toggleable state (UX §1.5). Reads
                // fall back to defaults when the prefs file is absent
                // or the key missing — same as a fresh install.
                theme_id: crate::fonts::read_theme_pref(),
                unit: crate::fonts::read_unit_pref(),
                grid_visible: crate::fonts::read_grid_visible_pref(),
                flythrough: false,
                flythrough_yaw: std::f32::consts::FRAC_PI_4,
                last_layer_state: None,
                snap_enabled: crate::fonts::read_snap_enabled_pref(),
                cursor_x: 0.0,
                cursor_y: 0.0,
                zoom: 100.0,
                grid_size_mm,
                visible_grid_mm: 1.27,
                hotspot_snap: oxide_types::snap::HotspotSnapMode::default(),
                // ── S1 (seamless-UX plan) — display/placement state ──
                negative_view: false,
                translucent: false,
                view_back_stack: Vec::new(),
                snap_off_toggle_prev: None,
                merge_parallel: false,
                conflict_resolution_mode: 0,
                diffpair_gap_index: 0,
                maximize_editor: false,
                chord_pending_single: None,
                via_size_source_index: 0,
                diffpair_trace_index: 0,
                routing_connection_index: 0,
                cursor_prefers_track: false,
                arc_radius_mm: 0.0,
                sheet_entry_io_type: false,
                sheet_entry_order_reversed: false,
                ui_font_name: crate::fonts::read_ui_font_pref(),
                component_classes: crate::fonts::read_component_classes_pref(),
                preferences_draft_component_classes: crate::fonts::read_component_classes_pref(),
                keymap_profiles,
                active_keymap,
                keymap_pending_sequence: Vec::new(),
                keymap_pending_target: None,
                canvas_font_name: crate::fonts::DEFAULT_CANVAS_FONT.to_string(),
                canvas_font_size: 11.0,
                canvas_font_bold: false,
                canvas_font_italic: false,
                left_width: 240.0,
                right_width: 220.0,
                bottom_height: 120.0,
                window_size: (1400.0, 900.0),
                main_window_scale: 1.0,
                panel_list_open: false,
                preferences_open: false,
                keyboard_shortcuts_open: false,
                rules_modal_open: false,
                rules_modal_category: None,
                design_rules: crate::panels::rules_modal::default_design_rules(),
                alt_menu_open: None,
                find_similar: None,
                first_run_tour_open: !crate::fonts::read_first_run_tour_dismissed(),
                find_replace: crate::find_replace::FindReplaceState::default(),
                preferences_nav: crate::preferences::PrefNav::Appearance,
                // #631 — seeded from the saved theme, not hardcoded. This
                // was harmless while nothing read the draft before the
                // dialog first opened (`seed_preferences_drafts_from_live`
                // fixed it there); the canvas now renders from it, so a
                // user whose saved theme is not Oxide would have opened
                // to the wrong canvas colours.
                preferences_draft_theme: crate::fonts::read_theme_pref(),
                preferences_draft_font: String::new(),
                power_port_style: crate::fonts::read_power_port_style_pref(),
                preferences_draft_power_port_style: crate::fonts::read_power_port_style_pref(),
                label_style: crate::fonts::read_label_style_pref(),
                preferences_draft_label_style: crate::fonts::read_label_style_pref(),
                multisheet_style: crate::fonts::read_multisheet_style_pref(),
                preferences_draft_multisheet_style: crate::fonts::read_multisheet_style_pref(),
                grid_style: crate::fonts::read_grid_style_pref(),
                preferences_draft_grid_style: crate::fonts::read_grid_style_pref(),
                hud_color_scheme: crate::fonts::read_hud_color_scheme_pref(),
                preferences_draft_hud_color_scheme: crate::fonts::read_hud_color_scheme_pref(),
                cursor_style: crate::fonts::read_cursor_style_pref(),
                cursor_color: crate::fonts::read_cursor_color_pref(),
                cursor_angle_deg: crate::fonts::read_cursor_angle_pref(),
                preferences_draft_cursor_style: crate::fonts::read_cursor_style_pref(),
                preferences_draft_cursor_color: crate::fonts::read_cursor_color_pref(),
                preferences_draft_cursor_angle_deg: crate::fonts::read_cursor_angle_pref(),
                measure_mode: None,
                measure_points: Vec::new(),
                retained_measurements: Vec::new(),
                measure_next_id: 1,
                snap_targets: crate::fonts::read_snap_targets_pref().targets(),
                preferences_draft_snap_targets: crate::fonts::read_snap_targets_pref().targets(),
                pcb_gpu_render,
                preferences_draft_pcb_gpu_render: pcb_gpu_render,
                symbol_grid_size_mm,
                preferences_draft_symbol_grid_size_mm: symbol_grid_size_mm,
                symbol_grid_style,
                preferences_draft_symbol_grid_style: symbol_grid_style,
                symbol_pin_selection,
                preferences_draft_symbol_pin_selection: symbol_pin_selection,
                preferences_theme_status: String::new(),
                preferences_keymap_editor: keymap_editor,
                preferences_keymap_status: String::new(),
                keymap_load_error,
                // #603 — probed independently of `keymap_load_error`,
                // because the backup outlives the failure that produced
                // it and must stay reachable after a successful save
                // clears the banner.
                keymap_backup: crate::keymap::existing_backup_profiles_path()
                    .map(|bak| bak.display().to_string()),
                prefs_load_error,
                preferences_prefs_status: String::new(),
                preferences_keymap_search: String::new(),
                preferences_keymap_recorder: None,
                preferences_dirty: false,
                preferences_dirty_sticky: false,
                custom_theme: None,
                rename_dialog: None,
                remove_dialog: None,
                project_close_confirm: None,
                app_quit_confirm: None,
                project_options: None,
                enable_version_control: None,
                grid_properties: None,
                selection_filter_custom: None,
                erc_violations: Vec::new(),
                erc_violations_by_path: std::collections::HashMap::new(),
                erc_focus_global_index: None,
                project_netlist: None,
                erc_severity_override: crate::fonts::read_erc_severity_overrides(),
                net_colors: std::collections::HashMap::new(),
                auto_focus: false,
                net_highlight: std::collections::HashSet::new(),
                cross_select_mode: false,
                annotate_dialog_open: false,
                annotate_order: crate::app::state::AnnotateOrder::AcrossThenDown,
                erc_dialog_open: false,
                annotate_reset_confirm: false,
                modal_offsets: std::collections::HashMap::new(),
                modal_dragging: None,
                tab_dragging: None,
                main_window_id: None,
                windows: std::collections::HashMap::new(),
                passive_calculator: oxide_widgets::passive_calculator::CalculatorControl::default(),
                passive_calculator_open: false,
                command_registry: crate::ui_catalog::CommandRegistry::with_live_defaults(),
                altium_catalog_modal: crate::altium_catalog_modal::AltiumCatalogModalState::default(
                ),
                move_selection: crate::app::state::MoveSelectionState::default(),
                align_dialog: None,
                net_color_palette_open: false,
                parameter_manager_open: false,
                reorder_picker: None,
                pin_matrix_overrides: crate::fonts::read_pin_matrix_overrides(),
                annotate_locked: std::collections::HashSet::new(),
                selection_mode: crate::schematic_runtime::hit_test::SelectionMode::default(),
                pending_net_color: None,
                wire_color_overrides: std::collections::HashMap::new(),
                lasso_polygon: None,
                net_color_undo: Vec::new(),
                net_color_custom: crate::app::state::NetColorCustomState::default(),
                command_palette: crate::app::command_palette::CommandPaletteState::default(),
                file_picker: crate::app::FilePickerState::default(),
                a11y_bridge: oxide_a11y::atspi::AtspiBridge::from_env(),
            },
            document_state: DocumentState {
                dock,
                tabs: vec![],
                active_tab: 0,
                engines: std::collections::HashMap::new(),
                pcb_engines: std::collections::HashMap::new(),
                symbol_editors: std::collections::HashMap::new(),
                footprint_editors: std::collections::HashMap::new(),
                pad_clipboard: None,
                multiboard_system: None,
                active_path: None,
                projects: Vec::new(),
                active_project: None,
                dirty_paths: std::collections::HashSet::new(),
                next_project_id: 0,
                panel_ctx: crate::panels::PanelContext {
                    projects: Vec::new(),
                    sym_count: 0,
                    wire_count: 0,
                    label_count: 0,
                    junction_count: 0,
                    child_sheets: vec![],
                    has_schematic: false,
                    has_pcb: false,
                    burn_net_proposals: Vec::new(),
                    placement_proposals: Vec::new(),
                    via_advice: Vec::new(),
                    selected_via: None,
                    flex_substacks: Vec::new(),
                    flex_notes: Vec::new(),
                    pcb_view_layers: Vec::new(),
                    paper_size: "A4".to_string(),
                    lib_symbol_count: 0,
                    lib_symbol_names: vec![],
                    placed_symbols: vec![],
                    quicknav: Vec::new(),
                    tokens: oxide_types::theme::theme_tokens(crate::fonts::read_theme_pref()),
                    theme_id: crate::fonts::read_theme_pref(),
                    unit: Unit::Mm,
                    grid_visible: true,
                    snap_enabled: true,
                    grid_size_mm: 1.27,
                    visible_grid_mm: 1.27,
                    // Overwritten from `ui_state.symbol_grid_style` once
                    // the app value is assembled, below.
                    symbol_grid_style: crate::render_config::GridStyle::Dots,
                    hotspot_snap: oxide_types::snap::HotspotSnapMode::default(),
                    ui_font_name: crate::fonts::read_ui_font_pref(),
                    component_classes: crate::fonts::read_component_classes_pref(),
                    canvas_font_name: crate::fonts::DEFAULT_CANVAS_FONT.to_string(),
                    canvas_font_size: 11.0,
                    canvas_font_bold: false,
                    canvas_font_italic: false,
                    canvas_font_popup_open: false,

                    properties_tab: 0,
                    standard_libraries,
                    active_library: None,
                    library_symbols: vec![],
                    selected_component: None,
                    selected_pins: vec![],
                    selected_lib_symbol: None,
                    components_split: 250.0,
                    project_tree: vec![],
                    project_tree_selected: None,
                    library_row_detail: None,
                    selection_count: 0,
                    selected_uuid: None,
                    selected_kind: None,
                    selected_footprint: None,
                    selection_info: vec![],
                    drawing_edit_buf: std::collections::HashMap::new(),
                    drawing_edit_buf_for: None,
                    selected_drawing: None,
                    selected_child_sheet: None,
                    child_sheet_border_picker_open: false,
                    child_sheet_fill_picker_open: false,
                    child_sheet_border_advanced_open: false,
                    child_sheet_fill_advanced_open: false,
                    child_sheet_stroke_width_buf: None,
                    component_filter: crate::fonts::read_component_filter(),
                    copilot_prompt_input: String::new(),
                    copilot_messages: Vec::new(),
                    collapsed_sections: std::collections::HashSet::new(),
                    pre_placement: None,
                    erc_diagnostics: Vec::new(),
                    erc_focus_index: None,
                    diagnostics_level: crate::diagnostics::configured_level_label().to_string(),
                    diagnostics: crate::diagnostics::recent_entries(),
                    selection_filters: crate::active_bar::SelectionFilter::ALL
                        .iter()
                        .copied()
                        .collect(),
                    custom_filter_presets: crate::fonts::read_custom_filter_presets(),
                    active_custom_filter_tab: 0,
                    footprint_filter_presets: crate::fonts::read_footprint_filter_presets(),
                    page_format_mode: crate::panels::PageFormatMode::default(),
                    margin_vertical: 1,
                    margin_horizontal: 1,
                    page_origin: crate::panels::PageOrigin::default(),
                    custom_paper_w_mm: 297.0,
                    custom_paper_h_mm: 210.0,
                    sheet_color: crate::panels::SheetColor::default(),
                    symbol_editor: None,
                    footprint_editor: None,
                    history: crate::panels::history::HistoryPanelState::default(),
                    waveform_state: crate::panels::waveform::WaveformPanelState::default(),
                    telecom_state: crate::panels::telecom::TelecomPanelState::default(),
                    mcu_console_state: crate::panels::mcu_console::McuConsolePanelState::default(),
                    sim_dashboard_state:
                        crate::panels::simulation_dashboard::SimDashboardPanelState {
                            // E5: the persisted persona seeds the dashboard
                            // selection (empty in test-redirect mode →
                            // first catalogue entry via the view).
                            selected_persona: crate::fonts::read_sim_persona_pref(),
                            ..Default::default()
                        },
                    harness_state: crate::panels::harness::HarnessPanelState::default(),
                    repl_state: crate::panels::repl::ReplPanelState::default(),
                    drc_violations: Vec::new(),
                    drc_has_run: false,
                    // Phase 5 task 4 — island/sliver verdict markers
                    // (Messages panel, click-to-zoom). Populated by the
                    // debounced re-pour completion.
                    pour_verdicts: Vec::new(),
                    // Phase 5 task 6 — per-layer copper-balance report.
                    // Recomputed after every re-pour.
                    copper_balance: Vec::new(),
                    active_bom_sort: (0, true),
                    variant_state: crate::panels::variants::VariantManagerState::default(),
                    footprint_wizard_state:
                        crate::panels::footprint_wizard::FootprintWizardState::default(),
                    pin_swap_state: crate::panels::pin_swap::PinSwapState::default(),
                    sch_list_filter: String::new(),
                    outjob_last_status: None,
                    net_class_profile: "Standard".to_string(),
                    ai_diff_items: Vec::new(),
                    pcb_panel_mode: 0,
                    pcb_filter_query: String::new(),
                    pcb_panel_data: Default::default(),
                    undo_list: Default::default(),
                    multiboard_system: None,
                    testpoints: Vec::new(),
                },
                pending_ai_proposal: None,
                history: crate::panels::history::HistoryPanelState::default(),
                standard_lib_dir,
                loaded_lib: std::collections::HashMap::new(),
                preview: None,
                pending_pdf_options: None,
                pending_pdf_files: None,
                pending_bom_options: None,
                error_notice: None,
                pending_recoveries: crate::app::autosave::list_recoveries(
                    &crate::app::autosave::recovery_dir(),
                ),
                netlist_incomplete_prompt: None,
                bom_preview: None,
                pending_git_commits: Vec::new(),
                inflight_git_commits: std::collections::HashSet::new(),
                pending_opens: std::collections::HashSet::new(),
                // Phase 5 — dirty-zone tracking + debounced re-pour.
                zone_tracker: pcb_geom::dirty_zones::ZoneDirtyTracker::new(),
                repour_tx,
                repour_rx,
                repour_in_flight: 0,
            },
            interaction_state: InteractionState {
                current_tool: Tool::Select,
                via_type: oxide_types::pcb::ViaType::Through,
                canvas: sch_canvas,
                canvases: std::collections::HashMap::new(),
                pcb_canvas,
                dragging: None,
                drag_start_pos: None,
                drag_start_size: 0.0,
                tab_drag_origin: None,
                wire_points: Vec::new(),
                wire_drawing: false,
                arc_points: Vec::new(),
                polyline_points: Vec::new(),
                shape_anchor: None,
                clipboard_wires: Vec::new(),
                clipboard_buses: Vec::new(),
                clipboard_labels: Vec::new(),
                clipboard_symbols: Vec::new(),
                clipboard_junctions: Vec::new(),
                clipboard_no_connects: Vec::new(),
                clipboard_text_notes: Vec::new(),
                draw_mode: DrawMode::default(),
                editing_text: None,
                context_menu: None,
                project_tree_context_menu: None,
                grid_picker: None,
                tab_context_menu: None,
                context_submenu: None,
                pending_submenu: None,
                submenu_launcher_hovered: None,
                submenu_panel_hovered: false,
                submenu_unhovered_since: None,
                last_mouse_pos: (0.0, 0.0),
                last_tree_click: None,
                active_bar_menu: None,
                selection_filters: crate::active_bar::SelectionFilter::ALL
                    .iter()
                    .copied()
                    .collect(),
                pcb_panel_mode: 0,
                pcb_filter_query: String::new(),
                custom_filter_presets: crate::fonts::read_custom_filter_presets(),
                active_custom_filter_tab: 0,
                footprint_filter_presets: crate::fonts::read_footprint_filter_presets(),
                selection_slots: std::array::from_fn(|_| Vec::new()),
                selection_memory_cursor: 0,
                last_tool: std::collections::HashMap::new(),
                pending_power: None,
                pending_port: None,
                hover_symbol_uuid: None,
                hover_started_at: None,
                hover_screen_pos: None,
            },
            library: crate::library::LibraryState::default(),
        };
        // v0.9 Stage 9: load + mount globally-configured libraries
        // before the first frame so the Components Panel's Global
        // section is populated from the get-go.
        app.library.global_libraries =
            crate::panels::components_panel::global_prefs::load_and_mount_all(&mut app.library);
        // #630 — seed the two render surfaces that consume a grid style
        // from the saved preferences. Everything else the old
        // `render_config` global carried (canvas font/size/style, power
        // port / label / multisheet style) had no reader in any draw
        // path, so there is nothing left to seed.
        app.document_state.panel_ctx.symbol_grid_style = app.ui_state.symbol_grid_style;

        // Multi-window (Phase 1): open the main OS window here. Phase 2
        // will open additional windows on demand when the user drags a
        // modal off the main window, and Phase 3 will do the same for
        // undocked tabs. The returned Task produces the settled Id once
        // winit confirms the window is mapped.
        let (main_id, open_task) = iced::window::open(iced::window::Settings {
            size: iced::Size::new(1400.0, 900.0),
            maximized: true,
            icon: super::bundled_window_icon(),
            // Borderless main window: the custom chrome in
            // `Oxide::view_main_window_chrome` supplies wordmark +
            // menus + drag zone + search bar + min/max/close. Edge
            // resize handles inside `view_main_for` add 6 px strips
            // that call `iced::window::drag_resize` per direction so
            // the user can still drag-resize the window.
            decorations: false,
            #[cfg(target_os = "linux")]
            platform_specific: iced::window::settings::PlatformSpecific {
                application_id: "org.oxide-eda.Oxide".to_string(),
                ..Default::default()
            },
            ..Default::default()
        });
        app.ui_state.main_window_id = Some(main_id);
        let mut boot_task = open_task.map(|id| Message::Window(WindowMsg::MainWindowOpened(id)));

        // Altium drop-in parity D1: accept file path from command line arguments
        // e.g. `oxide project.snxprj` or `oxide board.snxpcb`
        for arg in std::env::args().skip(1) {
            if arg == "--view-3d" {
                app.interaction_state.pcb_canvas.start_in_3d.set(true);
                app.interaction_state
                    .pcb_canvas
                    .view_mode_3d_mirror
                    .set(true);
            } else if !arg.starts_with('-') {
                let raw_path = std::path::PathBuf::from(arg);
                if raw_path.exists() {
                    let path = std::fs::canonicalize(&raw_path).unwrap_or(raw_path);
                    let doc_task = app.handle_document_file_opened(Some(path));
                    boot_task = Task::batch([boot_task, doc_task]);
                } else {
                    let err = anyhow::anyhow!(
                        "Cannot open '{}': file not found or broken symlink",
                        raw_path.display()
                    );
                    crate::diagnostics::log_error("CLI open failed", &err);
                }
            }
        }

        (app, boot_task)
    }
}
