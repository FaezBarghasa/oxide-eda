//! Query Filter DSL parser and AST evaluator.
//!
//! Enables instantaneous filtering and selection of dense PCB primitives using
//! natural engineering filter queries, e.g.:
//! `IsTrack AND Net = 'DDR4*' AND Layer = 'Top' AND Width >= 0.2`

use serde::{Deserialize, Serialize};

/// Target object primitive type in query predicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryTargetType {
    Track,
    Via,
    Pad,
    Footprint,
    Zone,
    Text,
}

/// Comparison operator for numeric and string fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComparisonOp {
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Like, // Wildcard pattern match e.g. "DDR4_*"
}

/// Single query filter predicate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum QueryPredicate {
    IsType(QueryTargetType),
    StringField {
        field: String,
        op: ComparisonOp,
        value: String,
    },
    NumericField {
        field: String,
        op: ComparisonOp,
        value: f64,
    },
    /// Membership (Altium RunQuery `In`): `Net In ('GND', 'VCC*')` —
    /// values may be globs (`*` prefix/suffix wildcard, like Like).
    StringFieldIn {
        field: String,
        values: Vec<String>,
    },
    And(Box<QueryPredicate>, Box<QueryPredicate>),
    Or(Box<QueryPredicate>, Box<QueryPredicate>),
    Not(Box<QueryPredicate>),
}

/// Query context describing an arbitrary PCB primitive being evaluated.
#[derive(Debug, Clone, Default)]
pub struct PrimitiveEvaluationContext<'a> {
    pub object_type: Option<QueryTargetType>,
    pub net_name: Option<&'a str>,
    pub layer_name: Option<&'a str>,
    pub reference: Option<&'a str>,
    pub value: Option<&'a str>,
    pub footprint_id: Option<&'a str>,
    pub width_mm: Option<f64>,
    pub drill_mm: Option<f64>,
    pub diameter_mm: Option<f64>,
    pub is_locked: bool,
}

impl QueryPredicate {
    /// Evaluate this predicate against a primitive context.
    pub fn evaluate(&self, ctx: &PrimitiveEvaluationContext) -> bool {
        match self {
            Self::IsType(target) => ctx.object_type.as_ref() == Some(target),
            Self::StringField { field, op, value } => {
                let actual = match field.to_ascii_lowercase().as_str() {
                    "net" | "net_name" => ctx.net_name,
                    "layer" | "layer_name" => ctx.layer_name,
                    "ref" | "refdes" | "reference" => ctx.reference,
                    "val" | "value" => ctx.value,
                    "footprint" | "footprint_id" => ctx.footprint_id,
                    _ => None,
                };

                match (actual, op) {
                    // `=` with a `*` in the literal is a glob (the
                    // documented `Net = 'DDR4*'` RunQuery shape);
                    // without one it stays exact.
                    (Some(act), ComparisonOp::Equal) if value.contains('*') => {
                        let pat = value.to_ascii_lowercase();
                        let target = act.to_ascii_lowercase();
                        if let Some(prefix) = pat.strip_suffix('*') {
                            target.starts_with(prefix)
                        } else if let Some(suffix) = pat.strip_prefix('*') {
                            target.ends_with(suffix)
                        } else {
                            target == pat
                        }
                    }
                    (Some(act), ComparisonOp::Equal) => act.eq_ignore_ascii_case(value),
                    (Some(act), ComparisonOp::NotEqual) => !act.eq_ignore_ascii_case(value),
                    (Some(act), ComparisonOp::Like) => {
                        let pat = value.to_ascii_lowercase();
                        let target = act.to_ascii_lowercase();
                        if let Some(prefix) = pat.strip_suffix('*') {
                            target.starts_with(prefix)
                        } else if let Some(suffix) = pat.strip_prefix('*') {
                            target.ends_with(suffix)
                        } else {
                            target.contains(&pat)
                        }
                    }
                    _ => false,
                }
            }
            Self::NumericField { field, op, value } => {
                let actual = match field.to_ascii_lowercase().as_str() {
                    "width" | "w" => ctx.width_mm,
                    "drill" | "hole" => ctx.drill_mm,
                    "diameter" | "diam" | "pad_size" => ctx.diameter_mm,
                    _ => None,
                };

                match (actual, op) {
                    (Some(act), ComparisonOp::Equal) => (act - value).abs() < 1e-4,
                    (Some(act), ComparisonOp::NotEqual) => (act - value).abs() >= 1e-4,
                    (Some(act), ComparisonOp::GreaterThan) => act > *value,
                    (Some(act), ComparisonOp::GreaterThanOrEqual) => act >= *value - 1e-4,
                    (Some(act), ComparisonOp::LessThan) => act < *value,
                    (Some(act), ComparisonOp::LessThanOrEqual) => act <= *value + 1e-4,
                    _ => false,
                }
            }
            Self::StringFieldIn { field, values } => {
                let actual = match field.to_ascii_lowercase().as_str() {
                    "net" | "net_name" => ctx.net_name,
                    "layer" | "layer_name" => ctx.layer_name,
                    "ref" | "refdes" | "reference" => ctx.reference,
                    "val" | "value" => ctx.value,
                    "footprint" | "footprint_id" => ctx.footprint_id,
                    _ => None,
                };
                match actual {
                    Some(act) => values.iter().any(|v| {
                        let v = v.to_ascii_lowercase();
                        let t = act.to_ascii_lowercase();
                        if let Some(prefix) = v.strip_suffix('*') {
                            t.starts_with(prefix)
                        } else if let Some(suffix) = v.strip_prefix('*') {
                            t.ends_with(suffix)
                        } else {
                            t == v
                        }
                    }),
                    None => false,
                }
            }
            Self::And(left, right) => left.evaluate(ctx) && right.evaluate(ctx),
            Self::Or(left, right) => left.evaluate(ctx) || right.evaluate(ctx),
            Self::Not(inner) => !inner.evaluate(ctx),
        }
    }
}

