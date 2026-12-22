//! Headless 3D viewport tests (H2H-PLAN Phase B1 — the wgpu 3D surface).
//!
//! Gates:
//! 1. The `'3'` hotkey flips `view_mode_3d` through the real simulator
//!    message flow, and the canvas `draw` mirrors it for the app view
//!    (forced here with a `snapshot()` — the only draw trigger in a
//!    bare simulator).
//! 2. In 3D mode with `gpu_render` on, the app view mounts the wgpu mesh
//!    shader **and** the badge overlay — asserted structurally.
//! 3. The full 3D viewport snapshot-goldens (the mesh renders through
//!    headless wgpu — the same renderer the `3d_frame_orbit` bench
//!    measures).
//!
//! The board carries a via + footprint: `PcbBoard::default()` meshes to
//! *empty* (no outline, no entities), and `gpu_mesh` returns `None` for
//! an empty mesh — the 3D branch would silently not mount.

use iced_test::{Simulator, simulator};
use oxide_app::app::contracts::UiMsg;
use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Via, ViaType,
};
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

/// A tiny but non-empty board: outline, one net, one footprint with two
/// pads, one via. Non-empty means `build_board_mesh` produces geometry
/// and the 3D branch mounts.
fn small_board() -> PcbBoard {
    PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(40.0, 0.0),
            Point::new(40.0, 30.0),
            Point::new(0.0, 30.0),
        ],
        nets: vec![NetDef {
            number: 1,
            name: "GND".to_string(),
        }],
        footprints: vec![Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".to_string(),
            value: "MCU".to_string(),
            footprint_id: "Package_QFP:LQFP-32".to_string(),
            position: Point::new(20.0, 15.0),
            rotation: 0.0,
            layer: "TopCopper".to_string(),
            locked: false,
            properties: Vec::new(),
            pads: vec![
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(-2.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(-2.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(2.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                },
            ],
            graphics: Vec::new(),
            bodies: Vec::new(),
        }],
        vias: vec![Via {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(2.0, 0.0),
                    size: Point::new(1.0, 1.0),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                },
            ],
            graphics: Vec::new(),
            bodies: Vec::new(),
        }],
        vias: vec![Via {
            uuid: Uuid::new_v4(),
            position: Point::new(30.0, 25.0),
            diameter: 0.8,
            drill: 0.4,
            layers: vec!["TopCopper".to_string(), "BottomCopper".to_string()],
            net: 1,
            via_type: ViaType::Through,
            back_drill_depth_um: None,
            via_type: ViaType::Through,
            via_span: None,
        }],
        ..PcbBoard::default()
    }
}

fn open_pcb(app: &mut Oxide) {
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("test_3d_viewport.snxpcb"),
        title: "test_3d_viewport.snxpcb".to_string(),
        result: Ok(Box::new(small_board())),
    })));
    assert!(app.has_active_pcb(), "PCB tab must be active");
}

#[test]
fn test_3d_hotkey_flips_view_mode_through_the_simulator() {
    let (mut app, _) = Oxide::new();
    open_pcb(&mut app);
    app.interaction_state.pcb_canvas.gpu_render = true;

    // '3' → view_mode_3d = true (canvas update owns the toggle). The
    // simulator runtime owns the canvas `State`, so the tap and the
    // drawing `snapshot` happen on the SAME simulator: the snapshot's
    // draw syncs the widget mirror the app view reads.
    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _warm = sim.snapshot(&theme); // warm: build the widget tree (else Ignored)
    let status = sim.tap_key(iced::keyboard::Key::Character("3".into()));
    assert_eq!(
        status,
        iced::event::Status::Captured,
        "the canvas must capture the '3' hotkey"
    );
    let _snap = sim.snapshot(&theme); // draw → mirror sync
    assert!(
        app.interaction_state.pcb_canvas.view_mode_3d_mirror.get(),
        "'3' must flip view_mode_3d and the canvas draw must mirror it for the app view"
    );

    // The tap also publishes through the message flow (the canvas
    // action layer) — drain and apply them like the runtime would.
    let messages: Vec<_> = sim.into_messages().collect();
    assert!(
        !messages.is_empty(),
        "the '3' hotkey must produce a message"
    );
    for msg in messages {
        drop(app.update(msg));
    }
}

