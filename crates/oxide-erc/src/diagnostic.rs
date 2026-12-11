//! [`Diagnostic`] is the internal output type for every rule. It carries a
//! [`RuleId`] in addition to the legacy [`RuleKind`] so that DSL rules
//! (Phase 2) can emit violations without needing a `RuleKind` variant.
//!
//! [`Violation`] is kept as the public API type; [`From<Diagnostic>`] converts
//! for backward compatibility with the rest of the app.

use oxide_types::schematic::{Point, SelectedItem};

use crate::rule::RuleId;
use crate::{RuleKind, Severity, Violation};

// ---------------------------------------------------------------------------
// Diagnostic
// ---------------------------------------------------------------------------

/// Which coordinate space a [`Diagnostic::location`] lives in. Only
/// [`LocationSpace::ThisSheet`] locations can be matched against the sheet's
/// No-ERC directives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationSpace {
    /// A real point on the sheet being checked.
    ThisSheet,
    /// A placeholder: the finding has no point (net-scoped DSL rules).
    Unplaced,
    /// A point in a child sheet's own coordinate space.
    ChildSheet,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub rule_id: RuleId,
    pub rule_kind: RuleKind,
    pub severity: Severity,
    pub message: String,
    pub location: Point,
    /// Coordinate space of `location`; gates positional No-ERC suppression.
    pub location_space: LocationSpace,
    pub primary: Option<SelectedItem>,
    pub peer: Option<SelectedItem>,
}

impl Diagnostic {
    /// Shorthand for built-in rules: severity comes from the kind's default.
    pub fn new(kind: RuleKind, message: impl Into<String>, location: Point) -> Self {
        Diagnostic {
            rule_id: RuleId::builtin(kind),
            rule_kind: kind,
            severity: kind.default_severity(),
            message: message.into(),
            location,
            location_space: LocationSpace::ThisSheet,
            primary: None,
            peer: None,
        }
    }

    /// Mark `location` as a placeholder or a foreign-sheet point so a No-ERC
    /// directive on this sheet never matches it.
    pub fn in_space(mut self, space: LocationSpace) -> Self {
        self.location_space = space;
        self
    }

    /// Override the severity (used by rules that hard-code a specific level
    /// different from the kind's default, e.g. MissingPowerFlag → Info).
    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    pub fn with_primary(mut self, primary: SelectedItem) -> Self {
        self.primary = Some(primary);
        self
    }

    pub fn with_peer(mut self, peer: SelectedItem) -> Self {
        self.peer = Some(peer);
        self
    }
}

// ---------------------------------------------------------------------------
// Conversion to legacy Violation
// ---------------------------------------------------------------------------

impl From<Diagnostic> for Violation {
    fn from(d: Diagnostic) -> Self {
        Violation {
            rule: d.rule_kind,
            severity: d.severity,
            message: d.message,
            location: d.location,
            primary: d.primary,
            peer: d.peer,
        }
    }
}
