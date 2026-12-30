use super::super::*;
use super::footprint_ctx::build_footprint_editor_panel_ctx;
use super::symbol_ctx::build_symbol_editor_panel_ctx;

impl Oxide {
    /// F15 — When the active tab is a Library Browser AND a row is
    /// selected in that tab's browser state, build the
    /// Phase 5.3 — sync the selected PCB footprint for the Properties
    /// panel's object-properties branch: the FIRST selected footprint
    /// of the active board (Altium's single-selection object
    /// properties). `None` when no PCB is active or nothing selected.
    fn compute_selected_footprint(&self) -> Option<oxide_types::pcb::Footprint> {
        let engine = self.active_pcb_engine()?;
        let sel = engine
            .selected_items()
            .iter()
            .find(|s| s.kind == oxide_engine::SelectedPcbKind::Footprint)?;
        engine
            .board()
            .footprints
            .iter()
            .find(|f| f.uuid == sel.uuid)
            .cloned()
    }

    /// P1 #1 — sync the selected PCB via for the Properties panel's
    /// via-properties branch (back-drill depth, type, span): the
    /// FIRST selected via of the active board, mirroring
    /// [`compute_selected_footprint`]. `None` when no PCB is active
    /// or nothing selected.
    fn compute_selected_via(&self) -> Option<oxide_types::pcb::Via> {
        let engine = self.active_pcb_engine()?;
        let sel = engine
            .selected_items()
            .iter()
            .find(|s| s.kind == oxide_engine::SelectedPcbKind::Via)?;
        engine
            .board()
            .vias
            .iter()
            .find(|v| v.uuid == sel.uuid)
            .cloned()
    }

    /// [`crate::panels::LibraryRowDetail`] the Properties panel
    /// renders. Returns `None` for any other active tab kind, or
    /// when the browser tab has no row selected.
    fn compute_library_row_detail(&self) -> Option<crate::panels::LibraryRowDetail> {
        let active_tab = self
            .document_state
            .tabs
            .get(self.document_state.active_tab)?;
        let library_path = match &active_tab.kind {
            crate::app::TabKind::LibraryBrowser(p) => p.clone(),
            _ => return None,
        };
        let browser = self.library.library_browsers.get(&library_path)?;
        let table = browser.active_table.clone()?;
        let row_id = browser.selected_row?;
        let lib = self.library.library_at(&library_path)?;
        let row = lib
            .tables
            .get(&table)?
            .iter()
            .find(|r| oxide_library::RowId::from_uuid(r.row_id) == row_id)?;

        // A read failure and an absent UUID are different diagnoses.
        // Reporting "UUID not in mounted libraries" for a corrupt
        // `.snxsym` or a library server returning 500 sends the user
        // off to re-bind a perfectly good UUID, so the error arm gets
        // its own wording and a Messages-panel record.
        let symbol_summary = match self.library.set.resolve_symbol(&row.symbol_ref) {
            Ok(Some(s)) => format!(
                "Symbol bound — {} pin{}",
                s.pins.len(),
                if s.pins.len() == 1 { "" } else { "s" }
            ),
            Ok(None) if row.symbol_ref.uuid == uuid::Uuid::nil() => "Symbol unbound".to_string(),
            Ok(None) => "Symbol unresolved (UUID not in mounted libraries)".to_string(),
            Err(e) => {
                tracing::error!(
                    target: "oxide::library",
                    error = %e,
                    library_id = %row.symbol_ref.library_id,
                    symbol_uuid = %row.symbol_ref.uuid,
                    internal_pn = %row.internal_pn,
                    "symbol could not be read from its library — the binding is not known to be wrong"
                );
                format!("Symbol could not be read from its library — {e}")
            }
        };
        let footprint_summary = match &row.footprint_ref {
            Some(fp) if fp.uuid == uuid::Uuid::nil() => "Footprint unbound".to_string(),
            Some(fp) => match self.library.set.resolve_footprint(fp) {
                Ok(Some(_)) => "Footprint bound".to_string(),
                Ok(None) => "Footprint unresolved (UUID not in mounted libraries)".to_string(),
                Err(e) => {
                    tracing::error!(
                        target: "oxide::library",
                        error = %e,
                        library_id = %fp.library_id,
                        footprint_uuid = %fp.uuid,
                        internal_pn = %row.internal_pn,
                        "footprint could not be read from its library — the binding is not known to be wrong"
                    );
                    format!("Footprint could not be read from its library — {e}")
                }
            },
            None => "Footprint unbound".to_string(),
        };

        Some(crate::panels::LibraryRowDetail {
            library_path,
            table,
            row_id: row.row_id,
            internal_pn: row.internal_pn.as_str().to_string(),
            class: row.class.as_str().to_string(),
            lifecycle_label: format!("{:?}", row.state),
            symbol_summary,
            footprint_summary,
            // B10 — the pricing snapshot the "Refresh Pricing"
            // command wrote for this row, if any.
            pricing: browser.pricing.get(&row_id).cloned(),
        })
    }

