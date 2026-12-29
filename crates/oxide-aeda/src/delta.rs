use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::canonical::canonicalize;
use crate::model::{
    AedaDocument, AedaError, AspectBlock, AspectKind, ModuleDef, PartEntry, PlacementEntry,
    RouteEntry, Sid,
};

/// Atomic keyed-delta operation targeting an AEDA v2.0 document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeltaOp {
    AddPart(PartEntry),
    RemovePart {
        id: String,
    },
    UpdatePart {
        id: String,
        fp: Option<String>,
        val: Option<String>,
        mpn: Option<String>,
        spec: Option<String>,
        grp: Option<String>,
    },
    UpdateNet {
        net: String,
        class: Option<String>,
        pins_add: Vec<String>,
        pins_remove: Vec<String>,
    },
    UpdatePlacement {
        id: String,
        x: Option<String>,
        y: Option<String>,
        rot: Option<i32>,
        side: Option<String>,
        locked: Option<bool>,
    },
    UpdateRoute(RouteEntry),
    ReplaceModule(ModuleDef),
}

/// A Merkle-guarded batch of keyed delta operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaBatch {
    pub base_root: String,
    pub ops: Vec<DeltaOp>,
}

/// Parse compact keyed-delta text (`@H base=<8hex>`, `+P ...`, `-P id`, `~P id k=v`, `~N net pins+=... pins-=...`).
pub fn parse_delta_text(text: &str) -> Result<DeltaBatch, AedaError> {
    let mut base_root = String::new();
    let mut ops = Vec::new();

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("@H ") {
            for tok in rest.split_whitespace() {
                if let Some(val) = tok.strip_prefix("base=") {
                    base_root = val.to_string();
                }
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("+P ") {
            let fields: Vec<&str> = rest.split('|').map(str::trim).collect();
            if fields.len() < 6 {
                return Err(AedaError::Parse {
                    line: line_no,
                    message: "+P requires 6 pipe fields".to_string(),
                });
            }
            ops.push(DeltaOp::AddPart(PartEntry {
                id: fields[0].to_string(),
                fp: fields[1].to_string(),
                val: fields[2].to_string(),
                mpn: fields[3].to_string(),
                spec: fields[4].to_string(),
                grp: fields[5].to_string(),
            }));
            continue;
        }
        if let Some(id) = line.strip_prefix("-P ") {
            ops.push(DeltaOp::RemovePart {
                id: id.trim().to_string(),
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("~P ") {
            let mut tokens = rest.split_whitespace();
            let id = tokens
                .next()
                .ok_or_else(|| AedaError::Parse {
                    line: line_no,
                    message: "~P requires part id".to_string(),
                })?
                .to_string();
            let (mut fp, mut val, mut mpn, mut spec, mut grp) = (None, None, None, None, None);
            for tok in tokens {
                if let Some((k, v)) = tok.split_once('=') {
                    match k {
                        "fp" => fp = Some(v.to_string()),
                        "val" => val = Some(v.to_string()),
                        "mpn" => mpn = Some(v.to_string()),
                        "spec" => spec = Some(v.to_string()),
                        "grp" => grp = Some(v.to_string()),
                        _ => {}
                    }
                }
            }
            ops.push(DeltaOp::UpdatePart {
                id,
                fp,
                val,
                mpn,
                spec,
                grp,
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("~N ") {
            let mut tokens = rest.split_whitespace();
            let net = tokens
                .next()
                .ok_or_else(|| AedaError::Parse {
                    line: line_no,
                    message: "~N requires net name".to_string(),
                })?
                .to_string();
            let mut class = None;
            let mut pins_add = Vec::new();
            let mut pins_remove = Vec::new();
            for tok in tokens {
                if let Some(v) = tok.strip_prefix("pins+=") {
                    pins_add.extend(
                        v.split(',')
                            .filter(|s| !s.is_empty())
                            .map(ToString::to_string),
                    );
                } else if let Some(v) = tok.strip_prefix("pins-=") {
                    pins_remove.extend(
                        v.split(',')
                            .filter(|s| !s.is_empty())
                            .map(ToString::to_string),
                    );
                } else if let Some(v) = tok.strip_prefix("class=") {
                    class = Some(v.to_string());
                }
            }
            ops.push(DeltaOp::UpdateNet {
                net,
                class,
                pins_add,
                pins_remove,
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("~L ") {
            let mut tokens = rest.split_whitespace();
            let id = tokens
                .next()
                .ok_or_else(|| AedaError::Parse {
                    line: line_no,
                    message: "~L requires placement id".to_string(),
                })?
                .to_string();
            let (mut x, mut y, mut rot, mut side, mut locked) = (None, None, None, None, None);
            for tok in tokens {
                if let Some((k, v)) = tok.split_once('=') {
                    match k {
                        "x" => x = Some(v.to_string()),
                        "y" => y = Some(v.to_string()),
                        "rot" => rot = v.parse().ok(),
                        "s" | "side" => side = Some(v.to_string()),
                        "lk" | "locked" => locked = Some(matches!(v, "1" | "true")),
                        _ => {}
                    }
                }
            }
            ops.push(DeltaOp::UpdatePlacement {
                id,
                x,
                y,
                rot,
                side,
                locked,
            });
            continue;
        }
        if let Some(rest) = line.strip_prefix("~T ") {
            let fields: Vec<&str> = rest.split('|').map(str::trim).collect();
            if fields.len() < 3 {
                return Err(AedaError::Parse {
                    line: line_no,
                    message: "~T requires 3 pipe fields".to_string(),
                });
            }
            ops.push(DeltaOp::UpdateRoute(RouteEntry {
                net: fields[0].to_string(),
                width: fields[1].to_string(),
                path: fields[2].to_string(),
            }));
            continue;
        }
        return Err(AedaError::Parse {
            line: line_no,
            message: format!("unknown delta op `{line}`"),
        });
    }

    if base_root.is_empty() {
        return Err(AedaError::InvalidHeader(
            "delta batch missing `@H base=<8hex>`".to_string(),
        ));
    }

    Ok(DeltaBatch { base_root, ops })
}

/// Apply a [`DeltaBatch`] atomically after verifying `base_root` matches `doc.hashes.root`.
/// Returns the updated `new_root` digest.
pub fn apply_delta_batch(doc: &mut AedaDocument, batch: &DeltaBatch) -> Result<String, AedaError> {
    if !doc.hashes.root.is_empty() && doc.hashes.root != batch.base_root {
        return Err(AedaError::MerkleMismatch {
            expected: batch.base_root.clone(),
            actual: doc.hashes.root.clone(),
        });
    }

    let mut next = doc.clone();
    for op in &batch.ops {
        match op {
            DeltaOp::AddPart(p) => {
                next.parts.retain(|existing| existing.id != p.id);
                next.parts.push(p.clone());
            }
            DeltaOp::RemovePart { id } => {
                let before = next.parts.len();
                next.parts.retain(|p| &p.id != id);
                if next.parts.len() == before {
                    return Err(AedaError::DeltaTargetNotFound(format!("part `{id}`")));
                }
                next.placement.retain(|l| &l.id != id);
            }
            DeltaOp::UpdatePart {
                id,
                fp,
                val,
                mpn,
                spec,
                grp,
            } => {
                let part = next
                    .parts
                    .iter_mut()
                    .find(|p| &p.id == id)
                    .ok_or_else(|| AedaError::DeltaTargetNotFound(format!("part `{id}`")))?;
                if let Some(v) = fp {
                    part.fp = v.clone();
                }
                if let Some(v) = val {
                    part.val = v.clone();
                }
                if let Some(v) = mpn {
                    part.mpn = v.clone();
                }
                if let Some(v) = spec {
                    part.spec = v.clone();
                }
                if let Some(v) = grp {
                    part.grp = v.clone();
                }
            }
            DeltaOp::UpdateNet {
                net,
                class,
                pins_add,
                pins_remove,
            } => {
                let entry = next
                    .nets
                    .iter_mut()
                    .find(|n| &n.net == net)
                    .ok_or_else(|| AedaError::DeltaTargetNotFound(format!("net `{net}`")))?;
                if let Some(c) = class {
                    entry.class = c.clone();
                }
                entry.pins.retain(|p| !pins_remove.contains(p));
                for p in pins_add {
                    if !entry.pins.contains(p) {
                        entry.pins.push(p.clone());
                    }
                }
            }
            DeltaOp::UpdatePlacement {
                id,
                x,
                y,
                rot,
                side,
                locked,
            } => {
                if let Some(pl) = next.placement.iter_mut().find(|l| &l.id == id) {
                    if let Some(v) = x {
                        pl.x = v.clone();
                    }
                    if let Some(v) = y {
                        pl.y = v.clone();
                    }
                    if let Some(v) = rot {
                        pl.rot = *v;
                    }
                    if let Some(v) = side {
                        pl.side = v.clone();
                    }
                    if let Some(v) = locked {
                        pl.locked = *v;
                    }
                } else {
                    next.placement.push(PlacementEntry {
                        id: id.clone(),
                        x: x.clone().unwrap_or_else(|| "0".to_string()),
                        y: y.clone().unwrap_or_else(|| "0".to_string()),
                        rot: rot.unwrap_or(0),
                        side: side.clone().unwrap_or_else(|| "F".to_string()),
                        locked: locked.unwrap_or(false),
                    });
                }
            }
            DeltaOp::UpdateRoute(route) => {
                next.routes.retain(|r| r.net != route.net);
                next.routes.push(route.clone());
            }
            DeltaOp::ReplaceModule(module) => {
                next.modules.retain(|m| m.name != module.name);
                next.modules.push(module.clone());
            }
        }
    }

    canonicalize(&mut next);
    let new_root = next.hashes.root.clone();
    *doc = next;
    Ok(new_root)
}

/// Shard-scoped AST delta targeting an exact `SID` inside a single `.ox*` shard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardDelta {
    pub shard_path: PathBuf,
    pub base_hash: String,
    pub target_sid: Sid,
    pub op: ShardDeltaOp,
}

/// Operations supported by [`ShardDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShardDeltaOp {
    SetParam {
        key: String,
        value: String,
    },
    MoveEntity {
        x: String,
        y: String,
        rot: Option<i32>,
    },
    UpsertAspect(AspectBlock),
    RemoveAspect {
        kind: AspectKind,
    },
}

/// Apply a [`ShardDelta`] atomically against `doc`, validating `base_hash` when non-empty.
pub fn apply_shard_delta(doc: &mut AedaDocument, delta: &ShardDelta) -> Result<String, AedaError> {
    if !delta.base_hash.is_empty()
        && !doc.hashes.root.is_empty()
        && doc.hashes.root != delta.base_hash
    {
        return Err(AedaError::MerkleMismatch {
            expected: delta.base_hash.clone(),
            actual: doc.hashes.root.clone(),
        });
    }

    let mut next = doc.clone();
    match &delta.op {
        ShardDeltaOp::SetParam { key, value } => {
            let aspect = next
                .aspects
                .iter_mut()
                .find(|a| a.target == delta.target_sid)
                .ok_or_else(|| AedaError::DeltaTargetNotFound(delta.target_sid.0.clone()))?;
            aspect.params.insert(key.clone(), value.clone());
        }
        ShardDeltaOp::MoveEntity { x, y, rot } => {
            if let Some(pl) = next
                .placement
                .iter_mut()
                .find(|l| l.id == delta.target_sid.0)
            {
                pl.x = x.clone();
                pl.y = y.clone();
                if let Some(r) = rot {
                    pl.rot = *r;
                }
            } else if let Some(aspect) = next
                .aspects
                .iter_mut()
                .find(|a| a.target == delta.target_sid)
            {
                aspect.params.insert("x".into(), x.clone());
                aspect.params.insert("y".into(), y.clone());
                if let Some(r) = rot {
                    aspect.params.insert("rot".into(), r.to_string());
                }
            } else {
                return Err(AedaError::DeltaTargetNotFound(delta.target_sid.0.clone()));
            }
        }
        ShardDeltaOp::UpsertAspect(block) => {
            next.aspects
                .retain(|a| !(a.kind == block.kind && a.target == block.target));
            next.aspects.push(block.clone());
        }
        ShardDeltaOp::RemoveAspect { kind } => {
            let before = next.aspects.len();
            next.aspects
                .retain(|a| !(a.kind == *kind && a.target == delta.target_sid));
            if next.aspects.len() == before {
                return Err(AedaError::DeltaTargetNotFound(format!(
                    "{}:{}",
                    kind.as_str(),
                    delta.target_sid
                )));
            }
        }
    }

    canonicalize(&mut next);
    let new_root = next.hashes.root.clone();
    *doc = next;
    Ok(new_root)
}

/// Patch a single `key = value` literal inside raw shard text in-place, preserving
/// surrounding comments, inline trailing comments, blank lines, and nested braces.
pub fn patch_param_literal_in_text(
    source: &str,
    target_sid: &str,
    key: &str,
    new_value: &str,
) -> Result<String, AedaError> {
    let mut in_target = false;
    let mut brace_depth: usize = 0;
    let mut out = String::with_capacity(source.len() + new_value.len());
    let mut replaced = false;

    for segment in source.split_inclusive('\n') {
        let trimmed = segment.trim();
        if !in_target {
            if let Some(rest) = trimmed.strip_prefix("aspect ")
                && let Some((_, sid_part)) = rest.split_once(" for ")
            {
                let sid = sid_part.trim().trim_end_matches('{').trim();
                if sid == target_sid {
                    in_target = true;
                    brace_depth = 1;
                }
            }
            out.push_str(segment);
            continue;
        }

        // Only match top-level `key = value` assignments within the target aspect.
        if brace_depth == 1
            && !replaced
            && let Some((lhs, rhs)) = trimmed.split_once('=')
            && lhs.trim() == key
            && !lhs.trim().contains(' ')
        {
            let indent_len = segment.len() - segment.trim_start().len();
            let indent = &segment[..indent_len];
            let newline = if segment.ends_with('\n') { "\n" } else { "" };
            let trailing_comment = extract_inline_comment(rhs);
            if trailing_comment.is_empty() {
                out.push_str(&format!("{indent}{key} = {new_value}{newline}"));
            } else {
                out.push_str(&format!(
                    "{indent}{key} = {new_value} {trailing_comment}{newline}"
                ));
            }
            replaced = true;
            continue;
        }

        let opens = trimmed.bytes().filter(|&b| b == b'{').count();
        let closes = trimmed.bytes().filter(|&b| b == b'}').count();
        brace_depth = brace_depth.saturating_add(opens).saturating_sub(closes);
        if brace_depth == 0 {
            in_target = false;
        }
        out.push_str(segment);
    }

    if !replaced {
        return Err(AedaError::DeltaTargetNotFound(format!(
            "{target_sid}.{key}"
        )));
    }
    Ok(out)
}

fn extract_inline_comment(rhs: &str) -> &str {
    for marker in ["#", "//"] {
        if let Some(pos) = rhs.find(marker) {
            return rhs[pos..].trim_end();
        }
    }
    ""
}
