# H2H-PLAN — Implement All: the full feature/tool build-out

> **Date:** 2026-12-16 · **Inputs:** `reference/H2H-REVIEW.md` (the head-to-head), `INV-ALTIUM.md`, `INV-ORCAD.md`, `KICAD-REVERSE.md`, `REVIEW.md`, `docs/UX_REFERENCE_ALTIUM.md`, live code.
> **Skills driving this plan:** be-ambitious (Altitude/Depth/Range + outside judge) · ambition (assumption shredder, bug-inversion, niche toolbox) · radical-first-principles (The Algorithm) · be-delusional (order-of-magnitude rewrite).
> **Relationship:** extends `reference/PLAN.md` (P0–P8) and `docs/ROADMAP.md` (v1.0→v5.4). Every item below names its PLAN/ROADMAP home or is marked **(new)**.

---

## 0. Goal beyond the goal (one line)

**Make Oxide the EDA tool in which every incumbent's best surface exists — native, offline, agent-addressable, git-diffable, and tested — so the three thrones (Altium's workflow depth, KiCad's developer surface, OrCAD's constraint model) are all held by one Linux-native codebase that no incumbent can match on system qualities.**

Not "close the gaps." The gaps are build-out losses, not architecture losses (§0 of H2H-REVIEW). The goal beyond the goal: **eliminate the failure mode itself** — engines outrunning surfaces — by making the *command catalog* the single source of truth that generates panels, shortcuts, docs, tests, and MCP tools.

---

## 1. Dimensional triad (be-ambitious)

| Dimension | Active? | Why |
|---|---|---|
| **Altitude** | ✅ | Every phase ripples: each new surface adds a CI gate, a snapshot golden, and an MCP tool; the systemic outcome is a self-sustaining catalog, not 50 features. |
| **Depth** | ✅ | Elite craftsmanship required: Ghidra evidence, the raw 3,017-entry `.rcs` catalog, 6,817 screenshots, measured benchmarks, hard quantitative targets (p99 < 16 ms 3D frame, sub-ms DRC, +100 commands/release). |
| **Range** | ✅ | Cross-discipline synthesis: game-engine ECS for 3D, HFT ringbuffers for routing state, demoscene LUTs for theme resolution, embedded const-eval for rules, OS mmap for zero-copy format parsing. |
| **Bypassed** | — | none. All three active. |

---

## 2. Shattered assumptions (ambition assumption-shredder)

| Inherited dogma | Unassailable reality | Inversion |
|---|---|---|
| "We must match Altium's 100+ panels." | Density ≠ value. Altium's long tail is *workflow-shaped verdict* panels (BOM health, board insight, reuse), not chrome. | Build verdict panels only, prioritized by workflow frequency — 40 panels today, ~55 after, not 100. |
| "Commands are a shortcut table." | The `.rcs` catalog (3,017 entries) *is* the product's nerve system — Altium documents it, tests it, and ships it as data. | **Catalog-generates-everything**: the catalog drives palette, per-editor docs, widget-tree tests, and MCP tool surface. The golden `commands.json` becomes the ratchet. |
| "3D needs an OCC kernel like Altium's 87k functions." | `reference/sculta/` already ships a pure-Rust 3D kernel (manifold booleans, STEP AP214, zero-GPU renderer, 1.7 MB binary). | wgpu viewport on sculta for interactive 3D; sculta headless for `oxide-cli render`. No Blender tax, no OCC port. |
| "Rules are config (`rules.default.toml`)." | KiCad's `.kicad_dru` is an *expression DSL* (layer-scoped, net-class-glob, impedance-derived) — muscle memory lives in expressions, not files. | TOML stays the git-diffable *carrier*; an expression engine becomes the *interpreter*. Best of both, no migration. |
| "OrCAD's Presto is the model layout UX." | Practitioners say Presto is "missing some really obvious features"; the 25.1.5 escape hatch to Expert Layout proves it's mid-build. | Copy OrCAD's *engine* (Constraint Manager, PSpice, Sigrity IDA), not Presto's UX. Oxide ships ONE environment — the agent surface replaces the "switch to Expert" escape hatch entirely. |
| "Cloud is where AI lives (AD Insights, Allegro X AI)." | Burn already runs locally in `oxide-ml` (deterministic Flex-CPU MLP); the copilot is offline today. | **Local generative surfaces**: local placement/routing suggestions via Burn, AiDiff accept-flow. Cloud AI is an incumbent tax; Oxide's AI works on a plane. |
| "Import fidelity is an importer problem." | The published benchmark still says "0 vias, 0 zones" *after* the fix shipped — the *claim surface* is the broken part. | Benchmark regeneration + CI assert: the published surface can never lie again. |
| "Windows is the EDA desktop." | OrCAD and Altium are both Windows-only; legacy Linux PCB Editor died after 17.4. | Linux-native is an unmarketed differentiator: fleet/CI/headless/agent hosting. Say it in the README. |

