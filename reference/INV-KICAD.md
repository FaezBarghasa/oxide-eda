# Feature Inventory — KiCad 10 (source mirror: `reference/kicad-source-mirror/`)

H2H inputs for Oxide-EDA vs. Altium Designer 26 and OrCAD X 26.1.

## Mirror version

- `git describe --tags` in the mirror: **`11.0.0-rc1-184-g56535244d7`** — i.e. the
  mirror is master, 184 commits after the `v11.0.0-rc1` tag and after the full
  `10.0.x` release line (tags present: `10.0.7-rc1` … `10.0.9`, `10.99.0`,
  `11.0.0-rc1`). So the feature set below is "KiCad 10 + early-11 development"
  (e.g. the new constraint-rule-expression engine and multichannel tooling are
  present in this snapshot).
- All paths below are relative to `reference/kicad-source-mirror/`.

**Scale:** 422 named tool actions in the PCB editor alone
(`pcbnew/tools/pcb_actions.cpp`, one `.Name("pcbnew.…")` each), 261 in the
schematic editor (`eeschema/tools/sch_actions.cpp`), 42 in the 3D viewer
(`3d-viewer/3d_viewer/tools/eda_3d_actions.cpp`), 35 in GerbView, 25 in the
project manager, 16 in CVPCB, 11 in PageLayout. 165 dialog `.cpp` files in
`pcbnew/dialogs/`, 94 in `eeschema/dialogs/`.

---

## 1. Schematic capture (eeschema)

| Feature | Evidence |
|---|---|
| Symbol library editor w/ pin table editor, multi-unit symbols, pin-map panels | `eeschema/dialogs/dialog_lib_edit_pin_table.cpp`, `eeschema/dialogs/panel_symbol_pin_map.cpp`, `eeschema/sim/sim_model_multiunit.cpp` |
| Symbol chooser / library browser with filters | `eeschema/dialogs/dialog_symbol_chooser.cpp`, `eeschema/dialogs/panel_footprint_filters.cpp` |
| Hierarchical sheets, sheet pins, sheet name entry | `eeschema/dialogs/sheet_properties.cpp`, `sheet_pin_properties.cpp`, `sheet_name_entry.cpp` |
| Bus/wire editing, bus alias creation, bus migration tool | `eeschema/dialogs/wire_bus_properties.cpp`, `create_bus_alias.cpp`, `eeschema/tools/sch_*` + `eeschema/dialogs/migrate_buses.cpp` |
| Net chains (trunk/stub length groups defined in schematic) | `eeschema/dialogs/create_net_chain.cpp`, `eeschema/dialogs/panel_setup_net_chains.cpp`, constraint `net_chain_length`/`stub_length` in `pcbnew/dialogs/panel_setup_rules_help_2constraints.md` |
| Annotation / re-annotate | `eeschema/dialogs/annotate.cpp`, `eeschema/dialogs/increment_annotations.fbp` |
| Alternate pin/footprint assignment (FPGA-style) | `eeschema/dialogs/change_symbols.cpp`, `symbol_remap.cpp`, `eeschema/tools/assign_footprints.cpp` |
| Back-annotation (PCB → schematic) | `eeschema/dialogs/update_from_pcb.cpp`, `eeschema/tools/backannotate.cpp` |
| Symbol rescue / field case resolution | `eeschema/dialogs/rescue_each.cpp`, `resolve_field_case_conflicts.cpp` |
| Remote symbol libraries (org-hosted symbol repos) | `eeschema/remote_symbol_download_manager.cpp`, `remote_symbol_import_job.cpp`, `remote_symbol_config.cpp` |
| Design blocks (reusable schematic+layout blocks, library-backed) | `common/design_block.cpp`, `common/design_block_library_adapter.cpp`, `eeschema/tools/sch_design_block_control.cpp`, `common/dialogs/dialog_design_block_properties_base.cpp` |
| User-defined signals (custom electrical types) | `eeschema/dialogs/user_defined_signals.cpp` |
| Schematic find/replace tool, inspection tools | `eeschema/tools/sch_find_replace_tool.cpp`, `sch_inspection_tool.cpp` |
| Cross-probing schematic ↔ PCB | `pcbnew/cross-probing.cpp`, `common/api/cross_probe_client.cpp`, `api/proto/internal/cross_probe_commands.proto` |
| Import of external schematics / symbol-import selection | `eeschema/dialogs/import_symbol_select.cpp`, `sch_import_settings.cpp` |

