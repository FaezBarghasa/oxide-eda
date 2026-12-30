//! Native HP-GL (`.hpgl`/`.plt`), IGES (`.iges`/`.igs`), and CGM clear-text codecs.

use super::{VectorDoc2D, VectorPrim};

const HPGL_UNITS_PER_MM: f64 = 40.0;

pub fn write_hpgl(doc: &VectorDoc2D) -> String {
    let mut s = String::from("IN;SP1;\n");
    for (p0, p1) in doc.flatten_segments() {
        s.push_str(&format!(
            "PU{},{};PD{},{};\n",
            (p0[0] * HPGL_UNITS_PER_MM).round() as i64,
            (p0[1] * HPGL_UNITS_PER_MM).round() as i64,
            (p1[0] * HPGL_UNITS_PER_MM).round() as i64,
            (p1[1] * HPGL_UNITS_PER_MM).round() as i64,
        ));
    }
    s.push_str("PU;\n");
    s
}

pub fn read_hpgl(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("hpgl utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    let mut cur = [0.0_f64, 0.0_f64];
    for cmd in text.split(';') {
        let c = cmd.trim();
        if let Some(rest) = c.strip_prefix("PU") {
            let nums: Vec<f64> = rest
                .split(',')
                .filter_map(|v| v.trim().parse::<f64>().ok())
                .collect();
            if nums.len() >= 2 {
                cur = [nums[0] / HPGL_UNITS_PER_MM, nums[1] / HPGL_UNITS_PER_MM];
            }
        } else if let Some(rest) = c.strip_prefix("PD") {
            let nums: Vec<f64> = rest
                .split(',')
                .filter_map(|v| v.trim().parse::<f64>().ok())
                .collect();
            for pair in nums.chunks_exact(2) {
                let next = [pair[0] / HPGL_UNITS_PER_MM, pair[1] / HPGL_UNITS_PER_MM];
                doc.primitives.push(VectorPrim::Line { p0: cur, p1: next });
                cur = next;
            }
        } else if let Some(rest) = c.strip_prefix("CI")
            && let Ok(r) = rest.trim().parse::<f64>()
        {
            doc.primitives.push(VectorPrim::Circle {
                center: cur,
                radius: r / HPGL_UNITS_PER_MM,
            });
        }
    }
    Ok(doc)
}

pub fn write_iges(doc: &VectorDoc2D) -> String {
    let mut out = String::new();
    let mut push_80 = |content: &str, sec: char, seq: usize| {
        out.push_str(&format!("{content:<72}{sec}{seq:>7}\n"));
    };
    push_80("Oxide-EDA IGES 2D Export", 'S', 1);
    push_80("1H,,1H;,6HOxide;,10Hmodel.iges,2HMM;", 'G', 1);
    let segs = doc.flatten_segments();
    let mut d_seq = 1usize;
    let mut p_seq = 1usize;
    let mut d_sec = String::new();
    let mut p_sec = String::new();
    for (p0, p1) in &segs {
        let l1 = format!(
            "{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}",
            110, p_seq, 0, 0, 0, 0, 0, 0, 0
        );
        let l2 = format!(
            "{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}",
            110, 0, 0, 1, 0, 0, 0, 0, 0
        );
        d_sec.push_str(&format!("{l1:<72}D{d_seq:>7}\n"));
        d_sec.push_str(&format!("{l2:<72}D{:>7}\n", d_seq + 1));
        let p_txt = format!(
            "110,{:.4},{:.4},0.0,{:.4},{:.4},0.0;",
            p0[0], p0[1], p1[0], p1[1]
        );
        p_sec.push_str(&format!("{p_txt:<64}{d_seq:>8}P{p_seq:>7}\n"));
        d_seq += 2;
        p_seq += 1;
    }
    out.push_str(&d_sec);
    out.push_str(&p_sec);
    let t_txt = format!("S{:>7}G{:>7}D{:>7}P{:>7}", 1, 1, d_seq - 1, p_seq - 1);
    out.push_str(&format!("{t_txt:<72}T{:>7}\n", 1));
    out
}

pub fn read_iges(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("iges utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    for line in text.lines() {
        if line.len() < 73 || line.as_bytes()[72] != b'P' {
            continue;
        }
        let body = line[..64].trim().trim_end_matches(';');
        let fields: Vec<&str> = body.split(',').collect();
        if fields.first().copied() == Some("110") && fields.len() >= 6 {
            let x0 = fields[1].trim().parse::<f64>().unwrap_or(0.0);
            let y0 = fields[2].trim().parse::<f64>().unwrap_or(0.0);
            let x1 = fields[4].trim().parse::<f64>().unwrap_or(0.0);
            let y1 = fields[5].trim().parse::<f64>().unwrap_or(0.0);
            doc.primitives.push(VectorPrim::Line {
                p0: [x0, y0],
                p1: [x1, y1],
            });
        }
    }
    Ok(doc)
}

pub fn write_cgm_text(doc: &VectorDoc2D) -> String {
    let mut s = String::from("BEGMF 'Oxide-EDA';\nMFVERSION 1;\nBEGPIC 'Sheet';\nBEGPICBODY;\n");
    for (p0, p1) in doc.flatten_segments() {
        s.push_str(&format!(
            "LINE ({:.3},{:.3}) ({:.3},{:.3});\n",
            p0[0], p0[1], p1[0], p1[1]
        ));
    }
    s.push_str("ENDPIC;\nENDMF;\n");
    s
}

pub fn read_cgm_text(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("cgm utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("LINE ") {
            let nums: Vec<f64> = rest
                .replace(['(', ')', ';', ','], " ")
                .split_whitespace()
                .filter_map(|t| t.parse::<f64>().ok())
                .collect();
            if nums.len() >= 4 {
                doc.primitives.push(VectorPrim::Line {
                    p0: [nums[0], nums[1]],
                    p1: [nums[2], nums[3]],
                });
            }
        }
    }
    Ok(doc)
}
