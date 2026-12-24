//! Phase 2 Switcher Muscle-Memory Engine (S2.1 camera/mouse gestures,
//! S2.2 directional box-select & selection memory, S2.4 mnemonic chord engine,
//! S2.5 `Tab`-to-pause modal tool state machine, S2.6 fuzzy alias palette).

/// Right-button drag threshold separating pan from context menu / cancel (S2.1).
pub const RIGHT_DRAG_PAN_THRESHOLD_PX: f32 = 4.0;

/// Interpreted right-mouse-button gesture (S2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightClickAction {
    ContextMenuOrCancel,
    Pan2D,
    Orbit3D,
}

/// Classifies a right-button press/release delta in screen pixels.
pub fn classify_right_drag(dx: f32, dy: f32, shift_held: bool) -> RightClickAction {
    if dx * dx + dy * dy < RIGHT_DRAG_PAN_THRESHOLD_PX * RIGHT_DRAG_PAN_THRESHOLD_PX {
        RightClickAction::ContextMenuOrCancel
    } else if shift_held {
        RightClickAction::Orbit3D
    } else {
        RightClickAction::Pan2D
    }
}

/// Interpreted wheel gesture (S2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelAction {
    ScrollVertical,
    ScrollHorizontal,
    ZoomCursorCentered,
    CyclePcbLayer,
}

pub fn classify_wheel(ctrl: bool, shift: bool) -> WheelAction {
    match (ctrl, shift) {
        (true, true) => WheelAction::CyclePcbLayer,
        (true, false) => WheelAction::ZoomCursorCentered,
        (false, true) => WheelAction::ScrollHorizontal,
        (false, false) => WheelAction::ScrollVertical,
    }
}

/// Directional marquee selection mode (S2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxSelectMode {
    /// Left → Right drag: blue marquee, selects objects fully inside.
    InsideOnly,
    /// Right → Left drag: green marquee, selects objects touching the box.
    Touching,
}

pub fn box_select_mode(start_x: f32, end_x: f32) -> BoxSelectMode {
    if end_x >= start_x {
        BoxSelectMode::InsideOnly
    } else {
        BoxSelectMode::Touching
    }
}

/// Fixed 8-slot Selection Memory (`Ctrl+1..8` store, `Alt+1..8` recall) (S2.2).
#[derive(Debug, Clone, Default)]
pub struct SelectionMemory {
    slots: [Vec<u64>; 8],
}

impl SelectionMemory {
    pub fn store(&mut self, slot: usize, ids: Vec<u64>) {
        if let Some(s) = self.slots.get_mut(slot) {
            *s = ids;
        }
    }

    pub fn recall(&self, slot: usize) -> &[u64] {
        self.slots.get(slot).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// Editor domain for mnemonic chord sequences (S2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordEditor {
    Pcb,
    Schematic,
}

/// Result of feeding one unmodified key into the mnemonic chord engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChordResult {
    Matched(&'static str),
    Pending { next_keys: Vec<char> },
    NoMatch,
}

const PCB_CHORDS: &[(&str, &str)] = &[
    ("PT", "pcb.route_interactive"),
    ("PV", "pcb.place_via"),
    ("PP", "pcb.place_pad"),
    ("PG", "pcb.place_polygon"),
    ("PS", "pcb.place_text"),
    ("DR", "pcb.constraint_manager"),
    ("DK", "pcb.layer_stack_manager"),
    ("DI", "pcb.board_info"),
    ("TGA", "pcb.repour_all_polygons"),
    ("TD", "pcb.run_drc"),
    ("UN", "pcb.unroute_net"),
    ("UA", "pcb.unroute_all"),
    ("VF", "view.fit_board"),
    ("VB", "view.flip_board"),
    ("EOS", "pcb.set_origin"),
    ("RM", "pcb.measure_distance"),
    ("MS", "pcb.move_selection"),
];

const SCH_CHORDS: &[(&str, &str)] = &[
    ("PW", "sch.place_wire"),
    ("PN", "sch.place_net_label"),
    ("PO", "sch.place_power_port"),
    ("PR", "sch.place_port"),
    ("PB", "sch.place_bus"),
    ("PS", "sch.place_sheet_symbol"),
    ("PP", "sch.place_component"),
    ("PX", "sch.place_no_erc"),
    ("DU", "sch.update_pcb_eco"),
    ("TAA", "sch.annotate_quietly"),
    ("VF", "view.fit_sheet"),
];

/// Stateful mnemonic chord matcher (`P,T`, `D,R`, `T,G,A`, etc.) (S2.4).
#[derive(Debug, Clone)]
pub struct ChordEngine {
    pub editor: ChordEditor,
    buffer: String,
}

impl ChordEngine {
    pub fn new(editor: ChordEditor) -> Self {
        Self {
            editor,
            buffer: String::new(),
        }
    }

    pub fn cancel(&mut self) {
        self.buffer.clear();
    }

