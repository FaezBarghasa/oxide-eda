//! Clean-room compiled query bytecode VM for DRC rule scoping and filtering.
//!
//! Parses a compact expression language into flat [`QueryOp`] bytecode so the
//! DRC hot loop never interprets strings. Supports object-type predicates
//! (`IsPad`, `IsVia`, `IsTrack`, `IsArc`, `IsKeepout`, `IsDiffPair`,
//! `IsDesignator`), membership checks (`InNet(id)`, `InNetClass(id)`,
//! `InRoom(id)`, `OnTopLayer`, `OnBottomLayer`), numeric comparisons
//! (`HoleSize`, `Width`, `Rotation` with `<`, `<=`, `>`, `>=`, `=`), and
//! boolean logic (`AND`, `OR`, `NOT`, parentheses).

/// Primitive kind queried by the VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryKind {
    Track,
    Arc,
    Pad,
    Via,
    Keepout,
    DiffPair,
    Designator,
}

/// Lightweight read-only view of a board primitive for query evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryTarget {
    pub kind: QueryKind,
    pub net_id: u32,
    pub net_class_id: u16,
    pub room_id: u16,
    pub is_top_layer: bool,
    pub is_bottom_layer: bool,
    pub hole_size_nm: i64,
    pub width_nm: i64,
    pub rotation_mdeg: i64,
}

/// Comparison operator for numeric predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
}

impl CmpOp {
    fn eval(self, lhs: i64, rhs: i64) -> bool {
        match self {
            Self::Lt => lhs < rhs,
            Self::Le => lhs <= rhs,
            Self::Gt => lhs > rhs,
            Self::Ge => lhs >= rhs,
            Self::Eq => lhs == rhs,
        }
    }
}

/// Numeric field selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumField {
    HoleSizeNm,
    WidthNm,
    RotationMdeg,
}

/// Flat stack-machine bytecode instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryOp {
    PushTrue,
    IsKind(QueryKind),
    InNet(u32),
    InNetClass(u16),
    InRoom(u16),
    OnTopLayer,
    OnBottomLayer,
    Cmp(NumField, CmpOp, i64),
    Not,
    And,
    Or,
}

/// Compiled query program evaluated with zero heap allocations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledQuery {
    ops: Vec<QueryOp>,
}

impl CompiledQuery {
    /// Returns a query that always matches.
    pub fn all() -> Self {
        Self {
            ops: vec![QueryOp::PushTrue],
        }
    }

    /// Evaluates the compiled bytecode against `target` without allocating.
    pub fn eval(&self, target: &QueryTarget) -> bool {
        let mut stack = [false; 64];
        let mut sp = 0usize;
        for &op in &self.ops {
            match op {
                QueryOp::PushTrue => push(&mut stack, &mut sp, true),
                QueryOp::IsKind(k) => push(&mut stack, &mut sp, target.kind == k),
                QueryOp::InNet(id) => push(&mut stack, &mut sp, target.net_id == id),
                QueryOp::InNetClass(id) => push(&mut stack, &mut sp, target.net_class_id == id),
                QueryOp::InRoom(id) => push(&mut stack, &mut sp, target.room_id == id),
                QueryOp::OnTopLayer => push(&mut stack, &mut sp, target.is_top_layer),
                QueryOp::OnBottomLayer => push(&mut stack, &mut sp, target.is_bottom_layer),
                QueryOp::Cmp(field, cmp, rhs) => {
                    let lhs = match field {
                        NumField::HoleSizeNm => target.hole_size_nm,
                        NumField::WidthNm => target.width_nm,
                        NumField::RotationMdeg => target.rotation_mdeg,
                    };
                    push(&mut stack, &mut sp, cmp.eval(lhs, rhs));
                }
                QueryOp::Not => {
                    if sp > 0 {
                        stack[sp - 1] = !stack[sp - 1];
                    }
                }
                QueryOp::And => {
                    if sp >= 2 {
                        let b = stack[sp - 1];
                        let a = stack[sp - 2];
                        sp -= 1;
                        stack[sp - 1] = a && b;
                    }
                }
                QueryOp::Or => {
                    if sp >= 2 {
                        let b = stack[sp - 1];
                        let a = stack[sp - 2];
                        sp -= 1;
                        stack[sp - 1] = a || b;
                    }
                }
            }
        }
        sp > 0 && stack[sp - 1]
    }
}

