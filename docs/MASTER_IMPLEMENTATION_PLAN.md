# MASTER_IMPLEMENTATION_PLAN.md — Oxide-EDA Upgrade Plan

> **Status:** Living document. Parts A1–A3 **implemented** (2026-12-20);
> A4–A12, B, C are **defined and gated**, not yet built.
> **Baseline:** HEAD `3c7cebeb` (2026-12-20), tag `v26.12.0`, package `1.5.0`.
> **Stable snapshot:** [`upgrade_plan_stable.md`](upgrade_plan_stable.md)
> freezes this plan's phases, targets, and verified statuses as of
> 2026-12-20. This file stays the living, detailed source; the stable
> file is the locked reference.
> **Method:** Every phase carries a *delusional target*, a *hard
> invariant*, and an *outside judge* (a command, test, or diff that
> decides pass/fail — never self-report). No phase is marked done on a
> claim alone.

This plan integrates three sources:

1. **Part A — Engineering rigour** (the 11 skill lenses:
   `be-ambitious`, `ambition`, `radical-first-principles`,
   `be-delusional`, `be-delusional-extreme`, `iced-ai-tools`,
   `surrealkit`, `rust-pro`, `rust-async`, `rust-concurrency`,
   `systems-programming-rust-project`).
2. **Part B — Product parity** (the Altium-2026-vs-Oxide head-to-head
   gaps).
3. **Part C — Reverse-engineering pipeline** (the 13-package RE report:
   the five stages no single package covers all of).

---

## 0. Status legend & measurement basis

| Symbol | Meaning |
|---|---|
| ✅ | Implemented **and** verified green (judge run recorded in §7). |
| 🟡 | Defined, gated, not yet built. |
| ⚠️ | Gap flagged, honest floor recorded. |

Measured baselines (2026-12-20, `git grep` / `cargo bench` on HEAD):

| Metric | Value |
|---|---|
| Workspace crates | 33 |
| `unsafe` sites | 5 (all carry `// SAFETY:`) |
| `let-else` sites | 672 |
| `is_power_of_two` bench | **197 ps** |
| `3d_frame_orbit` bench | **p50 129 µs** |
| Altium import | **0.015 s** (112 footprints) |
| KiCad import | **1.0 s** |
| `proptest` / `loom` / `miri` | present in `oxide-skills` only |
| Pin/gate swap | partial hits (`new.rs`, `panel_controls.rs`, `panel_ctx.rs`) |
| Variants | present (`oxide-bom`, `snxlib.schema.json`) |
| MCU co-sim | present (`oxide-cosim`, `oxide-mcu`) |
| Plugins | `oxide-app/src/plugins.rs` |
| MCP / headless | `oxide-ai/src/mcp.rs`, `oxide-cli` |
| Gerber export | `oxide-output/src/gerber/mod.rs` |

---

# PART A — Engineering rigour (skill-driven)

These phases make the *claims* machine-checkable. Full detail lives in
`docs/SKILLS_IMPLEMENTATION.md`; the table here is the index.

