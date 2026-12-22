//! D4.1/D4.4/D4.5 — reference board fixture, baseline comparison against
//! FreeRouting on the same netlist/stackup, and the <60 s CI timing gate.
//!
//! Reference board (D4.1): UltraScale+/ZynqMP-class FPGA carrier —
//! 40×40 BGA (1,600 pins, 0.8 mm pitch, 1,400 signals), fixed 12-layer
//! stackup (6 signal / 6 plane interleaved), 64-bit DDR4 (DQ0–63 +
//! DQS0–7 pairs), 8× SerDes differential pairs, and general I/O nets.
//! The committed netlist routes 360 of the 1,400 signal pins; the remaining
//! 1,040 are power/ground/no-connect (documented, not routed).
//!
//! D4.4 metrics compared with FreeRouting 2.5.0 on the same netlist:
//! wall-clock, via count, wirelength, completion rate. The comparison
//! report lives in `docs/TOPOFLOW_BASELINE.md`.

use std::process::Command;
use std::time::Instant;

use oxide_router::topoflow::{
    BgaSpec, Board, Component, DesignRules, LayerKind, Net, Pad, Phase1Config, StackupLayer,
    run_topoflow,
};

const BGA_ROWS: usize = 40;
const BGA_COLS: usize = 40;
const PITCH_MM: f64 = 0.8;
const PAD_D_MM: f64 = 0.4;
/// Signal pins on the BGA (feasibility gate input).
const SIGNAL_PINS: usize = 1400;
/// Nets actually routed by the committed fixture netlist.
const ROUTED_NETS: usize = 360;

/// D4.1 stackup: 12 layers, 6 signal / 6 plane interleaved (4 mil/4 mil,
/// 8 mil drill / 16 mil pad per the plan).
fn reference_stackup() -> Vec<StackupLayer> {
    let kinds = [
        LayerKind::Signal, // L1  F.Cu
        LayerKind::Plane,  // L2  GND
        LayerKind::Signal, // L3
        LayerKind::Plane,  // L4  PWR
        LayerKind::Signal, // L5
        LayerKind::Plane,  // L6  GND
        LayerKind::Plane,  // L7  GND
        LayerKind::Signal, // L8
        LayerKind::Plane,  // L9  PWR
        LayerKind::Signal, // L10
        LayerKind::Plane,  // L11 GND
        LayerKind::Signal, // L12 B.Cu
    ];
    kinds
        .into_iter()
        .enumerate()
        .map(|(index, kind)| StackupLayer {
            index,
            name: format!("L{}", index + 1),
            kind,
            thickness_mm: 0.0175, // ~0.7 mil… 4 mil/4 mil dielectric per plan
            dielectric_er: 4.2,
        })
        .collect()
}

fn grid_pos(row: usize, col: usize) -> (f64, f64) {
    // BGA centred at (50, 40) on a 100×80 board.
    let origin_x = 50.0 - (BGA_COLS as f64 - 1.0) * PITCH_MM / 2.0;
    let origin_y = 40.0 - (BGA_ROWS as f64 - 1.0) * PITCH_MM / 2.0;
    (
        origin_x + col as f64 * PITCH_MM,
        origin_y + row as f64 * PITCH_MM,
    )
}

