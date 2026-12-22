# INV-ALTIUM — Exhaustive Inventory of Altium Designer (AD26 / "Altium X2")

**Subject:** Altium Designer 26.x. Binary evidence: `X2.EXE` (main application, 41,568,136 bytes, PE32+ machine `0x8664`, opt magic `0x20b`) and `AltiumMS.exe` (shell/service, 11,044,240 bytes), plus 15 engine DLLs — all from the AD26 install tree (`AD26/`, sizes from `AD26/` listing; PE facts from `ghidra-out/pe_header.json`, `ghidra-out/pe_sectors.json`).
**Method:** Ghidra 12.2 headless decompile of 17 AD26 binaries → `evidence/ad26_batch/`; text-resource parse of `AD26/System/*.rcs` UI resources → `data/altium_ui_catalog.json` via `tools/gen_ui_catalog.py`; official altium.com documentation mirror (423 markdown pages, 21 top-level sections) → `reference-docs/altium-designer/`; 6,817 scraped UI screenshots → `reference-pics/`; existing analyses `docs/UX_REFERENCE_ALTIUM.md`, `docs/altium-port-plan.md`, `reference/PLAN.md`, `reference/REVIEW.md`.
**Date:** 2026-12-16.
**Convention:** every claim cites its evidence file. Paths are relative to `reference/altium_linux/` unless prefixed (`../reference-docs/…`, `docs/…`, `AD26/…`).

---

## 1. Project & document management

| Tool / function / feature | Evidence |
|---|---|
| `WorkspaceManager:*` namespace — 486 commands: `OpenObject` (87 entries), `DocumentOptions` (55), `Compare` (29), `InsertObject` (29), `SaveObject` (25), `Configure` (23), `Print` (22), `GenerateReport` (20), `ClipboardAction` (14), `ProjectSpecificProcess` (16) | `data/altium_ui_catalog.json` (`WorkspaceManager.rcs`, 526 entries) |
| Doc Releaser (release process) | `Altium.Designer.SystemDesignerDrawing`-adjacent `DocumentReleaser.rcs` (3 entries); docs `preparing-for-manufacture/design-release/` (workspace, publishing-destinations, local) (`../reference-docs/…`) |
| Variant manager | `Altium.VariantManager.rcs` (3 entries); 51 `Variant*` screenshots (`reference-pics/`) |
| Multi-board assembly documents | `MultiBoardAssembly.rcs` (42 entries); docs `multi-board-design/` (logical-system, physical-assembly, mates, manufacturing-drawing, 11 files) |
| Harness design: wiring diagrams, template documents, manufacturing drawings, layout drawings, validation, workspace components | docs `harness-design/` (6 files); 216 `Harness_*` + 42 `Harness_WD` + 25 `Harness_LD` + 20 `Harness_MD` screenshots (`reference-pics/`) |
| System Designer drawing docs | `Altium.Designer.SystemDesignerDrawing.rcs` (64 entries); `SystemDesigner` namespace (53 commands) |
| Workspace-connected projects: content cart, lifecycle definitions, naming schemes, access permissions, item browsing/creating/editing | docs `connected-workspace/` (13 files) |
| Interactive process workflows: project creation, design reviews, part requests, publishing to PLM | docs `interactive-process-workflows/` (4 files) |
| Installation & licensing management (installing, licensing, extending, Agile variants, system requirements) | docs `installation-management/` (10 files) |
| Git + SVN + Storage Manager version-control integration | docs `using-external-version-control/` (git, svn, storage-manager-panel); `VersionControl.rcs` below |
| Project options dialog (per-project settings) | 24 `Dlg_ProjectOptions_*` screenshots (`reference-pics/`) |
| Workspace item folders, component folders, global operation permissions | docs `connected-workspace/` (organizing, component-folders-items, setting-global-operation-permissions) |

## 2. Schematic capture

| Tool / function / feature | Evidence |
|---|---|
| `Sch:*` namespace — 524 commands + `@PLSCH:*` interactive launchers (44+5 entries); families: `PlaceIEEESymbol` (35), `Zoom` (32), `FilterSelect` (32), `PolylineArrowsAttributes` (21), `AlignObjects` (20), `DownHierarchy` (14), `PlacePowerPort` (14) | `data/altium_ui_catalog.json` (`advsch.rcs` = 684 entries) |
| `Sch_Obj-*` object set in screenshots: Arc, Bezier, Blanket (edit/place), Bus (bus entries, vertices, guided wiring) | `reference-pics/Sch_Obj-*.webp` (51 `Sch_Obj` files) |
| Multi-sheet hierarchical design; down/up hierarchy navigation | docs `schematic/multi-sheet-hierarchical-designs.md`; `Sch:DownHierarchy` (14 entries) |
| Annotation: annotate design components, board-level annotation, sheet numbering, auto sheet numbering | docs `schematic/annotating-design-components.md`, `board-level-annotation.md`, `numbering-sheets.md`; `Annotate*` image family (`reference-pics/`) |
| Design reuse: Snippets, Reuse blocks, workspace-managed schematic sheets, Device sheets | docs `schematic/design-reuse/` (5 files); 36 `Pnl_DesignReuse` screenshots |
| Multi-channel design; buses & signal harnesses | docs `schematic/creating-multi-channel-design.md`, `buses-signal-harnesses.md`; 2-channel example image (`reference-pics/2ChannelExample*`) |
| Directives, parameters, text objects, drawing objects | docs `schematic/directives.md`, `parameters.md`, `text-objects.md`, `drawing-objects.md` |
| Part requests; design refactoring | docs `schematic/part-requests.md`, `design-refactoring.md` |
| Differential pairs defined in schematic | docs `schematic/defining-differential-pairs.md`; 52 `Diff*` screenshots |
| Query functions (membership checks, object-type checks, fields) | docs `schematic/query-functions/`, `pcb/query-functions/` |
| Item Manager (search/place components) | docs `schematic/item-manager.md`; `Item_Manager_*` AD17 images (`reference-pics/`) |
| Search & acquire components | docs `schematic/searching-placing-components.md`; 24 `searching_acquiring*` images |
| Design validation (ERC) | docs `schematic/design-validation.md`; Messages panel (`docs/UX_REFERENCE_ALTIUM.md`) |
| Object Inspector panel (F11, toggle, PCB + PCB-lib variants) | `InteractiveProperties:DisplayInteractivePropertiesPanel` — 14 entries, shortcut F11 (`data/altium_ui_catalog.json`, `AdvPcb.rcs`) |

