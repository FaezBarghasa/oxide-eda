//! Pure-Rust Tier-A contract checking and Tier-B multiphysics contract IR extraction.
//!
//! Tier-A checks (`< 5 ms`) run entirely inside `oxide-aeda`:
//! - SID validity & uniqueness across shards
//! - Dangling cross-shard SID references
//! - Dimensional unit compatibility via [`crate::units::check_dimensions`]
//!
//! Tier-B analytical checks (IPC-2152 thermal rise, microstrip/stripline Z0,
//! radiated EMI) are extracted into lightweight query structs here and evaluated
//! by existing solvers (`oxide-physics`, `oxide-rf`, `oxide-erc`) inside callers
//! (`oxide-ai`, `oxide-cli`, `oxide-app`) to avoid duplicating physics math.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{AedaDocument, AspectKind};
use crate::units::check_dimensions;

/// Severity of a contract diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

/// Numeric repair suggestion emitted alongside a failing contract counterexample.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairHint {
    pub param: String,
    pub suggested_value: String,
    pub reason: String,
}

/// Structured counterexample emitted by Tier-A / Tier-B / Tier-C verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractDiagnostic {
    pub tier: char,
    pub severity: DiagnosticSeverity,
    pub file: String,
    pub sid: String,
    pub contract: String,
    pub expected: String,
    pub actual: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair_hint: Option<RepairHint>,
}

/// Tier-B impedance check parameters extracted from a shard's `aspect` blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedImpedanceQuery {
    pub file: String,
    pub sid: String,
    pub width_mm: f64,
    pub spacing_mm: f64,
    pub height_mm: f64,
    pub thickness_mm: f64,
    pub er: f64,
    pub target_z0_ohm: f64,
    pub tolerance_pct: f64,
}

/// Tier-B IPC-2152 thermal/ampacity check parameters extracted from a shard.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtractedThermalQuery {
    pub file: String,
    pub sid: String,
    pub current_a: f64,
    pub width_mm: f64,
    pub thickness_mm: f64,
    pub max_temp_rise_c: f64,
}

/// Run Tier-A integrity checks on a single [`AedaDocument`] (`< 5 ms`).
pub fn check_tier_a(doc: &AedaDocument, source_file: &str) -> Vec<ContractDiagnostic> {
    let mut diags = Vec::new();
    let mut seen: BTreeMap<(AspectKind, &str), usize> = BTreeMap::new();

    for aspect in &doc.aspects {
        if !aspect.target.is_valid() {
            diags.push(ContractDiagnostic {
                tier: 'A',
                severity: DiagnosticSeverity::Error,
                file: source_file.to_string(),
                sid: aspect.target.0.clone(),
                contract: "sid_syntax".to_string(),
                expected: "dot-separated ASCII identifier".to_string(),
                actual: aspect.target.0.clone(),
                repair_hint: Some(RepairHint {
                    param: "sid".to_string(),
                    suggested_value: sanitize_sid(&aspect.target.0),
                    reason: "SID segments must use [a-zA-Z0-9_-]".to_string(),
                }),
            });
        }
        let key = (aspect.kind, aspect.target.as_str());
        let count = seen.entry(key).or_insert(0);
        *count += 1;
        if *count > 1 {
            diags.push(ContractDiagnostic {
                tier: 'A',
                severity: DiagnosticSeverity::Error,
                file: source_file.to_string(),
                sid: aspect.target.0.clone(),
                contract: "sid_unique".to_string(),
                expected: "1 aspect block per (kind, SID)".to_string(),
                actual: format!("{count} duplicates for {}", aspect.kind.as_str()),
                repair_hint: None,
            });
        }
    }

    for udiag in check_dimensions(doc) {
        diags.push(ContractDiagnostic {
            tier: 'A',
            severity: DiagnosticSeverity::Error,
            file: source_file.to_string(),
            sid: udiag.sid,
            contract: "dimensional_units".to_string(),
            expected: "compatible SI dimensions".to_string(),
            actual: udiag.message,
            repair_hint: None,
        });
    }

    // Check dangling `ref = <SID>` inside aspect params when multiple aspects are present.
    let known_sids: BTreeSet<&str> = doc
        .aspects
        .iter()
        .map(|a| a.target.as_str())
        .chain(doc.parts.iter().map(|p| p.id.as_str()))
        .chain(doc.nets.iter().map(|n| n.net.as_str()))
        .collect();
    if !known_sids.is_empty() {
        for aspect in &doc.aspects {
            for (k, v) in &aspect.params {
                if k == "ref" && !v.is_empty() && !known_sids.contains(v.as_str()) {
                    diags.push(ContractDiagnostic {
                        tier: 'A',
                        severity: DiagnosticSeverity::Warning,
                        file: source_file.to_string(),
                        sid: aspect.target.0.clone(),
                        contract: "sid_reference".to_string(),
                        expected: "defined target SID".to_string(),
                        actual: format!("unresolved ref `{v}`"),
                        repair_hint: None,
                    });
                }
            }
        }
    }

    diags
}

