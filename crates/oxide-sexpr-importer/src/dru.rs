//! Clean-room S-expression custom design-rule parser returning structured `.oxrul` records.

use crate::sexpr::{SExpr, parse};

/// One parsed custom design rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomDesignRule {
    pub name: String,
    pub layer: Option<String>,
    pub condition: Option<String>,
    pub constraint_kind: Option<String>,
    pub constraint_min: Option<String>,
    pub severity: String,
}

/// Parse S-expression custom rules (`(version 1) (rule "name" ...)`).
pub fn parse_custom_rules(source: &str) -> Result<Vec<CustomDesignRule>, String> {
    // Wrap multiple top-level forms into a single synthetic list for `sexpr::parse`.
    let wrapped = format!("(__root__\n{source}\n)");
    let root = parse(&wrapped).map_err(|e| e.to_string())?;
    let mut rules = Vec::new();
    for item in root.find_all("rule") {
        let name = item
            .items()
            .get(1)
            .and_then(SExpr::as_atom)
            .unwrap_or("unnamed")
            .to_string();
        let find_atom = |key: &str| -> Option<String> {
            item.find(key)
                .and_then(|c| c.items().get(1))
                .and_then(SExpr::as_atom)
                .map(ToString::to_string)
        };
        let (constraint_kind, constraint_min) = item
            .find("constraint")
            .map(|c| {
                let kind = c
                    .items()
                    .get(1)
                    .and_then(SExpr::as_atom)
                    .map(ToString::to_string);
                let min_v = c
                    .find("min")
                    .and_then(|sub| sub.items().get(1))
                    .and_then(SExpr::as_atom)
                    .map(ToString::to_string);
                (kind, min_v)
            })
            .unwrap_or((None, None));
        rules.push(CustomDesignRule {
            name,
            layer: find_atom("layer"),
            condition: find_atom("condition"),
            constraint_kind,
            constraint_min,
            severity: find_atom("severity").unwrap_or_else(|| "error".to_string()),
        });
    }
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_custom_design_rule() {
        let src = r#"
(version 1)
(rule "hv_clearance"
  (condition "A.NetClass == 'HV'")
  (constraint clearance (min 0.8mm))
  (severity error))
"#;
        let rules = parse_custom_rules(src).expect("parse ok");
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].name, "hv_clearance");
        assert_eq!(rules[0].constraint_kind.as_deref(), Some("clearance"));
        assert_eq!(rules[0].constraint_min.as_deref(), Some("0.8mm"));
    }
}
