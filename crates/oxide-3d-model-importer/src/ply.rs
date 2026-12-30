//! Clean-room ASCII PLY mesh reader & writer (vertices + triangle/quad faces).

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlyMesh {
    pub vertices: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

pub fn parse_ply_ascii(text: &str) -> Result<PlyMesh, String> {
    let mut lines = text.lines();
    let mut vert_count = 0usize;
    let mut face_count = 0usize;
    let mut in_header = true;
    for line in lines.by_ref() {
        let t = line.trim();
        if t == "end_header" {
            in_header = false;
            break;
        }
        if let Some(rest) = t.strip_prefix("element vertex ") {
            vert_count = rest.trim().parse().map_err(|_| "bad PLY vertex count")?;
        } else if let Some(rest) = t.strip_prefix("element face ") {
            face_count = rest.trim().parse().map_err(|_| "bad PLY face count")?;
        }
    }
    if in_header {
        return Err("PLY missing end_header".into());
    }
    let mut vertices = Vec::with_capacity(vert_count);
    for _ in 0..vert_count {
        let line = lines.next().ok_or("PLY truncated vertex list")?;
        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.len() < 3 {
            return Err("PLY vertex row has < 3 coordinates".into());
        }
        vertices.push([
            toks[0].parse().map_err(|_| "bad PLY x")?,
            toks[1].parse().map_err(|_| "bad PLY y")?,
            toks[2].parse().map_err(|_| "bad PLY z")?,
        ]);
    }
    let mut faces = Vec::with_capacity(face_count);
    for _ in 0..face_count {
        let line = lines.next().ok_or("PLY truncated face list")?;
        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.is_empty() {
            return Err("empty PLY face row".into());
        }
        let n: usize = toks[0].parse().map_err(|_| "bad PLY face arity")?;
        if toks.len() < 1 + n {
            return Err("PLY face row shorter than arity".into());
        }
        let mut idx = Vec::with_capacity(n);
        for s in &toks[1..=n] {
            let vi: usize = s.parse().map_err(|_| "bad PLY face index")?;
            if vi >= vertices.len() {
                return Err(format!("PLY face index {vi} out of bounds"));
            }
            idx.push(vi);
        }
        faces.push(idx);
    }
    Ok(PlyMesh { vertices, faces })
}

pub fn write_ply_ascii(mesh: &PlyMesh) -> String {
    let mut out = format!(
        "ply\nformat ascii 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nelement face {}\nproperty list uchar int vertex_indices\nend_header\n",
        mesh.vertices.len(),
        mesh.faces.len()
    );
    for v in &mesh.vertices {
        out.push_str(&format!("{} {} {}\n", v[0], v[1], v[2]));
    }
    for f in &mesh.faces {
        out.push_str(&format!("{}", f.len()));
        for i in f {
            out.push_str(&format!(" {i}"));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ply_ascii_roundtrip() {
        let mesh = PlyMesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2]],
        };
        let s = write_ply_ascii(&mesh);
        assert_eq!(parse_ply_ascii(&s).expect("parse ply"), mesh);
    }
}
