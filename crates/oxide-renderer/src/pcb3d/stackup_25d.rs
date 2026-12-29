//! 2.5D PCB stackup visualization descriptor (Z-exploded layer separation,
//! interactive layer peeling/opacity, and axis-aligned X/Y cross-section cut
//! planes). Pure math — zero GPU or UI dependencies.

use oxide_types::pcb::PcbBoard;

/// Controls how a PCB stackup is projected in 2.5D mode.
#[derive(Debug, Clone, PartialEq)]
pub struct Stackup25dConfig {
    /// Multiplier for inter-layer Z separation (`0.0` = flat 2D, `1.0` = real
    /// thickness, `1.5..=8.0` = exploded stackup view).
    pub explode_factor: f32,
    /// Optional X-axis cross-section cut plane (mm). Fragments with `x > cut_x`
    /// are clipped so via barrels and anti-pads are inspectable.
    pub cut_x_mm: Option<f32>,
    /// Optional Y-axis cross-section cut plane (mm). Fragments with `y > cut_y`
    /// are clipped.
    pub cut_y_mm: Option<f32>,
    /// Layers hidden ("peeled") from the stackup view.
    pub hidden_layers: Vec<String>,
    /// Opacity for dielectric/prepreg slabs (`0.0..=1.0`).
    pub dielectric_opacity: f32,
}

impl Default for Stackup25dConfig {
    fn default() -> Self {
        Self {
            explode_factor: 1.0,
            cut_x_mm: None,
            cut_y_mm: None,
            hidden_layers: Vec::new(),
            dielectric_opacity: 0.35,
        }
    }
}

/// One physical layer slice positioned in 2.5D world space.
#[derive(Debug, Clone, PartialEq)]
pub struct StackupSlice {
    pub name: String,
    pub z_mm: f32,
    pub thickness_mm: f32,
    pub is_copper: bool,
    pub visible: bool,
    pub opacity: f32,
}

/// Compute ordered 2.5D slices (top → bottom) for `board` under `cfg`.
pub fn compute_stackup_slices(board: &PcbBoard, cfg: &Stackup25dConfig) -> Vec<StackupSlice> {
    let explode = cfg.explode_factor.clamp(0.0, 8.0);
    let board_t = board.thickness.max(0.2) as f32;
    let cu_layers: Vec<&str> = board
        .layers
        .iter()
        .map(|l| l.name.as_str())
        .filter(|n| {
            let low = n.to_ascii_lowercase();
            low.ends_with(".cu")
                || low.contains("top layer")
                || low.contains("bottom layer")
                || low.contains("mid layer")
                || low.contains("internal plane")
        })
        .collect();

    let count = cu_layers.len().max(2);
    let total_span = board_t * explode;
    let step = if count > 1 {
        total_span / (count - 1) as f32
    } else {
        0.0
    };
    let z_top = total_span * 0.5;

    let mut slices = Vec::with_capacity(count * 2);
    for (idx, name) in cu_layers.iter().enumerate() {
        let z = z_top - idx as f32 * step;
        let visible = !cfg
            .hidden_layers
            .iter()
            .any(|h| h.eq_ignore_ascii_case(name));
        slices.push(StackupSlice {
            name: (*name).to_string(),
            z_mm: z,
            thickness_mm: 0.035,
            is_copper: true,
            visible,
            opacity: 1.0,
        });
        if idx + 1 < count {
            let mid_z = z - step * 0.5;
            let dielectric_t = (board_t / (count - 1) as f32).max(0.05);
            slices.push(StackupSlice {
                name: format!("Dielectric_{idx}"),
                z_mm: mid_z,
                thickness_mm: dielectric_t,
                is_copper: false,
                visible: cfg.dielectric_opacity > 0.0,
                opacity: cfg.dielectric_opacity.clamp(0.0, 1.0),
            });
        }
    }
    slices
}

/// Returns `true` when world point `(x, y)` lies on the kept side of any active
/// 2.5D cross-section cut planes.
pub fn point_passes_cut(x_mm: f32, y_mm: f32, cfg: &Stackup25dConfig) -> bool {
    if let Some(cx) = cfg.cut_x_mm
        && x_mm > cx
    {
        return false;
    }
    if let Some(cy) = cfg.cut_y_mm
        && y_mm > cy
    {
        return false;
    }
    true
}

