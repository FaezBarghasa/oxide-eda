# Provenance & License Audit (`P0.1`)

**Date:** 2026-12-24 · **Commit Audited:** `2e93c7c6d0b4ac601f93157fd753877dcae10c72`  
**Owner:** LEGAL / PM (empirical audit against live repo)

---

## 1. Summary Verdict

| Item | Claimed in Prior Draft | Empirical Finding on Disk | Status |
| :--- | :--- | :--- | :--- |
| Root `LICENSE` | Unresolved `FSL-1.1-ALv2` | **Apache-2.0** (`LICENSE`, `Cargo.toml:90`, `afc1fab64`, `0c38b7033`) | ✅ Clear |
| Upstream attribution | Missing | Added `NOTICE` attributing `alplabai/signex` (Alp Lab AI, Apache-2.0) | ✅ Done |
| KiCad GPL separation | Unknown | Documented in `docs/LICENSING.md` (Issue #62 split → external `oxide-kicad-import`, GPL-3.0-or-later) | ✅ Documented |
| `Cargo.toml:91` `repository` | Points to `alplabai/signex` | Updated to `https://github.com/FaezBarghasa/oxide-eda` (upstream retained in `NOTICE`) | ✅ Done |
| `crates/oxide-sexpr-importer` | Unknown | Header declares clean-room S-expr grammar (`lib.rs:1-4`); no GPL dependency | ⚠️ Retain clean-room review trail |
| `cargo deny check licenses` | Assumed green | **FAILED** — `surrealdb v3.3.5` and subcrates (`surrealdb-catalog`, `surrealdb-cnf`, `surrealdb-collections`, `surrealdb-common`, via `oxide-library-server`) lack SPDX `license` fields in manifests | ❌ **Action Required** |

---

## 2. Detailed Findings

### A. Root & Git Lineage
- `git log --oneline -- LICENSE deny.toml`:
  - `a2ddc8167` chore: rename project from Signex to Oxide across configuration and metadata files
  - `822bbd891` ci(license): add License Guard workflow + cargo-deny config (issue #62)
  - `afc1fab64` chore: license to Apache-2.0, move strategy docs to private subrepo
  - `0c38b7033` docs: adopt Apache 2.0 licensing and add repo guide
- No `FSL-1.1-ALv2` text exists in `LICENSE`, `Cargo.toml`, or `deny.toml`.

### B. Transitive Dependency Gate (`cargo deny check licenses`)
- Failing crate cluster: **`surrealdb v3.3.5`** (dependency of `oxide-library-server` only — **not** linked into `oxide-app`, `pcb-geom`, `oxide-gfx`, or `oxide-cli`).
- Required remediation (choose one):
  1. Verify exact `surrealdb 3.3.5` license terms (BSL-1.1 vs Apache-2.0 change date) with legal counsel before commercial distribution of `oxide-library-server`.
  2. Replace `surrealdb` in `oxide-library-server` with an Apache-2.0/MIT embedded store (e.g., `redb` / `sqlite` via `rusqlite`).
- All non-`surrealdb` warnings in `cargo deny` were unmatched allowlist entries (`OFL-1.1`, `Unicode-DFS-2016`, `WTFPL`).

### C. Asset Provenance & Naming Hygiene
- Unused duplicate icon tree `crates/oxide-app/assets/icons/alplab/` (90+ SVGs) was **deleted**; all SVGs now load solely from the canonical `crates/oxide-app/assets/icons/` tree.
- Misspelled theme screenshots renamed: `cappuchine-theme.png` → `catppuccin-theme.png`, `gtihubdark-theme.png` → `github-dark-theme.png`.
- Duplicate `assets/screenshots/oxide_main_ide.png` (byte-identical to `hero.png`, SHA-256 `55cbbc24...`) was deleted in Phase 0.
- `.oxide/anatomy_index.json` (`5.1 MiB`), `.evolver/`, `benchmark_results.json`, `hs_err_pid23192.log`, `build-activity.log`, and stray tool JSON/session dirs removed and/or gitignored.
- Stale root-level planning docs moved to `docs/archive/`.

---

## 3. Exit Criteria Status
- [x] `LICENSE`, `Cargo.toml`, `git log`, and `docs/LICENSING.md` audited.
- [x] `NOTICE` created with upstream Apache-2.0 attribution.
- [x] `Cargo.toml:91` `repository` URL updated to `https://github.com/FaezBarghasa/oxide-eda`.
- [x] Unused `crates/oxide-app/assets/icons/alplab/` removed and typoed screenshot filenames fixed.
- [ ] **Open:** Decide remediation for `surrealdb v3.3.5` in `oxide-library-server` (`cargo deny check licenses` currently exits non-zero).
