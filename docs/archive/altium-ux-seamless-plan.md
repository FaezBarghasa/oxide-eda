# Altium → Oxide Seamless-UX Plan

**Goal:** an Altium Designer 26 user sits down in Oxide-EDA and changes **nothing** — no re-learned shortcuts, no new panel habits, no "where is this button?" moments. Muscle memory, visual language, menu/menu-bar/Active-Bar habits, chord sequences, dialog layouts, and even the *feel* of the canvas all transfer.

**Predecessor:** `altium-ux-parity.md` (Phases 1–6 done 2026-12-22). This plan extends it: it closes the remaining Phase 7/8 work, adds the surfaces the parity plan never enumerated (PCB panel modes, Undo List, the 82 Missing chords, menu icons, cursor feel), and turns "seamless" into four measurable gates.

**Method:** vertical slices — every slice is engine → command → menu/panel → keymap → headless widget test → Xvfb drive screenshot, in that order, so no slice is "built" until the real window proves it. Gates over dates. One heavy cargo at a time; `./scripts/test.sh` reclaims `target/` between phases (disk ≤ 95%).

---

## 0. Definition of Done — the four gates

| Gate | Question | Threshold | How measured |
|---|---|---|---|
| **G1 Habit** | Does every AD chord/gesture/menü path do what the user expects? | 286 documented chords: **0 GUI-bindable Missing**; 81 Mouse + 4 HoldState + Editor buckets behave identically; Alt+letter menus complete | `altium_coverage_test` ratchet at 0 bindable-Missing; drive script presses 20 random chords, all respond |
| **G2 Eye** | Does it *look* like AD26? | All 12 matched-state composites ≤ threshold (find-similar/messages/f1/projects/preferences/pcb ≤ 25; design-space ≤ 30; content-driven pairs eyeball-signed) | `make_composites.py` grid distances + human/vision pass on `composites/` |
| **G3 Hand** | Does a real user's session work end-to-end? | 36-state drive (today's) + new states (Undo List, PCB panel modes, split planes, back-drill, panelization, rigid-flex preview) all render and respond; import→edit→save→re-parse round-trips for Altium **and** KiCad projects | `real_user_drive.py` extended; `real_user_e2e_gui_workflow_test` on the two real projects |
| **G4 Surface** | Does every non-wontfix AD26 surface exist? | P1 list (10 items) + P2 list (10 items) all ✅; wontfix ledger recorded in `PRODUCT.md` | `features.md` matrix re-run; PRODUCT.md §wontfix committed |

**Seamless = G1∧G2∧G3∧G4.** A user may still *notice* Oxide-only wins (command palette, MCP, QEMU firmware loop) — those are bonuses, never blockers.

---

## 1. Current state (evidence, 2026-12-22)

- **Keymap ratchet:** 66/286 chords Covered · 81 Mouse · 58 Editor · 4 HoldState · **82 Missing** (`altium_coverage_test.rs:1849` ratchets `missing ≤ 82`). Missing examples: `,` (next signal layer), `/` (arc radius +1mil), `4`–`9` (3D-body standoff/rotate/fold/view-from), `A`… — mostly *placement-state* chords that need a state machine, not just bindings.
- **Composites (12):** 6 ✅ close (find-similar 5.7, messages 8.1, f1 8.8, projects 9.2, preferences 16.1, pcb-editor 20.7) · 3 content-driven (3d 26.0, routing-bar 30.2, design-space 44.7) · 3 open pending eyeball (main-menus 56.5, properties 58.0, sch-editor 76.9).
- **Feature matrix:** 130 surfaces — ✅ 97 · ⚠️ 21 · ❌ 12 (`features.md`). The ⚠️ cluster is the "engine exists, GUI missing" P1 list.
- **Real-user drive:** 14 launches / 36 screenshots, zero crashes, every state renders (`/tmp/opencode/real-user-shots/`).
- **Docs corpus:** 423 md files / 2.06M words / 9,787 headings inventoried (`docs.csv`); 6,708 reference pics inventoried (`pictures.csv`).

---

## 2. Assumptions & unknowns (verify at plan time; re-derive, don't patch)

