//! `Oxide::subscription` — keyboard / window / tick event wiring.
//! Split from `app/bootstrap.rs` as pure code motion.

use super::super::*;

use crate::app::view::overlay_id::OverlayId;
use iced::Subscription;

/// Which overlays are open, as the Esc ladder sees them.
///
/// A named struct rather than the positional tuple this used to be: with
/// twelve same-typed `bool`s, swapping two of them silently routed Esc to
/// the wrong modal, with nothing to catch it.
///
/// **Built in `update`, not in the subscription** (#535). Until then this
/// was baked into `Subscription::with`, which forced `Hash` and — by
/// choice, not by the bound — `Copy`. That made per-modal payloads
/// unrepresentable: the per-browser delete-confirm rung could not exist,
/// because its Cancel message needs an owned `PathBuf`. Resolving against
/// live state instead drops both, and removes a one-update staleness
/// window as well, since the subscription snapshot was rebuilt only
/// *after* `update` returned — so an Esc in the same frame as a
/// click-Close saw the pre-click world.
///
/// Only [`KeyContext`] stays in the hashed subscription payload now.
#[derive(Clone, Default)]
struct OpenOverlays {
    find_replace_open: bool,
    kbd_shortcuts_open: bool,
    rules_modal_open: bool,
    /// Phase 4.4 — the Alt+letter menu overlay is open.
    alt_menu_open: bool,
    /// Phase 6.1 — the Find Similar Objects dialog is open.
    find_similar_open: bool,
    first_run_tour_open: bool,
    prefs_open: bool,
    annotate_open: bool,
    erc_open: bool,
    rename_open: bool,
    remove_open: bool,
    enable_vc_open: bool,
    library_create_options_open: bool,
    passive_calculator_open: bool,
    /// Phase 2 — the app-level Align… dialog is open
    /// (`UiState::align_dialog.is_some()`).
    align_dialog_open: bool,
    // #514 — the rest of the Esc ladder. Each closes exactly one gap that
    // used to fall through to the `Tool::Select` reset behind the modal.
    annotate_reset_confirm_open: bool,
    app_quit_confirm_open: bool,
    project_close_confirm_open: bool,
    project_options_open: bool,
    grid_properties_open: bool,
    selection_filter_custom_open: bool,
    library_picker_open: bool,
    library_document_options_open: bool,
    library_updates_open: bool,
    library_primitive_picker_open: bool,
    close_library_confirm_open: bool,
    /// `None` while no library-recovery dialog is open. `RecoveryDialog`
    /// (`crate::library::recovery`) itself carries a `PathBuf` (and, for
    /// the broken-binding case, a `String`/`Uuid`), so it can't be
    /// embedded directly in this `Copy + Hash` struct — this discriminant
    /// is the cheap stand-in that lets Esc still pick the right one of
    /// the three dialogs' own Cancel-choice messages.
    recovery_kind: Option<RecoveryKind>,
    error_notice_open: bool,
    netlist_incomplete_prompt_open: bool,
    print_preview_open: bool,
    bom_preview_open: bool,
    net_color_custom_open: bool,
    /// The `.snxlib` whose Library Browser has a delete-row confirm open,
    /// if any.
    ///
    /// A payload, not a `bool`, because
    /// `LibraryMessage::BrowserDeleteRowCancel` is addressed to a specific
    /// library — the modal is per-browser-tab. This is the field that
    /// could not exist while the struct travelled through
    /// `Subscription::with` as a `Copy` type, which is why this modal was
    /// the one documented hole in the ladder (#514, #526).
    delete_confirm: Option<std::path::PathBuf>,
}

// `KeyContext` used to live here — the slice of modal state the
// subscription closure branched on before producing any message. #557
// phase 1 deleted it along with the closure: those branches now run in
// `app/dispatch/input.rs` against live state, so the keyboard
// subscription carries no state at all and its identity is constant for
// the process lifetime.

/// Which of the three library-recovery flows is open — see
/// `OpenOverlays::recovery_kind`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum RecoveryKind {
    LibraryMissing,
    GitMissing,
    BrokenBinding,
}

