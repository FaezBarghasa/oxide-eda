# INV-ORCAD — Cadence OrCAD X 26.1: Exhaustive Function/Feature/Tool Inventory

> **Subject:** Cadence OrCAD X 26.1 (internal version string `26.10.000`, per download-posting
> [tutbb.com](https://tutbb.com/threads/cadence-orcad-x-and-allegro-x-2026-1-v26-10-000-win-x64.196519/post-196547);
> desktop products dated **2026-09-30**, EDM/CIP servers **2026-10-09**, blog announcement
> **2026-10-22** [1][8]).
> **Method:** Web research — cadence.com, community.cadence.com, ema-eda.com (EMA Design
> Automation, *now part of Cadence*), eeVblog forum, YouTube — plus the local Altium interop docs
> and repo claims. **HARDWARE FACT: no OrCAD binary on this machine** (checked PATH, /opt,
> whole-disk find), so every non-local claim below is documentary evidence only.
> **Date:** 2026-12-16.
> **Why it matters:** `reference/REVIEW.md` §3 compares Oxide vs Altium 26 vs KiCad 9/10 but has
> **no OrCAD row** — this inventory is the first systematic OrCAD X pass for the project.

**Evidence grades** (per claim cluster, restated in §13):

| Grade | Meaning |
|---|---|
| `[verified-local]` | Grounded in a file in this repo (path cited) |
| `[web-official]` | cadence.com / community.cadence.com / ema-eda.com (EMA is now a Cadence company) |
| `[web-blog]` | eeVblog forum, YouTube, download mirrors — practitioner-grade, not vendor-confirmed |
| `[uncertain]` | Thin evidence; the section says what would fill it |

Short-URL keys used inline: **[1]** 26.1 release blog · **[2]** 25.1 release blog ·
**[3]** "OrCAD X — Anytime Anywhere" platform blog · **[4]** Cadence OrCAD X platform page ·
**[5]** Allegro X Design Platform page · **[6]** EMA OrCAD X overview · **[7]** EMA feature
matrix · **[8]** EMA version history · **[9]** eeVblog thread · **[10]** What's-New blog hub ·
full list in §14.

---

## 0. The 60-second map

| Question | Answer | Grade |
|---|---|---|
| Is OrCAD X a separate product or Allegro X rebranded? | **Both.** OrCAD X is the SMB/quick-turn *platform* (Capture + Presto + PSpice + OnCloud/CIP/EDM) that rides the **same Allegro X engine**: the feature matrix literally says the PCB editing environment is *"(Powered by Allegro X)"* **[7]**. Allegro X is the enterprise sibling (System Capture, APD, Collaboration Server, TimingVision). | [web-official] [7][5] |
| What is Presto? | The **new PCB layout canvas** introduced with OrCAD X (first "Presto icon" seen under *Cadence PCB 2023*, i.e. OrCAD X 23.1) [12]; "packs the power of PCB Editor in an appealing, intuitive interface with a dramatically reduced learning curve" **[3]**. Legacy PCB Editor remains reachable via **View ▸ Switch to Expert Layout** (25.1.5) **[8]**. | [web-official] |
| Does OrCAD X use `.brd`? | Yes — OrCAD **PCB Editor** (Allegro kernel) uses Allegro binary `*.brd`; Altium imports it via its Allegro importer + Extracta utility [verified-local `orcad-import.md`]. Capture schematics are `*.dsn`, libraries `*.olb` [verified-local]. `.opj` project files are **not confirmed** in any fetched source → `[uncertain]`, needs the installed help system. | mixed |
| What's the biggest thing Oxide/Altium/KiCad lack here? | **Constraint Manager** (hierarchical spreadsheet constraint model shared schematic↔layout), **In-Design Analysis** (Sigrity solvers running *on the canvas*), **LiveDoc/LiveBOM** (real-time docs + 1.6B-part supply chain), **real-time multi-user PCB team design**, and **generative AI placement/routing** — each is a whole product category in one license. | [web-official] |

---

## 1. The OrCAD X platform family — who does what

| Component | Role | Notes / evidence |
|---|---|---|
| **OrCAD X Capture** | Schematic capture. "Industry's most widely adopted commercial schematic design solution." Responsive UI, dynamic ERC, built-in mixed-signal simulation, cloud-connected reviews + threaded markups **[4]** | [web-official] [4] |
| **OrCAD X Capture CIS** | Database-driven variant: CIS = **Component Information System**; ODBC database of ratified parts → symbol/footprint links, 1-click BOM **[9]** (nctnico), part/footprint-mismatch prevention | [web-blog] [9] |
| **OrCAD X Presto** | New modern PCB layout canvas; reduced learning curve; searchable global Search panel; footprint Property-panel editing with live preview; SI/PI in-canvas via Sigrity **[2][3]** | [web-official] [3][2] |
| **OrCAD X PCB Editor / "Expert Layout"** | The legacy Allegro-kernel PCB environment; still shipped; Presto can switch into it mid-session (**View ▸ Switch to Expert Layout**, back via **Display ▸ Switch to Layout**, added 25.1.5) **[8]** | [web-official] |
| **OrCAD X PCB Layout** | Marketing umbrella for the layout product (Presto + Expert) on cadence.com **[4]** | [web-official] |
| **Constraint Manager** | Unified constraint engine across schematic + layout; hierarchical spreadsheet + graphical rule entry; **shared with Allegro X** (same docs cover "OrCAD X and Allegro X") **[6][7]** | [web-official] |
| **PSpice / PSpice Advanced Analysis** | Analog/mixed-signal SPICE simulator + stress/smoke/worst-case analysis; MATLAB/Simulink co-sim **[4][5]** | [web-official] |
| **OrCAD X CIP** | **Component Information Portal** — centralized component research, library management, new-part request (NPR) workflow; distributor data (DigiKey, Mouser, Arrow, Farnell, Newark) **[4]** | [web-official] |
| **OrCAD X EDM** | **Engineering Data Management** — design-data management, collaboration, traceability (server + client; 26.1 edition .NET 10.0) **[8]** | [web-official] |
| **OrCAD X OnCloud** | Cloud-native data & library management: version-controlled schematics/PCBs, real-time co-design, markup, permissions/IP control, hybrid desktop↔cloud, web viewer **[4]**; "instant access to your own PCB design and library data management environment from anywhere" **[6]** | [web-official] |
| **Allegro X** (sibling) | Enterprise platform: **Allegro X PCB Designer**, **Allegro X PCB System Capture** (multi-board system design cockpit), **Allegro X APD** (package), **Allegro X Collaboration Server** (NPR, PLM connectors, web review), **Allegro X Pulse** (reliability). Customer proof: Raspberry Pi, Schneider Electric, Kioxia, Velux **[5]** | [web-official] |
| **Allegro X AI** | AI-assisted layout product (cloud Cadence.AI app): generative placement, power/ground pour generation, critical-net auto-routing, DFM during generative layout **[4][5]** | [web-official] |
| **Sigrity X** (Aurora, Topology Workbench) | SI/PI/EMC analysis platform; Aurora impedance/coupling analysis runs *inside* the PCB canvas **[4]**; Topology Workbench became the primary topology-constraint UI in 26.1 **[8]** | [web-official] |
| **System Capture** | System-level multi-board design (3D system export `.scf`, MCM boards, reflection analysis) — Allegro X side; 26.1 added minimap, window stacking, pin renumbering, differential-pair creation via Constraint Manager **[8]** | [web-official] |
| **Pulse** | Reliability environment (custom variables, project archives/CPM) — Allegro X side **[8]** | [web-official] |
| **Design Entry HDL** | Legacy text-driven schematic flow — **replaced by System Capture in 25.1**; DE-HDL support discontinued in EDM **[2][8]** | [web-official] |
| **X Layout** | New layout UI for **Allegro X Artist and above** (26.1) — distinct from Presto; "new layout environment … for Allegro X Artist licenses and above" **[8]** | [web-official] |
| **OrCAD X Viewer** | Free, non-expiring desktop viewer + web viewer **[6]** | [web-official] |

**Alios / CIH check:** the task asked about "Alios" and "CIH". Web search for "Cadence Alios"
returns only Alibaba's AliOS — **no Cadence product named Alios found** in fetched sources. The
public data-management stack is **OnCloud + CIP + EDM**. Grade: `[uncertain]` — if "Alios" exists
it is newer than the public web; the installed help system would settle it.

---

## 2. Schematic capture — OrCAD X Capture

| Feature | Detail | Grade / source |
|---|---|---|
| Hierarchical & multi-sheet design | "Hierarchical blocks, hierarchical ports and off-page connectors" to communicate complex design intent **[7]** | [web-official] |
| Real-time DRC/ERC | "Continuously check design rules throughout the schematic process"; "dynamic ERC" **[7][4]** | [web-official] |
| Constraint definition in schematic | Define and track design requirements upfront; constraints video is filed under Capture **[7][4]** | [web-official] |
| Design variants | Manage multiple design variations in one project **[7]** | [web-official] |
| Simulation test bench | Configure *portions* of the design for simulation (all tiers) **[7]** | [web-official] |
| Built-in mixed-signal simulation | PSpice runs "directly from your schematic environment — no external tools required" **[4]** | [web-official] |
| CIS variants using cloud library parts | Feature video: CIS + cloud library variants [cadence.com video page, listed in search] | [web-official] |
| Schematic markup / review | "Highlight portions of the schematic, add comments, tag coworkers"; info embedded in the schematic; **share via web browser synced back to the file** (all tiers) **[7]**; "Design Review and Markup" is a 26.x What's-New item **[6]** | [web-official] |
| Live BOM | In-Capture BOM with real-time intelligence on **1.6 billion parts / 3,600 suppliers**, powered by **Sourcengine + Datalynq (Sourceability)**; availability, lifecycle risk, REACH/RoHS compliance, alternative suggestions **[4]** | [web-official] |
| Part search / placement | Integrated search across symbols, footprints, PSpice & 3rd-party models [12-FAQ]; direct integrations to **Ultra Librarian, Samacsys, SnapMagic** to search/validate/place **[4]** | [web-official] |
| Symbol / footprint editors | Symbol Editor (all tiers); Footprint Editor (Standard+); **Footprint Wizard**; **Pad Wizard** (Standard+) **[7]** | [web-official] |
| Design templates | Save/load `.dtp` design templates (25.1) **[2]** | [web-official] |
| Find & Replace on part properties | Enhanced in Capture CIS (25.1) **[2]** | [web-official] |
| File formats | Capture binary `*.dsn`, Capture library `*.olb`, legacy SDT `*.sch`, CIS config `*.dbc` (binary), Layout PCB `*.max`, PCB Editor `*.brd`, PCB library `*.llb` — as read/written by Altium's importers **[verified-local** `reference/reference-docs/altium-designer/design-tools-interfacing.md:48`, `orcad-import.md`, `orcad-export.md`, `orcad-cis-import.md`**]** | [verified-local] |
| `.opj` project files | **Not confirmed** in any fetched web source → `[uncertain]` (needs installed help) | [uncertain] |
| 26.1 schematics-side notes | Minimap navigation + window stacking appear under **System Capture** 26.1 notes, not Capture proper **[8]** — don't attribute to Capture | [web-official] |

---

## 3. Libraries & components

| Feature | Detail | Grade / source |
|---|---|---|
| Starter library | "Local & Integrated Cloud Library of Millions of Symbols, Footprints and 3D Models and Custom Library Creation" (all tiers) **[7]** | [web-official] |
| Ultra Librarian native integration | **Now part of Cadence**; 18M+ verified symbols/footprints/3D models from 2,500+ manufacturers; every model passes **30+ verification tests**, IPC/ANSI-compliant; real-time pricing/stock/lead-time/compliance; managed BOM submission to distributors **[4][5]** | [web-official] |
| CIP (Component Information Portal) | On-prem or cloud component database accessed directly in Capture; search/compare alternatives; reduce duplicate part creation; **NPR (new part request)** review/approval workflow; distributor intelligence (DigiKey, Mouser, Arrow, Farnell, Newark); Ultra Librarian supplies validated symbols, footprints, 3D models, **PSpice models**, datasheets **[4]** | [web-official] |
| CIP server (26.1) | CIP Server + Client for 26.1/25.1/24.1; **.NET 10.0**; 35/20-char password defaults; Compliance license folded into SiliconExpert credentials; larger BOM/bulk file transfers; user enable/disable admin; 5-failed-login lockout (15 min); example CIS `.dbc` for DB 8.1; IIS auth unlock steps **[8]** | [web-official] |
| EDM (Engineering Data Management) | Server + client; design data management, collaboration, traceability **[6][8]**; 26.1 edition: .NET 10.0, supports 26.1/25.1/24.1 clients **[8]** | [web-official] |
| CIS | Component Information System: `.dbc` configuration maps ODBC database → ratified components; Altium imports binary `.dbc` → DBLib **[verified-local** `orcad-cis-import.md`**]**; "1-click BOM", prevents part/footprint mismatch **[9]** | [verified-local]+[web-blog] |
| Part lifecycle management | Map lifecycle fields to parts; automated lifecycle updates (Standard+ tiers) **[7]** | [web-official] |
| Parametric part search | Search part database or included providers by parametric info; **Unified CAD Provider Search** places components with pre-built symbols/footprints/3D models (Capture tier: local library search only) **[7]** | [web-official] |
| Cloud shared part libraries | Verified parts in shared cloud library (Capture tier); **create** cloud shared libraries (Pro/ProPlus) **[7]** | [web-official] |
| Automated part creation | From Samacsys, Ultra Librarian, SnapMagic — parametric data + pre-built models pulled in (add-on, all tiers) **[7]** | [web-official] |
| Library extraction from designs | Presto: "Extract libraries directly from existing designs for simplified reuse" (25.1) **[2]** | [web-official] |
| Virtual Librarian Service | Cadence service building IPC-verified models at scale **[5]** | [web-official] |

---

## 4. PCB layout & routing — Presto X / PCB Editor

### 4.1 Environment & engine

| Feature | Detail | Grade / source |
|---|---|---|
| Dual environment | Presto (modern) **and** PCB Editor/Expert Layout (Allegro kernel) in one product; seamless switch both ways (25.1.5) **[8]** | [web-official] |
| Engine lineage | "PCB Editing Environment — **(Powered by Allegro X)**" **[7]**; "industry-standard … 64-bit multithreaded architecture … faster load times for large designs" **[6]** | [web-official] |
| Practitioner view | nctnico: "runs super fast… step up compared to Altium… Cadence doesn't allow random holes; you must place mechanical components — even an intern can't make a mess" **[9]**; passedpawn (Dec 2025): "**Don't use the Presto layout tool**… missing some really obvious features… learn Allegro" **[9]** | [web-blog] |
| Performance reputation | AndyC_772 on 17.4: "every possible feature… very stable… performance OK on a 6-year-old laptop" **[9]** | [web-blog] |
| Multi-instance | 26.1 **UHD (User-Host-Display) license**: one user, multiple PCB Editor instances on one machine, single checkout **[8]** | [web-official] |
| OS support | **Windows only** (forum OP + replies); legacy PCB Editor ran natively on Linux in 17.2/17.4 era, Capture did not **[9]** → `[web-blog]`, relevant to Oxide's Linux-native stance | [web-blog] |

### 4.2 Interactive routing

| Feature | Detail | Tier | Grade |
|---|---|---|---|
| Snake & scribble routing | Scribble a path with the mouse → converted to completed trace; snake mode for arcs | Adv+ | [web-official] [7] |
| Hug & shove | Contour existing features; move traces/vias out of the way | Adv+ | [7] |
| Bus routing | Route multiple nets simultaneously; drop to single-trace mode to finish | Adv+ | [7] |
| Z-axis delay | Included in propagation-delay & diff-pair phase checks | Adv+ | [7] |
| Heads-up display (HUD) | Color-coded real-time rule-adherence meter on canvas; **26.1: fully customizable HUD color schemes** | Adv+ | [7][8] |
| Scalpel cut traces | Edit only portions of existing routing | Adv+ | [7] |
| Delay tuning | Accordion, trombone, sawtooth styles for min-prop-delay / total-etch / relative-delay rules | Adv+ | [7] |
| Phase tuning | Single parameterized phase bumps per cline (width/height/style per bump) | Adv+ | [7] |
| Teardrops & tapered traces | Auto add/remove via settings | Adv+ | [7] |
| Structures | Via structures (via + cline stacks) for HDI surface→core transitions | Adv+ | [7] |
| Autorouting | **SPECCTRA** engine ("define parameters and automatically route") | all | [7] |
| Allegro X extras | **TimingVision**, **AiPT** (auto-interactive phase tune), **AiDT** (auto-interactive delay tune), dynamic shape voiding during routing — "DDRx in 1/3 the time" | Allegro X | [web-official] [5] |

### 4.3 Differential pairs

| Feature | Detail | Grade |
|---|---|---|
| Schematic-defined pairs | Define manually or automatically during schematic capture | [7] |
| Static phase control | Identify/correct length mismatch between pair nets on canvas | [7] |
| Dynamic phase control | Monitor & adjust phase *during* routing | [7] |
| Diff-pair rules | Gather control, coupling, primary gap, neck gap | [7] |
| Setup wizard | Auto-identify pair nets and define pairs | [7] |
| Unified auto-setup dialog | 25.1: "Differential Pair Automatic Setup dialog, consolidating all differential pair definition features" | [web-official] [2] |
| Auto-creation via Constraint Manager | 26.1 System Capture: automatic diff-pair creation now uses Constraint Manager capabilities (was TCL command + config file) | [8] |

### 4.4 Placement, shapes, HDI, flex

| Feature | Detail | Grade |
|---|---|---|
| Placement modes | Manual; **schematic-driven / cross-placement** (select in schematic → component attaches to cursor in PCB); cluster; **Autoplace** (by room/page/net); **placement replication**; match-schematic-placement | [7] |
| Dynamic shapes | Self-healing auto-updating shapes, real-time plowing & healing, pad suppression; layer-based shape copy/void | [7] |
| 26.1 Dynamic mode | Replaces "Dynamic Fill Smooth/Fast" fill modes: shapes update *during* editing with live preview; out-of-date shapes flagged, `Update All` before output | [web-official] [8] |
| HDI | Blind/buried/multi-drill vias; constraint regions (µBGA); same-net spacing for stacked/staggered; inset vias; via labels; staggered vias; stacked microvias/offset cores; split-stack selection; via layer selection | Adv+ | [7] |
| Vias & fanouts | Manual + **wizard-based fanouts** (linear, radial, via-in-pad); automated stitching/shielding vias; **automated via arrays** (EMI/crosstalk/resonance control; region = board/bounding box/shape; applies to cline/shape/pin/via) | [7] |
| Flex / rigid-flex | Region-based rules; inter-layer checks at rigid/flex transitions; contour routing; **3D bend + flex visualization**; **3D bend clearance checking**; flex fabrication notes; multi-zone definitions; multiple stackups per zone; crosshatch/solid dynamic zones with thermal-relief flashing; bend line/side/radius/angle management | Adv+ | [7] |
| 26.1 Manage Bends | Flex/rigid-flex bend workflows consolidated into one **Manage Bends** command; complex multi-section bends; **IDX V6** alignment | [8] |
| Backdrilling | Static (both sides, multiple depths) + **dynamic backdrill** (real-time updates during routing/placement edits) | Adv+ | [7] |
| Panelization | Define/test own PCB panel configurations | all | [7] |
| Testprep | Automated testpoint addition | all | [7] |
| RF structures | Trace→shape conversion (DXF/IDX imports); **AWR bi-directional interface**; antenna/coil builder (spiral inductors from parameters, on-canvas); trace shielding | Adv+ | [7] |
| Design reuse | Paste-special copy between designs; **technology files** (constraint reuse); materials library; stackup import/export; **circuit replicate**; **module reuse** | Adv+ | [7] |
| 26.1 footprint-editor pin renumbering | Sequential / Array / Radial / Sequential-Pick patterns; numeric/JEDEC/alphabetic formats; direction & start-pin control (OrCAD X **Pro**, Allegro X all tiers) | [8] |
| 26.1 pin copy/paste | Footprint Editor: copy/paste individual pins or groups, preserve arrangements | [8] |
| 26.1 RETAIN_NET_ON_CLINES | Property preserving net assignments when pins/vias/shapes temporarily removed or clines copied | [8] |
| 26.1 search-panel editing | Modify object properties directly from Search panel results; multi-select batch edit of one property across objects | [8] |
| 26.1 measurement | Point-to-Point Single Segment (P2PSS) & Multi-Segment (P2PMS) modes; snap/database points; retained measurements; HUD updates | [8] |
| 26.1 layer navigation | Keyboard shortcuts cycling visible layers from canvas | [8] |
| 26.1 cursor customization | Cross / Infinite Cross / Octal styles; colors; infinite-cross angle; persisted in user settings | [8] |
| 26.1 layer defaults | Updated default colors/stipples for Place Bound, DFA Bound, Silkscreen, Soldermask, Pastemask on new boards | [8] |

### 4.5 3D & MCAD

| Feature | Detail | Grade |
|---|---|---|
| Native real-time 3D | "Fast realistic 3D built-in" (all tiers) | [7] |
| 3DX Canvas | 26.1: original 3D Canvas **removed**, replaced by **3DX Canvas**; extended to viewer apps; system files openable as primary design | [web-official] [8] |
| STEP / IDX | 3D viewer supports **STEP model imports** and **IDX exchange**; rigid & flex form-fit validation **[4]**; STEP/STL/IGES import **[7]** | [web-official] |
| MCAD co-design | Bi-directional real-time with **SOLIDWORKS, CATIA, Siemens NX, Autodesk Fusion, PTC Creo**; MCAD-driven component placement; rigid-flex synchronization (NX/SOLIDWORKS) | [7][4] |
| 3D clearance | 3D clearance & collision detection with DRC markers in the 3D canvas | [7] |
| 26.1 3D system export | System-level designs export to 3D system via **`.scf` System Configuration File**; updates preserve 3D config (System Capture) | [8] |
| OpenGL requirement | Practitioner: VirtualBox lacks OpenGL 4.3 → no 3D/STEP rendering; needs VMware or bare metal **[9]** | [web-blog] |

---

## 5. Constraints — Constraint Manager object model

| Constraint domain | Contents | Grade |
|---|---|---|
| Entry modes | **Spreadsheet-based hierarchical** rule entry + **graphical constraint entry** on canvas | [7] |
| Physical | Trace width, neck width, via rules | [7] |
| Spacing | Spacing + same-net spacing (lines, shapes, objects) | [7] |
| Differential pairs | Widths, gaps, **gather control**, primary/neck gap | [7] |
| Electrical | Wiring, vias, **impedance**, total etch length, differential pairs | [7] |
| Layer sets & matched groups | Layer-set wiring rules (impedance/shielding/return path) on nets, XNets, diff pairs, buses; **match groups** (delay/length equality or relative targets) | [7] |
| Propagation delay | Min/max + relative propagation delay | [7] |
| Region-based | Region-specific rules (e.g. BGA escape areas) | [7] |
| Return path | Return-path discontinuity identification constraint | [7] |
| DFM rules | Manufacturing / fabrication / assembly / test rule configuration | [7] |
| Unified interface | "A unified interface across schematic and layout environments… dynamic feedback, hierarchical rule systems, constraint grouping" | [web-official] [4] |
| 26.1 Net Override mode | Constraints panel mode switch: **Rule Set** (constraint sets + inheritance) vs **Net Override** (direct per-net constraint review/edit) | [8] |
| 25.x canvas constraints panel | "Assigning and visualizing constraints directly from the PCB canvas" **[8]**; screenshot [19-img] | [web-official] |
| Topology Workbench | 26.1: primary interface for electrical constraint topologies + topology simulation through Constraint Manager; **Signal Explorer dropped**; T-point branch symbols (matching rules from T-point to pins); Mapping Tags for ambiguous pin schedules; ideal TL* auto-regeneration (no manual T-lines) — gated **OrCAD X Pro** + all Allegro X tiers | [8] |
| XNETs | Extended Nets: multi-net driver/receiver connections | [7] |
| Pin delay import | CSV/Excel/Constraint-Compiler sources; 26.1 adds auto-detection, validation, pre-import review | [2][8] |
| Constraint reuse | Technology files carry generic + layer-specific constraints between designs | [7] |
| Pre-layout topology | "Graphical topology definition and exploration within OrCAD Capture to determine necessary rules" (pre-layout SI) | [7] |

---

## 6. Simulation — PSpice & in-design analysis

| Feature | Detail | Grade |
|---|---|---|
| PSpice core | DC, AC, transient, bias-point analyses; **Monte Carlo, Smoke, worst-case**, noise analysis, parametric sweeps **[4]**; "hundreds of behavioral models + massive vendor-specific library" **[4]**; **35,000+ passive/active vendor models**, true mixed-signal incl. ADC/DAC **[5]** | [web-official] |
| Node cap | Standard & Pro: **250-node** limit on transient/DC/AC/bias-point sims | [web-official] [7] |
| 26.1 PSpice — personas | Persona-based simulation configuration: predefined simulator-option sets from config file; Persona dropdown in New Simulation; individual options override persona values | [8] |
| 26.1 PSpice — libraries | **+TAIYO YUDEN & Murata** component libraries (~10,000 passive components) bundled; integrated with PSpice search | [8] |
| 26.1 PSpice — IFTEXT | Condition-based runtime model/subcircuit selection (parameter-driven) → model sweeps & variant analysis without manual edits | [8] |
| 26.1 PSpice — smoke derating | Resistor derating by **ambient or terminal temperature** (ambient mode new) | [8] |
| 26.1 PSpice — quantum noise | Quantum-corrected resistor Johnson-Nyquist thermal noise (matters at high frequency / low temperature) | [8] |
| 26.1 PSpice — measurements | `matlabfunctionN` (implicit arg count, up to 10 args); **generic MATLAB and Tcl measurement functions** for custom analysis | [8] |
| MATLAB/Simulink | Co-simulation for mechatronic/system-level analysis | [4][5] |
| 25.1 PSpice | Non-linear passive devices + **memristors**; **GaN MOSFET models**; ISO 16750-2 automotive transient sources; `.MODELSTEP` model sweeps; enhanced `.MEASURE` | [2] |
| Encryption | `PSpiceEnc` CLI re-encrypts model libraries with enhanced engine (25.1.5) | [8] |
| Transmission lines | "Non-linear magnetics and **transmission line modeling** for full signal simulation" **[5]** — the PSpice LiLine family the task asked about is not named in fetched pages → `[uncertain]` on the "LiLine" brand specifically | [web-official]/[uncertain] |
| **In-Design Analysis (IDA)** | Sigrity solvers *on the PCB canvas*, color-coded overlays + tabular results: **Impedance, Coupling** (all tiers listed) + **Crosstalk, IR drop, Current Density, Return Path, Thermal** (junction & case temps) marked "+ Add-on" **[7]**; "integrated Sigrity X Aurora's impedance and coupling analysis right within the PCB layout environment" **[4]** | [web-official] |
| 26.x IDA expansion | "Access all the **Sigrity X IDA solvers natively** within your PCB canvas for in-design SI/PI/EMI analysis" (EMA What's New) **[6]** | [web-official] |
| Post-layout SI | Full Sigrity X platform (Aurora, Topology Workbench); 26.1: LPDDR6 & HBM4 DDR measurement support, PCIe **Gen 7** serial-link validation, multi-channel analysis, **Grid Curve Viewer**, IBIS-EMD models, auto broadband-SPICE extraction, RLGC generation from layout structures (IME workflow) | [web-official] [1][8] |
| Oxide hook | `crates/oxide-sim/src/simulator/pspice_cli.rs` — **PSpiceCliSimulator**: external OrCAD PSpice CLI batch runner already exists in Oxide | [verified-local] |

---

## 7. Manufacturing outputs

| Output | Detail | Grade |
|---|---|---|
| General formats | **Gerber 274x, NC Drill, NC Route, IPC-2581, ODB++, IPC-D-356 netlist** "and more" (Capture tier: Limited) | [web-official] [7] |
| LiveDoc | **Real-time manufacturing drawings**: template-based views/tables/charts, dimensions & leaders, drill tables, component views, auto-synced to PCB canvas, PDF export, reusable templates; 25.1 added callout shapes + balloon leaders | [web-official] [7][2] |
| DesignTrue DFM | Real-time DFM checks while working: **DFF** (copper spacing, outline, annular ring, acid traps…), **DFA** (package spacing, pastemask spacing…), **DFT** (testpoint spacing, under-component, min pad size); wizard imports manufacturer fab specs / IPC presets | [web-official] [7] |
| 26.1 DFA component checks | Five new component-level assembly checks (escape routing, pad dispersal) for BGA/high-density packages — **Allegro X Venture** tier | [8] |
| Release recipes | "Release to Manufacturing Recipes — automate and customize manufacturing package delivery" | [7] |
| Intelligent PDF | Schematic/PCB → PDF for stakeholders | [7] |
| 3D/mech exchange | STEP, STL, IGES import; DXF & IDX import/export | [7] |
| PnP / assembly | **Not explicitly found** as a named output in fetched pages (LiveDoc assembly drawings + DFA imply assembly data, but a dedicated pick-and-place file generator is unconfirmed) → `[uncertain]`, needs help system | [uncertain] |
| Free viewer | Non-expiring desktop viewer + web viewer for stakeholders | [6] |

---

## 8. Import / export & interop (with Altium)

### 8.1 What Altium reads/writes (local, definitive)

| Direction | Formats | Evidence |
|---|---|---|
| Altium imports from OrCAD | Capture designs `*.dsn` · Capture libraries `*.olb` · Layout PCB `*.max` · **PCB Editor `*.brd` (requires the Allegro importer + Extracta utility)** · PCB libraries `*.llb` · CIS config `*.dbc` (binary) · SDT `*.sch` — up to OrCAD 17.4 | [verified-local] `design-tools-interfacing.md:48`, `orcad-import.md`, `allegro-import.md` |
| Altium exports to OrCAD | SDT `*.sch` · **OrCAD v7 Capture `*.dsn`** · Capture library `*.olb` · **OrCad/PCB2 netlist** `*.net` | [verified-local] `orcad-export.md` |
| Quirk noted | The mirrored `orcad-import.md` and `orcad-export.md` in `reference-docs` contain the *same export-oriented* content — the import direction is documented in the interop table + CIS page, not a dedicated import page | [verified-local] |

### 8.2 What OrCAD X reads/writes (web)

| Direction | Detail | Grade |
|---|---|---|
| Foreign CAD translators | **Altium, PADS, Eagle translators**: schematic translation (Altium, Eagle), PCB translation (Altium, PADS, Eagle), symbol & footprint translation — Standard tier and above; Capture tier: Limited | [web-official] [7] |
| OrCAD ↔ Allegro | Same kernel: OrCAD PCB Editor `*.brd` files are Allegro binary files (Extracta translates binary→ASCII for Altium) [verified-local]; 26.1 adds `axlWriteDeviceFile` SKILL fn for device-file generation | mixed |
| Downrev | "How to Downrev a PCB File with OrCAD and Allegro" — blog how-to exists (file downgrade path) | [web-official] [10] |
| Neutral/mech | STEP, STL, IGES in; DXF, IDX out/in | [7] |
| RF | Bi-directional AWR interface | [7] |
| PLM | Out-of-the-box connectors: **Oracle/Agile, PTC Windchill, Siemens Teamcenter, Dassault 3DEXPERIENCE (+ Works)**; push BOM/3D/deliverables in one click; PLM/ERP/MRP integration is an add-on in OrCAD X tiers | [web-official] [5][7] |
| Structures | Optional **eXML export** of high-speed parameterized structures | [8] |

---

## 9. Scripting & automation

| Layer | What exists in 26.1 | Grade |
|---|---|---|
| **SKILL** (Allegro's language) | Confirmed & active: 26.1 **new** fns `axlDBCreateHierInstance`, `axlBCCreateHierInstances`, `axlDBCreateHierTerminal`, `axlMultiSubstrateGetContactReport`; **enhanced** fns include `axlDBAssignNet`, `axlDBCreateComponent`, `axlDBCreateModuleInstance`, `axlWriteDeviceFile`, `axlDBChangeText`, `axlDBCheck` (DBDoctor-equivalent), `axlDGridGet/Set`, `axlGetGroupFromItem`, `axlDBCreatePin`, `axlDBCreateSymbol`, `axlDBCreateSymbolSkeleton`, `axlEnterEvent` (UI interaction events), `axlEventSetStartPopup` (custom context menus), `axlReportGenerate` | [web-official] [8] |
| **Tcl** | Confirmed: System Capture diff-pair creation historically "invoked a TCL command and relied on a configuration file" (26.1 moves it into Constraint Manager) **[8]**; PSpice gains "generic MATLAB and **Tcl** measurement functions" **[8]** | [web-official] |
| **Python** | **Not confirmed** in fetched pages. Evidence it exists in spirit: YouTube video *"Using AI in Cadence OrCAD X 26.1 Script Generation"* (Univ. of Hartford) — AI generating scripts in 26.1. Whether the scripted surface is Python, SKILL/Tcl, or AI-authored anything is `[uncertain]` → the installed help + that video's description would settle it. | [uncertain] |
| Automation & scripting layer (layout) | Listed as a tier feature: "Automate common processes during the PCB layout process with scripting" (Capture tier: Limited) | [web-official] [7] |
| Simulation scripting | PSpice "automation and scripting to reduce setup time, enforce simulation standards, run validations at scale" **[4]**; `PSpiceEnc` CLI **[8]**; batch CLI runner is exactly what Oxide's `PSpiceCliSimulator` drives | [verified-local] |
| AI script generation | 26.1 video surface (see above) | [web-blog] |

---

## 10. Team & cloud

| Feature | Detail | Tier / grade |
|---|---|---|
| **OrCAD X OnCloud** | Cloud-native data & library management: centralized verified components, version-controlled schematics/PCBs, real-time co-design, markup/commenting, external contractor access with permission/IP control, encryption + audit trails, **hybrid desktop↔cloud**, unified **web-based schematic & PCB viewer** (no install) | all tiers / [web-official] [4] |
| Simultaneous layout | "Two designers can simultaneously work on a single layout design" from Cloud login (platform blog, 2024) | [web-official] [3] |
| PCB real-time co-design | "Real-time multi-person PCB design… live updates, synchronized routing, conflict resolution" | Pro+ / [web-official] [4][7] |
| Workspaces | Cloud workspace for individual use (Capture+); **shared cloud workspaces** with managed user roles & permissions (Pro/ProPlus); controlled external collaborator/partner access; **on-prem workspaces** (add-on) | [web-official] [7] |
| My Workspace | Default per-user workspace; admins create additional collaborative workspaces via Workspace Configuration GUI | [web-official] (search-result page, PCB Libraries Made Easy webinar) |
| Design review & markup | Schematic markup (all tiers); **PCB markup (Standard+)**; share markup via web browser synced back to CAD file; 26.x What's-New: "dedicated markup layer" | [web-official] [6][7] |
| Design viewers | Desktop + web-based viewers for schematics and PCBs (all tiers) | [7] |
| File management & version control | "Track change dynamically as you work" (all tiers); version-controlled design data in central DB (Collab Server) | [7][5] |
| License device installs | Single-user license installs on **up to 5 devices** ("OnCloud licensing"), 25.1 | [web-official] [2] |
| Offline borrowing | OnCloud license borrowing for offline use (25.1, Capture) | [2] |
| Real-time license visibility | 25.1.5: license availability shown next to each license in Product Choices dialog + Refresh icon | [8] |
| 26.1 archive fidelity | Pulse custom variables preserved in project archives (CPM file) for handoff to users outside the Pulse environment | [8] |
| EDM/CIP servers | Server+client pairs for 26.1/25.1/24.1; .NET 10.0; SQL login policy; IIS auth; login lockout | [8] |
| Enterprise collab (Allegro X) | Collaboration Server: NPR system, PLM connectors + API, browser access for non-engineers, Live BOM, version control, design-reuse IP | [web-official] [5] |

---

## 11. AI features in 26.x

| AI feature | Detail | Grade |
|---|---|---|
| **Allegro X AI** | Cadence.AI cloud application: **generative component placement** (traditional physical-design algorithms + generative AI, explores larger solution space, optimizes wire lengths under constraints), **automated power/ground plane generation** ("AI Copper"), **critical-net auto-routing** respecting electrical + manufacturing constraints; DFM checked *during* generative layout | [web-official] [4][5] |
| AI add-ons in OrCAD X tiers | **AI Placement, AI Routing, AI Copper** listed as "+ Add-on" in *all four* tiers' feature matrix — i.e. never bundled | [web-official] [7] |
| 26.1 AI routing | "Enhancements to **X AI routing** technologies and new **X AI Power/Ground Generator**, improving routing productivity" (Allegro X PCB Editor/APD section of the 26.1 blog) | [web-official] [1] |
| **AuraStack AI** | "Agentic AI for PCB and advanced packaging design" — Level-5 autonomous agentic AI super agent in Cadence's nav | [web-official] [4] (nav) |
| **Allegro AI Studio** | "AI-driven platform for full-flow advanced packaging, PCB, and multiphysics analysis" | [web-official] [4] (nav) |
| Optimality Intelligent System Explorer | AI-based optimization engine; 25.1: extended to PDN Impedance & Power Ripple Analysis | [web-official] [5][2] |
| AI script generation | "Using AI in Cadence OrCAD X 26.1 Script Generation" (YouTube, Univ. of Hartford / Parkash Kumar) | [web-blog] |
| Customer proof | Kioxia: "automate the placement and routing of IC package and PCB reference designs with Allegro X AI… order-of-magnitude reduction in design turnaround"; Schneider Electric: "significantly shorten our development cycle" | [web-official] [5] |
| Contrast w/ siblings | Altium: AD Insights (cloud-only) 🟡; Oxide: local Signal AI copilot + MCP + UTCP, offline 🟢 [verified-local] `reference/REVIEW.md:152` — OrCAD/Cadence sits cloud-side like Altium, but ships *generative layout* rather than just a copilot | mixed |

---

## 12. Tiers, packaging & pricing

### 12.1 OrCAD X PCB suite (EMA store, official channel)

| Tier | Price | Best for | Key gates vs lower tier |
|---|---|---|---|
| **Capture** | from **$639/yr** | Schematic-only teams, outsourced layout | Symbol editor only (no footprint editor); local library search; Limited Constraint Manager/markup/co-design; no PCB layout product |
| **Standard** | from **$1,699/yr** | Individuals/small teams, full front-to-back flow, no advanced team/high-speed/flex needs | + Footprint editor, PCB markup, diff pairs, HDI, design reuse, advanced routing, 250-node sim cap |
| **Pro** ("most popular") | from **$2,699/yr** | Automation, flex boards, collaboration, shared libraries, high-speed/power/RF/sim | + Real-time co-design, shared cloud workspaces, external collaborator access, Topology Workbench, reusable multi-design analysis configs, footprint renumbering |
| **Professional Plus** | (Cadence page; no public price found) | "Best in SPICE and mixed signal analysis" | + full PSpice/advanced analysis surface |

Sources: [6] (US prices), [4] (tier names/positioning), [7] (full matrix). All suites include
**on-prem or cloud data hosting, Live Local support, perpetual & time-based licensing** **[6][7]**.

### 12.2 EU/channel prices (forum, Feb 2026) [web-blog]

| Tier | Time-based single | Time-based floating | Perpetual floating |
|---|---|---|---|
| Standard | €1,531 | €1,902 | €6,140 |
| Professional | €2,413 | €3,016 | €9,720 |

(LTimko, eeVblog **[9]** — `[web-blog]` grade; differs from EMA's US "starting at" USD figures.)

### 12.3 Add-ons & other packaging facts

| Fact | Grade |
|---|---|
| Add-ons: AI Placement / AI Routing / AI Copper; Crosstalk / IR drop / Current Density / Return Path / Thermal IDA overlays; BOM variants; CIS; automated part creation; PLM/ERP/MRP; on-prem workspaces | [web-official] [7] |
| Free non-expiring **OrCAD Viewer** (desktop + web) | [web-official] [6] |
| 30-day free trials (Pro SKU); **Academic program**: free access + training + certification | [web-official] [6] |
| Legacy license names seen in the wild: "OrCAD X Basic" (forum question), "POX200 level" (forum) | [web-blog] [9] |
| Allegro X tiers named in release notes: **Artist**, **Designer Plus**, **Venture** (e.g. 26.1 DFA checks = Venture; parameterized structures = Designer Plus/Venture; new layout UI = Artist+) | [web-official] [8] |
| Windows-only desktop products; historical Linux PCB Editor support (17.2/17.4 era) | [web-blog] [9] |

---

## 13. The 26.1 release digest (version-critical section)

Release: desktop products **2026-09-30**; EDM/CIP servers **2026-10-09**; announcement blog
**2026-10-22** **[1][8]**. Version string `26.10.000` **[tutbb mirror]**.

| Product (26.1) | Headline changes |
|---|---|
| **PCB Editor** [8] | UHD multi-instance license; reusable multi-design analysis configs (Smart Configuration / LayoutLink) [Pro]; **Topology Workbench replaces Signal Explorer** (T-points, Mapping Tags, auto TL) [Pro]; Search-panel property editing + batch multi-object edit; **3DX Canvas replaces 3D Canvas** (Manage Bends, IDX V6, 3D system files); Dynamic shape mode replaces Smooth/Fast fill; component-level DFA checks [Venture]; RETAIN_NET_ON_CLINES; high-speed parameterized structures [Designer Plus+] with eXML export; **new + enhanced SKILL fns** (§9); cursor customization; layer-color/stipple defaults; footprint-editor pin copy/paste |
| **X Layout** [8] | New layout UI for Allegro X Artist+; IPC-compliant footprint templates (hundreds, regenerable); module selection support; constraints panel Net Override mode; interactive HUD customization; **pin renumbering** (4 patterns, 3 formats) [Pro]; recall-last-visibility; P2PSS/P2PMS measurement; keyboard layer navigation |
| **System Capture** [8] | 3D system export (`.scf`); MCM board support; Clarity 3D QS solver → RLGC extraction; LayoutLink reflection analysis; reliability parameter profiles (CSV); Pulse variables in CPM archives; **minimap**; window stacking (tabs); diff-pair creation via Constraint Manager; pin-delay import validation; module management; HUD/cursor customization |
| **PSpice** [8] | Personas; TAIYO YUDEN + Murata libraries (~10k parts); IFTEXT conditional models; ambient-temp resistor derating in Smoke; quantum-corrected Johnson-Nyquist noise; matlabfunctionN + generic Tcl measurements |
| **Sigrity X (Aurora / Topology Workbench)** [1] | Multi-design signal analysis; reusable System Configuration + LayoutLink; **LPDDR6 & HBM4** DDR reporting; **PCIe Gen 7** serial-link validation; Grid Curve Viewer; IBIS-EMD + linear buffer models; auto broadband-SPICE extraction; SPICE-compatible RLGC from layout (IME) |
| **EDM / CIP servers** [8] | First 26.1 editions 2026-10-09; .NET 10.0; password policies; CIP compliance license → SiliconExpert credentials; larger file transfers; user administration; login lockout |
| **AI (blog)** [1] | X AI routing enhancements; **X AI Power/Ground Generator**; ECAD-MCAD workflow enhancements; 3DX Canvas multi-board system exploration |

**25.1.5 (2026-07-31)** worth remembering: Presto ⇄ Expert Layout **seamless switching**
(View ▸ Switch to Expert Layout / Display ▸ Switch to Layout); real-time license availability in
Product Choices; PSpiceEnc enhanced encryption; DesignTrue DFM wizard supports `.mdd` modules;
Route Vision CSV export (Vision Manager); perf improvements (via structures, DRCs, placement) **[8]**.

**25.1 (2025-10-29)** context [2]: Allegro X AI Advanced Substrate Router; OpenType fonts incl.
**Mooretronics symbol font** (Presto + Allegro X); new Search/Reports/Constraints panels; unified
diff-pair setup dialog; Smart Search; **Design Entry HDL replaced by System Capture**; DE-HDL
dropped from EDM; Presto footprint Property-panel editing; library extraction from designs;
LiveDoc balloons; web markups; in-canvas SI/PI via Sigrity; 5-device single-user licensing;
Sigrity Aurora DC-resistance + multi-die thermal workflows; Optimality in PDN analysis.

---

## 14. Reference pictures (cited image URLs)

> Images are cited from product/overview pages; descriptions derive from surrounding page
> context and alt text (bytes not pixel-inspected — web fetch returns text).

| # | Image URL | Surface depicted |
|---|---|---|
| img-1 | https://www.ema-eda.com/wp-content/uploads/2024/05/OrCAD-X-Presto-Video-UI-Overview-1024x576.jpg | **OrCAD X Presto layout canvas** with automated trace routing — the hero frame of the Presto UI-overview video on EMA's OrCAD X page **[6]** |
| img-2 | https://www.ema-eda.com/wp-content/uploads/2025/12/OrCAD-X-Presto-Walkthrough-1024x638.png | **Presto walkthrough** training thumbnail (EMA Academy, Dec 2025) — modern Presto layout environment UI **[6]** |
| img-3 | https://www.ema-eda.com/wp-content/uploads/2025/10/TrueType-Font-Support.png | **TrueType font support in layout** — custom font/silkscreen text in the PCB canvas (25.x What's New) **[6][8]** |
| img-4 | https://www.ema-eda.com/wp-content/uploads/2025/04/ida_visual.png | **In-Design Analysis visual** — SI/PI solver overlays on the PCB canvas (Enhanced In-Design Analysis What's New) **[6]** |
| img-5 | https://www.ema-eda.com/wp-content/uploads/2023/11/Markup_Step10.png | **Web viewer markup** step — browser-based design review/comment surface (26.x What's New) **[6]** |
| img-6 | https://www.ema-eda.com/wp-content/uploads/2025/10/systemcapture_editing-1024x614.png | **System Capture unified design cockpit** — X Layout accessed inside System Capture (25.x What's New) **[8]** |
| img-7 | https://www.ema-eda.com/wp-content/uploads/2024/03/getcurrent_constraints-295x300.png | **Constraints panel** — constraint assignment/visualization from the PCB canvas (25.x What's New) **[8]** |
| img-8 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/tools/orcad-x-capture.jpg | **OrCAD X Capture** product image on cadence.com **[4]** |
| img-9 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/tools/orcad-x-pcb-layout.jpg | **OrCAD X PCB Layout (Presto)** product image on cadence.com **[4]** |
| img-10 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/tools/cip-product.jpg | **CIP (Component Information Portal)** product surface **[4]** |
| img-11 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/tools/pspice.jpg | **PSpice** simulation product image **[4]** |
| img-12 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/Products/pcb-design-and-analysis/x-ai.jpg | **Allegro X AI** generative layout product image **[5]** |
| img-13 | https://www.cadence.com/content/dam/cadence-www/global/en_US/images/site-images/videos-vault/real-time-constraints.JPG | **Real-time constraints** video vault frame — constraint-driven canvas feedback **[5]** |
| img-14 | https://i.ytimg.com/vi/nOokDTydWao/hqdefault.jpg | YouTube thumbnail: *"What's New in OrCAD X Presto? Big Reasons to Switch from 23.1"* — Presto vs legacy pitch |
| img-15 | https://i.ytimg.com/vi/BSkv9UBjBA8/hqdefault.jpg | YouTube thumbnail: *"OrCAD X and Allegro X Release 26.1 Client-Side Installation Tutorial"* — 26.1 installer surface |
| img-16 | https://i.ytimg.com/vi/quaOBllm3Qw/hqdefault.jpg | YouTube thumbnail: *"Using AI in Cadence OrCAD X 26.1 Script Generation"* — the AI-scripting surface (§9) |

Coverage check: schematic entry (img-8), layout/constraints (img-1/2/7/9/13), 3D/viewer
(img-5 web viewer; 3DX Canvas itself has no standalone fetched image), workspace/cloud
(img-10 CIP), AI (img-12/16). ✅

---

## 15. Measured / observed surface — evidence grades per section

| Section | Grade | What would fill the gap |
|---|---|---|
| 0 map | [web-official] | — |
| 1 platform family | [web-official]; **Alios = [uncertain]** | Alios/CIH names need the installed help system or a Cadence newsroom post |
| 2 schematic capture | [web-official] (+[verified-local] for file formats) | `.opj` project format unconfirmed — help system |
| 3 libraries | [web-official] | CIP/EDM server admin details beyond release notes |
| 4 layout & routing | [web-official] for feature lists; **[web-blog]** for perf/UX reputation (Presto "missing obvious features", Windows-only, Linux legacy) | Presto's exact feature-parity list vs PCB Editor — only in the installed help; no public Presto-vs-Expert comparison table found |
| 5 constraints | [web-official] | Full Constraint Manager object-model reference (help PDF) |
| 6 simulation | [web-official]; PSpice "LiLine" brand = [uncertain] | PSpice Advanced Analysis doc set |
| 7 manufacturing outputs | [web-official]; **PnP output = [uncertain]** | Help system (assembly/PnP generators not named in fetched pages) |
| 8 interop | **[verified-local]** for the Altium side (definitive); [web-official] for OrCAD-side translators | Which OrCAD version introduced Altium/PADS/Eagle translators (not dated in fetched pages) |
| 9 scripting | SKILL+Tcl [web-official]; **Python = [uncertain]** | The 26.1 Script-Generation video description / help system |
| 10 team & cloud | [web-official] | OnCloud pricing/quotas (not published on fetched pages) |
| 11 AI | [web-official]; AuraStack/Algo Studio detail = thin (nav-only) | Allegro X AI datasheet / Cadence.AI page |
| 12 tiers/pricing | [web-official] (US) + [web-blog] (EU forum); **Pro Plus price = [uncertain]** | Cadence shop page for Pro Plus |
| 13 26.1 digest | [web-official] — strongest section (full per-product release notes via EMA version history + blog) | README_CCR.txt (Cadence Downloads, login-gated) |

**Honest summary:** 11 of 13 sections rest primarily on vendor/official-channel text fetched
today; 2 carry named `[uncertain]` holes (PnP output, Python) plus 3 more (Alios, `.opj`,
Pro Plus price). Nothing in this inventory is verified against a running binary — the
[HARDWARE FACT] means §4's UX claims (Presto learnability, HUD ergonomics) and §6's sim-depth
claims are the least tested. The local repo adds three [verified-local] anchors: the Altium⇄OrCAD
format matrix (§8.1), the PSpice CLI adapter (§6), and the ROADMAP v4.4.1 OrCAD-import-companion
milestone (`docs/ROADMAP.md:503`, `.github/milestones.yml:368`).

---

## 16. URLs consulted

| # | URL | Used for |
|---|---|---|
| 1 | https://community.cadence.com/cadence_blogs_8/b/pcb/posts/cadence-orcad-x-and-allegro-x-26-1-is-now-available | 26.1 release blog (2026-10-22): Allegro X PCB/APD, System Capture, PSpice, Sigrity X, AI |
| 2 | https://community.cadence.com/cadence_blogs_8/b/pcb/posts/cadence-orcad-x-and-allegro-x-25-1-is-now-available | 25.1 release blog (2025-10-29): Presto features, DE-HDL→System Capture, licensing |
| 3 | https://community.cadence.com/cadence_blogs_8/b/pcb/posts/orcad-x-anytime-anywhere-pcb-design-platform | Platform blog (2024-08-26): Capture/PSpice/Presto composition, cloud collab, 2-designer simultaneous layout |
| 4 | https://www.cadence.com/en_US/home/tools/pcb-design-and-analysis/orcad.html | OrCAD X Platform page: tiers, 10 capabilities, 6 products incl. Allegro X AI, Ultra Librarian, Live BOM |
| 5 | https://www.cadence.com/en_US/home/tools/pcb-design-and-analysis/allegro-x-design-platform.html | Allegro X Design Platform: System Capture, Collab Server, PSpice 35k models, AiPT/AiDT/TimingVision, Optimality, PLM connectors, customer quotes |
| 6 | https://www.ema-eda.com/orcad-x-pcb-platform-overview | EMA overview: US pricing ($639/$1,699/$2,699), free viewer, academic program, What's New (markup, TTF, web viewers, Sigrity IDA), image URLs |
| 7 | https://www.ema-eda.com/orcad-x-product-configurations/ | Full 4-tier feature matrix: constraints model, routing, HDI, flex, IDA add-ons, AI add-ons, output formats, translators |
| 8 | https://www.ema-eda.com/orcad-allegro-version-history | Per-product 26.1 + 25.1.5 release notes (SystemCapture, PSpice, PCB Editor, X Layout, EDM, CIP, Presto switch) |
| 9 | https://www.eevblog.com/forum/eda/cadence-orcad-x-opnions-or-better-alternative/ | Practitioner thread: Windows-only, Presto criticism, CIS advice, EU pricing, KiCad fallout, Linux legacy |
| 10 | https://resources.pcb.cadence.com/blog/whats-new-in-orcadx | What's-New blog hub (blog list incl. downrev, XNets, library management) |
| 11 | https://docs.cadence.com | Doc Assistant portal (JS shell; no indexed OrCAD X user guides — why several items are [uncertain]) |
| 12 | https://resources.academic.cadence.com/pcb-design-and-analysis-resources/introduction-to-orcad-x-our-next-generation-pcb-layout-solution-faq | Presto/PCB-Editor dual-environment FAQ; "Cadence PCB 2023" Presto icon |
| 13 | https://www.youtube.com/watch?v=nOokDTydWao | "What's New in OrCAD X Presto? Big Reasons to Switch from 23.1" (thumbnail img-14) |
| 14 | https://www.youtube.com/watch?v=BSkv9UBjBA8 | 26.1 client-side installation tutorial (thumbnail img-15) |
| 15 | https://www.youtube.com/watch?v=quaOBllm3Qw | "Using AI in Cadence OrCAD X 26.1 Script Generation" (thumbnail img-16) |
| 16 | https://video.pcb.cadence.com/watch/rjR9j3bEYdWUW5atfGkNps | Getting Started with OrCAD X Presto PCB Editor (Cadence video portal) |
| 17 | https://resources.pcb.cadence.com/schematic-design/2025-orcad-x-quick-start-tutorial | OrCAD X Quick Start Tutorial (Capture→Presto netlist flow) |
| 18 | https://resources.pcb.cadence.com/documentation | OrCAD X documentation hub (linked from platform page) |
| 19 | https://www.ema-eda.com/ema-resources/blog/what-is-orcad-x-capture-cis/ | Capture CIS explainer (referenced from eeVblog thread) |
| 20 | https://community.cadence.com/cadence_technology_forums/pcb-design/f/allegro-x-capture-cis/74854/ | 26.1 splash-screen version thread (user-visible release behavior) |
| 21 | https://tutbb.com/threads/cadence-orcad-x-and-allegro-x-2026-1-v26-10-000-win-x64.196519/post-196547 | 26.1 download posting: version string 26.10.000, Win x64 |
| 22 | https://www.scribd.com/document/1076245073/Release-Notes | 24.1 release notes document (historical baseline) |
| L1 | `docs/ROADMAP.md:503` + `.github/milestones.yml:368` | OrCAD import companion = v4.4.1 milestone (one-way, separate repo) |
| L2 | `reference/reference-docs/altium-designer/design-tools-interfacing.md:48` | Altium⇄OrCAD format matrix (.dsn/.olb/.max/.brd/.llb/.dbc/.sch, up to 17.4) |
| L3 | `…/design-tools-interfacing/orcad-import.md`, `orcad-export.md`, `orcad-cis-import.md` | Export commands; CIS `.dbc`→DBLib conversion |
| L4 | `reference/REVIEW.md` §3 | Confirms **no OrCAD row** existed before this inventory |
| L5 | `crates/oxide-sim/src/simulator/pspice_cli.rs` | Oxide's existing PSpice CLI batch-runner adapter |
