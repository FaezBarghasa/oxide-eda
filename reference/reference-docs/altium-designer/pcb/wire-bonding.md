# Wire Bonding

_Source: https://www.altium.com/documentation/altium-designer/pcb/wire-bonding_

The primary objective of wire bonding is to establish a secure and low-resistance electrical connection between a semiconductor chip and its package or between different chips within a multi-chip module. This process involves bonding a fine wire, typically made of gold, aluminum, or copper, from the bond pad on the chip to a corresponding pad on the package substrate or another chip.
Wire bonding transmits power and signals between substrates and chips. It is the basic technology in which an electrical connection between the chip contact surfaces (pads) and the chip carrier or substrate is established by the micro-welding of micro-wires. it is generally considered the most cost-effective and flexible interconnect technology and is used to assemble most semiconductor packages.
Altium Designer supports the design of hybrid boards with chip-on-board (CoB) technology using Wire Bonding. This feature allows you to create a component with defined *Die Pads* and, once placed on a schematic and synchronized (through ECO) to the PCB, can be wired to regular pads (or any copper) on the main board using *Bond Wires* . When connected to a regular pad, that pad takes on the likeness of a *Bond Finger* pad.
The Wire Bonding functionality is available when the `PCB.Wirebonding` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Chip-on-Board Component Footprint Creation
You can define a complete, simple package with defined die pads, bond finger pads, and bond wires, all as part of the component footprint.
If required by your design intent, the footprint can include die pads only, i.e. bond finger pads and bond wires can be not included to the footprint. When the footprint is placed on the PCB, the component can be wire-bonded to other dies, pads, and/or copper regions directly on the PCB.
Die pads and die 3D bodies are placed on a layer of a dedicated **Die** component layer pair. A component layer pair of this type can be added using the *View Configurations* panel.
Learn more about [adding component layer pairs](/documentation/altium-designer/pcb/mechanical-layers#adding_mechanical_layers_to_the_design) .
![](../../../reference-pics/Pnl_ViewConfiguration_AddDieCLP_AD26_4.webp?s20900d1771582989607)
Die pads are placed on a generic 3D body (STEP, SOLIDWORKS Part and Parasolid model formats) or extruded 3D body on the **Die** layer (referred to as a *Die Body* ).
When placed on an extruded 3D body, die pads will be automatically placed at the **Overall Height** of the die body and will be bound to it by height.
When placed on a generic 3D body, die pads will be automatically placed at the body height under the pad center.
[![](../../../reference-pics/WB_DiePads1_AD24_7.webp)](../../../reference-pics/WB_DiePads1_AD24_7.webp)
Die pads are pad objects placed on a layer of the **Die** type.
[![](../../../reference-pics/WB_DiePads2_AD24_7.webp)](../../../reference-pics/WB_DiePads2_AD24_7.webp)
An extruded 3D body of the 10 mil overall height is also placed on a layer of the **Die** type and acts as a die here. Die pads are placed on this 3D body.
[![](../../../reference-pics/WB_DiePads3_AD24_7.webp)](../../../reference-pics/WB_DiePads3_AD24_7.webp)
In 3D, die pads are rendered at the height of the 3D body on which these pads are placed.
[![](../../../reference-pics/WB_DiePads4_AD26_2.webp?s11504d1765376044515)](../../../reference-pics/WB_DiePads4_AD26_2.webp?s11504d1765376044515)
A generic 3D body can also be used as a die body. In this example, a Parasolid format model is used.
Linking a die pad to a die body allows die pads to remain on the surface of the correct 3D body when there are multiple 3D bodies in the same location (for example, when the PCB is covered by an enclosure).
Any geometric modifications to the die pad or die body (location, size, etc.) will update the link, keeping the height of the die pad in-sync with its linked die body.
If there are multiple overlapping die bodies under the die pad, the die pad will be linked to the die body from the same component as the die pad. If there are multiple die bodies in the same component (or the die pad overlaps multiple free die bodies), the die pad will be linked to the die body of the maximum height.
Note that if a die pad was linked to a 3D body on layers other than the **Die** layer in Altium Designer 25.1 or an earlier version, this binding will not be supported when the document is opened in a later version. The correct **Die** layer needs to be selected for the 3D body in order to link a die pad to it.
The ability to place die pads on generic 3D bodies is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Place regular pad objects placed on a copper layer (e.g., the **Top Layer** ). After connecting bond wires to them, these pads will be considered bond finger pads.
[![In this example, pads placed on the Top Layer around the die will act as bond finger pads.](../../../reference-pics/WB_BondFinger_AD26.webp?s5208d1765378487277)](../../../reference-pics/WB_BondFinger_AD26.webp?s5208d1765378487277)
In this example, pads placed on the Top Layer around the die will act as bond finger pads.
In order to avoid [duplicate pad designators violations](/documentation/altium-designer/components-libraries/workspace-component-validation#duplicate_pad_designator) for the component footprint, designators assigned to bond finger pads must be different from designators assigned to die pads. For example, if die pads are designated `1` , `2` , `3` , etc., designate corresponding bond finger pads `1BF` , `2BF` , `3BF` , etc.
When creating a component with a footprint that features wire bonding, it is recommended that a corresponding pin of the component's schematic symbol be mapped to both the die pad and bond finger pad of the PCB footprint ( ![](../../../reference-pics/WB_Component_PinMapping_AD25_1.webp?s19686d1732624054024) ). To learn more about pin mapping, refer to the [Single Component Editing](/documentation/altium-designer/components-libraries/single-component-editing#edit_pin_mapping) page.
Bond wires are placed on a layer of a dedicated **Wire Bonding** component layer pair that can also be added using the *View Configurations* panel.
![](../../../reference-pics/Pnl_ViewConfiguration_AddWireBondingCLP_AD26_4.webp?s22758d1771583198130)
Use the **Place » Bond Wire** command or the ![](../../../reference-pics/Icn_BondWire_ActiveBar_AD24_7.webp) icon on the **Active Bar** to place a bond wire. After selecting the command, sequentially click two points you want to connect with a bond wire (e.g., the center point of a die pad and the center point of a finger pad). A straight line, which is a projection of the bond wire to the XY plane, will be shown in 2D. In 3D, the bond wire is rendered based on the position of its start and end points and other properties.
[![](../../../reference-pics/WB_BondWire_Placed1_AD26_2.webp?s10858d1765378735872)](../../../reference-pics/WB_BondWire_Placed1_AD26_2.webp?s10858d1765378735872)
In 2D, a placed bond wire is shown as a straight line. A bond wire that connects a die pad and a finger pad is shown here.
[![](../../../reference-pics/WB_BondWire_Placed2_AD26_2.webp?s33108d1765378759476)](../../../reference-pics/WB_BondWire_Placed2_AD26_2.webp?s33108d1765378759476)
The same bond wire shown in 3D.
Use the fields in the **Profile** region of the *Properties* panel to specify the desired values of the **Loop Height** and **Diameter** of a bond wire, its start **Angle (α)** and end **Angle (β)** , as well as the **Type** that defines the shape at the bond wire's start point ( **Ball - Wedge** or **Wedge - Wedge** ).
[![](../../../reference-pics/Pnl_Properties_BondWire_Type_Ball_AD26_2.webp?s62338d1765379414292)](../../../reference-pics/Pnl_Properties_BondWire_Type_Ball_AD26_2.webp?s62338d1765379414292)
[![](../../../reference-pics/Pnl_Properties_BondWire_Type_Wedge_AD26_2.webp?s58600d1765379471964)](../../../reference-pics/Pnl_Properties_BondWire_Type_Wedge_AD26_2.webp?s58600d1765379471964)
In the **Properties** region of the *Properties* panel for a selected bond wire, the wire's length in 2D (i.e. the length of the track that represents the wire in 2D) is available, as well as a read-only value of its length in 3D.
You also have the ability to enable and specify an **Override Color** for a bond wire. This facilitates being able to distinguish between different bond wire 'tiers' associated with different cycles of a wire bonding machine, when generating a wire bonding assembly diagram ( learn more ).
Note that when **Angle (α)** is set to `90` , the value of **Angle (β)** is defined automatically and cannot be changed.
The ability to define an **Angle (α)** , **Angle (β)** , and **Override Color** for a bond wire is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
If bond finger pads need to be oriented so that a longer side of a pad is in parallel with the connected bond wire, you can select bond wires and bond finger pads connected to them, right-click the selection, and then choose the **Pad Actions » Align Bond Finger with Bond Wire** command from the right-click menu.
[![](../../../reference-pics/WB_AlignBondFingersWithBondWires1_AD24_7.webp)](../../../reference-pics/WB_AlignBondFingersWithBondWires1_AD24_7.webp)
[![](../../../reference-pics/WB_AlignBondFingersWithBondWires2_AD24_7.webp)](../../../reference-pics/WB_AlignBondFingersWithBondWires2_AD24_7.webp)
An example of a complete footprint that features wire bonding is shown below.
[![](../../../reference-pics/WB_FootprintEx_2D_3D_AD24_9.webp)](../../../reference-pics/WB_FootprintEx_2D_3D_AD24_9.webp)
## Placing Wire Bonds in a PCB
When using the Chip-on-Board approach, you can also place bond wires manually (in the same way as described above ) to connect the die pads of the chip to any copper on the main board. A bond wire will inherit the net of its source die pad. Multiple bond wires can emanate from the same die pad and, conversely, multiple bond wires can finish on the same copper on the main board.
An example of a PCB that features wire bonding is shown below.
![](../../../reference-pics/WB_PCBEx_AD24_10.webp)
Bond wires and die pads are also displayed when viewing a [panelized PCB](/documentation/altium-designer/pcb/board-panelization) document in 3D ( ![](../../../reference-pics/Wirebonding_EBA_AD26_2.webp?s186020d1774533702549) ). Also, generation of a [Wire Bonding Table Report](/documentation/altium-designer/pcb/wire-bonding#wire_bonding_table_report) from a panelized PCB document is supported.
Bond wires defined as part as a component footprint can also be transferred to an MCAD tool when using the [MCAD CoDesigner](/documentation/altium-codesigner) functionality. Note that bond wires manually added on PCB are not transferred. This feature is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
### Controlling Visibility of Bond Wires and Die Pads
This feature is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When viewing a PCB or footprint in 2D Layout Mode, you can control the visibility of bond wires using the **Bond Wire** entry (and associated controls) in the **Object Visibility** region, on the **View Options** tab of the *View Configuration* panel ( ![](../../../reference-pics/Pnl_ViewConfiguration_ViewOptions_ObjectVisibility_BondWires_AD26_6.webp?s10202d1776850973659) ).
[![](../../../reference-pics/WB_Visibility_2D1_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_2D1_AD26_6.webp?s47482d1776846599084)
Visibility of bond wires in 2D Layout Mode can be configured using the new **Bond Wire** entry in the *View Configuration* panel.
[![](../../../reference-pics/WB_Visibility_2D2_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_2D2_AD26_6.webp?s47482d1776846599084)
The **Draft** option can be enabled for bond wires.
[![](../../../reference-pics/WB_Visibility_2D3_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_2D3_AD26_6.webp?s47482d1776846599084)
The **Transparency** option can be adjusted for bond wires.
[![](../../../reference-pics/WB_Visibility_2D4_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_2D4_AD26_6.webp?s47482d1776846599084)
Transparency of bond wires can also be configured on a per-layer basis using the *Object Visibility* dialog.
When viewing a PCB or footprint in 3D Layout Mode, the visibility of bond wires and die pads are controlled as part of the **Show 3D Bodies** option in the **General Settings** region, on the **View Options** tab of the **View Configuration** panel.
[![](../../../reference-pics/WB_Visibility_3D1_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_3D1_AD26_6.webp?s47482d1776846599084)
In 3D Layout mode, bond wires and die pads are displayed when the **Show 3D Bodies** option in the *View Configuration* panel is set to **On** .
[![](../../../reference-pics/WB_Visibility_3D2_AD26_6.webp?s47482d1776846599084)](../../../reference-pics/WB_Visibility_3D2_AD26_6.webp?s47482d1776846599084)
When the **Show 3D Bodies** option is set to **Off** , bond wires and die pads are hidden.
## Design Rules Checks for Wire Bonding
A **Wire Bonding** design rule (the **Routing** category) can be defined in the **All Rules** view of the [Constraint Manager](/documentation/altium-designer/sch-pcb/constraint-manager) when accessed from a PCB and the *PCB Rules and Constraints Editor* dialog (when using [the older approach to design rule definition and management](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) ). The rule enables constraints to be defined for the permissible distance between adjacent bond wires ( **Wire To Wire** ), **Min Wire Length** and **Max Wire Length** , and **Bond Finger Margin** , which is the distance/padding between a bond wire and the edge of the bond finger pad to which it is wired. The **Wire Bonding** design rule is supported by the batch [DRC](/documentation/altium-designer/pcb/drc) .
[![A Wire Bonding rule defined in the Constraint Manager](../../../reference-pics/CM_WireBonding_AD24_8.webp)](../../../reference-pics/CM_WireBonding_AD24_8.webp)
A Wire Bonding rule defined in the Constraint Manager
[![A Wire Bonding rule defined in the PCB Rules and Constraints Editor dialog](../../../reference-pics/Dlg_PCBRulesAndConstraintsEditor_WireBonding_AD26_4.webp?s25640d1771405687680)](../../../reference-pics/Dlg_PCBRulesAndConstraintsEditor_WireBonding_AD26_4.webp?s25640d1771405687680)
A Wire Bonding rule defined in the *PCB Rules and Constraints Editor* dialog
Electrical rule checks ( [Un-Routed Net](/documentation/altium-designer/pcb/design-rule-types/electrical#un_routed_net) and [Short Circuit](/documentation/altium-designer/pcb/design-rule-types/electrical#short_circuit) ) also apply to Wire Bonding.
[![](../../../reference-pics/WB_DRCViolations_WireBonding_AD24_8.webp)](../../../reference-pics/WB_DRCViolations_WireBonding_AD24_8.webp)
An example of a **Wire Bonding** rule violation (in 2D) where two bond wires are placed at a distance closer than allowed by the rule
[![](../../../reference-pics/WB_DRCViolations_WireBonding_3D_AD24_10.webp)](../../../reference-pics/WB_DRCViolations_WireBonding_3D_AD24_10.webp)
An example of a **Wire Bonding** rule violation (in 3D) where two bond wires are placed at a distance closer than allowed by the rule
[![](../../../reference-pics/WB_DRCViolations_UnroutedNet_AD24_7.webp)](../../../reference-pics/WB_DRCViolations_UnroutedNet_AD24_7.webp)
An example of an **Un-Routed Net** rule violation where there is no bond wire between a die pad and a track of the same net
[![](../../../reference-pics/WB_DRCViolations_ShortCircuit_AD24_7.webp)](../../../reference-pics/WB_DRCViolations_ShortCircuit_AD24_7.webp)
Examples of **Short Circuit** rule violations where bond wires are connected to tracks of different nets
Bond wire objects are also included in [Component Clearance](/documentation/altium-designer/pcb/design-rule-types/placement#component_clearance) checking, to detect clearance violations between bond wires and other (non bond wire) objects in the 3D space.
Note that the `IsBondWire` query keyword can be used in the scope of a Component Clearance design rule to target bond wires. Refer to the [Wire Bonding Query Keywords](/documentation/altium-designer/pcb/wire-bonding#wire_bonding_query_keywords) section below to learn more.
[![An example of a collision detected between a bond wire and a 3D body.](../../../reference-pics/Wirebonding_CollisionDetection_AD26_2.webp?s62080d1765884423746)](../../../reference-pics/Wirebonding_CollisionDetection_AD26_2.webp?s62080d1765884423746)
An example of a collision detected between a bond wire and a 3D body.
The inclusion of bond wire objects in Component Clearance checking is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Wire Bonding Query Keywords
The following query language keywords are available for use in logical query expressions when creating design rule scopes (in both the Constraint Manager and the *PCB Rules and Constraints Editor* dialog), as well as when constructing query expressions to use in the filtering of objects in a PCB or PCB library:
[IsBondFinger](/documentation/altium-designer/pcb/query-functions/object-type-checks#isbondfinger) – returns an SMD pad primitive on a copper layer that has a bond wire connected to it.
[IsBondWire](/documentation/altium-designer/pcb/query-functions/object-type-checks#isbondwire) – returns a bond wire primitive.
[IsBondWireConnected](/documentation/altium-designer/pcb/query-functions/object-type-checks#isbondwireconnected) – returns any primitive that has a bond wire connected to it.
## Wire Bonding in a Draftsman Document
Draftsman supports wire bonding in both its regular [board assembly view](/documentation/altium-designer/draftsman/views/board-assembly) (for the main Chip-on-Board approach), [board fabrication view](/documentation/altium-designer/draftsman/views/board-fabrication) , and also the [component view](/documentation/altium-designer/draftsman/views/additional#component_view) (for where the wire bonding 'package' has been fully defined within the footprint).
Enable layers for die pads and bond wires on the **Layers** tab of the *Properties* panel of the selected board assembly view or board fabrication view to show these layers on the view (and derived [board detail views](/documentation/altium-designer/draftsman/views/additional#board_detail_view) , as shown below). [![](../../../reference-pics/WB_Draftsman_BAV_Layers_AD26_2.webp?s67060d1765458164605)](../../../reference-pics/WB_Draftsman_BAV_Layers_AD26_2.webp?s67060d1765458164605) [![](../../../reference-pics/WB_Draftsman_BFV_Layers_AD26_2.webp?s55590d1765458216017)](../../../reference-pics/WB_Draftsman_BFV_Layers_AD26_2.webp?s55590d1765458216017)
When display of bond wires is enabled for a board assembly view or board fabrication view, you can choose to use the layer color (defined on the **Layer** tab of the *Properties* panel) or override color (if specified for bond wires on the PCB side) using the **Show Bond Wires** option on the **General** tab of the view's *Properties* panel. [![](../../../reference-pics/WB_Draftsman_BAV_ShowBondWires_AD26_2.webp?s72352d1765458482889)](../../../reference-pics/WB_Draftsman_BAV_ShowBondWires_AD26_2.webp?s72352d1765458482889) [![](../../../reference-pics/WB_Draftsman_BFV_ShowBondWires_AD26_2.webp?s54332d1765458535519)](../../../reference-pics/WB_Draftsman_BFV_ShowBondWires_AD26_2.webp?s54332d1765458535519)
When a component features wire bonding (i.e., it has die pad(s) and bond wires connected to them), additional **Show Bond Wires** and **Die Pads** options are available in the *Properties* panel for the selected component view placed for this component. Use the **Show Bond Wires** option to enable graphics of bond wires and choose to use the layer color (defined using the associated color button) or override color (if specified for bond wires on the PCB side). Use the **Die Pads** option to enable graphics of die pads and define their color. [![](../../../reference-pics/WB_Draftsman_CV_AD26_2.webp?s69328d1765458715159)](../../../reference-pics/WB_Draftsman_CV_AD26_2.webp?s69328d1765458715159)
The ability to use the layer color or override color for bond wires in Draftsman's board assembly views, board fabrication views, and component views is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Wire Bonding Outputs
Wire bonding information is supported when generating regular [PCB Prints](/documentation/altium-designer/preparing-for-manufacture/output-jobs/printed-data#preparing_2d_print_based_pcb_output) . By configuring layers and designators to be printed, you can form a wire bonding diagram.
[![An example of a PCB print configured as a wire bonding diagram.](../../../reference-pics/WB_PCBPrint_AD24_7.webp)](../../../reference-pics/WB_PCBPrint_AD24_7.webp)
An example of a PCB print configured as a wire bonding diagram.
Also, a Wire Bonding Table Report that provides information in relation to bond wire connections can be generated (in the CSV format). Use the **Wire Bonding Table Report** output from the **Assembly Outputs** region of an [Output Job file](/documentation/altium-designer/preparing-for-manufacture/output-jobs) to add a new output of this type. Alternatively, select the **File » Assembly Outputs » Wire Bonding Table Report** command from the main menus of the PCB editor to generate the report directly from the editor.
[![Add a new Wire Bonding Table Report output to the Outjob file.](../../../reference-pics/WB_Outjob_WireBondingTableReport_AD24_7.webp)](../../../reference-pics/WB_Outjob_WireBondingTableReport_AD24_7.webp)
Add a new Wire Bonding Table Report output to the Outjob file.
For more information about the Wire Bonding Table Report output, refer to the [Preparing Assembly Data](/documentation/altium-designer/preparing-for-manufacture/output-jobs/assembly-data#preparing_wire_bonding_table_reports) page.
Bond wire objects are also included when exporting a PCB to [STEP](/documentation/altium-designer/design-tools-interfacing/mechanical-data-import-export#step_files_import_export_support) and [Parasolid](/documentation/altium-designer/design-tools-interfacing/mechanical-data-import-export#parasolid_files_import_export_support) formats. This feature is in Open Beta and available when the `PCB.Wirebonding.3DImprovements` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.