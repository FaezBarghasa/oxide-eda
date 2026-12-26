# ADR-0009 — Footprint 3D preview: reuse the main-canvas MeshPipeline

**Date:** 2026-12-26 · **Status:** accepted (Phase 3 task-1 spike) · **Gate:** MULTI_YEAR_PLAN §Phase 3

## Context

The main-canvas wgpu 3D viewport shipped (hotkey `3` → `MeshShaderProgram` →
`oxide_gfx::pipeline::mesh::MeshPipeline`, gated headlessly by
`tests/mesh_3d_viewport_test.rs`), but the footprint editor's Body-3D pane is
still a CPU isometric stub with a `TODO(v2.x)`
(`library/editor/footprint/preview3d.rs:8-10`; the pane has no caller yet —
`footprint/mod.rs:7-8` parks it for the "eventual standalone Body 3D / STEP
attach editor side-pane"). The spike question: can `MeshPipeline` render
footprint-local geometry (extruded pads, courtyard outline, Body3D/STEP
mesh), or does the preview need a **separate wgpu path** — and would that
force a second wgpu version, breaking the AGENTS.md §1 single-wgpu gate?

## Decision

**REUSE.** The footprint preview mounts the same `MeshShaderProgram` /
`Mesh3dPipeline` pattern — with its own surface marker type, per the
`SceneShaderProgram::<PcbSurface>` precedent — fed by a new
`build_footprint_mesh()` that produces one `MeshData`. No second pipeline
type, no second wgpu version, no new external dependency.

Rationale: `MeshPipeline`'s accepted surface is exactly the shape of data the
footprint preview needs — a triangle list of `{position, normal, per-vertex
RGBA color}` vertices, a camera bind group supplied by the caller, and a light
rig as a uniform buffer. Everything that distinguishes the footprint pane
(per-layer pad colors, Body3D top/side colors, the courtyard stroke) is baked
into vertex colors CPU-side before upload, so the pipeline never needs to know
a footprint exists. The pipeline is device-agnostic (built from
`&wgpu::Device` + format + camera layout) and already runs on iced's own
device inside `shader::Pipeline::new` — `iced_wgpu` 0.14.0 itself pins
wgpu 27.0.1, so a second mounted surface reuses the same device and queue and
adds **zero** wgpu edges to the build graph. A separate path would only pay
for itself if the preview needed a different vertex format or shading model;
nothing in today's requirements does. (Honest nuance: even a *separate
pipeline struct* would not break the gate — it would still be constructed on
iced's device. The gate breaks only on a new wgpu-major dependency, and the
only candidate here is the STEP tessellator, which is pure Rust.)

## Evidence

### What MeshPipeline accepts (`crates/oxide-gfx/src/pipeline/mesh.rs`)

| Accepts | Cite |
| --- | --- |
| `MeshVertex { position: [f32;3], normal: [f32;3], color: [f32;4] }` — per-vertex RGBA, no textures, no material slots | `mesh.rs:15-21` |
| `MeshData { vertices, indices }` + `extend()` with index rebasing — composable sub-meshes (pads + courtyard + body compose into one mesh) | `mesh.rs:303-321` |
| `LightRig` uniform (4 coloured lights + key/side/camera directions); default rig = base two-sided Lambert | `mesh.rs:34-53`, `mesh.rs:285-292` |
| Device-agnostic construction: `MeshPipeline::new(device, target_format, camera_bind_group_layout)` — headless proof: `oxide-cli render` builds it on its own device | `mesh.rs:99-103`; `oxide-cli/src/render_cli.rs:495-497` |
| Grow-only upload + generation gate (orbit frames are camera-uniform updates, not re-uploads) | `mesh.rs:233-265`; `mesh_shader.rs:202-211` |
| Depth: requires a `Depth32Float` attachment; iced's shared pass has none, so the primitive's `draw` returns `false` and `render` opens its own depth pass — the footprint pane inherits this pattern verbatim | `mesh.rs:170-176`; `mesh_shader.rs:18-23`, `mesh_shader.rs:243-302` |