#[test]
fn test_3d_viewport_mounts_mesh_shader_and_badge() {
    let (mut app, _) = Oxide::new();
    open_pcb(&mut app);
    app.interaction_state.pcb_canvas.gpu_render = true;
    // Drive the mirror contract the canvas `draw` keeps: 3D mode on,
    // orbit camera at the default trimetric (yaw π/4, pitch 0.615),
    // zoom 1.0, no pan.
    app.interaction_state
        .pcb_canvas
        .view_mode_3d_mirror
        .set(true);
    *app.interaction_state
        .pcb_canvas
        .camera_3d_state_mirror
        .borrow_mut() = (std::f32::consts::FRAC_PI_4, 0.615, 1.0, 0.0, 0.0);

    let mut ui = simulator(app.view(win_id(&app)));
    assert!(
        ui.find("3D VIEWPORT MODE (Altium / KiCad Parity)").is_ok(),
        "3D mode must mount the badge overlay above the mesh shader"
    );
    assert!(
        ui.find("Orbit: Drag with Middle/Right Mouse | Zoom: Mouse Wheel | Pan: Shift+Drag")
            .is_ok(),
        "the badge must teach the orbit/zoom/pan gestures (B1)"
    );
    assert!(
        ui.find("Hotkeys: '2' for 2D Layout Mode | '3' for 3D Viewport")
            .is_ok(),
        "the badge must teach the 2D/3D hotkeys"
    );
}

#[test]
fn test_3d_hotkey_2_returns_to_2d() {
    let (mut app, _) = Oxide::new();
    open_pcb(&mut app);
    app.interaction_state.pcb_canvas.gpu_render = true;

    // ONE simulator runtime (the canvas `State` lives in it): '3' flips
    // to 3D — the snapshot draw syncs the mirror — then '2' flips back
    // in the same runtime.
    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _warm = sim.snapshot(&theme); // warm: build the widget tree (else Ignored)
    sim.tap_key(iced::keyboard::Key::Character("3".into()));
    let _snap = sim.snapshot(&theme);
    assert!(
        app.interaction_state.pcb_canvas.view_mode_3d_mirror.get(),
        "'3' must flip to 3D viewport mode"
    );

    sim.tap_key(iced::keyboard::Key::Character("2".into()));
    let _snap = sim.snapshot(&theme);
    assert!(
        !app.interaction_state.pcb_canvas.view_mode_3d_mirror.get(),
        "'2' must flip view_mode_3d back to the 2D layout"
    );
}

/// Snapshot the full 3D viewport (mesh shader + badge) against a golden
/// — the pixels the B1 judge's bench measures.
#[test]
fn snapshot_3d_viewport() {
    const IOSEVKA_REGULAR: &[u8] = include_bytes!("../assets/fonts/Iosevka-Regular.ttf");
    const IOSEVKA_BOLD: &[u8] = include_bytes!("../assets/fonts/Iosevka-Bold.ttf");
    const ROBOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
    const ROBOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/Roboto-Bold.ttf");
    let settings = iced::Settings {
        fonts: vec![
            IOSEVKA_REGULAR.into(),
            IOSEVKA_BOLD.into(),
            ROBOTO_REGULAR.into(),
            ROBOTO_BOLD.into(),
            iced_aw::ICED_AW_FONT_BYTES.into(),
        ],
        default_font: iced::Font::with_name("Roboto"),
        ..iced::Settings::default()
    };

    let (mut app, _) = Oxide::new();
    open_pcb(&mut app);
    app.interaction_state.pcb_canvas.gpu_render = true;
    app.interaction_state
        .pcb_canvas
        .view_mode_3d_mirror
        .set(true);
    *app.interaction_state
        .pcb_canvas
        .camera_3d_state_mirror
        .borrow_mut() = (std::f32::consts::FRAC_PI_4, 0.615, 1.0, 0.0, 0.0);

    let win = win_id(&app);
    let theme = app.theme(win).unwrap_or(iced::Theme::Dark);
    let mut sim = Simulator::with_size(settings, iced::Size::new(1280.0, 800.0), app.view(win));
    let name = "3d_viewport";
    let golden = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/snapshots")
        .join(name);
    let snapshot = sim
        .snapshot(&theme)
        .unwrap_or_else(|e| panic!("3D viewport must snapshot: {e:?}"));
    assert!(
        snapshot
            .matches_image(golden.clone())
            .expect("golden image readable"),
        "surface {name} diverged from its golden PNG — delete the golden and re-run to re-baseline"
    );
    assert!(
        snapshot.matches_hash(golden).expect("golden hash readable"),
        "surface {name} diverged from its golden SHA-256"
    );
}