---

## 3. Bug-to-opportunity inversions (radical FP Stage 3)

| Current failure | Hidden message | Unfair advantage |
|---|---|---|
| 191 commands = 16% muscle memory | The golden catalog *already exists* as a test — the ratchet is built | Invert: catalog-driven generation makes +100 commands/release a *codegen* task, not hand-writing |
| "0 vias, 0 zones" in published benchmark | The fix shipped; the *publish* didn't | CI assert turns the lie into a permanent regression gate |
| 3D is a boolean flag (`mod.rs:655`) | The flag was a placeholder *shaped like* the future feature | `view_mode_3d_mirror` becomes the mirror-mode of a real viewport — the inversion is free |
| Rules are TOML config | Config is diffable; expressions are expressive — incumbents each have one | Ship both layers: TOML carrier + expression engine. Nobody else has the git-diffable half |
| No tuning UI (router routes, human tunes) | The engine (A*/Situs) exists; the *loop* is missing | Tuning UI on an existing engine = surface-only build-out, the cheapest CRITICAL-class win |
| OrCAD is Windows-only + AI is add-on-in-every-tier | Two pricing taxes in one product | Oxide: Linux-native + local AI, both un-taxed |
| Simulation engines with no surface (MNA, cosim, QEMU MCU) | Engines outrunning surfaces — the failure mode itself | Phase E makes them pressable; the waveform panel is the whole fix |

---

## 4. The Algorithm audit (radical FP, 5 steps)

1. **Make requirements less dumb** — *"match Altium's panel count"* deleted (density ≠ value); *"port OCC"* deleted (sculta exists); *"match OrCAD's tiers"* deleted (price structure, not features). Kept: every *engine-backed* feature from the H2H matrix.
2. **Delete the part or process** — deleted: `view_mode_3d_mirror` boolean (→ real viewport), unicode `✓` (`bars.rs:795`), stale benchmark claims, config-only rules layer (→ carrier over engine). Deletion quotient > 10% satisfied (the benchmark + flag + icon + config layer all go).
3. **Simplify or optimize** — single command catalog replaces scattered shortcut tables; expression DSL over config (one interpreter, two carriers); one environment replaces Presto⇄Expert duality.
4. **Accelerate cycle time** — only now: sub-ms DRC p99, < 8 ms redraw gate, 81 MB import < 1 s, 3D orbit p99 < 16 ms. Never accelerate a surface that doesn't exist yet.
5. **Automate** — last: catalog-ratchet CI gate, snapshot goldens per surface, MCP tool per phase, per-editor docs generated from the catalog.

---

## 5. Depth crucible

1. **The unasked standard** (what a principal engineer does without being told): every surface ships with (a) widget-tree test, (b) snapshot golden, (c) `oxide-cli` op, (d) MCP tool — in the *same commit*. No surface without all four.
2. **Raw ground truth**: `altium_ui_catalog.json` (3,017 entries / 1,202 unique), `reference-pics/` (6,817 files, AD17→AD26 tags), Ghidra `evidence/ad26_batch/` (function counts: c3d_routing 157,617; OCC_A3dEntry 43,802; GPUPourLib 11,105), installed `kicad-cli` tree, OrCAD's 22 URLs + 16 image citations, `crates/oxide-app/tests/golden/commands.json` (191).
3. **Domain instruments**: Ghidra 12.2 headless · `kicad-cli`/`pcbnew`/`eeschema` observation · `oxide-cli` (drc/check/panel/bom/mcp/utcp/altium-catalog) · `iced_test` headless simulator · snapshot goldens (`matches_image`/`matches_hash`) · criterion benches · `perf_budget.sh` (startup < 250 ms, redraw < 8 ms gates) · rtree fuzz oracle · miri.
4. **Aggressive quantitative targets**: see per-phase judges (§7) — 3D orbit p99 < 16 ms · command ratchet +100/release to 1,202 · DRC sub-ms p99 · 81 MB import < 1 s · redraw < 8 ms · zero unicode icons · WCAG 2.2 AA every surface · RSS < 50 MB on a 50+ layer board.

---

## 6. Niche toolbox injections (per phase)

| Phase | Niche technique imported | From domain |
|---|---|---|
| B (3D) | ECS flat arrays + wgpu instancing; dirty-bounding-box culling | Game engines |
| C (routing) | Single-writer lockless SPSC ring for routing-state; dirty-bitmask canvas flagging | HFT / game engines |
| D (rules) | Compile-time const-eval of rule expressions where possible; 40-line bespoke recursive-descent parser over parser-combinator bloat | Embedded / clean-slate |
| E (sim) | LUT-based waveform decimation; fixed-point sample buffers | Demoscene / DSP |
| F (libraries) | mmap + zero-copy slicing over `.snx*` TOML+TSV | OS internals |
| G (outputs) | Table-driven output pipeline (one spec → N formats) | Zero-cost scaffolding |
| H (agent) | MCP tool surface = the plugin ABI; WASM sandbox via wasmtime | OS / sandboxing |
| I (co-design) | Append-only monotonic event ring + CRDT merge for multi-session | HFT / distributed systems |
| K (perf) | Cache-line-aligned geometry buffers; `#[repr(align(64))]` segment stores | HFT |
| L (docs) | Catalog *is* the doc source — docs generated, not written | Zero-cost scaffolding |

