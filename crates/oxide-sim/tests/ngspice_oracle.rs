//! Differential oracle verifying `oxide_sim::netlist_mna` against local `ngspice -b`
//! (`< 1%` delta target from Phase 6).

use std::process::Command;

use oxide_sim::netlist_mna::simulate_schematic_transient;
use oxide_types::net::Netlist;
use oxide_types::schematic::SchematicSheet;

fn run_ngspice_op(deck: &str) -> Option<String> {
    let ngspice = Command::new("ngspice")
        .args(["-b"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    use std::io::Write;
    let mut child = ngspice;
    child.stdin.as_mut()?.write_all(deck.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn parse_ngspice_node(stdout: &str, name: &str) -> Option<f64> {
    let needle = name.to_ascii_lowercase();
    for line in stdout.lines() {
        let trimmed = line.trim();
        let mut parts = trimmed.split_whitespace();
        let Some(k) = parts.next() else { continue };
        let Some(eq) = parts.next() else { continue };
        let Some(v) = parts.next() else { continue };
        if k.to_ascii_lowercase() == needle && eq == "=" {
            return v.parse::<f64>().ok();
        }
    }
    None
}

#[test]
fn voltage_divider_matches_ngspice_under_1_pct() {
    let deck = "\
* Oxide-EDA differential divider oracle
V1 vcc 0 DC 5
R1 vcc mid 1k
R2 mid 0 2k
.op
.control
run
print v(mid)
quit
.endc
.end
";
    let Some(stdout) = run_ngspice_op(deck) else {
        eprintln!("skipping ngspice oracle: ngspice binary unavailable");
        return;
    };
    let ng_v_mid = parse_ngspice_node(&stdout, "v(mid)")
        .unwrap_or_else(|| panic!("could not parse v(mid) from ngspice output:\n{stdout}"));

    let sheet: SchematicSheet = serde_json::from_str(
        r#"{
            "uuid": "00000000-0000-0000-0000-000000000001",
            "symbols": [
                {
                    "uuid": "00000000-0000-0000-0000-000000000010",
                    "lib_id": "Device:R",
                    "reference": "R1",
                    "value": "1k",
                    "position": { "x": 0.0, "y": 0.0 }
                },
                {
                    "uuid": "00000000-0000-0000-0000-000000000011",
                    "lib_id": "Device:R",
                    "reference": "R2",
                    "value": "2k",
                    "position": { "x": 0.0, "y": 20.0 }
                }
            ]
        }"#,
    )
    .expect("parse sheet");

    let netlist: Netlist = serde_json::from_str(
        r#"{
            "nets": [
                { "id": 1, "name": "VCC", "terminals": [{ "reference": "R1", "pin": "1" }] },
                { "id": 2, "name": "MID", "terminals": [{ "reference": "R1", "pin": "2" }, { "reference": "R2", "pin": "1" }] },
                { "id": 3, "name": "GND", "terminals": [{ "reference": "R2", "pin": "2" }] }
            ]
        }"#,
    )
    .expect("parse netlist");

    let ds = simulate_schematic_transient(&sheet, &netlist, 20, 1e-5).expect("simulate");
    let ox_v_mid = ds.operating_point.get("V(MID)").copied().unwrap_or(0.0);
    let rel_err_pct = 100.0 * (ox_v_mid - ng_v_mid).abs() / ng_v_mid.abs().max(1e-9);
    assert!(
        rel_err_pct < 1.0,
        "oxide_sim V(MID)={ox_v_mid:.6}V vs ngspice={ng_v_mid:.6}V (delta={rel_err_pct:.4}% >= 1.0%)"
    );
}
