# AGENTS.md — Oxide-EDA Engineering & Verification Rules

## 1. Architecture & Module Boundaries
- **Pure Geometry**: Keep 2D/3D PCB geometry, clearance queries, and routing solvers in `pcb-geom` (headless-testable, zero `iced` dependency).
- **UI Decomposition**: Keep `crates/oxide-app/src/` view modules focused and `< 500` lines; wrap heavy lists (500+ rows) in `iced::widget::lazy`.
- **Single `wgpu` Version**: Never introduce a duplicate `wgpu` version in the
  **build graph** (`cargo tree -i wgpu@27.0.1 --depth 0` must be the only
  `wgpu` with parents). Note: `cargo tree -i wgpu --depth 0` can also list
  resolve-only versions — the lockfile is a superset of every optional edge
  (e.g. `wgpu@30.0.2` via burn's `burn-backend → cubecl` branch, which has no
  parents and is never compiled). Verify a suspect version with
  `cargo tree --invert <pkg>@<version>`: "nothing to print" = resolve-only.

## 2. Async Rules
- **No `MutexGuard`/`RwLockReadGuard`/`RwLockWriteGuard` held across an
  `.await`.** If a lock must span an await, use `tokio::sync::Mutex`
  (or restructure so the critical section is sync-only). Verified by
  `scripts/check_async_rules.sh` (see `docs/ASYNC_POLICY.md`).
- **CPU-bound work goes to `tokio::task::spawn_blocking`;** plain
  `tokio::spawn` is for I/O-bound or event-loop tasks only. Every
  `tokio::spawn` site must be classified in `docs/ASYNC_POLICY.md`.
- **Bounded channels / semaphores for fan-out** — never an unbounded
  `spawn` per item when the producer rate can exceed the consumer rate.

## 3. Mandatory Verification Commands
Run before completing any task:
```bash
cargo tree -i wgpu --depth 0
cargo check --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
cargo test -p oxide-app --test widget_tree_real_user_test --test real_user_e2e_gui_workflow_test
```
Full-suite runs go through the disk cleaner — a debug build of the whole
workspace has filled the disk twice, so `target/` must not accumulate:
```bash
./scripts/test.sh          # cargo test --workspace, then cargo clean (+ MiB reclaimed)
./scripts/test.sh --keep   # same, but leave target/ for the next run
```
`[profile.dev] debug = 1` in `Cargo.toml` keeps dev/test artifacts
line-tables-only (small DWARF); backtraces still work.