/// 3D MID DRC (H2H-PLAN B3, Altium `3DMID_DRC1..3_AD26`): two
/// overlapping footprints — the collision set must contain both, and
/// the mesh must tint their bodies red (the wgpu viewport's
/// `COLLISION_COLOR`).
#[test]
fn mid_drc_tints_colliding_bodies_in_the_mesh() {
    use oxide_app::pcb_canvas::mid_drc_collisions;
    use oxide_renderer::pcb3d::{BoardMeshOptions, build_board_mesh};

    let mut board = small_board();
    // U2 overlaps U1's pad-derived body: same position band, both top.
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U2".to_string(),
        value: "OVERLAP".to_string(),
        footprint_id: "Package_SO:SOIC-8".to_string(),
        position: Point::new(20.5, 15.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(-2.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "GND".to_string(),
            }),
            roundrect_ratio: 0.0,
        }],
        graphics: Vec::new(),
        bodies: Vec::new(),
            testpoint: Default::default(),
    });

    let colliding = mid_drc_collisions(&board);
    assert!(
        colliding.contains("U1") && colliding.contains("U2"),
        "overlapping bodies must collide: {colliding:?}"
    );

    const COLLISION_COLOR: [f32; 4] = [0.90, 0.28, 0.22, 1.0];
    let mesh = build_board_mesh(
        &board,
        &BoardMeshOptions {
            colliding: colliding.clone(),
            ..Default::default()
        },
    );
    let tinted = mesh
        .vertices
        .iter()
        .filter(|v| v.color == COLLISION_COLOR)
        .count();
    assert!(
        tinted > 0,
        "colliding bodies must tint red in the mesh (3DMID_DRC)"
    );

    // No collisions -> no tint (the default set tints nothing).
    let mesh_plain = build_board_mesh(&board, &BoardMeshOptions::default());
    assert!(
        mesh_plain
            .vertices
            .iter()
            .all(|v| v.color != COLLISION_COLOR),
        "an empty collision set must tint nothing"
    );
}

/// H2H-PLAN B3 body shapes: a footprint carrying library `Body3D`s
/// meshes them with their declared shape — `Cylinder` (electrolytic,
/// crystal) and `Dome` (LED, TO-92) produce geometry where the
/// pad-derived fallback would produce a box. The primitive maths
/// mirrors sculta's `make_cone`/`make_sphere`
/// (`reference/sculta/crates/sculta-core/src/primitives.rs`).
#[test]
fn library_body_shapes_mesh_cylinder_and_dome() {
    use oxide_renderer::pcb3d::{BoardMeshOptions, build_board_mesh};
    use oxide_types::bodies::{Body3D, BodyShape};

    let mut board = small_board();
    board.footprints[0].bodies.push(Body3D {
        shape: BodyShape::Cylinder,
        height_mm: 7.0,
        offset_z_mm: 0.0,
        top_color: [0.1, 0.1, 0.35, 1.0],
        side_color: [0.08, 0.08, 0.3, 1.0],
        outline: None,
    });
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "LED1".to_string(),
        value: "LED".to_string(),
        footprint_id: "LED_THT:LED-5x2".to_string(),
        position: Point::new(35.0, 5.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Thru,
            shape: PadShape::Circle,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.5, 1.5),
            drill: Some(oxide_types::pcb::DrillDef {
                diameter: 0.8,
                shape: String::new(),
            }),
            layers: vec!["TopCopper".to_string(), "BottomCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "GND".to_string(),
            }),
            roundrect_ratio: 0.0,
        }],
        graphics: Vec::new(),
        bodies: vec![Body3D {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Thru,
            shape: PadShape::Circle,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.5, 1.5),
            drill: Some(oxide_types::pcb::DrillDef {
                diameter: 0.8,
                shape: String::new(),
            }),
            layers: vec!["TopCopper".to_string(), "BottomCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "GND".to_string(),
            }),
            roundrect_ratio: 0.0,
        }],
        graphics: Vec::new(),
        bodies: vec![Body3D {
            shape: BodyShape::Dome,
            height_mm: 4.0,
            offset_z_mm: 0.0,
            top_color: [0.9, 0.1, 0.1, 1.0],
            side_color: [0.8, 0.1, 0.1, 1.0],
            outline: None,
        }],
    });

    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    // A cylinder body alone is ~segs*(side + 2 caps) faces; the dome
    // alone is ~segs*rings*2 triangles. Both must exist — count
    // vertices above the board plane carrying their library colours.
    let cylinder_verts = mesh
        .vertices
        .iter()
        .filter(|v| v.position[2] > 1.0 && v.color == [0.1, 0.1, 0.35, 1.0])
        .count();
    let dome_verts = mesh
        .vertices
        .iter()
        .filter(|v| v.position[2] > 1.0 && v.color == [0.9, 0.1, 0.1, 1.0])
        .count();
    assert!(
        cylinder_verts > 0,
        "Cylinder body must mesh with its library colour (got {cylinder_verts})"
    );
    assert!(
        dome_verts > 0,
        "Dome body must mesh with its library colour (got {dome_verts})"
    );
}

