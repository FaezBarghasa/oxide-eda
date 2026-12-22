# ADR-0008 — Connected Workspace / Altium 365 absent

**Date:** 2026-12-22 · **Status:** accepted (wontfix ledger) · **Gate:** G4

## Context

AD26's collaboration surface is the Connected Workspace (Altium 365):
13 documentation files covering workspace panels, sign-in, sharing,
snapshots, VCS integration, part-requests, and cloud data. It is the
single largest doc area Oxide does not mirror.

## Decision

**Offline-first wins; the workspace surfaces that matter locally are
built, the cloud ones are wontfix.**

1. **Built locally:** Projects panel + recents, git History panel
   (external VCS, `restore_at`), vault protocol part-requests +
   lifecycle + locks (`oxide-library-server`), OutJob release bundles,
   Project Releaser stage-gates.
2. **Wontfix:** sign-in, workspace connection, cloud share/snapshot,
   managed-project sync, the cloud icon in the Panels menu.
3. PRODUCT.md principle 1 ("Offline-First & Zero Telemetry") is the
   governing rationale; the wontfix ledger records it so audits stop
   re-flagging the gap.

## Consequences

- A workspace user loses cloud collaboration — accepted; the local
  surfaces cover the solo + team-git workflows.
- The Panels menu omits the cloud-icon rows; the check-mark semantics
  (open-panel indicator) still apply to every local panel.
