# H2H — Best of Altium · Best of KiCad · Best of OrCAD X · Oxide-EDA

> **Date:** 2026-12-16 · **Skills:** brutal-honesty-review (Bach BS-detection + Linus precision) · brutal-frontend-design-review (strict CRITICAL/HIGH/MEDIUM format).
> **Evidence base:** `reference/INV-ALTIUM.md` (341 lines, Ghidra + 3,017-command `.rcs` catalog + 423 doc pages + 6,817 screenshots) · `reference/INV-ORCAD.md` (488 lines, 22 web URLs, 16 image citations, evidence-graded) · `reference/KICAD-REVERSE.md` + `reference/kicad-source-mirror/` (installed-artifact observation) · `reference/REVIEW.md` (benchmarks) · `docs/UX_REFERENCE_ALTIUM.md` · live code greps cited inline.
> **Note:** `reference/INV-KICAD.md` (full KiCad inventory agent) lands separately; this review uses the on-disk KiCad evidence and will absorb it.

---

## 0. The verdict in one paragraph

Oxide beats all three incumbents on **system qualities** — speed (0.122 s startup, 3.5 ms DRC vs KiCad's 1.6–2.3 s, 4.8 MB RSS vs 1.7 GB), format (line-diffable TOML+TSV), footprint, local/offline AI, agent CLIs, and test discipline (~2,600 tests incl. headless GUI simulation). It loses to all three on **surface depth** — muscle memory (191 commands = 16% of Altium's 1,202 unique), the 3D viewport (a mirror flag, not a surface), the tuning workflow UI, import fidelity (published benchmark still says "0 vias, 0 zones"), and the constraint/panel long tail. Every loss is a *build-out* loss, not an architecture loss. The incumbents each win one throne: **Altium owns professional workflow depth** (harness, Draftsman, ActiveBOM, wire bonding, an 87k-function 3D kernel); **KiCad owns the developer surface** (pyshell REPL, 9 footprint wizards, PCM package manager, schema-validated formats, a 16-format headless CLI twin); **OrCAD owns the constraint object model** (Constraint Manager shared schematic↔layout, on-canvas Sigrity analysis, 1.6B-part LiveBOM) — and OrCAD's own practitioners contradict its marketing (Presto "missing some really obvious features").

---

## 1. Head-to-head matrix — who leads each domain

