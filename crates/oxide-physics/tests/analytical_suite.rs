use oxide_physics::analytical::{
    PhysicsCheckStatus, classify_with_warning_band, ipc2152_baseline_width_mm,
    liang_barsky_crosses_slot, microstrip_z0_and_diff, parallel_crosstalk_next_fext,
    pdn_target_z_and_srf, via_inductance_and_ampacity,
};

#[test]
fn prototype_4_layer_usbc_analytical_physics_checks() {
    // H = 0.11 mm, T = 35 um = 0.035 mm, er = 4.2, W = 0.15 mm, S = 0.15 mm
    let ms = microstrip_z0_and_diff(0.15, 0.15, 0.11, 0.035, 4.2);
    assert!((ms.z0_ohm - 56.6).abs() < 3.0, "z0={}", ms.z0_ohm);
    assert!(
        (ms.z_diff_ohm - 98.6).abs() < 5.0,
        "z_diff={}",
        ms.z_diff_ohm
    );
    assert_eq!(
        classify_with_warning_band(ms.z_diff_ohm, 90.0, 0.15),
        PhysicsCheckStatus::Pass
    );

    // 0.30 mm drill, h = 1.6 mm, 25 um plating, 10 C rise
    let (l_via, amp) = via_inductance_and_ampacity(1.6, 0.30, 0.025, 10.0);
    assert!((l_via - 1.299).abs() < 0.05, "l_via={l_via}");
    assert!((amp - 1.80).abs() < 0.2, "amp={amp}");

    // 1 A, 10 C rise, 1 oz copper (0.035 mm)
    let w_mm = ipc2152_baseline_width_mm(1.0, 10.0, 0.035);
    assert!((w_mm - 0.286).abs() < 0.03, "w_mm={w_mm}");

    // Crosstalk sample pair
    let (next, fext) = parallel_crosstalk_next_fext(55.0, 45.0, 25.0, 0.5, 168.8);
    assert!(next > 0.01 && next < 0.03, "next={next}");
    assert!(fext > 0.0 && fext < 0.02, "fext={fext}");

    // PDN target Z (3.3 V @ 3% = 99 mV, 250 mA step -> 396 mOhm) & 100nF/0.6nH SRF
    let (z_target, srf) = pdn_target_z_and_srf(0.099, 0.250, 100e-9, 0.6e-9);
    assert!((z_target - 0.396).abs() < 0.005);
    assert!((srf - 20.54e6).abs() < 1e6, "srf={srf}");

    // Liang-Barsky split-plane clipping
    assert!(liang_barsky_crosses_slot(
        0.0, 5.0, 20.0, 5.0, 8.0, 2.0, 12.0, 8.0
    ));
    assert!(!liang_barsky_crosses_slot(
        0.0, 0.0, 20.0, 0.0, 8.0, 2.0, 12.0, 8.0
    ));
}
