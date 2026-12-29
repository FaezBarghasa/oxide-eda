use std::collections::BTreeMap;
use std::path::Path;

use memchr::memchr;

use crate::model::{
    AedaDocument, AedaError, AspectBlock, AspectKind, BoardHeader, ConstraintEntry, ContractOp,
    DrcDefaults, FootprintOntology, InvariantRule, MerkleDigests, ModuleDef, NetEntry,
    ParametricGeom, PartEntry, PinRole, PlacementEntry, RouteEntry, Sid, SimEntry, SourceSpan,
    ZoneEntry,
};

/// Memory-map a file read-only and parse it zero-copy as an [`AedaDocument`].
pub fn mmap_load_aeda(path: &Path) -> Result<AedaDocument, AedaError> {
    let file = std::fs::File::open(path)?;
    // SAFETY: read-only mapping while parsing; dropped before returning.
    let mapped = unsafe { memmap2::Mmap::map(&file) }.map_err(std::io::Error::other)?;
    parse_aeda_bytes(&mapped)
}

/// Parse an AEDA v2.0 (`#!aeda/2`) document directly from `&[u8]` using SIMD `memchr` line/field scanning.
pub fn parse_aeda_bytes(bytes: &[u8]) -> Result<AedaDocument, AedaError> {
    let mut doc = AedaDocument::default();
    let mut pos = 0usize;
    let mut line_no = 0usize;
    let mut active_section: Option<char> = None;
    let mut active_module: Option<ModuleDef> = None;
    let mut active_aspect: Option<AspectBlock> = None;
    let mut aspect_brace_depth: usize = 0;

    while pos < bytes.len() {
        let line_byte_start = pos;
        let next_nl = memchr(b'\n', &bytes[pos..]).map(|i| pos + i);
        let raw_line = match next_nl {
            Some(end) => {
                let slice = &bytes[pos..end];
                pos = end + 1;
                slice
            }
            None => {
                let slice = &bytes[pos..];
                pos = bytes.len();
                slice
            }
        };
        line_no += 1;

        let line = trim_ascii_bytes(raw_line);
        if line.is_empty() {
            continue;
        }

        if let Some(mut aspect) = active_aspect.take() {
            if line == b"}" && aspect_brace_depth == 1 {
                aspect.span.line_end = line_no;
                aspect.span.byte_end = pos;
                doc.aspects.push(aspect);
                aspect_brace_depth = 0;
                continue;
            }
            let s = std::str::from_utf8(line)?;
            let opens = s.bytes().filter(|&b| b == b'{').count();
            let closes = s.bytes().filter(|&b| b == b'}').count();
            aspect_brace_depth = aspect_brace_depth
                .saturating_add(opens)
                .saturating_sub(closes);
            parse_aspect_body_line(s, &mut aspect)?;
            active_aspect = Some(aspect);
            continue;
        }

        if let Some(mut mod_def) = active_module.take() {
            if line == b"}" {
                doc.modules.push(mod_def);
                continue;
            }
            let s = std::str::from_utf8(line)?;
            mod_def.body_lines.push(s.to_string());
            active_module = Some(mod_def);
            continue;
        }

        if line.starts_with(b"#!aeda/") {
            let header_str = std::str::from_utf8(line)?;
            parse_magic_header(header_str, &mut doc)?;
            continue;
        }

        if line.starts_with(b"#") {
            continue;
        }

        if line.starts_with(b"aspect ") {
            let s = std::str::from_utf8(line)?;
            active_section = None;
            let mut block = parse_aspect_header(s, line_no)?;
            block.span.line_start = line_no;
            block.span.byte_start = line_byte_start;
            active_aspect = Some(block);
            aspect_brace_depth = 1;
            continue;
        }

        // Gracefully detect legacy TOML-formatted `.oxfpt` / `.oxrul` files.
        if active_section.is_none()
            && (line.starts_with(b"format =")
                || line.starts_with(b"version =")
                || line.starts_with(b"[["))
        {
            let s = std::str::from_utf8(line)?;
            return Err(AedaError::LegacyTomlFormat(s.to_string()));
        }

        if line.starts_with(b"@") {
            let s = std::str::from_utf8(line)?;
            if let Some(rest) = s.strip_prefix("@B ") {
                active_section = None;
                doc.board = parse_board_line(rest);
            } else if let Some(rest) = s.strip_prefix("@D ") {
                active_section = None;
                doc.defaults = parse_defaults_line(rest);
            } else if let Some(rest) = s.strip_prefix("@H ") {
                active_section = None;
                doc.hashes = parse_hash_line(rest);
            } else if s.starts_with("@M") && s.ends_with('{') {
                active_section = None;
                active_module = Some(parse_module_header(s, line_no)?);
            } else if s.len() >= 2 && s.ends_with(':') {
                active_section = s.chars().nth(1);
            } else {
                return Err(AedaError::Parse {
                    line: line_no,
                    message: format!("unrecognized directive `{s}`"),
                });
            }
            continue;
        }

        let Some(tag) = active_section else {
            let s = std::str::from_utf8(line)?;
            return Err(AedaError::Parse {
                line: line_no,
                message: format!("data row outside section: `{s}`"),
            });
        };

        let fields = split_pipe_bytes(line)?;
        match tag {
            'F' => doc.footprints.push(parse_footprint_row(&fields, line_no)?),
            'P' => doc.parts.push(parse_part_row(&fields, line_no)?),
            'N' => doc.nets.push(parse_net_row(&fields, line_no)?),
            'C' => doc
                .constraints
                .push(parse_constraint_row(&fields, line_no)?),
            'S' => doc.sim.push(parse_sim_row(&fields, line_no)?),
            'L' => doc.placement.push(parse_placement_row(&fields, line_no)?),
            'T' => doc.routes.push(parse_route_row(&fields, line_no)?),
            'Z' => doc.zones.push(parse_zone_row(&fields, line_no)?),
            other => {
                return Err(AedaError::Parse {
                    line: line_no,
                    message: format!("unsupported section `@{other}`"),
                });
            }
        }
    }

    if active_module.is_some() {
        return Err(AedaError::Parse {
            line: line_no,
            message: "unclosed `@M{` module block".to_string(),
        });
    }
    if active_aspect.is_some() {
        return Err(AedaError::Parse {
            line: line_no,
            message: "unclosed `aspect` block".to_string(),
        });
    }

    Ok(doc)
}

