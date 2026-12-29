use std::collections::{BTreeMap, HashMap};

use super::surfaces::Axis2Placement3D;
use crate::vrml::parser::VrmlMesh;

/// Maximum STEP payload accepted by bounded inspection helpers (32 MiB, matching `sculta-cad`).
pub const MAX_STEP_BYTES: usize = 32 * 1024 * 1024;
/// Maximum STEP Part 21 entities inspected in a single document.
pub const MAX_STEP_ENTITIES: usize = 500_000;

/// Watertightness & structural summary produced by [`inspect_step_report`].
#[derive(Debug, Clone, PartialEq)]
pub struct StepImportReport {
    pub schema: String,
    pub unit_scale_mm: f64,
    pub entity_count: usize,
    pub products: Vec<String>,
    pub skipped_faces: BTreeMap<String, usize>,
    pub open_parts: Vec<String>,
    pub is_watertight: bool,
}

/// Inspect a STEP Part 21 document for schema, units, products, and unsupported surface types.
pub fn inspect_step_report(source: &str) -> StepImportReport {
    let mut schema = String::from("UNKNOWN");
    let mut unit_scale_mm = 1.0_f64;
    let mut entity_count = 0usize;
    let mut products = Vec::new();
    let mut skipped_faces = BTreeMap::new();

    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("FILE_SCHEMA") {
            if let Some(start) = trimmed.find('\'') {
                if let Some(end) = trimmed[start + 1..].find('\'') {
                    schema = trimmed[start + 1..start + 1 + end].to_owned();
                }
            }
        }
        if trimmed.starts_with('#') {
            entity_count += 1;
            if entity_count > MAX_STEP_ENTITIES {
                break;
            }
            if trimmed.contains("SI_UNIT")
                && trimmed.contains(".METRE.")
                && !trimmed.contains(".MILLI.")
            {
                unit_scale_mm = 1000.0;
            } else if trimmed.contains("CONVERSION_BASED_UNIT")
                && trimmed.to_ascii_uppercase().contains("'INCH'")
            {
                unit_scale_mm = 25.4;
            } else if trimmed.contains("=PRODUCT(") {
                if let Some(start) = trimmed.find('\'') {
                    if let Some(end) = trimmed[start + 1..].find('\'') {
                        let name = &trimmed[start + 1..start + 1 + end];
                        if !name.is_empty() {
                            products.push(name.to_owned());
                        }
                    }
                }
            } else if trimmed.contains("=B_SPLINE_SURFACE_WITH_KNOTS(") {
                *skipped_faces
                    .entry("B_SPLINE_SURFACE_WITH_KNOTS".to_owned())
                    .or_insert(0) += 1;
            }
        }
    }

    let is_watertight = skipped_faces.is_empty();
    StepImportReport {
        schema,
        unit_scale_mm,
        entity_count,
        products,
        skipped_faces,
        open_parts: Vec::new(),
        is_watertight,
    }
}

/// Resolved analytic curve geometry for `CIRCLE` / `ELLIPSE` edge
/// curves (P4): arc endpoints are sampled along these instead of
/// connecting edge vertices with a single straight chord.
#[derive(Debug, Clone, Copy)]
enum ResolvedCurve {
    Circle {
        placement: Axis2Placement3D,
        radius: f32,
    },
    Ellipse {
        placement: Axis2Placement3D,
        semi_major: f32,
        semi_minor: f32,
    },
}

const MAX_ARC_SEGMENTS: usize = 16;

fn resolve_placement(
    axis_id: u32,
    placement_refs: &HashMap<u32, Vec<u32>>,
    points: &HashMap<u32, [f32; 3]>,
    directions: &HashMap<u32, [f32; 3]>,
) -> Option<Axis2Placement3D> {
    let refs = placement_refs.get(&axis_id)?;
    let origin = *points.get(refs.first()?)?;
    let z = refs
        .get(1)
        .and_then(|id| directions.get(id).copied())
        .unwrap_or([0.0, 0.0, 1.0]);
    let ref_x = refs.get(2).and_then(|id| directions.get(id).copied());
    Some(Axis2Placement3D::from_axes(origin, z, ref_x))
}