| # | Assumption | Verification step |
|---|---|---|
| A1 | iced **0.14** headless + E2E helpers are sufficient for widget-tree assertions | `widget_tree_real_user_test` pattern already in repo; reuse |
| A2 | `altium.toml` is the *active default* profile (Phase 2.2) | `profile_tests.rs:12-14` re-asserted; keep |
| A3 | wgpu **27.0.1** stays the only build-graph version | `cargo tree -i wgpu --depth 0` (AGENTS.md §1) before each phase gate |
| A4 | AD26 docs (`reference-docs/`) are ground truth for behavior; AD23–AD26 pics are ground truth for visuals | inventory done; spot-check per slice |
| A5 | rfd is dead under bare Xvfb → in-app picker fallback (Phase 3.1) | drive shot 07 proves it; keep |
| A6 | The 82 Missing chords split into *bindable* vs *placement-state* vs *editor-scoped* | **S1.1 spike (timeboxed 1 day)** produces the classification table — plan re-derived from it |
| A7 | AD's UI font is not embeddable (licensing) → pixel-perfect typography is unreachable; metrics (size/weight/line-height) can match | **ADR-3** decides; composites carry the residual delta |
| A8 | `layer_color_rgba` "high-contrast" variants (Top red 0.78/0.12/0.12) differ from AD26 defaults | **S6.3** samples AD26 pics, swaps palette, re-measures |
| A9 | Multi-window + detached modals (Phase 1) already cover AD's popup-panel mode | drive F4 shot 32; extend if AD's fractal grouping differs (S7) |

---

## 3. Phases

### Phase S0 — Ratchet & inventory baseline *(gate: baseline docs committed)*

**S0.1 Keymap classification spike (timeboxed 1 day).** Table the 82 Missing chords into: `bindable-now` (existing command, needs binding), `needs-command` (new catalog id + bridge arm), `placement-state` (only live during a placement/3D-body session), `editor-scoped` (CAM/text/SimData/Draftsman).
- *Surface:* `keymap/altium_coverage_test.rs` (extend buckets), new `docs/keymap-gap-table.md`.
- *Verify:* spike doc committed; ratchet test still passes.
- *Rollback:* none (doc + test edit).

**S0.2 Panel-surface inventory.** AD26 **View ▸ Panels** list vs Oxide `ALL_PANELS` (34). Known gaps: **PCB** (multi-mode primitives hub: Nets, Components, xSignals, From-To, SplitPlane, DiffPair, Polygons, HoleSize, 3DModels, StructureClasses, LayerStackRegions, Unions, PadViaTemplates — 13 modes), **PCB 3D**, **From-To editor**, **xSignals**, **Signal Integrity**, **Power Diameter (PI)**, **Undo List**.
- *Surface:* `panels/mod.rs` (PanelKind), `menu_bar/view.rs` (Panels submenu).
- *Verify:* `docs/panel-gap-table.md` + `view_panels_submenu_lists_all_panel_kinds` test updated.

**S0.3 Object inventory.** AD26 objects (rooms, barcodes, testpoints, pad/via templates, bending lines, unions, harness connectors, 3D-body standoff…) vs `oxide-types`. Output: `docs/object-gap-table.md` feeding Phase S5.
- *Verify:* table committed; `features.md` rows updated.

**Gate S0:** three gap tables committed + ratchet baseline numbers recorded in this plan §1.

---

### Phase S1 — Habit gate: the Missing chords *(G1)*

**S1.1 Bind `bindable-now` chords** (from S0.1). Vertical slice per chord: catalog entry (`keymap/catalog/*.rs`) → bridge arm (`app/command/bridge.rs`) → binding in `altium.toml` → headless lookup test → drive keypress proof.
- *Examples already engine-ready:* `,` next-layer (`cycle_layer_forward` exists), `/` arc-radius (arc placement state), `Alt+Click` net highlight (exists).
- *Verify:* `cargo test -p oxide-app --test altium_coverage_test` (Missing count drops); `keyboard_mouse_test`.
- *Rollback:* bindings are data (TOML) — remove line.

**S1.2 Placement-state chords** (`4`–`9` 3D-body rotate/standoff/fold/view-from; `1`–`3` footprint modes exist). Needs a **placement state machine**: when `pre_placement` is active, digit chords route to the placement handler instead of the keymap.
- *Surface:* `app/dispatch/keymap.rs` (pending-sequence + placement-mode context), `toolbar.rs` placement paths.
- *Verify:* new `placement_chords_test.rs`; drive: place a 3D body, press 4–9, canvas responds.

