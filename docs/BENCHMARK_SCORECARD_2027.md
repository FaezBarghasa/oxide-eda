# Oxide EDA — Benchmark Scorecard (Phase 5)

**Status:** Baseline harness ready; competitor head-to-head numbers (`p50`/`p99`/`p99.9` + 95% CI) must be populated from live runs on identical hardware and boards. Zero fabricated metrics.

## Test Hardware

- **CPU:** AMD Ryzen 7 7745HX (8C/16T, 32 MiB L3)
- **RAM:** 58 GiB
- **GPU (dGPU):** NVIDIA RTX 4060 Max-Q (`AD107M`)
- **GPU (iGPU):** AMD Raphael
- **Toolchain:** `rustc 1.97.0`

## Reproducible Commands

```bash
cargo bench -p pcb-geom
cargo bench -p oxide-gfx
cargo bloat --release -p oxide-app --crates
cargo kani --package pcb-geom
./scripts/test.sh --keep
```

## Head-to-Head Matrix (To Be Populated)

| Metric | Board | `oxide-eda` (`p50`/`p99`/`p99.9`) | KiCad `10.0.9` | Signex `26.12.1` | Altium Designer `26.12.2` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cold board open | `jetson_12L` ($N \ge 10^5$) | TBD | TBD | TBD | TBD |
| 4K pan/zoom frame time (dGPU) | `jetson_12L` | TBD | TBD | TBD | TBD |
| 4K pan/zoom frame time (iGPU) | `jetson_12L` | TBD | TBD | TBD | TBD |
| Cold full-board DRC | `jetson_12L` | TBD | TBD | TBD | TBD |
| Incremental edit-to-DRC | `jetson_12L` | TBD | TBD | TBD | TBD |
| Dirty-tile copper repour | `jetson_12L` | TBD | TBD | TBD | TBD |
| Headless CI (`oxide-cli`) | 6-layer ref | TBD | TBD | TBD | TBD |

## Measured `oxide-cli` & Gate Baselines (`2026-12-31`, Debug Build)

| Workload | Board | Measured Result | Notes |
| :--- | :--- | :--- | :--- |
| 3D stackup mesh + PNG render (`1280×720`) | `StickHub.kicad_pcb` (`1,113` segs, `278` pads, `87` vias, `5` zones) | **`1,359,412` verts / `796,318` tris** | Filled zone pours + rotated `LQFP-48` leads; `God-file gate: OK` |
| 2D copper-layer PNG render (`1280×720`) | `StickHub.kicad_pcb` (`F.Cu`, `B.Cu`, `all`) | `< 1 s` per view (wall) | `oxide-cli render2d`, analytic capsule/rect SDF + exact zone fill |
| ASME Y14.5 Draftsman SVG export | `StickHub.kicad_pcb` | **`12/12` gates pass** | `87/87` holes, `0` dummy stubs, `16.50 × 40.00 mm` |
| KiCad `10.0.9` 3D raytrace render (`1280×720`) | `StickHub.kicad_pcb` | `1.57–1.98 s` per view | Baseline from `kicad-cli pcb render --quality high` |
| Policy gates | Workspace | **PASS** | `./scripts/check_file_size.sh` (`OK`), `./scripts/check_async_rules.sh` (`PASS`) |
