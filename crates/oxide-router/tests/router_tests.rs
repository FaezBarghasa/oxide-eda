//! Integration tests for oxide-router: Spatial Index, A*, Triangulation, Glossing, and Workflow.

use std::sync::Arc;
use uuid::Uuid;

use oxide_rules::ConstraintManager;
use oxide_types::pcb::{PcbBoard, Segment};
use oxide_types::schematic::Point;

use oxide_router::geometry::{BoundingBox, Point2D};
use oxide_router::interactive::InteractiveRouter;
use oxide_router::optimization::OptimizationEngine;
use oxide_router::topology::TopologicalAutorouter;
use oxide_router::{
    RouteSegment, RoutingMode, RoutingPath, RoutingResult, RoutingWorkflow, SegmentType,
    SpatialIndex, SpatialObjectType,
};

fn mock_board() -> PcbBoard {
    let mut board = PcbBoard {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        thickness: 1.6,
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 100.0),
            Point::new(0.0, 100.0),
        ],
        layers: Vec::new(),
        setup: None,
        nets: Vec::new(),
        footprints: Vec::new(),
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        texts: Vec::new(),
        flex_substacks: Vec::new(),
        flex_notes: Vec::new(),
        rooms: Vec::new(),
        xsignals: Vec::new(),
        pad_via_templates: Vec::new(),
        unions: Vec::new(),
        board_insight: Default::default(),
    };

    // Add track obstacle
    board.segments.push(Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(15.0, 10.0),
        end: Point::new(15.0, 20.0),
        width: 0.25,
        layer: "F.Cu".to_string(),
        net: 99,
    });

    board
}

#[test]
fn test_spatial_index_queries() {
    let board = mock_board();
    let index = SpatialIndex::build(&board);

    assert!(index.count() >= 1);

    let query_box = BoundingBox::new(Point2D::from_mm(14.0, 9.0), Point2D::from_mm(16.0, 21.0));
    let results = index.query_bbox(&query_box);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].object_type, SpatialObjectType::Track);

    // Collision check excluding net 99
    let collisions_excluded = index.check_collision(&query_box, &[99]);
    assert_eq!(collisions_excluded.len(), 0);

    // Collision check without excluding net 99
    let collisions = index.check_collision(&query_box, &[]);
    assert_eq!(collisions.len(), 1);
}

#[test]
fn test_interactive_astar_routing() {
    let board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());
    let mut router =
        InteractiveRouter::new(Arc::clone(&rules), Arc::new(SpatialIndex::build(&board)));

    let start = Point2D::from_mm(10.0, 15.0);
    let target = Point2D::from_mm(20.0, 15.0);

    let result = router.route_net(1, start, target);
    match result {
        RoutingResult::Success(path) => {
            assert_eq!(path.net_id, 1);
            assert!(!path.segments.is_empty());
            assert!(path.total_length > 9_000);
        }
        _ => panic!("Expected successful route"),
    }
}

#[test]
fn test_differential_pair_and_meander() {
    let board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());
    let mut router =
        InteractiveRouter::new(Arc::clone(&rules), Arc::new(SpatialIndex::build(&board)));

    router.mode = RoutingMode::DifferentialPair;
    let _ = router.start_routing(Point2D::from_mm(10.0, 10.0), 1, 0);
    let diff_segments = router.on_mouse_move(Point2D::from_mm(20.0, 10.0));

    assert!(!diff_segments.is_empty());
    // In diff pair mode, there should be pairs of segments (positive and negative tracks)
    assert_eq!(diff_segments.len() % 2, 0);

    // Meander / length tuning test
    router.mode = RoutingMode::LengthTuning;
    let meander_segments = router.on_mouse_move(Point2D::from_mm(20.0, 10.0));
    assert!(meander_segments.len() >= 3);
}

