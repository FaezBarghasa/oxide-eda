# Adding Via Stitching & Via Shielding

_Source: https://www.altium.com/documentation/altium-designer/pcb/via-stitching-via-shielding_

Via stitching is a technique used to tie together larger copper areas on different layers, in effect creating a strong vertical connection through the board structure, helping maintain a low impedance and short return loops. Via stitching can also be used to tie areas of copper that might otherwise be isolated, back to their net.
Via shielding has a different function, in RF designs it is used to help reduce crosstalk and electromagnetic interference in a route that is carrying an RF signal. A via shield, also known as a via fence or a picket fence, is created by placing one or more rows of vias alongside the signal's route path. In Altium Designer, this is referred to as via shielding.
Altium Designer supports both via stitching and via shielding. Since the process of adding stitching or shielding vias is similar, this page covers both topics.
[![](../../../reference-pics/Stitching-2.webp)](../../../reference-pics/Stitching-2.webp)
Via stitching helps create strong vertical connections through the board, helping maintain impedances and shorten return loops.
[![](../../../reference-pics/Shielding-2.webp)](../../../reference-pics/Shielding-2.webp)
Via shielding is used to create a "fence" to protect the net from crosstalk and electromagnetic interference.
## Adding Stitching Vias
Via stitching is run as a post-process, filling free areas of copper with stitching vias. For via stitching to be possible, there must be overlapping regions of copper that are attached to the specified net, on different layers. Supported regions of copper include: *Fills* , *Solid Regions* , *Polygons* and *Power Planes* .
To add stitching vias to a net, select the **Tools » Via Stitching/Shielding » Add Stitching to Net** command from the menus. The *Add Stitching to Net* dialog will open, where the **Net** , **Stitching Parameters** and **Via Style** are specified. When the **OK** button is clicked the stitching algorithm identifies all fills, solid regions, polygons and power planes attached to the selected net and attempts to connect them through the board, using the specified via and stitching pattern.
[![](../../../reference-pics/Add_Stitching_to_Net_AD25.webp)](../../../reference-pics/Add_Stitching_to_Net_AD25.webp)
New stitching via sets are configured in the *Add Stitching to Net* dialog, existing via sets are then edited in the *Via Stitching* dialog ( ![](../../../reference-pics/Dialog-via-stitching.webp) ) , or the *Properties* panel ( ![](../../../reference-pics/IPP-via-stitching.webp) ). The fields for all three of these are described below.
**Stitching Parameters**
The Stitching Parameters control where the stitching vias are placed.
| Stitching Parameters ( ) |
|---|
| Constraint Area | If enabled, via stitching is constrained to a user-defined area of the board. As soon as the option is enabled you are taken to the design space to define the area. When area definition is complete and you right-click, you will return to the dialog to finish the configuration of the stitching vias. The area is defined in the same way as other polygonal objects are placed in the PCB editor, placing edges to define the boundary of the stitching region. Learn more about the process of defining a region on the board. |
| Edit Area | This button is only used when you need to redefine the area where stitching vias have been constrained to, but you have not yet completed the initial stitching process and closing of the dialog. Existing stitching areas can be interactively edited, refer to the Modifying the Via Stitching Area section of this page to learn more. |
| Offset | X and Y offset distance of the first stitching via from the bottom left corner of the board / Constraint Area. |
| Grid | The distance between the center of adjacent stitching vias. The minimum grid value is the diameter of the stitching via. Stitching vias will not be placed in violation of applicable design rules; if a potential via site would result in a violation, that site is skipped. |
| Stagger alternate rows | Alternate rows of shielding vias are offset by half of the Grid value. |
**Same Net Clearances**
There are two ways of controlling the clearance between the stitching vias and other vias and pads on the same net: either the applicable Clearance design rule is used, or the **Default Via/Pad Clearance** specified here is used. If an applicable rule is detected, the rule settings are compared to the *Add Stitching to Net* dialog settings and the tighter of these are used.
| Same Net Clearances ( ) |
|---|
| Create new clearance rule ( Add Stitching to Net dlg) | Click to create a new Clearance design rule, configured to define the clearance between the stitching vias, and other vias and pads on the same net. This rule setting is used to ensure a potential stitching site is valid. When the button is clicked, the Edit PCB Rule - Clearance Rule dialog opens, where the rule constraints are set. Note that the rule is named and scoped to target the net selected in the Add Stitching to Net dialog. |
| Edit clearance rule ( Add Stitching to Net dlg) | If an applicable clearance design rule already exists, this button presents instead of the Create new clearance rule button. Click to change the rule settings. |
| Default Via/Pad Clearance | Stitching vias are only placed on potential stitching sites if this much clearance exists. Since potential stitching sites are determined by the stitching grid, it is likely they will be further than apart than this setting. |
| Min Boundary Clearance | Stitching vias are only placed on potential stitching sites if this much clearance exists to the edge of Polygon/Fill/Plane regions. |
The clearance from a stitching via to objects on other nets is controlled by the applicable clearance design rule. A stitching via will not be placed on a potential stitching site if it will violate the applicable design rule.
**Via Style**
The properties of the stitching vias are displayed in the **Via Style** region of the dialog. These properties can be defined by:
New settings that you enter into the dialog, or
Based on the settings of a selected **Via Template** , or
Based on the settings defined in the applicable **Routing Via Style design rule** , if you are placing a new set of stitching vias.
| Via Style ( ) |
|---|
| Diameters (Simple/TMB/Full) | The PCB editor supports 3 types of X-Y plane via diameters: Simple , Top-Middle-Bottom , or Full Stack . Click to select the via structure required for the stitching vias. Learn more about the Via Stack . |
| Hole Size | Specifies the hole size value for the stitching vias. |
| Tolerance | Setting hole tolerance attributes can help determine the fits and limits of your board. Specify the Minimum (-) and Maximum (+) hole tolerance for the stitching vias. |
| Diameter | The diameter of the stitching vias in the X-Y plane. |
| Thermal Relief ( Via Stitching dlg & Properties panel) | Enable the checkbox to allow the definition of local polygon connection style settings for all of the vias in the set, then click the linked keyword to configure the settings in the Edit Polygon Connect Style dialog ( ). As well as applying the settings in the dialog/panel, you must also repour all impacted polygons where the vias connect using a relief style connection. |
| Load Values from Routing Via Style Rule ( Add Stitching to Net dlg) | When you click this button, the properties of the via in the applicable Routing Via Style rule are applied here in the Add Stitching to Net dialog. Learn more about the Routing Via Style design rule . |
| Via Template | When you select a via template from this dropdown list, the properties of that template via are applied here in the Add Stitching to Net dialog. When a template is selected the Library field displays the library that the via template is linked to, and includes the option to Unlink the template from that library. Learn more about Working with Pad Via Templates . |
| Properties – Net | The net that the stitching vias are to connect to. The style of the via connection (relief or direct) is determined by the object that the via is connected to, and the applicable design rules. More on this in the Notes section . |
| Properties – Drill Pair / Via Type | The start and end layers that the stitching vias span in the Z-plane can be configured as required (this span is referred to as the drill pair ). The allowed Z-plane span of vias is configured in the Via Types tab of the Layer Stack Manager ( ) , only spans defined there will appear in the Drill Pair dropdown. Click the Via Types button to open the Layer Stack Manager , where you can configure the via types available for the active layer stack. Learn more about Via Types . |
| Properties – Locked ( Add Stitching to Net dlg) | If enabled, all of the vias in this set of stitching vias have their Locked attribute enabled. |
| Solder Mask Expansion | Solder mask expansion (or tenting) can either be based on: the applicable Solder Mask design rule, or the expansion value specified here in the dialog (which can be overridden by tenting the via ). The option you select is applied to all of the vias in this set of stitching vias. |
### Notes about Via Stitching
First select the **Net** to be used for stitching as this effects the behavior of other options, such as clicking the **Load values from Routing Via Style Rule** button. If the net is already selected in the design space, that net is automatically chosen when you open the *Add Stitching to Net* dialog.
Shielding vias are identified by **VSn** : **V** ia **S** titching, where the numerical value **n** identifies this via as belonging to the same via stitching union as other vias with the same numerical identifier.
The via connection style (relief or direct) is: defined by the applicable [Polygon Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) design constraint for polygons, the applicable [Plane Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_connect_style) design constraint for power planes, with direct connections for solid regions and fills.
Once stitching is complete, you will need to re-pour all impacted polygons where the vias connect using a relief connection style.
Each set of stitching vias are added to a union, set the *PCB* panel to **Unions** mode to explore these unions ( [![](../../../reference-pics/ViaStitching-union.webp)](../../../reference-pics/ViaStitching-union.webp) ).
To edit a set of stitching vias, double-click on any via in the set to open the *Via Stitching* dialog, or the *Properties* panel if it is configured to open on double-click ( ![](../../../reference-pics/Prefs-Pcb-general.webp) ). Alternatively, drag a select-within rectangle (left-to-right) that includes one or more stitching vias, then edit the settings in the *Properties* panel.
The set of vias can be removed by running the **Tools » Via Stitching » Remove Via Stitching Group** command, then clicking on any via in the group.
The via stitching algorithm treats polygons, fills, solid regions and power planes in the following way:
 
 
1
.
 
