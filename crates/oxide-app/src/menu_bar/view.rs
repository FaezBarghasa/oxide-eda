//! Menu-bar view builder. Split from `menu_bar.rs` as pure code motion.

use super::*;

// ─── View: Menu Bar ──────────────────────────────────────────

pub fn view(tokens: &ThemeTokens, ctx: MenuContext) -> Element<'static, MenuMessage> {
    let mc = MenuColors::from_tokens(tokens);
    // `leaf_if(enabled, ..)` wraps `leaf`/`leaf_stub` — enabled items
    // dispatch their message, disabled items render greyed-out like
    // the stub entries so Annotate / ERC / Save can't fire when no
    // schematic is loaded.
    let leaf_if = |label: &str,
                   shortcut: Option<String>,
                   msg: MenuMessage,
                   enabled: bool|
     -> Item<'static, MenuMessage, Theme, iced::Renderer> {
        if enabled {
            leaf(label, shortcut, msg, mc)
        } else {
            leaf_stub(label, shortcut, mc)
        }
    };

    let menu_template = |items| {
        Menu::new(items)
            .max_width(DROPDOWN_WIDTH)
            // Sit a couple of pixels below the bar — offset(0) overlaps
            // the bar's bottom row because the dropdown's 1px border
            // paints on the same pixel as the bar's baseline.
            .offset(2.0)
            .spacing(2.0)
            // iced_aw paints the dropdown's background quad at
            // `items.x - padding.left` (see `pad_rectangle` in
            // `iced_aw/src/widget/menu/menu_tree.rs`). Any positive
            // left-padding here drags the visible dropdown LEFT of the
            // root button's highlight box. Zero on the left keeps the
            // dropdown's left border flush with the root's layout
            // bounds, matching Altium's alignment.
            .padding(iced::Padding {
                top: 5.0,
                right: 5.0,
                bottom: 5.0,
                left: 0.0,
            })
    };

    let export_menu = Item::with_menu(
        submenu_item_btn("Export", mc),
        menu_template(vec![
            leaf_if(
                &cmd_label("print", "PDF…"),
                shortcut_for(&ctx, "print", "Ctrl+P"),
                MenuMessage::ExportPdf,
                ctx.has_schematic,
            ),
            leaf_if(
                "Netlist (Standard .net)...",
                None,
                MenuMessage::ExportNetlist,
                ctx.has_schematic,
            ),
            leaf_if(
                "Bill of Materials…",
                None,
                MenuMessage::ExportBom,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                "Gerber RS-274X / X2…",
                None,
                MenuMessage::ExportGerber,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "NC Drill (Excellon .drl)…",
                None,
                MenuMessage::ExportDrill,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "Pick and Place (Centroid .csv)…",
                None,
                MenuMessage::ExportPnP,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "IPC-2581 XML…",
                None,
                MenuMessage::ExportIpc2581,
                ctx.has_pcb || ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                "AutoCAD DXF R12 (.dxf)…",
                None,
                MenuMessage::ExportDxf,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "AutoCAD DWG R12 (.dwg)…",
                None,
                MenuMessage::ExportDwg,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "AutoCAD Template (.dwt)…",
                None,
                MenuMessage::ExportDwt,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "Copper Bottom Routing (.cbr)…",
                None,
                MenuMessage::ExportCbr,
                ctx.has_pcb || ctx.has_schematic,
            ),
            leaf_if(
                "CorelDRAW Vector Drawing (.cdr)…",
                None,
                MenuMessage::ExportCdr,
                ctx.has_pcb || ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                "Draftsman Drawing (.svg)…",
                None,
                MenuMessage::ExportDraftsman,
                ctx.has_pcb || ctx.has_schematic,
            ),
        ]),
    );

    // v0.9 Library submenu — open / place. New-component creation
    // moved to the project tree → right-click → Library ▸ Add New
    // ▸ Component flow, so File ▸ Library only carries "open
    // libraries outside the active project" + the canvas-side place
    // picker.
    let library_menu = Item::with_menu(
        submenu_item_btn("Library", mc),
        menu_template(vec![
            leaf("Open Library...", None, MenuMessage::LibraryOpenLibrary, mc),
            separator(mc),
            leaf_if(
                "Place Component...",
                None,
                MenuMessage::LibraryPlaceComponent,
                ctx.has_schematic,
            ),
        ]),
    );

    let file_menu = Item::with_menu(
        root_btn("File", mc),
        menu_template(vec![
            leaf(
                &cmd_label("new_document", "New Project"),
                shortcut_for(&ctx, "new_document", "Ctrl+N"),
                MenuMessage::NewProject,
                mc,
            ),
            leaf(
                &cmd_label("open_document", "Open..."),
                shortcut_for(&ctx, "open_document", "Ctrl+O"),
                MenuMessage::OpenProject,
                mc,
            ),
            separator(mc),
            // v0.14.2: Save / Save As also enabled for any standalone
            // primitive editor tab (`.snxsym` / `.snxfpt`). The
            // dispatcher in `save_active_document` already handles
            // those tab kinds; previously the menu greyed itself out
            // because the gate only checked for an active schematic.
            leaf_if(
                &cmd_label("save_document", "Save"),
                shortcut_for(&ctx, "save_document", "Ctrl+S"),
                MenuMessage::Save,
                ctx.has_schematic || ctx.has_symbol_editor || ctx.has_footprint_editor,
            ),
            leaf_if(
                &cmd_label("save_document_as", "Save As..."),
                shortcut_for(&ctx, "save_document_as", "Ctrl+Shift+S"),
                MenuMessage::SaveAs,
                ctx.has_schematic || ctx.has_symbol_editor || ctx.has_footprint_editor,
            ),
            separator(mc),
            library_menu,
            separator(mc),
            // Print Preview... previously lived here as a top-level
            // leaf duplicating Export → PDF's shortcut. Consolidated
            // under Export → PDF so there's one surface that opens the
            // same preview flow. Ctrl+P (the former top-level shortcut)
            // still fires `MenuMessage::PrintPreview` through the
            // global key handler; only the menu row moves.
            export_menu,
            separator(mc),
            leaf("Exit", None, MenuMessage::Exit, mc),
        ]),
    );

    let edit_menu = Item::with_menu(
        root_btn("Edit", mc),
        menu_template(vec![
            leaf_if(
                &cmd_label("undo", "Undo"),
                shortcut_for(&ctx, "undo", "Ctrl+Z"),
                MenuMessage::Undo,
                ctx.can_undo,
            ),
            leaf_if(
                &cmd_label("redo", "Redo"),
                shortcut_for(&ctx, "redo", "Ctrl+Y"),
                MenuMessage::Redo,
                ctx.can_redo,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("cut", "Cut"),
                shortcut_for(&ctx, "cut", "Ctrl+X"),
                MenuMessage::Cut,
                ctx.has_selection,
            ),
            leaf_if(
                &cmd_label("copy", "Copy"),
                shortcut_for(&ctx, "copy", "Ctrl+C"),
                MenuMessage::Copy,
                ctx.has_selection,
            ),
            leaf_if(
                &cmd_label("paste", "Paste"),
                shortcut_for(&ctx, "paste", "Ctrl+V"),
                MenuMessage::Paste,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("smart_paste", "Paste Special"),
                shortcut_for(&ctx, "smart_paste", "Shift+Ctrl+V"),
                MenuMessage::SmartPaste,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("duplicate", "Duplicate"),
                shortcut_for(&ctx, "duplicate", "Ctrl+D"),
                MenuMessage::Duplicate,
                ctx.has_selection,
            ),
            leaf_if(
                &cmd_label("delete_selection", "Delete"),
                shortcut_for(&ctx, "delete_selection", "Del"),
                MenuMessage::Delete,
                ctx.has_selection,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("select_all", "Select All"),
                shortcut_for(&ctx, "select_all", "Ctrl+A"),
                MenuMessage::SelectAll,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("find", "Find"),
                shortcut_for(&ctx, "find", "Ctrl+F"),
                MenuMessage::Find,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("find_and_replace", "Find and Replace"),
                shortcut_for(&ctx, "find_and_replace", "Ctrl+H"),
                MenuMessage::Replace,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("find_similar_objects", "Find Similar Objects..."),
                shortcut_for(&ctx, "find_similar_objects", "Shift+F"),
                MenuMessage::FindSimilarObjects,
                ctx.has_selection,
            ),
            // Phase 2 — Altium `PCB:AlignComponents`. No chord in
            // either shipped profile (Altium gives it none either);
            // menu/palette-reachable, selection-gated like the
            // catalog's `Enablement::RequiresSelection`.
            leaf_if(
                &cmd_label("align_components", "Align..."),
                shortcut_for(&ctx, "align_components", ""),
                MenuMessage::OpenAlignDialog,
                ctx.has_selection,
            ),
        ]),
    );

    // Phase 5.2 — View ▸ Panels: every panel kind, under Altium's
    // names (design-environment-elements.md: "click the Panels button
    // at the bottom right of the design space then select the desired
    // panel"). One submenu listing ALL_PANELS replaces the flat
    // entries the pre-parity View menu carried.
    let panels_submenu: Item<'static, MenuMessage, Theme, iced::Renderer> = Item::with_menu(
        submenu_item_btn("Panels", mc),
        menu_template(
            crate::panels::ALL_PANELS
                .iter()
                .map(|&kind| leaf(kind.label(), None, MenuMessage::OpenPanel(kind), mc))
                .collect(),
        ),
    );

    let view_menu = Item::with_menu(
        root_btn("View", mc),
        menu_template(vec![
            leaf_if(
                &cmd_label("zoom_in_at_cursor", "Zoom In"),
                shortcut_for(&ctx, "zoom_in_at_cursor", "Ctrl+="),
                MenuMessage::ZoomIn,
                ctx.has_schematic || ctx.has_pcb,
            ),
            leaf_if(
                &cmd_label("zoom_out_at_cursor", "Zoom Out"),
                shortcut_for(&ctx, "zoom_out_at_cursor", "Ctrl+-"),
                MenuMessage::ZoomOut,
                ctx.has_schematic || ctx.has_pcb,
            ),
            leaf_if(
                &cmd_label("zoom_to_fit", "Fit All"),
                shortcut_for(&ctx, "zoom_to_fit", "Home"),
                MenuMessage::ZoomFit,
                ctx.has_schematic || ctx.has_pcb,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("toggle_visible_grid", "Toggle Grid"),
                shortcut_for(&ctx, "toggle_visible_grid", "Shift+Ctrl+G"),
                MenuMessage::ToggleGrid,
                ctx.has_schematic || ctx.has_pcb,
            ),
            leaf_if(
                &cmd_label("cycle_snap_grid_forward", "Cycle Grid Size"),
                shortcut_for(&ctx, "cycle_snap_grid_forward", "G"),
                MenuMessage::CycleGrid,
                ctx.has_schematic || ctx.has_pcb,
            ),
            leaf_if(
                &cmd_label("toggle_auto_focus", "AutoFocus (dim unselected)"),
                shortcut_for(&ctx, "toggle_auto_focus", "F9"),
                MenuMessage::ToggleAutoFocus,
                ctx.has_schematic,
            ),
            separator(mc),
            // Panel-open entries are always available — panels work
            // without an active document (show empty state). Phase
            // 5.2 moved them under one Altium-named "Panels" submenu.
            panels_submenu,
        ]),
    );

    let place_menu = Item::with_menu(
        root_btn("Place", mc),
        menu_template(vec![
            leaf_if(
                &cmd_label("place_wire", "Wire"),
                shortcut_for(&ctx, "place_wire", "W"),
                MenuMessage::PlaceWire,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("place_bus", "Bus"),
                shortcut_for(&ctx, "place_bus", "B"),
                MenuMessage::PlaceBus,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label("place_net_label", "Net Label"),
                shortcut_for(&ctx, "place_net_label", "L"),
                MenuMessage::PlaceLabel,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("open_components_panel", "Component..."),
                shortcut_for(&ctx, "open_components_panel", "P"),
                MenuMessage::PlaceComponent,
                ctx.has_schematic,
            ),
            leaf_if(
                "Power Port",
                None,
                MenuMessage::PlacePowerPort,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if("Text", None, MenuMessage::PlaceText, ctx.has_schematic),
            leaf_if(
                "No Connect",
                None,
                MenuMessage::PlaceNoConnect,
                ctx.has_schematic,
            ),
            leaf_if(
                "Sheet Entry",
                None,
                MenuMessage::PlaceSheetEntry,
                ctx.has_schematic,
            ),
        ]),
    );

    // Design → Annotation submenu mirrors Altium's Annotation cascade.
    // Every entry gated on `has_schematic` — annotating without a
    // project open is nonsense.
    let annotation_submenu: Item<'static, MenuMessage, Theme, iced::Renderer> = Item::with_menu(
        submenu_item_btn("Annotation", mc),
        menu_template(vec![
            leaf_if(
                "Annotate Schematics...",
                None,
                MenuMessage::Annotate,
                ctx.has_schematic,
            ),
            leaf_if(
                "Reset Schematic Designators...",
                None,
                MenuMessage::AnnotateReset,
                ctx.has_schematic,
            ),
            leaf_if(
                "Reset Duplicate Schematic Designators...",
                None,
                MenuMessage::AnnotateResetDuplicates,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                &cmd_label("annotate_schematic_quietly", "Annotate Schematics Quietly"),
                shortcut_for(&ctx, "annotate_schematic_quietly", "Alt+A"),
                MenuMessage::AnnotateQuietly,
                ctx.has_schematic,
            ),
            leaf_if(
                &cmd_label(
                    "force_annotate_all_schematics",
                    "Force Annotate All Schematics",
                ),
                shortcut_for(&ctx, "force_annotate_all_schematics", "Shift+Alt+A"),
                MenuMessage::AnnotateForceAll,
                ctx.has_schematic,
            ),
            separator(mc),
            leaf_if(
                "Back Annotate Schematics...",
                None,
                MenuMessage::AnnotateBack,
                ctx.has_schematic,
            ),
            leaf_if(
                "Number Schematic Sheets...",
                None,
                MenuMessage::AnnotateSheets,
                ctx.has_schematic,
            ),
        ]),
    );

    let mut design_items = Vec::new();
    if ctx.has_schematic {
        design_items.push(annotation_submenu);
        design_items.push(separator(mc));
        design_items.push(leaf_if(
            &cmd_label("run_erc", "Electrical Rules Check"),
            shortcut_for(&ctx, "run_erc", "F8"),
            MenuMessage::Erc,
            true,
        ));
        design_items.push(leaf_if(
            "Update PCB Document from Schematic (ECO)",
            None,
            MenuMessage::UpdatePcbFromSchematic,
            true,
        ));
        design_items.push(separator(mc));
        design_items.push(leaf_if("Generate BOM", None, MenuMessage::ExportBom, true));
        design_items.push(leaf_if(
            "Generate Netlist",
            None,
            MenuMessage::ExportNetlist,
            true,
        ));
    }
    if ctx.has_pcb {
        if !design_items.is_empty() {
            design_items.push(separator(mc));
        }
        design_items.extend([
            leaf_if(
                "Layer Stack Manager",
                None,
                MenuMessage::OpenLayerStackPanel,
                true,
            ),
            leaf_if(
                "Rules…",
                shortcut_for(&ctx, "open_rules_wizard", "D R"),
                MenuMessage::OpenRulesPanel,
                true,
            ),
            leaf_if("Split Planes…", None, MenuMessage::DesignSplitPlanes, true),
            leaf_if("Panelize Board…", None, MenuMessage::DesignPanelize, true),
            leaf_if(
                "Panelize Preview (V-scores)",
                None,
                MenuMessage::DesignPanelizePreview,
                true,
            ),
            leaf_if(
                "Create Split Plane",
                None,
                MenuMessage::DesignCreateSplitPlane,
                true,
            ),
            leaf_if(
                "Create Room from Selection",
                None,
                MenuMessage::DesignCreateRoom,
                true,
            ),
            leaf_if(
                "Create Channel Room",
                None,
                MenuMessage::DesignCreateChannelRoom,
                true,
            ),
            leaf_if(
                "Create xSignal from Selection",
                None,
                MenuMessage::DesignCreateXSignal,
                true,
            ),
            leaf_if(
                "Create Union from Selection",
                None,
                MenuMessage::DesignCreateUnion,
                true,
            ),
            leaf_if(
                "Toggle Board Insight",
                None,
                MenuMessage::DesignToggleBoardInsight,
                true,
            ),
            leaf_if(
                "Rigid-Flex Fold Preview",
                None,
                MenuMessage::DesignRigidFlexFoldPreview,
                true,
            ),
            leaf_if(
                "Insert Barcode",
                None,
                MenuMessage::DesignInsertBarcode,
                true,
            ),
            leaf_if(
                "Add Printed-Electronics Layer",
                None,
                MenuMessage::DesignAddPrintedLayer,
                true,
            ),
            leaf_if(
                "SI Analyzer (longest net)",
                None,
                MenuMessage::DesignSiAnalyzer,
                true,
            ),
            leaf_if("IBIS Models…", None, MenuMessage::DesignIbisModels, true),
            leaf_if(
                "Refactor Net Name",
                None,
                MenuMessage::DesignRefactorNet,
                true,
            ),
            leaf_if(
                "Replicate Selected Room",
                None,
                MenuMessage::DesignReplicateRoom,
                true,
            ),
        ]);
    }
    if design_items.is_empty() {
        design_items.push(leaf_if(
            "Electrical Rules Check",
            shortcut_for(&ctx, "run_erc", "F8"),
            MenuMessage::Erc,
            false,
        ));
        design_items.push(leaf_if(
            "Rules…",
            shortcut_for(&ctx, "open_rules_wizard", "D R"),
            MenuMessage::OpenRulesPanel,
            false,
        ));
        design_items.push(leaf_if(
            "Layer Stack Manager",
            None,
            MenuMessage::OpenLayerStackPanel,
            false,
        ));
        design_items.push(leaf_if("Generate BOM", None, MenuMessage::ExportBom, false));
    }
    let design_menu = Item::with_menu(root_btn("Design", mc), menu_template(design_items));

    let mut tools_items = Vec::new();
    if ctx.has_schematic {
        tools_items.push(leaf(
            "Assign Footprints",
            None,
            MenuMessage::OpenPropertiesPanel,
            mc,
        ));
        tools_items.push(leaf(
            "Library Editor",
            None,
            MenuMessage::OpenComponentsPanel,
            mc,
        ));
        tools_items.push(separator(mc));
        tools_items.push(leaf(
            "Run SPICE Simulation (TRAN/DC)",
            None,
            MenuMessage::RunSimulation,
            mc,
        ));
        tools_items.push(leaf(
            "Net Inspector",
            None,
            MenuMessage::OpenNavigatorPanel,
            mc,
        ));
        tools_items.push(separator(mc));
        tools_items.push(leaf("New Part", None, MenuMessage::ToolsNewPart, mc));
        tools_items.push(leaf("Remove Part", None, MenuMessage::ToolsRemovePart, mc));
        tools_items.push(separator(mc));
        tools_items.push(leaf(
            "Passive Network Calculator...",
            None,
            MenuMessage::OpenPassiveCalculator,
            mc,
        ));
        tools_items.push(separator(mc));
    }
    if ctx.has_pcb {
        tools_items.push(leaf(
            "Design Rule Check (DRC)",
            shortcut_for(&ctx, "run_drc", "Ctrl+Shift+D"),
            MenuMessage::RunDrc,
            mc,
        ));
        tools_items.push(leaf(
            "Net Inspector",
            None,
            MenuMessage::OpenNavigatorPanel,
            mc,
        ));
        tools_items.push(leaf(
            "Layer Stack Manager",
            None,
            MenuMessage::OpenLayerStackPanel,
            mc,
        ));
        tools_items.push(leaf(
            "View Configuration...",
            Some("L".to_string()),
            MenuMessage::OpenViewConfigPanel,
            mc,
        ));
        tools_items.push(separator(mc));
    }
    tools_items.push(leaf(
        "Document Options...",
        None,
        MenuMessage::ToolsDocumentOptions,
        mc,
    ));
    tools_items.push(separator(mc));
    tools_items.push(leaf(
        &cmd_label("open_preferences", "Preferences..."),
        shortcut_for(&ctx, "open_preferences", "Ctrl+,"),
        MenuMessage::OpenPreferences,
        mc,
    ));
    let tools_menu = Item::with_menu(root_btn("Tools", mc), menu_template(tools_items));

    let route_menu = Item::with_menu(
        root_btn("Route", mc),
        menu_template(vec![
            leaf_if(
                "Interactive Routing",
                Some("R".to_string()),
                MenuMessage::RouteInteractive,
                ctx.has_pcb,
            ),
            leaf_if(
                "Interactive Differential Pair Routing",
                Some("Shift+2".to_string()),
                MenuMessage::RouteDiffPair,
                ctx.has_pcb,
            ),
            leaf_if(
                "Interactive Multi-Routing",
                None,
                MenuMessage::RouteMulti,
                ctx.has_pcb,
            ),
            leaf_if(
                "Interactive Length Tuning",
                Some("Shift+T".to_string()),
                MenuMessage::RouteLengthTuning,
                ctx.has_pcb,
            ),
            separator(mc),
            leaf_if(
                "Auto Route Board",
                None,
                MenuMessage::RouteAutoRoute,
                ctx.has_pcb,
            ),
            leaf_if(
                "Fanout Component / BGA",
                None,
                MenuMessage::RouteFanoutBga,
                ctx.has_pcb,
            ),
            leaf_if(
                // S4.1 — oxide-physics back-drill summary over the
                // board's vias + stackup.
                "Back-drill High-Speed Vias…",
                None,
                MenuMessage::RouteBackdrill,
                ctx.has_pcb,
            ),
            leaf_if(
                // S4.3 — stitching vias at the selected net's segment
                // junctions.
                "Stitch Vias on Net",
                None,
                MenuMessage::RouteStitchVias,
                ctx.has_pcb,
            ),
            leaf_if(
                "Save Via as Template",
                None,
                MenuMessage::RouteSaveViaTemplate,
                ctx.has_pcb,
            ),
            separator(mc),
            leaf_if("Place Via", None, MenuMessage::PlacePcbVia, ctx.has_pcb),
            leaf_if(
                "Place Footprint / Pad",
                None,
                MenuMessage::PlacePcbPad,
                ctx.has_pcb,
            ),
            leaf_if(
                // Altium's PCB Place menu calls this "Polygon Pour"
                // (pcb.md: "Select the Place » Polygon Pour command").
                "Polygon Pour",
                None,
                MenuMessage::PlacePcbPolygon,
                ctx.has_pcb,
            ),
            leaf_if(
                "Repour All Polygons (B)",
                Some("B".to_string()),
                MenuMessage::RepourPolygons,
                ctx.has_pcb,
            ),
            separator(mc),
            leaf_if(
                "Teardrops...",
                None,
                MenuMessage::RouteTeardrops,
                ctx.has_pcb,
            ),
            leaf_if(
                "Unroute All",
                None,
                MenuMessage::RouteUnrouteAll,
                ctx.has_pcb,
            ),
            leaf_if(
                "Unroute Net",
                None,
                MenuMessage::RouteUnrouteNet,
                ctx.has_pcb,
            ),
            separator(mc),
            leaf_if(
                "Corner Mode: 45° / Mitred",
                None,
                MenuMessage::RouteCorner45,
                ctx.has_pcb,
            ),
            leaf_if(
                "Corner Mode: Rounded",
                None,
                MenuMessage::RouteCornerRounded,
                ctx.has_pcb,
            ),
        ]),
    );

    let window_menu = Item::with_menu(
        root_btn("Window", mc),
        menu_template(vec![leaf(
            "Close All Documents",
            None,
            MenuMessage::CloseAllDocuments,
            mc,
        )]),
    );

    let help_menu = Item::with_menu(
        root_btn("Help", mc),
        menu_template(vec![
            leaf("About Oxide", None, MenuMessage::About, mc),
            separator(mc),
            leaf(
                &cmd_label("show_current_command_hotkeys", "Keyboard Shortcuts"),
                shortcut_for(&ctx, "show_current_command_hotkeys", "F1"),
                MenuMessage::OpenKeyboardShortcuts,
                mc,
            ),
        ]),
    );

    // Phase 4.1 — Altium: "each editor has its own set of menus"
    // (design-environment-elements.md ▸ Main Menus). The Place root
    // belongs to the object editors (schematic / PCB / symbol /
    // footprint); the Route root to the PCB editor only. An Altium
    // user opening Oxide with no PCB tab must not see a Route menu —
    // and a schematic-only user must not see one either.
    // Roots are unconditional (Phase 6 re-decision, reverting the
    // Phase 4.1 hide): Altium's menu bar keeps Place/Route visible
    // with every document state, and the leaf_stub items inside
    // grey out while no matching document is loaded — the same
    // convention Annotate/ERC/Save already use. The recorded
    // `menus_route.ice` scenario depends on the Route root existing
    // at boot.
    let mut roots: Vec<Item<'static, MenuMessage, Theme, iced::Renderer>> =
        vec![file_menu, edit_menu, view_menu, place_menu];
    // Altium parity: hide the PCB-only `Route` menu when editing a schematic.
    // Keep it present when a PCB tab is open or on the empty start screen
    // (preserving `menus_route.ice` boot expectations).
    if ctx.has_pcb || !ctx.has_schematic {
        roots.push(route_menu);
    }
    roots.extend([design_menu, tools_menu, window_menu, help_menu]);

    let mb: MenuBar<'static, MenuMessage, Theme, iced::Renderer> = MenuBar::new(roots)
        .spacing(1.0)
        .padding([1, 4])
        .close_on_item_click_global(true)
        .close_on_background_click_global(true)
        // `Backdrop` paints `styling.path` behind the active root while its
        // dropdown is open, so "File / Edit / Place / …" stays visibly lit
        // after the pointer leaves the root and enters the submenu — matches
        // Altium. `FakeHovering` (the default) only affects items inside the
        // dropdown and leaves the root dark.
        .draw_path(DrawPath::Backdrop)
        .style(move |_theme: &Theme, _status| menu_style::Style {
            bar_background: Background::Color(mc.toolbar_bg),
            bar_border: Border::default(),
            bar_shadow: iced::Shadow::default(),
            menu_background: Background::Color(mc.panel_bg),
            menu_border: Border {
                width: 1.0,
                radius: 4.0.into(),
                color: mc.border,
            },
            menu_shadow: iced::Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: iced::Vector::new(2.0, 4.0),
                blur_radius: 8.0,
            },
            path: Background::Color(mc.hover),
            path_border: Border {
                width: 1.0,
                radius: 2.0.into(),
                color: mc.border,
            },
        });

    // Wordmark — white on dark themes, near-black on light themes. Picked
    // by toolbar background luminance so custom themes also resolve
    // correctly. The asset is a PNG pre-rasterised at 1×/2×/3× the
    // on-screen 96×31 logical size; `wordmark_tier` picks the one that
    // matches the window's scale factor so text edges stay crisp at
    // 100 %, 125 %, 150 %, 200 %, 300 % Windows scaling. Filter method
    // is Linear so fractional in-between scales (e.g. 1.5×) downsample
    // cleanly from the 2× asset rather than hard-pixelating.
    let dark = is_dark_surface(tokens.toolbar_bg);
    let _ = wordmark_tier(ctx.scale_factor);
    let text_color = if dark {
        crate::styles::dna::TEXT_PRIMARY
    } else {
        iced::Color::from_rgb8(0x1E, 0x1E, 0x1E)
    };
    let mark_svg = iced::widget::svg::Handle::from_memory(
        br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><polygon points="12,2 21,7 21,17 12,22 3,17 3,7" fill="none" stroke="#E8912D" stroke-width="2.2"/><circle cx="12" cy="12" r="3.5" fill="#E8912D"/></svg>"##
            .as_slice(),
    );
    let wordmark = container(
        row![
            iced::widget::svg(mark_svg).width(16).height(16),
            text("Oxide").size(14).color(text_color).font(iced::Font {
                weight: iced::font::Weight::Bold,
                ..iced::Font::DEFAULT
            }),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    )
    .width(WORDMARK_LOGICAL_W)
    .height(WORDMARK_LOGICAL_H)
    .align_y(iced::alignment::Vertical::Center);

    // Just the wordmark + menu roots. The caller decides how to wrap this
    // (plain strip on secondary windows, draggable chrome with window
    // controls on the borderless main window).
    row![wordmark, mb]
        .spacing(10)
        .align_y(iced::Alignment::Center)
        .into()
}

// ─── Phase 4.4 — Alt+letter keyboard menu access ──────────────

pub use super::alt_menu::alt_menu_entries;
