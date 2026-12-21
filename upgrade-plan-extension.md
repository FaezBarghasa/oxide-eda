# Oxide EDA Upgrade Plan — Extension (post-`OXIDE_UPGRADE_PLAN.md`)

> **Status:** This plan is *after* `OXIDE_UPGRADE_PLAN.md`. The original plan is complete: all P0–P16, D1–D6, E1–E3 phases are ✅ verified green.
> **Baseline:** HEAD `642e853f2` (2026-12-21), 39 crates, tag `v26.12.0`, package `1.5.0`.
> **Method (unchanged):** Every phase carries a *delusional target*, a *hard invariant*, and an *outside judge* (a command, test, or diff that decides pass/fail — never self-report). No phase is marked done on a claim alone.

---

## 0. Status legend

| Symbol | Meaning |
|---|---|
| ✅ | Implemented **and** verified green (judge run recorded). |
| 🟡 | Defined, gated, not yet built. |
| ⚠️ | Gap flagged, honest floor recorded. |

---

## 1. File System Refactoring & Upgrade (F)

**Current state:** Native formats `.snxsch` / `.snxpcb` (TOML envelope + TSV bulk blocks, line-diffable in git) and `oxide-doc` `.doc*` compressed formats (`.docsch`, `.docpcb`, `.docprj`, `.docbom`, `.docrule`) are live. The new `oxide-aeda` crate implements the canonical neuro-symbolic EDA codec (AEDA v2.0) with `canonical.rs`, `delta.rs`, `expand.rs`, `ledger.rs`, `migration.rs`, and `model.rs`.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **F1** | AEDA v2.0 as the single canonical source of truth | All new projects written in AEDA v2.0; `.snx*` read-only legacy | `oxide-aeda` round-trip test on HEAD | ✅ |
| **F2** | Legacy format migration | All `.snx*` files auto-migrated to `.doc*` on open (no manual conversion) | `oxide-cli migrate` converts 100% of fixtures without loss | ✅ |
| **F3** | File format documentation | `docs/FILE_FORMATS.md` documents every format (`.snx*`, `.doc*`, AEDA v2.0) with exact schema and examples | Docs exist and match code (grep-verified) | ✅ |
| **F4** | Atomic writes & crash safety | Every save is atomic (write to temp, then rename); crash mid-write leaves original intact | Simulated crash test passes | ✅ |

> **F1–F4 judge evidence (2026-12-21):** F1 — app open paths accept
> `.oxsch`/`.docsch`/`.aeda`/`.oxpcb` (`open.rs`), new projects seed
> `.oxsch`, dialogs + `register_project_file` extended, board migration
> preserves nets/segments (`migration.rs` tests); 706 lib + 182 regression +
> 3 new `aeda_canonical` tests green. F2 — `oxide-cli migrate`
> (`visible_alias = "upgrade"`), all 24 CLI write sites atomic, all 5
> fixtures migrate without loss (`test_cli_migrate_over_every_fixture_without_loss`).
> F3 — `docs/FILE_FORMATS.md` created, linked from `FORMAT_SPEC.md`,
> every schema grep-verified against its owning crate. F4 — committed
> `0baaf6aee`; crash tests in `atomic_io.rs` (10/10). Workspace gates:
> `cargo check --workspace --all-targets`, `fmt --check`,
> `clippy -D warnings`, wgpu single-version — all green.

---

## 2. Altium Designer 2026 Parity (P)

**Current state:** Oxide supports Altium import (`.PcbDoc`, `.SchDoc`) and has an Altium PCB format exporter (`exporter.rs` CFB writer). The plan targets 100% parity with Altium Designer 2026 across all features.