| Domain | Best of Altium 26 | Best of KiCad 10.0.9 | Best of OrCAD X 26.1 | Oxide-EDA | **Leader** |
|---|---|---|---|---|---|
| **Schematic** | Hierarchy + multi-channel + **harness editor** (263 `Harness_*` pics) + design reuse (Snippets, 36 `Pnl_DesignReuse`) + diff pairs defined in sch | Deep capture, buses, **pyshell REPL into the live editor** | **Capture CIS** (ODBC ratified parts, 1-click BOM) + **LiveBOM** (1.6B parts / 3,600 suppliers) + dynamic ERC | Deep + **multi-window** (`iced::daemon`) + hierarchical sheets + annotation + pin matrix + **harness designer** (F1: entries, gauges, twist/shield, cut list) + Snippets reuse golden | Altium (harness/reuse) · Oxide (multi-window) |
| **PCB routing** | **ActiveRoute** constraint-driven push-and-shove + `c3d_routing.dll` (**157,617 functions**, largest binary) + length tuning (72 pics) + Situs | Strong tuners + scale/gloss + 18-demo corpus | **Scribble/snake routing**, hug & shove, bus routing, SPECCTRA; Allegro X adds AiPT/AiDT auto-tuning | A*/Situs topo router + corner modes + push-and-shove in tests; **tuning workflow UI now exists** (Phase C1 tuning widget + pair-phase skew report, C12 fanout, C7 scribble→bus, C8 scalpel) | Altium |
| **Constraints** | Constraints Manager (two surfaces) + 10 rule types + query scopes + **wire-bonding rules** (AD26) | **`.kicad_dru` expression DSL** (layer-scoped, net-class conditions, impedance-derived) | **Constraint Manager object model** (spreadsheet + graphical, schematic↔layout shared) + **Topology Workbench** + 26.1 Net-Override mode | `rules.default.toml` + `oxide-erc-dsl` (1,360 LOC, 3 tests) — config, not expression DSL | OrCAD (model) · KiCad (muscle memory) |
| **Simulation** | Mixed-Sim + SI/PI Analyzer (Altium *and* Keysight editions) + PDN Analyzer (88 pics) | ngSpice (basic) | **PSpice**: 35,000+ models, Monte-Carlo/smoke/worst-case, 26.1 personas + IFTEXT + quantum-corrected noise; **In-Design Analysis runs Sigrity solvers on the canvas** | MNA engine + `PSpiceCliSimulator` + 12-state cosim + QEMU MCU — **and the Phase E surface**: waveform/probe viewer, Simulation Dashboard (Transient/Monte-Carlo/Smoke/Co-Sim/deck-export rows), OrCAD-style personas (config-file presets, persisted), `.cir` deck export (CLI + MCP, ngspice cross-check judge), Smith chart, PDN-heatmap + impedance canvas overlays — all sim runs off the canvas thread via the Task boundary | OrCAD (depth) · Oxide (surface + architecture) |
| **Manufacturing** | **CAMTASTIC** (256 commands) + **Draftsman** (188 pics, GD&T) + OutJobs + Altimade one-click ordering | **16 export formats** incl. `gencad`/`ipcd356`/`ply`/`stats` + format-upgrade as CLI op | **LiveDoc** real-time drawings + **DesignTrue DFM** (DFF/DFA/DFT) + release recipes | 10 pipelines incl. IPC-2581/ODB++/STEP-BREP/Draftsman (GD&T callout block, ASME Y14.5 SVG golden) + **panelize CI-asserted** (rails/tooling/V-scores) + **15-format output matrix vs KiCad** (G5: 0 missing evidence-backed; `stats` report added) | Altium (depth) · Oxide (matrix parity) |
| **Libraries** | IntLib + Vault + MPS + **CmpSync/PartSync** (AD25/26-only) + component templates | Git libraries + online libs + **PCM v2 package manager** | **CIP** + **Ultra Librarian** (18M models, 30+ verification tests each) + LiveBOM supply chain | `.snxlib` + DBLib + **git-native libs** + 4 distributor adapters + **JSON-schema CI on `.snx*` payloads** (F7) + mmap zero-copy load | OrCAD (data) · Oxide (git-native) |
| **Scripting/automation** | DelphiScript + VBScript + Macro ns; **3,017-entry command catalog** | **Python**: pyshell + 9 footprint wizards + PCM + JSON-Schema formats + full CLI twin | **SKILL** (`axl*`, actively extended in 26.1) + Tcl; Python `[uncertain]`; AI script generation | **REPL panel driving the live editor** (H2: `place`/catalog ids through the Elm update path — no mutation bypass) + **wasmtime sandboxed plugins** (H1: values cross the boundary, never references) + **MCP tool surface as the agent ABI** (H3: ratcheted floor, grows per phase) | KiCad (developer surface) — Oxide now answers with the *agent-first* developer surface |
| **Team/cloud** | Altium 365 workspace (223 pics) + lifecycle + Vault | Git only (the honest pole) | **OnCloud**: real-time 2-designer co-design, web viewers, 5-device licensing | Git-native + ProjectReleaser stage-gates; cloud PLM = v5.0 | OrCAD/Altium today · Oxide's git story is the right story |
| **AI** | AD Insights (**cloud-only**) 🟡 | none | **Allegro X AI**: generative placement + AI Copper + critical-net routing (**cloud, +add-on in all 4 tiers**); AuraStack agentic AI | **Local, offline** Signal copilot + AiDiff accept-flow + MCP + UTCP | Oxide (only local one) — but OrCAD ships *generative layout*, not a chat |
| **Performance** | stalls on 50+ layer / 100k-pin boards | 1.7 GB RSS on DRC | "runs super fast" (nctnico) but Presto is young | **0.122 s startup · 3.5 ms DRC · 4.8 MB RSS · 10 ms Altium import** (📏) — Phase K gates it: sub-ms DRC p99 (`perf_drc_p99_budget`), <50 MB on a 52-layer board (`perf_rss_50layer_budget`), <100 ms cold startup (`perf_startup_budget`), 81 MB jetson import <1 s (`jetson_81mb_import` bench), cache-line-aligned segment store (`#[repr(align(64))]`) | **Oxide, decisively** |
| **Agent surface** | AD Insights (cloud) | none | AI script-generation video surface | `mcp` + `utcp` + `altium-catalog` CLI ops | **Oxide, unclaimed** |
| **Price/OS** | term license; Windows | **GPL; Win/macOS/Linux** | $639/$1,699/$2,699 per year; **Windows-only** (legacy Linux died after 17.4) | Apache-2.0 + Pro sub; Linux-native | KiCad/Oxide |

