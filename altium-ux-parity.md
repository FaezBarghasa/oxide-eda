# Altium UX Parity — Extended Implementation Plan

**Goal:** An Altium Designer user opens Oxide-EDA and their muscle memory, visual language, and menu/menu-bar/Active-Bar habits all still work — zero re-learning, zero habit change.

**Evidence base:** `/tmp/opencode/altium-parity/REPORT.md` (v2), `DEEP-AUDIT.md`, `compare5/` composites. Measured gaps: theme divergence C=157 / E=127 (grid-dist/255), rfd dialog dead headless, Projects-panel layout D=78. Already in place and reusable: bundled `altium.toml` keymap profile (`assets/keyboard-shortcuts/altium.toml`), `ThemeId` system (`oxide-types/src/theme.rs:66`), Active Bar (`src/active_bar/`), status bar (`oxide-widgets/status_bar.rs`), F1 overlay (near-parity, dist 16), argv drop-in open (`bootstrap/new.rs:509`).

**Pre-requisites:** none — all phases are independent of each other except Phase 8 (verification last).

---

## Phase 1 — Chrome & Theme: make Oxide *look* like Altium ✓ (2026-12-22, all five tasks done)
Largest measured visual gap (light-vs-dark 157/127). Do first: every later screenshot diff depends on it.

