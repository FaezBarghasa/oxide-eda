# Manufacturing Rule Types

_Source: https://www.altium.com/documentation/altium-designer/pcb/design-rule-types/manufacturing_

The design rules of the **Manufacturing** category are described below.
[![The Manufacturing category of design rules.](../../../../reference-pics/DesignRules_Manufacturing_AD26_6.webp?s14534d1776261130603)](../../../../reference-pics/DesignRules_Manufacturing_AD26_6.webp?s14534d1776261130603)
The **Manufacturing** category of design rules.
## Minimum Annular Ring
This rule specifies the minimum annular ring required for a pad or via. The annular ring is measured radially, from the edge of the pad/via hole to the edge of the pad/via (also referred to as the *land perimeter* ).
##### Constraints
[![](../../../../reference-pics/MinAnnularRingRule-CM.webp)](../../../../reference-pics/MinAnnularRingRule-CM.webp)
*Constraint Manager* – default constraints for the Minimum Annular Ring rule.
[![](../../../../reference-pics/MinAnnularRingRule-DR.webp)](../../../../reference-pics/MinAnnularRingRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Minimum Annular Ring rule.
**Minimum Annular Ring Constraints**
| Default Rule | Not required. |
|---|---|
| Minimum Annular Ring (x-y) | The minimum value for the annular ring around the pads/vias targeted by the rule. |
| IPC Standards | IPC Class 2 (Commercial/General Electronics): recommends a minimum annular ring of 0.15 mm (6 mils) on external layers. IPC Class 3 (High-Reliability / Aerospace / Medical): generally demands 0.2 mm (8 mils) or strict adherence to specific ring allowances to ensure long-term mechanical and electrical resilience |
| Avoiding drill breakout | Standards define a minimum value for the annular ring, but these values can be reduced further. The reason why they are defined at the levels they are is to guard against drill breakout. Drill breakout occurs as a result of several manufacturing parameters (e.g. hole location, hole size, film expansion) interacting unfavorably with one another, leading to the hole being drilled in such a position as to cut through the connecting copper track(s). It is possible to control drill breakout by applying teardrops to required pads and vias. Teardropping (otherwise known as filleting , or tapering ) is the process of applying additional land area to the pad/via at the junction with any connecting track(s). Learn more about defining teardrops . |
| Hole larger than land | Violation of the Minimum Annular Ring rule are detected for pads and vias with connections on layers on which pad/via shapes are smaller than the pad/via hole, for example when the pad/via shapes have been configured manually in the Properties panel. |
| Rule Application | Online DRC and Batch DRC. |
## Acute Angle
This rule specifies the minimum angle permitted between any objects in the same net. The Acute Angle rule works on nets only. It finds all the acute angles created by any objects in one net. The rule essentially creates a contour from all the primitives in a net (on the same layer) and then analyzes this contour for any points that might create an angle smaller than the acute angle limit value.
##### Constraints
[![](../../../../reference-pics/AccuteAngle-CM.webp)](../../../../reference-pics/AccuteAngle-CM.webp)
*Constraint Manager* – default constraints for the Acute Angle rule.
[![](../../../../reference-pics/AccuteAngle-DR.webp)](../../../../reference-pics/AccuteAngle-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Acute Angle rule.
**Acute Angle Constraints**
| Default Rule | Not required. |
|---|---|
| Minimum Angle | Specifies the minimum permissible angle created between objects in the same net. |
| Check Tracks Only | Enable this option to force the DRC to check acute angles for track objects only. |
| Rule Application | Online DRC and Batch DRC. |
## Hole Size
This rule specifies the maximum and minimum hole size for pads and vias in the design. The hole size is the diameter of the hole to be drilled through the pad/via during fabrication.
##### Constraints
[![](../../../../reference-pics/HoleSizeRule-CM.webp)](../../../../reference-pics/HoleSizeRule-CM.webp)
*Constraint Manager* – default constraints for the Hole Size rule.
[![](../../../../reference-pics/HoleSizeRule-DR.webp)](../../../../reference-pics/HoleSizeRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Hole Size rule.
**Hole Size Constraints**
| Default Rule | Required i |
|---|---|
| Measurement Method | Specifies the method used in defining the minimum/maximum hole sizes: Absolute - the values for minimum/maximum hole sizes are absolute values. Percent - the minimum/maximum hole sizes are expressed as percentages of the pad/via size. |
| Minimum | The value for the minimum hole allowed for pads and vias. The value will appear as an absolute value (Default = 1mil ) or percentage of the pad/via size (Default = 20% ), depending on the measurement method selected. |
| Maximum | The value for the maximum hole allowed for pads and vias. The value will appear as an absolute value (default = 100mil ) or percentage of the pad/via size (Default = 80% ), depending on the measurement method selected. |
| Rule Application | Online DRC and Batch DRC. |
## Layer Pairs
This rule checks to ensure that the used via types match the currently defined via types. The used via types are determined from the vias and pads found in the board. The permissible via types are defined on the [Via Types tab of the Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack#via_types_tab) .
##### Constraints
[![](../../../../reference-pics/LayerPairsRule-CM.webp)](../../../../reference-pics/LayerPairsRule-CM.webp)
*Constraint Manager* – default constraint for the Layer Pairs rule.
[![](../../../../reference-pics/LayerPairsRule-DR.webp)](../../../../reference-pics/LayerPairsRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraint for the Layer Pairs rule.
**Layer Pairs Constraints**
| Default Rule | Required i |
|---|---|
| Enforce layer pairs settings | Specifies whether the check is made or not. |
| Rule Application | Online DRC, Batch DRC, and during interactive routing. |
## Hole To Hole Clearance
This rule ensures checking of manufacturing compatibility of drilled holes. When enabled, it will flag any multiple vias / pads at the same location, or overlapping pad / via holes. There is also an option to determine whether stacked micro vias are allowed or not.
##### Constraints
[![](../../../../reference-pics/HoleToHoleClearanceRule-CM.webp)](../../../../reference-pics/HoleToHoleClearanceRule-CM.webp)
*Constraint Manager* – default constraints for the Hole To Hole Clearance rule.
[![](../../../../reference-pics/HoleToHoleClearanceRule-DR.webp)](../../../../reference-pics/HoleToHoleClearanceRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Hole To Hole Clearance rule.
**Hole To Hole Clearance Constraints**
| Default Rule | Required i |
|---|---|
| Allow Stacked Micro Vias | Enable this option to allow micro vias to be stacked. There are many advantages of using micro vias: Such a via requires a much smaller pad, which helps to reduce the board size and weight. They allow IC components to be more densely placed. This could result in the use of a smaller PCB using fewer layers, resulting in a reduction in the board manufacturing costs. They facilitate improved electrical performance, due to shorter pathways. Learn more about MicroVias |
| Hole To Hole Clearance | The value for the minimum permissible clearance between pad/via hole-edges in the design. |
| Rule Application | Online DRC and Batch DRC. |
## Minimum Solder Mask Sliver
This rule helps identify narrow sections of solder mask that may cause manufacturing problems at a later stage. Ensuring that there is a minimum width of solder mask across the board, this rule checks that the distance between any two solder mask openings is equal to, or greater than, a user-specified minimum value. This includes the pads, vias, and any primitives that reside on solder mask layers. It also checks Top and Bottom sides independently.
##### Constraints
[![](../../../../reference-pics/SolderMaskSliverRule-CM.webp)](../../../../reference-pics/SolderMaskSliverRule-CM.webp)
*Constraint Manager* – default constraint for the Minimum Solder Mask Sliver rule.
[![](../../../../reference-pics/SolderMaskSliverRule-DR.webp)](../../../../reference-pics/SolderMaskSliverRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraint for the Minimum Solder Mask Sliver rule.
**Minimum Solder Mask Sliver Constraints**
| Default Rule | Required i |
|---|---|
| Minimum Solder Mask Sliver | Specifies the minimum allowed width of solder mask. |
| Rule Application | Online DRC and Batch DRC. |
## Silk To Solder Mask Clearance
This rule checks the clearance between any silkscreen primitive and any solder mask primitive, or exposed copper-layer primitive (exposed through openings in the solder mask). The check ensures that the distance is equal to, or greater than, the value specified in the constraint.
Many manufacturers routinely strip (or 'clip') silkscreen to the mask opening and not just to the copper pad. However, doing so can render silkscreen text unreadable. Being able to catch such occurrences, through DRC, allows you to manipulate offending silkscreen text prior to sending the board to manufacturing.
##### Constraints
[![](../../../../reference-pics/SilkSolderMaskRule-CM.webp)](../../../../reference-pics/SilkSolderMaskRule-CM.webp)
*Constraint Manager* – default constraints for the Silk To Solder Mask Clearance rule.
[![](../../../../reference-pics/SilkSolderMaskRule-DR.webp)](../../../../reference-pics/SilkSolderMaskRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Silk To Solder Mask Clearance rule.
**Silk To Solder Mask Clearance Constraints**
| Default Rule | Required i |
|---|---|
| Clearance Checking Mode | Choose a checking mode for the clearance: Check Clearance To Exposed Copper – in this mode, clearance checking is between silkscreen (Top/Bottom Overlay layer) objects, and copper in component pads which is exposed through openings in the solder mask. Check Clearance To Solder Mask Openings – in this mode, clearance checking is between silkscreen (Top/Bottom Overlay layer) objects, and solder mask openings created by objects that include a solder mask, such as pads, vias, or copper objects with the Solder Mask Expansion option enabled. |
| Silkscreen To Object Minimum Clearance | Specifies the minimum permissible clearance between a silkscreen object and either exposed copper, or solder mask openings, depending on the clearance checking mode chosen. |
| Rule Application | Online DRC and Batch DRC. |
This design rule replaces the Silkscreen Over Component Pads rule found in previous releases of Altium Designer prior to Altium Designer 13.0.
When loading a PCB document from such an earlier release, any defined Silkscreen Over Component Pads rules will automatically be converted to Silk To Solder Mask Clearance rules, with their scopes and constraints set to match legacy behavior. It is advised that you check your rule scopes and associated constraints to ensure accuracy in relation to design requirements.
To match the legacy behavior of the old Silkscreen Over Component Pads rule, the Silk To Solder Mask Clearance rule should have its **Clearance Checking Mode** set to `Check Clearance To Exposed Copper` , and the full query for one of its rule scopes set to `IsPad` . This is handled automatically when opening older designs.
## Silk To Silk Clearance
This rule defines the minimum clearance allowed between text and other objects on a silkscreen layer.
##### Constraints
[![](../../../../reference-pics/SilkToSilkClearanceRule-CM.webp)](../../../../reference-pics/SilkToSilkClearanceRule-CM.webp)
*Constraint Manager* – default constraint for the Silk To Silk Clearance rule.
[![](../../../../reference-pics/SilkToSilkClearanceRule-DR.webp)](../../../../reference-pics/SilkToSilkClearanceRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraint for the Silk To Silk Clearance rule.
**Silk To Silk Clearance Constraints**
| Default Rule | Required i |
|---|---|
| Silk Text to Any Silk Object Clearance | Specifies the minimum permissible clearance between any two silkscreen objects. |
| Rule Application | Online DRC and Batch DRC. |
## Net Antennae
This rule operates at a net level in the design to flag any open-ended track/arc primitive, or open-ended track/arc that is terminated with a via, and thus forms an antenna.
##### Constraints
[![](../../../../reference-pics/NetAntennaeRule-CM.webp)](../../../../reference-pics/NetAntennaeRule-CM.webp)
*Constraint Manager* – default constraint for the Net Antennae rule.
[![](../../../../reference-pics/NetAntennaeRule-DR.webp)](../../../../reference-pics/NetAntennaeRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraint for the Net Antennae rule.
**Net Antennae Constraints**
| Default Rule | Required i |
|---|---|
| Net Antennae Tolerance | Maximum permissible length for the stub of an open-ended track/arc primitive (or one that terminates in a via). |
| Rule Application | Online DRC and Batch DRC. |
## Board Outline Clearance
This rule defines the minimum clearance allowed from design objects that are fabricated, to edges of the board. Either a single clearance value can be specified for all object-to-edge possibilities, or different clearances for different pairings can be defined, through the use of a dedicated *Minimum Clearance Matrix* . The terms Board Outline and Board Edge are general names used interchangeably to describe the outer edge of the board. The term *edge* is defined in the table below the image. The Board Outline Clearance design rule checks object-to-edge clearances on the electrical and overlay (silkscreen) layers.
##### Constraints
[![](../../../../reference-pics/BoardOutlineClearanceRule-CM.webp)](../../../../reference-pics/BoardOutlineClearanceRule-CM.webp)
*Constraint Manager* – default constraints for the Board Outline Clearance rule.
![](../../../../reference-pics/BoardOutlineClearanceRule-DR.webp)
*PCB Rules and Constraint Editor* – default constraints for the Board Outline Clearance rule.
**Board Outline Clearance Constraints**
| Default Rule | Not required. |
|---|---|
| Minimum Clearance | The value for the minimum clearance required. A value entered here will be replicated across all cells in the Minimum Clearance Matrix. Conversely, when a different clearance value is entered for one or more object pairings in the matrix, the Minimum Clearance constraint will change to N/A , to reflect that a single clearance value is not being applied across the board. |
| Minimum Clearance Matrix | Provides the ability to fine tune clearances between the various object-to-edge clearance combinations in the design. The default Board Outline Clearance rule for a new PCB document will default to use 10mil for all object-to-edge clearance combinations. When creating a subsequent new rule, the matrix will be populated with the values currently defined for the lowest priority Board Outline Clearance rule. To allow an object-kind to cross an edge, set the clearance value to zero. Zero indicates to the software that an object-kind is allowed to violate (pass over) this edge type. Use this technique to allow routed tracks, for example, to travel across from one Layer Stack Region to another. |
| Working with the Clearance Matrix | Definition of clearance values in the matrix can be performed in the following ways: Single cell editing - to change the minimum clearance for a specific object pairing. Multi-cell editing - to change the minimum clearance for multiple object pairings: Use Ctrl+Click , Shift+Click , and Click+Drag to select multiple cells in a column. Use Shift+Click , and Click+Drag to select multiple contiguous cells in a row. Use Click+Drag to select multiple contiguous cells across multiple rows and columns Click on a row header to quickly select all cells in that row. Click on a column header to quickly select all cells in that column. With the required selection made (either a single cell or multiple cells), making a change to the current value is simply a case of typing the new value required. To submit the newly entered value, either click away on another call, or press Enter . All cells in the selection will be updated with the new value. To set a single clearance value for all possible object pairings, simply set the required value for the Minimum Clearance constraint. On clicking Enter , this value will be replicated across all applicable cells of the matrix. Alternatively, click the blank grey cell at the top-left of the matrix, or use the Ctrl+A shortcut. This selects all cells in the matrix, ready to accommodate a newly-entered value. |
| Outline Edge | The outer-most (exterior) edge of the board. |
| Cavity Edge | The edge of a user-defined cavity. |
| Cutout Edge | The edge of a user-defined cutout. |
| Split Barrier | When a Split Line defines the edge of the board on this layer, this edge is referred to as a Split Line Barrier. |
| Split Continuation | When this layer continues beyond a Split Line, this edge is referred to as a Split Line Continuation (a permeable boundary). To allow an object-kind to cross a Split Continuation, set the clearance value to zero. Zero indicates that for these object-kinds, this is a continuation layer, and the objects are allowed to violate (pass over) the split line. Use this technique to allow routed tracks, for example, to travel across from one Layer Stack Region to another. |
| Rule Application | Online DRC, Batch DRC, interactive routing, and autorouting. |
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.