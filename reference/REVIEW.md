# Oxide-EDA — Brutal Honesty Review & Cross-Tool Comparison

> **Date:** 2026-12-15 · **Mode:** Linus (technical) + Ramsay (standards) + Bach (BS detection)
> **Method:** live GUI run on Wayland + headless widget-tree simulation (`iced_test::Simulator`)
> + full-workspace verification gates + crate-by-crate inventory + evidence from
> `reference/reference-pics/` (6,817 AD26 images), `reference/reference-docs/` (full AD26 doc tree),
> `reference/altium_linux/` (Ghidra-decompiled AD26 kernels), sibling projects `signex` and `sculta`.

---

## 1. Real-User GUI Review (what was actually done)

| Check | Result | Evidence |
|---|---|---|
| Live launch | ✅ App boots on Wayland, window opens, renders | `target/debug/oxide` → `RUNNING`, log shows `Oxide logging initialized` |
| Runtime warnings | ⚠️ 3 benign warnings | `Ignoring unknown button type:`, `VK_EXT_physical_device_drm` missing, `Re-initializing Gles context due to Wayland window` |
| Headless GUI widget-tree test | ✅ 4/4 pass | `widget_tree_real_user_test`: menus render with **zero `leaf_stub`s**, PCB tab mounts PCB Active Bar, routing commits a rule-checked trace, AI co-layout proposal commits |
| E2E lifecycle test | ✅ 1/1 pass | `real_user_e2e_gui_workflow_test`: schematic → forward-ECO → PCB → ratsnest → stackup impedance → DRC markers + cross-probe |
| `cargo check --workspace --all-targets` | ✅ clean | exit 0 |
| Single wgpu version | ✅ `wgpu v27.0.1` only | `cargo tree -i wgpu --depth 0` |
| `cargo fmt --check` | ❌ 1 diff | `crates/oxide-ai/src/altium_catalog.rs:74` (also carries a `refernces/` path typo) |
| Command registry golden | 📏 191 commands | `tests/golden/commands.json` |

**Verdict as a real user:** the app *runs*. It is not vaporware. A user can capture a
schematic, run ERC, push an ECO to PCB, route interactively with rule checking, see DRC
markers, cross-probe, export CAM. That is more than many "EDA in Rust" demos ever reach.
But the review below is where it stops being generous.

---

## 2. Brutal Findings (weighted; minimum-3 rule enforced — 11 found)

### 🔴 CRITICAL-1 — The 3D viewer is a paragraph of text. (weight 3)
> **2026-12-16 update:** substantially resolved. The PCB editor's interactive 3D
> viewport (hotkey '3') already shipped substrate + copper layers + pads + vias +
> real-time TriangleBvh clearance — the TODO string was footprint-editor-only.
> Now: the footprint preview carries an honest label, the wgpu mesh pipeline
> (`MeshPipeline` + stackup extrusion) ships, and headless `oxide-cli render`
> (KiCad `pcb render` parity subset) produces full-stackup PNGs in CI.
> Weight drops 3 → 1 (1.4 rigid-flex in-view + 1.5 MID remain).

`library/editor/footprint/preview3d.rs:232` renders the literal string
*"3D preview (iso) — TODO(v2.x): wgpu pipeline"*. Meanwhile the reference corpus proves
3D is not a garnish in AD26: `3D-MID_*`, `3DLayout_*`, `3DBody_*`, `3Dmovie.gif`,
rigid-flex bending, native clearance checking in folded enclosures. KiCad 9/10 ships a
real 3D viewer with board stackup, clearance check, and STEP export. Oxide's README
advertises "3D viewer" in the Community edition bullet. **It is a TODO string.**

### 🔴 CRITICAL-2 — The Altium importer is fast but blind. (weight 3)
`benchmark_results.json`: `.PcbDoc` import in **0.010 s** — reporting *"25 footprints,
476 tracks, **0 vias, 0 zones**"*. A board with no vias and no zones is a board with no
power plane integrity story. The headline "high-fidelity Altium import" is true for
flat two-layer demos and false for the 30-layer motherboards that are the stated
persona. Speed you can trust for the wrong data is still wrong data.

### 🔴 CRITICAL-3 — "Plugin system" is in the README and in no crate. (weight 3)
Bach mode: grep the workspace — there is no plugin crate, no plugin API, no plugin
loader. The Community edition bullet promises it; the v3.0 roadmap owns it. Either the
README overclaims today or the roadmap is fiction. (It is the README.) Same class of
offense: "Simulation" is sold as a Community feature while `oxide-sim`/`oxide-cosim`/
`oxide-mcu`/`oxide-rf` are engines **with no UI surface at all** — a SPICE engine nobody
can press a button on is an engine, not a feature.

