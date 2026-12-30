# 14-Surface Altium Switcher Parity Matrix

Status key: `READY` (implemented & verified), `PARTIAL` (core exists, UX/E2E polish open), `TODO` (not started).

| # | Surface | Primary Shortcut / Entry | Functional Exit Criteria | Visual / `blake3` E2E |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **Design Space (9-Zone Shell)** | Launch | Quick Access, Menus, Doc Tabs, Left/Right/Bottom Docks, Active Bar, Status Bar, `Panels ▲` | `TODO` |
| 2 | **Main Menus** | Contextual bar | Swaps cleanly between Sch / PCB / Lib / Constraint Manager in `< 16 ms` | `TODO` |
| 3 | **Routing Active Bar** | Top-center floating | Sticky last-used tool, split-triangle flyout, click-hold `0.5 s` | `TODO` |
| 4 | **PCB Editor Canvas** | `.PcbDoc` / `2` | `240 Hz` dGPU / `120 Hz` iGPU SDF canvas, `i64`-nm picking, layer strip + `LS` | `PARTIAL` |
| 5 | **3D Layout View** | `3` | `< 16 ms` switch, `0`/`9` camera presets, `Shift+Z` bodies, `Num5` fold/unfold | `PARTIAL` |
| 6 | **View Configuration** | `L` / `Ctrl+D` | `Layers & Colors` (`Ctrl+Click` eye lock) + `View Options` (`Shift+S` 3-state SLM) | `TODO` |
| 7 | **Constraint Manager v2** | `D,R` / Tab | Unified `Clearances` matrix, `Physical` grid, `Electrical` (xSignals/diff-pairs) | `PARTIAL` |
| 8 | **Properties Panel** | `F11` / `Tab` | Document mode, Object mode (+ post-selection funnel + math edits), `Tab`-pause mode | `PARTIAL` |
| 9 | **Find Similar Objects** | `Shift+F` | 3-column template dialog, wildcards, live `oxide-query` bytecode evaluation | `PARTIAL` |
| 10 | **Projects Panel** | Left Dock | Hierarchical sheet tree, unsaved `*` & Git badges (`M`/`A`/`?`), active variant | `PARTIAL` |
| 11 | **Messages & Cross-Probe** | Bottom Dock | Severity/Class/Source grouping, double-click zoom, `Ctrl+Shift+F3/F4` | `PARTIAL` |
| 12 | **Schematic Editor** | `.SchDoc` | Pin hotspot snap, auto-junctions, multi-sheet/repeat, ECO comparator | `PARTIAL` |
| 13 | **Shortcut Overlay & Prefs** | `Shift+F1` / `~` | Contextual active-tool bindings + searchable Preferences dialog | `TODO` |
| 14 | **Import Fidelity Dock** | `.PrjPcb` / `.PcbDoc` | `CoverageLedger` warnings pinned to exact board coordinates, `0` silent drops | `PARTIAL` |

## Exit KPIs (Switcher GA `v1.0`)
- **KPI-1:** >= 4/5 practicing Altium engineers complete 6-step 4-layer task in `< 10 min`, `< 2 misclicks/min`.
- **KPI-2:** 100% of 40 core hotkeys, 15 mouse/selection gestures, 25 two-key chords, `0` conflicts.
- **KPI-3:** 100% of 14 surfaces pass `blake3(frame_after) != blake3(frame_before)`.
- **KPI-4:** `240 Hz` dGPU / `120 Hz` iGPU at `N = 2e5` primitives; `Tab`/`L`/`1-2-3` `< 16 ms`.
- **KPI-5:** 100% CFB stream accounting (`CoverageLedger`), `1 um` Gerber X2 XOR match.
- **KPI-6:** Clean-room IP policy green (`docs/CLEAN_ROOM_POLICY.md`).

## Verified Status Snapshot (`2026-12-29`)

