# Reference code review — 2026-12-25

Supersedes the numbers in `reference/REVIEW.md` / `reference/H2H-REVIEW.md`
(dated 2026-12-15/16) where they differ. Read-only review: no reference
tree was modified, no reference build was run.

## Verdict

Oxide's architecture is sound and does not need a rewrite: a 39-crate
Rust 2024 / iced 0.14 / wgpu 27 workspace, `i64`-nanometre coordinates,
headless-first tests, and a line-diffable native format. The gap is
surface depth, not structure. The most useful new signal since
2026-12-15 is a Rust competitor, **Kelvin**, which reads KiCad 10
natively and is agent-native — the same wedge Oxide claims for itself,
now demonstrated independently and with a single-window constraint
Oxide does not meet.

## What was checked (2026-12-25, trunk `405da9b`)

| Gate | Result |
|---|---|
| `cargo check --workspace --all-targets` | ✅ exit 0 (2m55s) |
| `cargo tree -i wgpu@27.0.1 --depth 0` | ✅ only 27.0.1; `wgpu@30.0.2` is resolve-only (no parents) |
| `cargo fmt --check` | ❌ 2 diffs (`clicked.rs`, `panel_controls/mod.rs`) |
| Golden command count | 242 (was 191 on 2026-12-15 — improving, still ~20% of Altium's 1,202 unique) |
| Latest tag | `v26.12.1` (2026-12-15); trunk has moved on since |
| `pcb-geom` | 2,497 LOC, 13 modules (was 317 LOC / 5 tests on 2026-12-15) — fixed |
| New crate | `oxide-kernel` (copy-on-write SoA arena) added 2026-12-25 |

## Reference projects

| Project | What it is | Evidence |
|---|---|---|
| **Kelvin** (`reference/kelvin`) | Rust 2024, Rune UI, wgpu 30, GPL-3.0-or-later. KiCad-10-compatible editor, 9 crates, `kelvin mcp` agent surface, DRC/ERC, SPICE via ngspice, autorouter benchmarked vs Freerouting. Version 0.2.4 (HEAD 2026-12-25). | `Cargo.toml`, `README.md:104,118` |
| **Horizon** (`reference/horizon`) | C++17 / Meson / GTKmm3, OpenGL 3, GPLv3. 2.7.0. Native JSON format, KiCad router, rule-based DRC, no SPICE. | `meson.build`, `README.md:28-29` |
| **KiCad** (`reference/kicad-source-mirror`) | 11.0.0-rc1-184-g56535244d7. Separate `eeschema/`/`pcbnew/`/`gerbview/`/`3d-viewer/`, CMake. S-expressions, `kicad-cli` with 16 export formats, headless 3D, `kicad_pyshell`, PCM v2, `.kicad_dru` expression rules. Review docs use the installed 10.0.9 artifact. | `KICAD-REVERSE.md` |
| **Signex** (`reference/signex`) | Oxide's upstream ancestor (fork point: `alplabai/signex`, Apache-2.0 then; now FSL-1.1-ALv2). iced 0.15-dev, same `.snx*` formats and crate layout. | `NOTICE`, `docs/PROVENANCE_AND_LICENSE.md` |
| **Sculta** (`reference/sculta`) | Pure-Rust headless 3D kernel (GPL-3.0), manifold CSG, STEP AP214, zero-GPU rasterizer. Not an EDA. Candidate 3D-body engine. | `Cargo.toml` |
| **Altium** (`reference/altium_linux`) | GTK3 native port of AD26: 3,017-entry / 1,202-unique `.rcs` catalog, R*-tree, unigraph, PCTF tessellation ported. TIN kernels, pours, 3D, routing not started. | `README.md`, `IMPLEMENTATION_PLAN.md` |

## Comparison

| Dimension | Oxide | Best reference | Assessment |
|---|---|---|---|
| Architecture | 39 crates, acyclic DAG, `oxide-types` foundation, no iced in domain crates | Kelvin: 9 crates, flat | Oxide's split is finer; both keep UI out of geometry |
| Rendering | wgpu 27, instanced PCB path; main-canvas 3D shipped | Kelvin: wgpu 30 | Oxide one wgpu major behind; keep single-version rule |
| Native format | Line-diffable, ~5× smaller than JSON (claimed) | Kelvin: KiCad-compatible, no native format | Oxide's native format is a genuine differentiator |
| KiCad interop | One-way companion import only | Kelvin: reads/writes KiCad 10 | Kelvin ahead; Oxide's GPL-3.0 separation is principled |
| Agent surface | MCP + UTCP, `CommandRegistry` | Kelvin: `kelvin mcp` | Parity; Oxide's UTCP is extra |
| 3D | Main canvas present; footprint preview still a CPU stub (`preview3d.rs:8` TODO) | Sculta kernel, KiCad headless render | Partial — real pipeline needed for footprint preview |
| Simulation | Engines exist, UI-less | Kelvin: bundled ngspice | Kelvin ahead on usability |
| Command surface | 242 golden | Altium: 1,202 unique | Largest measurable gap |
| Performance claims | 0.122 s startup, 3.5 ms DRC (2026-12-15) | — | Keep re-measuring; do not repeat stale numbers |

## Improvement plan — implementation-ready (gated, vertical-slice first)

> **Expanded 2026-12-26:** this 7-item list is now the short form of
> `docs/MULTI_YEAR_PLAN_2027_2029.md` (22 phases, 2027–2029), which is
> the authoritative forward plan. Items 1–7 map to Phases 1–8, 16, 6,
> 7, 3 respectively.

Rules applied (planning-architecture / alien-space-of-planning):
one vertical spine first — no feature is "done" until it passes
end-to-end through a real interface with tests green. Every phase
ends with a runnable gate; heavy cargo steps run sequentially, one at
a time. The riskiest unknown (can the existing wgpu 3D path be
reused for the footprint preview?) is front-loaded as a spike,
not discovered during the implementation.

### Dependency order

```
Phase 0 (gates) → Phase 1 spike → Phase 1 (footprint 3D, vertical)
                → Phase 2 (commands) → Phase 3 spike (KiCad) → Phase 3
                → Phase 4 (sim UI) → Phase 5 (benchmarks + Sculta eval)
```

Phases 2–4 are not parallelised: they all touch `oxide-app` and
would contend for one heavy build at a time.

### Phase 0 — Hygiene gate (no feature work)

- [ ] `df /` ≤ 95% (clean `target/` first if above).
- [ ] `cargo tree -i wgpu@27.0.1 --depth 0` — only 27.0.1.
- [ ] `cargo check --workspace --all-targets`
- [ ] `cargo fmt --check`
- [ ] `cargo clippy -- -D warnings`
- [ ] `cargo test -p oxide-app --test widget_tree_real_user_test --test real_user_e2e_gui_workflow_test`
- **Exit:** all five green. **Rollback:** none — no code change.

### Phase 1 — Footprint 3D preview (vertical slice)

**Spike (timeboxed, before code):** confirm whether
`crates/oxide-app/src/mesh_shader.rs` (`MeshPipeline` via
`oxide_gfx`) can be reused for the footprint preview, or whether a
separate wgpu path is needed. Decision recorded in one line; if
reuse is impossible, Phase 1 stops and the 3D work is re-planned
instead of forcing a second wgpu version.

- Replace the CPU isometric stub in
  `crates/oxide-app/src/library/editor/footprint/preview3d.rs`
  (TODO at line 8) with the existing wgpu path. No new wgpu version.
- **Gate:** `cargo check --workspace --all-targets` green;
  `widget_tree_real_user_test` green; no "coming soon" string left
  in that file.
- **Rollback:** revert the single commit; stub returns.

### Phase 2 — Command surface (ratchet)

- Raise the golden from 242 toward ≥ 400 by importing top Altium
  families (align, zoom, select) from `reference/altium_linux`'s
  catalog. Golden kept as a ratchet test — no hand-maintained count
  in docs.
- **Gate:** `cargo fmt --check`, `cargo clippy -- -D warnings`,
  GUI tests green; golden count ≥ 400 in `crates/oxide-app/tests/`.
- **Rollback:** revert the commit; golden returns to 242.

### Phase 3 — KiCad 10 read path (spike, then slice)

**Spike:** pin the KiCad version and file-format version to be
supported, and confirm the companion-repo layout. Decision:
adopt or reject before any import code is written.

- One-way KiCad 10 importer in the companion repo (not in the
  Apache-2.0 workspace), following Kelvin's approach, not copying
  its code. No merge of KiCad format into `.ox*` files.
- **Gate:** importer round-trips one `.kicad_sch` and one
  `.kicad_pcb` fixture; `cargo check` on the main workspace still
  green.
- **Rollback:** delete the companion branch; main tree untouched.

### Phase 4 — Simulation UI

- Wire `oxide-sim` into a single waveform/probe panel via the
  existing Task boundary. No ngspice subprocess.
- **Gate:** one headless test drives a run and checks the panel
  renders; `cargo clippy -- -D warnings` green.
- **Rollback:** revert the commit; engine crates untouched.

### Phase 5 — Benchmarks and Sculta evaluation

- Re-measure startup, DRC RSS, and Altium import vias/zones;
  publish regenerated numbers, delete the old ones.
- Evaluate Sculta's manifold CSG for footprint-body clearance
  checks. If adopted, vendor under its GPL-3.0 licence in a
  separate crate, keeping the main workspace Apache-2.0.
- **Gate:** `./scripts/test.sh` green (one full run, with
  `target/` cleanup).
- **Rollback:** numbers are documentation-only; Sculta decision
  is a single crate addition.

### Assumptions (to verify, not assumed true)

- `reference/altium_linux`'s 1,202-unique-command catalog is
  still present on disk at Phase 2 start (re-check before use).
- The companion KiCad import repo layout is unchanged since the
  review; re-check at Phase 3 spike.
- Kelvin's KiCad-10 compatibility claim (README) was not
  independently tested; Phase 3 spike re-checks it.

## Non-goals

- No fork or copy of Kelvin, Horizon, or KiCad source.
- No change to the single-wgpu-version rule or the `i64`-nanometre
  invariant.
- No merging of `reference/` trees into the main tree.

## Housekeeping note

`reference/REVIEW.md` and `reference/H2H-REVIEW.md` are now stale in
their numbers (191 commands, 317-line `pcb-geom`, "3D is a TODO
string"). They remain useful for the qualitative findings; use this
document for current figures.
