//! Unified importer architecture (`ImportBundle` + `ImporterPlugin` trait).
//!
//! All external library/component sources — S-expr libraries, Altium libraries,
//! EasyEDA Std/Pro, web distributors, and future WASM plugins — normalize into
//! a single [`ImportBundle`] carrying source SHA-256 provenance.

pub mod easyeda;
pub mod fpx;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One normalized component/symbol/footprint record produced by any importer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportedPart {
    pub name: String,
    pub mpn: Option<String>,
    pub supplier_code: Option<String>,
    pub package: Option<String>,
    pub pins: Vec<String>,
    pub pads: Vec<ImportedPad>,
    pub attributes: BTreeMap<String, String>,
}

/// Normalized pad geometry extracted from an external footprint format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedPad {
    pub number: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub drill_mm: Option<f64>,
}

/// Canonical import output shared across all importer frontends.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportBundle {
    pub source_format: String,
    pub source_sha256: String,
    pub parts: Vec<ImportedPart>,
    pub warnings: Vec<String>,
}

/// Compute lowercase hex SHA-256 provenance digest for raw imported bytes.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Trait implemented by every native or plugin library importer.
pub trait ImporterPlugin {
    fn id(&self) -> &'static str;
    fn supported_extensions(&self) -> &'static [&'static str];
    fn import_bytes(&self, source_name: &str, bytes: &[u8]) -> Result<ImportBundle, String>;
}