fn sample_curve_points(
    curve: ResolvedCurve,
    p_start: [f32; 3],
    p_end: [f32; 3],
    same_sense: bool,
) -> Vec<[f32; 3]> {
    let (placement, rx, ry) = match curve {
        ResolvedCurve::Circle { placement, radius } => (placement, radius, radius),
        ResolvedCurve::Ellipse {
            placement,
            semi_major,
            semi_minor,
        } => (placement, semi_major, semi_minor),
    };
    if rx <= 1e-6 || ry <= 1e-6 {
        return Vec::new();
    }
    let ls = placement.to_local(p_start);
    let le = placement.to_local(p_end);
    let t0 = (ls[1] / ry).atan2(ls[0] / rx);
    let t1 = (le[1] / ry).atan2(le[0] / rx);
    let dist_sq = (p_end[0] - p_start[0]).powi(2)
        + (p_end[1] - p_start[1]).powi(2)
        + (p_end[2] - p_start[2]).powi(2);
    let mut delta = if dist_sq < 1e-8 {
        // Closed full circle/ellipse loop.
        if same_sense {
            std::f32::consts::TAU
        } else {
            -std::f32::consts::TAU
        }
    } else if same_sense {
        let mut d = t1 - t0;
        while d <= 0.0 {
            d += std::f32::consts::TAU;
        }
        d
    } else {
        let mut d = t1 - t0;
        while d >= 0.0 {
            d -= std::f32::consts::TAU;
        }
        d
    };
    if delta.abs() < 1e-4 {
        return Vec::new();
    }
    // Bound arc sweep to avoid blowing up triangle count on tiny fillets.
    delta = delta.clamp(-std::f32::consts::TAU, std::f32::consts::TAU);
    let segs = ((delta.abs() / (std::f32::consts::TAU / MAX_ARC_SEGMENTS as f32)).ceil() as usize)
        .clamp(2, MAX_ARC_SEGMENTS);
    let mut pts = Vec::with_capacity(segs - 1);
    for i in 1..segs {
        let frac = i as f32 / segs as f32;
        let t = t0 + delta * frac;
        let (st, ct) = t.sin_cos();
        pts.push(placement.to_world(rx * ct, ry * st, 0.0));
    }
    pts
}

#[derive(Debug)]
pub struct StepMeshResult {
    pub meshes: Vec<VrmlMesh>,
    pub face_colors: Vec<Option<[f32; 4]>>,
    pub unsupported_entities: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("missing DATA section")]
    DataSectionMissing,
    #[error("malformed entity at line {line}: {reason}")]
    MalformedEntity { line: usize, reason: String },
    #[error("malformed number at line {line}: {value}")]
    MalformedNumber { line: usize, value: String },
    #[error("no tessellatable geometry found")]
    EmptyGeometry,
}

#[derive(Clone, Debug)]
struct Entity {
    kind: String,
    params: String,
    line: usize,
}

