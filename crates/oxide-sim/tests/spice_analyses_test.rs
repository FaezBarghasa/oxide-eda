//! S3 judge — the in-process SPICE analyses beyond transient:
//! `.DC` operating point + sweep, `.AC` small-signal response,
//! `.NOISE` output noise density, `.FOURIER` THD. (Monte Carlo is
//! pinned by `oxide-sim`'s own `deterministic_monte_carlo_reproducibility`.)
//!
//! Fixtures mirror `deck_crosscheck.rs`'s RC divider, plus an RC
//! lowpass (`.AC` corner check) and a diode clamp (`.FOURIER`
//! distortion source).

use oxide_sim::{
    simulate_schematic_ac, simulate_schematic_dc_operating_point, simulate_schematic_dc_sweep,
    simulate_schematic_fourier, simulate_schematic_noise,
};
use oxide_types::net::{Net, NetId, Netlist, Terminal};
use oxide_types::schematic::{SchematicSheet, Symbol};
use std::collections::HashMap;
use uuid::Uuid;

fn sheet_with_symbols(symbols: Vec<Symbol>) -> SchematicSheet {
    SchematicSheet {
        uuid: Uuid::nil(),
        version: 1,
        generator: "Oxide".to_string(),
        generator_version: "1.0".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols,
        wires: Vec::new(),
        junctions: Vec::new(),
        labels: Vec::new(),
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    }
}

fn sym(reference: &str, value: &str) -> Symbol {
    let mut s = Symbol::empty();
    s.reference = reference.to_string();
    s.value = value.to_string();
    s
}

fn terminal(reference: &str, pin: &str) -> Terminal {
    Terminal {
        symbol: Uuid::nil(),
        reference: reference.to_string(),
        pin: pin.to_string(),
        internal_delay_ps: 0.0,
    }
}

/// V1 5 V — R1 10k — OUT — R2 10k — GND. V(OUT) = 2.5 V at DC.
fn rc_divider() -> (SchematicSheet, Netlist) {
    let sheet = sheet_with_symbols(vec![sym("V1", "5"), sym("R1", "10k"), sym("R2", "10k")]);
    let netlist = Netlist {
        nets: vec![
            Net {
                id: NetId(1),
                name: "IN".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("V1", "1"), terminal("R1", "1")],
            },
            Net {
                id: NetId(2),
                name: "OUT".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("R1", "2"), terminal("R2", "1")],
            },
            Net {
                id: NetId(3),
                name: "GND".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("V1", "2"), terminal("R2", "2")],
            },
        ],
        xsignals: Vec::new(),
    };
    (sheet, netlist)
}

/// V1 5 V — R1 1k — OUT — C1 159nF — GND. RC lowpass, f_c = 1 kHz.
fn rc_lowpass() -> (SchematicSheet, Netlist) {
    let sheet = sheet_with_symbols(vec![sym("V1", "5"), sym("R1", "1k"), sym("C1", "159n")]);
    let netlist = Netlist {
        nets: vec![
            Net {
                id: NetId(1),
                name: "IN".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("V1", "1"), terminal("R1", "1")],
            },
            Net {
                id: NetId(2),
                name: "OUT".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("R1", "2"), terminal("C1", "1")],
            },
            Net {
                id: NetId(3),
                name: "GND".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("V1", "2"), terminal("C1", "2")],
            },
        ],
        xsignals: Vec::new(),
    };
    (sheet, netlist)
}

/// Diode clamp: V1 5 V — R1 1k — OUT — R2 10k — GND, D1 OUT→GND
/// (anode at OUT, Is = 1e-14). The diode clips the positive swing.
fn diode_clamp() -> (SchematicSheet, Netlist) {
    let sheet = sheet_with_symbols(vec![
        sym("V1", "5"),
        sym("R1", "1k"),
        sym("R2", "10k"),
        sym("D1", "1e-14"),
    ]);
    let netlist = Netlist {
        nets: vec![
            Net {
                id: NetId(1),
                name: "IN".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![terminal("V1", "1"), terminal("R1", "1")],
            },
            Net {
                id: NetId(2),
                name: "OUT".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![
                    terminal("R1", "2"),
                    terminal("R2", "1"),
                    terminal("D1", "1"),
                ],
            },
            Net {
                id: NetId(3),
                name: "GND".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![
                    terminal("V1", "2"),
                    terminal("R2", "2"),
                    terminal("D1", "2"),
                ],
            },
        ],
        xsignals: Vec::new(),
    };
    (sheet, netlist)
}

