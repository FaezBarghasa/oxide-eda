//! Native `oxide-3d-model-importer` STEP AP203/AP214/AP242 B-Rep import/export API.

use crate::sculta_bridge::step_import::{self, StepImportedScene};
use oxide_cad_core::export::write_step_bytes;
use oxide_cad_core::primitives::make_box;

/// Summary of an imported STEP assembly/solid returned to `oxide-eda` callers.
#[derive(Debug, Clone)]
pub struct NativeStepSummary {
    pub schema: String,
    pub unit: String,
    pub part_names: Vec<String>,
    pub entity_count: usize,
    pub is_watertight: bool,
    pub defect_summary: Option<String>,
}

/// Export any watertight `oxide_cad_core::PolyMesh` as an ISO 10303-21 analytic B-Rep STEP payload.
pub fn export_mesh_step(mesh: &oxide_cad_core::PolyMesh) -> Result<Vec<u8>, String> {
    write_step_bytes(mesh)
}

/// Export a rectangular PCB substrate as an ISO 10303-21 analytic B-Rep STEP payload.
pub fn export_pcb_substrate_step(
    width_mm: f64,
    length_mm: f64,
    thickness_mm: f64,
) -> Result<Vec<u8>, String> {
    let mesh = make_box(width_mm, length_mm, thickness_mm, 1);
    export_mesh_step(&mesh)
}

/// Import STEP bytes and return both the full reconstructed scene and a typed summary.
pub fn import_step_native(bytes: &[u8]) -> Result<(NativeStepSummary, StepImportedScene), String> {
    let imported = step_import::import_step_bytes(bytes).map_err(|e| e.to_string())?;
    let summary = NativeStepSummary {
        schema: imported.summary.schema.clone(),
        unit: imported.summary.unit.clone(),
        part_names: imported.scene.part_names(),
        entity_count: imported.summary.entity_count,
        is_watertight: imported.is_watertight(),
        defect_summary: imported.defect_summary(),
    };
    Ok((summary, imported))
}

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Flat indexed triangle buffer ready for `oxide-renderer::pcb3d` ingestion.
#[derive(Debug, Clone)]
pub struct TriangulatedPart {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub base_color: [f32; 4],
}

/// Resolve KiCad environment variables (`${KIPRJMOD}`, `${KICAD*_3DMODEL_DIR}`)
/// against `project_dir` and the system `/usr/share/kicad/3dmodels` library.
pub fn resolve_kicad_model_path(raw: &str, project_dir: Option<&Path>) -> PathBuf {
    let mut s = raw.replace('\\', "/");
    if let Some(dir) = project_dir {
        let dir_s = dir.to_string_lossy();
        s = s.replace("${KIPRJMOD}", &dir_s);
    }
    for var in [
        "${KICAD10_3DMODEL_DIR}",
        "${KICAD9_3DMODEL_DIR}",
        "${KICAD8_3DMODEL_DIR}",
        "${KICAD7_3DMODEL_DIR}",
        "${KICAD6_3DMODEL_DIR}",
        "${KISYS3DMOD}",
    ] {
        if s.contains(var) {
            let sys = std::env::var("KICAD10_3DMODEL_DIR")
                .or_else(|_| std::env::var("KICAD9_3DMODEL_DIR"))
                .or_else(|_| std::env::var("KICAD8_3DMODEL_DIR"))
                .unwrap_or_else(|_| "/usr/share/kicad/3dmodels".to_string());
            s = s.replace(var, &sys);
        }
    }
    let p = PathBuf::from(&s);
    if p.is_relative()
        && let Some(dir) = project_dir
    {
        return dir.join(p);
    }
    p
}

