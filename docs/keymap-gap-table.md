# Keymap gap table — the 82 Missing chords, classified (S0.1 spike)

> **Status (post-S1):** §1's 30 chords are **bound** in `altium.toml`
> with catalog ids + bridge arms + status-strip chips (the delayed
> single-key fire is live: bare `R` holds 700 ms so `R I` still wins).
> §2's placement chords are **bound** in a `context = "placement"`
> section; the resolver pushes `ShortcutContext::Placement` while a
> placement/routing session is live. §3 submenu launchers, §4–§6
> remain recorded non-parities / follow-ups.

Source: `keymap/altium_coverage_test.rs` DOC_CHORDS (286 chords from the 10
shortcut-keys docs). Ratchet at spike time: 66 Covered · 78 Mouse · 58 Editor ·
3 HoldState · **82 Missing**.

Classification (drives S1 and re-derives the G1 threshold):

## 1. Bindable now — command already exists (30 chords → S1.1)

| Chord(s) | AD behavior | Oxide command |
|---|---|---|
| `Alt+Shift+L` / `Shift+Ctrl+L` | align left | `align_left` |
| `Alt+Shift+R` | align right | `align_right` |
| `Shift+Alt+I` / `Shift+Ctrl+T` | align top | `align_top` |
| `Shift+Alt+N` / `Shift+Ctrl+B` | align bottom | `align_bottom` |
| `Shift+Ctrl+H` | equal horizontal spacing | `distribute_horizontally` |
| `UpArrow` `DownArrow` `LeftArrow` `RightArrow` | move selection one grid step | `move_selection` |
| `Shift+Up/Down/Left/RightArrow` | move selection (large step) | `move_selection_xy` |
| `N` | negative ↔ standard view | `refresh_view` (negative-display variant — see ADR-2 note) |
| `Shift+D` | delta coords in HUD | `measure_distance` HUD (already live) |
| `Shift+T` | translucent display | `toggle_floating_panels`? no — new `toggle_translucent` (S1.1 adds binding to existing canvas alpha) |
| `Shift+V` | previous view | `recall_last_layer_visibility` family — new `view_back` |
| `Shift+S` | snap off ↔ last snap | `toggle_electrical_grid` sibling — new `snap_off_toggle` |
| `Shift+C` | clear active filter | `selection_filter` clear |
| `Shift+X` | polyline → solid polygon | new `convert_to_polygon` |
| `Shift+Z` | polyline → cutout | new `convert_to_cutout` |
| `Z` | zoom popup menu | `zoom_in_at_cursor` menu anchor (submenu launcher — see §3) |
| `Ctrl+PageUp` | 400% zoom | new `zoom_400` |
| `Ctrl+End` | relative origin | `center_view_at_cursor` sibling — new `go_relative_origin` |
| `Ctrl+G` | snap-grid step values | `open_grid_properties` |
| `K` | Set Layers OFF dialog | new `layers_off_dialog` |
| `Ctrl+B` | select all inside board boundary | `select_inside_area` |
| `Ctrl+Alt+G` | glossing (route quality) | new `gloss_routes` (oxide-router optimization) |
| `Alt+Insert` | paste onto current layer | new `paste_onto_layer` |
| `R` | merge-parallel toggle | new `toggle_merge_parallel` |
| `Shift+R` | routing conflict resolution cycle | new `cycle_conflict_resolution` |
| `Shift+W` | favorite track width | new `cycle_favorite_width` |
| `/` | fanout via | `place_via` in routing state (see §2) |
| `Shift+6` | diff-pair gap cycle | new `cycle_diffpair_gap` |
| `Alt+F5` | editor maximized toggle | new `toggle_maximize_editor` |

**G1 re-derived threshold:** after S1.1, bindable-Missing = 0; remaining
Missing buckets are §2–§6, each either implemented by S1.2 or recorded as a
documented non-parity.

## 2. Placement/routing state chords (16 → S1.2 state machine)

Live only while a placement/routing session is active — need a
**placement-state context** in `route_key`, not just bindings:

`,` `.` `Shift+,` `Shift+.` (arc radius fine/coarse) · `4` (via size source
cycle) · `5` (diff-pair trace use) · `6` (via type cycle on layer change) ·
`7` (cycle routing connections) · `8` (via type popup) · `9` (pad/track cursor
switch) · `Shift+6` (diff-pair gap) · `BackspaceorDelete` (remove last vertex —
already two bindings; docs format artifact) · `T` `V` (sheet-entry IO-type
toggle / order reverse — placement state) · `/` (fanout via in routing state).

Implementation: extend `ShortcutContext` with `Placement`/`Routing`; the
pending-sequence resolver checks the live session first (same pattern as
`footprint_mode_sketch/pads/view_3d` which already bind `1`/`2`/`3`).

## 3. Single-letter submenu launchers (7 → S1.2 menu state)

`A` Align · `B` Toolbars · `C` Circle · `I` Import · `J` Jump · `O` Objects ·
`S` Selection · (`Z` zoom popup). These open a **submenu** on bare letter —
the Alt+letter overlay mechanism (`alt_menu_root_for`) extends to submenus via
`alt_menu_geometry` anchors. iced_aw submenus open on hover today; the keyboard
path renders its own overlay (same pattern as Phase 4.4).

## 4. Editor-scoped (CAM / text / SimData / Draftsman) (~6 → record)

`Shift+A` Edit Apertures (CAM) · `H` Dcode highlight (CAM/text) ·
`Ctrl+Delete` delete component definition (library) · `Ctrl+L` align layers
(layer-stack) · `Shift+B` film box (CAM) · `Shift+H` Dcode (text).
→ Bound when their editor surfaces land; recorded non-parity until then.

## 5. Multi-board / variant / library context (~10 → S4.7 + record)

`Ctrl+Up/Down/Left/RightArrow` (source-part offset in target — multi-board) ·
`Shift+Ctrl+D` (move to nearest required component — variant) ·
`Shift+Ctrl+Y` (cross-select reposition option) · `Alt+Left/RightArrow`
(previous/next component in library doc) · `Ctrl+Delete` (library).

## 6. Hold/hover states (1 → record)

`Alt+Ctrl` (hover layer tab → highlight content) — hover-state, not a chord;
covered by the hover path, recorded as HoldState.

## G1 verdict

82 Missing = **30 bindable-now + 16 placement-state + 7 submenu-launcher +
~6 editor-scoped + ~10 context + 1 hold + ~12 overlap artifacts**. After
S1.1+S1.2, bindable-Missing = 0 and the ratchet test asserts the classified
counts, so the gate is "the classification table is fully resolved or
recorded" — not an arbitrary number.
