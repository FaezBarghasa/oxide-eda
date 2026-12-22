//! Zero-unicode-icon ratchet (H2H-PLAN Phase A5).
//!
//! Production source must not use raw Unicode pictographs as UI icons — every
//! icon comes from the shared SVG glyph registry (`oxide_widgets::glyph` /
//! `oxide_app::icons`), which tints with the active theme and never depends on
//! the OS emoji font. This test walks every `crates/*/src/**/*.rs`, masks
//! comments and `#[cfg(test)]` / `#[test]` items, decodes both literal
//! characters and `\u{...}` escapes, and fails on any code point outside the
//! documented typographic / unit / domain allowlist below.
//!
//! `oxide-widgets/src/glyph.rs` is excluded: it is the SVG glyph registry whose
//! doc comments name the replaced characters on purpose.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Code points that are *not* UI icons. Each entry carries its reason.
const ALLOWLIST: &[(char, &str)] = &[
    // Typography / prose punctuation.
    ('\u{2014}', "em dash in prose"),
    ('\u{2013}', "en dash in prose"),
    ('\u{2026}', "ellipsis in labels"),
    ('\u{00B7}', "middle dot separator / ERC off marker"),
    ('\u{2022}', "bullet in prose"),
    ('\u{201C}', "opening curly quote"),
    ('\u{201D}', "closing curly quote"),
    ('\u{2009}', "thin space typography"),
    ('\u{00AB}', "guillemet prose"),
    ('\u{00BB}', "guillemet prose"),
    // Measurement units / math constants.
    ('\u{00B5}', "micro prefix (µF, µm)"),
    ('\u{03A9}', "ohm unit (Ω)"),
    ('\u{00B0}', "degree unit (°)"),
    ('\u{00B2}', "square unit in gauge labels (mm²)"),
    ('\u{00D7}', "multiplication sign in dimensions/prose"),
    ('\u{00B1}', "plus-minus tolerance"),
    ('\u{2212}', "minus sign in symbol glyph text"),
    ('\u{0394}', "delta in formulas"),
    ('\u{2248}', "approximately-equal in prose"),
    ('\u{03C0}', "pi constant"),
    ('\u{03A3}', "sigma constant"),
    ('\u{2265}', "greater-or-equal in prose"),
    ('\u{221E}', "infinity in passive-network expressions"),
    (
        '\u{2225}',
        "parallel operator in passive-network expressions",
    ),
    // Subscripts in generator designators (R₁, C₂, ...).
    ('\u{2080}', "subscript digit in designator"),
    ('\u{2081}', "subscript digit in designator"),
    ('\u{2082}', "subscript digit in designator"),
    ('\u{2083}', "subscript digit in designator"),
    ('\u{2084}', "subscript digit in designator"),
    ('\u{2085}', "subscript digit in designator"),
    ('\u{2086}', "subscript digit in designator"),
    ('\u{2087}', "subscript digit in designator"),
    ('\u{2088}', "subscript digit in designator"),
    ('\u{2089}', "subscript digit in designator"),
    // Prose arrows / menu paths / breadcrumbs (full sentences in messages).
    (
        '\u{2192}',
        "prose arrow inside a sentence (click → Normal, rename a → b)",
    ),
    ('\u{2194}', "prose bidirectional arrow inside a sentence"),
    ('\u{25B8}', "menu path separator in prose (File ▸ Library)"),
    (
        '\u{2713}',
        "checkmark in oxide-cli round-trip confirmation output",
    ),
    ('\u{203A}', "breadcrumb separator in a prose message"),
    ('\u{25B7}', "key-cap prose label (Shift-right (▷))"),
    ('\u{25C1}', "key-cap prose label (Shift-left (◁))"),
    // Domain / drafting notation.
    ('\u{00D8}', "GD&T diameter symbol"),
    ('\u{24B9}', "GD&T maximum material condition circled M"),
    ('\u{24C1}', "GD&T least material circled L"),
    ('\u{2295}', "Draftsman drill-table symbol code"),
    ('\u{2297}', "Draftsman drill-table symbol code"),
    ('\u{2299}', "Draftsman drill-table symbol code"),
    ('\u{2298}', "Draftsman drill-table symbol code"),
    ('\u{229A}', "Draftsman drill-table symbol code"),
    ('\u{229B}', "Draftsman drill-table symbol code"),
    ('\u{229C}', "Draftsman drill-table symbol code"),
    ('\u{229D}', "Draftsman drill-table symbol code"),
    // Turkish transliteration table for PDF Latin-1 sanitisation.
    ('\u{011E}', "Turkish Ğ transliteration key"),
    ('\u{011F}', "Turkish ğ transliteration key"),
    ('\u{0130}', "Turkish İ transliteration key"),
    ('\u{0131}', "Turkish ı transliteration key"),
    ('\u{015E}', "Turkish Ş transliteration key"),
    ('\u{015F}', "Turkish ş transliteration key"),
    ('\u{00C7}', "Turkish Ç transliteration key"),
    ('\u{00E7}', "Turkish ç transliteration key"),
    ('\u{00D6}', "Turkish Ö transliteration key"),
    ('\u{00F6}', "Turkish ö transliteration key"),
    ('\u{00DC}', "Turkish Ü transliteration key"),
    ('\u{00FC}', "Turkish ü transliteration key"),
    // Box-drawing separator rule (not an icon; one cached static string).
    ('\u{2500}', "horizontal rule separator string"),
];