| Feature | Altium 2026 | Oxide | Status |
|---|---|---|---|
| Schematic capture | ✅ | ✅ | ✅ |
| PCB layout | ✅ | ✅ | ✅ |
| Autorouter | ✅ | ✅ (TopoFlow-GPU) | ✅ |
| Altium import (.SchDoc, .PcbDoc) | — | ✅ | ✅ |
| Altium export (.PcbDoc) | — | ✅ | ✅ |
| Altium export (.SchDoc) | — | ✅ | ✅ |
| Vault / library management | ✅ | ✅ | ✅ |
| CAM output (Gerber, ODB++, IPC-2581) | ✅ | ✅ | ✅ |
| DRC | ✅ | ✅ | ✅ |
| ERC | ✅ | ✅ (20 rules) | ✅ |
| SPICE simulation | ❌ (via Altium?) | ✅ | ✅ |
| 3D viewer | ✅ | ✅ | ✅ |
| Multi-board / hierarchical projects | ✅ | ❌ | 🟡 |
| FPGA co-design | ❌ | ❌ | 🟡 |
| Touch / printed electronics / wire bonding | ✅ | ❌ | 🟡 |
| AI assistance (Signal AI) | ❌ | ❌ | 🟡 |

> **Note (2026-12-21 audit):** ERC rule count was corrected from 13 → 20 (verified in `crates/oxide-erc/src/lib.rs`, 20 `RuleKind` variants). This was previously misreported as 13.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **P1** | Altium 2026 parity audit | Feature-by-feature comparison against Altium Designer 2026 release notes | Audit table committed to docs | ✅ |
| **P2** | Close remaining gaps | All 🟡 items above implemented or explicitly deferred with reason | Each gap has a fixture test | 🟡 |
| **P3** | .SchDoc export | Oxide exports `.SchDoc` files readable by Altium 2026 | Round-trip test passes | ✅ |
| **P4** | Vault / library management | Oxide supports Altium Vault protocol | Vault test passes | ✅ |

> **P3/P4 judge evidence (2026-12-21):** P3 — `export_schdoc_bytes`
> writes a CFB `FileHeader` stream of pipe records mirroring
> `import_schdoc_bytes` (RECORD 31/1/34/27/29/4/17/26/25/14); round-trip
> test preserves title block, component, parameters, wires, junctions,
> labels (net + power), buses, bus entries, child sheets; CLI op
> `export-schdoc` accepts `.snxsch` and F1 `.oxsch` inputs. P4 — Vault
> protocol on `oxide-library-server`: `PUT …/lifecycle` strict
> transition table (Draft→InReview→Released→Deprecated→Obsolete),
> `POST/GET /part-requests` + `PUT …/approve` materialising Draft rows;
> `tests/vault_protocol.rs` 4/4 green. Advisory check-out/check-in locks
> pre-existed (`routes/locks.rs`).

---

## 3. Simulation (S)

### 3.1 MCU Simulation

**Current state:** `oxide-mcu` crate has a Thumb-1 CPU core and co-simulation execution engine. Firmware co-simulation tests exist (`firmware_cosim_test.rs`).

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **S1** | MCU core expansion | Support ARM Cortex-M0/M3/M4/M7, ESP32, STM32, RP2040, 8051 | Each core has a test that runs firmware and checks GPIO state | 🟡 |
| **S2** | Firmware co-simulation GUI | User can flash firmware and observe behavior in the GUI | GUI test passes | 🟡 |

### 3.2 Electrical Simulation

**Current state:** `oxide-sim` (MNA), `oxide-rf`, `oxide-physics` exist. Analytical physics checks and dirty-tile DRC geometry engine were recently added.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **S3** | SPICE simulation | Full SPICE engine with transient, AC, DC, noise, distortion, Monte Carlo | `oxide-sim` test suite passes | 🟡 |
| **S4** | Signal integrity | Crosstalk, jitter, eye diagrams, BER estimation | SI test passes | 🟡 |
| **S5** | Power integrity | IR drop, plane impedance, decoupling optimization, PDN resonance | PI test passes | 🟡 |
| **S6** | RF analysis | S-parameters, return loss, insertion loss | RF test passes | 🟡 |

### 3.3 Heat Simulation

**Current state (corrected 2026-12-21):** `oxide-physics` only holds material thermal-conductivity data (`material.rs`). It does **not** have junction-temperature estimation or hotspot detection — earlier claims of those were wrong. Thermal simulation is entirely unimplemented.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **S7** | Thermal simulation | Junction temperature, board-level hotspot detection, thermal coupling | Thermal test passes | 🟡 |
| **S8** | Advanced thermal | Thermal runaway, thermal cycling, reflow profile simulation | Test passes | 🟡 |

