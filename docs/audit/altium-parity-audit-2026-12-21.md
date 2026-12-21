# Altium Designer Parity Audit — 2026-12-21

> **Scope:** verify Oxide-EDA against the two reference corpora in-tree:
> `reference/reference-pics/` (6,817 Altium screenshots, icons, GIFs, videos)
> and `reference/reference-docs/` (423 Altium documentation pages + index).
> **Method:** programmatic verification of both corpora (decode, magic bytes,
> duplicates, link integrity) + code-surface greps across all 38 crates,
> `docs/COMMANDS.md` (205 shipped commands), the 39-file panel inventory in
> `crates/oxide-app/src/panels/`, and the 34 `.rcs` UI-catalog files.
> **Caveat:** this audit model has no vision input — pics were verified by
> metadata and decode checks, not by eyeballing pixels. Visual layout parity
> (panel placement, dialog chrome) remains a manual follow-up.

---

## 1. Reference-corpus verification

### 1.1 `reference/reference-pics/` — 6,817 files, ~256 MB

| Check | Result |
|---|---|
| Raster decodability (PIL) | 6,732/6,761 decode; the 28 failures are all `.svg` (vector — PIL doesn't parse SVG; expected) |
| Extension ↔ content mismatches | **53 files** carry the wrong extension (e.g. `*.jpg` containing GIF87a/89a data, `*.jpg.webp` containing PNG, `AD25.PNG.webp` is a PNG). Harmless for lenient loaders, fatal for strict ones — normalize before any tooling assumes format-by-extension |
| Duplicates | **83 hash-identical groups → 109 redundant files** (mostly `Btn_*.webp` toolbar icons re-saved under different names) |
| Tiny/stub files | 646 files < 300 B — small toolbar/status icons; all decode |
| Media | 5 `.mp4` (all valid `ftyp`), 1 `.pdf` (valid `%PDF`) |
| Doc→pic link integrity | 7,556 local image refs across docs: **7,511 resolve**, 45 missing — of which ~20 are `data:image/gif;base64` placeholders or literal `null` links inside the docs themselves (e.g. `preferences/system.md` links `null`), not missing pics |
| Topic coverage | cam-manufacture 698, schematic 398, PCB 275, panels/UX 275, harness/multi-board 237, ActiveBOM 88, lib/scripting 86, simulation 58, 3D 12 |

**Verdict:** the pic corpus is sound as a reference; 53 extension mismatches and
109 duplicates are the only cleanup items.

### 1.2 `reference/reference-docs/` — 423 pages, 13 MB

- 363 of 423 pages embed reference-pics (good doc↔pic coupling).
- No empty pages; every page has an H1.
- Top-level domains: `pcb/` (30+ subpages incl. `design-rule-types/`, `high-speed-design/`, `drc/`, `3d-bodies/`), `schematic/` (25 subpages), `sch-pcb/` (8), `preparing-for-manufacture/`, `analyzing-pcb/` (SI/PI/CoDesigner), `circuit-simulation/`, `activebom/`, `harness-design/`, `multi-board-design/`, `draftsman/`, `scripting/`, `quicknav/`, `preferences/` (12), `design-tools-interfacing/` (21 import/export formats), `query-language.md`, `shortcut-keys/`.

---

## 2. Parity matrix

Status key: ✅ shipped & user-reachable · 🟡 partial (engine or panel exists, exposure incomplete) · 🔴 missing · 🔵 divergent-by-design.

### 2.1 Schematic domain (`schematic.md`, 25 subpages)

| Altium feature | Status | Evidence |
|---|---|---|
| Wire / bus / net labels / ports / power symbols / off-sheet connectors | ✅ | `place_wire`, `place_bus`, `place_net_label`, `place_port`, `place_power_symbol`, `place_off_sheet_connector` in COMMANDS.md |
| Hierarchical & multi-sheet design, sheet symbols, sheet entries | ✅ | `place_sheet_symbol`, `place_sheet_entry`, `navigate_up_hierarchy`, sheet nav commands |
| Buses & signal harnesses | 🟡 | `place_signal_harness`, `place_harness_entry`, `place_harness_connector` commands + `harness.rs` + `harness_panel_test.rs`; B8 design incomplete (MASTER_IMPLEMENTATION_PLAN) |
| Differential pairs | ✅ | `place_diff_pair` command; 69 files reference diff pairs |
| Annotation | ✅ | 4 modes, review-and-confirm dialog, `reset_designators`, `force_annotate_all` |
| ERC | ✅ | **20 `RuleKind` variants** (`oxide-erc/src/lib.rs`) — note README still says "11 rules" (stale, see §3) |
| Design reuse / snippets | ✅ | `place_reuse_block`, `place_design_block`, `place_blanket` |
| Templates, directives (No-ERC, Compile Mask), text objects | ✅ | `place_compile_mask_directive`, `place_generic_no_erc_directive`, text commands |
| Multi-channel design | 🟡 | reuse blocks cover the mechanism; no dedicated multi-channel doc surface |
| Item Manager | 🔴 | 0 hits — no item-management surface |
| Part Requests | 🔴 | 0 hits |
| Design refactoring | 🟡 | 54 files mention refactor (engine-side), no UI command |
| Searching/placing components | ✅ | Components panel + search + Library Browser + Pick Symbol/Footprint |

### 2.2 PCB domain (`pcb.md`, 30+ subpages)

| Altium feature | Status | Evidence |
|---|---|---|
| PCB editor + interactive routing + push-and-shove | ✅ | live in `pcb_canvas.rs` (`InteractiveRouter`, `RoutingMode::PushAndShove`); ROADMAP §2 confirms; 45 router tests |
| Autorouter (ActiveRoute/Situs) | ✅ | `TopologicalAutorouter` callable from `menu/route.rs` |
| DRC + design rules + constraints manager | ✅ | `drc.rs` + `rules_wizard.rs` panels, `oxide-rules` (`manager.rs`, `dru.rs`, `scope.rs`, `incremental.rs`) |
| Query language / query builder | 🟡 | `oxide-rules/src/query_dsl.rs` covers 6 primitive types (Track/Via/Pad/Footprint/Zone/Text) with AND/OR/comparison/wildcard; Altium's full query-function library is far larger |
| Layer stack manager | ✅ | `layer_stack.rs` panel; `MAX_SIGNAL_LAYERS = 128` + `MAX_PLANE_LAYERS = 16` (`oxide-types`) — but `oxide-physics/stackup.rs` says 32 (§3 contradiction) |
| Board shape / reentrant boards | ✅ | 8 files; `defining-board-shape` parity via canvas |
| High-speed: length tuning / meander | 🟡 | `generate_meander_with_params`, clothoid meander tests in `pcb_canvas.rs`; 114 tuning hits; no interactive length-tuning command in COMMANDS.md yet |
| High-speed: diff pairs, impedance profiles | ✅ | `place_diff_pair`; `oxide-rf` (`impedance.rs`, `s_param.rs`, `eye_diagram.rs`, `ber.rs`) + `oxide-physics/impedance.rs` |
| HDI / microvias | 🟡 | `oxide-physics/hdi.rs`, 7 microvia files; no HDI-class stackup UI |
| Blind/buried vias | 🟡 | 5 files; geometry exists, no via-type picker surfaced |
| Backdrilling | 🟡 | `oxide-physics/backdrill.rs`; no Excellon backdrill output verified |
| Via-in-pad / VIPPO | 🔴 | single comment mention in `menu/route.rs`; no rule or geometry |
| Rigid-flex | 🟡 | `oxide-physics/kinematics.rs` + `strain.rs`, `flex_substacks_test.rs`, `Manage Bends…` command; full bend animation/DRC incomplete |
| Copper pour / regions / split planes | 🟡 | 111 pour/region hits engine-side; polygon-edit UI partial |
| Teardrops | 🟡 | 11 files (engine), no menu command |
| Testpoints | 🟡 | 20 files; no dedicated "add testpoint" command |
| Panelization + copper thieving | ✅ | `oxide-output/panelization.rs` (V-scoring, mouse-bites, `ThievingGrid`) |
| Silkscreen / courtyard / embedded components / barcodes-logos | ✅/🟡 | silk 87 files, courtyard 56; embedded components 🔴 (0 hits), barcode/logo 🟡 (7) |
| Grids, snap system, cursor snap | ✅ | grid picker/cycle commands, `cycle_snap_grid_*`, 410 grid/snap files |
| 3D viewer / 3D bodies / STEP | ✅ | `EditorMode::View3d` + `mesh_3d_viewport_test` + orbit p99 CI gate; `oxide-3d-model-importer` (STEP/GLB/GLTF/VRML) |
| Health check / Board Insight | 🟡 | `health_check_test.rs` + `properties.rs` "Board Insight / Health Check (F5)" section |
| Pin/gate swap | ✅ | `pin_swap.rs` panel + 22 files |
| Cross-probing / cross-select | ✅ | `net_highlight_cross_select_test.rs`, 9 files |
| FPGA pin mapper | 🟡 | `oxide-mcu/pin_bridge.rs`; no UI mapper |
| Length matching GUI (accordion/trombone) | 🟡 | trombone 8 files, meander 92 — engine only |

### 2.3 Sch↔PCB (`sch-pcb.md`, 8 pages)

| Altium feature | Status | Evidence |
|---|---|---|
| Keep in sync / ECO (forward) | ✅ | `keep_sync_eco_test.rs`; `Design » Update PCB Document from Schematic (ECO)` lands real Add/Remove/Update |
| Reverse diff (PCB→SCH comparator) | 🔵 | `oxide_net::eco` has no `diff_pcb_to_schematic` — documented one-way ECO (test says so explicitly) |
| Net highlight color / F5 palette | ✅ | `palette.rs` panel, net-color commands |
| Navigator panel | 🟡 | `quicknav.rs` panel exists; Altium's Navigator (sheet/object tree) partial |
| Classes (net/class rules) | ✅ | 39 net-class files, `oxide-rules/domains.rs` |

### 2.4 Manufacture (`preparing-for-manufacture/`)

| Altium feature | Status | Evidence |
|---|---|---|
| CAM editor (Camtastic) | 🟡 | `oxide-cam-re` (Gerber/Excellon/ODB++/IPC-D-356 intake) — ROADMAP says Phase 1 **in progress** |
| Output jobs | 🟡 | `outjob.rs` engine; surfaced via `altium_panels.rs`/`messages.rs`, no dedicated OutJob editor |
| Design release / stage gates | 🟡 | `releaser_panel.rs` — "ERC/DRC Gate → OutJob → Package Release" stage-gate panel exists |
| Gerber / Excellon / NC Drill / ODB++ / IPC-2581 / IPC-D-356 | ✅ | `oxide-output`: `gerber/`, `drill/`, `obpp.rs`, `ipc2581.rs`, `matrix.rs`, `mcad_bundle.rs`; `oxide-cam-re`: all five readers |
| DXF / DWG / CDR / assembly & fab drawings | 🟡 | `dxf/`, `dwg/`, `cdr/`, `assembly/`, `draftsman/` modules exist in `oxide-output` |
| Single-click ordering (AltiumADE) | 🔴 | 0 hits |
| Pick-and-place / CPL | ✅ | 13 files |

### 2.5 Analysis & simulation (`analyzing-pcb/`, `circuit-simulation/`)

| Altium feature | Status | Evidence |
|---|---|---|
| SPICE / MNA simulation | ✅ engine, 🟡 GUI | `oxide-sim` (MNA, `aeda_spice.rs`, analysis/deck) + `simulation_dashboard` + waveform panel + `Run SPICE simulation` command; B6 marks GUI exposure incomplete |
| SI: eye diagrams, S-parameters, BER | ✅ engine | `oxide-rf` (`eye_diagram.rs`, `s_param.rs`, `ber.rs`, `channel.rs`, `modulation.rs`, `constellation.rs`) |
| PI: PDN / IR drop | 🟡 | `oxide-rf/pdn.rs` + 16 PDN files; no interactive PDN analyzer UI |
| Ansys CoDesigner | 🔴 | 0 hits (the 2 "codesign" hits are the CRDT collab module, not CoDesigner) |
| HyperLynx / Specctra export | 🔴 | 1 incidental hit |
| MCU firmware co-simulation (Proteus VSM equiv.) | ✅ engine | `oxide-mcu` (`qemu.rs`, `cpu.rs`, `peripheral/`, `storage/`, `pin_bridge.rs`) + `mcu_console` panel |
| Mixed-signal co-sim | ✅ engine | `oxide-cosim` (`mixed_signal.rs`, `orchestrator.rs`, `fpga_bridge.rs`) |

### 2.6 BOM, libraries, harness, multi-board, Draftsman

| Altium feature | Status | Evidence |
|---|---|---|
| ActiveBOM + solutions + supply chain | 🟡 | `active_bom_panel.rs` + `oxide-bom` + DigiKey/Mouser/LCSC/JLCPCB adapters; pricing-refresh stubs are TODO (B10); `distributor_settings_mouser_flow_test.rs` exists |
| BOM CoDesign | 🔴 | 0 hits (vs `activebom/bom-codesign.md`) |
| Component libraries (`.snxsym`, SchLib/PcbLib/IntLib import) | ✅ | `library.rs` panel, `oxide-library`, `oxide-library-server` (db/locks/routes), importer covers `.schlib/.pcblib/.intlib` |
| Library sharing / vault | 🟡 | 14 vault/library-server files; server crate exists |
| Harness design (wiring diagram, formboard, manufacturing drawing) | 🟡 | `oxide-net/harness.rs` + harness panel + test; B8 design incomplete |
| Multi-board design (logical system + physical assembly) | 🔴 | **0 hits** — entire `multi-board-design/` doc domain (237 pics) has no Oxide counterpart |
| Draftsman (drawing docs, GDT, drill tables, views) | 🟡 | `oxide-output/src/draftsman/` (`gdt.rs`, `drill_table.rs`, `dag_links.rs`) + `paper.rs` panel + `.snxdraft` docs; no full drawing-view editor |

### 2.7 Environment, scripting, workflow

| Altium feature | Status | Evidence |
|---|---|---|
| Preferences (12 categories) | ✅ | `crates/oxide-app/src/preferences/` |
| Keyboard shortcuts (Altium + Classic profiles) | ✅ | `keymap/catalog/` (5 modules), `KEYBOARD_SHORTCUTS.md`, configurable profiles |
| Command surface | 🟡 | **205 commands shipped** vs Altium's **3,017** decompiled from 34 `.rcs` files — the catalog is the parity backlog; `bridge.rs` pins unmapped ids |
| Scripting (DelphiScript/VBScript/ScriptIt) | 🔵 | Oxide: catalog-driven **REPL panel** (`repl.rs`, agent-native) + **WASM plugin host** (`plugins.rs`, wasmtime) + MCP tool surface. Different philosophy, same automation goal; B9 = no general scripting *language* yet |
| Connected Workspace / Altium 365 | 🔵/🟡 | Pro-edition cloud PLM (roadmap v5.x); offline-first CRDT collab (`oxide-types/codesign.rs`) is the divergent answer today |
| Version control | 🔵 | git-native `.snx*` TOML+TSV (line-diffable) instead of SVN/integrated VCS |
| Project options / history / projects panel | ✅ | `project_options_panel.rs`, `history.rs`, `projects.rs` |
| Document commenting | 🟡 | 83 comment files engine-side; no comment-thread UI panel found |
| Design review workflow | 🟡 | AiDiff accept-flow + CRDT merge cover the mechanics; no review UI |
| Project packager | 🟡 | 3 files; `mcad_bundle.rs` output exists |
| Installation/extension management | 🔵 | N/A — desktop binary, no extension marketplace yet |
| Design requirements | 🟡 | 15 files; no requirements manager UI |
| Importers: KiCad | 🔵 | external companion tool (`oxide-kicad-import`, GPL-3.0) |
| Importers: PADS ASCII / PCAD / Cadstar | ✅ | `oxide-legacy-import` (`import_pads_ascii`, `import_pcad_ascii`, `import_cadstar_archive`) |
| Importers: Allegro/Eagle/OrCAD/XDX/Xpedition/CR-5000/LTspice | 🟡 | `oxide-sexpr-importer` (sexpr project/sch/pcb) + 46 incidental format hits; per-format coverage unverified beyond PADS/PCAD/Cadstar/KiCad |
| Niche: touch / printed electronics / wire bonding / 3D-MID | 🔴 | all four explicitly **deferred** with recorded reasons (`docs/NICHE_CAPABILITIES.md`, decided 2026-12-20) |

---

## 3. Discrepancies found (docs vs code vs README)

1. **Two `MAX_SIGNAL_LAYERS` constants.** `oxide-types/src/lib.rs:47` says **128**,
   `oxide-physics/src/stackup.rs:58` says **32**. ROADMAP §2 claims 128,
   MASTER_IMPLEMENTATION_PLAN B5 claims 32. Pick one source of truth.
2. **README "ERC — 11 Altium-style rules"** is stale: `RuleKind` now has **20**
   variants (B4 expansion landed). The Features section describes v0.7-era counts.
3. **README roadmap table still gates "full PCB editor" at v2.2** (lines 159, 280)
   while the status block and ROADMAP §2 say PCB editing **ships in v26.12.0**.
   B1 is marked ✅ resolved, but the README table was not updated — residual contradiction.
4. **CHANGELOG debt:** latest CHANGELOG section is 0.15.0 while v26.11/v26.12
   release sections are pending (ROADMAP §2 admits this).
5. **53 pic files with wrong extensions** + **109 duplicate files** in
   `reference/reference-pics/` — cleanup before any strict-format tooling runs.
6. **`v0.12.0` never existed** as a release (ROADMAP §2 known gap);
   `CLEANROOM_REWRITE_PLAN.md` still says "Pending" and is wrong.
7. **Altium command catalog (3,017) vs shipped (205):** the largest structural
   parity gap. `bridge.rs` pins the unmapped set; the gap should be tracked as a
   shrinking budget, not prose.

---

## 4. Top gaps, ranked by leverage

| # | Gap | Altium docs domain | Nearest Oxide asset |
|---|---|---|---|
| 1 | **Multi-board design** (logical system + physical assembly) | `multi-board-design/` (237 pics) | none — 0 hits |
| 2 | **Interactive length-tuning UI** (accordion/trombone drag) | `pcb/high-speed-design/` | `generate_meander_with_params` engine |
| 3 | **Part Requests + Item Manager** | `schematic/part-requests.md`, `item-manager.md` | none |
| 4 | **Query-language breadth** (full query functions) | `query-language.md` | `query_dsl.rs` (6 primitive types) |
| 5 | **Simulation GUI exposure** (run analysis → waveform in-app) | `circuit-simulation/` | `simulation_dashboard` + full engines (B6 🟡) |
| 6 | **ActiveBOM pricing lifecycle** (wire the TODO stubs) | `activebom/` | distributor adapters exist |
| 7 | **Altium write-back** (bidirectional `.PcbDoc`/`.SchDoc`) | `design-tools-interfacing/` | one-way importer only (B11 🟡) |
| 8 | **Via-in-pad / VIPPO rules, embedded components, teardrop UI, testpoint command** | `pcb/` subpages | engine fragments only |
| 9 | **Ansys CoDesigner / HyperLynx / Specctra interop** | `analyzing-pcb/ansys-codesigner.md` | none |
| 10 | **CAM editor completion** (Camtastic-grade intake is Phase 1, in progress) | `preparing-for-manufacture/cam/` | `oxide-cam-re` |

---

## 5. What parity *does* look like (strengths to protect)

- **205 commands with two shipped keymap profiles** (Altium + Classic) and a
  generated, drift-checked `COMMANDS.md` — the command surface is machine-verified.
- **39 panel files** mirroring Altium's panel system (Properties, DRC, Rules
  wizard, Layer stack, Variants, Pin swap, Harness, MCU console, Waveform,
  QuickNav, ActiveBOM, Releaser, REPL, Copilot, Telecom…).
- **Divergence-by-design that is documented, not accidental:** git-native
  formats, offline CRDT collab, WASM plugins + MCP + REPL instead of
  DelphiScript, external KiCad companion importer. Each has a recorded reason.
- **3D viewer with a p99 CI gate**, 20 ERC rules, push-and-shove routing with
  45 tests, meander/clothoid tuning engine, thieving/V-scoring panelization —
  the hard-engine claims are real code, not README fiction.