fn is_allowed(c: char) -> bool {
    ALLOWLIST.iter().any(|(allowed, _)| *allowed == c)
}

fn blank(bytes: &mut [u8], a: usize, b: usize) {
    for slot in &mut bytes[a..b] {
        if *slot != b'\n' {
            *slot = b' ';
        }
    }
}

/// Skip a quoted string (starting at the opening quote byte) and return the
/// index of the first byte after its closing quote.
fn skip_string(bytes: &[u8], mut i: usize) -> usize {
    let n = bytes.len();
    i += 1; // opening quote
    while i < n {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    n
}

fn skip_char_or_lifetime(bytes: &[u8], i: usize) -> usize {
    let n = bytes.len();
    if i + 2 < n && bytes[i] == b'\'' {
        if bytes[i + 1] == b'\\' {
            // escaped char literal: '\n' or '\u{...}'
            if i + 3 < n
                && bytes[i + 2] == b'u'
                && bytes[i + 3] == b'{'
                && let Some(close) = bytes[i + 4..].iter().position(|&b| b == b'}')
            {
                return i + 4 + close + 1;
            }
            return (i + 3).min(n);
        }
        if i + 2 < n && bytes[i + 2] == b'\'' {
            return i + 3;
        }
    }
    i + 1
}

fn skip_trivia(bytes: &[u8], mut i: usize) -> usize {
    let n = bytes.len();
    loop {
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if bytes[i..].starts_with(b"//") {
            i = bytes[i..]
                .iter()
                .position(|&b| b == b'\n')
                .map_or(n, |p| i + p + 1);
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            let mut depth = 1;
            let mut j = i + 2;
            while j < n && depth > 0 {
                if bytes[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if bytes[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            i = j;
            continue;
        }
        return i;
    }
}

/// If a test-only attribute (`#[cfg(test)]` or `#[test]`) starts at `i`,
/// return the end index of the whole item it decorates.
fn test_item_end(bytes: &[u8], i: usize) -> Option<usize> {
    if !bytes[i..].starts_with(b"#[") {
        return None;
    }
    // Parse attribute to matching ']'.
    let mut j = i + 2;
    let mut depth = 1usize;
    let start = j;
    while j < bytes.len() && depth > 0 {
        match bytes[j] {
            b'[' => depth += 1,
            b']' => depth -= 1,
            _ => {}
        }
        j += 1;
    }
    if depth != 0 {
        return None;
    }
    let attr: String = String::from_utf8_lossy(&bytes[start..j - 1])
        .split_whitespace()
        .collect();
    if attr != "test" && attr != "cfg(test)" {
        return None;
    }
    // Skip further attributes on the same item.
    let n = bytes.len();
    let mut k = j;
    loop {
        k = skip_trivia(bytes, k);
        if bytes[k..].starts_with(b"#[") {
            let mut d = 1usize;
            k += 2;
            while k < n && d > 0 {
                match bytes[k] {
                    b'[' => d += 1,
                    b']' => d -= 1,
                    _ => {}
                }
                k += 1;
            }
            continue;
        }
        break;
    }
    // Advance to the end of the item: top-level `;` or balanced `{ ... }`.
    while k < n {
        match bytes[k] {
            b'"' => k = skip_string(bytes, k),
            b'\'' => k = skip_char_or_lifetime(bytes, k),
            b'/' if bytes[k..].starts_with(b"//") => {
                k = bytes[k..]
                    .iter()
                    .position(|&b| b == b'\n')
                    .map_or(n, |p| k + p + 1);
            }
            b'/' if bytes[k..].starts_with(b"/*") => {
                let mut d = 1usize;
                k += 2;
                while k < n && d > 0 {
                    if bytes[k..].starts_with(b"/*") {
                        d += 1;
                        k += 2;
                    } else if bytes[k..].starts_with(b"*/") {
                        d -= 1;
                        k += 2;
                    } else {
                        k += 1;
                    }
                }
            }
            b';' => return Some(k + 1),
            b'{' => {
                let mut d = 1usize;
                k += 1;
                while k < n && d > 0 {
                    match bytes[k] {
                        b'"' => k = skip_string(bytes, k),
                        b'\'' => k = skip_char_or_lifetime(bytes, k),
                        b'/' if bytes[k..].starts_with(b"//") => {
                            k = bytes[k..]
                                .iter()
                                .position(|&b| b == b'\n')
                                .map_or(n, |p| k + p + 1);
                        }
                        b'/' if bytes[k..].starts_with(b"/*") => {
                            let mut c = 1usize;
                            k += 2;
                            while k < n && c > 0 {
                                if bytes[k..].starts_with(b"/*") {
                                    c += 1;
                                    k += 2;
                                } else if bytes[k..].starts_with(b"*/") {
                                    c -= 1;
                                    k += 2;
                                } else {
                                    k += 1;
                                }
                            }
                        }
                        b'{' => {
                            d += 1;
                            k += 1;
                        }
                        b'}' => {
                            d -= 1;
                            k += 1;
                        }
                        _ => k += 1,
                    }
                }
                return Some(k);
            }
            _ => k += 1,
        }
    }
    Some(n)
}

/// Mask comments and test-only items with spaces, preserving byte offsets and
/// newlines so line numbers stay accurate.
fn mask_source(src: &str) -> Vec<u8> {
    let mut bytes = src.as_bytes().to_vec();
    let n = bytes.len();
    let mut i = 0usize;
    while i < n {
        if bytes[i..].starts_with(b"//") {
            let end = bytes[i..]
                .iter()
                .position(|&b| b == b'\n')
                .map_or(n, |p| i + p);
            blank(&mut bytes, i, end);
            i = end;
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            let mut depth = 1usize;
            let mut j = i + 2;
            while j < n && depth > 0 {
                if bytes[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if bytes[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            blank(&mut bytes, i, j);
            i = j;
            continue;
        }
        if bytes[i] == b'"' {
            i = skip_string(&bytes, i);
            continue;
        }
        // Raw string: optional b prefix, r, #* then "
        let raw_start = if bytes[i] == b'r' {
            Some(i)
        } else if bytes[i..].starts_with(b"br") {
            Some(i + 1)
        } else {
            None
        };
        if let Some(r) = raw_start {
            let mut h = r + 1;
            while h < n && bytes[h] == b'#' {
                h += 1;
            }
            if h < n && bytes[h] == b'"' {
                let hashes = h - (r + 1);
                let mut j = h + 1;
                loop {
                    if j >= n {
                        j = n;
                        break;
                    }
                    if bytes[j] == b'"'
                        && j + 1 + hashes <= n
                        && bytes[j + 1..j + 1 + hashes].iter().all(|&b| b == b'#')
                    {
                        j = j + 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if bytes[i] == b'\'' {
            i = skip_char_or_lifetime(&bytes, i);
            continue;
        }
        if bytes[i..].starts_with(b"#[")
            && let Some(end) = test_item_end(&bytes, i)
        {
            blank(&mut bytes, i, end);
            i = end;
            continue;
        }
        i += 1;
    }
    bytes
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Extract code points from surviving code: literal non-ASCII characters plus
/// `\u{...}` escapes decoded from string/char literals.
fn code_points_in(masked: &str) -> Vec<(char, usize)> {
    let mut found = Vec::new();
    for (line_idx, line) in masked.lines().enumerate() {
        for ch in line.chars() {
            if (ch as u32) > 127 {
                found.push((ch, line_idx + 1));
            }
        }
        let bytes = line.as_bytes();
        let mut i = 0;
        while i + 3 < bytes.len() {
            if bytes[i] == b'\\'
                && bytes[i + 1] == b'u'
                && bytes[i + 2] == b'{'
                && let Some(close) = bytes[i + 3..].iter().position(|&b| b == b'}')
            {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 3..i + 3 + close])
                    && let Ok(cp) = u32::from_str_radix(hex, 16)
                    && cp > 127
                    && let Some(ch) = char::from_u32(cp)
                {
                    found.push((ch, line_idx + 1));
                }
                i += 4 + close;
                continue;
            }
            i += 1;
        }
    }
    found
}

#[test]
fn zero_unicode_icons_in_production_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root");
    let crates_dir = root.join("crates");
    let mut files = Vec::new();
    for entry in fs::read_dir(&crates_dir).expect("crates dir").flatten() {
        let src = entry.path().join("src");
        if src.is_dir() {
            collect_rs(&src, &mut files);
        }
    }
    assert!(
        files.len() > 100,
        "expected to scan the workspace source tree, found {} files",
        files.len()
    );

    let mut violations: BTreeMap<PathBuf, Vec<(char, usize, String)>> = BTreeMap::new();
    let mut scanned = 0usize;
    for file in files {
        let rel = file
            .strip_prefix(&root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.ends_with("oxide-widgets/src/glyph.rs") {
            continue;
        }
        scanned += 1;
        let src = fs::read_to_string(&file).expect("utf-8 source");
        let masked = mask_source(&src);
        let masked = String::from_utf8_lossy(&masked);
        for (ch, line) in code_points_in(&masked) {
            if is_allowed(ch) {
                continue;
            }
            violations.entry(file.clone()).or_default().push((
                ch,
                line,
                format!("U+{:04X}", ch as u32),
            ));
        }
    }
    assert!(scanned > 100, "scanned {scanned} files");

    if !violations.is_empty() {
        let mut report = String::new();
        for (file, hits) in &violations {
            for (ch, line, code) in hits {
                report.push_str(&format!(
                    "{}:{}: banned icon glyph {:?} ({}). Use an SVG glyph from oxide_widgets::glyph or the icon registry, or add a documented allowlist reason if it is prose/unit/domain notation.\n",
                    file.strip_prefix(&root).unwrap_or(file).display(),
                    line,
                    ch,
                    code
                ));
            }
        }
        panic!("Unicode icon glyphs in production source:\n{report}");
    }
}
