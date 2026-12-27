//! Zero-copy s-expression reader for the KiCad file family.
//!
//! `.kicad_sch` and `.kicad_pcb` are s-expressions: parenthesised groups of
//! atoms, quoted strings, and numbers (`.kicad_pro` is JSON — see `pro.rs`).
//! This module tokenises and parses them into a [`Node`] tree borrowed from
//! the source text; the readers in `sch.rs` / `pcb.rs` walk that tree.
//!
//! KiCad's grammar is deliberately lax here: an atom is any run of bytes up
//! to whitespace, a paren, a quote, or a `;` comment. That accepts every
//! shape the file family has ever written (`F.Cu`, `*.Cu`, `yes`, `0.2`,
//! `0x00000000_00000000`, quoted UUIDs and paths) without a keyword table.

use std::borrow::Cow;

/// Parse failure with the 1-based line where parsing failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("s-expression parse error at line {line}: {message}")]
pub struct SexprError {
    pub message: String,
    pub line: usize,
}

/// One s-expression atom: a bare token (`signal`, `F.Cu`, `yes`, `0.2`) or a
/// quoted string (`"GND"`, a UUID, a footprint path). Quotes are stripped at
/// tokenise time; [`Atom::text`] resolves string escapes on demand.
#[derive(Debug, Clone, Copy)]
pub struct Atom<'a> {
    raw: &'a str,
    quoted: bool,
}

impl<'a> Atom<'a> {
    fn new(raw: &'a str, quoted: bool) -> Self {
        Self { raw, quoted }
    }

    /// The atom's text with quotes stripped, escapes unresolved.
    pub fn raw(&self) -> &'a str {
        self.raw
    }

    /// The atom's value: `\"` / `\\` / `\n` / `\t` escapes resolved for
    /// quoted atoms (allocated only when an escape is present), borrowed
    /// otherwise.
    pub fn text(&self) -> Cow<'a, str> {
        if !self.quoted || !self.raw.contains('\\') {
            return Cow::Borrowed(self.raw);
        }
        let mut out = String::with_capacity(self.raw.len());
        let mut chars = self.raw.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(r) => out.push(r),
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        Cow::Owned(out)
    }

    /// Parse as `f64` (KiCad writes decimal lengths in mm; exponents occur
    /// in sub-mm precision).
    pub fn f64(&self) -> Option<f64> {
        self.raw.parse().ok()
    }

    /// Parse as `i64`.
    pub fn i64(&self) -> Option<i64> {
        self.raw.parse().ok()
    }

    /// Parse as `u32` (file versions, net numbers, units).
    pub fn u32(&self) -> Option<u32> {
        self.raw.parse().ok()
    }

    /// KiCad booleans: `yes` / `no`.
    pub fn is_yes(&self) -> bool {
        self.raw.eq_ignore_ascii_case("yes")
    }

    /// Case-insensitive equality against a keyword.
    pub fn is(&self, keyword: &str) -> bool {
        self.raw.eq_ignore_ascii_case(keyword)
    }
}

