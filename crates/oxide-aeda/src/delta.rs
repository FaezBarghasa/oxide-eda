use crate::canonical::canonicalize;
use crate::model::{AedaDocument, AedaError, ModuleDef, PartEntry, PlacementEntry, RouteEntry};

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