## 3. Libraries & components

| Tool / function / feature | Evidence |
|---|---|
| Integrated libraries: `IntegratedLibrary` namespace, `PlaceLibraryComponent` (21 entries); `.IntLib` files | `data/altium_ui_catalog.json`; `docs/altium-port-plan.md` §2.2 (importer reads `.intlib`) |
| Unified Component system | `UnifiedComponent.rcs` (31 entries) |
| Make-lib workflow | `Makelib.rcs` (1 entry) |
| Manufacturer Part Search / component search | `Altium.Edp.PartSearch.rcs`, `Altium.Edp.ComponentSearch.rcs` (1 entry each); 23 `Pnl_MPS` + 19 `Pnl_ManufacturerPartSearch` screenshots (`reference-pics/`) |
| Library Importer incl. Advanced Mode (column filter, config export/import, component-type change) | 36 `LibraryImporter_*` screenshots, e.g. `LibraryImporter_AdvancedMode_AD22_5.webp` |
| OrCAD Component Information System (CIS) interop | 7 `Orcad_CIS*/OrCAD_CIS*` screenshots (`Orcad_CIS_AD19`, `Orcad_CIS2..4_AD181`); docs `design-tools-interfacing/orcad-cis-import.md`; 9 `CIS*` keyword hits (`reference-pics/`) |
| OrCAD designs/libraries migration wizard | 6 `DatabaseMigration_ImportWizard_*` screenshots incl. `…ORCADDesignsLibraries_AD19` and NEXUS2 variants |
| Database libraries (DB link files, table modification, 32/64-bit same-machine use, migration tools) | docs `components-libraries/database-libraries/` (6 files) |
| SiliconExpert / Z2Data / Octopart-style part data pull; supply-chain data sync (workspace + DB + file-based) | docs `components-libraries/pulling-siliconexpert-part-data.md`, `pulling-z2data-part-data.md`, `supply-chain-database-workspace-data-synchronization.md`, `linking-supply-chain-data-database-file-based.md` |
| Footprint creation, PCB footprints in libraries, pad/via template libraries | docs `components-libraries/creating-pcb-footprint.md`, `file-based-libraries/pcb.md`, `pad-via-templates-libraries.md`; `AD26/System/AdvPcb3DPrint.OUT` |
| Component types, generic components, jumper components, batch component editing, single-component editing, workspace component validation | docs `components-libraries/` (component-types, generic-components, working-with-jumper-components, batch-component-editing, single-component-editing, workspace-component-validation) |
| Component pin mapper (FPGA pin mapping) | `FPGA.PinMapper.rcs` (1 entry); 11 `PinMap*` screenshots (`365_PinMapOption`, `PinMapper-*`, `Dlg_SimModel_PinMapping_AD24_0`) |
| Altium 3D model library (icon assets) | `AD26/System/altium-3d-library-32x32.png`, `altium-3d-model-32x32/48x48.png`; `Altium.MaterialLibrary.rcs` (1 entry) |
| Component sync surfaces (CmpSync / PartSync) — newest-tag families | 10 `CmpSync` + 6 `PartSync` AD25/AD26 screenshots (`reference-pics/`) |
| Component Templates | 26 `ComponentTemplates*` screenshots (`reference-pics/`) |

## 4. PCB layout & routing