P
o
l
y
g
o
n
s
,
 
r
e
g
i
o
n
s
 
a
n
d
 
f
i
l
l
s
 
t
h
a
t
 
a
r
e
 
o
n
 
t
h
e
 
s
a
m
e
 
n
e
t
 
a
r
e
 
s
t
i
t
c
h
e
d
 
w
h
e
r
e
v
e
r
 
t
h
e
y
 
o
v
e
r
l
a
p
 
o
n
 
d
i
f
f
e
r
e
n
t
 
l
a
y
e
r
s
.
 
I
f
 
t
h
e
r
e
 
a
r
e
 
p
o
l
y
g
o
n
s
,
 
r
e
g
i
o
n
s
 
o
r
 
f
i
l
l
s
 
o
n
 
o
t
h
e
r
 
n
e
t
s
 
t
h
a
t
 
a
r
e
 
o
v
e
r
l
a
p
p
i
n
g
 
w
i
t
h
i
n
 
t
h
a
t
 
a
r
e
a
 
(
o
n
 
a
n
o
t
h
e
r
 
l
a
y
e
r
)
,
 
s
t
i
t
c
h
i
n
g
 
i
s
 
n
o
t
 
a
p
p
l
i
e
d
 
i
n
 
t
h
a
t
 
r
e
g
i
o
n
.
 
