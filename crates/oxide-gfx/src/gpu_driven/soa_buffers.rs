//! Packed 32-byte POD GPU primitive storage and sparse dirty-slot uploader.

use bytemuck::{Pod, Zeroable};

/// Packed `32 B` analytical primitive stored in a persistent VRAM `StorageBuffer`.
/// `200,000` primitives occupy exactly `6,400,000` bytes (`6.4 MB`).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct GpuPrim32 {
    /// Start point `(x0, y0)` in millimeters (`f32` relative to board origin).
    pub p0: [f32; 2],
    /// End point `(x1, y1)` in millimeters (or center+radius metadata for arcs/pads).
    pub p1: [f32; 2],
    /// Half-width / radius in millimeters.
    pub half_width_mm: f32,
    /// Active clearance halo in millimeters (mirrored from exact `i64`-nm rules).
    pub clearance_mm: f32,
    /// Packed `layer_id` (low 8 bits), `kind` (bits 8..16), `flags` (bits 16..32).
    pub meta: u32,
    /// Stable object ID / net index for O(1) GPU picking.
    pub object_id: u32,
}

const _: () = assert!(core::mem::size_of::<GpuPrim32>() == 32);

/// Reference VRAM footprint for a 200k-primitive flagship board (`6.4 MB`).
pub const PRIMS_BYTES_PER_200K: usize = 200_000 * core::mem::size_of::<GpuPrim32>();

/// Persistent GPU SoA storage buffer wrapper with sparse dirty-slot diffing.
pub struct GpuSoaBuffers {
    pub prim_buffer: wgpu::Buffer,
    pub visible_indices_buffer: wgpu::Buffer,
    pub capacity: usize,
    pub len: usize,
}

impl GpuSoaBuffers {
    pub fn new(device: &wgpu::Device, capacity: usize) -> Self {
        let cap = capacity.max(1);
        let byte_size = (cap * core::mem::size_of::<GpuPrim32>()) as u64;
        let prim_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gpu_driven_prims_32b"),
            size: byte_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let visible_indices_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gpu_driven_visible_indices"),
            size: (cap * core::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Self {
            prim_buffer,
            visible_indices_buffer,
            capacity: cap,
            len: 0,
        }
    }

    /// Sparse upload of ONLY mutated `32 B` slots — zero full-buffer re-upload on drag.
    pub fn write_dirty_slots(
        &mut self,
        queue: &wgpu::Queue,
        dirty_slots: &[(u32, GpuPrim32)],
    ) {
        let stride = core::mem::size_of::<GpuPrim32>() as u64;
        for &(slot, prim) in dirty_slots {
            let idx = slot as usize;
            if idx >= self.capacity {
                continue;
            }
            let offset = (idx as u64) * stride;
            queue.write_buffer(&self.prim_buffer, offset, bytemuck::bytes_of(&prim));
            if idx + 1 > self.len {
                self.len = idx + 1;
            }
        }
    }

    pub fn byte_size(&self) -> usize {
        self.capacity * core::mem::size_of::<GpuPrim32>()
    }
}
