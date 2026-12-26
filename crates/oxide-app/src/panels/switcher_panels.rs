//! Phase 4 Power-User Editing Panels (S4.1 Properties 3-mode & math edits,
//! S4.2 Find Similar 3-column template matcher, S4.3 Projects Git badges,
//! S4.4 Messages navigation cursor, S4.6 contextual shortcut overlay).

/// Context-sensitive Properties Panel mode (`F11` / `Tab`) (S4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PropertiesMode {
    #[default]
    Document,
    Object {
        selected_count: usize,
    },
    TabPause,
}

/// Evaluates simple inline arithmetic edits in Properties fields (e.g. `+0.5`, `-0.2`, `*2`).
pub fn eval_relative_edit(base: f64, expr: &str) -> Option<f64> {
    let trimmed = expr.trim().trim_end_matches("mm").trim();
    if let Some(rest) = trimmed.strip_prefix('+') {
        rest.trim().parse::<f64>().ok().map(|v| base + v)
    } else if let Some(rest) = trimmed.strip_prefix('-') {
        rest.trim().parse::<f64>().ok().map(|v| base - v)
    } else if let Some(rest) = trimmed.strip_prefix('*') {
        rest.trim().parse::<f64>().ok().map(|v| base * v)
    } else if let Some(rest) = trimmed.strip_prefix('/') {
        let v = rest.trim().parse::<f64>().ok()?;
        (v != 0.0).then_some(base / v)
    } else {
        trimmed.parse::<f64>().ok()
    }
}

/// 3-column `Find Similar Objects` comparator (`Shift+F`) (S4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SimilarMatchMode {
    #[default]
    Any,
    Same,
    Different,
}

/// Minimal glob wildcard matcher supporting `*` and `?` (case-insensitive).
pub fn wildcard_matches(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.to_ascii_lowercase().chars().collect();
    let v: Vec<char> = value.to_ascii_lowercase().chars().collect();
    let (mut pi, mut vi) = (0usize, 0usize);
    let (mut star_idx, mut match_idx) = (None::<usize>, 0usize);
    while vi < v.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == v[vi]) {
            pi += 1;
            vi += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = vi;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            vi = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Evaluates one `Find Similar Objects` attribute row.
pub fn matches_similar(mode: SimilarMatchMode, template: &str, candidate: &str) -> bool {
    match mode {
        SimilarMatchMode::Any => true,
        SimilarMatchMode::Same => wildcard_matches(template, candidate),
        SimilarMatchMode::Different => !wildcard_matches(template, candidate),
    }
}

/// Git badge shown in the right column of the Projects panel (S4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GitBadge {
    #[default]
    Clean,
    Modified,
    Added,
    Untracked,
}

impl GitBadge {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Clean => "",
            Self::Modified => "M",
            Self::Added => "A",
            Self::Untracked => "?",
        }
    }
}

/// Messages panel severity filter & navigation cursor (`Ctrl+Shift+F3/F4`) (S4.4).
#[derive(Debug, Clone, Default)]
pub struct MessagesCursor {
    total: usize,
    index: usize,
}

impl MessagesCursor {
    pub fn new(total: usize) -> Self {
        Self { total, index: 0 }
    }

    pub fn current(&self) -> Option<usize> {
        (self.total > 0).then_some(self.index)
    }

    /// Advances the cursor, wrapping to 0. Named `next_index` rather
    /// than `next` to avoid confusion with `Iterator::next`
    /// (`clippy::should_implement_trait`).
    pub fn next_index(&mut self) -> Option<usize> {
        if self.total == 0 {
            return None;
        }
        self.index = (self.index + 1) % self.total;
        Some(self.index)
    }

    pub fn prev_index(&mut self) -> Option<usize> {
        if self.total == 0 {
            return None;
        }
        self.index = if self.index == 0 {
            self.total - 1
        } else {
            self.index - 1
        };
        Some(self.index)
    }
}

/// Contextual shortcut overlay entry (`Shift+F1` / `~`) (S4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutHint {
    pub key: &'static str,
    pub label: &'static str,
}

/// Active-tool shortcut card shown for `Shift+F1`.
pub fn contextual_hints(tool_id: &str) -> &'static [ShortcutHint] {
    match tool_id {
        "pcb.route_interactive" => &[
            ShortcutHint {
                key: "Shift+R",
                label: "Cycle push/walkaround mode",
            },
            ShortcutHint {
                key: "Shift+Space",
                label: "Cycle corner style",
            },
            ShortcutHint {
                key: "*",
                label: "Switch layer + drop via",
            },
            ShortcutHint {
                key: "Tab",
                label: "Pause & edit track properties",
            },
            ShortcutHint {
                key: "Backspace",
                label: "Unwind last vertex",
            },
        ],
        "sch.place_wire" => &[
            ShortcutHint {
                key: "Space",
                label: "Flip orthogonal bend",
            },
            ShortcutHint {
                key: "Tab",
                label: "Pause & edit wire properties",
            },
            ShortcutHint {
                key: "Backspace",
                label: "Unwind last segment",
            },
            ShortcutHint {
                key: "Esc",
                label: "Finish wire",
            },
        ],
        _ => &[
            ShortcutHint {
                key: "Ctrl+K",
                label: "Command palette",
            },
            ShortcutHint {
                key: "L",
                label: "View configuration",
            },
            ShortcutHint {
                key: "F11",
                label: "Properties panel",
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn properties_relative_math_eval() {
        assert_eq!(eval_relative_edit(1.0, "+0.5mm"), Some(1.5));
        assert_eq!(eval_relative_edit(2.0, "*2"), Some(4.0));
        assert_eq!(eval_relative_edit(1.0, "/0"), None);
        assert_eq!(eval_relative_edit(1.0, "0.25"), Some(0.25));
    }

    #[test]
    fn find_similar_wildcards_and_modes() {
        assert!(matches_similar(SimilarMatchMode::Same, "C*", "c104"));
        assert!(!matches_similar(SimilarMatchMode::Same, "C*", "R10"));
        assert!(matches_similar(SimilarMatchMode::Different, "R1?", "C1"));
        assert!(matches_similar(SimilarMatchMode::Any, "X*", "anything"));
    }

    #[test]
    fn messages_cursor_wraps_and_hints_differ_by_tool() {
        let mut c = MessagesCursor::new(3);
        assert_eq!(c.prev_index(), Some(2));
        assert_eq!(c.next_index(), Some(0));
        assert_eq!(c.next_index(), Some(1));
        assert_eq!(GitBadge::Modified.symbol(), "M");
        assert_ne!(
            contextual_hints("pcb.route_interactive"),
            contextual_hints("sch.place_wire")
        );
    }
}