## 2. PCB layout (pcbnew)

| Feature | Evidence |
|---|---|
| Full board editor: layer manager, board setup, stackup manager | `pcbnew/dialogs/dialog_layer_selection.cpp`→`map_layers.cpp`, `dialog_board_setup.cpp`, `pcbnew/board_stackup_manager/`, `panel_setup_via_stacks.cpp`, `panel_setup_layers.cpp` |
| Interactive editing tools: drag/move w/ collision, group drag, point editor, grid helpers | `pcbnew/tools/pcb_selection_tool.cpp`, `block_drag_*.cpp`, `pcb_point_editor.cpp`, `pcb_grid_helper.cpp`, `pcb_group_tool.cpp` |
| Align & distribute tool (10 actions) | `pcbnew/tools/align_distribute_tool.cpp` |
| Create array (linear/grid/array placement of items) | `pcbnew/dialogs/dialog_create_array.cpp`, `pcbnew/tools/array_tool.cpp`, `pcbnew/array_pad_number_provider.cpp` |
| Teardrop generation & global teardrop editing | `pcbnew/teardrop/`, `pcbnew/dialogs/dialog_global_edit_teardrops.cpp` |
| Zones (copper pours) with zone manager, fill tool, zone conversion | `pcbnew/zone_filler.cpp`, `pcbnew/zone_manager/dialog_zone_manager.cpp`, `pcbnew/dialogs/panel_zone_conversion.cpp` |
| Reference images, grid items, generated tables, text variables | `pcbnew/dialogs/reference_image_properties.cpp`, `grid_item_properties.cpp`, `table_properties.cpp`, `pcbnew/board_text_var_adapter.cpp` |
| Footprint wizard (guided footprint creation) + footprint generator framework | `pcbnew/footprint_wizard.cpp`, `footprint_wizard_frame.cpp`, `pcbnew/generators/`, `generators_mgr.cpp`, `pcbnew/dialogs/dialog_generators.cpp` |
| Footprint checker (lib-vs-footprint consistency) | `pcbnew/dialogs/dialog_footprint_checker.cpp` |
| Exchange footprints (swap layout/footprint between projects) | `pcbnew/dialogs/dialog_exchange_footprints.cpp`, `board_exchange_footprint.cpp` |
| Board statistics & board stats job | `pcbnew/board_statistics.cpp`, `board_statistics_report.cpp`, `dialogs/dialog_board_statistics.cpp` |
| Board re-annotate | `pcbnew/dialogs/dialog_board_reannotate.cpp`, `pcbnew/tools/board_reannotate_tool.cpp` |
| Origin transforms, edit positions, move-exact | `pcbnew/pcb_origin_transforms.cpp`, `pcbnew/dialogs/move_exact.cpp`, `position_relative.cpp` |
| Diff/pair merge of boards & footprint libs (3-way merge) | `pcbnew/diff_merge/pcb_differ.cpp`, `pcb_merge_applier.cpp`, `fp_lib_differ.cpp`, `pcbnew/git/kigit_pcb_merge.cpp` |
| Local history (per-file undo history in project manager) | `kicad/local_history_pane.cpp`, `common/dialogs/dialog_restore_local_history.h` |
| Import board from Altium/Eagle/KiCad legacy/etc. (see §7 pcb_io) | `pcbnew/pcb_io/` |
| Project downgrade (back-compat save) | `pcbnew/downgrade/`, `kicad/project_downgrade.cpp` |

## 3. Routing

