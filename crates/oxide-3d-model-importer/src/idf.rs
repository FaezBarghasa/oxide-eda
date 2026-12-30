//! Clean-room IDF 3.0 (`.emn` board + `.emp` library) ECAD↔MCAD parser & exporter.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdfPlacement {
    pub package_name: String,
    pub part_number: String,
    pub refdes: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub rotation_deg: f64,
    pub side: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdfPackage {
    pub name: String,
    pub part_number: String,
    pub height_mm: f64,
    pub outline_xy_mm: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdfBoard {
    pub thickness_mm: f64,
    pub outline_xy_mm: Vec<[f64; 2]>,
    pub placements: Vec<IdfPlacement>,
    pub packages: Vec<IdfPackage>,
}

/// Parse an IDF 3.0 `.emn` (board) file and optional `.emp` (library) file.
pub fn parse_idf(emn: &str, emp: Option<&str>) -> IdfBoard {
    let mut board = IdfBoard::default();
    let mut section = "";
    for raw in emn.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with(".BOARD_OUTLINE") {
            section = "outline";
            continue;
        }
        if line.starts_with(".END_BOARD_OUTLINE") || line.starts_with(".END_PLACEMENT") {
            section = "";
            continue;
        }
        if line.starts_with(".PLACEMENT") {
            section = "placement";
            continue;
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        match section {
            "outline" => {
                if toks.len() == 1 {
                    if let Ok(t) = toks[0].parse::<f64>() {
                        board.thickness_mm = t;
                    }
                } else if toks.len() >= 3
                    && let (Ok(x), Ok(y)) = (toks[1].parse::<f64>(), toks[2].parse::<f64>())
                {
                    board.outline_xy_mm.push([x, y]);
                }
            }
            "placement" => {
                if toks.len() >= 7
                    && let (Ok(x), Ok(y), Ok(rot)) = (
                        toks[3].parse::<f64>(),
                        toks[4].parse::<f64>(),
                        toks[5].parse::<f64>(),
                    )
                {
                    board.placements.push(IdfPlacement {
                        package_name: toks[0].trim_matches('"').to_string(),
                        part_number: toks[1].trim_matches('"').to_string(),
                        refdes: toks[2].trim_matches('"').to_string(),
                        x_mm: x,
                        y_mm: y,
                        rotation_deg: rot,
                        side: toks[6].to_string(),
                    });
                }
            }
            _ => {}
        }
    }

    if let Some(lib) = emp {
        let mut in_elec = false;
        let mut cur: Option<IdfPackage> = None;
        for raw in lib.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with(".ELECTRICAL") || line.starts_with(".MECHANICAL") {
                in_elec = true;
                cur = None;
                continue;
            }
            if line.starts_with(".END_ELECTRICAL") || line.starts_with(".END_MECHANICAL") {
                if let Some(pkg) = cur.take() {
                    board.packages.push(pkg);
                }
                in_elec = false;
                continue;
            }
            if !in_elec {
                continue;
            }
            let toks: Vec<&str> = line.split_whitespace().collect();
            if cur.is_none() && toks.len() >= 4 {
                cur = Some(IdfPackage {
                    name: toks[0].trim_matches('"').to_string(),
                    part_number: toks[1].trim_matches('"').to_string(),
                    height_mm: toks[3].parse().unwrap_or(0.0),
                    outline_xy_mm: Vec::new(),
                });
            } else if let Some(pkg) = cur.as_mut()
                && toks.len() >= 3
                && let (Ok(x), Ok(y)) = (toks[1].parse::<f64>(), toks[2].parse::<f64>())
            {
                pkg.outline_xy_mm.push([x, y]);
            }
        }
    }

    board
}

/// Export paired IDF 3.0 `(.emn, .emp)` text strings.
pub fn export_idf(board: &IdfBoard) -> (String, String) {
    let mut emn = String::from(".HEADER\nBOARD_FILE 3.0 \"Oxide-EDA\" 2026/12/31.00:00:00 1\nBOARD.emn MM\n.END_HEADER\n");
    emn.push_str(&format!(".BOARD_OUTLINE UNOWNED\n{:.4}\n", board.thickness_mm));
    for p in &board.outline_xy_mm {
        emn.push_str(&format!("0 {:.4} {:.4} 0.0\n", p[0], p[1]));
    }
    emn.push_str(".END_BOARD_OUTLINE\n.PLACEMENT\n");
    for pl in &board.placements {
        emn.push_str(&format!(
            "\"{}\" \"{}\" \"{}\" {:.4} {:.4} {:.2} {} PLACED\n",
            pl.package_name, pl.part_number, pl.refdes, pl.x_mm, pl.y_mm, pl.rotation_deg, pl.side
        ));
    }
    emn.push_str(".END_PLACEMENT\n");

    let mut emp = String::from(".HEADER\nLIBRARY_FILE 3.0 \"Oxide-EDA\" 2026/12/31.00:00:00 1\n.END_HEADER\n");
    for pkg in &board.packages {
        emp.push_str(&format!(
            ".ELECTRICAL\n\"{}\" \"{}\" MM {:.4}\n",
            pkg.name, pkg.part_number, pkg.height_mm
        ));
        for pt in &pkg.outline_xy_mm {
            emp.push_str(&format!("0 {:.4} {:.4} 0.0\n", pt[0], pt[1]));
        }
        emp.push_str(".END_ELECTRICAL\n");
    }
    (emn, emp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idf_emn_emp_roundtrip() {
        let board = IdfBoard {
            thickness_mm: 1.6,
            outline_xy_mm: vec![[0.0, 0.0], [50.0, 0.0], [50.0, 30.0], [0.0, 30.0]],
            placements: vec![IdfPlacement {
                package_name: "SOIC8".into(),
                part_number: "LM358".into(),
                refdes: "U1".into(),
                x_mm: 25.0,
                y_mm: 15.0,
                rotation_deg: 90.0,
                side: "TOP".into(),
            }],
            packages: vec![IdfPackage {
                name: "SOIC8".into(),
                part_number: "LM358".into(),
                height_mm: 1.75,
                outline_xy_mm: vec![[-2.0, -2.5], [2.0, -2.5], [2.0, 2.5], [-2.0, 2.5]],
            }],
        };
        let (emn, emp) = export_idf(&board);
        let parsed = parse_idf(&emn, Some(&emp));
        assert_eq!(parsed.thickness_mm, 1.6);
        assert_eq!(parsed.outline_xy_mm.len(), 4);
        assert_eq!(parsed.placements.len(), 1);
        assert_eq!(parsed.placements[0].refdes, "U1");
        assert_eq!(parsed.packages.len(), 1);
        assert!((parsed.packages[0].height_mm - 1.75).abs() < 1e-4);
    }
}