O
v
e
r
l
a
p
p
i
n
g
 
p
l
a
n
e
 
r
e
g
i
o
n
s
 
o
n
 
o
t
h
e
r
 
n
e
t
s
 
a
r
e
 
p
a
s
s
e
d
 
t
h
r
o
u
g
h
.
 
 
2
.
 
O
v
e
r
l
a
p
p
i
n
g
 
p
l
a
n
e
 
r
e
g
i
o
n
s
 
o
n
 
t
h
e
 
t
a
r
g
e
t
 
n
e
t
 
a
r
e
 
a
l
w
a
y
s
 
s
t
i
t
c
h
e
d
,
 
r
e
g
a
r
d
l
e
s
s
 
o
f
 
t
h
e
 
p
r
e
s
e
n
c
e
 
o
f
 
p
l
a
n
e
 
r
e
g
i
o
n
s
 
(
o
n
 
a
n
o
t
h
e
r
 
l
a
y
e
r
)
 
a
t
t
a
c
h
e
d
 
t
o
 
o
t
h
e
r
 
n
e
t
s
.
 
R
u
l
e
 
1
 
a
b
o
v
e
 
a
p
p
l
i
e
s
 
i
f
 
t
h
e
r
e
 
a
r
e
 
p
o
l
y
g
o
n
s
,
 
r
e
g
i
o
n
s
 
o
r
 
f
i
l
l
s
 
o
v
e
r
l
a
p
p
i
n
g
 
i
n
 
t
h
e
 
s
a
m
e
 
r
e
g
i
o
n
.
 
*
*
T
o
 
s
u
m
m
a
r
i
z
e
 
t
h
e
s
e
 
t
w
o
 
r
u
l
e
s
*
*
 
-
 
o
n
 
o
t
h
e
r
 
