# ADR-0003 — Start page vs Design Space

**Date:** 2026-12-22 · **Status:** proposed · **Gate:** G2 (design-space composite 44.7/100)

## Context

The seamless-UX plan's matched-state composite shows the cold-start
screen at grid-distance 44.7 vs AD26's DesignSpace reference — the
largest non-content delta of all twelve pairs. The cause is layout,
not theme: Oxide boots onto a **start page** (welcome card, recents,
Browse), while AD boots straight into the **design space** (menu bar,
dock panels, empty canvas, status bar) with its Home page reachable as
a surface.

AD26 users never see a start page — their muscle memory includes
"the app opens ready to draw." A start page is a new learning surface,
which is exactly what the seamless-UX goal forbids.

## Decision

**Make the post-boot state the design space.** Concretely:

1. Boot lands on the empty design space (menu bar, Altium dock preset,
   canvas, status bar) — the `coldstart` composite's subject becomes
   the design space itself.
2. The start page content (recents, Browse, first-run tour) moves to
   a **Welcome overlay** offered once on first launch and reachable
   from File ▸ Welcome — recents stay one-click in the Projects panel
   empty state (Phase 3.2, unchanged).
3. The first-run tour card keeps its bottom-right position on first
   launch (it already overlays the design space).

## Consequences

- The design-space composite should drop toward the PCB-editor pair's
  ~20 range once the layout matches; the residual is theme/typography
  (ADR-0005).
- Users with no document open see empty panels — AD behaves the same,
  and the Projects panel's recent-files rows are the one-click reopen.
- Cost: the boot-time "what do I open?" moment loses its dedicated
  screen; mitigated by the Welcome overlay + recents.