| Tool / function / feature | Evidence |
|---|---|
| `PCB:*` namespace — 896 commands (largest namespace); families: `Zoom` (41), `Select` (40), `RunQuery` (34), `SnapGridXY` (28), `MoveObject` (26), `Autoroute` (25), `PlaceDimension` (20), `ResetCamera` (19), `PlaceRoom` (18), `SnappingOptions` (17), `MoveCursor` (16), `SetCamera` (14), `SnapGrid` (14), `ChangeObject` (18), `ChangeSubstrate` | `data/altium_ui_catalog.json` (`AdvPcb.rcs` = 962 entries; BEHAVIOR_SPEC quotes 959 — JSON is authoritative) |
| Interactive routing (incl. `ActiveBar_InteractiveRouting2` capture) | docs `pcb/routing/interactive.md`; `reference-pics/ActiveBar_InteractiveRouting2.webp` (215×55 floating routing-mode bar) |
| ActiveRoute (constraint-driven push-and-shove routing) | docs `pcb/routing/activeroute.md`; `ActiveBar_*` screenshots (18 files, incl. `ActiveBar_PCBSCH`, `ActiveBar_PCB_SelectionMenu_AD22`, `ActiveBar_PlacePowerPortGND_AD23_2`) |
| Situs topological autorouter | docs `pcb/routing/situs-topological-autorouter.md`; `PCB:Autoroute` (25 entries); `RouterEntry.dll` = 37,780 decompiled functions (`evidence/ad26_batch/RouterEntry/`) |
| 3D constraint-driven routing engine | `c3d_routing.dll` = 157,617 functions — largest binary in the evidence set (`evidence/ad26_batch/c3d_routing/`, `BEHAVIOR_SPEC.md`) |
| Interactive geometry entry (place/edit loop) | `IntGeometryEntry.dll` = 2,289 functions (`evidence/ad26_batch/IntGeometryEntry/`, `BEHAVIOR_SPEC.md`) |
| Length tuning / serpentine tuning | docs `pcb/high-speed-design/length-tuning.md`; 72 `Length*` keyword hits; `LengthTuning` AD26 family (3 files) (`reference-pics/`) |
| Differential-pair routing (interactively) | docs `pcb/high-speed-design/interactively-routing-differential-pairs.md`; 52 `Diff*` screenshots |
| Controlled-impedance routing; stackup; controlled-depth & back-drilling | docs `pcb/high-speed-design/interactively-routing-controlled-impedance.md`, `configuring-stackup-controlled-depth-drilling-back-drilling.md`; `Backdrill*` image families |
| Fanout | docs `pcb/design-rule-types/routing.md` (fanout control rule); 3 `Fanout*` screenshots (`Fanout-Ex1`, `Rule-FanoutControl-CM/DR`) |
| Layer Stack Manager | `Altium.LayerStackManager.rcs` (24 entries); `LSM` image family (28 files); panel `Layer Stack` (`docs/UX_REFERENCE_ALTIUM.md` §2.2) |
| Copper pour (arc-aware) + GPU pour | `ArcPour.dll` (1,132 fn) / `GPUPourLib.dll` (11,105 fn) (`evidence/ad26_batch/`); `AdvPolygonPour` AD25/26-only image family; docs `pcb/defining-polygons-copper-regions.md`, `signal-layer-polygons.md` |
| Polygon clipping (pours, keepouts) | `docs/altium-port-plan.md` §2.3 (PolygonClipper.dll); `PCTF.dll` tessellation (258 fn, `evidence/ad26_batch/PCTF/`) |
| Rooms & regions (placement scoping) | docs `pcb/rooms.md`; `PCB:PlaceRoom` (18 entries) |
| Cursor snap system | docs `pcb/cursor-snap-system.md`; `PCB:SnapGrid*`/`SnappingOptions`/`SnapGridXY` (59 entries combined); `3DMID_ActiveBar_Icn_Snapping_AD24_6` screenshot |
| Board planner | `altium_linux/IMPLEMENTATION_PLAN.md` §6 ("canvas rendering (nets, layer tabs, board planner)") — thin evidence otherwise |
| 3D view / 3D bodies / 3D MID | docs `pcb/3d-view.md`, `pcb/3d-bodies/` (extruded/spherical/cylindrical); `A3dEntry.dll` (43,150 fn) + `OCC_A3dEntry.dll` (43,802 fn) (`evidence/ad26_batch/`); 14 `3DMID_*` screenshots incl. `3DMID_DRC1..3_AD26_1`; `Pcb3d.rcs` (33 entries); `3dBodyObjects_3dView.webp` (487×462 3D viewport) |
| Rigid-flex design (coverlay, flex regions, bending lines, substacks, standard+advanced) | docs `pcb/rigid-flex-design/` (10 files); 16 `Rigid.?Flex|Stiffener|Flex` screenshots |
| Embedded components; unions; object-specific keepouts; removing unused pads + teardrops | docs `pcb/embedded-components.md`, `unions.md`, `object-specific-keepouts.md`, `removing-unused-pads-adding-teardrops.md`; 5 `Teardrop/Sliver` screenshots |
| Wire bonding (bond wires, ball bonding) — AD26 surface | docs `pcb/wire-bonding.md`; 34 `Wirebond/WIR/Bond` screenshots incl. `Dlg_PCBRulesAndConstraintsEditor_WireBonding_AD26_4`, `Pnl_ViewConfiguration_WireBonding_AD26_4`, `Pnl_Properties_BondWire_Type_Ball_AD26_2`, 15 `WB` AD26 files |
| Board Insight System / Board Health Check (HCM) | docs `pcb/board-insight-system.md`; 23 `Pnl_Properties_Board_HCM_*` screenshots (`…RunCheck_AD24_2`, `…OutOfDate_AD22_6`) |
| Placement techniques (simple + advanced tools); arrange components | docs `pcb/placing-components/` (3 files); `ArrangeComponents.rcs` (2 entries); `PCB:AlignComponents` (58 entries); `AutoPlacer` namespace (2) |
| Finalizing the board; understanding connectivity; pad/via templates | docs `pcb/finalizing-the-board.md`, `understanding-connectivity.md`, `pad-via-templates.md` |
| Split-plane editing | 9 `Split.?Plane` screenshots (`reference-pics/`) |
| Gloss / push-and-shove | 34 `Gloss|Push|Shove` screenshots (`reference-pics/`) |

## 5. Constraints & rules

| Tool / function / feature | Evidence |
|---|---|
| Constraints Manager (two surfaces: standalone + in-editor) | `Altium.ConstraintsManager.rcs` (24) + `ConstraintsManager.rcs` (23); 26 `ConstaintManager` screenshots (`reference-pics/`); `docs/sch-pcb/constraint-manager.md` |
| Design Rules editor | `EditConstraints.rcs` (8); 520 `Rule*` keyword hits (`reference-pics/`); `DesignRules` AD25/26-only family (10) |
| Design rule *types* (10 documented categories): plane, placement, testpoint, electrical, manufacturing, mask, high-speed, smt, routing, signal-integrity | docs `pcb/design-rule-types/` (10 files) |
| Design Rule Check (setup, running, interrogating/resolving violations) | docs `pcb/drc/` (2 files); 41 `DRC` keyword hits; `DRC` AD26 family (10) |
| Query language for rule scopes & selection | docs `pcb/query-functions/` (7 files: membership, layer, object-type checks, parameters, fields, attribute checks); `PCB:RunQuery` (34 entries); 37 `Query` hits |
| Rule-scoped fanout control | `Rule-FanoutControl-CM.webp`, `Rule-FanoutControl-DR.webp` (`reference-pics/`) |
| Wire-bonding rule | `Rule-WireBonding-CM.webp`; `Dlg_PCBRulesAndConstraintsEditor_WireBonding_AD26_4.webp` |
| Net classes | docs `sch-pcb/classes.md`; `Net Classes` panel (`docs/UX_REFERENCE_ALTIUM.md` §2.2); 60 `Class` hits |
| Solder mask sliver rule | `SolderMaskSliverRule-CM/DR`, `…Tutorial_CM_SolderMaskSliver_Edit_AD25_2` (`reference-pics/`) |
| High-speed constraint surfaces: xSignals (creating, rule support, pin-package delay, managing), topology | docs `pcb/high-speed-design/xsignals/` (5 files); 44 `HighSpeed|Matched|Phase|Skew|Jitter|Crosstalk|Topology|xSignal` hits |

## 6. Simulation & analysis