l
a
y
e
r
s
,
 
o
t
h
e
r
-
n
e
t
 
p
l
a
n
e
 
l
a
y
e
r
s
 
a
r
e
 
a
l
w
a
y
s
 
p
u
n
c
h
e
d
 
t
h
r
o
u
g
h
 
b
y
 
s
t
i
t
c
h
i
n
g
 
v
i
a
s
,
 
b
u
t
 
o
t
h
e
r
-
n
e
t
 
p
o
l
y
g
o
n
s
,
 
r
e
g
i
o
n
s
 
o
r
 
f
i
l
l
s
 
a
r
e
 
n
o
t
.
 
I
f
 
t
h
e
 
d
e
s
i
g
n
 
i
n
c
l
u
d
e
s
 
o
t
h
e
r
-
n
e
t
 
p
o
l
y
g
o
n
s
 
w
i
t
h
i
n
 
a
n
 
a
r
e
a
 
t
h
a
t
 
r
e
q
u
i
r
e
s
 
s
t
i
t
c
h
i
n
g
 
v
i
a
s
,
 
t
e
m
p
o
r
a
r
i
l
y
 
s
h
e
l
v
e
 
t
h
o
s
e
 
p
o
l
y
g
o
n
(
s
)
,
 
d
e
f
i
n
e
 
t
h
e
 
s
t
i
t
c
h
i
n
g
 
v
i
a
s
,
 
t
h
e
n
 
u
n
-
s
h
e
l
v
e
 
a
n
d
 
r
e
-
p
o
u
r
 
t
h
e
 
p
o
l
y
g
o
n
(
s
)
.
 
L
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
[
s
h
e
l
v
i
n
g
 
a
n
d
 
r
e
-
p
o
u
r
i
n
g
 
p
o
l
y
g
o
n
s
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
p
c
b
/
d
e
f
i
n
i
n
g
-
p
o
l
y
g
o
n
s
-
c
o
p
p
e
r
-
r
e
g
i
o
n
s
)
 
