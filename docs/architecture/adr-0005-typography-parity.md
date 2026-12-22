# ADR-0005 — Typography parity: metrics, not glyphs

**Date:** 2026-12-22 · **Status:** proposed · **Gate:** G2

## Context

AD renders its chrome in its own licensed UI font. Oxide bundles
**Roboto** (UI chrome) + **Iosevka** (canvas text). Pixel-level glyph
parity is unreachable without licensing AD's font — but *perception*
parity is driven by metrics: text size, weight, line-height, and the
typography scale (which `menu_bar/mod.rs` already centralises as
`MENU_LABEL_SIZE` / `MENU_SHORTCUT_SIZE`).

## Decision

**Match metrics; accept the glyph residual.**

1. Every text size in the chrome comes from the token scale — no
   per-widget magic numbers (already true for menus; enforce in
   review).
2. Line-height and tracking follow the menu-typography scale rules
   (labels baseline, shortcuts one step smaller, chevrons one step
   larger).
3. The composite grid-distance residual attributable to glyph shapes
   is recorded per pair and **not chased** — it is the floor, not a
   defect.
4. Canvas text stays Iosevka (monospace, EDA-tuned) — AD's canvas font
   is also monospace-ish; the family swap would cost readability for
   zero habit gain.

## Consequences

- Composites keep a small constant floor (glyph anti-aliasing +
   shape); the gate thresholds already assume it.
- A future "exact font" option (user-pickable UI font) stays possible
   via the existing Preferences ▸ Appearance font picker — no
   re-architecture needed.