#[inline]
fn push(stack: &mut [bool; 64], sp: &mut usize, v: bool) {
    if *sp < stack.len() {
        stack[*sp] = v;
        *sp += 1;
    }
}

/// Compiles a query expression into bytecode.
pub fn compile_query(src: &str) -> Result<CompiledQuery, String> {
    let tokens = tokenize(src)?;
    if tokens.is_empty() {
        return Ok(CompiledQuery::all());
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        ops: Vec::new(),
    };
    parser.parse_or()?;
    if parser.pos != parser.tokens.len() {
        return Err(format!("unexpected token at index {}", parser.pos));
    }
    Ok(CompiledQuery { ops: parser.ops })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok<'a> {
    Ident(&'a str),
    Int(i64),
    LParen,
    RParen,
    Cmp(CmpOp),
}

fn tokenize(src: &str) -> Result<Vec<Tok<'_>>, String> {
    let bytes = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'\r' => i += 1,
            b'(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            b')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            b'<' if i + 1 < bytes.len() && bytes[i + 1] == b'=' => {
                out.push(Tok::Cmp(CmpOp::Le));
                i += 2;
            }
            b'>' if i + 1 < bytes.len() && bytes[i + 1] == b'=' => {
                out.push(Tok::Cmp(CmpOp::Ge));
                i += 2;
            }
            b'<' => {
                out.push(Tok::Cmp(CmpOp::Lt));
                i += 1;
            }
            b'>' => {
                out.push(Tok::Cmp(CmpOp::Gt));
                i += 1;
            }
            b'=' => {
                out.push(Tok::Cmp(CmpOp::Eq));
                i += 1;
            }
            b'0'..=b'9' | b'-' => {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let n = src[start..i]
                    .parse::<i64>()
                    .map_err(|_| format!("invalid integer '{}'", &src[start..i]))?;
                out.push(Tok::Int(n));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                out.push(Tok::Ident(&src[start..i]));
            }
            ch => return Err(format!("unexpected character '{}'", ch as char)),
        }
    }
    Ok(out)
}

struct Parser<'a, 'b> {
    tokens: &'b [Tok<'a>],
    pos: usize,
    ops: Vec<QueryOp>,
}