### What the footprint preview needs (`crates/oxide-app/src/library/editor/footprint/preview3d.rs`)

- **Extruded pads with per-layer colour** — `preview3d.rs:99-122` draws pad
  quads coloured by `pad_color()` (`preview3d.rs:312-321`). That is exactly a
  vertex-coloured triangle box; MeshVertex carries it.
- **Body3D mesh** — shapes `Extrude/Custom/Dome/Cylinder`
  (`preview3d.rs:182-228`) are *already tessellated per shape* on the main
  canvas path: `build_board_mesh` matches `BodyShape::Cylinder`/`Dome`
  (`oxide-renderer/src/pcb3d/board_mesh.rs:950-966`). A footprint-local
  builder extracts/reuses that code rather than writing new tessellation.
- **Courtyard outline** — thin stroke at z=0 (`preview3d.rs:124-148`); becomes
  a thin extruded slab (same `push_slab` primitive as the substrate,
  `board_mesh.rs:732-740`).
- **STEP geometry** — content-hashed `step/<hash>.step` files already exist
  (`step_attach.rs:149-179`, with `offset_xyz`/`rotation_xyz` on
  `StepAttachment`). Tessellation exists in-workspace:
  `oxide_3d_model_importer::step::p21::parse_to_meshes`
  (`oxide-3d-model-importer/src/step/p21.rs:35`) returns
  `VrmlMesh { positions, indices, color }`
  (`oxide-3d-model-importer/src/vrml/parser/mod.rs:3-10`).
  `oxide-renderer` already depends on the importer
  (`oxide-renderer/Cargo.toml:13`) and `oxide-app` on `oxide-renderer`
  (`oxide-app/Cargo.toml:26-27`) — **no new external dependency**.

### The wgpu-version gate (AGENTS.md §1)

- wgpu 27.0.1 is the only compiled wgpu (`Cargo.lock:15464-15484`); 30.0.2 is
  burn's resolve-only branch with no parents (`Cargo.lock:15493-15494`;
  AGENTS.md §1). The gate is enforced by `scripts/ratchet_check.sh:36`.