impl OpenOverlays {
    /// The Esc ladder: which modal a bare Esc dismisses. `None` means no
    /// modal claimed the key, so the caller falls through to
    /// `Message::EscapePressed` (the tool reset).
    ///
    /// **Ordering is not decided here.** It is read off
    /// [`PAINT_ORDER`](crate::app::view::overlay_id::PAINT_ORDER) walked
    /// BACKWARD — whatever paints on top wins Esc — so a reorder happens
    /// in exactly one place and reaches the painter and this ladder at
    /// once. Until #535 part 2 this was 25 hand-written `if`s that a doc
    /// comment asked you to keep in the exact reverse of a list in
    /// another file; every ordering bug found across #514's review rounds
    /// was that request not honoured in one spot, and patching the pairs
    /// one at a time kept reintroducing new violations elsewhere.
    ///
    /// [`visible`](crate::app::view::overlay_id::visible) supplies the
    /// blocking-modal cutoff, so the "resolve only within the visible
    /// five" guard is no longer written out here either — it falls out of
    /// walking a shorter slice.
    ///
    /// What this still does NOT quantify over is every modal in the app —
    /// only over *fields of `OpenOverlays`*. That gap is real (see
    /// `every_modal_claims_escape` at the foot of this file) and is
    /// exactly what let #511 (the passive calculator) and #514 (~14 more
    /// modals) ship with no rung at all. A field that IS here and has no
    /// rung is a live bug: Esc falls through and silently resets the
    /// active canvas tool *behind* the open modal.
    /// `every_ladder_field_claims_escape` fails if a new field arrives
    /// without one.
    fn escape_message(&self) -> Option<Message> {
        crate::app::view::overlay_id::visible(self.has_blocking_modal())
            .iter()
            .rev()
            .find_map(|id| self.rung(*id))
    }

    /// Whether a blocking modal owns the overlay stack — i.e. whether
    /// everything painted after the pre-blocking block is suppressed.
    ///
    /// Mirrors `Oxide::has_blocking_modal`
    /// (`app/view/overlays/bars.rs`). The two agreed on three of their
    /// four terms until #547: `print_preview_open` was already false here
    /// once Print Preview had been detached into its own OS window, while
    /// the painter's predicate ignored detachment and kept suppressing —
    /// so the main window painted ZERO overlays behind a detached
    /// preview while Esc still resolved against the ones it wasn't
    /// painting. The painter now carries the same filter and the terms
    /// match one for one.
    fn has_blocking_modal(&self) -> bool {
        self.error_notice_open
            || self.netlist_incomplete_prompt_open
            || self.print_preview_open
            || self.net_color_custom_open
    }

