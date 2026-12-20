# Skill & Ambition Implementation Plan

> **Status:** Phases 1–4, 7, 9 implemented and verified green;
> Phases 5, 6, 8, 10, 11 documented; the rest gated. See
> `MASTER_IMPLEMENTATION_PLAN.md` §7 for the authoritative status.
> **Baseline:** HEAD `70662b6` (2026-12-16), tag `v26.12.0`.
> **Rule:** No phase is marked done on a claim alone — every claim
> must point at a file, a command, or a test that was run.
>
> **Superseded as the top-level index by
> [`MASTER_IMPLEMENTATION_PLAN.md`](MASTER_IMPLEMENTATION_PLAN.md)**,
> which folds this plan in as **Part A** and adds Part B (product
> parity) and Part C (reverse-engineering pipeline). This file keeps
> the per-skill detail; the master plan is the entry point.

This document covers all of the following skills:

`be-ambitious`, `ambition`, `radical-first-principles`, `be-delusional`,
`iced-ai-tools`, `surrealkit`, `be-delusional-extreme`, `rust-pro`,
`rust-async`, `rust-concurrency`, `systems-programming-rust-project`.

It is deliberately long. Each skill gets its own section with a
measured baseline, a target, an outside judge, and a phase that
implements it in code (not just in prose).

---

## 0. Measured Baseline (2026-12-19)

Measured with `git grep`, `grep`, and `find` on HEAD `70662b6`
(working tree has 200 pre-existing uncommitted files; all counts
below are from `git grep` / `git show`, not the dirty tree).

| Metric | Measured value |
|---|---|
| Workspace members | 32 crates (+ `xtask`) |
| Edition / rust-version | 2024 / 1.97 |
| `tokio` present | Yes — root workspace + 9 crates |
| `rayon` present | Yes — `oxide-compute`, `oxide-rules` |
| `criterion` present | Yes — `oxide-gfx`, `oxide-sexpr-importer` only |
| `proptest` present | **No** — zero occurrences |
| `unsafe` total | **4** occurrences across all crates |
| `no_std` | None — no `#![no_std]` in any crate |
| Benches | `oxide-gfx/benches/3d_frame_orbit.rs`, `oxide-sexpr-importer/benches/jetson_import.rs` |
| `iced_test` / `iced_tester` | Present in `oxide-app` dev-dependencies |
| Async usage | `async fn`, `tokio::spawn`, `spawn_blocking` found in 20+ files |
| `let-else` usage | Not measured in HEAD; added by Phase 1 |

**Conclusion:** The project already uses Tokio, Rayon, Criterion,
and Iced headless testing. It does **not** yet use proptest,
loom, Miri, or `no_std`. The plan below does not re-implement
what already exists; it extends it.

---

## Phase 1 — `oxide-skills` Crate (Implemented)

**Skills covered:** `rust-pro`, `radical-first-principles`,
`ambition`, `be-ambitious` (partial).

**What was added:**

- `crates/oxide-skills/Cargo.toml` — workspace member, no
  runtime dependencies, `proptest` + `criterion` as
  dev-dependencies.
- `crates/oxide-skills/src/lib.rs`:
  - `FixedBuffer<const N: usize>` — const-generics fixed buffer.
    `push` returns `false` on overflow; never panics, never
    allocates. Makes "capacity is a compile-time property"
    machine-checkable.
  - `parse_u32_strict` — uses `let-else` early return.
  - `is_power_of_two` — branchless bit trick
    `n != 0 && (n & (n - 1)) == 0`.
- `crates/oxide-skills/benches/skills_bench.rs` — Criterion
  benchmark for `is_power_of_two`.
- `crates/oxide-skills/tests/prop_tests.rs` — proptest
  differential test against `u64::is_power_of_two` and a
  powers-of-two detection property.
- Root `Cargo.toml` updated to include `crates/oxide-skills`.

**Outside judge:** `cargo test -p oxide-skills` and
`cargo bench -p oxide-skills` must pass. Both ran green on
2026-12-20 (see §Verification).

**Why this is not just prose:** The first-principles claim
"we use const generics and zero-alloc helpers" is now backed
by a crate that the compiler checks. Deleting it breaks the
build; lying about it breaks the test.

---

