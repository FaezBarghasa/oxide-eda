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

fn sample_value_for_key(key: &str, rng: &mut SplitMix64) -> &'static str {
    let pool: &[&str] = match key {
        "width" | "spacing" | "prepreg_height" => {
            &["0.05 mm", "0.11 mm", "0.22 mm", "0.60 mm", "1.20 mm"]
        }
        "copper_outer" => &["0.018 mm", "0.035 mm", "0.070 mm"],
        "i_rms" => &["0.5 A", "1.5 A", "3.0 A"],
        "max_dt" => &["15.0", "25.0", "40.0"],
        "target_z0" => &["50.0", "90.0", "100.0"],
        "z0_tol_pct" => &["5.0", "10.0", "15.0"],
        "er" => &["3.6", "4.2", "4.6"],
        "ports" => &["VIN,VOUT,GND", "VIN,VOUT,GND,EN"],
        _ => &["1.0"],
    };
    pool[(rng.next_u64() as usize) % pool.len()]
}

#[test]
fn hundred_random_rollouts_zero_panics_zero_invalid_masked_and_deterministic_replay() {
    let dir = make_temp_dir("100_rollouts");
    write_small_project(&dir);

    let mut mutate_steps = 0usize;
    let mut mutate_secs = 0.0f64;
    let mut verify_steps = 0usize;
    let mut verify_secs = 0.0f64;
    let mut invalid_masked = 0usize;

    for rollout in 0..100u64 {
        let mut rng = SplitMix64(0xAEDA_2026_0000 + rollout);
        let mut env = OxideEnv::open(
            &dir,
            EnvConfig {
                max_steps: 32,
                ..Default::default()
            },
        )
        .expect("open env");

        // Verify scoped_keys isolates identical SIDs across shards AND valid_keys unions them.
        let init_mask = env.valid_action_mask();
        assert!(init_mask.contains_scoped_key("buck.therm.oxsim", "module.buck.sw", "i_rms"));
        assert!(!init_mask.contains_scoped_key("buck.oxpcb", "module.buck.sw", "i_rms"));
        assert!(init_mask.contains_scoped_key("buck.oxpcb", "module.buck.sw", "target_z0"));
        assert!(!init_mask.contains_scoped_key("buck.therm.oxsim", "module.buck.sw", "target_z0"));
        let merged = init_mask.valid_keys.get("module.buck.sw").unwrap();
        assert!(merged.contains(&"i_rms".to_string()));
        assert!(merged.contains(&"target_z0".to_string()));

        let mut actions = Vec::new();
        let mut hashes_a = Vec::new();
        let _ = env.step(OxideAction::Checkpoint { tag: "c0".into() });

        for _ in 0..16 {
            let mask = env.valid_action_mask();
            let roll = rng.next_u64() % 6;
            let action = match roll {
                0 => {
                    let s = &mask.valid_shards[(rng.next_u64() as usize) % mask.valid_shards.len()];
                    OxideAction::ReadShard { shard: s.clone() }
                }
                1..=3 => {
                    let candidates: Vec<(&String, &String, &String)> = mask
                        .scoped_keys
                        .iter()
                        .flat_map(|(shard, by_sid)| {
                            by_sid.iter().flat_map(move |(sid, keys)| {
                                keys.iter().map(move |k| (shard, sid, k))
                            })
                        })
                        .collect();
                    let (shard, sid, key) =
                        candidates[(rng.next_u64() as usize) % candidates.len()];
                    let val = sample_value_for_key(key, &mut rng);
                    OxideAction::PatchParam {
                        shard: shard.clone(),
                        sid: sid.clone(),
                        key: key.clone(),
                        value: val.into(),
                    }
                }
                4 => OxideAction::Rollback { tag: "c0".into() },
                _ => OxideAction::Verify,
            };

            let t0 = Instant::now();
            let res = env.step(action.clone());
            let dt = t0.elapsed().as_secs_f64();
            if matches!(action, OxideAction::PatchParam { .. }) {
                mutate_steps += 1;
                mutate_secs += dt;
            } else if matches!(action, OxideAction::Verify) {
                verify_steps += 1;
                verify_secs += dt;
            }
            if res.reward.error_kind == Some(ErrorKind::InvalidAction) {
                invalid_masked += 1;
            }
            actions.push(action);
            hashes_a.push(res.merkle_hash);
        }

        if rollout < 10 {
            let dir_replay = dir.clone();
            let hashes_b = std::thread::spawn(move || {
                let mut env_b = OxideEnv::open(
                    &dir_replay,
                    EnvConfig {
                        max_steps: 32,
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

    let mutate_sps = mutate_steps as f64 / mutate_secs.max(1e-6);
    let verify_sps = verify_steps as f64 / verify_secs.max(1e-6);
    println!(
        "100-rollout fuzz (all variants & keys): mutate={mutate_steps} ({mutate_sps:.1} steps/s), verify={verify_steps} ({verify_sps:.1} steps/s)"
    );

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

    // Single-shard mutation latency (should re-verify only 1/10 shards thanks to per-shard cache).
    let mut_start = Instant::now();
    let mut_res = env.step(OxideAction::PatchParam {
        shard: "bank_00.therm.oxsim".into(),
        sid: "comp.u000".into(),
        key: "width".into(),
        value: "0.55 mm".into(),
    });
    let mut_ms = mut_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(mut_res.reward.contracts_evaluated, 200);
    assert!(mut_res.reward.connectivity_preserved);

    println!(
        "200-component board: cold open+verify={open_ms:.2} ms, warm VerifyCache={warm_avg_us:.1} us/step, 1-shard patch={mut_ms:.2} ms"
    );
    assert!(
        warm_avg_us < 1000.0,
        "expected warm VerifyCache < 1 ms/step, got {warm_avg_us:.1} us"
    );
    assert!(
        mut_ms < open_ms,
        "expected 1-shard patch ({mut_ms:.2} ms) faster than cold open+verify ({open_ms:.2} ms)"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn identical_shards_keep_distinct_diagnostic_paths_and_inline_aspects_merge_scoped_keys() {
    let dir = make_temp_dir("cache_alias_and_inline");
    let dup_body = "#!aeda/2 u=100um\naspect thermal for module.dup.sw {\n  i_rms = 5.0 A\n  width = 0.10 mm\n  max_dt = 20.0\n}\n";
    std::fs::write(dir.join("dup_a.therm.oxsim"), dup_body).unwrap();
    std::fs::write(dir.join("dup_b.therm.oxsim"), dup_body).unwrap();
    std::fs::write(
        dir.join("packed.oxmod"),
        concat!(
            "#!aeda/2 u=100um\n",
            "aspect thermal for module.packed.sw {\n  i_rms = 1.0 A\n  width = 0.50 mm\n}\n",
            "aspect pcb for module.packed.sw {\n  target_z0 = 50.0\n  spacing = 0.20 mm\n}\n",
        ),
    )
    .unwrap();

    let mut env = OxideEnv::open(&dir, EnvConfig::default()).expect("open env");

    // 1. Inline-packed duplicate SID inside a single shard must keep ALL keys in scoped_keys.
    let mask = env.valid_action_mask();
    assert!(mask.contains_scoped_key("packed.oxmod", "module.packed.sw", "i_rms"));
    assert!(mask.contains_scoped_key("packed.oxmod", "module.packed.sw", "width"));
    assert!(mask.contains_scoped_key("packed.oxmod", "module.packed.sw", "target_z0"));
    assert!(mask.contains_scoped_key("packed.oxmod", "module.packed.sw", "spacing"));

    // 2. Identical-content shards must each carry their own `file` path on VerifyCache hit.
    let res = env.step(OxideAction::Verify);
    let ampacity_files: Vec<&str> = res
        .violations
        .iter()
        .filter(|d| d.contract == "ipc2152_ampacity")
        .map(|d| d.file.as_str())
        .collect();
    assert!(
        ampacity_files.contains(&"dup_a.therm.oxsim"),
        "expected dup_a.therm.oxsim in diagnostics, got {ampacity_files:?}"
    );
    assert!(
        ampacity_files.contains(&"dup_b.therm.oxsim"),
        "expected dup_b.therm.oxsim in diagnostics, got {ampacity_files:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