| Tool / function / feature | Evidence |
|---|---|
| Simulation support commands | `SimSupport.rcs` (15 entries); `ADVSIM` namespace (12), `SIM` (3); `Pnl_SimulationDashboard` (29 screenshots), `Sim_ExGuide` (52), 24 `Simulation_SDF` |
| SPICE simulation (models, netlist, configuring/running, results, troubleshooting, generic components) | docs `circuit-simulation/` (8 files) |
| Signal Integrity: SI Analyzer (Altium) + SI Analyzer (Keysight) | docs `analyzing-pcb/si-analysis/` (6 files); 35 `SI_Dlg`-style screenshots; `SiSupport.rcs` (2); `HsEdit.rcs` (1, `HSEdit` ns 2) |
| Power Integrity: PI analysis, PDN Analyzer (CST), Power Analyzer (Keysight), Ansys CoDesigner | docs `analyzing-pcb/pi-analysis/` (6 files); 88 `PDNanalyzer_*` screenshots; `Pnl_Properties_Board_HCM` adjacent PI icons; 94 `PDN/PI_` hits |
| Sim-model pin mapping | `Dlg_SimModel_PinMapping_AD24_0.webp` (`reference-pics/`) |
| 3D engine entry points (3D body rendering, MID) | `A3dEntry.dll` 43,150 fn; `OCC_A3dEntry.dll` 43,802 fn (`evidence/ad26_batch/`); `Pcb3d.rcs` (33) |
| Waveform / S-parameters / Thermal result viewers (panels) | `docs/UX_REFERENCE_ALTIUM.md` §2.2 panel table (Waveform, S-Parameters, Thermal) |
| FPGA pin mapper | `FPGA.PinMapper.rcs` (1); `docs/sch-pcb/fpga-pin-mapper.md` |

## 7. Manufacturing outputs

| Tool / function / feature | Evidence |
|---|---|
| CAMTASTIC (CAM/DFM editor) — 256 commands incl. `CAMTASTIC:SnapGrid` (18) | `data/altium_ui_catalog.json` (`CAMTASTIC.rcs` = 274 entries) |
| Output Jobs (job editor + per-output types) | docs `preparing-for-manufacture/output-jobs/` (10 files: fabrication-data, assembly-data, printed-data, reports, validation-reports, bom-report-manager, 3d-pcb-video, pdf3d-file, postprocess-outputs); 63 `Job` hits; `Output-job-editor` shortcut docs (`shortcut-keys/output-job-editor.md`) |
| Gerber outputs + viewer | docs `cam/imports-exports.md`; 18 `Gerber` screenshots |
| ODB (ODB++ ) outputs | 10 `ODB*` screenshots |
| NC Drill editor & drill outputs | docs `cam/nc-editor.md`; 47 `Drill` hits; NC Drill panel (`docs/UX_REFERENCE_ALTIUM.md`) |
| Pick & Place / placement outputs | 31 `Pick` hits; `docs/altium-port-plan.md` (P&P exporter planned) |
| Assembly drawings & Draftsman | docs `draftsman/` (11 files: views, tables, dimensioning-tolerances, board-assembly, board-fabrication, drawing-annotation); 188 `Draftsman*` + 48 `DwaCWS` screenshots; 90 `Draftsman_Pnl` two-token family |
| PDF output engine | `Pdf2PdfAPI.dll` = 29,935 decompiled functions (`evidence/ad26_batch/Pdf2PdfAPI/`, `BEHAVIOR_SPEC.md` "Not yet ported" table) |
| 3D PCB video output | docs `output-jobs/3d-pcb-video.md`; `AD26/System/AdvPcb3DVideo.OUT`, `AdvPcb3DPrint.OUT` |
| Panelization | docs `cam/panelization.md`; `3DBody_Extrudedpnl` image |
| Apertures, layer management, imported-data verification, document analyzing, additional tools (CAM) | docs `cam/apertures.md`, `managing-layers.md`, `imported-data-verification.md`, `document-analyzing.md`, `additional-tools.md` |
| Reverse-engineering PCBs (CAM) | docs `cam/reverse-engineering-pcbs.md` |
| Single-click ordering with Altimade | docs `single-click-ordering-with-altimade.md`; 31 `Altimade*` screenshots |
| Validation reports / BOM report manager / reports | docs `output-jobs/validation-reports.md`, `bom-report-manager.md`, `reports.md` |
| Printed data (postplot) outputs | docs `output-jobs/printed-data.md` |

## 8. Scripting & automation

| Tool / function / feature | Evidence |
|---|---|
| Script editor | `EditScript.rcs` (17 entries); `EditScript` namespace (11) |
| DelphiScript (keywords, statements/operators, forms/components, functions, support, Delphi differences) | docs `scripting/delphiscript/` (6 files) |
| VBScript (statements, form components, subroutines/functions, support) | docs `scripting/vbscript/` (4 files) |
| Script lifecycle: creating/storing, debugging, running, examples reference, script-example-analysis, script-editing-tools | docs `scripting/` (writing-scripts, debugging-scripts, running-scripts, examples-reference, script-editing-tools) |
| Instrument controls; graphical components; altium-standard-controls; component-categories | docs `scripting/instrument-controls.md`, `graphical-components.md`, `altium-standard-controls.md`, `component-categories.md` |
| Macro namespace | `Macro` commands (6 entries) (`data/altium_ui_catalog.json`) |
| Process-launcher entries (`PL …` objects) — interactive commands like Object Inspector F11 | `BEHAVIOR_SPEC.md` "UI resources" section; `AdvPcb.rcs` `object: "PL PLPcb:PcbObjectInspector"` entries |
| **Catalog counts (measured):** 3,017 command entries, 1,202 unique command names, 34 `.rcs` files with commands (40 `.rcs` files exist in `AD26/System/`, 6 parse to zero entries) | `data/altium_ui_catalog.json`; `altium_linux/README.md`; `PARITY.md` (`count()==3017`, `unique_count()==1202`) |
| Top command families by entry count: `WorkspaceManager:OpenObject` 87, `VersionControl:VersionControl` 73, `Client:CustomizeResources` 70, `PCB:AlignComponents` 58, `WorkspaceManager:DocumentOptions` 55, `PCB:Zoom` 41, `PCB:Select` 40, `Sch:PlaceIEEESymbol` 35, `PCB:RunQuery` 34, `Client:SetupPreferences` 33 | `data/altium_ui_catalog.json` (computed) |
| Top `.rcs` sources: AdvPcb 962, advsch 684, WorkspaceManager 526, CAMTASTIC 274, TextEdit 115, dxp 91, SystemDesignerDrawing 64, VersionControl 48, MultiBoardAssembly 42, Pcb3d 33, UnifiedComponent 31 | `data/altium_ui_catalog.json` (computed) |
| Shortcuts: 583 entries carry Shortcut1, 67 carry Shortcut2; top chords: F11 ×14, Delete ×13, Ctrl+Z ×12, Ctrl+Y ×12, Ctrl+C ×11 | `data/altium_ui_catalog.json` (computed) |
| Oxide's mapped subset: 191 golden commands (`align_bottom`, groups Schematic/PCB/…) vs AD26's 1,202 unique — 16% muscle-memory coverage | `crates/oxide-app/tests/golden/commands.json` (191 entries, verified); `reference/REVIEW.md` HIGH-1 |

