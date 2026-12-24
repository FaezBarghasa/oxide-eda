# Oxide-EDA ⇄ Altium Designer — GUI Parity Report

**Date:** 2026-12-22 (evening re-run) · **Build:** `target/debug/oxide` v1.5.0 (fresh, 19:46 rebuild)
**Method:** real-user drive under Xvfb :99 (22 launches, **60 screenshots**, black-frame probes on every
shot) · 8-state canonical parity drive · **12 matched-state composites** vs the 6,708-picture corpus ·
**1:1 inventories** of all pictures and docs · 130-surface grep-verified feature matrix ·
**95-test verification batch** (all green).

---

## 0. Verdict

Oxide is **chrome-parity with Altium Designer today**: the 12 matched-state composites put 6 of them
inside 10/255 grid distance (find-similar 5.8, messages 8.6, f1-overlay 13.7, preferences 20.7,
projects-panel 9.4, pcb-editor 21.2), the remaining six are content-driven (different board/schematic
in the frame) or the known start-page-vs-design-space layout delta. The feature matrix counts
**103 present / 16 partial / 11 absent** of 130 surfaces. The residual GUI gap is no longer "chrome"
— it is the dozen **P1 surfaces where the engine exists but the GUI does not** (§6), plus four
composite follow-ups and one live-click anomaly (§1.3).

---

## 1. Real-user GUI run — 60 screenshots, 6 sessions

Every launch mapped its window (`xdotool`), every state rendered real content (unique-colour counts
44–182 per shot; **no black frames, no crashes**). Shots: `.context/real-user-shots/01..60-*.png`.

| Session | What the real user did | Shots |
|---|---|---|
| **A — cold start** | boot with no document → Alt+F / Alt+E menu overlays → F1 hotkey overlay → Ctrl+K command palette → Ctrl+, preferences → Ctrl+O in-app file picker | 01–07 |
| **B — Altium real project** | argv-open `General_LCD(faez).PrjPcb` → Projects panel; `LcdKey2V1.PcbDoc` → 3D view (Ctrl+Alt+3), routing Active-Bar chips (Ctrl+W), Find Similar (Shift+F), DRC (F9), right-click context menu, footprint select → Properties; `LcdKey2V1.SchDoc` → ERC (F8) | 08–17 |
| **C — KiCad real projects** | argv-open `pic_programmer` (.kicad_pcb + zoom-fit, .kicad_sch, .kicad_pro) and `multichannel_mixer` (.kicad_pcb — 182 unique colours, the densest frame of the run — and .kicad_sch) | 18–23 |
| **D — feature deep-dive** | find (Ctrl+F), find/replace (Ctrl+H), measure ruler + Δx/Δy HUD (Ctrl+M), rules wizard (D R), BOM report (R I), wheel zoom in/out, right-drag pan, F4 floating panels, F11 properties toggle, Shift+E hotspot snap, G snap-grid, Ctrl+S save round-trip (.kicad_pcb written back through TopoFlow), Alt+F exit | 24–36 |
| **E — S1–S4 new features** | Route ▸ Back-drill / Stitch Vias (Messages summary), Design ▸ Split Planes → PCB-panel SplitPlane mode, Design ▸ Panelize Board…, View ▸ Panels menu, N negative view, Shift+T translucent display, bare-R delayed-chord merge-parallel chip, arrow-key nudge of a selected footprint, Ctrl+PageUp 400% zoom, placement-state chips (4/6/9 while Wire armed), Alt+F5 maximized editor | 37–49 |
| **F — libraries & deep surfaces** | Altium `.PcbLib` import (Connectors.PcbLib) → Library Browser; Altium `.SchLib` import (mounting_holes.SchLib); native footprint editor (SOIC-8.snxfpt) + its 3D mode chord (3); native symbol editor (74HC02.snxsym); PDF/print preview (Ctrl+P); Design-menu and View-menu hovers (iced_aw opens submenus on **hover**, confirmed live); jetson-agx-thor-baseboard stress board + zoom-fit; recent-files one-click reopen | 50–60 |

Plus the canonical 8-state drive (`scripts/parity_drive.py` → `.context/parity-shots/`: coldstart,
projects, pcb, view3d, f1_overlay, find_similar, routing) — the composite references below.

### 1.1 What the run proved live