    /// The Cancel/Close message `id` claims for Esc, or `None` when that
    /// overlay is closed — or has no rung by design.
    ///
    /// Arms are listed in `PAINT_ORDER` sequence so a reviewer can read
    /// the array and this match side by side. The match is exhaustive,
    /// which is what makes "a new overlay silently has no Esc" a compile
    /// error instead of a bug report.
    fn rung(&self, id: OverlayId) -> Option<Message> {
        match id {
            // ── Pre-blocking block ──────────────────────────────────
            // When a blocking modal is up these five are the ONLY ids
            // `visible` hands back, which is what stops Esc cancelling an
            // invisible dialog behind an export-error card: Alt+F4 sets
            // `app_quit_confirm` with no modal check on that path, and
            // keymap strokes are not modal-gated either, so those flags
            // really can be set while only the blocking card paints.
            //
            // `BomPreview` sits in this prefix without being one of the
            // four blocking members — the "five, not four" oddity the old
            // guard spelled out in prose.
            OverlayId::ErrorNotice => self
                .error_notice_open
                .then(|| Message::Overlay(OverlayMsg::DismissErrorNotice)),
            // Cancel path only — the prompt's other action is "Export
            // anyway (incomplete)", which Esc must never trigger.
            OverlayId::NetlistIncompletePrompt => self
                .netlist_incomplete_prompt_open
                .then(|| Message::Export(ExportMsg::NetlistCancelIncomplete)),
            OverlayId::PrintPreview => self
                .print_preview_open
                .then(|| Message::PrintPreview(PrintPreviewMsg::Close)),
            OverlayId::BomPreview => self
                .bom_preview_open
                .then(|| Message::BomPreview(BomPreviewMsg::Close)),
            OverlayId::NetColorCustom => self
                .net_color_custom_open
                .then(|| Message::NetColor(NetColorMsg::CustomShow(false))),

            // ── Editor chrome, menus, pickers, panels: no rung ───────
            // None of these is a modal; Esc over a context menu resets
            // the tool, as it always has.
            //
            // `FootprintAlign` looks like an omission and is not. #370
            // gives the footprint Align… dialog an Esc of its own,
            // resolved in `dispatch/mod.rs` AFTER this ladder returns
            // `None`. Folding it in here would rank it at paint slot 11,
            // i.e. above `BomPreview` at slot 4, changing what Esc does
            // when both are open. Arguably a fix — align does paint on
            // top — but a behaviour change, and part 2 is a derivation.
            OverlayId::PlacementPaused
            | OverlayId::SchematicActiveBar
            | OverlayId::PcbActiveBar
            | OverlayId::FootprintActiveBar
            | OverlayId::FootprintContextMenu
            | OverlayId::FootprintMoveBy
            | OverlayId::FootprintAlign
            | OverlayId::SymbolEditorActiveBar
            | OverlayId::SymbolContextMenu
            | OverlayId::TextEdit
            | OverlayId::ActiveBarMenu
            | OverlayId::ContextMenu
            | OverlayId::TabContextMenu
            | OverlayId::ProjectTreeContextMenu
            | OverlayId::GridPicker
            | OverlayId::PanelList
            | OverlayId::DockDragZone
            | OverlayId::FloatingPanels => None,

            // ── Phase 4.4 — the Alt+letter menu overlay ─────────────
            // State-gated like the dialogs: with no menu open the rung
            // is silent, so the quiet-fixture assertion and the Esc
            // ladder fall through to the next real surface.
            OverlayId::AltMenu => self.alt_menu_open.then(|| Message::Ui(UiMsg::AltMenuClose)),

            // ── Phase 6.1 — the Find Similar Objects dialog ─────────
            OverlayId::FindSimilar => self
                .find_similar_open
                .then(|| Message::FindSimilar(FindSimilarMsg::Close)),

            // ── Dialogs ─────────────────────────────────────────────
            OverlayId::Preferences => self
                .prefs_open
                .then(|| Message::Preferences(PreferencesMsg::Close)),
            OverlayId::FindReplace => self
                .find_replace_open
                .then(|| Message::FindReplaceMsg(crate::find_replace::FindReplaceMsg::Close)),
            OverlayId::KeyboardShortcuts => self
                .kbd_shortcuts_open
                .then(|| Message::Overlay(OverlayMsg::CloseKeyboardShortcuts)),
            OverlayId::RulesModal => self
                .rules_modal_open
                .then(|| Message::Overlay(OverlayMsg::CloseRulesModal)),
            OverlayId::PassiveCalculator => self
                .passive_calculator_open
                .then(|| Message::Overlay(OverlayMsg::ClosePassiveCalculator)),
            OverlayId::AlignDialog => self
                .align_dialog_open
                .then(|| Message::Ui(UiMsg::AlignCancel)),
            OverlayId::AltiumCatalog => None,
            OverlayId::FirstRunTour => self
                .first_run_tour_open
                .then(|| Message::Overlay(OverlayMsg::DismissFirstRunTour)),
            OverlayId::RenameDialog => self.rename_open.then(|| Message::Rename(RenameMsg::Close)),
            OverlayId::RemoveDialog => self.remove_open.then(|| Message::Remove(RemoveMsg::Close)),
            OverlayId::ProjectCloseConfirm => self
                .project_close_confirm_open
                .then(|| Message::Project(ProjectMsg::CloseConfirm(ProjectCloseChoice::Cancel))),
            OverlayId::AppQuitConfirm => self
                .app_quit_confirm_open
                .then(|| Message::Project(ProjectMsg::AppQuitConfirm(ProjectCloseChoice::Cancel))),
            OverlayId::ProjectOptions => self
                .project_options_open
                .then(|| Message::Project(ProjectMsg::CloseOptions)),
            OverlayId::EnableVersionControl => self
                .enable_vc_open
                .then(|| Message::EnableVersionControl(EnableVersionControlMsg::Close)),
            OverlayId::GridProperties => self
                .grid_properties_open
                .then(|| Message::GridProperties(GridPropertiesMsg::Close)),
            OverlayId::SelectionFilterCustom => self
                .selection_filter_custom_open
                .then(|| Message::SelectionFilter(SelectionFilterMsg::CloseCustom)),
            OverlayId::AnnotateDialog => self
                .annotate_open
                .then(|| Message::Annotate(AnnotateMsg::CloseDialog)),
            // Child confirm of the annotate dialog, with its own Cancel
            // (`CloseResetConfirm`, not `CloseDialog`). It outranks its
            // parent — closing the parent first would orphan the confirm —
            // and it outranks it because it paints later, which
            // `PAINT_ORDER` now states instead of a comment asking you to
            // take it on trust.
            OverlayId::AnnotateResetConfirm => self
                .annotate_reset_confirm_open
                .then(|| Message::Annotate(AnnotateMsg::CloseResetConfirm)),
            OverlayId::ErcDialog => self.erc_open.then(|| Message::Erc(ErcMsg::CloseDialog)),

            // ── Library modals ──────────────────────────────────────
            OverlayId::LibraryPicker => self
                .library_picker_open
                .then(|| Message::Library(crate::library::messages::LibraryMessage::ClosePicker)),
            // Two known gaps, both pre-dating #535 and neither closed
            // here: the New Component modal has no `OpenOverlays` field
            // at all (one of the modals `every_modal_claims_escape` still
            // allows through), and the Edit Component Details modal is
            // gated dead behind `EDIT_MODAL_ENABLED = false` — it needs a
            // rung the day it is re-enabled, not before.
            OverlayId::NewComponent | OverlayId::EditRowModal => None,
            // The one rung carrying owned data, and the reason the ladder
            // moved out of the subscription in part 1: this Cancel is
            // addressed to ONE library, and a `PathBuf` could not ride
            // inside the old `Copy` payload.
            OverlayId::DeleteConfirm => self.delete_confirm.clone().map(|library_path| {
                Message::Library(
                    crate::library::messages::LibraryMessage::BrowserDeleteRowCancel {
                        library_path,
                    },
                )
            }),
            OverlayId::PrimitivePicker => self.library_primitive_picker_open.then(|| {
                Message::Library(crate::library::messages::LibraryMessage::PrimitivePicker(
                    crate::library::messages::PrimitivePickerMsg::Cancel,
                ))
            }),
            OverlayId::DocumentOptions => self.library_document_options_open.then(|| {
                Message::Library(crate::library::messages::LibraryMessage::DocumentOptionsCancel)
            }),
            OverlayId::CreateOptions => self.library_create_options_open.then(|| {
                Message::Library(
                    crate::library::messages::LibraryMessage::LibraryCreateOptionsCancel,
                )
            }),
            OverlayId::CloseLibraryConfirm => self.close_library_confirm_open.then(|| {
                Message::Library(
                    crate::library::messages::LibraryMessage::CloseLibraryConfirm(
                        crate::library::messages::CloseLibraryChoice::Cancel,
                    ),
                )
            }),
            OverlayId::LibraryRecovery => self.recovery_kind.map(|kind| match kind {
                RecoveryKind::LibraryMissing => Message::Library(
                    crate::library::messages::LibraryMessage::RecoveryLibraryMissing(
                        crate::library::recovery::LibraryMissingChoice::Cancel,
                    ),
                ),
                RecoveryKind::GitMissing => Message::Library(
                    crate::library::messages::LibraryMessage::RecoveryGitMissing(
                        crate::library::recovery::GitMissingChoice::Cancel,
                    ),
                ),
                RecoveryKind::BrokenBinding => Message::Library(
                    crate::library::messages::LibraryMessage::RecoveryBrokenBinding(
                        crate::library::recovery::BrokenBindingChoice::Cancel,
                    ),
                ),
            }),

            // ── Painted last ────────────────────────────────────────
            // The command palette and the chord recorder swallow keyboard
            // input wholesale before the ladder is reached, so their Esc
            // lives in `app/dispatch/input.rs` — `claim_command_palette`
            // and `claim_keymap_recorder`, which resolve against live
            // `ui_state` and never reach this table (#557). The hover
            // tooltip is not dismissible at all.
            OverlayId::CommandPalette | OverlayId::HoverTooltip => None,
            OverlayId::LibraryUpdates => self.library_updates_open.then(|| {
                Message::Library(crate::library::messages::LibraryMessage::LibraryUpdatesCancel)
            }),
        }
    }
}