| Feature | Evidence |
|---|---|
| Interactive length/phase-skew-aware router ("PNS" engine) — single track & diff pair modes, shove/walkaround/highlight modes, cycle router mode, inline drag | `pcbnew/router/pns_router.cpp`, `pns_line_placer.cpp`, `pns_dp_meander_placer.cpp`, `pns_meander_skew_placer.cpp`; actions `pcbnew.InteractiveRouter.SingleTrack`, `.DiffPair`, `.ShoveMode`, `.WalkaroundMode`, `.CycleRouterMode`, `.InlineDrag` in `pcbnew/tools/pcb_actions.cpp` |
| Length tuning tool (single track, diff pair, diff-pair skew) with tuning profiles & patterns | `pcbnew/length_delay_calculation/length_delay_calculation.cpp`, `tuning_profile_parameters_*.cpp`; actions `pcbnew.LengthTuner.TuneSingleTrack/.TuneDiffPair/.TuneDiffPairSkew`; `pcbnew/dialogs/dialog_tuning_pattern_properties.cpp`, `panel_setup_tuning_profiles.cpp` |
| Diff phase-skew tuning tool (dedicated tool) | `pcbnew/tools/diff_phase_skew_tool.cpp`, `dialogs/dialog_diff_phase_skew_properties.cpp`, action `pcbnew.InteractiveDiffPhaseSkew` |
| Diff pair properties & dimension panels | `pcbnew/dialogs/dialog_pns_diff_pair_dimensions.cpp`, `pns_settings.cpp` |
| Matched-length & net-chain tuning DRC | `pcbnew/drc/drc_test_provider_matched_length.cpp`, `drc_test_provider_net_chain_tuning_profiles.cpp`, `drc_length_report.h` |
| Specctra (external) session export/import | `pcbnew/specctra_import_export/`, `common/jobs/job_export_pcb_specctra_dsn.cpp` |
| Autorouter component (autoplace/spread) | `pcbnew/autorouter/ar_autoplacer.cpp`, `spread_footprints.cpp`, `autoplace_tool.cpp`, actions `pcbnew.Autoplacer`, `pcbnew.InteractiveRouter.SpreadTracks` |
| Track angle / segment length DRC (routing quality) | `pcbnew/drc/drc_test_provider_track_angle.cpp`, `drc_test_provider_track_segment_length.cpp` |
| ratsnest / unconnected tracking | `pcbnew/ratsnest/` |
| Track & via editing at scale (global edit tracks/vias, width editing) | `pcbnew/dialogs/dialog_global_edit_tracks_and_vias.cpp`, `edit_track_width.cpp`, `track_via_size.cpp` |

## 4. Constraints / Rules

| Feature | Evidence |
|---|---|
| **Constraint rule engine with expression language** (clauses + constraint types; rule conditions match items by expression) | `pcbnew/drc/drc_rule.cpp`, `drc_rule_parser.cpp`, `drc_rule_condition.cpp`, `pcbnew/pcbexpr_evaluator.cpp`, `pcbexpr_functions.cpp`, help: `pcbnew/dialogs/panel_setup_rules_help_1clauses.md`, `…2constraints.md`, `…8expression_functions.md` |
| ~35 constraint types in the docs (clearance, creepage, length, skew, diff_pair_gap, track_angle, via_dangling, disallow, return_path, microvia_stack_depth, hole_aspect_ratio, via_count, assertion, etc.) | `pcbnew/dialogs/panel_setup_rules_help_2constraints.md` (full table) |
| Interactive constraint editor (parallel/perpendicular/tangent/center/horizontal/vertical constraints on graphics & tracks) | `pcbnew/tools/constraint_edit_tool.cpp`, `constraint_overlay.cpp`, actions `pcbnew.ConstraintEditor.*` (23 actions incl. `addParallel`, `addPerpendicular`) |
| 2D geometric constraint solver | `pcbnew/constraints/constraint_system_2d.cpp`, `constraint_builder.cpp`, `pcb_constraint.cpp` |
| Rule areas (per-region rule scope, incl. from multichannel) | `pcbnew/dialogs/dialog_rule_area_properties.cpp`, `eeschema/tools/rule_area_create_helper.cpp`, action `pcbnew.Multichannel.generatePlacementRuleAreas` |
| Net classes / design settings (legacy + rule system coexist) | `common/dialogs/panel_setup_netclasses_base.cpp`, `pcbnew/board_design_settings.cpp`, `include/board_design_settings.h` |
| Component classes (grouped components with class assignment rules) | `pcbnew/component_classes/component_class.cpp`, `component_class_assignment_rule.cpp`, `dialogs/dialog_panel_assign_component_classes.cpp` |
| Severity names per rule (DRC severities: error/warning/exclude + named) | `pcbnew/dialogs/panel_setup_rules_help_4severity_names.md`, `drc_rule.cpp` |
| Multichannel / repeat-layout (design repeaters, linked layouts, topology expansion) | `pcbnew/tools/multichannel_tool.cpp`, `dialogs/multichannel_repeat_layout.cpp`, `multichannel_generate_rule_areas.cpp`; actions `pcbnew.Multichannel.repeatLayout`, `.updateLinkedLayouts`, `.expandToMatchingTopology`, `.unlinkLayout`; demo: `demos/multichannel/multichannel_mixer.kicad_prj`; demo `demos/constraints/` |
| Import design rules from other tools | `pcbnew/import_design_rules.cpp` |
| DRC exclusions / markers | `pcbnew/drc/drc_exclusion.cpp`, `pcb_marker.cpp` |