## Phase 2 — `rust-async` Deepening ✅ IMPLEMENTED

**Skill covered:** `rust-async`.

**Baseline:** Tokio is present, but usage is ad hoc. No
documented policy on `spawn_blocking`, no semaphore/backpressure
pattern in the codebase, and no check that locks are not held
across `.await`.

**Implementation (done):**

1. ✅ Audited all `tokio::spawn` call sites: 1 plain
   `tokio::spawn` (`oxide-library-server/src/lib.rs:72`,
   I/O-bound lock-sweep loop — correct) and 30+ `spawn_blocking`
   (all CPU-bound bodies — correct). Full table in
   `docs/ASYNC_POLICY.md` §1.1.
2. ✅ Added async rules to `AGENTS.md` §2 (lock-across-await,
   spawn classification, bounded fan-out) and a gate script
   `scripts/check_async_rules.sh` that enforces all three.
3. ✅ Added `crates/oxide-skills/examples/async_backpressure.rs`
   — semaphore-bounded fan-out example; runs green
   (`accepted 1000 items with max 8 in flight`).
4. ✅ Documented the stream/iterator/spawn decision table in
   `docs/ASYNC_POLICY.md` §2.

**Target:** 100% of spawn sites classified; 0 locks held
across await points. **Judge:** `./scripts/check_async_rules.sh`
must exit 0.

**Verification (2026-12-20):**

```text
$ ./scripts/check_async_rules.sh
== Rule 1: lock-across-await ==
  PASS — 0 lock-across-await suspects
== Rule 2: plain tokio::spawn sites ==
  SITE crates/oxide-library-server/src/lib.rs:72 (classified)
== Rule 3: unbounded spawn-per-item ==
  PASS — no unbounded spawn-per-item pattern
ALL ASYNC RULES PASS

$ cargo clippy -p oxide-skills --examples --offline -- -D warnings
  PASS
$ cargo run -p oxide-skills --example async_backpressure --offline
  accepted 1000 items with max 8 in flight
```

---

## Phase 3 — `rust-concurrency` Deepening ✅ IMPLEMENTED

**Skill covered:** `rust-concurrency`.

**Baseline:** `rayon` is used in `oxide-compute` and
`oxide-rules`. No `loom` tests, no `Send`/`Sync` audit, no
deadlock-ordering documentation.

**Implementation (done):**

1. ✅ Added `loom` as a dev-dependency + `loom` feature to
   `oxide-skills`; added `two_thread_push_loses_no_updates`
   loom-exhaustive test (`cargo test -p oxide-skills --features loom`).
2. ✅ Audited all `Arc<Mutex<…>>` / `Arc<RwLock<…>>` /
   `Mutex` / `RwLock` usages; recorded inventory + ordering in
   `docs/CONCURRENCY.md`. Key finding: `library_file` (RwLock)
   is always outer, `git_lock` (Mutex) always inner — no
   deadlock cycle.
3. ✅ Verified `cargo +nightly miri test -p oxide-skills`
   passes clean (40s). Requires `MIRIFLAGS=-Zmiri-disable-isolation`
   because proptest's `getcwd` breaks Miri isolation — recorded
   as a known gap, not hidden.

**Target:** At least one loom-tested synchronization path.
**Judge:** `cargo test -p oxide-skills --features loom` passes.

**Verification (2026-12-20):**

```text
$ cargo test -p oxide-skills --features loom --offline
test loom_tests::two_thread_push_loses_no_updates ... ok
test result: ok. 4 passed; 0 failed

$ MIRIFLAGS=-Zmiri-disable-isolation cargo +nightly miri test -p oxide-skills --offline
test result: ok. 2 passed; 0 failed (40.08s)
```

---

## Phase 4 — `rust-pro` Sweep

**Skill covered:** `rust-pro`.

**Baseline:** Edition 2024, rust 1.97. Only 4 `unsafe`
occurrences in the whole workspace. No GATs, no AFIT/RPITIT
usage found.

**Implementation:**

1. Audit all 4 `unsafe` sites; add a safety comment to each
   (`// SAFETY: …`). (Pending.)
2. Search for `impl Trait` in trait definitions and
   `async fn` in traits; document whether AFIT/RPITIT is
   used or deliberately avoided. (Pending.)