/// Zero-copy SIMD `memchr(b'|', ...)` field splitter.
fn split_pipe_bytes(line: &[u8]) -> Result<Vec<&str>, AedaError> {
    let mut out = Vec::new();
    let mut start = 0usize;
    while start <= line.len() {
        match memchr(b'|', &line[start..]) {
            Some(offset) => {
                let end = start + offset;
                out.push(std::str::from_utf8(&line[start..end])?.trim());
                start = end + 1;
            }
            None => {
                out.push(std::str::from_utf8(&line[start..])?.trim());
                break;
            }
        }
    }
    Ok(out)
}

fn trim_ascii_bytes(mut s: &[u8]) -> &[u8] {
    while let Some((&first, rest)) = s.split_first() {
        if first.is_ascii_whitespace() {
            s = rest;
        } else {
            break;
        }
    }
    while let Some((&last, rest)) = s.split_last() {
        if last.is_ascii_whitespace() {
            s = rest;
        } else {
            break;
        }
    }
    s
}

fn parse_magic_header(s: &str, doc: &mut AedaDocument) -> Result<(), AedaError> {
    let mut parts = s.split_whitespace();
    let first = parts
        .next()
        .ok_or_else(|| AedaError::InvalidHeader(s.to_string()))?;
    let ver_str = first
        .strip_prefix("#!aeda/")
        .ok_or_else(|| AedaError::InvalidHeader(s.to_string()))?;
    doc.version = ver_str
        .parse()
        .map_err(|_| AedaError::InvalidHeader(s.to_string()))?;
    for token in parts {
        if let Some(u) = token.strip_prefix("u=").and_then(|v| v.strip_suffix("um")) {
            doc.unit_um = u
                .parse()
                .map_err(|_| AedaError::InvalidHeader(s.to_string()))?;
        }
    }
    Ok(())
}

