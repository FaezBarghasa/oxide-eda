//! KiCad `.kicad_dru` custom-rules engine (H2H-PLAN D1).
//!
//! Muscle-memory parity with KiCad's custom DRC rules file:
//!
//! ```text
//! (version 1)
//! (rule "Power clearance"
//!   (constraint clearance (min 0.5mm))
//!   (condition "A.hasNetclass('Power*') && A.Layer == 'F.Cu'")
//!   (severity error))
//! ```
//!
//! Grammar follows KiCad's `drc_rule_parser.cpp`: a `(version N)`
//! header, then `(rule "name" ...)` forms holding `(constraint KIND
//! (min V) [(max V)])`, `(condition "EXPR")`, `(severity error|warning|
//! ignore)` and `(disallow)` clauses in any order.
//!
//! Conditions are KiCad PCBEXPR-flavoured: `A.Field == 'value'`,
//! `A.hasNetclass('glob')`, `A.hasExactNetclass('name')`,
//! `A.inDiffPair('glob')`, numeric fields (`A.x`, `A.y` in mm), and
//! `&&` / `||` / `!` / parentheses. Layer-scoped rules are conditions
//! on `A.Layer` (KiCad has no separate layer scope either).
//!
//! The same rule set round-trips through TOML (`DruFile::to_toml` /
//! `from_toml`) — the git-diffable carrier KiCad lacks.
//!
//! The parser is total: malformed input yields [`DruError`], never a
//! panic (see the mutation-corpus test in `tests/dru_corpus_test.rs`).

use oxide_physics::Microns;
use serde::{Deserialize, Serialize};

// ─── Data model ────────────────────────────────────────────────────

/// One `(constraint KIND (min V) [(max V)])` clause.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DruConstraint {
    /// KiCad constraint kind: `clearance`, `track_width`,
    /// `annular_width`, `via_diameter`, `hole_to_hole`, `disallow`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_um: Option<Microns>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_um: Option<Microns>,
}

/// Rule severity (KiCad `error` / `warning` / `ignore`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DruSeverity {
    #[default]
    Error,
    Warning,
    Ignore,
}

/// One `(rule "name" ...)` form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DruRule {
    pub name: String,
    #[serde(default)]
    pub constraints: Vec<DruConstraint>,
    /// The condition expression AST (compiled at parse time).
    pub condition: DruExpr,
    #[serde(default)]
    pub severity: DruSeverity,
    /// `(disallow)` — any match is a violation regardless of value.
    #[serde(default)]
    pub disallow: bool,
}

impl DruRule {
    /// Does this rule's condition hold for item `a` (and optional `b`)?
    pub fn applies(&self, a: &DruItem, b: Option<&DruItem>) -> bool {
        eval_expr(&self.condition, a, b)
    }

    /// Check a measured value (µm) against the rule's constraint of
    /// `kind`. Returns `Some(violation_message)` when the rule
    /// applies and the value is outside `[min, max]`, or the rule is
    /// a `disallow`. `None` = pass / not applicable.
    pub fn violates(
        &self,
        kind: &str,
        measured_um: Microns,
        a: &DruItem,
        b: Option<&DruItem>,
    ) -> Option<String> {
        if !self.applies(a, b) {
            return None;
        }
        if self.disallow {
            return Some(format!("rule '{}': disallowed by condition", self.name));
        }
        let constraint = self.constraints.iter().find(|c| c.kind == kind)?;
        if let Some(min) = constraint.min_um
            && measured_um < min
        {
            return Some(format!(
                "rule '{}': {kind} {measured_um}µm < min {min}µm",
                self.name
            ));
        }
        if let Some(max) = constraint.max_um
            && measured_um > max
        {
            return Some(format!(
                "rule '{}': {kind} {measured_um}µm > max {max}µm",
                self.name
            ));
        }
        None
    }
}

/// A whole `.kicad_dru` file (or its TOML twin).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DruFile {
    pub version: u32,
    #[serde(default)]
    pub rules: Vec<DruRule>,
}

impl DruFile {
    /// Parse `.kicad_dru` source text.
    pub fn parse(src: &str) -> Result<DruFile, DruError> {
        parse_dru(src)
    }

    /// Serialize to the TOML carrier (git-diffable twin of `.dru`).
    pub fn to_toml(&self) -> Result<String, DruError> {
        toml::to_string(self).map_err(|e| DruError::Toml(e.to_string()))
    }