### 🟠 HIGH-1 — 191 commands vs Altium's 1,202. Muscle memory is 16% covered. (weight 2)
`tests/golden/commands.json` = 191 commands. The decompiled AD26 `.rcs` catalog
(`reference/altium_linux/BEHAVIOR_SPEC.md`) = **3,017 entries / 1,202 unique commands**,
with `AdvPcb.rcs` alone defining 959. `docs/UX_REFERENCE_ALTIUM.md` opens with *"Altium
muscle memory is sacred"* — and the codebase currently honors 16% of it. The
`docs/audit/command-registry-action-surface-2026-07-25.md` audit already measured
1,239 message variants / 301 user-invokable; the ratchet test it proposes must become CI.

### 🟠 HIGH-2 — "Zero stubs" is true only where the test looks. (weight 2)
`test_widget_tree_menus_and_zero_stubs` asserts zero `leaf_stub(` in `menu_bar/view.rs` —
good. But the **Active Bars** still serve literal `"coming soon"` strings:
`library/editor/footprint/updates/active_bar.rs:68`, `pads_active_bar.rs:258,269`,
`library/messages/symbol.rs:49`, `oxide-widgets/src/active_bar/dropdown.rs:88`. The
footprint and symbol editors' primary toolbars are partially inert. A Ramsay-grade test
suite should assert *no inert control is user-visible*, not just "menus are clean".

### 🟠 HIGH-3 — Engine-heavy, UI-poor: five crates with no way to reach them. (weight 2)
`oxide-sim` (MNA + PSpice decks), `oxide-cosim` (12-state mixed-signal), `oxide-mcu`
(virtual ARM + peripherals, **6 tests**), `oxide-rf` (S-params, eye diagrams),
`oxide-compute` (WGSL GPU backends, **5 tests**) — all real math, almost all UI-less.
AD26's doc tree shows Simulation (75 pics), PDN Analyzer (88 pics), Circuit Simulation as
a QuickStart page. Oxide has the physics and hides it behind a library boundary.