/// Which overlay slot a detachable modal occupies in the main window
/// (#547).
///
/// The pairing exists so an Esc typed in a detached window can be
/// answered from the SAME rung table the in-window card resolves
/// against, instead of a second list of Close messages that would drift
/// out of step with it. Exhaustive over `ModalId`, so a new detachable
/// modal is a compile error here rather than a silent fall-through to
/// the main window's tool reset.
///
/// `None` is not an omission: `MoveSelection`, `NetColorPalette` and
/// `ParameterManager` have no `OverlayId` and no `OpenOverlays` field —
/// they are part of the `every_modal_claims_escape` gap, and Esc does
/// nothing over their in-window cards either.
fn modal_overlay_id(modal: crate::app::state::ModalId) -> Option<OverlayId> {
    use crate::app::state::ModalId;
    match modal {
        ModalId::AnnotateDialog => Some(OverlayId::AnnotateDialog),
        ModalId::AnnotateResetConfirm => Some(OverlayId::AnnotateResetConfirm),
        ModalId::ErcDialog => Some(OverlayId::ErcDialog),
        ModalId::Preferences => Some(OverlayId::Preferences),
        ModalId::FindReplace => Some(OverlayId::FindReplace),
        // Phase 3.1 — the in-app picker is a detached modal without an
        // OverlayId (same gap class as the others listed above).
        ModalId::FilePicker => None,
        ModalId::RenameDialog => Some(OverlayId::RenameDialog),
        ModalId::RemoveDialog => Some(OverlayId::RemoveDialog),
        ModalId::PrintPreview => Some(OverlayId::PrintPreview),
        ModalId::BomPreview => Some(OverlayId::BomPreview),
        ModalId::ProjectOptions => Some(OverlayId::ProjectOptions),
        ModalId::EnableVersionControl => Some(OverlayId::EnableVersionControl),
        ModalId::GridProperties => Some(OverlayId::GridProperties),
        ModalId::SelectionFilterCustom => Some(OverlayId::SelectionFilterCustom),
        ModalId::MoveSelection | ModalId::NetColorPalette | ModalId::ParameterManager => None,
    }
}

