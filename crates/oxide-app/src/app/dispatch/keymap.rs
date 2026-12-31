//! Keymap chord resolution.
//!
//! The keyboard subscription forwards each raw keystroke as
//! [`UiMsg::KeymapStroke`]. Resolution happens here, in `update`, where
//! `&mut self` is available — so the multi-stroke chord buffer lives in
//! [`UiState::keymap_pending_sequence`] instead of a process-global
//! static (sound across multiple windows, MVU-clean).
//!
//! A resolved command id is run through [`Oxide::dispatch_command`] —
//! the Command Registry's dispatch entry point (#278) — so the
//! keyboard is a plain consumer of the registry rather than owning
//! bridge logic itself.

use iced::Task;

use super::super::*;
use crate::app::dispatch::input::InputTarget;
use crate::keymap::{KeyStroke, KeyToken, ShortcutContext};

impl Oxide {
    /// Resolve one forwarded keystroke against the active keymap,
    /// accumulating multi-stroke chords in `keymap_pending_sequence`.
    ///
    /// A resolved command is dispatched through the normal
    /// [`Oxide::dispatch_update`] path, so it behaves exactly as if the
    /// mapped message had been sent directly. A partial chord keeps the
    /// buffer and waits; a definite miss clears it (with a single-stroke
    /// restart retry so a stale prefix can't wedge later keys).
    pub(super) fn resolve_keymap_stroke(
        &mut self,
        window: Option<iced::window::Id>,
        stroke: KeyStroke,
    ) -> Task<Message> {
        self.begin_or_continue_chord(self.input_target(window));
        let contexts = self.shortcut_contexts(window);
        // Phase 4.4 — pre-compute the Alt+letter menu target: when no
        // chord matched, a bare Alt+letter toggles that root menu's
        // keyboard overlay (Altium's Windows-convention menu access).
        // Alt chords that DO match (Alt+A annotate, Alt+3 3D view)
        // resolve above and never reach the fallback.
        let alt_root = Self::alt_menu_root_for(&stroke);
        let pcb_shortcut = if contexts.contains(&ShortcutContext::Pcb) {
            Some(stroke.clone())
        } else {
            None
        };
        self.ui_state.keymap_pending_sequence.push(stroke.clone());

        // S1.1 — delayed single-key fire: when this stroke ALONE
        // resolves to a command but a longer bound chord shares its
        // first stroke, hold the fire until the chord-timeout tick
        // (subscription) or the next stroke completes the chord.
        // Altium's own chord behaviour — bare `R` must not shadow
        // `R I`, and the bare key still fires if nothing follows.
        if self.ui_state.keymap_pending_sequence.len() == 1
            && self.ui_state.active_keymap.begins_longer_chord(&stroke)
            && self
                .ui_state
                .active_keymap
                .lookup(std::slice::from_ref(&stroke), &contexts)
                .command
                .is_some()
        {
            self.ui_state.chord_pending_single = Some((window, stroke.clone()));
            return iced::Task::none();
        }

        if let Some(task) = self.take_keymap_match(&contexts) {
            return task;
        }

        // Definite miss on the accumulated sequence. Restart from the
        // latest stroke alone so a stale prefix (e.g. an abandoned `P`)
        // can't swallow the next real shortcut.
        if self.ui_state.keymap_pending_sequence.len() > 1 {
            self.ui_state.keymap_pending_sequence.clear();
            self.ui_state.keymap_pending_sequence.push(stroke);
            if let Some(task) = self.take_keymap_match(&contexts) {
                return task;
            }
        }

        self.ui_state.keymap_pending_sequence.clear();
        if let Some(s) = pcb_shortcut {
            let m = s.modifiers;
            if let KeyToken::Character(ch) = &s.key {
                if !m.ctrl && !m.alt && !m.shift && !m.command {
                    if let Some(c) = ch.chars().next().filter(|_| ch.len() == 1)
                        && let Some(mode) =
                            crate::panels::pcb_view_select::PcbViewMode::from_shortcut_key(c)
                    {
                        self.apply_pcb_view_mode(mode);
                        return self.finish_update();
                    }
                } else if m.ctrl && !m.alt && !m.shift {
                    if ch.eq_ignore_ascii_case("h") {
                        self.handle_pcb_select_connected_copper();
                        return self.finish_update();
                    }
                    if ch.eq_ignore_ascii_case("b") {
                        self.handle_pcb_select_inside_board_shape();
                        return self.finish_update();
                    }
                }
            }
        }
        if let Some(label) = alt_root {
            let current = self.ui_state.alt_menu_open.take();
            self.ui_state.alt_menu_open = if current.as_deref() == Some(label.as_str()) {
                None
            } else {
                Some(label)
            };
            return Task::none();
        }
        Task::none()
    }

