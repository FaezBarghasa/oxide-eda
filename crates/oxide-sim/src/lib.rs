//! `oxide-sim` — Circuit simulation engine and PSpice deck generator for Oxide EDA.
//!
//! Provides the [`Simulator`] port trait with concrete adapters:
//! - [`NgSpiceSimulator`]: Local/built-in ngspice running in PSpice mode (`set ngbehavior=ps`).
//! - [`PSpiceCliSimulator`]: External Cadence OrCAD PSpice CLI batch runner.
//!
//! Also provides the [`PSpiceDeckBuilder`] for translating schematic connectivity
//! and component models into valid PSpice simulation decks, plus result parsers
//! and mathematical analysis helpers.

pub mod abm;
pub mod aeda_spice;
pub mod analysis;
pub mod deck;
pub mod engine;
pub mod netlist_mna;
pub mod parser;
pub mod persona;
pub mod simulator;

pub use abm::{AbmExpr, LaplaceTransferFunction};
pub use analysis::{
    TraceStats, calculate_rise_time, calculate_stats, simulate_schematic_ac,
    simulate_schematic_dc_operating_point, simulate_schematic_dc_sweep, simulate_schematic_fourier,
    simulate_schematic_noise,
};
pub use deck::PSpiceDeckBuilder;
pub use engine::{
    ConvergenceCascade, ConvergenceStage, InProcessMnaSolver, IntegrationMethod, LteController,
    MnaSolver, SparseMatrixCsc, StepTelemetry,
};
pub use parser::{parse_csdf, parse_spice_raw};
pub use persona::{PersonaOverrides, PersonaSet, SimPersona, apply_overrides};
pub use simulator::{NgSpiceSimulator, PSpiceCliSimulator, SimError, SimProgress, Simulator};