.
### Modifying the Via Stitching Area
The set of vias in each unique area of via stitching are clustered into a union . The entire union can be moved, and the area can also be resized.
Drag a left-to-right selection window to select a stitching area, then move or resize by positioning the mouse to get the correct cursor.
**Modifying the Via Stitching Area**
Drag a select-within rectangle (left-to-right) so that it includes one or more of the stitching vias. The boundary of the selected stitching area will be displayed, as shown in the animation above.
To move a selected stitching union - position the cursor within the area, when the move cursor ![](../../../reference-pics/Cursor_Move.webp?VersionId=fmx3VGs4y9J95hY8D_wpQtztKbHDEUyF) appears click and hold then move the area to the new location. Note that you can also move a stitching union by clicking and dragging directly on one of the stitching vias, as shown in the animation above.
To resize the selected stitching union by moving an edge - position the cursor over the edge, when the move edge cursor ![](../../../reference-pics/Cursor_MoveEdge.webp?VersionId=ME0KVM.Tm6g81e2F1oAp90laph_3czQ6) appears click and hold then slide the edge to the new location.
To resize the selected stitching union by moving a vertex - position the cursor over the edge, when the move vertex cursor ![](../../../reference-pics/Cursor_MoveVertex.webp?VersionId=6vLRoGyhixnsjhTewFpaFhsF0mDlZOC.) appears click and hold then slide the vertex to the new location.
After you release the mouse button you will be prompted to **Re-generate via stitching?** , click **Yes** to update the via stitching in the new location/shape, or click **No** if you have not completed editing the shape.
## Adding Shielding Vias to a Net
Via shielding is used to isolate a net from potential interference or coupling from nearby signals. The shielding vias must be spaced to suit the highest frequency being protected against. Correct design of the shield is essential; a poorly designed fence could actually contribute to EMI issues if the spacing is at the resonant frequency of a nearby signal. This is discussed more in the Notes about Via Shielding section.
To place a via shield around a routed net, select the **Tools » Via Stitching/Shielding » Add Shielding to Net** command from the menus. The *Add Shielding to Net* dialog will appear where you configure the **Net to Shield** and other **Shielding Parameters** , the reference **Net** , and the **Via Style** as required. The vias will be placed along both sides of the chosen net(s), wherever it is possible to place a via that complies with the applicable design rules.
![](../../../reference-pics/Add_Shielding_to_Net_AD25.webp)
New shielding via sets are configured in the *Add Shielding to Net* dialog, existing via sets are then edited in the *Via Shielding* dialog ( ![](../../../reference-pics/Dialog-via-shielding.webp) ) , or the *Properties* panel ( ![](../../../reference-pics/IPP-via-shielding.webp) ). The fields for all three of these are described below.
**Shielding Parameters**
The shielding parameters control the net(s) being shielded, and the shielding via placement pattern.
| Shielding Parameters ( ) |
|---|
| Net to shield | The net to have shielding vias placed around. If the net belongs to a defined differential pair, then both nets will be shielded. If the pair of nets is not defined as a differential pair, select them before opening the dialog and use the Selected Objects option instead. |
| Selected Objects ( Add Shielding to Net dlg) | Place shielding vias around the selected objects, rather than the net selected in the Net to shield field. Can also be used to shield multiple selected nets . |
| Stagger alternate rows | Alternate rows of shielding vias are offset by half of the Grid value. |
| Row Spacing | The spacing between rows of shielding vias (edge to edge separation) when the Rows setting is greater than 1. |
| Distance | The separation from the edge of the shielded track segments to the edge of the shielding vias. |
| Grid | The distance between the edges of adjacent shielding vias. Shielding vias will not be placed in violation of applicable design rules; if a potential via site would result in a violation, then that site is skipped. |
| Rows | The number of rows of shielding vias. |
| Add shielding copper | Place a polygon over the area occupied by the shielding vias, connected to the net specified in the Via Style Net field. The polygon is defined in accordance with the applicable Clearance constraint and Polygon Connect Style design constraint. |
| Add clearance cutout | Include a polygon cutout around the shielded net, set back from the net by the distance specified in the Distance field. Use this when you require a different clearance from the applicable Clearance constraint. |
**Via Style**
The properties of the shielding vias are displayed in the **Via Style** region of the dialog. These properties can be defined by:
New settings that you enter into the dialog, or
Based on the settings of a selected **Via Template** , or
Based on the settings defined in the applicable **Routing Via Style design rule** , if you are placing a new set of shielding vias.
| Via Style ( ) |
|---|
| Diameters (Simple/TMB/Full) | The PCB editor supports 3 types of X-Y plane via diameters: Simple , Top-Middle-Bottom , or Full Stack . Click to select the via structure required for the shielding vias. Learn more about the Via Stack . |
| Hole Size | Specifies the hole size value for the shielding vias. |
| Tolerance | Setting hole tolerance attributes can help determine the fits and limits of your board. Specify the Minimum (-) and Maximum (+) hole tolerance for the shielding vias. |
| Diameter | The diameter of the shielding vias in the X-Y plane. |
| Thermal Relief ( Via Shielding dlg & Properties panel) | Enable the checkbox to allow the definition of local polygon connection style settings for all of the vias in the set, then click the linked keyword to configure the settings in the Edit Polygon Connect Style dialog ( ). As well as applying the settings in the dialog/panel, you must also repour all impacted polygons where the vias connect using a relief style connection. |
| Load Values from Routing Via Style Rule ( Add Shielding to Net dlg) | When you click this button, the properties of the via in the applicable Routing Via Style rule are applied here in the Add Shielding to Net dialog. Learn more about the Routing Via Style design rule . |
| Via Template | When you select a via template from this dropdown list, the properties of that template via are applied here in the Add Shielding to Net dialog. When a template is selected the Library field displays the library that the via template is linked to, and includes the option to Unlink the template from that library. Learn more about Working with Pad Via Templates . |
| Properties – Net | The net that the shielding vias are to connect to. The style of the via connection (relief or direct) is determined by the object that the via is connected to, and the applicable design rules. More on this in the Notes section . |
| Properties – Drill Pair / Via Type | The start and end layers that the shielding vias span in the Z-plane can be configured as required (this span is referred to as the drill pair ). The allowed Z-plane span of vias is configured in the Via Types tab of the Layer Stack Manager ( ) , only spans defined there will appear in the Drill Pair dropdown. Click the Via Types button to open the Layer Stack Manager , where you can configure the via types available for the active layer stack. Learn more about Via Types . |
| Properties – Locked ( Add Shielding to Net dlg) | If enabled, all of the vias in this set of shielding vias have their Locked attribute enabled. |
| Solder Mask Expansion | Solder mask expansion (or tenting) can either be based on: the applicable Solder Mask design rule, or the expansion value specified here in the dialog (which can be overridden by tenting the via ). The option you select is applied to all of the vias in this set of shielding vias. |
### Notes about Via Shielding
Select the **Net** to be shielded first as this affects the behavior of other options, such as clicking the **Load values from Routing Via Style Rule** button. If the net is already selected in the design space, that net is automatically chosen when you open the *Add Shielding to Net* dialog.
Shielding vias are identified by **VSHn** : **V** ia **SH** ielding, where the numerical value **n** identifies this via as belonging to the same via shielding union as other vias with the same numerical identifier.
The via connection style (relief or direct) is: defined by the applicable [Polygon Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) design constraint for polygons, and the applicable [Plane Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_connect_style) design constraint for power planes.
Once stitching is complete, you will need to re-pour all impacted polygons that have an applicable Polygon Connect Style design rule specifying a relief connection style.
Each set of shielding vias are added to a union, set the *PCB* panel to **Unions** mode to explore these unions ( [![](../../../reference-pics/ViaShielding-union.webp)](../../../reference-pics/ViaShielding-union.webp) ).
To edit a set of shielding vias, double-click on any via in the set to open the *Via Shielding* dialog, or the *Properties* panel if it is configured to open on double-click ( ![](../../../reference-pics/Prefs-Pcb-general.webp) ). Alternatively, drag a select-within rectangle (left-to-right) that includes one or more shielding vias, then edit the settings in the *Properties* panel.
The set of vias can be removed by running the **Tools » Via Stitching/Shielding » Remove Via Shielding Group** command, then clicking on any via in the group.
You can perform partial net shielding or multi-net shielding:
 
 
I
f
 