#[test]
fn dc_operating_point_of_rc_divider() {
    let (sheet, netlist) = rc_divider();
    let x = simulate_schematic_dc_operating_point(&sheet, &netlist).expect("DC OP");
    // IN is node 0, OUT node 1 (netlist order; ground is implicit).
    let in_v = x[0];
    let out_v = x[1];
    assert!((in_v - 5.0).abs() < 0.01, "V(IN) = {in_v}");
    assert!((out_v - 2.5).abs() < 0.01, "V(OUT) = {out_v}");
}

#[test]
fn dc_sweep_tracks_the_divider_ratio() {
    let (sheet, netlist) = rc_divider();
    let sweep = simulate_schematic_dc_sweep(&sheet, &netlist, 0.0, 5.0, 11).expect("DC sweep");
    assert_eq!(sweep.len(), 11);
    for (v_src, v_out) in &sweep {
        // Linear divider: V(OUT) = V(IN)/2 at every sweep point.
        assert!(
            (v_out - v_src / 2.0).abs() < 0.01,
            "V(OUT) = {v_out} at V(IN) = {v_src}, expected {}",
            v_src / 2.0
        );
    }
}

#[test]
fn ac_lowpass_passes_below_and_attenuates_at_the_rc_corner() {
    let (sheet, netlist) = rc_lowpass();
    // Log sweep 1 Hz → 100 kHz, 51 points (0.1-decade steps). The
    // RC corner (f_c ≈ 1 kHz) lands exactly on point 30.
    let points = simulate_schematic_ac(&sheet, &netlist, 1.0, 1e5, 51).expect("AC sweep");
    assert_eq!(points.len(), 51);

    // Deep below the corner: unity gain, ~zero phase.
    let below = &points[10]; // 10 Hz
    assert!(
        (below.magnitude - 1.0).abs() < 0.02,
        "|H| at 10 Hz = {}",
        below.magnitude
    );
    assert!(
        below.phase_deg.abs() < 2.0,
        "phase at 10 Hz = {}",
        below.phase_deg
    );

    // At the corner: −3 dB (0.707) and −45°.
    let corner = &points[30]; // 1 kHz
    assert!(
        (corner.magnitude - 0.707).abs() < 0.03,
        "|H| at f_c = {}",
        corner.magnitude
    );
    assert!(
        (corner.phase_deg + 45.0).abs() < 3.0,
        "phase at f_c = {}",
        corner.phase_deg
    );

    // Well above the corner: monotonic roll-off, well below unity.
    let above = &points[50]; // 100 kHz
    assert!(
        above.magnitude < 0.3,
        "|H| at 100 kHz = {}",
        above.magnitude
    );
    assert!(points[50].magnitude < points[30].magnitude);
}

#[test]
fn noise_density_is_nanovolts_per_sqrt_hz() {
    let (sheet, netlist) = rc_divider();
    // Two 10k resistors at 300 K: √(4kT/R) ≈ 1.29 pA/√Hz each, driven
    // through the ~5 kΩ output impedance → single-digit nV/√Hz total.
    let density = simulate_schematic_noise(&sheet, &netlist, 300.0).expect("noise");
    assert!(
        density > 1e-9 && density < 5e-8,
        "noise density = {density} V/√Hz (expected 1–50 nV/√Hz)"
    );
    // Hotter board → more noise (√T scaling): 600 K must exceed 300 K.
    let hot = simulate_schematic_noise(&sheet, &netlist, 600.0).expect("noise 600K");
    assert!(
        hot > density,
        "600 K ({hot}) must be noisier than 300 K ({density})"
    );
}

#[test]
fn fourier_thd_is_zero_linear_and_positive_with_a_diode() {
    // Linear divider: no distortion.
    let (sheet, netlist) = rc_divider();
    let lin = simulate_schematic_fourier(&sheet, &netlist, 5.0, 5, 256).expect("THD linear");
    assert!(
        lin.thd_percent < 0.01,
        "linear circuit THD = {}%",
        lin.thd_percent
    );
    assert!(lin.fundamental > 0.0, "fundamental must be non-zero");

    // Diode clamp: the clipped positive half-cycle distorts.
    let (sheet, netlist) = diode_clamp();
    let dist = simulate_schematic_fourier(&sheet, &netlist, 5.0, 5, 256).expect("THD diode");
    assert!(
        dist.thd_percent > 1.0,
        "diode-clamped THD = {}% (expected > 1%)",
        dist.thd_percent
    );
    assert_eq!(dist.harmonics.len(), 5);
}
