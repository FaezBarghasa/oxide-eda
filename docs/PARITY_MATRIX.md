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