**S1.3 Chord-sequence completeness test.** All 286 chords pressed via `route_key` in a headless drive; each either resolves, is Mouse/HoldState, or is a recorded non-parity.
- *Verify:* `altium_coverage_test` extended to a full 286-chord drive assertion.

**Gate S1 (G1):** bindable-Missing = 0; drive presses 20 random chords → 20 responses; F1 overlay lists exactly the resolving chords.

---

### Phase S2 — The PCB panel (13-mode primitives hub) *(G4)*

AD's single most-used panel. Oxide has **no** `PanelKind::Pcb`. Build incrementally — 3 modes first, then the rest.

**S2.1 Core:** `PanelKind::Pcb` + mode dropdown (Nets / Components / Polygons first). Browser rows → click = highlight + canvas focus (cross-probe), inline edit = engine mutation.
- *Surface:* `panels/pcb.rs` (new), `panels/mod.rs` (PanelKind + needs_pcb()), `menu_bar/view.rs` (Panels submenu), `dock/placement.rs` (right-dock default per Altium preset).
- *Verify:* `pcb_panel_test.rs` (headless: rows render, click centres camera, edit mutates board); drive shot of each mode.
- *Rollback:* PanelKind variant + panel fn — delete both.

**S2.2 Remaining modes:** From-To editor, DiffPair editor, SplitPlane editor (feeds S4.2), HoleSize editor, 3DModels, StructureClasses, LayerStackRegions, Unions, PadViaTemplates (feeds S5.1), xSignals (feeds S4.9).
- *Verify:* one headless test per mode; all in `Panels ▸ PCB` submenu.

**Gate S2:** `Panels ▸ PCB` opens; 13 modes listed; each mode's headless test green; drive screenshot per mode.

---

### Phase S3 — Undo List panel *(G1/G4)*

AD users open the Undo List constantly to jump between named steps. Oxide has git History (right dock) but **no Undo List**.

- *Engine:* the undo stack already stores named `PcbCommand`s — expose names + timestamps.
- *Surface:* `panels/undo_list.rs` + `PanelKind::UndoList` (left dock under Projects, Altium position); click row → jump camera/selection to that step's result; right-click → "undo to here".
- *Verify:* `undo_list_test.rs` (jump + undo-to-here); drive shot after 5 edits.
- *Rollback:* panel variant + fn.

**Gate S3:** Undo List docks, lists named steps, jumps and undoes-to-here; headless + drive green.

---

### Phase S4 — Engine → GUI surfaces (the P1 list) *(G4)*

Each item is one vertical slice with its own gate line. All engines exist; the work is the GUI surface + headless test + drive shot.

| Slice | Surface to add | Engine to wire | Verify |
|---|---|---|---|
| S4.1 Back-drill | Route menu action + via properties toggle | `oxide-physics/backdrill.rs` | `backdrill_gui_test` + drive |
| S4.2 Split-plane editor | Design ▸ Split Planes dialog (feeds PCB-panel mode) | `oxide-physics/analytical.rs`, topoflow | dialog test + drive |
| S4.3 Via stitching | Route menu "Stitch Vias on Net" | `oxide-router` primitives | command test + drive |
| S4.4 Panelization GUI | Panel dialog + V-score/rail canvas preview (parity Ph 7.2) | `oxide-output/panelization.rs` | panel dialog test + drive |
| S4.5 Rigid-flex fold preview | 3D viewport deformation (parity Ph 7.3) | `oxide-renderer/rigid_flex.rs` (`generate_deformed_mesh`, IPC-2223) | 3D drive shot + flex test |
| S4.6 Embedded cavities | Footprint cavity shapes + 3D render (parity Ph 7.1) | engine cavity model | `embedded_components_test` |
| S4.7 MultiBoard panel | Dock panel exposing P18 system + MCAD mating | `oxide-types/multiboard_system.rs`, `multiboard_mcad` | panel test + drive |
| S4.8 Testpoint Manager | Manager panel over pad attributes | pad testpoint attrs | panel test |
| S4.9 SI/IBIS/xSignals panels | SI analyzer panel, IBIS model surface, xSignals wizard | `oxide-rf`, telecom, `oxide-output/expression.rs` | analyzer test + eye-diagram drive shot |
| S4.10 Board Insight | Complete display modes per AD26 prefs pics | insight surfaces | prefs-parity test |