3. Add a `docs/RUST_FEATURES.md` matrix listing which
   Rust 1.85+/2024 features are used vs. intentionally
   unused (GATs, const generics, let-else, etc.). (Pending.)
4. Phase 1 already added const generics and `let-else`;
   this phase records them in the matrix.

**Target:** Every `unsafe` has a `// SAFETY:` comment.
**Judge:** `grep -rn 'unsafe' crates/ | grep -v SAFETY`.

---

## Phase 5 — `be-ambitious` / `ambition` / `radical-first-principles`

**Skills covered:** `be-ambitious`, `ambition`,
`radical-first-principles`.

**Baseline:** Oxide uses `i64` nanometers internally and
zero-cost abstractions. No documented first-principles
analysis of the router, renderer, or file format.

**Implementation:**

1. Write `docs/FIRST_PRINCIPLES.md` applying the
   SpaceX Algorithm (make requirements less dumb → delete →
   simplify → accelerate → automate) to three areas:
   routing, rendering, and file format. (Pending.)
2. Record the assumption-shredder table: inherited dogma
   vs. fundamental truth, for each of the three areas.
3. Any "delete" claim must name the exact file/line and
   show the build still passes after deletion. No
   speculative deletions.

**Target:** At least one real deletion (≥10% of a module)
that passes `cargo check --workspace --all-targets`.
**Judge:** Build + test output, not assertion.

---

## Phase 6 — `be-delusional` / `be-delusional-extreme`

**Skills covered:** `be-delusional`, `be-delusional-extreme`.

**Baseline:** No benchmark targets are enforced in CI for
most crates. `oxide-gfx` has a 3D frame orbit benchmark
(`p99 < 16 ms` target noted in a comment).

**Implementation:**

1. Promote the 3D frame orbit p99 target into a CI gate
   (fail if p99 ≥ 16 ms). (Pending.)
2. Add a delusional-target table to
   `docs/BENCHMARKS.md`: current baseline vs. target vs.
   theoretical ceiling for every benchmarked operation.
   (Pending.)
3. No target may be set without a measured baseline.
   Guessing "100x faster" without a number is forbidden.

**Target:** Every benchmark has a baseline number recorded
before any optimisation is attempted.
**Judge:** `cargo bench` output committed to the doc.

---

## Phase 7 — `iced-ai-tools`

**Skill covered:** `iced-ai-tools`.

**Baseline:** `iced_test` and `iced_tester` are present in
`oxide-app` dev-dependencies. Headless widget-tree tests
exist (`widget_tree_real_user_test`,
`real_user_e2e_gui_workflow_test`).

**Implementation:**

1. Verify `cargo test -p oxide-app --test widget_tree_real_user_test`
   passes headless (no display). (Pending — re-run
   recorded in §Verification.)
2. Add a `.ice` scenario replay example under
   `crates/oxide-app/tests/ice_scenarios/` and document
   how to record new ones. (Pending.)
3. Confirm `iced_tester` is used, not just `iced_test`,
   for at least one scenario. (Pending.)

**Target:** At least one `.ice` scenario file committed
and passing.
**Judge:** Test output.

---

## Phase 8 — `surrealkit` Evaluation

**Skill covered:** `surrealkit`.

**Baseline:** Oxide uses no SurrealDB. There is no
`surrealkit.toml`, no `.surql` file, and no SurrealDB
dependency anywhere in the workspace.

**Implementation:**

1. **Honest answer first:** SurrealKit is *not* currently
   used and adding it would be scope creep. This phase
   records the gap instead of faking usage.
2. If a SurrealDB-backed store is added in the future,
   this phase will be reopened and a `database/`
   directory will be created per the skill's layout.
3. No change is made in this phase.

**Target:** Gap documented. **Judge:** `grep -rn surrealkit`
returns nothing (except this doc).

---

## Phase 9 — `systems-programming-rust-project`

**Skill covered:** `systems-programming-rust-project`.

**Baseline:** The workspace already follows a proper
multi-crate layout (32 crates, `edition = 2024`,
`rust-version = 1.97`, `[lints] workspace = true`).
It already exceeds the skill's scaffolding template.

**Implementation:**

1. Record that the workspace matches (and exceeds) the
   skill's requirements. No restructure is performed.