## 5. 3D viewer / MEC

| Feature | Evidence |
|---|---|
| OpenGL 3D viewer with ray-tracing renderer | `3d-viewer/3d_rendering/opengl/render_3d_opengl.cpp`, `3d_rendering/raytracing/` (accelerators, morton codes, materials), `3d-viewer/dialogs/panel_3D_raytracing_options.cpp`, action `3DViewer.Control.toggleRaytacing` |
| 3D viewer actions (42): rotate/flip/ortho views, grids, clipboard copy, image export | `3d-viewer/3d_viewer/tools/eda_3d_actions.cpp` |
| SpaceNav (6-DOF) device support | `3d-viewer/3d_spacenav/` |
| Ray-traced image render as background job (`kicad-cli pcb render`) | `pcbnew/dialogs/dialog_render_job.cpp`, `common/jobs/job_pcb_render.cpp`, `kicad/cli/command_pcb_render.cpp` |
| 3D appearance controls per layer/model; missing-model highlighting | `3d-viewer/dialogs/appearance_controls_3D.cpp`, action `3DViewer.Control.toggleShowMissingModels` |
| 3D model import plugins: STEP via OpenCASCADE, VRML, IDF | `plugins/3d/oce/`, `plugins/3d/vrml/`, `plugins/3d/idf/`, `plugins/3d/model_import.cpp` |
| Embedded model extractor (extract 3D from footprint libs) | `pcbnew/embedded_model_extractor.cpp`, `dialogs/dialog_migrate_3d_models.cpp` |
| Track ball / trackball camera | `3d-viewer/3d_rendering/track_ball.cpp`, `trackball.cpp` |

## 6. MCAD bridge (STEP / DXF / IDF / ODB++)

| Feature | Evidence |
|---|---|
| STEP export (board + options dialog, export process) | `pcbnew/dialogs/dialog_export_step.cpp`, `dialog_export_step_process.cpp` |
| VRML export | `pcbnew/dialogs/dialog_export_vrml.cpp`, `pcbnew/exporters/exporter_vrml.cpp` |
| DXF/DWG import (graphics importer) | `pcbnew/import_gfx/graphics_importer_pcbnew.cpp`, `dialogs/dialog_import_graphics.cpp`; DXF export: `common/jobs/job_export_pcb_dxf.cpp` |
| IDF export (board outline + heights, MCAD interchange) | `pcbnew/dialogs/dialog_export_idf.cpp`, `common/jobs/job_export_pcb_idf.cpp` |
| ODB++ export | `pcbnew/dialogs/dialog_export_odbpp.cpp`, `common/jobs/job_export_pcb_odb.cpp` |
| 3D image export (ray-traced PNG) | `3d-viewer/dialogs/dialog_export_3d_image.cpp`, `common/jobs/job_export_pcb_3d.cpp` |
| IGES | **not present** in mirror (no `*.iges` support code; STEP is the MCAD format) |
| HyperLynx export | `common/jobs/job_export_pcb_hyperlynx.cpp` |
| Design blocks for MCAD-style reuse | `common/design_block_io.cpp`, `common/dialogs/panel_design_block_lib_table_base.cpp` |