y
o
u
 
d
o
 
n
o
t
 
w
a
n
t
 
t
o
 
s
h
i
e
l
d
 
t
h
e
 
e
n
t
i
r
e
 
n
e
t
,
 
s
e
l
e
c
t
 
t
h
e
 
r
e
q
u
i
r
e
d
 
t
r
a
c
k
 
s
e
g
m
e
n
t
s
 
f
i
r
s
t
,
 
t
h
e
n
 
s
h
i
e
l
d
 
w
i
t
h
 
t
h
e
 
*
*
S
e
l
e
c
t
e
d
 
O
b
j
e
c
t
s
*
*
 
o
p
t
i
o
n
 
e
n
a
b
l
e
d
.
 
 
T
o
 
s
h
i
e
l
d
 
m
u
l
t
i
p
l
e
 
a
d
j
a
c
e
n
t
 
n
e
t
s
,
 
s
e
l
e
c
t
 
t
h
e
 
n
e
t
s
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
,
 
a
n
d
 
t
h
e
n
 
s
h
i
e
l
d
 
w
i
t
h
 
t
h
e
 
*
*
S
e
l
e
c
t
e
d
 
O
b
j
e
c
t
s
*
*
 
o
p
t
i
o
n
 
e
n
a
b
l
e
d
.
 
 
N
o
t
e
 
t
h
a
t
 
a
 
d
i
f
f
e
r
e
n
t
i
a
l
 
p
a
i
r
 
c
a
n
 
b
e
 
s
h
i
e
l
d
e
d
 
u
s
i
n
g
 
t
h
e
 
m
u
l
t
i
p
l
e
-
n
e
t
 
*
*
S
e
l
e
c
t
e
d
 
O
b
j
e
c
t
s
*
*
 
t
e
c
h
n
i
q
u
e
,
 
o
r
 
b
y
 
c
h
o
o
s
i
n
g
 
e
i
t
h
e
r
 
o
n
e
 
o
f
 
t
h
e
 
d
i
f
f
e
r
e
n
t
i
a
l
 
