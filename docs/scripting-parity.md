# Altium Designer Scripting → Oxide-EDA REPL / MCP / CLI Parity

Maps the top-20 Altium Designer (DelphiScript / VBScript) automation tasks to native Oxide-EDA **REPL**, **MCP**, and **`oxide-cli`** equivalents (ADR-0007 / ADR-5: no DelphiScript/VBScript runtime).

| # | Altium Designer Script Task | Oxide-EDA REPL / MCP / CLI Equivalent |
|---|---|---|
| 1 | Open project (`.PrjPcb` / `.oxprj`) | `oxide file.open <path>` / MCP `open_project` |
| 2 | Run full DRC and list violations | `oxide-cli drc --board <b>` / MCP `check_drc` / REPL `drc` |
| 3 | Run schematic ERC | `oxide-cli erc --schematic <s>` / REPL `erc` |
| 4 | Export Gerber X2 + Excellon + PnP | `oxide-cli cam --board <b> --out-dir <dir>` |
| 5 | Run Output Job (`.OutJob`) | `oxide-cli outjob --file <f>` / MCP `run_outjob` |
| 6 | Generate BOM report | `oxide-cli bom --board <b>` / MCP `export_bom` |
| 7 | Query / filter components on board | REPL `find kind=footprint` / MCP `find_items` |
| 8 | Move / rotate footprint | MCP `set_footprint_position` / `set_footprint_rotation` |
| 9 | Place track / via / route net | MCP `route_net` / `place_via` / REPL `route` |
| 10 | Stitch ground vias on net | Menu `Route ▸ Stitch Vias` / REPL `stitch_vias GND` |
| 11 | Calculate via back-drill stubs | Menu `Route ▸ Back-drill` / `oxide-physics::backdrill` |
| 12 | Panelize board array (V-score / tabs) | Menu `Design ▸ Panelize Board…` / `oxide-output::panelization` |
| 13 | Inspect stackup & impedance | `oxide-physics::analytical::microstrip_z0_and_diff` / Layer Stack panel |
| 14 | Run SPICE transient / AC simulation | `oxide-sim` / `oxide-cli aeda verify <f.aeda>` |
| 15 | Apply atomic keyed delta to board | `oxide-cli aeda patch <f.aeda> --delta <d.txt>` |
| 16 | Verify `#!aeda/2` ERC + DRC + SPICE | `oxide-cli aeda verify <f.aeda>` |
| 17 | Export Draftsman ASME Y14.5 SVG | `oxide-output::draftsman` / `ExportDraftsman` |
| 18 | Switch active design variant / DNP | Variants panel / MCP `set_variant` |
| 19 | Batch rename / annotate designators | Schematic `Tools ▸ Annotate` / `oxide-engine` annotate command |
| 20 | Export IPC-2581 / STEP 3D | `oxide-cli cam` / `oxide-output::ipc2581` / `step` |