#[test]
fn test_cascade_push_and_shove() {
    let board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());
    let router = InteractiveRouter::new(Arc::clone(&rules), Arc::new(SpatialIndex::build(&board)));

    let start = Point2D::from_mm(10.0, 15.0);
    let end = Point2D::from_mm(20.0, 15.0);

    let (segments, pushes) = router.push_and_shove_with_displacements(start, end, 1, 0, 200);

    assert_eq!(segments.len(), 1);
    // Obstacle at (15.0, 10..20) should be detected and pushed
    assert!(!pushes.is_empty());
    assert!(pushes[0].displacement > 0);
}

#[test]
fn test_topological_triangulation_and_autoroute() {
    let mut board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());
    let spatial = Arc::new(SpatialIndex::build(&board));
    let mut autorouter = TopologicalAutorouter::new(rules, spatial);

    let _ = autorouter.build_topological_map(&board);
    assert!(
        !autorouter
            .topological_map
            .triangulation
            .triangles
            .is_empty()
    );

    let results = autorouter.route_board(&mut board, &[1, 2]);
    assert_eq!(results.len(), 2);
}

#[test]
fn test_optimization_glossing_and_loop_removal() {
    let rules = Arc::new(ConstraintManager::standard_default());
    let optimizer = OptimizationEngine::new(rules);
    let mut path = RoutingPath {
        net_id: 1,
        segments: vec![
            RouteSegment {
                start_point: Point2D::from_mm(0.0, 0.0),
                end_point: Point2D::from_mm(5.0, 0.0),
                width: 200,
                layer: 0,
                net_id: 1,
                segment_type: SegmentType::Straight,
            },
            RouteSegment {
                start_point: Point2D::from_mm(5.0, 0.0),
                end_point: Point2D::from_mm(10.0, 0.0),
                width: 200,
                layer: 0,
                net_id: 1,
                segment_type: SegmentType::Straight,
            },
        ],
        vias: Vec::new(),
        total_length: 10_000,
        layer_transitions: Vec::new(),
    };

    let gloss_res = optimizer.glossing.gloss_path(&mut path);
    assert_eq!(gloss_res.corners_removed, 1);
    assert_eq!(path.segments.len(), 1);
    assert_eq!(path.segments[0].start_point, Point2D::from_mm(0.0, 0.0));
    assert_eq!(path.segments[0].end_point, Point2D::from_mm(10.0, 0.0));
}

#[test]
fn test_end_to_end_routing_workflow() {
    let board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());

    let mut workflow = RoutingWorkflow::new(rules, board, vec![1, 2, 3]);
    let result = workflow.execute();

    assert_eq!(result.total_nets, 3);
    assert_eq!(result.routed_nets, 3);
    assert_eq!(result.failed_nets, 0);
    assert!(result.total_length > 0);
}

#[test]
fn test_ml_guided_astar_routing() {
    let board = mock_board();
    let spatial = SpatialIndex::build(&board);
    let start = Point2D::from_mm(10.0, 15.0);
    let target = Point2D::from_mm(20.0, 15.0);

    let ml_engine = oxide_ml::MlEngine::new(oxide_ml::MlConfig::default());
    let mut advisor = ml_engine.create_routing_advisor(4);

    let path = oxide_router::interactive::astar::find_astar_path_with_ml(
        &spatial,
        start,
        target,
        1,
        200,
        Some(&mut advisor),
    )
    .expect("valid route should be found");

    assert!(path.len() >= 2);
    assert_eq!(path[0], start);
    assert_eq!(*path.last().unwrap(), target);
}

#[test]
fn test_interactive_corner_mode_routing() {
    let board = mock_board();
    let rules = Arc::new(ConstraintManager::standard_default());
    let mut router =
        InteractiveRouter::new(Arc::clone(&rules), Arc::new(SpatialIndex::build(&board)));

    let start = Point2D::from_mm(10.0, 10.0);
    let target = Point2D::from_mm(20.0, 20.0);

    router.start_routing(start, 1, 0).expect("start routing");
    let segments = router.on_mouse_move(target);
    assert!(!segments.is_empty());

    // Cycle corner mode
    let next_mode = router.hotkey_cycle_corner_mode();
    assert_eq!(
        next_mode,
        oxide_router::interactive::CornerMode::FortyFiveArc
    );
    let segments_arc = router.on_mouse_move(target);
    assert!(!segments_arc.is_empty());
}

