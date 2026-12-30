# Honest Wall & Known-Limit Ledger (`IMPOSSIBLE.md`)

Every uncrossed physical, algorithmic, or environment wall is logged here verbatim with its exact failing observation, root cause, and mitigation — never hidden behind weakened tests.

---

## Active Logged Walls

### W-01: Focusless Xvfb Window Manager Drops `xdotool key` Events — **RESOLVED (`--view-3d`)**
- **Observed:** `2026-12-24` during headless 3D verification capture (`task-874`).
- **Resolution:** Added `--view-3d` CLI flag (`app/bootstrap/new.rs` + `PcbCanvas::start_in_3d`) so headless captures open directly in 3D without relying on WM keyboard focus. Visually verified in `.context/verify/pcb_3d_real_final.png` (full FR4 3D slab, IC packages, and pad centered).

### W-02: `LcdKey2V1.PcbDoc` Opens at `25%` Zoom — **RESOLVED**
- **Observed:** `2026-12-24` in `.context/verify/pcb_3d_real.png`.
- **Root Cause:** Misaligned `i32` binary pad slices (`part[22..30]`) in `parse_binary_pad_parts` produced `pads_world` bounds of `(-5237.31, -5439.84)` to `(5346.78, 5329.09)` mm (±5.4 m).
- **Resolution:** Validated binary pad coordinates to `(0.0..=500.0)` mm in `crates/oxide-altium-importer/src/pcb_importer.rs`, converted to footprint-local coordinates, and added regression test in `real_corpus_test.rs`. Visually verified in `.context/verify/pcb_2d_verified.png` (`150%` zoom, board cleanly framed).

### W-03: `reference/kicad-source-mirror/demos/pic_programmer/pic_programmer.kicad_pcb` Fixture Pad Offsets
- **Observed:** `2026-12-24` inspecting local quarantined reference demo file.
- **Symptom:** `(footprint ... (at 110.49 78.867) (pad "1" ... (at -220.98 -157.734)))` — every pad is stored at `-2 * fp.position` inside the source file itself, causing pads to render outside the board outline.
- **Status:** External Fixture Defect (not an `oxide-sexpr-importer` bug).

### W-04: `surrealdb` Dependency Version & License Gate
- **Observed:** `2026-12-24` in `Cargo.toml:221`.
- **Symptom:** Workspace currently pins `surrealdb = { version = "3.2.4", features = ["kv-mem"] }` (used only by `oxide-library-server`). `v3.3.5` lacks SPDX `license` fields in subcrates causing `cargo deny check licenses` to fail; `v4.1.x` (`kv-surrealkv`) upgrade is planned under `S0.4`/`S4.2`.
- **Status:** Open (`S0.4` / `S4.2`).

### W-05: Grandfathered God-Files Pending Decomposition
- `crates/oxide-app/src/active_bar/dropdown.rs` (`1,805` lines)
- `crates/oxide-app/src/app/bootstrap/subscription.rs` (`1,560` lines)
- `crates/oxide-app/src/app/command/bridge.rs` (`748` lines)
- **Target:** Split below `600` LOC/file in Phases 1–3 (`S1.2`, `S2.3`, `S3.2`).

### W-06: Scalar `Bvh4` vs `FlatBvh` 2D Speedup Target (`>= 2.5×`) — **NOT REACHED (MEASURED `0.91×`)**
- **Observed:** `2026-12-30` running `cargo test --release -p pcb-geom --test bvh4_bench_oracle -- --nocapture` (`N=2048, Q=500`).
- **Measured Result:** `bvh4=0.20 µs/q` vs `flat_bvh=0.19 µs/q` (`ratio=0.91×`, `0` false negatives).
- **Root Cause:** Existing 32-byte `FlatBvh` (`i32` µm bounds) already fits cleanly in L1/L2 cache; scalar 4-lane loop in `pcb_geom::bvh4::Bvh4` does not outperform it for 2D queries at `N=2048`.
- **Resolution:** Retain `FlatBvh` for 2D copper queries; reserve `Bvh4` for 3D AABB/CSG queries where `FlatBvh` lacks Z bounds.

### W-07: `rustfmt` `ignore = ["vendor"]` Unsupported on Stable `rustc 1.100.0`
- **Observed:** `2026-12-30` running `cargo fmt --check` with `rustfmt.toml` containing `ignore = ["vendor"]`.
- **Symptom:** `Warning: can't set ignore = ..., unstable features are only available in nightly channel.` Unscoped `cargo fmt --check` flags upstream formatting in `vendor/sculta-lang/src/pipeline.rs:9597`.
- **Mitigation:** Removed `rustfmt.toml`; run `cargo fmt -p <crate> -- --check` against `oxide-eda` crates instead of unscoped root checks.
