//! Reusable pad/via template library and basic copper density calculation.

use std::collections::BTreeMap;

/// Reusable template for a pad or via stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadViaTemplate {
    pub id: u32,
    pub name: String,
    pub pad_diameter_nm: i64,
    pub hole_diameter_nm: i64,
    pub solder_mask_expansion_nm: i64,
}

/// Instance linked to a [`PadViaTemplate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkedPadVia {
    pub instance_id: u32,
    pub template_id: u32,
    pub pad_diameter_nm: i64,
    pub hole_diameter_nm: i64,
}

/// Registry supporting atomic propagation from templates to linked instances.
#[derive(Debug, Default, Clone)]
pub struct TemplateLibrary {
    templates: BTreeMap<u32, PadViaTemplate>,
}

impl TemplateLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upsert(&mut self, tpl: PadViaTemplate) {
        self.templates.insert(tpl.id, tpl);
    }

    pub fn get(&self, id: u32) -> Option<&PadViaTemplate> {
        self.templates.get(&id)
    }

    /// Propagates template dimensions to every matching linked instance.
    /// Returns the number of instances updated.
    pub fn propagate(&self, instances: &mut [LinkedPadVia]) -> usize {
        let mut updated = 0usize;
        for inst in instances {
            if let Some(tpl) = self.templates.get(&inst.template_id)
                && (inst.pad_diameter_nm != tpl.pad_diameter_nm
                    || inst.hole_diameter_nm != tpl.hole_diameter_nm)
            {
                inst.pad_diameter_nm = tpl.pad_diameter_nm;
                inst.hole_diameter_nm = tpl.hole_diameter_nm;
                updated += 1;
            }
        }
        updated
    }
}

/// Computes fraction `[0.0, 1.0]` of copper area over total board area.
pub fn board_copper_density(copper_area_mm2: f64, board_area_mm2: f64) -> f64 {
    if board_area_mm2 <= 0.0 || copper_area_mm2 <= 0.0 {
        return 0.0;
    }
    (copper_area_mm2 / board_area_mm2).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_propagation_updates_all_linked_instances() {
        let mut lib = TemplateLibrary::new();
        lib.upsert(PadViaTemplate {
            id: 1,
            name: "Via03_06".into(),
            pad_diameter_nm: 600_000,
            hole_diameter_nm: 300_000,
            solder_mask_expansion_nm: 50_000,
        });
        let mut insts = vec![
            LinkedPadVia {
                instance_id: 10,
                template_id: 1,
                pad_diameter_nm: 500_000,
                hole_diameter_nm: 250_000,
            },
            LinkedPadVia {
                instance_id: 11,
                template_id: 2,
                pad_diameter_nm: 500_000,
                hole_diameter_nm: 250_000,
            },
        ];
        assert_eq!(lib.propagate(&mut insts), 1);
        assert_eq!(insts[0].pad_diameter_nm, 600_000);
        assert_eq!(insts[1].pad_diameter_nm, 500_000);
    }

    #[test]
    fn copper_density_clamps_to_unit_interval() {
        assert!((board_copper_density(25.0, 100.0) - 0.25).abs() < 1e-9);
        assert_eq!(board_copper_density(0.0, 100.0), 0.0);
        assert_eq!(board_copper_density(120.0, 100.0), 1.0);
    }
}