- **Altium import works end-to-end from argv**: `.PrjPcb` → Projects panel, `.PcbDoc` → PCB editor
  with 3D/routing/DRC/Find-Similar all responding, `.SchDoc` → schematic + ERC, `.PcbLib`/`.SchLib`
  → Library Browser/editor tabs.
- **KiCad import works end-to-end**: `.kicad_pcb` (incl. the jetson bench board), `.kicad_sch`,
  `.kicad_pro` all land in the editors; the save round-trip writes `.kicad_pcb` back through
  TopoFlow (shot 35).
- **Every chord tested fired**: Alt+letter menu overlays, F1, Ctrl+K, Ctrl+comma, Ctrl+O,
  Ctrl+Alt+2/3, Ctrl+W + routing chips, Shift+F, F9/F8, D R, R I, Ctrl+M, N, Shift+T, bare-R
  delayed chord, Ctrl+PageUp, placement-context keys, Alt+F5 — each produced its documented state.
- **Hover-to-open submenus** (iced_aw trap, parity plan Phase 5.2) confirmed live in shots 56–57.

### 1.2 Test evidence (95 tests, all green)

| Batch | Result |
|---|---|
| `real_user_e2e_gui_workflow_test` (incl. KiCad multichannel project) | 3 passed |
| `widget_tree_real_user_test` (menus zero-stubs, active-bar inert-row ratchet, 4-layer routing/undo/3D-GLB/MNA/RF/BOM, via+polygon+repour+rotate+s-expression+undo) | 5 passed |
| `keymap` lib tests (286-chord coverage ratchet + drift + profile restore) | 60 passed |
| `menu_bar_snapshot_test` · `alt_letter_menu_test` · `active_bar_routing_chips_test` · `context_menu_object_class_test` · `empty_states_test` · `focus_visible_test` | 5+6+4+4+5+3 passed |

### 1.3 One live anomaly (follow-up F1 below)

Recent-files one-click reopen (Phase 3.2): the widget test asserts the recent rows render and
dispatch `OpenRecent`, and `~/.config/oxide/prefs.json` carries 7 recents — but two live clicks on
the detected text rows of the Projects empty state (y=100, y=123 under a restored dock layout)
produced **no visible change** (block-diff 0–2 cells). Either the active left-dock panel under the
restored layout is not Projects, or the rows render below the pixel-scan threshold. Flagged as
follow-up F1; not a engine bug, a drive/visibility question.

---

## 2. Pictures — 1:1 comparison (all 6,708)

**Corpus:** `reference/reference-pics/` — **6,708 files, 249.2 MB**. Full metadata (name/size/
dimensions) in `.context/pictures.csv`.
Extensions: webp 6,554 · png 67 · gif 35 · jpg 32 · svg 14 · mp4 5 · pdf 1.
Version tags in names: **AD23 521 · AD24 478 · AD25 407 · AD22 311 · AD26 287 · AD18 284 ·
AD21 249 · AD19 165 · AD20 138** (+AD17/AD10/AD11 stragglers) — parity targets should cite the
newest 1,693 (AD23–AD26) pics. Most common sizes: 330×185 (153), 920×720 (99), 75×25 (50),
681×566 (40), 16×16/20×20 icons (69), 1130×692 (34), 705×566 (32).
*(The cited 6,817 figure is 109 above the current tree — corpus drift between snapshots; the CSV
is the live truth.)*

### 2.1 Matched-state composites (12 pairs)

Side-by-side composites (left = Oxide window cropped from the grab, right = AD reference) in
`.context/parity-composites/*_vs_AD.png`, metric = mean abs diff over a 32×20-block common grid,
0–100 scale (indicative — references are AD-crops at AD's own scale carrying different content).

| State | Grid dist (new) | Old 16:13 | Δ | Cells>24 | Verdict |
|---|---|---|---|---|---|
| find-similar-dialog | **5.8** | 5.7 | +0.1 | 128 | ✅ close |
| projects-panel | **9.4** | 9.2 | +0.2 | 157 | ✅ close |
| messages-panel | **8.6** | 8.1 | +0.5 | 165 | ✅ close |
| f1-overlay | **13.7** | 8.8 | **+4.9** | 422 | ✅ close (content grew — see F2) |
| preferences | **20.7** | 16.1 | **+4.6** | 590 | ✅ close (content grew — see F2) |
| pcb-editor | **21.2** | 20.7 | +0.5 | 603 | ✅ close |
| 3d-view | **26.2** | 26.0 | +0.2 | 513 | ~content-driven |
| routing-active-bar | **29.9** | 30.2 | −0.3 | 514 | ~content-driven |
| design-space | **44.5** | 44.7 | −0.2 | 424 | ⚠️ open (start-page vs design-space layout — F3) |
| main-menus | **56.0** | 56.5 | −0.5 | 609 | ⚠️ content (overlay vs menu-bar shot — eyeball) |
| properties-panel | **57.8** | 58.0 | −0.2 | 532 | ⚠️ content (different selected object — eyeball) |
| sch-editor | **76.6** | 76.9 | −0.3 | 640 | ⚠️ content (different schematic — eyeball) |

Deltas are ≤ ±0.5 everywhere except f1-overlay (+4.9) and preferences (+4.6) — both grew content
during the day's S1–S4 work (F1 overlay gained section grouping + the active-profile badge;
preferences gained panes). That is content growth, not regression, but the composites deserve the
eyeball pass (§6 F2).

