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
