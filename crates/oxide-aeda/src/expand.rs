use std::collections::HashMap;

use crate::canonical::canonicalize;
use crate::model::{
    AedaDocument, AspectBlock, ModuleDef, NetEntry, ParametricGeom, PartEntry, PlacementEntry,
    RouteEntry,
};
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

/// Concrete 2D drawing primitive lowered from parametric aspect geometry.
#[derive(Debug, Clone, PartialEq)]
pub enum Primitive2d {
    RoundRectPad {
        id: String,
        x_mm: f64,
        y_mm: f64,
        w_mm: f64,
        h_mm: f64,
        radius_mm: f64,
    },
    Via {
        id: String,
        x_mm: f64,
        y_mm: f64,
        drill_mm: f64,
        pad_mm: f64,
    },
    Segment {
        id: String,
        x1_mm: f64,
        y1_mm: f64,
        x2_mm: f64,
        y2_mm: f64,
        width_mm: f64,
    },
}

/// Concrete 3D box/extrusion descriptor lowered for `oxide-3d-model-importer` & FEA meshers.
#[derive(Debug, Clone, PartialEq)]
pub struct Solid3dDescriptor {
    pub id: String,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub z_min_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub height_mm: f64,
    pub material: String,
    pub is_die_heat_region: bool,
    pub power_expr: Option<String>,
}

/// Combined 2D + 3D expanded geometry emitted from an [`AspectBlock`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExpandedGeometry {
    pub primitives_2d: Vec<Primitive2d>,
    /// Closed copper band boundary edges produced by `oxide_geom` for `Polyline` geometry.
    pub band_edges_2d: Vec<[[f64; 2]; 2]>,
    pub solids_3d: Vec<Solid3dDescriptor>,
}

/// Deterministically expand parametric geometry primitives inside an [`AspectBlock`].
pub fn expand_parametric_primitives(aspect: &AspectBlock) -> ExpandedGeometry {
    let mut out = ExpandedGeometry::default();
    let parse_mm = |s: &str, default: f64| -> f64 {
        s.trim()
            .trim_end_matches("mm")
            .trim()
            .parse::<f64>()
            .unwrap_or(default)
    };

    for g in &aspect.geometry {
        match g {
            ParametricGeom::RoundRect {
                id,
                w_mm,
                h_mm,
                radius_mm,
            } => {
                out.primitives_2d.push(Primitive2d::RoundRectPad {
                    id: id.clone(),
                    x_mm: 0.0,
                    y_mm: 0.0,
                    w_mm: parse_mm(w_mm, 0.0),
                    h_mm: parse_mm(h_mm, 0.0),
                    radius_mm: parse_mm(radius_mm, 0.0),
                });
            }
            ParametricGeom::ChamferRect {
                id,
                w_mm,
                h_mm,
                chamfer_mm,
            } => {
                out.primitives_2d.push(Primitive2d::RoundRectPad {
                    id: id.clone(),
                    x_mm: 0.0,
                    y_mm: 0.0,
                    w_mm: parse_mm(w_mm, 0.0),
                    h_mm: parse_mm(h_mm, 0.0),
                    radius_mm: parse_mm(chamfer_mm, 0.0),
                });
            }
            ParametricGeom::Polyline {
                id,
                width_mm,
                points,
            } => {
                let w = parse_mm(width_mm, 0.15);
                let pts_mm: Vec<[f64; 2]> = points
                    .iter()
                    .map(|(x, y)| [parse_mm(x, 0.0), parse_mm(y, 0.0)])
                    .collect();
                for (idx, win) in pts_mm.windows(2).enumerate() {
                    out.primitives_2d.push(Primitive2d::Segment {
                        id: format!("{id}_{idx}"),
                        x1_mm: win[0][0],
                        y1_mm: win[0][1],
                        x2_mm: win[1][0],
                        y2_mm: win[1][1],
                        width_mm: w,
                    });
                }
                out.band_edges_2d
                    .extend(offset_polyline_band_edges(&pts_mm, w));
            }
            ParametricGeom::ViaArray {
                id,
                rows,
                cols,
                pitch_mm,
                drill_mm,
                pad_mm,
            } => {
                let pitch = parse_mm(pitch_mm, 0.8);
                let drill = parse_mm(drill_mm, 0.3);
                let pad = parse_mm(pad_mm, 0.6);
                let ox = -((*cols as f64 - 1.0) * pitch) / 2.0;
                let oy = -((*rows as f64 - 1.0) * pitch) / 2.0;
                for r in 0..*rows {
                    for c in 0..*cols {
                        out.primitives_2d.push(Primitive2d::Via {
                            id: format!("{id}_{r}_{c}"),
                            x_mm: ox + c as f64 * pitch,
                            y_mm: oy + r as f64 * pitch,
                            drill_mm: drill,
                            pad_mm: pad,
                        });
                    }
                }
            }
            ParametricGeom::Extrude {
                id,
                w_mm,
                h_mm,
                height_mm,
                offset_z_mm,
                material,
            } => {
                out.solids_3d.push(Solid3dDescriptor {
                    id: id.clone(),
                    center_x_mm: 0.0,
                    center_y_mm: 0.0,
                    z_min_mm: parse_mm(offset_z_mm, 0.0),
                    w_mm: parse_mm(w_mm, 1.0),
                    h_mm: parse_mm(h_mm, 1.0),
                    height_mm: parse_mm(height_mm, 1.0),
                    material: material.clone(),
                    is_die_heat_region: false,
                    power_expr: None,
                });
            }
            ParametricGeom::DieRegion {
                id,
                w_mm,
                h_mm,
                thickness_mm,
                power_expr,
            } => {
                out.solids_3d.push(Solid3dDescriptor {
                    id: id.clone(),
                    center_x_mm: 0.0,
                    center_y_mm: 0.0,
                    z_min_mm: 0.0,
                    w_mm: parse_mm(w_mm, 1.0),
                    h_mm: parse_mm(h_mm, 1.0),
                    height_mm: parse_mm(thickness_mm, 0.2),
                    material: "silicon".to_string(),
                    is_die_heat_region: true,
                    power_expr: Some(power_expr.clone()),
                });
            }
            ParametricGeom::CsgOp { .. } => {}
        }
    }

    out
}