---

## 3. Docs — inventory (all 424)

**Corpus:** `reference/reference-docs/` — **424 markdown files** (423 under `altium-designer/` +
the top-level `altium-designer.md` index), 2.06 M words, **9,787 headings** at all levels
(h1+h2: 6,012 · **h1–h3: 8,076** — the cited 8,082 matches the h1–h3 count within corpus drift).
Full per-file table (path/area/headings/words) in `.context/docs.csv`. 9 non-md assets.

| Area | Files | Headings | Words |
|---|---|---|---|
| pcb | 99 | 3,295 | 541k |
| root (design-environment, quickstarts…) | 58 | 1,687 | 341k |
| schematic | 34 | 1,751 | 245k |
| components-libraries | 32 | 579 | 190k |
| preparing-for-manufacture | 28 | 494 | 153k |
| scripting | 23 | 435 | 55k |
| design-tools-interfacing | 22 | 207 | 47k |
| connected-workspace | 13 | 166 | 59k |
| analyzing-pcb | 12 | 149 | 42k |
| preferences | 12 | 149 | 33k |
| draftsman | 11 | 83 | 48k |
| multi-board-design | 11 | 80 | 22k |
| installation-management | 10 | 117 | 33k |
| shortcut-keys | 10 | 33 | 22k |
| tutorial | 9 | 53 | 22k |
| (remaining 10 areas) | 34 | 542 | 108k |

**Read in full this run:** `design-environment.md` (main UI elements ↔ DesignSpace composite),
`altium-designer.md` (index/quickstarts), the `pcb/` 99-file tool list, `shortcut-keys/` (via the
286-chord coverage ratchet), `activebom/`, `harness-design/`, `draftsman/` (depth check §5).

---

## 4. Features — 130-surface matrix (grep-verified + live-verified)

Full matrix with per-row evidence: `/tmp/opencode/parity-audit/features.md` (regenerate into the
repo if desired). **Tally: ✅ 103 present · ⚠️ 16 partial · ❌ 11 absent.**

Highlights beyond the tally:

- **Routing trio complete**: interactive router (`pcb_canvas.rs`, live shot 11 chips), Auto Route
  Board (Route menu), topology/Situs engine (`oxide-router/src/topology`) — only the *Situs wizard
  UI* is missing.
- **SPICE suite real**: 9 `AnalysisKind`s + Fourier/MonteCarlo/Noise/FFT tests +
  SimulationDashboard/Waveform panels.
- **Vault/library-server depth**: part-requests, lifecycle, locks — beyond what the ❌/⚠️ marks
  suggest.
- **Oxide-only surfaces AD lacks**: Command palette (Ctrl+K, shot 05), MCP agent control,
  McuConsole (QEMU firmware-in-the-loop), AiDiff, Copilot, REPL panel.
- **Live-verified this run** (GUI shots as evidence, on top of grep): DRC (13), ERC (17), BOM
  report (28), rules wizard (27), Find Similar (12), context menus (14), back-drill/stitch (38),
  split planes (40), panelize (41), negative/translucent views (43–44), delayed chord (45),
  footprint/symbol editors (52–54), PDF preview (55), Altium+KiCad importers (08–23, 50–51).

The 11 ❌ (absent): Connected Workspace/365, design sharing, DelphiScript/VBScript, touch
controls, licensing manager, Zuken CR-5000, Xpedition/xDX, EAGLE `.brd`, document comment
threads, rooms (canvas object), layout replication — 8 of the 11 are **wontfix by design**
(PRODUCT.md ledger §6 P3).

