//! Board mesh → GLB writer (H2H-PLAN B5 — Blender export path).
//!
//! The 3D viewport's wgpu mesh becomes a glTF 2.0 binary (`.glb`) so
//! Blender, Meshy, and any glTF consumer open the board directly —
//! the headless counterpart of the GUI's 3D surface. This is Oxide's
//! own writer (no sculta dependency: `/reference` is gitignored, so a
//! path dep would break a fresh clone — the sculta decision is
//! documented in `reference/H2H-PLAN.md` §B5). The primitive maths
//! this feeds (dome/cylinder bodies) mirrors sculta's `make_sphere` /
//! `make_cone` (`reference/sculta/crates/oxide-cad-core/src/primitives.rs`).
//!
//! Units: millimetres (the board's own unit — glTF has no unit field;
//! consumers scale on import). Orientation: the node carries the
//! Z-up→Y-up quaternion so Blender lands the board flat-side-down,
//! matching the viewport.

use oxide_gfx::pipeline::mesh::MeshData;

/// Errors from the GLB writer.
#[derive(Debug, thiserror::Error)]
pub enum GlbError {
    /// Empty mesh — nothing to export.
    #[error("mesh is empty — no geometry to export")]
    EmptyMesh,
    /// JSON serialisation failure (in practice unreachable).
    #[error("glTF JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Write a [`MeshData`] as a glTF 2.0 binary (`.glb`) document.
///
/// One mesh primitive, three float attributes (POSITION/NORMAL/
/// COLOR_0) + u32 indices, one node carrying the Z-up→Y-up rotation.
pub fn write_glb(mesh: &MeshData) -> Result<Vec<u8>, GlbError> {
    if mesh.is_empty() {
        return Err(GlbError::EmptyMesh);
    }

    // ── BIN chunk: positions, normals, colours, indices ──────────────
    let mut bin: Vec<u8> = Vec::new();
    for v in &mesh.vertices {
        push_f32(&mut bin, &v.position);
        push_f32(&mut bin, &v.normal);
        push_f32(&mut bin, &v.color);
    }
    let indices_bytes = bin.len();
    bin.extend_from_slice(&bytemuck_indices(&mesh.indices));

    // POSITION min/max (glTF requires them for frustum culling).
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for v in &mesh.vertices {
        for k in 0..3 {
            min[k] = min[k].min(v.position[k]);
            max[k] = max[k].max(v.position[k]);
        }
    }

    // ── JSON chunk ────────────────────────────────────────────────────
    let json = serde_json::json!({
        "asset": { "version": "2.0", "generator": "Oxide EDA" },
        "scenes": [{ "nodes": [0] }],
        "scene": 0,
        "nodes": [{
            "mesh": 0,
            "name": "oxide-board",
            // Z-up (board mm) → Y-up (glTF): rotate -90° about X.
            "rotation": [
                -std::f32::consts::FRAC_1_SQRT_2,
                0.0,
                0.0,
                std::f32::consts::FRAC_1_SQRT_2
            ]
        }],
        "meshes": [{
            "name": "oxide-board",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "COLOR_0": 2 },
                "indices": 3
            }]
        }],
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": 0, "byteLength": mesh.vertices.len() * 12 },
            { "buffer": 0, "byteOffset": mesh.vertices.len() * 12, "byteLength": mesh.vertices.len() * 12 },
            { "buffer": 0, "byteOffset": mesh.vertices.len() * 24, "byteLength": mesh.vertices.len() * 16 },
            { "buffer": 0, "byteOffset": indices_bytes, "byteLength": mesh.indices.len() * 4 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC3",
              "min": [min[0], min[1], min[2]], "max": [max[0], max[1], max[2]] },
            { "bufferView": 1, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": mesh.vertices.len(), "type": "VEC4" },
            { "bufferView": 3, "componentType": 5125, "count": mesh.indices.len(), "type": "SCALAR" }
        ]
    });
    let mut json_bytes = serde_json::to_vec(&json)?;
    // Pad the JSON chunk with spaces to a 4-byte boundary.
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }

    // ── GLB container ─────────────────────────────────────────────────
    let total = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut out: Vec<u8> = Vec::with_capacity(total);
    out.extend_from_slice(&0x46546C67u32.to_le_bytes()); // 'glTF'
    out.extend_from_slice(&2u32.to_le_bytes()); // version
    out.extend_from_slice(&(total as u32).to_le_bytes());
    // JSON chunk.
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes()); // 'JSON'
    out.extend_from_slice(&json_bytes);
    // BIN chunk.
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes()); // 'BIN\0'
    out.extend_from_slice(&bin);
    Ok(out)
}

