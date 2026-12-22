<p align="center">
  <img src="assets/screenshots/hero.png" alt="Oxide — schematic editor" width="900">
</p>

<h1 align="center">Oxide</h1>
<p align="center">
  Open-source, AI-first electronics design automation
</p>

<p align="center">
  <a href="https://github.com/alplabai/oxide/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License"></a>
  <a href="https://github.com/alplabai/oxide/releases/tag/v26.12.0"><img src="https://img.shields.io/badge/version-v26.12.0-green.svg" alt="Version"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.97%2B-orange.svg" alt="Rust"></a>
  <a href="https://github.com/alplabai/oxide/wiki"><img src="https://img.shields.io/badge/wiki-user%20guide-blueviolet.svg" alt="Wiki"></a>
  <a href="https://github.com/alplabai/oxide/discussions"><img src="https://img.shields.io/badge/discussions-join-brightgreen.svg" alt="Discussions"></a>
</p>

<p align="center">
  <a href="#features">Features</a> &middot;
  <a href="#screenshots">Screenshots</a> &middot;
  <a href="#building">Building</a> &middot;
  <a href="#roadmap">Roadmap</a> &middot;
  <a href="https://github.com/alplabai/oxide/wiki">Wiki</a> &middot;
  <a href="#contributing">Contributing</a> &middot;
  <a href="#license">License</a>
</p>

---

Oxide is open-source EDA tooling built in Rust with GPU-accelerated
rendering and an Altium Designer-quality UI — schematic editor, live PCB
canvas with push-and-shove routing, DRC, CAM output, and a clean-room
Altium/KiCad/CAMtastic-grade reverse-engineering foundation (`oxide-cam-re`,
128 signal + 16 plane layers). Native file formats (`.aeda`, `.oxsch`, `.oxpcb`, with legacy `.snx*` import)
are line-diffable in git and ~5× smaller than the equivalent JSON.

