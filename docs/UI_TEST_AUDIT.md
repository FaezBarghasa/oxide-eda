# UI Screenshot & Frame-Delta Audit (`P0.4`)

**Date:** 2026-12-24 · **Commit Audited:** `2e93c7c6d0b4ac601f93157fd753877dcae10c72`  
**Owner:** QA-INF / FE-UX

---

## 1. Verified SHA-256 Duplicate Groups

All 10 identical-content groups below were verified via `sha256sum` across `.context/real-user-shots/`, `.context/parity-shots/`, and `.context/ui-test-screenshots/`:

| SHA-256 (12-char) | Colliding Files | Likely Root Cause |
| :--- | :--- | :--- |
| `1d60c764b046` | `real-user-shots/18-kicad-pcb-import.png`, `19-kicad-pcb-zoomfit.png` | Zoom-fit chord did not mutate viewport or capture fired before redraw |
| `40efb34ee925` | `real-user-shots/60-recent-file-reopen.png`, `_before_recent.png` (deleted) | Confirmed live anomaly (`docs/archive/PARITY_REPORT_2026-12-22.md` §1.3 F1) — click missed row or panel hidden |
| `4e5d73dfd22b` | `parity-shots/coldstart.png`, `ui-test-screenshots/01-launch.png` | Expected cross-folder copy of identical coldstart frame |
| `55d71973505a` | `real-user-shots/27-rules-wizard.png`, `28-bom-report.png` | `R I` chord did not open BOM report before capture |
| `5a137babf3ef` | `real-user-shots/16-altium-schdoc-editor.png`, `17-sch-erc.png` | `F8` ERC did not produce visible Messages/canvas change before capture |
| `6f895020b323` | `real-user-shots/13-drc-messages.png`, `14-context-menu.png` | Right-click context menu not open when shot 14 fired |
| `7e45f649d3b0` | `parity-shots/find_similar.png`, `parity-shots/pcb.png`, `real-user-shots/09-altium-pcbdoc-editor.png` | `Shift+F` Find Similar dialog did not render over PCB frame |
| `9d3dc6806e6d` | `real-user-shots/58-kicad-jetson-stress-pcb.png`, `59-kicad-jetson-zoomfit.png` | Zoom-fit on Jetson stress board produced zero frame delta (load/render stall or no-op) |
| `a0d63c5be514` | `real-user-shots/29-zoom-in-gesture.png`, `30-zoom-out-gesture.png` | Wheel zoom gestures produced identical frame (capture race or event dropped) |
| `a6e5707ab7da` | `real-user-shots/42-menu-view-open.png`, `44-translucent-display.png`, `45-merge-parallel-chip-after-timeout.png` | View menu stayed open / swallowed `Shift+T` & `R` chords across 3 captures |
| `a98266335c4b` | `real-user-shots/31-pan-gesture.png`, `32-floating-panels.png`, `33-properties-panel-toggled.png` | `F4` / `F11` & pan produced zero frame delta across 3 captures |
| `cc55ca25c48c` | `real-user-shots/46-arrow-nudge-selection.png`, `47-zoom-400.png` | `Ctrl+PageUp` 400% zoom produced zero frame delta |
| `be8e61a3319f` | `parity-shots/projects.png`, `real-user-shots/08-altium-prjpcb-project.png` | Expected cross-folder copy |
| `da490f925b8b` | `parity-shots/view3d.png`, `real-user-shots/10-pcb-3d-view.png` | Expected cross-folder copy |

---

## 2. Brutal Visual Review Findings (2026-12-24)

Direct inspection of `.context/real-user-shots/{01,08,09,10,11,16,18,22}.png` surfaced 7 high-impact defects:

1. **Broken 3D viewport (`10-pcb-3d-view.png`):** Clipped green/orange shard shoved into the upper-right corner on a black void; badge contains debug copy (`3D VIEWPORT MODE (Altium / KiCad Parity)`).
2. **Persistent Vulkan HAL error (`01`–`22`):** Red `ERROR` row in Messages on every frame (`get_physical_device_surface_present_modes: An unknown error has occurred`).
3. **Broken Altium `.SchDoc` render (`08`, `16`):** Unconnected hollow rectangles, stub wires, missing sheet border/title block, unreadable labels.
4. **KiCad footprint offset & layer color collision (`18`, `22`):** `pic_programmer` footprints pile outside board outline; `multichannel_mixer` paints 18+ inner/user layers the same yellow-orange swatch.
5. **Poor default PCB zoom (`09`, `11`):** `LcdKey2V1.PcbDoc` opens at `25%` zoom with ~92% empty grid.
6. **Legacy tab extensions:** Tabs display `.snxsch` / `.snxpcb` for imported `.SchDoc` / `.PcbDoc` files.
7. **Chrome clipping & capture padding:** Left dock clips `Sig`, Messages header clips `level inf`, and `ffmpeg` grabs `1920x1400` leaving wide black bands around the `1400x900` window.

## 3. Structural Fixes Applied

- Updated `scripts/real_user_full_session.py` (`shot()`) to compute `sha256` on every captured frame and emit `FAIL: IDENTICAL FRAME (<digest>)` whenever two consecutive captures match (unless explicitly marked `allow_unchanged=True`).
- Removed scratch PNGs `_before_recent.png` and `_after_recent.png`.
- Renamed misspelled theme screenshots (`cappuchine-theme.png` → `catppuccin-theme.png`, `gtihubdark-theme.png` → `github-dark-theme.png`).
- Next step: build `target/debug/oxide`, fix 3D camera fit / Vulkan HAL warning / KiCad origin offset, and re-run `real_user_full_session.py` under Xvfb `:99` confirming `DUPLICATE_SHOTS == []`.