    /// Parse the TOML carrier back.
    pub fn from_toml(src: &str) -> Result<DruFile, DruError> {
        toml::from_str(src).map_err(|e| DruError::Toml(e.to_string()))
    }
}

// ─── Condition evaluation ──────────────────────────────────────────

/// The item a condition is evaluated against (`A` or `B` in KiCad).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DruItem {
    /// `A.Type` — e.g. `track`, `via`, `pad`, `zone`.
    pub item_type: String,
    /// `A.Net`.
    pub net: String,
    /// All netclasses the net belongs to (`A.Netclass`, glob-matchable).
    pub netclasses: Vec<String>,
    /// `A.Layer` — KiCad layer name (`F.Cu`, `In1.Cu`, …).
    pub layer: String,
    /// `A.Reference` (footprints/pads).
    pub reference: String,
    /// `A.x` in mm.
    pub x_mm: f64,
    /// `A.y` in mm.
    pub y_mm: f64,
    /// `A.inDiffPair('*')`.
    pub in_diff_pair: bool,
    /// `A.Via_Type` (`through`, `blind`, `buried`, `micro`).
    pub via_type: String,
}

/// Condition expression AST (KiCad PCBEXPR subset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DruExpr {
    Bool(bool),
    And(Box<DruExpr>, Box<DruExpr>),
    Or(Box<DruExpr>, Box<DruExpr>),
    Not(Box<DruExpr>),
    /// `FieldRef op Literal`, e.g. `A.Netclass == 'Power*'`.
    Cmp {
        field: DruFieldRef,
        op: DruCmpOp,
        literal: DruLiteral,
    },
    /// `A.hasNetclass('glob')` / `A.hasExactNetclass('name')` /
    /// `A.inDiffPair('glob')`.
    Func {
        item: DruSide,
        func: DruFunc,
        arg: String,
    },
}

/// Which side of a pairwise rule a reference names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DruSide {
    A,
    B,
}