---

## 7. The phases — full detail

### Phase A — Truth & Ratchet (foundation) · *(new; ROADMAP v1.x)*
**Closes the three non-3D CRITICAL/HIGH findings. Every later phase inherits these gates.**

| # | Item | Source | Detail |
|---|---|---|---|
| A1 | Benchmark honesty | H2H F3 (CRITICAL) | Regenerate `benchmark_results.json` post-vias/zones-fix; CI asserts `vias > 0 && zones > 0` on spine boards |
| A2 | Catalog-ratchet gate | H2H F2 (CRITICAL) | `command_id_surface_matches_golden_snapshot` extended: golden count *ratchets* (+100/release minimum); catalog-driven palette completion along top Altium families (`PCB:AlignComponents` 58, `PCB:Zoom` 41, `PCB:Select` 40, `Sch:PlaceIEEESymbol` 35, `PCB:RunQuery` 34) |
| A3 | Focus-visible token | H2H F5 (HIGH) | 2px `#E8912D` ring, ≥3:1 on both chrome tones, in `styles.rs`; widget-tree test asserts ring on every focusable |
| A4 | Empty/loading states | H2H F6 (HIGH) | Per-dock empty-state components (Projects: open/recent; Canvas: tour landing; Messages: "no violations yet" + latency brag); snapshot-goldened |
| A5 | Icon system completion | H2H F9 (MEDIUM) | SVG `Icon::Check` replaces `\u{2713}` (`overlays/bars.rs:795`) or drop the mark; zero-unicode audit gate |

**Ambition target:** the published surface never lies again; command count is a *ratchet*, never a regression.
**Hard invariant:** all four gates green (wgpu single-version, check, fmt, clippy `-D warnings`) + ~2,600-test suite zero regressions, every commit.
**Outside judge:** `jq '.vias > 0 and .zones > 0' benchmark_results.json` · `cargo test -p oxide-app command_id_surface_matches_golden_snapshot` (count ≥ previous + 100 per release) · focus/empty-state goldens committed.
**Niche injection:** none needed — this phase is deletion + truth.

---

### Phase B — 3D & Rendering · *(= PLAN P1; ROADMAP v2.3→v2.7)*
**Closes CRITICAL F1. The ship-blocker.**

| # | Item | Source | Detail |
|---|---|---|---|
| B1 | wgpu 3D viewport panel | Altium `A3dEntry`+`OCC_A3dEntry` (87k fn); OrCAD 3DX Canvas | Interactive 3D on **sculta** kernel (pure Rust, STEP AP214 in/out, zero-GPU); orbit/pan/zoom; spine-board first frame < 100 ms |
| B2 | `oxide-cli render` parity | KiCad `pcb render` (16 flags) | `--variant`, `--quality`, `--use-board-stackup-colors`, `--floor`, `--perspective`, `--zoom/--pan/--pivot/--rotate`, light-rig colors — flag-coverage diff vs `kicad-cli pcb render --help` |
| B3 | 3D bodies + MID + rigid-flex | Altium 3D bodies (extruded/spherical/cylindrical), `3DMID_DRC1..3_AD26`; OrCAD Manage Bends + IDX V6 | Body objects in library; 3D MID DRC; bend management consolidated to one **Manage Bends** command; substacks; flex fabrication notes |
| B4 | MCAD co-design | OrCAD: SOLIDWORKS/CATIA/NX/Fusion/Creo; STEP/STL/IGES in, DXF/IDX out | Bridge surface; rigid-flex sync; 3D clearance with DRC markers in 3D |
| B5 | HQ render + Blender export | ROADMAP v2.6 | Optional high-quality path (sculta → export); kept off the critical path. **Decision (Phase B):** sculta stays *reference code*, not a build dep — `/reference` is gitignored, so a path dep would break a fresh clone. Oxide ships its own glTF 2.0 binary writer (`oxide-renderer::pcb3d::glb_writer`, `oxide-cli export-glb`) and its dome/cylinder primitive maths mirrors sculta's `make_sphere`/`make_cone`. If `reference/sculta` becomes a submodule (or `/reference` un-ignores), `render-hq` flips to the real dep with zero design change. |
| B6 | 3D animations | ROADMAP v2.7 | Board fly-throughs; flex bend animation |