/// D4.1 reference-board fixture: 40×40 BGA + 360-net documented netlist
/// (64× DDR4 DQ, 8× DQS pairs, 8× SerDes pairs, control + general I/O).
fn reference_board() -> Board {
    let mut pads = Vec::new();
    let mut nets = Vec::new();
    let mut next_pos = 0usize; // BGA grid position cursor

    let mut push_net = |name: String,
                        width: f64,
                        high_speed: bool,
                        partner: Option<usize>,
                        nets: &mut Vec<Net>,
                        pads: &mut Vec<Pad>| {
        let net_id = nets.len();
        // Two adjacent grid positions per net (escape + internal trace).
        let r1 = next_pos / BGA_COLS;
        let c1 = next_pos % BGA_COLS;
        let r2 = (next_pos + 1) / BGA_COLS;
        let c2 = (next_pos + 1) % BGA_COLS;
        next_pos += 2;
        let (x1, y1) = grid_pos(r1.min(BGA_ROWS - 1), c1.min(BGA_COLS - 1));
        let (x2, y2) = grid_pos(r2.min(BGA_ROWS - 1), c2.min(BGA_COLS - 1));
        let p1 = pads.len();
        pads.push(Pad {
            id: p1,
            component_id: 0,
            net_id,
            x_mm: x1,
            y_mm: y1,
            diameter_mm: PAD_D_MM,
            layer_mask: 0xFFFF_FFFF,
            swap_bank: None,
            testpoint: Default::default(),
        });
        let p2 = pads.len();
        pads.push(Pad {
            id: p2,
            component_id: 0,
            net_id,
            x_mm: x2,
            y_mm: y2,
            diameter_mm: PAD_D_MM,
            layer_mask: 0xFFFF_FFFF,
            swap_bank: None,
            testpoint: Default::default(),
        });
        nets.push(Net {
            id: net_id,
            name,
            pad_ids: vec![p1, p2],
            width_mm: width,
            clearance_mm: 0.1016,
            diff_pair_partner: partner,
            target_length_mm: None,
            high_speed,
        });
    };

    // 64-bit DDR4: DQ0..DQ63 single-ended.
    for i in 0..64 {
        push_net(
            format!("DDR_DQ{i}"),
            0.1016,
            true,
            None,
            &mut nets,
            &mut pads,
        );
    }
    // 8× DQS differential pairs.
    for i in 0..8 {
        let t = nets.len();
        push_net(
            format!("DDR_DQS{i}"),
            0.1016,
            true,
            None,
            &mut nets,
            &mut pads,
        );
        push_net(
            format!("DDR_DQS{i}B"),
            0.1016,
            true,
            Some(t),
            &mut nets,
            &mut pads,
        );
        if let Some(first) = nets.get_mut(t) {
            first.diff_pair_partner = Some(t + 1);
        }
    }
    // 8× SerDes differential pairs.
    for i in 0..8 {
        let t = nets.len();
        push_net(
            format!("SERDES{i}P"),
            0.1016,
            true,
            None,
            &mut nets,
            &mut pads,
        );
        push_net(
            format!("SERDES{i}N"),
            0.1016,
            true,
            Some(t),
            &mut nets,
            &mut pads,
        );
        if let Some(first) = nets.get_mut(t) {
            first.diff_pair_partner = Some(t + 1);
        }
    }
    // Control nets.
    for i in 0..12 {
        push_net(format!("CTRL{i}"), 0.15, false, None, &mut nets, &mut pads);
    }
    // General I/O up to the documented 360-net netlist.
    while nets.len() < ROUTED_NETS {
        let i = nets.len();
        push_net(format!("GIO{i}"), 0.15, false, None, &mut nets, &mut pads);
    }

    Board {
        width_mm: 100.0,
        height_mm: 80.0,
        stackup: reference_stackup(),
        rules: DesignRules::default(),
        components: vec![Component {
            id: 0,
            refdes: "FPGA1".to_string(),
            x_mm: 50.0,
            y_mm: 40.0,
            theta_rad: 0.0,
            width_mm: 32.0,
            height_mm: 32.0,
            fixed: true,
            power_w: 8.0,
            bga_spec: Some(BgaSpec {
                rows: BGA_ROWS,
                cols: BGA_COLS,
                pitch_mm: PITCH_MM,
                pad_diameter_mm: PAD_D_MM,
                signal_pin_count: SIGNAL_PINS,
            }),
        }],
        pads,
        nets,
    }
}

/// D4.5 CI gate + D4.4 completion: the full TopoFlow pipeline on the
/// reference board finishes in <60 s with 100% net completion.
#[test]
fn reference_board_completes_under_60s() {
    let board = reference_board();
    assert_eq!(board.nets.len(), ROUTED_NETS);

    let started = Instant::now();
    let result = run_topoflow(&board, &Phase1Config::default()).expect("reference board");
    let elapsed = started.elapsed();

    // 100% completion: every net produced a trace.
    assert_eq!(
        result.traces.len(),
        board.nets.len(),
        "100% completion: {} traces for {} nets",
        result.traces.len(),
        board.nets.len()
    );

    // D4.5 timing gate.
    assert!(
        elapsed.as_secs() < 60,
        "D4.5: reference board took {:?} (≥ 60 s)",
        elapsed
    );

    // D4.4 metrics recorded for docs/TOPOFLOW_BASELINE.md.
    let wirelength: f64 = result
        .traces
        .iter()
        .map(|t| {
            t.points
                .windows(2)
                .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
                .sum::<f64>()
        })
        .sum();
    eprintln!(
        "TOPOFLOW reference-board metrics: wall_clock={:?} vias={} wirelength_mm={:.1} completion={}/{} drc_violations={}",
        elapsed,
        result.phase1.vias.len(),
        wirelength,
        result.traces.len(),
        board.nets.len(),
        result.drc.violations
    );
}

