# AGENTS.md — Oxide-EDA Engineering & Verification Rules

## 1. Architecture & Module Boundaries
- **Pure Geometry**: Keep 2D/3D PCB geometry, clearance queries, and routing solvers in `pcb-geom` (headless-testable, zero `iced` dependency).
- **UI Decomposition**: Keep `crates/oxide-app/src/` view modules focused and `< 500` lines; wrap heavy lists (500+ rows) in `iced::widget::lazy`.
- **Single `wgpu` Version**: Never introduce a duplicate `wgpu` version; `cargo tree -i wgpu --depth 0` must report a single version (`27.0.1`).

## 2. Mandatory Verification Commands
Run before completing any task:
```bash
cargo tree -i wgpu --depth 0
cargo check --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
cargo test -p oxide-app --test widget_tree_real_user_test --test real_user_e2e_gui_workflow_test
```
