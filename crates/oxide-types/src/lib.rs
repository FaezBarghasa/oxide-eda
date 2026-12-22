pub mod active_bom;
pub mod anchor2d;
pub mod atomic_io;
pub mod block_diagram;
pub mod bodies;
pub mod codesign;
pub mod command;
pub mod coord;
pub mod designator;
pub mod eco;
pub mod find_similar;
pub mod format;
pub mod harness;
pub mod layer;
pub mod markup;
pub mod measure;
pub mod multiboard_mcad;
pub mod multiboard_system;
pub mod net;
pub mod pad_outline;
pub mod pcb;
pub mod pinmux_cosim;
pub mod project;
pub mod project_options;
pub mod project_releaser;
pub mod property;
pub mod quicknav;
pub mod rotation2d;
pub mod routing_hud;
pub mod rules_constraints;
pub mod schematic;
pub mod sim;
pub mod snap;
pub mod techfile;
pub mod theme;
pub mod violation;
pub mod xnet;

pub use command::{
    DesignCommand, EditMenuCommand, EditorContext, FileMenuCommand, HelpMenuCommand, KeyBinding,
    KeyCode, MenuCommand, Modifiers, PcbDesignCommand, PcbPlaceCommand, PlaceCommand,
    ProjectMenuCommand, ReportsMenuCommand, SchematicDesignCommand, SchematicPlaceCommand,
    ToolsMenuCommand, ViewMenuCommand, WindowMenuCommand,
};
pub use uuid::Uuid;

/// Maximum supported signal layers (Altium AD 26.x parity).
pub const MAX_SIGNAL_LAYERS: usize = 128;

/// Maximum supported internal plane layers.
pub const MAX_PLANE_LAYERS: usize = 16;

/// CAM / Gerber reverse-engineering layer classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CamLayerType {
    Signal,
    NegativePlane,
    Border,
    Drill,
    TemporaryMechanical,
    RigidFlexZone,
}

/// Coordinate precision for Gerber / Excellon / P-CAD intake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CoordinatePrecision {
    /// Standard 2:3 inch or metric format.
    Format2_3,
    /// Legacy P-CAD 4:4 precision.
    Format4_4Pcad,
    /// High-resolution 4:6 metric format.
    Format4_6Metric,
}
