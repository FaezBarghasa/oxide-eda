# Matched-state composites — Oxide vs Altium Designer
# Re-run 2026-12-22 evening, fresh v1.5.0 build, 60-shot real-user drive.

Left = Oxide (window cropped from screen grab), right = AD reference.
Grid distance: mean abs diff over a 32x20-block common grid, 0-100 scale.

| State | Grid dist | Cells>24 | Verdict | Old (16:13 audit) |
|---|---|---|---|---|
| design-space | **44.5** | 424 | content | 44.7 (-0.2) |
| main-menus | **56.0** | 609 | content | 56.5 (-0.5) |
| projects-panel | **9.4** | 157 | close | 9.2 (+0.2) |
| pcb-editor | **21.2** | 603 | close | 20.7 (+0.5) |
| 3d-view | **26.2** | 513 | close | 26.0 (+0.2) |
| find-similar-dialog | **5.8** | 128 | close | 5.7 (+0.1) |
| routing-active-bar | **29.9** | 514 | close | 30.2 (-0.3) |
| sch-editor | **76.6** | 640 | open | 76.9 (-0.3) |
| f1-overlay | **13.7** | 422 | close | 8.8 (+4.9) |
| properties-panel | **57.8** | 532 | content | 58.0 (-0.2) |
| messages-panel | **8.6** | 165 | close | 8.1 (+0.5) |
| preferences | **20.7** | 590 | close | 16.1 (+4.6) |
