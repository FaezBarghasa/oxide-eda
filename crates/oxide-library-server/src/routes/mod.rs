//! HTTP route modules — split by resource.
//!
//! The DBLib row tier lives in `routes::rows`; primitives are
//! `routes::symbols` / `routes::footprints` / `routes::sims`. The
//! shared `ApiError` envelope lives in `routes::error` so every
//! module can sit on the same status-code → JSON-body contract.
//!
//! The Altium Vault protocol (P4) adds `routes::lifecycle`
//! (state-transition walk over the row tier) and `routes::part_requests`
//! (open → list → approve workflow materialising Draft rows).

pub mod error;
pub mod footprints;
pub mod lifecycle;
pub mod locks;
pub mod part_requests;
pub mod rows;
pub mod sims;
pub mod symbols;
pub mod tables;
