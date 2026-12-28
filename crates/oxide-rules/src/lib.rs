//! Hierarchical constraint manager and deterministic design rule check (DRC) engine for Oxide EDA.
//!
//! # Core Philosophy
//! "AI proposes, Deterministic Rules validate."
//!
//! All geometric constraints, electrical clearances, routing widths, and impedance matching rules
//! are stored hierarchically and evaluated strictly:
//! `Net` (highest) > `NetClass` > `Room` > `Global` (lowest).

pub mod domains;
mod drc_3d;
mod hole_clearance;
pub mod dru;
mod hole_clearance;
pub mod incremental;
pub mod manager;
pub mod query_dsl;
pub mod rules;
pub mod scope;
pub mod violation;

pub use domains::{ConstraintDomain, category_of, domain_index, domain_of, rule_kind_name};
pub use dru::{
    DruCmpOp, DruConstraint, DruError, DruExpr, DruFieldRef, DruFile, DruFunc, DruItem, DruLiteral,
    DruRule, DruSeverity, DruSide, glob_match, parse_condition, parse_dru,
};
pub use incremental::{DrcAabb, DrcSpatialItem, IncrementalDrcEngine};
pub use manager::{ConstraintManager, ResolutionMode, RuleConfigFile};
pub use oxide_physics::Microns;
pub use query_dsl::{
    ComparisonOp, PrimitiveEvaluationContext, QueryParser, QueryPredicate, QueryTargetType,
};
pub use rules::{
    AcidTrapRule, AnnularRingRule, BondBallType, ClearanceRule, ComponentClearanceRule,
    CopperSliverRule, CreepageClearanceRule, DesignRule, DiffPairPhaseRule, HighSpeedRule,
    HoleToHoleRule, NetAntennaRule, ObjectType, PolygonConnectRule, ReturnPathRule,
    RoomPlacementRule, RoutingLayerRule, SilkscreenRule, SolderMaskRule, ViaInPadPolicy,
    ViaInPadRule, ViaStyleRule, WidthRule, WireBondingRule,
};
pub use scope::RuleScope;
pub use violation::{RuleViolation, RuleViolationType};