impl Oxide {
    /// Resolve the Esc ladder against live state, or `None` when no
    /// overlay claims the key.
    ///
    /// The single entry point for the `Message::EscapePressed` handler
    /// (#535). `OpenOverlays` stays private to this module: the ladder is
    /// one concern in one file, and callers only ever want the answer.
    pub(crate) fn escape_overlay_message(&self) -> Option<Message> {
        self.open_overlays(None).escape_message()
    }

    /// What Esc does inside `modal`'s own detached window: exactly what
    /// Esc over that modal's in-window card would do, and nothing else
    /// (#547).
    ///
    /// The ladder is deliberately NOT walked here. It ranks overlays by
    /// where they paint **in the main window**, and none of that stack
    /// covers a separate OS window — running it would let a dialog in
    /// another window outrank the one the user is actually typing into.
    /// So the answer is a single rung, looked up by id.
    ///
    /// `modal`'s own detachment is passed to `open_overlays` so its flag
    /// reads open: the flag is normally forced false *because* the
    /// in-window card is not painted, which is the right answer for an
    /// Esc in the main window and the wrong one here.
    ///
    /// `None` means that modal has no Esc at all — either no `OverlayId`
    /// (Move Selection, the net-colour palette, the parameter manager)
    /// or an `OverlayId` whose rung is `None` by design. Its in-window
    /// card ignores Esc too, so this stays consistent with it rather than
    /// inventing a dismissal only the detached form has.
    pub(crate) fn detached_modal_escape_message(
        &self,
        modal: crate::app::state::ModalId,
    ) -> Option<Message> {
        let id = modal_overlay_id(modal)?;
        self.open_overlays(Some(modal)).rung(id)
    }

