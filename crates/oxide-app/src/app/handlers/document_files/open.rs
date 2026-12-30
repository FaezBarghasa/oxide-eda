//! Document/project open + create handlers. Split from `handlers/document_files.rs`.

use std::path::PathBuf;

use anyhow::{Context, Result};

use super::super::super::*;

impl Oxide {
    /// `pub` so the real-user e2e tests (parity 8.4) can drive the
    /// same argv drop-in path the bootstrap uses.
    pub fn handle_document_file_opened(&mut self, path: Option<PathBuf>) -> iced::Task<Message> {
        let Some(path) = path else {
            return iced::Task::none();
        };

        self.interaction_state.editing_text = None;
        self.interaction_state.context_menu = None;

        match self.open_document_path(path.clone()) {
            Ok(task) => {
                // Phase 3.2 — Altium Home Page parity: every successful
                // open lands in the persisted recent-files list, which
                // the Projects panel's empty state offers as one-click
                // reopens.
                crate::fonts::push_recent_pref(&path);
                task
            }
            Err(error) => {
                crate::diagnostics::log_error("Failed to open document path", &error);
                let show_task = self.show_panel(crate::panels::PanelKind::Messages);
                self.refresh_panel_ctx();
                iced::Task::batch([show_task, iced::Task::none()])
            }
        }
    }

    pub(crate) fn handle_new_project_file(&mut self, path: Option<PathBuf>) -> iced::Task<Message> {
        let Some(path) = path else {
            return iced::Task::none();
        };

        self.interaction_state.editing_text = None;
        self.interaction_state.context_menu = None;

        match self.create_new_project(&path) {
            Ok(task) => task,
            Err(error) => {
                crate::diagnostics::log_error("Failed to create new project", &error);
                iced::Task::none()
            }
        }
    }

