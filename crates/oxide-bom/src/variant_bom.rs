//! Native Design Variant BOM filter and deterministic variant diff (P3.4).

use std::collections::BTreeMap;

use crate::BomComponent;

/// Per-component variant override (fit/DNP, value, or alternate MPN).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariantOverride {
    pub fitted: Option<bool>,
    pub value: Option<String>,
    pub mpn: Option<String>,
}

/// Named design variant mapping reference designators to overrides.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DesignVariant {
    pub name: String,
    pub overrides: BTreeMap<String, VariantOverride>,
}

/// Deterministic difference between two BOM variants for CI/release review.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VariantDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub value_changed: Vec<(String, String, String)>,
}

/// Apply a [`DesignVariant`] non-destructively to base BOM components.
pub fn resolve_variant_components(
    base: &[BomComponent],
    variant: &DesignVariant,
) -> Vec<BomComponent> {
    base.iter()
        .map(|c| {
            let mut out = c.clone();
            if let Some(ov) = variant.overrides.get(&c.reference) {
                if let Some(fit) = ov.fitted {
                    out.variant_fitted = Some(fit);
                }
                if let Some(ref val) = ov.value {
                    out.value = val.clone();
                }
                if let Some(ref mpn) = ov.mpn {
                    out.custom.insert("MPN".to_string(), mpn.clone());
                }
            }
            out
        })
        .collect()
}

/// Compute fitted-part diff between `baseline` and `target` variants.
pub fn diff_variants(
    base: &[BomComponent],
    baseline: &DesignVariant,
    target: &DesignVariant,
) -> VariantDiff {
    let a = resolve_variant_components(base, baseline);
    let b = resolve_variant_components(base, target);
    let mut diff = VariantDiff::default();
    for (ca, cb) in a.iter().zip(b.iter()) {
        match (ca.is_fitted(), cb.is_fitted()) {
            (false, true) => diff.added.push(cb.reference.clone()),
            (true, false) => diff.removed.push(cb.reference.clone()),
            (true, true) if ca.value != cb.value => {
                diff.value_changed
                    .push((cb.reference.clone(), ca.value.clone(), cb.value.clone()));
            }
            _ => {}
        }
    }
    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_comp(r: &str, v: &str) -> BomComponent {
        BomComponent {
            reference: r.into(),
            name: "RES".into(),
            value: v.into(),
            footprint: "0402".into(),
            lib_ref: "R".into(),
            description: String::new(),
            dnp: false,
            in_bom: true,
            on_board: true,
            variant_fitted: None,
            custom: BTreeMap::new(),
        }
    }

    #[test]
    fn variant_diff_detects_dnp_and_value_substitution() {
        let base = vec![mk_comp("R1", "10k"), mk_comp("R2", "1k")];
        let v_base = DesignVariant::default();
        let mut v_pro = DesignVariant {
            name: "Pro".into(),
            overrides: BTreeMap::new(),
        };
        v_pro.overrides.insert(
            "R1".into(),
            VariantOverride {
                fitted: Some(true),
                value: Some("4.7k".into()),
                mpn: Some("ALT-4K7".into()),
            },
        );
        v_pro.overrides.insert(
            "R2".into(),
            VariantOverride {
                fitted: Some(false),
                value: None,
                mpn: None,
            },
        );

        let d = diff_variants(&base, &v_base, &v_pro);
        assert!(d.added.is_empty());
        assert_eq!(d.removed, vec!["R2"]);
        assert_eq!(
            d.value_changed,
            vec![("R1".into(), "10k".into(), "4.7k".into())]
        );
    }
}