/// A field reference: `A.Netclass`, `B.Layer`, …
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DruFieldRef {
    pub side: DruSide,
    /// Field name as written (`Netclass`, `Layer`, `x`, …).
    pub field: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DruCmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DruLiteral {
    Str(String),
    /// Millimetres (units converted at parse time).
    Mm(f64),
    Bool(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DruFunc {
    HasNetclass,
    HasExactNetclass,
    InDiffPair,
}

/// Glob match with `*` (any run) and `?` (single char) — KiCad's
/// PCBEXPR string matching for netclass patterns.
pub fn glob_match(pattern: &str, value: &str) -> bool {
    fn inner(p: &[u8], v: &[u8]) -> bool {
        match p.first() {
            None => v.is_empty(),
            Some(b'*') => {
                let rest = &p[1..];
                (0..=v.len()).any(|n| inner(rest, &v[n..]))
            }
            Some(b'?') => !v.is_empty() && inner(&p[1..], &v[1..]),
            Some(c) => !v.is_empty() && v[0] == *c && inner(&p[1..], &v[1..]),
        }
    }
    inner(pattern.as_bytes(), value.as_bytes())
}

fn field_str(item: &DruItem, field: &str) -> Option<String> {
    match field {
        "Type" => Some(item.item_type.clone()),
        "Net" => Some(item.net.clone()),
        "Netclass" => Some(item.netclasses.join(",")),
        "Layer" => Some(item.layer.clone()),
        "Reference" => Some(item.reference.clone()),
        "Via_Type" => Some(item.via_type.clone()),
        _ => None,
    }
}

fn field_num(item: &DruItem, field: &str) -> Option<f64> {
    match field {
        "x" | "pos.x" => Some(item.x_mm),
        "y" | "pos.y" => Some(item.y_mm),
        _ => None,
    }
}

/// Evaluate a compiled condition. `B` references are false when
/// `b` is `None` (single-item rules, KiCad parity).
pub fn eval_expr(expr: &DruExpr, a: &DruItem, b: Option<&DruItem>) -> bool {
    match expr {
        DruExpr::Bool(v) => *v,
        DruExpr::And(l, r) => eval_expr(l, a, b) && eval_expr(r, a, b),
        DruExpr::Or(l, r) => eval_expr(l, a, b) || eval_expr(r, a, b),
        DruExpr::Not(e) => !eval_expr(e, a, b),
        DruExpr::Func { item, func, arg } => {
            let target = match item {
                DruSide::A => Some(a),
                DruSide::B => b,
            };
            let Some(item) = target else { return false };
            match func {
                DruFunc::HasNetclass => item.netclasses.iter().any(|nc| glob_match(arg, nc)),
                DruFunc::HasExactNetclass => item.netclasses.iter().any(|nc| nc == arg),
                DruFunc::InDiffPair => item.in_diff_pair && glob_match(arg, &item.net),
            }
        }
        DruExpr::Cmp { field, op, literal } => {
            let target = match field.side {
                DruSide::A => Some(a),
                DruSide::B => b,
            };
            let Some(item) = target else { return false };
            match literal {
                DruLiteral::Str(want) => {
                    let got = field_str(item, &field.field).unwrap_or_default();
                    // `Netclass == 'glob'` is the documented Oxide
                    // extension (KiCad uses hasNetclass()); `*`/`?`
                    // in the literal trigger glob semantics.
                    let matched = if want.contains(['*', '?']) {
                        // Multi-netclass nets match if ANY class globs.
                        if field.field == "Netclass" {
                            item.netclasses.iter().any(|nc| glob_match(want, nc))
                        } else {
                            glob_match(want, &got)
                        }
                    } else if field.field == "Netclass" {
                        item.netclasses.iter().any(|nc| nc == want)
                    } else {
                        got == *want
                    };
                    match op {
                        DruCmpOp::Eq => matched,
                        DruCmpOp::Ne => !matched,
                        _ => false,
                    }
                }
                DruLiteral::Mm(want) => {
                    let Some(got) = field_num(item, &field.field) else {
                        return false;
                    };
                    match op {
                        DruCmpOp::Eq => (got - want).abs() < 1e-9,
                        DruCmpOp::Ne => (got - want).abs() >= 1e-9,
                        DruCmpOp::Lt => got < *want,
                        DruCmpOp::Le => got <= *want,
                        DruCmpOp::Gt => got > *want,
                        DruCmpOp::Ge => got >= *want,
                    }
                }
                DruLiteral::Bool(want) => matches!(op, DruCmpOp::Eq) && (*want),
            }
        }
    }
}

// ─── Errors ────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DruError {
    #[error("dru parse error at byte {pos}: {msg}")]
    Parse { pos: usize, msg: String },
    #[error("dru condition error at byte {pos}: {msg}")]
    Condition { pos: usize, msg: String },
    #[error("dru toml error: {0}")]
    Toml(String),
}

fn perr(pos: usize, msg: impl Into<String>) -> DruError {
    DruError::Parse {
        pos,
        msg: msg.into(),
    }
}

// ─── .dru S-expression parser ──────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    LParen,
    RParen,
    Atom(String),
    Str(String),
}

fn tokenize(src: &str) -> Result<Vec<(Tok, usize)>, DruError> {
    let bytes = src.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            '(' => {
                toks.push((Tok::LParen, i));
                i += 1;
            }
            ')' => {
                toks.push((Tok::RParen, i));
                i += 1;
            }
            '\"' => {
                let start = i;
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < bytes.len() {
                    match bytes[i] as char {
                        '\\' if i + 1 < bytes.len() => {
                            s.push(bytes[i + 1] as char);
                            i += 2;
                        }
                        '\"' => {
                            closed = true;
                            i += 1;
                            break;
                        }
                        ch => {
                            s.push(ch);
                            i += 1;
                        }
                    }
                }
                if !closed {
                    return Err(perr(start, "unterminated string"));
                }
                toks.push((Tok::Str(s), start));
            }
            _ if c.is_whitespace() => i += 1,
            _ => {
                let start = i;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_whitespace() || ch == '(' || ch == ')' || ch == '\"' {
                        break;
                    }
                    i += 1;
                }
                toks.push((Tok::Atom(src[start..i].to_string()), start));
            }
        }
    }
    Ok(toks)
}

/// KiCad length literal → µm: `0.5mm`, `20mil`, `500um`, bare number = mm.
pub fn parse_length_um(text: &str) -> Result<Microns, DruError> {
    let t = text.trim();
    let (num, scale) = if let Some(n) = t.strip_suffix("mm") {
        (n, 1000.0)
    } else if let Some(n) = t.strip_suffix("mil") {
        (n, 25.4)
    } else if let Some(n) = t.strip_suffix("um") {
        (n, 1.0)
    } else {
        (t, 1000.0)
    };
    num.parse::<f64>()
        .map(|v| (v * scale).round() as Microns)
        .map_err(|_| perr(0, format!("invalid length '{text}'")))
}

