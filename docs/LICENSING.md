# Licensing

As of `v1.5.0` (current epoch, updated `2027-01-01`), **Oxide EDA** is licensed
under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**; see
[`LICENSE`](../LICENSE) and [`NOTICE`](../NOTICE).

## Workspace License Matrix

| Scope | SPDX License | Notes |
| --- | --- | --- |
| Root `Cargo.toml`, `xtask`, all first-party `oxide-*`, `chrome-catalog`, `pcb-geom`, `oxide-cad-lang` (40/47 packages) | `GPL-3.0-or-later` | Declared once via `[workspace.package].license` in root `Cargo.toml` and inherited with `license.workspace = true`. |
| `crates/oxide-expr` (`oxide_expr`) | `GPL-3.0-or-later` | Vendored from OpenCADStudio (not linked into `oxide-aeda`). |
| `crates/oxide-constraints` (`oxide_constraints`) | `LGPL-2.1-or-later` | Vendored from OpenCADStudio (scoped to `pcb-geom`). |
| `crates/oxide-geom` (`oxide_geom`) | `MPL-2.0` | Vendored from OpenCADStudio (`nlib`/`solidcore` disabled); reused directly in `oxide-aeda::expand`. |
| `crates/oxide-cad`, `crates/oxide-cad-{core,fem,print,sheet}` | `MIT` | Vendored from Sculta v0.6.0 (`oxide-cad-lang` inherits workspace `GPL-3.0-or-later`). |
| `crates/oxide-renderer/src/shaders/` | `GPL-3.0-or-later` | Extracted WGSL shaders derived from OpenCADStudio. |
| `reference/signex/` | `FSL-1.1-ALv2` | **Strictly excluded** from all builds (enforced by `.github/workflows/license-guard.yml`). |

Upstream third-party crates retain their original SPDX license headers as
required for attribution; all are compatible with distributing the combined
workspace under `GPL-3.0-or-later`.

## CI Enforcement

- [`deny.toml`](../deny.toml) allowlists `GPL-3.0-or-later`, `LGPL-2.1-or-later`,
  `MPL-2.0`, `MIT`, `Apache-2.0`, and standard permissive licenses while
  rejecting proprietary / FSL / non-commercial dependencies.
- [`.github/workflows/license-guard.yml`](../.github/workflows/license-guard.yml)
  blocks references to `reference/signex/` under `crates/` and runs
  `cargo deny --all-features check licenses`.
- [`.github/workflows/pr-license-declaration.yml`](../.github/workflows/pr-license-declaration.yml)
  blocks PRs that explicitly admit GPL-3.0-incompatible sources.

## Runtime Env-Var Path Resolvers

`crates/oxide-3d-model-importer/src/{native_step,resolver,step_library}.rs`
expand runtime environment variables (`${KICAD*_3DMODEL_DIR}`, `${KIPRJMOD}`) to
locate user-installed 3D STEP libraries. They contain zero GPL parser code.

## Historical Note (`Apache-2.0` Epoch)

Prior commits and the original Signex-derived baseline were licensed under
`Apache-2.0` (retained in [`LICENSE-APACHE`](../LICENSE-APACHE) for historical
reference). The earlier two-repo split (`alplabai/oxide` vs.
`alplabai/oxide-kicad-import`) and `.snx*` format rationale are superseded by
the current `GPL-3.0-or-later` epoch and `.ox*` format family documented in
[`docs/OX_FORMAT_SPEC.md`](OX_FORMAT_SPEC.md).