/// Helper parser for building simple AST expressions from tokens.
pub struct QueryParser;

impl QueryParser {
    /// Convenience helper to create a simple `IsTrack AND Net = '<name>'` query.
    pub fn track_with_net(net: impl Into<String>) -> QueryPredicate {
        QueryPredicate::And(
            Box::new(QueryPredicate::IsType(QueryTargetType::Track)),
            Box::new(QueryPredicate::StringField {
                field: "net".to_string(),
                op: ComparisonOp::Equal,
                value: net.into(),
            }),
        )
    }

    /// Parse an Altium `RunQuery`-style filter expression (D6):
    /// `IsTrack AND Net = 'DDR4*' AND Layer = 'Top' AND Width >= 0.2`.
    ///
    /// Grammar: `OR` lowest, then `AND`/`&&`, then `NOT`/`!`, then
    /// atoms — `IsTrack|IsVia|IsPad|IsFootprint|IsZone|IsText`,
    /// `Field op 'value'`, `Field op number`, `Field IN ('a', 'b')`,
    /// parentheses. Keywords are case-insensitive. Total: malformed
    /// input yields `Err`, never a panic.
    pub fn parse(src: &str) -> Result<QueryPredicate, String> {
        let toks = lex_query(src)?;
        let mut pos = 0usize;
        let expr = parse_query_or(&toks, &mut pos)?;
        if pos != toks.len() {
            return Err(format!("trailing tokens at {}", pos));
        }
        Ok(expr)
    }

    /// Convenience helper to create a wildcard `Net LIKE '<pattern>'` query.
    pub fn net_like(pattern: impl Into<String>) -> QueryPredicate {
        QueryPredicate::StringField {
            field: "net".to_string(),
            op: ComparisonOp::Like,
            value: pattern.into(),
        }
    }
}

// ─── RunQuery lexer + recursive-descent parser (D6) ────────────────