**Ambition target:** 3D orbit/pan **p99 < 16 ms** (60 fps) on the 3,269-via jetson-class board; `oxide-cli render` flag-parity with KiCad *including* `--variant` (KiCad has it, Altium doesn't, Oxide will ship both).
**Hard invariant:** single wgpu version preserved (AGENTS.md §1); 3D path adds no second renderer stack.
**Outside judge:** `cargo bench -p oxide-gfx -- 3d_frame_orbit` p99 < 16 ms · `oxide-cli render --help` vs `kicad-cli pcb render --help` flag-coverage diff = 0 missing · `3DMID_DRC` golden.
**Niche injection:** ECS flat arrays + instancing (game engines); dirty-bounding-box culling.

---

### Phase C — Routing muscle memory · *(= PLAN P2 + new; ROADMAP v2.1→v2.2, v2.4)*
**Closes HIGH F8 (tuning UI) + the whole OrCAD/Altium routing micro-feature table.**

| # | Item | Source | Detail |
|---|---|---|---|
| C1 | Length tuning UI | Altium length-tuning (72 pics); OrCAD accordion/trombone/sawtooth | Serpentine styles, matched-length rules, on-canvas tuning feedback |
| C2 | Diff-pair phase control | OrCAD: static + **dynamic during routing** | Pair phase monitor + adjustment while routing; gather control, primary/neck gap rules |
| C3 | ActiveBar context toolbar | Altium ActiveBar (18 pics; `ActiveBar_InteractiveRouting2` 215×55 strip) | Floating context tool bar over canvas replacing mode dialogs; dispatches through the same command catalog |
| C4 | HUD customization | OrCAD 26.1 customizable HUD color schemes | Oxide has `routing_hud_overlay.rs` — add color-scheme prefs |
| C5 | Cursor customization | OrCAD 26.1: Cross/InfiniteCross/Octal, colors, angles, persisted | `Setup > Preferences > Display > Cursor` equivalent |
| C6 | Page Up/Down layer cycling + Last-visibility recall | OrCAD 26.1 | Keyboard layer nav from canvas; recall previous layer/visibility config |
| C7 | Scribble/snake routing + bus routing | OrCAD: scribble→completed trace; snake for arcs; multi-net bus routing | Routing-mode extensions over the A*/Situs engine |
| C8 | Scalpel cut traces | OrCAD: edit portions of existing routing | Partial-cline edit mode |
| C9 | Teardrops & tapered traces | OrCAD auto add/remove; KiCad `(legacy_teardrops)` flag | Auto teardrop generation + board-level flag parity |
| C10 | Via structures (HDI) | OrCAD: via + cline stacks for surface→core transitions | Structure objects; stacked/staggered microvias |
| C11 | P2PSS/P2PMS measurement | OrCAD 26.1: point-to-point single/multi-segment, snap/database points, retained measurements | Extend Ctrl+M measure with both modes + canvas-retained results |
| C12 | Fanout (manual + wizard) | Altium fanout-control rule; OrCAD linear/radial/via-in-pad wizards | Fanout wizard + rule-scoped fanout control |
| C13 | Cursor snap system | Altium `SnapGrid*`/`SnappingOptions` (59 catalog entries) | Snap-mode surface |
| C14 | Placement tools | Altium AlignComponents (58 cmds), AutoPlacer, arrange | Align/autoplace/cluster; schematic-driven cross-placement |
| C15 | Zones, pours, stitching | PLAN P2 (Altium ArcPour/GPUPourLib 11,105 fn; 0-zones importer gap) | Polygon pours w/ arc awareness + GPU pour path; re-pour on edit |

**Ambition target:** every routing micro-feature Altium/OrCAD name **exists and is widget-tree tested**; redraw stays < 8 ms with the HUD live.
**Hard invariant:** routing-state updates through the single-writer ring (no lock contention on the canvas thread); redraw < 8 ms gate holds.
**Outside judge:** per-micro-feature widget-tree test · `perf_budget.sh` redraw gate · C3 ActiveBar golden.
**Niche injection:** HFT SPSC ring (routing state) · dirty-bitmask canvas flagging (game engines).

---

### Phase D — Constraints & Rules · *(= PLAN P4 + new; ROADMAP v2.5)*
**Closes HIGH F4 (expression DSL) + imports OrCAD's constraint object model.**

| # | Item | Source | Detail |
|---|---|---|---|
| D1 | Expression DSL | KiCad `.kicad_dru` (layer-scoped, net-class-glob, impedance-derived) | Expression engine over `oxide-erc-dsl` (1,360 LOC → expression core); TOML stays the carrier; fuzz corpus for the parser |
| D2 | Constraint object model | OrCAD Constraint Manager: physical/spacing/diff-pair/electrical/layer-set/matched-group/prop-delay/region/return-path/DFM | 11-domain hierarchical constraint store shared schematic↔layout |
| D3 | Net Override vs Rule Set modes | OrCAD 26.1 | Per-net direct constraint review/edit alongside constraint-set inheritance |
| D4 | Topology Workbench equivalent | OrCAD 26.1 (T-point branch symbols, Mapping Tags, auto TL regeneration; Signal Explorer dropped) | Topology creation/edit + topology simulation through the constraint store |
| D5 | Wire-bonding rule domain | Altium AD26 (`Dlg_PCBRulesAndConstraintsEditor_WireBonding`, bond-wire ball types, view config) | Bond wires as first-class rule objects |
| D6 | Query scopes for rules | Altium query language (membership, layer, object-type, parameter, field, attribute checks; `PCB:RunQuery` 34 cmds) | Rule-scope query surface |
| D7 | xSignals & topology | Altium xSignals (5 docs); matched groups, phase/skew/jitter | High-speed constraint surfaces |
| D8 | XNETs, technology files, region rules, pin-delay import | OrCAD | Extended nets; constraint reuse between designs; BGA-escape regions; CSV/Excel pin-delay import w/ validation |
| D9 | Design-rule types (10 categories) | Altium: plane/placement/testpoint/electrical/manufacturing/mask/high-speed/smt/routing/signal-integrity | Rule-type taxonomy + DRC setup/run/interrogate |

**Ambition target:** `.kicad_dru` *muscle-memory parity* (write a rule in KiCad syntax, get the same result) **plus** the git-diffable TOML carrier KiCad lacks.
**Hard invariant:** expression parser fuzzed (corpus in repo, zero panics); rule eval stays < 1 ms on spine boards.
**Outside judge:** DSL golden tests · fuzz corpus pass · D2 object-model snapshot.
**Niche injection:** embedded const-eval where expressions are static; 40-line bespoke recursive-descent (clean-slate) over combinator bloat.

---

### Phase E — Simulation surface · *(= PLAN P3; ROADMAP v2.5)*
**Closes HIGH F7. Engines already exist; make them pressable.**

| # | Item | Source | Detail |
|---|---|---|---|
| E1 | Waveform/probe panel | Altium Waveform/S-Parameters/Thermal panels (registry); OrCAD Grid Curve Viewer | Probe placement on schematic/PCB; waveform viewer; Smith chart; thermal result viewer |
| E2 | On-canvas analysis overlays | OrCAD In-Design Analysis (Sigrity): impedance, coupling, crosstalk, IR drop, current density, return path, thermal — color-coded overlays while routing | Overlay layer on the PCB canvas; tabular results beside |
| E3 | PSpice deck export + cross-check | `PSpiceCliSimulator` already in `oxide-sim`; OrCAD PSpice (35k models, Monte-Carlo/smoke/worst-case) | Export `.snx` decks → run through PSpice CLI → compare waveforms (the cross-check judge) |
| E4 | Simulation Dashboard panel | Altium `Pnl_SimulationDashboard` (29 pics) | One panel to launch/monitor all analyses |
| E5 | Personas-style sim configs | OrCAD 26.1 personas (predefined simulator-option sets) | Config-file-driven sim presets w/ per-run overrides |
| E6 | Cosim + MCU surface | Oxide 12-state cosim + QEMU MCU (engine exists, no UI) | Expose cosim runs through the dashboard |

**Ambition target:** every engine in `oxide-sim` is *pressable from the UI* in one phase; waveform goldens committed.
**Hard invariant:** sim runs never block the canvas thread (Task boundary per Elm contract — `elm_architecture_test` proves it).
**Outside judge:** `cargo test -p oxide-sim` deck cross-check vs PSpice CLI · waveform snapshot goldens · E4 dashboard golden.
**Niche injection:** demoscene LUT decimation for waveform rendering; fixed-point sample buffers (DSP).

---

### Phase F — Schematic depth & libraries · *(= PLAN P5/P7 + new; ROADMAP v1.x, v3.x)*
**Imports Altium's harness/reuse depth + OrCAD's supply-chain data + KiCad's developer library surface.**

| # | Item | Source | Detail |
|---|---|---|---|
| F1 | Harness design editor | Altium: wiring diagrams, template docs, manufacturing/layout drawings, validation, workspace components (263 `Harness_*` pics) | First-class harness editor |
| F2 | Design reuse | Altium: Snippets (36 `Pnl_DesignReuse`), Reuse blocks, workspace sheets, Device sheets | Snippet panel + reuse-block flow |
| F3 | Multi-channel + buses/harnesses | Altium multi-channel docs; `2ChannelExample` | Repeat-structure design flow |
| F4 | Component/BOM health | Altium ActiveBOM (53 pics: health icons, alternates, lifecycle, related BOMs); OrCAD LiveBOM (1.6B parts/3,600 suppliers); CmpSync/PartSync (AD25/26) | Health icons in BOM preview (adapters already exist: DigiKey/Mouser/LCSC/JLCPCB); alternate-MPN compare; lifecycle fields |
| F5 | Board Insight / Health Check | Altium `Pnl_Properties_Board_HCM_RunCheck` (23 pics) | Health Check section inside Properties (ERC/DRC engine already runs live) |
| F6 | FPGA pin mapper | Altium `FPGA.PinMapper.rcs` + 11 PinMap pics | Pin-mapping surface |
| F7 | Library ecosystem | KiCad: git libs + PCM v2 package manager + JSON schemas; OrCAD CIP + Ultra Librarian (18M models, 30+ tests); Altium MPS + component templates | Git-native libs (already) + PCM-style registry + `.snx*` JSON Schema + footprint-wizard contract (KiCad `FootprintWizardBase` → `footprint_wizard.rs` typed params) + library extraction from designs |
| F8 | Part search & acquire | Altium MPS (23+19 pics), Item Manager; OrCAD Unified CAD Provider Search | In-app part search w/ distributor data |
| F9 | CIS-style database parts | OrCAD Capture CIS (ODBC ratified parts, 1-click BOM, mismatch prevention); Altium DB libraries | DBLib model extension |

**Ambition target:** harness editor + design reuse shipped *with snapshot goldens* — the two surfaces Altium's 263+36 pic families prove are first-class.
**Hard invariant:** library formats stay git-diffable (the win); no OLE2/binary regression.
**Outside judge:** harness golden · BOM-health snapshot · schema CI validation of `.snx*` payloads.
**Niche injection:** mmap + zero-copy slicing over `.snx*` (OS internals).

---

### Phase G — Manufacturing & outputs · *(= PLAN P6; ROADMAP v2.x parallel)*
**Altium CAMTASTIC/Draftsman depth + OrCAD LiveDoc/DFM + KiCad's 16-format CLI matrix.**

| # | Item | Source | Detail |
|---|---|---|---|
| G1 | Draftsman deepening | Altium Draftsman (188 pics: views, tables, dimensioning-tolerances, GD&T, annotation; 11 docs) | GD&T, drawing annotation, board-assembly/fabrication drawings |
| G2 | CAM editor (CAMTASTIC-equivalent) | Altium CAMTASTIC (256 cmds: apertures, layer mgmt, imported-data verification, document analyzing, reverse-engineering) | CAM/DFM editing surface |
| G3 | LiveDoc real-time drawings | OrCAD LiveDoc: template-based views/tables/charts, dimensions+leaders, drill tables, auto-sync to canvas, PDF export, balloons | Drawing docs that track the PCB live |
| G4 | DesignTrue DFM | OrCAD DFF/DFA/DFT checks + fab-spec/IPC-preset wizard | Real-time DFM while working; 26.1 component-level DFA checks |
| G5 | Output matrix parity | KiCad 16 export formats (`3dpdf`/`brep`/`drill`/`dxf`/`gencad`/`gerbers`/`glb`/`ipc2581`/`ipcd356`/`odb`/`pdf`/`ply`/`pos`/`ps`/`stats`) | Matrix diff vs KiCad; add `stats` report; gencad/ipcd356 on evidence |
| G6 | Panelization | Oxide `panel` (rails/tooling/V-scores) — **unclaimed** | Protect in CI |
| G7 | One-click ordering | Altium Altimade (31 pics) | Optional ordering surface over distributor adapters |
| G8 | 3D PCB video | Altium `AdvPcb3DVideo.OUT` | Video output from the 3D path (Phase B dependency) |
| G9 | Reverse-engineering CAM | Altium CAM docs | RE workflow over the CAM editor |

**Ambition target:** output-matrix diff vs KiCad = 0 missing *evidence-backed* formats; Draftsman GD&T golden committed.
**Hard invariant:** every output pipeline is table-driven (one spec → N formats) — zero per-format code paths.
**Outside judge:** `oxide-cli outjob` matrix diff · Draftsman golden · G6 panelize CI assert.
**Niche injection:** table-driven output pipeline (zero-cost scaffolding).

---

### Phase H — Scripting & agent · *(= PLAN P8; ROADMAP v4.x/v5.0)*
**KiCad's developer surface + Oxide's agent-first answer.**

| # | Item | Source | Detail |
|---|---|---|---|
| H1 | WASM plugin API | KiCad C++ plugins + Python; Oxide's agent angle | wasmtime-sandboxed plugins; the MCP tool surface *is* the plugin ABI |
| H2 | Live REPL (pyshell-equivalent) | KiCad `kicad_pyshell` | Script the *running* editor; humans and agents share one surface |
| H3 | MCP tool per phase | Oxide `mcp`/`utcp` (unclaimed) | Each phase adds its tools; `altium-catalog` deepens (search/audit/generate) |
| H4 | JSON schemas for `.snx*` | KiCad `api.v1.schema.json`, `pcm.v2.schema.json` | CI validates PR payloads against schemas |
| H5 | Format-upgrade CLI op | KiCad `fp upgrade`/`sym upgrade` | Format migration as first-class CLI op |
| H6 | SKILL/Tcl interop notes | OrCAD SKILL (`axl*`, extended in 26.1) + Tcl | Document the bridge; AI-script-generation surface (26.1 video) |
| H7 | Footprint-wizard contract | KiCad `FootprintWizardBase` (9 wizards: BGA/QFN/QFP/FPC/circular-array/QR…) | Typed params → generated footprint, checkable before commit |

**Ambition target:** agent-native is the *default* surface — every Phase A–G feature is MCP-addressable on day one, not retrofitted.
**Hard invariant:** plugins sandboxed (no raw ptrs across the WASM boundary); REPL shares the Elm update path (no mutation bypass).
**Outside judge:** `oxide-cli mcp` tool-listing grows per phase (CI assert) · schema CI · REPL drives a real edit in a test.
**Niche injection:** OS-style sandboxing (wasmtime); catalog-is-the-doc-source (zero-cost scaffolding).

---

### Phase I — Team, cloud & AI · *(new; ROADMAP v3.1, v4.x, v5.0)*
**OrCAD's OnCloud + Altium's 365 + the local generative AI bet.**

| # | Item | Source | Detail |
|---|---|---|---|
| I1 | Workspace on git | Altium 365 (223 pics: lifecycle, content cart, permissions, naming schemes) | Git-native workspace; ProjectReleaser stage-gates (exists) |
| I2 | Real-time co-design | OrCAD OnCloud: 2 designers, live updates, synchronized routing, conflict resolution | Append-only event ring + CRDT merge; multi-session sync test |
| I3 | Web viewers + markup | OrCAD web viewers; markup synced back to file; Altium snapshot sharing (12 pics) | Browser review surface; share-link snapshots |
| I4 | **Generative placement (local)** | OrCAD Allegro X AI: generative placement exploring larger solution space | Burn MLP/optimizer local; beats manual wire-length on spine boards (criterion) |
| I5 | **AI copper + critical-net routing (local)** | OrCAD AI Copper (auto power/ground pours), critical-net auto-routing w/ constraints | Burn surface; DFM checked *during* generation |
| I6 | Agentic mode | OrCAD AuraStack "Level-5 autonomous agentic AI" | Agent-swarm design review via MCP/UTCP |
| I7 | AiDiff evolution | Oxide AiDiff accept-flow (exists) | AI suggestions land as reviewable diffs — protect |

**Ambition target:** the only *offline* AI suite of the three incumbents' rivals — generative placement/routing on a plane, no cloud tax.
**Hard invariant:** AI suggestions never mutate state directly (AiDiff accept-flow only); Elm contract holds.
**Outside judge:** 2-session co-design sync test · generative placement criterion vs manual baseline · AiDiff golden.
**Niche injection:** HFT ringbuffer + distributed-systems CRDT (co-design).

---

### Phase J — Polish & editions · *(new)*
**Frontend CRITICAL/HIGH remainder + accessibility + edition gates.**

| # | Item | Source | Detail |
|---|---|---|---|
| J1 | Preferences modal | Altium 12 preference sections / 107 Prefs pic families; OrCAD task-shaped pages | 12-section map (editor, canvas themes, panels, units, AI, editions…), keyboard-reachable, goldened |
| J2 | Variants end-to-end | KiCad `--variant` render; Altium variant manager (51 pics); Oxide `variants.rs` (unwired) | Variant plumbing → outjob/render/BOM |
| J3 | QuickNav | Altium QuickNav per object class (6 docs) | Per-class navigation panels |
| J4 | Find Similar + selection memory | Altium Shift+F, Ctrl+1..8/Alt+1..8 (spec'd in `UX_REFERENCE` §4.4/§4.6) | Verify/implement + widget-tree tests |
| J5 | Cross-probing, keep-synchronized, net highlight | Altium sch-pcb docs; F5 net color | Verify + test |
| J6 | WCAG 2.2 AA audit | Frontend F2/F3 + accessibility notes (`UX_REFERENCE` §15) | Contrast every theme, ≥24px targets, visible focus, reduced motion — gated with evidence |
| J7 | Edition gates | Community/Pro split (Signal AI = Pro) | Edition surface tested, not marketed |

**Outside judge:** WCAG audit report committed · variants render golden · J4/J5 widget-tree tests.

---

### Phase K — Performance & system · *(new)*
**Protect the decisive wins; set harder targets.**

| # | Item | Target |
|---|---|---|
| K1 | DRC p99 | 3.5 ms → **sub-ms p99** on spine boards |
| K2 | 81 MB-class import | Adopt jetson-agx-thor board (3,269 vias, 604 zones) + `complex_hierarchy` (168 zones) as import/scale benches; **81 MB < 1 s** |
| K3 | Canvas rendering | Dirty-bitmask flagging (game-engine injection); **redraw < 8 ms** gate holds with HUD + 3D live |
| K4 | RSS budget | **< 50 MB on a 50+ layer board** (Altium stalls there; KiCad 1.7 GB on DRC) |
| K5 | Startup | 0.122 s → **< 100 ms** cold |
| K6 | Geometry buffers | Cache-line-aligned segment stores (`#[repr(align(64))]`, HFT injection) |

**Outside judge:** criterion suite + `perf_budget.sh` gates in CI every phase.

---

### Phase L — Docs & muscle memory · *(new)*
**The Altium 10-editor shortcut-docs standard, generated not written.**

| # | Item | Source | Detail |
|---|---|---|---|
| L1 | Per-editor shortcut docs | Altium `shortcut-keys/` (10 editors: cam, text, draftsman, output-job, component, simdata, schematic, multi-board-sch, pcb, multi-board-assembly) | **Generated from the command catalog** — the catalog *is* the doc source |
| L2 | First-run tour expansion | Oxide `first_run_tour.rs` (headless-tested — unique win) | Extend to cover every Phase B–I surface as it ships |
| L3 | Catalog-driven onboarding | `altium-catalog` CLI | Search/audit the 3,004-command `.rcs` catalog from the CLI (exists) |
| L4 | Public roadmap | This plan | H2H-PLAN.md becomes the public build-out doc |

**Outside judge:** catalog audit shows **100% of shipped commands documented in-app** · tour covers every new surface.

---

## 8. Empirical outside judge (global bar — checked at every phase exit)

```bash
# The four AGENTS.md gates (never regress)
cargo tree -i wgpu@27.0.1 --depth 0        # single wgpu with parents
cargo check --workspace --all-targets       # 0 errors
cargo fmt --all -- --check                  # clean
cargo clippy --workspace --all-targets -- -D warnings   # 0 warnings

# The truth gates (Phase A)
jq '.vias > 0 and .zones > 0' benchmark_results.json
cargo test -p oxide-app command_id_surface_matches_golden_snapshot   # ratchet ≥ prev + 100/release

# The speed gates (Phase K)
cargo bench -p oxide-gfx -- 3d_frame_orbit  # p99 < 16 ms
./reference/altium_linux/tools/perf_budget.sh   # startup < 250 ms, redraw < 8 ms

# The surface gates (every phase)
cargo test -p oxide-app --test widget_tree_real_user_test --test real_user_e2e_gui_workflow_test
cargo test -p oxide-app --test visual_snapshot_test   # goldens committed, never stale
oxide-cli mcp --list-tools                        # grows every phase
```

**Honest floor:** if full command parity (1,202) hits a real wall — some `.rcs` entries are Altium *chrome* (WorkspaceManager:OpenObject 87, VersionControl 73) with no editable surface — the catalog audit *proves* the editable-subset number and the ratchet targets that instead. The wall is measured, not assumed.

---

## 9. The delusional rewrite (be-delusional)

**Four questions, answered:**
1. **Tame ceiling:** "close the H2H gaps phase by phase" → invites sequential feature-choreography, 50 small PRs, no systemic leverage.
2. **Order-of-magnitude lever:** **Total systematization + 10× command leap.** Catalog-generates-everything (one source → palette + docs + tests + MCP tools) is the systematization; 191 → 1,202 commands (+100/release ratchet) is the 10× metric; radical subtraction (the flag, the ✓, the stale claims, the config-only rules) pays for it.
3. **Hard invariant:** every surface ships widget-tree test + snapshot golden + CLI op + MCP tool *in the same commit*; zero regressions on ~2,600 tests; all four gates green always.
4. **Proof bar:** golden count ratchets every release · 3D p99 < 16 ms measured · sub-ms DRC · 81 MB < 1 s · zero unicode icons · WCAG 2.2 AA evidence. **Honest floor:** catalog audit proves the editable-subset if 1,202 is chrome-inflated.

```
Implement every feature and tool the H2H review named — phases A–L, ~50 items —
with one hard invariant: every surface ships with a widget-tree test, a snapshot
golden, an oxide-cli op, and an MCP tool IN THE SAME COMMIT; zero regressions on
the ~2,600-test suite; all four gates (wgpu single-version, check, fmt, clippy
-D warnings) green on every commit.

Targets: command ratchet 191 → 1,202 (+100/release, proven by golden count);
3D viewport orbit p99 < 16 ms on the jetson-class board; sub-ms DRC p99;
81 MB import < 1 s; redraw < 8 ms with HUD+3D live; zero unicode icons;
WCAG 2.2 AA on every surface.

Honest floor: if full command parity hits a real wall (Altium-chrome-only
commands), the catalog audit proves the editable-subset and the ratchet targets
that number instead — the wall is measured, not assumed.

Start with Phase A now. Exit each phase at its outside judge or produce a
concrete counterexample. No phase ships a surface without all four attachments.
```

---

## 10. Execution order

**A → B → C → D → E → F → G → H → I → J → K → L**, with K's gates live from Phase A (never regress) and L's doc-generation wired into every phase's exit. Phase A is small and entirely truth-work — it runs first because every later phase inherits its gates.

**First action:** Phase A1 (benchmark regeneration) + A5 (icon straggler) — both are one-command fixes that make the published surface honest today.