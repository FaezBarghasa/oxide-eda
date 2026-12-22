# KiCad 10 — Reverse-Engineered Surface (the "better than KiCad" evidence base)

> **Date:** 2026-12-16 · **Subject:** KiCad **10.0.9** (system-installed: `/bin/kicad`,
> `kicad-cli`, `pcbnew`, `eeschema`) — the open-source incumbent Oxide must beat.
> **Method:** perfect-clone loop applied to an *open* target — every surface below is
> observed from the installed artifact (CLI help, scripting tree, schemas, demos), not
> from docs alone. KiCad's source *is* the behavior spec; no Ghidra needed.
> **Companion:** `REVIEW.md` (comparison table), `PLAN.md` (phases that close each gap).

---

## 1. KiCad's headless action surface (`kicad-cli`)

KiCad ships a complete CLI twin of its GUI — the Hardware-as-Code surface Oxide's
master roadmap claims as a differentiator. Observed subcommand tree:

| Group | Subcommands | Notes |
|---|---|---|
| `pcb drc` | DRC → report | Oxide: `oxide-cli drc` (**3.5 ms vs 1.6–2.3 s**, bench) |
| `pcb export` | **16 formats**: `3dpdf`, `brep`, `drill`, `dxf`, `gencad`, `gerbers`, `glb`, `ipc2581`, `ipcd356`, `odb`, `pdf`, `ply`, `pos`, `ps`, `stats` (+ `hpgl` retired in 10.0) | Oxide: Gerber/Excellon/PnP/IPC-2581/ODB++/STEP-BREP/DXF/DWG/CBR/CDR/DWT/Draftsman |
| `pcb render` | **Headless 3D → PNG/JPEG**: `--variant`, `--quality basic/high/user/job_settings`, `--use-board-stackup-colors`, `--floor` (floor+shadows+post), `--perspective`, `--zoom/--pan/--pivot/--rotate`, light rig colors | **Oxide: TODO string.** KiCad renders 3D from the command line, with design variants |
| `pcb import` | Non-KiCad PCB → KiCad format (incl. Altium) | Bench: 1.109 s / 247 MB vs Oxide 0.010 s / 13.6 MB (but Oxide drops vias+zones) |
| `sch erc` / `sch export` | ERC → report; netlist/PDF/BOM export | Oxide: ERC live + headless |
| `fp` / `sym` | export (svg), upgrade (format migration) | Format-upgrade as a first-class CLI op |
| `jobset run` | Run an output-job file | Oxide: `oxide-cli outjob` (.snxoutjob) |

**Oxide CLI ops KiCad lacks:** `check` (holistic CI gate: ERC+DRC+stackup+BOM-drift),
`panel` (panelization w/ rails/tooling/V-scores), `bom` (golden-spec drift assertion),
`mcp` + `utcp` (agent protocol servers), `altium-catalog` (search/audit the 3,004-command
`.rcs` catalog). **The agent-native CLI is real and unclaimed — protect it.**

## 2. KiCad's scripting & plugin surface

- **`kicad_pyshell`** — a Python REPL into the *running* editor. Humans script live.
- **Plugin contract:** `pcbnew.FootprintWizardPlugin` base class
  (`scripting/plugins/FootprintWizardBase.py`) — wizards inherit `GetValue()`,
  `GenerateParameterList()`, `CheckParameters()` + drawing helpers + transform stack.
  Shipped wizards: `bga_wizard`, `qfn_wizard`, `qfp_wizard`, `FPC_wizard`,
  `circular_pad_array_wizard`, `microMatch_connectors`, `mutualcap_button_wizard`,
  `kicad_qrcode`, `arc_test`. Oxide has `footprint_wizard.rs` — the contract to mirror
  is: *typed parameters → generated footprint, checkable before commit*.
- **BOM scripting:** 5+ stock BOM variants (grouped-by-value, grouped-by-value+fp,
  grouped-extra, sorted-by-ref, HTML) — BOM output is script-shaped, not hard-coded.
- **PCM v2** (`schemas/pcm.v2.schema.json`): **Plugin & Content Manager** — a real
  package manager for plugins *and content* (libraries, 3D models), with repository +
  package metadata schema. KiCad's ecosystem story is a package manager, not a store.
- **Schemas:** `api.v1.schema.json`, remote-provider/symbol manifests — file formats are
  JSON-Schema-validated. Hardware-as-Code CI can validate PRs against schemas.

## 3. KiCad's rules DSL (`.kicad_dru`)

Per-board, expression-driven design rules (observed in `jetson-agx-thor-baseboard`):

