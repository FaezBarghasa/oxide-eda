use super::*;
use oxide_types::pcb::{Footprint, LayerDef, Pad, Point, Segment, Via};

fn two_layer_board() -> PcbBoard {
    PcbBoard {
        thickness: 1.6,
        layers: vec![
            LayerDef {
                id: 0,
                name: "F.Cu".into(),
                layer_type: "signal".into(),
            },
            LayerDef {
                id: 1,
                name: "B.Cu".into(),
                layer_type: "signal".into(),
            },
        ],
        outline: vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 50.0, y: 0.0 },
            Point { x: 50.0, y: 40.0 },
            Point { x: 0.0, y: 40.0 },
        ],
        ..Default::default()
    }
}

#[test]
fn empty_board_yields_empty_mesh() {
    let board = PcbBoard::default();
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    assert!(
        mesh.is_empty(),
        "a board with nothing on it meshes to nothing"
    );
}

#[test]
fn substrate_slab_covers_the_outline() {
    let board = two_layer_board();
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    assert!(!mesh.is_empty());
    assert_eq!(mesh.indices.len() % 3, 0, "triangle-list indices");
    // Substrate top face spans the outline: some vertex near (50,40,+0.8).
    let has_top_corner = mesh.vertices.iter().any(|v| {
        (v.position[0] - 50.0).abs() < 0.01
            && (v.position[1] - 40.0).abs() < 0.01
            && (v.position[2] - 0.8).abs() < 0.01
    });
    assert!(
        has_top_corner,
        "substrate must extrude the outline to ±thickness/2"
    );
    // Top-face vertices carry +Z normals.
    let top_normals = mesh
        .vertices
        .iter()
        .filter(|v| v.normal == [0.0, 0.0, 1.0])
        .count();
    assert!(top_normals >= 2, "top cap needs +Z normals");
}

#[test]
fn smd_pad_lands_on_its_signal_layer_z() {
    let mut board = two_layer_board();
    board.footprints.push(Footprint {
        reference: "U1".into(),
        position: Point { x: 25.0, y: 20.0 },
        pads: vec![Pad {
            number: "1".into(),
            pad_type: oxide_types::pcb::PadType::Smd,
            shape: oxide_types::pcb::PadShape::Rect,
            position: Point { x: 0.0, y: 0.0 },
            size: Point { x: 2.0, y: 1.0 },
            layers: vec!["F.Cu".into()],
            ..Default::default()
        }],
        ..Default::default()
    });
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    // F.Cu is the first signal layer → z = +t/2 = 0.8 (outer copper
    // sits ON the surface — real-stackup semantics).
    let expected_z = 0.8;
    let has_copper = mesh.vertices.iter().any(|v| {
        v.normal == [0.0, 0.0, 1.0]
            && (v.position[2] as f64 - (expected_z + 0.0175)).abs() < 1e-3
            && (v.position[0] - 25.0).abs() < 1.1
    });
    assert!(has_copper, "SMD pad copper must sit at its layer's Z");
}

#[test]
fn thru_pad_spans_the_copper_range() {
    let mut board = two_layer_board();
    board.footprints.push(Footprint {
        reference: "J1".into(),
        position: Point { x: 10.0, y: 10.0 },
        pads: vec![Pad {
            number: "1".into(),
            pad_type: oxide_types::pcb::PadType::Thru,
            shape: oxide_types::pcb::PadShape::Circle,
            position: Point { x: 0.0, y: 0.0 },
            size: Point { x: 1.6, y: 1.6 },
            layers: vec!["F.Cu".into(), "B.Cu".into()],
            ..Default::default()
        }],
        ..Default::default()
    });
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    let near = |v: &oxide_gfx::pipeline::mesh::MeshVertex| {
        (v.position[0] - 10.0).abs() < 1.0 && (v.position[1] - 10.0).abs() < 1.0
    };
    let zmin = mesh
        .vertices
        .iter()
        .filter(|v| near(v))
        .map(|v| v.position[2] as f64)
        .fold(f64::MAX, f64::min);
    let zmax = mesh
        .vertices
        .iter()
        .filter(|v| near(v))
        .map(|v| v.position[2] as f64)
        .fold(f64::MIN, f64::max);
    let zspan = zmax - zmin;
    assert!(
        zspan > 0.5,
        "thru barrel must span both layers (got {zspan})"
    );
}