    /// Phase 4.4 — the root-menu label a bare Alt+letter stroke names
    /// (Alt+F → File, Alt+E → Edit, …). `None` for any other stroke:
    /// Alt chords with other modifiers, non-letter keys, and letters
    /// with no menu root.
    fn alt_menu_root_for(stroke: &KeyStroke) -> Option<String> {
        let m = stroke.modifiers;
        if !m.alt || m.ctrl || m.shift || m.command {
            return None;
        }
        match &stroke.key {
            KeyToken::Character(ch) => {
                let label = match ch.as_str() {
                    "f" => "File",
                    "e" => "Edit",
                    "v" => "View",
                    "p" => "Place",
                    "r" => "Route",
                    "d" => "Design",
                    "t" => "Tools",
                    "w" => "Window",
                    "h" => "Help",
                    _ => return None,
                };
                Some(label.to_string())
            }
            _ => None,
        }
    }

    /// Look the current pending sequence up in the active keymap.
    ///
    /// Returns `Some(task)` when the sequence is consumed — either it
    /// resolved to a command (dispatched), matched a binding with no
    /// dispatch arm yet (no-op), or is a live prefix of a longer chord
    /// (buffer kept, no-op). Returns `None` on a definite miss so the
    /// caller can apply its restart retry / fall through.
    fn take_keymap_match(&mut self, contexts: &[ShortcutContext]) -> Option<Task<Message>> {
        let lookup = self
            .ui_state
            .active_keymap
            .lookup(&self.ui_state.keymap_pending_sequence, contexts);

        if let Some(command) = lookup.command.as_ref() {
            self.ui_state.keymap_pending_sequence.clear();
            // A chord completed (or a non-conflicting single key
            // fired) — any delayed single-key hold is stale now.
            self.ui_state.chord_pending_single = None;
            return Some(self.dispatch_command(command, crate::app::command::CommandArgs::none()));
        }
        if lookup.matched {
            self.ui_state.keymap_pending_sequence.clear();
            self.ui_state.chord_pending_single = None;
            return Some(Task::none());
        }
        if lookup.pending {
            // Prefix of a longer chord — keep the buffer and wait.
            return Some(Task::none());
        }
        None
    }

    /// Attach the pending chord buffer to `target`, dropping whatever
    /// prefix belonged to a different one (#559).
    ///
    /// `keymap_pending_sequence` is app-wide, so without this a sequence
    /// could begin in one window, complete in another, and resolve
    /// against the contexts of a third.
    fn begin_or_continue_chord(&mut self, target: InputTarget) {
        if self.ui_state.keymap_pending_target == Some(target) {
            return;
        }
        self.ui_state.keymap_pending_sequence.clear();
        self.ui_state.keymap_pending_target = Some(target);
    }