2. Verify every crate has `version.workspace = true`,
   `edition.workspace = true`, and `[lints] workspace = true`.
   (Pending — checked for `oxide-skills` only.)
3. No Cargo.toml restructure is allowed in this phase
   without a separate justification.

**Target:** All crates inherit workspace version/edition.
**Judge:** `grep -L 'version.workspace' crates/*/Cargo.toml`.

---

## Phase 10 — Workspace-Wide Lint & Format Gate

**Skills covered:** `rust-pro`, `be-ambitious` (partial).

**Implementation:**

1. Run `cargo fmt --check` and `cargo clippy -- -D warnings`
   after Phase 1. (Run — see §Verification.)
2. If either fails, fix formatting only; do not change
   logic in this phase.

**Target:** Both commands exit 0.
**Judge:** Command exit codes.

---

## Phase 11 — `unsafe` & `no_std` Audit

**Skills covered:** `rust-pro`, `ambition`.

**Baseline:** 4 `unsafe` occurrences. Zero `no_std` crates.

**Implementation:**

1. List all `unsafe` sites with file:line. (Pending.)
2. Record that `no_std` is not used; do not claim it is.
3. If a crate is made `no_std`, it must be tested with
   `cargo check --target thumbv7em-none-eabihf` or
   equivalent — otherwise the claim is not made.

**Target:** Complete `unsafe` inventory.
**Judge:** grep output.

---

## Phase 12 — Documentation & Skill Index

**Skills covered:** All.

**Implementation:**

1. This file (`docs/SKILLS_IMPLEMENTATION.md`) is the
   index. It lists every skill, its phase, and its status.
2. Phases 2–12 are marked **Pending** until their
   implementation is merged. Phase 1 is marked
   **Implemented** because the code is in the tree.
3. No phase may be marked done by editing only this
   file without a corresponding code/test change.

**Target:** Status of every skill is in one place.
**Judge:** This file itself.

---

## Verification

Commands run on 2026-12-19 against the working tree
(HEAD `70662b6` plus the Phase 1 files added in this
change). The working tree also contains 200 pre-existing
uncommitted files that were **not** touched by Phase 1.

```text
$ cargo test -p oxide-skills --offline
running 3 tests
test tests::fixed_buffer_rejects_overflow ... ok
test tests::parse_u32_strict_rejects_garbage ... ok
test tests::power_of_two_table ... ok
test result: ok. 3 passed; 0 failed

running 2 tests
test is_power_of_two_matches_reference ... ok
test powers_of_two_are_detected ... ok
test result: ok. 2 passed; 0 failed
```

Bench (Phase 1 judge):

```text
$ cargo bench -p oxide-skills --offline
is_power_of_two_1024  time: [196.89 ps 197.01 ps 197.19 ps]
(25B iterations, 100 samples, 10 outliers)
```

Note: a first `cargo test -p oxide-skills` (online) failed
with `transfer too slow` fetching `wasmtime` — a network
issue, not a code failure. The `--offline` run above is
the recorded verification.

---

## Summary Table

| Skill | Phase | Status |
|---|---|---|
| `be-ambitious` | 5 | 🟡 `docs/FIRST_PRINCIPLES.md` written; deletion pending |
| `ambition` | 5, 11 | 🟡 assumption-shredder + `unsafe`/`no_std` inventory in `RUST_FEATURES.md` |
| `radical-first-principles` | 5 | 🟡 `docs/FIRST_PRINCIPLES.md` written |
| `be-delusional` | 6 | 🟡 `docs/BENCHMARKS.md` written; CI gate not yet promoted |
| `be-delusional-extreme` | 6 | 🟡 delusional targets + honest floors recorded in master plan §4 |
| `iced-ai-tools` | 7 | ✅ 4 `.ice` scenarios replay headless |
| `surrealkit` | 8 | 🟡 gap documented (no SurrealDB in project) |
| `rust-pro` | 1, 4, 10, 11 | ✅ Phase 1 crate + all 5 `unsafe` sites annotated + `RUST_FEATURES.md` matrix |
| `rust-async` | 2 | ✅ Implemented |
| `rust-concurrency` | 3 | ✅ Implemented |
| `systems-programming-rust-project` | 9 | ✅ all crates inherit workspace version/edition/lints |