**Gate S4 (G4-P1):** all ten rows ✅ in `features.md`; each has headless test + drive screenshot; `cargo check --workspace --all-targets` + `cargo clippy -D warnings` clean.

---

### Phase S5 — Objects & dialogs (the P2 list)

| Slice | Item | Note |
|---|---|---|
| S5.1 | Pad & via templates | template library + pick menu (`pad-via-templates.md`) |
| S5.2 | Rooms | room object + rule scoping (rules text already says Net>NetClass>**Room**>Global) |
| S5.3 | Layout replication | `layout-replication.md` |
| S5.4 | Barcodes | barcode object/special string (0 grep hits today) |
| S5.5 | EAGLE `.brd` importer | new `oxide-eagle-importer` or extend legacy-import |
| S5.6 | Zuken CR-5000 / Xpedition specs | honest-unsupported → spike: find public spec, else record wontfix |
| S5.7 | Project Packager | currently disabled "(v4.2)" stub → implement or keep stub with rationale |
| S5.8 | Design refactoring (SCH) | rename/redistribute flows |
| S5.9 | Item Manager depth | library-server item manager surfaces |
| S5.10 | Multi-channel rooms | channel-room UI over multichannel KiCad import |
| S5.11 | Custom command editor | user-defined commands in the palette/registry |
| S5.12 | Printed electronics | verify vs `printed-electronics.md`, else record |

**Gate S5:** each row ✅ or an explicit wontfix ledger entry; coverage test ratchet updated.

---

### Phase S6 — Exact visuals (G2 eye gate)

**S6.1 Start page vs Design Space — ADR-1.** Composite 44.7: the start page and AD's design space are different *layouts*. Decide: (a) make the post-boot state *be* the design space (start page becomes a modal/overlay), or (b) keep the start page and accept the delta. Recommendation: **(a)** — "no new learning" includes the first screen.
**S6.2 Menu icons — ADR-2.** `menu_bar/view.rs` has **zero** icons; AD menus are icon-led. Add the bundled SVG glyph set (already used by ColorPicker/first-run) to menu rows; icon font vs per-item SVG decided in the ADR.
**S6.3 Layer colors.** `layer_color_rgba` uses WCAG-tuned "high-contrast" variants; sample AD26 pics (`Pnl_PCB_*`, layer stacks) and match exact RGBs — Top red, Bottom blue family. Keep the AA gate passing on the new values.
**S6.4 Typography — ADR-3.** AD's UI font isn't embeddable; match *metrics* (size/weight/line-height per the menu-typography scale already in `menu_bar/mod.rs`), accept the glyph-shape residual in composites.
**S6.5 Cursor feel.** AD shows a crosshair in canvas, tool-specific cursors during placement, hotspot-snap cursor emphasis. Audit `pcb_canvas.rs` cursor states; add the missing ones.
**S6.6 DRC marker glyphs.** Match AD's violation markers (circle + detail popovers) exactly — `ViolationMarkers.webp` reference.
**S6.7 Ratsnest style.** Line weight/color of unrouted connections vs AD26 pics.

