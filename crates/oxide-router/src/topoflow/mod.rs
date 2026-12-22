//! TopoFlow-GPU: Homotopy-Constrained Multi-Commodity Optimal Transport with Conformal Elastic Inflation.

pub mod bridge;
pub mod core;
pub mod drc;
pub mod kicad;
pub mod phase1;
pub mod topo;
pub mod xpbd;

pub use bridge::{apply_traces, board_to_spec, run_topoflow_board};
pub use kicad::{to_kicad_pcb, to_kicad_sch};

pub use core::{
    BgaSpec, Board, Component, DesignRules, InfeasibilityCertificate, LayerKind, Net, Pad,
    StackupLayer, TopoFlowError,
};
pub use drc::{DrcReport, verify_drc};
pub use phase1::{Phase1Config, Phase1Output, ViaCandidate, run_phase1};
pub use topo::{CutEdge, HomotopyPath, TopoResult, extract_and_verify_homotopy};
pub use xpbd::{RoutedTrace, inflate_ribbons};

#[derive(Debug, Clone)]
pub struct TopoFlowResult {
    pub phase1: Phase1Output,
    pub topo: TopoResult,
    pub traces: Vec<RoutedTrace>,
    pub drc: DrcReport,
}

/// End-to-end TopoFlow-GPU pipeline:
/// 1. BGA escape feasibility gate
/// 2. Phase 1: Coupled electrostatic placement + Sinkhorn pin-swap + PDHG optimal transport
/// 3. Phase 2A: Per-layer homotopy extraction & Maley cut-capacity verification
/// 4. Phase 2B: XPBD elastic ribbon inflation & meander length matching
/// 5. Exact R-tree DRC verification
pub fn run_topoflow(board: &Board, cfg: &Phase1Config) -> Result<TopoFlowResult, TopoFlowError> {
    board.check_bga_feasibility()?;
    let phase1 = run_phase1(board, cfg)?;
    let topo = extract_and_verify_homotopy(board, &phase1)?;
    let traces = inflate_ribbons(board, &topo, 300)?;
    let drc = verify_drc(board, &traces)?;
    Ok(TopoFlowResult {
        phase1,
        topo,
        traces,
        drc,
    })
}