#[test]
fn track_ribbon_lands_on_its_layer() {
    let mut board = two_layer_board();
    board.segments.push(Segment {
        start: Point { x: 5.0, y: 5.0 },
        end: Point { x: 45.0, y: 5.0 },
        width: 0.25,
        layer: "B.Cu".into(),
        ..Default::default()
    });
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    // B.Cu is the last signal layer → z = -t/2 = -0.8 (surface copper).
    let has_bottom_copper = mesh.vertices.iter().any(|v| {
        (v.position[2] as f64 - (-0.8 - 0.0175)).abs() < 1e-3 && (v.position[0] - 5.0).abs() < 5.0
    });
    assert!(has_bottom_copper, "track copper must sit at its layer's Z");
}

#[test]
fn via_barrel_is_meshed_when_enabled() {
    let mut board = two_layer_board();
    board.vias.push(Via {
        position: Point { x: 25.0, y: 20.0 },
        diameter: 0.6,
        drill: 0.3,
        layers: vec!["F.Cu".into(), "B.Cu".into()],
        ..Default::default()
    });
    let on = build_board_mesh(
        &board,
        &BoardMeshOptions {
            include_vias: true,
            ..Default::default()
        },
    );
    let off = build_board_mesh(
        &board,
        &BoardMeshOptions {
            include_vias: false,
            ..Default::default()
        },
    );
    assert!(
        on.vertices.len() > off.vertices.len(),
        "vias add barrel geometry"
    );
    // Cylinder side wall: 12 segments × 4 verts = 48 side verts at the via.
    let barrel_verts = on
        .vertices
        .iter()
        .filter(|v| (v.position[0] - 25.0).abs() < 0.5 && (v.position[1] - 20.0).abs() < 0.5)
        .count();
    assert!(
        barrel_verts >= 12,
        "via barrel must exist (found {barrel_verts})"
    );
}

#[test]
fn board_bounds_covers_placed_entities() {
    let mut board = two_layer_board();
    board.footprints.push(Footprint {
        reference: "U9".into(),
        position: Point { x: 48.0, y: 38.0 },
        pads: vec![Pad {
            position: Point { x: 1.0, y: 1.0 },
            size: Point { x: 1.0, y: 1.0 },
            ..Default::default()
        }],
        ..Default::default()
    });
    let (x0, y0, x1, y1) = board_bounds(&board).expect("bounds");
    assert!(
        x1 >= 49.0 && y1 >= 39.0,
        "pad world position must extend bounds"
    );
    assert!(x0 <= 0.0 && y0 <= 0.0, "outline anchors the low corner");
}