```
(rule "(85_ohm_inner"
  (layer inner)
  (condition "(A.NetClass == '85Ohm-diff*')")
  (constraint track_width (opt 0.15mm))
  (constraint diff_pair_gap (opt 0.125mm)))
```

Scoped by layer, conditioned by net-class glob, impedance-derived widths/gaps.
Oxide: `assets/rules.default.toml` + `oxide-erc-dsl` (1,360 LOC, 3 tests). **Gap:**
Oxide rules are config, not expression DSL. Phase 4 must add condition/expression
parity or KiCad wins the rules-editing muscle memory.

## 4. KiCad's demo corpus (18 boards — the test corpus Oxide should adopt)

| Demo | Scale signal | What it tests |
|---|---|---|
| `jetson-agx-thor-baseboard` | **81 MB** `.kicad_pcb`, 3,269 vias, 604 zones | Extreme scale, single-file s-expr parse |
| `vme-wren` | 67 MB | VME bus board, large zones |
| `cm5_minima` | 445 vias, 18 zones | Compute-module core board |
| `complex_hierarchy` | 168 zones | Hierarchical schematic + zones |
| `multichannel` | — | Multi-channel repeat structure |
| `microwave` | 84 KB | RF/microwave layout |
| `simulation`, `python_scripts_examples`, `tiny_tapeout`, `video`, `openair-max`, … | — | Sim, scripting, tapeout, video, open-air |

**Action:** adopt `jetson-agx-thor-baseboard` (81 MB) + `complex_hierarchy` (168 zones)
as Oxide extreme-scale + hierarchy import benches alongside the existing
oberon8/strata/titan spine boards. KiCad parses 81 MB s-expressions; Oxide's
`.snx*` TOML+TSV must beat that parse *and* the KiCad-exported copy of the same board.

## 5. Format observations (`.kicad_pcb` = version `20241229`)

- S-expression, human-readable, generator-stamped (`(generator "pcbnew")`,
  `(generator_version "9.0")`) — provenance in the file itself.
- Layer table is positional+named (`(0 "F.Cu" signal)` …) with user layers;
  Oxide's layer model (`oxide-types`) must round-trip KiCad's user-layer semantics.
- `(legacy_teardrops no)` — teardrops are a board-level flag; Oxide router has corner
  modes; teardrop generation is a candidate parity item for Phase 2.
- KiCad 10 format version is a *date* (`20241229`) — migrations are `upgrade` ops.
  Oxide `.snx*` should stamp version + generator the same way.

## 6. Verdict — what "better than KiCad" concretely means

| KiCad advantage (observed) | Oxide counter-move (phase) |
|---|---|
| Headless 3D `render` w/ variants, stackup colors, floor/shadows | **P1**: wgpu 3D pipeline; CLI `oxide-cli render` parity *including `--variant`* — then exceed: interactive 3D, MID, rigid-flex (KiCad has none) |
| Python plugins + pyshell + PCM package manager | **P8**: WASM/MCP plugin API — agent-first where KiCad is human-first; PCM-parity package registry; FootprintWizardBase contract → `footprint_wizard.rs` typed params |
| `.kicad_dru` expression DSL | **P4**: condition/expression rules in `oxide-erc-dsl`; layer+netclass scoping parity |
| 16 export formats incl. gencad/ipcd356/ply/3dpdf/stats | **P6**: output matrix parity check; add `stats` report; gencad/ipcd356 only if a user asks (evidence, not inventory) |
| 18-board demo corpus | **P0/P2**: adopt jetson (81 MB) + complex_hierarchy as import/scale benches |
| Format `upgrade` migrations | **P0.4**: `.snx*` version stamp + migration ops (format already has envelope) |
| Variants end-to-end (`--variant` in render) | **P4/P6**: `variants.rs` panel → outjob/render variant plumbing |
| Schemas validate files | **P8**: ship `.snx*` JSON Schema; CI validates PR payloads |
| ngSpice simulation | **P3**: MNA engine + probe/waveform UI beats ngSpice on architecture (PSpice deck export for cross-check) |
| GPL + giant community libraries | Unchangeable; Oxide counters with Apache-2.0 + git-native libs + 4 distributor adapters |

**Where Oxide already beats KiCad today (protect in CI):** DRC latency (400×),
import latency (111×) *once vias/zones land*, RSS (350×), git-diffable formats,
agent CLIs (`mcp`/`utcp`/`altium-catalog`), `check` CI gate, `panel` panelization,
BOM golden-drift, ~2,600 tests, headless GUI widget-tree simulation.