impl Stackup25dConfig {
    /// Pack active 2.5D cross-section cut planes into the GPU shader uniform.
    pub fn to_gpu_uniform(&self) -> oxide_gfx::pipeline::pcb_slab::Stackup25dUniform {
        let enabled = 1.0_f32;
        oxide_gfx::pipeline::pcb_slab::Stackup25dUniform {
            cut_planes: [
                self.cut_x_mm.unwrap_or(0.0),
                self.cut_y_mm.unwrap_or(0.0),
                if self.cut_x_mm.is_some() { 1.0 } else { 0.0 },
                if self.cut_y_mm.is_some() { 1.0 } else { 0.0 },
            ],
            // Non-color shader uniform flags: [enabled, reserved, reserved, reserved].
            params: [enabled, 0.0, 0.0, 0.0],
        }
    }
}

/// Build an exploded 2.5D stackup mesh containing one UV-mapped quad per visible
/// copper or dielectric slice (ready for `PcbSlabPipeline` GPU draw with live
/// `cut_x_mm`/`cut_y_mm` fragment discard).
pub fn build_stackup_25d_slab_mesh(
    board: &PcbBoard,
    cfg: &Stackup25dConfig,
) -> Option<super::surface_atlas::SlabMeshData> {
    use oxide_gfx::pipeline::pcb_slab::SlabVertex;
    let (x0, y0, x1, y1) = super::board_bounds(board)?;
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let slices = compute_stackup_slices(board, cfg);
    let mut vertices = Vec::with_capacity(slices.len() * 4);
    let mut indices = Vec::with_capacity(slices.len() * 6);
    for slice in &slices {
        if !slice.visible {
            continue;
        }
        let z = slice.z_mm;
        let nz = if slice.is_copper { 1.0 } else { 0.0 };
        let base = vertices.len() as u32;
        let pts = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        for i in 0..4 {
            vertices.push(SlabVertex {
                position: pts[i],
                normal: [0.0, 0.0, nz],
                uv: uvs[i],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Some(super::surface_atlas::SlabMeshData { vertices, indices })
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::LayerDef;

    fn sample_4layer() -> PcbBoard {
        PcbBoard {
            thickness: 1.6,
            layers: ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
                .iter()
                .enumerate()
                .map(|(i, n)| LayerDef {
                    id: i as u8,
                    name: (*n).to_string(),
                    layer_type: "signal".to_string(),
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn exploded_stackup_separates_layers_monotonically() {
        let board = sample_4layer();
        let cfg = Stackup25dConfig {
            explode_factor: 4.0,
            hidden_layers: vec!["In1.Cu".to_string()],
            ..Default::default()
        };
        let slices = compute_stackup_slices(&board, &cfg);
        assert_eq!(slices.len(), 7); // 4 copper + 3 dielectric
        assert!((slices[0].z_mm - 3.2).abs() < 1e-4);
        assert!((slices[6].z_mm + 3.2).abs() < 1e-4);
        assert!(!slices[2].visible); // In1.Cu peeled
        assert!(slices[0].visible);
        assert!(point_passes_cut(5.0, 5.0, &cfg));
    }

    #[test]
    fn cut_planes_clip_positive_half_space() {
        let cfg = Stackup25dConfig {
            cut_x_mm: Some(10.0),
            cut_y_mm: Some(20.0),
            ..Default::default()
        };
        assert!(point_passes_cut(10.0, 20.0, &cfg));
        assert!(!point_passes_cut(10.1, 20.0, &cfg));
        assert!(!point_passes_cut(10.0, 20.1, &cfg));

        let u = cfg.to_gpu_uniform();
        assert_eq!(u.cut_planes, [10.0, 20.0, 1.0, 1.0]);
        assert_eq!(u.params[0], 1.0);

        let mut board = sample_4layer();
        board.outline = vec![
            oxide_types::pcb::Point::new(0.0, 0.0),
            oxide_types::pcb::Point::new(20.0, 0.0),
            oxide_types::pcb::Point::new(20.0, 10.0),
            oxide_types::pcb::Point::new(0.0, 10.0),
        ];
        let mut peel = cfg;
        peel.hidden_layers = vec!["In1.Cu".to_string()];
        let mesh = build_stackup_25d_slab_mesh(&board, &peel).expect("2.5D mesh");
        // 4 copper + 3 dielectric - 1 peeled = 6 slices * 2 tris = 12 tris.
        assert_eq!(mesh.indices.len() / 3, 12);
    }
}
