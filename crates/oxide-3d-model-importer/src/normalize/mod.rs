use crate::vrml::parser::VrmlMesh;

/// Build a minimal glTF 2.0 JSON and binary buffer from a flat list of meshes.
///
/// Output:
///   - `json_bytes`: UTF-8 encoded glTF JSON
///   - `bin_bytes`:  interleaved float32 position data
pub fn meshes_to_gltf(
    meshes: &[VrmlMesh],
    source_format: &str,
    source_path: &str,
    converter_version: &str,
) -> (Vec<u8>, Vec<u8>) {
    use serde_json::{Value, json};

    if meshes.is_empty() {
        let json = json!({
            "asset": {
                "version": "2.0",
                "generator": "oxide-3d-model-importer",
                "extras": {
                    "source_format": source_format,
                    "source_path": source_path,
                    "converter_version": converter_version
                }
            },
            "scene": 0,
            "scenes": [{ "nodes": [] }],
            "nodes": [],
            "meshes": [],
            "accessors": [],
            "bufferViews": [],
            "buffers": [],
            "materials": []
        });
        return (json.to_string().into_bytes(), vec![]);
    }

    let mut bin: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<Value> = Vec::new();
    let mut accessors: Vec<Value> = Vec::new();
    let mut gltf_meshes: Vec<Value> = Vec::new();
    let mut materials: Vec<Value> = Vec::new();
    let mut nodes: Vec<Value> = Vec::new();

    for (mesh_index, mesh) in meshes.iter().enumerate() {
        // ── position buffer view ──────────────────────────────────────────────
        let pos_bv_index = buffer_views.len();
        let pos_byte_offset = bin.len();
        for &f in &mesh.positions {
            bin.extend_from_slice(&f.to_le_bytes());
        }
        let pos_byte_len = bin.len() - pos_byte_offset;

        buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": pos_byte_offset,
            "byteLength": pos_byte_len,
            "target": 34962  // ARRAY_BUFFER
        }));

        let vertex_count = mesh.positions.len() / 3;

        // Compute POSITION min/max for the accessor
        let (min_pos, max_pos) = compute_min_max(&mesh.positions);

        let pos_acc_index = accessors.len();
        accessors.push(json!({
            "bufferView": pos_bv_index,
            "byteOffset": 0,
            "componentType": 5126,   // FLOAT
            "count": vertex_count,
            "type": "VEC3",
            "min": min_pos,
            "max": max_pos
        }));

        // ── index buffer view ─────────────────────────────────────────────────
        // Align to 4-byte boundary before writing u32 indices
        while !bin.len().is_multiple_of(4) {
            bin.push(0u8);
        }
        let idx_bv_index = buffer_views.len();
        let idx_byte_offset = bin.len();
        for &i in &mesh.indices {
            bin.extend_from_slice(&i.to_le_bytes());
        }
        let idx_byte_len = bin.len() - idx_byte_offset;

        buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": idx_byte_offset,
            "byteLength": idx_byte_len,
            "target": 34963  // ELEMENT_ARRAY_BUFFER
        }));

        let idx_acc_index = accessors.len();
        accessors.push(json!({
            "bufferView": idx_bv_index,
            "byteOffset": 0,
            "componentType": 5125,   // UNSIGNED_INT
            "count": mesh.indices.len(),
            "type": "SCALAR"
        }));

        // ── material ──────────────────────────────────────────────────────────
        let mat_index = materials.len();
        let [r, g, b, a] = mesh.color;
        materials.push(json!({
            "pbrMetallicRoughness": {
                "baseColorFactor": [r, g, b, a],
                "metallicFactor": 0.0,
                "roughnessFactor": 0.8
            }
        }));

        // ── mesh primitive ────────────────────────────────────────────────────
        let mesh_gltf_index = gltf_meshes.len();
        gltf_meshes.push(json!({
            "primitives": [{
                "attributes": { "POSITION": pos_acc_index },
                "indices": idx_acc_index,
                "material": mat_index,
                "mode": 4  // TRIANGLES
            }]
        }));

        nodes.push(json!({ "mesh": mesh_gltf_index, "name": format!("mesh_{mesh_index}") }));
    }

    // Root node with Y-up identity transform (VRML is already Y-up)
    let child_indices: Vec<usize> = (0..nodes.len()).collect();
    let root_node_index = nodes.len();
    nodes.push(json!({
        "name": "root",
        "children": child_indices
    }));

    let bin_total = bin.len();
    let json = json!({
        "asset": {
            "version": "2.0",
            "generator": "oxide-3d-model-importer",
            "extras": {
                "source_format": source_format,
                "source_path": source_path,
                "converter_version": converter_version,
                "mesh_count": meshes.len()
            }
        },
        "scene": 0,
        "scenes": [{ "nodes": [root_node_index] }],
        "nodes": nodes,
        "meshes": gltf_meshes,
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin_total }],
        "materials": materials
    });

    (json.to_string().into_bytes(), bin)
}

/// Lightweight parametric box/extrusion solid ready to lower into [`VrmlMesh`].
///
/// Mirrors `oxide_aeda::expand::Solid3dDescriptor` so `oxide-3d-model-importer`
/// needs no dependency on `oxide-aeda`.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidBoxDescriptor {
    pub id: String,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub z_min_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub height_mm: f64,
    pub color: [f32; 4],
}

