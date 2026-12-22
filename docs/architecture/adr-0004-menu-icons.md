# ADR-0004 — Menu icons: bundled SVG glyph set

**Date:** 2026-12-22 · **Status:** proposed · **Gate:** G2 (main-menus composite 56.5)

## Context

AD's menus are icon-led: most rows carry a 16-px glyph beside the
label. Oxide's `menu_bar/view.rs` renders **zero** icons — a text-only
menu bar is one of the fastest "this isn't Altium" tells, and the
main-menus composite sits at 56.5 partly for this reason.

Oxide already ships two icon pipelines: the `styles::glyph` SVG set
(ColorPicker, first-run tour close button) and the bundled
`iced_aw` icon font.

## Decision

**Per-item SVG glyphs from the existing `styles::glyph` set**, not an
icon font:

1. Extend `styles::glyph` with the ~30 menu-row icons AD shows (new,
   open, save, undo, redo, cut, copy, paste, find, place-via, route,
   DRC, ERC, panel icons…).
2. Render a fixed 14-px glyph column in every menu row
   (`leaf_if`/`leaf` gain an optional glyph id); rows without a glyph
   keep the text-only indent so labels stay aligned.
3. The Alt+letter overlay (`alt_menu_entries`) renders the same glyphs
   — one icon source, both surfaces.

Icon-font alternative rejected: the bundled iced_aw font covers
ColorPicker's needs, but menu glyphs need AD-faithful shapes the font
doesn't carry, and SVGs theme via tokens (light/dark) for free.

## Consequences

- Menu-bar width grows ~18 px per row — the `approx_menu_bar_width`
  estimate and the Alt+letter overlay anchor geometry must account for
  the glyph column.
- Missing-glyph rows degrade gracefully (indent, no icon) — the icon
  set lands incrementally, AD-row by AD-row.