## 7. DRC / ERC

| Feature | Evidence |
|---|---|
| DRC engine with provider architecture; ~30 test providers (clearance, creepage, courtyard, edge, hole-to-hole, annular width, silk, sliver, track angle/width/length, via diameter/stack/stitch, diff-pair coupling, matched length, connectivity, library parity, schematic parity, zone connections, text dims, disallow…) | `pcbnew/drc/drc_engine.cpp`, `drc_test_provider_*.cpp` (28 files), `drc_creepage_engine.cpp`, `drc_interactive_courtyard_clearance.cpp` |
| DRC as background job (`kicad-cli pcb drc`) + JSON report schema | `common/jobs/job_pcb_drc.cpp`, `kicad/cli/command_pcb_drc.cpp`, `include/rc_json_schema.h` (DRC_REPORT struct) |
| DRC dialog w/ job config, markers, exclusions | `pcbnew/dialogs/dialog_drc.cpp`, `dialog_drc_job_config.cpp` |
| ERC engine + report + JSON schema | `eeschema/dialogs/erc.cpp`, `erc_job_config.cpp`, `include/rc_json_schema.h` (ERC_REPORT) |
| Footprint library parity & schematic parity checks (lib vs board vs schematic consistency) | `pcbnew/drc/drc_test_provider_library_parity.cpp`, `drc_test_provider_schematic_parity.cpp` |
| Microvia stack depth & via stitching DRC | `drc_test_provider_via_stack.cpp`, `drc_test_provider_via_stitch.cpp` |
| Gerber diff & gerbview DRC-ish review | `pcbnew/diff_merge/` + `gerbview/gerber_diff.cpp`, `common/jobs/job_gerber_diff.cpp` |

## 8. Manufacturing outputs

| Feature | Evidence (`common/jobs/` unless noted) |
|---|---|
| Gerbers & Excellon (per-layer or combined) | `job_export_pcb_gerber.cpp`, `job_export_pcb_gerbers.cpp`, `gerbview/excellon_read_drill_file.cpp` |
| Drill file + drill groups + drill chart/map | `job_export_pcb_drill.cpp`, `pcbnew/dialogs/dialog_gendrill.cpp`, `dialog_drill_groups.cpp`, `pcb_drill_chart.cpp`, `pcb_drill_map.cpp` |
| BOM (board-built BOM, presets, Python BOM generators) | `pcbnew/build_BOM_from_board.cpp`, `eeschema/dialogs/panel_bom_presets.cpp`, `common/jobs/job_export_bom.cpp`, scripts in `eeschema/python_scripts/` (12+ BOM scripts: `bom_csv_grouped_by_value.py`, `bom_html_with_advanced_grouping.py`, `round_robin.py`, …) |
| Pick & place / position files | `common/jobs/job_export_pcb_pos.cpp`, `pcbnew/dialogs/dialog_gen_footprint_position_file_base.cpp` |
| IPC-2581 export | `common/jobs/job_export_pcb_ipc2581.cpp`, `pcbnew/dialogs/dialog_export_2581.cpp`, `pcbnew/pcb_io/ipc2581/` |
| IPC-D-356 netlist | `common/jobs/job_export_pcb_ipcd356.cpp`, `pcbnew/exporters/export_d356.cpp` |
| PDF / SVG / PNG / PS / HPGL plot outputs | `job_export_pcb_pdf.cpp`, `job_export_pcb_svg.cpp`, `job_export_pcb_png.cpp`, `job_export_pcb_ps.cpp`, `job_export_pcb_hpgl.cpp`; print: `pcbnew/dialogs/print_pcbnew.cpp` |
| Gencad (NC drill) | `job_export_pcb_gencad.cpp`, `dialogs/dialog_gencad_export_options.cpp` |
| Stackup export, board stats report | `job_export_pcb_stackup.cpp`, `job_export_pcb_stats.cpp` |
| Manufacturing/assembly packages ("fab" export) | `job_export_pcb_fab.cpp`, `dialogs/panel_fab_export_content.cpp`, `produce_pcb.fbp` |
| GerbView (manufacturing review, X2/aperture macros, gerber→pcbnew) | `gerbview/` (`aperture_macro.cpp`, `am_param.cpp`, `export_to_pcbnew.cpp`, 35 actions) |
| PageLayout editor (drawing sheets/frames) | `pagelayout_editor/` (11 actions) |
| Schematic plot/netlist export (incl. OrCADPcb netlist script) | `job_export_sch_plot.cpp`, `job_export_sch_netlist.cpp`, `eeschema/python_scripts/netlist_form_OrcadPcb2.py` |