> **Evidence sources.** Every per-feature claim in the KiCad column traces
> to `reference/INV-KICAD.md` (source-mirror inventory, pinned at
> `11.0.0-rc1-184-g56535244d7` — KiCad 10 + early-11 development: 422 PCB
> tool actions, the `.kicad_dru` expression DSL, pyshell, PCM v2). The Altium
> column traces to `reference/INV-ALTIUM.md` (3,017 catalog entries /
> 1,202 unique) and the OrCAD column to `reference/INV-ORCAD.md`. Oxide-EDA
> cells trace to `file:line` evidence in `reference/H2H-PLAN.md` phase
> gates (Phases A–E).

---

## 2. UI — brutal frontend design review

*Protocol: zero compliments, zero fluff. Both suites' UIs and Oxide's are audited; findings are Oxide's (the incumbents are the excellence model).*

### 2.1 Visual systems, head to head

| | Altium AD26 | KiCad 10 | OrCAD X Presto | Oxide |
|---|---|---|---|---|
| Evidence | **881 `Pnl_*` + 652 `Dlg_*` screenshot families** (~100+ panels, every op modal) | modest, functional chrome | new Search/Reports/Constraints panels (25.x) | **40 panels** (`panels/mod.rs:163 ALL_PANELS`), few modals |
| Theme discipline | measured palette: menu `#363636`, raised `#484848`, accent `#6283a2` | system themes | HUD color schemes (26.1 customizable) | tokens in `styles.rs`; accent `#E8912D`; **no-unicode-icons rule** |
| Icon system | 114 toolbar PNGs shipped | stock | stock | SVG icons — **except** one unicode straggler (Finding F4) |

### 2.2 Findings

**F1 — CRITICAL (Ship-Blocker): the 3D viewport is a flag, not a surface.**
- **Location:** `crates/oxide-app/src/app/view/mod.rs:655` — `if pcb_canvas.gpu_render && !pcb_canvas.view_mode_3d_mirror.get()`. A grep for `3d_view|render_3d|isometric` across the view layer returns **exactly this one line**.
- **Flaw:** Altium ships two 3D kernels (`A3dEntry` 43,150 fn + `OCC_A3dEntry` 43,802 fn), rigid-flex bend management, 3D MID DRC (`3DMID_DRC1_AD26_1.webp`), and 113 `3D*` screenshot families. OrCAD 26.1 *removed* 3D Canvas for **3DX Canvas** with Manage Bends + IDX V6 + STEP/IGES import + 5-system MCAD co-design. Even KiCad renders 3D **headless from the CLI with design variants** (`pcb render --variant --floor --perspective`). Oxide has a boolean. The "Altium-quality look" claim has no 3D to stand on, and `oxide-cli render` is a TODO string (`KICAD-REVERSE.md` §1).
- **Fix:** wgpu 3D viewport panel consuming `reference/sculta/` (pure-Rust 3D kernel already on disk: manifold booleans, STEP AP214 in/out, zero-GPU renderer, 1.7 MB binary) for the CLI path and the wgpu pipeline for the interactive one. Phase P1 in `PLAN.md` already budgets it — ship it before any new panel.

**F2 — HIGH: no focus-visible styling anywhere in the view layer.**
- **Location:** grep `focus_released|keyboard_focus|focus_visible` across `crates/oxide-app/src/app/view/` → **0 hits**.
- **Flaw:** WCAG 2.2 AA requires *visible* focus that is not obscured. Oxide's keyboard-first UX (`UX_REFERENCE_ALTIUM.md` §1.3) makes focus the primary navigation surface, and the default iced focus ring on dark chrome (`#363636`-class surfaces) is the classic "invisible focus" failure. Altium's Properties panel is F11-reachable by design; if the ring doesn't show, keyboard users can't see *where* F11 will act.
- **Fix:** explicit `focus_visible` token in `styles.rs` (2px accent `#E8912D` ring, ≥3:1 contrast on both chrome tones) applied via iced's `focusable` styling; gate with a widget-tree test that asserts the ring renders on every focusable.

