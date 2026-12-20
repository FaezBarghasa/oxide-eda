//! Schematic connectivity → the authoritative [`Netlist`].
//!
//! One place derives electrical nets from a `SchematicSheet` (union-find
//! over wires + junctions, named by labels, terminated at component pins).
//! ERC, the net-flood UI, the ratsnest, PCB net assignment, and the netlist
//! exporter are all meant to read this instead of hand-rolling their own
//! union-find (ADR-0001 A3.1). The union-find primitive itself lives in
//! [`uf`], shared with `oxide-erc`.
//!
//! [`Netlist`]: oxide_types::net::Netlist

pub mod uf;

mod build;
pub use build::{
    FloodElements, SheetConnectivity, build_netlist, flood_net_elements, point_on_segment, pt_key,
};

mod project;
pub use project::{
    ProjectGraph, ProjectNetlist, ProjectRoot, SheetKey, StitchIssue, build_project_netlist,
};

pub mod eco;
pub use eco::{EcoAction, EcoEngine, EcoReport};

pub mod ipcd356;
pub use ipcd356::{
    Ipcd356Error, Ipcd356Net, Ipcd356Netlist, NetlistCompareReport, TerminalMismatch,
    compare_netlists, extract_connectivity,
};

pub mod multichannel;
pub use multichannel::{ChannelComponent, ChannelInstantiation, MultiChannelEngine};

pub mod harness;
pub use harness::{HarnessElement, SignalHarness};

pub mod swapping;
pub use swapping::{PinSwapAssignment, PinSwappingEngine, SwappableGate, SwappablePin};

pub mod ratsnest;
pub use ratsnest::{RatsnestEngine, RatsnestLine};

pub mod scoping;
pub use scoping::{
    NetScope, is_canonical_global_power_rail, prune_wire_redundancies, resolve_scoped_net_name,
};
