//! Project-level context-menu actions for the project-navigation dock —
//!
//! Extracted verbatim from the project-navigation dock handlers
//! (`handlers/dock/project_navigation`); pure code motion, zero
//! behaviour change.

use super::*;

impl Oxide {
    pub(crate) fn open_project_options_dialog(&mut self, tree_path: Vec<usize>) {
        let Some(&project_idx) = tree_path.first() else {
            return;
        };
        let Some(project) = self.document_state.projects.get(project_idx) else {
            return;
        };
        self.ui_state.project_options = Some(crate::app::ProjectOptionsState {
            project_idx,
            name: project.data.name.clone(),
            directory: project.data.dir.clone(),
            schematic_root: project.data.schematic_root.clone(),
            pcb_file: project.data.pcb_file.clone(),
            library_count: project.data.libraries.len(),
        });
    }

    /// P2 — Project Packager (was the disabled "(v4.2)" stub):
    /// collect the project's design files (schematic root, PCB,
    /// libraries, sheets) into a `<name>.pack/` folder beside the
    /// project with a `manifest.txt`, the release bundle AD's
    /// Packager produces.
    pub(crate) fn pack_project(&mut self, tree_path: Vec<usize>) {
        let Some(&project_idx) = tree_path.first() else {
            return;
        };
        let Some(project) = self.document_state.projects.get(project_idx) else {
            return;
        };
        let dir = std::path::PathBuf::from(&project.data.dir);
        let name = project.data.name.clone();
        let pack_dir = dir.join(format!("{name}.pack"));
        if let Err(e) = std::fs::create_dir_all(&pack_dir) {
            crate::diagnostics::log_error("Project Packager: create pack dir", &e.into());
            return;
        }
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        if let Some(s) = &project.data.schematic_root {
            files.push(dir.join(s));
        }
        if let Some(p) = &project.data.pcb_file {
            files.push(dir.join(p));
        }
        for sheet in &project.data.sheets {
            files.push(dir.join(&sheet.filename));
        }
        for lib in &project.data.libraries {
            files.push(if lib.path.is_absolute() {
                lib.path.clone()
            } else {
                dir.join(&lib.path)
            });
        }
        let mut packed = 0usize;
        let mut manifest = format!("Oxide Project Packager — {name}\n");
        for f in &files {
            if f.is_file() {
                let dest = pack_dir.join(f.file_name().unwrap_or_default());
                match std::fs::copy(f, &dest) {
                    Ok(_) => {
                        packed += 1;
                        manifest.push_str(&format!("{}\n", f.display()));
                    }
                    Err(e) => {
                        manifest.push_str(&format!("FAILED {}: {e}\n", f.display()));
                    }
                }
            }
        }
        let manifest_path = pack_dir.join("manifest.txt");
        drop(std::fs::write(&manifest_path, manifest));
        crate::diagnostics::log_info(format!(
            "Project Packager: packed {packed} file(s) into {}",
            pack_dir.display()
        ));
    }

    /// Validate Project — promote the project to active, ensure its
    /// root schematic is open, then dispatch the existing ERC dialog.
    /// `tree_path[0]` is the owning project; we open the schematic
    /// root if no tab from this project is currently active so the
    /// ERC engine targets the right sheet.
    pub(crate) fn run_validate_project(&mut self, tree_path: Vec<usize>) -> iced::Task<Message> {
        let Some(&project_idx) = tree_path.first() else {
            return iced::Task::none();
        };
        let project = match self.document_state.projects.get(project_idx) {
            Some(p) => p,
            None => return iced::Task::none(),
        };
        let project_id = project.id;
        let project_dir = match project.path.parent() {
            Some(d) => d.to_path_buf(),
            None => return iced::Task::none(),
        };
        let schematic_root = project.data.schematic_root.clone();
        self.document_state.active_project = Some(project_id);

        // If the active tab already belongs to this project we're good;
        // otherwise open the schematic_root so ERC has a sheet to walk.
        // The open is now async (`open_schematic_file` reads+parses off
        // the UI thread), so batch its Task instead of assuming it has
        // landed before the ERC dialog opens — the dialog itself just
        // flips a flag and reads the active document at render time, so
        // it degrades gracefully if the schematic is still in flight.
        let active_belongs = self
            .document_state
            .tabs
            .get(self.document_state.active_tab)
            .map(|t| t.project_id == Some(project_id))
            .unwrap_or(false);
        let open_task = if !active_belongs && let Some(root) = schematic_root {
            let path = project_dir.join(&root);
            if path.exists() {
                self.handle_document_file_opened(Some(path))
            } else {
                iced::Task::none()
            }
        } else {
            iced::Task::none()
        };
        self.refresh_panel_ctx();
        let erc_task = self.update(Message::Erc(ErcMsg::OpenDialog));
        iced::Task::batch([open_task, erc_task])
    }
}
