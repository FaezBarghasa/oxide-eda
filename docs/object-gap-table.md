# Object gap table — AD26 objects vs `oxide-types` (S0.3)

`PcbBoard` first-class objects today (`oxide-types/src/pcb.rs`):
`outline` (board shape) · `layers` + `flex_substacks` + `flex_notes` ·
`setup` · `nets` · `footprints` (pads: type/shape/net/stack) · `segments`
(tracks/arcs) · `vias` (type/span) · `zones` (pour + keepout via `fill_type`,
thermal relief) · `graphics` · `texts`.

## Matched

| AD object | Oxide surface |
|---|---|
| Track / arc | `Segment` + `draw_arc`, `draw_bezier` |
| Via (through/blind/buried/micro) | `Via` + `ViaType`, `ViaSpan`, `cycle_via_type` |
| Pad (SMD/thru-hole/testpoint attr) | `Pad` + `PadType`/`PadShape`, custom pad stacks |
| Polygon pour / region / keepout | `Zone` + `fill_type`, Repour (B) |
| Board shape / reentrant | `outline` |
| Split plane | engine (`oxide-physics/analytical.rs`) — GUI = S4.2 |
| Flex bending line / substack | `FlexSubstack` + Layer Stack panel |
| Embedded component | engine cavity (S4.6 GUI) |
| 3D body / STEP | `oxide-3d-model-importer`, 3D viewport |
| Graphic / logo / barcode text | `BoardGraphic`, `place_graphic`, DXF/DWG import |
| Sheet symbol / sheet entry / port / off-sheet | schematic side ✅ |
| Power port / no-ERC / compile mask / probe | ✅ |
| Design block / reuse block / blanket | ✅ |
| Harness connector / entry / signal harness | ✅ Harness panel |
| Junction / wire / bus | ✅ |
| Testpoint | pad attribute (Manager panel = S4.8) |

## Gaps → implemented or recorded

| Missing object | AD doc | Disposition |
|---|---|---|
| **Room** | `pcb/rooms.md` | **S5.2** — room object + rule scoping (rules text already names Room) |
| **Pad/via template** | `pcb/pad-via-templates.md` | **S5.1** — template library + pick menu |
| **Barcode** | `pcb/including-barcodes-logos.md` | **S5.4** — barcode object/special string (0 hits today) |
| **Union** | `pcb/unions.md` | **S5.3** — union object (grouped primitive set) |
| **Layout replication rules** | `pcb/layout-replication.md` | **S5.3** — replication pass over objects |
| **Stitching via** | `pcb/via-stitching-via-shielding.md` | **S4.3** — Route menu action |
| **Back-drill** | `high-speed-design/…back-drilling.md` | **S4.1** — Route menu + via property (engine exists) |
| **xSignal** | `high-speed-design/xsignals.md` | **S4.9** — xSignal net + topology panel |
| **Multi-board system** | `multi-board-design/` | **S4.7** — P18 engine panel (`multiboard_system.rs` exists) |
| **Project Packager** | `project-packager.md` | **S5.7** — stub exists ("v4.2"); implement or keep with rationale |
| **Printed electronics** | `pcb/printed-electronics.md` | **S5.12** — verify or record |
| **Touch controls** | `pcb/touch-controls.md` | wontfix (desktop-first; PRODUCT.md ledger) |
