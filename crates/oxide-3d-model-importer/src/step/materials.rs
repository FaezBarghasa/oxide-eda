//! Clean-room ISO-10303-21 material / style-chain resolver
//! (`COLOUR_RGB`, `DRAUGHTING_PRE_DEFINED_COLOUR`, `FILL_AREA_STYLE_COLOUR`,
//! `FILL_AREA_STYLE`, `SURFACE_STYLE_FILL_AREA`, `SURFACE_SIDE_STYLE`,
//! `SURFACE_STYLE_USAGE`, `PRESENTATION_STYLE_ASSIGNMENT`, `STYLED_ITEM`).

use std::collections::HashMap;

/// Resolved STEP style color table mapping geometry entity IDs → RGBA `[0.0..=1.0]`.
#[derive(Debug, Clone, Default)]
pub struct StepMaterialMap {
    pub entity_colors: HashMap<u32, [f32; 4]>,
    pub default_color: Option<[f32; 4]>,
}

impl StepMaterialMap {
    pub fn color_for(&self, entity_id: u32) -> Option<[f32; 4]> {
        self.entity_colors
            .get(&entity_id)
            .copied()
            .or(self.default_color)
    }
}

/// Returns `true` when `kind` is a STEP presentation/style entity handled by this module.
pub fn is_style_entity(kind: &str) -> bool {
    matches!(
        kind,
        "COLOUR_RGB"
            | "DRAUGHTING_PRE_DEFINED_COLOUR"
            | "FILL_AREA_STYLE_COLOUR"
            | "FILL_AREA_STYLE"
            | "SURFACE_STYLE_FILL_AREA"
            | "SURFACE_SIDE_STYLE"
            | "SURFACE_STYLE_USAGE"
            | "PRESENTATION_STYLE_ASSIGNMENT"
            | "STYLED_ITEM"
            | "OVER_RIDING_STYLED_ITEM"
    )
}

/// Resolve entity colors from raw `(id, kind, params)` STEP records.
pub fn resolve_styles<'a>(
    entities: impl Iterator<Item = (u32, &'a str, &'a str)>,
) -> StepMaterialMap {
    let mut colours: HashMap<u32, [f32; 4]> = HashMap::new();
    let mut chain_refs: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut styled_items: Vec<(u32, Vec<u32>)> = Vec::new();

    for (id, kind, params) in entities {
        match kind {
            "COLOUR_RGB" => {
                if let Some(rgba) = parse_colour_rgb(params) {
                    colours.insert(id, rgba);
                }
            }
            "DRAUGHTING_PRE_DEFINED_COLOUR" => {
                let lower = params.to_ascii_lowercase();
                let rgb = if lower.contains("black") {
                    [0.08, 0.08, 0.09, 1.0]
                } else if lower.contains("white") {
                    [0.92, 0.92, 0.90, 1.0]
                } else if lower.contains("red") {
                    [0.85, 0.15, 0.12, 1.0]
                } else if lower.contains("green") {
                    [0.14, 0.62, 0.24, 1.0]
                } else if lower.contains("blue") {
                    [0.14, 0.34, 0.85, 1.0]
                } else if lower.contains("yellow") {
                    [0.90, 0.78, 0.12, 1.0]
                } else {
                    [0.72, 0.72, 0.74, 1.0]
                };
                colours.insert(id, rgb);
            }
            "FILL_AREA_STYLE_COLOUR"
            | "FILL_AREA_STYLE"
            | "SURFACE_STYLE_FILL_AREA"
            | "SURFACE_SIDE_STYLE"
            | "SURFACE_STYLE_USAGE"
            | "PRESENTATION_STYLE_ASSIGNMENT" => {
                chain_refs.insert(id, extract_refs(params));
            }
            "STYLED_ITEM" => {
                let refs = extract_refs(params);
                if refs.len() >= 2 {
                    let target = *refs.last().unwrap();
                    styled_items.push((target, refs[..refs.len() - 1].to_vec()));
                }
            }
            _ => {}
        }
    }

    let mut entity_colors = HashMap::new();
    for (target, style_refs) in styled_items {
        if let Some(rgba) = follow_to_colour(&style_refs, &colours, &chain_refs, 0) {
            entity_colors.insert(target, rgba);
        }
    }

    let default_color = entity_colors
        .values()
        .next()
        .copied()
        .or_else(|| colours.values().next().copied());
    StepMaterialMap {
        entity_colors,
        default_color,
    }
}

fn follow_to_colour(
    refs: &[u32],
    colours: &HashMap<u32, [f32; 4]>,
    chain_refs: &HashMap<u32, Vec<u32>>,
    depth: usize,
) -> Option<[f32; 4]> {
    if depth > 12 {
        return None;
    }
    for &r in refs {
        if let Some(&c) = colours.get(&r) {
            return Some(c);
        }
        if let Some(next) = chain_refs.get(&r)
            && let Some(c) = follow_to_colour(next, colours, chain_refs, depth + 1)
        {
            return Some(c);
        }
    }
    None
}

fn extract_refs(params: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = params.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'#' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i > start
                && let Ok(id) = params[start..i].parse::<u32>()
            {
                out.push(id);
            }
        } else {
            i += 1;
        }
    }
    out
}

fn parse_colour_rgb(params: &str) -> Option<[f32; 4]> {
    let mut nums = Vec::with_capacity(3);
    for tok in params.split(',') {
        let t = tok.trim().trim_matches(|c| c == '(' || c == ')');
        if let Ok(v) = t.parse::<f32>()
            && v.is_finite()
        {
            nums.push(v.clamp(0.0, 1.0));
        }
    }
    if nums.len() >= 3 {
        let n = nums.len();
        Some([nums[n - 3], nums[n - 2], nums[n - 1], 1.0])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_full_styled_item_color_chain() {
        let records = [
            (1, "COLOUR_RGB", "'gold',0.85,0.68,0.22"),
            (2, "FILL_AREA_STYLE_COLOUR", "'',#1"),
            (3, "FILL_AREA_STYLE", "'',(#2)"),
            (4, "SURFACE_STYLE_FILL_AREA", "(#3)"),
            (5, "SURFACE_SIDE_STYLE", "'',(#4)"),
            (6, "SURFACE_STYLE_USAGE", ".BOTH.,#5"),
            (7, "PRESENTATION_STYLE_ASSIGNMENT", "(#6)"),
            (8, "STYLED_ITEM", "'color',(#7),#42"),
        ];
        let map = resolve_styles(records.iter().copied());
        let c = map.color_for(42).expect("color for #42");
        assert!((c[0] - 0.85).abs() < 1e-4);
        assert!((c[1] - 0.68).abs() < 1e-4);
        assert!((c[2] - 0.22).abs() < 1e-4);
    }
}