- [x] 1.1 Add `ThemeId::AltiumLight` + `AltiumDark` palettes — **done**: measured from refs (`#fffcf8` light chrome, `#3b3b3b`/`#404040`/`#4e4e4e` dark chrome, `#36a2fd` status blue); WCAG AA gate passes for both (oxide-types theme tests).
- [x] 1.2 Wire theme pick into Preferences ▸ Appearance + fresh-config default — **done**: `read_theme_pref_at` defaults to AltiumLight; appearance list updated; PanelContext seed synced. Visual: cold-start grid distance **127 → 77** vs DesignSpace ref (target <70 — remaining delta is start-page vs design-space *layout*, i.e. Phase 5.1's dock preset, not theme). PCB-vs-training-thumb **83 → 64** ✓ under 70.
- [x] 1.3 Quick Access Bar — **verified present**: chrome-strip search input is the QAB (placeholder "Search files, symbols, commands…"), registry-driven dropdown opens on first keystroke; widget test added.
- [x] 1.4 Command Status Bar — **done**: `view_command_status_bar` in `app/view/chrome.rs`, pushed under the status bar while a non-Select tool runs; names the command + "Esc to finish"; widget test asserts both.
- [x] 1.5 Panel chrome parity — **verified + extended**: title bars (title + collapse + close), accent-underlined flat tabs, collapsed vertical-tab rails, and uppercase section headers all exist in `dock/view.rs`; **added the missing pin/undock button** (`icon_undock` from existing `undock.svg`) emitting `UndockPanel`; test asserts float round-trip.

## Phase 2 — Keyboard & Shortcuts: zero re-learning ✓ (2026-12-22, all four tasks done)
Already half-built (altium.toml profile exists). Make it *the* default and complete it.

- [x] 2.1 Coverage table — **done**: `keymap/altium_coverage_test.rs` commits all 286 doc chords bucketed (65 Covered / 81 Mouse / 58 Editor / 4 HoldState / 82 Missing-ratchet); drift + ratchet tests.
- [x] 2.2 Altium default profile — **verified**: `built_ins()` already activates Altium (`profile_tests.rs:12-14`); re-asserted in `phase23_bindings_resolve_in_compiled_keymap`.
- [x] 2.3 Top bindings — **done**: `P V` place_via, `D R` open_rules_wizard, `M` move, `Ctrl+E` delete, `Ctrl+Home` fit, `Ctrl+Alt+2/3` 2D/3D (new catalog ids + bridge arms + `UiMsg::SetFlythrough`), `Shift+Ctrl+G` alias. Lookup + bridge + 5-chord e2e tests all pass.
- [x] 2.4 F1 overlay — **done**: sections grouped in Altium menu order (file→edit→view→place→select→modify→…) + active-profile badge in the header. Composite vs `AcceleratorKeyEx-menucommand.webp`: **10.6/255** (dark pair; light overlay vs dark ref inverts to 181 — theme-following confirmed).

## Phase 3 — Open/Save/Start UX: the first 30 seconds ✓ (2026-12-22, all four tasks done)
- [x] 3.1 rfd fallback — **done**: `FileMsg::Opened(None)` routes to an in-app picker modal (`ModalId::FilePicker`, `FilePickerMsg` family: breadcrumb + directory listing + Up/Cancel) instead of silently doing nothing; first-run card gained a "Browse…" button. Widget tests + **in-situ proof**: Ctrl+O under bare Xvfb changes 4,083 cells (picker renders where rfd had nothing to show).
- [x] 3.2 Recent projects — **done**: `read/write/push_recent_pref*` in `fonts/mod.rs` (max 9, de-duped, newest first), recorded on every successful open, offered as one-click rows in the Projects panel empty state (`PanelMsg::OpenRecent`); test asserts the row renders.
- [x] 3.3 Dialog filters — **done**: `.DbLib` added to All Supported + Altium Libraries filters; the in-app picker groups `.SchLib/.PcbLib/.IntLib/.DbLib` under a LIBRARIES heading.
- [x] 3.4 Save write-through — **done**: `save_active_pcb_tab` writes the live board back in the originating format (`.kicad_pcb` → TopoFlow S-expression, `.PcbDoc` → Altium binary exporter, `.snxpcb/.oxpcb` → native); test opens the real `General_Plus.kicad_pcb`, adds a segment, saves, re-parses with the segment.

## Phase 4 — Menus & Active Bar: where Altium hands live ✓ (2026-12-22, all four tasks done)
- [x] 4.1 Menu-bar item audit — **done**: per-editor root gating implemented (Place appears for the object editors, Route for the PCB editor only — Altium's "each editor has its own set of menus"); Design menu gained Layer Stack Manager + Rules… (design-environment-elements.md paths); "Place Copper Polygon Zone" renamed to Altium's "Polygon Pour"; `MENU_ROOT_LABELS` superset fixed. **Verify**: `tests/menu_bar_snapshot_test.rs` — 5 tests (no-editor state renders only persistent roots; PCB adds Place+Route with Interactive Routing/Place Via/Polygon Pour; SCH adds Place without Route; Design carries Layer Stack Manager + Rules…; File matches Altium document paths).
- [x] 4.2 Routing Active Bar — **done**: `view_routing_chips` renders a net / width / layer / corner chip row under the PCB Active Bar while routing is armed (Wire tool or live session); chips cycle width (150–400 µm), signal layer, and corner style (45° / 45° Arc / 90° / Any) on click — Altium's Tab / `3` / Shift+Spacebar controls. **Verify**: `tests/active_bar_routing_chips_test.rs` — 4 tests (chips render with live values when armed; hidden when Select; width + corner cycle on click). Composite vs `ActiveBar_InteractiveRouting2.webp` deferred to the Phase 8.3 vision checkpoint (no vision on this model).
- [x] 4.3 Per-object context menus — **done**: right-click hit-tests the object under the cursor (`ContextMenuMsg::Show` carries world coords; `ContextMenuState.object_class`); the menu leads with the class's actions — Footprint/Pad: Rotate 90° + Delete; Segment/Via: Delete; Zone: Repour All Polygons. Delete extended to PCB primitives (per-kind `PcbCommand`). **Verify**: `tests/context_menu_object_class_test.rs` — 4 tests (via classifies + Delete; footprint classifies + Rotate 90°; empty space keeps the generic menu; Delete removes the selected footprint).
- [x] 4.4 Keyboard menu nav — **done**: Alt+letter (F/E/V/P/R/D/T/W/H) opens that root menu's keyboard overlay (`UiState.alt_menu_open`, `alt_menu_entries` curated rows dispatching the same `MenuMessage`s; anchored under the root via `alt_menu_geometry`); second Alt+letter toggles closed; Escape dismisses (Esc ladder + `handle_escape_pressed`); backdrop click closes. Hover-to-switch stays on iced_aw's mouse path. **Verify**: `tests/alt_letter_menu_test.rs` — 6 tests (Alt+F opens File with New Project/Open…/Exit; toggle; root switch; Escape; bound Alt+A chord doesn't open; row click dispatches the dropdown's message).

## Phase 5 — Panels & Dock Layout: muscle-memory positions
- [x] 5.1 Default dock layout = Altium's: Projects left, Properties right, Messages bottom; SCH/PCB editors centre — **done**: `DockPreset::Altium` + `DockArea::seed_preset` in `dock/state.rs`; Messages moved Right→Bottom in `dock/placement.rs::default_for`; Altium labels ("Layer Stack Manager", "OutJob"). Verify: `boot_dock_layout_matches_altium` test; drive11 pixel probe — all four dock bands carry content (left 294 / right ~40 per col / bottom 66 / centre 357 distinct); composite `compare11/boot_vs_designspace.png` for the human eyeball.
- [x] 5.2 View ▸ Panels menu listing every panel with Altium's names — **done**: `MenuMessage::OpenPanel(PanelKind)` + one "Panels" submenu iterating `ALL_PANELS` (34 kinds) in `menu_bar/view.rs`; status-bar panel list kept as the second surface. Verify: `view_panels_submenu_lists_all_panel_kinds`, `open_panel_dispatch_docks_the_panel`, `panels_submenu_uses_altium_names` tests. Trap noted: iced_aw submenus open on **hover**, not click.
- [x] 5.3 Properties panel: Altium's section ordering + inline editing (unselected = board properties, selected = object properties) — **done**: `view_selected_footprint_properties` branch in `panels/properties.rs` (inline Reference/Value/X/Y/Rotation edits, Rotate 90°/Delete buttons, read-only pad table #/Type/Shape/Size/Drill/Net); `PanelContext.selected_footprint` synced in `refresh_panel_ctx`. Verify: `selected_footprint_shows_object_properties_and_pad_table` — selected → object branch with pad table, unselected → board summary, no dialog anywhere.
- [x] 5.4 Messages panel: ERC/DRC messages with Altium's status glyphs + click-to-zoom — **done**: `warning.svg`/`error.svg`/`info.svg` glyph column tinted per level; DRC violations section with clickable rows → `FocusDrcViolation` → `center_on_world` (Altium's double-click cross-probe). Verify: `messages_panel_lists_drc_violations_and_click_centers_the_camera` (camera offset changes on click) + `messages_panel_renders_status_glyphs_per_level`; drive11 F9 populates Messages (1,411 cells changed).

## Phase 6 — Editor Behaviors: habits that aren't visual
- [ ] 6.1 **Selection Filter** + **Find Similar Objects** dialogs (Altium's two most-touched dialogs) — panels exist; add the modal Find-Similar with property checklist → Verify: dialog test; `SelectionFilter_PrePostSelection` composite < 60.
- [ ] 6.2 Cursor-snap system + grid/guides docs parity (`pcb/cursor-snap-system.md`, `grids-guides.md`): snap-to-pad-center, snap radius indicator, snap toggle in status bar → Verify: routing click snaps to pad centre within 2px (geometry test).
- [ ] 6.3 Measuring: `Ctrl+M` ruler + distance HUD in status bar (Altium's Reports ▸ Measurements) → Verify: two clicks show Δx/Δy/length in status bar.
- [ ] 6.4 Cross-probe both directions from Properties/Messages/Navigator (already exists in context menu; add double-click affordance everywhere Altium has it) → Verify: e2e test asserts tab switch both ways.

## Phase 7 — Deep-feature GUI (from DEEP-AUDIT verdicts)
- [ ] 7.1 Embedded components: cavity shapes on footprints + placement orientation flag + cavity↔stack interaction rules (`pcb/embedded-components.md`) → Verify: `embedded_components_test.rs`; place-with-cavity renders in 3D.
- [ ] 7.2 Panelization GUI: graphical editor + Properties/Parameters tabs over the existing engine (`oxide-output/panelization.rs`) → Verify: panel dialog test; V-score/rail preview on canvas.
- [ ] 7.3 Rigid-flex bending lines: region planning UI + bending-line objects on flex substacks (engine already in `oxide-renderer/rigid_flex.rs`) → Verify: `flex_substacks_test.rs` extended; 3D fold preview screenshot.
- [ ] 7.4 SI/PI analyzer workflow: prepare→configure→run→results panel over telecom/SI calculators (Altium SI Analyzer parity, not Keysight/CST interop) → Verify: analyzer panel test; eye-diagram renders for a routed net.
- [ ] 7.5 Scripting task-coverage doc: map top-20 Altium script examples → REPL/MCP commands; publish as `docs/scripting-parity.md` → Verify: doc exists; each mapped command runs in REPL panel test.

## Phase 8 — Verification: the parity gate (LAST)
- [ ] 8.1 Re-run matched-state drives (`drive5.py`, `drive6.py` patterns) after all phases; regenerate composites into `compare-final/` → Verify: 8 composites exist with recorded grid distances.
- [ ] 8.2 Threshold gate: every matched pair < 60/255 grid distance (today: G=16 ✓, B=29 ✓, F=29 ✓, H=34 ✓, D=78 ✗, A=83 ✗, E=127 ✗, C=157 ✗) → Verify: `parity_gate.py` prints PASS/FAIL per pair; CI job runs it.
- [ ] 8.3 Human eyeball pass on the 8 composites (this agent has no vision — the user or a vision-capable agent does) → Verify: signed off or each mismatch gets a follow-up ticket.
- [ ] 8.4 Real-user e2e: open `General_Plus.kicad_pcb` and `General_LCD(faez).PrjPcb` via argv, route 3 tracks, run DRC, export BOM+Gerber, quit — all without touching a doc → Verify: `real_user_e2e_gui_workflow_test.rs` extended with these exact projects.
- [ ] 8.5 Record wontfix decisions in `PRODUCT.md`: Vault/365/workspace, seats/licensing/extensions, 3D-MID scope, DelphiScript/VBScript language parity → Verify: PRODUCT.md section exists; audits stop re-flagging.

---

## Done When
- [ ] Cold-start and SCH-editor composites < 70 grid distance (from 127/157).
- [ ] Altium keymap profile is the default and every binding in `shortcut-keys/` docs resolves to an Oxide command or a documented non-parity.
- [ ] Ctrl+O works without portal/zenity/kdialog (in-app picker).
- [ ] PCB/SCH canvases have context Active Bars matching `ActiveBar_*` refs.
- [ ] Default dock layout = Altium's (Projects left / Properties right / Messages bottom).
- [ ] `parity_gate.py` PASS on all 8 matched pairs + e2e with the two real projects.
- [ ] `altium.toml` coverage table, scripting-parity doc, and PRODUCT.md wontfix section committed.

## Notes
- Phases 1–3 are the critical path (look → feel → first-open); 4–6 are parallel; 7 is optional depth; 8 always last.
- Every screenshot comparison in this repo is pixel/grid-metric based (no vision in the audit agent) — Phase 8.3 is the human/vision checkpoint.
- The concurrent-WIP duplicate `FlashFirmware` arm in `panel_controls.rs` (2 build warnings) should be cleaned in Phase 2 or 4 as drive-by.