    /// Which shortcut contexts are live for a stroke typed in `window`
    /// (#559).
    ///
    /// These used to be derived from `document_state.active_tab` — the
    /// MAIN window's tab — no matter where the stroke came from, so a
    /// shortcut pressed in an undocked schematic window resolved against
    /// the main window's footprint / symbol / library contexts.
    fn shortcut_contexts(&self, window: Option<iced::window::Id>) -> Vec<ShortcutContext> {
        let mut contexts = vec![ShortcutContext::Global];
        match self.input_target(window) {
            // Unchanged: the main window's contexts follow its active tab.
            InputTarget::Main => {
                if self.has_active_schematic() {
                    contexts.push(ShortcutContext::Schematic);
                }
                if self.has_active_pcb() {
                    contexts.push(ShortcutContext::Pcb);
                }
                // S1.2 — placement-state context: digit/punctuation
                // chords (4–9 3D-body/via ops, `,`/`.` arc radius,
                // `/` fanout, T/V sheet-entry) only resolve while a
                // placement or routing session is live.
                if self.document_state.panel_ctx.pre_placement.is_some()
                    || self.interaction_state.current_tool != Tool::Select
                {
                    contexts.push(ShortcutContext::Placement);
                }
                match self
                    .document_state
                    .tabs
                    .get(self.document_state.active_tab)
                    .map(|tab| &tab.kind)
                {
                    Some(TabKind::FootprintEditor(_)) => {
                        contexts.push(ShortcutContext::Footprint);
                        contexts.push(ShortcutContext::Library);
                    }
                    Some(TabKind::SymbolEditor(_)) | Some(TabKind::LibraryBrowser(_)) => {
                        contexts.push(ShortcutContext::Library);
                    }
                    _ => {}
                }
            }

            // An undocked tab carries its own document. `view_center`
            // gates the footprint / symbol / library-browser surfaces on
            // `is_main`, so such a window can only ever host a schematic
            // or PCB canvas — `Footprint` and `Library` are unreachable
            // there by construction, not by omission.
            InputTarget::UndockedTab => {
                let has_schematic = window
                    .and_then(|id| self.document_state.engine_for_window(id, &self.ui_state))
                    .is_some();
                if has_schematic {
                    contexts.push(ShortcutContext::Schematic);
                } else if self.has_active_pcb() {
                    contexts.push(ShortcutContext::Pcb);
                }
            }

            // No document surface, so nothing document-scoped may fire:
            // the command would act on a canvas in a window the user is
            // not looking at. Global commands still work.
            InputTarget::DetachedModal(_)
            | InputTarget::DetachedPanel
            | InputTarget::ComponentEditor => {}
        }
        contexts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::{ModalId, WindowKind};
    use crate::app::{Oxide, TabInfo, TabKind};

    fn app_with_footprint_tab() -> Oxide {
        let (mut app, _boot) = Oxide::new();
        let path = std::path::PathBuf::from("/tmp/part.snxfpt");
        app.document_state.tabs.push(TabInfo {
            title: "part".to_string(),
            path: path.clone(),
            cached_document: None,
            dirty: false,
            project_id: None,
            kind: TabKind::FootprintEditor(path),
        });
        app.document_state.active_tab = 0;
        app
    }

    fn open_window(app: &mut Oxide, kind: WindowKind) -> iced::window::Id {
        let id = iced::window::Id::unique();
        app.ui_state.windows.insert(id, kind);
        id
    }

    fn undocked(app: &mut Oxide) -> iced::window::Id {
        open_window(
            app,
            WindowKind::UndockedTab {
                path: std::path::PathBuf::from("/tmp/sheet.snxsch"),
                title: "sheet".to_string(),
            },
        )
    }

    /// The #559 bug, stated as a contrast: the SAME app state resolves to
    /// different contexts depending on which window typed the stroke.
    /// Before this, both answers were the main window's.
    #[test]
    fn an_undocked_window_does_not_inherit_the_main_windows_editor_contexts() {
        let mut app = app_with_footprint_tab();
        let tab = undocked(&mut app);

        let main = app.shortcut_contexts(app.ui_state.main_window_id);
        assert!(
            main.contains(&ShortcutContext::Footprint) && main.contains(&ShortcutContext::Library),
            "the main window really is showing a footprint editor: {main:?}"
        );

        let elsewhere = app.shortcut_contexts(Some(tab));
        assert!(
            !elsewhere.contains(&ShortcutContext::Footprint)
                && !elsewhere.contains(&ShortcutContext::Library),
            "an undocked window cannot host those surfaces (`view_center` gates \
             them on `is_main`), so their contexts must not be live: {elsewhere:?}"
        );
    }

    #[test]
    fn windows_that_paint_no_document_get_global_only() {
        let mut app = app_with_footprint_tab();
        let modal = open_window(&mut app, WindowKind::DetachedModal(ModalId::ErcDialog));
        let panel = open_window(
            &mut app,
            WindowKind::DetachedPanel(crate::panels::PanelKind::Projects),
        );
        let editor = open_window(
            &mut app,
            WindowKind::ComponentEditor {
                library_path: std::path::PathBuf::from("/tmp/parts.snxlib"),
                table: "Resistors".to_string(),
                row_id: oxide_library::RowId::new(),
            },
        );

        for window in [modal, panel, editor] {
            assert_eq!(
                app.shortcut_contexts(Some(window)),
                vec![ShortcutContext::Global],
                "a document-scoped command here would act on a canvas in \
                 another window"
            );
        }
    }

    #[test]
    fn a_synthesised_stroke_resolves_as_the_main_window() {
        let app = app_with_footprint_tab();
        assert_eq!(
            app.shortcut_contexts(None),
            app.shortcut_contexts(app.ui_state.main_window_id),
            "`cancel_current_tool` and friends name no window and must not \
             lose the main window's contexts"
        );
    }

    /// The chord buffer is app-wide, so a prefix begun in one window must
    /// not be completed in another.
    ///
    /// Tested against `begin_or_continue_chord` rather than through
    /// `resolve_keymap_stroke`: the resolver clears the buffer again on a
    /// definite miss, which would leave it empty either way and make the
    /// assertion vacuous.
    #[test]
    fn a_chord_prefix_does_not_survive_a_change_of_window() {
        let mut app = app_with_footprint_tab();
        let stroke = crate::keymap::KeyStroke::from_iced(
            &iced::keyboard::Key::Character("p".into()),
            iced::keyboard::Modifiers::default(),
        )
        .expect("`p` is expressible");

        app.ui_state.keymap_pending_sequence = vec![stroke.clone()];
        app.ui_state.keymap_pending_target = Some(InputTarget::Main);

        app.begin_or_continue_chord(InputTarget::Main);
        assert_eq!(
            app.ui_state.keymap_pending_sequence.len(),
            1,
            "another stroke from the same window continues the chord"
        );

        app.begin_or_continue_chord(InputTarget::UndockedTab);
        assert!(
            app.ui_state.keymap_pending_sequence.is_empty(),
            "a stroke from a different window drops the old prefix"
        );
        assert_eq!(
            app.ui_state.keymap_pending_target,
            Some(InputTarget::UndockedTab),
            "and the buffer now belongs to the window that typed into it"
        );
    }
}
