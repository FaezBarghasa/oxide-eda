# Oxide EDA Canonical 18-File `.ox*` Format Specification (AEDA v2.0)

**Status:** Active (`S0.4` / `S4.1` / `aspect` sharding) · **Header:** `#!aeda/2 kind=<ext> u=100um`

All native Oxide EDA saves use exclusively the 18 plain-text, Git-diffable `.ox*` extensions below (matching `crates/oxide-app/assets/icons/files/ox*.svg`). Foreign formats (Altium `.PcbDoc`/`.SchDoc`/`.PrjPcb`, S-expr libraries/rules, EasyEDA Std/Pro, Gerber X2, IPC-2581, ODB++, STEP) exist strictly at Import/Export boundaries.

## 1. The 18 Native Extensions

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
| 11 | `.oxsim` | Multiphysics Sim | Inline `@S` SPICE macromodels, `*.spice.oxsim`, `*.therm.oxsim`, `*.em.oxsim` |
| 12 | `.oxthm` | UI Theme | Reserved for editor UI themes (thermal sim lives in `*.therm.oxsim` & `.oxmat`) |
| 13 | `.oxcam` | CAM / OutputJob | Panelization, v-score/mouse-bites, Gerber X2, IPC-2581 Rev C, ODB++, PnP, PDF |
| 14 | `.oxtst` | Hardware Test | Testpoints, ICT/flying-probe coverage, electrical invariants, CI regression gates |
| 15 | `.oxbom` | Bill of Materials | Multi-variant BOM, grouped MPNs, alternates, DNP/Fitted, lifecycle/cost |
| 16 | `.oxmat` | Stackup & Materials | Z-stackup, copper thickness, `er`, `tan_d`, anisotropic thermal tensor (`k_xy`, `k_z`) |
| 17 | `.oxmod` | Hardware Module | Tier-1 module interface (`iface`) + topology (`topo`): ports, budgets, sub-instances |
| 18 | `.oxpkg` | Component Bundle | Content-addressed package bundle linking symbol/footprint/ratings/sim metadata |

> **Coexistence with `.oxide/`:** `oxide-eda` stores its Tier-0 shard index, Merkle ledger, and AI-training trajectories under **`.oxide/eda/`** (`index.json`, `ledger.json`, `trajectories.jsonl`) so it never collides with `oxide-embed`'s top-level `.oxide/manifest.json` and `.oxide/ledger.json`.
> **Git tracking (`git2`):** `LocalGitProjectAdapter::ensure_ox_tracking_files` configures LF endings for `*.ox*`, `.oxide/eda/*.json`, and `.oxide/eda/*.jsonl`, tracks source shards + `ledger.json` + `trajectories.jsonl`, and ignores the regenerable `.oxide/eda/index.json` cache.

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

## 4. Geometry & License-Boundary Reuse (P3)

- **`oxide-aeda::expand`** delegates 2D trace band offsetting (`offset_polyline_band_edges`, full-width `[w, w]`) and polygon signed area (`polygon_signed_area_mm2`) to `ocs_geom` (`MPL-2.0`, file-level copyleft, compatible with `Apache-2.0`).
- **`ocs_expr`** (`GPL-3.0-or-later`, `Plain | Length(i8) | Angle` only) is **not** linked into `oxide-aeda`; SI electrical/thermal dimensional analysis lives in `oxide-aeda::units`.
- **`ocs_constraints`** (`LGPL-2.1-or-later`) remains scoped to `pcb-geom`.