impl<'a, 'b> Parser<'a, 'b> {
    fn peek(&self) -> Option<&Tok<'a>> {
        self.tokens.get(self.pos)
    }

    fn parse_or(&mut self) -> Result<(), String> {
        self.parse_and()?;
        while matches!(self.peek(), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("OR")) {
            self.pos += 1;
            self.parse_and()?;
            self.ops.push(QueryOp::Or);
        }
        Ok(())
    }

    fn parse_and(&mut self) -> Result<(), String> {
        self.parse_not()?;
        while matches!(self.peek(), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("AND")) {
            self.pos += 1;
            self.parse_not()?;
            self.ops.push(QueryOp::And);
        }
        Ok(())
    }

    fn parse_not(&mut self) -> Result<(), String> {
        if matches!(self.peek(), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("NOT")) {
            self.pos += 1;
            self.parse_not()?;
            self.ops.push(QueryOp::Not);
            return Ok(());
        }
        self.parse_primary()
    }

    fn parse_arg_int(&mut self) -> Result<i64, String> {
        if !matches!(self.peek(), Some(Tok::LParen)) {
            return Err("expected '('".into());
        }
        self.pos += 1;
        let val = match self.peek() {
            Some(Tok::Int(n)) => *n,
            _ => return Err("expected integer argument".into()),
        };
        self.pos += 1;
        if !matches!(self.peek(), Some(Tok::RParen)) {
            return Err("expected ')'".into());
        }
        self.pos += 1;
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<(), String> {
        match self.peek().cloned() {
            Some(Tok::LParen) => {
                self.pos += 1;
                self.parse_or()?;
                if !matches!(self.peek(), Some(Tok::RParen)) {
                    return Err("missing closing ')'".into());
                }
                self.pos += 1;
                Ok(())
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                match name {
                    "All" => self.ops.push(QueryOp::PushTrue),
                    "IsTrack" => self.ops.push(QueryOp::IsKind(QueryKind::Track)),
                    "IsArc" => self.ops.push(QueryOp::IsKind(QueryKind::Arc)),
                    "IsPad" => self.ops.push(QueryOp::IsKind(QueryKind::Pad)),
                    "IsVia" => self.ops.push(QueryOp::IsKind(QueryKind::Via)),
                    "IsKeepout" => self.ops.push(QueryOp::IsKind(QueryKind::Keepout)),
                    "IsDiffPair" => self.ops.push(QueryOp::IsKind(QueryKind::DiffPair)),
                    "IsDesignator" => self.ops.push(QueryOp::IsKind(QueryKind::Designator)),
                    "OnTopLayer" => self.ops.push(QueryOp::OnTopLayer),
                    "OnBottomLayer" => self.ops.push(QueryOp::OnBottomLayer),
                    "InNet" => {
                        let id = self.parse_arg_int()?;
                        self.ops.push(QueryOp::InNet(id as u32));
                    }
                    "InNetClass" => {
                        let id = self.parse_arg_int()?;
                        self.ops.push(QueryOp::InNetClass(id as u16));
                    }
                    "InRoom" => {
                        let id = self.parse_arg_int()?;
                        self.ops.push(QueryOp::InRoom(id as u16));
                    }
                    "HoleSize" | "Width" | "Rotation" => {
                        let field = match name {
                            "HoleSize" => NumField::HoleSizeNm,
                            "Width" => NumField::WidthNm,
                            _ => NumField::RotationMdeg,
                        };
                        let cmp = match self.peek().cloned() {
                            Some(Tok::Cmp(c)) => c,
                            _ => return Err(format!("expected comparison after {name}")),
                        };
                        self.pos += 1;
                        let rhs = match self.peek().cloned() {
                            Some(Tok::Int(n)) => n,
                            _ => return Err(format!("expected integer after {name}")),
                        };
                        self.pos += 1;
                        self.ops.push(QueryOp::Cmp(field, cmp, rhs));
                    }
                    other => return Err(format!("unknown predicate '{other}'")),
                }
                Ok(())
            }
            _ => Err("expected predicate or '('".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_via() -> QueryTarget {
        QueryTarget {
            kind: QueryKind::Via,
            net_id: 7,
            net_class_id: 2,
            room_id: 4,
            is_top_layer: true,
            is_bottom_layer: true,
            hole_size_nm: 300_000,
            width_nm: 600_000,
            rotation_mdeg: 0,
        }
    }

    #[test]
    fn compiles_and_evaluates_boolean_and_numeric_queries() {
        let q = compile_query("IsVia AND InNet(7) AND HoleSize >= 250000 AND NOT IsKeepout")
            .expect("valid query");
        assert!(q.eval(&sample_via()));

        let q2 = compile_query("(IsPad OR IsTrack) AND OnTopLayer").expect("valid query");
        assert!(!q2.eval(&sample_via()));
    }

    #[test]
    fn rejects_invalid_queries_without_panicking() {
        assert!(compile_query("UnknownPred").is_err());
        assert!(compile_query("HoleSize 100").is_err());
        assert!(compile_query("(IsPad AND IsVia").is_err());
    }
}