/// Parse a whole `.kicad_dru` file. Total function: any malformed
/// input is an `Err`, never a panic.
pub fn parse_dru(src: &str) -> Result<DruFile, DruError> {
    let toks = tokenize(src)?;
    let mut pos = 0usize;
    let mut version = 1u32;
    let mut rules = Vec::new();

    let expect = |toks: &[(Tok, usize)], pos: &mut usize, want: &Tok| -> Result<usize, DruError> {
        match toks.get(*pos) {
            Some((t, p)) if std::mem::discriminant(t) == std::mem::discriminant(want) => {
                let p = *p;
                *pos += 1;
                Ok(p)
            }
            Some((_, p)) => Err(perr(*p, format!("expected {want:?}"))),
            None => Err(perr(src.len(), "unexpected end of input")),
        }
    };

    while pos < toks.len() {
        expect(&toks, &mut pos, &Tok::LParen)?;
        let (head, hpos) = toks
            .get(pos)
            .ok_or_else(|| perr(src.len(), "unexpected end of input"))?
            .clone();
        pos += 1;
        let head = match head {
            Tok::Atom(a) => a,
            _ => return Err(perr(hpos, "expected form head")),
        };
        match head.as_str() {
            "version" => {
                match toks.get(pos) {
                    Some((Tok::Atom(n), _)) => {
                        version = n.parse().map_err(|_| perr(hpos, "invalid version"))?;
                        pos += 1;
                    }
                    _ => return Err(perr(hpos, "version needs a number")),
                }
                expect(&toks, &mut pos, &Tok::RParen)?;
            }
            "rule" => {
                let name = match toks.get(pos) {
                    Some((Tok::Str(s), _)) => {
                        pos += 1;
                        s.clone()
                    }
                    Some((_, p)) => return Err(perr(*p, "rule name must be a string")),
                    None => return Err(perr(src.len(), "unexpected end in rule")),
                };
                let mut rule = DruRule {
                    name,
                    constraints: Vec::new(),
                    condition: DruExpr::Bool(true),
                    severity: DruSeverity::Error,
                    disallow: false,
                };
                loop {
                    match toks.get(pos) {
                        Some((Tok::RParen, _)) => {
                            pos += 1;
                            break;
                        }
                        Some((Tok::LParen, _)) => {
                            pos += 1;
                            let (clause, cpos) = toks
                                .get(pos)
                                .cloned()
                                .ok_or_else(|| perr(src.len(), "unexpected end in rule clause"))?;
                            pos += 1;
                            let clause = match clause {
                                Tok::Atom(a) => a,
                                _ => return Err(perr(cpos, "expected clause name")),
                            };
                            match clause.as_str() {
                                "constraint" => {
                                    let kind = match toks.get(pos) {
                                        Some((Tok::Atom(a), _)) => {
                                            pos += 1;
                                            a.clone()
                                        }
                                        _ => {
                                            return Err(perr(cpos, "constraint needs a kind"));
                                        }
                                    };
                                    let mut constraint = DruConstraint {
                                        kind,
                                        min_um: None,
                                        max_um: None,
                                    };
                                    loop {
                                        match toks.get(pos) {
                                            Some((Tok::RParen, _)) => {
                                                pos += 1;
                                                break;
                                            }
                                            Some((Tok::LParen, _)) => {
                                                pos += 1;
                                                let (bound, bpos) =
                                                    toks.get(pos).cloned().ok_or_else(|| {
                                                        perr(
                                                            src.len(),
                                                            "unexpected end in constraint",
                                                        )
                                                    })?;
                                                pos += 1;
                                                let bound = match bound {
                                                    Tok::Atom(a) => a,
                                                    _ => {
                                                        return Err(perr(bpos, "expected min/max"));
                                                    }
                                                };
                                                let value = match toks.get(pos) {
                                                    Some((Tok::Atom(v), _)) => {
                                                        pos += 1;
                                                        parse_length_um(v)?
                                                    }
                                                    _ => {
                                                        return Err(perr(
                                                            bpos,
                                                            "bound needs a value",
                                                        ));
                                                    }
                                                };
                                                match bound.as_str() {
                                                    "min" => constraint.min_um = Some(value),
                                                    "max" => constraint.max_um = Some(value),
                                                    other => {
                                                        return Err(perr(
                                                            bpos,
                                                            format!("unknown bound '{other}'"),
                                                        ));
                                                    }
                                                }
                                                expect(&toks, &mut pos, &Tok::RParen)?;
                                            }
                                            _ => {
                                                return Err(perr(
                                                    cpos,
                                                    "expected (min/max ...) or ) in constraint",
                                                ));
                                            }
                                        }
                                    }
                                    rule.constraints.push(constraint);
                                }
                                "condition" => {
                                    let expr_src = match toks.get(pos) {
                                        Some((Tok::Str(s), _)) => {
                                            pos += 1;
                                            s.clone()
                                        }
                                        _ => {
                                            return Err(perr(cpos, "condition needs a string"));
                                        }
                                    };
                                    rule.condition = parse_condition(&expr_src)?;
                                    expect(&toks, &mut pos, &Tok::RParen)?;
                                }
                                "severity" => {
                                    match toks.get(pos) {
                                        Some((Tok::Atom(a), _)) => {
                                            pos += 1;
                                            rule.severity = match a.as_str() {
                                                "error" => DruSeverity::Error,
                                                "warning" => DruSeverity::Warning,
                                                "ignore" => DruSeverity::Ignore,
                                                other => {
                                                    return Err(perr(
                                                        cpos,
                                                        format!("unknown severity '{other}'"),
                                                    ));
                                                }
                                            };
                                        }
                                        _ => return Err(perr(cpos, "severity needs a value")),
                                    }
                                    expect(&toks, &mut pos, &Tok::RParen)?;
                                }
                                "disallow" => {
                                    rule.disallow = true;
                                    expect(&toks, &mut pos, &Tok::RParen)?;
                                }
                                other => {
                                    return Err(perr(
                                        cpos,
                                        format!("unknown rule clause '{other}'"),
                                    ));
                                }
                            }
                        }
                        _ => return Err(perr(src.len(), "unexpected end in rule")),
                    }
                }
                rules.push(rule);
            }
            other => return Err(perr(hpos, format!("unknown top-level form '{other}'"))),
        }
    }
    Ok(DruFile { version, rules })
}

