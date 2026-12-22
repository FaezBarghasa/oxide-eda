use super::{CommandFlags, CommandGroup, CommandMetadata, DocumentKind, Enablement};

pub(super) const PCB: &[CommandMetadata] = &[
    CommandMetadata {
        id: "run_drc",
        category: "validation",
        label: "Run design rule check",
        menu_label: Some("Design Rule Check"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "run_simulation",
        category: "simulation",
        label: "Run SPICE simulation",
        menu_label: Some("Run SPICE Simulation"),
        group: CommandGroup::General,
        enable: Enablement::Always,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    // ── P19 — interactive length tuning (accordion/trombone) ──
    // Altium's `Route → Interactive Length Tuning` family. Routes
    // through `MenuMessage::RouteLengthTuning` (arms the canvas
    // LengthTuning mode + tuning HUD; amplitude/pitch hotkeys 1–4).
    CommandMetadata {
        id: "start_length_tuning",
        category: "modify",
        label: "Start length tuning",
        menu_label: Some("Interactive Length Tuning"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::MUTATES,
        ..CommandMetadata::DEFAULT
    },
    // Altium's differential-pair routing: one drag emits both pair
    // members with synthesised gap (impedance target via
    // `set_net_target_diff_impedance`).
    CommandMetadata {
        id: "route_diff_pair",
        category: "modify",
        label: "Route differential pair",
        menu_label: Some("Differential Pair"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::MUTATES,
        ..CommandMetadata::DEFAULT
    },
    // P20 — teardrop generation (engine existed with no menu command;
    // routes through `MenuMessage::RouteTeardrops`).
    CommandMetadata {
        id: "route_teardrops",
        category: "modify",
        label: "Route teardrops",
        menu_label: Some("Teardrops"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::MUTATES,
        ..CommandMetadata::DEFAULT
    },
    // P20 — via-type picker: cycles Through → Blind → Buried → Micro.
    // The next canvas-placed via takes the selected type.
    CommandMetadata {
        id: "cycle_via_type",
        category: "modify",
        label: "Cycle via type",
        menu_label: Some("Cycle Via Type"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    // ── Phase 2.3 Altium parity bindings ──
    // Altium `P V` Place Via. Routes through the existing
    // `MenuMessage::PlacePcbVia` handler (arms the canvas via tool).
    CommandMetadata {
        id: "place_via",
        category: "modify",
        label: "Place via",
        menu_label: Some("Place Via"),
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::MUTATES,
        ..CommandMetadata::DEFAULT
    },
    // Altium `Ctrl+Alt+2` / `Ctrl+Alt+3` — switch the PCB design space
    // between 2D Layout Mode and 3D Layout Mode.
    CommandMetadata {
        id: "view_layout_2d",
        category: "view",
        label: "2D layout mode",
        menu_label: Some("2D Layout Mode"),
        group: CommandGroup::Pcb,
        enable: Enablement::Always,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "view_layout_3d",
        category: "view",
        label: "3D layout mode",
        menu_label: Some("3D Layout Mode"),
        group: CommandGroup::ThreeD,
        enable: Enablement::Always,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    // ── H2H-PLAN Phase A2: top-Altium-family palette completion ──
    // Altium `PCB:AlignComponents` ("Align…"). The footprint editor has
    // the full align modal (`FootprintEditorMsg::AlignOpen`); the app
    // level has per-axis active-bar rows. The app-level dialog is the
    // gap this id pins until Phase B/C builds it.
    CommandMetadata {
        id: "align_components",
        category: "modify",
        label: "Align…",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresSelection,
        flags: CommandFlags::MUTATES,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "select_inside_area",
        category: "select",
        label: "Select inside area",
        // The Active Bar's Select Mode dropdown renders this row as
        // "Inside Area" (dropdown.rs SELECT_MODE); the label drift test
        // pins the two together.
        menu_label: Some("Inside Area"),
        group: CommandGroup::Pcb,
        enable: Enablement::Always,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "select_overlapped",
        category: "select",
        label: "Select overlapped",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::Always,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        // OrCAD X 26.1 Page Up/Down layer cycling (H2H-PLAN C6). The
        // Altium profile keeps PageUp/Down for zoom (Altium parity), so
        // layer cycling rides Shift+PageUp/Down. Cycles the ACTIVE layer
        // through the board's visible layers, wrapping.
        id: "cycle_layer_forward",
        category: "view",
        label: "Cycle Layer Forward",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        // OrCAD X 26.1 — backwards layer cycling (wraps).
        id: "cycle_layer_backward",
        category: "view",
        label: "Cycle Layer Backward",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        // OrCAD X 26.1 last-visibility recall (H2H-PLAN C6): restore
        // the layer + hidden-layer set saved before the last cycle.
        id: "recall_last_layer_visibility",
        category: "view",
        label: "Recall Last Layer Visibility",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        // OrCAD X `Manage Bends` — bend management consolidated to ONE
        // command (H2H-PLAN B3). Oxide's rigid-flex bend zones live in
        // `oxide_renderer::rigid_flex::FlexBendZone` with the IPC-2223
        // R/t rules and the kinematic folding solver
        // (`oxide_physics::kinematics`); the consolidated UI surface is
        // pinned here until the panel lands — the same contract as
        // `align_components` above.
        id: "manage_bends",
        category: "modify",
        label: "Manage Bends…",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::Always,
        flags: CommandFlags::GUI_ONLY,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "selection_filter",
        category: "select",
        label: "Selection filter",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::Always,
        flags: CommandFlags::GUI_ONLY,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "selection_memory",
        category: "select",
        label: "Cycle selection memory",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresSelection,
        flags: CommandFlags::NONE,
        ..CommandMetadata::DEFAULT
    },
    CommandMetadata {
        id: "open_rules_wizard",
        category: "validation",
        label: "Rule wizard…",
        menu_label: None,
        group: CommandGroup::Pcb,
        enable: Enablement::RequiresDocument(DocumentKind::Pcb),
        flags: CommandFlags::GUI_ONLY,
        ..CommandMetadata::DEFAULT
    },
];