p
a
i
r
 
n
e
t
s
 
i
n
 
t
h
e
 
*
*
N
e
t
 
t
o
 
S
h
i
e
l
d
*
*
 
d
r
o
p
d
o
w
n
.
Use the **Add shielding copper** option to add a polygon that encloses the shielding vias, include the **Add clearance cutout** option to clip the polygon back to just enclose the vias. Read the Including Shielding Copper with the Shielding Vias topic below to learn more about these options.
The size and positioning of the shielding vias is not an exact science, but there are guidelines that have been established based on empirical testing.
M K Armstrong, in his paper titled "PCB design techniques for lowest-cost EMC compliance Part 1" recommends:
"Stitching at no more than `λ/20` , with stub lengths no longer than this. This is actually a very good rule for stitching any ground fill to the ground plane on a multi-layer design. λ is the wavelength of the highest significant frequency for the design (assume a frequency of 1 GHz if not know) where:
`f = C / λ`
NB: C (speed of light) will be approx. 60% of free-space velocity for EM radiation propagating through an FR4 dielectric PCB."
As noted in the discussion forum (5) referenced below , for a PCB with an onboard antenna, "the distance between vias should be 1/4 your resonant wavelength at the most."
The forum discussion (5) also references a technical note, which states that "the common rule of thumb is to locate stitch vias no further apart than λ /10 and preferably as often as λ /20."
### Including Shielding Copper with the Shielding Vias
As well as adding shielding vias along each side of the routing, you can also include shielding copper, as shown in the images below. To do this, enable the **Add shielding copper** option in the *Via Shielding* dialog. This copper is created as a polygon, so it obeys the applicable [Clearance](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) and [Polygon Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) design rules.
The **Add shielding copper** option will add a polygon that encloses the shielding vias. The polygon edge that is away from the shielded net will touch the edge of the vias. The polygon edge that is adjacent to the shielded net will be set back from the net by the applicable [Clearance](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) design rule. If the **Add clearance cutout** option is also enabled, the polygon will instead be set back from the shielded net by the **Distance** setting in the *Add Shielding to Net* dialog. Hover the cursor over the image below to see the difference.
[![](../../../reference-pics/ShieldedNet1.webp)](../../../reference-pics/ShieldedNet1.webp)
Shielding vias around a net with the clearance cutout option enabled, and
[![](../../../reference-pics/ShieldedNet2.webp)](../../../reference-pics/ShieldedNet2.webp)
shielding vias around a net with the clearance cutout option disabled.
## Selecting or Editing Stitching or Shielding Vias
To simplify the process of working with an array of stitching/shielding vias, both kinds are automatically clustered into a union. Unions are managed through the PCB panel.
### Selecting using the PCB Panel
To select the array, switch the *PCB* panel to **Unions** mode and select the required **Via Stitching** or **Via Shielding** union. All vias that are part of that array will select if the **Select** checkbox is enabled in the panel (as shown in the image below). Alternatively, double click on any via in the array to open the *Properties* panel and edit the array.
[![Use the PCB panel in Unions mode to select all vias in a stitching or shielding array. In this image, all four via shielding unions are selected.](../../../reference-pics/ViaShielding-union.webp)](../../../reference-pics/ViaShielding-union.webp)
Use the *PCB* panel in **Unions** mode to select all vias in a stitching or shielding array. In this image, all four via shielding unions are selected.
### Interactively Selecting a Via Set
![](../../../reference-pics/PopUpSelectionList.webp)
Selection behavior:
An individual stitching/shielding via can be selected and deleted.
If the **Popup Selection Dialog** option is enabled in the *Preferences* ( ![](../../../reference-pics/Prefs-Pcb-general-SelectionDialog.webp) ) , clicking on an individual via that belongs to a union will display a list that includes the union, as shown in the image above. When a union is selected, that union of vias can be deleted in the workspace, or edited in the *Properties* panel.
If the *Popup Selection* dialog is not enabled, then clicking on an individual via that belongs to a union will behave in the following way:
 
 
T
h
e
 
f
i
r
s
t
 
c
l
i
c
k
 
w
i
l
l
 
s
e
l
e
c
t
 