## 9. Scripting / API

| Feature | Evidence |
|---|---|
| **Python scripting** (interpreter discovery, module manager, QFP wizard as a Python plugin (`from kipy import *`)) | `common/api/python_manager.cpp`, `kicad/pcm/` (Python package manager), `pcbnew/python/wizards/qfp/`, BOM scripts under `eeschema/python_scripts/` |
| **gRPC API server** (board/schematic tasks, jobs, commands over protobuf) | `kicad/cli/command_api_server.cpp`, `common/api/api_server.cpp`, `api/proto/board/board_commands.proto`, `api/proto/schematic/schematic_commands.proto`, `api/schemas/api.v1.schema.json` |
| **Headless contexts** (PCB & footprint editing without GUI — the scripting runtime) | `pcbnew/api/headless_pcb_context.cpp`, `headless_footprint_context.cpp`, `pcb_context.cpp`, `api_handler_board.cpp`, `api_handler_fp_libraries.cpp` |
| CLI: 40+ subcommands (drc, export *, diff, merge, upgrade/downgrade, jobset, mergetool, gerber convert, render…) | `kicad/cli/command_*.cpp` (e.g. `command_pcb_export_gerbers.cpp`, `command_gerber_diff.cpp`, `command_jobset_run.cpp`, `command_git_mergedriver.cpp`) |
| Plugin system: GUI plugins + MDW (modal) plugins + action plugins | `plugins/mdw/`, `plugins/ldr/`, `plugins/3d/`, `common/widgets/mdw_part_actions.cpp`, `pcbnew/dialogs/panel_pcbnew_action_plugins.cpp`, `common/api/api_plugin.cpp`, `api_plugin_manager.cpp` |
| KiCad package manager (PCM) with dialogs, tasks, schemas | `kicad/pcm/pcm.cpp`, `pcm_task_manager.cpp`, `kicad/pcm/schemas/` |
| Text/enum API surface (`api_text_attributes`, `api_enums`) | `common/api/api_text_attributes.cpp`, `api_enums.cpp` |

## 10. Libraries / footprint management

