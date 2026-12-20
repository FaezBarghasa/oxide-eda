//! `3d_frame_orbit` — H2H-PLAN Phase B1 judge: **orbit/pan/zoom p99 <
//! 16 ms (60 fps)** on the spine board.
//!
//! An orbit frame is what the GUI 3D viewport does per pointer-move:
//! rebuild the camera uniform from yaw/pitch, write it to the GPU, and
//! draw the uploaded board mesh. The mesh is static (uploaded once, like
//! the GUI path's generation-gated upload) — only the camera moves, which
//! is exactly the interactive case the 60 fps budget is written for.
//!
//! `cargo bench -p oxide-gfx -- 3d_frame_orbit` runs the criterion bench;
//! `tests/orbit_p99_test.rs` is the judge gate that prints and asserts
//! the p99. Both need a Vulkan adapter: GitHub's headless runners
//! provide lavapipe (mesa-vulkan-drivers); this machine has an RTX 4060.

use criterion::{Criterion, criterion_group, criterion_main};

#[path = "../tests/common/orbit.rs"]
mod orbit;
use orbit::OrbitState;

fn bench_3d_frame_orbit(c: &mut Criterion) {
    let mut state = OrbitState::new();
    c.bench_function("3d_frame_orbit", |b| {
        b.iter(|| state.orbit_frame());
    });
}

criterion_group!(benches, bench_3d_frame_orbit);
criterion_main!(benches);
