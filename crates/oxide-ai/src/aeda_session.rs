use std::collections::BTreeSet;

use oxide_aeda::{AedaDocument, emit_aeda};
use serde::{Deserialize, Serialize};

/// 3-line AEDA v2.0 grammar legend replacing multi-kilobyte rulebooks.
pub const AEDA_COMPACT_LEGEND: &str = "\
#!aeda/2 u=100um | pipe-delimited canonical IR (@B/@D/@F/@M/@P/@N/@C/@S/@L/@T/@Z/@H)
Reason freely in <scratchpad>, then emit ONLY keyed deltas (@H base=<8hex>, +P/-P/~P/~N/~L/~T)
or whole @M module replacement (<300 tok). Never rewrite unchanged board sections.";

/// Immutable KV-cache prefix manager for multi-turn agent loops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KvCachePrefix {
    pub system_prompt: String,
    pub initial_snapshot: String,
    pub min_cache_tokens: usize,
}

impl KvCachePrefix {
    /// Build an immutable token-0 prefix from `system_prompt` and the initial `#!aeda/2` snapshot.
    /// Applies break-even padding up to `min_cache_tokens` (e.g. 1024) when estimated tokens >= 221
    /// so 10-turn sessions capture the 90%–95% KV-cache read discount.
    pub fn build(system_prompt: &str, doc: &AedaDocument, min_cache_tokens: usize) -> Self {
        let initial_snapshot = emit_aeda(doc);
        let mut combined = format!("{system_prompt}\n{AEDA_COMPACT_LEGEND}\n{initial_snapshot}");
        let est_tokens = combined.len() / 4;
        if min_cache_tokens > 0 && est_tokens >= 221 && est_tokens < min_cache_tokens {
            let needed_chars = (min_cache_tokens - est_tokens) * 4;
            combined.push_str("\n# kv_pad ");
            combined.extend(std::iter::repeat_n('.', needed_chars));
        }
        Self {
            system_prompt: combined,
            initial_snapshot,
            min_cache_tokens,
        }
    }

    /// Format a compact ~35-token verification verdict to append to the session tail
    /// without mutating the cached prefix.
    pub fn format_verdict(
        new_root: &str,
        drc_errors: usize,
        erc_score: f64,
        sim_summary: Option<&str>,
    ) -> String {
        let sim = sim_summary.unwrap_or("SIM:none");
        format!(
            "VERDICT root={new_root} drc_err={drc_errors} erc_r={erc_score:.2} {sim}"
        )
    }
}

/// Runtime $\Gamma$-slotted grammar environment extracted from active `@P` and `@F` tables.
/// Prevents ghost pin/net/refdes hallucinations when passed to LLGuidance-style decoders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GammaSlotEnvironment {
    pub refdes: Vec<String>,
    pub nets: Vec<String>,
    pub footprints: Vec<String>,
    pub pin_refs: Vec<String>,
    pub layers: Vec<String>,
}

impl GammaSlotEnvironment {
    /// Compile the active $\Gamma$ slot vocabulary directly from `doc`.
    pub fn from_document(doc: &AedaDocument) -> Self {
        let mut refdes = BTreeSet::new();
        let mut footprints = BTreeSet::new();
        let mut pin_refs = BTreeSet::new();
        let mut nets = BTreeSet::new();

        let fp_map: std::collections::HashMap<&str, &oxide_aeda::FootprintOntology> =
            doc.footprints.iter().map(|f| (f.id.as_str(), f)).collect();

        for p in &doc.parts {
            refdes.insert(p.id.clone());
            footprints.insert(p.fp.clone());
            if let Some(fp) = fp_map.get(p.fp.as_str()) {
                for pin in fp.pins.keys() {
                    pin_refs.insert(format!("{}.{pin}", p.id));
                }
            }
        }
        for n in &doc.nets {
            nets.insert(n.net.clone());
            for pin in &n.pins {
                pin_refs.insert(pin.clone());
            }
        }

        let layers = vec![
            "F".to_string(),
            "In1".to_string(),
            "In2".to_string(),
            "B".to_string(),
        ];

        Self {
            refdes: refdes.into_iter().collect(),
            nets: nets.into_iter().collect(),
            footprints: footprints.into_iter().collect(),
            pin_refs: pin_refs.into_iter().collect(),
            layers,
        }
    }

    /// Emit a constrained JSON Schema fragment for final edit payloads (LLGuidance-compatible).
    pub fn to_json_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "required": ["base_root", "ops"],
            "additionalProperties": false,
            "properties": {
                "base_root": { "type": "string", "pattern": "^[0-9a-f]{8}$" },
                "ops": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "required": ["op"],
                        "properties": {
                            "op": { "enum": ["+P", "-P", "~P", "~N", "~L", "~T", "@M"] },
                            "id": { "enum": self.refdes },
                            "net": { "enum": self.nets },
                            "fp": { "enum": self.footprints },
                            "pin_ref": { "enum": self.pin_refs },
                            "layer": { "enum": self.layers }
                        }
                    }
                }
            }
        })
    }
}

/// Adaptive edit routing mode based on task locality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditRouteMode {
    /// Localized attribute/net/placement edit -> keyed semantic delta (`+P`, `-P`, `~P`, `~N`).
    KeyedDelta,
    /// Structural refactor of a compact `@M` module (<300 tokens) -> whole-module regeneration.
    WholeModuleRegen,
}

/// Route an edit request to keyed delta or whole-module regeneration.
pub fn route_edit_mode(module_token_estimate: usize, is_structural_refactor: bool) -> EditRouteMode {
    if is_structural_refactor && module_token_estimate < 300 {
        EditRouteMode::WholeModuleRegen
    } else {
        EditRouteMode::KeyedDelta
    }
}
