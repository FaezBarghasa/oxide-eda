# Oxide — Repository and Codebase

> **Status:** Repository structure and implementation map.
> **Audience:** Engineers, contributors, and maintainers working in this repo.
> **Companion to:** `MASTER_PLAN.md`, `ARCHITECTURE.md`, `PRODUCT_AND_EDITIONS.md`,
> `ROADMAP.md`.

This document explains how the Oxide repository is organized today, how the
codebase is expected to evolve, and how the single repository supports both the
Community and Pro product lines.

It is intentionally practical. `MASTER_PLAN.md` describes the product thesis.
`ARCHITECTURE.md` describes the target system architecture. This document
describes where the code lives, what each part is responsible for, and how the
repository should be kept coherent as the project grows.

---

## 1. Repository Purpose

This repository contains the Oxide desktop editor codebase.

The repository exists to build one product family from one shared foundation:

- **Oxide Community** — the open desktop EDA editor
- **Oxide Pro** — the commercial edition that adds Signal AI and live
  collaboration

The core rule is simple:

**There is one editor core and one primary codebase. Community and Pro are not
separate products implemented in separate repositories.**

This matters for three reasons:

- Native `.aeda` / `.ox*` (AEDA v2.0) parser/writer logic must not fork (with automatic `v1` `.snx*` / `.doc*` migration)
- The editing engine must not diverge between editions
- Community and Pro must open the same projects without format drift or feature
  fragmentation in the core editor

---

## 2. Repository Scope

This repository is responsible for:

- The desktop application shell
- Native `.aeda` / `.ox*` file parsing and writing (`.aeda`, `.oxsch`, `.oxpcb`, `.oxlib`, `.oxsym`, `.oxfp`, `.oxprj`, etc.) plus `v1` `.snx*` / `.doc*` migration
- Domain types and editor-facing data structures
- Rendering and hit-testing
- Reusable widgets used by the editor UI
- Product documentation and planning documents

KiCad import is **not** part of this repository. It lives in the separate
GPL-3.0 companion repo `oxide-kicad-import`, which provides one-way
`KiCad → Oxide` conversion only. See the v0.9 Apache-clean cutover and
issue #62 for the rationale, plus `docs/audit/cleanroom-rewrite-2026-05-01.md`
for the cleanroom-rewrite audit trail.

This repository is not the right place for:

- Deployment infrastructure for hosted Pro services
- Billing systems
- External web marketing sites
- Internal company operations tooling

Those can live in separate repositories when they become necessary. The editor
itself belongs here.

---

## 3. Edition Model in One Codebase

Oxide is developed as a single codebase with a shared core.

### 3.1. Community

Oxide Community is the main editor foundation made available as open source.

The intended licensing direction for Community is:

- **Apache License 2.0**

That means the Community code should be structured so it can stand on its own as
an open, fully usable editor core without depending on proprietary runtime
services for normal editing workflows.

### 3.2. Pro

Oxide Pro is built on top of the same core and adds capabilities that require
commercial infrastructure or proprietary integration, especially:

- Signal AI
- Live collaboration
- Team-oriented cloud workflows

Pro-specific integrations should remain separable from the editor core so that:

- the Community build stays clean and understandable
- the editor engine does not become coupled to hosted services
- edition boundaries remain explicit instead of leaking through the whole tree

### 3.3. Hard rule

If a subsystem is required for basic local editing of native `.aeda` / `.ox*` (and legacy `.snx*`) projects,
it belongs in the shared core, not in a Pro-only layer.

If a subsystem depends on paid infrastructure, account-backed multi-user state,
or managed AI usage, it can live behind the Pro boundary.

---

## 4. Current Top-Level Layout

Today, the repository is organized around a Rust workspace:

