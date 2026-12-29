use oxide_3d_model_importer::step::nurbs::{
    MAX_NURBS_DEGREE, NurbsSurface, basis_and_derivatives, expand_step_knots,
};
use oxide_3d_model_importer::step::p21::{MAX_STEP_BYTES, MAX_STEP_ENTITIES, inspect_step_report};

#[test]
fn step_report_extracts_schema_units_and_products() {
    let step = r#"
ISO-10303-21;
HEADER;
FILE_SCHEMA(('AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF'));
ENDSEC;
DATA;
#1=PRODUCT('PCB_Encl','PCB_Encl','',(#2));
#2=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));
#3=B_SPLINE_SURFACE_WITH_KNOTS('',3,3,(),(),(),(),(),(),(),(),.UNSPECIFIED.);
ENDSEC;
END-ISO-10303-21;
"#;
    let report = inspect_step_report(step);
    assert_eq!(
        report.schema,
        "AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF"
    );
    assert!((report.unit_scale_mm - 1000.0).abs() < 1e-6);
    assert_eq!(report.products, vec!["PCB_Encl".to_string()]);
    assert_eq!(
        report.skipped_faces.get("B_SPLINE_SURFACE_WITH_KNOTS"),
        Some(&1)
    );
    assert!(!report.is_watertight);
    assert!(MAX_STEP_BYTES == 32 * 1024 * 1024);
    assert!(MAX_STEP_ENTITIES == 500_000);
}

#[test]
fn nurbs_from_step_knots_and_fourth_derivative() {
    assert_eq!(MAX_NURBS_DEGREE, 25);
    let knots = expand_step_knots(&[6, 6], &[0.0, 1.0]).expect("valid degree-5 knots");
    assert_eq!(knots.len(), 12);

    // Degree-5 Bezier basis: sum of 0th derivatives = 1.0, sum of higher derivatives = 0.0.
    let ders = basis_and_derivatives(5, 0.37, 5, 4, &knots);
    let sum0: f32 = ders[0].iter().sum();
    assert!((sum0 - 1.0).abs() < 1e-5, "sum0={sum0}");
    for k in 1..=4 {
        let sumk: f32 = ders[k].iter().sum();
        assert!(sumk.abs() < 1e-3, "sum{k}={sumk}");
    }

    let surf = NurbsSurface::from_step_knots(
        1,
        1,
        &[2, 2],
        &[0.0, 1.0],
        &[2, 2],
        &[0.0, 1.0],
        vec![
            vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
            vec![[10.0, 0.0, 0.0], [10.0, 10.0, 0.0]],
        ],
        None,
    )
    .expect("valid bilinear surface");
    assert!((surf.eval(0.5, 0.5)[0] - 5.0).abs() < 1e-5);
}
