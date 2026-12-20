//! E3 judge (H2H-PLAN Phase E): the exported PSpice deck must agree
//! with the built-in MNA transient solver — and with external ngspice
//! when the binary is installed — on the final node voltage of an
//! RC divider. The deck is built by `PSpiceDeckBuilder`, run through
//! `NgSpiceSimulator`, and compared against
//! `simulate_schematic_transient`. Absent ngspice skips gracefully.

use std::collections::HashMap;
use std::path::PathBuf;

use oxide_sim::netlist_mna::simulate_schematic_transient;
use oxide_sim::{NgSpiceSimulator, PSpiceDeckBuilder, Simulator};
use oxide_types::net::{Net, NetId, Terminal};
use oxide_types::schematic::{SchematicSheet, Symbol};
use oxide_types::sim::{SimulationConfig, WaveformDataset};
use uuid::Uuid;

/// An RC divider: V1 5 V — R1 10k — OUT — R2 10k — GND.
/// Steady-state V(OUT) = 2.5 V for every solver.
fn rc_circuit() -> (SchematicSheet, oxide_types::net::Netlist) {
    let netlist = oxide_types::net::Netlist {
        nets: vec![
            Net {
                id: NetId(1),
                name: "IN".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "V1".to_string(),
                        pin: "1".to_string(),
                        internal_delay_ps: 0.0,
                    },
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "R1".to_string(),
                        pin: "1".to_string(),
                        internal_delay_ps: 0.0,
                    },
                ],
            },
            Net {
                id: NetId(2),
                name: "OUT".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "R1".to_string(),
                        pin: "2".to_string(),
                        internal_delay_ps: 0.0,
                    },
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "R2".to_string(),
                        pin: "1".to_string(),
                        internal_delay_ps: 0.0,
                    },
                ],
            },
            Net {
                id: NetId(3),
                name: "GND".to_string(),
                class: None,
                wires: Vec::new(),
                junctions: Vec::new(),
                terminals: vec![
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "V1".to_string(),
                        pin: "2".to_string(),
                        internal_delay_ps: 0.0,
                    },
                    Terminal {
                        symbol: Uuid::nil(),
                        reference: "R2".to_string(),
                        pin: "2".to_string(),
                        internal_delay_ps: 0.0,
                    },
                ],
            },
        ],
        xsignals: Vec::new(),
    };

    let mut sym_v1 = Symbol::empty();
    sym_v1.reference = "V1".to_string();
    sym_v1.value = "5".to_string();
    let mut sym_r1 = Symbol::empty();
    sym_r1.reference = "R1".to_string();
    sym_r1.value = "10k".to_string();
    let mut sym_r2 = Symbol::empty();
    sym_r2.reference = "R2".to_string();
    sym_r2.value = "10k".to_string();

    let sheet = SchematicSheet {
        uuid: Uuid::nil(),
        version: 1,
        generator: "Oxide".to_string(),
        generator_version: "1.0".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols: vec![sym_v1, sym_r1, sym_r2],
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
    };
    (sheet, netlist)
}

/// Last sample of the trace for `node`, matching MNA's `V(node)`
/// naming and ngspice raw's lowercase `v(node)` alike.
fn find_final(ds: &WaveformDataset, node: &str) -> Option<f64> {
    let lower = node.to_ascii_lowercase();
    let vform = format!("v({lower})");
    ds.traces.iter().find_map(|t| {
        let name = t.name.to_ascii_lowercase();
        if name == vform || name == lower {
            t.values.last().copied()
        } else {
            None
        }
    })
}

fn ngspice_binary() -> Option<PathBuf> {
    ["/bin/ngspice", "/usr/bin/ngspice", "/usr/local/bin/ngspice"]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
}

#[tokio::test]
async fn deck_matches_mna_and_ngspice_on_rc_divider() {
    let (sheet, netlist) = rc_circuit();
    let config = SimulationConfig::default();
    let deck = PSpiceDeckBuilder::new(
        &netlist,
        std::slice::from_ref(&sheet),
        &HashMap::new(),
        &config,
    )
    .build();

    // The deck must instantiate the divider primitives.
    assert!(deck.contains("R1 IN OUT 10k"), "deck missing R1: {deck}");
    assert!(
        deck.contains("R2 OUT 0 10k") || deck.contains("R2 OUT GND 10k"),
        "deck missing R2: {deck}"
    );
    assert!(
        deck.contains("V1 IN 0 DC 5"),
        "deck missing V1 source: {deck}"
    );

    // Built-in MNA transient solver.
    let mna = simulate_schematic_transient(&sheet, &netlist, 500, 1e-5).expect("MNA transient");
    let mna_v = find_final(&mna, "OUT").expect("MNA produced a V(OUT) trace");
    assert!(
        (mna_v - 2.5).abs() < 0.05,
        "MNA final V(OUT) = {mna_v} V, expected ~2.5 V divider output"
    );

    // External truth: ngspice through the exported deck (skip when absent).
    let Some(bin) = ngspice_binary() else {
        eprintln!("ngspice not installed — external cross-check skipped");
        return;
    };
    let work = std::env::temp_dir().join(format!("oxide-deck-crosscheck-{}", std::process::id()));
    std::fs::create_dir_all(&work).expect("temp work dir");
    let sim = NgSpiceSimulator::new(bin);
    let ng = sim.run(&deck, &work, None).await.expect("ngspice run");
    let ng_v = find_final(&ng, "OUT").expect("ngspice produced a v(out) trace");
    assert!(
        (ng_v - mna_v).abs() < 0.05,
        "deck-through-ngspice {ng_v} V vs MNA {mna_v} V — cross-check failed"
    );
    let _ = std::fs::remove_dir_all(&work);
}
