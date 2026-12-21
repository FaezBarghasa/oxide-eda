use std::collections::HashMap;

use crate::canonical::canonicalize;
use crate::model::{AedaDocument, ModuleDef, NetEntry, PartEntry, PlacementEntry, RouteEntry};
use crate::parser::expand_stride_values;

/// Expand all `@M` parameterized module instantiations (`L[0..N]|@M:name|...`)
/// and range-indexed `@P`/`@L`/`@T` rows into a concrete, flat [`AedaDocument`]
/// ready for ERC, DRC, physics, and SPICE verification.
pub fn expand_modules(doc: &AedaDocument) -> AedaDocument {
    let mut out = doc.clone();
    let mod_map: HashMap<&str, &ModuleDef> =
        doc.modules.iter().map(|m| (m.name.as_str(), m)).collect();

    let mut expanded_parts = Vec::new();
    let mut expanded_nets = doc.nets.clone();
    let mut expanded_placements = Vec::new();
    let mut expanded_routes = doc.routes.clone();

    let placement_map: HashMap<&str, &PlacementEntry> =
        doc.placement.iter().map(|l| (l.id.as_str(), l)).collect();

    for part in &doc.parts {
        if let Some((prefix, start, end)) = parse_range_id(&part.id)
            && let Some(mod_name) = part.fp.strip_prefix("@M:")
            && let Some(mdef) = mod_map.get(mod_name)
        {
            let count = end - start + 1;
            let base_pl = placement_map.get(part.id.as_str()).copied();
            let xs = base_pl
                .map(|p| expand_stride_values(&p.x, count))
                .unwrap_or_else(|| vec!["0".to_string(); count]);
            let ys = base_pl
                .map(|p| expand_stride_values(&p.y, count))
                .unwrap_or_else(|| vec!["0".to_string(); count]);

            for idx in 0..count {
                let ch_num = start + idx;
                let inst_prefix = format!("{prefix}{ch_num}_");
                let base_x: i64 = xs[idx].parse().unwrap_or(0);
                let base_y: i64 = ys[idx].parse().unwrap_or(0);

                for line in &mdef.body_lines {
                    let line = line.trim();
                    if let Some(rest) = line.strip_prefix("P:") {
                        for item in rest.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            let f: Vec<&str> = item.split('|').map(str::trim).collect();
                            if f.len() >= 5 {
                                expanded_parts.push(PartEntry {
                                    id: format!("{inst_prefix}{}", f[0]),
                                    fp: f[1].to_string(),
                                    val: f[2].to_string(),
                                    mpn: f[3].to_string(),
                                    spec: f[4].to_string(),
                                    grp: part.grp.clone(),
                                });
                            }
                        }
                    } else if let Some(rest) = line.strip_prefix("N:") {
                        for item in rest.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            let f: Vec<&str> = item.split('|').map(str::trim).collect();
                            if f.len() >= 3 {
                                let pins = f[2]
                                    .split_whitespace()
                                    .map(|p| format!("{inst_prefix}{p}"))
                                    .collect();
                                expanded_nets.push(NetEntry {
                                    net: format!("{inst_prefix}{}", f[0]),
                                    class: f[1].to_string(),
                                    pins,
                                });
                            }
                        }
                    } else if let Some(rest) = line.strip_prefix("L:") {
                        for item in rest.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            let f: Vec<&str> = item.split('|').map(str::trim).collect();
                            if f.len() >= 2 {
                                let coords: Vec<&str> = f[1].split(',').map(str::trim).collect();
                                let dx: i64 =
                                    coords.first().and_then(|v| v.parse().ok()).unwrap_or(0);
                                let dy: i64 =
                                    coords.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                                let rot: i32 =
                                    coords.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                                let side = coords.get(3).copied().unwrap_or("F").to_string();
                                expanded_placements.push(PlacementEntry {
                                    id: format!("{inst_prefix}{}", f[0]),
                                    x: (base_x + dx).to_string(),
                                    y: (base_y + dy).to_string(),
                                    rot,
                                    side,
                                    locked: false,
                                });
                            }
                        }
                    } else if let Some(rest) = line.strip_prefix("T:") {
                        for item in rest.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                            let f: Vec<&str> = item.split('|').map(str::trim).collect();
                            if f.len() >= 3 {
                                expanded_routes.push(RouteEntry {
                                    net: format!("{inst_prefix}{}", f[0]),
                                    width: f[1].to_string(),
                                    path: f[2].to_string(),
                                });
                            }
                        }
                    }
                }
            }
            continue;
        }
        expanded_parts.push(part.clone());
    }

    for pl in &doc.placement {
        if parse_range_id(&pl.id).is_none() {
            expanded_placements.push(pl.clone());
        }
    }

    out.parts = expanded_parts;
    out.nets = expanded_nets;
    out.placement = expanded_placements;
    out.routes = expanded_routes;
    out.modules.clear();
    canonicalize(&mut out);
    out
}

/// Parse `L[0..3]` into `("L", 0, 3)`.
pub fn parse_range_id(id: &str) -> Option<(&str, usize, usize)> {
    let (prefix, rest) = id.split_once('[')?;
    let inner = rest.strip_suffix(']')?;
    let (s, e) = inner.split_once("..")?;
    let start: usize = s.parse().ok()?;
    let end: usize = e.parse().ok()?;
    if end >= start {
        Some((prefix, start, end))
    } else {
        None
    }
}