Exact verified results from Phases 0–11 (single `wgpu v27.0.1`, clean-room `Apache-2.0`):
- **Build & policy gates:** `cargo check --workspace --all-targets` (`0` errors), `cargo build --bin oxide`, `cargo fmt --check`, `scripts/check_file_size.sh`, `scripts/check_async_rules.sh`, `scripts/capture_eval.py --check-only`, `oxide-renderer --test no_literal_colors` (`1/1`).
- **STEP B-Rep & AP-242 round-trip:** `oxide-3d-model-importer` (`67/67`, `36/36` KiCad STEP corpus, `24,298 → 45,692` tris, `Crystal_AT310` `43 → 583` tris, `OVER_RIDING_STYLED_ITEM` handled); `oxide-output --test step_roundtrip_oracle` (`1/1`, fixed `brep_writer.rs` empty-solid bug with 6 `ADVANCED_FACE`s in `CLOSED_SHELL`).
- **Gerber round-trip:** `oxide-output --test gerber_roundtrip_oracle` (`1/1`).
- **Physics & 3D clearance:** `oxide-physics` (`41/41`; lowered passive body floor `1.2 → 0.45 mm` to stop false red collisions); `gpu_instances()` in `pcb_canvas.rs` now groups identical staged meshes into one instanced upload.
- **Rules Matrix & Routing:** `rules_modal.rs` backed by persistent `ui_state.design_rules` with category filtering, `±0.025 mm` steppers, and enable toggles (zero per-frame `Vec` allocation); `oxide-router` PASS + `oxide-app --lib route_optimize` (`3/3`, `retrace_segments_width` + `scalpel_split_segment`).
- **Libraries, IPC-7351 & Altium:** `oxide-altium-importer` (`18/18`), `oxide-library --lib altium` (`1/1`, read-only `AltiumReadOnlyAdapter` wired), `oxide-library --lib ipc7351` (`3/3`, chip/SOIC/QFN generators).
- **Hierarchy, ECO & ERC:** `oxide-net` (`79/79`), `oxide-erc` (`53/53`).
- **App oracles & corpus:** `eval_v7_oracles` (`5/5`), `render_ceiling_oracles` (`4/4`), `track4_erc_drc_calibration` (`2/2`), `corpus_sweep_13_categories` (`12/13` — `examples/corpus/09_altium_binary_corpus` absent on disk).
- **Honest open gaps:** Live post-edit GUI screenshots not yet re-captured; automatic async `/usr/share/kicad/3dmodels/*.step` loading into `staged_3d_models` not yet wired; 2.5D Z-explode UI slider, interactive canvas bindings for `Retrace`/`Scalpel`/`ActiveRoute`, sibling `.kicad_sch`/`.kicad_pro` auto-discovery in `projects.rs`, and `ui_state.design_rules` → `PcbBoard` serialization remain open; upstream `iced 0.14.1` lacks a built-in AccessKit/AT-SPI feature.

## Verified Status Snapshot (`2026-12-30` — `GPL-3.0-or-later`, `rustc 1.100.0`, `smallvec 2.0.0`)

- **Live `oxide` & `oxide-cli` binary proofs (all exit `0`):**
  - `./target/debug/oxide --gpu-probe vulkan` → `probe_ok backend=vulkan max_storage_buffers=1048576 compat=false wire_shader_bytes=3025`
  - `./target/debug/oxide-cli step-export --width 60 --length 40 --thickness 1.6 --holes` → `bytes=12650 holes=true`
  - `./target/debug/oxide-cli step-inspect` → `entity_count: 290, is_watertight: true, schema: AUTOMOTIVE_DESIGN`
  - `./target/debug/oxide-cli mcad-dfm --printer bambu_p1s` → `"printable": true, "printer_id": "bambu_p1s", "material_id": "PLA"`
  - `./target/debug/oxide-cli sheet-bend --thickness 1.0 --radius 1.0 --angle 90 --k 0.4` → `bend_allowance_mm=2.199115 bend_deduction_mm=1.800885 k_factor=0.400`
  - `./target/debug/oxide-cli pbr-oracle --width 128 --height 128` (× 2) → `fnv1a=0x4bcf5f35e95f3a53` (bit-exact deterministic)
- **Unit, oracle & release benchmark checks:**
  - `bvh4_bench_oracle` (`--release`, `N=2048, Q=500`): `bvh4=0.20 µs/q` vs `flat_bvh=0.19 µs/q` (`0.91×`, `0` false negatives; keeping `FlatBvh` for 2D copper, `Bvh4` for 3D AABB/CSG).
  - `wgsl_validation_oracle` (`2/2`, `naga 27.0.3`, `WireSegmentGpu` exact `64 B`), `no_literal_colors` (`1/1`), `g0_g4_continuity_oracle` (`4/4`), `bvh4_oracle` (`2/2`), `vendored_kernel_oracles` (`2/2`), `sculta_step_roundtrip_oracle` (`1/1`), `step_watertight_oracle` (`2/2`), `native_cad`, `native_step`, `native_mcad` (`2/2`), `gpu_probe` (`2/2`).
- **Workspace gates:** `cargo tree -i wgpu@27.0.1 --depth 0` (`wgpu v27.0.1` ONLY), `cargo check -p oxide-cli -p oxide-gfx -p oxide-app`, `scripts/check_file_size.sh` (`main.rs` shrunk `1,358 → 1,355`), `scripts/check_async_rules.sh`, and `cargo fmt -p ... -- --check` ALL PASS.
- **Open GUI follow-on:** Interactive `oxide-app` toggles for Zebra stripes, ViewCube hover clicks, G0–G4 Curvature Comb, and async `/usr/share/kicad/3dmodels/*.step` auto-loader inside `pcb_canvas.rs`.
