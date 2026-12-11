//! Clean-room recursive-descent S-expression parser.

use anyhow::{Result, bail};

#[derive(Debug, Clone, PartialEq)]
pub enum SExpr {
    Atom(String),
    List(Vec<SExpr>),
}

impl SExpr {
    pub fn tag(&self) -> Option<&str> {
        match self {
            SExpr::List(items) => items.first().and_then(SExpr::as_atom),
            SExpr::Atom(_) => None,
        }
    }

    pub fn as_atom(&self) -> Option<&str> {
        match self {
            SExpr::Atom(s) => Some(s.as_str()),
            SExpr::List(_) => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.as_atom()?.parse::<f64>().ok()
    }

    pub fn as_u32(&self) -> Option<u32> {
        self.as_atom()?.parse::<u32>().ok()
    }

    pub fn items(&self) -> &[SExpr] {
        match self {
            SExpr::List(v) => v.as_slice(),
            SExpr::Atom(_) => &[],
        }
    }

    pub fn find(&self, key: &str) -> Option<&SExpr> {
        self.items().iter().find(|c| c.tag() == Some(key))
    }

    pub fn find_all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a SExpr> {
        self.items().iter().filter(move |c| c.tag() == Some(key))
    }
}

pub fn parse(input: &str) -> Result<SExpr> {
    let mut chars = input.char_indices().peekable();
    skip_ws(&mut chars);
    let expr = parse_expr(input, &mut chars)?;
    Ok(expr)
}

fn skip_ws(chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>) {
    while let Some(&(_, ch)) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
}

fn parse_expr(
    input: &str,
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
) -> Result<SExpr> {
    skip_ws(chars);
    let Some(&(start, ch)) = chars.peek() else {
        bail!("unexpected end of S-expression");
    };
    match ch {
        '(' => {
            chars.next();
            let mut items = Vec::new();
            loop {
                skip_ws(chars);
                match chars.peek() {
                    Some(&(_, ')')) => {
                        chars.next();
                        return Ok(SExpr::List(items));
                    }
                    Some(_) => items.push(parse_expr(input, chars)?),
                    None => bail!("unterminated S-expression list starting at byte {start}"),
                }
            }
        }
        '"' => {
            chars.next();
            let mut out = String::new();
            while let Some((_, c)) = chars.next() {
                match c {
                    '"' => return Ok(SExpr::Atom(out)),
                    '\\' => {
                        if let Some((_, esc)) = chars.next() {
                            match esc {
                                'n' => out.push('\n'),
                                'r' => out.push('\r'),
                                't' => out.push('\t'),
                                other => out.push(other),
                            }
                        }
                    }
                    other => out.push(other),
                }
            }
            bail!("unterminated string literal starting at byte {start}");
        }
        ')' => bail!("unexpected ')' at byte {start}"),
        _ => {
            let mut end = start;
            while let Some(&(idx, c)) = chars.peek() {
                if c.is_whitespace() || c == '(' || c == ')' || c == '"' {
                    break;
                }
                end = idx + c.len_utf8();
                chars.next();
            }
            Ok(SExpr::Atom(input[start..end].to_string()))
        }
    }
}