#[derive(Debug, Clone, PartialEq)]
enum QTok {
    Ident(String),
    Str(String),
    Num(f64),
    And,
    Or,
    Not,
    LParen,
    RParen,
    Comma,
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

fn lex_query(src: &str) -> Result<Vec<QTok>, String> {
    let bytes = src.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            _ if c.is_whitespace() => i += 1,
            '(' => {
                toks.push(QTok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(QTok::RParen);
                i += 1;
            }
            ',' => {
                toks.push(QTok::Comma);
                i += 1;
            }
            '&' => {
                if src[i..].starts_with("&&") {
                    toks.push(QTok::And);
                    i += 2;
                } else {
                    return Err(format!("expected && at byte {i}"));
                }
            }
            '|' => {
                if src[i..].starts_with("||") {
                    toks.push(QTok::Or);
                    i += 2;
                } else {
                    return Err(format!("expected || at byte {i}"));
                }
            }
            '!' => {
                if src[i..].starts_with("!=") {
                    toks.push(QTok::Ne);
                    i += 2;
                } else {
                    toks.push(QTok::Not);
                    i += 1;
                }
            }
            '=' => {
                toks.push(QTok::Eq);
                i += 1;
            }
            '<' => {
                if src[i..].starts_with("<=") {
                    toks.push(QTok::Le);
                    i += 2;
                } else {
                    toks.push(QTok::Lt);
                    i += 1;
                }
            }
            '>' => {
                if src[i..].starts_with(">=") {
                    toks.push(QTok::Ge);
                    i += 2;
                } else {
                    toks.push(QTok::Gt);
                    i += 1;
                }
            }
            '\'' | '"' => {
                let quote = c;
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
                    return Err("unterminated string".to_string());
                }
                toks.push(QTok::Str(s));
            }
            _ if c.is_ascii_digit() || c == '.' => {
                let start = i;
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
                let v: f64 = src[start..i]
                    .parse()
                    .map_err(|_| format!("invalid number at byte {start}"))?;
                toks.push(QTok::Num(v));
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < bytes.len() {
                    let ch = bytes[i] as char;
                    if ch.is_ascii_alphanumeric() || ch == '_' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                toks.push(QTok::Ident(src[start..i].to_string()));
            }
            _ => return Err(format!("unexpected character '{c}' at byte {i}")),
        }
    }
    Ok(toks)
}

fn parse_query_or(toks: &[QTok], pos: &mut usize) -> Result<QueryPredicate, String> {
    let mut lhs = parse_query_and(toks, pos)?;
    loop {
        match toks.get(*pos) {
            Some(QTok::Or) => {
                *pos += 1;
                let rhs = parse_query_and(toks, pos)?;
                lhs = QueryPredicate::Or(Box::new(lhs), Box::new(rhs));
            }
            Some(QTok::Ident(w)) if w.eq_ignore_ascii_case("or") => {
                *pos += 1;
                let rhs = parse_query_and(toks, pos)?;
                lhs = QueryPredicate::Or(Box::new(lhs), Box::new(rhs));
            }
            _ => break,
        }
    }
    Ok(lhs)
}

fn parse_query_and(toks: &[QTok], pos: &mut usize) -> Result<QueryPredicate, String> {
    let mut lhs = parse_query_unary(toks, pos)?;
    loop {
        match toks.get(*pos) {
            Some(QTok::And) => {
                *pos += 1;
                let rhs = parse_query_unary(toks, pos)?;
                lhs = QueryPredicate::And(Box::new(lhs), Box::new(rhs));
            }
            Some(QTok::Ident(w)) if w.eq_ignore_ascii_case("and") => {
                *pos += 1;
                let rhs = parse_query_unary(toks, pos)?;
                lhs = QueryPredicate::And(Box::new(lhs), Box::new(rhs));
            }
            _ => break,
        }
    }
    Ok(lhs)
}

fn parse_query_unary(toks: &[QTok], pos: &mut usize) -> Result<QueryPredicate, String> {
    match toks.get(*pos) {
        Some(QTok::Not) => {
            *pos += 1;
            Ok(QueryPredicate::Not(Box::new(parse_query_unary(toks, pos)?)))
        }
        Some(QTok::Ident(w)) if w.eq_ignore_ascii_case("not") => {
            *pos += 1;
            Ok(QueryPredicate::Not(Box::new(parse_query_unary(toks, pos)?)))
        }
        Some(QTok::LParen) => {
            *pos += 1;
            let inner = parse_query_or(toks, pos)?;
            match toks.get(*pos) {
                Some(QTok::RParen) => {
                    *pos += 1;
                    Ok(inner)
                }
                _ => Err("expected )".to_string()),
            }
        }
        _ => parse_query_atom(toks, pos),
    }
}