/// The `3DMID_DRC` golden (H2H-PLAN B3 outside judge): the 3D
/// viewport in collision state — two overlapping footprints, the
/// collision set driving the red body tint. Snapshot-pinned like the
/// other viewport goldens.
#[test]
fn snapshot_3d_mid_drc() {
    const IOSEVKA_REGULAR: &[u8] = include_bytes!("../assets/fonts/Iosevka-Regular.ttf");
    const IOSEVKA_BOLD: &[u8] = include_bytes!("../assets/fonts/Iosevka-Bold.ttf");
    const ROBOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
    const ROBOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/Roboto-Bold.ttf");
    let settings = iced::Settings {
        fonts: vec![
            IOSEVKA_REGULAR.into(),
            IOSEVKA_BOLD.into(),
            ROBOTO_REGULAR.into(),
            ROBOTO_BOLD.into(),
            iced_aw::ICED_AW_FONT_BYTES.into(),
        ],
        default_font: iced::Font::with_name("Roboto"),
        ..iced::Settings::default()
    };

    let (mut app, _) = Oxide::new();
    // Collision board: U1 + overlapping U2 (as in the tint test).
    let mut board = small_board();
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U2".to_string(),
        value: "OVERLAP".to_string(),
        footprint_id: "Package_SO:SOIC-8".to_string(),
        position: Point::new(20.5, 15.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(-2.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "GND".to_string(),
            }),
            roundrect_ratio: 0.0,
        }],
        graphics: Vec::new(),
        bodies: Vec::new(),
            testpoint: Default::default(),
    });
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("test_3d_mid_drc.snxpcb"),
        title: "test_3d_mid_drc.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    app.interaction_state.pcb_canvas.gpu_render = true;
    app.interaction_state
        .pcb_canvas
        .view_mode_3d_mirror
        .set(true);
    *app.interaction_state
        .pcb_canvas
        .camera_3d_state_mirror
        .borrow_mut() = (std::f32::consts::FRAC_PI_4, 0.615, 1.0, 0.0, 0.0);

    let win = win_id(&app);
    let theme = app.theme(win).unwrap_or(iced::Theme::Dark);
    let mut sim = Simulator::with_size(settings, iced::Size::new(1280.0, 800.0), app.view(win));
    let name = "3d_mid_drc";
    let golden = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/snapshots")
        .join(name);
    let snapshot = sim
        .snapshot(&theme)
        .unwrap_or_else(|e| panic!("3D MID DRC viewport must snapshot: {e:?}"));
    assert!(
        snapshot
            .matches_image(golden.clone())
            .expect("golden image readable"),
        "surface {name} diverged from its golden PNG — delete the golden and re-run to re-baseline"
    );
    assert!(
        snapshot.matches_hash(golden).expect("golden hash readable"),
        "surface {name} diverged from its golden SHA-256"
    );
}

