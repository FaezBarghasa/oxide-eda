# Oxide-EDA — Design DNA (extracted from the reference corpus)

> **Source of truth:** `reference/reference-pics/` (6,817 AD26 images),
> `reference/reference-docs/altium-designer/` (full AD26 doc tree),
> `DESIGN.md` (Oxide token set), `docs/UX_REFERENCE_ALTIUM.md` (interaction DNA).
> **Method note:** images were analyzed *filename-first* (the AD26 doc naming encodes
> surface, state, and version — e.g. `ActiveBOM_Pnl_Properties_RelatedBOMs_BOMHealth_
> IconTooltip_AD25_3.webp` names panel → properties tab → feature → state → version),
> cross-read against the doc tree. The images themselves are the pixel-golden targets
> for `iced_test` snapshots (see §6).

---

## 1. What AD26's DNA actually is

Five genes, all observable in the corpus:

1. **Properties-everywhere.** 101 of 458 panel images are `Properties` — the
   context-aware properties panel is the *center of gravity* of the entire UI.
   Everything else orbits the selection. Oxide's `properties_parameters` +
   `element_properties` panels are the right instinct; the DNA demands they become
   *selection-driven* (panel content = function of current selection, per
   `UX_REFERENCE_ALTIUM.md` §1.4).
2. **Component lifecycle as a first-class surface.** Components (60 panels),
   ManufacturerPartSearch (19+2), MPS-driven component creation (BCE_* family),
   `Dlg_EngineeringChangeOrder`, `Dlg_EditOperationPermissions`,
   `Dlg_UseComponentData`. AD26 treats a component as data with a lifecycle
   (release, revision, EOL, permissions), not a placed symbol.