/// Offset an open 2D polyline trace (in mm) into its cleaned closed copper band
/// boundary edges by reusing `oxide_geom` (`MPL-2.0`, file-level copyleft, compatible
/// with workspace `GPL-3.0-or-later`).
///
/// Note on P3 license boundaries:
/// - `oxide_geom` (`MPL-2.0`) is reused directly here for 2D offsetting & area.
/// - `oxide_expr` (`GPL-3.0-or-later`, `Plain | Length | Angle` only) is intentionally
///   not linked into `oxide-aeda`; SI electrical/thermal checks stay in `crate::units`.
/// - `oxide_constraints` (`LGPL-2.1-or-later`) remains scoped to `pcb-geom`.
pub fn offset_polyline_band_edges(points_mm: &[[f64; 2]], width_mm: f64) -> Vec<[[f64; 2]; 2]> {
    if points_mm.len() < 2 || !width_mm.is_finite() || width_mm <= 0.0 {
        return Vec::new();
    }
    let polyline = oxide_geom::geom2d::Polyline {
        vertices: points_mm
            .iter()
            .copied()
            .map(oxide_geom::geom2d::PolylineVertex::straight)
            .collect(),
        closed: false,
    };
    let widths = vec![[width_mm, width_mm]; points_mm.len() - 1];
    oxide_geom::geom2d::band::polyline_band_boundary(&polyline, &widths, 0.25)
        .edges
        .into_iter()
        .map(|edge| edge.points)
        .collect()
}

/// Compute the signed area (in mm²) of a 2D polygon ring via `oxide_geom`.
pub fn polygon_signed_area_mm2(ring: &[[f64; 2]]) -> f64 {
    oxide_geom::geom2d::arrangement::signed_area(ring)
}

#[cfg(test)]
mod oxide_geom_reuse_tests {
    use super::*;

    #[test]
    fn offset_polyline_and_signed_area_delegate_to_oxide_geom() {
        let edges = offset_polyline_band_edges(&[[0.0, 0.0], [10.0, 0.0]], 2.0);
        assert_eq!(
            edges.len(),
            4,
            "single straight segment band should have 4 boundary edges"
        );
        let min_x = edges
            .iter()
            .flat_map(|e| [e[0][0], e[1][0]])
            .fold(f64::INFINITY, f64::min);
        let max_x = edges
            .iter()
            .flat_map(|e| [e[0][0], e[1][0]])
            .fold(f64::NEG_INFINITY, f64::max);
        let max_y = edges
            .iter()
            .flat_map(|e| [e[0][1], e[1][1]])
            .fold(f64::NEG_INFINITY, f64::max);
        let min_y = edges
            .iter()
            .flat_map(|e| [e[0][1], e[1][1]])
            .fold(f64::INFINITY, f64::min);
        assert!((min_x - 0.0).abs() < 1e-6);
        assert!((max_x - 10.0).abs() < 1e-6);
        assert!((max_y - 1.0).abs() < 1e-6);
        assert!((min_y + 1.0).abs() < 1e-6);

        let area = polygon_signed_area_mm2(&[[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]]);
        assert!((area - 12.0).abs() < 1e-9);

        let aspect = AspectBlock {
            kind: crate::model::AspectKind::PcbGeometry,
            target: crate::model::Sid("module.t.sw".into()),
            params: Default::default(),
            geometry: vec![ParametricGeom::Polyline {
                id: "seg".into(),
                width_mm: "2.0 mm".into(),
                points: vec![("0.0".into(), "0.0".into()), ("10.0".into(), "0.0".into())],
            }],
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        };
        let expanded = expand_parametric_primitives(&aspect);
        assert_eq!(expanded.primitives_2d.len(), 1);
        assert_eq!(expanded.band_edges_2d.len(), 4);
    }
}