/// Parse a STEP ISO-10303-21 DATA section into tessellated triangle meshes.
///
/// Supported paths:
/// - `ADVANCED_FACE` + `FACE_OUTER_BOUND` + `POLY_LOOP` + `VERTEX_POINT`
/// - `ADVANCED_FACE` + `FACE_BOUND` + `EDGE_LOOP` + `ORIENTED_EDGE` + `EDGE_CURVE`
pub fn parse_to_meshes(source: &str) -> Result<StepMeshResult, ParseError> {
    let data = extract_data_section(source).ok_or(ParseError::DataSectionMissing)?;
    let entities = parse_entities(data)?;

    let mut points: HashMap<u32, [f32; 3]> = HashMap::new();
    let mut vertex_to_point: HashMap<u32, u32> = HashMap::new();
    let mut poly_loops: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut edge_loops: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut oriented_edges: HashMap<u32, u32> = HashMap::new();
    let mut edge_curves: HashMap<u32, (u32, u32, u32)> = HashMap::new();
    let mut edge_same_sense: HashMap<u32, bool> = HashMap::new();
    let mut directions: HashMap<u32, [f32; 3]> = HashMap::new();
    let mut placement_refs: HashMap<u32, Vec<u32>> = HashMap::new();
    // geometry id -> (placement ref, semi-axis-1, semi-axis-2 as stored)
    let mut analytic_curves: HashMap<u32, (u32, f32, f32)> = HashMap::new();
    let mut face_bounds: HashMap<u32, u32> = HashMap::new();
    let mut advanced_faces: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut unsupported_entities: Vec<String> = Vec::new();

    for (&id, entity) in &entities {
        match entity.kind.as_str() {
            "CARTESIAN_POINT" => {
                let xyz = parse_cartesian_point(entity)?;
                points.insert(id, xyz);
            }
            "VERTEX_POINT" => {
                if let Some(point_ref) = first_ref(&entity.params) {
                    vertex_to_point.insert(id, point_ref);
                }
            }
            "POLY_LOOP" => {
                poly_loops.insert(id, parse_refs(&entity.params));
            }
            "EDGE_LOOP" => {
                edge_loops.insert(id, parse_refs(&entity.params));
            }
            "ORIENTED_EDGE" => {
                if let Some(curve_id) = parse_refs(&entity.params).last().copied() {
                    oriented_edges.insert(id, curve_id);
                }
            }
            "EDGE_CURVE" => {
                let refs = parse_refs(&entity.params);
                if refs.len() >= 3 {
                    edge_curves.insert(id, (refs[0], refs[1], refs[2]));
                    // Last token is the same_sense flag (.T./.F.).
                    edge_same_sense.insert(id, !entity.params.contains(".F."));
                }
            }
            "DIRECTION" => {
                if let Ok(nums) = parse_numbers(&entity.params, entity.line)
                    && nums.len() >= 3
                {
                    let v = [nums[0], nums[1], nums[2]];
                    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    if len > f32::EPSILON {
                        directions.insert(id, [v[0] / len, v[1] / len, v[2] / len]);
                    }
                }
            }
            "AXIS2_PLACEMENT_3D" => {
                placement_refs.insert(id, parse_refs(&entity.params));
            }
            "CIRCLE" => {
                if let (Some(axis), Ok(nums)) = (
                    first_ref(&entity.params),
                    parse_numbers(&entity.params, entity.line),
                ) && let Some(radius) = nums.last().copied()
                {
                    analytic_curves.insert(id, (axis, radius, radius));
                }
            }
            "ELLIPSE" => {
                if let (Some(axis), Ok(nums)) = (
                    first_ref(&entity.params),
                    parse_numbers(&entity.params, entity.line),
                ) && nums.len() >= 2
                {
                    let n = nums.len();
                    analytic_curves.insert(id, (axis, nums[n - 2], nums[n - 1]));
                }
            }
            "FACE_OUTER_BOUND" | "FACE_BOUND" => {
                if let Some(loop_ref) = first_ref(&entity.params) {
                    face_bounds.insert(id, loop_ref);
                }
            }
            "ADVANCED_FACE" => {
                advanced_faces.insert(id, parse_refs(&entity.params));
            }
            "CLOSED_SHELL"
            | "MANIFOLD_SOLID_BREP"
            | "PLANE"
            | "CYLINDRICAL_SURFACE"
            | "CONICAL_SURFACE"
            | "SPHERICAL_SURFACE"
            | "TOROIDAL_SURFACE"
            | "B_SPLINE_CURVE_WITH_KNOTS"
            | "B_SPLINE_SURFACE_WITH_KNOTS"
            | "RATIONAL_B_SPLINE_CURVE"
            | "RATIONAL_B_SPLINE_SURFACE"
            | "LINE"
            | "VECTOR" => {
                // Handled by `surfaces`, `nurbs`, and structural framing modules.
            }
            other if super::materials::is_style_entity(other) => {
                // Resolved below by `materials::resolve_styles`.
            }
            other => {
                // Keep an abbreviated list for diagnostics/warnings.
                if unsupported_entities.len() < 24 {
                    unsupported_entities.push(other.to_owned());
                }
            }
        }
    }

    let materials = super::materials::resolve_styles(
        entities
            .iter()
            .map(|(&id, e)| (id, e.kind.as_str(), e.params.as_str())),
    );
    let mut meshes = Vec::<VrmlMesh>::new();
    let mut face_colors = Vec::<Option<[f32; 4]>>::new();

    for (&face_id, bound_refs) in &advanced_faces {
        for bound_ref in bound_refs {
            let Some(loop_id) = face_bounds.get(bound_ref).copied() else {
                continue;
            };

            let loop_points = if let Some(vertex_refs) = poly_loops.get(&loop_id) {
                resolve_poly_loop_points(vertex_refs, &vertex_to_point, &points)
            } else if let Some(edge_refs) = edge_loops.get(&loop_id) {
                resolve_edge_loop_points(
                    edge_refs,
                    &oriented_edges,
                    &edge_curves,
                    &edge_same_sense,
                    &analytic_curves,
                    &placement_refs,
                    &directions,
                    &vertex_to_point,
                    &points,
                )
            } else {
                Vec::new()
            };

            if loop_points.len() >= 3 {
                let mesh = triangulate_polygon(&loop_points);
                if !mesh.indices.is_empty() {
                    meshes.push(mesh);
                    face_colors.push(materials.color_for(face_id));
                }
            }
        }
    }

    if meshes.is_empty() {
        return Err(ParseError::EmptyGeometry);
    }

    Ok(StepMeshResult {
        meshes,
        face_colors,
        unsupported_entities,
    })
}

