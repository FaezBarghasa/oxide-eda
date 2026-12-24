# Oxide EDA Canonical 15-File `.ox*` Format Specification (AEDA v2.0)

**Status:** Active (`S0.4` / `S4.1`) · **Header:** `#!aeda/2 kind=<ext> u=100um`

All native Oxide EDA saves use exclusively the 15 plain-text, Git-diffable `.ox*` extensions below. Foreign formats (Altium `.PcbDoc`/`.SchDoc`/`.PrjPcb`, KiCad `.kicad_*`, Gerber X2, IPC-2581, ODB++, STEP) exist strictly at Import/Export boundaries.

## 1. The 15 Native Extensions

| # | Ext | Role | Primary Sections |
| :-: | :--- | :--- | :--- |
| 1 | `.oxprj` | Project Manifest | Metadata, hierarchy tree, documents, active variant, library mounts, `@H` root |
| 2 | `.oxsch` | Schematic Sheet | `@P` components, `@N` nets/buses/harnesses, ports, sheet symbols, NoERC |
| 3 | `.oxpcb` | PCB Layout | `@B` stackup, `@L` placements, `@T` tracks/arcs/PH/vias, `@Z` zones, rooms, `@SUBPCB` |
| 4 | `.oxlib` | Component Library | Unified manifest linking `.oxsym`, `.oxfpt`, `.oxdoc`, MPNs, supplier ranks |
| 5 | `.oxsym` | Schematic Symbol | Pins with 32-role ontology (`@F`), units, IEEE graphics, pin-swap groups |
| 6 | `.oxfpt` | Footprint (2D/3D) | 2D pads/stacks/courtyard/silk (`i64` nm) + 3D STEP transform & collision hull |
| 7 | `.oxdoc` | Component Doc | Datasheet URI + SHA-256 hash lock, revision, thermal/pinout notes, errata |
| 8 | `.oxnet` | Compiled Netlist | Flat + hierarchical netlist, bus expansion, diff-pairs, xSignals, UUIDv5 IDs |
| 9 | `.oxrul` | Design Rules | Constraint Manager v2 matrix (clearance, physical, electrical, Z-axis, query scopes) |
| 10 | `.oxgbr` | Gerber / Fab Snapshot | Apertures, layers, drills, net-tagged copper for CAM verify & Gerber X2 export |
| 11 | `.oxsim` | Electrical Sim | Inline `@S` SPICE macromodels, stimulus, `libngspice` config, `.meas` assertions |
| 12 | `.oxthm` | Thermal Sim | Power dissipation, copper/via thermal conductivity, BCs, IPC-2152 assertions |
| 13 | `.oxcam` | CAM / OutputJob | Panelization, v-score/mouse-bites, Gerber X2, IPC-2581 Rev C, ODB++, PnP, PDF |
| 14 | `.oxtst` | Hardware Test | Testpoints, ICT/flying-probe coverage, electrical invariants, CI regression gates |
| 15 | `.oxbom` | Bill of Materials | Multi-variant BOM, grouped MPNs, alternates, DNP/Fitted, lifecycle/cost |

## 2. Hierarchical Linked Sub-PCBs (`@SUBPCB`)

```text
@SUBPCB[N]{id|path|x|y|rot|side|stride|net_prefix|layer_map|hash}
```

- **Cycle Detection:** Strict DFS rejection on load before flattening or DRC.
- **Layer Mapping:** `layer_map` must map every active copper layer of the child `.oxpcb` to a compatible parent stackup layer.
- **Single Source of Truth:** Editing a child `.oxpcb` invalidates dependent parent instances via Merkle `@H` block hashes and SurrealDB v4 `links_subpcb` edges.
- **Flattening:** Manufacturing exports (`.oxgbr`, Gerber X2, IPC-2581, ODB++) flatten all `@SUBPCB` instances losslessly with transformed coordinates and prefixed net names.

## 3. Speed Save & Crash-Safe Auto-Save

- **Speed Save (`Ctrl+S`, target `< 5 ms` p99):** Merkle `@H` block-diff writes only changed blocks to `<file>.ox*.tmp`, calls `fsync`, and atomically renames over the target.
- **Auto-Save (target `< 200 µs` p99):** Committed `AedaDelta` batches append asynchronously to embedded SurrealDB (`SurrealKV`) at `.oxide/workspace.surrealkv/` (gitignored). Clean exit checkpoints; unclean exit triggers 1-click recovery.
