# Changelog

All notable changes to Oxide ship here. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html), both strictly.

## Format

- **Release heading:** `## [X.Y.Z] — YYYY-MM-DD`, newest first, directly under `## [Unreleased]`. Never `— unreleased` on a section you intend to tag.
- **Section heading:** `### <Type> — <scope>`, where `<Type>` is one of Keep a Changelog's six — **Added**, **Changed**, **Deprecated**, **Removed**, **Fixed**, **Security**. The scope suffix is free text (`### Fixed — netlist`); drop it when the section covers the whole release (`### Changed`). Lead with the type so a reader scanning for regressions finds every `Fixed` without reading section titles.
- **No `####`.** Sub-scope goes in the suffix after a colon: `### Added — footprint editor: sketch constraints`.
- **Note sections** are allowed alongside the types, because they record something other than a change: `### Breaking changes`, `### Deferred to <version>`, `### Constraints — …`, `### Upgrade notes`, `### Known issues / workarounds`, `### Issues closed`, `### Provenance`, `### Versions affected`. Anything that *is* a change takes a type instead — don't reach for a note heading to avoid choosing one.
- **Close every section** with `[Full changelog](https://github.com/alplabai/oxide/compare/v<prev>...v<this>)`, where `<prev>` is the previous *tag* — not the previous section. v0.12.0 and v0.6.2 have no section, and v0.6.2 has a tag with none.

## Release mechanics

Each release section is authored **before** the `vX.Y.Z` tag is created, so the release workflow picks it up as the GitHub Release body. `.github/workflows/release.yml` ("Extract CHANGELOG entry for this tag") matches `## [X.Y.Z]` against the tag with the leading `v` stripped — so that heading line is load-bearing and must not be reworded.

**Nothing enforces this.** A missing section is not an error — the workflow silently falls back to auto-generated notes, so a tag cut without a section still ships, just with a worse release page. This file previously cited `.claude/hooks/pre-release-guard.sh` as the enforcement; that path is gitignored and no such hook exists.

## [Unreleased]

### Changed — Licensing & Toolchain (`GPL-3.0-or-later`, `rustc 1.100.0`, `smallvec 2.0.0`)

- Relicensed workspace from `Apache-2.0` to `GPL-3.0-or-later` (`LICENSE-APACHE` preserved; `NOTICE` updated with `sculta` MIT, `OpenCADStudio` GPL-3.0-or-later, `ocs_constraints` LGPL-2.1-or-later, `ocs_geom` MPL-2.0, and historical `signex` Apache-2.0 attributions; FSL-1.1-ALv2 revisions excluded).
- Bumped pinned toolchain in lockstep (`rust-toolchain.toml`, `Cargo.toml`, `.github/workflows/*.yml`) from `1.97.0` to `1.100.0` to support `smallvec = "2.0.0"` (`214` `SmallVec<[T; N]>` → `SmallVec<T, N>` migrations in `vendor/sculta-{core,cad,sheet}`, `#![allow(deprecated)]` reducing `sculta-core` warnings `218 → 41`).

### Added — Vendored CAD/CSG/MCAD Kernels, G0–G4 Curves, Live CLI & WGSL Pipelines (`2026-12-30`)

- **Vendored pure-Rust kernels (`vendor/`, `9.7 MB`, zero `wgpu`/`iced` conflict):** `sculta-{core,lang,cad,print,sheet,fem}` (`MIT`), `ocs_constraints` (`LGPL-2.1-or-later`), and `ocs_geom` (`MPL-2.0`, zero `solidcore` git dep).
- **Native typed APIs (`crates/`):** `pcb_geom::{continuity_curve (G0–G4 f64 + Bishop frames + curvature comb), bvh4 (128 B 4-wide SoA), csg_partition, native_cad}`, `oxide_3d_model_importer::native_step`, `oxide_physics::native_mcad`, and `oxide_renderer::pcb3d::{instancing, cpu_pbr_oracle}`.
- **Live `oxide-cli` MCAD vertical slice (`crates/oxide-cli/src/mcad_cli.rs`):** Added `step-export` (with `--holes`), `step-inspect`, `mcad-dfm`, `sheet-bend`, and `pbr-oracle` subcommands while shrinking `main.rs` (`1,358 → 1,355` lines).
- **Live `oxide-gfx` `wgpu v27.0.1` WGSL pipelines:** Added `wire_storage.rs` (`WireSegmentGpu` exact `64 B/seg` = `6×` VRAM cut vs `384 B` + compat fallback) and `viewcube.rs` (`VIEWCUBE_WGSL`, `SILHOUETTE_WGSL`, `MESH_RTE_WGSL` with Zebra stripe toggle), backed by `naga 27.0.3` validation (`wgsl_validation_oracle` `2/2`).
- **Real `wgpu` `--gpu-probe` (`oxide_app::gpu_probe`):** Enumerates real adapter, reports `max_storage_buffers_per_shader_stage` (`1048576` on host Vulkan), selects matching wire shader, and exits non-zero on failure.

### Added — Reverse-Engineering Foundation & Stackup Constants (`oxide-types`, `oxide-cam-re`)

- **128-Layer Stackup Constants & CAM Types (`oxide-types`)** — Added `MAX_SIGNAL_LAYERS = 128`, `MAX_PLANE_LAYERS = 16`, `CamLayerType`, and `CoordinatePrecision` (`Format2_3`, `Format4_4Pcad`, `Format4_6Metric`).
- **CAM Reverse-Engineering Crate (`oxide-cam-re`)** — Scaffolded pure-Rust CAMtastic-grade intake crate with filename/extension layer-type auto-detection (`detect_layer_type`), `CamLayer`, `ExtractedNet`, and `CamReError`.

### Added — Schematic Hierarchical Scoping & Redundancy Pruning (`oxide-net`)

- **Hierarchical Net Scoping Engine (`oxide_net::scoping`)** — Added strict net scope resolution (`NetScope::Local`, `NetScope::Global`, `NetScope::Hierarchical`) via `resolve_scoped_net_name` with canonical global power rail identification (`GND`, `VCC`, `+5V`, `VDD`, etc.).
- **Wire Redundancy & Loop Pruner (`prune_wire_redundancies`)** — Automated planar wire graph cleaner that merges collinear overlapping segments and dissolves zero-length wires.

### Added — Interactive Routing Corner Modes & Waypoint Synthesis (`oxide-router`)

- **Corner Mode State Machine (`oxide_router::interactive::CornerMode`)** — Implemented Shift+Space corner mode cycling across `FortyFiveDeg` (45° bevels), `FortyFiveArc` (45° with curved circular fillets), `NinetyDeg` (Manhattan orthogonal), and `AnyAngle` (freeform direct line).
- **Corner Waypoint Generator (`generate_corner_waypoints`)** — Synthesizes high-precision nanometer/micrometer intermediate corner waypoints with directional bevel priority.

### Added — Manufacturing Defect DRC & Geometric Rules (`oxide-rules`)

- **Acid Trap Detection (`AcidTrapRule`, `RuleViolationType::AcidTrapViolation`)** — Detects acute copper angles ($\theta \le 45^\circ$) between adjacent track segments where chemical etchant pools during fabrication.
- **Copper Sliver Detection (`CopperSliverRule`, `RuleViolationType::CopperSliverViolation`)** — Verifies minimum copper feature and island widths ($w \ge 100\,\mu\text{m}$) preventing narrow copper slivers from peeling off substrates.

### Added — RF & Transmission Line Conformal Field Solvers (`oxide-physics`)

- **Coplanar Waveguide Solvers (`calculate_coplanar_waveguide`, `calculate_grounded_coplanar_waveguide`)** — Conformal mapping characteristic impedance calculations ($Z_0$) for standard ungrounded CPW and Conductor-Backed Coplanar Waveguides (CBCPW / GCPWG) utilizing complete elliptic integral ratio approximations.

### Added — Cleanroom Altium Designer Binary Importer CLI (`oxide-cli`, `oxide-altium-importer`)

- **Headless Altium Importer Subcommand (`oxide import-altium`)** — Added CLI command to ingest proprietary Altium OLE2/CFB binary containers (`.SchDoc`, `.PcbDoc`, `.SchLib`, `.PcbLib`, `.IntLib`) and convert to native Oxide EDA types, with support for JSON export and conversion summary reporting.
- **Extracted Library Serialization** — Implemented `serde::Serialize` and `serde::Deserialize` derives for `ExtractedIntLib` in `oxide-altium-importer`.

### Added — Atomic IO File Persistence & Durability (`oxide-types`, `oxide-app`)

- **Fsync Durability & Sibling Temp Replacement (`oxide_types::atomic_io`)** — Implemented `atomic_write_stream` ensuring write durability and directory-level fsync to prevent 0-byte file truncation upon process crash or power loss.
- **Background Manufacturing CAM Exports** — Offloaded all 10 CAM export pipelines (`Gerber`, `Excellon`, `PickAndPlace`, `IPC-2581`, `DXF`, `DWG`, `DWT`, `CBR`, `CDR`, `Draftsman`) to `tokio::task::spawn_blocking` with atomic writes to guarantee responsive UI threads.

### Fixed — Multi-Layer Route Retracing & Push-and-Shove Boundary Preservation (`oxide-router`, `oxide-ml`)

- **Multi-Layer Route Retracing (`oxide_router::optimization::retrace`)** — Fixed multi-layer trace retracing by partitioning complex routes into contiguous single-layer runs, preserving layer transitions and via structures while maintaining original segments on blocked A* searches.
- **Push-and-Shove Barrier Invariant** — Added obstacle collision guards in `oxide-router::conflict` preventing displacement of fixed board outlines and keepout zones.
- **Bounded Routing Advisor Cache (`oxide_ml::routing_advisor`)** — Added bounded FIFO cache eviction (`MAX_CACHE_SIZE = 10_000`) preventing unbounded memory growth during long interactive routing sessions.

### Fixed — Discrete-Event Delta-Cycle Simulation (`oxide-cosim`)

- **Monotonic Logic Event Ordering (`LogicEvent`)** — Added `sequence_id: u64` and enforced complete equivalence between `PartialEq`, `Eq`, and `Ord` (`total_cmp` on timestamp -> `sequence_id` -> `signal_id` -> `new_state`), fixing `BinaryHeap` ordering violations during delta-cycle simulation.

### Fixed — In-Process Circuit Simulation Engine & Dedicated Copilot State (`oxide-app`)

- **In-Process MNA Simulation** — Replaced mock simulation runs with real in-process `InProcessMnaSolver` transient analysis with honest component connectivity diagnostics.
- **Prompt State Separation** — Added dedicated `copilot_prompt_input` state field in `DocumentState` / `PanelContext` preventing corruption of the persistent `component_filter`.

### Added — Interactive Menu Bar Action Wiring (`oxide-app`)

- **Active Navigation & Placement Commands** — Wired previously stubbed menu entries to live app handlers including `ZoomIn`, `ZoomOut`, `PlacePowerPort`, `PlaceText`, `PlaceNoConnect`, `PlaceSheetEntry`, `CloseAllDocuments`, and `About`.

### Added — Autonomous Component Harvester, Generative Ingest & IPC-7351C Synthesis (`oxide-library`, `oxide-bake`)

- **Multi-Tier Harvester & Scraper Cascade (`oxide-library::harvester`)** — Autonomous discovery cascade with local SQLite caching, distributor REST APIs (DigiKey, Mouser, LCSC, JLCPCB), open hub connectors, web crawlers, and generative fallbacks. Features token bucket rate limiting (`TokenBucket`), jittered exponential backoff (`BackoffConfig`), and SHA-256 artifact deduplication.
- **Procedural Multi-Gate Symbol Generator (`oxide-library::symbol`)** — Automatic multi-gate partitioning splitting homogeneous dual/quad op-amps and logic buffers into $K$ functional gates with shared/dedicated power units (Part 0), and heterogeneous ICs/MCUs by IO banks. Employs energy-minimizing spatial pin arrangement (Inputs on Left, Outputs on Right, Power on Top, Ground on Bottom), strict 100-mil ($2.54\,\text{mm}$) grid snapping, and active-low overbar/bubble styling.
- **Mathematical IPC-7351C Footprint Synthesizer (`oxide-bake::ipc7351`, `oxide-bake::parametric`)** — Closed-form solder fillet land pattern generation ($Z_{\text{max}}, G_{\text{min}}, X, Y, C$) across Density Levels A (Most), B (Nominal), and C (Least). Implements solder mask radial clearance expansion ($+0.05\,\text{mm}$), thermal pad paste window-panning (subdivision into $M \times N$ apertures for $>2.0 \times 2.0\,\text{mm}$ pads achieving $60-70\%$ coverage), and courtyard bounding hulls.
- **Procedural 3D B-Rep Package Extruder (`oxide-bake::ipc7351::extrusion_3d`)** — Automated procedural 3D package generation (`Package3DExtruder`) outputting embedded `Body3D` primitives and 3D Wavefront OBJ / B-Rep mesh data with Pin 1 orientation chamfer notches anchored to $(x=0, y=0, z=0)$.
- **Senior QA Verification Engine (`oxide-library::qa`)** — Anti-hallucination verification suite enforcing `GATE-PIN-01` (100% bijective 1:1 mapping between symbol pins and footprint pads), `GATE-IPC-02` (minimum copper clearance $\ge 0.10\,\text{mm}$), and `GATE-STEP-03` (3D body height and coplanarity verification).

### Added — Telecommunications, RF & Signal Integrity Engine (`oxide-rf`, `oxide-app`)

