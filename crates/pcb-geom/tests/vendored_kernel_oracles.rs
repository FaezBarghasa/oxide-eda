use pcb_geom::vendor_bridge::{boolean, oxide_constraints, sculta_primitives};

#[test]
fn vendored_sculta_boolean_cuts_real_mounting_hole_in_pcb_plate() {
    let plate = sculta_primitives::make_box(40.0, 30.0, 1.6, 1);
    let hole = sculta_primitives::make_cylinder(1.6, 4.0, 24, 2);
    let result = boolean::boolean_op(&plate, &hole, boolean::BoolOp::Difference, None, 3)
        .expect("sculta boolean difference must succeed");

    let v_plate = plate.signed_volume().abs();
    let v_hole_expected = std::f64::consts::PI * 1.6_f64.powi(2) * 1.6_f64;
    let v_res = result.signed_volume().abs();

    assert!(v_res > 0.0, "resulting mesh must have positive volume");
    assert!(
        v_res < v_plate,
        "hole cut must reduce volume: {v_res} >= {v_plate}"
    );
    let expected = v_plate - v_hole_expected;
    let rel_err = (v_res - expected).abs() / expected;
    assert!(
        rel_err < 0.05,
        "boolean volume error too high: res={v_res:.3}, expected={expected:.3}, rel_err={rel_err:.4}"
    );
}

#[test]
fn vendored_oxide_constraints_builds_and_partitions_2d_system() {
    let mut sys = oxide_constraints::system::System::new();
    let x1 = sys.add_param(0.0, false);
    let y1 = sys.add_param(0.0, false);
    let x2 = sys.add_param(10.0, false);
    let y2 = sys.add_param(0.0, false);
    let d = sys.add_param(10.0, true);
    let p1 = oxide_constraints::geo::Point::new(x1, y1);
    let p2 = oxide_constraints::geo::Point::new(x2, y2);
    sys.add_constraint(std::rc::Rc::new(
        oxide_constraints::constraints::point_line::P2PDistance::new(p1, p2, d),
    ));

    let subs = sys.partition();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].constraints().len(), 1);
}
