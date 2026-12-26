# Oxide-EDA Multi-Year Plan — 2027 → 2029

> **Created:** 2026-12-26 · **Basis:** read-only code review of the five
> reference projects (`docs/REFERENCE_REVIEW_2026-12-25.md`) plus a live
> trunk audit (commit `405da9b`, 2026-12-25).
> **Supersedes:** the 7-item priority list in
> `docs/REFERENCE_REVIEW_2026-12-25.md` §"Improvement plan" and the phase
> sketch in `reference/PLAN.md` (2026-12-15). Those stay as evidence;
> this file owns forward scope.
> **Method:** vertical-slice-first (planning-architecture addendum) — every
> phase ends with a runnable gate; unknowns get timeboxed spikes with a
> recorded adopt/reject decision; heavy cargo steps run one at a time
> (`./scripts/test.sh` reclaims `target/`).

---

## Current-state facts (verified 2026-12-25/26)

These replace the stale figures in `reference/REVIEW.md` and
`reference/H2H-REVIEW.md`.

| Fact | State | Evidence |
|---|---|---|
| Workspace | 40 crates, Rust 2024, MSRV 1.97, acyclic DAG, zero-iced domain crates | `Cargo.toml` |
| Golden commands | **242** (General 106 / Schematic 95 / PCB 37 / 3D 4) | `crates/oxide-app/tests/golden/commands.json` |
| Altium command surface | 1,202 unique / 3,017 entries | `reference/altium_linux/BEHAVIOR_SPEC.md` |
| Dock panels | **38** incl. Waveform, SimulationDashboard, Harness, MultiBoard, BomStudio, Repl, Copilot | `crates/oxide-app/src/panels/mod.rs` `ALL_PANELS` |
| 3D | Main-canvas wgpu 3D viewport **shipped** (hotkey `3`, MeshPipeline, headless snapshot golden); **footprint editor preview still a CPU stub** | `crates/oxide-app/tests/mesh_3d_viewport_test.rs`; `crates/oxide-app/src/library/editor/footprint/preview3d.rs:8` |
| Copper pour | `pour_zone` implemented + tested | `crates/oxide-router/src/copper_pour/mod.rs:132` |
| Length tuning | Diff-pair + coupled meander implemented | `crates/oxide-router/src/diff_pair.rs`, `tuning/coupled_meander.rs` |
| Simulation UI | Waveform panel + Simulation Dashboard exist | `crates/oxide-app/src/panels/waveform/`, `simulation_dashboard.rs` |
| Plugins | wasmtime-sandboxed WASM host exists | `crates/oxide-app/src/plugins.rs` |
| Agent surface | MCP + UTCP in `oxide-ai`; `oxide-cli` protocol subcommands | `crates/oxide-ai/src/{mcp,utcp}.rs` |
| New primitive | `oxide-kernel` COW SoA arena (unreleased, 2026-12-25) | `crates/oxide-kernel/src/lib.rs` |
| KiCad interop | One-way companion tool (`oxide-kicad-import`, GPL-3.0) | `README.md` |
| Reference-pics corpus | 6,708 webp + **6,708 OCR `.md` transcriptions**, 20 categories | `reference/reference-pics/` |
| Focus/empty states | Tests exist now (`focus_visible_test`, `empty_states_test`) — H2H-REVIEW F2/F3 already fixed | `crates/oxide-app/tests/` |

**The honest read:** the Dec-15 reviews described a tool that was 20%
muscle-memory with a 3D TODO string. The tree has moved: 3D shipped,
pours shipped, sim/harness/REPL/plugin surfaces exist. What remains is
*depth* — command coverage (242 vs 1,202), import fidelity, rule DSL,
constraint model, collaboration, cloud — plus finishing three surfaces
that exist but are stubs (footprint 3D, harness entry placement,
MultiBoard linking).

---

# Year 2027 — Foundation & Parity

Goal of the year: an Altium power user can sit down and *finish a real
board* in Oxide without leaving the keyboard, and every published
number traces to a run on today's tree.

---

## Phase 1 — Truth & Ratchet (2027-Q1, no feature work)

**Context.** Every phase gate below is one of the five AGENTS.md
commands. On 2026-12-25 `cargo fmt --check` was red (2 diffs) and the
published benchmarks (`0.122 s`, `3.5 ms`, `10 ms`) predate the
`oxide-kernel` change. A ratchet only works if the baseline is honest.

**Tasks.**
1. `df /` check; `cargo clean` if above 95% (84% on 2026-12-25 — OK,
   but re-check before every heavy run).
2. Fix the 2 `cargo fmt` diffs (`clicked.rs`, `panel_controls/mod.rs`),
   or commit them deliberately if they are mid-refactor artifacts.
3. Run all five gates in order: `cargo tree -i wgpu@27.0.1 --depth 0`
   (must be the only wgpu with parents) → `cargo check --workspace
   --all-targets` → `cargo fmt --check` → `cargo clippy -- -D warnings`
   → the two GUI tests (`widget_tree_real_user_test`,
   `real_user_e2e_gui_workflow_test`).
4. Re-run the benchmark trio (startup, DRC RSS, Altium import) *after*
   `oxide-kernel` lands; write the numbers into `docs/BENCHMARKS.md`
   and delete the old ones from README/REVIEW text.
5. Regenerate the import-fidelity benchmark: assert **non-zero vias and
   zones** on the spine board in CI (the "0 vias, 0 zones" lie is the
   oldest published claim).
6. Add a `scripts/ratchet_check.sh` that diffs golden counts
   (commands, panels, tests) against a committed baseline file and
   fails on *decrease* — the ratchet becomes a script, not a doc.

**Gate.** All five gates green on trunk; `ratchet_check.sh` in CI;
benchmarks re-published with today's numbers.

---

## Phase 2 — Command Surface to 50% Muscle Memory (2027-Q1/Q2)

**Context.** 242 golden commands vs Altium's 1,202 unique. The top
Altium families by command count (`INV-ALTIUM.md`): AlignComponents 58,
Zoom 41, Select 40, PlaceIEC 35. The `.rcs` catalog is already parsed
(`reference/altium_linux`) and `data/altium_ui_catalog.json` is on disk.
Oxide's PCB family is the thinnest (37) — that is where users stall.

**Tasks.**
1. Export the top-10 Altium command families from the catalog into
   `crates/oxide-app/tests/golden/altium_targets.json` (id + category,
   no code).