/// Fan-triangulate a `oxide_cad_core::PolyMesh` into flat indexed triangles with face normals.
pub fn polymesh_to_triangles(name: String, mesh: &oxide_cad_core::PolyMesh) -> TriangulatedPart {
    let mut positions = Vec::with_capacity(mesh.faces.len() * 3);
    let mut normals = Vec::with_capacity(mesh.faces.len() * 3);
    let mut indices = Vec::with_capacity(mesh.faces.len() * 3);
    let base_color = mesh
        .materials
        .first()
        .map(|m| [m.color[0] as f32, m.color[1] as f32, m.color[2] as f32, 1.0])
        .unwrap_or([0.55, 0.56, 0.58, 1.0]);

    for face in &mesh.faces {
        if face.verts.len() < 3 {
            continue;
        }
        let v0 = mesh.verts[face.verts[0]];
        let v1 = mesh.verts[face.verts[1]];
        let v2 = mesh.verts[face.verts[2]];
        let e1 = v1 - v0;
        let e2 = v2 - v0;
        let n = e1.cross(e2);
        let len = n.len();
        let nf = if len > 1e-12 {
            [(n.x / len) as f32, (n.y / len) as f32, (n.z / len) as f32]
        } else {
            [0.0, 0.0, 1.0]
        };
        let p0 = [v0.x as f32, v0.y as f32, v0.z as f32];
        for i in 1..(face.verts.len() - 1) {
            let va = mesh.verts[face.verts[i]];
            let vb = mesh.verts[face.verts[i + 1]];
            let base = positions.len() as u32;
            positions.push(p0);
            positions.push([va.x as f32, va.y as f32, va.z as f32]);
            positions.push([vb.x as f32, vb.y as f32, vb.z as f32]);
            normals.extend_from_slice(&[nf, nf, nf]);
            indices.extend_from_slice(&[base, base + 1, base + 2]);
        }
    }

    TriangulatedPart {
        name,
        positions,
        normals,
        indices,
        base_color,
    }
}

/// Load a `.step`/`.stp` (via `oxide_cad::step_import`) or `.glb`/`.stl`/`.obj`
/// (via `oxide_cad_core::import`) into triangulated parts, caching by canonical path.
pub fn load_model_triangles_cached(
    raw_path: &str,
    project_dir: Option<&Path>,
    cache: &mut HashMap<PathBuf, Vec<TriangulatedPart>>,
) -> Result<Vec<TriangulatedPart>, String> {
    let path = resolve_kicad_model_path(raw_path, project_dir);
    if let Some(hit) = cache.get(&path) {
        return Ok(hit.clone());
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let parts = match ext.as_str() {
        "step" | "stp" => {
            let (_summary, imported) = import_step_native(&bytes)?;
            let repair_opts = oxide_cad_core::repair::RepairOptions::default();
            let mut out = Vec::new();
            for name in imported.scene.part_names() {
                if let Ok(mesh) = imported.scene.get_part(&name) {
                    let (repaired, _report) = oxide_cad_core::repair::repair_mesh(mesh, &repair_opts);
                    out.push(polymesh_to_triangles(name, &repaired));
                }
            }
            out
        }
        "glb" | "stl" | "obj" => {
            let mesh = oxide_cad_core::import::import_mesh_bytes(&bytes, &ext)
                .map_err(|e| format!("import {}: {e}", path.display()))?;
            let (repaired, _report) =
                oxide_cad_core::repair::repair_mesh(&mesh, &oxide_cad_core::repair::RepairOptions::default());
            let label = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("model")
                .to_string();
            vec![polymesh_to_triangles(label, &repaired)]
        }
        other => return Err(format!("unsupported 3D model format '.{other}'")),
    };
    cache.insert(path, parts.clone());
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_step_export_and_import_round_trip() {
        let bytes = export_pcb_substrate_step(80.0, 50.0, 1.6).expect("export STEP");
        let (summary, imported) = import_step_native(&bytes).expect("import STEP");
        assert!(
            summary.is_watertight,
            "defects={:?}",
            summary.defect_summary
        );
        assert!(!summary.part_names.is_empty());
        assert!(summary.entity_count > 10);
        let name = summary.part_names[0].clone();
        let mesh = imported.scene.get_part(&name).expect("mesh present");
        let tri = polymesh_to_triangles(name, mesh);
        assert!(tri.indices.len() >= 36, "box must have >= 12 triangles");
        assert_eq!(tri.positions.len(), tri.normals.len());
    }

    #[test]
    fn resolves_kicad_3dmodel_env_tokens() {
        let resolved = resolve_kicad_model_path(
            "${KIPRJMOD}/3dmodels/part.step",
            Some(Path::new("/tmp/proj")),
        );
        assert_eq!(resolved, PathBuf::from("/tmp/proj/3dmodels/part.step"));
        let sys = resolve_kicad_model_path(
            "${KICAD9_3DMODEL_DIR}/Capacitor_SMD.3dshapes/C_0603_1608Metric.step",
            None,
        );
        assert!(sys.to_string_lossy().ends_with("C_0603_1608Metric.step"));
    }
}