## 9. Import / export

| Tool / function / feature | Evidence |
|---|---|
| **22 documented interfacing surfaces** (docs `design-tools-interfacing/`, 22 files): OrCAD CIS import, Altium design SW import/export, LTspice import, Ansoft Neutral export, AutoCAD DXF import/export, Allegro import, KiCad import, Tasking tools, MathWorks export, PADS Logic import/export, HyperLynx export, Mechanical data import/export, OrCAD export, CR-5000 (Zuken) import, XDX Designer import, OrCAD import, Xpedition import, Eagle import, CADSTAR import, Specctra router, Ansys EDB export | `../reference-docs/altium-designer/design-tools-interfacing/` |
| OrCAD interop screenshots: `OrCAD_CIS_AD19`, `OrCAD_CIS_DatabaseandConfigFiles_AD19_2`, `Orcad_CIS2..4_AD181*`, `DatabaseMigration_ImportWizard_ORCADDesignsLibraries_AD19` (+NEXUS2), `Import_Wizard_Zuken_CR_5000_CustomFilterIcon1_AD17` | `reference-pics/` (10 OrCAD keyword hits, 7 CIS hits) |
| Importer-manager command surface | `ImporterManager.rcs` (1 entry); `LoadAccel.rcs` (2); `LoadPCADPCB` namespace (2) |
| Library migrator | `LibraryMigrator.Server.rcs` (5); `LibraryMigrator` ns (2) |
| Altium-native file formats read by Oxide importer: `.schdoc`, `.pcbdoc`, `.schlib`, `.pcblib`, `.intlib` (OLE2/CFB container, pipe-delimited records, 1-mil coords) | `docs/altium-port-plan.md` §1.2/§2.2 |
| Allegro import wizard + view text files shipped in install (AllegroBoardView.txt, AllegroCompositePadView.txt, AllegroConnectivityView.txt, AllegroFullGeometryView.txt, AllegroGeometryView.txt, AllegroLayerView.txt, AllegroMultiStackupView.txt, AllegroNetRulesView.txt, AllegroPackageGeometryView.txt, AllegroPadStackView.txt, AllegroSymbolDefinitionsView.txt, AllegroSymbolInstancesView.txt) | `AD26/System/` listing |
| AD25/AD26-only importer families (recent additions): `Allegro2*`, `Allegro7*`, `AllegroExtractTool`, `CADSTAR2..7`, `CircuitMaker2..6`, `DxDesigner2..8`, `Eagle2*` | `reference-pics/` version-tag analysis (see §12) |
| 7-Zip bundled (archive support) | `AD26/System/7za.exe` |

## 10. Team / collaboration

| Tool / function / feature | Evidence |
|---|---|
| Version control commands — 100 `VersionControl:*` entries, biggest family `VersionControl:VersionControl` (73) | `data/altium_ui_catalog.json` (`VersionControl.rcs` = 48 entries) |
| Git + SVN + Storage Manager panel | docs `using-external-version-control/` (3 files) |
| Vault operations (links, check-out, open project from repo) | 6 `Vault*` screenshots (`VaultAndRepo.webp` 746×309 dual-panel, `VaultAndRepoCheckOut`, `Confirm_Clear_Vault_Links_AD18`) |
| Altium 365 / connected workspace — 223 `365|Workspace|WS_` screenshots; `365ADPH_*` family (event/prj-cloned/released, revert-to-revision, search, timeline overview), `365WV_DesignViewEx`, `365_PinMapOption`, `ConnecttoReadOnlyWorkspace` (AD25/26-only) | `reference-pics/`; docs `connected-workspace/` (13 files) |
| Workspace item lifecycle: revision management, lifecycle definitions, content cart, permissions, naming schemes | docs `connected-workspace/items/` (5 files), `defining-lifecycle-definitions.md`, `acquiring-data-using-content-cart.md`, `setting-global-operation-permissions.md`, `defining-naming-schemes.md` |
| EDMS interface | `EDMSInterface` namespace (3 entries) (`data/altium_ui_catalog.json`) |
| PCB snapshot sharing (Altium Sharing dialog: snapshot → copy link / generate link / send / share with specific people) | 12 `ADSharing_ShareDlg-Snapshot-*` screenshots (`reference-pics/`) |
| Content Vault replaced by MPS (AD21 transition) | `connected-workspace__ContentVaultreplacedwithMPS_AD21.webp` |
| Workspace Manager panels (Projects/Components/Files left docks) | `docs/UX_REFERENCE_ALTIUM.md` §2.2; `altium_linux/README.md` "Reference verification" |

## 11. UI surfaces & micro-features worth naming

