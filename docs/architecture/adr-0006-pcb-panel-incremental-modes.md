# ADR-0006 — PCB panel: incremental 3→13 modes

**Date:** 2026-12-22 · **Status:** accepted (shipped with S2) · **Gate:** G4

## Context

AD's **PCB** panel is one panel with thirteen modes (Nets, Components,
xSignals, From-To, SplitPlane, DiffPair, Polygons, HoleSize,
3DModels, StructureClasses, LayerStackRegions, Unions,
PadViaTemplates). Building all thirteen before shipping anything
delays the habit surface; building only some leaves the dropdown
incomplete.

## Decision

**Ship the hub with all thirteen mode entries; fill contents
incrementally, honestly.**

1. `PanelKind::Pcb` + the mode dropdown ship together (S2) — the AD
   user's *first* interaction (open Panels ▸ PCB, see the mode list)
   matches AD immediately.
2. Modes whose objects exist on the board (Nets, Components, Polygons,
   HoleSize, 3DModels, StructureClasses, LayerStackRegions, From-To,
   SplitPlane, DiffPair) render real rows from the `PcbPanelData`
   snapshot.
3. Modes whose objects land in later slices (xSignals S4.9, Unions
   S5.3, PadViaTemplates S5.1) render an **empty state naming the
   slice** — never a fake list.

## Consequences

- The panel is useful on day one (Nets/Components/Polygons cover most
  daily browsing).
- Empty states are honest and self-documenting; each names its slice,
  so the gap table doubles as the roadmap.
- Row click → select + camera focus works for every object-bearing
  mode (AD's panel semantics: the list drives the canvas).
