pub mod analytical;
pub mod backdrill;
pub mod bem_solver;
pub mod clearance_3d;
pub mod collision;
pub mod delay_tuning;
pub mod dielectric_library;
pub mod dual_quat;
pub mod hdi;
pub mod impedance;
pub mod kinematics;
pub mod material;
pub mod native_mcad;
pub mod pad_via_templates;
pub mod pdn_dc;
pub mod sculta_mcad_bridge;
pub mod stackup;
pub mod strain;
pub mod thermal;
pub mod units;

pub use strain::{FlexLayerSlice, Ipc2223Validator, NeutralAxisEvaluator, StrainError};

pub use backdrill::{
    BackdrillSummary, BackdrillTarget, BackdrillViaInput, ViaCoord, calculate_backdrilling,
};
pub use bem_solver::{
    BemBoundaryElement, BemFieldSolver, ExtractedTransmissionLine, TransmissionLineCrossSection,
};
pub use clearance_3d::{
    Aabb3d, Body3d, ClearanceEngine3d, ClearanceViolation3d, Triangle3d, TriangleBvh,
    TriangleBvhNode, Vec3,
};
pub use collision::{CollisionResult, ConvexPolytope, GjkEpaEngine};
pub use dual_quat::{DualQuaternion, Quaternion};
pub use hdi::{HdiError, ViaDefinition, ViaType, check_hdi_rules};
pub use impedance::ImpedanceCalculator;
pub use kinematics::{
    BendLine, ClearanceContact, KinematicSubstrate, Matrix4x4, RigidFlexKinematicEngine,
    SubstrateZone,
};
pub use material::MaterialProperties;
pub use pdn_dc::{PdnIrDropStats, PdnNode, PdnResistorMesh};
pub use stackup::{CopperWeight, LayerDefinition, LayerStackup, LayerType};
pub use thermal::{
    Hotspot, ReflowSegment, ReflowSegmentKind, ReflowVerdict, RunawayVerdict, SolderAlloy,
    ThermalResistance, coupled_junction_temperatures, find_hotspots, junction_temperature,
    junction_temperature_case, reflow_profile_check, solve_grid, thermal_cycling_life,
    thermal_runaway,
};
pub use units::{
    Microns, Nanometers, microns_to_mils, microns_to_mm, mils_to_microns, mm_to_microns,
};