/// `[f32; N]` → little-endian bytes (no bytemuck dependency needed).
fn push_f32(out: &mut Vec<u8>, v: &[f32]) {
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

/// u32 indices → little-endian bytes (no bytemuck dependency needed).
fn bytemuck_indices(indices: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(indices.len() * 4);
    for i in indices {
        out.extend_from_slice(&i.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_gfx::pipeline::mesh::MeshVertex;

    fn test_mesh() -> MeshData {
        MeshData {
            vertices: vec![
                MeshVertex {
                    position: [0.0, 0.0, 0.0],
                    normal: [0.0, 0.0, 1.0],
                    color: [1.0, 0.0, 0.0, 1.0],
                },
                MeshVertex {
                    position: [1.0, 0.0, 0.0],
                    normal: [0.0, 0.0, 1.0],
                    color: [0.0, 1.0, 0.0, 1.0],
                },
                MeshVertex {
                    position: [0.0, 1.0, 0.0],
                    normal: [0.0, 0.0, 1.0],
                    color: [0.0, 0.0, 1.0, 1.0],
                },
            ],
            indices: vec![0, 1, 2],
        }
    }

    #[test]
    fn glb_has_valid_container_and_chunks() {
        let glb = write_glb(&test_mesh()).unwrap();
        assert_eq!(&glb[0..4], b"glTF", "GLB magic");
        let version = u32::from_le_bytes(glb[4..8].try_into().unwrap());
        assert_eq!(version, 2, "glTF version");
        let total = u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize;
        assert_eq!(total, glb.len(), "declared length matches the document");
        // JSON chunk header at offset 12.
        let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        assert_eq!(&glb[16..20], b"JSON", "JSON chunk type");
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + json_len]).unwrap();
        assert_eq!(json["asset"]["version"], "2.0");
        assert_eq!(
            json["meshes"][0]["primitives"][0]["attributes"]["POSITION"],
            0
        );
        // POSITION accessor carries min/max.
        let acc = &json["accessors"][0];
        assert_eq!(acc["type"], "VEC3");
        assert!(acc["min"].is_array() && acc["max"].is_array());
    }

    #[test]
    fn empty_mesh_is_rejected() {
        let empty = MeshData {
            vertices: vec![],
            indices: vec![],
        };
        assert!(matches!(write_glb(&empty), Err(GlbError::EmptyMesh)));
    }

    #[test]
    fn board_mesh_exports_as_glb() {
        use oxide_types::pcb::{Footprint, Pad, PadNet, PadShape, PadType, PcbBoard, Point};
        use uuid::Uuid;
        let mut board = PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(40.0, 0.0),
                Point::new(40.0, 30.0),
                Point::new(0.0, 30.0),
            ],
            ..PcbBoard::default()
        };
        board.footprints.push(Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".to_string(),
            value: "MCU".to_string(),
            footprint_id: "LQFP-32".to_string(),
            position: Point::new(20.0, 15.0),
            rotation: 0.0,
            layer: "TopCopper".to_string(),
            locked: false,
            properties: Vec::new(),
            pads: vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                drill: None,
                layers: vec!["TopCopper".to_string()],
                net: Some(PadNet {
                    number: 1,
                    name: "GND".to_string(),
                }),
                roundrect_ratio: 0.0,
                testpoint: Default::default(),
            }],
            graphics: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
        let mesh = crate::pcb3d::build_board_mesh(&board, &Default::default());
        let glb = write_glb(&mesh).unwrap();
        assert_eq!(&glb[0..4], b"glTF");
        assert!(
            glb.len() > 1000,
            "a real board GLB carries geometry: {}",
            glb.len()
        );
    }
}
