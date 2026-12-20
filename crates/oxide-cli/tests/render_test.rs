//! `oxide-cli render` headless 3D tests (PLAN Phase 1.6 — KiCad
//! `pcb render` parity).
//!
//! Renders the fixture boards through the real wgpu mesh pipeline and
//! asserts the PNGs carry actual board geometry (substrate + copper),
//! not empty frames. Skips gracefully when no GPU adapter is available.

use std::path::PathBuf;
use std::process::Command;

fn oxide_cli() -> &'static str {
    env!("CARGO_BIN_EXE_oxide-cli")
}

fn fixture(board: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .join("fixtures/verifiable")
        .join(board)
}

fn opaque_pixels(png: &std::path::Path) -> usize {
    let img = image::open(png).expect("rendered PNG must open");
    let rgba = img.to_rgba8();
    rgba.pixels().filter(|p| p.0[3] > 128).count()
}

fn run(args: &[&str], out: &std::path::Path) -> Result<String, String> {
    let output = Command::new(oxide_cli())
        .arg("render")
        .args(args)
        .arg("--output")
        .arg(out)
        .output()
        .expect("oxide-cli render must spawn");
    let text = String::from_utf8_lossy(&output.stderr).to_string()
        + &String::from_utf8_lossy(&output.stdout);
    if output.status.success() {
        Ok(text)
    } else {
        Err(text)
    }
}

#[test]
fn render_iso_produces_a_real_board_image() {
    let out = std::env::temp_dir().join("oxide_render_test_iso.png");
    let _ = std::fs::remove_file(&out);
    let board = fixture("real_analog_synth_2layer.snxpcb");
    let result = run(
        &[
            "--board",
            board.to_str().unwrap(),
            "--side",
            "iso",
            "--width",
            "400",
            "--height",
            "300",
        ],
        &out,
    );
    // No GPU adapter on this host → skip, don't fail CI.
    if let Err(err) = &result {
        if err.contains("no GPU adapter") {
            eprintln!("skipping: {err}");
            return;
        }
        panic!("render failed: {err}");
    }
    assert!(out.exists(), "render must write the PNG");
    let size = std::fs::metadata(&out).unwrap().len();
    assert!(size > 500, "PNG must carry geometry (got {size} bytes)");
    let opaque = opaque_pixels(&out);
    assert!(
        opaque > 100,
        "iso render must show board geometry, not an empty frame ({opaque} opaque px)"
    );
}

#[test]
fn render_top_opaque_uses_chrome_background() {
    let out = std::env::temp_dir().join("oxide_render_test_top.png");
    let _ = std::fs::remove_file(&out);
    let board = fixture("real_analog_synth_2layer.snxpcb");
    let result = run(
        &[
            "--board",
            board.to_str().unwrap(),
            "--side",
            "top",
            "--background",
            "opaque",
            "--width",
            "200",
            "--height",
            "150",
        ],
        &out,
    );
    if let Err(err) = &result {
        if err.contains("no GPU adapter") {
            eprintln!("skipping: {err}");
            return;
        }
        panic!("render failed: {err}");
    }
    assert!(out.exists());
    // Opaque background → every pixel has alpha 255 (chrome #404040 or board).
    let img = image::open(&out).unwrap().to_rgba8();
    assert!(
        img.pixels().all(|p| p.0[3] == 255),
        "opaque background must fill every pixel"
    );
}

#[test]
fn render_perspective_and_all_sides_succeed() {
    let board = fixture("real_analog_synth_2layer.snxpcb");
    for side in ["top", "bottom", "left", "right", "front", "back", "iso"] {
        let out = std::env::temp_dir().join(format!("oxide_render_side_{side}.png"));
        let result = run(
            &[
                "--board",
                board.to_str().unwrap(),
                "--side",
                side,
                "--perspective",
                "--width",
                "160",
                "--height",
                "120",
            ],
            &out,
        );
        match &result {
            Ok(_) => assert!(out.exists(), "side {side} must write a PNG"),
            Err(err) if err.contains("no GPU adapter") => {
                eprintln!("skipping: {err}");
                return;
            }
            Err(err) => panic!("side {side} render failed: {err}"),
        }
    }
}

#[test]
fn render_rejects_unknown_side_and_empty_board() {
    let board = fixture("real_analog_synth_2layer.snxpcb");
    let out = std::env::temp_dir().join("oxide_render_test_bad.png");
    let err = run(
        &["--board", board.to_str().unwrap(), "--side", "diagonal"],
        &out,
    )
    .expect_err("unknown side must fail");
    assert!(err.contains("unknown --side"), "got: {err}");

    let empty = std::env::temp_dir().join("oxide_render_empty.snxpcb");
    std::fs::write(
        &empty,
        r#"{"uuid":"00000000-0000-0000-0000-000000000000","version":1,"generator":"test","thickness":1.6,"layers":[],"outline":[],"nets":[],"footprints":[],"segments":[],"vias":[],"zones":[],"graphics":[],"texts":[]}"#,
    )
    .unwrap();
    let err = run(&["--board", empty.to_str().unwrap()], &out).expect_err("empty board must fail");
    assert!(err.contains("no meshable geometry"), "got: {err}");
}