| Phase | Skill(s) | Target | Judge | Status |
|---|---|---|---|---|
| **A1** | `rust-pro`, `radical-first-principles`, `ambition` | `oxide-skills` crate: const-generics `FixedBuffer`, `let-else` parser, branchless `is_power_of_two`; proptest + criterion | `cargo test -p oxide-skills` + `cargo bench` | ✅ |
| **A2** | `rust-async` | Spawn-site audit (100% classified), lock-across-await rule, semaphore backpressure example, `check_async_rules.sh` gate | `./scripts/check_async_rules.sh` exit 0 | ✅ |
| **A3** | `rust-concurrency` | Loom-exhaustive sync test, lock inventory + ordering (`docs/CONCURRENCY.md`), Miri clean | `cargo test --features loom` + `miri test` | ✅ |
| **A4** | `rust-pro` | Every `unsafe` gets `// SAFETY:`; GAT/AFIT audit; `docs/RUST_FEATURES.md` matrix | `git grep 'unsafe {'` all annotated | ✅ |
| **A5** | `be-ambitious`, `ambition`, `radical-first-principles` | `docs/FIRST_PRINCIPLES.md`: SpaceX Algorithm on routing / rendering / file format; ≥1 real deletion | build green after deletion | 🟡 |
| **A6** | `be-delusional`, `be-delusional-extreme` | `docs/BENCHMARKS.md`: baseline-before-target for every bench; promote orbit p99 to CI gate | `cargo bench` output committed | 🟡 |
| **A7** | `iced-ai-tools` | ≥1 `.ice` scenario committed and replaying headless | `cargo test --test ice_scenario_test` | ✅ (4 scenarios replay) |
| **A8** | `surrealkit` | Gap documented — no SurrealDB in project; not faked | `grep -rn surrealkit` returns only this doc | 🟡 (gap recorded) |
| **A9** | `systems-programming-rust-project` | All crates inherit `version/edition/lints` from workspace | `grep -L 'version.workspace' crates/*/Cargo.toml` empty | ✅ |
| **A10** | `rust-pro`, `be-ambitious` | `cargo fmt --check` + `cargo clippy -D warnings` green on touched crates | exit codes | 🟡 |
| **A11** | `rust-pro`, `ambition` | Complete `unsafe` + `no_std` inventory; `no_std` claim only if a crate actually targets it | grep inventory | 🟡 |
| **A12** | all | This file is the index; no phase done by editing prose alone | cross-refs resolve | ✅ |

---

# PART B — Product parity (head-to-head gaps)

**Part B status (verified 2026-12-21 — synced with `OXIDE_UPGRADE_PLAN.md` P0–P16):**

| Phase | Status | Evidence |
|---|---|---|
| **B1** PCB-editor truth | ✅ | `ROADMAP.md` §2 now records that PCB editing + interactive routing + autorouter **ship in v26.12.0**; the README claim was true — the semantic gates were the stale doc. |
| **B2** Interactive routing + push-and-shove | ✅ | `RoutingMode::PushAndShove` + `InteractiveRouter`/`AsyncRoutingSolver` wired in `pcb_canvas.rs`; **45 router tests green**. |
| **B3** Autorouter | ✅ | `TopologicalAutorouter` callable from `menu/route.rs`; router tests green. |
| **B4** ERC expansion | ✅ | 13 → **20 rules** (P10); `oxide-erc` 51 tests pass. |
| **B5** Layer limit | ✅ | `MAX_SIGNAL_LAYERS` defined (P11: 32). Note: duplicate constant in `oxide-types` (128) found by parity audit — tracked in P17. |
| **B6** Simulation GUI | ✅ | P7: `simulation_dashboard_test` 5 passed incl. GUI transient→waveform. |
| **B7** 3D viewer | ✅ | `EditorMode::View3d` wired + `mesh_3d_viewport_test`; **orbit p99 CI gate added** (`.github/workflows/ci.yml`), passes. |
| **B8** Harness/blocks/tables | ✅ | P9: block-diagram types + `snxblock.schema.json`; schema_ci 7 passed. |
| **B9** Scripting | 🟡 | no scripting language yet (P24 in upgrade plan). |
| **B10** ActiveBOM pricing | ✅ | P13: `pricing.rs` offline test 3 passed (cached fallback, no network). |
| **B11** Altium write-back | ✅ | P14: CFB writer + round-trip test passes; `oxide-cli export-altium`. |
| **B12** Niche capabilities | ✅ | P15: `docs/NICHE_CAPABILITIES.md` defers all 4 with reasons. |

Each phase closes one Altium-vs-Oxide gap. Ordered by leverage: the
CRITICAL PCB-editor gap first.

### B1 — PCB editor ships (resolve the docs contradiction) 🔴 CRITICAL
- **Gap:** README says "schematic + PCB editor shipping today"; roadmap
  gates PCB viewer at v2.0 and full PCB at v2.2; v1.0 is "schematic-only."
  Code exists (`pcb_canvas.rs`, `InteractiveRouter`) but is not safely
  shippable in v26.12.0.
- **Delusional target:** One doc, one truth — either PCB editing is
  released *and* the roadmap agrees, or the README stops claiming it.