| Surface / micro-feature | Evidence |
|---|---|
| **Panels** (881 `Pnl*` screenshots; 468 first-token `Pnl` family — largest family in the corpus): Projects, Components, Navigator, Libraries, SCH Library, PCB Library, Net Classes (left); Properties (F11), Filter, List, Inspector, Snippets, Variants, Net Inspector, Layer Stack (right); Messages, Signal AI (Pro), Output Jobs, DRC, Cross Section, Waveform, S-Parameters, Thermal (bottom) | `docs/UX_REFERENCE_ALTIUM.md` §2.2 panel registry table; `reference-pics/` counts |
| **Properties panel** is the most important panel — context-aware on selection, visible by default | `docs/UX_REFERENCE_ALTIUM.md` §2.1 |
| **Preferences surface** — 180 `Prefs/Preferences/Env_Dlg` screenshots, 107 first-token `Prefs`; 12 documented preference sections: cam-editor, system, simulation, text-editors, scripting-system, multi-board-schematic, multi-board-assembly, draftsman, pcb-editor, schematic, data-management, harness-design | `reference-pics/`; docs `preferences/` (12 files) |
| **System preferences sub-pages**: Account Management (AD26: unified login, disconnect), Default Locations, Design Insight, File Types, Installation, Check Frequency | `Prefs_System_AccountManagement_AD26.webp` (920×720), `Prefs_System_AccountManagement_UnifiedLoginDisabled_AD26`, `Prefs_System_DefaultLocations_AD26`, `Prefs_System_DesignInsight_AD26`, `Prefs_System_FileTypes_AD23`, `Prefs_System_Installation_CheckFreq_ADD` |
| **ActiveBar** — context tool bar over the canvas (18 screenshots; port dispatches through same catalog) | `reference-pics/ActiveBar_*.webp`; `altium_linux/ad26-behavior-parity.md` task "ActiveBar links"; `docs/altium-port-plan.md` §1.1 (`active_bar/`) |
| **Mouse model**: right-click-drag = pan (not context menu); right-click-no-drag = context menu (4px threshold); box-select direction matters (enclosing green-solid vs crossing blue-dashed) | `docs/UX_REFERENCE_ALTIUM.md` §3/§3.1 |
| **Keyboard chords**: single-key placement (W wire, B bus, T text, L label, P place), Space rotate, X/Y mirror, G cycle grid, F11 Properties, F5 net color override, Ctrl+Q units, Ctrl+M measure, Home fit | `docs/UX_REFERENCE_ALTIUM.md` §4 |
| **Dark theme palette** (measured from AD26 captures): menu `#363636`, toolbar/dialog `#404040`, panels `#3b3b3b`, raised `#484848`, sunken `#2e2e2e`, blue accent `#6283a2` | `altium_linux/README.md` "Reference verification" |
| **Toolbar icons**: 114 PNGs in `AD26/System/`; `.rcs`-named icons (UNDO.PNG…) extracted from `Altium.Controls.Skins.dll` where present | `AD26/System/` listing; `ad26-behavior-parity.md` task "Real toolbar icons" |
| **Status bar with live coordinates**; canvas coordinate readout | `altium_linux/README.md` |
| **Design environment chrome/content split** (dark chrome strips, lighter content surfaces, docked panel columns) | `Panels-Projects_Properties.webp`, `Panels-SCHFilter.webp`, `design-environment__AD_Env_*.webp` (`altium_linux/README.md`) |
| **Keyboard-shortcut docs per editor** (10 editors documented: cam, text-based, draftsman, output-job, component, simdata, schematic, multi-board-schematic, pcb, multi-board-assembly) | docs `shortcut-keys/` (10 files) |
| **QuickNav** panels per design-object class (pcb, schematic, draftsman, harness, multi-board) | docs `quicknav/` (6 files) |
| **Cross-probing & select-in-both**; net highlight color; keeping synchronized; pin/pair/part swapping | docs `sch-pcb/` (8 files: cross-probing-selecting, using-net-highlight-color, keeping-synchronized, swapping-pins-pairs-parts, navigator-panel, classes, constraint-manager, fpga-pin-mapper) |
| **Find Similar Objects** (Shift+F) | `docs/UX_REFERENCE_ALTIUM.md` §4.4 |
| **First-run tour, find/replace modal, passive calculator modal, diagnostics** (Oxide surfaces mirroring Altium) | `crates/oxide-app/src/` listing (`first_run_tour.rs`, `find_replace.rs`, `passive_calculator_modal.rs`, `diagnostics.rs`, `altium_catalog_modal.rs`, `keyboard_shortcuts_modal.rs`) |

---

## 12. Image-family taxonomy (6,817 reference pics)

`reference-pics/` holds **6,817 files**: 6,681 `.webp`, 40 `.jpg`, 37 `.png`, 28 `.svg`, 25 `.gif`, 5 `.mp4`, 1 `.pdf` (extension census computed over the directory). Filenames encode the doc section + feature + version tag; they behave as a compressed feature inventory.

### 12.1 Version tags observed (computed census)

| Tag | Files | Note |
|---|---|---|
| AD23 | 544 | newest-tag bulk peak |
| AD24 | 503 | |
| AD25 | 407 | |
| AD22 | 314 | |
| AD26 | 289 | current release |
| AD21 | 249 | |
| AD18 | 231 | |
| AD19 | 157 | |
| AD20 | 137 | |
| AD181 | 53 | OrCAD CIS docs (v18.1) |
| AD191 | 8 | |
| AD17 | 5 | oldest (Import Wizard Zuken CR-5000, Item Manager icons) |
| AD180 | 1 | |

**Newest-only families** (present on AD25/AD26 tags, absent from older tags — "recent additions"): `AdvPolygonPour`, `Allegro2*`, `Allegro7*`, `AllegroExtractTool`, `AutoPinGrouping`, `BOMCoD`/`BOMCoDesign`, `CADSTAR2..7`, `CircuitMaker2..6`, `CMPT`, `Commenting`, `ConnecttoReadOnlyWorkspace`, `CustomSupplierMerge1..4`, `DataMgt`, `DesignRules`, `DxDesigner2..8`, `Eagle2*`, `Wirebonding`/`WB` (wire-bonding surfaces), `CmpSync`, `PartSync`, plus tutorial re-shoots (`capturing_*`, `searching_*`, `verifying_*`, `setting_*`). Interpretation: AD25/AD26 docs focus on (a) **wire bonding** in the rules/3D stack, (b) **supplier/competitor importers** (Allegro 2/7, CADSTAR, DxDesigner, Eagle, CircuitMaker), (c) **component & supplier sync** (CmpSync/PartSync/BOMCoDesign), (d) tutorial refresh.