- **2-Port S-Parameter Network Analysis (`oxide-rf::s_param`)** — Complete 2-port scattering matrix analysis (`SParameters2Port`, `SParameterDataset`) supporting return loss, insertion loss, VSWR, normalized input impedance, and standard Touchstone v1.1 `.s2p` file export.
- **Digital & Analog Modulation Synthesizer (`oxide-rf::modulation`)** — Comprehensive baseband symbol mapping across AM, FM, ASK, FSK, BPSK, QPSK, and 16/64/256-QAM schemes with Gray-coded constellations and AWGN channel models.
- **Eye Diagram Analysis & SI Metrics (`oxide-rf::eye_diagram`)** — 2-UI eye diagram windowing and measurement pipeline calculating eye height, eye width, eye opening ratio, jitter (RMS and peak-to-peak), and signal-to-noise ratio (SNR).
- **RF & Telecom Interactive Dock Panels (`oxide-app::panels::telecom`)** — Interactive Smith Chart projection, persistence-mode Eye Diagram canvas, and I/Q Constellation scatter plots with real-time EVM and SNR readouts.

### Added — Git2-Based EDA Dependency Manager (`oxide-types::project`)

- **Project Dependency Tracking (`ProjectDependency`, `GitSource`, `GitReference`)** — Declared version-controlled dependencies in `.snxprj` supporting Git tags, branches, specific commit SHAs, and semver constraints.
- **Reproducible Lockfiles (`ProjectLockfile`, `LockedDependency`)** — Deterministic `project.lock` file storing resolved 40-character commit OIDs, tree hashes, and local installation paths.

### Added — Universal MCU, External Storage & FPGA Co-Simulation Engine (`oxide-mcu`, `oxide-cosim`)

- **Virtual Display & Touchscreen Simulation (`oxide-mcu::peripheral::display`)** — Full emulation models for Character LCDs (HD44780 16x2/20x4), Monochrome OLED/LCDs (SSD1306 128x64/128x32, ST7565, PCD8544), Color TFT LCD Controllers (ILI9341 240x320, ST7789 240x240, GC9A01 Round Display, SSD1963 800x480), LED Matrix / 7-Segment displays (MAX7219 8x8, TM1637 4-digit), and Touchscreen Controllers (XPT2046 SPI Resistive Touch, FT6236 / GT911 I2C Capacitive Multi-touch). Compatible with `embedded-graphics` framebuffers.
- **Multi-Vendor MCU Architecture Profiles (`oxide-mcu::arch`)** — Support for 15+ processor core profiles across **Espressif** (ESP32 Xtensa LX6/LX7 & RISC-V), **Microchip / Atmel** (AVR 8-bit ATmega/ATtiny, PIC 8/16/32-bit MIPS), **RISC-V** (WCH CH32V, SiFive FE310, RP2350 Hazard3), **STMicroelectronics** (STM32 Cortex-M series), **NXP** (S32K, LPC, i.MX RT 600MHz), and **Texas Instruments** (MSP430 16-bit RISC, C2000 32-bit DSP/MCU).
- **Harvard vs Von Neumann Memory Architectures** — Independent 16-bit program flash and 8-bit SRAM/EEPROM address space modeling for AVR 8-bit & PIC 8/16-bit (`MemoryModel::HarvardSplit`) alongside unified 32-bit address spaces (`MemoryModel::VonNeumann32`).
- **External Non-Volatile & Volatile Memories (`oxide-mcu::storage`)** — Complete emulation models for:
  - **I2C EEPROM (`I2cEeprom`)**: Microchip 24LCxx series (`24LC04` through `24LC1025`) with page buffer writes and sequential stream reads.
  - **SPI EEPROM (`SpiEeprom`)**: Microchip 25LCxx series (`25LC256`) with Write Enable Latch (`WREN`/`WRDI`) and Status Register (`RDSR`).
  - **SPI & Quad-SPI NOR Flash (`SpiFlash`)**: Winbond W25Qxx & Macronix MX25xx (`W25Q64`, `W25Q128`) with Quad Fast Read (`0xEB`), Sector Erase 4KB (`0x20`), Block Erase 64KB (`0xD8`), Chip Erase, Page Program (`0x02`), JEDEC ID (`0x9F`), and SFDP discovery tables.
  - **SPI & Quad-SPI PSRAM (`SpiRam`)**: APMemory / ISSI PSRAM (`APS6404L`, `APS3204L`) with continuous high-throughput burst streaming.
  - **Parallel SRAM (`ParallelSram`)**: Asynchronous 16-bit FMC/FSMC bus controller with Byte High/Low Enable (`BHE`/`BLE`) and atomic 8/16/32-bit accesses.
- **FPGA Digital Logic Co-Simulation Bridge (`oxide-cosim::fpga_bridge`)** — Cycle-accurate HDL simulator bridge (`FpgaBridge`) with real-time FPGA clock cycle stepping synchronized with analog SPICE timesteps, digital pin vector states (`Zero`, `One`, `HighZ`, `Undefined`), and memory-mapped AXI4-Lite / Wishbone bus registers.

### Added — PCB GPU shader render (experimental, default-off)

- **GPU scene render path** — the PCB editor canvas can render traces, pads, vias, and zones through the `oxide_gfx` wgpu pipelines via iced's `shader` widget instead of CPU `canvas::Frame` tessellation. Gated behind `feature_flags::PCB_GPU_RENDER` (default `false`) plus a Preferences toggle; the CPU path stays the default until GPU visual parity is confirmed on hardware.
- **CPU↔GPU draw-order parity lock** — a shared `oxide_gfx::scene::order` module defines the canonical bucket draw order both paths walk, so neither path can drift silently.

### Fixed