```text
oxide/
├── Cargo.toml
├── README.md
├── LICENSE
├── crates/
│   ├── oxide-aeda/                # AEDA v2.0 (#!aeda/2) + aspect IR, units, contracts/VerifyCache, ocs_geom expand, Tier-0 index & ledger
│   ├── oxide-app/                 # desktop application shell (apex)
│   ├── oxide-types/               # shared domain types (foundation)
│   ├── oxide-engine/              # command / patch / undo engine
│   ├── oxide-net/                 # authoritative netlist + connectivity
│   ├── oxide-erc/                 # ERC rule engine (+ oxide-erc-dsl)
│   ├── oxide-rules/               # Design rules & constraint validation engine
│   ├── oxide-physics/             # Layer stackup, transmission lines, material physics
│   ├── oxide-router/              # Interactive routing & topological autorouter (A*, Situs, Glossing)
│   ├── oxide-compute/             # GPU-accelerated compute (wgpu WGSL & CPU Rayon for DRC, Thermal, FDTD, Congestion)
│   ├── oxide-ai/                  # Native AI harness (ShardSession, OxideEnv RLVR, scoped ActionMask, fuzz tests, trajectory compactor) & MCP
│   ├── ocs_geom/                  # 2D curve algebra, band offsetting & signed area (MPL-2.0; reused by oxide-aeda & pcb-geom)
│   ├── ocs_expr/                  # CAD entry-mode dimensional expr parser/eval (GPL-3.0-or-later; not linked into oxide-aeda)
│   ├── ocs_constraints/           # 2D geometric constraint solver (LGPL-2.1-or-later; scoped to pcb-geom)
│   ├── oxide-ml/                  # Embedded pure-Rust ONNX inference engine (tract-onnx, learned routing heuristics)
│   ├── oxide-sim/                 # Native SPICE & transient/AC simulation engine
│   ├── oxide-rf/                  # RF & Telecommunications S-parameters, modulations & eye diagrams
│   ├── oxide-mcu/                 # Virtual MCU architectures & peripheral/memory emulators
│   ├── oxide-cosim/               # Universal multi-domain co-simulation & FPGA logic bridge
│   ├── oxide-proto/               # High-speed protocol analyzer models (PCIe, USB, DDR5, I2C, SPI, UART)
│   ├── oxide-cli/                 # Headless Hardware-as-Code CI/CD runner and validator
│   ├── oxide-cam-re/              # CAMtastic-grade Gerber/Excellon/ODB++/IPC-D-356 RE intake
│   ├── oxide-altium-importer/     # Altium .PrjPcb/.SchDoc/.PcbDoc/.SchLib/.PcbLib/.IntLib importer
│   ├── oxide-sexpr-importer/      # Clean-room S-expression importer (sch, pcb, lib_table, dru)
│   ├── oxide-sketch/              # Newton-LM constraint solver + sketch schema
│   ├── oxide-bake/                # sketch → footprint bake pipeline
│   ├── oxide-output/              # PDF / netlist / BOM export (+ oxide-bom)
│   ├── oxide-renderer/            # domain types → render primitives (+ oxide-gfx)
│   ├── oxide-library/             # .snxlib/.oxlib model, LocalGitProjectAdapter, ImportBundle & EasyEDA importer
│   ├── oxide-widgets/             # reusable iced widgets
│   ├── oxide-3d-model-importer/   # STEP / WRL / SolidBoxDescriptor → GLB cache importer
│   ├── oxide-skills/              # verification examples & skill harness
│   ├── pcb-geom/                  # pure 2D/3D PCB geometry, clearance, & routing kernels
│   └── chrome-catalog/            # UI component catalog testbed
├── xtask/                         # workspace build & automation tasks
└── docs/
```

> **v0.9 cutover note:** earlier revisions of this document listed
> `crates/kicad-parser/` and `crates/kicad-writer/` here. Both crates were
> removed from the main workspace in v0.9 (Apr 2026) as part of the
> Apache-clean cutover for issue #62, and one-way KiCad → Oxide import
> now lives in the separate GPL-3.0 companion repo `oxide-kicad-import`.

This is the correct direction for the current phase of the project: small,
focused crates with clear boundaries.

---

## 5. Crate Responsibilities

### 5.1. `oxide-app`

The desktop application crate.

Responsibilities:

- Iced application state
- message/update/view orchestration
- panel layout and docking behavior
- menus, toolbars, dialogs, tabs
- editor interaction flow
- UI-only transient state

This crate should not become the home for parser internals, raw file mutation,
or renderer-specific geometry logic.

### 5.1.1. `oxide-app` internal app layout

Inside `crates/oxide-app/src/app/`, the app shell is now split by responsibility:

- `state.rs` owns grouped application state for UI, document/session, and interaction concerns.
- `view/` owns `Element` construction and overlay composition.
- `handlers/` owns message-family handlers that are called from the main Iced update loop.
- `dispatch/` is a thin routing layer that keeps the top-level `update()` entry point readable, with document and overlay dispatch families split into dedicated files.
- `actions.rs` owns higher-level editor operations.
- `runtime.rs` owns derived-state synchronization such as panel context and theme propagation.

This split exists to keep the Iced `update()` entry point aligned with MVU responsibilities without turning `app.rs` back into a catch-all file.

### 5.2. `oxide-types`

The shared domain types crate.

Responsibilities:

- schematic and PCB domain structs
- coordinates, units, layers, themes, identifiers
- data definitions shared across parser, writer, renderer, and app layers