    pub fn refresh_panel_ctx(&mut self) {
        // Build per-project panel info from every loaded project in the
        // workspace. The `project_name` / `project_file` / `pcb_file` /
        // `sheets` legacy singletons mirror whichever entry is `is_active`
        // — kept around for the few panels that haven't migrated to read
        // `panel_ctx.projects` directly yet.
        let active_id = self.document_state.active_project;
        // Open-state lookup is "is there a tab pointing at this path?"
        // Dirty-state lookup is the project-scoped `dirty_paths` set,
        // which persists across tab close (Altium parity: closing a
        // tab keeps the file dirty until the project is saved or the
        // edits are explicitly discarded).
        let open_paths: std::collections::HashSet<std::path::PathBuf> = self
            .document_state
            .tabs
            .iter()
            .map(|tab| tab.path.clone())
            .collect();
        let dirty_paths = self.document_state.dirty_paths.clone();
        // Active-tab path drives the per-row highlight in the tree —
        // matches Altium's "you are here" cue. None when no tabs open.
        let active_path = self
            .document_state
            .tabs
            .get(self.document_state.active_tab)
            .map(|tab| tab.path.clone());
        let projects_panel: Vec<crate::panels::ProjectPanelInfo> = self
            .document_state
            .projects
            .iter()
            .map(|p| {
                let project_dir = std::path::Path::new(&p.data.dir);
                let active_path_ref = active_path.as_ref();
                let lookup = |filename: &str| -> (bool, bool, bool) {
                    let abs = project_dir.join(filename);
                    let is_open = open_paths.contains(&abs);
                    let is_dirty = dirty_paths.contains(&abs);
                    let is_active = active_path_ref == Some(&abs);
                    (is_open, is_dirty, is_active)
                };
                let (project_file_open, project_file_dirty, project_file_active) = p
                    .data
                    .schematic_root
                    .as_deref()
                    .map(lookup)
                    .unwrap_or((false, false, false));
                let (pcb_file_open, pcb_file_dirty, pcb_file_active) = p
                    .data
                    .pcb_file
                    .as_deref()
                    .map(lookup)
                    .unwrap_or((false, false, false));

                // F24 — file existence check. Used to mark orphan
                // references (file registered on the project but
                // missing on disk) so the tree shows them as
                // `<name> (missing)` upfront.
                let exists = |filename: &str| -> bool {
                    let abs = project_dir.join(filename);
                    abs.exists()
                };
                let project_file_missing = p
                    .data
                    .schematic_root
                    .as_deref()
                    .map(|f| !exists(f))
                    .unwrap_or(false);
                let pcb_file_missing = p
                    .data
                    .pcb_file
                    .as_deref()
                    .map(|f| !exists(f))
                    .unwrap_or(false);
                // Flatten `Project::libraries` into the panel struct
                // alongside the sheet list. Each entry resolves to an
                // absolute path so the right-click menu can dispatch
                // back to the correct library; the library renders as
                // a single leaf in the project tree, so we don't
                // enumerate the library's primitive files here.
                let mut libraries: Vec<crate::panels::LibraryNodeInfo> = p
                    .data
                    .libraries
                    .iter()
                    .map(|entry| {
                        let resolved = p.data.resolve_library_path(entry);
                        let mounted_lib = self.library.library_at(&resolved);
                        let display_name = match mounted_lib {
                            Some(lib) => lib.display_name.clone(),
                            None => entry
                                .path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .map(str::to_string)
                                .unwrap_or_else(|| entry.path.display().to_string()),
                        };
                        let missing = !resolved.exists();
                        // F30 — list `.snxsym` / `.snxfpt` FILES, not
                        // individual primitives. Each file can hold
                        // hundreds-to-thousands of symbols (Altium
                        // parity: one `.SchLib` ≡ one `.snxsym`), so
                        // enumerating cached_symbols would explode the
                        // tree. The user opens a `.snxsym` file to
                        // browse the symbols inside it via the SCH
                        // Library panel, not via the project tree.
                        //
                        // F34 (2026-05-03) — Add New ▸ Symbol Library
                        // now opens a Save-As dialog so the user names
                        // the file at create time and the `.snxsym`
                        // lands on disk immediately. No in-memory
                        // merging needed; the next refresh after the
                        // dialog confirm picks up the new file.
                        let (symbols, footprints) = if mounted_lib.is_some() {
                            // `.snxlib` is a manifest *file* — symbols/
                            // and footprints/ are SIBLINGS of it inside
                            // the library's working dir (the `.snxlib`'s
                            // parent). Joining `resolved` directly would
                            // build `<project>/<lib>.snxlib/symbols`,
                            // which is not a real path and silently
                            // returns empty via the `.ok().flatten()`
                            // chain — the regression from F34 where
                            // freshly-created `.snxsym` files never
                            // appeared in the project tree.
                            //
                            // That chain is now `list_dir_or_report`,
                            // which keeps the same empty result but
                            // reports anything other than "the
                            // directory is not there" to the Messages
                            // panel, so the next wrong path or
                            // unreadable dir says so instead of
                            // rendering as a library with no symbols.
                            let lib_root = resolved
                                .parent()
                                .map(std::path::Path::to_path_buf)
                                .unwrap_or_else(|| resolved.clone());
                            let read_dir_names = |sub: &str, ext: &str| -> Vec<String> {
                                let dir = lib_root.join(sub);
                                let mut names: Vec<String> =
                                    crate::app::dir_listing::list_dir_or_report(&dir, sub)
                                        .into_iter()
                                        .filter_map(|path| {
                                            if path.extension().and_then(|e| e.to_str())
                                                == Some(ext)
                                            {
                                                path.file_stem()
                                                    .and_then(|s| s.to_str())
                                                    .map(|s| s.to_string())
                                            } else {
                                                None
                                            }
                                        })
                                        .collect();
                                names.sort();
                                names
                            };
                            (
                                read_dir_names("symbols", "snxsym"),
                                read_dir_names("footprints", "snxfpt"),
                            )
                        } else {
                            (Vec::new(), Vec::new())
                        };
                        let resolved_clone = resolved.clone();
                        let is_open = open_paths.contains(&resolved_clone);
                        let is_dirty = dirty_paths.contains(&resolved_clone);
                        crate::panels::LibraryNodeInfo {
                            display_name,
                            root: resolved,
                            mounted: mounted_lib.is_some(),
                            missing,
                            symbols,
                            footprints,
                            is_open,
                            is_dirty,
                        }
                    })
                    .collect();

                // Pending (yet-to-be-materialised) libraries appear in
                // the tree as un-mounted nodes with a "(pending)"
                // suffix so the user can see what Save will create.
                // Disk write happens at project-save time via
                // `commands::materialize_pending_library`.
                for spec in p.pending_libraries.values() {
                    libraries.push(crate::panels::LibraryNodeInfo {
                        display_name: format!("{} (pending)", spec.display_name),
                        root: spec.lib_path.clone(),
                        mounted: false,
                        // Pending entries are intentionally absent on
                        // disk (they materialise at save time) — not
                        // a missing-orphan situation.
                        missing: false,
                        symbols: Vec::new(),
                        footprints: Vec::new(),
                        is_open: false,
                        is_dirty: false,
                    });
                }
                crate::panels::ProjectPanelInfo {
                    id: p.id,
                    name: p.data.name.clone(),
                    project_file: p.data.schematic_root.clone(),
                    project_file_open,
                    project_file_dirty,
                    project_file_active,
                    project_file_missing,
                    pcb_file: p.data.pcb_file.clone(),
                    pcb_file_open,
                    pcb_file_dirty,
                    pcb_file_active,
                    pcb_file_missing,
                    sheets: p
                        .data
                        .sheets
                        .iter()
                        .map(|sheet| {
                            let (is_open, is_dirty, is_active) = lookup(&sheet.filename);
                            let missing = !exists(&sheet.filename);
                            crate::panels::SheetInfo {
                                name: sheet.name.clone(),
                                filename: sheet.filename.clone(),
                                sym_count: sheet.symbols_count,
                                wire_count: sheet.wires_count,
                                label_count: sheet.labels_count,
                                is_open,
                                is_dirty,
                                is_active,
                                missing,
                            }
                        })
                        .collect(),
                    libraries,
                    is_active: Some(p.id) == active_id,
                    is_dirty: dirty_paths.contains(&p.path),
                }
            })
            .collect();

        let active_schematic_snapshot = self.active_render_snapshot();
        let active_pcb_snapshot = self.active_pcb_snapshot();

        let canvas_font_popup_open = self.document_state.panel_ctx.canvas_font_popup_open;
        let properties_tab = self.document_state.panel_ctx.properties_tab;
        let standard_libraries = self.document_state.panel_ctx.standard_libraries.clone();
        let active_library = self.document_state.panel_ctx.active_library.clone();
        let library_symbols = self.document_state.panel_ctx.library_symbols.clone();
        let selected_component = self.document_state.panel_ctx.selected_component.clone();
        let selected_pins = self.document_state.panel_ctx.selected_pins.clone();
        let selected_lib_symbol = self.document_state.panel_ctx.selected_lib_symbol.clone();
        let components_split = self.document_state.panel_ctx.components_split;
        let selection_count = self.document_state.panel_ctx.selection_count;
        let selected_uuid = self.document_state.panel_ctx.selected_uuid;
        let selected_kind = self.document_state.panel_ctx.selected_kind;
        let selection_info = self.document_state.panel_ctx.selection_info.clone();
        let drawing_edit_buf = self.document_state.panel_ctx.drawing_edit_buf.clone();
        let drawing_edit_buf_for = self.document_state.panel_ctx.drawing_edit_buf_for;
        let selected_drawing = self.document_state.panel_ctx.selected_drawing.clone();
        let selected_child_sheet = self.document_state.panel_ctx.selected_child_sheet.clone();
        let child_sheet_border_picker_open =
            self.document_state.panel_ctx.child_sheet_border_picker_open;
        let child_sheet_fill_picker_open =
            self.document_state.panel_ctx.child_sheet_fill_picker_open;
        let child_sheet_border_advanced_open = self
            .document_state
            .panel_ctx
            .child_sheet_border_advanced_open;
        let child_sheet_fill_advanced_open =
            self.document_state.panel_ctx.child_sheet_fill_advanced_open;
        let child_sheet_stroke_width_buf = self
            .document_state
            .panel_ctx
            .child_sheet_stroke_width_buf
            .clone();
        let component_filter = self.document_state.panel_ctx.component_filter.clone();
        let collapsed_sections = self.document_state.panel_ctx.collapsed_sections.clone();
        let pre_placement = self.document_state.panel_ctx.pre_placement.clone();
        let page_format_mode = self.document_state.panel_ctx.page_format_mode;
        let margin_vertical = self.document_state.panel_ctx.margin_vertical;
        let margin_horizontal = self.document_state.panel_ctx.margin_horizontal;
        let page_origin = self.document_state.panel_ctx.page_origin;
        let custom_paper_w_mm = self.document_state.panel_ctx.custom_paper_w_mm;
        let custom_paper_h_mm = self.document_state.panel_ctx.custom_paper_h_mm;
        let sheet_color = self.document_state.panel_ctx.sheet_color;
        let erc_diagnostics = self.build_erc_diagnostic_entries();

        // J3 QuickNav — the per-object-class navigation list for the
        // active document (schematic wins when both are open). Same
        // derivation the MCP `quicknav` tool and `oxide-cli quicknav`
        // read, so all three surfaces agree.
        let quicknav_classes =
            oxide_types::quicknav::build_classes(self.active_schematic(), self.active_pcb());

        self.document_state.panel_ctx = crate::panels::PanelContext {
            projects: projects_panel,
            pcb_view_layers: self
                .active_pcb()
                .map(|board| {
                    board
                        .layers
                        .iter()
                        .map(|l| {
                            let hidden = self
                                .interaction_state
                                .pcb_canvas
                                .hidden_layers
                                .contains(&l.name);
                            (l.name.clone(), l.layer_type.clone(), hidden)
                        })
                        .collect()
                })
                .unwrap_or_default(),
            sym_count: active_schematic_snapshot
                .map(|snapshot| {
                    snapshot
                        .symbols
                        .iter()
                        .filter(|s| {
                            !s.reference.starts_with('#') && !s.lib_id.starts_with("power:")
                        })
                        .count()
                })
                .or_else(|| active_pcb_snapshot.map(|snapshot| snapshot.footprints.len()))
                .unwrap_or(0),
            wire_count: active_schematic_snapshot
                .map(|snapshot| snapshot.wires.len())
                .or_else(|| active_pcb_snapshot.map(|snapshot| snapshot.segments.len()))
                .unwrap_or(0),
            label_count: active_schematic_snapshot
                .map(|snapshot| snapshot.labels.len())
                .or_else(|| active_pcb_snapshot.map(|snapshot| snapshot.texts.len()))
                .unwrap_or(0),
            junction_count: active_schematic_snapshot
                .map(|snapshot| snapshot.junctions.len())
                .or_else(|| active_pcb_snapshot.map(|snapshot| snapshot.vias.len()))
                .unwrap_or(0),
            child_sheets: active_schematic_snapshot
                .map(|snapshot| {
                    snapshot
                        .child_sheets
                        .iter()
                        .map(|child| child.name.clone())
                        .collect()
                })
                .unwrap_or_default(),
            has_schematic: self.has_active_schematic(),
            has_pcb: self.has_active_pcb(),
            // Local Burn inference (iced-ai-tools pillar 2): only run when
            // NetClasses is actually visible so normal refreshes never block
            // the UI thread (A9).
            burn_net_proposals: if self
                .is_panel_active_or_floating(crate::panels::PanelKind::NetClasses)
            {
                active_pcb_snapshot
                    .map(oxide_ml::burn_nets::propose_net_classes)
                    .unwrap_or_default()
            } else {
                Vec::new()
            },
            // I4 generative placement & I5 via planning: only compute when
            // Copilot is visible so normal refreshes stay instant (A9).
            placement_proposals: if self
                .is_panel_active_or_floating(crate::panels::PanelKind::Copilot)
            {
                active_pcb_snapshot
                    .map(oxide_ml::placement::propose_placements)
                    .unwrap_or_default()
            } else {
                Vec::new()
            },
            via_advice: if self.is_panel_active_or_floating(crate::panels::PanelKind::Copilot) {
                active_pcb_snapshot
                    .map(oxide_ml::propose_via_planning)
                    .unwrap_or_default()
            } else {
                Vec::new()
            },
            flex_substacks: self
                .active_pcb()
                .map(|b| b.flex_substacks.clone())
                .unwrap_or_default(),
            flex_notes: self
                .active_pcb()
                .map(|b| b.flex_notes.clone())
                .unwrap_or_default(),
            paper_size: active_schematic_snapshot
                .map(|snapshot| snapshot.paper_size.clone())
                .or_else(|| {
                    active_pcb_snapshot.map(|snapshot| {
                        let copper_layers = snapshot
                            .layers
                            .iter()
                            .filter(|l| {
                                let name = l.name.to_ascii_lowercase();
                                let kind = l.layer_type.to_ascii_lowercase();
                                kind == "signal"
                                    || kind == "power"
                                    || kind == "mixed"
                                    || name.ends_with(".cu")
                                    || name.contains("top layer")
                                    || name.contains("bottom layer")
                                    || name.contains("mid layer")
                                    || name.contains("internal plane")
                            })
                            .count()
                            .max(1);
                        format!("PCB • {copper_layers} layers")
                    })
                })
                .unwrap_or_else(|| "A4".to_string()),
            lib_symbol_count: active_schematic_snapshot
                .map(|snapshot| snapshot.lib_symbols.len())
                .unwrap_or(0),
            lib_symbol_names: active_schematic_snapshot
                .map(|snapshot| snapshot.lib_symbols.keys().cloned().collect())
                .unwrap_or_default(),
            placed_symbols: if let Some(snapshot) = active_schematic_snapshot {
                snapshot
                    .symbols
                    .iter()
                    .map(|symbol| {
                        (
                            symbol.reference.clone(),
                            symbol.value.clone(),
                            symbol.footprint.clone(),
                            symbol.lib_id.clone(),
                        )
                    })
                    .collect()
            } else {
                active_pcb_snapshot
                    .map(|snapshot| {
                        snapshot
                            .footprints
                            .iter()
                            .map(|footprint| {
                                (
                                    footprint.reference.clone(),
                                    footprint.value.clone(),
                                    footprint.footprint_id.clone(),
                                    footprint.layer.clone(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            },
            quicknav: quicknav_classes,
            tokens: oxide_types::theme::theme_tokens(self.ui_state.theme_id),
            theme_id: self.ui_state.theme_id,
            unit: self.ui_state.unit,
            grid_visible: self.ui_state.grid_visible,
            snap_enabled: self.ui_state.snap_enabled,
            grid_size_mm: self.ui_state.grid_size_mm,
            visible_grid_mm: self.ui_state.visible_grid_mm,
            // Preserve the effective (possibly live-preview) style — a
            // panel_ctx rebuild mid-Preferences must not snap the Symbol
            // Editor grid back to the committed value. Seeded from
            // `ui_state.symbol_grid_style` at boot; every later write
            // goes through the Preferences handler.
            symbol_grid_style: self.document_state.panel_ctx.symbol_grid_style,
            hotspot_snap: self.ui_state.hotspot_snap,
            ui_font_name: self.ui_state.ui_font_name.clone(),
            component_classes: self.ui_state.component_classes.clone(),
            canvas_font_name: self.ui_state.canvas_font_name.clone(),
            canvas_font_size: self.ui_state.canvas_font_size,
            canvas_font_bold: self.ui_state.canvas_font_bold,
            canvas_font_italic: self.ui_state.canvas_font_italic,
            canvas_font_popup_open,
            properties_tab,
            standard_libraries,
            active_library,
            library_symbols,
            selected_component,
            selected_pins,
            selected_lib_symbol,
            components_split,
            project_tree: vec![],
            project_tree_selected: self.document_state.panel_ctx.project_tree_selected.clone(),
            library_row_detail: self.compute_library_row_detail(),
            selection_count,
            selected_uuid,
            selected_kind,
            selected_footprint: self.compute_selected_footprint(),
            selected_via: self.compute_selected_via(),
            selection_info,
            drawing_edit_buf,
            drawing_edit_buf_for,
            selected_drawing,
            selected_child_sheet,
            child_sheet_border_picker_open,
            child_sheet_fill_picker_open,
            child_sheet_border_advanced_open,
            child_sheet_fill_advanced_open,
            child_sheet_stroke_width_buf,
            component_filter,
            copilot_prompt_input: self.document_state.panel_ctx.copilot_prompt_input.clone(),
            copilot_messages: self.document_state.panel_ctx.copilot_messages.clone(),
            collapsed_sections,
            pre_placement,
            erc_diagnostics,
            erc_focus_index: self.ui_state.erc_focus_global_index,
            diagnostics_level: crate::diagnostics::configured_level_label().to_string(),
            diagnostics: crate::diagnostics::recent_entries(),
            selection_filters: self.interaction_state.selection_filters.clone(),
            custom_filter_presets: self.interaction_state.custom_filter_presets.clone(),
            active_custom_filter_tab: self.interaction_state.active_custom_filter_tab,
            footprint_filter_presets: self.interaction_state.footprint_filter_presets.clone(),
            page_format_mode,
            margin_vertical,
            margin_horizontal,
            page_origin,
            custom_paper_w_mm,
            custom_paper_h_mm,
            sheet_color,
            symbol_editor: build_symbol_editor_panel_ctx(self),
            footprint_editor: build_footprint_editor_panel_ctx(self),
            history: self.document_state.history.clone(),
            waveform_state: self.document_state.panel_ctx.waveform_state.clone(),
            telecom_state: self.document_state.panel_ctx.telecom_state.clone(),
            mcu_console_state: self.document_state.panel_ctx.mcu_console_state.clone(),
            sim_dashboard_state: self.document_state.panel_ctx.sim_dashboard_state.clone(),
            harness_state: self.document_state.panel_ctx.harness_state.clone(),
            repl_state: self.document_state.panel_ctx.repl_state.clone(),
            drc_violations: self.document_state.panel_ctx.drc_violations.clone(),
            drc_has_run: self.document_state.panel_ctx.drc_has_run,
            variant_state: self.document_state.panel_ctx.variant_state.clone(),
            footprint_wizard_state: self.document_state.panel_ctx.footprint_wizard_state.clone(),
            pin_swap_state: self.document_state.panel_ctx.pin_swap_state.clone(),
            sch_list_filter: self.document_state.panel_ctx.sch_list_filter.clone(),
            outjob_last_status: self.document_state.panel_ctx.outjob_last_status.clone(),
            net_class_profile: self.document_state.panel_ctx.net_class_profile.clone(),
            ai_diff_items: self.document_state.panel_ctx.ai_diff_items.clone(),
            pcb_panel_mode: self.interaction_state.pcb_panel_mode,
            pcb_panel_data: self.compute_pcb_panel_data(),
            undo_list: self.compute_undo_list(),
            multiboard_system: self.document_state.multiboard_system.clone(),
            testpoints: self.compute_testpoints(),
            pour_verdicts: Vec::new(),
            copper_balance: Vec::new(),
            active_bom_sort: (0, true),
        };
        self.document_state.panel_ctx.project_tree =
            crate::panels::build_project_tree(&self.document_state.panel_ctx);
    }

    /// S2 — build the PCB panel's per-mode snapshot from the active
    /// board. Modes whose objects land in later slices (xSignals S4.9,
    /// Unions S5.3, PadViaTemplates S5.1) stay empty — the panel shows
    /// its honest empty state instead of a fake list.
    fn compute_pcb_panel_data(&self) -> crate::panels::pcb::PcbPanelData {
        use crate::panels::pcb::{PcbPanelData, PcbPanelRow};
        let mut data = PcbPanelData::default();
        let Some(engine) = self.active_pcb_engine() else {
            return data;
        };
        let board = engine.board();

        // Nets — name + pad/segment counts.
        for net in &board.nets {
            let pads = board
                .footprints
                .iter()
                .flat_map(|f| &f.pads)
                .filter(|p| p.net.as_ref().is_some_and(|pn| pn.number == net.number))
                .count();
            let segs = board
                .segments
                .iter()
                .filter(|s| s.net == net.number)
                .count();
            data.nets.push(PcbPanelRow {
                label: net.name.clone(),
                detail: format!("{pads} pads · {segs} segments"),
                uuid: None,
                focus_kind: "net",
            });
        }

        // Components — reference · value · footprint.
        for fp in &board.footprints {
            data.components.push(PcbPanelRow {
                label: fp.reference.clone(),
                detail: format!("{} · {}", fp.value, fp.footprint_id),
                uuid: Some(fp.uuid),
                focus_kind: "component",
            });
        }

        // Polygons — layer · fill type.
        for zone in &board.zones {
            data.polygons.push(PcbPanelRow {
                label: zone.layer.clone(),
                detail: zone.fill_type.clone(),
                uuid: Some(zone.uuid),
                focus_kind: "zone",
            });
            // SplitPlane mode shows only split/plane-filled zones.
            if zone.fill_type == "split" || zone.fill_type == "plane" {
                data.splitplanes.push(PcbPanelRow {
                    label: zone.layer.clone(),
                    detail: format!("{} pts", zone.outline.len()),
                    uuid: Some(zone.uuid),
                    focus_kind: "zone",
                });
            }
        }

        // HoleSize — drill diameters in use, with counts.
        let mut diameters: Vec<f64> = board.vias.iter().map(|v| v.drill).collect();
        diameters.sort_by(f64::total_cmp);
        let mut drills: Vec<(f64, usize)> = Vec::new();
        for d in diameters {
            match drills.last_mut() {
                Some((last, count)) if (*last - d).abs() < 1e-9 => *count += 1,
                _ => drills.push((d, 1)),
            }
        }
        for (diameter, count) in drills {
            data.holesizes.push(PcbPanelRow {
                label: format!("Ø {diameter:.2} mm"),
                detail: format!("{count}×"),
                uuid: None,
                focus_kind: "via",
            });
        }
        // Vias are browsable through the HoleSize mode's list; the
        // per-via focus rows live in the same mode when a single drill
        // size is selected — v1 keeps the aggregate view (AD's
        // HoleSize editor edits the selected size; the engine exposes
        // diameters, editing lands with the via properties panel).

        // 3DModels — footprints carrying 3D bodies.
        for fp in &board.footprints {
            if !fp.bodies.is_empty() {
                data.models.push(PcbPanelRow {
                    label: fp.reference.clone(),
                    detail: format!(
                        "{} 3D bod{}",
                        fp.bodies.len(),
                        if fp.bodies.len() == 1 { "y" } else { "ies" }
                    ),
                    uuid: Some(fp.uuid),
                    focus_kind: "component",
                });
            }
        }

        // StructureClasses — the user-editable component-class registry.
        for class in &self.ui_state.component_classes {
            data.structure_classes.push(PcbPanelRow {
                label: class.label.clone(),
                detail: class.key.clone(),
                uuid: None,
                focus_kind: "class",
            });
        }

        // LayerStackRegions — flex substacks on the board.
        for sub in &board.flex_substacks {
            data.layerstack_regions.push(PcbPanelRow {
                label: sub.name.clone(),
                detail: format!("{} layers", sub.layers.len()),
                uuid: None,
                focus_kind: "region",
            });
        }

        // From-To — pad-to-pad connections per net (consecutive
        // footprint references sharing a net).
        for net in &board.nets {
            let mut refs: Vec<&str> = board
                .footprints
                .iter()
                .filter(|f| {
                    f.pads
                        .iter()
                        .any(|p| p.net.as_ref().is_some_and(|pn| pn.number == net.number))
                })
                .map(|f| f.reference.as_str())
                .collect();
            refs.sort();
            refs.dedup();
            for pair in refs.windows(2) {
                data.fromto.push(PcbPanelRow {
                    label: format!("{} ↔ {}", pair[0], pair[1]),
                    detail: net.name.clone(),
                    uuid: None,
                    focus_kind: "net",
                });
            }
        }

        // P1 #7 — xSignals: named net bundles on the board.
        for xs in &board.xsignals {
            let names: Vec<String> = xs
                .nets
                .iter()
                .filter_map(|n| board.nets.iter().find(|nd| nd.number == *n))
                .map(|nd| nd.name.clone())
                .collect();
            data.xsignals.push(PcbPanelRow {
                label: xs.name.clone(),
                detail: if names.is_empty() {
                    xs.description.clone()
                } else {
                    names.join(", ")
                },
                uuid: Some(xs.uuid),
                focus_kind: "xsignal",
            });
        }

        // P2 — Unions: named object groups.
        for u in &board.unions {
            data.unions.push(PcbPanelRow {
                label: u.name.clone(),
                detail: format!("{} member(s)", u.members.len()),
                uuid: Some(u.uuid),
                focus_kind: "union",
            });
        }

        // P2 — PadViaTemplates: reusable pad/via stacks.
        for t in &board.pad_via_templates {
            data.pad_via_templates.push(PcbPanelRow {
                label: t.name.clone(),
                detail: format!(
                    "{} · Ø{:.2} drill {:.2} · {}",
                    t.kind, t.diameter_mm, t.drill_mm, t.shape
                ),
                uuid: Some(t.uuid),
                focus_kind: "template",
            });
        }

        // P2 — Rooms: named outline regions (+ channel link).
        for r in &board.rooms {
            data.rooms.push(PcbPanelRow {
                label: r.name.clone(),
                detail: match &r.channel_id {
                    Some(ch) => format!("channel {ch} · {} pts", r.outline.len()),
                    None => format!("{} pts", r.outline.len()),
                },
                uuid: Some(r.uuid),
                focus_kind: "room",
            });
        }

        // P1 #10 — Board Insight: enabled state + density stat.
        if board.board_insight.enabled {
            let (bw, bh) = if board.outline.len() >= 2 {
                let xs: Vec<f64> = board.outline.iter().map(|p| p.x).collect();
                let ys: Vec<f64> = board.outline.iter().map(|p| p.y).collect();
                (
                    (xs.iter().cloned().fold(f64::MIN, f64::max)
                        - xs.iter().cloned().fold(f64::MAX, f64::min))
                    .max(1.0),
                    (ys.iter().cloned().fold(f64::MIN, f64::max)
                        - ys.iter().cloned().fold(f64::MAX, f64::min))
                    .max(1.0),
                )
            } else {
                (100.0, 80.0)
            };
            // Footprint coverage ≈ sum of pad bounding boxes.
            let mut covered = 0.0_f64;
            for fp in &board.footprints {
                for pad in &fp.pads {
                    covered += pad.size.x.max(0.0) * pad.size.y.max(0.0);
                }
            }
            let density_pct = (covered / (bw * bh) * 100.0).min(100.0);
            data.board_insight.push(PcbPanelRow {
                label: "Density".to_string(),
                detail: format!(
                    "{density_pct:.1}% of board (threshold {:.0}%)",
                    board.board_insight.density_threshold_pct
                ),
                uuid: None,
                focus_kind: "insight",
            });
            data.board_insight.push(PcbPanelRow {
                label: "Min clearance".to_string(),
                detail: format!("{:.2} mm rule", board.board_insight.min_clearance_mm),
                uuid: None,
                focus_kind: "insight",
            });
            data.board_insight.push(PcbPanelRow {
                label: "Vias".to_string(),
                detail: format!("{} via(s)", board.vias.len()),
                uuid: None,
                focus_kind: "insight",
            });
        }

        data
    }

    /// S3 — named undo/redo steps from the active `PcbEngine`.
    fn compute_undo_list(&self) -> crate::panels::undo_list::UndoListState {
        let Some(engine) = self.active_pcb_engine() else {
            return Default::default();
        };
        crate::panels::undo_list::UndoListState {
            undo_names: engine
                .history_names()
                .into_iter()
                .map(String::from)
                .collect(),
            redo_names: engine.redo_names().into_iter().map(String::from).collect(),
        }
    }

    /// S4.8 + P1 #9 — testpoint candidates for the Testpoint Manager.
    /// When any pad on the board carries an explicit testpoint
    /// attribute (the Properties-panel cycle), exactly those pads are
    /// listed; otherwise the panel falls back to its `PadType::
    /// Connect`/`Thru` heuristic so unattributed boards still surface
    /// candidates.
    fn is_panel_active_or_floating(&self, kind: crate::panels::PanelKind) -> bool {
        self.document_state.dock.is_panel_visible(kind)
    }

    fn compute_testpoints(&self) -> Vec<crate::panels::testpoint_manager::TestpointEntry> {
        let Some(engine) = self.active_pcb_engine() else {
            return Vec::new();
        };
        let board = engine.board();
        let has_attribute = board.footprints.iter().any(|fp| {
            fp.pads
                .iter()
                .any(|p| !matches!(p.testpoint, oxide_types::pcb::TestpointKind::None))
        });
        let mut rows = Vec::new();
        for fp in &board.footprints {
            for pad in &fp.pads {
                let candidate = if has_attribute {
                    !matches!(pad.testpoint, oxide_types::pcb::TestpointKind::None)
                } else {
                    matches!(
                        pad.pad_type,
                        oxide_types::pcb::PadType::Connect | oxide_types::pcb::PadType::Thru
                    )
                };
                if !candidate {
                    continue;
                }
                let kind = if has_attribute {
                    pad.testpoint.label().to_string()
                } else {
                    format!("{:?}", pad.pad_type)
                };
                rows.push(crate::panels::testpoint_manager::TestpointEntry {
                    reference: fp.reference.clone(),
                    pad_number: pad.number.clone(),
                    net: pad.net.as_ref().map(|n| n.name.clone()).unwrap_or_default(),
                    uuid: pad.uuid,
                    kind,
                });
            }
        }
        rows
    }
}
