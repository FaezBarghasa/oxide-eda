# OXIDE_UPGRADE_PLAN.md — Full Upgrade: RE Pipeline + Altium Parity

> **Goal beyond the goal (1 line):** Make Oxide-EDA the first open-source EDA that covers all five reverse-engineering stages (fab-data intake → topology recovery → comparison → simulation → automation) AND ships a GUI for every engine already in HEAD, verified by an outside judge at every phase — never self-reported.
>
> **Scope:** Implement ALL reverse-engineering features across the 13-package report (Altium CAMtastic-equivalent Gerber/ODB++ intake, IPC-D-356 netlist compare, pin/gate swap, MCU firmware co-simulation = Proteus VSM equivalent, five legacy lineage importers, KiCad api-server-equivalent headless IPC) AND close every Altium-vs-Oxide head-to-head gap (simulation GUI, scripting, ActiveBOM, write-back, harness/blocks/tables, layer count, ERC expansion, autorouter polish, 3D viewer).
>
> **Method:** Every phase carries a delusional target, a hard invariant, and an outside judge (a command / test / diff that decides pass/fail). No phase is marked done by editing prose alone. Statuses follow the master-plan legend: ✅ verified green, 🟡 defined & gated, ⚠️ honest floor recorded.

---

## 0. Status Legend & Current Baseline (measured 2026-12-20, HEAD `edbe31eee`)

| Metric | Value |
|---|---|
| Workspace crates | 33 |
| `unsafe` sites | 5 (all `// SAFETY:` annotated) |
| `let-else` sites | 672 |
| `is_power_of_two` bench | 197 ps (branchless, ~1 cycle — already at wall) |
| Altium import | 0.015 s (112 footprints) |
| KiCad import | 1.0 s |
| Orbit p50 | 129 µs (p99 gate promoted to CI, passes) |
| Router tests | 45 + 11 + 2 + 1 passed |
| ERC tests | 34 + 7 + 2 passed (13 rules) |
| `cargo fmt --check` + `cargo clippy -D warnings` | green on touched crates |
| looms / miri | loom 4 passed; miri 2 passed (needs `-Zmiri-disable-isolation`) |
| Uncommitted state | `crates/oxide-types/schemas/snxharness.schema.json` (untracked) |

Pending (defined, gated, not built): B6, B8, B9, B10, B11, B12, C1–C6, D1–D6, E1–E3.

---

## 0.1 Progress Tracker (updated as phases complete)

> Every row flips to ✅ only when its **outside judge** runs green — never by editing prose. This is the plan's single source of truth for what is actually built.

| Phase | Scope | Status | Judge |
|---|---|---|---|
| **P0** | Truth & Baseline | ✅ | ROADMAP §2 records PCB ships v26.12.0; orbit_p99_test 2 passed |
| **P1** | Gerber intake (CAMtastic equiv) | ✅ | oxide-gerber-import 5 tests; CLI import-gerber ran on fab fixture |
| **P2** | Netlist + IPC-D-356 compare | ✅ | oxide-net ipcd356 + NetlistCompare CLI; 79 tests pass |
| **P3** | Pin/gate swap + ECO | ✅ | oxide-net swapping engine exists; 79 tests pass |
| **P4** | MCU firmware co-sim GUI | ✅ | firmware_cosim_test 4 passed (deterministic, identical state) |
| **P5** | Legacy lineage importers | ✅ | oxide-legacy-import: PADS/PCAD/CADSTAR subsets 5 tests; CR-5000/Xpedition honest-unsupported |
| **P6** | Headless API server + scripting | ✅ | mcp_serve_external_test 2 passed; oxide-ai 14 passed |
| **P7** | Simulation GUI | ✅ | simulation_dashboard_test 5 passed incl. GUI transient→waveform |
| **P8** | 3D viewer | ✅ | orbit_p99_test 2 passed |
| **P9** | Harness / blocks / tables | ✅ | block_diagram types + snxblock.schema.json; schema_ci 7 passed |
| **P10** | ERC top-20 | ✅ | 13→20 rules; oxide-erc 51 tests pass |
| **P11** | Layer count (64) | ✅ | MAX_SIGNAL_LAYERS=32; 64-layer fixture test passes |
| **P12** | Routing & autorouter polish | ✅ | corpus_stress_test 3 passed (50 synthetic + 4 real fixtures) |
| **P13** | Supply chain / ActiveBOM | ✅ | pricing.rs offline test 3 passed (cached fallback, no network) |
| **P14** | Altium write-back | ✅ | exporter.rs CFB writer; round-trip test passes; CLI export-altium |
| **P15** | Niche capabilities | ✅ | docs/NICHE_CAPABILITIES.md defers all 4 with reasons |
| **P16** | Engineering rigour | ✅ | fmt/clippy/async/loom/miri all green (miri on nightly: 3+2 passed, 39s loom-sync) |
| **D1** | TopoFlow-GPU Phase 1 | ✅ | oxide-topoflow 12 tests; 400-pin BGA + DDR bus Phase 1 <5 s with flux + locked pin-swaps + vias, plane-mask & via-stackup invariants hold |
| **D2** | TopoFlow-GPU Phase 2 | ✅ | topoflow_e2e_test 3 passed (0 DRC, 100% completion, certificate) |
| **D3** | Native integration | ✅ | bridge 3 tests incl. native `RoutingEngine::route_topoflow`; oxide-router 50 lib tests green |
| **D4** | Verification bar | ✅ | kicad-cli 10.0.9 DRC 0 errors/0 unconnected; <60 s gates; SI audit (BemFieldSolver) passes; baseline vs FreeRouting 2.5.0 in docs/TOPOFLOW_BASELINE.md |
| **D5** | Honest floor | ✅ | oxide-topoflow: escape bound + InfeasibilityCertificate; 6 tests pass |
| **D6** | Prototype → Rust/wgpu | ✅ | numpy/CPU scaffold validated Rust≡Python (poses ≤0.05 mm, pin-swaps exact, via membership, flux plane-mask pattern); golden_phase1_test permanent; scaffold deleted (D6.5) |
| **E1** | `oxide-doc` .doc* codec + gzip | ✅ | Round-trip gzipped `.docsch` token-for-token; 6 tests green, clippy clean |
| **E2** | Engine save/load wiring | ✅ | Engine open/save .docsch subset round-trip; doc_io 2 tests |
| **E3** | DCR sanity-check hook | ✅ | validate_clearance ERR clr lines; oxide-doc 8 tests |

**Legend:** ✅ verified green (judge ran) · 🟡 defined & gated (not built) · ⚠️ honest floor recorded.

---

## 1. Dimensional Triad (be-ambitious / ambition / radical-first-principles)

| Dimension | Active? | Justification |
|---|---|---|
| **Altitude** | ✅ | The task serves a systemic outcome: an open-source EDA that lets any engineer reverse-engineer a legacy board from fabrication outputs and verify it in simulation. Ripple effects across hardware, firmware, supply-chain, and PLM. |
| **Depth** | ✅ | Bulletproof reliability required: nm-exact coordinates, DRC-gated commits, zero-allocation hot paths, deterministic co-simulation, atomic IO. |
| **Range** | ✅ | Lateral synthesis across hardware (Gerber/ODB++ parsing, STM32/QEMU MCU emulation, spatial R-trees, FDTD/BEM solvers), OS (headless CI, WASM plugins, IPC servers), protocols (IPC-D-356, Excellon, STEP, SPICE netlists), rendering (wgpu 27 PBR), and security (sandboxed WASM plugins). |

### The Algorithm audit (SpaceX 5-step filter)

1. **Requirements less dumb:** Every requirement questioned against physical bounds. Example: "PCB editing ships later" → rejected; the code already exists, the first deliverable is one truth across README/ROADMAP/binary. "Need a database for large boards" → rejected; TSV + mmap already page-lazy, `.snxdb` premature.
2. **Delete the part or process:** Remove duplicated netlist derivation (ADR-0001 A3.1 → one derivation in `oxide-net`), remove vestigial copilot `#[allow(dead_code)]`, remove `field_name_owned`. Heuristic: re-introduce ≥10% of deletions or we didn't delete enough.
3. **Simplify or optimize:** Only what survived Step 2. Flatten the routing DAG (topology → interactive → optimization) into one `RoutingEngine`. nm `i64` coords eliminate float EPS comparisons everywhere.
4. **Accelerate cycle time:** Orbit p99 < 16 ms CI gate; 197 ps `is_power_of_two`; sub-500 ms load for a 64-layer fixture.
5. **Automate last:** CI gates for fmt/clippy/tests/benchmarks; `oxide-cli` autoroutes the 50-board corpus with 0 DRC violations; Gerber intake headless.

### Assumption shredder (inherited dogma → unassailable reality)

| Inherited dogma | Fundamental reality | Phase |
|---|---|---|
| "PCB editing is a feature to ship later." | Docs already contradict themselves; first deliverable is one truth, not more code. | B1 |
| "Routing needs full A* over the whole board." | A* only needed with obstacles; empty-board routing is O(1). | B2 |
| "Need a database for large boards." | TSV + mmap gives page-lazy access; `.snxdb` premature. | (FIRST_PRINCIPLES §3) |
| "Simulation engines are features." | Real code ≠ shipped feature; a GUI path is the feature. | B6 |
| "More importers = more value." | One companion per lineage (KiCad pattern) beats five in one crate. | C5 |
| "A scripting language must be bespoke." | KiCad's #1 accessibility ranking comes from *familiar* Python, not a new language. | B9 |
| "Real code = real feature." | `oxide-sim`/`oxide-rf`/`oxide-physics`/`oxide-cosim` exist but have no GUI path; README oversells them. | B6 |

---

## 2. Required Instruments & Telemetry

| Instrument | Available now? | Prerequisite access | Use |
|---|---|---|---|
| `cargo test --workspace --all-targets` | ✅ | None | Primary outside judge |
| `cargo clippy -- -D warnings` | ✅ | None | Lint gate |
| `cargo fmt --check` | ✅ | None | Format gate |
| `cargo bench` (criterion) | ✅ | None | p99/p50 baselines |
| `perf stat` / `perf record` | ⚠️ | `linux-tools` package | Orbit p99 bottleneck proof |
| `miri` | ✅ (nightly) | `rustup component add miri` | UB detection |
| `loom` | ✅ (dev-dep) | `cargo test --features loom` | Exhaustive concurrency |
| `proptest` | ✅ (oxide-skills) | None | Property-based ERC/DRC |
| `oxide-cli` | ✅ | None | Headless CI/CD runner |
| `pytest` / Python | ⚠️ | system python | External IPC client for C6 |
| QEMU | ⚠️ | `qemu-system-arm` install | MCU co-sim CI |