// ─── Condition expression parser (recursive descent) ───────────────

#[derive(Debug, Clone, PartialEq)]
enum CTok {
    Ident(String),
    Str(String),
    Num(f64),
    And,
    Or,
    Not,
    LParen,
    RParen,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

fn lex_condition(src: &str) -> Result<Vec<(CTok, usize)>, DruError> {
    let bytes = src.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    let cerr = |pos: usize, msg: &str| DruError::Condition {
        pos,
        msg: msg.to_string(),
    };
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            _ if c.is_whitespace() => i += 1,
            '(' => {
                toks.push((CTok::LParen, i));
                i += 1;
            }
            ')' => {
                toks.push((CTok::RParen, i));
                i += 1;
            }
            '&' => {
                if src[i..].starts_with("&&") {
                    toks.push((CTok::And, i));
                    i += 2;
                } else {
                    return Err(cerr(i, "expected &&"));
                }
            }
            '|' => {
                if src[i..].starts_with("||") {
                    toks.push((CTok::Or, i));
                    i += 2;
                } else {
                    return Err(cerr(i, "expected ||"));
                }
            }
            '!' => {
                if src[i..].starts_with("!=") {
                    toks.push((CTok::Ne, i));
                    i += 2;
                } else {
                    toks.push((CTok::Not, i));
                    i += 1;
                }
            }
            '=' => {
                if src[i..].starts_with("==") {
                    toks.push((CTok::Eq, i));
                    i += 2;
                } else {
                    return Err(cerr(i, "expected =="));
                }
            }
            '<' => {
                if src[i..].starts_with("<=") {
                    toks.push((CTok::Le, i));
                    i += 2;
                } else {
                    toks.push((CTok::Lt, i));
                    i += 1;
                }
            }
            '>' => {
                if src[i..].starts_with(">=") {
                    toks.push((CTok::Ge, i));
                    i += 2;
                } else {
                    toks.push((CTok::Gt, i));
                    i += 1;
                }
            }
            '\'' | '\"' => {
                let quote = c;
                let start = i;
                i += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch == '\\' && i + 1 < bytes.len() {
                        s.push(bytes[i + 1] as char);
                        i += 2;
                    } else if ch == quote {
                        closed = true;
                        i += 1;
                        break;
                    } else {
                        s.push(ch);
                        i += 1;
                    }
                }
                if !closed {
                    return Err(cerr(start, "unterminated string"));
                }
                toks.push((CTok::Str(s), start));
            }
            _ if c.is_ascii_digit() || c == '.' || c == '-' => {
                let start = i;
                // Number with optional unit suffix (mm/mil/um).
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_digit()
                        || ch == '.'
                        || ch == '-'
                        || ch == 'e'
                        || ch == 'E'
                        || ch == '+'
                    {
                        i += 1;
                    } else {
                        break;
                    }
                }
                let num_end = i;
                let mut unit_scale = 1.0f64; // bare = mm (KiCad condition lengths are mm)
                for (suffix, scale) in [("mm", 1.0), ("mil", 0.0254), ("um", 0.001)] {
                    if src[i..].starts_with(suffix) {
                        unit_scale = scale;
                        i += suffix.len();
                        break;
                    }
                }
                let text = &src[start..num_end];
                match text.parse::<f64>() {
                    Ok(v) => toks.push((CTok::Num(v * unit_scale), start)),
                    Err(_) => return Err(cerr(start, "invalid number")),
                }
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                toks.push((CTok::Ident(src[start..i].to_string()), start));
            }
            _ => return Err(cerr(i, &format!("unexpected character '{c}'"))),
        }
    }
    Ok(toks)
}