    /// Create a brand-new `.oxprj` (or legacy `.snxprj`) at `path` plus a
    /// blank companion `<stem>.oxsch` in the same directory, then load the
    /// project and open the schematic as a tab.
    ///
    /// F1: the companion schematic is seeded in AEDA v2.0 (`.oxsch`),
    /// the canonical source of truth — `.snxsch` stays read-only legacy.
    fn create_new_project(
        &mut self,
        project_path: &std::path::Path,
    ) -> Result<iced::Task<Message>> {
        let ext_ok = project_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("oxprj") || e.eq_ignore_ascii_case("snxprj"))
            == Some(true);
        if !ext_ok {
            anyhow::bail!(
                "new project path must end in .oxprj (got {})",
                project_path.display()
            );
        }
        let dir = project_path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("project path has no parent directory"))?;
        let stem = project_path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow::anyhow!("project path has no file stem"))?
            .to_string();

        std::fs::create_dir_all(dir)
            .with_context(|| format!("create project directory {}", dir.display()))?;

        // Refuse to create a new project over an existing, non-empty
        // `.snxprj` — writing the empty marker below would truncate it
        // and destroy the user's project. A zero-byte file is a legacy
        // marker and safe to (re)write.
        if let Ok(meta) = std::fs::metadata(project_path)
            && meta.len() > 0
        {
            anyhow::bail!(
                "a project already exists at {} — open it instead of creating a new one over it",
                project_path.display()
            );
        }

        // F4: every save is atomic — even the zero-byte project marker
        // goes through the shared crash-safe writer.
        oxide_types::atomic_io::atomic_write(project_path, b"")
            .with_context(|| format!("write project file {}", project_path.display()))?;

        let sch_path = dir.join(format!("{stem}.oxsch"));
        if !sch_path.exists() {
            let sheet = super::blank_schematic_sheet();
            let doc = oxide_aeda::sheet_to_aeda(&sheet, &stem);
            oxide_aeda::write_aeda_atomic(&sch_path, &doc)
                .with_context(|| format!("write blank schematic {}", sch_path.display()))?;
        }

        // The project itself opens synchronously (a directory-driven
        // `.snxprj` parse, no heavy IO) — only the schematic tab's
        // read+parse below is async, via `open_document_path`'s
        // `oxsch` branch.
        let _project_task = self.open_document_path(project_path.to_path_buf())?;
        let schematic_task = if sch_path.exists() {
            // Best-effort: surface the schematic tab so the new project
            // lands the user on a drawable canvas. Errors here just
            // leave them on the Welcome view.
            match self.open_document_path(sch_path) {
                Ok(task) => task,
                Err(error) => {
                    crate::diagnostics::log_error("Open new project schematic", &error);
                    iced::Task::none()
                }
            }
        } else {
            iced::Task::none()
        };
        self.refresh_panel_ctx();
        Ok(schematic_task)
    }

    pub(crate) fn handle_active_document_save_requested(&mut self) -> iced::Task<Message> {
        match self.save_active_document() {
            Ok(task) => task,
            Err(error) => {
                crate::diagnostics::log_error("Failed to save active document", &error);
                iced::Task::none()
            }
        }
    }

    pub(crate) fn handle_active_document_save_as_requested(&mut self, path: PathBuf) {
        if let Err(error) = self.save_active_document_as(path) {
            crate::diagnostics::log_error("Failed to save active document as", &error);
        }
    }

    fn open_document_path(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        // Never leave the onboarding card floating over an opened design.
        self.ui_state.first_run_tour_open = false;
        let ext = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let task = match ext.as_str() {
            // `.kicad_pro` MUST precede `ends_with("_pro")`, otherwise
            // `ends_with("_pro")` swallows it and routes it to the native
            // `.oxprj` parser.
            "kicad_pro" => {
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Project")
                    .to_string();
                let dir = path.parent().unwrap_or(std::path::Path::new("."));
                let parsed_proj = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|json| oxide_sexpr_importer::parse_sexpr_project(&json).ok());
                let sch_name = format!("{stem}.kicad_sch");
                let pcb_name = format!("{stem}.kicad_pcb");
                let sch_path = dir.join(&sch_name);
                let pcb_path = dir.join(&pcb_name);
                let mut tasks = Vec::new();
                let mut sheets = Vec::new();
                let mut seen = std::collections::HashSet::new();

                let push_sheet = |rel_name: String,
                                  full_path: std::path::PathBuf,
                                  sheets: &mut Vec<oxide_types::project::SheetEntry>| {
                    let (symbols_count, wires_count, labels_count) =
                        std::fs::read_to_string(&full_path)
                            .ok()
                            .and_then(|s| oxide_sexpr_importer::parse_sexpr_schematic(&s).ok())
                            .map(|sh| (sh.symbols.len(), sh.wires.len(), sh.labels.len()))
                            .unwrap_or((0, 0, 0));
                    sheets.push(oxide_types::project::SheetEntry {
                        name: rel_name.clone(),
                        filename: rel_name,
                        symbols_count,
                        wires_count,
                        labels_count,
                    });
                };

                if sch_path.exists() {
                    seen.insert(sch_name.to_ascii_lowercase());
                    push_sheet(sch_name.clone(), sch_path.clone(), &mut sheets);
                    tasks.push(self.open_schematic_file(sch_path.clone())?);
                }

                // Recursively discover nested KiCad hierarchical subsheets
                // (e.g. `sch/Connectors.kicad_sch`, `sch/nRF54L15.kicad_sch`).
                let mut stack = vec![dir.to_path_buf()];
                let mut extra: Vec<(String, std::path::PathBuf)> = Vec::new();
                while let Some(cur) = stack.pop() {
                    let Ok(entries) = std::fs::read_dir(&cur) else {
                        continue;
                    };
                    for e in entries.flatten() {
                        let p = e.path();
                        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                            continue;
                        };
                        if p.is_dir() {
                            if !name.starts_with('.') {
                                stack.push(p);
                            }
                            continue;
                        }
                        if name.to_ascii_lowercase().ends_with(".kicad_sch") {
                            let rel = p
                                .strip_prefix(dir)
                                .unwrap_or(&p)
                                .to_string_lossy()
                                .replace('\\', "/");
                            if seen.insert(rel.to_ascii_lowercase()) {
                                extra.push((rel, p));
                            }
                        }
                    }
                }
                extra.sort_by(|a, b| a.0.cmp(&b.0));
                for (rel, full) in extra {
                    push_sheet(rel, full, &mut sheets);
                }

                if pcb_path.exists() {
                    tasks.push(self.open_pcb_file(pcb_path.clone())?);
                }
                if tasks.is_empty() {
                    anyhow::bail!(
                        "no matching .kicad_sch or .kicad_pcb found next to {}",
                        path.display()
                    );
                }

                // Parse project-local KiCad library tables (`fp-lib-table`, `sym-lib-table`).
                let mut libraries = Vec::new();
                for table_name in ["fp-lib-table", "sym-lib-table"] {
                    let table_path = dir.join(table_name);
                    if let Ok(text) = std::fs::read_to_string(&table_path)
                        && let Ok(entries) = oxide_sexpr_importer::parse_lib_table(&text)
                    {
                        for entry in entries {
                            let resolved = entry
                                .uri
                                .replace("${KIPRJMOD}/", "")
                                .replace("${KIPRJMOD}", "");
                            libraries.push(oxide_types::project::LibraryEntry {
                                path: PathBuf::from(resolved),
                                kind: oxide_types::project::LibraryEntryKind::ProjectLocal,
                                library_id: None,
                            });
                        }
                    }
                }

                let project_data = oxide_types::project::ProjectData {
                    name: parsed_proj
                        .as_ref()
                        .map(|p| p.title.clone())
                        .filter(|t| !t.is_empty() && t != "Imported Project")
                        .unwrap_or(stem),
                    dir: dir.to_string_lossy().to_string(),
                    schematic_root: sch_path.exists().then_some(sch_name),
                    pcb_file: pcb_path.exists().then_some(pcb_name),
                    sheets,
                    variant_definitions: Vec::new(),
                    active_variant: None,
                    libraries,
                    dependencies: Vec::new(),
                    enable_git: false,
                };
                let id = self.document_state.mint_project_id();
                self.document_state
                    .projects
                    .push(crate::app::state::LoadedProject {
                        id,
                        path: path.clone(),
                        data: project_data,
                        pending_libraries: std::collections::HashMap::new(),
                    });
                self.document_state.active_project = Some(id);
                self.refresh_panel_ctx();
                iced::Task::batch(tasks)
            }
            // Returns the project's cold `.snxlib` mount preparations
            // (#99 part 2c) — must be propagated, not dropped. Dropping
            // it leaves every library recorded as pending and never
            // spawned, so the project opens with no libraries mounted and
            // nothing logs a failure.
            ext if ext.ends_with("_pro")
                || ext == "oxprj"
                || ext == "snxprj"
                || ext == "standard_pro" =>
            {
                self.open_project_file(path)?
            }
            ext if ext.ends_with("_sch") || ext == "snxsch" || ext == "standard_sch" => {
                self.open_schematic_file(path)?
            }
            // F1 — AEDA v2.0 is the canonical source of truth. `.oxsch`
            // (canonical), `.docsch` (legacy token codec) and `.aeda`
            // (single-file bundle) all load through the same
            // `read_and_parse_schematic` dispatch as `.snxsch`.
            "oxsch" | "docsch" | "aeda" => self.open_schematic_file(path)?,
            ext if ext.ends_with("_pcb")
                || ext == "snxpcb"
                || ext == "standard_pcb"
                // F1 — `.oxpcb` is the canonical AEDA v2.0 board format.
                || ext == "oxpcb" =>
            {
                self.open_pcb_file(path)?
            }
            "snxsym" | "snxfpt" => self.handle_open_primitive(path),
            // S8 — Altium OutJob (output-job definition) and the
            // project-structure sidecar. The OutJob lists the release
            // outputs; opening it lands the user on the OutputJobs
            // panel with the job's outputs logged.
            "outjob" => self.handle_open_outjob(path)?,
            "prjpcbstructure" => self.handle_open_prjpcbstructure(path)?,
            // `.snxlib/` is a directory package — open it as a Library
            // Browser tab in the main canvas area. The handler mounts
            // the library if not already mounted and pushes the tab
            // (or activates it if a tab for the same library is
            // already open).
            "snxlib" => self.handle_open_library_browser(path),
            // 1-Click Altium Designer Importer (Component 3)
            "schdoc" | "pcbdoc" | "schlib" | "pcblib" | "intlib" | "prjpcb" => {
                self.open_altium_file(path)?
            }
            // P2 — legacy lineage importers (PADS `.asc`, PCAD `.pcb`,
            // CADSTAR `.csa`, EAGLE XML `.brd`) via
            // `oxide-legacy-import`; binary `.brd` (Allegro) returns
            // the importer's honest-unsupported error in Messages.
            "asc" | "pcb" | "csa" | "cad" | "brd" => self.open_legacy_file(path)?,
            _ => anyhow::bail!("unsupported file type: .{ext}"),
        };

        Ok(task)
    }

    /// P2 — import a legacy-lineage board file (PADS/PCAD/CADSTAR/
    /// EAGLE-XML) through `oxide-legacy-import` and open it as a PCB
    /// tab. Binary formats surface the importer's honest-unsupported
    /// reason as an error notice instead of a fake parse.
    fn open_legacy_file(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        if self.activate_or_skip_duplicate_open(&path) {
            return Ok(iced::Task::none());
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let Some(kind) = oxide_legacy_import::LegacyKind::from_extension(&ext) else {
            anyhow::bail!("unsupported legacy file type: .{ext}");
        };
        let title = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "Legacy Board".to_string());
        let read_path = path.clone();
        self.document_state.pending_opens.insert(path.clone());
        Ok(iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let bytes = std::fs::read(&read_path)
                        .map_err(|e| format!("read {}: {e}", read_path.display()))?;
                    kind.import(&bytes).map_err(|e| e.to_string())
                })
                .await
                .unwrap_or_else(|e| Err(format!("spawn_blocking: {e}")))
            },
            move |result| {
                Message::File(FileMsg::PcbOpenFinished {
                    path: path.clone(),
                    title: title.clone(),
                    result: result.map(Box::new),
                })
            },
        ))
    }

    fn open_project_file(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        let (_, mount_task) = self.load_or_activate_project(&path)?;
        self.refresh_panel_ctx();
        Ok(mount_task)
    }

    /// Append a `LoadedProject` for `project_path` to the workspace if
    /// it isn't already loaded, then make it active. De-dupes by path
    /// so re-opening the same project just switches activity. Used by
    /// both `open_project_file` (direct .standard_pro open) and the
    /// companion-project path inside `open_schematic_file` /
    /// `open_pcb_file`.
    ///
    /// Returns the resolved `ProjectId` **plus** a `Task` that prepares
    /// the project's cold `.snxlib` mounts off the UI thread (#99 part
    /// 2c). The `ProjectId` still comes back synchronously because every
    /// caller uses it immediately — `.snxprj` parsing itself stays
    /// synchronous on purpose: `parse_project` measures 0.018 ms and does
    /// not scale with library count, so making it async would buy nothing
    /// and would break that immediate use. The library mounts are the
    /// part that actually costs frames.
    fn load_or_activate_project(
        &mut self,
        project_path: &std::path::Path,
    ) -> Result<(crate::app::state::ProjectId, iced::Task<Message>)> {
        if let Some(existing) = self
            .document_state
            .projects
            .iter()
            .find(|p| p.path == project_path)
        {
            let id = existing.id;
            self.document_state.active_project = Some(id);
            return Ok((id, iced::Task::none()));
        }
        let data = oxide_types::project::parse_project(project_path)
            .with_context(|| format!("parse project {}", project_path.display()))?;
        let id = self.document_state.mint_project_id();
        // Auto-mount every library referenced by `Project::libraries`
        // so the project tree picks them up before the panel rebuild
        // fires. Errors are logged inside `auto_mount_project_libraries`
        // and never bubble: a missing library shouldn't block the
        // project from loading.
        let outcome =
            crate::library::commands::auto_mount_project_libraries(&mut self.library, &data);
        if outcome.refreshed > 0 || !outcome.pending.is_empty() {
            tracing::info!(
                target: "oxide::library",
                project = %project_path.display(),
                refreshed = outcome.refreshed,
                pending = outcome.pending.len(),
                "auto-mounted project libraries"
            );
        }
        // Fan the cold mounts out — one `spawn_blocking` per `.snxlib`,
        // all in flight at once. The work is CPU-parse-bound (~40 MB/s on
        // hardware that does GB/s), so six libraries are embarrassingly
        // parallel. `request_mount` already recorded each path as pending
        // inside `auto_mount_project_libraries`, so no path spawns twice.
        let mount_task = iced::Task::batch(outcome.pending.into_iter().map(|library_path| {
            let completion_path = library_path.clone();
            iced::Task::perform(
                crate::library::mount::prepare_mount_off_thread(library_path),
                move |prepared| {
                    Message::Library(crate::library::LibraryMessage::MountFinished {
                        path: completion_path.clone(),
                        prepared,
                    })
                },
            )
        }));
        self.document_state
            .projects
            .push(super::super::super::state::LoadedProject {
                id,
                path: project_path.to_path_buf(),
                data,
                pending_libraries: std::collections::HashMap::new(),
            });
        self.document_state.active_project = Some(id);
        Ok((id, mount_task))
    }

    /// #478 review — dedup guard shared by `open_schematic_file` /
    /// `open_pcb_file`. Mirrors the activate-existing convention in
    /// `handle_open_primitive`: if `path` already has a tab, activate
    /// it. If it doesn't, but an async open for it is already in
    /// flight (spawned by a previous call, not yet completed), do
    /// nothing and let that completion create the tab — spawning a
    /// second `Task::perform` for the same path would let both
    /// completions push a tab aliasing one `document_state.engines`
    /// entry, and closing one would orphan the other. Returns `true`
    /// when the caller must stop and not spawn a new open `Task`.
    fn activate_or_skip_duplicate_open(&mut self, path: &std::path::Path) -> bool {
        if let Some(idx) = self.document_state.tabs.iter().position(|t| t.path == path) {
            if idx != self.document_state.active_tab {
                self.park_active_schematic_session();
                self.document_state.active_tab = idx;
                self.sync_active_tab();
            }
            return true;
        }
        self.document_state.pending_opens.contains(path)
    }

    fn open_schematic_file(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        if self.activate_or_skip_duplicate_open(&path) {
            return Ok(iced::Task::none());
        }

        // Try to load the companion project so the schematic tab gets
        // a `project_id` via `project_for_path`. Best-effort: a missing
        // or unparseable `.snxprj` doesn't block opening the loose
        // schematic.
        let mut companion_mounts = iced::Task::none();
        if let Some(dir) = path.parent() {
            let stem = path
                .file_stem()
                .and_then(|segment| segment.to_str())
                .unwrap_or("");
            let companion = dir.join(format!("{stem}.snxprj"));
            if companion.exists() {
                match self.load_or_activate_project(&companion) {
                    // The companion project's cold `.snxlib` mounts
                    // prepare off-thread (#99 part 2c); its task is
                    // batched with this document's own read below so
                    // neither waits on the other.
                    Ok((_, mount_task)) => companion_mounts = mount_task,
                    Err(error) => {
                        crate::diagnostics::log_error("Failed to parse companion project", &error);
                    }
                }
            }
        }
        let title = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "Schematic".to_string());
        // Parked-engine restore — same Altium-parity rule as the
        // project-tree open path. Reparsing from disk would discard
        // edits the user made before closing the tab.
        if self.document_state.engines.contains_key(&path)
            && self.document_state.dirty_paths.contains(&path)
        {
            self.attach_parked_schematic_tab(path, title);
            return Ok(iced::Task::none());
        }
        // Read + parse off the UI thread — `update()` must never block
        // on disk IO (MVU rule 3). Mirrors `refresh_history_panel`'s
        // `Task::perform` + `spawn_blocking` pattern: the completion
        // message (`FileMsg::SchematicOpenFinished`) carries the
        // original path/title so the dispatch handler opens the tab
        // exactly as this function used to do inline.
        //
        // Mark the path in flight right before spawning — cleared in
        // both arms of `FileMsg::SchematicOpenFinished` (#478 review).
        self.document_state.pending_opens.insert(path.clone());
        let read_path = path.clone();
        // Batched, not sequenced: the companion project's library mounts
        // and this schematic's own read are independent, so neither waits
        // on the other (#99 part 2c).
        Ok(iced::Task::batch([
            companion_mounts,
            iced::Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || read_and_parse_schematic(&read_path))
                        .await
                        .unwrap_or_else(|e| Err(format!("spawn_blocking: {e}")))
                },
                move |result| {
                    Message::File(FileMsg::SchematicOpenFinished {
                        path,
                        title,
                        result: result.map(Box::new),
                    })
                },
            ),
        ]))
    }

    fn open_pcb_file(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        if self.activate_or_skip_duplicate_open(&path) {
            return Ok(iced::Task::none());
        }

        // Same companion-project resolution as `open_schematic_file` so
        // the PCB tab can resolve `project_id` for project-scoped
        // handlers.
        let mut companion_mounts = iced::Task::none();
        if let Some(dir) = path.parent() {
            let stem = path
                .file_stem()
                .and_then(|segment| segment.to_str())
                .unwrap_or("");
            let companion = dir.join(format!("{stem}.snxprj"));
            if companion.exists() {
                match self.load_or_activate_project(&companion) {
                    // The companion project's cold `.snxlib` mounts
                    // prepare off-thread (#99 part 2c); its task is
                    // batched with this document's own read below so
                    // neither waits on the other.
                    Ok((_, mount_task)) => companion_mounts = mount_task,
                    Err(error) => {
                        crate::diagnostics::log_error("Failed to parse companion project", &error);
                    }
                }
            }
        }
        let title = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "PCB".to_string());
        // Read + parse off the UI thread — same reasoning as
        // `open_schematic_file` above. Mark the path in flight right
        // before spawning — cleared in both arms of
        // `FileMsg::PcbOpenFinished` (#478 review).
        self.document_state.pending_opens.insert(path.clone());
        let read_path = path.clone();
        // Batched, not sequenced — same reasoning as
        // `open_schematic_file` above (#99 part 2c).
        Ok(iced::Task::batch([
            companion_mounts,
            iced::Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || read_and_parse_pcb(&read_path))
                        .await
                        .unwrap_or_else(|e| Err(format!("spawn_blocking: {e}")))
                },
                move |result| {
                    Message::File(FileMsg::PcbOpenFinished {
                        path,
                        title,
                        result: result.map(Box::new),
                    })
                },
            ),
        ]))
    }

    /// Import and open an Altium Designer file (.SchDoc, .PcbDoc, .PrjPcb, .SchLib, .PcbLib, .IntLib).
    pub(crate) fn open_altium_file(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        if self.activate_or_skip_duplicate_open(&path) {
            return Ok(iced::Task::none());
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ext == "prjpcb" {
            return self.open_altium_project_file(path);
        }

        let title = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .unwrap_or_else(|| "Altium Design".to_string());

        let read_path = path.clone();
        self.document_state.pending_opens.insert(path.clone());

        Ok(iced::Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    oxide_altium_importer::import_altium_file(&read_path)
                        .map_err(|e| format!("Altium import error: {e}"))
                })
                .await
                .unwrap_or_else(|e| Err(format!("spawn_blocking: {e}")))
            },
            move |result| match result {
                Ok(oxide_altium_importer::AltiumImportResult::Schematic(sheet)) => {
                    Message::File(FileMsg::SchematicOpenFinished {
                        path: path.clone(),
                        title: title.clone(),
                        result: Ok(Box::new(sheet)),
                    })
                }
                Ok(oxide_altium_importer::AltiumImportResult::Pcb(board)) => {
                    Message::File(FileMsg::PcbOpenFinished {
                        path: path.clone(),
                        title: title.clone(),
                        result: Ok(Box::new(board)),
                    })
                }
                Ok(oxide_altium_importer::AltiumImportResult::SymbolLibrary(symbols)) => {
                    Message::File(FileMsg::AltiumLibraryImported {
                        path: path.clone(),
                        title: title.clone(),
                        symbols,
                        footprints: Vec::new(),
                    })
                }
                Ok(oxide_altium_importer::AltiumImportResult::FootprintLibrary(footprints)) => {
                    Message::File(FileMsg::AltiumLibraryImported {
                        path: path.clone(),
                        title: title.clone(),
                        symbols: Vec::new(),
                        footprints,
                    })
                }
                Ok(oxide_altium_importer::AltiumImportResult::IntegratedLibrary(intlib)) => {
                    Message::File(FileMsg::AltiumLibraryImported {
                        path: path.clone(),
                        title: title.clone(),
                        symbols: intlib.symbols,
                        footprints: intlib.footprints,
                    })
                }
                Err(err) => {
                    if ext == "pcbdoc" {
                        Message::File(FileMsg::PcbOpenFinished {
                            path: path.clone(),
                            title: title.clone(),
                            result: Err(err),
                        })
                    } else {
                        Message::File(FileMsg::SchematicOpenFinished {
                            path: path.clone(),
                            title: title.clone(),
                            result: Err(err),
                        })
                    }
                }
            },
        ))
    }

    /// Import and activate an Altium `.PrjPcb` project container.
    fn open_altium_project_file(&mut self, prj_path: PathBuf) -> Result<iced::Task<Message>> {
        let dir = prj_path.parent().unwrap_or(std::path::Path::new("."));
        let prj_stem = prj_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("AltiumProject")
            .to_string();

        let content = std::fs::read_to_string(&prj_path).unwrap_or_default();

        let mut doc_paths = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(doc_path) = trimmed.strip_prefix("DocumentPath=") {
                let clean_path = doc_path.trim().replace('\\', "/");
                doc_paths.push(clean_path);
            }
        }

        // If no explicit DocumentPath keys found (e.g. empty or non-standard), scan directory
        if doc_paths.is_empty()
            && let Ok(entries) = std::fs::read_dir(dir)
        {
            for entry in entries.flatten() {
                let p = entry.path();
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if matches!(ext.as_str(), "schdoc" | "pcbdoc")
                    && let Some(name) = p.file_name().and_then(|n| n.to_str())
                {
                    doc_paths.push(name.to_string());
                }
            }
        }

        let mut schematic_root = None;
        let mut pcb_file = None;
        let mut sheets = Vec::new();

        for rel_doc in &doc_paths {
            let lower = rel_doc.to_ascii_lowercase();
            if lower.ends_with(".schdoc") {
                if schematic_root.is_none() {
                    schematic_root = Some(rel_doc.clone());
                }
                sheets.push(oxide_types::project::SheetEntry {
                    name: rel_doc.clone(),
                    filename: rel_doc.clone(),
                    symbols_count: 0,
                    wires_count: 0,
                    labels_count: 0,
                });
            } else if lower.ends_with(".pcbdoc") && pcb_file.is_none() {
                pcb_file = Some(rel_doc.clone());
            }
        }

        let project_data = oxide_types::project::ProjectData {
            name: prj_stem.clone(),
            dir: dir.to_string_lossy().to_string(),
            schematic_root: schematic_root.clone(),
            pcb_file: pcb_file.clone(),
            sheets,
            variant_definitions: Vec::new(),
            active_variant: None,
            libraries: Vec::new(),
            dependencies: Vec::new(),
            enable_git: false,
        };

        let id = self.document_state.mint_project_id();
        self.document_state
            .projects
            .push(crate::app::state::LoadedProject {
                id,
                path: prj_path.clone(),
                data: project_data,
                pending_libraries: std::collections::HashMap::new(),
            });
        self.document_state.active_project = Some(id);
        self.refresh_panel_ctx();

        // If schematic exists, open it as active tab; otherwise if PCB exists open PCB
        let mut tasks = Vec::new();
        if let Some(first_sch) = schematic_root {
            let sch_full = dir.join(first_sch);
            if sch_full.exists()
                && let Ok(t) = self.open_altium_file(sch_full)
            {
                tasks.push(t);
            }
        } else if let Some(pcb_name) = pcb_file {
            let pcb_full = dir.join(pcb_name);
            if pcb_full.exists()
                && let Ok(t) = self.open_altium_file(pcb_full)
            {
                tasks.push(t);
            }
        }

        Ok(iced::Task::batch(tasks))
    }

    /// S8 — open an Altium OutJob (INI-style output-job definition):
    /// parse its `OutputFileName*` entries, land the user on the
    /// OutputJobs panel, and log the job's outputs.
    fn handle_open_outjob(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("read outjob {}", path.display()))?;
        let mut outputs = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("OutputFileName")
                && let Some(eq) = rest.find('=')
            {
                let value = rest[eq + 1..].trim();
                if !value.is_empty() {
                    outputs.push(value.to_string());
                }
            }
        }
        let stem = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        crate::diagnostics::log_info(format!(
            "OutJob '{stem}': {} output(s) — {}",
            outputs.len(),
            outputs.join(", ")
        ));
        self.document_state.panel_ctx.outjob_last_status = Some(format!(
            "OutJob: {} output(s): {}",
            outputs.len(),
            outputs.join(", ")
        ));
        Ok(iced::Task::done(Message::Overlay(OverlayMsg::OpenPanel(
            crate::panels::PanelKind::OutputJobs,
        ))))
    }

    /// S8 — open an Altium PrjPcbStructure sidecar (the sheet-structure
    /// tree): log the schematic-sheet references it carries.
    fn handle_open_prjpcbstructure(&mut self, path: PathBuf) -> Result<iced::Task<Message>> {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("read prjpcbstructure {}", path.display()))?;
        let sheets = content.lines().filter(|l| l.contains(".SchDoc")).count();
        crate::diagnostics::log_info(format!(
            "PrjPcbStructure '{}': {} schematic-sheet reference(s).",
            path.file_stem().unwrap_or_default().to_string_lossy(),
            sheets
        ));
        Ok(iced::Task::none())
    }
}