/// Cross-shard stackup defaults resolved from the project's `.oxmat` shard (F-03).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StackupContext {
    pub source_file: String,
    pub prepreg_height_mm: Option<f64>,
    pub copper_outer_mm: Option<f64>,
    pub er: Option<f64>,
    pub k_xy: Option<f64>,
    pub k_z: Option<f64>,
}

impl StackupContext {
    /// Extract a [`StackupContext`] from any `AspectKind::Stackup` block in `doc`.
    pub fn from_document(doc: &AedaDocument, source_file: &str) -> Option<Self> {
        let a = doc.aspects.iter().find(|a| a.kind == AspectKind::Stackup)?;
        Some(Self {
            source_file: source_file.to_string(),
            prepreg_height_mm: a
                .params
                .get("prepreg_height")
                .or_else(|| a.params.get("height"))
                .and_then(|v| parse_length_mm(v)),
            copper_outer_mm: a
                .params
                .get("copper_outer")
                .or_else(|| a.params.get("thickness"))
                .and_then(|v| parse_length_mm(v)),
            er: a.params.get("er").and_then(|v| parse_leading_f64(v)),
            k_xy: a.params.get("k_xy").and_then(|v| parse_leading_f64(v)),
            k_z: a.params.get("k_z").and_then(|v| parse_leading_f64(v)),
        })
    }
}

/// Extract Tier-B microstrip impedance queries declared via `target_z0` params.
/// Inherits missing `height`, `thickness`, and `er` from `stackup` (`.oxmat`) when available.
pub fn extract_impedance_queries(
    doc: &AedaDocument,
    source_file: &str,
) -> Vec<ExtractedImpedanceQuery> {
    extract_impedance_queries_with_stackup(doc, source_file, None)
}

/// Stackup-aware variant of [`extract_impedance_queries`] (resolves `.oxmat` tensors).
pub fn extract_impedance_queries_with_stackup(
    doc: &AedaDocument,
    source_file: &str,
    stackup: Option<&StackupContext>,
) -> Vec<ExtractedImpedanceQuery> {
    let mut out = Vec::new();
    for a in &doc.aspects {
        if let Some(target_s) = a.params.get("target_z0")
            && let Some(target_z0_ohm) = parse_leading_f64(target_s)
        {
            out.push(ExtractedImpedanceQuery {
                file: source_file.to_string(),
                sid: a.target.0.clone(),
                width_mm: a
                    .params
                    .get("width")
                    .and_then(|v| parse_length_mm(v))
                    .unwrap_or(0.2),
                spacing_mm: a
                    .params
                    .get("spacing")
                    .and_then(|v| parse_length_mm(v))
                    .unwrap_or(0.2),
                height_mm: a
                    .params
                    .get("height")
                    .and_then(|v| parse_length_mm(v))
                    .or_else(|| stackup.and_then(|s| s.prepreg_height_mm))
                    .unwrap_or(0.11),
                thickness_mm: a
                    .params
                    .get("thickness")
                    .and_then(|v| parse_length_mm(v))
                    .or_else(|| stackup.and_then(|s| s.copper_outer_mm))
                    .unwrap_or(0.035),
                er: a
                    .params
                    .get("er")
                    .and_then(|v| parse_leading_f64(v))
                    .or_else(|| stackup.and_then(|s| s.er))
                    .unwrap_or(4.2),
                target_z0_ohm,
                tolerance_pct: a
                    .params
                    .get("z0_tol_pct")
                    .and_then(|v| parse_leading_f64(v))
                    .unwrap_or(10.0),
            });
        }
    }
    out
}