| Feature | Evidence |
|---|---|
| Footprint library tables (global + project), library upload/install | `pcbnew/dialogs/panel_fp_lib_table.cpp`, `pcbnew/footprint_libraries_utils.cpp` |
| Symbol library manager (local + remote org libraries) | `eeschema/symbol_library_manager.cpp`, `eeschema/remote_symbol_download_manager.cpp`, `dialogs/remote_symbol_config.cpp`, `panel_sym_lib_table.cpp` |
| Database libraries (ODBC-backed libs) | `common/database/`, `eeschema/dialogs/database_lib_settings.cpp`, `qa/tests/` coverage |
| Design block libraries | `common/design_block_library_adapter.cpp`, `common/dialogs/panel_design_block_lib_table_base.cpp` |
| 3D model libraries via plugin loaders (OCE/STEP, VRML) | `plugins/3d/pluginldr.cpp`, `plugins/ldr/` |
| Library diff/merge (footprint & symbol merge tools, git merge driver) | `pcbnew/diff_merge/fp_lib_differ.cpp`, `pcbnew/git/kigit_fp_merge.h`, `kicad/cli/command_git_mergedriver.cpp`, `kicad/mergetool_frame.cpp` |
| Library upgrade/downgrade jobs (version migrations) | `common/jobs/job_fp_upgrade.cpp`, `job_fp_downgrade.cpp`, `job_sym_upgrade/downgrade`, `pcbnew/downgrade/` |
| Import local libs from other tools (Eagle, Altium, GEDA, EasyEDA, DipTrace, P-CAD, CADstar, Allegro, Target3001, SprintLayout…) | `pcbnew/pcb_io/` (18 readers: `altium/`, `eagle/`, `easyedapro/`, `diptrace/`, `pads/`, `pcad/`, `geda/`, `allegro/`, `target3001/`, `sprint_layout/`, `cadstar/`, `easypc/`, `fabmaster/`, `autotrax/`, `ipc2581/`, `odbpp/`, `kicad_legacy/`, `kicad_sexpr/`), `import_local_footprint_libs.cpp`, `import_local_symbol_libs.cpp` |

## 11. Simulation (Spice)

| Feature | Evidence |
|---|---|
| ngspice-based simulator integrated in schematic editor | `eeschema/sim/ngspice.cpp`, `simulator_control.cpp` (tool), `simulator_frame.cpp`, actions `SchActions` Simulator/Simulation (11 + 11) |
| Analysis pages: DC, AC, operating point, transient, **noise**, FFT | `eeschema/dialogs/dialog_sim_command_base.cpp` (`_pgDC`, `_pgAC`, `_pgOP`, `_pgTRAN`, `_pgNOISE`, `_pgFFT` panels) |
| Simulation models: behavioral, ideal sources, SPICE subckt, raw SPICE, POT, mutual L | `eeschema/sim/sim_model_behavioral.cpp`, `sim_model_ideal.cpp`, `sim_model_subckt.cpp`, `sim_model_raw_spice.cpp`, `sim_model_r_pot.cpp`, `sim_model_l_mutual.cpp` |
| Built-in SPICE device models (BJT, JFET, MOSFET levels 3/6/8/9, diode, HSIM/HICUM, BSOI, MES…) | `eeschema/sim/sim_model_ngspice_data_bjt.cpp`, `…_hfet.cpp`, `…_mos*.cpp`, `…_diode.cpp` |
| IBIS models & library (signal-integrity support) | `eeschema/sim/sim_model_ibis.cpp`, `sim_library_ibis.cpp`, `eeschema/dialogs/ibis_parser_reporter.cpp` |
| Simulator preferences panel | `eeschema/dialogs/panel_simulator_preferences.cpp` |
| Legacy workbook migration (from KiCad 4/5 sim) | `eeschema/sim/legacy_workbook.cpp` |
| PCB calculator (tracks, lengths, layer calculator) | `pcb_calculator/` (top-level app) |

## 12. UI / ergonomics