/// Read + parse a schematic off the UI thread (the `spawn_blocking` body
/// for `open_schematic_file`). Dispatches on extension:
///
/// - `.oxsch` / `.aeda` — AEDA v2.0 canonical format (F1):
///   `oxide_aeda::mmap_load_aeda` + `aeda_to_sheet`.
/// - `.docsch` — legacy token-oriented codec (gzip `@B→@D→@P→@N→@C→@L→@T`):
///   `oxide_doc::read_doc` + `oxide_engine::doc_io::doc_to_sheet`.
/// - `.snxsch` and anything else — legacy TOML envelope, with an
///   S-expression fallback when the text starts with `(`.
///
/// Stringifies the full `anyhow` context chain so the error survives the
/// `Task::perform` boundary (`Message` is `Clone`; `anyhow::Error` is
/// not) — same shape as `HistoryLoaded`'s `Result<_, String>`.
fn read_and_parse_schematic(
    path: &std::path::Path,
) -> Result<oxide_types::schematic::SchematicSheet, String> {
    let ext = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "oxsch" | "aeda" => {
            let doc = oxide_aeda::mmap_load_aeda(path)
                .map_err(|err| format!("load AEDA {}: {err}", path.display()))?;
            Ok(oxide_aeda::aeda_to_sheet(&doc))
        }
        "docsch" => {
            let doc = oxide_doc::read_doc(path)
                .map_err(|err| format!("read .docsch {}: {err}", path.display()))?;
            Ok(oxide_engine::doc_io::doc_to_sheet(&doc))
        }
        _ => std::fs::read_to_string(path)
            .with_context(|| format!("read schematic {}", path.display()))
            .and_then(|text| {
                if text.trim_start().starts_with('(') {
                    oxide_sexpr_importer::parse_sexpr_schematic(&text)
                        .with_context(|| format!("parse S-expression schematic {}", path.display()))
                } else {
                    oxide_types::format::SnxSchematic::parse(&text)
                        .with_context(|| format!("parse schematic {}", path.display()))
                        .map(|schematic| schematic.sheet)
                }
            })
            .map_err(|err| format!("{err:#}")),
    }
}