/// Extract Tier-B IPC-2152 thermal/current queries declared via `i_rms` params.
pub fn extract_thermal_queries(
    doc: &AedaDocument,
    source_file: &str,
) -> Vec<ExtractedThermalQuery> {
    extract_thermal_queries_with_stackup(doc, source_file, None)
}

/// Stackup-aware variant of [`extract_thermal_queries`] (resolves `.oxmat` copper thickness).
pub fn extract_thermal_queries_with_stackup(
    doc: &AedaDocument,
    source_file: &str,
    stackup: Option<&StackupContext>,
) -> Vec<ExtractedThermalQuery> {
    let mut out = Vec::new();
    for a in &doc.aspects {
        if let Some(i_s) = a.params.get("i_rms")
            && let Some(current_a) = parse_leading_f64(i_s)
        {
            out.push(ExtractedThermalQuery {
                file: source_file.to_string(),
                sid: a.target.0.clone(),
                current_a,
                width_mm: a
                    .params
                    .get("width")
                    .and_then(|v| parse_length_mm(v))
                    .unwrap_or(0.2),
                thickness_mm: a
                    .params
                    .get("thickness")
                    .and_then(|v| parse_length_mm(v))
                    .or_else(|| stackup.and_then(|s| s.copper_outer_mm))
                    .unwrap_or(0.035),
                max_temp_rise_c: a
                    .params
                    .get("max_dt")
                    .and_then(|v| parse_leading_f64(v))
                    .unwrap_or(20.0),
            });
        }
    }
    out
}

fn parse_leading_f64(s: &str) -> Option<f64> {
    let tok = s.split_whitespace().next()?;
    let trimmed = tok.trim_end_matches(|c: char| !c.is_ascii_digit() && c != '.' && c != '-');
    trimmed.parse::<f64>().ok()
}

fn parse_length_mm(s: &str) -> Option<f64> {
    let q = crate::units::parse_quantity(s).ok()?;
    q.to_mm_f64()
}

fn sanitize_sid(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Cached Tier-B verification outcome storing real contract counts (F-01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedVerify {
    pub diagnostics: Vec<ContractDiagnostic>,
    pub contracts_evaluated: usize,
}

/// Merkle-keyed cache for Tier-B verification diagnostics `(shard_hash, stackup_hash)`.
/// Keeps unchanged modules at ~0 µs across parallel RL rollouts.
#[derive(Debug, Default, Clone)]
pub struct VerifyCache {
    entries: BTreeMap<(String, String), CachedVerify>,
}

impl VerifyCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, shard_hash: &str, stackup_hash: &str) -> Option<&CachedVerify> {
        self.entries
            .get(&(shard_hash.to_string(), stackup_hash.to_string()))
    }

    pub fn insert(
        &mut self,
        shard_hash: String,
        stackup_hash: String,
        diagnostics: Vec<ContractDiagnostic>,
        contracts_evaluated: usize,
    ) {
        self.entries.insert(
            (shard_hash, stackup_hash),
            CachedVerify {
                diagnostics,
                contracts_evaluated,
            },
        );
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
