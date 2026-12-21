# ASYNC_POLICY.md — Async & Concurrency Rules

> **Status:** Phase 2 of `docs/SKILLS_IMPLEMENTATION.md`.
> **Baseline:** HEAD audit, 2026-12-20. All counts below are from
> `git grep` on the committed tree.

## 1. Audit Results

### 1.1 Spawn-site inventory (classified)

| Site | Kind | Classification |
|---|---|---|
| `crates/oxide-library-server/src/lib.rs:72` | `tokio::spawn` | **I/O-bound** — background lock-sweep interval loop. Correct: event-loop task, no CPU work. |
| `crates/oxide-app/src/app/dispatch/library/settings.rs:45,141` | `spawn_blocking` | CPU-bound (settings parse) — correct. |
| `crates/oxide-app/src/app/handlers/dock/panel_controls.rs:988` | `spawn_blocking` | CPU-bound (netlist solve) — correct. |
| `crates/oxide-app/src/app/handlers/document_files/git.rs:105` | `spawn_blocking` | CPU-bound (git read) — correct. |
| `crates/oxide-app/src/app/handlers/document_files/open.rs` (9 sites) | `spawn_blocking` | CPU-bound (`.snxsch`/`.snxpcb` read+parse, fan-out mounts) — correct. |
| `crates/oxide-app/src/app/handlers/menu/export/manufacturing.rs` (10 sites) | `spawn_blocking` | CPU-bound (CAM export) — correct. |
| `crates/oxide-app/src/app/runtime/history.rs:70` | `spawn_blocking` | CPU-bound (history read) — correct. |
| `crates/oxide-app/src/app/state/mod.rs`, `diff/git_loader.rs`, `library/mount.rs` | `spawn_blocking` | CPU-bound — correct. |
| `crates/oxide-cam-re/` (CAM extraction) | `spawn_blocking` | CPU-bound (Gerber/ODB++/Excellon parse + R-tree net extract). |
| `crates/oxide-router/` (autorouter) | `spawn_blocking` | CPU-bound (topological/push-and-shove routing). |
| `crates/oxide-sim/`, `oxide-rf/`, `oxide-cosim/` | `spawn_blocking` | CPU-bound (SPICE MNA, FDTD/MoM, VSM MCU co-sim). |

**Result:** 1 plain `tokio::spawn` (I/O-bound, correct), 30+
`spawn_blocking` (all CPU-bound bodies). **100% classified.**

### 1.2 Lock-across-await check

Heuristic: every `.lock()` / `.read().unwrap()` / `.write().unwrap()`
site checked for an `.await` within the following 60 lines (same
function scope).

**Result: 0 suspects.** No std lock is held across an `.await` in
the committed tree.

Method note: the heuristic is a grep-based approximation, not a
compiler proof. A future `scripts/check_async_rules.sh` should
re-run it on every commit (Phase 2 deliverable, script pending).

## 2. Decision Table (Stream vs Iterator, Spawn vs spawn_blocking)

| Situation | Use | Why |
|---|---|---|
| Source is sync (files, memory) | `Iterator` / `for` loop | No runtime needed. |
| Source is sync but work is heavy (parse, solve, CAM export) | `spawn_blocking` | Must not block the executor thread. |
| Source is async (network, tokio I/O) | `Stream` + `try_next` | Composable, backpressure-friendly. |
| Many async I/O tasks, bounded rate | `Stream` + `buffer_unordered(n)` | Limits concurrency without a semaphore. |
| Unbounded producer, bounded consumer | `tokio::sync::Semaphore` | Backpressure; see example below. |
| One-off event-loop task (sweeper, watcher) | `tokio::spawn` | I/O-bound, no CPU work. |
| Lock must span an await | `tokio::sync::Mutex` | Std `MutexGuard` is not `Send` across await. |

## 3. Example — Semaphore Backpressure

`crates/oxide-skills/examples/async_backpressure.rs` demonstrates
the bounded fan-out pattern: a producer streams work into a
`Semaphore`-gated consumer pool. Run with:

```bash
cargo run -p oxide-skills --example async_backpressure
```

## 4. Rules (enforced)

1. No `MutexGuard`/`RwLockReadGuard`/`RwLockWriteGuard` held across
   `.await` (AGENTS.md §2).
2. CPU-bound bodies go to `spawn_blocking`; plain `spawn` only for
   I/O-bound or event-loop tasks.
3. Fan-out uses bounded channels or a semaphore — never unbounded
   `spawn` per item.
4. Every new `tokio::spawn` site is added to the §1.1 table.