### 🟠 HIGH-4 — `pcb-geom` is 317 LOC and the architecture rule says otherwise. (weight 2)
AGENTS.md declares `pcb-geom` the home of *pure geometry* (headless-testable, zero iced).
It contains 317 lines and 5 tests while geometry logic evidently lives elsewhere
(oxide-gfx, oxide-rules, oxide-renderer, oxide-app's canvas). Either the rule is aspirational
or the code is misplaced. A rule that the codebase quietly violates is a comment, not an
architecture.

### 🟡 MEDIUM-1 — The version axis drifted *again*. (weight 1)
README badge: **v1.5.0**. CHANGELOG latest: **0.15.0** (2026-07-23). ROADMAP.md §2:
"Latest tagged release **v0.16.0**". `docs/ROADMAP.md` itself documents that this exact
three-way disagreement broke the document once before ("read as fiction"). Five months of
CHANGELOG silence (Jul 23 → Dec 15) with ~100 commits since is a release-cadence smell.

### 🟡 MEDIUM-2 — `oxide-app` is 174,231 LOC in one crate. (weight 1)
938 tests in one crate, 37 panel modules, canvas + PCB + schematic + library editors +
preferences + keymap + dock + AI all in the same compilation unit. The changelog even
names a "god-file ratchet". Splitting is not cosmetic: compile times, test isolation, and
the pure-geometry rule all depend on it.

### 🟡 MEDIUM-3 — No pixel/screenshot regression. (weight 1)
`tests/golden/` holds `commands.json` only. The `capture/` dir says *"No target — build
from the request alone."* For a GUI whose entire value proposition is "Altium-quality
look", there is no visual regression net. `iced_test` supports deterministic snapshots;
the AD26 reference-pics corpus (458 panels, 356 dialogs) is a ready-made fidelity target
that nothing consumes automatically.

### ⚪ LOW-1 — Path typo shipped to trunk. (weight 0.5)
`crates/oxide-ai/src/altium_catalog.rs:74` falls back to `refernces/AltiumDesigner/...`
(`refernces`, not `references`). Cosmetic; it is the kind of thing `-D warnings` review
catches on day one.

### ⚪ LOW-2 — The project's own mandatory gate is red. (weight 0.5)
AGENTS.md §2 requires `cargo clippy -- -D warnings` before completing any task. Today it
**fails**: `oxide-renderer` trips `clippy::type_complexity`. Combined with the fmt diff
(LOW-1's file), the two cheapest gates in the ruleset are not green on trunk. A rule that
isn't run is a suggestion; a gate that's red at review time is a process leak.

**Weighted total: 3+3+3+2+2+2+2+1+1+1+0.5 = 20.5** — a strong product held back by
honesty gaps (claims ahead of code) rather than missing fundamentals.

---

## 3. Comparison — Oxide vs Altium Designer 26 vs KiCad 9/10

Legend: 🟢 shipped & real · 🟡 partial/engine-without-UI · 🔴 missing · 📏 measured

| Field | Altium 26 | KiCad 9/10 | Oxide-EDA | Verdict |
|---|---|---|---|---|
| **Schematic capture** | 🟢 deep (hierarchy, multi-channel, harness) | 🟢 deep | 🟢 deep + multi-window (iced::daemon), hierarchical sheets, annotation, pin matrix | **Parity+** (multi-window is a genuine win) |
| **PCB interactive routing** | 🟢 push-and-shove, LookAhead, length tuning | 🟢 strong (tuning, length matching) | 🟡 A*/Situs topo router + corner modes + push-and-shove in tests; no evidence of tuning workflow UI | KiCad/Altium ahead |
| **Zones / pours** | 🟢 polygon pours, re-pour on edit | 🟢 solid | 🔴 importer reports **0 zones**; no pour manager evidenced | Altium/KiCad ahead |
| **Vias / stitching** | 🟢 full | 🟢 full | 🔴 importer reports **0 vias** on real .PcbDoc | Altium/KiCad ahead |
| **DRC/ERC** | 🟢 rule wizard + batch | 🟢 strong | 🟢 live in-app + headless CLI; **3.5 ms vs KiCad 1.6–2.3 s** (📏 bench) | **Oxide wins on speed** |
| **3D view** | 🟢 native 3D, MID, rigid-flex, clearance | 🟢 real 3D viewer **+ headless `pcb render`** (variants, stackup colors, floor/shadows, perspective) | 🔴 placeholder text string | KiCad wins outright today — and renders from the CLI |
| **Simulation** | 🟢 mixed-sim + field solvers (3rd-party) | 🟡 ngSpice | 🟡 MNA engine + PSpice deck gen + 12-state cosim + QEMU MCU — **no UI** | Unique engine, missing surface |
| **Plugins / scripting** | 🟢 DelphiScript | 🟢 Python plugins (`FootprintWizardPlugin`, 9 wizards) + `kicad_pyshell` REPL + **PCM v2 package manager** + JSON-Schema-validated formats | 🔴 none (README claims them) | Behind both; Oxide's angle is agent-first (WASM/MCP) |
| **Rules editing** | 🟢 rule wizard | 🟢 **`.kicad_dru` expression DSL** (layer-scoped, net-class conditions, impedance-derived) | 🟡 `rules.default.toml` + `oxide-erc-dsl` (3 tests) | KiCad wins muscle memory; DSL parity = Phase 4.6 |
| **Variants** | 🟢 design variants | 🟢 end-to-end (`pcb render --variant`) | 🟡 `variants.rs` panel, unwired to output | Phase 4.7 |
| **BOM / supply chain** | 🟢 ActiveBOM w/ lifecycle, alternates, health icons (53 pics) | 🟡 basic BOM | 🟡 Altium-spec BOM preview + CSV/HTML/XLSX + DigiKey/Mouser/LCSC/JLCPCB adapters | Middle; adapters are the right instinct |
| **Output / CAM** | 🟢 OutJob, Gerber X2, ODB++, IPC-2581, Draftsman | 🟢 strong | 🟢 10 pipelines incl. IPC-2581, STEP BREP, ODB++, panelization, Draftsman | **Parity** (Draftsman depth TBD) |
| **Harness design** | 🟢 full editor (216 pics) | 🟡 | 🔴 | Altium ahead |
| **Multi-board / system** | 🟢 MBS (56 pics) | 🟡 | 🔴 (roadmap Phase 2) | Altium ahead |
| **Libraries** | 🟢 Workspace + lifecycle + IntLib | 🟢 strong + online | 🟢 `.snxlib`, DBLib model, symbol+footprint editors w/ Newton-LM constraint solver, per-library git history, 4 distributor adapters | **Parity+** (git-native libs are a win) |
| **Data format** | 🔴 proprietary binary/OLE2 | 🟡 S-expressions (diffable-ish) | 🟢 `.snx*` TOML+TSV, line-diffable in git, ~5× smaller than JSON | **Oxide wins** |
| **Versioning/collab** | 🟢 Altium 365 cloud workspace | 🔴 git-only | 🟡 git-native + ProjectReleaser stage-gates; cloud PLM = v5.0 | Oxide's git story is the right story |
| **AI** | 🟡 AD Insights (cloud) | 🔴 | 🟢 local Signal AI copilot + AiDiff accept-flow + MCP server + UTCP | **Oxide wins** (offline, local, diff-based) |
| **Performance** | 🟡 stalls on 50+ layer / 100k pin boards | 🟡 1.7 GB RSS on DRC | 🟢 **0.122 s startup, 4.8 MB DRC RSS, 10 ms Altium import** (📏) | **Oxide wins decisively** |
| **Price/licence** | 🔴 term license (Develop/Agile) | 🟢 GPL free | 🟢 Apache-2.0 Community + Pro sub | Ties KiCad on freedom |
| **Agent surface** | 🟡 AD Insights (cloud) | 🔴 none | 🟢 `mcp` + `utcp` + `altium-catalog` CLI ops | **Oxide wins** — unclaimed |
| **Demo/test corpus** | (closed) | 🟢 18 demo boards (81 MB jetson!) | 🟡 3 bench boards + spine | Adopt KiCad corpus (Phase 0.7) |
| **Command surface** | 📏 1,202 unique / 3,017 total | 📏 ~900+ | 📏 **191** | Largest gap of all |
| **Tests** | (closed) | 🟡 moderate | 🟢 **~2,600 tests** incl. headless GUI simulation | Best-in-class discipline |

**Net assessment:** Oxide beats both incumbents on *speed, footprint, format, AI, and test
discipline*. It loses to KiCad on 3D and to Altium on pours, vias, harness, multi-board,
plugins, and command/muscle-memory surface. Every loss is a *build-out* loss, not an
*architecture* loss — the engines exist; the surfaces and the last-mile import fidelity
do not. That is the good news, and it is exactly what `PLAN.md` spends itself on.

---

## 4. Design-DNA notes from `reference/reference-pics/` (6,817 images)

Image corpus categorized by filename prefix (the model reviews text+filenames+docs;
the images themselves are the fidelity target for pixel regression):

| Category | Count | What it proves about AD26's UI surface |
|---|---:|---|
| `Pnl_*` panels | 458 | ~100+ dockable panels is the product. Oxide: 37. |
| `Dlg_*` dialogs | 356 | Every operation has a modal with typed params. Oxide: properties panels, few modals. |
| `Harness_*` | 216 | Harness editor is a first-class editor. |
| `Draftsman_*` | 187 | Drawing/doc generation with GD&T, views, tables. |
| `SGC_*` | 157 | Structured component / schematic-gen tooling. |
| `PDNanalyzer_*` | 88 | PDN analysis is a named panel, not a secret engine. |
| `Simulation_*` / `Sim_*` | 129 | Simulation has its own UX (probes, waveforms, wizards). |
| `ActiveBOM_*` | 53 | BOM health icons, alternate MPN compare, related BOMs, release details. |
| `MBS_*` | 56 | Multi-board system design UI. |
| `Prefs_*` | 89 | Deep preference surface (Oxide has a preferences module — parity possible). |
| `LibraryImporter_*` | 36 | Even the *importer* has a guided UI. |

`DESIGN.md` tokens (sunken `#353535` → elevated `#484848`, accent `#E8912D`, WCAG AA
gates, no-unicode-icons rule) are already an anti-slop design system — keep it, and
consume the pics corpus as the pixel-truth for panel/dialog fidelity.

---

## 5. Where the plan comes from (assets already on disk)

1. **`reference/altium_linux/`** — Ghidra evidence: rtree/unigraph/PCTF kernels ported with
   ctest parity; `.rcs` catalog (3,017 commands) parsed; **next evidence exported but
   unported**: `AltiumMS.exe`, `X2.EXE` (OOM'd), sdi/sdit TIN 3D kernels, ArcPour/GPUPourLib
   (polygon pours), IntGeometryEntry (interactive placement), OCC_A3dEntry + c3d_routing.
2. **`reference/signex/`** — sibling edition that *already ships* the PCB editor + 3D view
   on the same `.snx*` lineage: the pull target for CRITICAL-1 and the PCB feature surface.
3. **`reference/sculta/`** — pure-Rust 3D kernel (manifold booleans, STEP AP214 in/out,
   zero-GPU renderer, 1.7 MB binary): the 3D-body/clearance engine candidate, no Blender tax.
4. **`reference/reference-docs/altium-designer/`** — the full AD26 doc tree as behavioral
   spec: `activebom/`, `analyzing-pcb/`, `circuit-simulation/`, `draftsman/`,
   `harness-design/`, `multi-board-design/`, `sch-pcb/`, `pcb/`, `output-*`.

→ Step-by-step build order in **`reference/PLAN.md`**.