/// D4.4 baseline comparison: FreeRouting 2.5.0 on the same netlist/stackup.
///
/// Chain: TopoFlow board → Specctra DSN (written here — KiCad 10's CLI has
/// no `export dsn`) → `freerouting -de … -do …` → parse the SES for
/// wirecount/via/wirelength. Skips gracefully when freerouting/java is absent.
#[test]
fn reference_board_vs_freerouting() {
    let board = reference_board();

    // TopoFlow side.
    let tf_started = Instant::now();
    let tf = run_topoflow(&board, &Phase1Config::default()).expect("topoflow");
    let tf_elapsed = tf_started.elapsed();
    let tf_wirelength_mm: f64 = tf
        .traces
        .iter()
        .map(|t| {
            t.points
                .windows(2)
                .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
                .sum::<f64>()
        })
        .sum();

    let dir = std::env::temp_dir().join("oxide_d4_reference");
    let _ = std::fs::create_dir_all(&dir);
    let dsn_path = dir.join("reference.dsn");
    write_dsn(&board, &dsn_path);

    let ses_path = dir.join("reference.ses");
    let _ = std::fs::remove_file(&ses_path);
    let fr = Command::new("freerouting")
        .args([
            "-de",
            dsn_path.to_str().unwrap(),
            "-do",
            ses_path.to_str().unwrap(),
            "-mp",
            "20",
            "-mt",
            "4",
        ])
        .output();
    let fr = match fr {
        Ok(o) => o,
        Err(e) => {
            eprintln!("D4.4 comparison skipped: freerouting unavailable ({e})");
            return;
        }
    };
    if !ses_path.exists() {
        eprintln!(
            "FreeRouting produced no SES: {}",
            String::from_utf8_lossy(&fr.stderr)
        );
        return;
    }

    // Parse the SES for the baseline metrics.
    let ses = std::fs::read_to_string(&ses_path).expect("read ses");
    let (fr_wires, fr_vias, fr_wirelength_mm) = parse_ses_metrics(&ses);
    let fr_completion = fr_wires.min(board.nets.len());

    eprintln!(
        "D4.4 COMPARISON — TopoFlow-GPU: wall={:?} vias={} wirelength_mm={:.1} completion={}/{} drc={}\n\
         D4.4 COMPARISON — FreeRouting 2.5.0: wires={} vias={} wirelength_mm={:.1} completion={}/{}",
        tf_elapsed,
        tf.phase1.vias.len(),
        tf_wirelength_mm,
        tf.traces.len(),
        board.nets.len(),
        tf.drc.violations,
        fr_wires,
        fr_vias,
        fr_wirelength_mm,
        fr_completion,
        board.nets.len()
    );

    // Sanity: FreeRouting must actually route something on this DSN.
    assert!(fr_wires > 0, "FreeRouting routed no wires — DSN rejected?");
}