- `iced_wgpu` 0.14.0 → wgpu 27.0.1 (`Cargo.lock:6384-6401`): shader surfaces
  run on iced's device, so the footprint pane's `shader::Pipeline::new`
  receives the *same* wgpu version the rest of the app already compiles
  against (`mesh_shader.rs:153-158`; module doc `mesh_shader.rs:10-12`: "the
  3D path adds no second one").
- Every workspace consumer pins 27: `oxide-gfx/Cargo.toml:10`,
  `oxide-cli/Cargo.toml:36`, `oxide-compute/Cargo.toml:10`. Reuse adds no
  edge; the graph is unchanged.

## Implementation sketch

1. **`build_footprint_mesh(fp: &Footprint) -> MeshData`** — new function in
   `oxide-renderer` next to `board_mesh`: per-pad extruded boxes coloured by
   layer (reuse the `pad_color` mapping), courtyard as a thin slab at z=0,
   Body3D via the existing shape tessellation (`board_mesh.rs:950-966`);
   when `fp.step_attachment` is `Some`, read `step/<hash>.step`, run
   `parse_to_meshes`, apply `offset_xyz`/`rotation_xyz`, compute per-vertex
   area-weighted normals (`VrmlMesh` carries positions only), and compose via
   `MeshData::extend`. Cached behind a generation counter exactly like
   `PcbCanvas::gpu_mesh` (`pcb_canvas.rs:591-614`).
2. **Mount** — the `EditorMode::View3d` branch
   (`library/editor/standalone/footprint.rs:88-97`) currently pushes canvas +
   mode switcher only; stack
   `shader(MeshShaderProgram::<FootprintSurface>::new(mesh, generation, camera, rig))`
   above the canvas, following the scene shader's marker-type precedent
   (`app/view/mod.rs:642-652`: iced keys one pipeline per primitive TypeId,
   so each surface needs its own marker — the depth texture is cached per
   pipeline slot and would thrash if two differently-sized surfaces shared
   one). Camera = `Camera3d { extent: footprint-bbox span, centre: bbox
   centre }` (`mesh_shader.rs:44-79`; bbox math already exists at
   `preview3d.rs:268-290`). Orbit state mirrors through the canvas the way
   `view_mode_3d_mirror`/`camera_3d_state_mirror` do for the PCB canvas
   (`mesh_3d_viewport_test.rs:139-142, 164-171`).
3. **Headless test** — `tests/footprint_3d_preview_test.rs`, mirroring
   `mesh_3d_viewport_test.rs`:
   - structural: `iced_test::Simulator` on a footprint editor in View3d mode
     finds the mounted shader + hint text (pattern:
     `mesh_3d_viewport_test.rs:157-188`);
   - golden: `snapshot_footprint_3d_preview()` PNG + SHA-256 against a golden
     (pattern: `mesh_3d_viewport_test.rs:219-269`);
   - mesh unit: a footprint with two pads + a Dome body meshes to a
     non-empty `MeshData` whose vertices carry the layer/body colours
     (pattern: `mesh_3d_viewport_test.rs:276-346`, `354-431`);
   - gate: `widget_tree_real_user_test` stays green with a non-empty 3D mesh
     (it already asserts the 3D branch — GLB staging,
     `widget_tree_real_user_test.rs:356-379`); `preview3d.rs`'s `TODO(v2.x)`
     is deleted (Phase 3 gate).

## The honest floor

- **Normals from STEP are ours to compute.** `VrmlMesh` carries positions
  only (`vrml/parser/mod.rs:3-10`); the preview needs area-weighted vertex
  normals CPU-side — cheap, but code that does not exist today.
- **True B-Rep tessellation is out of scope.** `p21.rs` handles `POLY_LOOP`
  and `EDGE_LOOP` faces (`step/p21.rs:30-34`); analytic/NURBS faces (fillets,
  curved boundaries) fall to `unsupported_entities`. `reference/sculta/` is
  the named candidate (`MULTI_YEAR_PLAN_2027_2029.md:130`); adopting Sculta
  is the one plausible **new dependency** for this feature — pure Rust, no
  wgpu edge, gate unaffected.
- **Per-surface boilerplate.** Each mounted surface duplicates the
  `draw → false` + depth-pass `render` (~60 lines,
  `mesh_shader.rs:243-302`). Acceptable duplication today; extract a shared
  helper if a third surface appears.
- **The wgpu-major upgrade is not forced by this decision.** It would be
  forced only by a future requirement needing a wgpu-30-only API or by a new
  dependency pulling wgpu 30 into the build graph with parents. Neither the
  footprint preview nor Sculta does. The separate-path alternative would also
  *not* have broken the gate (it would build on iced's device too) — the
  reuse decision is about not duplicating the pipeline for nothing, not about
  the version gate alone.
- **MSAA / materials / instancing** are all `default()` on the existing
  pipeline (`mesh.rs:177`); the footprint preview ships at the same
  fidelity as the main canvas. Upgrading any of them is a pipeline change in
  `oxide-gfx`, not a second path.
- **The iced 0.14 floor.** Signex moved to 0.15-dev
  (`MULTI_YEAR_PLAN_2027_2029.md:706`). If iced 0.15 reshapes the shader
  widget API, this mount pattern needs a rewrite — orthogonal to wgpu, but
  the real risk of mounting now.

## Consequences

- Phase 3 tasks 2–3 become "write `build_footprint_mesh` + mount it", not
  "stand up a renderer" — the device, camera, lighting, depth pass, upload
  gating and headless snapshot harness all already exist and are goldened.
- `oxide-gfx` gains no public surface; `oxide-renderer` gains one function;
  `oxide-app` gains one dependency edge (already in the workspace) and one
  surface marker type.
- The CPU iso stub in `preview3d.rs` and its `TODO(v2.x)` are deleted with
  the Phase 3 gate; `stack_preview.rs`'s mirrored iso projection
  (`panels/footprint_editor_properties/pad/stack_preview.rs:17,67`) stays
  CPU-side — it previews one pad, not the body.