This crate must stay lightweight and should not depend on rendering or UI
frameworks.

### 5.3. `oxide-renderer`

The rendering crate (with `oxide-gfx` for the wgpu pipeline layer).

Responsibilities:

- conversion from semantic/domain objects to renderable primitives
- cached drawing logic
- hit-testing support
- canvas-facing rendering rules

This crate should derive from editor semantics. It should not become a second
owner of document semantics.

### 5.4. `oxide-widgets`

Reusable UI widgets.

Responsibilities:

- custom tree views
- icon and toolbar widgets
- reusable UI building blocks used across the application shell

This crate exists to keep `oxide-app` from collapsing into a monolith of local
widget implementations.

### 5.5. Native `.snx*` parser/writer (in-tree, in-progress)

The Oxide S-expression-style parser and writer for the native canonical
formats — `.snxsch`, `.snxpcb`, `.snxlib`, `.snxsym`, `.snxfpt`, `.snxpro` —
currently lives inside `oxide-engine` (and supporting helpers in
`oxide-types`). The medium-term direction (see Section 8) is to extract this
into its own `oxide-document` crate.

Responsibilities:

- reading the native S-expression-style `.snx*` formats
- producing typed data that the rest of the editor can consume
- writing in-memory structures back to disk with minimal output churn and
  round-trip stability
- preserving unknown/forward-compatible nodes at the parse boundary

### 5.6. `oxide-compute`

The GPU-accelerated compute engine.

Responsibilities:
- `wgpu` compute shader pipelines (WGSL) for parallel DRC, 2D FDM thermal simulation, 3D FDTD electromagnetic solver, and routing congestion mapping
- CPU fallback compute backend via `rayon` parallel iterators
- Uniform buffer and storage buffer synchronization

### 5.7. `oxide-router`

Interactive routing and autorouting algorithms.

Responsibilities:
- Weighted A* interactive push-and-shove routing
- Situs-style topological autorouter with triangulation & topological map
- Optimization passes: river routing, glossing, loop removal, length/delay tuning

### 5.8. `oxide-rules` & `oxide-physics`

Design rules, stackup geometry, and electromagnetic physics calculations.

### 5.9. `oxide-library`

Component library subsystem, autonomous discovery harvester, and multi-gate symbol generator.

Responsibilities:
- `.snxlib` table persistence and DBLib row/primitive binding model
- Multi-tier `HarvesterCascade` (Local SQLite cache, distributor REST APIs, open hubs, web crawlers)
- Jittered exponential backoff and token bucket rate limiting
- `MultiGateSymbolGenerator` with homogeneous op-amp/gate splitting, heterogeneous bank grouping, 100-mil grid quantization, and active-low overbar/bubble styling
- Senior QA Verification Engine (`GATE-PIN-01` pin-to-pad bijection, `GATE-IPC-02` clearance invariants, `GATE-STEP-03` coplanarity)

### 5.10. `oxide-bake`

Parametric footprint synthesis, sketch-to-footprint compiler, and procedural 3D B-Rep engine.

Responsibilities:
- Mathematical IPC-7351C pad calculations ($Z_{\text{max}}, G_{\text{min}}, X, Y, C$) across Density Levels A (Most), B (Nominal), and C (Least)
- Solder mask radial expansion ($+0.05\,\text{mm}$) and paste aperture window-panning ($60-70\%$ coverage) for thermal pads
- Courtyard excess bounding polygon generation
- `Package3DExtruder` procedural 3D package body synthesis with Pin 1 chamfer notch and $(0, 0, 0)$ centroid snapping
- `FootprintSynthesizer` contract implementation

> **Pre-v0.9 history:** earlier revisions of this document listed
> `kicad-parser` and `kicad-writer` as Sections 5.5 and 5.6. Both crates
> were removed from this workspace in v0.9 as part of the Apache-clean
> cutover for issue #62. KiCad I/O is now optional and lives in the
> separate GPL-3.0 companion repo `oxide-kicad-import` (one-way
> KiCad → Oxide import only). License Guard CI enforces that
> `crates/` contains zero KiCad imports, dependencies, or shaped symbols.

---

## 6. Documentation Layout

The `docs/` folder is not an afterthought. It is part of the product and
engineering system.

The current intent of the core documents is:

- `MASTER_PLAN.md` — product thesis, scope, and priorities
- `ARCHITECTURE.md` — target architectural rules and layering model
- `PRODUCT_AND_EDITIONS.md` — edition split, packaging, pricing logic
- `ROADMAP.md` — sequencing and delivery plan
- `UX_REFERENCE_ALTIUM.md` — UX benchmark and interaction reference
- `REPOSITORY_AND_CODEBASE.md` — repository map and implementation boundaries