#[test]
fn test_bga_half_mm_escape_routing_and_shove_benchmark() {
    use std::time::Instant;

    let mut board = PcbBoard::default();
    let rules = Arc::new(ConstraintManager::hdi_advanced_default());

    // Construct a tight 0.50mm pitch 4x4 BGA matrix obstacle field
    let pitch_mm = 0.50;
    for r in 0..4 {
        for c in 0..4 {
            let px = 10.0 + c as f64 * pitch_mm;
            let py = 10.0 + r as f64 * pitch_mm;
            board.segments.push(Segment {
                uuid: Uuid::new_v4(),
                start: Point::new(px, py),
                end: Point::new(px + 0.1, py),
                width: 0.15,
                layer: "Top Layer".to_string(),
                net: (r * 4 + c + 1) as u32,
            });
        }
    }

    let spatial = Arc::new(SpatialIndex::build(&board));
    let mut router = InteractiveRouter::new(Arc::clone(&rules), Arc::clone(&spatial));

    // Route an escape channel through the 0.5mm pitch BGA corridor
    let start = Point2D::from_mm(9.5, 10.25);
    let target = Point2D::from_mm(12.0, 10.25);

    let t0 = Instant::now();
    router
        .start_routing(start, 99, 0)
        .expect("start 0.5mm BGA breakout routing");
    let escape_route = router.on_mouse_move(target);
    let elapsed = t0.elapsed();

    assert!(
        !escape_route.is_empty(),
        "Escape route must be generated through 0.5mm BGA corridor"
    );
    assert!(
        elapsed.as_millis() < 50,
        "Interactive A*/shove routing must solve in sub-50ms (took {:?})",
        elapsed
    );
}

#[test]
fn test_multilayer_astar_and_push_shove_isolation() {
    use oxide_router::interactive::astar::find_astar_path_on_layer;
    use oxide_router::interactive::conflict::PushAndShoveEngine;

    let mut board = PcbBoard::default();
    // Place a vertical barrier on F.Cu (layer 0) at x=15mm, y=9..11mm
    board.segments.push(Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(15.0, 9.0),
        end: Point::new(15.0, 11.0),
        width: 0.4,
        layer: "F.Cu".to_string(),
        net: 2,
    });

    let spatial = SpatialIndex::build(&board);
    let start = Point2D::from_mm(10.0, 10.0);
    let target = Point2D::from_mm(20.0, 10.0);

    // On layer 0 (F.Cu), A* must detour around y=5..15 (so >2 waypoints or y != 10mm)
    let path_l0 = find_astar_path_on_layer(&spatial, start, target, 1, 0, 250)
        .expect("A* on layer 0 should detour around F.Cu barrier");
    assert!(
        path_l0.iter().any(|p| (p.y - 10_000).abs() > 500),
        "Layer 0 route must detour around F.Cu obstacle"
    );

    // On layer 1 (In1.Cu), F.Cu obstacle is invisible so A* takes a straight path
    let path_l1 = find_astar_path_on_layer(&spatial, start, target, 1, 1, 250)
        .expect("A* on layer 1 should ignore F.Cu barrier");
    assert!(
        path_l1.iter().all(|p| (p.y - 10_000).abs() <= 100),
        "Layer 1 should route straight across without detouring: {path_l1:?}"
    );

    // Push-and-shove on layer 1 should not displace F.Cu obstacle
    let engine = PushAndShoveEngine::default();
    let pushes_l1 = engine.resolve_cascade_push_on_layer(&spatial, start, target, 1, 1, 200);
    assert!(
        pushes_l1.is_empty(),
        "Push-and-shove on In1.Cu must not push F.Cu segments"
    );

    // Push-and-shove on layer 0 must detect and push the F.Cu obstacle
    let pushes_l0 = engine.resolve_cascade_push_on_layer(&spatial, start, target, 1, 0, 200);
    assert!(
        !pushes_l0.is_empty(),
        "Push-and-shove on F.Cu must push F.Cu segment"
    );
}
