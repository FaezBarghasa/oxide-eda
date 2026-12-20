# RUST_FEATURES.md — Rust 2024 Feature Usage Matrix

> **Status:** Phase 4 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Baseline:** HEAD audit, 2026-12-20 (`edition = 2024`,
> `rust-version = 1.97`).

## Feature Matrix

| Feature | Used? | Evidence |
|---|---|---|
| **Edition 2024** | ✅ | `Cargo.toml` `edition = "2024"` |
| **`let-else`** | ✅ | 672 sites across `crates/` (e.g. `chrome.rs` `hwnd_for`, `mount.rs`) |
| **Const generics** | ✅ | `oxide-skills::FixedBuffer<const N: usize>` |
| **Branchless bit tricks** | ✅ | `oxide-skills::is_power_of_two` |
| **`unsafe`** | ✅ 5 sites | All carry `// SAFETY:` comments (see §Unsafe Inventory) |
| **GATs** (`type Foo<T>`) | ❌ | No GAT found in `crates/`. Deliberately unused — the type system doesn't need them yet. |
| **AFIT** (`async fn` in traits) | ❌ | No `async fn` in any trait. `oxide-library-server` uses `async fn` handlers (RPITIT-adjacent) but not trait AFIT. |
| **RPITIT** (`-> impl Trait`) | ✅ | `oxide-library-server/src/lib.rs:44,48` (`async fn health() -> impl Responder`) |
| **`no_std`** | ❌ | Zero `#![no_std]` crates. All crates are `std`. Deliberate — see Phase 11. |
| **Tokio async** | ✅ | Root workspace + 9 crates |
| **Rayon data parallelism** | ✅ | `oxide-compute`, `oxide-rules` |
| **Criterion benches** | ✅ | `oxide-gfx`, `oxide-sexpr-importer`, `oxide-skills` |
| **Proptest** | ✅ | `oxide-skills` (Phase 1) |
| **Loom** | ✅ | `oxide-skills` (Phase 3) |
| **Miri** | ✅ | `oxide-skills` (Phase 3, with `-Zmiri-disable-isolation`) |

## Unsafe Inventory (all 5 sites)

| Site | Why unsafe | SAFETY comment |
|---|---|---|
| `oxide-app/src/chrome.rs:83` | `DwmSetWindowAttribute` FFI | ✅ |
| `oxide-types/src/format/mod.rs:73` | `memmap2::Mmap::map` | ✅ |
| `oxide-types/tests/schema_ci.rs:158` | `memmap2::Mmap::map` (test) | ✅ |
| `oxide-library-server/tests/integration_db.rs:30` | `env::set_var` (test) | ✅ |
| `oxide-library-server/tests/primitives.rs:23` | `env::set_var` (test) | ✅ |

**Rule:** every `unsafe` block must carry a `// SAFETY:` comment
explaining the invariant. Verified by
`git grep -n 'unsafe {' -- crates/` + manual review.
