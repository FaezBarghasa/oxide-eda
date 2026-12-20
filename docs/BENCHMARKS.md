# BENCHMARKS.md — Delusional Targets & Baselines

> **Status:** Phase 6 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Rule:** No target without a measured baseline. Every number
> below was run on 2026-12-20.

## Baseline Table

| Benchmark | Command | Baseline (measured) | Delusional target | Theoretical ceiling |
|---|---|---|---|---|
| `is_power_of_two` | `cargo bench -p oxide-skills` | **197 ps** | < 1 ns (already) | 1 cycle (~300 ps @ 3 GHz) — at the wall |
| `3d_frame_orbit` | `cargo bench -p oxide-gfx -- 3d_frame_orbit` | **p50 129 µs** | p99 < 16 ms (60 fps) | GPU submit latency (~50 µs) — 2.6× headroom |
| Altium import | `benchmark_results.json` | **0.015 s** (112 footprints) | < 0.01 s | I/O bound — near wall |
| KiCad import | `benchmark_results.json` | **1.0 s** | < 0.1 s | 10× — real headroom exists |
| GUI startup | `benchmark_results.json` | 0.0 s (both) | — | Not measurable at this scale |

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