3. **Reuse before design.** DesignReuse (36 panels) + `DesignReuseModern` —
   snippets/reuse blocks are a panel, not a menu item. Design starts from approved
   building blocks (Workspace docs: "designing only with elements released to and
   managed through the Workspace").
4. **Simulation & analysis get their own dashboards.** SimulationDashboard (29),
   PDNanalyzer (88), SIAbK (10), SimData, AdvancedAnalysisSettings. Analysis is a
   *destination*, not a dialog — engines get panels.
5. **Collaboration is chrome.** Share dialogs (25), CommentsAndTasks (12 panels +
   Jira integration + mentions/reply threads), CompareAndMerge (added/modified/
   removed icons), AnsysCollaboration, StorageManager. Even the *merge UI* has
   named states.

## 2. Panel inventory → Oxide coverage map

| AD26 panel family | Pics | Oxide equivalent | Verdict |
|---|---:|---|---|
| Properties | 101 | `panels/properties*.rs`, `element_properties`, per-editor properties panels | 🟡 exists; must become selection-driven & unified |
| Components | 60 | `panels/components.rs`, `components_panel/`, library browser | 🟡 partial (add-library-to-project is a TODO) |
| DesignReuse | 36 | — | 🔴 none |
| SimulationDashboard | 29 | `oxide-sim` engine only | 🔴 engine without surface (PLAN Phase 3) |
| Projects | 29 | `panels/projects.rs` | 🟢 exists |
| MPS / ManufacturerPartSearch | 21 | distributor adapters (DigiKey/Mouser/LCSC/JLCPCB) in `oxide-library` | 🟡 adapters without a search panel |
| PCB (family) | 20 | `pcb_canvas.rs`, DRC/stack/rules panels | 🟡 core exists; List/RulesAndViolations panels missing |
| PCBCoDesign | 15 | — | 🔴 none |
| Explorer | 15 | `panels/library.rs`, library browser tab | 🟢 exists |
| CommentsAndTasks | 12 | — | 🔴 none (post-v1.0 collab) |
| Manufacturing | 11 | `oxide-output` pipelines, outjob | 🟡 engines exist; panel thin |
| SIAbK (SI/EMI) | 10 | `oxide-rf`, `oxide-compute` | 🔴 engine without surface |
| ViewConfiguration | 8 | `panels/view_config.rs` | 🟢 exists |
| Requirements | 8 | — | 🔴 none (requirements→net traceability) |
| ObjectInspector | 3 | properties panels | 🟡 F11 Object Inspector exists per `.rcs` parity |
| CompareAndMerge | 3 | `src/diff/` + `AiDiff` panel | 🟡 exists for AI proposals; not for design merge |
| CodeExplorer / CallStack / Breakpoints | 3+ | — | 🔴 none (firmware co-sim companions) |
| StorageManager / SimData / AnsysCollab | 2 each | — | 🔴 none |

**Oxide today: 37 panels, ~7 families covered.** The DNA says the missing families are
not garnish — DesignReuse, Simulation, MPS-search, Requirements, and CoDesign are
*workflow centers*, and each maps to a PLAN.md phase (3, 4.4, 5, 7).

## 3. Dialog DNA (356 `Dlg_*` images)

Top families: **Share (25)** · **ProjectOptions (23)** · **OpenProject (16)** ·
**ImportWizard (15)** · **PCBRulesAndConstraintsEditor (10)** · **Activebom (9)** ·
Print (7) · OpenSolution (7) · UseComponentData (6) · EditOperationPermissions (6) ·
ReportManager (5) · PCBLayoutReplication (4) · NewLibrary (4) · ItemManager (4) ·
**EngineeringChangeOrder (4)** · DatabaseLibraryOptions (4) · AdvancedAnalysisSettings (4).

DNA rules extracted:
- **Every wizard has a guided, stateful flow** (ImportWizard 15 pics = multiple states
  of one wizard). Oxide modals are single-shot; the ImportWizard parity belongs to
  Phase 0.3 (importer) + Phase 4.4 (panels).
- **Rules get a dedicated editor** (`Dlg_PCBRulesAndConstraintsEditor`) — Oxide has
  `rules_wizard.rs` + `assets/rules.default.toml`; parity means a live constraint
  editor, not a TOML file.
- **ECO is a dialog** (`Dlg_EngineeringChangeOrder`) — design changes are reviewed
  objects. Oxide's forward-ECO works in tests; the *review surface* is missing.
- **Permissions are UI** (`Dlg_EditOperationPermissions`) — multi-user DNA, post-v1.0.

## 4. Token DNA (already encoded — keep and enforce)

`DESIGN.md` is the token source: sunken `#353535` → panel `#3B3B3B` → chrome `#404040`
→ elevated `#484848`, border `#545454`, text `#DCDCDC` (8.17:1), accent `#E8912D`,
selection `#6283A2`, status pass `#739155` / warn `#9B6548`. Hard gates: WCAG AA ≥ 4.5:1
every pair, **no raw unicode icons** (SVG assets only), 4/8px spacing rhythm,
150–220 ms damped springs with `prefers-reduced-motion`.

Additions from the corpus:
- **State-icons are named, never decorative** (`CompareAndMerge_Icn_Added/Modified/
  Removed`, `BOMHealth_IconTooltip`, `Icn_Error/Warning`) — every indicator maps to a
  defined state (AGENTS.md anti-pattern #7).
- **Version-stamped references**: AD26 names pics with the AD version that introduced
  the surface (`_AD26`, `_AD25_3`) — Oxide golden tests should carry the same
  provenance in test names.

## 5. Interaction DNA (from `UX_REFERENCE_ALTIUM.md`, confirmed by corpus)

- Right-click = pan (no-drag = context menu). Left = select. **Sacred.**
- Keyboard-first single-key tools (W/P/L/Space); shortcuts beat menus.
- No mode traps: Escape always returns to selection.
- Context-aware panels/toolbar/menus per editor context.
- The corpus proves AD26 invests in *micro-states* (compact vs normal mode for
  Components panel: `SwitchToCompactMode`/`SwitchToNormalMode`, `Compare_Compact`/
  `Compare_Normal`) — density is a user choice, persisted.

## 6. Pixel-golden workflow (consuming the corpus)

1. `iced_test::Simulator` renders each Oxide surface headless → PNG.
2. Layout-diff vs the matching `Pnl_*`/`Dlg_*` reference pic **ignoring color**
   (rebrand-safe; structure, density, and hierarchy must match).
3. Golden files live in `crates/oxide-app/tests/golden/pixels/<surface>.png` with a
   provenance comment naming the reference pic + AD version.
4. CI ratchet: goldens only change with an explicit review commit (same discipline as
   `commands.json`).
5. Seed order (highest user frequency first): Properties → Components → Projects →
   PCB Active Bar → DRC panel → BOM preview → Preferences.

## 7. Anti-slop gates (from AGENTS.md POLISHED-UI + corpus)

- [ ] ONE dominant color scheme (the `#3B3B3B` chrome family), one accent (`#E8912D`),
      one neutral scale — no competing neons.
- [ ] Every color communicates hierarchy or state (status dots = defined states only).
- [ ] Cards only for independent/interactive blocks; whitespace groups the rest.
- [ ] Consistent SVG icon set — zero emoji chrome, zero unicode glyphs.
- [ ] Spacing from the 4/8 scale only — no `p-[13px]` anywhere.
- [ ] Interchangeability test (uiux-storybook-architect): if a screen could ship for an
      unrelated company by swapping logo/headline/accent, it has no DNA yet — add the
      reason trace (`[USER]`/`[TASK]`/`[BRAND]`/`[A11Y]`).