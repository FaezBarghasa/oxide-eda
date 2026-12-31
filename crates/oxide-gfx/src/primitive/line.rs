//! Line primitive type.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: IPC-2612-1, IEEE 315, IEC 60617, wgpu/WGSL public docs.

/// Straight line segment with width and style.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LineSegment {
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub width: f32,
    pub color: [f32; 4],
    pub style: u32,
    pub _pad: u32,
}

impl LineSegment {
    /// `style` bit that marks a dashed (rather than solid) segment.
    pub const STYLE_DASHED: u32 = 1;
    /// `style` bit for a 45° diagonal-hatched live routing/push preview trace.
    pub const STYLE_HATCHED: u32 = 2;
    /// `style` bit for a green `×` DRC violation cross-hatch overlay.
    pub const STYLE_DRC_HATCH: u32 = 4;

    /// Whether this segment renders dashed. The low `style` bit selects the
    /// dash pattern; higher bits select Altium-style hatch / DRC overlays.
    /// This is the shared predicate the CPU renderer honours and the GPU
    /// `line.wgsl` shader must match — the CPU↔GPU parity test locks both paths.
    pub fn is_dashed(&self) -> bool {
        (self.style & Self::STYLE_DASHED) == Self::STYLE_DASHED
    }

    pub fn is_hatched(&self) -> bool {
        (self.style & Self::STYLE_HATCHED) == Self::STYLE_HATCHED
    }

    pub fn is_drc_hatched(&self) -> bool {
        (self.style & Self::STYLE_DRC_HATCH) == Self::STYLE_DRC_HATCH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_style_bitflags_are_independent_and_pod_aligned() {
        let mut seg = LineSegment {
            p0: [0.0, 0.0],
            p1: [10.0, 0.0],
            width: 0.25,
            color: [1.0, 0.0, 0.0, 1.0],
            style: 0,
            _pad: 0,
        };
        assert!(!seg.is_dashed() && !seg.is_hatched() && !seg.is_drc_hatched());

        seg.style = LineSegment::STYLE_HATCHED;
        assert!(seg.is_hatched() && !seg.is_dashed() && !seg.is_drc_hatched());

        seg.style = LineSegment::STYLE_DRC_HATCH | LineSegment::STYLE_DASHED;
        assert!(seg.is_drc_hatched() && seg.is_dashed() && !seg.is_hatched());
    }
}