t
h
e
 
i
n
d
i
v
i
d
u
a
l
 
v
i
a
.
 
 
T
h
e
 
s
e
c
o
n
d
 
a
n
d
 
s
u
b
s
e
q
u
e
n
t
 
c
l
i
c
k
s
 
w
i
l
l
 
s
e
l
e
c
t
 
t
h
e
 
n
e
x
t
 
o
b
j
e
c
t
 
i
n
 
t
h
e
 
s
e
l
e
c
t
i
o
n
 
o
r
d
e
r
 
u
s
e
d
 
w
h
e
n
 
t
h
e
r
e
 
a
r
e
 
o
v
e
r
l
a
p
p
i
n
g
 
o
b
j
e
c
t
s
:
 
f
o
r
 
e
x
a
m
p
l
e
,
 
c
o
m
p
o
n
e
n
t
,
 
p
o
l
y
g
o
n
,
 
v
i
a
 
u
n
i
o
n
 
(
i
f
 
t
h
o
s
e
 
o
b
j
e
c
t
s
 
a
r
e
 
u
n
d
e
r
 
t
h
e
 
c
u
r
s
o
r
)
.
 
 
A
l
t
e
r
n
a
t
i
v
e
l
y
,
 
a
f
t
e
r
 
t
h
e
 
f
i
r
s
t
 
c
l
i
c
k
 
s
e
l
e
c
t
s
 
t
h
e
 
i
n
d
i
v
i
d
u
a
l
 
v
i
a
,
 
p
r
e
s
s
 
t
h
e
 
`
S
h
i
f
t
+
T
a
b
`
 
s
h
o
r
t
c
u
t
 
t
o
 
i
n
v
o
k
e
 
t
h
e
 
*
*
S
e
l
e
c
t
 
O
v
e
r
l
a
p
p
i
n
g
*
*
 
c
o
m
m
a
n
d
.
 
C
o
n
t
i
n
u
e
 
p
r
e
s
s
i
n
g
 
`
S
h
i
f
t
+
T
a
b
`
 
t
o
 
c
y
c
l
e
 
t
h
r
o
u
g
h
 
t
h
e
 
o
v
e
r
l
a
p
p
i
n
g
 
o
b
j
e
c
t
s
,
 
s
e
l
e
c
t
i
n
g
 
e
a
c
h
 
i
n
 
t
u
r
n
.
A stitching union that is constrained to an area can be selected by dragging a select-within window around any via in the union (drag left-to-right), as demonstrated in the animation in the Modifying a User-Defined Via Stitching Area section of this page.
### Editing a Via Set
The properties of a stitching or shielding via set can be edited once it has been selected, in the **Via Stitching** or the **Via Shielding** mode of the *Properties* panel. Double-click on any via in the set to open the panel.
[![An example of an edit being performed to stitching vias in the Properties panel.](../../../reference-pics/ViaStitching-applying-modifications.webp)](../../../reference-pics/ViaStitching-applying-modifications.webp) An example of an edit being performed to stitching vias in the *Properties* panel.
After you edit a property in the panel and press `Enter` on the keyboard, the **Changes pending** message and buttons appear at the top of the panel - click **Apply** to complete your editing action.
## Further Reading
1. For information about all aspects of PCB design, refer to the [Printed Circuit Design and Fab Magazine](https://pcdandf.com/pcdesign/) website. The site is an excellent resource for technical topics, such as the role of a "via fence" (include the quote marks to improve the quality of the search results).
2. Wikipedia article, [Via Fence](https://en.wikipedia.org/wiki/Via_fence)
3. [Studies on Via Coupling on Multilayer Printed Circuit Boards](https://oulurepo.oulu.fi/handle/10024/37191)
4. A paper that introduces the basic principals of EM wave propagation within a PCB structure - [Best practice in circuit board design](https://ocw.bib.upct.es/pluginfile.php/7989/mod_resource/content/1/Best_practice_in_circuit_board_design.pdf)
5. A discussion forum where the question [*Via fences for noise reduction of a chip antenna?*](https://electronics.stackexchange.com/questions/41871/via-fences-for-noise-reduction-of-a-chip-antenna) was asked
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.