    pub fn push_key(&mut self, key: char) -> ChordResult {
        if key == '\u{1b}' {
            self.cancel();
            return ChordResult::NoMatch;
        }
        self.buffer.push(key.to_ascii_uppercase());
        let table = match self.editor {
            ChordEditor::Pcb => PCB_CHORDS,
            ChordEditor::Schematic => SCH_CHORDS,
        };
        if let Some((_, cmd)) = table.iter().find(|(seq, _)| *seq == self.buffer) {
            self.buffer.clear();
            return ChordResult::Matched(cmd);
        }
        let mut next_keys: Vec<char> = table
            .iter()
            .filter_map(|(seq, _)| {
                seq.strip_prefix(&self.buffer)
                    .and_then(|rest| rest.chars().next())
            })
            .collect();
        next_keys.sort_unstable();
        next_keys.dedup();
        if next_keys.is_empty() {
            self.buffer.clear();
            ChordResult::NoMatch
        } else {
            ChordResult::Pending { next_keys }
        }
    }
}

/// Interactive `Tab`-to-pause modal tool state machine (S2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModalToolState {
    #[default]
    Idle,
    Active {
        rotation_deg: u16,
        flip_x: bool,
        flip_y: bool,
        vertices: usize,
    },
    Paused {
        rotation_deg: u16,
        flip_x: bool,
        flip_y: bool,
        vertices: usize,
    },
}

impl ModalToolState {
    pub fn toggle_pause(self) -> Self {
        match self {
            Self::Active {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            } => Self::Paused {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            },
            Self::Paused {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            } => Self::Active {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            },
            Self::Idle => Self::Idle,
        }
    }

    pub fn rotate_90(self, ccw: bool) -> Self {
        let delta: i32 = if ccw { 90 } else { -90 };
        match self {
            Self::Active {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            } => Self::Active {
                rotation_deg: (rotation_deg as i32 + delta).rem_euclid(360) as u16,
                flip_x,
                flip_y,
                vertices,
            },
            other => other,
        }
    }

    pub fn unwind_vertex(self) -> Self {
        match self {
            Self::Active {
                rotation_deg,
                flip_x,
                flip_y,
                vertices,
            } => Self::Active {
                rotation_deg,
                flip_x,
                flip_y,
                vertices: vertices.saturating_sub(1),
            },
            other => other,
        }
    }
}

/// Command palette entry supporting clean-room names and search aliases (S2.6).
#[derive(Debug, Clone)]
pub struct PaletteEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub aliases: &'static [&'static str],
}

/// Case-insensitive subsequence/substring fuzzy match returning matching IDs in rank order.
pub fn search_palette<'a>(query: &str, entries: &'a [PaletteEntry]) -> Vec<&'a PaletteEntry> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return entries.iter().collect();
    }
    let mut scored: Vec<(u8, &'a PaletteEntry)> = entries
        .iter()
        .filter_map(|e| {
            let label = e.label.to_ascii_lowercase();
            if label == q {
                Some((0, e))
            } else if label.starts_with(&q) {
                Some((1, e))
            } else if label.contains(&q) {
                Some((2, e))
            } else if e
                .aliases
                .iter()
                .any(|a| a.to_ascii_lowercase().contains(&q))
            {
                Some((3, e))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by_key(|(rank, _)| *rank);
    scored.into_iter().map(|(_, e)| e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_wheel_and_box_select_classification() {
        assert_eq!(
            classify_right_drag(2.0, 2.0, false),
            RightClickAction::ContextMenuOrCancel
        );
        assert_eq!(
            classify_right_drag(10.0, 0.0, false),
            RightClickAction::Pan2D
        );
        assert_eq!(
            classify_right_drag(0.0, 10.0, true),
            RightClickAction::Orbit3D
        );
        assert_eq!(classify_wheel(true, true), WheelAction::CyclePcbLayer);
        assert_eq!(classify_wheel(true, false), WheelAction::ZoomCursorCentered);
        assert_eq!(box_select_mode(10.0, 50.0), BoxSelectMode::InsideOnly);
        assert_eq!(box_select_mode(50.0, 10.0), BoxSelectMode::Touching);
    }

    #[test]
    fn chord_engine_pcb_and_sch() {
        let mut pcb = ChordEngine::new(ChordEditor::Pcb);
        assert!(matches!(pcb.push_key('p'), ChordResult::Pending { .. }));
        assert_eq!(
            pcb.push_key('t'),
            ChordResult::Matched("pcb.route_interactive")
        );
        assert!(matches!(pcb.push_key('t'), ChordResult::Pending { .. }));
        assert!(matches!(pcb.push_key('g'), ChordResult::Pending { .. }));
        assert_eq!(
            pcb.push_key('a'),
            ChordResult::Matched("pcb.repour_all_polygons")
        );

        let mut sch = ChordEngine::new(ChordEditor::Schematic);
        assert!(matches!(sch.push_key('p'), ChordResult::Pending { .. }));
        assert_eq!(sch.push_key('w'), ChordResult::Matched("sch.place_wire"));
    }

    #[test]
    fn modal_tool_tab_pause_and_palette_alias() {
        let active = ModalToolState::Active {
            rotation_deg: 0,
            flip_x: false,
            flip_y: false,
            vertices: 3,
        };
        let paused = active.toggle_pause();
        assert!(matches!(paused, ModalToolState::Paused { vertices: 3, .. }));
        assert_eq!(paused.toggle_pause(), active);
        assert!(matches!(
            active.rotate_90(true).unwind_vertex(),
            ModalToolState::Active {
                rotation_deg: 90,
                vertices: 2,
                ..
            }
        ));

        let entries = [PaletteEntry {
            id: "pcb.auto_bundle",
            label: "Guided Bundle Router",
            aliases: &["ActiveRoute"],
        }];
        let hits = search_palette("activeroute", &entries);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "pcb.auto_bundle");
    }
}