2. Map each into `CommandRegistry` ids, one family per commit:
   a. PCB:AlignComponents (58) — grid align/distribute batch ops on
      the PCB canvas;
   b. PCB:Zoom (41) — zoom-to-object/net/pin/selection variants;
   c. PCB:Select (40) — select-by-net, select-connected-copper,
      select-same-pad;
   d. PCB:InteractiveRouting (routing HUD chords already exist —
      extend, don't duplicate);
   e. Sch:Place* (component placement chords W/B/T/L/P exist — fill
      gaps: place-net-entry, place-off-sheet-connector).
3. Each new command must be: registered in the command table,
   dispatchable via the palette, reachable from a context menu, and
   covered by one widget-tree test stroke.
4. Bump the golden in `ratchet_check.sh` per family, not per release.
5. In-app shortcut modal (`keyboard_shortcuts_modal.rs` exists) must
   list the new commands sourced from the catalog — no hand-maintained
   label lists.

**Gate.** Golden ≥ 600 commands; every added command has a test stroke;
`clippy -D warnings` green; palette search finds new ids.

---

## Phase 3 — Footprint 3D Pipeline (2027-Q2, vertical slice + spike)

**Context.** The main-canvas 3D viewport shipped (`mesh_3d_viewport_test.rs`
gates it), but the footprint editor's Body-3D pane is still the CPU
isometric stub (`preview3d.rs:8` TODO). Signex upstream and KiCad both
render 3D headless from CLI; Oxide's editor pane is the last mirror.
`reference/sculta/` (pure-Rust, manifold CSG, STEP AP214) is on disk as
the geometry candidate.

**Tasks.**
1. **Spike (timeboxed, 1 week):** can `oxide_gfx::pipeline::mesh::MeshPipeline`
   (already used by the main canvas) render footprint-local geometry?
   Decision recorded: reuse vs. separate path. Do **not** add a second
   wgpu version.
2. Implement the footprint preview on the chosen path: pads as extruded
   boxes, courtyard outline, Body3D mesh from `step_attach.rs` geometry
   (content-hashed STEP files already exist).
3. Replace the stub `view()` in `preview3d.rs`; delete the TODO.
4. `oxide-cli render` gains `--footprint <id>`: headless render of one
   footprint to PNG (KiCad `pcb render` parity subset).
5. Wire the 3D clearance story *start*: footprint Body3D AABB vs.
   neighbour clearance in the PCB 3D view (full Sculta evaluation is
   Phase 16; this is the floor).

**Gate.** `widget_tree_real_user_test` green with a non-empty 3D mesh
(the test already asserts the 3D branch mounts); no "TODO(v2.x)" left in
`preview3d.rs`; headless `--footprint` render produces a PNG in CI.

---

## Phase 4 — Reference-Pics Fidelity Harness (2027-Q2/Q3)

**Context.** `reference/reference-pics/` holds 6,708 AD screenshots,
each with an OCR-transcribed `.md` sidecar — a behavioural spec in text
form (panels, dialogs, ActiveBars, preferences, per edition AD17→AD26).
Nothing consumes it automatically today. `reference-pics/` is also the
pixel-truth target for "Altium-quality look".

**Tasks.**
1. Build `tools/pics_corpus.py`: index every `.webp.md`, extract
   (category, edition tag, panel/dialog kind) into
   `docs/audit/pics_corpus.json` — the machine-readable surface map
   (replaces the manual counts in `REVIEW.md` §4).
2. Pick the 40 highest-frequency panels/dialogs (Properties 102,
   DesignReuse 36, SimulationDashboard 29, ActiveBOM 20, MPS 23 —
   from `H2H-REVIEW.md` F5) and write one pixel-snapshot golden per
   panel via `iced_test`'s deterministic renderer.
3. Where OCR shows a control Oxide lacks (e.g.
   `AutoPinGrouping_AD26_1.webp.md` shows a wiring-list grouping tool),
   file an issue linked to the phase that owns it (Phase 12 harness).
4. Gate the goldens in CI; edition-tag drift (AD21 vs AD26 screenshots)
   is resolved by preferring the newest edition of each panel.
5. Document the corpus in `docs/UI_TEST_AUDIT.md` so the next reviewer
   never hand-counts again.

**Gate.** 40 snapshot goldens in CI; `pics_corpus.json` committed; every
"panel missing" finding has an owning phase.

---

## Phase 5 — Zones & Pours Completion (2027-Q3)

**Context.** `pour_zone` exists (`oxide-router/src/copper_pour/mod.rs`)
with boolean tests, and the PCB canvas draws zones — but the *editing*
loop (re-pour on edit, thermal relief style, island removal, pour
priority) is not evidenced end-to-end. Import fidelity ("0 zones") was
fixed in Phase 1; the editor side is the gap. Altium/KiCad both ship
polygon pours with re-pour-on-edit; this is the v2.1.4 roadmap item.

**Tasks.**
1. Wire re-pour on edit: any committed track/via/pad change marks
   touched zones dirty; debounced re-pour via the Task boundary (no
   lock held across `.await` — `scripts/check_async_rules.sh`).
2. Thermal-relief connection style rule (spoke count/gap) per layer —
   the rule struct already exists (`oxide-rules/src/rules.rs:129`);
   expose it in the Rules wizard.
3. Island removal + sliver detection already in `oxide-rules`
   (`CopperSliverRule`) — connect to pour output and DRC markers.
4. Fill priority (plane before signal pour) and on-demand fill for
   large zones (128-layer ceiling: a 64-layer proof board must fill
   without stalling the UI thread — `spawn_blocking` + bounded channel
   per ASYNC_POLICY.md).
5. Back-annotation/ECO: zone re-pour updates the copper-balance report
   in the Messages panel.
6. Fixture: a 4-layer board with two pours, one thermal-relief violation,
   one sliver — asserted in `real_user_e2e_gui_workflow_test`.

**Gate.** E2E test places a pour, edits a track, re-pours, and DRC
flags the sliver; no `MutexGuard` across await; startup unchanged.

---

## Phase 6 — KiCad 10 Read Path (2027-Q3/Q4, spike first)

**Context.** Kelvin proves a Rust editor can read/write KiCad 10
natively; Oxide's position is deliberately different — GPL-3.0 one-way
companion (`oxide-kicad-import`) keeping the Apache-2.0 workspace
clean. The mirror is now at `11.0.0-rc1` while the review docs describe
installed 10.0.9. The companion must pin *one* version and say which.

**Tasks.**
1. **Spike (timeboxed, 1 week):** pin KiCad version (10.0.9 installed
   artifact vs 11.0.0-rc mirror) and format version (`20241229` s-expr).
   Decision: which version the companion accepts, recorded in the
   companion repo's README. Do not chase the mirror forever.
2. Extend the companion to full `.kicad_sch` (hierarchical sheets,
   netclasses) and `.kicad_pcb` (stackup, zones, vias, teardrops) —
   round-trip fixtures for both.
3. Import report: per-file "what converted / what degraded / what was
   dropped" — honest, not silent.
4. CI: companion runs its own fixture suite; main workspace unaffected
   (separate repo, no compile-time dep).
5. Reverse direction: evaluate (not implement) `.ox*` → `.kicad_pcb`
   export as a companion feature — decision recorded, implementation
   parked for 2028.

**Gate.** Companion round-trips one real `.kicad_sch` and one
`.kicad_pcb` (from KiCad's 18-board corpus) with a non-degrading
report; main workspace gates untouched.

---

## Phase 7 — Simulation Surface Deepening (2027-Q4)

**Context.** Waveform panel + Simulation Dashboard exist and are tested
(`simulation_dashboard_test.rs`), with personas, Monte-Carlo rows, deck
export, and canvas overlays. What is *not* evidenced: probe placement
on the schematic, `.raw` parsing for real runs, and probe↔trace
cross-probe. The engines (`oxide-sim` MNA, `oxide-cosim` 12-state,
`oxide-mcu` QEMU) are stronger than ngSpice's architecture but reach
fewer users.

**Tasks.**
1. Probe placement: click a wire/net on the schematic → add a voltage
   probe; probes persist in the `.snxsch` document (not prefs).
2. `.raw` parser (PSpice/ngspice format) + waveform panel consumption:
   multi-trace, dual cursor, CSV export already sketched in
   `panels/waveform/` — finish the run → parse → plot loop.
3. Probe ↔ trace cross-probe: selecting a waveform highlights the net
   on the schematic and vice versa (same Task-boundary pattern as the
   PCB cross-probe).
4. `oxide-mcu`: wire one virtual-MCU firmware demo into the
   Co-Sim row of the dashboard (the `mcu_firmware_gui_test.rs` test
   already drives a GUI path — extend it to a live demo board).
5. Deck export cross-check judge: exported `.cir` must produce the same
   DC op point as the in-process MNA solve on 3 fixture circuits.

**Gate.** A headless test places probes, runs Transient, plots, and
cross-probes; deck-export judge passes on 3 fixtures.

---

## Phase 8 — Altium Kernel Ports (2027-Q4 → 2028-Q1)

**Context.** `reference/altium_linux/` decompiled AD26 and ported
rtree/unigraph/PCTF with ctest parity. Exported but unported: `sdi/sdit`
TIN 3D kernels, `ArcPour`/`GPUPourLib` (pours), `IntGeometryEntry`
(interactive placement), `OCC_A3dEntry` + `c3d_routing`. The perfect-clone
loop (Observe → Specify → Rebuild → Verify) is the contract. This phase
picks exactly two kernels — the ones the plan's other phases consume.

**Tasks.**
1. `ArcPour`/`GPUPourLib` (11,105 fn): specify observable pour behaviour
   (priority, relief style, island removal) from Ghidra output; rebuild
   in Rust; ctest-parity counts vs. AD26 behaviour spec. Feeds Phase 5.
2. `IntGeometryEntry`: interactive placement predicates (drag-snap,
   align hints); rebuild; verify against the `.rcs` catalogue's
   placement commands.
3. `sdi/sdit` TIN + `OCC_A3dEntry`: **decision spike only** — these are
   43k+44k functions; adopt/reject/defer with evidence, no port this
   year unless the spike says "trivial".
4. Each port lands with a `reference/altium_linux` parity note committed
   alongside (the honest-floor rule: evidence of the wall ships with it).
5. Raise `-Xmx` and retry the OOM'd `AltiumMS.exe`/`X2.EXE` exports —
   they are the shell + main editor and may unlock command-catalogue
   details Phase 2 wants.

**Gate.** Two kernels at Verify with parity counts committed; the two
big 3D kernels have a recorded decision either way.

---

# Year 2028 — Depth & Pro

Goal of the year: the professional surfaces (rules, constraints,
high-speed, harness, plugins, AI) reach usable depth, and performance
proven at the 128-layer ceiling.

---

## Phase 9 — Rule Expression DSL (2028-Q1/Q2)

**Context.** KiCad's `.kicad_dru` (layer-scoped, net-class conditions,
impedance-derived) wins rules muscle memory; OrCAD's Constraint Manager
wins constraint depth. Oxide has `rules.default.toml` + `oxide-erc-dsl`
(3 tests). The DSL must be an *expression* engine, not more config keys.

**Tasks.**
1. Design the expression grammar (layer selectors, net-class globs,
   `InNet`, `OnLayer`, boolean composition) in `oxide-erc-dsl`; ADR
   recorded in `docs/architecture/`.
2. Parser + evaluator with tests per operator; scoping rules
   (document > rule > default) matching the ERC precedence story.
3. Migration: `rules.default.toml` keys become DSL expressions; the
   wizard edits expressions, not raw TOML.
4. `.oxrules` file format (line-diffable like `.snx*`) so rules are
   git-reviewable per project.
5. Judge: 5 real-board rule sets (fab-house presets) expressible and
   evaluated at the same DRC latency as today (3.5 ms floor must not
   regress).

**Gate.** DSL evaluates the 5 judge boards; wizard round-trips; DRC
latency unchanged.

---

## Phase 10 — Constraint Manager (2028-Q2/Q3)

**Context.** OrCAD's win is the *object model*: a spreadsheet shared
schematic↔layout, topology workbench, XNETs. Oxide has net classes
(panel exists) and rules, but no shared constraint object layer. Phase 9
gives expressions; this phase gives the *objects* they constrain.

**Tasks.**
1. Constraint object schema in `oxide-types` (clearance, length,
   impedance, skew, current — each with scope: layer/net/netclass/xnet).
2. Spreadsheet editor panel: rows = constraints, columns = scope +
   value; edits validate live through the Phase-9 DSL.
3. Topology constraints (star/chain/fly-by/T) as first-class objects;
   the router consumes them for length-matching groups.
4. XNET support: pad-to-pad path analysis through components for
   high-speed nets (feeds Phase 11).
5. Schematic↔layout shared: the same constraint set drives ERC *and*
   DRC — one source, two enforcers.

**Gate.** A judge board with 20 constraints of all 5 kinds is authored
in the panel and enforced on both sides; golden test added.

---

## Phase 11 — High-Speed Design (2028-Q3)

**Context.** `oxide-rf` (S-params, eye diagrams), `oxide-physics`
(coplanar waveguide solvers, PDN impedance) exist with tests but little
UI. Altium/OrCAD ship xSignals, DDR timing, PDN analysis as named
panels (88 PDN pics in AD26). The v2.5 roadmap owns this; it is now
gated on Phase 10's topology objects.

**Tasks.**
1. xSignal analysis: per-XNET timing report (flight time, skew) from
   the Phase-10 topology objects.
2. Eye-diagram panel driven by `oxide-rf` channel simulation (Tx IBIS →
   S-param cascade → Rx); one demo board in fixtures.
3. DDR timing analysis (setup/hold vs. spec) panel with bar-chart
   dashboard — the `oxide-proto` protocol models already exist.
4. PDN impedance Z(f) heatmap: `oxide-rf` PDN solver output rendered as
   a canvas overlay on the PCB (the SimulationDashboard row already
   exists — wire it to real solver output, not mock).
5. Impedance-controlled routing: width-from-impedance calculator on the
   interactive router (Phase-5 pours prove the plumbing pattern).

**Gate.** Demo board produces eye diagram + Z(f) + XNET timing in
headless tests; PDN overlay renders in the snapshot goldens.

---

## Phase 12 — Harness Completion (2028-Q3/Q4)

**Context.** The Harness panel exists (`panels/harness.rs`,
222 lines, tested) with entries, gauges, twist/shield, cut list. What
the panel's own doc comment admits: *"the entry-level placement ghost on
the schematic canvas rides the draft inputs until it ships."* 233 AD26
harness pics (AutoPinGrouping, Cable Properties, ConnectionTable) are
the fidelity target.

**Tasks.**
1. In-canvas harness entry placement ghost (the deferred item): click
   connector → place entry with wire-gauge annotation; Escape cancels.
2. Auto pin-grouping tool per `AutoPinGrouping_AD26_1.webp.md` OCR:
   group wires by connector, compute lengths, render the wiring list.
3. Connection-table export (CSV/HTML) matching AD's ConnectionTable
   panel structure.
4. Harness DRC: empty designators, duplicate connector+signal, gauge
   sanity — already validated in-panel; move the checks into `oxide-erc`
   so they appear in the Messages panel like every other rule.
5. Multi-unit harness symbols in the library (`.snxsym` multi-unit
   support shipped in v0.14 — reuse it).

**Gate.** E2E test places a harness entry on canvas, exports the
connection table, and ERC flags a duplicate; snapshot golden of the
wiring list panel.

---

## Phase 13 — Multi-Board / System Design (2028-Q4)

**Context.** `panels/multi_board.rs` (S4.7) exposes `multiboard_system`
manifests, inter-board net links, union-find propagation, cross-board
probing, and MCAD mating — but the only action is "Link open boards"
from loaded projects. 133 AD26 MBS pics show project creation, revision,
and system-level routing. This phase makes the manifest authorable.

**Tasks.**
1. System project file (`.oxsys` or manifest-in-project) — schemas,
   board targets, link definitions; line-diffable like every `.ox*`.
2. Link editor in the MultiBoard panel: define inter-board nets without
   opening every board first.
3. Cross-board probe flow from the system: select a net → jump to any
   board's trace.
4. Revision awareness: system records which board revision each link
   points at; stale-link warnings on open.
5. MCAD mating side: STEP assembly check (board outline vs. enclosure
   volume) reusing the `oxide-3d-model-importer` geometry.

**Gate.** A two-board system fixture links, propagates nets, probes
cross-board, and warns on a stale revision — all headless.

---

## Phase 14 — Plugin System to Users (2028-Q4 → 2029-Q1)

**Context.** `plugins.rs` runs wasmtime-sandboxed WASM plugins with a
"no raw pointers across the boundary" invariant, and the README v3.0
promises "plugin system". What is missing is the *user* side: no
plugin manager, no manifest schema, no shipped plugins. KiCad's PCM v2
is the model; Oxide's differentiator is that the MCP tool surface is
also the plugin ABI.

**Tasks.**
1. Plugin manifest schema (JSON-Schema-validated, per H2H-REVIEW §4.4):
   name, version, permissions (Document/Mutation/UI/Query/Sim host
   categories from the v3.3 roadmap), entry point.
2. Plugin manager panel: install/enable/disable; plugins render into
   the dock like panels (via the existing WASM UI host category).
3. Undo-stack integration: plugin mutations enter the same undo engine
   as user edits (Elm single-mutation-site invariant).
4. Ship three reference plugins: (a) a length-matching tuner, (b) a
   BOM part-lookup via a distributor adapter, (c) an ERC custom-rule
   authoring plugin — proving all three host categories.
5. Permission gateway: first-run approval per manifest, persisted.
6. `oxide-cli plugin list/run` for headless CI use.

**Gate.** All three reference plugins load, mutate, undo, and appear in
the manager panel headlessly; manifest schema validated in CI.

---

## Phase 15 — Signal AI Tools (2029-Q1, Pro surface)

**Context.** Signal AI ships as chat + co-layout proposals
(`copilot_placement_test.rs`, AiDiff accept-flow). The v3.2 roadmap owns
edit tools (undoable `add_component`, `set_value`, `delete_element`)
and analysis tools (`check_erc`, `check_drc`). KiCad answers with
pyshell; OrCAD ships *generative* layout. Oxide's answer is that every
tool call goes through the same `CommandRegistry` dispatch the GUI uses.

**Tasks.**
1. Edit tools through `CommandRegistry::dispatch` — no mutation bypass
   (the REPL panel H2 already proved the pattern; reuse its judge test
   shape for AI calls).
2. Analysis tools: `check_erc`/`check_drc` return structured findings
   the copilot can propose fixes for; auto-apply gated behind AiDiff
   review (never magic).
3. Notebook/sim tools: `run_spice_sim` triggers the Phase-7 loop;
   results land in the waveform panel, not the chat.
4. Offline degradation: copilot panel shows a clear "no provider"
   empty state (the `empty_states_test` pattern).
5. Usage/privacy: local-only inference option via `oxide-ml` (tract-onnx
   in-process) for the proposal-ranking layer; cloud only for chat.

**Gate.** Headless test: AI proposes an edit via a tool call → AiDiff
shows it → accept applies through the engine → undo reverses it.

---

## Phase 16 — Performance at Scale (2029-Q1/Q2)

**Context.** The 128-signal/16-plane ceiling exists in
`oxide-types`; `oxide-kernel`'s COW SoA arena landed 2026-12-25 but is
not yet consumed by the canvas. Kelvin and Oxide both claim speed; only
measurement separates them. KiCad's DRC takes 1.6–2.3 s and 1.7 GB RSS
on a big board — Oxide's 3.5 ms claim must hold *at the ceiling*, not
just on demo boards.

**Tasks.**
1. Consume `oxide-kernel` in `pcb_canvas.rs` drawing: replace the
   Vec-of-structs board snapshot with the SoA arena; measure draw-frame
   latency before/after on a 64-layer judge board.
2. Judge board: 64-layer, 10k nets, 500k pads fixture in
   `fixtures/` — startup, DRC, pour, and 3D-mesh all measured.
3. Perf budget CI (`scripts/perf_budget.sh` pattern): startup < 100 ms,
   DRC p99 < 1 ms per 1k rules, 50-layer RSS < 50 MB — each a named
   budget test that fails the build.
4. `dirty_tile_drc` (exists in `pcb-geom`) on by default for incremental
   DRC after edits; assert it skips unchanged tiles in a test.
5. Profile-and-fix pass on the top-5 frame-time sites; no speculative
   optimisations without a measurement.

**Gate.** All perf budgets green in CI on the judge board; numbers
published; `oxide-kernel` consumed by at least the canvas draw path.

---

# Year 2029 — Platform & Ecosystem

Goal of the year: Oxide stops being only an editor. Collaboration,
cloud PLM, supply chain, and the developer ecosystem arrive — the v3.4
→ v5.x roadmap, gated.

---

## Phase 17 — Live Collaboration (2029-Q2, Pro)

**Context.** ROADMAP v3.4 owns realtime + CRDT. No collab crate exists
yet. Altium 365 and OrCAD OnCloud are the incumbents; Oxide's angle is
git-native: collaboration must not fork the file format.

**Tasks.**
1. `oxide-collab` crate: WebSocket client + CRDT document model for
   `.snx*` documents (operation log, not last-write-wins).
2. Auth: accounts, teams, roles; offline op queue (local SQLite) with
   replay on reconnect.
3. Presence: per-user canvas cursors, sheet/region/net locking,
   follow-mode.
4. Comments pinned to canvas locations + review workflow.
5. Judge: three simulated clients edit the same schematic in a
   headless test; no lost updates, no format conflict on merge.

**Gate.** Headless 3-client test green; CRDT merge produces a
line-diffable file (the format invariant survives collaboration).

---

## Phase 18 — Oxide 365 Cloud PLM (2029-Q2/Q3)

**Context.** v5.0 owns the cloud platform: part-link and project-link
tables, then component picker, BOM studio sync, ERP bridge. The desktop
must work offline-first (hard invariant from `reference/PLAN.md`);
cloud is additive.

**Tasks.**
1. PLM link tables (part ↔ symbol/footprint ids; project ↔ assemblies)
   with the desktop side: link/unlink UI, stale detection.
2. Component Picker querying the PLM: paginated search, lifecycle
   badges (EOL/NRND/Obsolete) in the schematic editor.
3. BOM push (desktop → PLM), delta sync (changed lines only), ECO
   creation from Oxide.
4. ERP bridge spike: Odoo/ERPNext connector decision (adopt/reject with
   evidence) — no implementation before the spike.
5. Compliance dashboard integration (RoHS/REACH status display).

**Gate.** Offline-first verified: all Phase-18 features degrade to
"cached/last-known" with an honest UI state when disconnected.

---

## Phase 19 — ActiveBOM & Supply Chain (2029-Q3)

**Context.** 121 AD26 ActiveBOM pics: health icons, alternate-MPN
compare, related BOMs, release details. Oxide has `panels/active_bom_panel.rs`
and four distributor adapters (DigiKey/Mouser/LCSC/JLCPCB). The gap is
*verdict* surfaces — health, risk, alternates — not raw BOM data.

**Tasks.**
1. Lifecycle status per line (active/NRND/EOL) from cached distributor
   data; health icons in the BOM preview.
2. Alternate-MPN comparison: pick a line → compare candidates on
   price/stock/lifecycle across the four adapters.
3. Supply-chain risk flags: single-source, low stock, long lead time.
4. BOM cost optimisation suggestions via Signal AI (Phase 15 tool
   surface) — suggestions, never auto-apply.
5. Related-BOMs view: same design, different variants (the variants
   panel exists but is unwired to output — wire it).

**Gate.** Judge BOM fixture shows correct health icons, one alternate
comparison, and two risk flags — headless test + snapshot golden.

---

## Phase 20 — Built-in Git & Visual Diff (2029-Q3/Q4)

**Context.** Oxide's format is line-diffable — the format's whole point
is git review — but there is no built-in git UI. KiCad is git-only and
proud of it; Altium needs 365. Oxide should make *reviewing a design
diff* a first-class surface: visual schematic diff as a canvas overlay,
visual PCB diff likewise.

**Tasks.**
1. Built-in git: branch, commit, merge, visual diff, blame panels
   (the `History` panel exists for libraries — generalise it).
2. Schematic diff overlay: element-level visual diff on the canvas
   (added/removed/changed wires, components, labels).
3. PCB diff overlay: trace/via/pad geometry diff, layer-aware.
4. AI-assisted diff review: AiDiff already accepts/rejects AI edits —
   extend to human commits (diff commentary via the copilot).
5. `.ox*` merge drivers: documented line-merge behaviour for the TSV
   bulk blocks (the format must survive three-way merge).

**Gate.** Three-way merge of a fixture board produces a clean
line-merge; visual diff overlays render in snapshot goldens.

---

## Phase 21 — Design Notebook & Docs Surfaces (2029-Q4)

**Context.** ROADMAP v1.4 owns the Design Notebook (Typst-based, with
`@component`/`@pin`/`@net` references). The `oxide-doc` crate exists for
`.doc*` formats; the notebook is the missing *fourth document mode*. AD26
docs show simulation wizards and in-doc measurement tables; Oxide should
let rationale, calculations, and measurements live beside the design.

**Tasks.**
1. Notebook tab (fourth document mode): Typst source model + compile
   pipeline; split-pane source + live preview.
2. Reference resolution: `@component`/`@pin`/`@net` resolve against the
   active schematic with stale warnings.
3. `#measurement()` cells: value + unit + conditions + timestamp;
   per-component measurement timeline.
4. Annotation types (Note/Calculation/Measurement/Issue/Decision) +
   dockable Annotations panel.
5. Signal AI reads/writes notebook context (Pro) — the AI's design
   review writes its findings into the notebook, not just chat.

**Gate.** A notebook fixture compiles, resolves references, shows a
stale warning after an edit, and exports PDF — headless.

---

## Phase 22 — Ecosystem: Schemas, Package Manager, Community (2029-Q4 → 2030)

**Context.** KiCad's developer surface (JSON-Schema-validated formats,
PCM v2, 18-board demo corpus, pyshell) is the bar for "open EDA you can
build on". Oxide has schemas-as-roadmap (H2H-REVIEW §4.4) and an agent
surface no incumbent has. This phase closes the ecosystem loop.