    /// Snapshot the open overlays for Esc resolution, from live state.
    ///
    /// Called from the `Message::EscapePressed` handler in
    /// `app/dispatch/mod.rs`, not from the subscription (#535). Building it
    /// here rather than inside `Subscription::with` is what lets a rung
    /// carry owned data (see `OpenOverlays::delete_confirm`) and what
    /// removes the one-update staleness the subscription snapshot had.
    ///
    /// `esc_from_detached` names the modal whose own detached window the
    /// Esc came from, if any — see `detached_modal_escape_message`. Every
    /// other caller passes `None`.
    fn open_overlays(&self, esc_from_detached: Option<crate::app::state::ModalId>) -> OpenOverlays {
        // True while `modal` is showing in its own detached OS window
        // rather than as an in-window overlay. Several builders skip
        // painting the in-window card in that case (`view/overlays/bars.rs`,
        // `view/overlays/modals.rs`) — the Esc ladder must skip the
        // corresponding rung for the same reason, or Esc would dismiss a
        // dialog the user can't even see, while the real (detached) window
        // stays open untouched.
        //
        // Unless the Esc came from that very window, which is the one
        // case where the user IS looking at the card (#547).
        let modal_detached = |modal: crate::app::state::ModalId| -> bool {
            esc_from_detached != Some(modal)
                && self.ui_state.windows.values().any(|kind| {
                    matches!(kind, crate::app::state::WindowKind::DetachedModal(m) if *m == modal)
                })
        };

        OpenOverlays {
            find_replace_open: self.ui_state.find_replace.open,
            kbd_shortcuts_open: self.ui_state.keyboard_shortcuts_open,
            rules_modal_open: self.ui_state.rules_modal_open,
            alt_menu_open: self.ui_state.alt_menu_open.is_some(),
            find_similar_open: self.ui_state.find_similar.is_some(),
            first_run_tour_open: self.ui_state.first_run_tour_open,
            prefs_open: self.ui_state.preferences_open
                && !modal_detached(crate::app::state::ModalId::Preferences),
            annotate_open: self.ui_state.annotate_dialog_open
                && !modal_detached(crate::app::state::ModalId::AnnotateDialog),
            erc_open: self.ui_state.erc_dialog_open
                && !modal_detached(crate::app::state::ModalId::ErcDialog),
            rename_open: self.ui_state.rename_dialog.is_some(),
            remove_open: self.ui_state.remove_dialog.is_some(),
            enable_vc_open: self.ui_state.enable_version_control.is_some(),
            library_create_options_open: self.library.create_options.is_some(),
            passive_calculator_open: self.ui_state.passive_calculator_open,
            align_dialog_open: self.ui_state.align_dialog.is_some(),
            annotate_reset_confirm_open: self.ui_state.annotate_reset_confirm
                && !modal_detached(crate::app::state::ModalId::AnnotateResetConfirm),
            app_quit_confirm_open: self.ui_state.app_quit_confirm.is_some(),
            project_close_confirm_open: self.ui_state.project_close_confirm.is_some(),
            project_options_open: self.ui_state.project_options.is_some(),
            grid_properties_open: self.ui_state.grid_properties.is_some(),
            selection_filter_custom_open: self.ui_state.selection_filter_custom.is_some(),
            library_picker_open: self.library.picker.is_some(),
            library_document_options_open: self.library.document_options.is_some(),
            library_updates_open: self.library.library_updates.is_some(),
            library_primitive_picker_open: self.library.primitive_picker.is_some(),
            close_library_confirm_open: self.library.close_library_confirm.is_some(),
            recovery_kind: self
                .library
                .recovery
                .as_ref()
                .map(|recovery| match recovery {
                    crate::library::recovery::RecoveryDialog::LibraryMissing { .. } => {
                        RecoveryKind::LibraryMissing
                    }
                    crate::library::recovery::RecoveryDialog::GitMissing { .. } => {
                        RecoveryKind::GitMissing
                    }
                    crate::library::recovery::RecoveryDialog::BrokenPrimitiveBinding { .. } => {
                        RecoveryKind::BrokenBinding
                    }
                }),
            error_notice_open: self.document_state.error_notice.is_some(),
            netlist_incomplete_prompt_open: self.document_state.netlist_incomplete_prompt.is_some(),
            print_preview_open: self.document_state.preview.is_some()
                && !modal_detached(crate::app::state::ModalId::PrintPreview),
            bom_preview_open: self.document_state.bom_preview.is_some()
                && !modal_detached(crate::app::state::ModalId::BomPreview),
            net_color_custom_open: self.ui_state.net_color_custom.show,
            // MUST mirror `delete_confirm_overlay`'s pick
            // (`view/overlays/modals.rs:291-316`): it iterates
            // `library_browsers` and returns on the FIRST entry with a
            // confirm open, so Esc has to cancel that same one or it
            // dismisses a card the user is not looking at.
            //
            // Two browser tabs can hold a confirm at once, and which of
            // them paints is then decided by `HashMap` iteration order.
            // That ambiguity predates this change and is not fixed here —
            // mirroring the builder keeps Esc and paint agreeing on
            // whichever one wins.
            delete_confirm: self
                .library
                .library_browsers
                .iter()
                .find(|(_, browser)| browser.delete_confirm.is_some())
                .map(|(path, _)| path.clone()),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // A pure transport, nothing more (#557 phase 1). It filters and
        // forwards; which app-level consumer owns the key is decided in
        // `app/dispatch/input.rs` against live state.
        //
        // `keyboard::listen()` cannot be the source: it drops the window
        // id, because its filter matches `subscription::Event::Interaction
        // { .. }` and the `..` swallows `window`
        // (`iced_futures-0.14.0/src/keyboard.rs`). `event::listen_with`
        // hands the id to its filter (`iced_futures-0.14.0/src/event.rs:26`);
        // the predicate here is otherwise the one `keyboard::listen()`
        // applies — keyboard events, `Status::Ignored`.
        //
        // No `.with(...)` and no `.map(...)`: the message is built in the
        // filter itself. That matters twice over. `listen_with` takes a
        // plain `fn`, and this closure captures nothing, so it coerces.
        // And `Subscription::with` folds its value into the subscription's
        // IDENTITY hash — the old `KeyContext` meant every command-palette
        // / recorder / shortcuts open-close tore down and respawned the
        // keyboard stream. This subscription's identity is now constant
        // for the process lifetime.
        let kbd = iced::event::listen_with(|event, status, window| match (event, status) {
            (iced::Event::Keyboard(event), iced::event::Status::Ignored) => {
                Some(Message::KeyInput { window, event })
            }
            _ => None,
        });

        // Mouse events for drag-to-resize/floating-drag.
        // Subscribing to cursor move only while dragging avoids per-frame
        // app updates when idle, which noticeably hurts smoothness on macOS.
        let drag_active = self.interaction_state.dragging.is_some()
            || self.document_state.dock.tab_drag.is_some()
            || self.ui_state.modal_dragging.is_some()
            || self.ui_state.tab_dragging.is_some()
            || self
                .document_state
                .dock
                .floating
                .iter()
                .any(|fp| fp.dragging);
        let modal_drag_active = self.ui_state.modal_dragging.is_some();
        let mouse_sub = if modal_drag_active {
            // Modal drag takes priority — release ends the modal drag
            // specifically (not the generic DragEnd).
            iced::event::listen().map(|event| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Message::Ui(UiMsg::DragMove(position.x, position.y))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Message::Overlay(OverlayMsg::ModalDragEnd),
                // Window::Resized intentionally omitted — the
                // `window::resize_events()` subscription below carries
                // the window id so we can drop non-main resizes. If
                // we also forwarded the raw event here, a detached
                // modal's resize would clobber the main window's size.
                _ => Message::Noop,
            })
        } else if drag_active {
            iced::event::listen().map(|event| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Message::Ui(UiMsg::DragMove(position.x, position.y))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Message::Ui(UiMsg::DragEnd),
                iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                    iced::mouse::Button::Left,
                )) => Message::ContextMenu(ContextMenuMsg::Close),
                // Window::Resized intentionally omitted — the
                // `window::resize_events()` subscription below carries
                // the window id so we can drop non-main resizes. If
                // we also forwarded the raw event here, a detached
                // modal's resize would clobber the main window's size.
                _ => Message::Noop,
            })
        } else {
            // Always track the cursor so `last_mouse_pos` is fresh when the
            // user starts a modal drag — otherwise the first delta is huge
            // and the dialog jumps. DragMove is a no-op when no drag is
            // active (it just updates last_mouse_pos).
            iced::event::listen().map(|event| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Message::Ui(UiMsg::DragMove(position.x, position.y))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                    iced::mouse::Button::Left,
                )) => Message::ContextMenu(ContextMenuMsg::Close),
                // Window::Resized intentionally omitted — the
                // `window::resize_events()` subscription below carries
                // the window id so we can drop non-main resizes. If
                // we also forwarded the raw event here, a detached
                // modal's resize would clobber the main window's size.
                _ => Message::Noop,
            })
        };
        // Window-close events from winit: routed so Phase 2/3 can drop
        // detached-modal / undocked-tab entries from ui_state.windows.
        let window_close = iced::window::close_events()
            .map(|id| Message::Window(WindowMsg::SecondaryWindowClosed(id)));
        // OS close requests (native close button, Alt+F4, taskbar close).
        // In daemon mode iced does NOT auto-close on these, so we route
        // them explicitly: the main window goes through the unsaved-
        // changes guard, any other window closes. Without this, an
        // Alt+F4 on a dirty main window would otherwise be silently
        // dropped (or, if iced ever auto-closed, lose unsaved edits).
        let window_close_request = iced::window::close_requests()
            .map(|id| Message::Window(WindowMsg::WindowCloseRequested(id)));
        // Window-resize subscription. `iced::event::listen()`'s
        // Window::Resized event doesn't fire on the very first frame —
        // subscribing to `window::resize_events()` directly gets the
        // initial physical size so dropdowns position correctly without
        // a manual resize.
        // Fire a WindowResizedFor for every OS resize event, carrying
        // the window id so the dispatcher can ignore resizes of
        // detached modal / undocked-tab windows. A plain WindowResized
        // without the id would clobber `ui_state.window_size` with
        // e.g. the 420x240 size of the Move dialog, which then shifts
        // the Active-Bar dropdowns on the main window.
        let window_resize = iced::window::resize_events().map(|(id, size)| {
            Message::Window(WindowMsg::WindowResizedFor(id, size.width, size.height))
        });

        // Hover-open timer for the right-click context-menu submenus.
        // Active while ANY menu that owns submenus is open — canvas
        // right-click, project-tree right-click, or document-tab
        // right-click. The dispatcher checks `pending_submenu`'s
        // elapsed time on each tick.
        let any_menu_open = self.interaction_state.context_menu.is_some()
            || self.interaction_state.project_tree_context_menu.is_some()
            || self.interaction_state.tab_context_menu.is_some();
        let hover_tick = if any_menu_open {
            iced::time::every(std::time::Duration::from_millis(50))
                .map(|_| Message::ContextMenu(ContextMenuMsg::SubmenuTickHover))
        } else {
            Subscription::none()
        };

        // Hover-tooltip wake tick. The tooltip overlay only shows
        // after the cursor has dwelled on a placed symbol for 250 ms
        // — without a periodic re-render, the view layer would never
        // notice the threshold crossing once the cursor stopped
        // moving (no mouse events → no redraw). This fires until the
        // user moves off the symbol; once the tooltip is up, normal
        // CursorMoved events keep it tracking the cursor.
        let symbol_hover_active = self.interaction_state.hover_symbol_uuid.is_some()
            && self
                .interaction_state
                .hover_started_at
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(900));
        let hover_tooltip_tick = if symbol_hover_active {
            iced::time::every(std::time::Duration::from_millis(80)).map(|_| Message::Noop)
        } else {
            Subscription::none()
        };

        // S1.1 — chord-timeout tick: active while a bare single-key
        // binding is held pending because a longer bound chord shares
        // its first stroke. After 700 ms without a second stroke, the
        // pending key fires (Altium's chord behaviour).
        let chord_timeout_tick = if self.ui_state.chord_pending_single.is_some() {
            iced::time::every(std::time::Duration::from_millis(700))
                .map(|_| Message::Ui(UiMsg::ChordTimeout))
        } else {
            Subscription::none()
        };

        // P1 autosave journal tick: only armed while something is
        // dirty, so a clean session pays no periodic wakeups.
        let autosave_tick = if self.document_state.dirty_paths.is_empty() {
            Subscription::none()
        } else {
            iced::time::every(std::time::Duration::from_secs(
                crate::app::autosave::AUTOSAVE_INTERVAL_SECS,
            ))
            .map(|_| Message::Ui(UiMsg::AutosaveTick))
        };

        Subscription::batch([
            kbd,
            mouse_sub,
            window_close,
            window_close_request,
            window_resize,
            hover_tick,
            hover_tooltip_tick,
            chord_timeout_tick,
            autosave_tick,
        ])
    }
}

#[cfg(test)]
mod tests;