**Migrating from KiCad?** The optional [oxide-kicad-import](https://github.com/alplabai/oxide-kicad-import)
companion tool (GPL-3.0-or-later, distributed independently) converts
`.kicad_sch` / `.kicad_pcb` / `.kicad_pro` files to Oxide's native
formats one-way. Run it once against your project; open the resulting
`.snxprj` in Oxide.

**Two editions from one codebase:**

- **Oxide Community** (Apache-2.0, free forever) — full schematic + PCB
  editor, routing, DRC, CAM output; 3D viewer (Phase 1), simulation UI
  (Phase 3), and plugin system (Phase 8) land in later releases
- **Oxide Pro** (subscription) — adds Signal AI (Claude-powered design
  copilot), real-time collaboration, and Oxide 365 cloud PLM

> **Status:** Active development — **v26.12.0** (2026-12-09, the latest
> tag; releases are calendar-versioned `v26.x`) — the **Footprint
> Editor** milestone. The `.snxfpt` pad + parametric-sketch editor is
> now enabled: place pads, draw a parametric sketch driven by an
> Apache-clean Newton-LM constraint solver (19 constraint kinds), and
> bake to pads / silk / courtyard. v0.14 completes the active-bar tooling
> (Align / Distribute, Move / Drag, Fill / Region, Text Frame, the
> selection-filter All toggle) and exposes the full constraint set. The
> v0.13 **clean-room schematic renderer** and the **Symbol & Library**
> surfaces (unified Active Bar, `.snxsym` TOML envelope, Library Browser,
> Pick Symbol / Footprint) carry forward.
> [Join the discussion](https://github.com/alplabai/oxide/discussions) or check the [roadmap](#roadmap).

## Features

**What works today (v0.1–v0.14):**

- Open native Oxide schematics (`.snxsch`, `.snxsym`, `.snxprj`); migrate
  legacy KiCad files via the [oxide-kicad-import](https://github.com/alplabai/oxide-kicad-import)
  companion tool
- Full schematic editing: select, move, wire (W), bus (B), label (L),
  component placement (P), delete, rotate (Space), mirror (X/Y)
- Advanced shape tools — Line, Rectangle, Circle, Arc (3-click), Polygon
  (click-by-click), editable drawing Properties with live preview
- Copy/paste, undo/redo (100 levels), save to the native `.snxsch` /
  `.snxprj` format (TOML envelope + TSV bulk blocks, line-diffable in git)
- 8 built-in themes (+ custom) with customizable theme editor
- Altium-style docking panels with drag-to-undock/dock
- Active Bar — 13-button floating toolbar with dropdown menus
- Context menu, in-place text editing (F2), selection filter
- Properties panel with context-aware field editing, Parameter Manager
- **Multi-window editing (v0.7)** — undock any tab into its own OS window
  and edit it independently; each window keeps its own pan/zoom, selection,
  and undo/redo history
- **ERC validation (v0.7)** — 20 Altium-style rules including cross-sheet
  hierarchy checks and net-label conflicts; Messages panel with click-to-zoom
- **Annotation (v0.7)** — four modes, review-and-confirm dialog,
  lock/unlock per designator, project-wide consistency
- F5 net-color palette, F8 ERC, F9 AutoFocus (dim unrelated objects)
- Pin connection matrix (12×12, per-cell severity override)
- Lasso + Inside/Outside/TouchingLine selection modes (Shift+S to cycle)
- Native `.snxsch` / `.snxpcb` formats — TOML envelope + TSV bulk blocks,
  line-diffable, ~5× smaller than JSON, single file per design
- 60fps pan/zoom on schematics with 500+ components
- **Output (v0.8)** — PDF export with bookmarks + theme palette, Altium-spec
  BOM preview with column/variant pickers and CSV/HTML/XLSX export, KiCad
  netlist export, unified Print Preview / Export PDF modal
- **Multi-project workspaces (v0.8)** — multiple projects open side-by-side,
  per-tab project scoping, accent-tinted active project root
- **Altium-style dirty tracking (v0.8)** — closing tabs never prompts;
  project-close lists every dirty file with Save All / Discard All / Cancel
- **Hierarchical sheet polish (v0.8)** — Altium-port-style child-sheet pins,
  per-sheet stroke/fill colours, multisheet style preference
- **TabPill chrome refactor (v0.8)** — 3-sided shared borders, theme-aware
  inactive fill, drag accent from theme
- **Apache-clean native formats (v0.9)** — `.snxsch` / `.snxpcb` are the
  canonical format; KiCad I/O moved to the optional companion tool
- **Component library subsystem (v0.10–v0.11)** — Library Browser tab, DBLib
  row model, SCH Library editor, Component Preview, Pick Symbol/Footprint +
  auto-mount, DigiKey / Mouser / LCSC / JLCPCB distributor adapters,
  per-library git version control + History panel
- **Clean-room schematic renderer + Symbol editor (v0.13)** — renderer
  reimplemented against Oxide-only specs (`docs/RENDERING_RULES.md`,
  IEEE-Std-91); unified Active Bar and TOML `.snxsym` envelope
- **Multi-unit symbols (v0.14)** — `part_count`, per-unit body geometry and
  graphics, unit buttons, two-click rect / line / circle + three-click arc
- **Footprint & sketch editor (v0.14)** — `.snxfpt` pad + parametric-sketch
  editor driven by an Apache-clean Newton-LM constraint solver (19 constraint
  kinds); bake to pads / silk / courtyard; Align / Distribute / Move / Fill /
  Text tooling; CPU 3D-body extrude preview
- **Authoritative netlist contract (v0.14)** — one connectivity derivation in
  `oxide-net` (`build_netlist` / `build_project_netlist`) consumed by ERC,
  net-flood, and export; same-name labels + T-junctions merge correctly
- **Configurable keyboard-shortcut profiles (v0.14)** — grouped, searchable
  in-app editor; menu labels sourced from the command table
- **GPU schematic render path (v0.14)** — `oxide-gfx` aligned to iced's
  wgpu 27; schematic render module via the shader widget (feature-gated)
- **In-Process MNA Sparse Matrix Solver (`oxide-sim`)** — Zero-heap Modified Nodal Analysis
  solver with analytical Jacobians, adaptive Trapezoidal / Gear (BDF) integration, Milne LTE dynamic
  timestep control, and 4-stage convergence recovery cascade ($G_{\text{min}}$ / source stepping / PTC)
- **12-State Mixed-Signal Co-Simulation (`oxide-cosim`)** — IEEE 1164 9-state + decay/charge logic taxonomy,
  continuous $\leftrightarrow$ discrete AtoD / DtoA gateways with Hermite trajectory interpolation,
  and lockstep timestep synchronization
- **Continuous Topological Routing & High-Speed Tuning (`oxide-router`)** — Constrained Delaunay
  Triangulation (CDT), elastic string relaxation push-and-shove, Accordion / Trombone / Sawtooth length tuning
- **Associative Manufacturing & "Draftsman" Engine (`oxide-output`)** — Parametric ASME Y14.5 / ISO 128
  GD&T feature control frames, datum reference frames, live-updating grouped drill tables, and `.snxdraft` documents
- **Multi-Stackup Rigid-Flex Kinematics (`oxide-physics`)** — Homogeneous $4 \times 4$ forward-kinematic
  transformation chains across flexible bending lines with GJK / EPA 3D enclosure collision detection
- **Cleanroom Altium Designer Binary Importer (`oxide-altium-importer`, `oxide-cli`)** — Cleanroom
  OLE2/CFB binary container importer translating `.SchDoc`, `.PcbDoc`, `.SchLib`, `.PcbLib`, and `.IntLib`
  into native Oxide types via GUI and the headless `oxide import-altium` CLI command
- **Crash-Resistant Atomic IO Durability (`oxide-types::atomic_io`)** — Sibling `.tmp` renaming
  and directory fsync ensuring zero data loss across user documents and background CAM exports
- **Multi-Layer Dynamic Trace Retracing (`oxide-router`)** — Single-layer partitioning preserving
  via transitions, push-and-shove outline barriers, and bounded routing advisor cache
- **Interactive Routing Corner Modes (`oxide-router`)** — Shift+Space cycling across 45° bevels, 45° smooth circular arcs, 90° Manhattan, and Any-Angle routing with nanometer waypoint synthesis
- **Hierarchical Net Scoping & Wire Redundancy Pruning (`oxide-net`)** — Strict sheet scoping (`Local`, `Global`, `Hierarchical`) and automated collinear wire loop pruning
- **CAMtastic-Grade Reverse-Engineering Foundation (`oxide-cam-re`, `oxide-types`)** — Gerber/Excellon/ODB++/IPC-D-356 intake foundation with layer-type auto-detection, 2:3 & P-CAD 4:4 coordinate precision, and `MAX_SIGNAL_LAYERS = 128` / `MAX_PLANE_LAYERS = 16` stackup architecture
- **Coplanar Waveguide Field Solvers (`oxide-physics`)** — Conformal mapping characteristic impedance calculations for standard ungrounded CPW and Conductor-Backed Coplanar Waveguides (CBCPW / GCPWG)
- **Power Delivery Network (PDN) Impedance Field Solver (`oxide-rf`)** — $Z_{\text{target}}$ synthesis,
  planar cavity resonance modeling (DC to 10 GHz), and multi-decap RLC optimization

**What's next:**

| Version | Milestone |
|---|---|
| **v1.0** | **Community Preview** — schematic-only release (shipped v1.0.0-rc.1) |
| **v26.11.0–v26.12.0** | **Community Release** — full PCB editor (viewer, routing, DRC, output) — shipped |
| **v2.3–v2.5** | 3D Viewer, Advanced PCB, High-Speed Design |
| **v3.0** | **Pro Release** — Signal AI + plugins + collaboration |
| **v4.0** | Unified simulation view with SPICE, EM, thermal |
| **v5.0** | Oxide 365 cloud PLM |

## Screenshots

<p align="center">
  <img src="assets/screenshots/editor.png" alt="Active Bar with power port dropdown and Properties panel" width="800">
  <br>
  <em>Active Bar with dropdown menus, Selection Filter tags, Properties panel with document options</em>
</p>

<details>
<summary><strong>More themes</strong></summary>

<p align="center">
  <img src="assets/screenshots/cappuchine-theme.png" alt="Catppuccin Mocha theme" width="400">
  <img src="assets/screenshots/gtihubdark-theme.png" alt="GitHub Dark theme" width="400">
  <br>
  <img src="assets/screenshots/solarized-theme.png" alt="Solarized Light theme" width="400">
  <br>
  <em>Catppuccin Mocha, GitHub Dark, Solarized Light — 7 themes built in, fully customizable</em>
</p>

</details>

## Architecture

A 30-crate Rust workspace (`edition = 2024`), an acyclic DAG with
`oxide-app` at the apex and `oxide-types` as the shared foundation:

```
oxide/
├── crates/
│   ├── oxide-app/                 # Main binary — iced 0.14 app (panels, dock, canvas, editors)
│   ├── oxide-types/               # Domain types — schematic/PCB/layer/theme — NO rendering deps
│   ├── oxide-engine/              # Command / patch / undo engine for schematic edits
│   ├── oxide-net/                 # Authoritative netlist + connectivity contract
│   ├── oxide-erc/                 # ERC rule engine (+ oxide-erc-dsl)
│   ├── oxide-rules/               # Design rules & constraint validation engine
│   ├── oxide-physics/             # Layer stackup, transmission lines, material physics
│   ├── oxide-router/              # Interactive routing & topological autorouter (A*, Situs, Glossing)
│   ├── oxide-compute/             # GPU-accelerated compute (wgpu WGSL & CPU Rayon for DRC, Thermal, FDTD, Congestion)
│   ├── oxide-ml/                  # Embedded pure-Rust ONNX inference engine (tract-onnx, learned routing heuristics)
│   ├── oxide-ai/                  # Signal AI copilot & LLM integration layer
│   ├── oxide-sim/                 # Native SPICE & transient/AC simulation engine
│   ├── oxide-rf/                  # RF & Telecommunications S-parameters, modulations & eye diagrams
│   ├── oxide-mcu/                 # Virtual MCU architectures & peripheral/memory emulators
│   ├── oxide-cosim/               # Universal multi-domain co-simulation & FPGA logic bridge
│   ├── oxide-proto/               # High-speed protocol analyzer models (PCIe, USB, DDR5, I2C, SPI, UART)
│   ├── oxide-cli/                 # Headless Hardware-as-Code CI/CD runner and validator
│   ├── oxide-altium-importer/     # Altium Designer .SchDoc/.PcbDoc importer
│   ├── oxide-sketch/              # Apache-clean Newton-LM constraint solver + sketch schema
│   ├── oxide-bake/                # Sketch → footprint bake (pad / silk / courtyard / mask / …)
│   ├── oxide-output/              # PDF / netlist / BOM export pipeline (+ oxide-bom)
│   ├── oxide-renderer/            # Domain types → render primitives (+ oxide-gfx wgpu pipelines)
│   ├── oxide-library/             # .snxlib component library — port/adapter model (+ oxide-library-server)
│   ├── oxide-widgets/             # Reusable iced widgets (tree view, active bar, previews)
│   ├── oxide-3d-model-importer/   # STEP / WRL importer for 3D body attach
│   └── chrome-catalog/           # UI component catalog testbed
└── Cargo.toml
```

**Design principles:**

- **Native `.aeda` / `.ox*` formats first.** `#!aeda/2` (`.aeda`, `.oxsch`, `.oxpcb`, `.oxprj`) is the canonical AEDA v2.0 format (pipe-delimited `u=100um` IR, Merkle-hashed, line-diffable, ~4.5×–35.8× smaller than KiCad/JSON), with automatic `v1` `.snx*`/`.doc*` migration. One-way KiCad → Oxide import is an optional, independently-distributed companion tool.
- **Elm architecture (MVU).** iced's `state → view → Message → update` cycle; `view` is pure, `update` is the only mutation site and never blocks — all IO returns as a `Task`. No process-global mutable state. Enforced by `tests/elm_architecture_test.rs`, not just convention.
- **Headless-first verification.** Every GUI surface is tested without a display server: widget-tree + keyboard/mouse simulation (`iced_test`), `.ice` scenario replay (`record-scenarios` feature), deterministic pixel snapshots (`tests/golden/snapshots/`), and in-process Burn local AI (`oxide-ml::burn_nets` — pure-Rust CPU, deterministic, no cloud).
- **Domain logic in domain crates.** Types and engines below `oxide-app` carry zero `iced`/`wgpu` deps (Cargo-enforced); connectivity is derived once in `oxide-net` and read everywhere else, never re-derived.
- **Multi-window by default.** Built on `iced::daemon`; every undocked tab gets its own engine + canvas keyed by window id, so two schematics can be edited in parallel without cross-talk.
- **Nanometer coordinates.** `i64` nanometers internally; exact in both metric and imperial — no float `EPS` comparisons for "same point".
- **Canvas for schematic, Shader for PCB.** CPU tessellation for schematics, GPU instanced rendering (`oxide-gfx`, wgpu 27) for large PCB scenes.

## Hardware Requirements

Oxide uses [wgpu](https://wgpu.rs) for hardware-accelerated rendering and
expects a modern GPU with effective Vulkan 1.1 (Linux), DirectX 12 (Windows),
or Metal (macOS) support. In practice this means **a GPU released around 2014
or later** — Intel HD Graphics 4400+, NVIDIA GeForce 600-series and newer, AMD
Radeon HD 7000-series and newer, or any Apple Silicon Mac.

Older GPUs that only expose legacy OpenGL may still launch the app via the
fallback path, but expect rendering glitches such as overlapping panels and
broken layout — these GPUs are not supported.

## Building

**Prerequisites:** Rust 1.97.0 — pinned via `rust-toolchain.toml`, so `rustup`
installs it automatically; this is also the MSRV (we build and support exactly
this toolchain) — and a GPU supporting Vulkan, Metal, or DX12.

```bash
git clone https://github.com/alplabai/oxide.git
cd oxide
cargo run -p oxide-app          # Run
cargo test --workspace           # Test
cargo clippy --workspace -- -D warnings  # Lint
```

## Roadmap

| Milestone | Version | Status |
|---|---|---|
| Scaffold — Iced shell, panels, themes, dock system | v0.1 | Done |
| Parser — KiCad format read/write, domain types | v0.2 | Done |
| Canvas — wgpu pan/zoom/grid, Altium-style camera | v0.3 | Done |
| Schematic Viewer — render all elements, multi-sheet nav | v0.4 | Done |
| Schematic Editor — select, move, wire, undo/redo, save | v0.5 | Done |
| Full SCH Editor — copy/paste, labels, components, Active Bar | v0.6 | Done |
| Validation + Multi-Window — ERC, annotation, pin matrix, undockable tabs | v0.7 | Done |
| Output — PDF, BOM, netlist, multi-project workspaces, dirty tracking | v0.8 | Done |
| Native file formats — `.snxsch` / `.snxpcb` TOML+TSV; KiCad I/O via oxide-kicad-import companion | v0.9 | Done |
| Library Browser tab — read-only `.snxlib` table | v0.10 | Done |
| Library & Polish — full DBLib model, SCH Library editor, Component Preview, picker + auto-mount, distributor adapters | v0.11 | Done |
| Symbol & Library — clean-room schematic renderer, unified Active Bar in symbol editor, `.snxsym` TOML envelope | v0.13 | Done |
| Footprint Editor — `.snxfpt` pad + parametric-sketch editor, Newton-LM solver (19 constraints), Align/Distribute/Move/Fill/Text tooling | v0.14 | Done |
| **Community Preview** — schematic-only editor | **v1.0** | Done (v1.0.0-rc.1) |
| PCB Viewer — GPU rendering, layers, cross-probe | v26.11.0 | Done |
| PCB Routing + DRC + Output | v26.11.0–v26.12.0 | Done |
| **Community Release** — full schematic + PCB editor | **v26.12.0** | Done |
| 3D Viewer, Advanced PCB, High-Speed Design | v2.3–v2.5 | |
| **Pro Release** — Signal AI + plugins + collaboration | **v3.0** | |
| Simulation — SPICE, EM, thermal, simulation wizards | v4.0–v4.1 | |
| **Oxide 365** — cloud PLM, BOM Studio, ERP bridge | **v5.0** | |

See [docs/ROADMAP.md](docs/ROADMAP.md) for the detailed version plan, and [docs/ALTIUM_VS_OXIDE_MASTER_ROADMAP.md](docs/ALTIUM_VS_OXIDE_MASTER_ROADMAP.md) for the Altium vs. Oxide competitive analysis and 8-phase industrial dominance roadmap.

## Documentation

The **[Oxide Wiki](https://github.com/alplabai/oxide/wiki)** is the user
guide — installation, quick start, keyboard shortcuts, and feature-by-feature
walkthroughs (ERC, annotation, multi-window editing, hierarchical sheets,
net-color pen, the library subsystem, the symbol + footprint editors, themes,
and more), plus an FAQ and roadmap.

Start with **[Quick Start](https://github.com/alplabai/oxide/wiki/Quick-Start)**
to open your first Oxide project, or jump straight to
**[Keyboard Shortcuts](https://github.com/alplabai/oxide/wiki/Keyboard-Shortcuts)**
for the full reference. In-repo docs live under
[`docs/`](docs/) — see [ROADMAP.md](docs/ROADMAP.md),
[LICENSING.md](docs/LICENSING.md), and
[REPOSITORY_AND_CODEBASE.md](docs/REPOSITORY_AND_CODEBASE.md).

## Contributing

Oxide is open source and we welcome contributions from everyone — whether
you're an EDA professional, a Rust developer, or someone who just wants to
help build a better design tool.

**Ways to contribute:**

- Report bugs or rendering discrepancies
- Add test fixtures from real projects
- Implement a feature from the [roadmap](docs/ROADMAP.md)
- Fix an [open issue](https://github.com/alplabai/oxide/issues)
- Improve documentation

**Quick start:**

```bash
git clone https://github.com/alplabai/oxide.git
cd oxide
cargo build --workspace
cargo run -p oxide-app
```

See **[CONTRIBUTING.md](CONTRIBUTING.md)** for the full guide: branching
workflow, crate map, code style, and good first issues.

## License

Oxide Community Edition is licensed under the [Apache License 2.0](LICENSE).
The main repository contains no GPL-derived code; Apache consumers (anyone
embedding or linking against Oxide) get a clean Apache codebase with no GPL
aggregation in their build closure.

KiCad migration is provided via the optional [oxide-kicad-import](https://github.com/alplabai/oxide-kicad-import)
companion tool, which is **GPL-3.0-or-later** because it implements KiCad's
file format with structure derived from KiCad's GPL-3.0 source. The two
projects are distributed independently. See [docs/LICENSING.md](docs/LICENSING.md)
for the full rationale and the audit trail behind the two-repo split.

Copyright 2026 [Alp Lab AI](https://github.com/alplabai)