- **`wgpu` / `glyphon` Ecosystem Alignment** — Pinned `oxide-gfx` dependencies to `wgpu 27` + `cryoglyph 0.1.0` (matching `iced 0.14.0`), eliminating runtime pipeline panics and library version mismatches while retaining GPU-instanced text rendering.
- **SurrealDB 3.2.4 Deserialization & Query Unification** — Updated `oxide-library-server` database queries to take `surrealdb::types::Value` explicitly at index `0usize` and convert via `into_json_value()` into strictly typed `ComponentRowRecord` and `PrimitiveRecord` structures, fixing compilation under the SurrealDB 3.2.4 value system.
- **GPU concave polygon fill** — the polygon pipeline fanned every contour from its first vertex, which is exact only for convex shapes; a concave copper pour/rule-area bridged triangles across the notch and painted copper where the pour had none. `append_fill` now triangulates via `oxide_sketch::ear_clip`, matching the CPU `frame.fill` (lyon) result exactly (pinned by a shoelace-area regression test). Found and fixed a latent bug in `ear_clip` itself while wiring it up: a bridge edge created by clipping one ear could pass exactly through another still-remaining vertex, letting the algorithm approve an invalid ear and collapse the rest of the polygon into a self-intersecting remainder — `is_ear`'s occlusion test now also blocks on a non-corner vertex sitting exactly on the ear's boundary.
- **GPU overlay z-order** — `gpu_scene()` folded overlay geometry (active-layer zone highlight, selection highlight, DRC markers, ratsnest) into the base `polygons`/`lines`/`circles` buckets, which the GPU draws before other base content — so an overlay meant to sit on top rendered underneath it. Overlays now stay in their own buffers and composite in a dedicated pass strictly after every base bucket, matching the CPU `draw_scene` overlay pass.
- **GPU dashed lines** — `line.wgsl` declared the per-instance `style` field but never consumed it, so `RATSNEST_STYLE_DASHED` / keepout / DRC-overlay segments rendered solid on the GPU. The fragment shader now derives a dash/gap pattern from `camera.mm_per_px` (reproducing the CPU's literal 8px dash / 5px gap at any zoom) and discards the gap portions.
- **GPU text now pans with the view** — glyph text rasterised for the GPU path was scaled by zoom but never translated by the pan offset, so labels drifted off the geometry they annotate on any pan; the screen-space pan term is now applied.
- **Bounded GPU buffer growth** — the line/circle/arc/polygon instance buffers are clamped to the device `max_buffer_size` before reallocation, so a pathological board degrades to a truncated draw instead of panicking the render thread.
- **Preferences dirty-tracking (review #308 findings 1-2)** — `preferences_draft_differs()` compared only the 7 appearance drafts, so theme import (a same-tag `custom_theme` content swap), a pending keymap rebind, or a component-class edit could get silently clobbered back to "clean" by the next unrelated appearance-draft change, letting Close discard it with no prompt. A `preferences_dirty_sticky` flag now pins the one imperative edit the comparator structurally cannot see (theme import); `preferences_has_unsaved_changes()` (`sticky || comparator`) is the single source every dismiss route checks. Every dismiss route — the in-dialog X, Esc, and an OS close request (Alt+F4 / native ✕) on the detached Preferences window — now refuses to close while dirty instead of silently reverting.

### Changed

- **GPU glyph atlas now trims each frame**, and GPU text prep/draw failures log once instead of being swallowed silently.
- **Removed the dead `SCHEMATIC_GPU_RENDER` flag** — it gated no live path (the schematic GPU adapter is compiled and tested but not yet mounted).
- **One GPU scene renderer, not two** — `schematic_shader` was a second, unmounted copy of `scene_shader`'s five pipelines that had drifted apart from it on upload skipping, overlay compositing, draw order and error reporting; mounting it as written would have deep-copied the whole `Scene` every frame and dropped every overlay. It is gone, and `scene_shader` is now parameterised by a `SceneSurface` marker so each editor surface gets its own pipeline slot — iced keys a stored pipeline by the primitive's `TypeId` in one process-wide map, so two surfaces sharing a type would overwrite each other's instance buffers and camera. The deleted copy held the only test in the tree pinning the glyph-atlas `trim` override; that guard now watches the pipeline that actually renders.
- **Preferences draft-seeding deduplicated** — opening and reverting the dialog now share one `seed_preferences_drafts_from_live()` helper instead of two independently-maintained copies of the same 8 assignments, closing the add-a-field-to-one-but-not-the-other drift hazard. The native-close revert backstop is now gated on the dirty flag (skips the keymap-profile rebuild + canvas cache clears on a no-op close), the double content-cache invalidation in `revert_preferences_drafts` is gone, and boot reads the persisted GPU-render preference once instead of three times.

## [26.12.1] — 2026-12-15

The **v26.12.1** patch — 98 commits, 2026-12-09 → 2026-12-15. The SS-0b
admission wave finishes (parts 2–5), community-testing fixes land (the dead
mouse zone beside the welcome card, T-junction key perf), and the first
proposed ADR of the line — run-time plugins — is opened.

### Added — admission subject SS-0b (parts 2–5)

- **Catalog capability, session-wide list and mode gate** (part 2) — admission
  gates edits on catalog capability with a fail-closed session-wide list and an
  Allow-only pass; preference-only writers stay read, and each edit of a list is
  admitted with every row's class kept.
- **Consent tickets** (part 3) — the core holds the tickets: revisions move on
  content changes only, a discard of unsaved content moves the revision, the
  revision tracker fails closed, and only admission drives a consent store.
- **Owed-work re-admission and rollback** (part 4) — owed work is admitted
  again, and an unsolved or denied sketch move is rolled back.
- **Decision journal** (part 5) — admission's decisions are journalled with a
  golden table, monotonicity and the ambient-read ratchet; with no ceiling,
  only the core's own policy snapshot row is admitted (ADR-0008 D21).
  ADR-0008's exit notes record the SS-0b decisions on exit checks (1) and (9)
  and NP2, and **ADR-0009 run-time plugins** lands as proposed.

### Fixed — community & platform

- **The mouse works beside the welcome card and a floating panel** (#3951).
- **Design Checklist** reads in a narrow window, a number typed with a comma is
  refused with one clear reason, and the 3D stack legend steps aside for
  popovers (#3942); a linked check that did not cover the whole design says
  "incomplete" with its warnings counted, not "Check passes" (#3937); DRC rule
  remarks no longer fail Validate, deliberate rule notes are warnings, and
  findings survive the line cap (#3919, #3921).
- **`restore_revisions`** waits for work under way in a footprint, symbol or
  block diagram (#3933), refuses a document that moved since the caller's
  confirm via `expect_revisions` (#3931), and Undo mid-shape no longer draws on
  a missing point (#3936).
- **Windows packaging** — the icon, version block and manifest link to
  `signex.exe` only (#3928), and the main thread reserves an 8 MB stack on MSVC
  targets so startup fits a small stack (#3797, #3804, #3807).
- **Schematic** — edge-pan stops at the sheet limit and the off-sheet cue
  measures only bodies and labels (#3859), a part outside the sheet border
  shows a warning cue (#3845), and agent and CLI placements snap to the sheet's
  own grid, kept in the `.snxsch` header (#2874).

### Breaking changes

- **The CLI keymap commands are removed** (#3349, #3451); the quit's keymap
  wait is pinned and two 26.12.0 notes corrected (#3771).

### Changed — perf, CI & architecture guards

- **Bare T-junction keys** are faster for schematic drags and drops, with docs
  for release builds (#3946). **Ratsnest** `join_islands` and `euclidean_mst`
  use the R-tree `Prim` (#3842), and `ear_clip` indexes non-convex vertices
  with a `PointGrid` (#3832).
- `ci(deny)` fails a crate locked at a second version (#3947); Windows and
  Linux release builds get more memory (#3944); the UI-free state gate judges
  on type-resolved Dylint facts with its fail-open corners closed; headless
  probes pin what a headless run decides before IoPorts splits, and each test
  process gets its own fixture temp folder so agent tests no longer pass or
  fail by run order (#3836).

[Full changelog](https://github.com/alplabai/oxide/compare/v26.12.0...v26.12.1)

## [26.12.0] — 2026-12-09

The **v26.12.0** milestone — 727 commits, 2026-11-25 → 2026-12-09. Timing
diagrams end to end, a headless batch CLI and the `signex-io` contract, the
CPU render fallback and hidden Hardware acceleration preference, BOM Studio
Build quantities, the Design Notebook, Variants, and the ADR-0008
shared-sessions wave.

### Added — timing diagrams (`signex-wavedrom`, W1–W6, G19)

- **`signex-wavedrom`**, a WaveJSON-to-SVG timing diagram engine, with register
  diagrams, rich text, threshold levels and timing templates (G19 PR 1–2), then
  over/under bars, gap marks and piece-wise lanes clipped to the wave area
  (PR 3).
- Timing diagram blocks in the Design Notebook editor, preview and export
  (W1/W2), the sheet object with its model and `snxsch/1.12` (W3), draw and
  export (W4), and the full timing sheets with kit migration and the stock
  library generator (W5/W6).

### Added — headless batch & IO contract

- **`signex-batch`** (#1304), a headless CLI for ERC, BOM, PDF and netlist;
  `outjob` writes the board outputs and runs DRC in Validate, with BOM library
  columns, declared pages inside the project folder, and ERC DSL link
  confinement (#3683, #3647, #3649).
- **`signex-io`**, the contract crate with `Reply` and `perform` (IO-1), a
  hardened Reply contract with pinned Send bounds, and effect scope types with
  no `Default` on `Origin` (#3654).

### Added — render, BOM & admission

- **CPU render fallback** — the PCB draws on the CPU when GPU Render can't
  run, the 3D view says it needs a graphics card, and a hidden Hardware
  acceleration preference is added (#3721, refs #199, #3698, #3711, #3714).
- **BOM Studio Build quantities** and overages are saved with the project
  (#3717), with lifecycle badges (#3630).
- **SS-0b part 1** — the admission subject, ceiling, membership and rule ids;
  **IdSource part 2** — the engine draws every derived id from the host's
  `IdSource`, the id allowlist is empty, and a CI gate sees every minting
  call (#2429).

### Added — editors, library & notebook

- **Design Notebook** — Python cells run in a sandboxed worker (#3276), safety
  and follow-up batches (G7, #3444), and the combo C notebook tab with block
  diagram and power tree (#3382).
- **Variants (P23)** — live parts read, Compare pricing, Fitted/Not fitted
  with Shift+N, the board follows the variant, and a status-bar segment
  (#3370); Gerber viewer Measure and Compare with the board (G3, #3396).
- **Library** — the Import Library dialog with preview, progress, loss report,
  mount and update (#3216); editor row locks plus per-user identity with
  row/part edit locks (#3411, #3430); embedded STEP models in footprint files
  with headless checks and git textconv; and a library CLI port (LG7b).
- **Schematic** — user sheet templates (`.snxsht`) and the Device Sheet Symbol
  tool (T1, #3557); layout rules, modules and layout policy checks (#3702)
  with the layout checks as ERC rules (#3690); G12's snippets panel, live ERC
  switch, Change Component pin mapping, net tie, page numbering and BOM
  computed columns (#3410); MCU/FPGA pin assignments import as net labels with
  a preview (#1303).
- **PCB** — board dimensions on pads and drill holes plus six dimension kinds
  (#3637, #3630), Net Blanket pours, via types and plating, the Interactive
  Routing page in Properties (G16), loop removal (G17) and gloss while routing
  (G18), routing close-out with shaped pours, thermal relief and the teardrop
  rule, and dense STEP export through a solidcore fork (#3608).
- **Extension points** — XPa extension points (#3064–#3086, #3085, #3086;
  #3452).

### Changed — ADRs

- **ADR-0008 shared sessions** goes from proposed through three review
  revisions to its acceptance link — set-asides, leases, grace-period results
  and the Lost settle gap all recorded. **ADR-0006** closes slice 4a, decides
  the 5a port questions, ties the test-tier layout to link count, and records
  that the core crate is `signex-core`, not `signex-workspace`.

[Full changelog](https://github.com/alplabai/oxide/compare/v26.11.1...v26.12.0)

## [26.11.1] — 2026-11-25

The **v26.11.1** patch — 370 commits, 2026-11-17 → 2026-11-25. The Graphite
redesign's second wave, the i18n catalog reaches the export and sketch
surfaces, and the engine's keep-wires pass lands its correctness review.

### Added — Graphite redesign, second wave

- **Graphite second wave** — PCB panels, shell, dialogs, project, library,
  sketch and board editing (#2729), with batch 7a adding the sheet right-click
  menu, undocked routing, Object List, Net Inspector By Component, Filter
  panels, Navigator, Components panel, Active Bar and menus over floating
  panels (#2620), and batch 7b adding Find and Replace, Find Similar, Paste
  Array, Parameter Manager, the net colour palette, Move Selection and
  placement pause (#2570).
- **Graphite dialog family** — the ERC dialog with a source strip, severity
  count tiles and a Profile menu (#2413); Re-prefix confirm with count tiles,
  a change table and skip pills, the Annotate dialog with ticked sheets and a
  reset confirm (#2262); Positional Re-Annotate with order cards and a preview
  list, Update PCB with count tiles and a Problems card (#2533); Assign
  Footprints filter chips, ticked bar, reason pills and footprint preview
  (#2248); Number Schematic Sheets greys Apply on a clash (#2247).
- **Fab tier profiles** — cards with a separate layer count and editable
  built-ins, Your profiles rows, card steppers, and profile
  edit/reset/rename/duplicate (#2536–#2538).

### Added — i18n & commands

- **i18n catalog** — PDF page setup, BOM preview, export filters and Find text
  render from the catalog (#2060 part A); edit-tail and load notices get
  catalog ids (#2644); the sketch toolkit and exit set move to catalog entries
  (#2518); Graphite ERC, Messages and DRC panel strings follow.
- **Command operands** — a `targets` operand kind for the uuid lists commands
  act on (#2326 slice 6.P1), operand forms for the drawing-order steps and
  Delete (6.P2b), board menu selection commands run their operand handlers
  through one translator (6.P2a), agent and CLI placements take the project
  defaults rather than the person's form (6.P3), and slice 7 records what a
  need reads, core facts and catalog refusals (#2672).

### Added — widgets, sketch hosts & PCB gate

- **Document-tab shell** with toolbar, sub-tabs, body and footer, a history
  graph widget with lane layout, fork and merge curves and a commit detail
  strip, compact group headers and target-band bars (#2523); the sketch
  toolkit gains a host model for footprint and board sketches with one chrome
  and one way out on both hosts (#2518).
- **PCB Design gate** — routing soak, drag stretch, dimensions, orientation
  tile and Save Project As (#2921); mockup-gap batches 4–7 close Components
  search, Library Browser, Change Component, the Pin table tab, PCB panel
  modes and the DXF check step, then board sketch, PCB Properties, read-only
  projects and the user guide refresh (#2847–#2913).

### Fixed — engine keep-wires correctness

- The guarded keep-wires pass lands its review fixes: a held pin stays on its
  plain net whatever the reference, a carried point joins two named nets under
  the netlist's name, a guarded round does not dot a dotless T the plain move
  leaves bare, a kept power port's pins are held, the refused pin-dot notice
  names only the parts moved, and the fallback-rate caps count only real
  fallbacks against measured values (32.2% measured, cap 34%).

### Changed — toolchain & docs

- `iced` pinned to the `iced-signex-v0.15.0-alpha.9` fork (vello_cpu,
  multithreaded) (#2820); the tag's test job builds with line tables only
  (#2934); a code of conduct, security policy and accessibility statement are
  added (#2861) with a Simplified Chinese README (#2541); ADR-0006 declares its
  closed exceptions for the slice 2 and 3 wrappers (#2705).

[Full changelog](https://github.com/alplabai/oxide/compare/v26.11.0...v26.11.1)

## [26.11.0] — 2026-11-17

The **v26.11.0** milestone — 1,000 commits, 2026-07-23 → 2026-11-17, the
first CalVer release of the line. Release versioning switched from SemVer to
CalVer (`YY.MM.MICRO`) (#2032) and `v26.11.0-rc.1` was the first CalVer
release candidate of the Community Preview (#2160); the Graphite design
preview became the README hero image (#2159). This section carries the
`v1.0.0-rc.1` editor-polish wave (703 commits), the Community Preview
batches, and the Graphite redesign's first look — it summarises by theme
rather than listing every commit.

### Added — schematic & PCB editors

- **Schematic editor wave (the v1.0.0-rc.1 work)** — in-place designator,
  value and footprint editing with field-edit shortcuts and multi-selection
  Properties (#1698); repeat placement with increment, clipboard paste with
  re-designation, rubber stamp and Paste Array (#1676); cross-sheet net
  navigation with jump-to-partners and persistent highlight (#1678); the
  junction tool (#1686) and Break Wire with collinear merge (#1674); net
  classes drawn, exported and assigned from labels (#1191, #1170) with buses
  across sheets (#1189, #1167); ERC rule profiles as `.snxrules` files with a
  Preferences editor, Save-as, the User Default store and drift-on-open
  (#1501, #1615) plus HTML/PDF/JSON reports (#1687); autosave and crash
  recovery for schematics, symbols and footprints (#1184, #1162, #1480,
  #1243); the electrical-quantity core with SI prefixes and typed value
  editors with unit and range pickers (#1587, #1636, #1700); alternate symbols
  and per-row documents (#1396, #1239); cached distributor prices in the BOM
  (#1218); the macOS system menu bar with native dialogs (#1632); schematic
  GPU drag mounted behind a default-off gate (#1597, #1496).
- **PCB editor wave** — typed layers, `pcb-geom`, net-to-pad, board commands
  and a 10k bench (#2194); the renderer through `pcb-geom` with canvas
  selection and ratsnest (#2211); one board engine per open `.snxpcb` behind
  the Document model (#2235); the board-editing round from hands-on testing
  with New PCB/Schematic setup dialogs (#2382); rotatable board view — 90°,
  180° and any angle (#2322); footprint designator and value editing on the
  board with Positional and Back Annotate (#2289, #2296); the Assign
  Footprints dialog and Net Inspector panel (#2284); read-only DRC for
  clearance, shorts and unconnected nets (#2228) then `signex-drc-dsl`, the
  DRC rule language with scoped clearance, track width and via size (#2324),
  rule ids with built-in severities and the `rules.drc` section (#2313), and
  the rule-set hash with drift, Update from profile and Save as profile
  (#2329); `check_erc` and `check_drc` on demand with one check-result shape
  and a baseline (#2304, #2336).

### Added — headless agents & CLI

- **`signex-cli`** runs commands headless from JSON Lines with capabilities
  and path confinement (#2184) and attaches to a running Signex that has the
  project open, else runs headless and holds the project (#2243).
- **Agents** connect over a user-only socket, off by default (#2221); save,
  close and assign net classes on a named document over the live channel
  (#2231); list and read documents by `DocumentId` or path without UI state
  (#2185); apply edits as one labelled undo step with an expected revision and
  revert only their own step (#2217); carry their origin, with every agent
  document change one labelled undo step (#2279) and their edits listed in the
  file's save commit message (#2287, #2282).

### Added — i18n & commands

- **`signex-i18n`** — the `Localized` type and a persisted runtime language
  switch (#2183); window title, status bar, tooltips, placeholders and pick
  lists render from the catalog (#2432) and in-panel text and panel-side views
  follow (#2441); menus, native menu, commands, palette and keymap labels
  come from the catalog (#2315); error cards, dialog window titles and file
  dialogs too (#2380, #2414); modifier and key display names come from the
  catalog (#2340).
- **Keymaps** — the platform modifier `Mod`, platform sections and per-OS
  shortcut hints (#2292), then the built-in standard set on Mod, macOS-only
  shortcuts and a one-time ⌘ prompt (#2308).

### Breaking changes

- **The command catalog moves into `signex-commands`** and the application
  core is guarded (#2438, slice 1b #2450) — consumers of the catalog now go
  through the new crate, with the catalog grouped by domain area and command
  ids locked (#2454); headless refuses commands that only work in a window,
  from a classification in the catalog.
- **Engine ids are minted by the caller through `IdSource`** (#2442, part 1) —
  the engine no longer mints its own object ids; part 2 (the engine draws every
  derived id from the host's `IdSource`) lands in 26.12.0.

### Changed — architecture & performance

- **One Document model** — a `Document` trait and `DocumentKey` answer the
  dirty query, Close Project / Close Library and Save All routing read it
  (#2142, #2151), with one `History<S>` per window undo stack and one undo
  target per window (#2147, #2137).
- **Performance** — drag ghosts derive nets incrementally, 1.4× faster per
  step (#2145); panning moves retained schematic content instead of
  re-tessellating it (#2078); grid dots and crosses draw as rectangles, not one
  tessellated path each (#2074); sheet opens, rename checks and
  alternate-symbol lookup leave the update loop (#1977); `codegen-units = 1`
  and thin LTO apply to shipped binaries only (#2069).
- **Component Preview overhaul** (Altium component view) — symbol previews
  draw on the real schematic sheet with zoom and pan, footprint previews use
  the footprint editor's renderer, and undocked-window actions finish on their
  own sheet (#2019, #2035, #2012); texts draw at true size with vector outlines
  past the atlas (#2083). The iced fork's new APIs are adopted — pinch zoom,
  window placement and geometry, borders, draw order — with the icon font
  drawn by Signex (#2033).

### Added — Graphite first look

- **Graphite redesign** — one Graphite Light/Dark look across the whole app
  (#2229); pinned Projects on the Start screen above Recent (#2310); New
  Project creates a folder named after the project (#2303); versioned library
  symbol bodies, with new placements always using the current library symbol
  (#2219).

[Full changelog](https://github.com/alplabai/oxide/compare/v0.15.0...v26.11.0)

## [0.15.0] — 2026-07-23

The **v0.15.0 "Editor Fixes"** milestone — 43 commits, 2026-07-15 → 2026-07-23.
Footprint- and symbol-editor correctness, an order-independent netlist
derivation with the ERC/BOM consumers reading the same topology, crash-safe
persistence, and CI/toolchain hardening (pinned Rust 1.97.0, an enforced
`rustfmt` gate, and the god-file ratchet).

### Fixed — netlist

- **Netlist derivation no longer depends on wire order** (#402). `uf::union`
  now keeps the smaller root, so a class's representative is a pure function of
  the partition rather than of the order the unions were applied in, and
  `anchor_point` resolves a label tapping several wire interiors by a total
  order over the segments instead of by whichever the slice yielded first.
- **Junction dots are reconciled on every command that changes wire geometry**
  (#402). `PlaceWireSegment` reconciled both directions of a T; `MoveSelection`
  / `RotateSelection` / `MirrorSelection` mutate the same coordinates and
  reconciled nothing, so dragging a stub onto a trunk left a junction-less T —
  which the netlist deliberately reads as disconnected (#107) — and the
  connection was silently lost.
- **Junction autoplacement no longer mints a dot the netlist will not honour**
  (#402). The geometry helpers work in `f64` mm with a 0.01 mm tolerance, but
  `SheetConnectivity` honours a junction only where the point is *exactly*
  collinear in the 1 µm key space. A candidate a few µm off a wire produced a
  dot asserting a connection the derivation refused to make. Every minted dot
  is now gated on the netlist's own predicate; off-grid geometry gets no dot
  rather than a lying one.
- **Same-name label merging is applied by every connectivity consumer** (#404).
  `SheetConnectivity::merge_named_labels` is now called by `summarize_nets`
  (ERC/DSL), `net_label_conflict`, `missing_power_flag`, and
  `flood_net_elements` (the net-colour highlight), so all of them derive the
  same topology `build_netlist` does. Two physically disjoint wires sharing a
  label name were previously separate nets to each of these, but one net to the
  netlist.

  **Behaviour change for existing projects.** Merging changes the net *name*
  the ERC DSL sees, not just the net count: when a `VCC`-labelled fragment
  merges with one carrying a higher-priority `Global`/`Power` label, the merged
  net takes the higher-priority name. A DSL rule keyed on `net.name == "VCC"`
  can therefore stop matching entirely rather than merely matching once instead
  of twice. `net_label_conflict` also now reports conflicts created by such a
  join — two differently-named `Net` labels pulled onto one net by a shared
  `Global`/`Power` label previously went unreported, and both signal names were
  silently dropped from the netlist.

### Changed — netlist

- **Auto-generated `N$k` net names change for existing schematics.** Making the
  partition order-independent reorders the sorted roots that assign `NetId`
  `1..=N`, and unlabelled nets are named from that id. An unchanged schematic
  therefore exports a netlist whose `N$k` names differ from before this
  release. This is a one-time, unavoidable consequence of the fix — the
  alternative is keeping net numbering dependent on document order.

  Constraint this records for later: `net_name` is a persisted field of the PCB
  format (on pads, tracks and zones), so any future schematic → PCB net sync
  **must match by terminal set, not by auto-generated `N$k` name.** Nothing
  in-tree feeds `build_netlist` into `oxide-pcb` today, so no routed copper is
  remapped by this change.

### Added — ERC

- **`AmbiguousLabelAnchor`** (warning). A label sitting where two or more wires
  cross with no junction is anchored to exactly one of them by the tiebreak
  above. The answer is deterministic but not predictable from the geometry, so
  ERC now says the net was decided by tiebreak instead of leaving the user to
  guess. Labels on a wire endpoint, or on a dotted crossing, are not flagged.

### Added — footprint & symbol editor

- **Real Align… dialog** composing the existing `AlignOps` (#370).
- **Break Track** wired to the sketch `split_line` primitive (#372), backed by a
  new `split_line` primitive that divides a `Line` at parameter *t* (#429).
- **Drag Track End** as an endpoint-biased segment grab (#361).
- **Sketch active bar** grouped under Create / Modify, with the chrome search
  bar centred (#443).

### Fixed — footprint & symbol editor

- **Context-menu selection** no longer acts on a stale target, and no-op edits
  stop dirtying the document or pushing history (#146).
- **Pad geometry** — pad rotation is now real geometry that holds the sidecar
  re-mint invariant (#433); a pad's ownership of its sketch geometry survives
  reopen (#424); the Place/Move active-bar button drives the pad Select tool
  (#427).
- **Shapes dropdown** collapses the three phantom Arc rows to one (#462).
- **Tab during footprint sketch placement** routes to the sketch instead of
  triggering Save in the standalone editor (#428).

### Fixed — schematic, ERC & export

- **Child-sheet references** resolve parent-relative through one shared helper
  (#339) and are rejected when they escape the resolution root (#473).
- **Sheet delete** completes correctly, and cut/copy is gated on a preservable
  selection subset (#425).
- **Annotate** preview and action now agree on sheet-walk order (#470).
- **Deterministic child-sheet ownership** with loud cross-directory filename
  collisions (#459).
- **Stale minted junction dots** are removed on wire-geometry reconcile (#480).
- **ERC** merges same-name labels in the shared connectivity so it matches the
  netlist (#418).
- **Export** gained a project sheet-set assembler with per-deliverable stitch
  severity, plus the Export-anyway netlist path (#436, #406, #431 via #449).

### Fixed — BOM

- Designators order naturally with Fitted ranked above DNP (#419), and field
  lookup is deterministic and case-insensitive with base fit resolution (#474).

### Fixed — persistence

- **Save-All** routes every dirty document kind and surfaces the failure reason
  (#452), covered by Cut/Save-All regression tests (#460).
- **Crash-safe writes** — table and settings writes go through `atomic_write`
  (#421), whose per-writer tmp sibling name is now unique (#469).
- Schematic extras serialize deterministically (#409).
- The test suite no longer touches the real `prefs.json`; the no-config-dir
  fallback is surfaced (#439).

### Fixed — geometry & output

- **Circumcircle math unified** — four copies collapsed to one canonical helper
  (#461), with the SVG output routed through it (#484).
- **Bake/library** rejects unit-suffixed chamfer ratios and fixes a
  byte-boundary panic in hash-cell parsing (#417).

### Changed — tooling, CI & toolchain

- **Rust pinned to 1.97.0** (`rust-toolchain.toml` + CI) for cargo/CI/fmt parity
  (#454), the MSRV raised to match (#456), and the pin documented (#455).
- **`rustfmt` is now an enforced gate** — `rustfmt --all` across the workspace
  and the fmt job made blocking (#453).
- **God-file ratchet gate** — no new or growing production god-files (#450), the
  cap raised to 1000 lines (#451), counting production lines past an external
  `mod tests;` (#468).
- **Data-driven dropdown table** replaces the `dropdown.rs` god-file (#458).
- The labeler matches `oxide-app` tests so test-only PRs get area labels (#441).

[Full changelog](https://github.com/alplabai/oxide/compare/v0.14.0...v0.15.0)

## [0.14.0] — 2026-07-18

**Everything since v0.13.0** — 221 commits, 2026-05-06 → 2026-07-18.

This section was originally written on 2026-05-31 covering only the footprint
editor, and never tagged. Work kept landing past it: symbol multi-unit, the
`oxide-net` netlist contract, keyboard-shortcut profiles, the schematic GPU
render path, and 83 commits of ADR-0001 decomposition. Rather than mint a
phantom version — v0.12 is already one, planned and merged but never tagged —
v0.14.0 claims all of it. The bulk below was reconstructed from `git log` and
summarises by theme rather than listing every commit.

### Added — netlist

- **`oxide-net` crate — the authoritative `Netlist` contract** (#137). One
  derivation of connectivity, consumed by everything that needs it instead of
  each subsystem rolling its own.
- **Cross-sheet netlist stitching** — `build_project_netlist` (#168).
- Same-name labels merge into a single net in `build_netlist` (#154).
- Netlist contract completed and connectivity-gate defects fixed (#157);
  ERC now consumes the shared derivation, with one `SymbolTransform` (#158).
- **Project-netlist app wiring** — cache, shared sheet-map, exporter (#159).

### Added — symbol editor

- **Multi-unit parts as a first-class concept** — `part_count`, unit buttons,
  band→footer layout (#290–#292), per-unit graphics via
  `SymbolGraphic.part_number` (#293), and per-unit body geometry, with draw,
  hit-test, and select all scoped to the active unit (#294).
- **Drawing tools** — two-click line, two-click circle, three-click arc,
  two-click rectangle with per-graphic fill (#299), rectangle edge handles
  with resize cursor hints.
- **Selection** — AutoCAD-style rubber-band box select, select-all (Ctrl+A),
  clicking a graphic body drags the whole symbol, and clicking a graphic
  selects only that graphic.
- Undo/redo and grid controls; separate grid styles for schematic and symbol
  editors; Properties panel refreshes on canvas selection.
- Optional pin grab-by-label with whole-pin glow — per-tab toggle, default
  off (#298).
- **`anchor2d`** — pivot-aware 2D rotation with a compensated (B-type)
  `Transform2D`.
- **Polygon graphic primitive + closed-shape authoring** (#378) — a
  `SymbolGraphicKind::Polygon` (implicitly-closed ring) with fill/stroke,
  concave-correct hit-test, and per-vertex handles; a **Place Polygon**
  click-collect tool with the full close-gesture set; **Join into Polygon**,
  which chains selected lines/arcs end-to-end into one closed polygon
  (auto-closing an open chain) in a single undo step; and a **right-click
  context menu** built from a pure data-to-menu row function.

### Added — keyboard & commands

- **Configurable keyboard-shortcut profiles with an in-app editor** (#202,
  supersedes #116).
- Menu labels are sourced from the command table via `menu_label()` (#270,
  #282), so menus and the shortcut pane can present differently from one
  `CommandMetadata` entry (#271).
- Drift-guard test: every menu command id must resolve in `CommandMetadata`
  (#272, #283).

### Added — rendering

- **Schematic GPU render module** via iced's shader widget (#169, #200).
- Schematic renderer scene cutover started in the app canvases; Milestone F
  schematic-runtime tasks 03–05 completed.

### Changed

- **`oxide-gfx` aligned to iced's wgpu 27 + cryoglyph**, dropping the dual
  GPU stack (#198).
- **Large-scale decomposition under ADR-0001** — 83 commits splitting god-files
  and god-functions across `oxide-app`, `oxide-engine`, `oxide-renderer`,
  `oxide-gfx`, `oxide-types`, `oxide-library`, `oxide-net`, `oxide-output`,
  and the 3D importer, under an 800-line cap. Includes the root `Message`
  namespacing (D3), the canvas `update`/`draw` splits, the property-panel
  family, and the 1,223-line `collect_overlays` (#210). Internal only — no
  behaviour change intended.
- License Guard is framed by GPL rather than by the banned tool's name (#209).
- Repo governance: label taxonomy, path labeler, CODEOWNERS, refreshed
  templates (#133); roadmap reconciled and milestones + tiers as code (#300).

### Fixed

- **Data loss / persistence** — TSV cells are escaped so a schematic save can
  always reopen (#96, #130); C0 control bytes in a TSV cell are escaped too, so
  a stray control character in user text can no longer produce a `.snxsch` /
  `.snxpcb` that will not reload (#386, #397); the footprint editor's STEP store
  is written via `atomic_write`, so a crash mid-write can no longer strand a
  corrupt 3D asset that is then served forever (#387, #398); persistence made
  crash-safe with `fsync` `atomic_write`, atomic `.snxprj`, and a corrupt-JSON
  guard (#104, #119); residual document writes routed through `atomic_write`,
  New Project guarded (#104, #128); prompt for unsaved changes on app exit
  (#95, #124).
- **Footprint sketch-profile pads** — moving a pad made with "Make Pad from
  Profile" left its sketch profile behind, and the bake then resolved the
  copper back to the pad's original location, so an exported footprint placed
  the pad in the wrong spot with no warning. The profile now travels with the
  pad: the loop walker gained an id-level core that needs no solve, a pad that
  first appears from the sketch side is relinked to its `PadAttr` entity by
  number, and a whole-pad drag no longer snaps its cursor to the pad's own
  outline vertices (#142, #311).
- **Connectivity** — wires connect at T-junctions in net derivation (#107,
  #120); the net-colour flood runs on the authoritative connectivity core
  (#138).
- **ERC agrees with the netlist on mid-wire taps** — ERC re-derived
  connectivity with endpoint-only checks, so a label or pin tapping a wire's
  interior was invisible to the rules while the netlist saw it. The rules now
  read the shared wire-anchored connectivity (#388, #399); DSL net names are
  anchored the same way, so rules keyed on `net.name` / `net.class` no longer
  see an unnamed net plus a phantom (#396, #403); and bus range labels placed
  mid-span — where they are normally drawn — are anchored to their bundle, so a
  `D[0..7]` / `D[0..3]` width mismatch on one bus is reported instead of
  silently passing (#395, #405).
- **PDF and preview net names** — the exporters re-derived connectivity of
  their own instead of reading the authoritative `Netlist` off
  `ExportContext`, so an exported sheet could annotate a net differently from
  the netlist it shipped with (#389, #400).
- **Editing** — Ctrl+C/X/V/D and shift-chorded shortcuts un-broken (#103,
  #127); Find/Replace replaces the matched substring rather than the whole
  field (#102, #125).
- **Symbol rendering** — pin text rotation corrected for screen Y-flip; name
  `h_align` reversed for flipped pin orientations; pin tip rotates around the
  body-end pivot; arc angles negated in both preview and scene renderer for
  the screen-space y-flip; arc discontinuity past ±180° prevented; rotation
  angles normalised; `LineJoin::Round` for rectangle/polygon corners; round
  line caps.
- **Symbol arc sweep convention unified, with a data-safe legacy migration**
  (#378) — the CPU canvas draw path was the lone signed-sweep holdout while
  hit-test, the GPU SDF shader, and rotation all read `start_deg`/`end_deg` as a
  CCW sweep that wraps through 360°, so a rotated 0°-crossing arc drew its
  complement while clicks landed on the real arc. All consumers now route
  through one authority (`oxide_gfx::primitive::arc::ccw_wrapped_sweep_rad`),
  a full-turn arc draws and hit-tests as one circle, and a load-time migration
  self-heals legacy clockwise-signed pairs on read. Every endpoint writer
  (placement, rotation, the Properties panel, and the arc-endpoint drag handle)
  normalises into `[0, 360)` so a saved arc round-trips instead of silently
  reloading as its complement.
- **Interaction** — unsnapped cursor position for Select-tool hit-testing,
  snapped coords retained for drag anchor and delta; `CursorAt` published
  during box-select drag to force redraw.
- **Detached windows open in front** — a detached modal, undocked tab, or
  detached panel opened at the default window level with no raise, so on
  Windows it could appear *behind* the main window and the user had to move
  the main window to find the dialog they had just opened (#311).
- Preferences modal is responsive to window resize (#208) and the reopen
  regression is fixed; theme-aligned canvas backdrop, sheet tracks the stored
  paper size (#201); library server gains a persistent DB backend and rejects
  duplicate-row POST (#97, #122).

### Changed — CI

- lavapipe installed so `oxide-gfx` GPU smoke tests run headless (#126).
- `cargo-deny` advisories are informational, not a merge gate (#123).
- CI and license guards run on `trunk` (#121); PR preconditions aligned with
  the org control-process convention (#134); Linux dependency install hardened
  against the `packages.microsoft.com` apt outage (#155).
- **Declared the 1.88 MSRV** and corrected the README + CONTRIBUTING Rust
  version references to match (#383).
- README and codebase map refreshed to the v0.14 workspace reality (#385).

### Added — footprint editor (the original v0.14 scope)

v0.13.0 shipped the footprint / sketch editor compiled but hidden behind a
feature flag while it was finished; v0.14 completes the remaining active-bar
tooling and **enables the editor** — opening a `.snxfpt` now opens an editable
tab, and the New Footprint / PCB Library create flow is live again.

### Added — footprint editor: sketch constraints

- **Nine more sketch constraints exposed** in the sketch-mode active
  bar: Tangent (line-arc + arc-arc), Angle, Equal-Radius, Point-on-Arc,
  Distance-point-to-line, Distance-point-to-circle, and Symmetric
  (about a line + about a point). The Newton-LM solver and serialization
  already supported all 19 constraint kinds; this surfaces the 9 that
  had no button. Selection-first UX: select the entities, the valid
  constraint buttons light up. The two 3-entity Symmetric constraints
  take their third entity from the multi-select extra slot.

### Added — footprint editor: active-bar tools

- **Align / Distribute / Spacing** (12 ops) — Align Left/Right/Top/
  Bottom + center H/V, Distribute Horizontally/Vertically (equal centre
  gaps, extremes fixed), and Increase/Decrease H/V spacing (one grid
  step, pivoting about the selection centroid). Operate on the combined
  pad selection; no-op under 2 pads (3 for distribute). Sketch-backed
  pads mirror their move into the sketch; undo-snapshotted.
- **Move / Drag / Move Selection** — activate the Select tool (footprint
  pad-move is drag-under-select). Adds a `nudge_pads` helper +
  `FootprintActiveBarNudgeSelection` foundation for the typed-delta
  "Move Selection by X, Y…" dialog (dialog itself deferred to v0.15).
- **Fill / Solid Region / Text Frame** — wired to the existing
  filled-polygon (`PlaceRegion`) and silk-text (`PlaceString`) place
  tools.
- **Selection-filter "All - On / All - Off"** toggle wired to a new
  `SelectionFilter::set_all`.

### Added — footprint editor: deferred cleanup

- **Move Selection by X, Y…** now opens a typed-delta modal (two mm
  inputs) that nudges the pad selection by the entered amount, reusing
  the same sketch-mirror + undo path as the one-step grid nudge.
- **3D Body / Extruded 3D Body** active-bar items mint the footprint's
  `body_3d` (extrude the courtyard, or the fab outline) — visible
  immediately in the CPU 3D preview. The interactive wgpu pipeline stays
  deferred (v2.x).
- **Text Frame** is now a real bounding-box place tool: drag a rectangle
  to set the frame; the silk string aligns/clips inside it. (No
  auto-wrap yet.)
- **Footprint-native selection-filter presets** — the filter dropdown's
  All-On/All-Off toggle and preset chips are wired to real footprint
  `SelectionFilterKind` presets, persisted under `footprint_filter_presets`
  in prefs, with a "Save current filter as preset" capture. (Replaces the
  schematic-typed presets that could not apply to footprints.)

### Fixed — footprint editor

- **Pad shape-param leak** — `mint_shape_geometry_for` now clears a
  pad's `shape_params` before regenerating geometry, so changing a pad's
  shape (e.g. RoundRect → Round) no longer strands stale parameter keys
  for the solver / next bake.

### Changed — footprint editor

- `FOOTPRINT_EDITOR_ENABLED` flipped `false` → `true`
  (`crates/oxide-app/src/feature_flags.rs`). The
  `opening_snxfpt_does_not_create_editable_tab_when_gated` regression
  test branches on the flag and now asserts the enabled behaviour.

### Deferred to v0.15

- Break Track / Drag Track End (need track-segment split infra).

### Constraints — Apache-clean invariants (carry forward)

- Zero `kicad` substrings under `crates/`; no third-party
  constraint-solver substrings under `oxide-sketch` / `oxide-bake`;
  `cargo-deny` advisories + licenses green; full `cargo test --workspace`
  green (GPU smoke tests skip headlessly).

[Full changelog](https://github.com/alplabai/oxide/compare/v0.13.0...v0.14.0)

## [0.13.0] — 2026-05-31

The **v0.13 Symbol & Library** milestone. This release pairs the
cleanroom schematic renderer (the work planned as v0.12) with a wave of
symbol-editor and library polish. There is no separate v0.12.0 tag — the
cleanroom rewrite ships here. The workspace version had already advanced
to `0.13.0`, so this release adopts that number rather than bumping
backward.

### Changed — cleanroom schematic renderer

- **Clean-room reimplementation** of `crates/oxide-renderer/src/schematic.rs`
  (label / symbol / field-style rendering) and the field-autoplace
  heuristic, executed against Oxide-only specifications
  (`docs/RENDERING_RULES.md`, Altium parity goals, IEEE-Std-91) rather
  than any third-party EDA source. Schematic rendering output changes
  subtly versus v0.11 — label placement, field rotation/justification,
  and IEEE-Std-91 pin decorators are now driven by the documented rules.
  This is the milestone tracked as "v0.12" in prior READMEs.

### Added — symbol editor

- **Unified active-bar widget.** The `.snxsym` editor adopts the generic
  `oxide_widgets::active_bar` in a single-call form, so the symbol
  editor's floating toolbar matches the schematic editor byte-for-byte
  (root highlight, dropdown panels, right-click, chevron). New
  `active_bar_dropdowns` module backs the per-tool dropdown overlays;
  dropdown panels position relative to the bar's `y_offset` so they open
  directly under their trigger button.
- **`.snxsym` TOML+TSV envelope.** Standalone symbol files serialise to
  the same TOML-header + TSV-bulk envelope as the rest of the Oxide
  format family (`SymbolFile::to_toml_string` / `from_bytes`), so pin
  tables are line-diffable in git. Legacy JSON `.snxsym` files still load
  (auto-detected on open).

### Added — library

- Library-subsystem polish across the Library Browser, Component
  Preview, and standalone primitive tabs: inline Pick Symbol / Pick
  Footprint binding with read-only cells, project-tree listing of
  `.snxsym` / `.snxfpt` files (rather than individual primitives),
  Save-As flow for standalone primitive libraries, and assorted binding
  / refresh fixes.

### Added — per-file history

- **Per-file Git history right-dock panel** refinements — the History
  panel follows the active tab and renders the file's recent commits via
  `oxide_widgets::history_pane`, async-loaded with a generation counter
  to drop stale results on tab switch.

### Changed — footprint editor hidden for this release

- **The footprint / sketch editor is gated off in v0.13.0.** It is
  feature-incomplete and was under heavy daily iteration; rather than
  ship an unfinished editor, its user-facing entry points are disabled
  behind a compile-time flag (`oxide_app::feature_flags::FOOTPRINT_EDITOR_ENABLED`).
  Opening a `.snxfpt` no longer pushes an editable Footprint Editor tab,
  and the "New Footprint / PCB Library" create flow is removed from the
  command palette and project-tree menus.
- **Footprints remain first-class data.** Read-only footprint preview in
  the Component Preview tab, Pick Footprint binding of existing `.snxfpt`
  files into component rows, the footprint column in the Library Browser,
  and the bake / library backend are all unchanged. Only the *editor*
  surface is hidden. The full editor returns in a later release by
  flipping the flag.

### Added — tests

- New regression coverage pinning the footprint gate
  (`opening_snxfpt_does_not_create_editable_tab_when_gated`) plus a
  positive control proving the symbol editor still opens
  (`opening_snxsym_still_creates_editable_tab`). Full `cargo test
  --workspace` green.

### Constraints — Apache-clean invariants (carry forward from v0.9.0)

- Zero `kicad`/`KiCad`/`KICAD` substrings under `crates/`; no
  `kicad-parser` / `kicad-writer` deps or imports; no removed-API
  surface re-introduced; `cargo-deny check licenses` green. The
  cleanroom renderer was authored against Oxide-only specs with no
  third-party EDA source in context.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.11.0...v0.13.0)

## [0.11.0] — 2026-05-01

The **v0.11 Library & Polish** milestone. Restores the full library subsystem implementation that was developed on the v0.9 branch (2026-04-26 → 2026-04-29) and parked when the Apache-clean cutover took priority. The original 169-commit chain is preserved on the `v0.9-snxlib-paused-2026-04-29` and `v0.10-library-cherry-pick-2026-04-29` tags; this release squashes the `crates/` tree of that chain onto the post-cutover dev as a single restoration unit, with all Apache-clean invariants enforced.

The library subsystem follows the **DBLib model** specified in the v0.9 plan series (`docs/internal/docs/v0.9-library-plan.md` → `v0.9-library-refactor-plan.md` → `v0.9-refactor-2-plan.md`): components live as **rows in TSV tables** (`tables/<category>.tsv`) rather than per-component files; symbols, footprints, and sim models stay as standalone editable primitive files (`.snxsym`, `.snxfpt`, `.snxsim`) addressed by UUID; component rows reference primitives by `(library_id, uuid)` tuples. The same column schema serialises to TSV (LocalGit) or JSONB rows (Database) — one wire format, two backends.

### Added — `oxide-library` crate (data model + adapters + diff + search)

- **Component model** — `ComponentRow` carries `row_id` (stable Uuid v7), `internal_pn`, `class`, `datasheet`, `state` (lifecycle), `symbol_ref` / `footprint_ref` / `sim_ref` (`PrimitiveRef { library_id, uuid }`), `pin_map_overrides`, `primary_mpn` + `alternates`, `supply` (distributor listings), `parameters` (template-validated `ParamMap`), and PLM-reserved inert fields for forward compatibility with Oxide 365.
- **Lifecycle states** — `Draft / InReview / Released / Deprecated / Obsolete` per the LIBRARY_PLAN §4 contract; placement gating + `state` field changes recorded in git history (LocalGit) or `updated_at` (Database).
- **`LibraryAdapter` trait** — object-safe trait covering table CRUD (`list_tables`, `read_table`, `iter_rows`), row CRUD (`read_row`, `read_row_by_pn`, `insert_row`, `update_row`, `delete_row`), and primitive CRUD (`get_symbol`, `save_symbol`, `list_symbols`, etc.).
- **`LocalGitAdapter`** — `*.snxlib/` directory format with `library.toml`, `tables/<category>.tsv`, `symbols/<uuid>.snxsym`, `footprints/<uuid>.snxfpt`, `sims/<uuid>.snxsim`, `step/<sha256>.step`. Every write commits via libgit2 with a supplied message; reads stream from the on-disk TSV.
- **`DatabaseAdapter`** — generic `component_rows (library_id, table_name, row_id, payload jsonb)` schema; same column shape as the LocalGit TSV, JSONB payload preserves struct fidelity. Sync detection via `content_hash`.
- **`DistributorAdapter` trait** with **DigiKey** (OAuth2 + PKCE), **Mouser** (API key), **LCSC** (anonymous), **JLCPCB** (anonymous) implementations. Per-provider 24h cache; OS-keyring storage for user-supplied keys (macOS Keychain, Windows Credential Manager, libsecret on Linux). Settings → Library → Distributor APIs UI for connecting providers + ordering preference.
- **AI-stub from datasheet** — heuristic table extraction (PDF → text → pin-name guess) gated behind `pdf-extract`. Handed back as a `SymbolPinPreview` the user reviews before committing.
- **Where-Used reverse index** — `WhereUsedIndex::primitive_to_rows` rebuilt from `iter_rows()`; click-to-jump from the Component Preview tab.
- **Tantivy search index** — full-text index over `internal_pn / mpn / manufacturer / description / parameters`; rebuilt on commit.
- **Diff API** — `RowDiff` with per-column-group flags drives lifecycle auto-bump heuristic.
- **Manifest schema** — `library.toml` carries `[[tables]]` config (category → table name + class allowlist), `[users]` (per-email role table), `[workflow]` (review_required, reviewers_required, auto_lifecycle_promote).

### Added — `oxide-library-server` crate (axum HTTP+WS skeleton)

- **REST API** — `GET /tables`, `GET /tables/:name`, `POST /tables/:name/rows`, `GET /tables/:name/rows/:row_id`, `PUT /tables/:name/rows/:row_id`, `DELETE /tables/:name/rows/:row_id`. Bearer-token gated.
- **Lock service** — advisory locks per (table, row_id, field-set) with idle TTL + WS notification on release.
- **Migrations** — sqlx-managed schema; `0001_initial.sql` through `0005_tabular_components.sql` covering both Postgres and SQLite via the same column DDL.
- **Lifecycle transitions** with optional review workflow (per-library setting): `state = Draft` → `InReview` → `Released` (with reviewer approval), or direct `Draft` → `Released` when `review_required = false`.

### Added — `oxide-app` library UI

- **SCH Library editor** — opens a `.snxsym` as a main-window tab (`TabKind::SymbolEditor(PathBuf)`). Multi-symbol container, per-pin Properties panel (name / number / direction / shape / position / length), drawing tools (Rectangle / Line / Circle), per-graphic Properties surface, drag-to-resize, multi-part component support via `SymbolPin.part_number`, `oxide_widgets::active_bar` migration. Save uses the v0.9.1 borrow-based pattern.
- **Footprint editor** — `.snxfpt` opens as `TabKind::FootprintEditor(PathBuf)`. Pad placement canvas, Body3D pane with STEP attach + 3D preview, layer toolbar, courtyard/silk/fab/paste-mask layers.
- **Library Browser tab** — table on the left with clickable column headers (numeric-aware sort), Rev column showing the bound primitive's `version + released` indicator, side preview pane on the right rendering the bound symbol + footprint via `oxide-render`. Substring filter across name / value / footprint / description.
- **Component Preview tab** — 5 read-only tabs (Preview / Parameters / Supply / Datasheet / Simulation) per the v0.9-refactor-2 plan §11. Right-click the symbol render → "Open Symbol Editor" opens the standalone primitive tab.
- **Library left-dock panel** — flat list of mounted libraries with single-click `[Open]` button. Filter input narrows the visible library list. Inline category-tree-with-row-grid is intentionally not in this panel — the canonical surface is the Library Browser tab (real libraries have thousands of components).
- **Components panel** — Project / Installed / Global mount sources; renders the active Library Browser tab's row set as a placement palette.
- **New Component modal** — picks library + table + class, mints sentinel UUIDs for symbol/footprint, writes the new row + primitive files atomically. Inline cell editing in the Library Browser grid; Edit Component Details modal on row double-click.
- **Pick Symbol / Pick Footprint picker** — modal scoped to currently-mounted libraries; binds an existing primitive into a row's `symbol_ref` / `footprint_ref`. Never auto-mints empty primitive files; sentinel-`nil` UUIDs flow through until the user picks.
- **Filesystem auto-mount on picker miss** — when the picker can't find a binding in mounted libraries, scans the active project tree for `.snxsym` / `.snxfpt` files and offers them as auto-mount candidates. Selecting one mounts its parent library transparently before binding.
- **Library Updates dialog** — detects primitive version drift across mounted libraries, applies updates row-by-row.
- **Cascade engine** — primitive saves bump bound rows so the Library Browser's Rev column refreshes without an explicit re-scan.
- **History pane scaffold** — `LibraryAdapter::history` API for surfacing per-row commit / migration history.
- **Recovery dialogs** — "missing snxlib", "git directory missing", "binding broken" prompts that route the user back to a working state.
- **Save-As flow** for new symbols / footprints / libraries.
- **Distributor-API settings UI** — Settings → Library → Distributor APIs renders the connect / test / order-preference grid.

### Added — workspace plumbing

- New deps in `Cargo.toml`: `chrono`, `sha2`, `git2` (vendored libgit2), `keyring`, `tantivy`, `oauth2`, `reqwest`, `axum`, `tokio`, `sqlx`, `pdf-extract`, `tower-http`, `tracing`, `tracing-subscriber`. All Apache-2.0 / MIT permissive — `cargo-deny` clean.
- `CDLA-Permissive-2.0` added to the `deny.toml` allowlist for `webpki-roots` (transitive via `reqwest` + `sqlx`).
- `.gitattributes` adds binary patterns for `.pdf`, `.step`, `.wrl`, `.png`.

### Added — UX polish (v0.11 over-Altium wins)

- **Command palette** (UX_IMPROVEMENTS_OVER_ALTIUM §4.1) — `Ctrl+Shift+P` focuses the chrome-strip search bar and opens a fuzzy-match dropdown over every menu action, every panel-open command, every placed designator, and every project file. Sublime-text-style scoring (word-boundary + contiguous + literal-substring bonuses, length penalty); arrow keys navigate, Enter executes, Esc / click-outside dismisses. Caps the result list at 10 with a "More results — refine query" footer. Replaces the old static placeholder. Export PDF stays reachable via File ▸ Export ▸ PDF…
- **Hover tooltip on placed symbols** (UX_IMPROVEMENTS_OVER_ALTIUM §3.4) — dwelling the cursor on a placed schematic symbol for 250 ms now opens a small floating card showing designator + value + footprint + library id. Card tracks the cursor with a 16 px bottom-right offset (auto-flips at the right/bottom edges); vanishes when the cursor leaves the symbol. Click-through is preserved — the tooltip never blocks the next click. Symbol-only by design; wires/labels carry no library metadata worth surfacing.
- **Persistent search across reopens** (UX_IMPROVEMENTS_OVER_ALTIUM §1.1) — the Components-panel filter and the Library Browser tab's search query are now written through to the prefs file on every keystroke and rehydrated on the next launch. Browser queries are scoped per `.snxlib` path so two open libraries don't share state. The primitive picker stays session-only by design (pickers exist to find _new_ primitives — preserved query feels stale).
- **ERC violations grow a Quick Fix chip** (UX_IMPROVEMENTS_OVER_ALTIUM §4.4) — every ERC diagnostic row in the Messages panel now carries a small chip next to the message. `Unused pin` violations get an `Add No-Connect` chip that places a `NoConnect` marker at the offending pin and re-runs ERC so the row disappears immediately; every other rule's chip is a `Show on Canvas` alias for the row click that gives the user a one-click target even when the row's text is long. Click on the row body still does the default zoom-and-select.

### Added — Version control + history (2026-05-01)

- **Per-item tracking-scope picker on Enable Version Control** — the modal opened from the project root context menu now shows a checkbox list of each `.snxsch` / `.snxpcb` / `.snxlib` in the project. Unchecked rows are written to a generated `.gitignore` at confirm time so users can scope the initial commit without manual editing. Library API (`oxide_library::enable_project_version_control`) takes the gitignore body as `Option<&str>` and writes both the gitignore and `.gitattributes` atomically alongside `git init`, with rollback on failure — disk state never lands half-applied.
- **Library-level Enable Version Control** — right-click an existing plain-files `.snxlib` node → `Enable Version Control...` opens the same modal scoped to the library directory. Surfaces `library.toml`, `components.tsv`, and any `classes/` / `symbols/` / `footprints/` / `sims/` / `models/` subdirectories that exist on disk as separately tickable rows. `TrackItem` shape refactored to `{ absolute, relative, label, is_directory, tracked }` so library-scope items plug into the same picker without enum bloat. Confirm branches on `VersionControlScope { Project, Library }` so the post-init refresh updates the right tree node.
- **Per-file Git history right-dock panel** — new `PanelKind::History` follows the active tab and renders the file's last 50 commits via `oxide_widgets::history_pane`. Wires on a new `oxide_library::project_file_history(project_dir, rel_path)` helper that walks any `git2::Repository` (not just library-rooted ones). Async-loaded with a generation counter to drop stale results on tab switch. States: not-in-git / no-commits / dirty-only / normal. Working-tree pseudo-card on top when the active path is in `dirty_paths`.
- **Per-class filter in Library Browser sidebar** — clicking a class row in the master-detail layout's left sidebar filters the right-side component grid to rows whose `class` field matches. Clicking the active class clears the filter; `LibraryBrowserState.class_filter: Option<String>` applied alongside `lifecycle_filter`. Active class row renders with the same accent-tint background as the table sidebar's selected row for visual feedback.

### Added — documentation (2026-05-01)

- **Hardware Requirements** section in `README.md` (addresses #63) — Vulkan 1.1 / DirectX 12 / Metal floor (~2014+ GPU). Older GPUs that fall back to legacy OpenGL may render incorrectly.
- **`docs/RENDERING_RULES.md`** (new public doc) — Apache-2.0 prose describing label rendering, field rotation/justify rules, and IEEE-Std-91 pin shape decorators. Sourced from `crates/oxide-types/` (Oxide's own `.snxsch` format), Altium parity goals, and public industry standards. Source comments in `oxide-render` reference this spec instead of citing third-party EDA tooling.
- **`docs/audit/comments-scrub-2026-05-01.md`** (new audit doc) — records the 2026-05-01 source comment scrub that removed residual KiCad C++ class name references from `oxide-render` and `oxide-engine` and `oxide-output/pdf` even after the v0.10.0 "Standard" rename. Eight comment lines across seven files reworded to neutral descriptions; algorithms unchanged.
- **`docs/internal/CLEANROOM_REWRITE_PLAN.md`** (private submodule) — plan for the v0.12 cleanroom milestone: deletion scope, working rules for the fresh agent session, six rewrite phases, CI guard extensions.

### Changed — license-guard CI

- `no-kicad-cpp-class-names` job (new) forbids `SCH_PAINTER`, `SCH_FIELD::`, `SCH_LABEL`, `SCH_PIN`, `SCH_SYMBOL`, `LIB_SYMBOL::`, `LIB_PIN::`, `sch_painter.cpp` / `sch_symbol.cpp` / `sch_label.cpp` / `sch_pin.cpp` / `lib_symbol.cpp`, and `eeschema/` anywhere in `crates/`.
- `no-derivation-attribution-markers` job (new) forbids `DeepWiki`, `KiCad mirror source`, `extracted from KiCad`, `based on KiCad source` anywhere in the repo (excluding the audit trail and `docs/LICENSING.md`).
- Total License Guard jobs: 6 → 8.

### Changed — minor allocations

- `LibraryCreateOptionsState` and the Enable Version Control modal hoist the `intro` paragraph `format!` out of the view-body function — built once at modal-open time and stored on the state, no per-frame allocation.

### Changed — types & samples

- **`PinElectricalType` → `PinDirection`** in the new `oxide-library` crate to satisfy the License Guard's `no-removed-kicad-api` strict job. Variant set unchanged. Note: this is a different enum from `oxide_types::schematic::PinDirection` (which has Oxide-original variants); the two coexist as path-qualified `oxide_library::PinDirection` vs `oxide_types::schematic::PinDirection`. Consolidating them is a follow-up refactor.
- `crates/oxide-types/src/library.rs` — the v0.10.0 thin `Library` / `LibraryComponent` types are removed. Library Browser tab content now reads through the `oxide-library` adapter trait.
- `assets/samples/library/resistors-standard.snxlib` — removed; the obsolete v0.10.0 sample no longer fits the DBLib data model.

### Added — documentation

- Three internal-docs plans landed in `docs/internal/docs/` via the private subrepo: `v0.9-library-plan.md` (foundation), `v0.9-library-refactor-plan.md` (primitive split / DBLib shape), `v0.9-refactor-2-plan.md` (table-row + UI layout spec). The older `LIBRARY_PLAN.md` design-intent doc is retired in favour of the concrete implementation plans.
- `docs/audit/history-rewrite-2026-04-29.md` — records the rationale, scope, and audit trail of the 2026-04-29 KiCad-name scrub history rewrite. Cosmetic, not a license remediation; full pre-rewrite chain preserved in the maintainer's backup repo.
- `docs/internal/docs/issue-62-execution-plan.md` and `issue-62-licensing-remediation.md` — strategy docs behind the v0.9.0 Apache-clean cutover, pulled into the canonical internal docs home.

### Provenance

Every commit on the original 169-commit chain is preserved both locally and on origin under:

- `refs/tags/v0.9-snxlib-paused-2026-04-29` (b9eac1f3) — library WIP as paused for the Apache-clean cutover.
- `refs/tags/v0.10-library-cherry-pick-2026-04-29` (012264fb) — fully reconciled post-cutover state, parent of this restore.
- `refs/tags/v0.11-pre-library-restore-2026-04-29` (e8b8e8f5) — branch tip before the squash, preserves the Phase A polish (filter + preview pane scaffolding) that was superseded by the orphan's richer Library Browser.

The squash here is a tree-only restoration; full per-commit authorship and history is reachable via those tags.

### Constraints — Apache-clean invariants (carry forward from v0.9.0)

- Zero `kicad`/`KiCad`/`KICAD` substrings under `crates/` (License Guard's `no-kicad-shaped-symbols` strict job: PASS).
- No `kicad-parser` / `kicad-writer` Cargo deps or imports.
- No removed-API surface re-introduced (`PinElectricalType`, numeric `LayerId` constants, `parse_markup`, `kicad_auto_net_name_from_pins`, `find_kicad_symbols_dir`, …).
- `cargo-deny check licenses` green — every transitive dep is permissive.
- Every PR description carries the self-declaration block (Source basis / LLM-assisted / KiCad source consulted).

[Full changelog](https://github.com/alplabai/oxide/compare/v0.10.0...v0.11.0)


## [0.10.0] — 2026-04-29

First slice of the **v0.10 Library & Polish** milestone — the Library Browser tab scaffold. Double-clicking a `.snxlib` file in the project tree now opens a dedicated tab that lists the components contained in the library package; the surface is intentionally read-only this release. v0.10.1 adds the side-by-side symbol preview pane on row click; v0.10.2 adds the filter / search bar above the table.

The library subsystem paused on 2026-04-29 alongside the v0.9.0 Apache-clean cutover (preserved at the `v0.9-snxlib-paused-2026-04-29` tag) is being re-landed file-by-file on top of the Apache-clean foundations rather than wholesale-rebased — every contributing change is verified against the issue #62 invariants before it ships.

### Added

- `oxide-types::library::Library` and `LibraryComponent` — in-memory representation of a `.snxlib` package. `LibraryComponent` carries a sentinel-`nil` `symbol_uuid` / `footprint_uuid` for unbound rows; v0.10.8 wires the Pick Symbol/Footprint flow that fills them in.
- `oxide-types::format::SnxLibrary` — TOML+TSV envelope for `.snxlib` files. `parse(&str)`, `write_string()`, and `write_string_borrowed(&str, &Library)` mirror the v0.9.1 borrow-based pattern from `SnxSchematic` / `SnxPcb`, so v0.10.6's async-save plumbing drops in unchanged.
- `oxide-types::format::LibraryComponentRow` — TSV adapter row implementing `SnxTable` with columns `uuid name value footprint description symbol_uuid footprint_uuid`.
- `oxide-app::TabDocument::Library(Library)` variant — Library Browser tabs cache the parsed library on the tab. New `as_library()` accessor; the existing `as_pcb()` is unchanged.
- `oxide-app` open path — `open_document_path` and the project-tree handler both route `.snxlib` to a new `open_library_tab(path, title, library)` mirroring `open_pcb_tab`.
- `oxide-app::view::view_library_browser` — read-only Library Browser tab body. Header strip (library name + component count + optional description), 4-column scrollable table (Name, Value, Footprint, Description), and an empty-state placeholder when the library has zero components.
- `assets/samples/library/resistors-standard.snxlib` — 3-component sample library shipped with the source tree for the smoke test.

### Changed

- **Project tree click semantics — single click highlights, double click opens.** Previously a single click on a leaf both highlighted and opened the file, which was easy to trigger accidentally while navigating. Now a single click only highlights the row (`panel_ctx.selected_tree_path`); a second click on the same row within 500 ms opens the file. The icon-gate (only schematic / PCB / `.snxprj` / `.snxlib` / `.snxsym` / `.snxfpt` / `.snxsim` leaves open) is unchanged. Right-click → Open in the context menu still opens immediately, bypassing the double-click latch. Folder rows still toggle expand/collapse on a single click. Implementation lives in `oxide-app::handlers::dock::project_navigation::handle_dock_project_navigation_panel_message` and routes through a new `open_tree_path_if_document` helper shared with the right-click menu path.

### Changed — Apache-clean residual polish

In response to ongoing discussion on [issue #62](https://github.com/alplabai/oxide/issues/62), v0.10.0 also lands a residual-polish pass that removes vestigial KiCad-shaped names from the codebase. None of these changes alter user-visible functionality, but they reduce the surface that reads as "Oxide was once derived from KiCad" — the substantive change was already delivered in v0.9.0; this is the cosmetic follow-through.

- **Style enum variant renames.** `MultisheetStyle::KiCad` / `LabelStyle::KiCad` / `PowerPortStyle::KiCad` → `::Standard` for all three. The `::Altium` variants stay (Altium is the project's stated design reference and isn't a GPL exposure). On-disk preference strings remain `"kicad"` / `"altium"` for backward compatibility with existing `prefs.json` files; the user-facing dropdown labels also stay "KiCad" / "Altium" so users coming from those tools recognise the modes.
- **Legacy KiCad symbol-library scanner removed.** `helpers::find_kicad_symbols_dir` (which walked `/usr/share/kicad/symbols`, `C:\Program Files\KiCad\…`, etc.) and `helpers::list_kicad_libraries` deleted. The associated `DocumentState::kicad_lib_dir` field, `PanelContext::kicad_libraries` field, and the dock-panel `library_browser.rs` handler are gone. The Components panel's library dropdown is replaced by an inline placeholder until the v0.10.x `.snxlib` plumbing repopulates it. The scanner had been a no-op since v0.9.0 (the load handler logged "convert with companion tool" and skipped); removing it cleans up code that pointed at KiCad install layouts without serving a real flow.
- **Direct-open KiCad-extension dispatch arm removed.** `open_document_path` no longer matches `"kicad_pro" | "kicad_sch" | "kicad_pcb"`; the same arm in the project-tree double-click handler is also gone. Opening a `.kicad_*` file now falls through to a generic "unsupported file type" error. The migration story for KiCad users is unchanged — run `oxide-kicad-import` first; the README and `docs/LICENSING.md` continue to describe the flow.
- **`docs/LICENSING.md` strengthened.** New "LLM context discipline" section documenting that post-cutover development uses LLM-assisted workflows where KiCad source code is never placed in agent context, prompts, retrieval indexes, or reference material. Versions table updated through v0.10.0.
- **License Guard CI tightened.** Three new jobs added to `.github/workflows/license-guard.yml`: forbid re-introduction of the v0.10.0-renamed names (`MultisheetStyle::KiCad`, `find_kicad_symbols_dir`, etc.); forbid KiCad-numbered layer-id constants (`F_CU = 0`, `B_CU = 31`, …); forbid the `Net-(<r>-Pad<p>)` auto-net-name format string.

### Added — tests

- `oxide_types::format::tests::snxlibrary_round_trip_preserves_components` — locks parser/writer round-trip parity.
- `oxide_types::format::tests::snxlibrary_borrow_matches_owned` — owned/borrowed serialise parity.
- `oxide_types::format::tests::snxlibrary_rejects_unknown_version` — `UnsupportedVersion` error path.
- `oxide_types::format::tests::snxlibrary_parses_empty_components_block` — empty-library round-trip.
- `oxide_types::format::tests::shipped_sample_library_parses` — guards the shipped sample against parser drift.

### Constraints — Apache-clean invariants (carry forward from v0.9.0)

- No `use kicad_parser` / `use kicad_writer` in `crates/`.
- No `kicad-parser` / `kicad-writer` Cargo.toml deps.
- License Guard 4 jobs and `cargo-deny` continue to gate every PR.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.9.1...v0.10.0)

## [0.9.1] — 2026-04-29

The **async save + borrow-based serialise** patch deferred from v0.9.0. Schematic saves were already imperceptible; this release targets the huge-PCB Ctrl+S stutter (~1–2 s on ~500 K-track boards) by moving the disk write off the UI thread and skipping the full-document clone that the previous serialise required.

### Changed

- `oxide-types::format::SnxSchematic::write_string_borrowed(&str, &SchematicSheet)` and the matching `SnxPcb::write_string_borrowed(&str, &PcbBoard)` — borrow-based serialise. The owned `write_string()` methods now delegate to these, so byte-for-byte output is unchanged. Skips the ~50–100 ms `self.sheet.clone()` / `self.board.clone()` that the engine previously paid before each serialise.
- `oxide-engine::Engine::serialize_for_save(&self) -> Result<Vec<u8>, EngineError>` — pure, side-effect-free serialise using the borrow path. Cheap to call repeatedly; no path mutation.
- `oxide-engine::Engine::write_to_file(path, bytes)` — stateless disk write half of the async-save pair. Pair with `serialize_for_save` to run the write off the UI thread.
- `oxide-engine::Engine::record_saved_path(path)` — set the engine's path after an async save resolves.
- `oxide-app` save handler — `Ctrl+S` and File → Save now serialise on the UI thread (cheap with the borrow-based path) and dispatch the disk write via `iced::Task::perform`. iced's tokio runtime runs the blocking `std::fs::write` on a worker thread, so the UI stays responsive even on huge boards.
- New `Message::SaveFileFinished(PathBuf, Result<(), String>)` completion arm.
- Status bar shows a small "Saving…" pill for the duration of the off-thread write; transient save errors surface as a 3-second pill before fading.

### Added — tests

- `oxide_types::format::tests::schematic_borrow_matches_owned_serialise` — locks owned/borrowed parity for `SnxSchematic`.
- `oxide_types::format::tests::pcb_borrow_matches_owned_serialise` — same, for `SnxPcb`.
- `oxide_engine::tests::serialize_for_save_returns_parseable_bytes` — serialise + reparse round-trip.
- `oxide_engine::tests::write_to_file_writes_serialised_bytes` — disk write + reparse round-trip via tempfile.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.9.0...v0.9.1)

## [0.9.0] — 2026-04-29

The **Apache-clean cutover** release. Resolves [issue #62](https://github.com/alplabai/oxide/issues/62) raised by Seth Hillbrand of the KiCad project flagging that several Oxide crates derived from KiCad's GPL-3.0 source were shipping under Apache-2.0. The main `oxide` repository is now Apache-2.0 clean and contains no KiCad-derived code; KiCad I/O moves to the optional [oxide-kicad-import](https://github.com/alplabai/oxide-kicad-import) companion tool (GPL-3.0-or-later), shipped independently.

The library subsystem (Library Browser, SCH Library editor, Component Editor) that was in flight on `feature/v0.9-snxlib-as-file` is preserved at the `v0.9-snxlib-paused-2026-04-29` tag and ships as **v0.10.0** on top of the Apache-clean foundations from this release.

### Added — native file formats (TOML + TSV bulk blocks)

- **`.snxsch`** schematic format — TOML manifest (`format = "snxsch/1"`) wrapping the `SchematicSheet` payload via 4 adapter row tables (`[sheets.components]`, `[sheets.wires]`, `[sheets.junctions]`, `[sheets.labels]`) plus an `[extras.*]` TOML block for fields that don't fit a flat row schema. Same format family as `.snxlib` / `.snxsym` / `.snxfpt`.
- **`.snxpcb`** PCB format — same shape with adapter rows for `[footprints]`, `[pads]`, `[tracks]`, `[vias]`, plus `[stackup]` / `[[zones]]` in regular TOML for hierarchical data.
- Format chosen for line-diff-friendly git workflows, ~5× smaller than the equivalent JSON, single file per design, and zero S-expression-shaped grammar that could regress KiCad-derivation exposure.
- Round-trip preserves every field on `SchematicSheet` / `PcbBoard`.

### Changed — Apache-clean oxide-types

- `PinElectricalType` (12-variant, KiCad-shaped) → **`PinDirection`** (14 variants — adds Oxide-original `GroundReference`, `Differential`, `Clock`; collapses `Free`+`Unspecified` into `Unclassified`; renames `OpenCollector`/`OpenEmitter` → `OpenDrainLow`/`OpenDrainHigh`). Design rationale in `crates/oxide-types/docs/pin-design.md`.
- `PinShape` (9-variant) → **`PinShapeStyle`** (7 variants — drops per-direction-low modifiers since polarity is now on `PinDirection`; adds `HysteresisInput` / `HysteresisOutput` / `Schmitt`).
- KiCad-numbered `LayerId(u8)` constants (`F_CU=0`, `B_CU=31`, …) → **`OxideLayer`** semantic enum + `LayerKind` categories + `altium_label()` per the Altium-flavoured Oxide UI naming.
- KiCad markup parser (`~{X}` / `^{X}` / `_{X}` curly-brace syntax) → **`parse_oxide_markup`** using a Markdown subset: `**bold**`, `*italic*`, `~~strike~~`, `^superscript^`, `~subscript~`, `_~overbar~_` (Oxide extension for active-low signal naming), `[label](url)`, `\X` escape.
- `kicad_auto_net_name_from_pins` (`Net-(<r>-Pad<p>)` format string) → **`auto_net_name`** returning `unnamed-<sheet>:<ref>:<pin>`.

### Removed — crates moved to the GPL-3.0 companion repo

- `crates/kicad-parser/` (3,938 LOC) — moved to the GPL-3.0 companion repo.
- `crates/kicad-writer/` (2,274 LOC) — moved to the GPL-3.0 companion repo.
- `crates/oxide-output/src/netlist/kicad_sexpr.rs` (336 LOC) — KiCad netlist exporter; moved to the companion or a future `oxide-kicad-export` sibling.

### Added — companion repo `oxide-kicad-import` (GPL-3.0-or-later)

- New separate repository at <https://github.com/alplabai/oxide-kicad-import>.
- Houses the relocated `kicad-parser` + `kicad-writer` crates plus a CLI binary `oxide-kicad-import`.
- One-way conversion: `.kicad_sch` / `.kicad_pcb` / `.kicad_pro` → `.snxsch` / `.snxpcb` / `.snxprj`. Originals remain intact.
- Distributed independently — Apache consumers of Oxide Community see no GPL aggregation in their build closure.

### Deferred to v0.9.1 — performance

**Async save** and **borrow-based serialise** were planned for v0.9.0 but
are deferred to **v0.9.1** to bound the v0.9.0 release scope. The
current `Engine::save_as` runs synchronously on the calling thread
with a full document-clone before serialisation; on huge PCBs (~500K
tracks) this blocks the UI for ~1–2 s on Ctrl+S. Tracked as a v0.9.1
follow-up:

- `Engine::save_as_async` returning an `iced::Task` that serialises +
  writes off the UI thread.
- Borrow-based `SnxSchematic::write_string_borrowed(&SchematicSheet)`
  to skip the document-clone (~50–100 ms saving on huge PCBs).

Schematics save instantly today; the perf work is targeted at the
high-end PCB case.

### Added — CI guards

- `.github/workflows/license-guard.yml` — fails any push or PR that re-introduces `kicad-parser` / `kicad-writer` imports or removed KiCad-shaped types.
- `.github/workflows/pr-license-declaration.yml` — fails PRs whose description is missing the contributor self-declaration block or whose author marked `KiCad source consulted: yes`.
- `cargo-deny` license job in `.github/workflows/ci.yml` — rejects GPL / AGPL / LGPL / unlicensed transitive dependencies.
- `deny.toml` — Apache-compatible permissive allowlist.

### Added — documentation

- `docs/LICENSING.md` — canonical licensing rationale + audit-trail pointers + contributor guidance.
- `docs/audit/kicad-derivation.md` — file-by-file audit of every removed item plus the residual-mention catalog.
- `docs/audit/contributors-2026-04-29.md` — contributor consent record (audit trail).
- `docs/audit/third-party-kicad-parsers.md` — survey of clean-room third-party Rust KiCad parsers.
- `docs/audit/release-notes-remediation-v07-v08.md` — text to apply manually to v0.7.0 / v0.7.1 / v0.8.0 GitHub Release bodies (those releases shipped Apache-2.0 with KiCad-derived code in error; flagged superseded).
- `docs/audit/communication-drafts.md` — drafts of the issue #62 reply, oxide.dev hero copy, GitHub Discussions sticky, Discord post.
- `CONTRIBUTING.md` — added License compliance section + PR self-declaration block.
- `crates/oxide-types/docs/pin-design.md` — rationale for the curated `PinDirection` / `PinShapeStyle` variant sets.

### Breaking changes

- `.kicad_sch` / `.kicad_pcb` / `.kicad_pro` files no longer open directly in Oxide. Users with existing KiCad projects install the [oxide-kicad-import](https://github.com/alplabai/oxide-kicad-import/releases) companion tool, run it once against their `.kicad_pro`, and open the resulting `.snxprj` from then on.
- `oxide_types::schematic::PinElectricalType` and `PinShape` are gone — downstream code uses `PinDirection` / `PinShapeStyle`.
- `oxide_types::layer::{F_CU, B_CU, F_SILKS, …}` constants are gone — downstream code uses `OxideLayer::*` variants.
- `oxide_types::markup::parse_markup` and `kicad_auto_net_name_from_pins` are gone — downstream code uses `parse_oxide_markup` and `auto_net_name`.
- `crates/kicad-parser` and `crates/kicad-writer` are gone from the workspace.

### Versions affected

The v0.7.0 / v0.7.1 / v0.8.0 release notes have been edited to flag those releases as superseded with the licensing notice. Binaries remain available for historical use; please prefer v0.9.0 (or later) for new installations.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.8.0...v0.9.0)

## [0.8.0] — 2026-04-27

The output-and-polish release. Adds the full PDF / BOM / netlist export pipeline, multi-project workspaces, Altium-style dirty tracking, a chrome refactor with the new `TabPill` widget, hierarchical-sheet rendering parity, and KiCad-parity field autoplace. Every v0.8.x sub-feature ships under this one tag.

### Added — output subsystem

- **PDF export** — tabbed Export modal (file picker / settings / pan-drag preview), bookmarks per sheet, theme palette aware, DPI hookup, physical-structure tokens
- **BOM** — Altium-spec preview modal with column picker, variant picker, sort / drag / scroll, options applied on export, format-layer export (CSV / HTML / XLSX-ready)
- **Netlist** — date + path polish, KiCad-format export, output engine validation
- Unified PDF preview modal — File ▸ Export PDF and File ▸ Print Preview both open the same overlay; legacy `view_pdf_options_dialog` + 12 `ExportPdfSet*` / `ExportPdfDialog*` variants pruned

### Added — multi-project workspace

- Multiple `.snxprj` projects open side-by-side in the same window
- `TabInfo` carries `Option<ProjectId>`; `active_project` scoped to focused tab
- Accent-tinted active project root + per-project Close menu action
- Per-tree-path semantics for project tree actions (right-click on project B with project A active still operates on B)
- Phase 2.5 cleanup — legacy single-project fields removed from `DocumentState` (#54, #55, #56)

### Added — dirty tracking & tab right-click menu

- Altium-style `dirty_paths` model — closing a tab never prompts; engines park while dirty
- Project-close prompts with a Save All / Discard All / Cancel modal listing every dirty file
- Tab bar right-click menu replaces the inline close / undock buttons

### Added — hierarchical sheets

- Child-sheet pins rendered as Altium-style ports (no protruding stubs), inward direction
- Pin labels rotate vertical on top / bottom edges for parity
- Per-sheet stroke / fill colours round-trip and editable from the Properties panel
- `[[multisheet]]` Style preference (with sheet-alpha round-trip fix)
- Child-sheet name / filename rendered outside the box per multisheet style
- Inline preset palette under the colour row before opening the picker
- Altium-green default sheet palette

### Fixed — symbol field handling

- Autoplace fields on rotate / mirror — body-bbox classification, full text-height clearance, anchored to selection bbox including pins, two-text-height autoplace clearance, body-edge stack alignment
- Reference and Value rotate independently; rotate / mirror compose with symbol orientation
- Property `justify` mirrored under rotation fold and mirror flags
- KiCad `GetDrawRotation` toggle parity; symbol field rotation treated as absolute screen angle
- Re-autoplace marked fields on load to repair legacy rotations
- Property `justify` parsing defaults to Center per KiCad spec
- Pin numbers rotate along the pin axis for vertical pins
- Single em-size used for schematic text (parity with KiCad)

### Changed — chrome refactor

- New `TabPill` custom widget — 3-sided borders sharing L / R edges between adjacent tabs, permanent strip baseline, theme-border instead of pure black, drag accent follows theme accent
- Modal close button unified across all 11 modals; chrome icon sizes bumped; thicker panel strokes; modal alignment so borders trace rounded corners
- Inactive tab fill is now visible (was theme-bg, blending in)
- New `chrome-catalog` crate + UI iteration workflow doc
- Taller top-chrome search bar (24 → 28); narrow Justification labels in Properties

### Added — canvas & engine

- Adaptive multi-level grid that scales smoothly with zoom
- Schematic editor grid style preference

### Changed — plumbing

- `kicad-parser` / `kicad-writer` round-trip per-sheet stroke / fill colours and respect label style for defaults
- `oxide-types::Label` gains `justify_v` to match renderer + parser contract
- Engine command surface expanded with multi-project routing

### Issues closed

- #54 multi-project workspace
- #55 multi-project + chrome polish + unified PDF preview
- #56 phase 2.5 cleanup of legacy single-project fields

[Full changelog](https://github.com/alplabai/oxide/compare/v0.7.1...v0.8.0) · [Release artifacts](https://github.com/alplabai/oxide/releases/tag/v0.8.0)

## [0.7.1] — 2026-04-24

Patch release addressing a macOS launch failure on Apple Silicon.

### Fixed

- **macOS (Apple Silicon) cannot launch the shipped `.app`** (#49). The
  DMG-packaged bundle was unsigned; arm64 macOS refuses to execute any
  binary without at least an ad-hoc signature, so users on M-series
  Macs saw "Oxide is damaged and can't be opened" / "cannot be
  verified" immediately after dragging the app to Applications. The
  installer script now ad-hoc signs the bundle (`codesign --force
  --deep --sign -`) as part of DMG assembly. This is the minimum
  viable shipping state for arm64 until a Developer ID certificate
  and notarisation credentials are wired into CI.

### Known issues / workarounds

- The DMG still carries the downloaded-from-internet quarantine flag,
  so first-launch users will see a "cannot be verified" Gatekeeper
  prompt. Bypass it with **right-click → Open** on the app icon the
  first time, or run
  `xattr -dr com.apple.quarantine /Applications/Oxide.app` in
  Terminal. Subsequent launches work without prompts.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.7.0...v0.7.1)

## [0.7.0] — 2026-04-22

The schematic-phase release. Adds ERC & validation, project-wide annotation, real multi-window architecture via `iced::daemon`, per-window engine/canvas, borderless chrome, and a full Oxide brand rollout. Every v0.7.x sub-feature ships under this one tag.

### Added — ERC & validation

- New `oxide-erc` crate with **11 rule kinds** (`run()` single-sheet, `run_with_project()` cross-sheet)
- Project-wide ERC across open, cached, and unopened sheets
- Cross-sheet BadHierSheetPin: parent pins ↔ child hier-labels, both directions
- ERC markers rendered as overlays — zero KiCad schema drift
- Messages panel with E/W/I severity pips and per-sheet cached results
- Altium-style ERC dialog + Preferences panel (per-rule Error / Warning / Info / Off grid)
- `ErcContext` abstraction + rule metadata infrastructure
- Shortcuts: `F8` Run ERC, `F9` AutoFocus, `Alt+A` Annotate, `Shift+Alt+A` Reset & Renumber

### Added — annotation

- Project-wide change list parsed from every sheet in the project
- Altium two-column Annotate dialog with Reset All / Reset & Renumber / Reset Duplicates
- Per-symbol lock, draggable modals
- Power-port skip in both annotation and change list
- Design → Annotation submenu matching Altium's layout

### Added — multi-window (`iced::daemon`)

- Borderless main window + OS-decorated secondary windows
- Modals, tabs, and panels all detach into real OS windows
- Per-window engine: `document_state.engines: HashMap<PathBuf, Engine>` — every open tab keeps its Engine loaded so undocked tabs edit independently
- Per-window canvas: `interaction_state.canvases: HashMap<window::Id, SchematicCanvas>` — pan / zoom / selection / render cache per window
- `document_state.window_active_path: HashMap<window::Id, PathBuf>` — each undocked-tab window can show a different tab
- Canvas events routed via `CanvasEventInWindow { window_id, event }`
- macOS: process exits when main window closes

### Added — editor & tools

- Lasso freehand select (Altium), bbox child-sheet hit, detached-field support
- Tab / panel drag-reorder with visual feedback
- Reorder picker polish — gray-X cursor while armed, Esc-cancel visible
- Unified gray-X placement cursor across every armed tool
- TAB-during-placement for Line / Rect / Circle / Arc / Polygon (width + fill pre-configured)
- Editable drawing Properties panel with live DrawingPreview canvas
- Stroke colour per drawing (round-trips in KiCad format)
- Erasable numeric `text_input` (per-field `String` buffer)
- Context-aware menus — Annotate / ERC / Save / Edit gated by `has_schematic` / selection
- Net-colour pen — strict-hit snap, union-find flood, render-only overrides, undo stack
- Move / z-order engine commands — `MoveSymbolAbsolute`, `ReorderObjects` (Front / Back / JustAbove / JustBelow)
- Active Bar — BringToFront / SendToBack + BringToFrontOf / SendToBackOf pickers
- Reset Duplicate Designators (project-wide, undoable for open tabs)
- Arc (3-click) + Polygon (click-by-click) placement tools

### Added — hierarchical sheets

- Double-click a sheet block → opens the child schematic
- Sheet-pin snaps to all four edges of the hierarchical sheet block
- Sheet-pin interactions + Altium label-style option

### Added — borderless chrome & brand

- Custom title bar: wordmark + menus + drag zone + search bar + min / max / close
- Per-monitor v2 DPI manifest (no bitmap stretching on hi-DPI)
- Roboto UI font (panels / toolbars / menus / dialogs); Iosevka stays the canvas font
- Windows 11 DWM rounded corners + drop shadow via `DwmSetWindowAttribute` (silent no-op on Win10 and non-Windows)
- Diagonal resize hit zones (NW / NE / SW / SE) via Stack overlay — keeps content y-origin natural
- Header logo bumped 74×24 → 96×31 for readability

### Added — icons & installer

- Oxide brand SVGs (mark, wordmark, logo variants)
- Panton Bold wordmark regenerated from actual font (not fallback outlines)
- Tighter `oxide-mark.svg` viewBox: S fills ~97 % of icon canvas (was ~58 %)
- Regenerated installer artifacts: Windows `.ico` (multi-size), macOS `.icns`, Linux PNGs
- Runtime window icon embedded via `iced::window::Icon`
- `oxide.exe` icon + DPI manifest embedded at build time via `winres`
- Pure-Python fallback for `build-icons.sh` — `tools/build_icons.py`, no rsvg-convert / magick / inkscape needed

### Changed — refactors

- `oxide-engine/src/lib.rs` split into semantic modules
- `kicad-writer` migrated from `wln!` string formatting to full SExpr AST (`kicad-parser/sexpr_builder` → `kicad-writer/sexpr_render`)
- Named constants for PCB magic numbers; `lib_symbol` unit round-trip fix
- Wire rendering chains connected segments into polylines (rounded corners)
- Font-size constants corrected, hidden refs and pin-name rotation fixed

### Changed — merged-in dependencies

- v0.6.1 render fixes (font scale, pin numbers, power-ref visibility)
- v0.6.2 AST sexpr pipeline
- v0.6.3 macOS runner pin (`macos-14`)
- v0.6.4 per-OS installers (`.exe`, `.dmg`, `.deb`, `.AppImage`)
- Node.js 24 Actions bump

### Changed — performance

- `expand_to_net` is now `O(N)` via quantised `HashSet` (was `O(P²·N²)`)

[Full changelog](https://github.com/alplabai/oxide/compare/v0.6.4...v0.7.0) · [Release artifacts](https://github.com/alplabai/oxide/releases/tag/v0.7.0)

## [0.6.4] — 2026-04-20

First cumulative release since v0.6.1. Rolls in the abandoned v0.6.2 and the CI-fix-only v0.6.3.

### Added — installers

- **Windows** — `oxide-setup-x86_64-0.6.4.exe` / `oxide-setup-aarch64-0.6.4.exe` via InnoSetup. Installs to `Program Files`, adds Start Menu entry and optional Desktop shortcut, proper uninstaller. Portable `.zip` also attached for scripted installs.
- **macOS** — `oxide-macos-aarch64-0.6.4.dmg` with a full `Oxide.app` bundle and `/Applications` drag-target. Registered as the editor for `.kicad_sch` / `.kicad_pro` files.
- **Linux** — native `.deb` (with `.desktop` entry + MIME types) plus a portable `.AppImage`. `.tar.gz` fallback also attached.

### Changed — KiCad pipeline refactor (from v0.6.2)

- AST-based S-expression pipeline in `kicad-parser` / `kicad-writer` with a property-metadata layer. More robust round-trip, less fragile than prior ad-hoc string handling.
- Named constants replace the magic numbers scattered through `oxide-types`, `kicad-parser`, and `kicad-writer`.

### Fixed — release pipeline (from v0.6.3)

- `aarch64-apple-darwin` pinned to `macos-14` so GitHub's `macos-latest` queue stalls don't take the whole release down (symptom that killed v0.6.2).

### Upgrade notes

No `.kicad_sch` / `.kicad_pcb` breaking changes — opening a v0.6.1 project in v0.6.4 is a clean round-trip. If you were on v0.6.2 or v0.6.3, nothing additional to migrate — v0.6.4 is a superset.

[Full changelog](https://github.com/alplabai/oxide/compare/v0.6.1...v0.6.4)

## [0.6.3] — 2026-04-20 _(superseded by 0.6.4)_

- fix(ci): pin aarch64-apple-darwin to macos-14 (#34)

[Full changelog](https://github.com/alplabai/oxide/compare/v0.6.2...v0.6.3)

## [0.6.1] — 2026-04-20

Render + KiCad round-trip fixes (font scale, pin numbers, power-ref visibility).

[Full changelog](https://github.com/alplabai/oxide/compare/v0.6.0...v0.6.1)

## [0.6.0] — 2026-04-18

Full Schematic Editor — drag-move, properties editing, placement tools, iced_aw, Active Bar.

[Full changelog](https://github.com/alplabai/oxide/commits/v0.6.0)