fn extract_data_section(source: &str) -> Option<&str> {
    let upper = source.to_ascii_uppercase();
    let data_start = upper.find("DATA;")?;
    let data_body_start = data_start + "DATA;".len();
    let end_rel = upper[data_body_start..].find("ENDSEC;")?;
    Some(&source[data_body_start..data_body_start + end_rel])
}

fn parse_entities(data: &str) -> Result<HashMap<u32, Entity>, ParseError> {
    let mut out = HashMap::new();

    for (statement, line) in split_statements(data) {
        let trimmed = statement.trim();
        if !trimmed.starts_with('#') {
            continue;
        }

        let entity = parse_entity_statement(trimmed, line)?;
        out.insert(entity.0, entity.1);
    }

    Ok(out)
}

/// Split a DATA section into `;`-terminated statements with their 1-based
/// starting line, in one pass.
///
/// A `;` inside a quoted string literal does not end a statement. STEP escapes
/// a quote by doubling it (`''`), which toggles the quote state twice and so
/// needs no special case. The newline count is carried forward rather than
/// recomputed from the start of `data` per statement (#112).
fn split_statements(data: &str) -> Vec<(&str, usize)> {
    let mut statements = Vec::new();
    let mut start = 0usize;
    let mut line = 1usize;
    let mut start_line = 1usize;
    let mut seen_content = false;
    let mut in_quote = false;

    let bytes = data.as_bytes();
    let mut skip_until = 0usize;

    for (i, &b) in bytes.iter().enumerate() {
        if i < skip_until {
            if b == b'\n' {
                line += 1;
            }
            continue;
        }
        // A /* ... */ comment may hold apostrophes or semicolons; skip it
        // whole so they cannot flip the quote state or end a statement. One
        // that opens a statement is left out of it.
        if b == b'/' && !in_quote && bytes.get(i + 1) == Some(&b'*') {
            skip_until = match data[i + 2..].find("*/") {
                Some(end) => i + 2 + end + 2,
                None => bytes.len(),
            };
            if !seen_content {
                start = skip_until;
            }
            continue;
        }
        // A statement's line is where its first non-blank byte sits.
        if !seen_content && !b.is_ascii_whitespace() {
            seen_content = true;
            start_line = line;
        }
        match b {
            b'\'' => in_quote = !in_quote,
            b'\n' => line += 1,
            b';' if !in_quote => {
                statements.push((&data[start..=i], start_line));
                start = i + 1;
                seen_content = false;
            }
            _ => {}
        }
    }
    if start < data.len() {
        statements.push((&data[start..], start_line));
    }
    statements
}

fn parse_entity_statement(statement: &str, line: usize) -> Result<(u32, Entity), ParseError> {
    let content = statement.trim_end_matches(';').trim();

    let (id_part, rhs) = content.split_once('=').ok_or(ParseError::MalformedEntity {
        line,
        reason: "missing '='".to_owned(),
    })?;

    let id = id_part
        .trim()
        .trim_start_matches('#')
        .parse::<u32>()
        .map_err(|_| ParseError::MalformedEntity {
            line,
            reason: "invalid entity id".to_owned(),
        })?;

    let rhs = rhs.trim();
    let open = rhs.find('(').ok_or(ParseError::MalformedEntity {
        line,
        reason: "missing '('".to_owned(),
    })?;
    let close = rhs.rfind(')').ok_or(ParseError::MalformedEntity {
        line,
        reason: "missing ')'".to_owned(),
    })?;

    if close <= open {
        return Err(ParseError::MalformedEntity {
            line,
            reason: "malformed parameter list".to_owned(),
        });
    }

    let kind = rhs[..open].trim().to_ascii_uppercase();
    let params = rhs[open + 1..close].trim().to_owned();

    Ok((id, Entity { kind, params, line }))
}

fn parse_cartesian_point(entity: &Entity) -> Result<[f32; 3], ParseError> {
    let nums = parse_numbers(&entity.params, entity.line)?;
    if nums.len() < 3 {
        return Err(ParseError::MalformedEntity {
            line: entity.line,
            reason: "CARTESIAN_POINT requires at least 3 coordinates".to_owned(),
        });
    }
    Ok([nums[0], nums[1], nums[2]])
}