#[test]
fn carrier_footprint_enclosing_two_parts_is_skipped() {
    let mut board = two_layer_board();
    board.footprints.push(Footprint {
        uuid: uuid::Uuid::now_v7(),
        reference: "U_CARRIER".into(),
        layer: "Top Layer".into(),
        position: Point { x: 25.0, y: 20.0 },
        pads: vec![
            Pad {
                position: Point { x: -15.0, y: -15.0 },
                size: Point { x: 1.5, y: 1.5 },
                ..Default::default()
            },
            Pad {
                position: Point { x: 15.0, y: 15.0 },
                size: Point { x: 1.5, y: 1.5 },
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    board.footprints.push(Footprint {
        uuid: uuid::Uuid::now_v7(),
        reference: "R1".into(),
        layer: "Top Layer".into(),
        position: Point { x: 20.0, y: 20.0 },
        ..Default::default()
    });
    board.footprints.push(Footprint {
        uuid: uuid::Uuid::now_v7(),
        reference: "R2".into(),
        layer: "Top Layer".into(),
        position: Point { x: 30.0, y: 20.0 },
        ..Default::default()
    });
    let with_bodies = build_board_mesh(
        &board,
        &BoardMeshOptions {
            include_bodies: true,
            ..Default::default()
        },
    );
    let without_carrier = {
        let mut b = board.clone();
        b.footprints.retain(|fp| fp.reference != "U_CARRIER");
        build_board_mesh(
            &b,
            &BoardMeshOptions {
                include_bodies: true,
                ..Default::default()
            },
        )
    };
    let carrier_box_verts = with_bodies
        .vertices
        .iter()
        .filter(|v| v.position[2] > 0.9)
        .count();
    let inner_box_verts = without_carrier
        .vertices
        .iter()
        .filter(|v| v.position[2] > 0.9)
        .count();
    assert_eq!(
        carrier_box_verts, inner_box_verts,
        "carrier enclosing >= 2 parts must not emit a fallback slab"
    );
}

#[test]
fn resolve_layer_z_handles_altium_and_kicad_aliases() {
    let mut z_map = std::collections::HashMap::new();
    z_map.insert("F.Cu".to_string(), 0.8);
    assert_eq!(super::resolve_layer_z(&z_map, "F.Cu", 1.6), Some(0.8));
    assert_eq!(super::resolve_layer_z(&z_map, "f.cu", 1.6), Some(0.8));
    assert_eq!(super::resolve_layer_z(&z_map, "Top Layer", 1.6), Some(0.8));
    assert_eq!(
        super::resolve_layer_z(&z_map, "Bottom Layer", 1.6),
        Some(-0.8)
    );
    assert_eq!(super::resolve_layer_z(&z_map, "Top Overlay", 1.6), None);
    assert_eq!(super::resolve_layer_z(&z_map, "Top Paste", 1.6), None);
    assert_eq!(super::resolve_layer_z(&z_map, "Top Solder", 1.6), None);
}

#[test]
fn altium_top_bottom_layer_tracks_emit_copper() {
    let mut board = PcbBoard::default();
    board.thickness = 1.6;
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 0,
        name: "Top Layer".into(),
        layer_type: "copper".into(),
    });
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 1,
        name: "Bottom Layer".into(),
        layer_type: "copper".into(),
    });
    board.segments.push(Segment {
        start: Point { x: 0.0, y: 0.0 },
        end: Point { x: 20.0, y: 0.0 },
        width: 0.5,
        layer: "Top Layer".into(),
        ..Default::default()
    });
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    let copper_verts = mesh
        .vertices
        .iter()
        .filter(|v| (v.position[2] - 0.8).abs() < 0.1)
        .count();
    assert!(
        copper_verts > 0,
        "Altium 'Top Layer' track must emit copper vertices on +thickness/2"
    );
}

#[test]
fn degenerate_zero_length_tracks_are_skipped() {
    let mut board = PcbBoard::default();
    board.thickness = 1.6;
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 0,
        name: "Top Layer".into(),
        layer_type: "copper".into(),
    });
    let empty_mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    board.segments.push(Segment {
        start: Point { x: 0.0, y: 0.0 },
        end: Point { x: 0.0, y: 0.0 },
        width: 0.25,
        layer: "Top Layer".into(),
        ..Default::default()
    });
    let with_zero = build_board_mesh(&board, &BoardMeshOptions::default());
    assert_eq!(
        with_zero.vertices.len(),
        empty_mesh.vertices.len(),
        "zero-length (0,0)->(0,0) track must not emit stray origin geometry"
    );
}

#[test]
fn castellated_pad_clipped_to_outline() {
    let mut board = PcbBoard::default();
    board.thickness = 1.6;
    board.outline = vec![
        Point { x: 0.0, y: 0.0 },
        Point { x: 20.0, y: 0.0 },
        Point { x: 20.0, y: 10.0 },
        Point { x: 0.0, y: 10.0 },
    ];
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 0,
        name: "F.Cu".into(),
        layer_type: "signal".into(),
    });
    board.footprints.push(Footprint {
        uuid: uuid::Uuid::now_v7(),
        reference: "J1".into(),
        layer: "F.Cu".into(),
        position: Point { x: 10.0, y: 0.0 },
        pads: vec![Pad {
            pad_type: oxide_types::pcb::PadType::Thru,
            size: Point { x: 2.0, y: 2.0 },
            drill: Some(oxide_types::pcb::DrillDef {
                diameter: 1.0,
                shape: "circle".into(),
            }),
            ..Default::default()
        }],
        ..Default::default()
    });
    let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
    let min_y = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_y >= -0.01,
        "castellated pad must clip flush to outline y=0.0, got min_y={min_y}"
    );
}