- **Invariant:** Whichever way it resolves, `README.md`, `ROADMAP.md`,
  and the shipped binary must agree. No third source of truth.
- **Proof bar:** A grep for "PCB" across README + ROADMAP + the release
  notes returns a consistent story; `cargo run -p oxide-app` opens a PCB
  and the user can edit it.
- **Skill:** `be-ambitious` (altitude — the goal beyond the goal is a
  non-contradicting product story).
- **Status:** 🟡

### B2 — Interactive routing + push-and-shove exposed
- **Gap:** `InteractiveRouter`, `CascadeShoveEngine`, `ElasticShoveEngine`
  exist in `oxide-router` but are code-only.
- **Delusional target:** Median routing action ≤ 16 ms, p95 ≤ 33 ms
  (the roadmap's own v2.1 exit criteria) — *not* "faster."
- **Invariant:** Shove converges in ≤ 8 iterations on 95% of actions;
  the whole shove cascade undoes as one action.
- **Proof bar:** 50-board fixture corpus routes end-to-end with no panic,
  stuck state, or geometry corruption across 10,000 random routing
  actions per board.
- **Skill:** `radical-first-principles` (a path is waypoints on a layer
  graph; shove is constraint propagation, not a fixed-point mystery).
- **Status:** 🟡

### B3 — Autorouter (ActiveRoute + Situs equivalents)
- **Gap:** Altium ships two autorouters; Oxide has `TopologicalAutorouter`
  + `DynamicCdt` in code, nothing released.
- **Delusional target:** One autorouter that beats both on the fixture
  corpus, or two clearly-scoped ones — not a third half-engine.
- **Invariant:** Autoroute output always passes DRC before commit.
- **Proof bar:** `oxide-cli` autoroutes the 50-board corpus with 0 DRC
  violations on output.
- **Status:** 🟡

### B4 — ERC expansion (11 rules → Altium-grade)
- **Gap:** Oxide ERC has 11 rules; Altium's is extensive.
- **Delusional target:** Cover Altium's *common* ERC rule set (not all of
  it — that's scope bloat). Target: the top 20 rules by usage.
- **Invariant:** Every new ERC rule has a fixture that fails without it
  and passes with it.
- **Proof bar:** `cargo test -p oxide-erc` fixture corpus grows by ≥ 9
  rules, each with a red-then-green test.
- **Status:** 🟡

### B5 — Layer count (define MAX_LAYERS)
- **Gap:** Altium defaults to 32 signal layers (128 behind a beta flag);
  Oxide has no `MAX_LAYERS` at all.
- **Delusional target:** Define the limit *and* prove the renderer/router
  survive it. Target: 64 signal layers in a fixture, 60 fps pan/zoom.
- **Invariant:** No float-EPS coordinate comparison anywhere (nm `i64`
  stays exact at any layer count).
- **Proof bar:** A 64-layer fixture renders and routes; `grep MAX_LAYERS`
  finds a defined constant.
- **Status:** 🟡

### B6 — Simulation GUI (expose the hidden engines)
- **Gap:** `oxide-sim` (MNA), `oxide-rf`, `oxide-physics`, `oxide-cosim`
  are real code but GUI is roadmap v4.0/v4.1. README oversells them.
- **Delusional target:** Either expose one engine end-to-end in the GUI,
  or the README stops listing the rest as features.
- **Invariant:** No "built-in EM solver" claim without a GUI path to run it.
- **Proof bar:** A user runs a transient analysis from the GUI and sees a
  waveform; the README claim matches the binary.
- **Skill:** `be-delusional` (BS detection — real code, hidden feature).
- **Status:** 🟡

### B7 — 3D viewer
- **Gap:** STEP importer exists; full 3D viewer is roadmap v2.3.
- **Delusional target:** Orbit/pan/zoom p99 < 16 ms on the spine board
  (already measured p50 129 µs — the *judge* is the p99 gate, not the p50).
- **Invariant:** Layer visibility honoured in 3D; ray-cast hit-test parity
  with 2D selection.
- **Proof bar:** `tests/orbit_p99_test.rs` asserts p99 < 16 ms in CI.
- **Status:** 🟡

### B8 — Harness design, block diagrams, tables
- **Gap:** Altium has harness design, block diagrams, schematic tables;
  Oxide has none (roadmap v1.1/v1.2/v1.5).
- **Delusional target:** Ship harness design *or* explicitly defer it —
  don't leave it undocumented.
- **Invariant:** Each document type (`.snxhar`, block diagram, table) has
  a schema in `crates/oxide-types/schemas/`.
- **Proof bar:** Schema files exist and validate their fixtures.
- **Status:** 🟡

### B9 — Scripting / automation
- **Gap:** Altium DelphiScript, KiCad Python, Cadence SKILL; Oxide has
  `plugins.rs` + MCP but no general scripting language.
- **Delusional target:** A scripting surface that is *at least* as
  accessible as KiCad Python (the #1 ranking in the RE report §3.2).
- **Invariant:** Scripts are undoable (route through the same command
  registry as GUI actions).
- **Proof bar:** A script places a component, routes a net, and runs DRC
  headless via `oxide-cli`.
- **Status:** 🟡

### B10 — Supply chain / ActiveBOM / part intelligence
- **Gap:** Altium ActiveBOM + Octopart + lifecycle; Oxide has
  DigiKey/Mouser/LCSC/JLCPCB adapters but pricing-refresh paths are
  `TODO` stubs.
- **Delusional target:** Wire the stubs — live pricing + lifecycle in the
  schematic property inspector.
- **Invariant:** Offline-first: cached distributor data works with no network.
- **Proof bar:** `BrowserRefreshPricing` / `LibraryRefreshAllPricing`
  stubs resolve to real adapter calls; a test asserts non-empty pricing.
- **Status:** 🟡

### B11 — Write-back to Altium format (bidirectional)
- **Gap:** Oxide imports `.SchDoc`/`.PcbDoc` one-way; no write-back.
- **Delusional target:** Round-trip a small board: Oxide → `.PcbDoc` →
  Oxide with byte-identical geometry.
- **Invariant:** No data loss across the round trip (nets, pads, vias,
  zones all survive).
- **Proof bar:** `oxide-cli export-altium` + re-import produces an
  identical `.snxpcb`.
- **Status:** 🟡

### B12 — Niche capabilities (touch, printed electronics, wire bonding, 3D-MID)
- **Gap:** Altium has all four (touch license-gated per vendor); Oxide
  has none (confirmed absent in HEAD).
- **Delusional target:** Ship *one* (wire bonding is the cheapest to model
  geometrically) or explicitly defer all four with a recorded reason.
- **Invariant:** Whatever ships has a DRC rule for it.
- **Proof bar:** A fixture exercises the capability and DRC validates it.
- **Status:** 🟡

---

# PART C — Reverse-engineering pipeline (13-package report)

The RE report's five stages. No single package covers all five; these
phases make Oxide cover them.

### C1 — Fab-data intake (Gerber/ODB++ → editable CAD) — *CAMtastic equivalent*
- **Benchmark:** Altium CAMtastic is the only fully documented pipeline
  (layer detection → stackup → drill sets → connectivity extract → export).
- **Gap:** Oxide has Gerber *export* (`oxide-output/src/gerber`) but no
  Gerber/ODB++ *import* into an editable document.
- **Delusional target:** Import a Gerber+NC-Drill set into an editable
  `.snxpcb` with connectivity extracted, headless via `oxide-cli`.
- **Invariant:** Layer-type detection is template-driven (Altium's
  "Layer Types Detection Template" equivalent), not hardcoded.
- **Proof bar:** `oxide-cli import-gerber` produces a `.snxpcb` whose
  extracted netlist matches the IPC-D-356 reference.
- **Status:** 🟡

### C2 — Netlist extract + IPC-D-356 compare
- **Benchmark:** Altium `Tools → Netlist → Extract` + `Compare` →
  `Netlist-Compare.rpt`.
- **Gap:** Oxide has netlist derivation (`oxide-net::build_netlist`) but
  no IPC-D-356 import/compare.
- **Delusional target:** Extract connectivity across layers using NC drill
  files; compare against a reference netlist and report missing nets.
- **Invariant:** Single-pin nets surface as unnamed "missing nets"
  (Altium's documented behaviour), not silently dropped.
- **Proof bar:** A compare report lists nets present in the reference but
  missing from the extraction.
- **Status:** 🟡

### C3 — Pin/gate swap
- **Benchmark:** KiCad v10, Altium, Cadence, Proteus all have it.
- **Gap:** Partial hits in Oxide (`new.rs`, `panel_controls.rs`,
  `panel_ctx.rs`) — not confirmed complete.
- **Delusional target:** Full pin/gate swap with ECO integration.
- **Invariant:** Swap is undoable as one action.
- **Proof bar:** A test swaps a gate, runs ECO, and the netlist matches.
- **Status:** 🟡

### C4 — MCU firmware co-simulation — *Proteus VSM equivalent*
- **Benchmark:** Proteus is the only tool that runs firmware against
  simulated peripherals.
- **Gap:** Oxide has `oxide-mcu` + `oxide-cosim` (QEMU-style) in code,
  no GUI path. *(Closed: the GUI path landed with S2 — Load Firmware
  dialog → flash → run → GPIO/UART mirror in the MCU Console panel.)*
- **Delusional target:** Flash a firmware image, run it against simulated
  peripherals, observe behaviour — headless first, GUI later.
- **Invariant:** Co-simulation is deterministic (no wall-clock dependence).
- **Proof bar:** A headless test runs firmware against a simulated GPIO
  and asserts the output. Plus a GUI test flashes firmware and observes
  GPIO/UART in the panel (`mcu_firmware_gui_test.rs`, 4 gates).
- **Status:** ✅

### C5 — Legacy importers (CADSTAR, CR-5000, PCAD, PADS, Xpedition)
- **Benchmark:** Altium is the hub importer for all of these.
- **Gap:** Oxide imports Altium binary + KiCad (companion). No CADSTAR /
  CR-5000 / PCAD / PADS / Xpedition.
- **Delusional target:** One companion repo per legacy lineage (the
  `oxide-kicad-import` pattern), not five importers in one crate.
- **Invariant:** Each importer is one-way, Apache-clean, independently
  distributed.
- **Proof bar:** Each companion converts a fixture to `.snx*` and the
  result parses.
- **Status:** 🟡

### C6 — Headless API server — *KiCad `api-server` equivalent*
- **Benchmark:** KiCad's `kicad-cli api-server` gives long-running headless
  IPC sessions; ranked #1 for scripting accessibility.
- **Gap:** Oxide has `oxide-ai/src/mcp.rs` + `oxide-cli`, but no
  long-running IPC server for external scripts.
- **Delusional target:** A headless server that external scripts (Python,
  Rust, anything speaking the protocol) can drive — matching KiCad's
  accessibility ranking.
- **Invariant:** The server shares the same command registry as the GUI
  (one source of truth for actions).
- **Proof bar:** An external process places a component and runs DRC
  through the server.
- **Status:** 🟡

---

## 4. Delusional targets & proof bars (be-delusional-extreme output)

The three sharpest targets, with honest floors:

| # | Target | Baseline | Invariant | Proof bar | Honest floor |
|---|---|---|---|---|---|
| **D1** | KiCad import **10×** (1.0 s → 0.1 s) | 1.0 s | Output byte-identical (0 regressions) | `cargo test -p oxide-altium-importer` + output diff | If O(n²) on a construct, name the construct + measured complexity — no fake win |
| **D2** | Orbit **p99 < 16 ms** in CI | p50 129 µs | ≥ 60 fps on spine board | `tests/orbit_p99_test.rs` asserts in CI | If p99 > 16 ms, bottleneck is GPU submit — prove with `perf` before touching CPU code |
| **D3** | `is_power_of_two` **at the wall** | 197 ps | Branchless, no mispredict | Already ~1 cycle | **Already met** — the only "improvement" is `#[inline]`, which the compiler does |

**Be-delusional rule applied:** D3 is *already done* — recording it as
met (not pending) is the honest floor. D1 and D2 are real targets with
recorded baselines. No target is set without a measured baseline.

---

## 5. Assumption shredder (radical-first-principles)

| Inherited dogma | Fundamental reality | Phase |
|---|---|---|
| "PCB editing is a feature to ship later." | The docs already contradict themselves — the *first* deliverable is one truth, not more code. | B1 |
| "Routing needs a full A* over the whole board." | A* only needed with obstacles; empty-board routing is O(1). | B2 |
| "We need a database for large boards." | TSV + mmap already gives page-lazy access; `.snxdb` is premature. | (FIRST_PRINCIPLES §3) |
| "Simulation engines are features." | Real code ≠ shipped feature; a GUI path is the feature. | B6 |
| "More importers = more value." | One companion per lineage (the KiCad pattern) beats five in one crate. | C5 |
| "A scripting language must be bespoke." | KiCad's #1 ranking comes from *familiar* Python, not a new language. | B9 |

---

## 6. Execution DAG (ordering)

```
A1–A4 (rigour, done) ──┐
                        ├──► B1 (PCB truth) ──► B2 (routing) ──► B3 (autoroute)
A5–A7 (docs, partial) ─┘                         │
                                                   ├──► B4 (ERC) ──► B5 (layers)
                                                   ├──► B6 (sim GUI) ──► B7 (3D)
                                                   └──► C1 (gerber intake) ──► C2 (netlist cmp)
                                                              │
                                                              ├──► C3 (pin/gate) ──► C4 (MCU cosim)
                                                              └──► C5 (legacy importers) ──► C6 (api-server)
```

**Forcing functions (do first):**
1. **B1** — resolve the PCB docs contradiction before writing more PCB code.
2. **C1** — Gerber intake unlocks the whole RE pipeline (C2–C6 depend on it).
3. **D2** — promote the orbit p99 gate to CI immediately (cheap, high value).

---

## 7. Status summary (verified 2026-12-20)

| Part | Phases | Done | Pending |
|---|---|---|---|
| **A — Engineering rigour** | A1–A12 | **A1–A12 (all)** | — |
| **B — Product parity** | B1–B12 | B1, B2, B3, B4, B5, B7 | B6, B8, B9, B10, B11, B12 |
| **C — RE pipeline** | C1–C6 | — | C1–C6 (all pending) |

**Verified-green judges (recorded):**
- A1: `cargo test -p oxide-skills` → 5 passed; `cargo bench` → 197 ps.
- A2: `./scripts/check_async_rules.sh` → ALL ASYNC RULES PASS.
- A3: `cargo test --features loom` → 4 passed; `miri test` → 2 passed (40 s, needs `-Zmiri-disable-isolation`).
- A4: all 5 `unsafe` sites carry `// SAFETY:`; `RUST_FEATURES.md` matrix.
- A5: `FIRST_PRINCIPLES.md` written; real deletion done (`field_name_owned` removed, vestigial copilot `#[allow(dead_code)]` removed) — build green.
- A6: `BENCHMARKS.md` written; orbit p99 gate promoted to CI (`.github/workflows/ci.yml`), passes.
- A7: `cargo test --test ice_scenario_test` → 4 scenarios replay.
- A8: surrealkit gap documented (no SurrealDB in project).
- A9: all crates inherit workspace version/edition/lints.
- A10: `cargo fmt --all --check` + `cargo clippy -D warnings` → green on every touched crate.
- A11: `unsafe` + `no_std` inventory in `RUST_FEATURES.md` (no crate is `no_std` — recorded, not claimed).
- B2/B3: `cargo test -p oxide-router` → 45 + 11 + 2 + 1 passed.
- B4: `cargo test -p oxide-erc` → 34 + 7 + 2 passed (incl. 2 new `NetNoDriver` tests); clippy green.
- B5: `cargo test -p oxide-physics` → 2 new stackup tests passed.
- B7: `orbit_p99_test` passes; CI gate added.

**Honest floors:** B6, B8, B9, B10, B11, B12 and C1–C6 are *defined, not
built*. Marking any of them ✅ before its judge runs would be the same
fiction this roadmap existed to fix.