**F3 — HIGH: no empty/loading state surfaces.**
- **Location:** grep `empty_state|welcome|loading|spinner` across `crates/oxide-app/src/app/view/` → **0 hits** (welcome screen is specified at `UX_REFERENCE_ALTIUM.md` §2.3 but not implemented in the view layer).
- **Flaw:** cold start shows chrome over an empty canvas with no guidance — the cognitive-load failure mode the frontend audit flags every time. Altium fills the void with Workspace Manager panels (486 commands!) and first-run structure; OrCAD with OnCloud item browsers; KiCad with 18 demo boards one click away. Oxide has the first-run *tour* (`first_run_tour.rs`) but not the *empty state* it should hand off to.
- **Fix:** per-dock empty-state components (Projects: "open/create a design" + recent files; Canvas: the tour's landing target; Messages: "no violations yet" with the DRC-latency brag). Commit them as snapshot goldens — the pixel gate already exists.

**F4 — MEDIUM: one unicode icon among an SVG system.**
- **Location:** `crates/oxide-app/src/app/view/overlays/bars.rs:795` — `let check = if is_open(kind) { "\u{2713}" } else { "" };` (the Panels menu's open-marker).
- **Flaw:** the DESIGN.md rule is "emojis in microcopy only; consistent icon system." A `\u{2713}` text glyph in a menu of SVG icons is the exact inconsistency the rule exists to prevent — and at 11px it's the smallest, least-crisp mark in the UI.
- **Fix:** an `Icon::Check` SVG variant at 12px in the icon system, or drop the mark and rely on the dock's own open-state (the information is already visible behind the menu).

**F5 — MEDIUM: panel density is 40 vs Altium's ~100+, and the missing long tail is the *wrong* 60.**
- **Location:** `panels/mod.rs:163` (40 `PanelKind`s) vs `INV-ALTIUM.md` §12.2 (468 `Pnl` families; two-token census: `Pnl_Properties` 102, `Pnl_DesignReuse` 36, `Pnl_SimulationDashboard` 29, `ActiveBOM_Pnl` 20, `Pnl_MPS` 23).
- **Flaw:** density alone isn't the point — but Altium's long tail is *workflow-shaped*: Design Reuse panels (36 pics) for snippet management, Simulation Dashboard (29) for sim UX, Board Health Check (`Pnl_Properties_Board_HCM_RunCheck_AD24_2`) inside Properties, ActiveBOM health icons (53). Oxide ships the structural panels and lacks the *verdict* panels (BOM health, board insight, reuse).
- **Fix:** prioritize by workflow frequency, not count: ActiveBOM-style health icons in the BOM preview (adapters already exist), a Board Health Check section in Properties (the engine — ERC/DRC — already runs live), Snippets/Design-Reuse panel last.

**PASS (recorded, not praised): search placeholder.** `chrome.rs` renders `"Search files, symbols, commands…"` — a real, product-shaped placeholder, not AI-slop "Search…". The typewrite test (`keyboard_mouse_test.rs`) proves it filters commands through the runtime. This is the audit's one zero-fluff pass.

---

## 3. UX — interaction model head to head

### 3.1 The muscle-memory trinity (all three incumbents agree; Oxide must too)

| Interaction | Altium | KiCad | OrCAD | Oxide |
|---|---|---|---|---|
| Right-click-drag = pan; right-click-no-drag (4px threshold) = context menu | ✅ (`UX_REFERENCE_ALTIUM.md` §3/§3.1) | ✅ | ✅ | ✅ spec'd §3 — verify in widget-tree test |
| Box-select direction matters (enclosing green-solid vs crossing blue-dashed) | ✅ | ✅ | ✅ | ✅ spec'd §3.1 |
| Single-key placement chords (W/B/T/L/P, Space, X/Y, G) | ✅ 583 Shortcut1 entries | ✅ | ✅ | ✅ `route_key` tested (`keyboard_mouse_test.rs`) |
| Zoom centers on cursor | ✅ | ✅ | ✅ | ✅ spec'd §3.1 |
| Escape leaves any mode (no mode traps) | ✅ | ✅ | ✅ | ✅ proven by `route_key_escape_is_claimed_by_the_overlay_consumer` |

**The chord test is real:** `route_key_altium_chord_p_w_resolves_place_wire` drives `P W` through the live dispatcher and lands the Wire tool. That is Altium's exact chord, tested headlessly. Nobody else tests *their own* muscle memory; Oxide does. Protect it.

### 3.2 Where the incumbents' UX leads

| UX asset | Suite | Evidence | Oxide status |
|---|---|---|---|
| **ActiveBar** — context tool bar over the canvas replacing mode dialogs | Altium | 18 `ActiveBar_*` pics; `ActiveBar_InteractiveRouting2.webp` (215×55 strip) | ✅ **built** — `app/command/active_bar.rs`: context toolbar with the Filter dropdown (`ActiveBarMenu::Filter`) + placement presets; the routing HUD (`routing_hud_overlay.rs`) ships beside it |
| **HUD rule-adherence meter** — color-coded real-time constraint feedback, customizable colors (26.1) | OrCAD | `[7][8]` INV-ORCAD §4.2 | ✅ **built (Phase C4)** — `HudColorScheme` (DarkOxide/LightContrast/HighContrast/ColorblindSafe) on `RoutingHudState.scheme`, persisted; headless `HudPalette` byte-matches the pre-C4 dna colors |
| **Cursor customization** — Cross/InfiniteCross/Octal styles, persisted | OrCAD 26.1 | `[8]` | ✅ **built (Phase C5)** — `CursorStyle`/`CursorColor`/`CursorAngle` in `render_config.rs` + `cursor_half_arms()`; persisted through the prefs draft rule |
| **Pin renumbering** — Sequential/Array/Radial/Sequential-Pick, JEDEC/alpha formats | OrCAD 26.1 (Pro+) | `[8]` | **partial parity** — `NumberingSchemeKindUi` (Linear / BGA row-col / Explicit) in `panels/footprint_context.rs:341`; OrCAD's Radial + Sequential-Pick patterns and JEDEC/alpha format split are not evidenced |
| **P2PSS/P2PMS measurement** — point-to-point single/multi-segment, retained measurements, HUD | OrCAD 26.1 | `[8]` | ✅ **built (Phase C11)** — Ctrl+M cycles off→P2PSS→P2PMS→off; `measure_p2p_test.rs` gates it (P2PMS = chained sum, docs corrected in Phase G) |
| **Last-visibility recall** + **Page Up/Down layer cycling** | OrCAD 26.1 | `[8]` | ✅ **built (Phase C6)** — Shift+PageUp/Down cycle, Ctrl+Shift+PageUp recalls; ratchet 200→203 |
| **Find Similar Objects** (Shift+F) + **selection memory** (Ctrl+1..8/Alt+1..8) | Altium | `UX_REFERENCE_ALTIUM.md` §4.4/§4.6 | ✅ **built (Phase J4)** — `oxide-types/src/find_similar.rs` engine (5 tests) + handlers + context-menu row; `find_similar_memory_test.rs` drives real Shift+F/Ctrl+1/Alt+1 strokes |
| **Cross-probing, keep-synchronized, net highlight, Cross Select Mode** | Altium | sch-pcb docs (`cross-probing-selecting.md`, `keeping-synchronized.md`, `using-net-highlight-color.md`) | ✅ **built (J5)** — cross-probe pre-existing (`handle_cross_probe`); keep-sync = forward ECO `Design » Update PCB from Schematic` (`keep_sync_eco_test.rs`, 5 tests; reverse comparator = documented gap); net highlight (backtick/`~`/Tab) + `Alt+Click` related-objects + Ctrl+Shift+X Cross Select Mode mirroring (`net_highlight_cross_select_test.rs`, 11 tests) |
| **pyshell — a Python REPL into the *running* editor** | KiCad | `KICAD-REVERSE.md` §2 | ✅ **built (Phase H2)** — `panels/repl.rs`: `place` edits + every catalog command id dispatch through the same Elm update path the keybindings use; judge test drives a real edit (`repl_panel_test.rs`) |
| **First-run tour + in-app docs modals** | **Oxide** | `first_run_tour.rs`, `altium_catalog_modal.rs`, `keyboard_shortcuts_modal.rs`, `passive_calculator_modal.rs` | ✅ **Oxide wins this row** — no incumbent ships an in-app chord-reference modal + tour that a headless test drives |

### 3.3 UX findings

**F6 — HIGH: 191 commands is 16% muscle-memory coverage, and the gap is *known*.**
- **Location:** `crates/oxide-app/tests/golden/commands.json` (191 entries, verified) vs `data/altium_ui_catalog.json` (1,202 unique / 3,017 entries).
- **Flaw:** an Altium engineer sits down in Oxide and *stops* — the `UX_REFERENCE_ALTIUM.md` §1.1 promise ("begin working without reading a manual") fails at the command level. Altium documents shortcuts for **10 editors** (`shortcut-keys/`, 10 files); Oxide has one keyboard-shortcuts modal.
- **Fix:** catalog-driven command palette is half-built (chrome search filters commands — proven by test). The missing half: per-editor shortcut docs shipped *in-app* (the modal exists — fill it from the catalog) and raising the golden surface command-by-command along the top Altium families (`PCB:AlignComponents` 58, `PCB:Zoom` 41, `PCB:Select` 40, `Sch:PlaceIEEESymbol` 35).

**F7 — MEDIUM (Bach): OrCAD's practitioner evidence contradicts its tier matrix.**
- **Location:** `INV-ORCAD.md` §4.1 — passedpawn (Dec 2025): *"Don't use the Presto layout tool… missing some really obvious features… learn Allegro"*; a 6-person IoT team spent 2 months on OrCAD X and **chose KiCad** ("frustrating & slow", Windows-only); nctnico: "a step up compared to Altium… runs super fast."
- **Flaw:** the 25.1.5 *seamless Presto⇄Expert switch* is the tell — a modern UI that needs an escape hatch to the legacy environment is a UI mid-build. Cadence's own matrix gates real-time co-design behind Pro+, AI behind add-on in *all four* tiers, and IDA overlays behind add-ons. The "platform" is a pricing structure.
- **Why it matters for Oxide:** don't copy the Presto surface as "OrCAD's best" without this grade — the best-of-OrCAD column in §1 is deliberately built from the *engine* (Constraint Manager, PSpice, Sigrity) that both environments share, not from Presto's UX claims.

---

## 4. Features · micro-features · options · items · capabilities

### 4.1 Micro-features — the daily-use things, best of each

| Suite | Micro-features worth stealing |
|---|---|
| **Altium** | right-click-pan w/ 4px threshold · box-select direction colors · F11 Properties visible by default · single-key chords · Shift+F Find Similar · Ctrl+1..8 selection memory · ActiveBar context toolbar · F5 net color override · QuickNav per object class · cross-probing & keep-synchronized · wire bonding as a first-class rule domain (AD26) |
| **KiCad** | live pyshell REPL · 9 typed footprint wizards (BGA/QFN/QFP/FPC/circular-array/QR…) · `.kicad_dru` expression rules · format `upgrade` as a first-class CLI op · generator-stamped formats (`(generator "pcbnew")`) · 18-board demo corpus incl. an 81 MB jetson board · JSON-Schema-validated files · 5+ script-shaped BOM variants |
| **OrCAD** | HUD color-coded rule meter (customizable) · cursor styles · pin renumbering (4 patterns × 3 formats) · P2PSS/P2PMS measurement · Last-visibility recall · Page Up/Down layer cycling · pin copy/paste in footprint editor · Search-panel property editing + batch multi-object edit · `RETAIN_NET_ON_CLINES` · Manage Bends (IDX V6) · scribble routing · via structures for HDI |
| **Oxide** | **first-run tour driven by a headless test** · in-app chord-reference modal · `altium-catalog` search/audit of the 3,004-command `.rcs` catalog from the CLI · AiDiff accept-flow (AI suggestions land as reviewable diffs, not magic) · routing HUD overlay · git-native libraries with per-library history · 4 distributor adapters (DigiKey/Mouser/LCSC/JLCPCB) · passive calculator modal |

### 4.2 Options — the preferences surface

| | Evidence | Shape |
|---|---|---|
| Altium | **107 `Prefs*` pic families; 12 documented preference sections** (`preferences/`, 12 files); AD26 system sub-pages: Account Management (unified login), Default Locations, Design Insight, File Types, Installation, Check Frequency | deep tree + form; `Prefs_System_AccountManagement_AD26.webp` 920×720 |
| OrCAD | `Setup > Preferences > Display > Cursor` (26.1), `Setup > Preferences > Shortcut`; layer color/stipple defaults per new board | scattered but *task-shaped* (cursor, shortcuts, layer defaults) |
| KiCad | preferences dialog + **per-project `.kicad_prl`** | project-carried settings |
| Oxide | preferences module (`save_at_leaves_original_intact_when_write_fails` test) + panel-layout persistence (`UX_REFERENCE` §2.1) | settings file; **no task-shaped sub-pages yet** |

**Finding F8 — MEDIUM:** Oxide's options surface is a settings file, not a *preferences experience*. Altium's 12 sections and OrCAD's task-shaped pages (cursor, shortcuts) are the model. Fix: a Preferences modal with the 12 Altium sections mapped to Oxide's actual surfaces (editor, canvas themes — 6 exist, panels, units, AI, editions), keyboard-reachable, snapshot-goldened.

### 4.3 Items — the data-model objects each tool carries

| Suite | Signature items |
|---|---|
| Altium | rooms, unions, embedded components, split planes, **bond wires with ball types** (`Pnl_Properties_BondWire_Type_Ball_AD26_2`), teardrops/slivers, blanket/bus entries, IEEE symbols, 3D bodies (extruded/spherical/cylindrical), MID, xSignals |
| KiCad | positional+named layer tables **with user layers**, `(legacy_teardrops no)` board flag, generator-stamped s-expressions, date-versioned formats (`20241229`) |
| OrCAD | **structures** (via + cline stacks for HDI), **modules** (reusable design blocks, 26.1 selection filter), XNETs, **T-points** (topology branch symbols), Mapping Tags, technology files (constraint reuse), materials library, eXML structures |
| Oxide | `OxideLayer` enum (32 copper + technical + mechanical + virtual, `UX_REFERENCE` §7), pad/via template libraries, `.snx*` TOML+TSV (line-diffable, ~5× smaller than JSON), variants (`variants.rs`, unwired) |

**The read:** Altium's items are *physical-design* objects (bond wires, MID, xSignals); OrCAD's are *constraint* objects (structures, T-points, modules); KiCad's are *format* objects (schemas, user layers); **Oxide's are *format* objects too — and that's the win** (diffable, schemaable, git-native). The gap: Oxide has no constraint-object layer yet (F9 below).

### 4.4 Capabilities — end to end

| Capability | Altium | KiCad | OrCAD | Oxide |
|---|---|---|---|---|
| Headless CLI twin | OutJobs (GUI-shaped) | **full twin**: drc/export(16)/render/import/erc/export/fp/sym/jobset | PSpiceEnc, SPECCTRA, downrev how-to | `drc` + `check` + `panel` + `bom` + `outjob` + **`mcp`/`utcp`/`altium-catalog`** |
| Holistic CI gate | ✗ | ✗ | ✗ | **`check` = ERC+DRC+stackup+BOM-drift** — unclaimed |
| Agent protocol | ✗ | ✗ | AI script-generation (video) | **MCP + UTCP servers** — unclaimed |
| Package manager | ✗ (Vault) | **PCM v2** (plugins + content) | ✗ | roadmap |
| Schemas validate files | ✗ | **JSON-Schema** (`api.v1`, `pcm.v2`) | ✗ | roadmap (P8) |

**The read:** Oxide's capability story is the only *agent-native* one. KiCad's is the only *developer-native* one. The two are complementary, and Oxide's `mcp`/`utcp` surface has no incumbent to answer it.

---

## 5. Weighted brutal findings (brutal-honesty contract: min 3; weights CRITICAL=3 · HIGH=2 · MEDIUM=1 · LOW=0.5)

| # | W | Finding | Evidence | Fix (phase) |
|---|---|---|---|---|
| 1 | **3** | **3D is a flag, not a surface** — one grep hit gates GPU render; the three incumbents all have real 3D (Altium: 87k-function OCC kernels + MID; OrCAD: 3DX Canvas + MCAD co-design; KiCad: headless `pcb render --variant`) | `app/view/mod.rs:655`; `INV-ALTIUM.md` §4/§13; `INV-ORCAD.md` §4.5; `KICAD-REVERSE.md` §1 | wgpu 3D viewport on `sculta` kernel + `oxide-cli render` parity incl. `--variant` (P1) |
| 2 | **3** | **Command surface = 16% muscle memory** (191 vs 1,202 unique) — the UX contract in `UX_REFERENCE_ALTIUM.md` §1.1 fails at command level | `golden/commands.json`; `altium_ui_catalog.json`; `REVIEW.md` HIGH-1 | catalog-driven palette completion + per-editor in-app shortcut docs (top families first: AlignComponents 58, Zoom 41, Select 40) |
| 3 | **3** | **Import fidelity lies in the published benchmark** — fix shipped (Phase 0 `25a97c97e`) but `benchmark_results.json` still says "0 vias, 0 zones" | `REVIEW.md` §1; benchmark file | regenerate benchmarks after vias/zones; CI-assert non-zero on the spine boards |
| 4 | **2** | **Rules are config, not an expression DSL** — KiCad's `.kicad_dru` (layer-scoped, net-class-glob conditions, impedance-derived) wins rules muscle memory; OrCAD's Constraint Manager object model wins constraint depth; Oxide has TOML + a 3-test ERC DSL | `KICAD-REVERSE.md` §3; `INV-ORCAD.md` §5; `oxide-erc-dsl` | condition/expression rules + net-class scoping in `oxide-erc-dsl` (P4); constraint-object layer after |
| 5 | **2** | **No focus-visible styling** in the view layer (0 grep hits) on a keyboard-first UI | grep `focus_released\|keyboard_focus\|focus_visible` → 0 | focus-ring token + widget-tree test (frontend F2) |
| 6 | **2** | **No empty/loading states** — cold start is chrome over void while all three incumbents fill it (workspace panels / demos / OnCloud browsers) | grep `empty_state\|welcome\|loading` → 0; `UX_REFERENCE` §2.3 | per-dock empty-state components, snapshot-goldened (frontend F3) |
| 7 | **2** | **Simulation engine without a surface** — MNA + cosim + QEMU MCU exist; the UI doesn't (Altium: Simulation Dashboard 29 pics + waveform/S-param/thermal panels; OrCAD: on-canvas Sigrity overlays) | `REVIEW.md` row "Simulation"; `INV-ORCAD.md` §6 | waveform/probe panel + PSpice-deck export cross-check (P3) |
| 8 | **2** | **Tuning workflow UI missing** — Altium length-tuning (72 pics), OrCAD accordion/trombone/sawtooth + phase tuning, KiCad tuners; Oxide routes but doesn't tune | `INV-ALTIUM.md` §4; `INV-ORCAD.md` §4.2 | length-tuning + diff-pair phase UI on the router (P2) |
| 9 | **1** | **Unicode ✓ among SVG icons** (`bars.rs:795`) breaks the icon-system rule | frontend F4 | SVG `Icon::Check` or drop the mark |
| 10 | **1** | **Preferences are a settings file, not a task-shaped experience** (Altium 12 sections/107 pic families; OrCAD cursor/shortcut pages) | frontend F8 | Preferences modal, 12-section map, goldened |
| 11 | **1** | **OrCAD's best is its engine, not its UX** — Presto practitioners say "missing obvious features"; the 25.1.5 escape hatch proves it | `INV-ORCAD.md` §4.1 [9] | grade OrCAD rows by engine (Constraint Manager/PSpice/Sigrity), not Presto claims (done in §1) |
| 12 | **0.5** | **OrCAD is Windows-only** (legacy Linux PCB Editor died after 17.4) while Oxide is Linux-native — a real, unmarketed differentiator | `INV-ORCAD.md` §4.1 [web-blog] | say it in the README; it's a selling point for the fleet/CI crowd |

**Total: 21.5 weighted.** Three CRITICALs, all build-out, none architectural — which is the good news.

---

## 6. Prioritized fix list

1. **3D viewport + `oxide-cli render`** (F1) — the ship-blocker; `sculta` is on disk, wgpu path exists.
2. **Import-fidelity benchmark regeneration** (F3) — one command + one CI assert; the published surface must stop lying.
3. **Command-surface ratchet** (F2) — +100 catalog commands per release along the top Altium families; the golden file *is* the ratchet.
4. **Focus-visible + empty states** (F5, F6) — frontend CRITICAL/HIGH; both are small and both are snapshot-gateable today.
5. **Tuning UI + expression rules** (F8, F4) — the two routing muscle-memory wins (P2/P4).
6. **Simulation surface** (F7) — waveform panel; the engine is already better-architected than ngSpice.
7. **Preferences modal + icon straggler** (F10, F9) — polish pass.

---

## 7. Final verdicts

- **Best of Altium:** the professional workflow *depth* — harness editor, Draftsman, CAMTASTIC, ActiveBOM supply chain, wire bonding, and an 87k-function 3D kernel. Plus the muscle-memory standard everyone else is measured against (and Oxide deliberately signs up to).
- **Best of KiCad:** the *developer surface* — live pyshell, typed footprint wizards, PCM package manager, schema-validated formats, a complete headless CLI twin, an 18-board demo corpus, and the freedom pole. It is the incumbent Oxide must beat on its own open terms.
- **Best of OrCAD X:** the *constraint object model* (Constraint Manager, shared schematic↔layout, Topology Workbench) and *simulation depth* (PSpice 35k models + on-canvas Sigrity) — plus supply-chain data (LiveBOM 1.6B parts, Ultra Librarian 18M models). But Presto the *UX* is mid-build, AI is an add-on in every tier, and the desktop is Windows-only.
- **Oxide-EDA:** wins the system qualities outright (speed, footprint, format, git-native, local AI, agent CLIs, test discipline) and loses the surface build-outs (commands, 3D, tuning UI, import fidelity, panel long tail). **The architecture is right; the last mile is unbuilt.** Every CRITICAL finding above has a fix that fits an existing phase — that is what separates a build-out loss from an architecture loss, and Oxide has none of the latter.