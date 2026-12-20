//! B1 judge gate: orbit p99 < 16 ms (60 fps) + spine-board first frame
//! < 100 ms. The bench (`benches/3d_frame_orbit.rs`) tracks the same
//! path for regression; this test is the pass/fail judge.

#[path = "common/orbit.rs"]
mod orbit;
use orbit::OrbitState;
use std::time::Instant;

/// The judge: 30 warm-up frames, then 300 orbit frames (a full turn at
/// 1.5°/frame); p99 must be < 16 ms (60 fps).
#[test]
fn orbit_p99_under_16ms() {
    let mut state = OrbitState::new();
    for _ in 0..30 {
        state.orbit_frame();
    }
    let mut times: Vec<f64> = Vec::with_capacity(300);
    for _ in 0..300 {
        let t0 = Instant::now();
        state.orbit_frame();
        times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p99 = times[(times.len() as f64 * 0.99) as usize];
    let mean: f64 = times.iter().sum::<f64>() / times.len() as f64;
    eprintln!("[3d_frame_orbit] p99 = {p99:.2} ms, mean = {mean:.2} ms");
    assert!(
        p99 < 16.0,
        "orbit p99 {p99:.2} ms >= 16 ms — the B1 60 fps budget is broken"
    );
}

/// B1 ambition: spine-board **first frame < 100 ms**.
///
/// Device creation is a *startup* cost in the GUI — the 3D viewport
/// shares iced's wgpu device, so it is not part of the first frame.
/// It is timed here anyway (reported, not asserted) so the cold-start
/// number stays visible; the assertion covers the first *draw*: mesh
/// already uploaded, camera rebuilt, frame submitted.
#[test]
fn first_frame_under_100ms() {
    let t_setup = Instant::now();
    let mut state = OrbitState::new();
    let setup_ms = t_setup.elapsed().as_secs_f64() * 1000.0;
    let t0 = Instant::now();
    state.orbit_frame();
    let frame_ms = t0.elapsed().as_secs_f64() * 1000.0;
    eprintln!("[3d_frame_orbit] first frame = {frame_ms:.2} ms (setup = {setup_ms:.2} ms)");
    assert!(
        frame_ms < 100.0,
        "spine-board first frame {frame_ms:.2} ms >= 100 ms"
    );
}
