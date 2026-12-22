# Oxide-EDA → Surpass AD26: The Reference Plan

> **Status:** Active master plan, 2026-12-15. Supersedes `docs/altium-port-plan.md`
> (kept as historical evidence inventory). Companion to `reference/REVIEW.md`.
> **Thesis:** Oxide already wins on speed, footprint, format, AI, and test discipline
> (measured). It loses on *surfaces* — 3D, pours, simulation UI, harness, multi-board,
> plugins, command coverage — and on *import fidelity* (0 vias, 0 zones). Every loss is
> a build-out loss, not an architecture loss. This plan converts each loss into a phase
> with evidence, steps, and a proof bar.

---

## 0. First Principles — what "better than KiCad, especially Altium 26" means

Three truths taken from the reference assets themselves:

1. **Altium's moat is surface, not engine.** 6,817 reference images: 458 panels, 356
   dialogs, 216 harness, 187 Draftsman, 88 PDN, 75 simulation pages. The engine is
   beatable (Oxide's DRC is 400× faster); the *interaction surface* is what users feel.
   → Every phase below ships a **user-visible surface**, never just an engine.
2. **The evidence is already on disk.** `reference/altium_linux/` decompiled the AD26
   kernels (rtree ✅ ported, unigraph ✅, PCTF tristrip ✅, `.rcs` catalog ✅ parsed).
   Still-exported-but-unported: `AltiumMS.exe`, `X2.EXE` (OOM'd), **sdi/sdit TIN 3D**,
   **ArcPour/GPUPourLib** (pours), **IntGeometryEntry** (interactive placement),
   **OCC_A3dEntry + c3d_routing**. Perfect-clone method: *observe → specify → rebuild →
   verify*, one kernel at a time.
3. **Two siblings already proved parts of the path.** `reference/signex/` ships the PCB
   editor + 3D view on the same `.snx*` lineage (pull target). `reference/sculta/` is a
   pure-Rust 3D kernel (manifold booleans, STEP AP214, zero-GPU renderer, 1.7 MB) —
   the 3D-body/clearance engine without the Blender tax.

**Hard invariants (never violated by any phase):**
- All 5 AGENTS.md gates green at every phase exit (wgpu single-version, check, fmt,
  `clippy -D warnings`, GUI tests).
- No user-visible control is inert ("coming soon" strings die in the phase that owns them).
- Every parity claim traces to a reference doc/pic/decompiled behavior — *never invented*.
- Offline-first: nothing phases in a cloud dependency.

**Proof-bar style (be-delusional):** each phase states an extreme target, the invariant
that stops the target from being met by cheating, and the measurement that proves it —
including the *honest floor* (if a wall is real, evidence of the wall ships with the phase).

---

## 0b. Rebuild from first principles (this plan, challenged)

The 9-phase plan above is itself a local minimum. Three first-principles challenges to it:

### Challenge 1 — Feature-first sequencing is wrong; the spine goes vertical.
Nine horizontal phases mean a user sees no complete board until Phase 8. The rebuild:
**one vertical spine** — the *titan SBC 12-layer bench board* (already in
`tests/playwright_gui_suite/`) must traverse **every** stage end-to-end from Phase 0
onward: capture → ECO → route → pour → simulate → PDN → 3D-check → BOM → release →
firmware-boot. Each phase *widens the spine* (adds a stage the spine must now pass),
never adds a feature beside it. A phase is done when the spine passes it in the e2e
test — not when its feature list is exhausted. Consequence: Phase 3's simulation UI
ships a probe on the spine board; Phase 1's 3D ships the spine board's stackup.

### Challenge 2 — "Beat Altium" is the wrong goal-beyond-the-goal.
Altium's moat is 30 years of GUI muscle memory; matching it is catching a train that
leaves in 2031. The first-principles question: *who is the EDA user in 2026+?* The
corpus answer is hiding in plain sight — AD26's own docs now ship **CodeExplorer,
CallStack, Breakpoints** panels (firmware debugging *inside* the EDA) and a full MCP/
UTCP-ready agent surface. The agent is becoming a first-class user of EDA tools.
Oxide is already 80% agent-native: `CommandRegistry::dispatch` (every action typed),
`oxide-ai` MCP server + UTCP, git-diffable `.snx*` (agents can propose diffs), golden
`commands.json` (typed action schema), `AiDiff` accept-flow (tested). **The goal beyond
the goal: the first EDA whose primary user is an agent, with the GUI as a projection.**
Altium bolts AI on as a copilot; Oxide makes the *command registry the API* and the
copilot just another caller. That is the 10× corner no incumbent can enter without
rewriting their action surface — which they never will.

### Challenge 3 — Parity is measured in commands, not features.
"Feature parity" is fuzzy (what counts as a feature?). The measurable axis is the
**command surface**: 191 golden commands vs AD26's 1,202 unique. Every phase below
therefore carries a command-count ratchet, and the external judge (be-ambitious) is:
(a) re-run `REVIEW.md` → weighted findings **20.5 → 0**; (b) a scripted
*"Altium power-user day"* e2e test — place → route → pour → DRC → ECO → CAM, keyboard
only, on the spine board, zero mouse. If both pass, Oxide beats Altium 26 *for its own
era* regardless of panel counts.

---

## 0c. Perfect-clone loop (the contract for every kernel port)

Method proven by `reference/altium_linux/` (two parity bugs caught by ctest before
shipping). Every kernel/behavior port obeys the same four steps — no exceptions:

| Step | Artifact | Rule |
|---|---|---|
| **1. Observe** | Ghidra 12.2 headless export → `evidence/` | Decompile first; never guess from docs alone |
| **2. Specify** | `BEHAVIOR_SPEC.md` entry | Observable behavior only (entry caps, switch tables, predicates), traced to function addresses |
| **3. Rebuild** | Fresh Rust impl — *not* a translation | Behavior parity, idiomatic ownership; no C++ scars carried over |
| **4. Verify** | `ctest`/`cargo test` parity checks | Counts, areas, mode-switch tables asserted exactly; regression note committed with each fix |

**Two evidence sources, one loop:** AD26 is a *closed* target (Ghidra decompilation,
`reference/altium_linux/`). KiCad 10.0.9 is an *open* target — its installed artifact
**is** the behavior spec: CLI surface, `scripting/` plugin contract, `schemas/`,
`.kicad_dru` DSL, and the 18-board demo corpus, all catalogued in
**`reference/KICAD-REVERSE.md`**. KiCad parity work skips Observe and starts at Specify.

**Kernel ledger (status as of 2026-12-15):**

| AD26 kernel | Role | Observe | Specify | Rebuild | Verify | Phase |
|---|---|---|---|---|---|---|
| `rtree.dll` (387 fn) | R*-tree spatial index | ✅ | ✅ | ✅ | ✅ ctest parity | done |
| `unigraph.dll` (661 fn) | net/graph registration | ✅ | ✅ | ✅ | ✅ mode-switch exact | done |
| `PCTF.dll` (258 fn) | polygon → tristrip tessellation | ✅ | ✅ | ✅ | ✅ area parity | done |
| `.rcs` catalog (34 files) | 3,017 commands / 1,202 unique | ✅ | ✅ | ✅ catalog parsed | ✅ count==3017 | Phase 4 |
| `sdi/sdit` TIN | 3D surface kernels | ✅ exported | ⬜ | ⬜ | ⬜ | **Phase 1** |
| `ArcPour`/`GPUPourLib` | polygon pours | ✅ exported | ⬜ | ⬜ | ⬜ | **Phase 2** |
| `IntGeometryEntry` | interactive placement | ✅ exported | ⬜ | ⬜ | ⬜ | **Phase 2** |
| `OCC_A3dEntry` + `c3d_routing` | 3D routing/B-Rep | ✅ exported | ⬜ | ⬜ | ⬜ | Phase 1–2 |
| `AltiumMS.exe` / `X2.EXE` | shell + main editor | 🔴 OOM'd | ⬜ | ⬜ | ⬜ | Phase 4 (raise `-Xmx`) |

**Honest-floor rule:** a phase whose kernel is only at *Observe* ships the Ghidra
evidence export alongside its wall — proof, not excuses.

---

## Phase 0 — Truth Sprint (target: 1 week; gate: "every README claim is true or deleted")

The cheapest phase and the most neglected. From `REVIEW.md` findings:

| # | Step | Evidence | Done when |
|---|---|---|---|
| 0.1 | Green the red gates: fix `oxide-renderer` `type_complexity` clippy error + `oxide-ai/altium_catalog.rs` fmt diff | AGENTS.md §2 | all 5 commands exit 0 on trunk |
| 0.2 | Fix `refernces/` path typo | `altium_catalog.rs:74` | grep `refernces` = 0 hits |
| 0.3 | **Importer: vias + zones.** Parse via records + zone/polygon records from real `.PcbDoc` | `benchmark_results.json` "0 vias, 0 zones"; `altium_linux` record semantics | bench board imports with vias > 0, zones > 0; parity test vs native count |
| 0.4 | Reconcile version axis: README badge vs CHANGELOG (0.15.0) vs ROADMAP (v0.16.0) | ROADMAP.md §2 ("this broke once before") | one owner (`docs/ROADMAP.md`), badge generated from it |
| 0.5 | README honesty pass: "plugin system" and "simulation" bullets marked with their real phase, or shipped minimal | REVIEW CRITICAL-3 | no bullet precedes its crate |
| 0.6 | Extend zero-stub test beyond `menu_bar/`: assert no `"coming soon"` string reachable from any Active Bar | `test_widget_tree_menus_and_zero_stubs` | test covers `oxide-widgets/src/active_bar/dropdown.rs:88` + footprint/symbol active bars |
| 0.7 | Adopt KiCad's demo corpus as import/scale benches: `jetson-agx-thor-baseboard` (81 MB, 3,269 vias, 604 zones) + `complex_hierarchy` (168 zones) | `KICAD-REVERSE.md` §4 | Oxide imports both with record-count parity vs `kicad-cli` |
| 0.8 | Version-stamp `.snx*` files (version + generator, KiCad-style `(version 20241229)` provenance) + migration ops | `KICAD-REVERSE.md` §5 | format envelope carries version; `oxide-cli upgrade`-class migration exists or is flagged |

**Proof bar:** `cargo clippy -- -D warnings` green + importer bench shows non-zero vias/
zones + zero inert controls in widget-tree walk. **Honest floor:** if a `.PcbDoc` via
record needs the un-decompiled `AltiumMS.exe` semantics, export the Ghidra evidence first
(1 Ghidra session) rather than guessing.

---

## Phase 1 — 3D Viewer (target: kill the TODO string; gate = v2.0)

> **Progress 2026-12-16:** 1.1 ✅ (stackup extrusion, `board_mesh.rs`, 7 tests) ·
> 1.2 ✅ (wgpu `MeshPipeline` + `mesh.wgsl`, 2 tests) · 1.6 ✅ (`oxide-cli render`,
> KiCad parity subset, 4 tests; first render: titan SBC 67k verts / 35.6k tris).
> 1.3 **pre-existed**: the PCB editor's interactive 3D viewport ('3' hotkey,
> `pcb_canvas.rs`) ships substrate + both copper layers + pads + vias + real-time
> TriangleBvh clearance with GLB staging; the `PcbSnapshot.layers` enabler landed
> for stackup-aware Z. What was missing was the *footprint*-side preview (TODO
> string — now honestly labeled) and a headless full-stackup mesh path (now
> shipped). Remaining: 1.4 rigid-flex in-view · 1.5 MID.

> **Delusional target:** full AD26 3D surface — board stackup, component bodies, MID,
> rigid-flex bend, 3D clearance check — with **zero** scene-graph tax: sculta-class
> footprint (≤ 5 MB renderer, ≤ 30 ms first frame on a 12-layer board).
> **Invariant:** 3D never blocks the 2D editors; it is a view, not a mode.

**Evidence:** `altium_linux/IMPLEMENTATION_PLAN.md` (sdi/sdit TIN kernels exported, port
pending); `3DLayout_PickAndPlaceEx_AD23_10.webp`, `3D-MID_*`, `3Dmovie.gif` pics;
`signex` board 3D view (same lineage); `sculta` kernel (STEP AP214 in/out, booleans,
zero-GPU studio render); **KiCad 10's `pcb render`** (`KICAD-REVERSE.md` §1) — headless
3D from the CLI with `--variant`, `--use-board-stackup-colors`, `--floor`
shadows/post-processing, `--perspective`, and light-rig colors. KiCad renders 3D
command-line; Oxide renders a TODO string. Parity is the floor, not the target.

**Steps:**
1. **1.1 Kernel:** vendor sculta's polyhedral kernel approach into `oxide-3d-model-importer`
   (already imports STEP/WRL/GLTF/GLB — 3,447 LOC, 62 tests). Add extrusion of stackup +
   pads/silk/courtyard from `oxide-bake` output. *No new crate; extend existing.*
2. **1.2 Render:** wgpu 3D pipeline in `oxide-gfx` (instanced already proven for 2D;
   `RENDERING_RULES.md` governs). Replace `preview3d.rs:232` placeholder text with the
   pipeline. `ThreeD` keymap group already exists — wire it.
3. **1.3 Board 3D view:** stackup-aware extrusion, component bodies from libraries,
   3D clearance check (GJK/EPA already in `oxide-physics` — 3,903 LOC of real math,
   unused by any view).
4. **1.4 Rigid-flex kinematics:** bend radii, stiffeners, folded-enclosure clearance
   (master roadmap Phase 3 claim; `oxide-physics` already has rigid-flex kinematics).
5. **1.5 MID:** conductive-substrate pours on 3D surfaces (evidence: `3DMID_*` pics).
6. **1.6 Headless render parity:** `oxide-cli render` mirroring KiCad's `pcb render`
   surface — `--variant`, `--use-board-stackup-colors`, `--floor`, `--perspective`,
   quality tiers — then exceed: interactive wgpu 3D, MID, rigid-flex (KiCad has none).

**Proof bar:** screenshot regression vs `3DLayout_PickAndPlaceEx_AD23_10.webp` (layout +
rotation vectors readable); `oxide-cli render --variant X` produces a PNG for the spine
board's variant (KiCad-parity check); 3D clearance finds a planted 0.4 mm violation in
CI; first frame < 30 ms on the 12-layer titan SBC bench board. **Honest floor:** if
sdi/sdit TIN parity needs `X2.EXE` decompilation, run the Ghidra session that OOM'd last
time with `-Xmx` raised — evidence before pixels.

---

## Phase 2 — Full Board Editing: Zones, Pours, Stitching (gate = v2.1/v2.2 "PCB editor")

> **Target:** open a real 30-layer `.PcbDoc`, edit zones, re-pour on edit, stitch, and
> round-trip — the exact board that currently imports as "0 vias, 0 zones".
> **Invariant:** re-pour is incremental (dirty-region), never full-board.

**Evidence:** `ArcPour/GPUPourLib` (exported, unported); **PCTF tristrip tessellation
already ported with ctest parity** (`reference/altium_linux/PARITY.md`) — the hardest
math in pours is *done*; `analyzing-pcb/` + `pcb/` doc trees; `3DMID_DRC1-3_AD26` pics.

**Steps:**
1. **2.1 Zone/pour engine:** port ArcPour behavior spec (decompile session #1); use the
   ported tristrip core for fill; dirty-region invalidation on move/route.
2. **2.2 Pour manager panel:** pour list, reorder, re-pour-all, neck detection feedback
   (plane necking → EM migration warning, master roadmap Phase 4 preview).
3. **2.3 Via stitching + plane pairs:** auto-stitch around board edge and under SMDs.
4. **2.4 Interactive placement parity:** port `IntGeometryEntry` semantics (drag, slide,
   mirror, rotate-with-capture) into `pcb_canvas.rs` gesture layer.
5. **2.5 Round-trip test:** `.PcbDoc` → Oxide → `.PcbDoc` fidelity report in CI
   (`verification.rs` already exists in the importer — extend it).

**Proof bar:** the benchmark corpus (oberon8 poly synth, strata FPGA DDR5, titan SBC
12-layer — already in `tests/playwright_gui_suite/`) round-trips with zero record loss;
re-pour after a 1 mm trace move touches < 5% of zone area.

---

## Phase 3 — Simulation Surface: make the engines pressable (gate = v2.5)

> **Target:** a user who has never read a crate name runs transient, AC, DC-op, mixed-
> signal co-sim, PDN impedance, and boots firmware on a virtual MCU — all from panels.
> **Invariant:** every engine crate gains a UI *in the same phase that exposes it*.

**Evidence:** `circuit-simulation/` doc tree (75 `Simulation_*` pics), `PDNanalyzer_*`
(88 pics), `oxide-sim` MNA + PSpice deck gen (3,448 LOC), `oxide-cosim` (797 LOC),
`oxide-mcu` virtual ARM (**6 tests** — thinnest real crate), `oxide-rf` eye diagrams,
`waveform/` panel already exists in `oxide-app/src/panels/`.

**Steps:**
1. **3.1 Probe & waveform UX:** wires/probes on schematic → `oxide-sim` MNA run →
   waveform panel (already exists) gets real traces; PSpice deck export for cross-check.
2. **3.2 Mixed-signal 12-state co-sim panel:** digital/analog boundary visualization.
3. **3.3 MCU console → QEMU firmware-in-the-loop:** `oxide-mcu` grows from 6 tests to a
   tested surface: run production C/Rust firmware against virtual peripherals *before*
   fab (persona promise in PRODUCT.md; currently engine-only).
4. **3.4 PDN Analyzer panel:** DC IR-drop + current-density heatmap on the 3D/2D canvas
   (GPU sparse solver in `oxide-compute` — 1,613 LOC scaffolding gets its first caller).
5. **3.5 RF panel:** PRBS-7 eye diagram from `oxide-rf`, S-parameter plots (Touchstone).

**Proof bar:** GUI test drives probe→run→waveform-nonempty; firmware blinky runs on the
virtual MCU in `real_user_e2e_gui_workflow_test`; PDN heatmap flags a planted 2 A rail
neck. **Honest floor:** if QEMU co-sim needs the un-ported `AltiumMS.exe` harness
semantics, ship SPICE+PDN first (pure engine, no evidence gap) and QEMU behind a flag.

---

## Phase 4 — Muscle-Memory Parity: 191 → 1,202 commands (gate = v3.0 "Pro launch")

> **Target:** an Altium engineer sits down and works *without reading a manual* — the
> sacred rule of `docs/UX_REFERENCE_ALTIUM.md` — measured as command coverage.
> **Invariant:** the ratchet only moves up; catalog-driven dispatch is the only path.

**Evidence:** `.rcs` catalog **already parsed** (`altium_linux`: 3,017 entries / 1,202
unique; `AdvPcb.rcs` = 959 commands; `CommandRegistry::dispatch` already routes menus +
Active Bar + toolbar through it); audit #274 measured 1,239 variants / 301 invocable and
proposed the CI ratchet; `golden/commands.json` = today's 191.

**Steps:**
1. **4.1 Land the ratchet test** (audit #274 §10) in CI: unique command count ≥ golden,
   fails on regression. First golden bump: 191 → measured-truth count.
2. **4.2 Catalog-driven command surface:** mint command ids for the top-300 Altium
   commands by persona frequency (routing, selection, panels, DRC, output first).
3. **4.3 Kill every "coming soon" Active Bar item** in footprint + symbol editors
   (`updates/active_bar.rs:68`, `pads_active_bar.rs:258`, `messages/symbol.rs:49`,
   `dropdown.rs:88`) — each becomes a real action or disappears.
4. **4.4 Panel coverage:** 37 → ~100 panels, prioritized by the `Pnl_*` corpus
   (458 pics): Properties (exists), Objects Selection, PCB List, Snaps, Rules,
   Differential Pair, Length, Signals, etc. Docking + collapse already work.
5. **4.5 Keyboard-first verification:** single-key shortcuts per
   `docs/KEYBOARD_SHORTCUTS.md`; widget-tree test asserts every menu leaf dispatches.
6. **4.6 Rules DSL parity:** `.kicad_dru`-class expression rules — layer-scoped
   `(layer inner)` + net-class-glob conditions `(A.NetClass == '85Ohm-diff*')` +
   impedance-derived constraints — in `oxide-erc-dsl`; KiCad wins rules muscle memory
   today (`KICAD-REVERSE.md` §3).
7. **4.7 Variants end-to-end:** `variants.rs` panel → outjob/render variant plumbing
   (KiCad `pcb render --variant` parity).

**Proof bar:** CI ratchet green; `test_widget_tree_menus_and_zero_stubs` extended to
Active Bars (Phase 0.6) stays green; a scripted "Altium power user" day (place → route →
DRC → ECO → CAM, keyboard only) completes in the e2e test.

---

## Phase 5 — ActiveBOM & Supply Chain (gate = v3.x)

> **Target:** BOM health, alternate MPN compare, lifecycle icons, related BOMs — the
> ActiveBOM panel surface, offline, with the four distributor adapters that already exist.
> **Invariant:** zero cloud calls required; adapters degrade to cached pricing.

**Evidence:** `ActiveBOM_*` pics (53: `BOMHealth_IconTooltip`, `CompareMPN_DifferentMPN`,
`ExploreSuggestedComponent`, `RelatedBOMs_*`, `SupplyChain`); `activebom/` +
`activebom.md` doc trees; adapters exist (DigiKey/Mouser/LCSC/JLCPCB in `oxide-library`);
`oxide-bom` (1,245 LOC, 13 tests) + BOM preview panel already ship.

**Steps:** 5.1 BOM health icons + tooltips (AD26 `Icn_Error/Warning` semantics) ·
5.2 Alternate-MPN compare dialog · 5.3 Related BOMs (design reuse) · 5.4 Lifecycle states
in ProjectReleaser stage-gates · 5.5 Offline price cache + staleness badge.

**Proof bar:** GUI test: plant an EOL part → BOM panel shows health warning + suggested
alternate from adapter fixture; release bundle contains BOM + price snapshot.

---

## Phase 6 — Draftsman Deepening & Output Perfection (gate = v2.x, runs parallel)

**Evidence:** `Draftsman_*` (187 pics) + `draftsman/` doc tree; `oxide-output` already has
the Draftsman pipeline (`.snxdraft`), PDF (bookmarks + theme palette), outjob, panelization.

**Steps:** 6.1 GD&T annotations (master roadmap Phase 3 claim) · 6.2 View tables +
balloons + BOM tables on drawings · 6.3 **PDF Type0 CIDFont** (`oxide-output/src/pdf/mod.rs:18`
— bold/italic currently unrendered; a fabrication doc without bold is a bug) ·
6.4 OutJob templates with stage-gate bundles · 6.5 DXF/DWG/CBR/CDR fidelity pass.

**Proof bar:** production fabrication drawing PDF from the GUI passes a pixel-diff vs a
`Draftsman_*` reference pic; PDF text extracts with correct styles.

---

## Phase 7 — Harness & Multi-Board (gate = v3.x/v4.x)

> **Target:** the two surfaces Altium owns outright and nobody else has: 216 harness pics
> and 56 MBS pics.

**Evidence:** `harness-design/` + `multi-board-design/` doc trees; `Harness_*` + `MBS_*`
pics; `oxide-net` hierarchical scoping already models sheet-level structure.

**Steps:** 7.1 Harness editor (AWG gauges, twisted pairs, coax shielding, crimps, pinout
tables) · 7.2 2D formboard/nail-board flattening + wire cut list · 7.3 Multi-board project
manifest linking child `.snxprj` targets · 7.4 Inter-board net propagation
(`BoardA::J1.TX_P → BoardB::J3.RX_P`) · 7.5 Cross-board probing (click net in A → highlight
in B's 3D).

**Proof bar:** e2e test builds a 2-board system where a diff pair propagates across a
backplane connector and both boards DRC clean.

---

## Phase 8 — Ecosystem: Plugins, Collab, Oxide 365 (gate = v4.x/v5.0)

**Evidence:** README promises a plugin system (CRITICAL-3); `oxide-ai` already speaks MCP +
UTCP; `sculta` proves the MCP-first agent pattern; AD26 Workspace docs describe lifecycle +
re-release semantics that a **local-first** workspace can match without cloud. **KiCad
10.0.9 observed surface** (`KICAD-REVERSE.md` §2): Python plugins via
`pcbnew.FootprintWizardPlugin` (typed `GetValue`/`GenerateParameterList`/
`CheckParameters` contract; 9 shipped wizards), `kicad_pyshell` REPL into the running
editor, **PCM v2** package manager (plugins + content), JSON-Schema-validated formats,
script-shaped BOM outputs. KiCad's ecosystem is human-first (Python, pyshell, PCM);
Oxide's is agent-first (MCP/UTCP/WASM) — that is the differentiation, not a catch-up.

**Steps:** 8.1 Plugin API v0 (WASM components — sculta-style sandbox; mirror
KiCad's `FootprintWizardBase` typed-parameter contract in `footprint_wizard.rs`;
Lua/WASM script hooks into `CommandRegistry::dispatch`) · 8.2 PCM-parity package
registry (plugin + content packages, schema-validated) · 8.3 Local-first Workspace:
released revisions, lifecycle states, re-release-as-new-revision — git-native, zero
cloud · 8.4 Real-time collaboration (CRDT on `.snx*` TSV payloads — the format already
supports line merges) · 8.5 Signal AI offline expansion (already local; add
catalog-index-driven suggestions from the 3,017-command `.rcs` corpus) · 8.6 Ship
`.snx*` JSON Schemas (KiCad validates with `schemas/*.json`; Oxide CI validates PR
payloads against shipped schemas).

**Proof bar:** a third-party WASM plugin adds a panel and a command through
`CommandRegistry::dispatch` in the e2e test; two editors merge a sheet edit without conflict.

---

## Cross-Cutting Track — Design DNA & Pixel Truth (every phase)

1. **Consume the pics corpus as golden targets** (fixes REVIEW MEDIUM-3): the full
   extraction lives in **`reference/DESIGN-DNA.md`** — panel/dialog inventories,
   token mapping, and the `iced_test` pixel-golden workflow (layout-diff ignoring
   color, provenance-named goldens, seeded Properties → Components → Projects →
   PCB Active Bar → DRC → BOM → Preferences).
2. **DESIGN.md token gates** already enforce WCAG AA + no-unicode-icons + 4/8px rhythm —
   extend the pre-ship checklist into a CI lint (no raw hex in components, spacing scale
   only).
3. **Never invent evidence** (perfect-clone rule): every parity test names the doc, pic,
   or decompiled behavior it traces to. `BEHAVIOR_SPEC.md` is the model.

## Alien-Space Bets (flagged, optional — the 10× corners)

Directions that are *cognitively unavailable* to current EDA practice — technically
sound, yet outside every incumbent's detection radar:

### Agent-native EDA (the headline bet — see §0b Challenge 2)
`CommandRegistry::dispatch` as the public API; GUI = projection of the command surface.
Signal AI + MCP + UTCP already exist; the missing piece is publishing the registry as
typed schemas (agents call `place_component {refdes, footprint}` and get a diff back).
Extend the `AiDiff` accept-flow from co-layout proposals to pour, stackup, and rule
proposals — every AI suggestion is a reviewable diff, never a silent mutation.
Altium cannot follow without rewriting 30 years of action wiring.

### Event-sourced board state
Every edit is an append-only event → CRDT collaboration for free, time-travel undo
beyond 100 levels, audit trail for ECO review (`Dlg_EngineeringChangeOrder` parity),
and `.snx*` TSV payloads that merge line-wise in git *and* CRDT-wise live. The format
already supports the merge story; the event log is the missing layer.

### Learned / GPU-native solvers
AD26's field solvers descend from 1980s FEM/MoM. The unavailable move: neural-PDE
surrogates for PDN/thermal prediction (train once, infer in <1 ms on the same GPU that
renders the board — `oxide-compute`'s WGSL backends are the seed), and *differentiable
layout* — gradient-based stackup/routing optimization where clearance and impedance are
differentiable objectives, not post-hoc checks. Counterexample bar: each learned solver
must beat its classical solver on the spine board or ship as flagged-experimental.

### Formal invariant harvesting
Every fixed bug in git history becomes a property test (the 21-file `regression/` suite
is the seed; `PARITY.md`'s two caught bugs are the model). Universal quantifier:
*every* future fix lands with a property test or a documented reason it can't.
"Find all implicit invariants, prove them or find counterexamples" — connectivity
(netlist is a partition invariant), DRC convergence (pour fixpoint), undo symmetry
(undo∘redo = identity at every level).

### WASM-first renderer & kernel-as-crate
`oxide-gfx` compiles to WASM → the same canvas runs in browser, desktop, and agent
screenshot contexts (sculta proves the pattern: 0.8 MB WASM, zero-GPU studio render).
Publish `pcb-geom` (grown per AGENTS.md's rule) as the Rust EDA geometry kernel on
crates.io — nalgebra-for-EDA. Both cost nothing today and open ecosystems tomorrow.

### Hardware-as-Code CI
`oxide-cli` gates (ERC/DRC/impedance/BOM-drift) on every PR — GitHub Actions matrix
in-repo. No incumbent does this natively; it falls out of the git-native format for free.

## Global Verification Bars (checked at every phase exit)

```bash
cargo tree -i wgpu --depth 0                      # single wgpu 27.0.1
cargo check --workspace --all-targets             # exit 0
cargo fmt --check                                 # exit 0
cargo clippy -- -D warnings                       # exit 0  ← red today (REVIEW LOW-2)
cargo test -p oxide-app --test widget_tree_real_user_test \
         --test real_user_e2e_gui_workflow_test   # green + ratchets
```
Plus per-phase: **spine traversal** (the titan SBC board passes the new stage in e2e —
§0b Challenge 1), command ratchet (Phase 4), pixel-diff goldens
(`reference/DESIGN-DNA.md` §6), parity tests tracing to reference evidence (every
phase), and the **external judge** (§0b Challenge 3): re-run `REVIEW.md` → 20.5 → 0
findings + scripted keyboard-only power-user day on the spine board.

## Asset → Phase Map (what we use, from where)

| Reference asset | Feeds |
|---|---|
| `altium_linux/BEHAVIOR_SPEC.md` + `PARITY.md` | Phases 2, 4 (kernel + catalog parity method) |
| `altium_linux/IMPLEMENTATION_PLAN.md` next-steps | Phases 1 (sdi/sdit), 2 (ArcPour, IntGeometryEntry), 8 (AltiumMS) |
| `reference-pics/` 6,817 images | Cross-cutting pixel goldens; per-phase fidelity targets; panel/dialog inventories → `DESIGN-DNA.md` |
| `reference-docs/altium-designer/` doc tree | Behavior specs: Phases 3 (sim), 5 (ActiveBOM), 6 (Draftsman), 7 (harness/MBS) |
| `signex/` sibling edition | Phase 1 (3D view code), Phase 2 (PCB editor surface) — pull targets |
| `sculta/` 3D kernel | Phase 1 (3D bodies, STEP AP214), Phase 8 (WASM plugin sandbox pattern) |
| KiCad 10.0.9 installed artifact (CLI, scripting, schemas, demos) | `KICAD-REVERSE.md` → Phases 0.7/0.8 (corpus, versioning), 1.6 (render parity), 4.6/4.7 (rules DSL, variants), 8.1/8.2/8.6 (plugin contract, PCM, schemas) |
| `benchmark_results.json` | Phase 0.3 (import fidelity), Phase 1 (frame-time floor) |
| `tests/playwright_gui_suite/` bench boards | The **spine board** (titan SBC 12-layer) — every phase traverses it |
| `docs/audit/command-registry-action-surface-*.md` | Phase 4 ratchet test |

---

**Bottom line.** Oxide is 16% of Altium's command surface and 0% of its 3D/pours/harness/
multi-board — on an architecture that is already faster, smaller, diffable, and better
tested than both incumbents. Nine phases, each shipping a surface with a proof bar, turn
the review's eleven findings into the product that beats Altium 26 where it counts:
*speed of thought, fidelity of muscle memory, and truth of every claim.*