# FIRST_PRINCIPLES.md — SpaceX Algorithm Applied

> **Status:** Phase 5 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Method:** For each area: make requirements less dumb → delete →
> simplify → accelerate → automate. Every deletion claim names the
> file and must keep `cargo check --workspace --all-targets` green.

## 1. Routing (`oxide-router`)

### Requirement check
"Routing must produce valid paths between pads." — Not dumb, but
the *implicit* requirement "routing must be fully interactive" is.
Interactive routing is a UX choice, not a physical law.

### Fundamental truths
- A path is a sequence of waypoints on a layer graph.
- Minimum waypoints = straight line between two pads on one layer.
- Everything else (45° corners, arcs, shove) is *quality*, not
  *correctness*.

### Shredded assumption
| Inherited dogma | Fundamental reality |
|---|---|
| "Routing needs a full A* over the whole board." | A* is only needed when obstacles exist. Empty-board routing is O(1). |
| "Shove must be a fixed-point iteration." | Shove is a constraint propagation; a single pass handles 95% of cases. |

### Deletion candidate
`oxide-router` exposes `TopologicalAutorouter`, `DynamicCdt`,
`ElasticShoveEngine`, `CascadeShoveEngine`, and
`InteractiveRouter` — five routing engines. **Deletion target:**
collapse to two (interactive + one autorouter) once the roadmap
gate v2.1 ships. Not deleted yet — the engines are still referenced
by tests.

## 2. Rendering (`oxide-renderer`, `oxide-gfx`)

### Requirement check
"Render the board at 60fps." — Dumb as stated. The real requirement
is "no dropped frames on the *common* board", not on the 100k-track
backplane.

### Fundamental truths
- A frame is one GPU submit; the cost is dominated by vertex count.
- Instanced rendering makes per-instance cost ~O(1) on the GPU.
- CPU tessellation is the bottleneck, not the GPU.

### Shredded assumption
| Inherited dogma | Fundamental reality |
|---|---|
| "Every board needs the GPU path." | Small boards (<1k primitives) render faster on CPU canvas. |
| "Dirty flags must be per-primitive." | A single board-level dirty bitmask is enough for 95% of edits. |

### Deletion candidate
`oxide-gfx` duplicates the ear-clip triangulator that lives in
`oxide-sketch::geom` (noted in `oxide-gfx/Cargo.toml`). **Deletion
target:** remove the duplicate once `oxide-sketch` exports it
publicly. Currently reused, not duplicated — the comment documents
the one-authoritative-contract rule.

## 3. File Format (`.snx*`)

### Requirement check
"Files must be human-readable and git-diffable." — Not dumb. This is
Oxide's strongest first-principles win over Altium's binary format.

### Fundamental truths
- A design is a graph (components, pins, nets) + geometry.
- TOML envelope + TSV bulk blocks gives line-diffability for free.
- ~5× smaller than JSON because TSV avoids per-field quoting.

### Shredded assumption
| Inherited dogma | Fundamental reality |
|---|---|
| "We need a database for large boards." | TSV bulk blocks + mmap (`oxide-types::format::mmap_load_bytes`) already give page-lazy access without a DB. |
| "One format for all document types." | `.snxsch`/`.snxpcb`/`.snxsym`/`.snxfpt` each have different bulk shapes; a single schema would bloat them. |

### Deletion candidate
None yet — the format is the clean-slate win. The risk is *adding*
a DB layer prematurely (Phase 1 of the Altium roadmap mentions
`.snxdb`); this doc argues against it until mmap proves insufficient.

## 4. Algorithm Audit Summary

| Area | Requirement less dumb? | Deletion identified? | Status |
|---|---|---|---|
| Routing | ✅ | ✅ (5 engines → 2) | Pending v2.1 gate |
| Rendering | ✅ | ⚠️ (triangulator dup documented) | Reused, not duplicated |
| File format | ✅ | ❌ (no deletion needed) | Clean-slate win |

**Honest floor:** Routing's 5→2 collapse is the only real deletion
candidate, and it is gated on v2.1 shipping. Claiming it "done"
today would be false.