**Tasks.**
1. JSON-Schema files for every `.ox*` format (`.snxsch`, `.oxpcb`,
   `.oxprj`, `.oxsys`, `.snxlib`, `.oxrules`, `.snxsym`, `.snxfpt`);
   CI validates every fixture against its schema.
2. Format-upgrade as a first-class CLI op (`oxide-cli upgrade`) — KiCad
   does this per date-version; Oxide versions by format magic
   (`#!aeda/2`) and must honour it.
3. Package manager (PCM analogue): library packs, plugin packs
   (Phase 14), footprint-model packs (the v2.3.6 curated library
   pattern) — one `oxide-pkg` surface, three pack types.
4. Demo corpus: import 5 boards from KiCad's 18-board corpus (incl.
   the 81 MB jetson board) as fixture boards; import-fidelity budget
   in CI.
5. Good-first-issues + CONTRIBUTING refresh: every Phase-2 command
   family, every Phase-4 golden, every Phase-16 budget becomes a
   contribution lane.
6. 3-year retrospective: re-run this plan's gates; retire phases that
   shipped, re-derive the ones that moved (the plan is re-derived on
   evidence change, not patched silently).

**Gate.** Every `.ox*` fixture schema-validates in CI; `oxide-pkg`
installs a library pack and a plugin pack headlessly; 5 demo boards
import within budget.

