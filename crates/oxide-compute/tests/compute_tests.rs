use oxide_compute::{
    BackendPreference, CongestionMapGenerator, CpuBackend, GpuBBox, GpuDrcChecker, GpuTrack,
    ThermalSimulator, create_backend,
};

#[test]
fn test_cpu_drc_detection() {
    let backend = Box::new(CpuBackend::new());
    let mut checker = GpuDrcChecker::new(backend);

    let objects = vec![
        GpuBBox {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 100.0,
            max_y: 100.0,
            layer: 1,
            net_id: 1,
            object_type: 0,
            object_id: 10,
        },
        GpuBBox {
            min_x: 110.0,
            min_y: 0.0,
            max_x: 200.0,
            max_y: 100.0,
            layer: 1,
            net_id: 2, // Different net
            object_type: 0,
            object_id: 20,
        },
        GpuBBox {
            min_x: 300.0,
            min_y: 0.0,
            max_x: 400.0,
            max_y: 100.0,
            layer: 1,
            net_id: 3,
            object_type: 0,
            object_id: 30,
        },
    ];

    // Distance between obj 10 and 20 is 10.0 (110 - 100). Clearance rule is 20.0 -> violation!
    // Distance between obj 20 and 30 is 100.0 (300 - 200). Clearance rule is 20.0 -> OK.
    let violations = checker
        .check_clearance(&objects, 20.0)
        .expect("DRC check failed");
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].obj_a, 10);
    assert_eq!(violations[0].obj_b, 20);
    assert!((violations[0].distance - 10.0).abs() < 1e-3);
}

#[test]
fn test_cpu_thermal_simulation() {
    let backend = Box::new(CpuBackend::new());
    let mut sim = ThermalSimulator::new(backend, 32, 32);

    let mut power_map = vec![0.0f32; 32 * 32];
    let material_map = vec![0u32; 32 * 32]; // all FR4

    // Place a heat source at center (16, 16)
    power_map[16 * 32 + 16] = 100.0;

    let res = sim
        .simulate(&power_map, &material_map, 50)
        .expect("Thermal sim failed");
    assert!(res.max_temp > 25.0);
    assert_eq!(res.grid_width, 32);
    assert_eq!(res.grid_height, 32);
}

/// X1 judge (Plan-3) — the delusional target with teeth: a full-board
/// transient thermal map (256×256) in **< 1 s**. Three realistic sources
/// (centre regulator, corner MCU, PHY); Auto backend picks the GPU when
/// an adapter exists and the CPU otherwise — both must fit the gate.
#[test]
fn full_board_256x256_transient_completes_under_one_second() {
    let backend = create_backend(BackendPreference::Auto);
    let mut sim = ThermalSimulator::new(backend, 256, 256);

    let mut power_map = vec![0.0f32; 256 * 256];
    power_map[128 * 256 + 128] = 5.0; // centre regulator
    power_map[64 * 256 + 64] = 2.5; // corner MCU
    power_map[192 * 256 + 192] = 1.5; // PHY
    let material_map = vec![0u32; 256 * 256]; // all FR4

    let started = std::time::Instant::now();
    let res = sim
        .simulate(&power_map, &material_map, 200)
        .expect("256×256 transient thermal sim failed");
    let elapsed = started.elapsed();
    // Baseline for benchmark_results.json ▸ stress_suite (CI shows it
    // with --nocapture; the gate below is the assertion that matters).
    eprintln!("thermal_256x256_transient: {:.3} s", elapsed.as_secs_f64());

    assert!(
        res.max_temp > 25.0,
        "the sources must raise the board temperature"
    );
    assert_eq!(res.grid_width, 256);
    assert_eq!(res.grid_height, 256);
    assert!(
        elapsed.as_secs_f64() < 1.0,
        "full-board 256×256 transient took {:.3} s — X1 gate is < 1 s",
        elapsed.as_secs_f64()
    );
}

#[test]
fn test_cpu_congestion_map() {
    let backend = Box::new(CpuBackend::new());
    let mut generator = CongestionMapGenerator::new(backend, 20, 20, 10.0);

    let tracks = vec![
        GpuTrack {
            x0: 10.0,
            y0: 10.0,
            x1: 50.0,
            y1: 10.0,
            layer: 0,
            width: 1.0,
            net_id: 1,
            _pad: 0,
        },
        GpuTrack {
            x0: 20.0,
            y0: 0.0,
            x1: 20.0,
            y1: 50.0,
            layer: 0,
            width: 1.0,
            net_id: 2,
            _pad: 0,
        },
    ];

    let result = generator
        .compute_congestion(&tracks)
        .expect("Congestion mapping failed");
    assert!(result.max_density >= 2); // intersection at (2, 1) has both tracks
}

#[test]
fn test_auto_backend_factory() {
    let backend = create_backend(BackendPreference::Auto);
    assert!(backend.supports_compute());
}
