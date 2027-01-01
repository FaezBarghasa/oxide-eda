//! Integration fuzz, determinism, and 200-component Tier-B cache benchmark tests
//! for `OxideEnv` (`crates/oxide-ai/src/harness.rs`).

use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use oxide_ai::harness::{EnvConfig, ErrorKind, OxideAction, OxideEnv};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "oxide_ai_fuzz_{label}_{}_{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_small_project(dir: &std::path::Path) {
    std::fs::write(
        dir.join("stackup.oxmat"),
        "#!aeda/2 u=100um\naspect stackup for board.stackup {\n  prepreg_height = 0.11 mm\n  copper_outer = 0.035 mm\n  er = 4.2\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("buck.oxmod"),
        "#!aeda/2 u=100um\naspect iface for module.buck {\n  ports = VIN,VOUT,GND\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("buck.therm.oxsim"),
        "#!aeda/2 u=100um\naspect thermal for module.buck.sw {\n  i_rms = 2.0 A\n  width = 0.10 mm\n  max_dt = 20.0\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("buck.oxpcb"),
        "#!aeda/2 u=100um\naspect pcb for module.buck.sw {\n  target_z0 = 50.0\n  width = 0.22 mm\n  spacing = 0.20 mm\n  z0_tol_pct = 10.0\n}\n",
    )
    .unwrap();
}

fn write_200_component_project(dir: &std::path::Path) {
    std::fs::write(
        dir.join("stackup.oxmat"),
        "#!aeda/2 u=100um\naspect stackup for board.stackup {\n  prepreg_height = 0.11 mm\n  copper_outer = 0.035 mm\n  er = 4.2\n}\n",
    )
    .unwrap();

    // 200 distinct modules/components across 10 shards (20 aspects per shard).
    for shard_idx in 0..10 {
        let mut content = String::from("#!aeda/2 u=100um\n");
        for local_idx in 0..20 {
            let n = shard_idx * 20 + local_idx;
            content.push_str(&format!(
                "aspect thermal for comp.u{n:03} {{\n  i_rms = 1.0 A\n  width = 0.40 mm\n  max_dt = 25.0\n}}\n"
            ));
        }
        std::fs::write(
            dir.join(format!("bank_{shard_idx:02}.therm.oxsim")),
            content,
        )
        .unwrap();
    }
}

#[test]
fn hundred_random_rollouts_zero_panics_zero_invalid_masked_and_deterministic_replay() {
    let dir = make_temp_dir("100_rollouts");
    write_small_project(&dir);

    let widths = ["0.05 mm", "0.20 mm", "0.35 mm", "0.80 mm", "1.20 mm"];
    let mut total_steps = 0usize;
    let mut invalid_masked = 0usize;
    let start = Instant::now();

    for rollout in 0..100u64 {
        let mut rng = SplitMix64(0xAEDA_2026_0000 + rollout);
        let mut env = OxideEnv::open(
            &dir,
            EnvConfig {
                max_steps: 24,
                ..Default::default()
            },
        )
        .expect("open env");

        // Verify scoped_keys prevents collision when `module.buck.sw` appears in
        // both `buck.therm.oxsim` (has `i_rms`) and `buck.oxpcb` (has `target_z0`).
        let init_mask = env.valid_action_mask();
        assert!(init_mask.contains_scoped_key("buck.therm.oxsim", "module.buck.sw", "i_rms"));
        assert!(!init_mask.contains_scoped_key("buck.oxpcb", "module.buck.sw", "i_rms"));
        assert!(init_mask.contains_scoped_key("buck.oxpcb", "module.buck.sw", "target_z0"));
        assert!(!init_mask.contains_scoped_key("buck.therm.oxsim", "module.buck.sw", "target_z0"));

        let mut actions = Vec::new();
        let mut hashes_a = Vec::new();
        let _ = env.step(OxideAction::Checkpoint { tag: "c0".into() });

        for _ in 0..16 {
            let mask = env.valid_action_mask();
            let action = match rng.next_u64() % 4 {
                0 => {
                    let s = &mask.valid_shards[(rng.next_u64() as usize) % mask.valid_shards.len()];
                    OxideAction::ReadShard { shard: s.clone() }
                }
                1 | 2 => {
                    let candidates: Vec<(&String, &String, &String)> = mask
                        .scoped_keys
                        .iter()
                        .flat_map(|(shard, by_sid)| {
                            by_sid.iter().flat_map(move |(sid, keys)| {
                                keys.iter()
                                    .filter(|k| k.as_str() == "width")
                                    .map(move |k| (shard, sid, k))
                            })
                        })
                        .collect();
                    let (shard, sid, key) =
                        candidates[(rng.next_u64() as usize) % candidates.len()];
                    let val = widths[(rng.next_u64() as usize) % widths.len()];
                    OxideAction::PatchParam {
                        shard: shard.clone(),
                        sid: sid.clone(),
                        key: key.clone(),
                        value: val.into(),
                    }
                }
                _ => OxideAction::Verify,
            };

            let res = env.step(action.clone());
            if res.reward.error_kind == Some(ErrorKind::InvalidAction) {
                invalid_masked += 1;
            }
            actions.push(action);
            hashes_a.push(res.merkle_hash);
            total_steps += 1;
        }

        // Cross-thread replay must yield bit-identical merkle hashes on a sample of rollouts.
        if rollout < 10 {
            let dir_replay = dir.clone();
            let hashes_b = std::thread::spawn(move || {
                let mut env_b = OxideEnv::open(
                    &dir_replay,
                    EnvConfig {
                        max_steps: 24,
                        ..Default::default()
                    },
                )
                .expect("open replay env");
                let _ = env_b.step(OxideAction::Checkpoint { tag: "c0".into() });
                actions
                    .into_iter()
                    .map(|a| env_b.step(a).merkle_hash)
                    .collect::<Vec<_>>()
            })
            .join()
            .expect("replay thread join");
            assert_eq!(hashes_a, hashes_b, "rollout {rollout} replay hash mismatch");
        }
    }

    let elapsed = start.elapsed().as_secs_f64().max(1e-6);
    let sps = total_steps as f64 / elapsed;
    println!("100-rollout fuzz: {total_steps} steps in {elapsed:.3}s ({sps:.1} steps/s)");

    assert_eq!(
        invalid_masked, 0,
        "masked sampling must produce 0% invalid actions"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_hundred_component_board_tier_b_verify_cache_latency() {
    let dir = make_temp_dir("200_comp");
    write_200_component_project(&dir);

    let open_start = Instant::now();
    let mut env = OxideEnv::open(
        &dir,
        EnvConfig {
            max_steps: 500,
            ..Default::default()
        },
    )
    .expect("open 200-component env");
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;

    // Warm VerifyCache hit latency across 200 components.
    let warm_iters = 200usize;
    let warm_start = Instant::now();
    for _ in 0..warm_iters {
        let res = env.step(OxideAction::Verify);
        assert_eq!(res.reward.contracts_evaluated, 200);
        assert!(res.reward.connectivity_preserved);
    }
    let warm_avg_us = warm_start.elapsed().as_micros() as f64 / warm_iters as f64;

    println!(
        "200-component board: cold open+verify={open_ms:.2} ms, warm VerifyCache={warm_avg_us:.1} us/step"
    );
    assert!(
        warm_avg_us < 1000.0,
        "expected warm VerifyCache < 1 ms/step, got {warm_avg_us:.1} us"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