fn parse_query_atom(toks: &[QTok], pos: &mut usize) -> Result<QueryPredicate, String> {
    let tok = toks
        .get(*pos)
        .cloned()
        .ok_or_else(|| "unexpected end of query".to_string())?;
    *pos += 1;
    let QTok::Ident(word) = tok else {
        return Err("expected Is*/field name".to_string());
    };
    // Type atoms: IsTrack, IsVia, ...
    if let Some(rest) = word.strip_prefix("Is").or_else(|| word.strip_prefix("is")) {
        let target = match rest.to_ascii_lowercase().as_str() {
            "track" => Some(QueryTargetType::Track),
            "via" => Some(QueryTargetType::Via),
            "pad" => Some(QueryTargetType::Pad),
            "footprint" => Some(QueryTargetType::Footprint),
            "zone" => Some(QueryTargetType::Zone),
            "text" => Some(QueryTargetType::Text),
            _ => None,
        };
        if let Some(t) = target {
            return Ok(QueryPredicate::IsType(t));
        }
    }
    // Field comparisons / IN.
    let field = word;
    match toks.get(*pos) {
        Some(QTok::Ident(w)) if w.eq_ignore_ascii_case("in") => {
            *pos += 1;
            if !matches!(toks.get(*pos), Some(QTok::LParen)) {
                return Err("expected ( after IN".to_string());
            }
            *pos += 1;
            let mut values = Vec::new();
            loop {
                match toks.get(*pos) {
                    Some(QTok::Str(s)) => {
                        values.push(s.clone());
                        *pos += 1;
                    }
                    _ => return Err("expected string in IN list".to_string()),
                }
                match toks.get(*pos) {
                    Some(QTok::Comma) => *pos += 1,
                    Some(QTok::RParen) => {
                        *pos += 1;
                        break;
                    }
                    _ => return Err("expected , or ) in IN list".to_string()),
                }
            }
            Ok(QueryPredicate::StringFieldIn { field, values })
        }
        Some(QTok::Ident(w)) if w.eq_ignore_ascii_case("like") => {
            *pos += 1;
            match toks.get(*pos) {
                Some(QTok::Str(s)) => {
                    *pos += 1;
                    Ok(QueryPredicate::StringField {
                        field,
                        op: ComparisonOp::Like,
                        value: s.clone(),
                    })
                }
                _ => Err("LIKE needs a string pattern".to_string()),
            }
        }
        _ => {
            let op = match toks.get(*pos) {
                Some(QTok::Eq) => ComparisonOp::Equal,
                Some(QTok::Ne) => ComparisonOp::NotEqual,
                Some(QTok::Gt) => ComparisonOp::GreaterThan,
                Some(QTok::Ge) => ComparisonOp::GreaterThanOrEqual,
                Some(QTok::Lt) => ComparisonOp::LessThan,
                Some(QTok::Le) => ComparisonOp::LessThanOrEqual,
                _ => return Err(format!("expected operator after field '{field}'")),
            };
            *pos += 1;
            match toks.get(*pos) {
                Some(QTok::Str(s)) => {
                    *pos += 1;
                    Ok(QueryPredicate::StringField {
                        field,
                        op,
                        value: s.clone(),
                    })
                }
                Some(QTok::Num(v)) => {
                    *pos += 1;
                    Ok(QueryPredicate::NumericField {
                        field,
                        op,
                        value: *v,
                    })
                }
                _ => Err("expected value after operator".to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_predicate_evaluation() {
        let ctx = PrimitiveEvaluationContext {
            object_type: Some(QueryTargetType::Track),
            net_name: Some("DDR4_CLK_P"),
            layer_name: Some("Top"),
            width_mm: Some(0.25),
            ..Default::default()
        };

        // Query: IsTrack AND Net LIKE 'DDR4_*' AND Width >= 0.2
        let q = QueryPredicate::And(
            Box::new(QueryPredicate::IsType(QueryTargetType::Track)),
            Box::new(QueryPredicate::And(
                Box::new(QueryParser::net_like("DDR4_*")),
                Box::new(QueryPredicate::NumericField {
                    field: "width".to_string(),
                    op: ComparisonOp::GreaterThanOrEqual,
                    value: 0.20,
                }),
            )),
        );

        assert!(q.evaluate(&ctx));

        // Negative test: Layer = 'Bottom'
        let q_wrong_layer = QueryPredicate::StringField {
            field: "layer".to_string(),
            op: ComparisonOp::Equal,
            value: "Bottom".to_string(),
        };
        assert!(!q_wrong_layer.evaluate(&ctx));
    }
}
