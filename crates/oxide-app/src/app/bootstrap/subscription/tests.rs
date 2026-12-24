    use super::*;

    /// Set one flag on an otherwise-closed set and resolve the Esc ladder.
    fn only(set: impl FnOnce(&mut OpenOverlays)) -> Option<Message> {
        let mut overlays = OpenOverlays::default();
        set(&mut overlays);
        overlays.escape_message()
    }

    #[test]
    fn nothing_open_falls_through_to_the_tool_reset() {
        assert!(
            OpenOverlays::default().escape_message().is_none(),
            "with no modal open Esc must reach `Message::EscapePressed`"
        );
    }

    /// The hand-written ladder closed its blocking-modal guard with a
    /// `debug_assert!` that at least one of the four members really was
    /// set once the guard had been entered. Deriving the walk from
    /// `PAINT_ORDER` deletes the guard, so the invariant it protected
    /// gets a test instead: in the blocking regime Esc must always be
    /// claimed by one of the visible five and never fall through to the
    /// tool reset.
    #[test]
    fn a_blocking_modal_always_claims_escape_itself() {
        // Each member alone, then with a suppressed dialog set behind
        // it. The second case is the one that matters: Alt+F4 and keymap
        // strokes are not modal-gated, so a rung below the cutoff really
        // can be open while only the blocking card paints.
        let claims_escape = |name: &str, mut overlays: OpenOverlays| {
            for behind in [false, true] {
                overlays.grid_properties_open = behind;
                assert!(
                    overlays.escape_message().is_some(),
                    "{name} owns the stack but let Esc fall through \
                     (grid_properties open behind it: {behind})"
                );
            }
        };
        claims_escape(
            "error_notice",
            OpenOverlays {
                error_notice_open: true,
                ..OpenOverlays::default()
            },
        );
        claims_escape(
            "netlist_incomplete_prompt",
            OpenOverlays {
                netlist_incomplete_prompt_open: true,
                ..OpenOverlays::default()
            },
        );
        claims_escape(
            "print_preview",
            OpenOverlays {
                print_preview_open: true,
                ..OpenOverlays::default()
            },
        );
        claims_escape(
            "net_color_custom",
            OpenOverlays {
                net_color_custom_open: true,
                ..OpenOverlays::default()
            },
        );
    }

    // ── #547 / #554: which window the Esc came from ─────────────────
    //
    // The two tests below are the ladder's half of that question — the
    // rung table and the detachment filters. The behavioural half, which
    // drives `Oxide::update` per window kind, lives beside the code it
    // exercises in `app/dispatch/escape.rs`.

    #[test]
    fn every_detachment_filtered_modal_can_still_answer_its_own_escape() {
        // `open_overlays` forces these six rungs closed while the modal is
        // detached, precisely because the in-window card stops painting.
        // That is only safe if the detached window can answer the key
        // itself — otherwise Esc has nowhere left to go and the modal
        // becomes undismissable by keyboard. Adding a seventh filter
        // without a `modal_overlay_id` entry fails here.
        use crate::app::state::ModalId;
        for modal in [
            ModalId::Preferences,
            ModalId::AnnotateDialog,
            ModalId::ErcDialog,
            ModalId::AnnotateResetConfirm,
            ModalId::PrintPreview,
            ModalId::BomPreview,
        ] {
            assert!(
                modal_overlay_id(modal).is_some(),
                "{modal:?} is detachment-filtered in `open_overlays` but has no \
                 overlay slot, so Esc in its own window would do nothing"
            );
        }
    }

    #[test]
    fn a_detached_modal_answers_escape_with_the_same_message_its_card_would() {
        // The whole point of routing through `modal_overlay_id` + `rung`
        // rather than a second table of Close messages: the detached
        // window and the in-window card cannot drift apart.
        let (mut app, _boot) = Oxide::new();
        app.ui_state.erc_dialog_open = true;

        let card = only(|o| o.erc_open = true);
        let detached = {
            app.ui_state.windows.insert(
                iced::window::Id::unique(),
                crate::app::state::WindowKind::DetachedModal(crate::app::state::ModalId::ErcDialog),
            );
            app.detached_modal_escape_message(crate::app::state::ModalId::ErcDialog)
        };

        assert!(
            matches!(card, Some(Message::Erc(ErcMsg::CloseDialog))),
            "in-window ERC card's Esc changed — update this test's expectation"
        );
        assert!(
            matches!(detached, Some(Message::Erc(ErcMsg::CloseDialog))),
            "detached ERC window's Esc must send what the in-window card sends"
        );
    }

    /// #511 — the passive calculator shipped in #490 with no rung here, so
    /// Esc left the modal open AND fell through to the tool reset, silently
    /// reverting the active canvas tool behind it.
    #[test]
    fn passive_calculator_claims_escape() {
        assert!(matches!(
            only(|o| o.passive_calculator_open = true),
            Some(Message::Overlay(OverlayMsg::ClosePassiveCalculator))
        ));
    }

    /// Every *field of `OpenOverlays`* claims Esc with its own Cancel
    /// message — NOT "every modal in the app". That gap is real and is
    /// exactly what let #511 (the passive calculator) and #514 (~14 more
    /// modals) ship with no rung: a modal only gets covered here once
    /// someone remembers to add it as a field and a rung, and nothing
    /// forces that. Documented modals that are deliberately NOT fields —
    /// so NOT covered by this test — are: the command palette and the
    /// keymap chord recorder (`palette_and_keymap_recorder_are_not_on_the_ladder`,
    /// both swallow input earlier), the Edit Component Details modal
    /// (dead behind `EDIT_MODAL_ENABLED = false`), and the per-browser
    /// delete-confirm modal (its Cancel message needs a `library_path`
    /// this `Copy` struct can't carry).
    #[test]
    fn every_modal_claims_escape() {
        assert!(matches!(
            only(|o| o.find_replace_open = true),
            Some(Message::FindReplaceMsg(
                crate::find_replace::FindReplaceMsg::Close
            ))
        ));
        assert!(matches!(
            only(|o| o.kbd_shortcuts_open = true),
            Some(Message::Overlay(OverlayMsg::CloseKeyboardShortcuts))
        ));
        assert!(matches!(
            only(|o| o.first_run_tour_open = true),
            Some(Message::Overlay(OverlayMsg::DismissFirstRunTour))
        ));
        assert!(matches!(
            only(|o| o.erc_open = true),
            Some(Message::Erc(ErcMsg::CloseDialog))
        ));
        assert!(matches!(
            only(|o| o.annotate_open = true),
            Some(Message::Annotate(AnnotateMsg::CloseDialog))
        ));
        assert!(matches!(
            only(|o| o.prefs_open = true),
            Some(Message::Preferences(PreferencesMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.rename_open = true),
            Some(Message::Rename(RenameMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.remove_open = true),
            Some(Message::Remove(RemoveMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.enable_vc_open = true),
            Some(Message::EnableVersionControl(
                EnableVersionControlMsg::Close
            ))
        ));
        assert!(matches!(
            only(|o| o.library_create_options_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::LibraryCreateOptionsCancel
            ))
        ));
        // #514 additions below.
        assert!(matches!(
            only(|o| o.annotate_reset_confirm_open = true),
            Some(Message::Annotate(AnnotateMsg::CloseResetConfirm))
        ));
        assert!(matches!(
            only(|o| o.app_quit_confirm_open = true),
            Some(Message::Project(ProjectMsg::AppQuitConfirm(
                ProjectCloseChoice::Cancel
            )))
        ));
        assert!(matches!(
            only(|o| o.project_close_confirm_open = true),
            Some(Message::Project(ProjectMsg::CloseConfirm(
                ProjectCloseChoice::Cancel
            )))
        ));
        assert!(matches!(
            only(|o| o.project_options_open = true),
            Some(Message::Project(ProjectMsg::CloseOptions))
        ));
        assert!(matches!(
            only(|o| o.grid_properties_open = true),
            Some(Message::GridProperties(GridPropertiesMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.selection_filter_custom_open = true),
            Some(Message::SelectionFilter(SelectionFilterMsg::CloseCustom))
        ));
        assert!(matches!(
            only(|o| o.library_document_options_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::DocumentOptionsCancel
            ))
        ));
        assert!(matches!(
            only(|o| o.library_primitive_picker_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::PrimitivePicker(
                    crate::library::messages::PrimitivePickerMsg::Cancel
                )
            ))
        ));
        assert!(matches!(
            only(|o| o.library_updates_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::LibraryUpdatesCancel
            ))
        ));
        assert!(matches!(
            only(|o| o.close_library_confirm_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::CloseLibraryConfirm(
                    crate::library::messages::CloseLibraryChoice::Cancel
                )
            ))
        ));
        assert!(matches!(
            only(|o| o.library_picker_open = true),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::ClosePicker
            ))
        ));
        assert!(matches!(
            only(|o| o.recovery_kind = Some(RecoveryKind::LibraryMissing)),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::RecoveryLibraryMissing(
                    crate::library::recovery::LibraryMissingChoice::Cancel
                )
            ))
        ));
        assert!(matches!(
            only(|o| o.recovery_kind = Some(RecoveryKind::GitMissing)),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::RecoveryGitMissing(
                    crate::library::recovery::GitMissingChoice::Cancel
                )
            ))
        ));
        assert!(matches!(
            only(|o| o.recovery_kind = Some(RecoveryKind::BrokenBinding)),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::RecoveryBrokenBinding(
                    crate::library::recovery::BrokenBindingChoice::Cancel
                )
            ))
        ));
        assert!(matches!(
            only(|o| o.error_notice_open = true),
            Some(Message::Overlay(OverlayMsg::DismissErrorNotice))
        ));
        assert!(matches!(
            only(|o| o.netlist_incomplete_prompt_open = true),
            Some(Message::Export(ExportMsg::NetlistCancelIncomplete))
        ));
        assert!(matches!(
            only(|o| o.print_preview_open = true),
            Some(Message::PrintPreview(PrintPreviewMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.bom_preview_open = true),
            Some(Message::BomPreview(BomPreviewMsg::Close))
        ));
        assert!(matches!(
            only(|o| o.net_color_custom_open = true),
            Some(Message::NetColor(NetColorMsg::CustomShow(false)))
        ));
    }

    /// Order is load-bearing — the deepest (topmost-painted) modal wins.
    /// `passive_calculator_overlay` paints at `view/mod.rs:789`,
    /// `find_replace_overlay` at `:787` (earlier, i.e. underneath) and
    /// `preferences_overlay` at `:786` (earliest of the three) — so with
    /// all three flags set, the passive calculator must win. This is a
    /// KNOWN reversal from trunk (where `find_replace_open` used to win):
    /// that was a latent ordering bug — find_replace outranked a modal
    /// that visually painted on top of it — fixed as a side effect of
    /// deriving the whole ladder from paint order instead of hand-ordering
    /// it (see the doc comment on `escape_message`).
    /// #535 — the rung that could not exist before the ladder moved to
    /// `update`, pinned in both directions.
    ///
    /// Membership is already forced by `every_ladder_field_claims_escape`;
    /// this is about *position*. `delete_confirm_overlay` paints between
    /// `edit_row_modal_overlay` and `primitive_picker_overlay`, so the rung
    /// must lose to the primitive picker and beat the library picker. Get
    /// this backwards and Esc dismisses a card underneath the one the user
    /// is looking at.
    #[test]
    fn delete_confirm_ranks_below_the_primitive_picker_and_above_the_library_picker() {
        let overlays = OpenOverlays {
            delete_confirm: Some(std::path::PathBuf::from("parts.snxlib")),
            library_primitive_picker_open: true,
            ..OpenOverlays::default()
        };
        assert!(
            matches!(
                overlays.escape_message(),
                Some(Message::Library(
                    crate::library::messages::LibraryMessage::PrimitivePicker(_)
                ))
            ),
            "the primitive picker paints above the delete confirm, so it must win"
        );

        let overlays = OpenOverlays {
            delete_confirm: Some(std::path::PathBuf::from("parts.snxlib")),
            library_picker_open: true,
            ..OpenOverlays::default()
        };
        match overlays.escape_message() {
            Some(Message::Library(
                crate::library::messages::LibraryMessage::BrowserDeleteRowCancel { library_path },
            )) => assert_eq!(
                library_path,
                std::path::PathBuf::from("parts.snxlib"),
                "the Cancel must be addressed to the library whose confirm is open — \
                 carrying that path is the entire reason this rung needs live state"
            ),
            other => panic!(
                "delete confirm paints above the library picker, so it must win; got {other:?}"
            ),
        }
    }

    #[test]
    fn the_deepest_modal_wins() {
        let overlays = OpenOverlays {
            find_replace_open: true,
            prefs_open: true,
            passive_calculator_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Overlay(OverlayMsg::ClosePassiveCalculator))
        ));
    }

    /// #514 — the reset confirm is a child of the annotate dialog with
    /// its own distinct Cancel message; getting the ordering backwards
    /// would resolve Esc to `CloseDialog` and close the parent out from
    /// under the confirm.
    #[test]
    fn annotate_reset_confirm_outranks_annotate_dialog() {
        let overlays = OpenOverlays {
            annotate_open: true,
            annotate_reset_confirm_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Annotate(AnnotateMsg::CloseResetConfirm))
        ));
    }

    /// The app-quit gate can be triggered while a shallower dialog (e.g.
    /// Preferences) is still open; the gate the user just triggered must
    /// win, not the dialog underneath it.
    #[test]
    fn quit_gate_outranks_a_dialog_layered_under_it() {
        let overlays = OpenOverlays {
            app_quit_confirm_open: true,
            prefs_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Project(ProjectMsg::AppQuitConfirm(
                ProjectCloseChoice::Cancel
            )))
        ));
    }

    /// #514 round 4 — refutes a round-3 claim. `app_quit_confirm_open`
    /// and a `has_blocking_modal` member CAN both be `true` at once: Alt+F4
    /// / native window close sets `app_quit_confirm` unconditionally
    /// (`handle_app_quit_requested`, no `has_blocking_modal` check on that
    /// path anywhere) — so an export failure followed by Alt+F4 leaves
    /// both set while only the blocking modal's card paints. The guard at
    /// the top of `escape_message` is what keeps Esc resolving to the
    /// visible card in that reachable state, not the invisible quit gate;
    /// this test exercises all four members of the group against it.
    #[test]
    fn blocking_modal_outranks_a_quit_gate_set_behind_it() {
        assert!(matches!(
            OpenOverlays {
                error_notice_open: true,
                app_quit_confirm_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::Overlay(OverlayMsg::DismissErrorNotice))
        ));
        assert!(matches!(
            OpenOverlays {
                netlist_incomplete_prompt_open: true,
                app_quit_confirm_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::Export(ExportMsg::NetlistCancelIncomplete))
        ));
        assert!(matches!(
            OpenOverlays {
                print_preview_open: true,
                app_quit_confirm_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::PrintPreview(PrintPreviewMsg::Close))
        ));
        assert!(matches!(
            OpenOverlays {
                net_color_custom_open: true,
                app_quit_confirm_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::NetColor(NetColorMsg::CustomShow(false)))
        ));
    }

    /// The concrete reachable repro from round 4's review: export fails
    /// (`error_notice_open` set, only the error card paints, per
    /// `has_blocking_modal`'s early return), then the user hits Alt+F4 /
    /// the OS close button with dirty documents, which sets
    /// `app_quit_confirm_open` with no regard for what's currently
    /// painted. Esc must dismiss the card the user can actually see, not
    /// silently cancel a quit gate they never saw — leaving them stuck
    /// staring at an export-error card that Esc appears to do nothing to.
    #[test]
    fn alt_f4_behind_an_error_notice_card_does_not_steal_escape() {
        let overlays = OpenOverlays {
            error_notice_open: true,
            app_quit_confirm_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Overlay(OverlayMsg::DismissErrorNotice))
        ));
    }

    /// Pin the `has_blocking_modal` group's own internal order, derived
    /// from `collect_overlays:750-754` reversed: net-colour > bom-preview >
    /// print-preview > netlist-incomplete-prompt > export-error.
    /// `bom_preview_open` sits inside this chain even though it isn't a
    /// `has_blocking_modal` member — it paints in the same early block, one
    /// slot below `net_color_custom_open` and one above `print_preview_open`.
    #[test]
    fn blocking_modal_group_internal_order_matches_derived_position() {
        assert!(matches!(
            OpenOverlays {
                net_color_custom_open: true,
                bom_preview_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::NetColor(NetColorMsg::CustomShow(false)))
        ));
        assert!(matches!(
            OpenOverlays {
                bom_preview_open: true,
                print_preview_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::BomPreview(BomPreviewMsg::Close))
        ));
        assert!(matches!(
            OpenOverlays {
                print_preview_open: true,
                netlist_incomplete_prompt_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::PrintPreview(PrintPreviewMsg::Close))
        ));
        assert!(matches!(
            OpenOverlays {
                netlist_incomplete_prompt_open: true,
                error_notice_open: true,
                ..OpenOverlays::default()
            }
            .escape_message(),
            Some(Message::Export(ExportMsg::NetlistCancelIncomplete))
        ));
    }

    /// Round-2 regression #1: `enable_vc_open` was hand-placed above
    /// `erc_open`, but `erc_dialog_open` paints at `view/mod.rs:792`
    /// (`detachable_dialogs_overlay`, pushed last inside it), strictly
    /// later than `enable_vc_open`'s home in `simple_dialogs_overlay`
    /// (`:791`) — so ERC must outrank Enable Version Control.
    #[test]
    fn erc_dialog_outranks_enable_version_control() {
        let overlays = OpenOverlays {
            erc_open: true,
            enable_vc_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Erc(ErcMsg::CloseDialog))
        ));
    }

    /// Round-2 regression #2: `enable_vc_open` was also hand-placed above
    /// `grid_properties_open`, but inside `simple_dialogs_overlay`
    /// (`modals.rs:118-141`) `grid_properties` is pushed AFTER `enable_vc`
    /// (`:133` then `:136`) — later push = paints on top — so Grid
    /// Properties must outrank Enable Version Control, not the reverse.
    #[test]
    fn grid_properties_outranks_enable_version_control() {
        let overlays = OpenOverlays {
            grid_properties_open: true,
            enable_vc_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::GridProperties(GridPropertiesMsg::Close))
        ));
    }

    /// `bom_preview_open` paints in `collect_overlays`' earliest block
    /// (`:753`) with no exclusivity guarantee of its own, so anything
    /// pushed later — Find & Replace (`:787`) included — paints over it
    /// and must win Esc too.
    #[test]
    fn bom_preview_loses_to_a_rung_that_paints_above_it() {
        let overlays = OpenOverlays {
            bom_preview_open: true,
            find_replace_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::FindReplaceMsg(
                crate::find_replace::FindReplaceMsg::Close
            ))
        ));
    }

    /// The Document Options / Primitive Picker / Library Updates /
    /// Close-Library-confirm modals can all be reached from a Library
    /// Browser tab while the picker is still the shallower host surface
    /// behind them — the picker must not steal Esc from any of them.
    #[test]
    fn library_document_options_outranks_library_picker() {
        let overlays = OpenOverlays {
            library_picker_open: true,
            library_document_options_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Library(
                crate::library::messages::LibraryMessage::DocumentOptionsCancel
            ))
        ));
    }

    /// The gates below, layered over a shallower dialog pushed after them
    /// in `simple_dialogs_overlay`, must still lose to it — Grid
    /// Properties (Ctrl+G) opened, then an unsaved-edits app-quit request
    /// (chrome ✕ / File ▸ Exit / Alt+F4) layers behind it; Esc must close
    /// the card the user can actually see.
    #[test]
    fn a_dialog_pushed_after_the_quit_gate_outranks_it() {
        let overlays = OpenOverlays {
            app_quit_confirm_open: true,
            grid_properties_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::GridProperties(GridPropertiesMsg::Close))
        ));
    }

    /// #514-followup — `bom_preview_open` is NOT a `has_blocking_modal`
    /// member (only `error_notice` / `netlist_incomplete_prompt` /
    /// `preview` / `net_color_custom.show` are), so it must not steal Esc
    /// from a quit/close gate the way the four true blocking modals do.
    #[test]
    fn quit_gate_outranks_bom_preview_because_it_is_not_actually_blocking() {
        let overlays = OpenOverlays {
            app_quit_confirm_open: true,
            bom_preview_open: true,
            ..OpenOverlays::default()
        };
        assert!(matches!(
            overlays.escape_message(),
            Some(Message::Project(ProjectMsg::AppQuitConfirm(
                ProjectCloseChoice::Cancel
            )))
        ));
    }

    /// #514 — the actual reported symptom, generalized: Esc must never
    /// reach `Message::EscapePressed` (the tool reset) while a modal
    /// represented on the ladder is open.
    ///
    /// What this test mechanically guarantees, precisely (no more, no
    /// less):
    ///
    /// 1. **Every field on `OpenOverlays`, of any type, is accounted for.**
    ///    `open_overlays_field_names!`'s identifier-list argument is
    ///    destructured against `OpenOverlays::default()` with no `..` rest
    ///    pattern, so add, remove, or rename ANY field — bool or not — and
    ///    this test fails to COMPILE ("pattern does not mention field
    ///    `…`") until the list is updated. `recovery_kind` is not
    ///    special-cased out of this list — it goes through the exact same
    ///    macro as every bool field, which is what closed the previous
    ///    hole (a hand-written non-bool tail that carried no rung
    ///    requirement).
    /// 2. **Every named field claims Esc, by NAME.** The `assert_eq!`
    ///    below is a SET-EQUALITY check of NAMES — the macro's field-name
    ///    list vs. `setters`' (deduplicated) first elements — not a
    ///    count. There is deliberately no opt-out list: an `EXCLUDED`
    ///    escape hatch existed while `palette_open` and
    ///    `keymap_recorder_open` sat on this struct, and it let a field
    ///    skip guarantees 3 and 4 entirely just by being named in it.
    ///    Those two fields were write-only leftovers of the pre-#557
    ///    subscription closure — their real Esc handling is
    ///    `claim_command_palette` / `claim_keymap_recorder` in
    ///    `app/dispatch/input.rs` — so both they and the hatch are gone,
    ///    and a new field now has exactly one way to satisfy this test:
    ///    wire it a rung. This catches a name that isn't a
    ///    real field at all (a typo). It does NOT, by itself, catch a
    ///    correctly-labeled entry whose closure mutates the WRONG field:
    ///    for a genuinely new struct field `new_field_open`, the entry
    ///    `("new_field_open", |o| o.prefs_open = true)` passes this check
    ///    cleanly, because `"new_field_open"` IS a real field (the
    ///    exhaustive destructure in point 1 forces it into the macro's
    ///    list) and the label matches. Guarantee 4 below is what catches
    ///    that case.
    /// 3. **Every "claims Esc" field actually resolves to `Some(_)`.** The
    ///    first loop runs each `setters` closure through `only` and
    ///    asserts non-`None`. This alone does not catch the mis-wire in
    ///    point 2 either — `prefs_open` really does resolve to `Some(_)`.
    /// 4. **No two `setters` entries resolve to the same `Message`.** The
    ///    second loop asserts distinctness (by `Debug` string, since
    ///    `Message` isn't `PartialEq`) across every entry's resolved
    ///    message. A closure that (accidentally or via copy-paste) sets
    ///    the wrong field produces a DUPLICATE of that field's real entry
    ///    — e.g. the `new_field_open` mis-wire above would resolve to
    ///    `PreferencesMsg::Close` twice, once under each of two different
    ///    names — which this catches even though 2 and 3 both pass it.
    ///
    /// What it does NOT guarantee: which exact `Message` variant a rung
    /// returns (that's `every_modal_claims_escape`, above), or relative
    /// ordering between rungs (that's the dedicated precedence tests).
    #[test]
    fn every_ladder_field_claims_escape() {
        macro_rules! open_overlays_field_names {
            ($($field:ident),+ $(,)?) => {{
                let OpenOverlays { $($field: _),+ } = OpenOverlays::default();
                [$(stringify!($field)),+]
            }};
        }
        let field_names = open_overlays_field_names![
            find_replace_open,
            kbd_shortcuts_open,
            alt_menu_open,
            first_run_tour_open,
            prefs_open,
            annotate_open,
            erc_open,
            rename_open,
            remove_open,
            enable_vc_open,
            library_create_options_open,
            passive_calculator_open,
            annotate_reset_confirm_open,
            app_quit_confirm_open,
            project_close_confirm_open,
            project_options_open,
            grid_properties_open,
            selection_filter_custom_open,
            library_picker_open,
            library_document_options_open,
            library_updates_open,
            library_primitive_picker_open,
            close_library_confirm_open,
            recovery_kind,
            error_notice_open,
            netlist_incomplete_prompt_open,
            print_preview_open,
            bom_preview_open,
            net_color_custom_open,
            delete_confirm,
            find_similar_open,
        ];

        type EscapeSetter = fn(&mut OpenOverlays);
        // `recovery_kind` appears three times under the SAME field name —
        // one entry per `RecoveryKind` variant — which is exactly what the
        // name-based (not count-based) equality check below is for: three
        // entries collapse to one name, same as any other field.
        let setters: &[(&str, EscapeSetter)] = &[
            ("find_replace_open", |o| o.find_replace_open = true),
            ("kbd_shortcuts_open", |o| o.kbd_shortcuts_open = true),
            ("alt_menu_open", |o| o.alt_menu_open = true),
            ("first_run_tour_open", |o| o.first_run_tour_open = true),
            ("erc_open", |o| o.erc_open = true),
            ("annotate_open", |o| o.annotate_open = true),
            ("prefs_open", |o| o.prefs_open = true),
            ("rename_open", |o| o.rename_open = true),
            ("remove_open", |o| o.remove_open = true),
            ("enable_vc_open", |o| o.enable_vc_open = true),
            ("library_create_options_open", |o| {
                o.library_create_options_open = true
            }),
            ("passive_calculator_open", |o| {
                o.passive_calculator_open = true
            }),
            ("annotate_reset_confirm_open", |o| {
                o.annotate_reset_confirm_open = true
            }),
            ("app_quit_confirm_open", |o| o.app_quit_confirm_open = true),
            ("project_close_confirm_open", |o| {
                o.project_close_confirm_open = true
            }),
            ("project_options_open", |o| o.project_options_open = true),
            ("grid_properties_open", |o| o.grid_properties_open = true),
            ("selection_filter_custom_open", |o| {
                o.selection_filter_custom_open = true
            }),
            ("library_document_options_open", |o| {
                o.library_document_options_open = true
            }),
            ("library_primitive_picker_open", |o| {
                o.library_primitive_picker_open = true
            }),
            ("library_updates_open", |o| o.library_updates_open = true),
            ("close_library_confirm_open", |o| {
                o.close_library_confirm_open = true
            }),
            ("library_picker_open", |o| o.library_picker_open = true),
            ("recovery_kind", |o| {
                o.recovery_kind = Some(RecoveryKind::LibraryMissing)
            }),
            ("recovery_kind", |o| {
                o.recovery_kind = Some(RecoveryKind::GitMissing)
            }),
            ("recovery_kind", |o| {
                o.recovery_kind = Some(RecoveryKind::BrokenBinding)
            }),
            ("error_notice_open", |o| o.error_notice_open = true),
            ("netlist_incomplete_prompt_open", |o| {
                o.netlist_incomplete_prompt_open = true
            }),
            ("print_preview_open", |o| o.print_preview_open = true),
            ("bom_preview_open", |o| o.bom_preview_open = true),
            ("net_color_custom_open", |o| o.net_color_custom_open = true),
            // Not a `bool` — the rung carries the owning library path, which
            // is the whole reason the ladder had to leave the subscription
            // (#535). Any path works here; the assertion is on which
            // message the rung resolves to, not on the path's value.
            ("delete_confirm", |o| {
                o.delete_confirm = Some(std::path::PathBuf::from("fixture.snxlib"))
            }),
            ("find_similar_open", |o| o.find_similar_open = true),
        ];

        let macro_fields: std::collections::BTreeSet<&str> = field_names.into_iter().collect();
        let claims_escape: std::collections::BTreeSet<&str> =
            setters.iter().map(|(name, _)| *name).collect();

        assert_eq!(
            macro_fields, claims_escape,
            "every OpenOverlays field must claim Esc — the macro's field \
             list and `setters` must name the same set of fields. A field \
             with no `setters` entry has no rung, so Esc falls through and \
             silently resets the canvas tool behind the open modal"
        );
        for (name, set) in setters {
            assert!(
                only(*set).is_some(),
                "{name} is on the Esc ladder but escape_message() fell \
                 through to `None` — Esc would silently reset the canvas \
                 tool behind it"
            );
        }

        // Distinctness: a name-only check (above) cannot tell a correctly
        // labeled entry from one whose closure copy-pasted a DIFFERENT
        // field's mutation — both pass the set-equality and `is_some()`
        // checks. Two entries resolving to the exact same `Message` is
        // that mis-wire's signature, so assert every resolved message is
        // unique. `Message` isn't `PartialEq`, so compare `Debug` output.
        let mut seen: std::collections::BTreeMap<String, &str> = std::collections::BTreeMap::new();
        for (name, set) in setters {
            let resolved = format!("{:?}", only(*set).expect("checked non-None above"));
            if let Some(first_name) = seen.insert(resolved.clone(), name) {
                panic!(
                    "{first_name} and {name} both resolve to {resolved} — one \
                     of them is mutating the wrong field"
                );
            }
        }
    }