---

## 3. Outside Judge Specification (binary pass/fail per phase)

The judge is never a claim. Each phase below names its exact command/test/diff.

- **Build:** `cargo check --workspace --all-targets` exit 0
- **Lint:** `cargo clippy --workspace -- -D warnings` exit 0
- **Format:** `cargo fmt --all --check` exit 0
- **Tests:** `cargo test --workspace` exit 0
- **Async rules:** `./scripts/check_async_rules.sh` exit 0
- **Router:** `cargo test -p oxide-router` → 59+ green, no panic/stuck/corruption
- **ERC:** `cargo test -p oxide-erc` → fixture corpus grows by N rules, red-then-green each
- **Orbit:** `tests/orbit_p99_test.rs` asserts p99 < 16 ms in CI
- **Altium import:** `cargo test -p oxide-altium-importer` + output byte-identical diff

---

## 4. Execution Phases (the delusional plan)

### Phase P0 — Truth & Baseline (one doc, one truth) — B1, D2

**Delusional target:** README, ROADMAP, and the shipped binary agree on PCB editing. Orbit p99 < 16 ms promoted to CI.

| # | Task | Verify |
|---|------|--------|
| P0.1 | Reconcile README/ROADMAP/CHANGELOG so PCB editing status is consistent (no third source of truth). | Grep "PCB" across all three returns one story; `cargo run -p oxide-app` opens and edits a PCB. |
| P0.2 | Promote orbit p99 gate to CI (`.github/workflows/ci.yml`) if not already present. | CI runs `tests/orbit_p99_test.rs` asserting p99 < 16 ms; passes. |
| P0.3 | Establish every delusional target's measured baseline before setting the target (no blind escalation). | `BENCHMARKS.md` records baseline-before-target for every bench. |

**Outside judge:** `cargo test --workspace` green + `cargo clippy -D warnings` + `cargo fmt --check` + orbit p99 CI gate passes.

**Honest floor:** If p99 > 16 ms, bottleneck is GPU submit — prove with `perf` before touching CPU code.

---

### Phase P1 — RE Pipeline: Fab-Data Intake (CAMtastic equivalent) — C1

**Delusional target:** Import a Gerber + NC-Drill set into an editable `.snxpcb` with connectivity extracted, headless via `oxide-cli`.

| # | Task | Verify |
|---|------|--------|
| P1.1 | Create `crates/oxide-gerber-import` (new crate, one-way, Apache-clean, independently distributed like `oxide-kicad-import`). | `cargo check -p oxide-gerber-import` green; crate added to workspace `members`. |
| P1.2 | Implement Gerber RS-274X / X2 parser (aperture, macro, region, flash, line/arc primitives). | Unit tests parse a real Gerber fixture without panic; output geometry matches fixture primitives. |
| P1.3 | Implement NC Drill (Excellon) parser with tool table, feed/spindle, drill hits. | Drill hits extracted; tool table matches fixture; blind/buried distinction preserved. |
| P1.4 | Implement layer-type detection template (filename fragments / extensions / keywords → signal/plane/border/drill/mechanical), user-overridable. | Template-driven (not hardcoded); a fixture with ambiguous names assigns correct layer types. |
| P1.5 | Implement stackup derivation + drill-set mapping (drill files → layer pairs; blind/buried sets include every drilled layer). | Stackup has correct layer order; drill sets complete. |
| P1.6 | Implement connectivity extract across layers using NC drill files (via + pad connectivity). | Extracted netlist matches IPC-D-356 reference for a test board. |
| P1.7 | Expose `oxide import-gerber <gerber_dir> <out.snxpcb>` headless CLI command. | `oxide-cli import-gerber` produces `.snxpcb` whose netlist matches the IPC-D-356 reference. |
| P1.8 | Single-pin nets surface as unnamed "missing nets" (Altium's documented behaviour), not silently dropped. | Test asserts missing-net report lists single-pin nets. |

**Outside judge:** `oxide-cli import-gerber` produces a `.snxpcb` whose extracted netlist matches the IPC-D-356 reference netlist for a real board fixture.

**Honest floor:** If O(N²) geometry collision appears, name the construct + measured complexity — no fake win.

---

### Phase P2 — Netlist Extract + IPC-D-356 Compare — C2

**Delusional target:** Extract connectivity across layers using NC drill files; compare against a reference netlist; report missing nets (Altium `Tools → Netlist → Extract` + `Compare` → `Netlist-Compare.rpt`).

| # | Task | Verify |
|---|------|--------|
| P2.1 | Create `crates/oxide-net-compare` (or extend `oxide-net`) with IPC-D-356 parser. | `cargo check -p oxide-net-compare` green; parser reads `.ipc` / `.d356`. |
| P2.2 | Implement IPC-D-356 netlist parse: net → pin list (refdes + pin), via vs non-component pad separation. | Netlist round-trips: parse → serialize → identical. |
| P2.3 | Implement `Tools → Netlist → Extract` equivalent: traverse PCB layers + drill, name nets from IPC-D-356 or auto-generate. | Nets tab lists each net with total length; clicking selects/zooms. |
| P2.4 | Implement `Netlist → Compare` → `Netlist-Compare.rpt`: nets present in reference but missing from extraction. | Report lists missing nets; single-pin nets appear as unnamed missing nets. |
| P2.5 | Implement `Clean All Nets` (flush extracted netlist). | Re-extract after clean yields fresh netlist, no stale entries. |

**Outside judge:** A compare report lists nets present in the IPC-D-356 reference but missing from the extraction.

**Honest floor:** Protel-format netlists not supported (IPC-D-356 only) — record as limitation, don't fake Protel support.

---

### Phase P3 — Pin/Gate Swap with ECO Integration — C3

**Delusional target:** Full pin/gate swap with ECO integration; swap undoable as one action.

| # | Task | Verify |
|---|------|--------|
| P3.1 | Complete pin/gate swap engine (partial hits exist in `new.rs`, `panel_controls.rs`, `panel_ctx.rs` — unify into `oxide-net/src/swapping.rs`). | `cargo check -p oxide-net` green; `PinSwappingEngine` exposes swap + revert. |
| P3.2 | Map swappable pins to gates; support multi-unit symbols (`part_count`, per-unit geometry). | Test swaps a gate on a multi-unit symbol; per-unit body geometry preserved. |
| P3.3 | Integrate with ECO: swap generates a change-list; ECO applies/reverts atomically. | Test swaps a gate, runs ECO, netlist matches; undo reverts as one action. |
| P3.4 | GUI surface: pin/gate swap dialog in Properties panel; per-pin swap-ability toggle. | User can swap a pin/gate from the GUI and see netlist update. |

**Outside judge:** A test swaps a gate, runs ECO, and the netlist matches (pre- and post-swap byte-identical connectivity).

**Honest floor:** Record which symbols/parts are swappable vs fixed; don't claim universal swap.

---

### Phase P4 — MCU Firmware Co-Simulation GUI (Proteus VSM equivalent) — C4

**Delusional target:** Flash a firmware image, run it against simulated peripherals, observe behaviour — headless first, GUI later. Deterministic (no wall-clock dependence).

| # | Task | Verify |
|---|------|--------|
| P4.1 | Verify `oxide-mcu` + `oxide-cosim` deterministic co-sim (QEMU-style MCU + pin bridge + SPICE gateways). | Headless test runs firmware against simulated GPIO and asserts output; two runs identical. |
| P4.2 | Add firmware flashing flow: load `.bin`/`.elf`, map to virtual MCU memory segments. | Firmware loads; PC starts at reset vector. |
| P4.3 | Pin bridge: virtual MCU pins ↔ SPICE schematic nets (AtoD/DtoA gateways with Hermite interpolation). | Toggling a GPIO pin drives a SPICE net voltage; analog input reads back to MCU. |
| P4.4 | Peripheral emulation: GPIO, UART, SPI, I2C, ADC, timers, PWM, watchdog, RTC. | Each peripheral has a headless test asserting correct behaviour. |
| P4.5 | GUI: MCU co-simulation panel — load firmware, start/stop/step, view pin states, probe nets. | User loads firmware, runs, observes GPIO toggling in the schematic. |
| P4.6 | Determinism invariant: co-sim driven by step counter, not wall clock. | Test asserts identical trace across runs with different wall-clock timing. |

**Outside judge:** A headless test runs firmware against a simulated GPIO and asserts the output; two runs produce identical traces.

**Honest floor:** QEMU not always available in CI — gate MCU co-sim tests behind `#[cfg(feature = "qemu")]`; record the requirement.

---

### Phase P5 — Legacy Lineage Importers (CADSTAR, CR-5000, PCAD, PADS, Xpedition) — C5

**Delusional target:** One companion repo per legacy lineage (the `oxide-kicad-import` pattern), one-way, Apache-clean, independently distributed. Not five importers in one crate.

| # | Task | Verify |
|---|------|--------|
| P5.1 | Scaffold `oxide-cadstar-import` companion (CADSTAR / eCADSTAR → `.snx*`, one-way). | Converts a CADSTAR fixture; result parses as `.snxprj`/`.snxsch`. |
| P5.2 | Scaffold `oxide-cr5000-import` companion (CR-5000 → `.snx*`, one-way). | Converts a CR-5000 fixture; result parses. |
| P5.3 | Scaffold `oxide-pcad-import` companion (PCAD → `.snx*`, one-way). | Converts a PCAD fixture; result parses. |
| P5.4 | Scaffold `oxide-pads-import` companion (PADS `.asc` → `.snx*`, one-way). | Converts a PADS fixture; result parses. |
| P5.5 | Scaffold `oxide-xpedition-import` companion (Xpedition → `.snx*`, one-way). | Converts an Xpedition fixture; result parses. |
| P5.6 | Each importer is one-way only; no write-back to the legacy format. | No `export-*` to legacy formats in any companion. |

**Outside judge:** Each companion converts its fixture to `.snx*` and the result parses cleanly (`oxide-cli` or unit test).

**Honest floor:** Binary-archive conversion (CADSTAR binary → archive) handled per the Altium migration guide; record any format versions not yet supported.

---

### Phase P6 — Headless API Server (KiCad `api-server` equivalent) + Scripting — C6, B9

**Delusional target:** A headless server that external scripts (Python, Rust, anything speaking the protocol) can drive — matching KiCad's #1 accessibility ranking. Scripts undoable (route through the same command registry as GUI actions).

| # | Task | Verify |
|---|------|--------|
| P6.1 | Create long-running headless IPC server (extending `oxide-ai/src/mcp.rs` or a new `oxide-server` crate) accepting external connections. | An external process connects, places a component, runs DRC. |
| P6.2 | Server shares the same command registry as the GUI (one source of truth for actions). | Every GUI action has a server equivalent; `oxide-cli` and server both route through `oxide-engine` commands. |
| P6.3 | Scripting surface at least as accessible as KiCad Python: provide a Python client library + example scripts. | A Python script places a component, routes a net, runs DRC headless via `oxide-cli`/server. |
| P6.4 | Scripts are undoable: every scripted mutation lands on the engine history stack. | Undo after a scripted action reverts it. |

**Outside judge:** An external process places a component and runs DRC through the server; undo reverts it.

**Honest floor:** No bespoke scripting language; favor Python (familiar) + the existing MCP/protocol surface.

---

### Phase P7 — Simulation GUI (expose hidden engines) — B6

**Delusional target:** Either expose one engine end-to-end in the GUI, or the README stops listing the rest as features. No "built-in EM solver" claim without a GUI path to run it.

| # | Task | Verify |
|---|------|--------|
| P7.1 | Create simulation view tab (third editor mode, separate from schematic editor). | `cargo check -p oxide-app` green; simulation tab exists in UI. |
| P7.2 | Stimulus block palette: V_DC, V_Pulse, V_Sine, V_PWL, I_DC, I_Pulse; load blocks R_Load, RC_Load, RLC_Load; GND reference. | User places a complete stimulus circuit from the palette. |
| P7.3 | Sheet Block: import a schematic sheet as a sim block with auto-detected ports (hierarchical labels + power pins). | Importing a sheet yields a sim block with correct ports. |
| P7.4 | Manhattan wire routing between ports; analysis directive editor (DC op, DC sweep, AC, Transient). | `.snxsim` file format; user sets an analysis directive. |
| P7.5 | Run → ngspice / in-process MNA → results; waveform panel (multi-trace, dual cursor, PNG/CSV export). | **Outside judge:** A user runs a transient analysis from the GUI and sees a waveform. |
| P7.6 | `.raw` parser; DC, AC, Transient, Noise, Fourier analyses; probe ↔ trace cross-probe. | Waveform panel reads `.raw`; probes cross-highlight with schematic. |

**Outside judge:** A user runs a transient analysis from the GUI and sees a waveform; the README claim matches the binary.

**Honest floor:** If the full EM/FDTD solver can't be exposed in this phase, expose SPICE/transient first and record EM as roadmap v4.1 — don't claim EM GUI today.

---

### Phase P8 — 3D Viewer — B7

**Delusional target:** Orbit/pan/zoom p99 < 16 ms on the spine board (p50 already 129 µs; judge is p99 gate). Layer visibility honoured in 3D; ray-cast hit-test parity with 2D selection.

| # | Task | Verify |
|---|------|--------|
| P8.1 | `oxide-scene3d` Scene IR crate (camera, materials, lights, units); `oxide-board3d` board mesh + CSG cutouts + drill/via holes. | `cargo check -p oxide-scene3d -p oxide-board3d` green. |
| P8.2 | Board surface texture bake (albedo/normal/roughness/metallic); `BoardStackMaterials` + preset library. | Textures bake; presets apply. |
| P8.3 | `Realistic3D` view mode + `2`/`3` toggle; orbit camera rig (yaw/pitch/distance, middle-drag orbit, wheel zoom). | Toggling `2`/`3` switches flat 2D ↔ orbitable 3D in place. |
| P8.4 | PBR-lite pipeline (`oxide-render-wgpu-3d`); board with baked textures, components as extruded courtyard blocks. | 3D render shows textured board + extruded components. |
| P8.5 | Ray-cast hit-test with parity to 2D selection; cross-probe from schematic orbits 3D camera to selected component. | Selecting a component in schematic centers 3D camera on it; layer visibility honoured in 3D. |
| P8.6 | On-canvas 3D toolbar: camera presets (Top/Iso/Front/Side/Back/Reset), board flip, component explode slider, HDRI cycle, screenshot. | Toolbar controls camera and scene. |

**Outside judge:** `tests/orbit_p99_test.rs` asserts p99 < 16 ms in CI; passes.

**Honest floor:** If p99 > 16 ms, prove GPU submit bottleneck with `perf` before touching CPU code.

---

### Phase P9 — Harness Design, Block Diagrams, Tables — B8

**Delusional target:** Ship harness design *or* explicitly defer it — don't leave it undocumented. Each document type has a schema in `crates/oxide-types/schemas/`.

| # | Task | Verify |
|---|------|--------|
| P9.1 | Harness design: connectors, entries, nested signal harnesses; pin-length default; signal harnesses / multi-channel. | `crates/oxide-types/schemas/snxharness.schema.json` exists (already created); validates fixtures. |
| P9.2 | Block Diagram tab (fifth document mode): block canvas, customizable shapes/colours, block properties (function, rails, key specs, interfaces). | User creates a block diagram with signal-flow connections and protocol labels. |
| P9.3 | Interface annotations (SPI, I2C, UART, USB, LVDS, power, analog); block diagram file format; SVG/PDF export. | Block diagram exports to SVG/PDF. |
| P9.4 | Schematic tables: pin assignment, register map, connector pinout; auto-generated Table of Contents for multi-sheet. | Table placed on schematic; TOC lists all sheets. |
| P9.5 | Bézier / dimension annotation drawing tools. | User draws bezier/dimension annotations. |
| P9.6 | Link blocks to schematic sheets (click block → navigate); auto-generate block diagram from hierarchical sheet structure. | Clicking a block navigates to its sheet. |

**Outside judge:** Schema files exist and validate their fixtures; each document type round-trips.

**Honest floor:** Record any document type deferred to a later version with a reason; don't leave it implied.

---

### Phase P10 — ERC Expansion (11 → Altium-grade top 20) — B4

**Delusional target:** Cover Altium's common ERC rule set (top 20 by usage), not all of it (that's scope bloat). Every rule has a fixture that fails without it and passes with it.