Each document should answer a different question. Avoid duplicating whole
sections across files unless the duplication is essential for discoverability.

---

## 7. Current Codebase Reality vs Target Architecture

The repository is in an intermediate stage.

The current workspace already has healthy separation at the crate level, but it
has not yet reached the full target architecture described in
`ARCHITECTURE.md`.

In particular:

- the current app crate still owns more editing flow than the long-term design
  should allow
- native `.snx*` parser/writer responsibilities exist (currently inside
  `oxide-engine`), but the future raw-document and engine split is still ahead
- some behavior is still organized around application update handlers rather
  than a dedicated engine crate

This is acceptable for the current phase, as long as the direction stays clear.

The repository should evolve toward a stricter structure where:

- the editor UI is only a client of editing commands
- the semantic model is explicit and stable
- document mutation is centralized
- rendering remains derived and cacheable

---

## 8. Desired Medium-Term Expansion

As the project matures, this repository is expected to grow beyond the current
crate layout.

The most likely additions are:

- `oxide-engine` — command execution, patching, undo/redo orchestration
  *(landed; currently also hosts the native `.snx*` parser/writer)*
- `oxide-model` — semantic model layer
- `oxide-document` — raw native `.snx*` document representation with node
  identity and preservation of unknown constructs (extracted from
  `oxide-engine`; pre-v0.9 plan named this `kicad-document`)
- `oxide-erc` — schematic rule check engine *(landed in v0.7)*
- `oxide-sketch` — 2D parametric sketch mode for footprint editor + PCB
  outline (v0.13+; see `docs/internal/SKETCH_MODE_PLAN.md`)
- `oxide-drc` — PCB design rule check engine (v2.0+)
- `pcb-geom` — geometry primitives for PCB (polygon offset, R-tree,
  Delaunay, boolean ops) shared by router, DRC, and render. Added in v2.0.
- `pcb-router` — interactive router (walkaround, shove, diff pair,
  tuning, pour). Added in v2.1. See `internal/docs/PCB_ROUTER_PLAN.md`.

These should be added only when their responsibility is real and clear, not as
speculative abstraction.

The goal is not to maximize crate count. The goal is to keep ownership
boundaries explicit.

---

## 9. Repository Rules

### 9.1. Keep the core shared

Anything required for local editing, rendering, persistence, or project opening
must remain in the shared codebase and must not become Pro-only by accident.

### 9.2. Do not fork behavior by edition in random places

Edition differences should be introduced behind deliberate seams, not by ad hoc
`if pro_enabled` branches scattered through unrelated modules.

### 9.3. Keep docs aligned with code

If the repository structure changes meaningfully, this document must be updated.
If architecture direction changes, `ARCHITECTURE.md` must be updated first.

### 9.4. Preserve native `.snx*` round-trip stability as a repository-wide concern

Round-trip stability is not just the parser's problem. It affects parser,
writer, domain types, rendering assumptions, and editing behavior. Repository
layout should continue to reflect that shared constraint.

> **Pre-v0.9 framing:** earlier revisions of this section read "Preserve
> KiCad compatibility as a repository-wide concern". After the v0.9
> Apache-clean cutover (issue #62), Oxide's canonical formats are the
> native `.snx*` family; KiCad I/O is optional and one-way via
> `oxide-kicad-import`, so the repo-wide constraint is now native
> round-trip stability rather than KiCad compatibility.

---

## 10. Build and Validation Expectations

The repository should always support straightforward local validation.

Core commands:

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

Contributors should be able to understand the codebase by moving from docs to
crate boundaries to implementation modules without needing hidden tribal
knowledge.

That is the standard this repository should hold.

---

## 11. Licensing Statement for Planning

For product and repository planning purposes, the intended licensing model is:

- **Oxide Community:** Apache License 2.0
- **Oxide Pro:** commercial / proprietary terms for Pro-only additions

This document records the intended direction so the repository can be organized
around a clean open-core boundary.

If legal or release files elsewhere in the repository still reflect an older
license position, those files should be updated deliberately in a separate
change rather than by silent drift.

---

## 12. One-Sentence Summary

This repository is the shared engineering home of Oxide: an Apache-clean
EDA editor core with native `.snx*` formats and a clean path to both an
Apache-2.0 Community edition and a commercial Pro edition from the same
codebase. Optional one-way KiCad import lives in the separate GPL-3.0
companion repo `oxide-kicad-import`.