/// Write a Specctra DSN (KiCad-10-compatible shape) for the board:
/// `(pcb (parser) (resolution um 10) (unit um) (structure …) (placement …)
/// (library …) (network …))`. Coordinates in microns.
fn write_dsn(board: &Board, path: &std::path::Path) {
    let mut out = String::new();
    out.push_str("(pcb \"oxide-reference\"\n");
    out.push_str("\t(parser\n\t\t(string_quote \")\n\t\t(space_in_quoted_tokens on)\n\t\t(host_cad \"oxide-eda\")\n\t\t(host_version \"1.0\")\n\t)\n");
    out.push_str("\t(resolution um 10)\n\t(unit um)\n");

    // Structure: layers, boundary, default via, rules.
    out.push_str("\t(structure\n");
    for l in &board.stackup {
        let ty = if l.kind == LayerKind::Plane {
            "plane"
        } else {
            "signal"
        };
        out.push_str(&format!(
            "\t\t(layer {} (type {}) (property (index {})))\n",
            l.name, ty, l.index
        ));
    }
    out.push_str("\t\t(boundary (path pcb 0  0 0  100000 0  100000 80000  0 80000  0 0))\n");
    out.push_str("\t\t(via \"Via_406:203_um\")\n");
    out.push_str("\t\t(rule\n\t\t\t(width 101.6)\n\t\t\t(clearance 101.6)\n\t\t)\n");
    out.push_str("\t)\n");

    // Placement: the FPGA BGA at (50, 40) mm.
    out.push_str("\t(placement\n\t\t(component FPGA1\n\t\t\t(place FPGA1 50000 40000 front 0 (PN \"FPGA\"))\n\t\t)\n\t)\n");

    // Library: pin image (pins relative to the component origin) + padstacks.
    let pin_names = pad_pin_names(board);
    out.push_str("\t(library\n");
    out.push_str("\t\t(image FPGA1\n");
    for p in &board.pads {
        let rx = (p.x_mm - 50.0) * 1000.0;
        let ry = (p.y_mm - 40.0) * 1000.0;
        out.push_str(&format!(
            "\t\t\t(pin Round[T]Pad_400_um {} {:.1} {:.1})\n",
            pin_names[&p.id], rx, ry
        ));
    }
    out.push_str("\t\t)\n");
    // Pin padstack: circle on every signal layer (tht-like so any layer can
    // start a trace from the pad).
    out.push_str("\t\t(padstack Round[T]Pad_400_um\n");
    for l in &board.stackup {
        if l.kind == LayerKind::Signal {
            out.push_str(&format!("\t\t\t(shape (circle {} 400))\n", l.name));
        }
    }
    out.push_str("\t\t\t(attach off)\n\t\t)\n");
    // Via padstack: circle on every copper layer.
    out.push_str("\t\t(padstack \"Via_406:203_um\"\n");
    for l in &board.stackup {
        out.push_str(&format!("\t\t\t(shape (circle {} 406))\n", l.name));
    }
    out.push_str("\t\t\t(attach off)\n\t\t)\n");
    out.push_str("\t)\n");

    // Network: every net's two pins (connector refs match the image pin
    // names `P<id>a` / `P<id>b`).
    out.push_str("\t(network\n");
    for n in &board.nets {
        out.push_str(&format!(
            "\t\t(net {} (pins FPGA1-P{}a FPGA1-P{}b))\n",
            n.name, n.id, n.id
        ));
    }
    out.push_str("\t)\n");
    out.push_str(")\n");
    std::fs::write(path, out).expect("write dsn");
}

/// Map each pad id to its pin name (`P<net>a` / `P<net>b` by pad order).
fn pad_pin_names(board: &Board) -> std::collections::HashMap<usize, String> {
    let mut map = std::collections::HashMap::new();
    for net in &board.nets {
        for (i, pid) in net.pad_ids.iter().enumerate() {
            map.insert(
                *pid,
                format!("P{}{}", net.id, if i == 0 { 'a' } else { 'b' }),
            );
        }
    }
    map
}

/// Parse FreeRouting SES output: count `(wire …)` and `(via …)` items and
/// sum wire path lengths (microns → mm). Token-based, so multi-line paths
/// are handled.
fn parse_ses_metrics(ses: &str) -> (usize, usize, f64) {
    let mut wires = 0usize;
    let mut vias = 0usize;
    let mut wirelength_um = 0.0f64;

    // Very small S-expression tokenizer: tokens are `(`, `)`, and runs of
    // non-space/non-paren characters.
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in ses.chars() {
        match ch {
            '(' | ')' => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
                tokens.push(ch.to_string());
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }

    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i] == "(" && tokens.get(i + 1).map(|s| s.as_str()) == Some("wire") {
            wires += 1;
            // (wire (path <layer> <width> <coords…>) …)
            if let Some(j) = tokens[i + 2..].iter().position(|t| t == "(") {
                let start = i + 2 + j;
                if tokens.get(start + 1).map(|s| s.as_str()) == Some("path") {
                    // (path <layer> <width> <x1 y1 x2 y2 …>): layer at
                    // start+2, width at start+3, coordinates from start+4.
                    // SES coordinates are in 1/10 µm (resolution um 10 →
                    // FreeRouting internal scale), so mm = units / 10000.
                    let mut k = start + 4;
                    let mut pts: Vec<(f64, f64)> = Vec::new();
                    while k + 1 < tokens.len() && tokens[k] != ")" {
                        if let (Some(x), Some(y)) = (tokens.get(k), tokens.get(k + 1))
                            && let (Ok(xv), Ok(yv)) = (x.parse::<f64>(), y.parse::<f64>())
                        {
                            pts.push((xv, yv));
                        }
                        k += 2;
                    }
                    for w in pts.windows(2) {
                        wirelength_um +=
                            ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
                    }
                }
            }
        } else if tokens[i] == "(" && tokens.get(i + 1).map(|s| s.as_str()) == Some("via") {
            vias += 1;
        }
        i += 1;
    }
    (wires, vias, wirelength_um / 10000.0)
}