fn parse_numbers(params: &str, line: usize) -> Result<Vec<f32>, ParseError> {
    let mut out = Vec::new();
    let mut token = String::new();

    let flush = |token: &mut String, out: &mut Vec<f32>| -> Result<(), ParseError> {
        if token.is_empty() {
            return Ok(());
        }
        if !token.chars().any(|ch| ch.is_ascii_digit()) {
            token.clear();
            return Ok(());
        }
        let normalized = token.replace('D', "E").replace('d', "e");
        let parsed = normalized
            .parse::<f32>()
            .map_err(|_| ParseError::MalformedNumber {
                line,
                value: token.clone(),
            })?;
        out.push(parsed);
        token.clear();
        Ok(())
    };

    for ch in params.chars() {
        if ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.' | 'E' | 'e' | 'D' | 'd') {
            token.push(ch);
        } else {
            flush(&mut token, &mut out)?;
        }
    }

    flush(&mut token, &mut out)?;
    Ok(out)
}

fn parse_refs(params: &str) -> Vec<u32> {
    let bytes = params.as_bytes();
    let mut refs = Vec::<u32>::new();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'#' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if start < i
                && let Ok(id) = params[start..i].parse::<u32>()
            {
                refs.push(id);
            }
        } else {
            i += 1;
        }
    }

    refs
}

fn first_ref(params: &str) -> Option<u32> {
    parse_refs(params).into_iter().next()
}