| Feature | Evidence |
|---|---|
| Hotkey system: global hotkey editor, hotkey list dialog, hotkey cycle popup (conflict resolution) | `common/dialogs/panel_hotkeys_editor.cpp`, `dialog_hotkey_list.cpp`, `hotkey_cycle_popup.cpp`, `include/hotkey_store.h`, `hotkeys_basic.h` |
| Selection filters (per-item-type checkboxes: footprints, texts, locked items, tracks, vias, zones…) | `pcbnew/dialogs/dialog_filter_selection.cpp`, `pcbnew/collectors.cpp` |
| Selection conditions (rule-driven selection) | `pcbnew/tools/pcb_selection_conditions.cpp`, `eeschema/tools/sch_editor_conditions.cpp` |
| Appearance/color settings panels per editor + built-in color themes + dark theme creation | `pcbnew/dialogs/panel_pcbnew_color_settings.cpp`, `eeschema/dialogs/panel_eeschema_color_settings.cpp`, `common/settings/builtin_color_themes.h`, `tools/create_dark_theme.py` |
| Display options / editing options panels (per editor) | `pcbnew/dialogs/panel_display_options.cpp`, `panel_edit_options.cpp`, `eeschema/dialogs/panel_eeschema_display_options.cpp` |
| Find / find-by-properties / match-properties tools | `pcbnew/dialogs/dialog_find.cpp`, `dialog_find_by_properties.cpp`, `pcbnew/tools/match_properties_tool.cpp` |
| Project manager: project tree, templates, update manager, local history | `kicad/project_tree_pane.cpp`, `project_template.cpp`, `update_manager.cpp`, `local_history_pane.cpp` |
| Cross-probing schematic ↔ layout ↔ 3D | `pcbnew/cross-probing.cpp`, `3d-viewer/` nav |
| DPI scaling & HiDPI | `common/dpi_scaling.cpp`, `include/dpi_scaling.h` |
| Hover picker / inspector tooltips | `pcbnew/tools/hover_picker.cpp`, `pcbnew/tools/pcb_picker_tool.cpp` |
| Undo/redo commit system with named commits | `common/commit.cpp`, `pcbnew/board_commit.cpp` |
| Pattern match (regex-ish item matching, e.g. rule conditions) | `common/eda_pattern_match.cpp` |
| CLI progress reporting for scripts | `common/cli_progress_reporter.cpp` |

---

## Count table (evidence-based)

Named tool actions (`.Name("…")` counts in the action tables):

| Surface | Actions | Primary evidence file |
|---|---|---|
| PCB editor | **422** | `pcbnew/tools/pcb_actions.cpp` |
| Schematic editor | **261** | `eeschema/tools/sch_actions.cpp` |
| 3D viewer | 42 | `3d-viewer/3d_viewer/tools/eda_3d_actions.cpp` |
| GerbView | 35 | `gerbview/tools/gerbview_actions.cpp` |
| Project manager | 25 | `kicad/tools/kicad_manager_actions.cpp` |
| CVPCB | 16 | `cvpcb/tools/cvpcb_actions.cpp` |
| PageLayout | 11 | `pagelayout_editor/tools/pl_actions.cpp` |

Dialogs (`.cpp` in dialogs dir): pcbnew 165, eeschema 94. Python BOM scripts: 14 in `eeschema/python_scripts/`.
DRC test providers: 28 in `pcbnew/drc/`. pcb_io importers: 18. Manufacturing job types: 30+ in `common/jobs/`. CLI commands: 40+ in `kicad/cli/`.

### Notable in this KiCad mirror (H2H hooks)

**KiCad has, visible in mirror:**
- Native ngspice simulation incl. noise & FFT analyses + IBIS models (§11) — not obviously present in Altium/OrCAD feature sets.
- Expression-based constraint rules (`panel_setup_rules_help_*.md`, `drc_rule_parser.cpp`) — a text-queryable rule system, vs. Altium's rule objects.
- Free, scriptable API surfaces: gRPC server + headless contexts + Python (`common/api/api_server.cpp`, `pcbnew/api/headless_*`, `common/api/python_manager.cpp`).
- 3-way merge/diff built in (board, footprint lib, gerber diff, git merge driver) — `pcbnew/diff_merge/`, `command_git_mergedriver.cpp`.
- Local history pane (`kicad/local_history_pane.cpp`).
- Built-in importers for 18 foreign formats incl. Altium & OrCadPcb netlist script (§10) — the mirror literally reads Altium boards.
- PCB calculator as a separate utility (`pcb_calculator/`).

**Mirror shows no equivalent (candidates Altium/OrCAD may hold, to verify on their side):**
- IGES export (only STEP/VRML/IDF/ODB++ — `pcbnew/dialogs/`, `exporters/`).
- No ActiveHDF-style stackup/impedance co-design object found in mirror (stackup manager exists: `pcbnew/board_stackup_manager/`, but no impedance solver).
- No signal-integrity field solver beyond HyperLynx export (`job_export_pcb_hyperlynx.cpp`) and IBIS models.
- No FPGA/HDL or co-logic tooling in mirror; no component-part-vendor search inside the editor (external via PCM/remote libs only).
