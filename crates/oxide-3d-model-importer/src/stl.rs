//! Clean-room ASCII & binary STL reader/writer (bounds-checked, NaN-safe).

/// One STL triangle with outward normal and three 3D vertices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StlTriangle {
    pub normal: [f32; 3],
    pub vertices: [[f32; 3]; 3],
}

fn finite3(v: [f32; 3]) -> bool {
    v.iter().all(|c| c.is_finite())
}

/// Parse either binary or ASCII STL bytes into triangles.
pub fn parse_stl(bytes: &[u8]) -> Result<Vec<StlTriangle>, String> {
    if bytes.len() >= 84 {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if let Some(expected) = count.checked_mul(50).and_then(|n| n.checked_add(84))
            && expected == bytes.len()
        {
            return parse_stl_binary(bytes);
        }
    }
    let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid STL bytes: {e}"))?;
    parse_stl_ascii(text)
}

pub fn parse_stl_binary(bytes: &[u8]) -> Result<Vec<StlTriangle>, String> {
    if bytes.len() < 84 {
        return Err("binary STL truncated before 84-byte header".into());
    }
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    let expected = count
        .checked_mul(50)
        .and_then(|n| n.checked_add(84))
        .ok_or_else(|| "binary STL triangle count overflow".to_string())?;
    if bytes.len() < expected {
        return Err(format!(
            "binary STL truncated: expected {expected} bytes, got {}",
            bytes.len()
        ));
    }
    let read_f32 = |off: usize| {
        f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
    };
    let mut tris = Vec::with_capacity(count);
    for i in 0..count {
        let base = 84 + i * 50;
        let normal = [read_f32(base), read_f32(base + 4), read_f32(base + 8)];
        let v0 = [read_f32(base + 12), read_f32(base + 16), read_f32(base + 20)];
        let v1 = [read_f32(base + 24), read_f32(base + 28), read_f32(base + 32)];
        let v2 = [read_f32(base + 36), read_f32(base + 40), read_f32(base + 44)];
        if !finite3(normal) || !finite3(v0) || !finite3(v1) || !finite3(v2) {
            return Err(format!("non-finite coordinate in STL triangle {i}"));
        }
        tris.push(StlTriangle {
            normal,
            vertices: [v0, v1, v2],
        });
    }
    Ok(tris)
}

pub fn parse_stl_ascii(text: &str) -> Result<Vec<StlTriangle>, String> {
    let mut tris = Vec::new();
    let mut cur_normal = [0.0f32; 3];
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(3);
    for line in text.lines() {
        let t = line.trim();
        let toks: Vec<&str> = t.split_whitespace().collect();
        if toks.is_empty() {
            continue;
        }
        if toks[0].eq_ignore_ascii_case("facet")
            && toks.len() >= 5
            && toks[1].eq_ignore_ascii_case("normal")
        {
            cur_normal = [
                toks[2].parse().map_err(|_| "bad STL normal x")?,
                toks[3].parse().map_err(|_| "bad STL normal y")?,
                toks[4].parse().map_err(|_| "bad STL normal z")?,
            ];
            verts.clear();
        } else if toks[0].eq_ignore_ascii_case("vertex") && toks.len() >= 4 {
            let v = [
                toks[1].parse().map_err(|_| "bad STL vertex x")?,
                toks[2].parse().map_err(|_| "bad STL vertex y")?,
                toks[3].parse().map_err(|_| "bad STL vertex z")?,
            ];
            if !finite3(v) {
                return Err("non-finite vertex in ASCII STL".into());
            }
            verts.push(v);
        } else if toks[0].eq_ignore_ascii_case("endfacet") && verts.len() == 3 {
            tris.push(StlTriangle {
                normal: cur_normal,
                vertices: [verts[0], verts[1], verts[2]],
            });
            verts.clear();
        }
    }
    Ok(tris)
}

/// Write triangles as binary little-endian STL bytes.
pub fn write_stl_binary(tris: &[StlTriangle]) -> Vec<u8> {
    let mut out = Vec::with_capacity(84 + tris.len() * 50);
    let mut header = [0u8; 80];
    let tag = b"Oxide-EDA binary STL";
    header[..tag.len()].copy_from_slice(tag);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(tris.len() as u32).to_le_bytes());
    for tri in tris {
        for c in tri.normal {
            out.extend_from_slice(&c.to_le_bytes());
        }
        for v in tri.vertices {
            for c in v {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stl_binary_and_ascii_roundtrip() {
        let tri = StlTriangle {
            normal: [0.0, 0.0, 1.0],
            vertices: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        };
        let bin = write_stl_binary(&[tri]);
        let parsed = parse_stl(&bin).expect("parse binary stl");
        assert_eq!(parsed, vec![tri]);

        let ascii = "solid s\n  facet normal 0 0 1\n    outer loop\n      vertex 0 0 0\n      vertex 1 0 0\n      vertex 0 1 0\n    endloop\n  endfacet\nendsolid s\n";
        let parsed_a = parse_stl(ascii.as_bytes()).expect("parse ascii stl");
        assert_eq!(parsed_a, vec![tri]);
    }
}
