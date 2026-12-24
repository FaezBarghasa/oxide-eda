# Honest Wall & Known-Limit Ledger (`IMPOSSIBLE.md`)

Every uncrossed physical, algorithmic, or environment wall is logged here verbatim with its exact failing observation, root cause, and mitigation — never hidden behind weakened tests.

---

## Active Logged Walls

### W-01: Focusless Xvfb Window Manager Drops `xdotool key` Events
- **Observed:** `2026-12-24` during headless 3D verification capture (`task-874`).
- **Symptom:** `XGetInputFocus returned the focused window of 1. This is likely a bug in the X server.` — `xdotool key --window <wid> 3` does not trigger keyboard mode switching on bare Xvfb `:99` without a window manager.
- **Status:** Open (Environment).
- **Mitigation:** Run Xvfb with a lightweight WM (e.g., `openbox`) or add a direct CLI flag (`oxide --view 3d <file>`) for deterministic headless 3D regression captures.

### W-02: `LcdKey2V1.PcbDoc` Opens at `25%` Zoom After Pad Transform Fix
- **Observed:** `2026-12-24` in `.context/verify/pcb_3d_real.png`.
- **Symptom:** Converting `parse_binary_pad_parts` world coordinates to footprint-local centered the board horizontally (`X:90.17 Y:-97.64` vs. prior `X:323.81 Y:696.00`), but the board still sits near the bottom edge at `25%` zoom.
- **Root Cause:** Likely an outlier coordinate near `(0, 0)` in `board.outline` / zones / segments imported from `LcdKey2V1.PcbDoc` stretching the fit bounding box.
- **Status:** Open (Data/Importer).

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