/// KiCad `pcb render` flag surface, captured verbatim from
/// `kicad-cli pcb render --help` (KiCad 10, 2026-12-17). H2H-PLAN
/// Phase B2 judge: the flag-coverage diff must be **0 missing**.
///
/// Two deliberate differences are *not* flag coverage and are pinned
/// here as documented deltas:
/// - the input board is `--board`, not a positional argument (Oxide's
///   subcommand convention);
/// - KiCad's short forms `-w/--width` and `-h/--height` collide with
///   `-h/--help`; Oxide keeps them long-only. `-o/--output` and
///   `-D/--define-var` keep their KiCad short forms.
const KICAD_PCB_RENDER_FLAGS: &[&str] = &[
    "--output",
    "--define-var",
    "--variant",
    "--width",
    "--height",
    "--side",
    "--background",
    "--quality",
    "--preset",
    "--use-board-stackup-colors",
    "--floor",
    "--perspective",
    "--zoom",
    "--pan",
    "--pivot",
    "--rotate",
    "--light-top",
    "--light-bottom",
    "--light-side",
    "--light-camera",
    "--light-side-elevation",
];

#[test]
fn render_flag_coverage_matches_kicad_pcb_render() {
    let output = Command::new(oxide_cli())
        .args(["render", "--help"])
        .output()
        .expect("oxide-cli render --help must spawn");
    assert!(
        output.status.success(),
        "render --help failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let help = String::from_utf8_lossy(&output.stdout).to_string();
    let missing: Vec<&&str> = KICAD_PCB_RENDER_FLAGS
        .iter()
        .filter(|flag| !help.contains(**flag))
        .collect();
    assert!(
        missing.is_empty(),
        "oxide-cli render is missing KiCad `pcb render` flags: {missing:?}"
    );
}

/// End-to-end: every new KiCad-parity flag at once. Asserts the render
/// succeeds, the `${VAR}` output-path expansion happened, the variant
/// warning fired, and the PNG carries real geometry.
#[test]
fn render_kicad_parity_flags_end_to_end() {
    let board = fixture("real_analog_synth_2layer.snxpcb");
    let out = std::env::temp_dir().join("oxide_render_parity.png");
    let _ = std::fs::remove_file(&out);
    // Direct Command call (not the `run` helper): this test exercises
    // `--output ${OUTDIR}/…` expansion, which the helper's appended
    // `--output` would clobber. `--rotate=-45,0,45` uses the equals
    // form so the leading `-` is not read as a flag.
    let result = Command::new(oxide_cli())
        .args([
            "render",
            "--board",
            board.to_str().unwrap(),
            "--output",
            "${OUTDIR}/parity.png",
            "--define-var",
            "OUTDIR=/tmp/opencode/oxide_render_parity_dir",
            "--variant",
            "LowCost",
            "--side",
            "iso",
            "--background",
            "default",
            "--quality",
            "high",
            "--preset",
            "follow_pcb_editor",
            "--use-board-stackup-colors",
            "--floor",
            "--perspective",
            "--zoom",
            "1.2",
            "--pan",
            "1,0,0",
            "--pivot",
            "0,0,0",
            "--rotate=-45,0,45",
            "--light-top",
            "0.8,0.8,0.8",
            "--light-bottom",
            "0.2",
            "--light-side",
            "0.5",
            "--light-camera",
            "0.3",
            "--light-side-elevation",
            "45",
            "--width",
            "240",
            "--height",
            "180",
        ])
        .output()
        .expect("oxide-cli render must spawn");
    let text = String::from_utf8_lossy(&result.stderr).to_string()
        + &String::from_utf8_lossy(&result.stdout);
    if !result.status.success() {
        if text.contains("no GPU adapter") {
            eprintln!("skipping: {text}");
            return;
        }
        panic!("parity-flag render failed: {text}");
    }
    let expanded = std::path::Path::new("/tmp/opencode/oxide_render_parity_dir/parity.png");
    assert!(
        expanded.exists(),
        "${{OUTDIR}} expansion must create the file: {text}"
    );
    assert!(
        text.contains("LowCost"),
        "variant warning must fire: {text}"
    );
    let pixels = opaque_pixels(expanded);
    assert!(
        pixels > 1000,
        "parity render must carry geometry, got {pixels} opaque px"
    );
}