### 12.2 Top families by first filename token (computed over all 6,817)

| Count | Family | Count | Family |
|---|---|---|---|
| 468 | `Pnl` (panels) | 56 | `MBS` (multi-board) |
| 369 | `Dlg` (dialogs) | 54 | `ActiveBOM` |
| 216 | `Harness` | 54 | `BCE` (component/BOM editor: dictionaries, MPS, component checks) |
| 188 | `Draftsman` | 54 | `Sim` |
| 174 | `AD` (AD_Dlg/AD_But/AD_Pnl/AD_Ico generic) | 53 | `PCB` |
| 157 | `SGC` (schematic graphic circuit symbols: BJT, capacitor, AC motor, 555, …) | 51 | `pcb` |
| 107 | `Prefs` | 50 | `SCE` |
| 93 | `Btn` | 48 | `DwaCWS` (Draftsman workspace) |
| 88 | `PDNanalyzer` | 46 | `Pcb` |
| 75 | `Sch` | 45 | `output` |
| 75 | `Simulation` | 41 | `LicenseManagementView` |
| 65 | `capturing` (tutorial) | 36 | `LibraryImporter` |
| 64 | `CM` (Constraints Manager: `CM_AllRules_*`) | 36 | `Rule` |
| 57 | `creating` (tutorial) | 35 | `SI` |
| | | 33 | `WS` (workspace) |

Two-token grouping (more faithful "feature surfaces"): `Pnl_Properties` 102, `Draftsman_Pnl` 90, `Harness_ExGuide` 74, `capturing_schematic` 65, `Pnl_Components` 60, `Sim_ExGuide` 52, `Sch_Obj` 51, `output_documentation` 45, `Pcb_Obj` 44, `Harness_WD` 42, `AD_Dlg` 37, `AD_But` 36, `Pnl_DesignReuse` 36, `creating_configuring` 35, `AD_Pnl` 33, `Pnl_Projects` 29, `Pnl_SimulationDashboard` 29, `Dlg_Share` 25, `Harness_LD` 25, `Dlg_ProjectOptions` 24, `Simulation_SDF` 24, `design_environment` 24, `searching_acquiring` 24, `Pnl_MPS` 23, `tutorial_` 23, `verifying_board` 23, `LibraryImporter_AdvancedMode` 22, `PDNanalyzer_E2` 22, `Prefs_DataManagement` 22, `creating_project` 22, `MBS_Dlg` 21, `ActiveBOM_Pnl` 20, `Harness_MD` 20, `Pnl_PCB` 20, `Pnl_ManufacturerPartSearch` 19, `SI_Dlg` 19, `Prefs_System` 18, `AD_Ico` 17. (All computed from `reference-pics/` filenames.)

### 12.3 Curated feature-surface counts (keyword census, computed)

| Count | Surface | Count | Surface |
|---|---|---|---|
| 881 | Panels (`Pnl_*`) | 63 | Output jobs |
| 652 | Dialogs (`Dlg_*`) | 52 | Scripting |
| 345 | Rules / Constraints | 51 | DRC |
| 295 | Draftsman | 51 | Variant |
| 263 | Harness | 51 | Pour/polygon |
| 249 | SI analysis | 47 | NC Drill |
| 223 | Workspace / 365 | 44 | High speed |
| 213 | Simulation | 36 | Length tuning |
| 180 | Preferences | 36 | FPGA / System designer |
| 139 | ActiveBOM | 34 | Gloss/push |
| 120 | MPS / part search / CmpSync / PartSync | 34 | Wire bonding |
| 116 | Release / Releaser | 33 | ECO |
| 113 | 3D | 31 | Pick & Place |
| 94 | PI / PDN | 31 | Compare |
| 83 | Multi-board (MBS) | 18 | ActiveBar |
| 78 | Design reuse | 18 | Gerber |
| 75 | Layer stack | 17 | Assembly |
| 67 | Importer / Migrator | 16 | Rigid-flex |
| | | 14 | 3D MID |
| | | 12 | Snapshot (ADSharing) |
| | | 11 | PinMap |
| | | 11 | DatabaseMigration |
| | | 10 | OrCAD interop |
| | | 10 | ODB |
| | | 9 | Split plane |
| | | 7 | Orcad_CIS |
| | | 6 | Vault |
| | | 5 | Teardrop/sliver |
| | | 3 | Fanout |

**Families confirmed by this taxonomy that deserve their own inventory rows:** wire bonding (§4), 3D MID (§4), Multi-board (§1), Harness design (own row below), ActiveBOM (§7), Board Insight/HCM (§4), Supplier merge & component sync (AD25/26-only, §3), QuickNav (thin: 0 `QuickNav`-named files but 6 doc pages, §11).

### 12.4 Viewed images (9 representative surfaces)

*Method note: this model has no direct image input; each image was rendered to ASCII structure via `altium_linux/tools/scratch/ascii_view.py` and interpreted with filename + doc context. Dimensions below are from PIL.*