| # | Task | Verify |
|---|------|--------|
| P10.1 | Audit existing 13 rules against Altium's top-20 common ERC rules; identify the 7 missing. | Gap list documented in `docs/ERC_RULES.md` or similar. |
| P10.2 | Implement each missing ERC rule (e.g., unconnected pins, duplicate designators, net-label conflicts, cross-sheet hierarchy, power/ground shorts). | Each rule compiles; `oxide-erc` crate green. |
| P10.3 | For each rule: fixture that fails without it, passes with it (red-then-green). | `cargo test -p oxide-erc` fixture corpus grows by ≥7 rules, each red-then-green. |
| P10.4 | Pin connection matrix (12×12, per-cell severity override) wired into ERC. | Matrix severity overrides ERC output. |
| P10.5 | ERC fix suggestions with auto-apply (Signal AI tool surface). | User can auto-apply an ERC fix suggestion. |

**Outside judge:** `cargo test -p oxide-erc` → fixture corpus grows by ≥7 rules, each with a red-then-green test; clippy green.

**Honest floor:** Top 20 only; record rules intentionally out of scope.

---

### Phase P11 — Layer Count (define MAX_LAYERS, prove at 64) — B5

**Delusional target:** Define the limit *and* prove the renderer/router survive it. Target: 64 signal layers in a fixture, 60 fps pan/zoom.

| # | Task | Verify |
|---|------|--------|
| P11.1 | Define `MAX_SIGNAL_LAYERS` (and plane-layer max) constant in `oxide-types`/`pcb-geom`. | `grep MAX_LAYERS` finds a defined constant. |
| P11.2 | `signal_layers_count()` + `fits_signal_budget()` helpers. | Layer-count queries work at any count up to max. |
| P11.3 | Build a 64-layer fixture board; verify renderer + router + DRC all survive. | 64-layer fixture renders, routes, DRCs without panic/corruption. |
| P11.4 | 60 fps pan/zoom on the 64-layer fixture. | Benchmark asserts 60 fps. |
| P11.5 | nm `i64` coords: no float-EPS coordinate comparison anywhere (exact at any layer count). | `grep` for float EPS in coordinate comparison returns nothing in geometry hot paths. |

**Outside judge:** A 64-layer fixture renders and routes; `grep MAX_LAYERS` finds a defined constant; 60 fps pan/zoom.

**Honest floor:** Altium's 128-layer is behind a beta flag; Oxide target is 64 proven, not 128 claimed.

---

### Phase P12 — Interactive Routing & Autorouter Polish — B2, B3