/// A parsed s-expression node: an [`Atom`] or a parenthesised list.
#[derive(Debug, Clone)]
pub enum Node<'a> {
    Atom(Atom<'a>),
    List(Vec<Node<'a>>),
}

impl<'a> Node<'a> {
    /// The head keyword of a list item — `items[0]` as raw text. For
    /// `(footprint "lib:name" …)` that is `"footprint"`. `None` for atoms.
    pub fn head(&self) -> Option<&'a str> {
        match self {
            Node::List(items) => items.first().and_then(|n| n.atom_raw()),
            Node::Atom(_) => None,
        }
    }

    pub(crate) fn atom_raw(&self) -> Option<&'a str> {
        match self {
            Node::Atom(a) => Some(a.raw()),
            Node::List(_) => None,
        }
    }

    /// This node as text, if it is an atom.
    pub fn atom_text(&self) -> Option<Cow<'a, str>> {
        match self {
            Node::Atom(a) => Some(a.text()),
            Node::List(_) => None,
        }
    }

    /// The list items, if this node is a list.
    pub fn as_list(&self) -> Option<&[Node<'a>]> {
        match self {
            Node::List(items) => Some(items),
            Node::Atom(_) => None,
        }
    }

    /// First child list whose head is `name` — e.g. `child("at")` on a
    /// `(symbol … (at 1 2 0) …)` node.
    pub fn child(&self, name: &str) -> Option<&Node<'a>> {
        self.as_list()?
            .iter()
            .find(|n| n.head() == Some(name))
    }

    /// Every child list whose head is `name`, in file order.
    pub fn children<'s>(&'s self, name: &str) -> impl Iterator<Item = &'s Node<'a>> {
        self.as_list()
            .into_iter()
            .flatten()
            .filter(move |n| n.head() == Some(name))
    }

    /// The atoms after this list's own head keyword, in order — for
    /// `(at 1 2 0)` → `["1","2","0"]`, for `(via blind …)` → `["blind", …]`.
    /// Nested lists are skipped (they are not atoms).
    pub fn tail_atoms(&self) -> Vec<&'a str> {
        self.as_list()
            .map(|items| items.iter().skip(1).filter_map(|c| c.atom_raw()).collect())
            .unwrap_or_default()
    }

    /// The atoms of a child list, in order — `(at 1 2 0)` → `["1","2","0"]`.
    pub fn child_atoms(&self, name: &str) -> Vec<&'a str> {
        self.child(name)
            .map(|n| {
                n.as_list()
                    .map(|items| items.iter().filter_map(|c| c.atom_raw()).collect())
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    }

    /// First atom of a child list — `(uuid "…")` → the UUID text.
    pub fn first_atom(&self, name: &str) -> Option<Cow<'a, str>> {
        self.child(name)?.as_list()?.iter().find_map(|c| match c {
            Node::Atom(a) => Some(a.text()),
            Node::List(_) => None,
        })
    }

    /// First atom of a child list parsed as `f64`.
    pub fn f64_child(&self, name: &str) -> Option<f64> {
        self.child_atoms(name).first()?.parse().ok()
    }

    /// First atom of a child list parsed as `u32`.
    pub fn u32_child(&self, name: &str) -> Option<u32> {
        self.child_atoms(name).first()?.parse().ok()
    }

    /// The second item of a list as an atom — for forms like
    /// `(label "text" …)` / `(property "Reference" "J1" …)` where the payload
    /// sits at `items[1]`.
    fn payload(&self, index: usize) -> Option<Atom<'a>> {
        self.as_list()?.get(index).and_then(|n| match n {
            Node::Atom(a) => Some(*a),
            Node::List(_) => None,
        })
    }

    /// `(label "text" …)` → the label text.
    pub fn payload_text(&self, index: usize) -> Option<Cow<'a, str>> {
        self.payload(index).map(|a| a.text())
    }

    /// `(pin <type> <shape> …)` / `(via [blind|micro] …)` — the atom at
    /// `index` as raw text.
    pub fn payload_raw(&self, index: usize) -> Option<&'a str> {
        self.payload(index).map(|a| a.raw())
    }
}

/// Parse a KiCad s-expression file body into its top-level nodes. A well-formed
/// file yields exactly one node: the root list (`kicad_sch` / `kicad_pcb`).
pub fn parse(text: &str) -> Result<Vec<Node<'_>>, SexprError> {
    let mut parser = Parser {
        src: text,
        pos: 0,
        line: 1,
    };
    let mut nodes = Vec::new();
    loop {
        parser.skip_trivia();
        if parser.at_end() {
            break;
        }
        nodes.push(parser.parse_node()?);
    }
    Ok(nodes)
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    line: usize,
}