---

## Cross-cutting invariants (every phase, every exit)

- The five AGENTS.md gates never regress (single wgpu 27, check, fmt,
  clippy `-D warnings`, GUI tests).
- No `MutexGuard` across `.await`; CPU-bound work in `spawn_blocking`;
  bounded fan-out (`scripts/check_async_rules.sh`).
- No user-visible control is inert — "coming soon" dies in the phase
  that owns it.
- Offline-first: no phase introduces a cloud dependency the editor
  cannot degrade around.
- Every published number is re-measured before publication (Phase 1
  established the discipline; later phases inherit it).
- One heavy cargo at a time; `./scripts/test.sh` cleans `target/`.

## Assumptions logged (verify at phase start, re-derive on change)

| Assumption | Verify when |
|---|---|
| `reference/altium_linux` catalog + exports still on disk | Phase 2, Phase 8 |
| KiCad companion repo layout unchanged | Phase 6 spike |
| `oxide-kernel` API stable enough for canvas consumption | Phase 16 |
| iced 0.14 remains the UI floor (Signex moved to 0.15-dev) | Phase 3 spike, Phase 14 |
| No collab/crDT crate exists yet | Phase 17 |
| `reference-pics` OCR sidecars are trustworthy enough to index | Phase 4 |

## What this plan does NOT commit to

- Calendar dates within a phase (order and gates are firmer than
  dates — ROADMAP.md policy inherited).
