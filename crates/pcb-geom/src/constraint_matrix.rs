//! Unified Constraint Manager v2 priority-ordered rule matrix.
//!
//! Covers all 10 rule classes with compiled [`CompiledQuery`] scoping for both
//! unary (single-object) and binary (object-pair) rule introspection.

use crate::query_vm::{CompiledQuery, QueryTarget};

/// Constraint Manager v2 rule category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleClass {
    Electrical,
    Routing,
    Smt,
    Mask,
    Plane,
    Placement,
    HighSpeed,
    Manufacturing,
    SignalIntegrity,
    Testpoint,
}

/// Priority-ordered rule entry bound to compiled query scopes.
#[derive(Debug, Clone)]
pub struct ScopedRule {
    pub id: u32,
    pub class: RuleClass,
    /// Lower number = higher priority (Altium-compatible ordering).
    pub priority: u32,
    pub scope_a: CompiledQuery,
    /// Present for binary (pair) rules such as clearance.
    pub scope_b: Option<CompiledQuery>,
    /// Numeric constraint value in nanometers (or scaled domain unit).
    pub value_nm: i64,
}

/// Unified Constraint Manager matrix with deterministic priority resolution.
#[derive(Debug, Default, Clone)]
pub struct ConstraintMatrix {
    rules: Vec<ScopedRule>,
}

impl ConstraintMatrix {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a rule and keeps the matrix sorted by ascending priority.
    pub fn add_rule(&mut self, rule: ScopedRule) {
        self.rules.push(rule);
        self.rules.sort_by_key(|r| (r.priority, r.id));
    }

    /// Returns all unary rules matching `target`, highest priority first.
    pub fn applicable_unary_rules(&self, target: &QueryTarget) -> Vec<&ScopedRule> {
        self.rules
            .iter()
            .filter(|r| r.scope_b.is_none() && r.scope_a.eval(target))
            .collect()
    }

    /// Returns all binary rules matching `(a, b)` symmetrically, highest priority first.
    pub fn applicable_binary_rules(&self, a: &QueryTarget, b: &QueryTarget) -> Vec<&ScopedRule> {
        self.rules
            .iter()
            .filter(|r| {
                let Some(ref sb) = r.scope_b else {
                    return false;
                };
                (r.scope_a.eval(a) && sb.eval(b)) || (r.scope_a.eval(b) && sb.eval(a))
            })
            .collect()
    }

    /// Resolves the highest-priority numeric value for a binary rule class.
    pub fn resolve_binary_nm(
        &self,
        class: RuleClass,
        a: &QueryTarget,
        b: &QueryTarget,
    ) -> Option<i64> {
        self.rules
            .iter()
            .find(|r| {
                if r.class != class {
                    return false;
                }
                let Some(ref sb) = r.scope_b else {
                    return false;
                };
                (r.scope_a.eval(a) && sb.eval(b)) || (r.scope_a.eval(b) && sb.eval(a))
            })
            .map(|r| r.value_nm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_vm::{QueryKind, compile_query};

    fn target(kind: QueryKind, net_class_id: u16) -> QueryTarget {
        QueryTarget {
            kind,
            net_id: 1,
            net_class_id,
            room_id: 0,
            is_top_layer: true,
            is_bottom_layer: false,
            hole_size_nm: 0,
            width_nm: 200_000,
            rotation_mdeg: 0,
        }
    }

    #[test]
    fn resolves_highest_priority_binary_and_unary_rules() {
        let mut cm = ConstraintMatrix::new();
        cm.add_rule(ScopedRule {
            id: 1,
            class: RuleClass::Electrical,
            priority: 10,
            scope_a: CompiledQuery::all(),
            scope_b: Some(CompiledQuery::all()),
            value_nm: 150_000,
        });
        cm.add_rule(ScopedRule {
            id: 2,
            class: RuleClass::Electrical,
            priority: 1,
            scope_a: compile_query("InNetClass(5)").expect("valid"),
            scope_b: Some(CompiledQuery::all()),
            value_nm: 400_000,
        });
        cm.add_rule(ScopedRule {
            id: 3,
            class: RuleClass::Routing,
            priority: 2,
            scope_a: compile_query("IsTrack").expect("valid"),
            scope_b: None,
            value_nm: 180_000,
        });

        let hv = target(QueryKind::Track, 5);
        let sig = target(QueryKind::Pad, 1);
        assert_eq!(
            cm.resolve_binary_nm(RuleClass::Electrical, &sig, &hv),
            Some(400_000)
        );
        assert_eq!(cm.applicable_unary_rules(&hv).len(), 1);
        assert_eq!(cm.applicable_binary_rules(&hv, &sig).len(), 2);
    }
}