/// Parse a KiCad condition expression (`A.hasNetclass('P*') && A.Layer == 'F.Cu'`).
/// Total function: malformed input is an `Err`, never a panic.
pub fn parse_condition(src: &str) -> Result<DruExpr, DruError> {
    let toks = lex_condition(src)?;
    let mut pos = 0usize;
    let expr = parse_or(&toks, &mut pos, src.len())?;
    if pos != toks.len() {
        let p = toks.get(pos).map(|t| t.1).unwrap_or(src.len());
        return Err(DruError::Condition {
            pos: p,
            msg: "trailing tokens after expression".to_string(),
        });
    }
    Ok(expr)
}

fn parse_or(toks: &[(CTok, usize)], pos: &mut usize, eof: usize) -> Result<DruExpr, DruError> {
    let mut lhs = parse_and(toks, pos, eof)?;
    while matches!(toks.get(*pos), Some((CTok::Or, _))) {
        *pos += 1;
        let rhs = parse_and(toks, pos, eof)?;
        lhs = DruExpr::Or(Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_and(toks: &[(CTok, usize)], pos: &mut usize, eof: usize) -> Result<DruExpr, DruError> {
    let mut lhs = parse_unary(toks, pos, eof)?;
    while matches!(toks.get(*pos), Some((CTok::And, _))) {
        *pos += 1;
        let rhs = parse_unary(toks, pos, eof)?;
        lhs = DruExpr::And(Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_unary(toks: &[(CTok, usize)], pos: &mut usize, eof: usize) -> Result<DruExpr, DruError> {
    match toks.get(*pos) {
        Some((CTok::Not, _)) => {
            *pos += 1;
            Ok(DruExpr::Not(Box::new(parse_unary(toks, pos, eof)?)))
        }
        Some((CTok::LParen, _)) => {
            *pos += 1;
            let inner = parse_or(toks, pos, eof)?;
            match toks.get(*pos) {
                Some((CTok::RParen, _)) => {
                    *pos += 1;
                    Ok(inner)
                }
                _ => Err(DruError::Condition {
                    pos: toks.get(*pos).map(|t| t.1).unwrap_or(eof),
                    msg: "expected )".to_string(),
                }),
            }
        }
        _ => parse_atom(toks, pos, eof),
    }
}

fn parse_atom(toks: &[(CTok, usize)], pos: &mut usize, eof: usize) -> Result<DruExpr, DruError> {
    let (tok, tpos) = toks.get(*pos).cloned().ok_or_else(|| DruError::Condition {
        pos: eof,
        msg: "unexpected end of expression".to_string(),
    })?;
    *pos += 1;
    match tok {
        CTok::Ident(name) if name == "true" => Ok(DruExpr::Bool(true)),
        CTok::Ident(name) if name == "false" => Ok(DruExpr::Bool(false)),
        CTok::Ident(name) => {
            // Side-prefixed reference: A.Field / B.Field, possibly a call.
            let (side, field) = match (name.strip_prefix("A."), name.strip_prefix("B.")) {
                (Some(f), _) => (DruSide::A, f.to_string()),
                (_, Some(f)) => (DruSide::B, f.to_string()),
                _ => {
                    return Err(DruError::Condition {
                        pos: tpos,
                        msg: format!("expected A./B. reference, got '{name}'"),
                    });
                }
            };
            // Function call: A.hasNetclass('...') — lexer keeps the
            // dotted name whole, '(' follows.
            if matches!(toks.get(*pos), Some((CTok::LParen, _))) {
                *pos += 1;
                let arg = match toks.get(*pos) {
                    Some((CTok::Str(s), _)) => {
                        *pos += 1;
                        s.clone()
                    }
                    _ => {
                        return Err(DruError::Condition {
                            pos: tpos,
                            msg: "function argument must be a string".to_string(),
                        });
                    }
                };
                match toks.get(*pos) {
                    Some((CTok::RParen, _)) => *pos += 1,
                    _ => {
                        return Err(DruError::Condition {
                            pos: tpos,
                            msg: "expected ) after function argument".to_string(),
                        });
                    }
                }
                let func = match field.as_str() {
                    "hasNetclass" => DruFunc::HasNetclass,
                    "hasExactNetclass" => DruFunc::HasExactNetclass,
                    "inDiffPair" => DruFunc::InDiffPair,
                    other => {
                        return Err(DruError::Condition {
                            pos: tpos,
                            msg: format!("unknown condition function '{other}'"),
                        });
                    }
                };
                return Ok(DruExpr::Func {
                    item: side,
                    func,
                    arg,
                });
            }
            // Comparison: FieldRef op Literal.
            let (op_tok, opos) = toks.get(*pos).cloned().ok_or_else(|| DruError::Condition {
                pos: eof,
                msg: "expected comparison operator".to_string(),
            })?;
            let op = match op_tok {
                CTok::Eq => DruCmpOp::Eq,
                CTok::Ne => DruCmpOp::Ne,
                CTok::Lt => DruCmpOp::Lt,
                CTok::Le => DruCmpOp::Le,
                CTok::Gt => DruCmpOp::Gt,
                CTok::Ge => DruCmpOp::Ge,
                _ => {
                    return Err(DruError::Condition {
                        pos: opos,
                        msg: "expected comparison operator".to_string(),
                    });
                }
            };
            *pos += 1;
            let literal = match toks.get(*pos) {
                Some((CTok::Str(s), _)) => {
                    *pos += 1;
                    DruLiteral::Str(s.clone())
                }
                Some((CTok::Num(v), _)) => {
                    *pos += 1;
                    DruLiteral::Mm(*v)
                }
                Some((CTok::Ident(w), _)) if w == "true" || w == "false" => {
                    *pos += 1;
                    DruLiteral::Bool(w == "true")
                }
                _ => {
                    return Err(DruError::Condition {
                        pos: tpos,
                        msg: "expected literal after operator".to_string(),
                    });
                }
            };
            Ok(DruExpr::Cmp {
                field: DruFieldRef { side, field },
                op,
                literal,
            })
        }
        _ => Err(DruError::Condition {
            pos: tpos,
            msg: "expected operand".to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(netclass: &str, layer: &str) -> DruItem {
        DruItem {
            item_type: "track".to_string(),
            net: "USB_P".to_string(),
            netclasses: vec![netclass.to_string()],
            layer: layer.to_string(),
            reference: "U1".to_string(),
            x_mm: 12.5,
            y_mm: 3.0,
            in_diff_pair: true,
            via_type: String::new(),
        }
    }

    const SAMPLE: &str = "(version 1)\n\
        (rule \"Power clearance\" (constraint clearance (min 0.5mm)) (condition \"A.hasNetclass('Power*')\") (severity error))\n\
        (rule \"F.Cu tracks\" (constraint track_width (min 0.2mm) (max 2mm)) (condition \"A.Layer == 'F.Cu' && A.Type == 'track'\") (severity warning))\n\
        (rule \"Ban B.Cu power\" (disallow) (condition \"B.Netclass == 'Power*'\"))\n";

    #[test]
    fn parses_kicad_dru_golden_sample() {
        let file = DruFile::parse(SAMPLE).expect("golden sample parses");
        assert_eq!(file.version, 1);
        assert_eq!(file.rules.len(), 3);
        assert_eq!(file.rules[0].name, "Power clearance");
        assert_eq!(file.rules[0].constraints[0].kind, "clearance");
        assert_eq!(file.rules[0].constraints[0].min_um, Some(500));
        assert_eq!(file.rules[0].severity, DruSeverity::Error);
        assert_eq!(file.rules[1].constraints[0].max_um, Some(2000));
        assert_eq!(file.rules[1].severity, DruSeverity::Warning);
        assert!(file.rules[2].disallow);
    }

    #[test]
    fn condition_netclass_glob_and_layer() {
        let file = DruFile::parse(SAMPLE).unwrap();
        let power_fc = item("Power", "F.Cu");
        let signal_bc = item("Signal", "B.Cu");
        assert!(file.rules[0].applies(&power_fc, None));
        assert!(!file.rules[0].applies(&signal_bc, None));
        assert!(file.rules[1].applies(&power_fc, None));
        assert!(!file.rules[1].applies(&signal_bc, None));
        // B-side reference in the disallow rule.
        assert!(file.rules[2].applies(&signal_bc, Some(&power_fc)));
        assert!(!file.rules[2].applies(&signal_bc, Some(&signal_bc)));
    }

    #[test]
    fn violates_checks_min_max_and_disallow() {
        let file = DruFile::parse(SAMPLE).unwrap();
        let rule = &file.rules[1]; // track_width 0.2..2mm on F.Cu tracks
        let fc = item("Signal", "F.Cu");
        assert!(
            rule.violates("track_width", 150, &fc, None).is_some(),
            "below min"
        );
        assert!(
            rule.violates("track_width", 500, &fc, None).is_none(),
            "in range"
        );
        assert!(
            rule.violates("track_width", 2500, &fc, None).is_some(),
            "above max"
        );
        let bc = item("Signal", "B.Cu");
        assert!(
            rule.violates("track_width", 150, &bc, None).is_none(),
            "condition false"
        );
        let power = item("Power", "F.Cu");
        assert!(
            file.rules[2]
                .violates("anything", 0, &bc, Some(&power))
                .is_some()
        );
    }

    #[test]
    fn condition_functions_and_numeric_fields() {
        let expr = parse_condition(
            "A.hasExactNetclass('Power') && A.inDiffPair('*') && A.x >= 10mm && !(A.Layer == 'B.Cu')",
        )
        .unwrap();
        let power = item("Power", "F.Cu");
        assert!(eval_expr(&expr, &power, None));
        let mut moved = item("Power", "F.Cu");
        moved.x_mm = 5.0;
        assert!(!eval_expr(&expr, &moved, None));
    }

    #[test]
    fn toml_roundtrip_preserves_rules() {
        let file = DruFile::parse(SAMPLE).unwrap();
        let toml = file.to_toml().unwrap();
        let back = DruFile::from_toml(&toml).unwrap();
        assert_eq!(back, file);
    }

    #[test]
    fn glob_matching() {
        assert!(glob_match("Power*", "Power"));
        assert!(glob_match("Power*", "Power_USB"));
        assert!(!glob_match("Power*", "Signal"));
        assert!(glob_match("USB_?", "USB_P"));
        assert!(!glob_match("USB_?", "USB_PP"));
        assert!(glob_match("*", "anything"));
    }

    #[test]
    fn malformed_inputs_error_not_panic() {
        for bad in [
            "(",
            "(version",
            "(rule \"x\"",
            "(rule x (condition \"true\"))",
            "(rule \"x\" (constraint clearance (min zz)) (condition \"true\"))",
            "(rule \"x\" (condition \"A.Foo ==\"))",
            "(rule \"x\" (condition \"A.Layer === 'F.Cu'\"))",
            "(rule \"x\" (unknownclause))",
            "(frobnicate 1)",
            "(rule \"x\" (condition \"A.Layer == 'F.Cu\"))",
        ] {
            let result = DruFile::parse(bad);
            assert!(
                result.is_err(),
                "input {bad:?} must be rejected, got {result:?}"
            );
        }
        // Empty file is valid-but-empty in KiCad terms (no forms).
        assert_eq!(DruFile::parse("").unwrap().rules.len(), 0);
    }

    #[test]
    fn length_units() {
        assert_eq!(parse_length_um("0.5mm").unwrap(), 500);
        assert_eq!(parse_length_um("20mil").unwrap(), 508);
        assert_eq!(parse_length_um("250um").unwrap(), 250);
        assert_eq!(parse_length_um("2").unwrap(), 2000);
    }
}