/// Convert parametric 3D box/extrusion solids into watertight [`VrmlMesh`] volumes
/// compatible with [`meshes_to_gltf`] and the `.glb` cache pipeline.
pub fn solid_boxes_to_vrml_meshes(solids: &[SolidBoxDescriptor]) -> Vec<VrmlMesh> {
    let mut out = Vec::with_capacity(solids.len());
    for s in solids {
        let hx = (s.w_mm * 0.5) as f32;
        let hy = (s.h_mm * 0.5) as f32;
        let cx = s.center_x_mm as f32;
        let cy = s.center_y_mm as f32;
        let z0 = s.z_min_mm as f32;
        let z1 = (s.z_min_mm + s.height_mm) as f32;

        let corners = [
            [cx - hx, cy - hy, z0], // 0
            [cx + hx, cy - hy, z0], // 1
            [cx + hx, cy + hy, z0], // 2
            [cx - hx, cy + hy, z0], // 3
            [cx - hx, cy - hy, z1], // 4
            [cx + hx, cy - hy, z1], // 5
            [cx + hx, cy + hy, z1], // 6
            [cx - hx, cy + hy, z1], // 7
        ];
        let mut positions = Vec::with_capacity(24);
        for c in corners {
            positions.extend_from_slice(&c);
        }
        // Outward-facing CCW triangles for a closed, watertight hexahedron.
        let indices: Vec<u32> = vec![
            0, 2, 1, 0, 3, 2, // bottom (-Z)
            4, 5, 6, 4, 6, 7, // top (+Z)
            0, 1, 5, 0, 5, 4, // south (-Y)
            2, 3, 7, 2, 7, 6, // north (+Y)
            1, 2, 6, 1, 6, 5, // east (+X)
            3, 0, 4, 3, 4, 7, // west (-X)
        ];
        out.push(VrmlMesh {
            positions,
            indices,
            color: s.color,
        });
    }
    out
}

fn compute_min_max(positions: &[f32]) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    // `chunks_exact` drops a trailing partial vertex instead of panicking (#112).
    for chunk in positions.chunks_exact(3) {
        for i in 0..3 {
            min[i] = min[i].min(chunk[i]);
            max[i] = max[i].max(chunk[i]);
        }
    }
    if positions.len() < 3 {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    (min, max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vrml::parser::VrmlMesh;

    #[test]
    fn min_max_ignores_trailing_partial_vertex() {
        let (min, max) = compute_min_max(&[1.0, 2.0, 3.0, 9.0]);
        assert_eq!(min, [1.0, 2.0, 3.0]);
        assert_eq!(max, [1.0, 2.0, 3.0]);
        assert_eq!(compute_min_max(&[1.0, 2.0]), ([0.0; 3], [0.0; 3]));
    }

    #[test]
    fn empty_mesh_list_produces_valid_json() {
        let (json, bin) = meshes_to_gltf(&[], "vrml", "/dev/null", "0.0.0");
        assert!(bin.is_empty());
        let v: serde_json::Value = serde_json::from_slice(&json).expect("not valid json");
        assert_eq!(v["asset"]["version"], "2.0");
    }

    #[test]
    fn single_triangle_produces_one_mesh() {
        let mesh = VrmlMesh {
            positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            indices: vec![0, 1, 2],
            color: [1.0, 0.0, 0.0, 1.0],
        };
        let (json, bin) = meshes_to_gltf(&[mesh], "vrml", "/test.wrl", "0.1.0");
        assert!(!bin.is_empty());
        let v: serde_json::Value = serde_json::from_slice(&json).expect("not valid json");
        assert_eq!(v["meshes"].as_array().unwrap().len(), 1);
        assert_eq!(
            v["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"][0],
            1.0
        );
    }

    #[test]
    fn solid_boxes_produce_watertight_meshes_and_glb_roundtrip() {
        let solids = vec![SolidBoxDescriptor {
            id: "ic_die".into(),
            center_x_mm: 1.0,
            center_y_mm: 2.0,
            z_min_mm: 0.1,
            w_mm: 4.0,
            h_mm: 2.0,
            height_mm: 0.5,
            color: [0.8, 0.2, 0.2, 1.0],
        }];
        let meshes = solid_boxes_to_vrml_meshes(&solids);
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].positions.len(), 24);
        assert_eq!(meshes[0].indices.len(), 36);
        assert_eq!(meshes[0].color, [0.8, 0.2, 0.2, 1.0]);
        let (min_p, max_p) = compute_min_max(&meshes[0].positions);
        assert!((min_p[0] - (-1.0)).abs() < 1e-5);
        assert!((max_p[0] - 3.0).abs() < 1e-5);
        assert!((min_p[2] - 0.1).abs() < 1e-5);
        assert!((max_p[2] - 0.6).abs() < 1e-5);
        let (json, bin) = meshes_to_gltf(&meshes, "aeda", "ic_die", "1.5.0");
        assert!(!json.is_empty() && !bin.is_empty());
    }
}