impl<'a> Parser<'a> {
    fn at_end(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn peek(&self) -> Option<u8> {
        self.src.as_bytes().get(self.pos).copied()
    }

    fn err(&self, message: &str) -> SexprError {
        SexprError {
            message: message.to_string(),
            line: self.line,
        }
    }

    /// Skip whitespace and `;`-to-end-of-line comments.
    fn skip_trivia(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\r' => self.pos += 1,
                b'\n' => {
                    self.pos += 1;
                    self.line += 1;
                }
                b';' => {
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn parse_node(&mut self) -> Result<Node<'a>, SexprError> {
        self.skip_trivia();
        match self.peek() {
            None => Err(self.err("unexpected end of input")),
            Some(b'(') => {
                self.pos += 1;
                self.parse_list()
            }
            Some(b')') => Err(self.err("unexpected ')'")),
            Some(b'"') => {
                self.pos += 1;
                Ok(Node::Atom(self.parse_quoted()?))
            }
            Some(_) => Ok(Node::Atom(self.parse_bare()?)),
        }
    }

    fn parse_list(&mut self) -> Result<Node<'a>, SexprError> {
        let mut items = Vec::new();
        loop {
            self.skip_trivia();
            match self.peek() {
                None => return Err(self.err("unclosed list")),
                Some(b')') => {
                    self.pos += 1;
                    return Ok(Node::List(items));
                }
                Some(b'(') => {
                    self.pos += 1;
                    items.push(self.parse_list()?);
                }
                Some(b'"') => {
                    self.pos += 1;
                    items.push(Node::Atom(self.parse_quoted()?));
                }
                Some(_) => items.push(Node::Atom(self.parse_bare()?)),
            }
        }
    }

    /// Read a quoted string body. The opening `"` was consumed by the caller;
    /// escapes (`\"`, `\\`, `\n`, `\t`) are left in `raw` for `Atom::text`.
    fn parse_quoted(&mut self) -> Result<Atom<'a>, SexprError> {
        let bytes = self.src.as_bytes();
        let start = self.pos;
        let mut i = self.pos;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => break,
                b'\n' => self.line += 1,
                _ => {}
            }
            i += 1;
        }
        if i >= bytes.len() {
            return Err(SexprError {
                message: "unterminated string".to_string(),
                line: self.line,
            });
        }
        let inner = &self.src[start + 1..i];
        self.pos = i + 1;
        Ok(Atom::new(inner, true))
    }

    /// Read a bare atom up to whitespace, paren, quote, or comment.
    fn parse_bare(&mut self) -> Result<Atom<'a>, SexprError> {
        let bytes = self.src.as_bytes();
        let start = self.pos;
        let mut i = self.pos;
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'(' || b == b')' || b == b'"' || b == b';' || b.is_ascii_whitespace() {
                break;
            }
            i += 1;
        }
        if i == start {
            return Err(self.err("empty atom"));
        }
        self.pos = i;
        Ok(Atom::new(&self.src[start..i], false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_forms() {
        let nodes = parse("(kicad_pcb (version 20241229) (generator \"pcbnew\"))").unwrap();
        assert_eq!(nodes.len(), 1);
        let root = nodes[0].as_list().unwrap();
        assert_eq!(root[0].head(), Some("kicad_pcb"));
        assert_eq!(nodes[0].u32_child("version"), Some(20241229));
        assert_eq!(nodes[0].first_atom("generator").unwrap(), "pcbnew");
        // `(via blind …)` — the type keyword is a tail atom.
        let via = parse("(via blind (at 1 2))").unwrap();
        assert_eq!(via[0].tail_atoms().first(), Some(&"blind"));
    }

    #[test]
    fn string_escapes_resolve() {
        let nodes = parse("(t \"a\\\"b\\\\c\")").unwrap();
        let t = nodes[0].first_atom("t").unwrap();
        assert_eq!(t, "a\"b\\c");
    }

    #[test]
    fn numbers_and_booleans() {
        let nodes = parse("(a -0.25 1e-3 yes no *.Cu F.Cu)").unwrap();
        let atoms = nodes[0].tail_atoms();
        assert_eq!(atoms[0].parse::<f64>().unwrap(), -0.25);
        assert_eq!(atoms[1].parse::<f64>().unwrap(), 0.001);
        assert_eq!(atoms[2], "yes");
        assert_eq!(atoms[4], "*.Cu");
        assert_eq!(atoms[5], "F.Cu");
    }

    #[test]
    fn comments_and_unclosed_lists() {
        let nodes = parse("; leading comment\n(a) ; trailing\n").unwrap();
        assert_eq!(nodes.len(), 1);
        assert!(parse("(a").is_err());
        assert!(parse("(a \"b)").unwrap_err().message.contains("unterminated"));
    }

    #[test]
    fn layerselection_hex_atoms_survive() {
        let nodes = parse("(layerselection 0x00000000_00000000)").unwrap();
        assert_eq!(
            nodes[0].child_atoms("layerselection")[0],
            "0x00000000_00000000"
        );
    }
}