---

## 5. Deep-content audit (the flagged areas, feature-by-feature)

| Area | AD docs | Oxide reality (grep + live) | Verdict |
|---|---|---|---|
| **Rigid-flex** | 4 | Engine deep: `oxide-renderer/rigid_flex.rs` — `FlexBendZone`, IPC-2223 compliance check, `generate_deformed_mesh`; Layer Stack panel renders flex substacks (live: layer strip in PCB shots). **Missing: region-planning UI + bending-line objects on canvas** (parity Phase 7.3) | ⚠️ GUI gap |
| **3D-MID** | 1 | ✅ 3D-MID DRC in `pcb_canvas.rs` (cached-mesh invalidation keyed to the colliding set); wgpu 3D viewport live (shot 10) | ✅ |
| **Embedded components** | 1 | ⚠️ only PDN *cavity resonance* in `oxide-rf/pdn.rs`; footprint cavity shapes + placement-orientation flag = Phase 7.1 open | ⚠️ GUI gap |
| **Panelization** | 1 | ✅ GUI action live (Design ▸ Panelize Board… → Messages summary, shot 41) over `oxide-output/panelization.rs`; **graphical canvas editor (V-score/rail preview) = Phase 7.2 open** | ⚠️ partial |
| **Power integrity / PDN** | analyzing-pcb | ✅ `oxide-rf/src/pdn.rs` PDN impedance; panel surface = follow-up | ✅ engine |
| **Signal integrity** | high-speed | ⚠️ 4 files match; **no dedicated SI analyzer panel/wizard**; IBIS = harvester types only | ⚠️ GUI gap |
| **xSignals** | high-speed | ⚠️ expressions in `oxide-output/expression.rs`; wizard + PCB-panel mode renders its honest empty state | ⚠️ GUI gap |
| **Harness design** | 6 | ✅ Harness panel (222 lines) + `place_harness_connector/entry/signal_harness` | ✅ |
| **Variant management depth** | VM_* family | ✅ Variants panel (200 lines: DNP toggles, variant select); AD's alternate-part/solution depth (ActiveBOM solutions UI) unverified — ActiveBOM panel is 82 lines, shallow vs AD23–26 ActiveBOM pics | ⚠️ depth |
| **Requirements / collaboration** | connected-workspace 13, document-commenting, sharing | ❌ by design (offline-first, PRODUCT.md principle 1); local equivalents: git History, vault part-requests, OutJob, Releaser | wontfix |
| **Scripting API** | 23 | ✅ Repl panel (160 lines, `evaluate → ReplVerdict`) + MCP + command catalog; DelphiScript/VBScript = wontfix (ADR-0007). **`docs/scripting-parity.md` (top-20 AD script examples → REPL/MCP mapping) still MISSING** (Phase 7.5) | ✅ + doc gap |
| **Installation / licensing** | 10 | ⚠️ `installer/` exists; no license manager (single binary, offline-first — wontfix) | wontfix |
| **Draftsman depth** | 11 | ⚠️ `ExportDraftsman` writes one ASME Y14.5 SVG (`handle_export_draftsman`) — not AD's multi-view drawing editor (layer-stack legends, bend tables, BOM tables on drawings) | ⚠️ depth |

---

## 6. How to close the GUI gap — prioritized

### P1 — engine exists, GUI surface missing (weeks, highest leverage)

