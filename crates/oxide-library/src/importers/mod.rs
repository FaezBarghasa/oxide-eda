//! Unified importer architecture (`ImportBundle` + `ImporterPlugin` trait).
//!
//! All external library/component sources — S-expr libraries, Altium libraries,
//! EasyEDA Std/Pro, web distributors, and future WASM plugins — normalize into
//! a single [`ImportBundle`] carrying source SHA-256 provenance.

pub mod mentor_hkp;
pub mod zuken_ftf;
pub mod binary_probe;
pub mod diptrace_xml;
pub mod easyeda;
pub mod fpx;
pub mod geda_fp;
pub mod kicad_legacy;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Honest support classification for an imported library or 3D format.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormatSupport {
    #[default]
    Native,
    NativePartial,
    BridgeRequired {
        format: String,
        detected_version: Option<String>,
        sidecar_hint: String,
    },
}

/// How a 2D footprint links to its 3D body geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Model3DSource {
    Embedded(Vec<u8>),
    ExternalUri(String),
    PackageRef(String),
}

/// Normalized 3D model reference attached to an [`ImportedPart`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model3DRef {
    pub source: Model3DSource,
    pub offset_mm: [f64; 3],
    pub rotate_deg: [f64; 3],
    pub scale: [f64; 3],
}

impl Default for Model3DRef {
    fn default() -> Self {
        Self {
            source: Model3DSource::PackageRef(String::new()),
            offset_mm: [0.0; 3],
            rotate_deg: [0.0; 3],
            scale: [1.0; 3],
        }
    }
}

/// One normalized component/symbol/footprint record produced by any importer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportedPart {
    pub name: String,
    pub mpn: Option<String>,
    pub supplier_code: Option<String>,
    pub package: Option<String>,
    pub pins: Vec<String>,
    pub pads: Vec<ImportedPad>,
    #[serde(default)]
    pub models_3d: Vec<Model3DRef>,
    #[serde(default)]
    pub format_support: FormatSupport,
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