/// Read + parse a PCB off the UI thread — see `read_and_parse_schematic`.
/// `.oxpcb` loads through AEDA v2.0 (`mmap_load_aeda` + `aeda_to_board`);
/// every other extension takes the legacy `.snxpcb` TOML / S-expression
/// path. (`.docpcb` has no board conversion yet — `doc_io` is sheet-only —
/// so it bails with the unsupported-type error from `open_document_path`
/// until that conversion lands.)
fn read_and_parse_pcb(path: &std::path::Path) -> Result<oxide_types::pcb::PcbBoard, String> {
    let ext = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "oxpcb" {
        let doc = oxide_aeda::mmap_load_aeda(path)
            .map_err(|err| format!("load AEDA {}: {err}", path.display()))?;
        return Ok(oxide_aeda::aeda_to_board(&doc));
    }
    std::fs::read_to_string(path)
        .with_context(|| format!("read pcb {}", path.display()))
        .and_then(|text| {
            if text.trim_start().starts_with('(') {
                oxide_sexpr_importer::parse_sexpr_pcb(&text)
                    .with_context(|| format!("parse S-expression pcb {}", path.display()))
            } else {
                oxide_types::format::SnxPcb::parse(&text)
                    .with_context(|| format!("parse pcb {}", path.display()))
                    .map(|pcb| pcb.board)
            }
        })
        .map_err(|err| format!("{err:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_symbol_sheet() -> oxide_types::schematic::SchematicSheet {
        let mut sheet = oxide_types::schematic::SchematicSheet {
            uuid: uuid::Uuid::new_v4(),
            version: 1,
            generator: "oxide-test".into(),
            generator_version: "1.0".into(),
            paper_size: "A4".into(),
            root_sheet_page: "1".into(),
            symbols: Vec::new(),
            wires: Vec::new(),
            junctions: Vec::new(),
            labels: Vec::new(),
            child_sheets: Vec::new(),
            no_connects: Vec::new(),
            text_notes: Vec::new(),
            buses: Vec::new(),
            bus_entries: Vec::new(),
            drawings: Vec::new(),
            no_erc_directives: Vec::new(),
            title_block: Default::default(),
            lib_symbols: Default::default(),
        };
        let mut sym = oxide_types::schematic::Symbol::empty();
        sym.lib_id = "LDO".into();
        sym.reference = "U1".into();
        sym.value = "3.3V".into();
        sym.footprint = "SOT23-5".into();
        sym.position = oxide_types::schematic::Point::new(10.0, 5.0);
        sheet.symbols.push(sym);
        sheet
    }

    fn one_footprint_board() -> oxide_types::pcb::PcbBoard {
        let mut board = oxide_types::pcb::PcbBoard::default();
        board.nets.push(oxide_types::pcb::NetDef {
            number: 1,
            name: "GND".into(),
        });
        board
    }

    /// F1 — every canonical + legacy schematic extension parses through
    /// the app's own reader (the same dispatch the `spawn_blocking` open
    /// path uses). `.oxsch`/`.aeda` go through AEDA v2.0, `.docsch`
    /// through the token codec, `.snxsch` through the legacy TOML
    /// envelope.
    #[test]
    fn read_and_parse_schematic_covers_all_extensions() {
        let tmp = tempfile::TempDir::new().expect("tempdir");
        let sheet = one_symbol_sheet();

        // .oxsch — canonical AEDA v2.0.
        let oxsch = tmp.path().join("canon.oxsch");
        oxide_aeda::write_aeda_atomic(&oxsch, &oxide_aeda::sheet_to_aeda(&sheet, "canon"))
            .expect("write .oxsch");
        let back = read_and_parse_schematic(&oxsch).expect("parse .oxsch");
        assert_eq!(back.symbols.len(), 1);
        assert_eq!(back.symbols[0].reference, "U1");

        // .aeda — single-file bundle, same codec.
        let aeda = tmp.path().join("bundle.aeda");
        oxide_aeda::write_aeda_atomic(&aeda, &oxide_aeda::sheet_to_aeda(&sheet, "bundle"))
            .expect("write .aeda");
        let back = read_and_parse_schematic(&aeda).expect("parse .aeda");
        assert_eq!(back.symbols[0].reference, "U1");

        // .docsch — legacy token codec (gzip on disk).
        let docsch = tmp.path().join("legacy.docsch");
        oxide_doc::write_doc_atomic(&docsch, &oxide_engine::doc_io::sheet_to_doc(&sheet))
            .expect("write .docsch");
        let bytes = std::fs::read(&docsch).expect("read .docsch");
        assert_eq!(&bytes[..2], &[0x1f, 0x8b], ".docsch is gzip on disk");
        let back = read_and_parse_schematic(&docsch).expect("parse .docsch");
        assert_eq!(back.symbols.len(), 1);
        assert_eq!(back.symbols[0].reference, "U1");

        // .snxsch — legacy TOML envelope (read-only legacy per F1).
        let snxsch = tmp.path().join("legacy.snxsch");
        let text = oxide_types::format::SnxSchematic::new(sheet.clone())
            .write_string()
            .expect("serialise .snxsch");
        std::fs::write(&snxsch, text).expect("write .snxsch");
        let back = read_and_parse_schematic(&snxsch).expect("parse .snxsch");
        assert_eq!(back.symbols[0].reference, "U1");
    }

    /// F1 — `.oxpcb` parses through AEDA v2.0; legacy `.snxpcb` keeps
    /// the TOML path; S-expression PCBs keep their fallback.
    #[test]
    fn read_and_parse_pcb_covers_oxpcb_and_legacy() {
        let tmp = tempfile::TempDir::new().expect("tempdir");
        let board = one_footprint_board();

        let oxpcb = tmp.path().join("canon.oxpcb");
        oxide_aeda::write_aeda_atomic(&oxpcb, &oxide_aeda::board_to_aeda(&board, "canon"))
            .expect("write .oxpcb");
        let back = read_and_parse_pcb(&oxpcb).expect("parse .oxpcb");
        assert_eq!(back.nets.len(), 1);
        assert_eq!(back.nets[0].name, "GND");

        let snxpcb = tmp.path().join("legacy.snxpcb");
        let text = oxide_types::format::SnxPcb::new(board.clone())
            .write_string()
            .expect("serialise .snxpcb");
        std::fs::write(&snxpcb, text).expect("write .snxpcb");
        let back = read_and_parse_pcb(&snxpcb).expect("parse .snxpcb");
        assert_eq!(back.nets[0].name, "GND");
    }
}