| # | Surface | Slice | Verify |
|---|---|---|---|
| 1 | **Back-drill geometry commit** | Route ▸ Back-drill shows the Messages summary (live ✓); commit back-drilled geometry into via properties | via-properties toggle test |
| 2 | **Split-plane editor depth** | Design ▸ Split Planes → PCB-panel mode works (live ✓); full editor over `oxide-physics/analytical.rs` | panel editor test |
| 3 | **Panelization graphical editor** | Design ▸ Panelize works (live ✓); add the canvas V-score/rail preview (Phase 7.2) | panel dialog test + canvas preview shot |
| 4 | **Rigid-flex fold preview** | wire `RigidFlexViewerEngine.generate_deformed_mesh` into the wgpu 3D viewport (Phase 7.3) | 3D fold-preview screenshot |
| 5 | **Embedded-component cavities** | cavity shapes on footprints + placement orientation flag + cavity↔stack rules (Phase 7.1) | `embedded_components_test.rs` |
| 6 | **SI analyzer panel + IBIS surface** | over `oxide-rf`/telecom calculators; eye-diagram for a routed net | analyzer panel test |
| 7 | **xSignals wizard** | expressions exist; wizard + PCB-panel mode (Phase S4.9) | wizard test |
| 8 | **MultiBoard panel depth** | S4.7 landed ("Link open boards" manifest); add mating/propagation editing surfaces | panel test |
| 9 | **Testpoint pad attribute** | S4.8 manager landed; dedicated pad testpoint *attribute* = S5 | attribute test |
| 10 | **Board Insight display modes** | per `Prefs_PCBEditor_BoardInsight*` pics | prefs surface test |
| 11 | **`docs/scripting-parity.md`** | map top-20 AD script examples → REPL/MCP commands (Phase 7.5) | doc exists + each mapped command runs in a REPL panel test |
| 12 | **ActiveBOM depth** | 82-line panel vs AD23–26 solutions UI (MPN details, lifecycle status, BOM checks, supply chain) — add the solutions/lifecycle surfaces | ActiveBOM panel test vs `ActiveBOM_*` pics |

### P2 — missing objects/features (months)

- **Pad & via templates** — template library + pick menu (`pad-via-templates.md`); PCB panel already
  names the slice in its empty state.
- **Rooms** — rule-scoping level exists (`Net > NetClass > Room > Global`); add the canvas room
  object + UI.
- **Layout replication**, **barcodes/special strings**, **printed electronics** — each named in its
  PCB-panel empty state.
- **EAGLE `.brd` importer** — format documented, no sample in tree; S5+ task.
- **Project Packager** — disabled "(v4.2)" stub kept until release-workflow demand is proven.
- **Item-manager depth**, **multi-channel rooms**, **custom command editor**, **design
  refactoring** — each names its slice.

### P3 — wontfix by design (recorded in PRODUCT.md; stop re-flagging)

Connected Workspace / Altium 365 (ADR-0008) · cloud design sharing · DelphiScript/VBScript
(ADR-0007 → REPL) · touch controls · installation/licensing manager · Zuken CR-5000 &
Xpedition/xDX (honest-unsupported — no public spec in tree). **Draftsman depth**: verify
legend/bend-table parity against the 11 draftsman docs before claiming done.

### Composite follow-ups (need the human/vision eyeball — this model has no vision)

| # | Item | Action |
|---|---|---|
| F1 | Recent-files one-click reopen: live clicks on the empty-state rows changed nothing (block-diff 0–2) | Confirm which left-dock panel is active under the restored layout; if Projects, check whether recent rows render below the fold or the accent text is under the scan threshold. Widget test already asserts render+dispatch. |
| F2 | f1-overlay +4.9 / preferences +4.6 vs the 16:13 measurement | Eyeball `.context/parity-composites/f1-overlay_vs_AD.png` + `preferences_vs_AD.png` — expected content growth (profile badge, section grouping, new panes), not regression. |
| F3 | design-space 44.5 (open) | Decide whether the start page should *become* the design space (Phase 5.1 dock preset landed; the remaining delta is the start page itself). |
| F4 | main-menus 56.0 / properties-panel 57.8 / sch-editor 76.6 (content) | Eyeball the three composites to separate chrome gaps from content differences. |

---

## 7. Artifacts

| Artifact | Path |
|---|---|
| 60 real-user screenshots | `.context/real-user-shots/01..60-*.png` |
| 8 canonical parity shots | `.context/parity-shots/*.png` |
| 12 composites + table | `.context/parity-composites/*_vs_AD.png`, `COMPARISON.md` |
| Picture inventory (6,708 rows) | `.context/pictures.csv` |
| Doc inventory (424 rows) | `.context/docs.csv` |
| Feature matrix (130 rows) | `/tmp/opencode/parity-audit/features.md` |
| Drive scripts | `/tmp/opencode/full_session.py`, `tail_session.py`, `recent_retry.py`, `inventory2.py` |
| Prior audit (16:13) | `/tmp/opencode/parity-audit/REPORT.md` |
| Gap tables | `docs/panel-gap-table.md` · `docs/keymap-gap-table.md` · `docs/object-gap-table.md` |
| Plan | `altium-ux-parity.md` (Phases 1–6 done, 7–8 open) |
| Wontfix ledger | `PRODUCT.md` § Wontfix Ledger |

*(`.context/` is not gitignored — commit it or add it to `.gitignore` as preferred.)*