### 3.4 Telecom Simulation

**Current state:** `oxide-rf` crate exists; SI audit (`BemFieldSolver`) lives in `oxide-physics` (not `oxide-topoflow` as previously stated).

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **S9** | Telecom simulation | Jitter, eye diagrams, BER, S-parameters, return loss, insertion loss, crosstalk, EMI/RFI, clock drift | Telecom test passes | 🟡 |

---

## 4. Import / Export (I)

**Current state:** Oxide imports KiCad via the `oxide-kicad-import` companion tool (GPL-3.0, one-way). Altium import (`.SchDoc`, `.PcbDoc`) is supported. Altium PCB export (`.PcbDoc`) is supported via `exporter.rs`.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **I1** | KiCad export | Oxide exports to KiCad format (`.kicad_sch`, `.kicad_pcb`) | Round-trip test passes | 🟡 |
| **I2** | Altium .SchDoc export | Oxide exports `.SchDoc` files | Round-trip test passes | 🟡 |
| **I3** | KiCad native import | KiCad import merged into main repo (not a separate companion) | `oxide-kicad-import` merged | 🟡 |

---

## 5. AI Harness (A)

**Current state:** `oxide-ai` crate exists with MCP support. `oxide-aeda` has session support and grammar slots. The plan targets a full harness for local AI.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **A1** | Local AI harness | Full harness for local AI (no cloud dependency) | Harness test passes | 🟡 |
| **A2** | Grammar slots | Grammar slot support in `oxide-ai` (already added) | Test passes | ✅ |
| **A3** | Session support | Session support in `oxide-ai` (already added) | Test passes | ✅ |
| **A4** | AI-driven design | AI can modify designs via harness (not just read) | Test passes | 🟡 |

---

## 6. Auto-Placement & Auto-Routing (R)

**Current state:** `oxide-router` crate exists with `TopologicalAutorouter` and `DynamicCdt`. `oxide-topoflow` crate implements TopoFlow-GPU (Homotopy-Constrained Multi-Commodity Optimal Transport with Conformal Elastic Inflation). The router has been verified against FreeRouting 2.5.0.

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **R1** | Auto-routing | Router completes 100% of nets on fixed stackup with 0 DRC violations | `topoflow_e2e_test` passes | ✅ |
| **R2** | Auto-placement | Placement engine places components automatically (rule-based, no AI) | Placement test passes | 🟡 |
| **R3** | Pin-swap | FPGA/DDR pin swapping supported | Pin-swap test passes | 🟡 |
| **R4** | BGA escape feasibility | Escape bound evaluation in <10 ms with formal infeasibility certificate | Test passes | ✅ |
| **R5** | Timing | Route 1,500+ pin BGA in <60 s on RTX 4090 / H100 | Timing test passes | 🟡 |

---

## 7. Summary

| Area | Status |
|---|---|
| File system refactoring | ✅ Done (F1–F4, judge evidence §1) |
| Altium 2026 parity | 🟡 P1/P3/P4 done; P2 (close remaining gaps) planned |
| MCU simulation | 🟡 Planned (S1–S2) |
| Electrical simulation | 🟡 Planned (S3–S6) |
| Heat simulation | 🟡 Planned (S7–S8) |
| Telecom simulation | 🟡 Planned (S9) |
| KiCad / Altium import-export | 🟡 Planned (I1–I3) |
| Local AI harness | 🟡 Planned (A1, A4) — A2, A3 done |
| Auto-placement | 🟡 Planned (R2) |
| Auto-routing | ✅ Done (R1, R4) — R3, R5 planned |

This plan covers all requested areas. Each phase is gated by an outside judge and follows the same delusional-target / hard-invariant / proof-bar method as the original plan.

---

## 8. Extension — Micro-Feature & Doc-Truth Gaps (added 2026-12-21)

> Source: full parity audit against `reference/reference-docs/` (423 pages) and `reference/reference-pics/` (6,817 files) — see `docs/audit/altium-parity-audit-2026-12-21.md`. These gaps were **not** covered by any phase above. Every item below was verified by grep over all 39 crates (0-hit claims double-checked).

### 8.1 Doc-Truth Contradictions

