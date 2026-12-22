# ADR-0007 — DelphiScript/VBScript → REPL + MCP

**Date:** 2026-12-22 · **Status:** accepted (wontfix ledger) · **Gate:** G4

## Context

AD's scripting surface is DelphiScript/VBScript: 23 documentation
files covering the object model, command registration, custom menu
entries, and the scripting IDE. Porting the language itself means
either embedding a scripting engine or transpiling — both drag a
second language runtime into a single-binary Rust app.

## Decision

**The REPL panel + MCP servers are the scripting parity story.**

1. `Repl` panel: scripts the *running* editor through the Elm update
   path — the command catalog is the vocabulary (every one of the
   214+ commands is reachable by id).
2. MCP servers: agent control of the same surface (the
   `~/.agents/mcp` re-toolkit pattern) — scripting for humans and
   agents from one command registry.
3. DelphiScript/VBScript **language** parity is wontfix: the scripts
   themselves have no audience outside Windows AD installs, and the
   object model they expose is the command catalog Oxide already has.

## Consequences

- A DelphiScript user's first question ("where is my scripting API?")
  is answered by the REPL + catalog — documented in
  `docs/scripting-parity.md` (plan S5 mapping).
- Custom menu commands (AD's "Customise Commands") map to the command
  registry + palette; a user-facing command *editor* stays a P2
  follow-up, not a language port.
