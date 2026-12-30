//! Native TrueType (`.ttf`), TrueType Collection (`.ttc`), and OpenType Collection (`.otc`)
//! 2D glyph-outline importer powered by `ttf-parser` (zero new dependencies).

use super::{VectorDoc2D, VectorPrim};

struct OutlineBuilder {
    prims: Vec<VectorPrim>,
    ox: f64,
    scale: f64,
    cur: [f64; 2],
    start: [f64; 2],
}

impl OutlineBuilder {
    fn pt(&self, x: f32, y: f32) -> [f64; 2] {
        [self.ox + x as f64 * self.scale, -y as f64 * self.scale]
    }
}

impl ttf_parser::OutlineBuilder for OutlineBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.pt(x, y);
        self.cur = p;
        self.start = p;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.pt(x, y);
        self.prims.push(VectorPrim::Line { p0: self.cur, p1: p });
        self.cur = p;
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = self.cur;
        let q1 = self.pt(x1, y1);
        let p3 = self.pt(x, y);
        // Exact degree elevation quadratic -> cubic Bézier.
        let p1 = [
            p0[0] + (2.0 / 3.0) * (q1[0] - p0[0]),
            p0[1] + (2.0 / 3.0) * (q1[1] - p0[1]),
        ];
        let p2 = [
            p3[0] + (2.0 / 3.0) * (q1[0] - p3[0]),
            p3[1] + (2.0 / 3.0) * (q1[1] - p3[1]),
        ];
        self.prims.push(VectorPrim::CubicBezier { p0, p1, p2, p3 });
        self.cur = p3;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = self.cur;
        let p1 = self.pt(x1, y1);
        let p2 = self.pt(x2, y2);
        let p3 = self.pt(x, y);
        self.prims.push(VectorPrim::CubicBezier { p0, p1, p2, p3 });
        self.cur = p3;
    }

    fn close(&mut self) {
        if (self.cur[0] - self.start[0]).hypot(self.cur[1] - self.start[1]) > 1e-6 {
            self.prims.push(VectorPrim::Line {
                p0: self.cur,
                p1: self.start,
            });
            self.cur = self.start;
        }
    }
}

/// Extract 2D glyph outlines for `text` from a `.ttf`, `.ttc`, or `.otc` buffer.
/// Automatically handles multi-face `ttcf` collections (extracting face 0 & recording face count).
pub fn read_font_outlines(bytes: &[u8], text: &str, height_mm: f64) -> Result<VectorDoc2D, String> {
    let face_count = ttf_parser::fonts_in_collection(bytes).unwrap_or(1);
    let face = ttf_parser::Face::parse(bytes, 0).map_err(|e| format!("font parse: {e:?}"))?;
    let upm = face.units_per_em().max(1) as f64;
    let scale = height_mm.max(0.5) / upm;

    let mut builder = OutlineBuilder {
        prims: Vec::new(),
        ox: 0.0,
        scale,
        cur: [0.0, 0.0],
        start: [0.0, 0.0],
    };
    for ch in text.chars() {
        if let Some(gid) = face.glyph_index(ch) {
            let _ = face.outline_glyph(gid, &mut builder);
            let adv = face.glyph_hor_advance(gid).unwrap_or((upm * 0.5) as u16) as f64;
            builder.ox += adv * scale;
        }
    }

    let mut doc = VectorDoc2D::new();
    doc.primitives = builder.prims;
    doc.metadata
        .push(("face_count".to_string(), face_count.to_string()));
    doc.metadata
        .push(("units_per_em".to_string(), upm.to_string()));
    Ok(doc)
}