/// Fly-through (H2H-PLAN B6): the 3D badge mounts the toggle, the
/// ticker advances the orbit yaw one frame per tick, and the view
/// reads the animated yaw while `flythrough` is on.
#[test]
fn test_flythrough_badge_toggle_and_ticker() {
    let (mut app, _) = Oxide::new();
    open_pcb(&mut app);
    app.interaction_state.pcb_canvas.gpu_render = true;
    app.interaction_state
        .pcb_canvas
        .view_mode_3d_mirror
        .set(true);
    *app.interaction_state
        .pcb_canvas
        .camera_3d_state_mirror
        .borrow_mut() = (std::f32::consts::FRAC_PI_4, 0.615, 1.0, 0.0, 0.0);

    // The badge's Fly-through toggle must be mounted (OFF state).
    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree
    assert!(
        sim.find("Fly-through: OFF — click to auto-orbit the board")
            .is_ok(),
        "the 3D badge must mount the fly-through toggle"
    );

    // Ticker: one tick advances the orbit yaw by exactly one frame.
    // (Drop the simulator first — it borrows `app` for the view.)
    drop(sim);
    let yaw0 = app.ui_state.flythrough_yaw;
    app.ui_state.flythrough = true;
    drop(app.update(Message::Ui(UiMsg::FlythroughTick)));
    assert!(
        (app.ui_state.flythrough_yaw - (yaw0 + 0.03)).abs() < 1e-6,
        "each tick must advance the orbit yaw by one frame"
    );

    // With the ticker on, the view reads the ANIMATED yaw — the badge
    // now shows the ON state. (The view mounts the 3D stack off the
    // mirror cell, so re-set it before the fresh simulator renders.)
    app.interaction_state
        .pcb_canvas
        .view_mode_3d_mirror
        .set(true);
    let mut sim = simulator(app.view(win_id(&app)));
    let _snap = sim.snapshot(&theme);
    assert!(
        sim.find("Fly-through: ON — click to stop").is_ok(),
        "the badge must reflect the running fly-through"
    );

    // Ticker off: a tick must NOT advance the yaw.
    drop(sim);
    app.ui_state.flythrough = false;
    let yaw_off = app.ui_state.flythrough_yaw;
    drop(app.update(Message::Ui(UiMsg::FlythroughTick)));
    assert!(
        (app.ui_state.flythrough_yaw - yaw_off).abs() < 1e-6,
        "a tick while off must not advance the yaw"
    );
}

/// OrCAD X 26.1 layer cycling (H2H-PLAN C6): Shift+PageUp/Down step
/// the active layer through the board's visible layers (wrapping),
/// and last-visibility recall restores the pre-cycle state.
#[test]
fn test_layer_cycling_and_last_visibility_recall() {
    use oxide_types::pcb::{LayerDef, PcbBoard};

    let mut board = PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(40.0, 0.0),
            Point::new(40.0, 30.0),
            Point::new(0.0, 30.0),
        ],
        ..PcbBoard::default()
    };
    board.layers = vec![
        LayerDef {
            id: 0,
            name: "F.Cu".to_string(),
            layer_type: "signal".to_string(),
        },
        LayerDef {
            id: 1,
            name: "In1.Cu".to_string(),
            layer_type: "plane".to_string(),
        },
        LayerDef {
            id: 2,
            name: "B.Cu".to_string(),
            layer_type: "signal".to_string(),
        },
    ];

    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("layer_cycle.snxpcb"),
        title: "layer_cycle.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(app.has_active_pcb());

    // First forward cycle with no active layer enters at the first
    // visible layer.
    drop(app.update(Message::Ui(UiMsg::CycleLayerForward)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("F.Cu"),
        "first forward cycle must enter at the first visible layer"
    );

    // Forward: F.Cu → In1.Cu → B.Cu → wrap F.Cu.
    drop(app.update(Message::Ui(UiMsg::CycleLayerForward)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("In1.Cu")
    );
    drop(app.update(Message::Ui(UiMsg::CycleLayerForward)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("B.Cu")
    );
    drop(app.update(Message::Ui(UiMsg::CycleLayerForward)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("F.Cu"),
        "cycling must wrap"
    );

    // Backward from F.Cu wraps to the last visible layer. The state
    // saved for recall is the PRE-cycle state (F.Cu).
    drop(app.update(Message::Ui(UiMsg::CycleLayerBackward)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("B.Cu"),
        "backward cycle from the first layer must wrap to the last"
    );

    // Last-visibility recall restores the state saved before the last
    // cycle (one-shot): F.Cu, not B.Cu.
    drop(app.update(Message::Ui(UiMsg::RecallLastLayerVisibility)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("F.Cu"),
        "recall must restore the pre-cycle layer"
    );
    // A second recall is a no-op — the saved state was consumed.
    drop(app.update(Message::Ui(UiMsg::RecallLastLayerVisibility)));
    assert_eq!(
        app.interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .as_deref(),
        Some("F.Cu"),
        "recall with no saved state must be a no-op"
    );
    assert!(
        app.ui_state.last_layer_state.is_none(),
        "recall is one-shot — the saved state must be consumed"
    );
}