**Gate S6 (G2):** re-run all 12 composites; thresholds in §0 met or each residual explained by an ADR; vision/human sign-off recorded (this model has no vision — the composite pass is the user's).

---

### Phase S7 — Mouse & gesture parity *(G1/G3)*

- Middle-drag pan, right-drag pan, wheel-zoom-at-cursor, Shift+click toggle, Alt+click net highlight, double-click properties — all bound; **verify each in the drive** and add hold&drag behaviors (AD's "drag to move with connections" = `drag_keep_connections` exists).
- **Popup mode:** drag a panel out → floating (F4 exists); verify AD's *fractal* grouping (panels inside panels) vs Oxide's tabbed grouping — ADR if different.
- Drag-and-drop from Components panel → canvas placement (AD habit); verify or add.
- *Verify:* gesture drive section + `keyboard_mouse_test`.

**Gate S7:** every AD mouse behavior in the drive responds identically; popup/fractal decision recorded.

---

### Phase S8 — Import fidelity round-trips *(G3)*

- Altium: open `.PcbDoc/.SchDoc/.PrjPcb/.SchLib/.PcbLib/.IntLib/.DbLib` (done) **+ `.OutJob`, `.PrjPcbStructure`** (verify); save writes back in originating format (Phase 3.4 done for PCB → extend to SCH + OutJob).
- KiCad: `.kicad_pro/.kicad_pcb/.kicad_sch` (done) + **save round-trip** back to TopoFlow s-expression (Phase 3.4 pattern).
- **Phase 8.4 e2e:** open `General_Plus.kicad_pcb` + `General_LCD(faez).PrjPcb` via argv, route 3 tracks, run DRC, export BOM + Gerber, quit — **without touching a doc**.
- *Verify:* `real_user_e2e_gui_workflow_test` extended with both real projects; `kicad_corpus_test` stays green.

**Gate S8:** e2e green on both real projects; round-trip re-parse asserts content equality.

---

### Phase S9 — Parity gate & wontfix ledger *(G4 close)*

- `parity_gate.py` PASS on all matched pairs (regenerate composites into `compare-final/`).
- **PRODUCT.md wontfix section** (parity Ph 8.5): Workspace/365, sharing, DelphiScript/VBScript (REPL+MCP instead), touch controls, licensing, CR-5000/Xpedition specs — so audits stop re-flagging.
- Final drive: full 36+ state walkthrough on a fresh config.

**Gate S9 (Done):** G1∧G2∧G3∧G4 all recorded; `altium-ux-parity.md` "Done When" checklist fully checked.

---

## 4. ADRs to write (one page each, in `docs/adr/`)

| ADR | Decision | Inputs |
|---|---|---|
| ADR-1 | Start page → design space (S6.1) | composite 44.7; "no new learning" includes first screen |
| ADR-2 | Menu icons: icon font vs per-item SVG (S6.2) | existing glyph pipeline (ColorPicker, first-run); icon-font bundle already ships |
| ADR-3 | Typography parity: metrics-match, glyph-residual (S6.4) | AD font licensing; composite deltas |
| ADR-4 | PCB panel: incremental 3→13 modes (S2) | slice risk; AD users need Nets/Components/Polygons first |
| ADR-5 | DelphiScript/VBScript → REPL + MCP (wontfix confirm) | 23 scripting docs; REPL panel + MCP exist |
| ADR-6 | Workspace/365 absent (wontfix confirm) | PRODUCT.md offline-first principle 1 |

---

## 5. Risks

| Risk | Mitigation |
|---|---|
| The 82 Missing chords are mostly placement-state (not bindable) → G1 threshold unreachable as written | S0.1 spike re-derives the threshold from the classification table |
| PCB panel's 13 modes is a big surface | S2 ships 3 modes first; modes are independent PanelKind sub-views |
| Pixel-perfect typography unreachable (AD font) | ADR-3: metrics parity + recorded residual; composites carry it |
| rfd/headless quirks mask real bugs | every slice needs a *drive* screenshot, not just a widget test |
| Heavy builds stack (iced + wgpu + burn) | one cargo at a time; `./scripts/test.sh` cleans `target/` per phase gate; disk ≤ 95% checked pre-gate |
| Vision-less audit can't sign G2 | composite pass is explicitly the user's/vision-agent's; numbers + composites are the agent's half |

---

## 6. Simulation & verification slots

- **Headless (per slice):** iced 0.14 widget-tree tests — `cargo test -p oxide-app --test <slice>_test`.
- **Drive (per phase gate):** Xvfb `:99` + `real_user_drive.py` pattern — screenshots prove the real window.
- **QEMU/firmware slot:** McuConsole panel (firmware-in-the-loop) — verified in S4.x drive when touched.
- **Vision slot:** Phase 8.3-style human/vision pass on `compare-final/` composites (G2).
- **Mandatory verification (AGENTS.md §3):** `cargo tree -i wgpu --depth 0` · `cargo check --workspace --all-targets` · `cargo fmt --check` · `cargo clippy -- -D warnings` · the two real-user tests — before every phase gate closes.

---

## 7. Slice count & sequencing

S0 (3 slices) → S1 (3) → S2 (2) → S3 (1) → S4 (10) → S5 (12) → S6 (7) → S7 (1) → S8 (2) → S9 (3) = **44 slices**. Phases S0–S3 are the critical path for *habit* (G1) — do them first; S4–S5 close *surface* (G4); S6–S7 close *feel* (G2/G1); S8–S9 close *fidelity* (G3) and ledger the wontfixes. Each gate is runnable the day its phase lands — no phase ends on a date.
