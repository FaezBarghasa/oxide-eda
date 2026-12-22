# Panel gap table — AD26 Panels menu vs Oxide `ALL_PANELS` (S0.2)

Oxide ships 34 panel kinds (`panels/mod.rs`); the View ▸ Panels submenu lists
them all with Altium names (Phase 5.2). AD26's Panels-button menu
(`working-with-panels.md`) vs Oxide:

## Matched (Oxide has the surface)

| AD panel | Oxide PanelKind |
|---|---|
| Projects | `Projects` |
| Navigator | `Navigator` |
| Components | `Components` |
| Libraries (Sch/Footprint) | `SchLibrary`, `FootprintLibrary`, `Library` |
| Properties | `Properties` |
| SCH List | `SchList` |
| SCH Filter | `SchFilter` |
| Selection Filter | `Filter` |
| Messages | `Messages` |
| Layer Stack Manager | `LayerStack` |
| Rules / Constraints editor | Rules wizard (`D R`) + `NetClasses` |
| DRC report / violations | `Drc`, `Erc` |
| Variants | `Variants` |
| ActiveBOM | `BomStudio` (+ `active_bom_panel.rs`) |
| QuickNav | `QuickNav` |
| To-Do | `Todo` |
| Harness | `Harness` |
| Simulation dashboard | `SimulationDashboard` + `Waveform` |
| OutJob | `OutputJobs` |
| Status-bar Panels button | status bar (`oxide-widgets/status_bar.rs`) |

## Oxide-only (bonuses — never blockers)

`Copilot`, `AiDiff`, `Telecom`, `McuConsole` (QEMU firmware-in-the-loop),
`Repl`, `Wiki`, `Favorites`, `Snippets`, `ViewConfig`, `History` (git),
`Signal` (Signal AI hub).

## Gaps → implemented in this plan

| Missing panel | AD doc | Slice | Status |
|---|---|---|---|
| **PCB** (13-mode primitives hub) | `pcb/pcb-panel.md` | **S2** | ✅ `PanelKind::Pcb` + all 13 mode entries; object-bearing modes render real rows (Nets/Components/Polygons/HoleSize/3DModels/StructureClasses/LayerStackRegions/From-To/SplitPlane/DiffPair); xSignals/Unions/PadViaTemplates render honest empty states naming their slice (ADR-0006) |
| **PCB 3D** | `pcb/3d-view.md` | S4.5/S6 | ⚠️ 3D viewport exists (Ctrl+Alt+3); PCB-3D panel = follow-up |
| **From-To editor** | `sch-pcb/` | S2.2 | ✅ From-To mode derives pad-to-pad pairs per net from the board |
| **xSignals** | `high-speed-design/xsignals.md` | S4.9 | ⚠️ expressions exist; wizard + panel mode = follow-up (empty state names it) |
| **Signal Integrity** | `high-speed-design/` | S4.9 | ⚠️ `Signal` hub panel shows S-param sweeps; terminations/sweeps/eye = follow-up |
| **Power Diameter** | `analyzing-pcb/` | S4.9 | ⚠️ `oxide-rf/src/pdn.rs` PDN impedance exists; panel surface = follow-up |
| **Undo List** | toolbar undo dropdown | **S3** | ✅ `PanelKind::UndoList` — named steps from `PcbEngine::history_names()`, click = undo-to-here, footer undo/redo |
| **MultiBoard** | `multi-board-design/` | **S4.7** | ✅ `PanelKind::MultiBoard` — "Link open boards" builds the P18 manifest; boards/links/propagation/probe rows |
| **Testpoints** | `adding-testpoints.md` | **S4.8** | ✅ `PanelKind::TestpointManager` — Connect/Thru pad rows, click → select + focus |

## Display modes (S7)

- **Docked** ✅ (Altium dock preset, Phase 5.1).
- **Popup** — AD: pinned panel becomes a border button that *slides out on
  hover*. Oxide pin/undock exists (Phase 1.5); hover-slide behavior → S7 verify.
- **Floating** ✅ (F4); AD floats become transparent near cursor → S7 verify.
- **Tabbed grouping** ✅; **fractal grouping** (panels inside panels) → ADR if
  missing (S7).
- **Panel arrangement save/load** ✅ (`dock/state.rs` saved-layout replay test).