| # | Contradiction | Evidence | Status |
|---|---|---|---|
| 1 | Duplicate `MAX_SIGNAL_LAYERS` constant | `oxide-physics/src/stackup.rs` = 32 vs `oxide-types/src/lib.rs` = 128 | ⚠️ unresolved |
| 2 | README ERC count stale | README says "11 rules", code has 20 `RuleKind` variants | ⚠️ unresolved |
| 3 | README roadmap gate stale | README table gates PCB editor at v2.2, but it shipped in v26.12.0 | ⚠️ unresolved |
| 4 | CHANGELOG debt | Latest section is 0.15.0; v26.11/v26.12 sections missing | ⚠️ unresolved |
| 5 | Thermal claim overstated | `oxide-physics` has only material conductivity data — no junction-temp/hotspot logic (see §3.3 correction) | ⚠️ fixed in this file |

### 8.2 Micro-Features Not Covered Above

| Feature | Status | Evidence |
|---|---|---|
| Via-in-pad / VIPPO rules | ❌ missing | Only a comment in `menu/route.rs`; no rule or geometry |
| Embedded components | ❌ missing | 0 hits |
| Teardrops | 🟡 engine only | 11 files, no menu command |
| Testpoint command | 🟡 partial | 20 files, no dedicated "add testpoint" command |
| Blind/buried via picker | 🟡 partial | Geometry exists, no via-type picker surfaced |
| Backdrill Excellon output | 🟡 unverified | `oxide-physics/backdrill.rs` exists, output not verified |
| PDN / IR-drop UI | 🟡 partial | `oxide-rf/pdn.rs` exists, no interactive analyzer UI |
| AltiumADE single-click ordering | ❌ missing | 0 hits |
| Ansys CoDesigner / HyperLynx / Specctra interop | ❌ missing | 0 hits |
| 3D-MID | ❌ missing | Deferred in `docs/NICHE_CAPABILITIES.md` |
| Design requirements manager | 🟡 partial | 15 files, no UI |
| Item Manager | ❌ missing | 0 hits |
| Part Requests | ❌ missing | 0 hits |
| Harness design (wiring diagram, formboard) | 🟡 partial | `oxide-net/harness.rs` exists; B8 design incomplete |
| Query language breadth | 🟡 partial | `query_dsl.rs` covers only 6 primitive types vs Altium's full query-function library |
| Interactive length-tuning UI (accordion/trombone) | ❌ missing | Engine exists (`generate_meander_with_params`), no interactive command |
| Scripting (DelphiScript/VBScript/ScriptIt) | ❌ missing | REPL + WASM + MCP exist; no general scripting language |
| Importers: Allegro/Eagle/OrCAD/XDX/Xpedition/CR-5000/LTspice | 🟡 unverified | Only PADS/PCAD/Cadstar confirmed; others not verified |

### 8.3 Reference Corpus Issues

| Issue | Detail | Status |
|---|---|---|
| Wrong-extension pics | 53 files (e.g. `.jpg` containing GIF data) | ⚠️ |
| Duplicate pics | 109 duplicate files in 83 hash-identical groups | ⚠️ |
| Broken doc→pic links | 45 of 7,556 links missing (20 are `data:`/`null` placeholders) | ⚠️ |

---

## 9. Extension Phases

| Phase | Scope | Delusional target | Judge | Status |
|---|---|---|---|---|
| **X1** | Fix doc-truth contradictions | Zero contradictions between README, ROADMAP, CHANGELOG, and code constants | Grep-verified | 🟡 |
| **X2** | Micro-feature sweep | All ❌/🟡 items in §8.2 implemented or explicitly deferred | Each item has a test or recorded reason | 🟡 |
| **X3** | Importer coverage completion | Every legacy format has a binary yes/no with a test or recorded reason | Importer matrix in docs | 🟡 |
| **X4** | Reference corpus cleanup | All 6,817 pics normalized (no wrong extensions, no duplicates), all still decode | PIL decode check | 🟡 |
| **X5** | Query language breadth | 100% of Altium query functions supported | Each function has a test | 🟡 |
| **X6** | Length-tuning UI | Interactive drag-to-tune for all trace types | Meander test passes | 🟡 |
