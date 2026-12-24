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