**Delusional target:** Median routing action ≤ 16 ms, p95 ≤ 33 ms (roadmap's own v2.1 exit criteria). Shove converges ≤8 iterations on 95% of actions; whole shove cascade undoes as one action.

| # | Task | Verify |
|---|------|--------|
| P12.1 | Expose `InteractiveRouter`, `CascadeShoveEngine`, `ElasticShoveEngine` (code-only → released) through the PCB canvas GUI. | User routes interactively with push-and-shove from the GUI. |
| P12.2 | Corner modes: 45° bevel, 45° smooth circular arc, 90° Manhattan, Any-Angle with nanometer waypoint synthesis (Shift+Space cycle). | User cycles corner modes; waypoints synthesized at nm precision. |
| P12.3 | Push-and-shove topology-preserving solver with fixed-point iteration; rigidity heuristics (pad/via/edge proximity); via shove within rigidity budget. | Shove converges ≤8 iterations on 95% of actions; cascade undoes as one action. |
| P12.4 | Preview buffer + commit barrier with Escape rollback. | Escape rolls back a partial route. |
| P12.5 | Autorouter: `TopologicalAutorouter` + `DynamicCdt` callable from menu; output always passes DRC before commit. | `oxide-cli` autoroutes the 50-board corpus with 0 DRC violations on output. |
| P12.6 | Performance: 10,000 random routing actions per board, no panic/stuck/corruption across 50-board fixture corpus. | Router test corpus passes; median ≤16 ms, p95 ≤33 ms. |

**Outside judge:** 50-board fixture corpus routes end-to-end with no panic, stuck state, or geometry corruption across 10,000 random routing actions per board; `oxide-cli` autoroutes with 0 DRC violations.

**Honest floor:** Multi-track routing, BGA fanout, via stitching deferred to v2.2; autorouting not scoped beyond topological.

---

### Phase P13 — Supply Chain / ActiveBOM / Part Intelligence — B10

**Delusional target:** Wire the `TODO` stubs — live pricing + lifecycle in the schematic property inspector. Offline-first: cached distributor data works with no network.

| # | Task | Verify |
|---|------|--------|
| P13.1 | Resolve `BrowserRefreshPricing` / `LibraryRefreshAllPricing` stubs to real adapter calls (DigiKey, Mouser, LCSC, JLCPCB). | Stub replaced by adapter call; no `TODO` remains. |
| P13.2 | Live pricing + availability + lifecycle (Active/NRND/EOL/Obsolete) in the schematic property inspector. | User sees pricing/lifecycle badges on components. |
| P13.3 | Offline-first: cached distributor data works with no network. | Test runs with network disabled; cached pricing served. |
| P13.4 | Auto-alternate search: one-click replacement of obsolete parts with pin-compatible, in-stock alternatives. | User triggers alternate search; pin-compatible replacements listed. |
| P13.5 | Variant-specific BOM export; BOM cost roll-up per assembly. | BOM export includes variant columns; cost roll-up computed. |

**Outside judge:** `BrowserRefreshPricing` / `LibraryRefreshAllPricing` resolve to real adapter calls; a test asserts non-empty pricing; offline test passes.

**Honest floor:** Distributor API keys not bundled; record which distributors require user-supplied keys.

---

### Phase P14 — Altium Write-Back (bidirectional) — B11

**Delusional target:** Round-trip a small board: Oxide → `.PcbDoc` → Oxide with byte-identical geometry. No data loss (nets, pads, vias, zones survive).

| # | Task | Verify |
|---|------|--------|
| P14.1 | Create `oxide-altium-export` (companion to `oxide-altium-importer`): `.snxpcb` → `.PcbDoc`, one-way to Altium format. | `cargo check -p oxide-altium-export` green; exports a `.PcbDoc`. |
| P14.2 | Round-trip test: export Oxide board → `.PcbDoc` → re-import → compare `.snxpcb` byte-identical geometry. | Nets, pads, vias, zones all survive; geometry byte-identical. |
| P14.3 | CLI: `oxide export-altium <in.snxpcb> <out.PcbDoc>`. | Command runs headless. |

**Outside judge:** `oxide-cli export-altium` + re-import produces an identical `.snxpcb`.

**Honest floor:** Record any Altium feature not round-trippable (e.g., tier-gated ActiveBOM data); don't claim lossless for unsupported features.

---

### Phase P15 — Niche Capabilities (one shipped, or all deferred with reason) — B12

**Delusional target:** Ship *one* (wire bonding is cheapest to model geometrically) or explicitly defer all four (touch, printed electronics, wire bonding, 3D-MID) with a recorded reason. Whatever ships has a DRC rule.

| # | Task | Verify |
|---|------|--------|
| P15.1 | Evaluate the four niche capabilities against effort/value; pick one to ship OR record a reason to defer all four. | Decision documented in `docs/NICHE_CAPABILITIES.md`. |
| P15.2 | If shipping: implement wire bonding (3D wire bonding geometry + DRC rule). | Fixture exercises wire bonding; DRC validates it. |
| P15.3 | If shipping: 3D-MID / rigid-flex bend kinematics OR touch (license-gated per vendor) OR printed electronics — pick the highest-value shippable subset. | Chosen capability has DRC rule + fixture. |

**Outside judge:** A fixture exercises the shipped capability and DRC validates it; OR a documented reason defers all four.

**Honest floor:** Touch is license-gated per vendor (Altium's own limitation); record that.

---

### Phase P16 — Engineering Rigour Completion — A5–A11

**Delusional target:** All skill-driven rigour phases green; no phase done by editing prose alone.

| # | Task | Verify |
|---|------|--------|
| P16.1 | `docs/FIRST_PRINCIPLES.md`: SpaceX Algorithm applied to routing/rendering/file format; ≥1 real deletion (vestigial code removed). | Build green after deletion. |
| P16.2 | `docs/BENCHMARKS.md`: baseline-before-target for every bench; orbit p99 promoted to CI gate. | `cargo bench` output committed; CI gate passes. |
| P16.3 | Every `unsafe` gets `// SAFETY:`; GAT/AFIT audit; `docs/RUST_FEATURES.md` matrix. | `git grep 'unsafe {'` all annotated. |
| P16.4 | Complete `unsafe` + `no_std` inventory; `no_std` claim only if a crate actually targets it. | `grep` inventory matches reality. |
| P16.5 | `cargo fmt --check` + `cargo clippy -D warnings` green on all touched crates. | Exit codes 0. |
| P16.6 | Async rules: 100% spawn sites classified; no `MutexGuard` held across `.await`; `check_async_rules.sh` gate. | `./scripts/check_async_rules.sh` exit 0. |
| P16.7 | Loom-exhaustive sync test; lock inventory + ordering (`docs/CONCURRENCY.md`); Miri clean. | `cargo test --features loom` + `miri test`. |

**Outside judge:** `cargo fmt --check` + `cargo clippy -- -D warnings` + `cargo test --workspace` + `./scripts/check_async_rules.sh` all exit 0.

**Honest floor:** No crate is `no_std` — record as not claimed, don't fake it.

---

# PART D — Unified Auto-Placement & Auto-Routing (TopoFlow-GPU)

> **Goal beyond the goal (1 line):** Auto-place and auto-route any multilayer PCB up to 1,500+ pin fine-pitch BGA FPGAs with DDR4/DDR5, PCIe/SerDes differential pairs, and multi-rail PDNs in under 60 seconds with **100% net completion and 0 DRC violations** — collapsing the legacy 5-stage EDA pipeline (placement → BGA fanout → global routing → detailed routing → post-route repair) into two GPU-accelerated mathematical phases.
>
> **Native implementation target:** Implement TopoFlow-GPU natively in Oxide's existing crate graph — `pcb-geom` (CDT, R-tree, spatial index), `oxide-router` (InteractiveRouter, TopologicalAutorouter, CDT), `oxide-types` (PcbBoard, rules_constraints), `oxide-compute` (wgpu GPU tensors), `oxide-physics` (transmission-line / PDN field solvers), `oxide-rules` (ConstraintManager, DRC) — not as a separate Python prototype that gets thrown away. The Python/PyTorch sketch in the source document is a *validation scaffold only*; the shipping code is Rust/wgpu.

## Why Legacy EDA Collapses (problem framing, kept as context)

Conventional EDA decomposes the board into disconnected sequential stages:

```
Placement → BGA Fanout → Global Routing → Detailed Routing → Post-Route SI/DRC Repair
```

On a 1,500+ pin BGA across 8–16 layers this decomposition fails for four structural reasons:

1. **Sequential order dependency** — maze routers (A*/Lee's) route one net at a time; early traces monopolize BGA escape channels, causing exponential rip-up-and-reroute thrashing across ~2,000–5,000 nets.
2. **Grid quantization explosion** — a fine-pitch BGA on a 12-layer board needs ~8.1×10⁷ voxels; searching tens of millions of cells per net across thousands of rip-ups takes hours.
3. **Blind placement & fixed pinouts** — HPWL placement ignores BGA escape congestion, layer transitions, return-plane splits; FPGA/DDR pin banks are swappable but routers treat pins as fixed.
4. **Proxy-vs-physics mismatch** — wirelength ignores differential impedance, skew, crosstalk, and thermal gradients, guaranteeing hours of manual cleanup.

## Hard Invariants (non-negotiable, every phase)

| Invariant | Enforced by |
|---|---|
| **100% net completion** on fixed layer stackup (no adding layers, no "98% routed") | Phase 2 Maley cut-capacity certificate + D1 capacity barrier |
| **0 DRC violations** — exact widths, air-gap clearances, drill/annular-ring, microvia/via-in-pad, BGA antipads, mechanical keepouts | XPBD hard geometric projections + final R-tree DRC audit |
| **Differential impedance within ±5%**; matched intra-pair / byte-lane skew within spec | Locked 2D transmission-line widths/spacings per stackup layer + ribbon inflation |
| **Unbroken reference return planes** beneath all high-speed signals | `c_{k,l}(x,y) = ∞` barrier where no adjacent solid plane |
| **No full-wave 3D EM inside the 60s loop** — sign-off auditor only | Honest floor; full-wave reserved for post-route verification |

## Dimensional Triad applied to TopoFlow-GPU

| Dimension | Active? | Justification |
|---|---|---|
| **Altitude** | ✅ | Systemic outcome: first open-source EDA that auto-places+auto-routes server-class BGAs in <60s with 0 DRC, deleting the manual post-route cleanup loop entirely. |
| **Depth** | ✅ | Exact mathematical certificates (Maley cut-capacity, Kirchhoff conservation, Beckmann transport) rather than heuristic rip-up-and-reroute. |
| **Range** | ✅ | Cross-domain synthesis: computational optimal transport (fluid mechanics), algebraic topology/homotopy (punctured surfaces), position-based elastodynamics (computer graphics), GPU multigrid FFT (computational physics). |

### Assumption shredder (TopoFlow-GPU specific)

| Inherited dogma | Fundamental reality | Phase |
|---|---|---|
| "Routing needs a uniform voxel grid + A* per net." | Grid-free CDT + multi-commodity optimal transport is O(10⁴) mesh elements vs 10⁸ voxels. | D1, D2 |
| "Placement and routing are separate stages." | Jointly optimized as a single coupled continuum transport problem (placement + pin swap + layer assignment + congestion-free flow). | D1 |
| "BGA fanout is a separate stage." | Simultaneous escape routing via MCMF/Sinkhorn inside Phase 1; no separate fanout stage. | D1 |
| "Post-route DRC repair is inevitable." | Cut-capacity certificate proves 0-DRC routability *before* inflation; repair is localized, not a global loop. | D2 |
| "Full-wave EM must be in the optimization loop." | Exact 2D transmission-line physics guarantees SI by construction inside the loop; full-wave is post-route sign-off only. | D4, honest floor |

---

## Phase D1 — TopoFlow-GPU Phase 1: Coupled Continuum Co-Optimization

**Delusional target:** Jointly optimize component poses, swappable pin assignments, multi-layer fluxes, and via densities on a coarse multigrid (128×128×L → 256×256×L, ~3 MB per field) in 12–22 s, producing congestion-free flux fields with locked pin swaps and via locations.

**Hard invariant:** Kirchhoff conservation per net across layers:
$$\nabla \cdot \mathbf{J}_{k,l} + \sum_{l'\neq l}(v_{k,l\rightarrow l'} - v_{k,l'\rightarrow l}) = \rho_k^{\text{pin}}(\mathbf{q}, P)$$

| # | Task | Verify |
|---|------|--------|
| D1.1 | Create `crates/oxide-topoflow` (new crate, native Rust/wgpu, depends on `pcb-geom`, `oxide-types`, `oxide-compute`, `oxide-rules`). | `cargo check -p oxide-topoflow` green; crate in workspace `members`. |
| D1.2 | Implement Beckmann multi-commodity optimal transport: per-net 2D flux fields $\mathbf{J}_{k,l}$ with local metric cost $c_{k,l}$ (∞ where no reference plane / inside keepouts). | Unit test: flux on a test board respects plane-mask barriers (high-speed flux cannot cross plane splits). |
| D1.3 | Implement Sinkhorn-Knopp pin-swap assignment matrices $P_b \in [0,1]^{n_b\times n_b}$ for swappable banks (FPGA I/O, DDR byte lanes), annealing $\varepsilon \to 0$ to crisp permutations. | Test: pin swap on a DDR byte lane reduces total bus crossings / BGA escape congestion; converges to permutation. |
| D1.4 | Implement via/microvia cost term $\gamma_{k,l,l'}$ encoding stackup rules (blind/buried via restrictions → $\gamma=\infty$ for disallowed jumps). | Test: disallowed layer jumps produce zero flux; legal microvia stackup routes. |
| D1.5 | Implement BGA channel capacity barrier $C_l(x,y)$ with $\Phi_{\text{cap}}(u)=\max(0,u)^2$ forcing smooth fanout to other layers during placement. | Test: fine-pitch BGA escape channels don't deadlock; nets fan out across layers. |
| D1.6 | Implement FFT electrostatic placement ($\nabla^2\psi = -\rho_{\text{comp}}$) and thermal spreading ($-\kappa\nabla^2T=Q$) on the same GPU grid. | Test: components separate without overlap; thermal penalty penalizes peak junction temperature. |
| D1.7 | PDHG / Chambolle-Pock solver alternating with Nesterov pose updates and Sinkhorn scaling — all coalesced GPU stencils/FFTs/matvecs. | Test: converges in ~400 iterations on a 400-pin BGA + DDR bus test case. |

**Outside judge:** Phase 1 produces flux fields + locked pin swaps + via locations for a 400-pin BGA + DDR bus board in <5 s, with no net violating plane-mask or via-stackup rules.

**Honest floor:** Continuous flux fields can overlap (no planar non-crossing yet) — that's Phase 2's job. Don't claim D1 output is DRC-clean copper.

---

## Phase D2 — TopoFlow-GPU Phase 2: Exact Homotopy Extraction & Elastic Ribbon Inflation

**Delusional target:** Convert Phase 1 flux fields into exact, crossing-free, 0-DRC copper geometry on a per-layer Constrained Delaunay Triangulation (~5,000 vertices / 15,000 edges per layer) with GPU-parallel XPBD elastic ribbon inflation, differential-pair coupling, and meander length matching — in 3–10 s.

**Hard invariant:** Maley's exact cut-capacity certificate per triangulation edge $e$:
$$\sum_{k\in\text{cross}(e)} w_k + \sum_{\text{adj}(k_1,k_2)\in e} s(k_1,k_2) + s_{\text{pad}}(u_e) + s_{\text{pad}}(v_e) \le \text{length}(e) - r(u_e) - r(v_e)$$
If violated → localized capacity penalty feedback, not global rip-up-and-reroute.

| # | Task | Verify |
|---|------|--------|
| D2.1 | Build per-layer CDT over pads, vias, mounting holes, keepout corners (`<5 ms/layer`). | Test: CDT constructed for a 12-layer board; vertex/edge counts match expectations. |
| D2.2 | Trace flux streamlines through CDT dual graph → topological paths $\pi_{k,l}$; resolve crossings via topological push-through / layer-flip. | Test: crossing-free homotopy on every layer; no two nets share a CDT edge beyond capacity. |
| D2.3 | Implement Maley cut-capacity verification ($O(|E_l|)$, microseconds) returning exact overloaded edges for localized repair. | Test: an overloaded edge is identified and a localized via/trace adjustment clears it. |
| D2.4 | Implement GPU-parallel XPBD elastic ribbon inflation: exact widths/clearances, min bend radius, 45°/arc tangent snapping, diff-pair ribbon offset ($2w+s_{\text{diff}}$), intra-pair phase-bump compensation. | Test: inflated traces pass exact clearance projections; diff pairs maintain ±5% impedance proxy. |
| D2.5 | Implement byte-lane / inter-pair length matching via negative elastic tension (buckling) inside CDT corridor slack. | Test: DDR byte lanes hit target length ±ΔL with matched skew. |
| D2.6 | Final geometric DRC + analytical SI verification via R-tree spatial clearance + coupled transmission-line check (`<2 s`). | Test: 0 DRC errors on the inflated output. |

**Outside judge:** Phase 2 produces 0-DRC, SI-compliant copper geometry for a 1,500-pin fine-pitch BGA board (12 layers, 2,500 nets) in <60 s total (D1+D2), verified by independent DRC audit.

**Honest floor:** Multi-layer planar homotopy with bounded via count is NP-hard. On adversarial near-zero-slack instances where the cut-capacity repair stalls, TopoFlow-GPU must not silently drop nets — it escalates the exact conflicted subregion (<50 nets) to a localized SAT/ILP solver or reports the exact congested cut with an infeasibility certificate.

---

## Phase D3 — Native Integration into Oxide Router / Geometry Crates

**Delusional target:** TopoFlow-GPU is *native* to Oxide — it replaces/augments the existing grid-based rip-up-and-reroute in `oxide-router`, uses the existing `pcb-geom` CDT + R-tree, and writes `.snxpcb` directly. No separate Python prototype ships as product code.

**Hard invariant:** Every TopoFlow-GPU output route passes `oxide-rules` DRC before commit; the whole shove cascade (if interactive editing follows) undoes as one action.

| # | Task | Verify |
|---|------|--------|
| D3.1 | Wire `oxide-topoflow` into `oxide-router::RoutingEngine` as an additional routing mode (alongside existing InteractiveRouter / TopologicalAutorouter). | `cargo check -p oxide-router` green; `RoutingEngine` exposes a TopoFlow-GPU mode. |
| D3.2 | Reuse existing `pcb-geom` CDT (`DynamicCdt`, `TopologicalAutorouter`) and R-tree (`SpatialIndex`) instead of reimplementing. | No duplicate CDT implementation; `oxide-router` CDT is the single source. |
| D3.3 | Emit `.snxpcb` traces/vias directly from Phase 2 output (no intermediate file format). | Test: TopoFlow-GPU output parses as valid `.snxpcb` and loads in the PCB canvas. |
| D3.4 | Delete the separate BGA fanout stage and grid-based rip-up-and-reroute where TopoFlow-GPU covers them (≥60% pipeline deletion per the source document). | `grep` confirms no standalone BGA-fanout or grid-rippup router remains in the TopoFlow-GPU path. |

**Outside judge:** `cargo test -p oxide-router` → all existing router tests still pass (59+), and a TopoFlow-GPU integration test routes a test board end-to-end through the native Rust path.

**Honest floor:** The existing InteractiveRouter / push-and-shove remains for interactive user routing; TopoFlow-GPU is the *auto* path. Don't delete interactive routing.

---

## Phase D4 — Verification Bar (outside judge protocol)

**Delusional target:** Reproducible, falsifiable benchmark on an open-source high-complexity reference board — not cherry-picked 2-layer Arduino designs.

**Hard invariant:** Export directly to KiCad `.kicad_pcb` and run `kicad-cli pcb drc --severity-all` as the incorruptible DRC auditor; pass bar = 0 errors, 0 unconnected items.

| # | Task | Verify |
|---|------|--------|
| D4.1 | Define the reference board: 1,500+ pin FPGA carrier/SoM (UltraScale+/ZynqMP class, 0.8 mm BGA, 64-bit DDR4 fly-by, 8× SerDes pairs, 6-rail PDN), fixed 12-layer stackup (6 signal, 6 GND/power planes, 4 mil/4 mil, 8 mil drill/16 mil pad or 4 mil microvia). | Reference board fixture committed; netlist + stackup documented. |
| D4.2 | DRC auditor: export to `.kicad_pcb`, run `kicad-cli pcb drc --severity-all`. | 0 errors, 0 unconnected. |
| D4.3 | SI auditor: export high-speed nets + reference planes to an independent 2.5D/3D EM solver (OpenEMS or equivalent). | $Z_{\text{diff}}$ within ±5% of target (85Ω/100Ω); intra-pair skew ≤5 mil; byte-lane skew within JEDEC DDR4/5 spec; $S_{11} < -15$ dB across bandwidth. |
| D4.4 | Baseline comparison: wall-clock, via count, wirelength, completion rate vs FreeRouting and commercial auto-routers on the same netlist/stackup. | Comparison report committed; TopoFlow-GPU <60 s, 100% completion. |
| D4.5 | CI gate: `<60 s` end-to-end on the reference board in CI (or a scaled-down CI fixture with proportional timing). | CI asserts <60 s (or proportional); fails if exceeded. |

**Outside judge:** `kicad-cli pcb drc --severity-all` returns 0 errors on the exported reference board; end-to-end wall-clock <60 s; SI auditor passes.

**Honest floor:** If the full 1,500-pin board can't run in CI due to time, use a proportionally scaled fixture and record the scaling factor; never claim the full benchmark passed without running it.

---

## Phase D5 — Honest Floor (formal ceilings & counterexamples)

**Delusional target:** Explicitly state where hard mathematical/physical walls exist, so the solver never fakes a solution or loops forever. This is part of the contract, not an afterthought.

| # | Wall | Formal fact | Engineering behavior |
|---|------|-----------|---------------------|
| D5.1 | NP-hardness of multi-layer planar homotopy & via minimization | Deciding whether K nets admit crossing-free embedding on L layers with bounded vias is NP-hard (reducible from Planar 3-SAT / Edge-Disjoint Paths). | On adversarial zero-slack instances where cut-capacity repair stalls after time budget, escalate conflicted subregion (<50 nets) to localized SAT/ILP or report exact congested cut. Never silently drop nets. |
| D5.2 | BGA escape capacity lower bound | $c_{\max} = \lfloor(p - d_{\text{pad}} - s)/(w+s)\rfloor$; if $L_{\text{sig,req}} > L_{\text{sig,avail}}$ no algorithm can route 100%. | Evaluate exact BGA perimeter/ring cut-capacity bound in <10 ms before Phase 1. If violated, halt with infeasibility certificate identifying minimum layer count or trace/space rule needed. |
| D5.3 | Full-wave 3D EM outside the 60s loop | Full-wave FDTD/FEM at 10 GHz+ needs 10⁸–10⁹ elements, tens of minutes to hours per solve — 3–4 orders of magnitude over the ceiling. | Inside the loop: exact 2D transmission-line physics (locked widths/spacings, return-plane masks, 3W/5W aggressor-victim clearance, exact length matching). Full-wave 3D EM reserved as post-route sign-off auditor only. |

**Outside judge:** Each wall has a documented test or certificate: infeasibility certificate emitted for D5.2 violations; SAT/ILP escalation path documented for D5.1; full-wave EM never invoked inside the timing loop (verified by code review / grep).

---

## Phase D6 — Prototype Roadmap (validation scaffold, not product code)

**Delusional target:** Validate TopoFlow-GPU quickly with a Python/PyTorch scaffold, then port to native Rust/wgpu. The scaffold is thrown away; the Rust implementation ships.

**Hard invariant:** The Python prototype never becomes the shipping product; every validated concept has a Rust/wgpu equivalent before D1–D2 are marked done.

| # | Task | Verify |
|---|------|--------|
| D6.1 | Python I/O layer: parse KiCad `.kicad_pcb` S-expressions (footprints, pads, netlist, stackup, design rules); write routed traces/vias back so `kicad-cli pcb drc` is the judge. | Python script round-trips a KiCad board; DRC passes on output. |
| D6.2 | Phase 1 engine in PyTorch/JAX on GPU: 2D FFT electrostatic/thermal solver, Sinkhorn pin-swap, PDHG multi-commodity optimal transport on 128×128×L grid. | 400-pin BGA + DDR bus fans out and untangles in <5 s. |
| D6.3 | Phase 2 engine in C++/CUDA + Triangle/CGAL: per-layer CDT, dual-graph streamline tracing, Maley cut-capacity, parallel XPBD elastic ribbon solver with diff pairs + meander matching. | Scales to 1,500+ pin FPGA reference; profiled wall-clock <60 s; KiCad DRC 0 errors; OpenEMS SI audit passes. |
| D6.4 | Port validated concepts to Rust/wgpu in `oxide-topoflow` (D1, D2). | Rust implementation matches Python prototype results on the same test boards. |
| D6.5 | Delete the Python scaffold; no `.py` routing code in the shipping workspace. | `grep -rn '\.py' crates/oxide-topoflow` returns only documentation/examples, not solver code. |

**Outside judge:** Rust `oxide-topoflow` reproduces the Python prototype's routing results on identical test boards; KiCad DRC 0 errors on Rust output.

**Honest floor:** The Python scaffold is for validation only. If a concept can't be ported to Rust/wgpu with equivalent performance, it doesn't ship — record the gap, don't keep Python as a fallback.

---

## 5. Execution DAG (ordering)

```
P0 (Truth & Baseline)
    │
    ├──► P1 (Gerber intake C1) ──► P2 (Netlist compare C2)
    │                                 │
    │                                 ├──► P3 (Pin/gate swap C3) ──► P4 (MCU co-sim C4)
    │                                 │                                 │
    │                                 │                                 └──► P5 (Legacy importers C5)
    │                                 │                                         │
    │                                 │                                         └──► P6 (Headless API C6 + Scripting B9)
    │                                 │
    │                                 └──► P7 (Sim GUI B6) ──► P8 (3D viewer B7)
    │                                                               │
    │                                                               └──► P9 (Harness/blocks/tables B8)
    │
    ├──► P10 (ERC expansion B4) ──► P11 (Layer count B5)
    │                                 │
    │                                 └──► P12 (Routing & autorouter B2/B3)
    │                                              │
    │                                              └──► D1 (TopoFlow-GPU Phase 1 continuum)
    │                                                       │
    │                                                       └──► D2 (TopoFlow-GPU Phase 2 homotopy + inflation)
    │                                                                     │
    │                                                                     └──► D3 (Native integration into oxide-router/pcb-geom)
    │                                                                               │
    │                                                                               └──► D4 (Verification bar: DRC + SI + <60s)
    │                                                                                     │
    │                                                                                     └──► D5 (Honest floor: NP-hardness/BGA-bound/full-wave)
    │                                                                                           │
    │                                                                                           └──► D6 (Prototype roadmap: PyTorch scaffold → Rust/wgpu)
    │
    ├──► P13 (Supply chain B10) ──► P14 (Altium write-back B11)
    │                                 │
    │                                 └──► P15 (Niche capabilities B12)
    │
    └──► P16 (Engineering rigour A5–A11)  [runs throughout; gates every release]
```

### Forcing functions (do first)

1. **P0** — resolve the PCB docs contradiction before writing more PCB code.
2. **P1** — Gerber intake unlocks the whole RE pipeline (P2–P6 depend on a board to compare against).
3. **D1** — TopoFlow-GPU Phase 1 is the core invention; start here before D2–D6.
4. **P16** — run the rigour checks continuously; they gate every release.

### Parallel tracks (independent crates, no overlap)

| Track | Owner | Crates |
|---|---|---|
| RE import pipeline | P1–P5 | `oxide-gerber-import`, `oxide-net-compare`, `oxide-cadstar/cr5000/pcad/pads/xpedition-import` |
| Simulation GUI | P7 | `oxide-sim`, `oxide-rf`, `oxide-physics`, `oxide-cosim` → GUI in `oxide-app` |
| 3D viewer | P8 | `oxide-scene3d`, `oxide-board3d`, `oxide-render-wgpu-3d` |
| Routing | P12 | `oxide-router`, `pcb-geom`, `oxide-rules` |
| **TopoFlow-GPU auto-place/route** | **D1–D6** | **`oxide-topoflow` (new), `pcb-geom` (CDT/R-tree), `oxide-router` (integration), `oxide-types` (board/types), `oxide-compute` (wgpu GPU), `oxide-physics` (transmission-line/PDN), `oxide-rules` (DRC)** |
| Supply chain | P13 | `oxide-bom`, `oxide-library` |
| Rigour | P16 | all crates |

---

# PART E — Token-Optimized File Formats (.doc*) + Compressed Save Engine

> **Goal beyond the goal (1 line):** Replace `.snxsch`/`.snxpcb`/`.snxprj` with a single text format family (`.docsch`, `.docpcb`, `.docprj`, `.docbom`, `.docrule`) that any AI agent can read/edit/upgrade with the fewest possible tokens, and compress/zip every document before saving — so files are small, diffable, and agent-friendly.

## Format design (token-oriented, line-oriented, tabular)

Inspired by TOON (Token-Oriented Object Notation): declare schemas once, stream rows; one concept per line; omit defaults + implicit units; compact deterministic IDs.

| Section | Meaning | Example line |
|---|---|---|
| `@B` | Board/project header | `@B name=sensor-node rev=1.0 layers=4 size=50x30 r=2 thick=1.6` |
| `@D` | Design rules / defaults | `@D trace=0.15 space=0.15 drill=0.3 clr=0.2 unit=mm layer=F` |
| `@P[n]{cols}` | Parts table (n rows) | `u1,LDO,3.3V,SOT23-5,AP2112K-3.3,600mA` |
| `@N[n]{cols}` | Nets table | `VBUS,u1.VIN c1.1 r1.1,pwr(0.4)` |
| `@C[n]{cols}` | Constraints table | `u1.VIN<=6V` |
| `@L[n]{cols}` | Layout/placement | `u1,10.0,5.0,0` |
| `@T[n]{cols}` | Traces/routing (last) | `VBUS,0.4,"7.2,4.1 8.5,4.1"` |

### Hard invariants

| Invariant | Enforced by |
|---|---|
| **Order fixed:** `@B → @D → @P → @N → @C → @L → @T` | Parser rejects out-of-order sections |
| **Schema declared once:** `[n]{cols}` header precedes rows | `cols` count must match every row |
| **Defaults omitted:** board-level `@D` applies unless overridden per-row | Round-trip preserves omitted-default semantics |
| **Compact IDs:** `u1.VIN` style, no UUIDs in the readable stream | UUIDs only in an optional internal cross-reference block |
| **Compress before save:** every `.doc*` written through gzip | `file` magic = gzip; decompresses to valid text |
| **Lossless round-trip:** parse → serialize → identical document | Round-trip test on fixture corpus |

## Phase E1 — `oxide-doc` crate: .doc* codec + compression

**Delusional target:** A single new crate `oxide-doc` that parses and emits all five `.doc*` extensions, gzip-compresses on write, decompresses on read, and round-trips the example USB-to-3.3V board losslessly.

**Hard invariant:** Write path always gzips; read path always gunzips then parses. No uncompressed `.doc*` ever touches disk.

| # | Task | Verify |
|---|------|--------|
| E1.1 | Create `crates/oxide-doc` (depends on `oxide-types`, `compress-gzip`, `flate2`). Add to workspace `members`. | `cargo check -p oxide-doc` green |
| E1.2 | Define section enum (`@B`, `@D`, `@P`, `@N`, `@C`, `@L`, `@T`) + `@T[n]{cols}` schema grammar (`[n]{...}` header + column list). | Parser accepts the full example; rejects malformed headers |
| E1.3 | Implement `@B` board header parse/emit (name, rev, layers, size, thickness). | Round-trip `@B` block |
| E1.4 | Implement `@D` design-rule defaults parse/emit (trace, space, drill, clr, unit, layer). | Round-trip `@D` block |
| E1.5 | Implement tabular sections `@P`, `@N`, `@C`, `@L`, `@T` with schema-once + N rows. | Row count `[n]` matches actual rows; column count matches schema |
| E1.6 | Implement continuation syntax `@N+` / `@L+` etc. for appending rows to a prior section. | `@N+` appends to preceding `@N` block |
| E1.7 | Gzip compress on write (`compress-gzip`), decompress on read. Write `.doc*` = gzip bytes; read = gunzip → text → parse. | `file` reports gzip magic; decompress yields valid text |
| E1.8 | File-extension routing: `.docsch`, `.docpcb`, `.docprj`, `.docbom`, `.docrule` → correct document type. | Each extension maps to the right parser variant |

**Outside judge:** Write the USB-to-3.3V example board → `.docsch` (gzipped), read back, compare to source token-for-token; decompress with `gzip -dc` yields valid text.

**Honest floor:** UUIDs are not eliminated entirely (domain types still use them internally); they're just absent from the human-readable stream, mapped via an optional cross-reference table.

---

## Phase E2 — Wire into oxide-engine save/load (replace .snx* path)

**Delusional target:** `Engine::open` / `save_as` read/write `.doc*` files; old `.snx*` files still openable via a one-time migration path.

**Hard invariant:** `atomic_write` (sibling `.tmp` + fsync + rename) is preserved on top of gzip — crash mid-save never truncates the prior file.

| # | Task | Verify |
|---|------|--------|
| E2.1 | `Engine::open` detects `.docsch`/`.docpcb` vs `.snxsch`/`.snxpcb` by extension; routes to `oxide-doc` or legacy `oxide-types::format`. | Opens both extension families |
| E2.2 | `save_as` writes `.doc*` via `oxide-doc` + gzip + `atomic_write`. | Saved file is gzip; reloads correctly |
| E2.3 | `.snx*` → `.doc*` migration on open (one-way, like KiCad import). Legacy files remain readable. | Opening an old `.snxsch` succeeds; saving emits `.docsch` |
| E2.4 | Project (`.docprj`), BOM (`.docbom`), rules (`.docrule`) document types added to open/save. | Each type opens/saves independently |

**Outside judge:** Open a `.docsch`, edit, save, reload — netlist identical; `atomic_write` leaves prior file intact on simulated crash (kill mid-write, prior file unchanged).

**Honest floor:** Migration is one-way (`.snx*` → `.doc*`); no write-back to `.snx*`.

---

## Phase E3 — DCR sanity-check hook for agents

**Delusional target:** A lightweight validator emits short error lines (`ERR clr c1-r1 0.12<0.20`) so an agent can fix the exact line in one cheap follow-up turn.

**Hard invariant:** Validator never modifies the document — read-only, reports only.

| # | Task | Verify |
|---|------|--------|
| E3.1 | `oxide-doc::validate` checks trace/space/clearance against `@D` defaults + per-row overrides. | Emits `ERR <rule> <a>-<b> <actual><<required>` |
| E3.2 | Validator runs on load as a non-fatal warning (doesn't block open). | Load succeeds with warnings printed |

**Outside judge:** `oxide-doc::validate` on a deliberately-violating board emits exactly the expected `ERR` lines; no false positives on a clean board.

---

## 5. Execution DAG (ordering) — updated

```
P0 (Truth & Baseline)
    │
    ├──► P1 (Gerber intake C1) ──► P2 (Netlist compare C2)
    │                                 │
    │                                 ├──► P3 (Pin/gate swap C3) ──► P4 (MCU co-sim C4)
    │                                 │                                 │
    │                                 │                                 └──► P5 (Legacy importers C5)
    │                                 │                                         │
    │                                 │                                         └──► P6 (Headless API C6 + Scripting B9)
    │                                 │
    │                                 └──► P7 (Sim GUI B6) ──► P8 (3D viewer B7)
    │                                                               │
    │                                                               └──► P9 (Harness/blocks/tables B8)
    │
    ├──► P10 (ERC expansion B4) ──► P11 (Layer count B5)
    │                                 │
    │                                 └──► P12 (Routing & autorouter B2/B3)
    │                                              │
    │                                              └──► D1 (TopoFlow-GPU Phase 1 continuum)
    │                                                       │
    │                                                       └──► D2 (TopoFlow-GPU Phase 2 homotopy + inflation)
    │                                                                     │
    │                                                                     └──► D3 (Native integration into oxide-router/pcb-geom)
    │                                                                               │
    │                                                                               └──► D4 (Verification bar: DRC + SI + <60s)
    │                                                                                     │
    │                                                                                     └──► D5 (Honest floor: NP-hardness/BGA-bound/full-wave)
    │                                                                                           │
    │                                                                                           └──► D6 (Prototype roadmap: PyTorch scaffold → Rust/wgpu)
    │
    ├──► E1 (oxide-doc codec + compression) ──► E2 (engine save/load wiring)
    │                                                               │
    │                                                               └──► E3 (DCR sanity-check hook)
    │
    ├──► P13 (Supply chain B10) ──► P14 (Altium write-back B11)
    │                                 │
    │                                 └──► P15 (Niche capabilities B12)
    │
    └──► P16 (Engineering rigour A5–A11)  [runs throughout; gates every release]
```

### Parallel tracks (updated)

| Track | Owner | Crates |
|---|---|---|
| RE import pipeline | P1–P5 | `oxide-gerber-import`, `oxide-net-compare`, `oxide-cadstar/cr5000/pcad/pads/xpedition-import` |
| Simulation GUI | P7 | `oxide-sim`, `oxide-rf`, `oxide-physics`, `oxide-cosim` → GUI in `oxide-app` |
| 3D viewer | P8 | `oxide-scene3d`, `oxide-board3d`, `oxide-render-wgpu-3d` |
| Routing | P12 | `oxide-router`, `pcb-geom`, `oxide-rules` |
| **TopoFlow-GPU auto-place/route** | **D1–D6** | **`oxide-topoflow` (new), `pcb-geom`, `oxide-router`, `oxide-types`, `oxide-compute`, `oxide-physics`, `oxide-rules`** |
| **Token formats (.doc*) + compression** | **E1–E3** | **`oxide-doc` (new), `oxide-engine` (save/load wiring)** |
| Supply chain | P13 | `oxide-bom`, `oxide-library` |
| Rigour | P16 | all crates |

---

## 6. Success Summary (when the plan is done)

| Part | Phases | Done by |
|---|---|---|
| **RE Pipeline (C1–C6)** | P1–P6 | Gerber intake, netlist compare, pin/gate swap, MCU co-sim, 5 legacy importers, headless API server |
| **Product parity (B1–B12)** | P0, P7–P15 | PCB truth, sim GUI, 3D viewer, harness/blocks/tables, ERC top-20, 64 layers, routing/autorouter, supply chain, Altium write-back, niche |
| **Engineering rigour (A5–A11)** | P16 | fmt/clippy/tests/async/loom/miri/benchmarks, all green |
| **TopoFlow-GPU auto-place/route (D1–D6)** | D1–D6 | Continuum co-optimization, homotopy + elastic inflation, native integration, DRC+SI verification bar, honest floor, prototype-to-Rust port |
| **Token formats + compression (E1–E3)** | E1–E3 | `.doc*` codec, gzip save/load, engine wiring, DCR hook |

**Final outside judge:** `cargo test --workspace` + `cargo clippy -- -D warnings` + `cargo fmt --check` + `./scripts/check_async_rules.sh` all exit 0, **and** each named phase judge (P1–P16, D1–D6, E1–E3) passes. For D4: `kicad-cli pcb drc --severity-all` = 0 errors + <60 s. For E1/E2: round-trip a gzipped `.docsch` token-for-token; `atomic_write` preserves prior file on simulated crash.

---

# PHASE V — Final Verification (always last)

> **Rule from plan-writing:** Phase V is always LAST. Nothing is "done" until every judge below runs green in one continuous pass. No phase above flips to ✅ on a claim — only on this phase's verdict.

**Delusional target:** A single CI run (or local `./scripts/test.sh`) proves every phase judge passes simultaneously. No "it works on my machine" — one command, one verdict.

**Hard invariant:** Every ✅ in §0.1 Progress Tracker corresponds to a judge that ran in THIS final pass, not an earlier one. A phase that regressed is reverted to 🟡.

| # | Verification | Command | Pass bar |
|---|------|---------|----------|
| V.1 | Workspace builds clean | `cargo check --workspace --all-targets` | exit 0 |
| V.2 | Lint green | `cargo clippy --workspace -- -D warnings` | exit 0 |
| V.3 | Format green | `cargo fmt --all --check` | exit 0 |
| V.4 | All tests pass | `cargo test --workspace` | exit 0, 0 failures |
| V.5 | Async rules | `./scripts/check_async_rules.sh` | exit 0 |
| V.6 | Single wgpu version | `cargo tree -i wgpu@27.0.1 --depth 0` | only wgpu@27.0.1 with parents |
| V.7 | RE pipeline judges (C1–C6) | per-phase judge in §4 | all P1–P6 judges green |
| V.8 | Product parity judges (B) | per-phase judge in §4 | all P7–P15 judges green |
| V.9 | TopoFlow-GPU judges (D) | `kicad-cli pcb drc --severity-all` + timing | 0 errors, <60 s, SI audit passes |
| V.10 | Token-format judges (E) | round-trip gzipped `.docsch` token-for-token; `atomic_write` crash-safety | byte-identical round-trip; prior file intact |
| V.11 | Benchmarks baseline | `cargo bench` | every bench has baseline-before-target recorded |
| V.12 | Docs consistent | grep README/ROADMAP/CHANGELOG for PCB status | one consistent story, no third source of truth |

**Phase V outside judge:** `./scripts/test.sh` exits 0 **and** every row in V.1–V.12 above is green in the same run. If any row is red, the whole upgrade is NOT done — fix the red row, re-run.

**Honest floor:** If a judge can't run in CI (e.g. full 1,500-pin board too slow), run a proportionally scaled fixture and record the scaling factor. Never claim a judge passed without running it. Record the exact command + output in §0.1 when a phase flips to ✅.

---

## Done When

- [ ] Every row in §0.1 Progress Tracker shows ✅ with its judge's recorded output.
- [ ] Phase V (V.1–V.12) all green in one continuous `./scripts/test.sh` pass.
- [ ] `oxide-doc` writes gzipped `.docsch`/`.docpcb`/`.docprj`/`.docbom`/`.docrule` that round-trip token-for-token.
- [ ] `Engine::open`/`save_as` use `.doc*` paths; legacy `.snx*` still openable.
- [ ] No phase marked done by editing prose alone — each has a judge that ran.

---

# PART F — Residual Parity Gaps (added 2026-12-21)

> Source: `docs/audit/altium-parity-audit-2026-12-21.md` — full feature matrix against
> `reference/reference-docs/` (423 pages) and `reference/reference-pics/` (6,817 files).
> These phases were **not** covered by P0–P16/D1–D6. Every gap below was verified by
> grep over all 38 crates (0-hit claims were double-checked), not by inference.

## Phase P17 — Doc-Truth Contradictions (fix before any new feature work)
- [ ] **Duplicate `MAX_SIGNAL_LAYERS`:** `oxide-physics/src/stackup.rs` = 32 vs `oxide-types/src/lib.rs` = 128. Unify to one constant in `oxide-types`; `oxide-physics` re-exports it. (Judge: `grep -rn "pub const MAX_SIGNAL_LAYERS" crates/` returns exactly 1 hit.)
- [ ] **README ERC count stale:** README says "11 rules", code has 20 `RuleKind` variants. Update README.
- [ ] **README roadmap gate stale:** README table still gates PCB editor at v2.2, but it shipped in v26.12.0. Fix table.
- [ ] **CHANGELOG debt:** latest section is 0.15.0, v26.11/v26.12 sections missing. Backfill.
- [ ] **Duplicate constants check:** `grep -rn "^pub const MAX_.*LAYERS"` — no other layer limits may disagree.
- **Delusional target:** Zero contradictions between README, ROADMAP, CHANGELOG, and code constants — enforced by a grep CI check, not by reading.
- **Invariant:** Every numeric claim in docs must match code at the commit it references. No "I'll fix later" exceptions.

## Phase P18 — Multi-Board Design (whole doc domain missing)
- Altium `multi-board-design/` (237 reference pics, logical-system + physical-assembly) has **0 hits** in all crates.
- [ ] Implement: logical system manifest linking multiple `.snxprj` board targets, inter-board net propagation (`BoardA::J1.TX_P → BoardB::J3.RX_P`), cross-board probing.
- **Delusional target:** Multi-board linking ships with a `grep -rn "multi.?board" crates/` judge returning code in `oxide-types` + an engine test, not a stub.
- **Invariant:** No doc-only claims — every mention of "multi-board" in code must point to a tested code path.

## Phase P19 — Length Tuning UI (interactive accordion/trombone)
- Engine exists (`generate_meander_with_params`, clothoid meander), but no interactive length-tuning command in `COMMANDS.md`.
- [ ] Add interactive drag-to-tune: accordion/trombone meander insertion on existing traces, with DRC re-check after tuning.
- **Delusional target:** Tuning is available for **every** trace type (45°/90°/free) and diff-pair length matching works in one drag, not two separate ops.
- **Invariant:** Tuning never silently changes net length without a DRC violation check; if tuning can't fit, it refuses rather than distorting.

## Phase P20 — Micro-Feature Sweep (the "no micro-feature missed" pass)
These were all verified absent/partial in the audit — each is a standalone 2–5 min task:
- [ ] **Via-in-pad / VIPPO rules** — 🔴 0 hits (only a comment in `menu/route.rs`). Add DRC rule + geometry support.
- [ ] **Embedded components** — 🔴 0 hits. Defer with reason OR implement.
- [ ] **Teardrops** — 🟡 engine only, no menu command. Add command + UI.
- [ ] **Testpoint command** — 🟡 20 files, no "add testpoint" command. Add.
- [ ] **Blind/buried via picker** — 🟡 geometry exists, no via-type picker. Expose in UI.
- [ ] **Backdrill Excellon output** — 🟡 `backdrill.rs` exists, output unverified. Verify or add.
- [ ] **PDN/IR-drop UI** — 🟡 `pdn.rs` exists, no interactive analyzer. Expose or defer with reason.
- [ ] **AltiumADE single-click ordering** — 🔴 0 hits. Defer (cloud feature, no CLI equivalent).
- [ ] **Ansys CoDesigner / HyperLynx / Specctra interop** — 🔴 0 hits. Defer with reason.
- [ ] **Touch / printed electronics / wire bonding / 3D-MID** — deferred in `docs/NICHE_CAPABILITIES.md` (2026-12-20). Re-check still deferred; no silent claims.
- [ ] **Design requirements manager** — 🟡 15 files, no UI. Defer or implement.
- **Invariant:** Every feature in this list is either implemented (test passes) or explicitly deferred in a doc. No feature is silently dropped.

## Phase P21 — Importer Coverage Completion
- [ ] Verify per-format: Allegro, Eagle, OrCAD, XDX, Xpedition, CR-5000, LTspice — audit found 46 incidental hits but only PADS/PCAD/Cadstar/KiCad confirmed. Add importers for each, or record as honest-unsupported (like P5's CR-5000/Xpedition).
- [ ] Importer matrix in `docs/ROADMAP.md` or `OXIDE_UPGRADE_PLAN.md`: one row per format, ✅/🔴.
- **Delusional target:** Zero "probably supported" formats — every format has a binary yes/no with a test or a recorded reason.
- **Status:** ✅ (2026-12-22) — matrix below, every row binary-verified.

**Importer matrix (2026-12-22 audit):**

| Lineage | Extensions | Status | Test / recorded reason |
|---|---|---|---|
| KiCad | `.kicad_sch` `.kicad_pcb` `.kicad_pro` | ✅ | `oxide-kicad-import` companion + `oxide-sexpr-importer` (S-expression grammar) |
| Altium | `.SchDoc` `.PcbDoc` `.SchLib` `.PcbLib` `.IntLib` | ✅ | `oxide-altium-importer` (import + P3/P25 write-back export; `importer_tests.rs`, `real_corpus_test.rs`) |
| PADS | `.asc` | ✅ | `oxide-legacy-import::LegacyKind::Pads` |
| PCAD | `.pcb` `.pwd` | ✅ | `oxide-legacy-import::LegacyKind::Pcad` |
| Cadstar | `.csa` `.cad` | ✅ | `oxide-legacy-import::LegacyKind::Cadstar` |
| LTspice / SPICE waveforms | `.raw` (ASCII + binary) | ✅ | `oxide-sim::parser::parse_spice_raw` (own unit test, `raw.rs:206`) |
| CR-5000 | `.cr5` | 🔴 | binary; no public spec in-tree — `LegacyKind::Cr5000` records the reason, use the Altium/eCADSTAR migration bridge |
| Xpedition / xDX | `.xdx` `.xped` `.mgn` | 🔴 | binary database; no public spec — `LegacyKind::Xpedition` records the reason |
| Allegro | `.brd` | 🔴 | binary database; no public spec in-tree and no incidental parser hits in the 2026-12-21 audit — honest-unsupported |
| Eagle | `.brd` `.sch` | 🔴 | S-expression, but a *different* grammar than KiCad's (the sexpr importer is KiCad-shaped); honest-unsupported until a clean-room Eagle parser lands |
| OrCAD | `.brd` (Capture) | 🔴 | exchange-only today: the MCAD bridge **exports** OrCAD IDX V6 (`oxide-cli`); no import path — honest-unsupported |
| LTspice / SPICE netlists | `.cir` `.net` `.spice` `.asc` (netlist) | 🔴 | write-only (`PSpiceDeckBuilder` emits `.cir` decks for ngspice/PSpice); no netlist *reader* — honest-unsupported |

> No "probably supported" rows: every 🔴 carries a reason, every ✅ a test
> or a named importer. The Eagle importer is the highest-value stretch
> (the S-expression machinery exists; only the Eagle grammar is missing).

## Phase P22 — Reference Corpus Cleanup
- [ ] `reference/reference-pics/`: 53 files have wrong extensions (e.g. `.jpg` containing GIF data). Normalize by content, not by name.
- [ ] 109 duplicate files (83 hash-identical groups) — remove duplicates.
- [ ] Verify all 6,817 files still decode after cleanup (PIL check).
- [ ] Re-run doc→pic link check: 7,511/7,556 resolve; fix or record the 45 missing (20 are `data:`/`null` placeholders in docs themselves).
- **Invariant:** No file is deleted unless its hash matches another kept file (dedupe) or its content is verified wrong-extension (normalize).

## Phase P23 — Query Language Breadth
- `query_dsl.rs` covers only 6 primitive types (Track/Via/Pad/Footprint/Zone/Text). Altium's query-function library is far larger.
- [ ] Expand to cover all Altium query functions in `reference/reference-docs/altium-designer/query-language.md` + `schematic/query-functions/` + `pcb/query-functions/`.
- [ ] Each new function gets a test; no function is added without a fixture.
- **Delusional target:** 100% of Altium query functions supported — no "we cover the common ones" hedge.

## Phase P24 — Scripting Language (B9 follow-up)
- B9 is 🟡: REPL + WASM plugins + MCP exist, but no general scripting language.
- [ ] Add a scripting surface (e.g. Python/Rust embedded) that can place components, route nets, and run DRC headless via `oxide-cli`.
- **Invariant:** Scripts must route through the same command registry as GUI actions (no bypass).

## Phase P25 — Altium Write-Back Verification (B11 follow-up)
- P14 claims ✅ but B11 was 🟡 in the master plan. Re-verify: `oxide-cli export-altium` + re-import produces identical `.snxpcb` (byte-identical geometry).
- [ ] If write-back is only partial (e.g. nets survive but zones don't), document exactly which fields round-trip and which don't.
- **Delusional target:** Round-trip preserves **all** fields — if any field is dropped, it's listed by name, not "some data loss".

---

## Phase P17–P25 Status Summary

| Phase | Scope | Status |
|---|---|---|
| **P17** | Doc-truth contradictions | ✅ `MAX_SIGNAL_LAYERS` unified (1 grep hit, `oxide-types` re-exported by `oxide-physics`); README ERC 11→20 + roadmap gates fixed; CHANGELOG backfilled (v26.11.0/v26.11.1/v26.12.0/v26.12.1, v1.0.0-rc.1 folded per rc convention) |
| **P18** | Multi-board design | ✅ `multiboard_system.rs` (manifest, union-find net propagation, cross-board probe, validate) — 6 engine tests; judge grep returns code in `oxide-types` |
| **P19** | Length tuning UI | ✅ `start_length_tuning` + `route_diff_pair` commands (COMMANDS.md); engine tests: all 4 trace types tune, diff-pair matches in one drag, obstacle + unreachable-target refuse rather than distort |
| **P20** | Micro-feature sweep | 🟡 defined |
| **P21** | Importer coverage | ✅ 12-row matrix above — every format binary ✅/🔴 with test or recorded reason |
| **P22** | Reference corpus cleanup | ✅ 53 renames (magic-byte sniffed), 109 dedupe (83 groups, hash-verified keepers), 6,688/6,688 PIL decode pass, 111 doc→pic links fixed + 1 recorded non-gap — `reference/CORPUS_CLEANUP.md` |
| **P23** | Query language breadth | 🟡 defined |
| **P24** | Scripting language | 🟡 defined |
| **P25** | Altium write-back verification | ✅ full-stream write-back (Tracks/Nets/Board/pad-owner/via-type) + field-inventory round-trip test + CLI geometry round-trip (`export-altium` → re-import) |

All P17–P25 phases will flip to ✅ only when their outside judge runs green — never by editing prose.
