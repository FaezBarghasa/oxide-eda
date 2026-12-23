# PRODUCT.md — Oxide-EDA

## Mission
Oxide-EDA is an offline-first, local-first, GPU-accelerated electronic design automation (EDA) suite built in Rust (`iced 0.14` + `wgpu 27`), designed to deliver Altium Designer 2026 workflow parity and surpass both KiCad 10 and Altium Designer 2026 in native speed, zero cloud lock-in, full 5-stage PCB reverse engineering, and hardware/firmware/RF co-design.

## Target Personas
- **Embedded & Systems Engineers**: Designing multi-layer PCBs with STM32/ESP32/RP2040 MCUs, needing live pinmux cross-verification, firmware-in-the-loop (QEMU) co-simulation, and offline-resilient BOM/supply-chain workflows.
- **High-Speed & RF Hardware Engineers**: Needing interactive `LookAhead` routing, differential pairs, impedance-controlled stackups, and PRBS-7 / eye-diagram RF simulation.
- **Manufacturing & Release Teams**: Requiring deterministic `Draftsman` assembly/fabrication drawings, `OutJob` (Gerber X2, Excellon, IPC-2581, STEP, BOM), and `ProjectReleaser` stage-gate bundles.

## Core Principles
1. **Offline-First & Zero Telemetry**: Every core workflow (schematic, PCB, DRC, ActiveBOM, Draftsman, OutJob, local AI) runs 100% locally.
2. **Single-Binary Native Speed**: Pure Rust + `wgpu` rendering with `iced::widget::lazy` memoization for 500+ component sheets.
3. **Full Format Interoperability**: High-fidelity import/export for Altium (`.PcbDoc`, `.SchDoc`) and KiCad formats.

## Wontfix Ledger (recorded 2026-12-22, seamless-UX plan S9)

Decisions audits should stop re-flagging. Full rationale:
`docs/architecture/adr-0003..0008`.

| Surface | Disposition |
|---|---|
| Connected Workspace / Altium 365 (sign-in, cloud share, snapshots, managed sync) | **Wontfix** — offline-first (principle 1); local equivalents built: git History, vault part-requests, OutJob, Releaser. ADR-0008 |
| Design sharing (cloud) | **Wontfix** — local-first; projects + git carry the team workflow |
| DelphiScript / VBScript language | **Wontfix** — Repl panel + MCP + the command catalog are the scripting parity story. ADR-0007 |
| Touch controls | **Wontfix** — desktop-first app |
| Installation / licensing manager | **Wontfix** — single binary; `installer/` covers packaging |
| Zuken CR-5000 / Xpedition xDX import | **Honest-unsupported** — no public spec in tree; legacy-import returns the reason, never a fake parse |
| EAGLE `.brd` import | **Implemented (2026-12-24)** — `oxide-legacy-import` EAGLE-XML subset parser (elements → footprints, signal wires → segments); binary Allegro `.brd` stays honest-unsupported |
| Project Packager | **Implemented (2026-12-24)** — project-root context menu bundles design files into `<name>.pack/` + manifest (was the disabled "(v4.2)" stub) |
| Rooms · barcodes · layout replication · printed electronics · multi-channel rooms · item-manager depth · design refactoring · custom command editor | **P2 follow-ups** (plan §S5) — gaps, not absences; each names its slice in the PCB panel empty states or `features.md` |

