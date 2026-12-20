# CONCURRENCY.md — Lock Inventory & Ordering

> **Status:** Phase 3 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Baseline:** HEAD audit, 2026-12-20. All sites from `git grep`.

## 1. Lock Inventory

Every `Mutex` / `RwLock` / `Arc<Mutex<…>>` / `Arc<RwLock<…>>`
in the committed tree, with its purpose and nesting rules.

| Site | Type | Purpose | Nesting |
|---|---|---|---|
| `crates/oxide-app/src/library/mount.rs:101` | `Arc<Mutex<Option<Result<PreparedMount, String>>>>` | One-shot mount payload (`PreparedMountCell::take`). Poison recovered, not propagated — the only writer is `take` itself. | Leaf — never held with another lock. |
| `crates/oxide-app/src/scene_shader.rs:52` | `Arc<RwLock<primitive::Storage>>` | Process-wide iced pipeline map on a cloned `Engine`; shared across windows. | Leaf — read during `prepare`, written per-window before draw. |
| `crates/oxide-router/src/interactive/async_solver.rs:47` | `Arc<Mutex<Option<SolverResponse>>>` | Latest solver response from the background routing worker. | Leaf — written by worker, read by UI. |
| `crates/oxide-library/src/adapters/local_git/mod.rs:92` | `RwLock<LibraryFile>` | In-memory parsed `.snxlib` view; parallel readers grab snapshots. | **Outer** — may be held while `git_lock` is acquired (see ordering below). |
| `crates/oxide-library/src/adapters/local_git/mod.rs:106` | `Mutex<()>` (`git_lock`) | HI-11: serialise in-process git operations; prevents libgit2 index `LOCK` races. | **Inner** — acquired inside `library_file` critical sections. |
| `crates/oxide-library-server/src/locks.rs` | `Mutex<HashMap<…>>` (`LockManager`) | Advisory lock service keyed on `(Uuid, FieldSet)` with idle TTL. | Leaf — server-side only. |

## 2. Lock Ordering

**Rule: `library_file` (RwLock) is always the outer lock;
`git_lock` (Mutex) is always the inner lock.** No code path
acquires `git_lock` before `library_file`, so there is no
deadlock cycle.

All other locks are leaves — never held while acquiring another.

## 3. Loom Coverage

`crates/oxide-skills/src/lib.rs` has a loom-exhaustive test
(`two_thread_push_loses_no_updates`) proving two threads
pushing into one `Mutex<FixedBuffer<4>>` lose no updates under
any interleaving.

Run: `cargo test -p oxide-skills --features loom`

## 4. Miri

`cargo +nightly miri test -p oxide-skills` passes clean, but
requires `MIRIFLAGS=-Zmiri-disable-isolation` because proptest's
failure-persistence calls `getcwd`, which Miri's default
isolation rejects. Recorded in Phase 3 verification.

## 5. Rules (enforced)

1. Lock ordering: `library_file` outer, `git_lock` inner. No
   reverse acquisition anywhere.
2. No std lock guard held across `.await` (AGENTS.md §2,
   `scripts/check_async_rules.sh`).
3. At least one loom-tested synchronisation path exists
   (`oxide-skills`).
4. Miri runs clean on `oxide-skills` with isolation disabled.
