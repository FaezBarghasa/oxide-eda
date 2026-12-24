# Oxide EDA — Roofline Proofs & Verified Fallbacks (Phase 5)

Documents the explicit fallback mechanisms built into `oxide-eda` when physical hardware or degenerate geometry limits prevent hitting theoretical ceilings.

| Subsystem | Theoretical Ceiling | Fallback Mechanism | Status |
| :--- | :--- | :--- | :--- |
| **4K translucent 16-layer rendering (iGPU)** | 240 Hz (`4.16 ms`) | `16×16` compute tile-binning + RGBA16F static-layer offscreen cache (`oxide-gfx/src/gpu_driven/`) | Implemented; hardware counter trace (`renderdoc`/`Nsight`) pending |
| **Degenerate `10^4`-cutout copper pour tile** | `< 2.0 ms` exact integer clip | Two-stage pipeline in `oxide-router/src/copper_pour/tiled_pour.rs` (`DEGENERATE_TILE_OBSTACLES = 512`): fast preview during drag, exact commit on release | Implemented; `perf stat` IPC profile pending |
| **Dense `0.35 mm` BGA push-and-shove** | `< 4.0 ms` / cursor step | Cap live push cascade depth to `k = 3` rings during drag; relax on mouse-pause | Designed in Phase 2; benchmark trace pending |
| **Proprietary undocumented AD26 sub-streams** | 100% native `.PcbDoc` parse | `CoverageLedger` (`oxide-altium-importer/src/verification.rs`) emits spatially pinned `FidelityWarning` entries (`anchor_nm`) with zero silent drops | Implemented |