| File | Size | Surface shown (one line) |
|---|---|---|
| `ActiveBar_InteractiveRouting2.webp` | 215×55 | Floating ActiveBar strip during interactive routing: icon-button row over a dark canvas, with a small popup menu — the context tool bar that replaces mode dialogs. |
| `3dBodyObjects_3dView.webp` | 487×462 | 3D viewport showing extruded 3D body objects (two shaded solid volumes over flat background) — the 3D-body editing view backed by A3dEntry/OCC_A3dEntry. |
| `VaultAndRepo.webp` | 746×309 | Side-by-side dark docked panels (Vault list + repository list with icons/rows) — the Vault/Repo project-open surface (`VaultAndRepoOpenProj`, `VaultAndRepoCheckOut` siblings). |
| `Prefs_System_AccountManagement_AD26.webp` | 920×720 | Preferences dialog, System → Account Management: left category tree + right form with logo/controls — AD26 unified-login account surface. |
| `Rule-FanoutControl-CM.webp` | 1184×735 | Rules & Constraints editor showing a Fanout Control rule: rule list + attribute form + board preview with highlighted fanout regions — rule scopes applied on the PCB. |
| `3DMID_DRC1_AD26_1.webp` | 935×700 | 3D MID DRC view in 3D: dark 3D viewport with a DRC marker/annotation overlay — 3D-aware design-rule checking (AD26). |
| `Dlg_PCBRulesAndConstraintsEditor_WireBonding_AD26_4.webp` | 900×600 | Rules & Constraints editor, Wire Bonding rule page: dialog with rule tree + parameters + a 3D/bond-wire preview pane — wire-bonding constraints enter the PCB rule stack in AD26. |
| `LibraryImporter_AdvancedMode_AD22_5.webp` | 1223×652 | Library Importer Advanced Mode: wide dialog with source/destination panes, component-type selector and filter controls — the legacy-library migration funnel. |
| `Pnl_Properties_Board_HCM_RunCheck_AD24_2.webp` | 404×1075 | Narrow right-docked Properties/Board panel running a Health Check ("Run Check" state with progress rows) — the Board Insight System surface embedded in the Properties panel. |

---

## 13. Measured surface (hard counts)

| Quantity | Value | Source file |
|---|---|---|
| UI command entries | **3,017** | `data/altium_ui_catalog.json` (sum); gate in `PARITY.md` (`count() == 3017`) |
| Unique command names | **1,202** | `data/altium_ui_catalog.json`; `PARITY.md` (`unique_count() == 1202`) |
| `.rcs` files with commands | **34** (40 exist in `AD26/System/`, 6 parse empty) | `data/altium_ui_catalog.json`; `AD26/System/` listing |
| Biggest `.rcs` | AdvPcb.rcs **962** entries (BEHAVIOR_SPEC quotes 959) | `data/altium_ui_catalog.json` |
| Biggest command namespaces | PCB 896, Sch 524, WorkspaceManager 486, CAMTASTIC 256, Client 220, TextEdit 104, VersionControl 100 | `data/altium_ui_catalog.json` (computed) |
| Entries with Shortcut1 / Shortcut2 | 583 / 67 | `data/altium_ui_catalog.json` (computed) |
| Decompile-exported binaries | **17** (16 exported + X2/AltiumMS partial) | `evidence/ad26_batch/` directory listing |
| Largest decompiled function counts | c3d_routing **157,617**; OCC_A3dEntry 43,802; A3dEntry 43,150; AltiumMS.exe 37,912; RouterEntry 37,780; Pdf2PdfAPI 29,935; GPUPourLib 11,105; IntGeometryEntry 2,289; ArcPour 1,132; unigraph 661; sdit 509; rtree 387; sdi 317; Altium.CrashReport 276; PCTF 258; Altium.DotNetSupport 169; Altium.Designer.Environment 102; Altium.Controls.Skins 4 | `evidence/ad26_batch/*/` file counts |
| X2.EXE | 41,568,136 bytes, PE32+ (machine 0x8664, optmagic 0x20b), 11 section headers | `AD26/X2.EXE`; `ghidra-out/pe_header.json`, `ghidra-out/pe_sectors.json` |
| AltiumMS.exe | 11,044,240 bytes | `AD26/AltiumMS.exe` |
| Kernel ports with parity tests | rtree (387 fn), unigraph (661 fn), PCTF (258 fn) | `BEHAVIOR_SPEC.md`, `PARITY.md`, `tests/test_kernels.cpp` |
| Reference screenshots | **6,817** files (6,681 webp) | `reference-pics/` (computed) |
| Version tags in screenshot names | AD17→AD26 (13 distinct tags; AD23 peak 544) | `reference-pics/` (computed) |
| Official doc pages | **423** `.md` files across **21** top-level sections (pcb 99, schematic 34, components-libraries 32, preparing-for-manufacture 28, scripting 23, design-tools-interfacing 22, connected-workspace 13, preferences 12, analyzing-pcb 12, circuit-simulation 8, sch-pcb 8, harness-design 6, quicknav 6, shortcut-keys 10, activebom 4, interactive-process-workflows 4, using-external-version-control 3, multi-board-design 11, draftsman 11, installation-management 10, tutorial 9) | `../reference-docs/altium-designer/` (computed) |
| Import/export surfaces documented | **22** | `../reference-docs/…/design-tools-interfacing/` (10+ files listed) |
| Toolbar PNG icons shipped | **114** | `AD26/System/` listing; `ad26-behavior-parity.md` |
| Oxide golden command catalog | **191** commands (16% of AD26's 1,202 unique) | `crates/oxide-app/tests/golden/commands.json` (verified: list len 191); `reference/REVIEW.md` HIGH-1 |
| Panel registry (Oxide mirror of Altium panels) | 22 panels across left/right/bottom docks | `docs/UX_REFERENCE_ALTIUM.md` §2.2 |
| Fuzz oracle / perf budget | rtree fuzz binary built (`tools/oracle/fuzz_rtree`); startup < 250 ms, redraw < 8 ms gates | `tools/oracle/`, `tools/perf_budget.sh`, `ad26-behavior-parity.md` |

### Thin-evidence domains (stated, not invented)

- **Board planner** — named only in `IMPLEMENTATION_PLAN.md` §6; no dedicated binary/doc/page found on disk.
- **QuickNav** — 6 doc pages but 0 `QuickNav`-named screenshots.
- **ScriptX** — not observed anywhere on disk; scripting evidence is DelphiScript + VBScript + Macro namespace only.
- **IC Pak / legacy 3D** — no `ICPak` file found; 3D evidence is A3dEntry/OCC_A3dEntry/`Pcb3d.rcs`/3DMID screenshots.
- **X2.EXE / AltiumMS.exe decompile** — analysis logs show OOM/retry (`X2.analyze.log`, `AltiumMS.analyze.log` stack traces); `evidence/ad26_batch/X2/` and `AltiumMS/` export dirs are empty at time of writing; function counts for those two come from the Ghidra projects, not exported C.