fn resolve_poly_loop_points(
    vertex_refs: &[u32],
    vertex_to_point: &HashMap<u32, u32>,
    points: &HashMap<u32, [f32; 3]>,
) -> Vec<[f32; 3]> {
    let mut out = Vec::new();

    for &vertex_id in vertex_refs {
        let point_id = vertex_to_point
            .get(&vertex_id)
            .copied()
            .unwrap_or(vertex_id);
        if let Some(point) = points.get(&point_id).copied() {
            out.push(point);
        }
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn resolve_edge_loop_points(
    oriented_edge_refs: &[u32],
    oriented_edges: &HashMap<u32, u32>,
    edge_curves: &HashMap<u32, (u32, u32, u32)>,
    edge_same_sense: &HashMap<u32, bool>,
    analytic_curves: &HashMap<u32, (u32, f32, f32)>,
    placement_refs: &HashMap<u32, Vec<u32>>,
    directions: &HashMap<u32, [f32; 3]>,
    vertex_to_point: &HashMap<u32, u32>,
    points: &HashMap<u32, [f32; 3]>,
) -> Vec<[f32; 3]> {
    let lookup_pt = |vid: u32| -> Option<[f32; 3]> {
        let pid = vertex_to_point.get(&vid).copied().unwrap_or(vid);
        points.get(&pid).copied()
    };

    let mut out = Vec::<[f32; 3]>::new();
    let mut last_vid: Option<u32> = None;

    for oriented_edge_id in oriented_edge_refs {
        let Some(curve_id) = oriented_edges.get(oriented_edge_id).copied() else {
            continue;
        };
        let Some((start, end, curve_geom_id)) = edge_curves.get(&curve_id).copied() else {
            continue;
        };
        let same_sense = edge_same_sense.get(&curve_id).copied().unwrap_or(true);
        let (v0, v1, forward) = match last_vid {
            None => (start, end, same_sense),
            Some(last) if last == start => (start, end, same_sense),
            Some(last) if last == end => (end, start, !same_sense),
            Some(_) => (start, end, same_sense),
        };
        let (Some(p0), Some(p1)) = (lookup_pt(v0), lookup_pt(v1)) else {
            continue;
        };
        if last_vid != Some(v0) {
            out.push(p0);
        }
        if let Some(&(axis_id, r1, r2)) = analytic_curves.get(&curve_geom_id)
            && let Some(placement) = resolve_placement(axis_id, placement_refs, points, directions)
        {
            let curve = if (r1 - r2).abs() < 1e-6 {
                ResolvedCurve::Circle {
                    placement,
                    radius: r1,
                }
            } else {
                ResolvedCurve::Ellipse {
                    placement,
                    semi_major: r1,
                    semi_minor: r2,
                }
            };
            out.extend(sample_curve_points(curve, p0, p1, forward));
        }
        out.push(p1);
        last_vid = Some(v1);
    }

    out
}

fn triangulate_polygon(points: &[[f32; 3]]) -> VrmlMesh {
    let mut positions = Vec::<f32>::new();
    let mut indices = Vec::<u32>::new();

    if points.len() < 3 {
        return VrmlMesh {
            positions,
            indices,
            color: [0.65, 0.65, 0.68, 1.0],
        };
    }

    for i in 1..points.len() - 1 {
        let tri = [points[0], points[i], points[i + 1]];
        for p in tri {
            let idx = (positions.len() / 3) as u32;
            positions.extend_from_slice(&p);
            indices.push(idx);
        }
    }

    VrmlMesh {
        positions,
        indices,
        color: [0.65, 0.65, 0.68, 1.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semicolon_inside_string_does_not_split_statement() {
        let data = "#1 = PRODUCT('a;b','it''s; ok');
#2 = CARTESIAN_POINT('',(0.,0.,0.));";
        let stmts = split_statements(data);
        assert_eq!(stmts.len(), 2);
        assert_eq!(stmts[0].0, "#1 = PRODUCT('a;b','it''s; ok');");
        assert_eq!(stmts[1].1, 2);
        let entities = parse_entities(data).expect("parse");
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[&1].kind, "PRODUCT");
    }

    #[test]
    fn statement_lines_are_one_based_and_track_newlines() {
        let data = "

#1 = A();

#2 = B(;
";
        let err = parse_entities(data).unwrap_err();
        match err {
            ParseError::MalformedEntity { line, .. } => assert_eq!(line, 5),
            other => panic!("unexpected error {other:?}"),
        }
    }

    fn synthetic_data(count: u32) -> String {
        let mut data = String::new();
        for i in 1..=count {
            data.push_str(&format!(
                "#{i} = CARTESIAN_POINT('',(0.,0.,0.));
"
            ));
        }
        data
    }

    fn best_parse_time(data: &str, expected: usize) -> std::time::Duration {
        (0..3)
            .map(|_| {
                let started = std::time::Instant::now();
                let entities = parse_entities(data).expect("parse");
                assert_eq!(entities.len(), expected);
                started.elapsed()
            })
            .min()
            .unwrap()
    }

    #[test]
    fn many_entities_parse_in_linear_time() {
        // The old per-statement newline recount was O(n^2). Compare a 20k and
        // an 80k run instead of an absolute budget: 4x the input costs ~4x
        // when linear and ~16x when quadratic, so a 10x ceiling separates
        // them with slack for scheduler noise (best of three per size).
        let small = best_parse_time(&synthetic_data(20_000), 20_000);
        let large = best_parse_time(&synthetic_data(80_000), 80_000);
        let floor = std::time::Duration::from_millis(1);
        let ratio = large.as_secs_f64() / small.max(floor).as_secs_f64();
        assert!(ratio < 10.0, "parse scaled {ratio:.1}x for 4x input");
    }

    #[test]
    fn apostrophe_in_comment_does_not_flip_quote_state() {
        let data = "#1 = CARTESIAN_POINT('',(0.,0.,0.));
/* it's a comment; with semicolon */
#2 = CARTESIAN_POINT('',(1.,0.,0.));
#3 = CARTESIAN_POINT('',(2.,0.,0.));
";
        let entities = parse_entities(data).expect("parse");
        assert_eq!(entities.len(), 3);
    }

    #[test]
    fn parse_minimal_poly_loop_face() {
        let src = r#"
ISO-10303-21;
HEADER;
ENDSEC;
DATA;
#1 = CARTESIAN_POINT('',(0.,0.,0.));
#2 = CARTESIAN_POINT('',(1.,0.,0.));
#3 = CARTESIAN_POINT('',(0.,1.,0.));
#10 = VERTEX_POINT('',#1);
#11 = VERTEX_POINT('',#2);
#12 = VERTEX_POINT('',#3);
#20 = POLY_LOOP('',(#10,#11,#12));
#21 = FACE_OUTER_BOUND('',#20,.T.);
#30 = ADVANCED_FACE('',(#21),#999,.T.);
ENDSEC;
END-ISO-10303-21;
"#;

        let result = parse_to_meshes(src).expect("parse");
        assert_eq!(result.meshes.len(), 1);
        assert_eq!(result.meshes[0].indices.len(), 3);
    }

    #[test]
    fn parse_missing_data_section_fails() {
        let src = "ISO-10303-21;\nHEADER;\nENDSEC;\n";
        let err = parse_to_meshes(src).expect_err("must fail");
        assert!(matches!(err, ParseError::DataSectionMissing));
    }
}