fn parse_board_line(rest: &str) -> BoardHeader {
    let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
    BoardHeader {
        name: parts.first().copied().unwrap_or_default().to_string(),
        revision: parts.get(1).copied().unwrap_or_default().to_string(),
        layers: parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(2),
        size_u: parts.get(3).copied().unwrap_or_default().to_string(),
        corner_radius: parts.get(4).copied().unwrap_or_default().to_string(),
        thickness: parts.get(5).copied().unwrap_or_default().to_string(),
        stackup: parts.get(6).copied().unwrap_or_default().to_string(),
    }
}

fn parse_defaults_line(rest: &str) -> DrcDefaults {
    let mut fields = BTreeMap::new();
    for pair in rest.split('|').map(str::trim).filter(|p| !p.is_empty()) {
        if let Some((k, v)) = pair.split_once('=') {
            fields.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    DrcDefaults { fields }
}

fn parse_hash_line(rest: &str) -> MerkleDigests {
    let mut digests = MerkleDigests::default();
    for pair in rest.split_whitespace() {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "root" {
                digests.root = v.to_string();
            } else {
                digests.groups.insert(k.to_string(), v.to_string());
            }
        }
    }
    digests
}

fn parse_module_header(s: &str, line: usize) -> Result<ModuleDef, AedaError> {
    let body = s
        .trim_end_matches('{')
        .split_once(' ')
        .map(|(_, r)| r.trim())
        .ok_or_else(|| AedaError::Parse {
            line,
            message: format!("invalid module header `{s}`"),
        })?;
    let (name, ports) = if let Some((n, p)) = body.split_once('(') {
        let p_list = p
            .trim_end_matches(')')
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
        (n.trim().to_string(), p_list)
    } else {
        (body.to_string(), Vec::new())
    };
    Ok(ModuleDef {
        name,
        ports,
        body_lines: Vec::new(),
    })
}

fn parse_footprint_row(fields: &[&str], line: usize) -> Result<FootprintOntology, AedaError> {
    if fields.len() < 2 {
        return Err(AedaError::Parse {
            line,
            message: "@F row requires `id|pin:role ...`".to_string(),
        });
    }
    let mut pins = BTreeMap::new();
    for token in fields[1].split_whitespace() {
        if let Some((pin, role)) = token.split_once(':') {
            pins.insert(pin.to_string(), PinRole::parse(role));
        }
    }
    Ok(FootprintOntology {
        id: fields[0].to_string(),
        pins,
    })
}

fn parse_part_row(fields: &[&str], line: usize) -> Result<PartEntry, AedaError> {
    if fields.len() < 6 {
        return Err(AedaError::Parse {
            line,
            message: format!("@P row expects 6 pipe fields, got {}", fields.len()),
        });
    }
    Ok(PartEntry {
        id: fields[0].to_string(),
        fp: fields[1].to_string(),
        val: fields[2].to_string(),
        mpn: fields[3].to_string(),
        spec: fields[4].to_string(),
        grp: fields[5].to_string(),
    })
}

fn parse_net_row(fields: &[&str], line: usize) -> Result<NetEntry, AedaError> {
    if fields.len() < 3 {
        return Err(AedaError::Parse {
            line,
            message: format!("@N row expects 3 pipe fields, got {}", fields.len()),
        });
    }
    let pins = fields[2]
        .split_whitespace()
        .map(ToString::to_string)
        .collect();
    Ok(NetEntry {
        net: fields[0].to_string(),
        class: fields[1].to_string(),
        pins,
    })
}

fn parse_constraint_row(fields: &[&str], line: usize) -> Result<ConstraintEntry, AedaError> {
    if fields.len() < 2 {
        return Err(AedaError::Parse {
            line,
            message: format!("@C row expects 2 pipe fields, got {}", fields.len()),
        });
    }
    Ok(ConstraintEntry {
        kind: fields[0].to_string(),
        expr: fields[1].to_string(),
    })
}

fn parse_sim_row(fields: &[&str], line: usize) -> Result<SimEntry, AedaError> {
    if fields.len() < 3 {
        return Err(AedaError::Parse {
            line,
            message: format!("@S row expects 3 pipe fields, got {}", fields.len()),
        });
    }
    Ok(SimEntry {
        kind: fields[0].to_string(),
        target: fields[1].to_string(),
        expr: fields[2].to_string(),
    })
}

fn parse_placement_row(fields: &[&str], line: usize) -> Result<PlacementEntry, AedaError> {
    if fields.len() < 6 {
        return Err(AedaError::Parse {
            line,
            message: format!("@L row expects 6 pipe fields, got {}", fields.len()),
        });
    }
    let rot = fields[3]
        .parse()
        .map_err(|_| AedaError::InvalidNumber(fields[3].to_string()))?;
    let locked = matches!(fields[5], "1" | "true");
    Ok(PlacementEntry {
        id: fields[0].to_string(),
        x: fields[1].to_string(),
        y: fields[2].to_string(),
        rot,
        side: fields[4].to_string(),
        locked,
    })
}

fn parse_route_row(fields: &[&str], line: usize) -> Result<RouteEntry, AedaError> {
    if fields.len() < 3 {
        return Err(AedaError::Parse {
            line,
            message: format!("@T row expects 3 pipe fields, got {}", fields.len()),
        });
    }
    Ok(RouteEntry {
        net: fields[0].to_string(),
        width: fields[1].to_string(),
        path: fields[2].to_string(),
    })
}

fn parse_zone_row(fields: &[&str], line: usize) -> Result<ZoneEntry, AedaError> {
    if fields.len() < 4 {
        return Err(AedaError::Parse {
            line,
            message: format!("@Z row expects 4 pipe fields, got {}", fields.len()),
        });
    }
    let priority = fields[3]
        .parse()
        .map_err(|_| AedaError::InvalidNumber(fields[3].to_string()))?;
    Ok(ZoneEntry {
        net: fields[0].to_string(),
        layer: fields[1].to_string(),
        bounds: fields[2].to_string(),
        priority,
    })
}

/// Expand compact range expressions like `L[0..3]` or `70+35i` for channel indices `0..=3`.
pub fn expand_stride_values(expr: &str, count: usize) -> Vec<String> {
    if let Some((base_s, step_s)) = expr
        .split_once('+')
        .and_then(|(b, rest)| rest.strip_suffix('i').map(|st| (b.trim(), st.trim())))
        && let (Ok(base), Ok(step)) = (base_s.parse::<i64>(), step_s.parse::<i64>())
    {
        return (0..count)
            .map(|i| format!("{}", base + step * (i as i64)))
            .collect();
    }
    vec![expr.to_string(); count]
}

fn parse_aspect_header(s: &str, line: usize) -> Result<AspectBlock, AedaError> {
    let inner = s
        .strip_prefix("aspect ")
        .and_then(|r| r.strip_suffix('{'))
        .map(str::trim)
        .ok_or_else(|| AedaError::Parse {
            line,
            message: format!("invalid aspect header `{s}` (expected `aspect <kind> for <SID> {{`)"),
        })?;
    let (kind_s, sid_s) = inner.split_once(" for ").ok_or_else(|| AedaError::Parse {
        line,
        message: format!("aspect header missing `for <SID>`: `{s}`"),
    })?;
    let kind = AspectKind::parse(kind_s).ok_or_else(|| AedaError::Parse {
        line,
        message: format!("unknown aspect kind `{}`", kind_s.trim()),
    })?;
    let target = Sid(sid_s.trim().to_string());
    if !target.is_valid() {
        return Err(AedaError::Parse {
            line,
            message: format!("invalid semantic ID `{target}`"),
        });
    }
    Ok(AspectBlock {
        kind,
        target,
        params: BTreeMap::new(),
        geometry: Vec::new(),
        rules: Vec::new(),
        body_lines: Vec::new(),
        span: SourceSpan::default(),
    })
}

fn parse_aspect_body_line(s: &str, block: &mut AspectBlock) -> Result<(), AedaError> {
    let trimmed = s.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
        return Ok(());
    }
    // Formal contracts: `require <expr>`, `ensure <expr>`, `couple <expr>`.
    for op_name in ["require ", "ensure ", "couple "] {
        if let Some(expr) = trimmed.strip_prefix(op_name)
            && let Some(op) = ContractOp::parse(op_name)
        {
            block.rules.push(InvariantRule {
                op,
                expr: expr.trim().to_string(),
            });
            return Ok(());
        }
    }
    // Parametric geometry directives.
    if let Some(rest) = trimmed.strip_prefix("round_rect ") {
        let kv = parse_inline_kv(rest);
        block.geometry.push(ParametricGeom::RoundRect {
            id: kv.get("id").cloned().unwrap_or_default(),
            w_mm: kv.get("w").cloned().unwrap_or_else(|| "0".into()),
            h_mm: kv.get("h").cloned().unwrap_or_else(|| "0".into()),
            radius_mm: kv.get("r").cloned().unwrap_or_else(|| "0".into()),
        });
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("chamfer_rect ") {
        let kv = parse_inline_kv(rest);
        block.geometry.push(ParametricGeom::ChamferRect {
            id: kv.get("id").cloned().unwrap_or_default(),
            w_mm: kv.get("w").cloned().unwrap_or_else(|| "0".into()),
            h_mm: kv.get("h").cloned().unwrap_or_else(|| "0".into()),
            chamfer_mm: kv.get("c").cloned().unwrap_or_else(|| "0".into()),
        });
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("via_array ") {
        let kv = parse_inline_kv(rest);
        block.geometry.push(ParametricGeom::ViaArray {
            id: kv.get("id").cloned().unwrap_or_default(),
            rows: kv.get("rows").and_then(|v| v.parse().ok()).unwrap_or(1),
            cols: kv.get("cols").and_then(|v| v.parse().ok()).unwrap_or(1),
            pitch_mm: kv.get("pitch").cloned().unwrap_or_else(|| "0.8".into()),
            drill_mm: kv.get("drill").cloned().unwrap_or_else(|| "0.3".into()),
            pad_mm: kv.get("pad").cloned().unwrap_or_else(|| "0.6".into()),
        });
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("extrude ") {
        let kv = parse_inline_kv(rest);
        block.geometry.push(ParametricGeom::Extrude {
            id: kv.get("id").cloned().unwrap_or_default(),
            w_mm: kv.get("w").cloned().unwrap_or_else(|| "1".into()),
            h_mm: kv.get("h").cloned().unwrap_or_else(|| "1".into()),
            height_mm: kv.get("height").cloned().unwrap_or_else(|| "1".into()),
            offset_z_mm: kv.get("offset_z").cloned().unwrap_or_else(|| "0".into()),
            material: kv.get("mat").cloned().unwrap_or_else(|| "fr4".into()),
        });
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("die_region ") {
        let kv = parse_inline_kv(rest);
        block.geometry.push(ParametricGeom::DieRegion {
            id: kv.get("id").cloned().unwrap_or_default(),
            w_mm: kv.get("w").cloned().unwrap_or_else(|| "1".into()),
            h_mm: kv.get("h").cloned().unwrap_or_else(|| "1".into()),
            thickness_mm: kv.get("t").cloned().unwrap_or_else(|| "0.2".into()),
            power_expr: kv.get("power").cloned().unwrap_or_else(|| "0 W".into()),
        });
        return Ok(());
    }
    // Simple `key = value` parameter assignment (skipping nested braces/comments).
    if let Some((k, v)) = trimmed.split_once('=')
        && !k.trim().contains(' ')
    {
        block
            .params
            .insert(k.trim().to_string(), v.trim().to_string());
        return Ok(());
    }
    block.body_lines.push(trimmed.to_string());
    Ok(())
}

fn parse_inline_kv(rest: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for tok in rest.split_whitespace() {
        if let Some((k, v)) = tok.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}