- Phase 8's two big 3D kernels (decision spikes only).
- ERP implementation (Phase 18 spike first).
- Anything past Phase 22 is the 2030 re-derivation, not this document.
  *(Phases 23–26 in the Annex below were added 2026-12-26 and extend
  this plan to 26 phases; if a phase above and the Annex disagree,
  the Annex's gate is the stricter one and wins.)*

---

# Annex A — Alien-sequencing rationale (planning atoms)

**Why this order is not the obvious one.** A conventional EDA roadmap
sequences by *feature area*: finish schematic, then PCB, then output,
then cloud — a horizontal sweep in which a user touches no complete
board until the last phase. The reference evidence contradicts that
order in two places: Signex (upstream) shipped a *complete* editor
first and deepened it, and Kelvin shipped a KiCad-compatible editor
first and is adding depth now. Both won by vertical slice. This plan
therefore sequences by a 12-atom vocabulary (β = 0.7, the
alien-planning sweet spot: high coherence, deliberately low
availability to the standard "area-by-area" template):

| Atom | Principle | Used in |
|---|---|---|
| A1 Spine-first | One real board traverses every stage before any stage is widened | All |
| A2 Ratchet-not-roadmap | Counts that can only grow (commands, goldens, budgets) | 1, 2, 4, 16, 22 |
| A3 Spike-before-code | Unknown APIs get a timeboxed adopt/reject decision | 3, 6, 8, 18, 25 |
| A4 Surface-over-engine | No engine ships a phase without a user-visible surface | 3, 7, 19, 21 |
| A5 Host-sim-first | Headless simulator = the hardware slot; no GUI-only testing | 1, 4, 7, 25 |
| A6 One-heavy-at-a-time | Sequential cargo; `test.sh` reclaims `target/` | All gates |
| A7 Licence-firewall | GPL material (KiCad import, Sculta) lives outside the Apache tree | 6, 16, 22 |
| A8 Format-is-the-API | Line-diffable files survive git, CRDT merge, agents | 6, 17, 20, 22 |
| A9 Agent-as-user | Every GUI action dispatchable by an agent identically | 2, 14, 15, 20 |
| A10 Evidence-before-claim | No number without a same-day run | 1, 16, 19 |
| A11 Kill-the-stub | "Coming soon" dies in the phase that owns the surface | 3, 12, 13 |
| A12 Decision-logged | Every adopt/reject recorded, re-derived on evidence change | 3, 6, 8, 18, 22, 26 |

**Cognitive-distance check.** Standard teams do not (a) freeze feature
work for a truth-and-ratchet phase, (b) spend a phase indexing
*screenshots* before building panels, or (c) put collaboration (17)
*after* plugins/AI rather than first. Each inversion is forced by an
atom above: (a)=A2/A10, (b)=A4 applied to evidence, (c)=A8 (CRDT only
makes sense once the format is already merge-proofing itself through
Phase 20's git work — which is why 20 strangely precedes 22's schemas
in implementation but not in the year layout; see Topological note).

**Topological validity.** Dependencies form a DAG: 1→2→4→8 (evidence
feeds commands, commands feed kernels); 1→3 (truth before 3D);
5←8 (pours consume the ArcPour spec); 9→10→11 (DSL→objects→high-speed);
14→15 (plugins before AI tools); 20→22 (git merge behaviour before
schema freeze); 6 is independent (companion repo) and may run in
parallel *between* cargo phases but never during one (A6); 17 after
20's merge-driver proof in practice — if 17 is pulled forward, 20's
task 5 becomes its entry gate. No phase precedes its prerequisite.

**Front-loaded uncertainties (resolved in Phase 1–3, not Phase 12).**
U1: can the main-canvas MeshPipeline render footprint-local geometry?
(Phase 3 spike). U2: is the `.rcs` catalog still complete on disk?
(Phase 2, task 1). U3: OCR sidecars trustworthy? (Phase 4, task 1
samples 50 files against the webp). U4: `oxide-kernel` API stable?
(task 1 of Phase 16, with a fallback: keep Vec snapshot). U5: wasmtime
51 host ABI sufficient for user plugins? (Phase 14 spike). U6: CRDT
line-merge on TSV blocks? (Phase 20 task 5, pulled into Phase 17 if
reordered).

---

# Annex B — Execution specification (Phases 1–26)

Format per phase: **Context** (why, with evidence) · **Depends** ·
**Tasks** (change — files — verify) · **Gate** · **Rollback / early
halt**. Simulation slots are named: **host-sim** = `iced_test::Simulator`
widget-tree tests, **headless-gpu** = snapshot goldens, **qemu-slot** =
QEMU user/system emulation for `oxide-mcu`, **ci-docker-slot** =
containerised CLI runs. Heavy cargo runs one at a time (A6).

## Phase 1 — Truth & Ratchet *(2027-Q1)* Depends: — Atoms: A2 A6 A10
Context: fmt was red, benchmarks predate `oxide-kernel`, "0 vias/zones"
was published. No ratchet works on a dishonest baseline.
1. Inventory — `df /`, `git status`, tag list; clean `target/` if >95% disk.
2. fmt fix — `crates/oxide-app/src/app/handlers/canvas/clicked.rs`,
   `.../dock/panel_controls/mod.rs`; verify `cargo fmt --check`.
3. Gate-order script — `scripts/ratchet_check.sh` runs tree→check→fmt→
   clippy→GUI pair in that order, stops at first failure, prints the
   failing gate name (the *name* is the diagnostic).
4. Benchmark re-run — startup, DRC RSS, Altium import (vias/zones
   asserted > 0) via existing bench harnesses; write to
   `docs/BENCHMARKS.md`, delete stale numbers from `README.md`.
5. Ratchet baseline — `docs/RATCHET_BASELINE.json` (commands=242,
   panels=38, tests=N, startup, DRC ms); script fails on decrease.
6. CI wiring — ratchet step in `.github/workflows/` after clippy;
   failure message names the decreased metric.
7. Async audit — `scripts/check_async_rules.sh` + `check_discarded_tasks.sh`
   green; classify any new `tokio::spawn` in `docs/ASYNC_POLICY.md`.
8. God-file baseline refresh — `scripts/godfile-baseline.txt` regenerated
   (oxide-app ≈175k LOC); files over 500 lines listed for Phase 24 split.
**Gate:** Annex-B Phase-1 script green on a clean checkout.
**Rollback:** none (no feature code). **Early halt:** if clippy cannot
be made green without touching >10 files, stop and re-derive — the
baseline is wronger than assumed.

## Phase 2 — Command surface 242→600+ *(2027-Q1/Q2)* Depends: 1 · Atoms: A1 A2 A9
Context: 242 golden vs 1,202 Altium unique; PCB family thinnest (37).
`.rcs` catalog parsed in `reference/altium_linux/`; pics categories
`pcb/` (1,410) and `analyzing-pcb/` (256) are the behavioural target.

> **Progress (2026-12-26):** task 1 done (`altium_targets.json`
> committed with the align slice) · task 2 done (`align_components`
> bridge arm + app-level Align… dialog, commit `9e4689b`, 7 tests incl.
> menu-reachability strokes `69238e926`) · task 3 (Zoom family) in
> flight via sub-agent · task 4 (Select family) next: Altium has 22
> unique ops; Oxide already covers All/Inside Area/Overlapped-via-
> ActiveBar/SelectionMemory/Filter — `select_overlapped` (Shift+Tab) is
> the known UNMAPPED gap to close first.

1. Catalog audit — export top-10 families to
   `crates/oxide-app/tests/golden/altium_targets.json`; verify count
   against `BEHAVIOR_SPEC.md` (U2).
2. PCB:AlignComponents (58) — batch align/distribute on `pcb_canvas.rs`;
   one command-table row + one widget-tree stroke each.
3. PCB:Zoom (41) — zoom-to-object/net/pin/selection through the
   existing camera; cursor-centred contract preserved.
4. PCB:Select (40) — select-by-net, connected-copper, same-pad;
   selection through the Elm update path only.
5. PCB:InteractiveRouting chords — extend `routing_hud_overlay.rs`
   commands; corner-mode cycling (Shift+Space) already in
   `oxide-router` — expose, don't reimplement.
6. Sch:Place* gap-fill — place-net-entry, off-sheet connector,
   harness entries (feeds Phase 12 ghost).
7. Palette proof — `chrome.rs` search finds every new id (host-sim test,
   same shape as `keyboard_mouse_test.rs`).
8. Modal fill — `keyboard_shortcuts_modal.rs` labels sourced from the
   command table (no hand lists); snapshot golden.
9. Context menus — every new command reachable from a canvas/context
   menu where Altium shows one (pics `design-environment/`, 349 files).
10. Ratchet bump — raise baseline in Phase-1 JSON per family, not per release.
**Gate:** golden ≥600; `cargo clippy -- -D warnings`; GUI pair green.
**Rollback:** per-family commits revert independently.

## Phase 3 — Footprint 3D pipeline *(2027-Q2)* Depends: 1 · Atoms: A3 A4 A5 A11
Context: main-canvas 3D shipped (`mesh_3d_viewport_test.rs`,
`MeshPipeline`); footprint pane is a CPU stub (`preview3d.rs:8`).
STEP attachments already content-hashed (`step_attach.rs`).

> **Progress (2026-12-26):** task 1 spike done — decision **REUSE**
> (`MeshPipeline`, no second wgpu version), recorded in
> `docs/architecture/adr-0009-footprint-3d-preview.md` (commit
> `0008459e5`). Tasks 2–8 remain.

1. **Spike U1 (≤1 wk)** — try `oxide_gfx::pipeline::mesh::MeshPipeline`
   on footprint-local meshes; record reuse-vs-separate in
   `docs/architecture/ADR-3d-footprint.md`. No second wgpu version.
2. Mesh builder — pads extruded, courtyard, Body3D from
   `oxide_library::Body3D`; `crates/oxide-app/src/library/editor/footprint/`.
3. Pane swap — replace `Preview3D` Canvas stub with the wgpu path;
   delete the line-8 TODO and the "including…" stub text.
4. Headless render — `oxide-cli render --footprint <id>` → PNG;
   container lane (`ci-docker-slot`) runs it in CI.
5. Clearance floor — Body3D AABB vs neighbour in PCB 3D view (real
   CSG verdict is Phase 16/Sculta eval).
6. Snapshot golden — headless-gpu golden of one QFP footprint in the pane.
7. Camera parity — orbit/zoom gestures match main-canvas `Camera3d`.
8. Perf check — pane at 60 fps on the 500-component fixture; if the
   separate path drops frames, fall back to spike decision (reject).
**Gate:** `mesh_3d_viewport_test` + widget-tree green; no TODO left;
headless PNG in CI. **Rollback:** revert pane commit; stub returns.
**Early halt:** spike says "needs wgpu 30" ⇒ stop, do not fork the
wgpu version — re-plan as a wgpu-major upgrade phase.

## Phase 4 — Reference-pics fidelity harness *(2027-Q2/Q3)* Depends: 1 · Atoms: A2 A4 A5
Context: 6,708 webp + 6,708 OCR `.md`, 20 categories (`pcb` 1,417,
`components-libraries` 725, `schematic` 691, `connected-workspace` 448,
`circuit-simulation` 385, …). Unconsumed today; `H2H-REVIEW` F3/F5 named
the missing panels by hand-count.

> **Progress (2026-12-26):** tasks 1–3 done — indexer + OCR spot-check
> (`0498391e2`) and the top-40 frequency table by stem family
> (`1f7179ed0`, `top_stems` in the JSON). OCR agreement 50/50 = 1.0
> (≥80%, so OCR is spec-grade). The corpus is git-UNTRACKED (quarantined
> per CLEAN_ROOM_POLICY), so the JSON in `docs/audit/` is the
> machine-readable index; task 8's README stays unwritten while the
> corpus is quarantined. Top kinds: panel 547, dialog 411, harness 217,
> draftsman 197. Tasks 4–7 remain.

1. Indexer — `tools/pics_corpus.py` → `docs/audit/pics_corpus.json`
   (category, edition, panel/dialog kind, OCR confidence signals).
2. OCR spot-check — 50 random sidecars vs webp (U3); publish the
   agreement rate; below 80% ⇒ OCR is an index, not a spec.
3. Frequency table — top-40 panels/dialogs (Properties 102,
   DesignReuse 36, SimulationDashboard 29, ActiveBOM 20, MPS 23 …).
4. Snapshot goldens — one `iced_test` deterministic golden per top-40
   panel in `crates/oxide-app/tests/golden/panels/` (host-sim slot).
5. Edition policy — prefer newest AD edition per panel; record the
   chosen edition in the golden filename.
6. Gap issues — every OCR-evidenced control Oxide lacks becomes an
   issue tagged with its owning phase (12 harness, 19 ActiveBOM, …).
7. CI gate — goldens fail the build on diff; update flow documented in
   `docs/UI_TEST_AUDIT.md`.
8. Corpus README — `reference/reference-pics/README.md` regenerated by
   the indexer (counts per category), never hand-edited.
**Gate:** 40 goldens in CI; corpus JSON committed; every gap has an
owner phase. **Rollback:** tooling-only; delete goldens dir.

## Phase 5 — Zones & pours completion *(2027-Q3)* Depends: 8(spec) · Atoms: A1 A4
Context: `pour_zone` + boolean tests exist (`oxide-router/src/copper_pour/mod.rs:132`);
canvas draws zones; re-pour-on-edit, relief styles, island removal and
priority are the unfinished loop. Pics: `pcb/` zone families.
1. Dirty-zone tracking — committed-track edits mark zones dirty
   (tile map in `pcb-geom/src/dirty_tile_drc.rs` pattern).
2. Debounced re-pour — `spawn_blocking` + bounded channel; no guard
   across `.await` (`check_async_rules.sh`).
3. Relief styles — wire `oxide-rules` relief rule (`rules.rs:129`)
   into the Rules wizard (spoke count/gap per layer).
4. Island/sliver verdicts — connect `CopperSliverRule` output to
   Messages-panel markers with click-to-zoom.
5. Fill priority — plane layers before signal pours; on-demand fill
   for zones over a vertex budget (128-layer ceiling is the design point).
6. Balance report — copper-balance % per layer updates after re-pour.
7. Fixture — 4-layer board: 2 pours, 1 relief violation, 1 sliver,
   asserted in `real_user_e2e_gui_workflow_test.rs`.
8. Perf guard — 64-layer fill on the Phase-16 judge board must not
   stall the UI thread (frame-time assertion in the bench).
**Gate:** E2E pour→edit→re-pour→DRC-flag green. **Rollback:** feature
flag per zone operation; old synchronous path retained one release.

## Phase 6 — KiCad 10 read path, companion *(2027-Q3/Q4)* Depends: — · Atoms: A3 A7 A8
Context: Kelvin reads/writes KiCad 10 (GPL); Oxide keeps Apache-2.0
clean via the one-way companion (`oxide-kicad-import`). Mirror is
11.0.0-rc1; installed artifact docs describe 10.0.9 — pin one.
1. **Spike (≤1 wk)** — pin accepted version + s-expr version
   (`20241229`); record in companion README (U6-adjacent).
2. `.kicad_sch` — hierarchical sheets, netclasses, labels → `.ox*`.
3. `.kicad_pcb` — stackup (128/16 ceiling mapping), zones, vias,
   teardrops → `.ox*`; dropped features listed, never silent.
4. Report — per-file converted/degraded/dropped summary (machine +
   human readable).
5. Fixtures — 2 real boards from KiCad's 18-board corpus; round-trip
   is *import-only* asserted (no write-back claim).
6. Reverse-export decision — `.ox*`→`.kicad_pcb` adopt/reject note;
   implementation deferred to 2028.
7. CI isolation — companion suite runs standalone; main workspace
   gates untouched (verify: no new path deps in root `Cargo.toml`).
8. Licence audit — `docs/LICENSING.md` entry for the pinned version.
**Gate:** both fixtures import with non-degrading reports.
**Rollback:** delete companion branch; main tree never depended on it.

## Phase 7 — Simulation surface deepening *(2027-Q4)* Depends: 1 · Atoms: A4 A5
Context: engines strong (`oxide-sim` MNA, `oxide-cosim`, `oxide-mcu`),
panels exist (`waveform/`, `simulation_dashboard.rs`) and are tested;
probe placement, `.raw` parsing, cross-probe are the gaps. Pics:
`circuit-simulation/` (385), waveforms families.
1. Probe placement — wire click → voltage/current probe persisted in
   the `.snxsch` document (not prefs).
2. `.raw` parser — PSpice/ngspice binary+ascii; unit tests vs fixtures.
3. Run→parse→plot loop — dashboard Transient row drives `oxide-sim`,
   waveform panel consumes (host-sim slot).
4. Cross-probe — waveform selection highlights schematic net and
   reverse (Task-boundary pattern from PCB cross-probe).
5. Dual-cursor + CSV export — finish the `panels/waveform/canvas.rs`
   sketched surface; keyboard-operable cursors (focus-visible token).
6. MCU co-sim row — one `oxide-mcu` demo through the dashboard
   (**qemu-slot**: QEMU user-mode run in CI, timeout-bounded).
7. Deck judge — exported `.cir` DC-op == in-process MNA on 3 fixtures.
8. Persona persistence — `sim_personas.toml` round-trip test.
**Gate:** headless probe→run→plot→cross-probe test green.
**Rollback:** probes are document-local; revert panel commits only.

## Phase 8 — Altium kernel ports: ArcPour + IntGeometryEntry *(2027-Q4→2028-Q1)* Depends: 2, 4 · Atoms: A3 A12
Context: rtree/unigraph/PCTF ported with ctest parity. Unported:
`ArcPour`/`GPUPourLib` (11,105 fn), `IntGeometryEntry`,
`sdi/sdit` TIN + `OCC_A3dEntry` (43k+44k fn), `AltiumMS.exe`/`X2.EXE`
(shell/editor, OOM'd). Perfect-clone loop: Observe→Specify→Rebuild→Verify.
1. ArcPour Observe — Ghidra export already in `reference/altium_linux/evidence/`;
   confirm completeness before specifying.
2. ArcPour Specify — priority/relief/island/edge-clearance behaviour
   table in `BEHAVIOR_SPEC.md` style, traced to addresses.
3. ArcPour Rebuild — Rust in `oxide-router/src/copper_pour/` (extend,
   don't fork); idiomatic ownership, no C++ scars.
4. ArcPour Verify — parity counts (areas, island decisions) asserted;
   feeds Phase 5 tasks 3–5.
5. IntGeometryEntry Specify — drag-snap/align-hint predicates from the
   `.rcs` catalogue families Phase 2 imported.
6. IntGeometryEntry Rebuild+Verify — placement hints in PCB canvas;
   host-sim stroke test (drag → hint → snap).
7. Big-kernel spike — `sdi/sdit`+`OCC_A3dEntry` adopt/reject/defer
   with function-count evidence (A12); no port without a triviality proof.
8. OOM retry — raise `-Xmx`, re-export `AltiumMS.exe`/`X2.EXE`; if the
   wall persists, ship the evidence export + wall note (honest floor).
**Gate:** 2 kernels at Verify with parity notes committed; big kernels
have recorded decisions. **Rollback:** ports are additive crates/modules.

## Phase 9 — Rule expression DSL *(2028-Q1/Q2)* Depends: 1 · Atoms: A1 A8
Context: KiCad `.kicad_dru` wins muscle memory; Oxide has TOML +
`oxide-erc-dsl` (3 tests). Config keys are not an expression language.
1. Grammar ADR — layer selectors, net-class globs, `InNet`/`OnLayer`,
   boolean composition, impedance-derived terms; `docs/architecture/`.
2. Parser — `oxide-erc-dsl` with per-operator unit tests (host-sim).
3. Evaluator — scope precedence doc>rule>default, matching ERC story.
4. `.oxrules` format — line-diffable, versioned by magic like `.ox*`.
5. Wizard — `rules_wizard.rs` edits expressions; TOML import converts
   existing `rules.default.toml` keys losslessly (fixture-asserted).
6. Judge boards — 5 fab-house rule sets expressible in the DSL.
7. Latency guard — DRC p99 unchanged vs Phase-1 baseline (A10).
8. Docs — DSL reference generated from the grammar (no hand drift).
**Gate:** 5 judge sets evaluate; latency guard green. **Rollback:**
DSL is additive; TOML path stays one release.

## Phase 10 — Constraint Manager objects *(2028-Q2/Q3)* Depends: 9 · Atoms: A1 A4
Context: OrCAD's win is the shared object model (spreadsheet,
schematic↔layout, XNETs). Oxide has net classes; Phase 9 gives
expressions, this gives the objects. Pics: `analyzing-pcb/` (256).
1. Schema — clearance/length/impedance/skew/current objects with
   scope (layer/net/netclass/xnet) in `oxide-types`.
2. Spreadsheet panel — rows=constraints; live validation via Phase-9 DSL.
3. Topology kinds — star/chain/fly-by/T as first-class objects.
4. XNET model — pad-to-pad path through components (feeds Phase 11).
5. Dual enforcement — same set drives ERC and DRC (one source).
6. Router consumption — length-matching groups read topology objects.
7. Migration — net classes become constraint scopes (no data loss,
   fixture-asserted).
8. Golden — 20-constraint judge board authored + enforced headlessly.
**Gate:** judge board passes both enforcers. **Rollback:** objects are
additive; net-class path unchanged.

## Phase 11 — High-speed design *(2028-Q3)* Depends: 10 · Atoms: A4 A5
Context: `oxide-rf`/`oxide-physics`/`oxide-proto` exist (S-params, CPW,
PDN Z(f)) with tests, thin UI. Altium ships xSignal/PDN as panels.
1. xSignal timing — per-XNET flight time/skew report from Phase 10.
2. Eye diagram — Tx IBIS→S-param cascade→Rx from `oxide-rf`; 1 demo board.
3. DDR timing — setup/hold vs spec via `oxide-proto`; bar-chart panel.
4. PDN heatmap — real solver output as PCB canvas overlay (replace
   any mock in the dashboard row).
5. Impedance routing — width-from-impedance on the interactive router.
6. Smith chart — `oxide-rf` render into the RF panel (snapshot golden).
7. Length/skew dashboard — group bar chart wired to tuning output.
8. Headless judge — demo board yields eye diagram + Z(f) + timings.
**Gate:** judge outputs exist headlessly + goldens. **Rollback:**
overlays are view-only; solvers untouched.

## Phase 12 — Harness completion *(2028-Q3/Q4)* Depends: 2 · Atoms: A4 A11
Context: panel exists (`panels/harness.rs`, entries/gauges/cut list);
its own doc comment defers the in-canvas entry ghost. 233 pics:
`AutoPinGrouping_AD26_1.webp.md` (wiring list), Cable Properties,
ConnectionTable. Pics category: `harness-design/` (233).
1. Placement ghost — connector→entry with gauge annotation on the
   schematic canvas; Escape cancels (host-sim stroke test).
2. Auto pin-grouping — group by connector, compute lengths, wiring
   list panel (OCR spec from Phase 4).
3. Connection-table export — CSV/HTML matching AD structure.
4. ERC migration — duplicate/empty-designator checks move to
   `oxide-erc` (Messages panel verdicts).
5. Multi-unit symbols — harness connectors reuse v0.14 `.snxsym`
   multi-unit support.
6. Cut-list verdict — length totals by gauge with waste %.
7. Fixture — 2-connector harness, 7 wires (the OCR example shape).
8. Golden — wiring-list panel snapshot.
**Gate:** E2E place→export→ERC-flag green. **Rollback:** ghost is
additive; panel behaviour unchanged without it.

## Phase 13 — Multi-board / system authoring *(2028-Q4)* Depends: 3 · Atoms: A1 A8
Context: `panels/multi_board.rs` (S4.7) exposes manifests/links/probe
from loaded projects; authoring from scratch is missing. Pics:
`multi-board-design/` (133), `Dlg_CreateProject_MB_*`.
1. `.oxsys` schema — boards, links, revisions; line-diffable.
2. Link editor — define inter-board nets inside the panel (no need to
   open every board first).
3. Cross-board probe — select net → jump to any member board.
4. Revision clinic — stale-link warnings on open (asserted headlessly).
5. MCAD mating — STEP outline-vs-enclosure check via
   `oxide-3d-model-importer` (reuse Phase 3 geometry).
6. Create-project dialog — AD `Dlg_CreateProject_MB` parity from pics.
7. Union-find propagation — existing engine surfaced with a verdict
   panel (propagated net list).
8. Two-board fixture — link→propagate→probe→stale-warn headless.
**Gate:** fixture green end-to-end. **Rollback:** manifests additive;
single-board flow untouched.

## Phase 14 — Plugin system to users *(2028-Q4→2029-Q1)* Depends: 2 · Atoms: A3 A9
Context: wasmtime host exists (`plugins.rs`, wasmtime 51, MCP-as-ABI);
no manager, manifest, or shipped plugins. KiCad PCM v2 is the model.
1. **Spike U5 (≤1 wk)** — wasmtime 51 ABI suffices for panel-rendering
   plugins? else X: values-only ABI (no UI) recorded as the decision.
2. Manifest schema — JSON-Schema (name/version/permissions/entry);
   **ci-docker-slot** validates every shipped plugin in CI.
3. Manager panel — install/enable/disable; permission approval persisted.
4. Undo integration — plugin mutations via the engine (Elm invariant).
5. Reference plugin A — length tuner (host: Mutation+Query).
6. Reference plugin B — BOM part lookup (host: Query via Phase-19 adapters).
7. Reference plugin C — custom ERC rule (host: Query+Sim).
8. CLI — `oxide-cli plugin list|run` headless; sandbox escape test
   (host references must be impossible, not merely absent).
**Gate:** 3 plugins load/mutate/undo headlessly. **Rollback:** manager
is additive; host stays dormant without plugins.

## Phase 15 — Signal AI tools *(2029-Q1)* Depends: 7, 14 · Atoms: A9 A4
Context: copilot + AiDiff exist; REPL (H2) proved dispatch-through-engine.
OrCAD ships generative layout; Oxide's claim is identical dispatch.
1. Edit tools — `add_component`/`set_value`/`delete_element` via
   `CommandRegistry::dispatch` (no bypass; judge test per tool).
2. Analysis tools — `check_erc`/`check_drc` structured findings out.
3. Fix proposals — AiDiff review gate; auto-apply forbidden.
4. Sim tool — `run_spice_sim` drives Phase-7 loop; results to waveform.
5. Offline state — provider-absent empty state (empty-states pattern).
6. Local ranking — `oxide-ml` tract-onnx in-process for proposals;
   cloud chat optional (A10: measure both paths).
7. Notebook context — read/write comes with Phase 21; stub the trait now.
8. Undo proof — AI edit → accept → undo reverses (headless, per tool).
**Gate:** all tools pass dispatch+undo tests. **Rollback:** tools are
registry rows; removing them removes the surface, not the engine.

## Phase 16 — Performance at scale + Sculta eval *(2029-Q1/Q2)* Depends: 1, 3 · Atoms: A2 A6 A7 A10
Context: 128/16 ceiling exists; `oxide-kernel` COW SoA arena landed
2026-12-25 unadopted. Sculta (GPL-3.0, manifold CSG, STEP) is the 3D
candidate. KiCad DRC: 1.6–2.3 s / 1.7 GB on big boards — the claim to beat.
1. **Spike U4** — `oxide-kernel` API stability; fallback = Vec snapshot.
2. Canvas adoption — `pcb_canvas.rs` draw path on SoA; before/after
   frame-time on the judge board.
3. Judge board — 64-layer/10k-net/500k-pad fixture in `fixtures/`.
4. Budgets — startup <100 ms, DRC p99 <1 ms/1k rules, 50-layer RSS
   <50 MB; `scripts/perf_budget.sh` fails the build (A2).
5. Incremental DRC — `pcb-geom::dirty_tile_drc` default-on; unchanged
   tiles provably skipped (test counter).
6. Sculta eval — clearance verdicts on 3 enclosure fixtures; adopt as
   separate GPL crate or reject with evidence (A7/A12).
7. Profile-5 — top-5 frame-time sites fixed *with measurements*, no
   speculative optimisation.
8. Publish — regenerated numbers replace every stale claim (A10).
**Gate:** budgets green on judge board. **Rollback:** SoA adoption is
behind a feature trait; Vec path retained behind it.

## Phase 17 — Live collaboration *(2029-Q2)* Depends: 20(task5) · Atoms: A8
Context: no collab crate; v3.4 owns realtime+CRDT. Altium 365/OrCAD
OnCloud are incumbents; Oxide must not fork its git-diffable format.
1. Entry proof — Phase-20 TSV line-merge driver green first (U6);
   if red, Phase 17 does not start (early halt, see below).
2. `oxide-collab` crate — op-log CRDT for `.snx*` documents.
3. Transport — WebSocket client; bounded channels (ASYNC_POLICY).
4. Auth — accounts/teams/roles; offline SQLite op queue + replay.
5. Presence — cursors, follow-mode, sheet/region/net locks.
6. Comments — canvas-pinned, review workflow.
7. Conflict UX — merge conflicts surface as Messages, never silent.
8. Judge — 3 simulated clients, concurrent edits, no lost updates,
   output still line-diffable (host-sim slot).
**Gate:** 3-client headless test green. **Rollback:** server optional;
local editing byte-identical without it.
**Early halt:** task 1 red ⇒ 17 slips a quarter; do not ship a CRDT
that breaks the format invariant.

## Phase 18 — Oxide 365 PLM core *(2029-Q2/Q3)* Depends: 17 · Atoms: A3 A8
Context: v5.0 owns PLM; desktop must stay offline-first. Pics:
`connected-workspace/` (447), `interactive-process-workflows/` (157).
1. Link tables — part↔symbol ids, project↔assemblies (server schema).
2. Desktop links — link/unlink UI + stale detection (cached state).
3. Picker — PLM query, paginated; lifecycle badges in the editor.
4. BOM push + delta sync — changed lines only (idempotent retry).
5. ECO creation from Oxide (docs-driven, pics `365ADPH_*` families).
6. **Spike** — Odoo/ERPNext connector adopt/reject (evidence, no code).
7. Compliance display — RoHS/REACH status per part (read-only).
8. Offline degradation audit — every surface shows last-known state
   honestly (empty-state goldens).
**Gate:** disconnect test: all surfaces degrade, none fabricate.
**Rollback:** PLM is a sidecar; editor never blocks on it.

## Phase 19 — ActiveBOM & supply chain *(2029-Q3)* Depends: 14 · Atoms: A4 A10
Context: `active_bom_panel.rs` + 4 distributor adapters exist; AD26
ships verdicts (121 pics: health icons, MPN compare, related BOMs).
Category: `activebom/` (121).
1. Lifecycle per line — active/NRND/EOL from cached adapter data.
2. Health icons — BOM preview rows (snapshot golden from Phase 4).
3. Alternate compare — price/stock/lifecycle across 4 adapters.
4. Risk flags — single-source, low-stock, long-lead (rules in `oxide-bom`).
5. Variant wiring — `variants_panel.rs` output actually exports
   variant BOMs (currently unwired).
6. AI suggestions — cost-optimisation proposals via Phase-15 tools
   (never auto-apply).
7. Related-BOM view — same design across variants, diff-highlighted.
8. Fixture — judge BOM: icons + 1 compare + 2 risk flags asserted.
**Gate:** fixture assertions + golden green. **Rollback:** adapter
cache is local-only; panel degrades to plain BOM.

## Phase 20 — Built-in git & visual diff *(2029-Q3/Q4)* Depends: — (entry gate for 17) · Atoms: A8 A9
Context: format is line-diffable by design; no git UI exists. KiCad is
git-only; this is Oxide's review surface. (`History` panel exists for
libraries — generalise it.)
1. Git service — branch/commit/merge/blame behind a trait (system
   `git` first; libgit2 decision recorded).
2. History generalisation — library history → project history UI.
3. Schematic diff overlay — element-level added/removed/changed.
4. PCB diff overlay — layer-aware geometry diff.
5. Merge drivers — TSV-block three-way line-merge, fixture-proven
   (U6; entry gate for Phase 17).
6. AiDiff for humans — accept/reject AI commentary on commits.
7. Blame — per-element provenance from the op history.
8. Goldens — both overlays snapshot-tested (headless-gpu slot).
**Gate:** 3-way merge clean + overlays golden. **Rollback:** system-git
dependency is optional; files stay plain text regardless.

## Phase 21 — Design Notebook *(2029-Q4)* Depends: 15 · Atoms: A4 A8
Context: v1.4 owns it; `oxide-doc` (`.doc*` codecs) exists; AD26 couples
docs to simulation. No notebook mode exists yet.
1. Document mode — fourth tab kind (Typst model + compile pipeline).
2. Split pane — source + live preview; syntax highlight/autocomplete.
3. References — `@component`/`@pin`/`@net` resolution + stale warnings.
4. `#measurement()` — value/unit/conditions/timestamp; timelines.
5. Annotations — Note/Calculation/Measurement/Issue/Decision + panel.
6. Computational cells — decision first (sandboxed Python per
   ROADMAP v1.4.3 vs. Typst-native calc): **spike**, recorded (A12).
7. PDF export + bidirectional navigation notebook↔schematic.
8. AI context — Phase-15 trait implemented; findings land as notebook
   annotations, not chat text.
**Gate:** fixture compiles/resolves/stales/exports headlessly.
**Rollback:** notebook is a new file kind; other modes untouched.

## Phase 22 — Schemas & format upgrade *(2029-Q4)* Depends: 20 · Atoms: A2 A8
Context: KiCad validates with JSON-Schema; Oxide versions by magic
(`#!aeda/2`, `.ox*`, `.doc*`). Freeze only after merge behaviour (20) is proven.
1. Schemas — every format (`.snxsch/.oxpcb/.oxprj/.oxsys/.snxlib/.oxrules/.snxsym/.snxfpt/.doc*`).
2. CI validation — every fixture validates; invalid fixture fails build.
3. `oxide-cli upgrade` — v1 `.snx*`/`.doc*` → current, idempotent,
   fixture-asserted (KiCad date-version parity).
4. Generator stamps — headers record writer version (KiCad pattern).
5. Breaking-change policy — ADR: schema bump = major format bump.
6. Docs — FORMAT_SPEC/OX_FORMAT_SPEC regenerated from schemas.
7. Fuzz lane — schema-guided fuzzing of parsers (ci-docker-slot).
8. Retire hand counts — golden counts come from the ratchet JSON only.
**Gate:** all fixtures validate; upgrade round-trips. **Rollback:**
schemas are advisory until 20's drivers prove merge; parsers unchanged.

## Phase 23 — Draftsman & fab documentation *(2027-Q3, parallel-track)* Depends: 5 · Atoms: A4 A5
Context: `draftsman/` pics (200) precede Phase 5's pours in user value:
dimensioning, center marks, solder/glue symbols, GD&T frames.
`oxide-output` already emits ASME Y14.5 SVG (golden exists per H2H).
1. Dimension tools — linear/angular/ordinate dims on fab drawings.
2. Center marks + solder-glue symbols — OCR-specified from pics corpus.
3. GD&T frames — parametric feature-control frames (ISO 128/ASME Y14.5).
4. Drill tables — live-updating grouped tables from the board model.
5. `.snxdraft` documents — line-diffable, schema-counted in Phase 22.
6. View generation — section/detail views from the 3D model (Phase 3).
7. PDF pipeline — bookmarks + theme palette (export exists; extend).
8. Golden — GD&T SVG byte-stable in CI (existing golden discipline).
**Gate:** draft fixture exports PDF+drill table headlessly.
**Rollback:** additive document kind; output pipelines untouched.

## Phase 24 — Preferences, accessibility & oxide-app decomposition *(2027-Q2→2028)* Depends: 1, 4 · Atoms: A2 A5 A11
Context: `preferences/` pics (95) + `design-environment/` (349) vs a
settings-file experience; oxide-app ≈175k LOC in one crate (god-file
baseline exists). H2H F2/F3 (focus/empty) fixed — this finishes the job.
1. Preferences modal — 12 AD-section map (editor/canvas/units/AI/…),
   keyboard-reachable, snapshot-goldened (Phase-4 goldens).
2. Task-shaped pages — cursor, shortcuts, layer defaults (OrCAD pattern).
3. Focus audit — every focusable widget asserts a visible ring
   (extend `focus_visible_test.rs` to 100% coverage).
4. Empty states — per-dock components (extend `empty_states_test.rs`).
5. Icon audit — zero unicode stragglers (extend
   `zero_unicode_icons_test.rs`); SVG `Icon::Check` where needed.
6. Decomposition wave 1 — split top god-files (dispatch/ui, chrome,
   project_sheets) under the 500-line rule, behaviour-pinned by tests first.
7. Decomposition wave 2 — canvas/PCB splits; compile-time `cargo check`
   must not regress >10% (A6 measurement).
8. Panel registry — `ALL_PANELS` (38) generated from modules, not hand lists.
**Gate:** modal golden + 100% focus coverage + LOC budget green.
**Rollback:** decomposition is mechanical; goldens pin behaviour.

## Phase 25 — Firmware co-simulation & testbenches *(2028-Q3)* Depends: 7, 11 · Atoms: A3 A5
Context: `oxide-mcu` (QEMU) + `oxide-cosim` (12-state) engines exist;
`mcu_firmware_gui_test.rs` drives a GUI path. AD26 embeds
CodeExplorer/breakpoints in the EDA. This is the explicit
hardware-slot phase the planning addendum requires.
1. **Spike (≤2 wk)** — QEMU system-mode vs user-mode for the chosen MCU
   families; adopt/reject per family with evidence (A3).
2. Simulation slot — **qemu-slot** CI lane: firmware image boots to a
   UART banner in ≤30 s, timeout-fenced, results archived.
3. Co-sim wiring — MCU UART ↔ schematic stimulus blocks (Phase 7 probes).
4. Debug surface — breakpoints/stepping panel over the QEMU stub
   (AD CodeExplorer parity, pics `circuit-simulation/`).
5. Testbench library — `.snxsim` templates (buck/LDO/op-amp) shipped.
6. Regression corpus — 3 firmware fixtures run nightly (docker lane).
7. Failure honesty — QEMU-absent hosts degrade to "engine-only" with
   a labelled empty state (never a fake pass).
8. Docs — simulation-slot setup in `docs/EXTERNAL_TOOLS.md`.
**Gate:** qemu-slot lane green; co-sim judge (firmware toggles a pin
the waveform panel observes). **Rollback:** lane is CI-only; editor
unaffected without QEMU.

## Phase 26 — Distribution, installation & supply-chain security *(2029-Q4→2030)* Depends: 22 · Atoms: A8 A10 A12
Context: `installation-management/` pics (199) are Windows-registry
era; Oxide is a single-binary Rust app with two editions. Release
mechanics already exist (CHANGELOG-driven GitHub releases) but the
"nothing enforces the section" hole is documented in CHANGELOG itself.
1. Release gate — CI fails if a tag lacks its CHANGELOG section
   (closes the documented hole; hook script committed, not gitignored).
2. Signing — binaries signed (platform-native), SBOM emitted per release.
3. Installer parity — Linux/macOS/Windows install+uninstall smoke in
   **ci-docker-slot**/VM lanes (pics corpus as checklist).
4. Edition gating proof — Community build hides Pro surfaces; one
   binary builds both (ROADMAP v3.0 exit criterion).
5. Dependency audit — `cargo deny` clean; single-wgpu gate in CI.
6. Update channel — signed delta updates; offline installs still work (A8).
7. Migration pack — KiCad/Altium importers documented as the upgrade
   path (Phases 6, 8), with sample conversions.
8. 3-year retrospective — re-run every gate in this plan; retire
   shipped phases; re-derive moved ones (A12). Publish the audit.
**Gate:** signed release with SBOM from a tagged, changelogged commit.
**Rollback:** distribution is post-build; source tree unaffected.

---

# Annex C — Year budgets (capacity, not dates)

Order and gates are firmer than dates (ROADMAP policy). One engineer ≈
the phase durations double (ROADMAP §10); routing-internals phases
(5, 8, 11) are single-engineer deep work — adding people slows them.

| Year | Phases | Heavy gate runs (A6) | Simulation slots exercised |
|---|---|---|---|
| 2027 | 1, 2, 3, 4, 23, 24(w1), 5, 6, 7, 8-start | ≈40 full-workspace checks, sequential | host-sim, headless-gpu, ci-docker (renderer) |
| 2028 | 8-rest, 9, 10, 11, 12, 13, 14, 24(w2), 25 | ≈40, sequential | + fuzz lane (22-early), qemu-slot |
| 2029 | 15, 16, 17, 18, 19, 20, 21, 22, 26 | quarterly `./scripts/test.sh` full runs | all slots + installer VM smoke |

**Anti-patterns explicitly rejected:** big-bang rewrites (all spikes
say "extend the DAG"); feature-area horizontal sweeps (A1); cloud-first
anything (offline-first invariant); cargo fan-out on the 96%-disk
machine (A6); copying a reference implementation instead of its
behaviour (perfect-clone loop, Phase 8).

