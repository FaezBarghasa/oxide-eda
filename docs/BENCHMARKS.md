# BENCHMARKS.md — Delusional Targets & Baselines

> **Status:** Phase 6 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Rule:** No target without a measured baseline. Every number
> below was run on 2026-12-20.
> **Re-measured 2026-12-26** (Phase 1 task 4, post-`oxide-kernel`,
> trunk `405da9b` + Phase-1 fixes): the headline trio is refreshed
> below; the stale pre-kernel numbers (0.122 s startup, 3.5 ms DRC,
> 10 ms import) are retired from README/review text.

## Re-measured headline numbers (2026-12-26)

`scripts/measure_all_benchmarks.py`, release profile, Xvfb :99:

| Benchmark | Oxide | KiCad 10 | Note |
|---|---|---|---|
| GUI startup (window visible) | **0.027 s** | 0.100 s | 3.7× faster |
| GUI startup RSS | **50.1 MB** | 101.1 MB | 2× smaller |
| Altium `.PcbDoc` import | **0.018 s** | 1.150 s | 64× faster; honesty gate passes: 112 footprints, 119 tracks, **4 vias, 4 zones** (non-zero — the "0 vias, 0 zones" era is over) |
| Altium `.SchDoc` import | **0.016 s** | n/a (no CLI importer) | |
| DRC T1 (2-layer) | **0.004 s / 9.5 MB** | 1.704 s / 1671 MB | 427× faster, 176× smaller |
| DRC T2 (4-layer) | **0.006 s / 9.7 MB** | 3.000 s / 1755 MB | |
| DRC T3 (6-layer) | **0.021 s / 10.0 MB** | 2.350 s / 1709 MB | |
| DRC imported-Altium board | **0.010 s / 10.2 MB** | 2.425 s / 1706 MB | |
| CAM export T1 | **0.020 s / 10.2 MB** | — | |
| CAM export imported-Altium | **0.043 s / 10.8 MB** | 0.489 s / 261 MB | |

Full machine-readable results: `benchmark_results.json` (workspace
root, gitignored — regenerate with the script above).

## Baseline Table (2026-12-20 run, retained for drift comparison)

| Benchmark | Command | Baseline (measured) | Delusional target | Theoretical ceiling |
|---|---|---|---|---|
| `is_power_of_two` | `cargo bench -p oxide-skills` | **197 ps** | < 1 ns (already) | 1 cycle (~300 ps @ 3 GHz) — at the wall |
| `3d_frame_orbit` | `cargo bench -p oxide-gfx -- 3d_frame_orbit` | **p50 129 µs** | p99 < 16 ms (60 fps) | GPU submit latency (~50 µs) — 2.6× headroom |
| Altium import | `benchmark_results.json` | **0.018 s** (112 footprints, 2026-12-26) | < 0.01 s | I/O bound — near wall |
| KiCad import | `benchmark_results.json` | **1.150 s** (2026-12-26) | < 0.1 s | 10× — real headroom exists |
| GUI startup | `benchmark_results.json` | **0.027 s** Oxide vs 0.100 s KiCad (2026-12-26) | < 100 ms cold | measurable at this scale |

## Delusional Targets (locked to invariants)

### T1 — `3d_frame_orbit` p99 < 16 ms
- **Baseline:** p50 129 µs, p99 not yet asserted in CI.
- **Invariant:** orbit frames must never drop below 60 fps on the
  spine board (RTX 4060, lavapipe on CI).
- **Proof bar:** `tests/orbit_p99_test.rs` asserts p99 < 16 ms.
- **Honest floor:** if p99 exceeds 16 ms, the bottleneck is the
  GPU submit, not the CPU — prove it with a `perf` trace before
  optimising CPU code.

### T2 — KiCad import 10× (1.0 s → 0.1 s)
- **Baseline:** 1.0 s for `LcdKey2V1.PcbDoc`.
- **Invariant:** output `.kicad_pcb` must be byte-identical to the
  current output (zero regressions).
- **Proof bar:** `cargo test -p oxide-altium-importer` + diff of
  output files.
- **Honest floor:** if the 10× target hits a wall (e.g. the parser
  is O(n²) on a specific construct), record the construct and the
  measured complexity, not a fake win.

### T3 — `is_power_of_two` at the wall
- **Baseline:** 197 ps.
- **Invariant:** branchless — no branch mispredict penalty.
- **Proof bar:** already at ~1 cycle; the only "improvement" is
  removing the function call via `#[inline]`, which the compiler
  already does. **This target is already met.**

## CI Gate Promotion (Phase 6 deliverable)

The `3d_frame_orbit` p99 target should be promoted from a comment
to a CI gate. Currently `tests/orbit_p99_test.rs` exists but is not
wired into CI. **Pending** — wire it in Phase 6 follow-up.
