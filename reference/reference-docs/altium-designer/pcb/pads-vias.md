# Working with Pads & Vias

_Source: https://www.altium.com/documentation/altium-designer/pcb/pads-vias_

## Pad and Via Summary
![Pads are used to provide both mechanical mounting and electrical connections to the component pins](../../../reference-pics/Pcb_Obj-Pad_Example_2d.webp) ![](../../../reference-pics/Pcb_Obj-Pad_Example_3d.webp) Pads are used to provide both mechanical mounting and electrical connections to the component pins
A pad is a primitive design object. Pads are used for fixing the component to the board and for creating the interconnection points from the component pins to the routing on the board. Pads can exist on a single layer, for example, as a Surface Mount Device pad, or they can be a three-dimensional through-hole pad, having a barrel-shaped body in the Z-plane (vertical) with a flat area on each (horizontal) copper layer. The barrel-shaped body of the pad is formed when the board is drilled and through-plated during fabrication. In the X and Y planes, pads can have a round, rectangular, octagonal, rounded rectangular, chamfered rectangle, or custom shape. Pads can be used individually as free pads in a design, or more typically, they are used in the PCB Library editor, where they are incorporated with other primitives into component footprints.
![A via that spans and connects from the top layer (red) to the bottom layer (blue), and also connects to one internal power plane (green).](../../../reference-pics/Via.webp) [![](../../../reference-pics/Pcb_Obj-Via_Via_Example.webp)](../../../reference-pics/Pcb_Obj-Via_Via_Example.webp)
A via that spans and connects from the top layer (red) to the bottom layer (blue), and also connects to one internal power plane (green).
A via is a primitive design object. Vias are used to form a vertical electrical connection between two or more electrical layers of a PCB. Vias are three-dimensional objects and have a barrel-shaped body in the Z-plane (vertical) with a flat ring on each (horizontal) copper layer. The barrel-shaped body of the via is formed when the board is drilled and through-plated during fabrication. Vias are circular in the X and Y planes, like round pads. The key difference between a via and a pad is that as well as being able to span all layers of the board (top to bottom), a via can also span from a surface layer to an internal layer or between two internal layers.
Vias can be one of the following types:
Thru-Hole – this type of via passes from the Top layer to the Bottom layer and allows connections to all internal signal layers.
Blind – this type of via connects from the surface of the board to an internal signal layer.
Buried – this type of via connects from one internal signal layer to another internal signal layer.
Via types that can be used in the design are defined in the *Layer Stack Manager* . To learn more, refer to the [Blind, Buried & Micro Via Definition](/documentation/altium-designer/pcb/blind-buried-micro-vias) page.
Pad and via definitions can also be stored in Pad and Via Template libraries; refer to the [Working with Pad & Via Templates and Libraries](/documentation/altium-designer/pcb/pad-via-templates) page to learn more.
Pad Via templates not linked to an external Pad Via Library are stored inside the PCB document, enabling faster load times.
This feature is available when the `PCB.Performance.PadViaTemplate.LoadingOptimization` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
The PCB editor utilizes the concept of 'via instancing,' an approach for building the geometry of an instance of a via, rather than a via template. This enhances performance while reducing both memory consumption and scene building time.
This feature is in Open Beta and available when the `PCB.ViaInstancing` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Direct Placement of Pads and Vias
Pads and vias are available for placement in both the PCB and the PCB Footprint editors. Vias are typically placed automatically during the interactive or automatic routing processes but can be placed manually if required. Manually placed vias are referred to as 'free' vias. After launching the pad ( **Place** **»** **Pad** ) or via ( **Place** **»** **Via** ) placement command, the cursor will change to a crosshair, and you will enter placement mode.
1. Position the cursor then click or press Enter to place a pad/via.
2. Continue placing further pads/vias or right-click or press Esc to exit placement mode.
A pad/via will adopt a net name if it is placed over an object that is already connected to a net.
During placement, press the **Alt** key to constrain the direction of movement to the horizontal or vertical axis depending on the initial direction of movement.
Typically vias are not placed manually; they are placed automatically as part of the interactive routing process. Refer to the
Via Placement during Interactive Routing
section to learn more.
Free pads on the `Multi-layer` layer can be changed into vias. A free pad is one that is not part of a parent component object. Changing free pads to vias can be useful when manually converting imported Gerber files back into PCB format. Select all free pads that you wish to convert in the design space and choose the **Tools » Convert** **»** **Convert Selected Free Pads to Vias** command from the main menus. The free pads will be converted to vias with the same hole size. The highest value found across all available XY size pairs for the pad (corresponding to the pad size on different layers) will be used for the via's diameter.
Also, vias can be changed into free pads. Changing vias to free pads can be useful when importing PADS-PCB and PADS 2000 files, where vias are used to connect to power and ground layers. This allows proper connection to internal power planes, using editable pads. Select all vias that you wish to convert in the design space and choose the **Tools » Convert** **»** **Convert Selected Vias to Free Pads** command from the main menus. The vias will be converted to free pads of the same style ( `Simple` , `Top-Middle-Bottom` , or `Full Stack` ) and with the same hole size. The via's diameter size is used for the pad's XY sizing on the applicable layers. The shape of the pad will be set to `Round` .
## Graphical Editing
Pads and vias cannot have their properties modified graphically other than their location.
To move a free pad and also move the connected tracks, click, hold and move the pad. The connected routing will remain attached to the pad as it is moved. Note that the pad will not move if it belongs to a component.
To move a free pad without moving the connected tracks in the PCB or PCB Library Editor, select the Edit » Move » Move command, then click, hold, and move the pad.
If you click and drag a selection rectangle around component pads, they will not select as they are actually child objects of the component. To sub-select just the pads, hold Ctrl as you click and drag the selection window.
If a via is being moved with the routing to create more routing or component space, it can be more efficient to re-route than move routing. The software includes a feature called Loop Removal . With this feature enabled, you route along a new path (starting and ending somewhere along the original routing); as soon as you right-click to exit the interactive routing mode, the old routing (loop) is removed, including any redundant vias.
## Non-Graphical Editing via the Properties Panel
This method of editing uses the associated mode of the *Properties* panel to modify the properties of a Pad/Via object.
**Pad Properties**
[![The Pad mode of the Properties panel](../../../reference-pics/PadPropertiesPanel1_24_1.webp)](../../../reference-pics/PadPropertiesPanel1_24_1.webp) [![](../../../reference-pics/PadPropertiesPanel_24_1.webp)](../../../reference-pics/PadPropertiesPanel_24_1.webp)
The **Pad** mode of the *Properties* panel
## Net Information
This region provides information about the net that the pad belongs to, as well as the differential pair and/or xSignal if that net is a member. Class information is shown where appropriate. **Delay** and **Length** values are also provided.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Properties
**Component** – this field is shown in the PCB editor only when the selected Pad is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable **Component** link to open the [Component mode of the Properties panel](/documentation/altium-designer/pcb/placing-components#component_properties) for the parent component.
**Designator** – this field displays the current pad designator. If the pad is part of a component, the designator is usually set to the corresponding component pin number. Free pads can include a designator or the field can be left empty. If the designator begins or ends with a number, the number will auto-increment when placing a series of pads sequentially. Edit the value in this field to change the pad designator.
**Layer** – select the layer to which the pad is assigned. Select **Multi-Layer** to define a thru-hole pad.
**Net** – use to choose a net for the pad. All nets for the active board design will be listed in the drop-down list. Select **No Net** to specify that the pad is not connected to any net. The **Net** property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the **Assign Net** icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space – the net of that object will be assigned to the selected pad(s).
**Electrical Type** – this field displays the current electrical status of the pad. This status is only relevant for component pads and sets the transmission line characteristics for these pads. Pads can be designated as a **Load** , **Source** or **Terminator** . The **Source** and **Terminator** settings are used when a net requires one of the Daisy chain routing topologies. Click the field to change the electrical type from the drop-down list.
**Propagation Delay** – this field lists the propagation delay, which is the amount of time it takes for the head of the signal to travel from the sender to the receiver.
**Pin Package Length** – the Pin Package Length is automatically included in the **Signal Length** calculations that are displayed in the *PCB* panel. Set the *PCB* panel to **Nets** mode to examine (or edit) the value of the **Pin/Pkg Length** for the pins in the chosen net.
**Jumper** – this field provides a jumper connection identification number (range of 1 – 1000) to the pad when you are using a jumper connection on the PCB. A jumper connection uses a wire to physically connect pads on a PCB, and does not use tracks or electrical objects on the board. The **Jumper** value tells the software which pads to treat as 'connected'. A jumper connection can only be created among the pads within a component footprint. The pads used must use the same **Jumper** value and must also share the same net. A jumper connection is shown as a curved connection line in the PCB Editor. Use the scroll arrows or directly enter the desired jumper connection identification number.
**Template** – displays the current template for the pad. Use the drop-down to select another template. If there is an associated **Library** , that library will be displayed. Click the ![](../../../reference-pics/LinkedButton_AD19.webp) button to unlink a template from an associated Pad/Via Template library. Note that the pad template list is built when the PCB file is first opened, and any pads placed during the current edit session are then added to that list. If all placed instances of a template pad are deleted from the board, that pad will remain in the template list until the PCB file is saved, closed, and reopened.
(X/Y) The [![](../../../reference-pics/Btn_PadLocked_AD22.webp)](../../../reference-pics/Btn_PadLocked_AD22.webp) icon to the right of this region must be displayed as [![](../../../reference-pics/Btn_PadUnlocked_AD22.webp)](../../../reference-pics/Btn_PadUnlocked_AD22.webp) (unlocked) in order to access the **X** and **Y** fields. Toggle the lock/unlock icon to change its lock status. When locked, no edits can be made to the location
 
 
*
*
X
*
*
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
–
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
p
a
d
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
,
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
 
*
*
Y
*
*
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
–
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
p
a
d
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
,
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
**Rotation** – the pad's angle of rotation (in degrees), measured counterclockwise from zero (the *3 o'clock* horizontal). this field to change the rotation of the pad. Minimum angular resolution is 0.001°.
## Pad Stack
**Simple** / **Top-Middle-Bottom** / **Full Stack** – choose the desired pad stack mode for a thru-hole pad (i.e. when **Multi-Layer** is selected as the pad's **Layer** ). For other layers, the options of the **Simple** mode are applicable.
 
 
*
*
S
i
m
p
l
e
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
c
h
o
o
s
e
 
a
 
s
i
m
p
l
e
 
l
a
y
e
r
e
d
 
p
a
d
.
 
Y
o
u
 
c
a
n
 
d
e
f
i
n
e
 
t
h
e
 
p
a
d
 
s
h
a
p
e
 
a
t
t
r
i
b
u
t
e
s
 
t
h
a
t
 
a
r
e
 
c
o
m
m
o
n
 
f
o
r
 
a
l
l
 
s
i
g
n
a
l
 
c
o
p
p
e
r
 
l
a
y
e
r
s
 
o
f
 
t
h
i
s
 
p
a
d
.
 
 
*
*
T
o
p
-
M
i
d
d
l
e
-
B
o
t
t
o
m
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
c
h
o
o
s
e
 
a
 
T
o
p
-
M
i
d
d
l
e
-
B
o
t
t
o
m
 
l
a
y
e
r
e
d
 
p
a
d
.
 
Y
o
u
 
c
a
n
 
d
e
f
i
n
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
s
 
a
n
d
 
s
h
a
p
e
 
a
t
t
r
i
b
u
t
e
s
 
f
o
r
 
t
h
e
 
t
o
p
,
 
m
i
d
d
l
e
 
a
n
d
 
b
o
t
t
o
m
 
s
i
g
n
a
l
 
c
o
p
p
e
r
 
l
a
y
e
r
s
 
f
o
r
 
t
h
i
s
 
p
a
d
.
 
 
*
*
F
u
l
l
 
S
t
a
c
k
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
c
h
o
o
s
e
 
a
 
F
u
l
l
 
S
t
a
c
k
 
l
a
y
e
r
e
d
 
p
a
d
.
 
Y
o
u
 
c
a
n
 
d
e
f
i
n
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
s
 
a
n
d
 
s
h
a
p
e
 
a
t
t
r
i
b
u
t
e
s
 
f
o
r
 
a
l
l
 
s
i
g
n
a
l
 
c
o
p
p
e
r
 
l
a
y
e
r
s
 
o
f
 
t
h
i
s
 
p
a
d
.
**Copper** – expand the collapsible region(s) or use the grid to define the pad attributes on signal copper layers. The set of available copper layers depends on the layer on which the pad is placed and selected pad stack mode. ![](../../../reference-pics/PadStack_Copper_24_1.webp)
 
 
S
h
a
p
e
 
–
 
s
e
l
e
c
t
 
t
h
e
 
p
a
d
 
s
h
a
p
e
.
 
S
t
a
n
d
a
r
d
 
p
a
d
 
s
h
a
p
e
s
 
(
 
R
o
u
n
d
 
,
 
R
e
c
t
a
n
g
u
l
a
r
 
,
 
O
c
t
a
g
o
n
a
l
 
,
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
 
,
 
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
 
,
 
a
n
d
 
D
o
n
u
t
 
)
 
c
a
n
 
b
e
 
m
a
n
i
p
u
l
a
t
e
d
 
b
y
 
c
h
a
n
g
i
n
g
 
t
h
e
 
X
 
a
n
d
 
Y
 
s
e
t
t
i
n
g
s
 
t
o
 
p
r
o
d
u
c
e
 
a
s
y
m
m
e
t
r
i
c
a
l
 
p
a
d
 
s
h
a
p
e
s
.
 
S
e
l
e
c
t
 
C
u
s
t
o
m
 
S
h
a
p
e
 
t
o
 
d
e
f
i
n
e
 
a
 
p
a
d
 
o
f
 
a
 
n
o
n
-
s
t
a
n
d
a
r
d
 
s
h
a
p
e
 
(
 
l
e
a
r
n
 
m
o
r
e
 
)
.
 
T
h
e
 
a
b
i
l
i
t
y
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
p
a
d
 
o
n
 
t
h
e
 
c
o
p
p
e
r
 
l
a
y
e
r
 
a
s
 
a
 
d
o
n
u
t
 
i
s
 
a
v
a
i
l
a
b
l
e
 
w
h
e
n
 
t
h
e
 
`
P
C
B
.
P
a
d
.
C
u
s
t
o
m
S
h
a
p
e
.
D
o
n
u
t
`
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
 
i
n
 
t
h
e
 
[
A
d
v
a
n
c
e
d
 
S
e
t
t
i
n
g
s
 
d
i
a
l
o
g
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
r
e
f
e
r
e
n
c
e
s
/
s
y
s
t
e
m
#
A
d
v
a
n
c
e
d
_
S
e
t
t
i
n
g
s
_
D
l
g
)
 
.
 
 
*
*
E
d
i
t
 
S
h
a
p
e
*
*
 
–
 
c
l
i
c
k
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
e
d
i
t
 
t
h
e
 
c
u
s
t
o
m
 
s
h
a
p
e
 
p
a
d
'
s
 
r
e
g
i
o
n
 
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
.
 
T
h
i
s
 
b
u
t
t
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
C
u
s
t
o
m
 
S
h
a
p
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
(
X
/
Y
)
*
*
 
–
 
d
e
f
i
n
e
 
t
h
e
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
a
n
d
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
i
n
d
e
p
e
n
d
e
n
t
l
y
 
t
o
 
d
e
f
i
n
e
 
a
s
y
m
m
e
t
r
i
c
 
p
a
d
 
s
h
a
p
e
s
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
C
o
r
n
e
r
 
R
a
d
i
u
s
*
*
 
–
 
e
n
t
e
r
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
p
a
d
 
c
o
r
n
e
r
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
.
 
T
h
e
 
v
a
l
u
e
 
m
u
s
t
 
b
e
 
l
e
s
s
 
t
h
a
n
 
o
r
 
e
q
u
a
l
 
t
o
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
.
 
T
h
e
 
c
a
l
c
u
l
a
t
e
d
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
 
(
a
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
)
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
o
l
l
o
w
e
d
 
b
y
 
t
h
e
 
`
%
`
 
s
y
m
b
o
l
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
 
a
s
 
t
h
e
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
,
 
w
h
e
r
e
 
`
1
0
0
%
`
 
c
o
m
p
l
e
t
e
l
y
 
r
o
u
n
d
s
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
(
t
h
e
 
c
a
l
c
u
l
a
t
e
d
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
 
i
n
 
t
h
i
s
 
c
a
s
e
)
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
c
o
p
p
e
r
 
l
a
y
e
r
.
 
 
*
*
U
p
p
e
r
 
L
e
f
t
*
*
 
,
 
*
*
U
p
p
e
r
 
R
i
g
h
t
*
*
 
,
 
*
*
L
o
w
e
r
 
L
e
f
t
*
*
 
,
 
*
*
L
o
w
e
r
 
R
i
g
h
t
*
*
 
–
 
e
n
a
b
l
e
 
p
a
d
 
s
h
a
p
e
 
c
o
r
n
e
r
s
 
t
o
 
b
e
 
r
o
u
n
d
e
d
/
c
h
a
m
f
e
r
e
d
.
 
T
h
e
s
e
 
o
p
t
i
o
n
s
 
a
r
e
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
c
o
p
p
e
r
 
l
a
y
e
r
.
 
 
*
*
O
u
t
e
r
 
D
i
a
m
e
t
e
r
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
o
u
t
e
r
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
c
o
p
p
e
r
 
l
a
y
e
r
.
 
 
*
*
W
i
d
t
h
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
w
i
d
t
h
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
c
o
p
p
e
r
 
l
a
y
e
r
.
 
 
*
*
T
h
e
r
m
a
l
 
R
e
l
i
e
f
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
c
u
s
t
o
m
i
z
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
f
o
r
 
t
h
e
 
p
a
d
,
 
o
v
e
r
r
i
d
i
n
g
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
r
u
l
e
.
 
O
n
c
e
 
c
h
e
c
k
e
d
,
 
c
l
i
c
k
 
t
h
e
 
l
i
n
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
*
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
c
h
a
n
g
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
o
p
t
i
o
n
s
 
a
s
 
r
e
q
u
i
r
e
d
.
 
C
l
i
c
k
 
t
h
e
 
*
*
E
d
i
t
 
P
o
i
n
t
s
*
*
 
b
u
t
t
o
n
 
t
o
 
m
a
n
u
a
l
l
y
 
d
e
f
i
n
e
 
c
o
n
n
e
c
t
i
o
n
 
p
o
i
n
t
s
 
o
f
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
s
p
i
k
e
s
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
D
e
f
i
n
i
n
g
 
C
u
s
t
o
m
 
T
h
e
r
m
a
l
 
R
e
l
i
e
f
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
c
u
s
t
o
m
-
p
a
d
-
s
t
a
c
k
#
d
e
f
i
n
i
n
g
_
c
u
s
t
o
m
_
t
h
e
r
m
a
l
_
r
e
l
i
e
f
s
)
 
.
 
 
*
*
C
e
n
t
e
r
 
O
f
f
s
e
t
 
(
X
/
Y
)
*
*
 
(
f
o
r
 
a
n
 
S
M
D
 
p
a
d
 
o
n
l
y
,
 
i
.
e
.
 
w
h
e
n
 
a
 
l
a
y
e
r
 
o
t
h
e
r
 
t
h
a
n
 
*
*
M
u
l
t
i
-
L
a
y
e
r
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
t
h
e
 
p
a
d
'
s
 
*
*
L
a
y
e
r
*
*
 
)
 
–
 
e
n
t
e
r
 
a
 
v
a
l
u
e
 
t
o
 
o
f
f
s
e
t
 
t
h
e
 
p
a
d
 
l
a
n
d
i
n
g
 
a
r
e
a
 
f
r
o
m
 
i
t
s
 
c
e
n
t
e
r
.
**Hole** – expand the collapsible or use the grid to define the pad hole attributes. Hole options are available for a thru-hole pad only (i.e. when **Multi-Layer** is selected as the pad's **Layer** ). ![](../../../reference-pics/PadStack_Hole_24_1.webp)
 
 
S
h
a
p
e
 
–
 
c
h
o
o
s
e
 
t
h
e
 
d
e
s
i
r
e
d
 
h
o
l
e
 
s
h
a
p
e
.
 
 
 
 
R
o
u
n
d
 
–
 
s
p
e
c
i
f
i
e
s
 
a
 
r
o
u
n
d
 
h
o
l
e
 
s
h
a
p
e
 
f
o
r
 
t
h
e
 
h
o
l
e
 
s
i
z
e
 
o
f
 
a
 
p
a
d
.
 
S
e
p
a
r
a
t
e
 
d
r
i
l
l
 
f
i
l
e
s
 
(
N
C
 
D
r
i
l
l
 
E
x
c
e
l
l
o
n
 
f
o
r
m
a
t
 
2
)
 
a
r
e
 
g
e
n
e
r
a
t
e
d
 
f
o
r
 
e
a
c
h
 
h
o
l
e
 
k
i
n
d
,
 
a
s
 
w
e
l
l
 
a
s
 
f
o
r
 
p
l
a
t
e
d
 
a
n
d
 
n
o
n
-
p
l
a
t
e
d
 
h
o
l
e
s
.
 
T
h
e
r
e
 
a
r
e
 
u
p
 
t
o
 
s
i
x
 
d
i
f
f
e
r
e
n
t
 
d
r
i
l
l
 
f
i
l
e
s
 
f
o
r
 
t
h
e
s
e
 
t
y
p
e
s
.
 
 
 
 
R
e
c
t
a
n
g
u
l
a
r
 
–
 
s
p
e
c
i
f
i
e
s
 
a
 
r
e
c
t
a
n
g
l
e
 
(
p
u
n
c
h
e
d
)
 
h
o
l
e
 
f
o
r
 
t
h
i
s
 
p
a
d
.
 
R
e
c
t
a
n
g
l
e
 
h
o
l
e
s
 
c
a
n
 
b
e
 
p
l
a
t
e
d
 
o
r
 
u
n
p
l
a
t
e
d
.
 
S
e
p
a
r
a
t
e
 
d
r
i
l
l
 
f
i
l
e
 
(
N
C
 
D
r
i
l
l
 
E
x
c
e
l
l
o
n
 
f
o
r
m
a
t
 
2
)
 
a
r
e
 
g
e
n
e
r
a
t
e
d
 
f
o
r
 
e
a
c
h
 
h
o
l
e
 
k
i
n
d
,
 
a
s
 
w
e
l
l
 
a
s
 
f
o
r
 
p
l
a
t
e
d
 
a
n
d
 
n
o
n
-
p
l
a
t
e
d
 
h
o
l
e
s
.
 
T
h
e
r
e
 
a
r
e
 
u
p
 
t
o
 
s
i
x
 
d
i
f
f
e
r
e
n
t
 
d
r
i
l
l
 
f
i
l
e
s
 
f
o
r
 
t
h
e
s
e
 
t
y
p
e
s
.
 
 
 
 
S
l
o
t
 
–
 
s
p
e
c
i
f
i
e
s
 
a
 
r
o
u
n
d
-
e
n
d
e
d
,
 
s
l
o
t
t
e
d
 
h
o
l
e
 
f
o
r
 
t
h
i
s
 
p
a
d
.
 
S
l
o
t
t
e
d
 
h
o
l
e
s
 
c
a
n
 
b
e
 
p
l
a
t
e
d
 
o
r
 
u
n
p
l
a
t
e
d
.
 
S
e
p
a
r
a
t
e
 
d
r
i
l
l
 
f
i
l
e
 
(
N
C
 
D
r
i
l
l
 
E
x
c
e
l
l
o
n
 
f
o
r
m
a
t
 
2
)
 
a
r
e
 
g
e
n
e
r
a
t
e
d
 
f
o
r
 
e
a
c
h
 
h
o
l
e
 
k
i
n
d
,
 
a
s
 
w
e
l
l
 
a
s
 
f
o
r
 
p
l
a
t
e
d
 
a
n
d
 
n
o
n
-
p
l
a
t
e
d
 
h
o
l
e
s
.
 
T
h
e
r
e
 
a
r
e
 
u
p
 
t
o
 
s
i
x
 
d
i
f
f
e
r
e
n
t
 
d
r
i
l
l
 
f
i
l
e
s
 
f
o
r
 
t
h
e
s
e
 
t
y
p
e
s
.
 
 
S
i
z
e
 
–
 
t
h
i
s
 
f
i
e
l
d
 
d
i
s
p
l
a
y
s
 
t
h
e
 
c
u
r
r
e
n
t
 
h
o
l
e
 
s
i
z
e
 
f
o
r
 
t
h
e
 
p
a
d
.
 
T
h
e
 
v
a
l
u
e
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
d
i
a
m
e
t
e
r
 
o
f
 
a
 
R
o
u
n
d
 
h
o
l
e
 
(
o
r
 
w
i
d
t
h
 
o
f
 
a
 
R
e
c
t
a
n
g
u
l
a
r
 
o
r
 
S
l
o
t
)
 
i
n
 
m
i
l
s
 
o
r
 
m
m
 
t
o
 
b
e
 
f
o
r
m
e
d
 
i
n
 
t
h
e
 
p
a
d
 
d
u
r
i
n
g
 
f
a
b
r
i
c
a
t
i
o
n
.
 
F
o
r
 
S
M
D
 
p
a
d
s
 
o
r
 
e
d
g
e
 
c
o
n
n
e
c
t
o
r
s
,
 
t
h
i
s
 
s
h
o
u
l
d
 
b
e
 
s
e
t
 
t
o
 
z
e
r
o
.
 
T
h
e
 
h
o
l
e
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
f
r
o
m
 
0
 
t
o
 
1
0
0
0
m
i
l
 
a
n
d
 
c
a
n
 
b
e
 
s
e
t
 
l
a
r
g
e
r
 
t
h
a
n
 
t
h
e
 
p
a
d
 
t
o
 
d
e
f
i
n
e
 
(
c
o
p
p
e
r
-
f
r
e
e
)
 
m
e
c
h
a
n
i
c
a
l
 
h
o
l
e
s
,
 
b
u
t
 
c
a
n
n
o
t
 
b
e
 
g
r
e
a
t
e
r
 
t
h
a
n
 
t
h
e
 
L
e
n
g
t
h
 
o
f
 
a
 
R
e
c
t
a
n
g
u
l
a
r
 
o
r
 
S
l
o
t
 
h
o
l
e
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
i
s
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
a
d
 
h
o
l
e
 
s
i
z
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
 
*
*
T
o
l
e
r
a
n
c
e
*
*
 
–
 
s
e
t
t
i
n
g
 
h
o
l
e
 
t
o
l
e
r
a
n
c
e
 
a
t
t
r
i
b
u
t
e
s
 
c
a
n
 
h
e
l
p
 
d
e
t
e
r
m
i
n
e
 
t
h
e
 
f
i
t
s
 
a
n
d
 
l
i
m
i
t
s
 
o
f
 
y
o
u
r
 
b
o
a
r
d
.
 
S
p
e
c
i
f
y
 
t
h
e
 
m
i
n
i
m
u
m
 
(
 
*
*
-
*
*
 
)
 
a
n
d
 
m
a
x
i
m
u
m
 
(
 
*
*
+
*
*
 
)
 
t
o
l
e
r
a
n
c
e
s
 
f
o
r
 
t
h
e
 
h
o
l
e
.
 
C
o
m
p
o
n
e
n
t
 
d
a
t
a
s
h
e
e
t
s
 
l
i
s
t
 
a
 
t
o
l
e
r
a
n
c
e
 
w
i
t
h
 
p
l
u
s
/
m
i
n
u
s
 
t
o
 
a
c
c
o
m
m
o
d
a
t
e
 
v
a
r
i
a
t
i
o
n
s
 
i
n
 
a
g
i
n
g
,
 
w
e
a
r
,
 
t
e
m
p
e
r
a
t
u
r
e
,
 
p
l
a
t
i
n
g
,
 
m
a
t
e
r
i
a
l
,
 
m
a
c
h
i
n
i
n
g
,
 
a
n
d
 
s
o
 
f
o
r
t
h
.
 
A
s
 
h
o
l
e
s
 
a
r
e
 
d
r
i
l
l
e
d
,
 
d
r
i
l
l
 
b
i
t
s
 
w
e
a
r
 
a
n
d
 
g
e
t
 
s
m
a
l
l
e
r
,
 
o
r
 
t
h
e
 
d
r
i
l
l
 
m
a
y
 
v
i
b
r
a
t
e
 
o
r
 
w
i
g
g
l
e
 
s
l
i
g
h
t
l
y
 
i
n
 
a
 
h
o
l
e
,
 
c
a
u
s
i
n
g
 
a
 
s
l
i
g
h
t
l
y
 
l
a
r
g
e
r
 
h
o
l
e
.
 
M
o
u
n
t
i
n
g
 
h
o
l
e
s
 
a
r
e
 
t
h
e
n
 
p
l
a
t
e
d
,
 
a
n
d
 
t
h
e
 
p
l
a
t
i
n
g
 
m
a
y
 
b
e
 
t
h
i
c
k
e
r
 
o
r
 
t
h
i
n
n
e
r
 
f
o
r
 
e
a
c
h
 
b
a
t
c
h
 
o
r
 
p
o
s
i
t
i
o
n
 
o
n
 
t
h
e
 
b
o
a
r
d
.
 
Y
o
u
 
a
l
s
o
 
h
a
v
e
 
t
o
 
a
c
c
o
u
n
t
 
f
o
r
 
t
h
e
r
m
a
l
 
e
x
p
a
n
s
i
o
n
 
o
r
 
s
h
r
i
n
k
a
g
e
 
o
f
 
t
h
e
 
P
C
B
 
s
u
b
s
t
r
a
t
e
 
a
s
 
i
t
 
i
s
 
b
e
i
n
g
 
p
r
o
c
e
s
s
e
d
.
 
T
h
e
r
e
f
o
r
e
,
 
h
o
l
e
 
t
o
l
e
r
a
n
c
e
 
i
s
 
c
r
i
t
i
c
a
l
 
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
 
p
r
o
c
e
s
s
 
t
o
 
a
c
c
o
m
m
o
d
a
t
e
 
a
l
l
 
t
o
l
e
r
a
n
c
e
,
 
d
r
i
l
l
 
w
e
a
r
 
o
r
 
w
o
b
b
l
e
,
 
a
n
d
 
p
l
a
t
i
n
g
 
v
a
r
i
a
t
i
o
n
s
.
 
 
*
*
L
e
n
g
t
h
*
*
 
–
 
d
i
s
p
l
a
y
s
 
t
h
e
 
l
e
n
g
t
h
 
o
f
 
t
h
e
 
h
o
l
e
 
i
n
 
t
h
e
 
p
a
d
 
w
h
e
n
 
t
h
e
 
h
o
l
e
 
*
*
S
h
a
p
e
*
*
 
i
s
 
s
e
t
 
t
o
 
*
*
R
e
c
t
a
n
g
u
l
a
r
*
*
 
o
r
 
*
*
S
l
o
t
*
*
 
.
 
T
h
e
 
v
a
l
u
e
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
l
e
n
g
t
h
 
i
n
 
m
m
 
o
r
 
m
i
l
,
 
t
o
 
b
e
 
N
C
-
r
o
u
t
e
d
 
i
n
 
t
h
e
 
p
a
d
 
d
u
r
i
n
g
 
f
a
b
r
i
c
a
t
i
o
n
.
 
T
h
e
 
h
o
l
e
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
f
r
o
m
 
0
 
t
o
 
1
0
0
0
m
i
l
 
a
n
d
 
c
a
n
 
b
e
 
s
e
t
 
l
a
r
g
e
r
 
t
h
a
n
 
t
h
e
 
p
a
d
 
t
o
 
d
e
f
i
n
e
 
(
c
o
p
p
e
r
-
f
r
e
e
)
 
m
e
c
h
a
n
i
c
a
l
 
h
o
l
e
s
,
 
b
u
t
 
c
a
n
n
o
t
 
b
e
 
s
m
a
l
l
e
r
 
t
h
a
n
 
t
h
e
 
*
*
S
i
z
e
*
*
 
o
f
 
a
 
*
*
R
e
c
t
a
n
g
u
l
a
r
*
*
 
o
r
 
*
*
S
l
o
t
*
*
 
h
o
l
e
 
(
u
s
e
 
t
h
e
 
R
o
t
a
t
i
o
n
 
s
e
t
t
i
n
g
 
t
o
 
a
c
h
i
e
v
e
 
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
 
X
-
Y
 
f
o
r
m
a
t
)
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
i
s
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
l
e
n
g
t
h
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
n
o
t
 
a
v
a
i
l
a
b
l
e
 
i
f
 
t
h
e
 
h
o
l
e
 
*
*
S
h
a
p
e
*
*
 
i
s
 
s
e
t
 
t
o
 
*
*
R
o
u
n
d
*
*
 
.
 
N
o
m
i
n
a
l
 
o
u
t
p
u
t
 
s
u
p
p
o
r
t
 
i
s
 
a
l
s
o
 
p
r
o
v
i
d
e
d
 
f
o
r
 
o
t
h
e
r
 
m
a
n
u
f
a
c
t
u
r
i
n
g
 
o
u
t
p
u
t
s
 
s
u
c
h
 
a
s
 
O
D
B
+
+
,
 
G
e
r
b
e
r
,
 
a
n
d
 
P
D
F
 
p
r
i
n
t
o
u
t
s
.
 
T
h
e
s
e
,
 
p
l
u
s
 
t
h
e
 
n
e
w
e
r
,
 
a
d
v
a
n
c
e
d
 
f
a
b
r
i
c
a
t
i
o
n
 
s
t
a
n
d
a
r
d
s
 
a
v
a
i
l
a
b
l
e
 
i
n
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
,
 
s
u
c
h
 
a
s
 
G
e
r
b
e
r
 
X
2
 
a
n
d
 
I
P
C
-
2
5
8
1
 
f
o
r
m
a
t
s
,
 
c
u
r
r
e
n
t
l
y
 
e
x
p
r
e
s
s
 
r
e
c
t
a
n
g
u
l
a
r
 
h
o
l
e
s
 
a
s
 
s
l
o
t
s
.
 
C
o
n
t
a
c
t
 
y
o
u
r
 
b
o
a
r
d
 
f
a
b
r
i
c
a
t
i
o
n
 
h
o
u
s
e
 
t
o
 
a
s
c
e
r
t
a
i
n
 
i
t
s
 
c
a
p
a
b
i
l
i
t
y
 
t
o
 
p
r
o
d
u
c
e
 
r
e
c
t
a
n
g
u
l
a
r
 
(
o
r
 
s
q
u
a
r
e
)
 
h
o
l
e
s
,
 
a
n
d
 
t
o
 
d
e
t
e
r
m
i
n
e
 
s
u
i
t
a
b
l
e
 
f
a
b
r
i
c
a
t
i
o
n
 
o
u
t
p
u
t
 
f
o
r
m
a
t
s
 
a
n
d
 
a
 
m
e
t
h
o
d
 
o
f
 
n
o
t
i
f
y
i
n
g
 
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
 
r
e
c
t
a
n
g
u
l
a
r
/
s
q
u
a
r
e
 
h
o
l
e
s
 
i
n
 
y
o
u
r
 
d
e
s
i
g
n
.
 
 
R
o
t
a
t
i
o
n
 
–
 
d
i
s
p
l
a
y
s
 
t
h
e
 
c
u
r
r
e
n
t
 
h
o
l
e
'
s
 
c
o
u
n
t
e
r
c
l
o
c
k
w
i
s
e
 
r
o
t
a
t
i
o
n
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
p
a
d
 
i
n
 
d
e
g
r
e
e
s
.
 
E
d
i
t
 
t
h
i
s
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
r
o
t
a
t
i
o
n
.
 
M
i
n
i
m
u
m
 
a
n
g
u
l
a
r
 
r
e
s
o
l
u
t
i
o
n
 
i
s
 
0
.
0
0
1
°
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
R
e
c
t
a
n
g
u
l
a
r
 
o
r
 
S
l
o
t
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
t
h
e
 
h
o
l
e
'
s
 
S
h
a
p
e
 
.
 
 
C
o
p
p
e
r
 
O
f
f
s
e
t
 
(
X
/
Y
)
 
–
 
e
n
t
e
r
 
a
 
v
a
l
u
e
 
t
o
 
o
f
f
s
e
t
 
t
h
e
 
p
a
d
 
l
a
n
d
i
n
g
 
a
r
e
a
 
f
r
o
m
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
 
h
o
l
e
.
 
 
P
l
a
t
e
d
 
–
 
t
h
i
s
 
o
p
t
i
o
n
 
d
e
t
e
r
m
i
n
e
s
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
t
h
e
 
p
a
d
 
h
a
s
 
a
 
p
l
a
t
e
d
 
h
o
l
e
.
 
A
 
c
h
e
c
k
m
a
r
k
 
i
n
 
t
h
i
s
 
f
i
e
l
d
 
s
e
t
s
 
t
h
e
 
p
a
d
 
a
s
 
a
 
p
l
a
t
e
d
 
h
o
l
e
 
p
a
d
.
 
I
f
 
b
o
t
h
 
p
l
a
t
e
d
 
a
n
d
 
n
o
n
-
p
l
a
t
e
d
 
p
a
d
s
 
e
x
i
s
t
 
i
n
 
a
 
d
e
s
i
g
n
,
 
t
h
e
 
n
o
n
-
p
l
a
t
e
d
 
h
o
l
e
s
 
w
i
l
l
 
b
e
 
s
e
t
 
t
o
 
u
s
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
 
t
o
o
l
s
 
f
r
o
m
 
t
h
e
 
p
l
a
t
e
d
 
h
o
l
e
s
 
i
n
 
t
h
e
 
N
C
 
d
r
i
l
l
 
f
i
l
e
s
.
**Paste** – expand the collapsible region(s) or use the grid to define the pad attributes on paste mask layers. The set of available paste mask layers depends on the layer on which the pad is placed. ![](../../../reference-pics/PadStack_Paste_24_1.webp)
 
 
*
*
S
h
a
p
e
*
*
 
–
 
s
e
l
e
c
t
 
t
h
e
 
s
h
a
p
e
 
o
n
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
.
 
 
 
 
*
*
R
u
l
e
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
h
a
v
e
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
f
o
r
 
t
h
e
 
p
a
d
 
f
o
l
l
o
w
 
t
h
e
 
d
e
f
i
n
e
d
 
v
a
l
u
e
 
i
n
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
[
P
a
s
t
e
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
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
s
i
g
n
-
r
u
l
e
-
t
y
p
e
s
/
m
a
s
k
#
p
a
s
t
e
_
m
a
s
k
_
e
x
p
a
n
s
i
o
n
)
 
.
 
 
 
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
p
a
d
.
 
 
 
 
R
o
u
n
d
,
 
R
e
c
t
a
n
g
u
l
a
r
,
 
O
c
t
a
g
o
n
a
l
,
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
,
 
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
 
,
 
a
n
d
 
D
o
n
u
t
 
–
 
s
e
l
e
c
t
 
t
o
 
d
e
f
i
n
e
 
a
 
s
t
a
n
d
a
r
d
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
s
e
 
s
h
a
p
e
s
 
c
a
n
 
b
e
 
m
a
n
i
p
u
l
a
t
e
d
 
b
y
 
c
h
a
n
g
i
n
g
 
t
h
e
 
X
 
a
n
d
 
Y
 
s
e
t
t
i
n
g
s
 
t
o
 
p
r
o
d
u
c
e
 
a
s
y
m
m
e
t
r
i
c
a
l
 
s
h
a
p
e
s
.
 
T
h
e
 
a
b
i
l
i
t
y
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
p
a
d
 
o
n
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
 
a
s
 
a
 
d
o
n
u
t
 
i
s
 
a
v
a
i
l
a
b
l
e
 
w
h
e
n
 
t
h
e
 
`
P
C
B
.
P
a
d
.
C
u
s
t
o
m
S
h
a
p
e
.
D
o
n
u
t
`
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
 
i
n
 
t
h
e
 
[
A
d
v
a
n
c
e
d
 
S
e
t
t
i
n
g
s
 
d
i
a
l
o
g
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
r
e
f
e
r
e
n
c
e
s
/
s
y
s
t
e
m
#
A
d
v
a
n
c
e
d
_
S
e
t
t
i
n
g
s
_
D
l
g
)
 
.
 
 
 
 
 
 
F
o
r
 
a
 
D
o
n
u
t
 
s
h
a
p
e
,
 
D
 
d
e
n
o
t
e
s
 
t
h
e
 
o
u
t
e
r
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
d
o
n
u
t
,
 
a
n
d
 
W
 
d
e
n
o
t
e
s
 
t
h
e
 
w
i
d
t
h
.
 
 
 
 
*
*
C
u
s
t
o
m
 
S
h
a
p
e
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
d
e
f
i
n
e
 
a
 
n
o
n
-
s
t
a
n
d
a
r
d
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
.
 
 
*
*
E
d
i
t
*
*
 
–
 
c
l
i
c
k
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
e
d
i
t
 
t
h
e
 
c
u
s
t
o
m
 
s
h
a
p
e
 
o
n
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
 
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
.
 
T
h
i
s
 
b
u
t
t
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
C
u
s
t
o
m
 
S
h
a
p
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
P
a
s
t
e
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
d
e
s
i
r
e
d
 
p
a
s
t
e
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
d
e
f
i
n
e
d
 
a
s
 
e
i
t
h
e
r
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
(
m
i
l
/
m
m
)
 
o
r
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
t
h
e
 
p
a
d
 
a
r
e
a
.
 
W
h
e
n
 
e
n
t
e
r
i
n
g
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
,
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
a
n
d
 
u
s
e
 
o
f
 
p
a
s
t
e
 
m
a
s
k
 
i
s
 
*
*
E
n
a
b
l
e
d
*
*
 
.
 
 
*
*
(
X
/
Y
)
*
*
 
–
 
d
e
f
i
n
e
 
t
h
e
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
a
n
d
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
i
n
d
e
p
e
n
d
e
n
t
l
y
 
t
o
 
d
e
f
i
n
e
 
a
s
y
m
m
e
t
r
i
c
 
s
h
a
p
e
s
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
*
*
 
,
 
*
*
R
e
c
t
a
n
g
u
l
a
r
*
*
 
,
 
*
*
O
c
t
a
g
o
n
a
l
*
*
 
,
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
,
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
C
o
r
n
e
r
 
R
a
d
i
u
s
*
*
 
–
 
e
n
t
e
r
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
c
o
r
n
e
r
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
 
o
f
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
v
a
l
u
e
 
m
u
s
t
 
b
e
 
l
e
s
s
 
t
h
a
n
 
o
r
 
e
q
u
a
l
 
t
o
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
c
a
l
c
u
l
a
t
e
d
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
 
(
a
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
)
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
o
l
l
o
w
e
d
 
b
y
 
t
h
e
 
`
%
`
 
s
y
m
b
o
l
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
 
a
s
 
t
h
e
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
,
 
w
h
e
r
e
 
`
1
0
0
%
`
 
c
o
m
p
l
e
t
e
l
y
 
r
o
u
n
d
s
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
(
t
h
e
 
c
a
l
c
u
l
a
t
e
d
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
 
i
n
 
t
h
i
s
 
c
a
s
e
)
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
U
p
p
e
r
 
L
e
f
t
*
*
 
,
 
*
*
U
p
p
e
r
 
R
i
g
h
t
*
*
 
,
 
*
*
L
o
w
e
r
 
L
e
f
t
*
*
 
,
 
*
*
L
o
w
e
r
 
R
i
g
h
t
*
*
 
–
 
e
n
a
b
l
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
 
c
o
r
n
e
r
s
 
t
o
 
b
e
 
r
o
u
n
d
e
d
/
c
h
a
m
f
e
r
e
d
.
 
T
h
e
s
e
 
o
p
t
i
o
n
s
 
a
r
e
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
O
f
f
s
e
t
 
(
X
/
Y
)
*
*
 
–
 
e
n
t
e
r
 
a
 
v
a
l
u
e
 
t
o
 
o
f
f
s
e
t
 
t
h
e
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
 
f
r
o
m
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
.
 
 
*
*
O
u
t
e
r
 
D
i
a
m
e
t
e
r
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
o
u
t
e
r
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
W
i
d
t
h
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
w
i
d
t
h
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
p
a
s
t
e
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
E
n
a
b
l
e
d
*
*
 
–
 
u
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
t
o
 
e
n
a
b
l
e
/
d
i
s
a
b
l
e
 
u
s
e
 
o
f
 
a
 
p
a
s
t
e
 
m
a
s
k
 
s
h
a
p
e
 
f
o
r
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
a
n
 
o
p
t
i
o
n
 
o
t
h
e
r
 
t
h
a
n
 
*
*
R
u
l
e
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
**Solder** – expand the collapsible region(s) or use the grid to define the pad attributes on solder mask layers. The set of available solder mask layers depends on the layer on which the pad is placed. ![](../../../reference-pics/PadStack_Solder_24_1.webp)
 
 
*
*
S
h
a
p
e
*
*
 
–
 
s
e
l
e
c
t
 
t
h
e
 
s
h
a
p
e
 
o
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
.
 
 
 
 
*
*
R
u
l
e
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
h
a
v
e
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
f
o
r
 
t
h
e
 
p
a
d
 
f
o
l
l
o
w
 
t
h
e
 
d
e
f
i
n
e
d
 
v
a
l
u
e
 
i
n
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
[
S
o
l
d
e
r
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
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
s
i
g
n
-
r
u
l
e
-
t
y
p
e
s
/
m
a
s
k
#
s
o
l
d
e
r
_
m
a
s
k
_
e
x
p
a
n
s
i
o
n
)
 
.
 
 
 
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
p
a
d
.
 
 
 
 
R
o
u
n
d
,
 
R
e
c
t
a
n
g
u
l
a
r
,
 
O
c
t
a
g
o
n
a
l
,
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
,
 
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
 
,
 
a
n
d
 
D
o
n
u
t
 
–
 
s
e
l
e
c
t
 
t
o
 
d
e
f
i
n
e
 
a
 
s
t
a
n
d
a
r
d
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
s
e
 
s
h
a
p
e
s
 
c
a
n
 
b
e
 
m
a
n
i
p
u
l
a
t
e
d
 
b
y
 
c
h
a
n
g
i
n
g
 
t
h
e
 
X
 
a
n
d
 
Y
 
s
e
t
t
i
n
g
s
 
t
o
 
p
r
o
d
u
c
e
 
a
s
y
m
m
e
t
r
i
c
a
l
 
s
h
a
p
e
s
.
 
T
h
e
 
a
b
i
l
i
t
y
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
p
a
d
 
o
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
 
a
s
 
a
 
d
o
n
u
t
 
i
s
 
a
v
a
i
l
a
b
l
e
 
w
h
e
n
 
t
h
e
 
`
P
C
B
.
P
a
d
.
C
u
s
t
o
m
S
h
a
p
e
.
D
o
n
u
t
`
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
 
i
n
 
t
h
e
 
[
A
d
v
a
n
c
e
d
 
S
e
t
t
i
n
g
s
 
d
i
a
l
o
g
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
r
e
f
e
r
e
n
c
e
s
/
s
y
s
t
e
m
#
A
d
v
a
n
c
e
d
_
S
e
t
t
i
n
g
s
_
D
l
g
)
 
.
 
 
 
 
*
*
C
u
s
t
o
m
 
S
h
a
p
e
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
d
e
f
i
n
e
 
a
 
n
o
n
-
s
t
a
n
d
a
r
d
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
.
 
 
*
*
E
d
i
t
*
*
 
–
 
c
l
i
c
k
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
e
d
i
t
 
t
h
e
 
c
u
s
t
o
m
 
s
h
a
p
e
 
o
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
 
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
.
 
T
h
i
s
 
b
u
t
t
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
C
u
s
t
o
m
 
S
h
a
p
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
S
o
l
d
e
r
 
E
x
p
a
n
s
i
o
n
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
d
e
s
i
r
e
d
 
p
a
s
t
e
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
d
e
f
i
n
e
d
 
a
s
 
e
i
t
h
e
r
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
(
m
i
l
/
m
m
)
 
o
r
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
t
h
e
 
p
a
d
 
a
r
e
a
.
 
W
h
e
n
 
e
n
t
e
r
i
n
g
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
,
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
a
n
d
 
t
h
e
 
*
*
T
e
n
t
e
d
*
*
 
o
p
t
i
o
n
 
i
s
 
d
i
s
a
b
l
e
d
.
 
 
*
*
F
r
o
m
 
H
o
l
e
 
E
d
g
e
*
*
 
–
 
w
h
e
n
 
e
n
a
b
l
e
d
,
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
p
e
n
i
n
g
 
w
i
l
l
 
f
o
l
l
o
w
 
t
h
e
 
s
h
a
p
e
 
o
f
 
t
h
e
 
h
o
l
e
.
 
T
h
e
 
m
a
s
k
 
i
s
,
 
t
h
e
r
e
f
o
r
e
,
 
i
n
d
e
p
e
n
d
e
n
t
 
o
f
 
p
a
d
 
s
h
a
p
e
 
a
n
d
 
s
i
z
e
 
a
n
d
 
i
s
 
s
c
a
l
e
d
 
f
r
o
m
 
b
o
t
h
 
t
h
e
 
h
o
l
e
 
s
i
z
e
 
a
n
d
 
s
h
a
p
e
.
 
F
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
 
a
 
p
a
d
 
w
i
t
h
 
a
 
s
q
u
a
r
e
 
h
o
l
e
 
w
i
l
l
 
c
r
e
a
t
e
 
a
 
s
q
u
a
r
e
 
m
a
s
k
 
o
p
e
n
i
n
g
 
t
h
a
t
 
m
a
t
c
h
e
s
 
t
h
e
 
h
o
l
e
 
d
i
m
e
n
s
i
o
n
s
 
a
s
 
w
e
l
l
 
a
s
 
t
h
e
 
a
s
s
i
g
n
e
d
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
A
l
s
o
,
 
n
o
t
e
 
t
h
a
t
 
a
 
p
a
d
'
s
 
e
x
p
a
n
s
i
o
n
 
m
a
s
k
 
o
p
e
n
i
n
g
 
s
i
z
e
 
w
i
l
l
 
t
r
a
c
k
 
a
n
y
 
c
h
a
n
g
e
s
 
i
n
 
t
h
e
 
h
o
l
e
 
s
i
z
e
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
f
o
r
 
t
h
r
u
-
h
o
l
e
 
p
a
d
s
 
(
i
.
e
.
 
w
h
e
n
 
*
*
M
u
l
t
i
-
L
a
y
e
r
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
t
h
e
 
p
a
d
'
s
 
*
*
L
a
y
e
r
*
*
 
)
 
i
f
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
a
n
d
 
t
h
e
 
*
*
T
e
n
t
e
d
*
*
 
o
p
t
i
o
n
 
i
s
 
d
i
s
a
b
l
e
d
.
 
 
*
*
(
X
/
Y
)
*
*
 
–
 
d
e
f
i
n
e
 
t
h
e
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
a
n
d
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
s
i
z
e
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
i
n
d
e
p
e
n
d
e
n
t
l
y
 
t
o
 
d
e
f
i
n
e
 
a
s
y
m
m
e
t
r
i
c
 
s
h
a
p
e
s
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
*
*
U
n
i
t
s
*
*
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
P
r
o
p
e
r
t
i
e
s
*
 
p
a
n
e
l
 
i
n
 
*
*
B
o
a
r
d
*
*
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
*
*
 
,
 
*
*
R
e
c
t
a
n
g
u
l
a
r
*
*
 
,
 
*
*
O
c
t
a
g
o
n
a
l
*
*
 
,
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
,
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
C
o
r
n
e
r
 
R
a
d
i
u
s
*
*
 
–
 
e
n
t
e
r
 
a
n
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
c
o
r
n
e
r
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
v
a
l
u
e
 
m
u
s
t
 
b
e
 
l
e
s
s
 
t
h
a
n
 
o
r
 
e
q
u
a
l
 
t
o
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
.
 
T
h
e
 
c
a
l
c
u
l
a
t
e
d
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
 
(
a
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
)
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
o
l
l
o
w
e
d
 
b
y
 
t
h
e
 
`
%
`
 
s
y
m
b
o
l
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
r
a
d
i
u
s
/
c
h
a
m
f
e
r
 
a
s
 
t
h
e
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
,
 
w
h
e
r
e
 
`
1
0
0
%
`
 
c
o
m
p
l
e
t
e
l
y
 
r
o
u
n
d
s
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
(
t
h
e
 
c
a
l
c
u
l
a
t
e
d
 
a
b
s
o
l
u
t
e
 
v
a
l
u
e
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
t
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
f
i
e
l
d
 
i
n
 
t
h
i
s
 
c
a
s
e
)
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
U
p
p
e
r
 
L
e
f
t
*
*
 
,
 
*
*
U
p
p
e
r
 
R
i
g
h
t
*
*
 
,
 
*
*
L
o
w
e
r
 
L
e
f
t
*
*
 
,
 
*
*
L
o
w
e
r
 
R
i
g
h
t
*
*
 
–
 
e
n
a
b
l
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
 
c
o
r
n
e
r
s
 
t
o
 
b
e
 
r
o
u
n
d
e
d
/
c
h
a
m
f
e
r
e
d
.
 
T
h
e
s
e
 
o
p
t
i
o
n
s
 
a
r
e
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
o
r
 
*
*
C
h
a
m
f
e
r
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
O
f
f
s
e
t
 
(
X
/
Y
)
*
*
 
–
 
e
n
t
e
r
 
a
 
v
a
l
u
e
 
t
o
 
o
f
f
s
e
t
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
s
h
a
p
e
 
f
r
o
m
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
.
 
 
*
*
O
u
t
e
r
 
D
i
a
m
e
t
e
r
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
o
u
t
e
r
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
W
i
d
t
h
*
*
 
–
 
e
n
t
e
r
 
t
h
e
 
w
i
d
t
h
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
o
n
l
y
 
a
v
a
i
l
a
b
l
e
 
i
f
 
*
*
D
o
n
u
t
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
o
n
 
t
h
e
 
c
o
r
r
e
s
p
o
n
d
i
n
g
 
s
o
l
d
e
r
 
m
a
s
k
 
l
a
y
e
r
.
 
 
*
*
T
e
n
t
e
d
*
*
 
–
 
c
h
e
c
k
 
i
f
 
i
t
 
i
s
 
d
e
s
i
r
e
d
 
f
o
r
 
a
n
y
 
s
o
l
d
e
r
 
m
a
s
k
 
s
e
t
t
i
n
g
s
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
s
 
t
o
 
b
e
 
o
v
e
r
r
i
d
d
e
n
,
 
w
h
i
c
h
 
r
e
s
u
l
t
s
 
i
n
 
n
o
 
o
p
e
n
i
n
g
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
n
 
t
h
e
 
t
o
p
/
b
o
t
t
o
m
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
p
a
d
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
t
e
n
t
e
d
.
 
D
i
s
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
a
n
d
 
t
h
i
s
 
p
a
d
 
i
s
 
a
f
f
e
c
t
e
d
 
b
y
 
a
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
r
u
l
e
 
o
r
 
s
p
e
c
i
f
i
c
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
a
n
 
o
p
t
i
o
n
 
o
t
h
e
r
 
t
h
a
n
 
*
*
R
u
l
e
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
.
 
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
P
a
d
_
P
a
d
S
t
a
c
k
_
T
o
p
S
o
l
d
e
r
M
a
s
k
_
L
o
c
k
e
d
_
A
D
2
3
_
6
.
w
e
b
p
)
 
/
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
P
a
d
_
P
a
d
S
t
a
c
k
_
T
o
p
S
o
l
d
e
r
M
a
s
k
_
U
n
l
o
c
k
e
d
_
A
D
2
3
_
6
.
w
e
b
p
)
 
–
 
w
h
e
n
 
*
*
M
a
n
u
a
l
 
E
x
p
a
n
s
i
o
n
*
*
 
i
s
 
s
e
l
e
c
t
e
d
 
a
s
 
*
*
S
h
a
p
e
*
*
 
,
 
t
h
e
 
*
*
B
o
t
t
o
m
 
S
o
l
d
e
r
 
M
a
s
k
*
*
 
r
e
g
i
o
n
 
(
a
n
d
 
h
e
n
c
e
 
i
t
s
 
*
*
S
o
l
d
e
r
 
E
x
p
a
n
s
i
o
n
*
*
 
o
p
t
i
o
n
)
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
i
f
 
t
h
e
 
b
u
t
t
o
n
 
i
s
 
s
e
t
 
t
o
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
P
a
d
_
P
a
d
S
t
a
c
k
_
T
o
p
S
o
l
d
e
r
M
a
s
k
_
U
n
l
o
c
k
e
d
_
A
D
2
3
_
6
.
w
e
b
p
)
 
.
 
W
h
e
n
 
t
h
e
 
b
u
t
t
o
n
 
i
s
 
i
n
 
i
t
s
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
P
a
d
_
P
a
d
S
t
a
c
k
_
T
o
p
S
o
l
d
e
r
M
a
s
k
_
L
o
c
k
e
d
_
A
D
2
3
_
6
.
w
e
b
p
)
 
s
t
a
t
e
,
 
t
h
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
b
o
t
t
o
m
 
l
a
y
e
r
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
w
i
l
l
 
b
e
 
t
h
e
 
s
a
m
e
 
a
s
 
f
o
r
 
t
h
e
 
t
o
p
 
l
a
y
e
r
.
## Pad Features
**Top Side** / **Bottom Side** – select the desired option for the pad counterhole on the top/bottom side of the board. Available options: `None` , `Counterbore` , `Countersink` . These options are available for a round through-hole pad only (i.e. when `Multi-Layer` is selected as the pad's **Layer** and `Round` is selected as the pad's hole shape).
Counterholes in the laminate allow room for screw heads. Countersink and counterbore holes are two types of counterholes that allow for different types of screws. This release introduces the ability to choose counterbore or countersink holes. The key difference between countersink and counterbore screws is the size and shape of the holes; counterbore holes are wider and more square to allow for the addition of washers. Countersink holes create a conical hole matching the angled shape on the underside of a flat-head screw. A countersink is a cone-shaped hole cut into the laminate. It is typically used to allow the tapered head of a screw to sit flush with the top of the laminate. By comparison, a counterbore makes a flat-bottomed hole and its sides are drilled straight down. This is usually used to fit a hex-headed cap or screw. Only one countersink or counterbore hole per pad is allowed.
![](../../../reference-pics/Counterholes_Images_AD21.webp)
A dashed line appears around the pad in 2D to define the counter hole contour on the active layer. Counterholes are supported in 2D, 3D, and in Draftsman.
If the size of the counterhole is larger than or equal to the pad size, the pad shape is removed from the corresponding side of the PCB (since this pad shape will be drilled out when drilling the counterhole).
## Testpoint
**Fabrication** / **Assembly** – these options allow you to specify pads (thru-hole or SMD) to be used as testpoint locations in fabrication and/or assembly testing. Enable **Top** for this pad to be defined as a top layer testpoint. Enable **Bottom** for this pad to be defined as a bottom layer testpoint.
**Via Properties**
[![The Via mode of the Properties panel](../../../reference-pics/Pnl_Properties_PCB_Via_AD22_8.webp)](../../../reference-pics/Pnl_Properties_PCB_Via_AD22_8.webp)
The **Via** mode of the *Properties* panel
## Net Information
This region provides information about the net that the via belongs to, as well as the differential pair and/or xSignal if that net is a member. Class information is shown where appropriate. **Delay** , **Length** , **Max Current** , and **Resistance** values are also provided.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Definition
**Component** – this field is shown in the PCB editor only when the selected Via is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable **Component** link to open the [Component mode of the Properties panel](/documentation/altium-designer/pcb/placing-components#component_properties) for the parent component.
**Net** – use to choose a net for the via. All nets for the active board design will be listed in the drop-down list. Select **No Net** to specify that the via is not connected to any net. The **Net** property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the **Assign Net** icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space - the net of that object will be assigned to selected via(s).
**Name** – when one or more via is/are selected, the via names are displayed by clicking the drop-down, which lists all of the via spans defined in the *Layer Stack* . All vias used on the board must be one of the via spans defined in the *Layer Stack* .
**Propagational Delay** – this field lists the propagation delay, which is the amount of time it takes for the head of the signal to travel from the sender to the receiver.
**Template** – displays the current template for the via. Use the drop-down to select another template. If there is an associated **Library** , that library will be displayed. Note that the via template list is built when the PCB file is first opened, and any vias placed during the current edit session are then added to that list. If all placed instances of a template via are deleted from the board, that via will remain in the template list until the PCB file is saved, closed, and reopened.
**Library** – displays the via template contained in the current library. If a via is placed from a Pad Via Library ( `*.PvLib` ), it will include the name of that library in this field. Once placed, the ![](../../../reference-pics/CHain.webp) icon becomes enabled, which indicates that the properties of the placed via are defined in the Library, and are no longer editable. If the ![](../../../reference-pics/NotEnabled.webp) icon is not enabled, the contents can still be edited.
(X/Y) The ![](../../../reference-pics/Btn_ViaLocked_AD22.webp) icon to the right of this region must be displayed as ![](../../../reference-pics/Unlock_Icon_AD21.webp) (unlocked) in order to access the **X** and **Y** fields. Toggle the lock/unlock icon to change its lock status.
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
–
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
v
i
a
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
v
i
a
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
–
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
v
i
a
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
v
i
a
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
## Via Stack
**Simple** – select to choose a simple via.
 
 
D
i
a
m
e
t
e
r
 
–
 
e
n
t
e
r
 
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
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
v
i
a
.
 
T
h
e
 
v
i
a
 
d
i
a
m
e
t
e
r
 
i
s
 
t
h
e
 
s
a
m
e
 
o
n
 
a
l
l
 
l
a
y
e
r
s
.
 
 
R
e
l
i
e
f
 
–
 
e
n
a
b
l
e
 
t
o
 
c
u
s
t
o
m
i
z
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
f
o
r
 
t
h
e
 
v
i
a
,
 
o
v
e
r
r
i
d
i
n
g
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
r
u
l
e
.
 
 
*
*
T
h
e
r
m
a
l
 
R
e
l
i
e
f
*
*
 
–
 
o
n
c
e
 
t
h
e
 
*
*
R
e
l
i
e
f
*
*
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
,
 
c
l
i
c
k
 
t
h
e
 
l
i
n
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
*
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
c
h
a
n
g
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
o
p
t
i
o
n
s
 
a
s
 
r
e
q
u
i
r
e
d
.
 
C
l
i
c
k
 
t
h
e
 
*
*
E
d
i
t
 
P
o
i
n
t
s
*
*
 
b
u
t
t
o
n
 
t
o
 
m
a
n
u
a
l
l
y
 
d
e
f
i
n
e
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
p
o
i
n
t
s
 
o
f
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
s
p
i
k
e
s
.
**Top-Middle-Bottom** – select to choose different diameters for the top layer, all internal signal layers, and Bottom Layer.
 
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
(
s
)
 
–
 
c
l
i
c
k
 
o
n
 
a
 
d
i
s
p
l
a
y
e
d
 
l
a
y
e
r
 
t
o
 
c
o
n
f
i
g
u
r
e
 
v
i
a
s
 
f
o
r
 
t
h
a
t
 
l
a
y
e
r
.
 
T
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
 
i
s
 
h
i
g
h
l
i
g
h
t
e
d
.
 
 
D
i
a
m
e
t
e
r
 
–
 
c
l
i
c
k
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
t
h
e
n
 
e
n
t
e
r
 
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
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
v
i
a
 
f
o
r
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
.
 
 
R
e
l
i
e
f
 
–
 
e
n
a
b
l
e
 
t
o
 
c
u
s
t
o
m
i
z
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
f
o
r
 
t
h
e
 
v
i
a
,
 
o
v
e
r
r
i
d
i
n
g
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
r
u
l
e
.
 
 
*
*
T
h
e
r
m
a
l
 
R
e
l
i
e
f
*
*
 
–
 
o
n
c
e
 
t
h
e
 
*
*
R
e
l
i
e
f
*
*
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
,
 
c
l
i
c
k
 
t
h
e
 
l
i
n
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
*
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
c
h
a
n
g
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
o
p
t
i
o
n
s
 
a
s
 
r
e
q
u
i
r
e
d
.
 
C
l
i
c
k
 
t
h
e
 
*
*
E
d
i
t
 
P
o
i
n
t
s
*
*
 
b
u
t
t
o
n
 
t
o
 
m
a
n
u
a
l
l
y
 
d
e
f
i
n
e
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
p
o
i
n
t
s
 
o
f
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
s
p
i
k
e
s
.
**Full Stack** – select to choose a Full Stack via object.
 
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
(
s
)
 
–
 
c
l
i
c
k
 
o
n
 
a
 
d
i
s
p
l
a
y
e
d
 
l
a
y
e
r
 
t
o
 
c
o
n
f
i
g
u
r
e
 
v
i
a
s
 
f
o
r
 
t
h
a
t
 
l
a
y
e
r
.
 
T
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
 
i
s
 
h
i
g
h
l
i
g
h
t
e
d
.
 
 
D
i
a
m
e
t
e
r
 
–
 
c
l
i
c
k
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
t
h
e
n
 
e
n
t
e
r
 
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
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
v
i
a
 
f
o
r
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
.
 
 
R
e
l
i
e
f
 
–
 
e
n
a
b
l
e
 
t
o
 
c
u
s
t
o
m
i
z
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
f
o
r
 
t
h
e
 
v
i
a
,
 
o
v
e
r
r
i
d
i
n
g
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
r
u
l
e
.
 
 
*
*
T
h
e
r
m
a
l
 
R
e
l
i
e
f
*
*
 
–
 
o
n
c
e
 
t
h
e
 
*
*
R
e
l
i
e
f
*
*
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
,
 
c
l
i
c
k
 
t
h
e
 
l
i
n
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
*
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
c
h
a
n
g
e
 
t
h
e
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
o
p
t
i
o
n
s
 
a
s
 
r
e
q
u
i
r
e
d
.
 
C
l
i
c
k
 
t
h
e
 
*
*
E
d
i
t
 
P
o
i
n
t
s
*
*
 
b
u
t
t
o
n
 
t
o
 
m
a
n
u
a
l
l
y
 
d
e
f
i
n
e
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
p
o
i
n
t
s
 
o
f
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
 
s
p
i
k
e
s
.
**Hole Size** – this field displays the current hole size for the via. The value specifies the diameter of the hole (as a round, square or slotted shape) in mils or mm to be drilled in the via during fabrication. The hole size can be set from 0 to 1000mil and can be set larger than the via to define (copper-free) mechanical holes. Edit the value in this field to change the via hole size. The value can be entered in either metric or imperial; include the units when entering a value whose units are not the current default. Default units (metric or imperial) are determined by the **Units** setting in the **Other** region of the *Properties* panel in **Board** mode (accessed when no objects are selected in the design space) and are used if the unit is not specified.
**Tolerance** – setting hole tolerance attributes can help determine the fits and limits of your board. Specify the minimum ( **-** ) and maximum ( **+** ) tolerances for the hole. There is no default hole tolerance value in Altium Designer. Component datasheets list a tolerance with plus/minus to accommodate variations in aging, wear, temperature, plating, material, machining, and so forth. As holes are drilled, drill bits wear and get smaller, or the drill may vibrate or wiggle slightly in a hole, causing a slightly larger hole. Mounting holes are then plated, and the plating may be thicker or thinner for each batch or position on the board. You also have to account for thermal expansion or shrinkage of the Printed Circuit Board PCB substrate as it is being processed. Therefore, hole tolerance is critical in the design process to accommodate all tolerance, drill wear or wobble, and plating variations.
## Solder Mask Expansion
Rule – select to have the solder mask expansion for the via follow the defined value in the applicable Solder Mask Expansion design rule.
 
 
T
o
p
 
 
 
 
T
e
n
t
e
d
 
–
 
c
h
e
c
k
 
i
f
 
i
t
 
i
s
 
d
e
s
i
r
e
d
 
f
o
r
 
a
n
y
 
s
o
l
d
e
r
 
m
a
s
k
 
s
e
t
t
i
n
g
s
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
s
 
t
o
 
b
e
 
o
v
e
r
r
i
d
d
e
n
,
 
w
h
i
c
h
 
r
e
s
u
l
t
s
 
i
n
 
n
o
 
o
p
e
n
i
n
g
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
n
 
t
h
e
 
t
o
p
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
v
i
a
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
t
e
n
t
e
d
.
 
D
i
s
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
a
n
d
 
t
h
i
s
 
v
i
a
 
i
s
 
a
f
f
e
c
t
e
d
 
b
y
 
a
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
r
u
l
e
 
o
r
 
s
p
e
c
i
f
i
c
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
 
B
o
t
t
o
m
 
 
 
 
T
e
n
t
e
d
 
–
 
c
h
e
c
k
 
i
f
 
i
t
 
i
s
 
d
e
s
i
r
e
d
 
f
o
r
 
a
n
y
 
s
o
l
d
e
r
 
m
a
s
k
 
s
e
t
t
i
n
g
s
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
s
 
t
o
 
b
e
 
o
v
e
r
r
i
d
d
e
n
,
 
w
h
i
c
h
 
r
e
s
u
l
t
s
 
i
n
 
n
o
 
o
p
e
n
i
n
g
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
n
 
t
h
e
 
b
o
t
t
o
m
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
v
i
a
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
t
e
n
t
e
d
.
 
D
i
s
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
a
n
d
 
t
h
i
s
 
v
i
a
 
i
s
 
a
f
f
e
c
t
e
d
 
b
y
 
a
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
r
u
l
e
 
o
r
 
s
p
e
c
i
f
i
c
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
Manual – select to override the applicable design rule and specify the solder mask expansion value for the via.
 
 
T
o
p
 
–
 
e
n
t
e
r
 
t
h
e
 
t
o
p
 
l
a
y
e
r
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
f
i
e
l
d
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
T
e
n
t
e
d
 
i
s
 
n
o
t
 
e
n
a
b
l
e
d
.
 
 
 
 
T
e
n
t
e
d
 
–
 
c
h
e
c
k
 
i
f
 
i
t
 
i
s
 
d
e
s
i
r
e
d
 
f
o
r
 
a
n
y
 
s
o
l
d
e
r
 
m
a
s
k
 
s
e
t
t
i
n
g
s
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
s
 
t
o
 
b
e
 
o
v
e
r
r
i
d
d
e
n
,
 
w
h
i
c
h
 
r
e
s
u
l
t
s
 
i
n
 
n
o
 
o
p
e
n
i
n
g
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
n
 
t
h
e
 
t
o
p
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
v
i
a
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
t
e
n
t
e
d
.
 
D
i
s
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
a
n
d
 
t
h
i
s
 
v
i
a
 
i
s
 
a
f
f
e
c
t
e
d
 
b
y
 
a
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
r
u
l
e
 
o
r
 
s
p
e
c
i
f
i
c
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
 
B
o
t
t
o
m
 
–
 
e
n
t
e
r
 
t
h
e
 
b
o
t
t
o
m
 
l
a
y
e
r
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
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
 
s
e
l
e
c
t
e
d
 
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
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
T
h
i
s
 
f
i
e
l
d
 
i
s
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
t
h
e
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
B
t
n
_
P
a
d
S
o
l
d
e
r
M
a
s
k
E
x
p
a
n
s
i
o
n
B
o
t
t
o
m
L
o
c
k
e
d
_
A
D
2
2
.
w
e
b
p
)
 
i
c
o
n
 
t
o
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
i
s
 
r
e
g
i
o
n
 
i
s
 
s
e
t
 
t
o
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
B
t
n
_
P
a
d
S
o
l
d
e
r
M
a
s
k
E
x
p
a
n
s
i
o
n
B
o
t
t
o
m
U
n
l
o
c
k
e
d
_
A
D
2
2
.
w
e
b
p
)
 
a
n
d
 
t
h
e
 
T
e
n
t
e
d
 
o
p
t
i
o
n
 
i
s
 
n
o
t
 
e
n
a
b
l
e
d
.
 
W
h
e
n
 
t
h
e
 
i
c
o
n
 
i
s
 
i
n
 
i
t
s
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
3
2
6
4
/
B
t
n
_
P
a
d
S
o
l
d
e
r
M
a
s
k
E
x
p
a
n
s
i
o
n
B
o
t
t
o
m
L
o
c
k
e
d
_
A
D
2
2
.
w
e
b
p
)
 
s
t
a
t
e
 
a
n
d
 
t
h
e
 
T
e
n
t
e
d
 
o
p
t
i
o
n
 
i
s
 
n
o
t
 
e
n
a
b
l
e
d
,
 
t
h
e
 
v
a
l
u
e
 
o
f
 
t
h
e
 
b
o
t
t
o
m
 
l
a
y
e
r
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
w
i
l
l
 
b
e
 
t
h
e
 
s
a
m
e
 
a
s
 
f
o
r
 
t
h
e
 
t
o
p
 
l
a
y
e
r
.
 
 
 
 
T
e
n
t
e
d
 
–
 
c
h
e
c
k
 
i
f
 
i
t
 
i
s
 
d
e
s
i
r
e
d
 
f
o
r
 
a
n
y
 
s
o
l
d
e
r
 
m
a
s
k
 
s
e
t
t
i
n
g
s
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
d
e
s
i
g
n
 
r
u
l
e
s
 
t
o
 
b
e
 
o
v
e
r
r
i
d
d
e
n
,
 
w
h
i
c
h
 
r
e
s
u
l
t
s
 
i
n
 
n
o
 
o
p
e
n
i
n
g
 
i
n
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
 
o
n
 
t
h
e
 
b
o
t
t
o
m
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
v
i
a
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
t
e
n
t
e
d
.
 
D
i
s
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
a
n
d
 
t
h
i
s
 
v
i
a
 
i
s
 
a
f
f
e
c
t
e
d
 
b
y
 
a
 
s
o
l
d
e
r
 
m
a
s
k
 
e
x
p
a
n
s
i
o
n
 
r
u
l
e
 
o
r
 
s
p
e
c
i
f
i
c
 
e
x
p
a
n
s
i
o
n
 
v
a
l
u
e
.
 
 
F
r
o
m
 
H
o
l
e
 
E
d
g
e
 
–
 
w
h
e
n
 
e
n
a
b
l
e
d
,
 
t
h
e
 
S
o
l
d
e
r
 
M
a
s
k
 
o
p
e
n
i
n
g
 
w
i
l
l
 
f
o
l
l
o
w
 
t
h
e
 
s
i
z
e
 
o
f
 
t
h
e
 
h
o
l
e
.
 
T
h
e
 
m
a
s
k
 
i
s
 
t
h
e
r
e
f
o
r
e
 
i
n
d
e
p
e
n
d
e
n
t
 
o
f
 
v
i
a
 
s
i
z
e
 
a
n
d
 
i
s
 
s
c
a
l
e
d
 
f
r
o
m
 
t
h
e
 
h
o
l
e
 
s
i
z
e
.
 
A
l
s
o
 
n
o
t
e
 
t
h
a
t
 
a
 
v
i
a
'
s
 
e
x
p
a
n
s
i
o
n
 
m
a
s
k
 
o
p
e
n
i
n
g
 
s
i
z
e
 
w
i
l
l
 
t
r
a
c
k
 
a
n
y
 
c
h
a
n
g
e
s
 
i
n
 
t
h
e
 
h
o
l
e
 
s
i
z
e
.
## Via Types & Features
IPC 4761 Via Type – use the drop-down to select a via type according to the IPC 4761 standard, Design Guide for Protection of Printed Board Via Structures .
Grid – appears when a via type other then None is selected in the IPC 4761 Via Type drop-down. Select the board Side and type in a Material for the features available according to the selected via type.
When a via that has the via type set to IPC-4761 in its properties is placed in a PCB design, new types of mechanical layers and component layer pairs are automatically added to the design, with corresponding shapes on these layers.
[![The IPC-4761 via type mechanical layers are automatically added to the design. The Top Tenting layer is shown on the design space by way of example.](../../../reference-pics/ipc4761_ViaTypes_MechLayers_AD22_0.webp?s64452d1795189944629)](../../../reference-pics/ipc4761_ViaTypes_MechLayers_AD22_0.webp?s64452d1795189944629)
The IPC-4761 via type mechanical layers are automatically added to the design. The Top Tenting layer is shown on the design space by way of example.
These layers are available for PCB printouts, Gerber / Gerber X2, ODB++ and IPC-2581 outputs.
## Testpoint
**Fabrication** / **Assembly** – these options allow you to specify vias to be used as testpoint locations in fabrication and/or assembly testing. Enable **Top** for this via to be defined as a top layer testpoint. Enable **Bottom** for this via to be defined as a bottom layer testpoint.
## Pad and Via Thermal Reliefs
The **Thermal Relief** field in the **Pad Stack** / **Via Stack** region of the *Properties* panel summarizes the currently applied thermal relief configuration. For example, the `Relief, 15mil, 10mil, 4, 90` means that:
the thermal relief connection is applied;
the air gap has 15mil width;
the thermal relief conductors have 10mil width;
the thermal relief conductors have 90 degrees rotation.
When the checkbox in the **Thermal Relief** field is disabled, polygon thermal reliefs of pads and vias are *rules-driven* , i.e. these reliefs are defined by applicable [Polygon Connect Style design rules](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) . For individual pads, thermal relief configuration can be customized by enabling the associated **Thermal Relief** option for the required layer. In this case, thermal reliefs are considered *custom* . Learn more about [Defining Custom Thermal Reliefs](/documentation/altium-designer/pcb/custom-pad-stack#defining_custom_thermal_reliefs) .
## Solder and Paste Mask Expansions
Solder mask is created automatically at each pad/via site on the Solder Mask layer. Solder mask is defined in the negative, that is, the placed objects define openings in the Solder Mask layer. Paste mask is created automatically at each pad site on the Paste Mask layer. The shape that is created on the mask layer is the pad/via shape, expanded or contracted by the amount specified by the [Solder Mask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#solder_mask_expansion) and [Paste Mask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#paste_mask_expansion) design rules set in the PCB editor or as specified in the *Properties* panel.
[![Pads with the solder mask displayed.](../../../reference-pics/Pads_with_Solder_Mask_AD23.webp)](../../../reference-pics/Pads_with_Solder_Mask_AD23.webp)
Pads with the solder mask displayed.
When you edit a pad or via, you see the settings for the solder mask and paste mask expansions in the **Pad Stack** and **Solder Mask Expansion** regions of the *Properties* panel, respectively. While these settings are included to give you localized control of the expansion requirements of a pad/via, you will not normally need them. Generally, it is easier to control the paste mask and solder mask requirements by defining the appropriate design rules in the PCB editor. Using design rules, one rule is designed to set the expansion for all components on the board, then, if required, you can add other rules that target any specific situations, such as all instances of a specific footprint type used on the board, or a specific pad on a specific component, etc.
[![](../../../reference-pics/PadStack_PasteSolder_24_1.webp)](../../../reference-pics/PadStack_PasteSolder_24_1.webp) [![](../../../reference-pics/Via_SolderMask_24_1.webp)](../../../reference-pics/Via_SolderMask_24_1.webp)
To set the mask expansions in the design rules:
1. Confirm that the **Rule Expansion** option is selected as the **Shape** in the **Pad Stack** region of the *Properties* panel (for pads) and/or that the **Rule** option is selected in the **Solder Mask Expansion** region of the *Properties* panel (for vias).
2. In the PCB editor, select **Design » Rules** from the main menus and examine the **Mask** category design rules in the [PCB Rules and Constraints Editor dialog](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) . These rules will be obeyed when the footprint is placed in the PCB.
To override the expansion design rules and specify a mask expansion as a pad/via attribute, select **Manual Expansion** as the **Shape** in the **Pad Stack** region of the *Properties* panel (for pads) and/or **Manual** in the **Solder Mask Expansion** region of the *Properties* panel (for vias) and type the required value(s).
The paste mask layer for thru-hole pads is supported in Draftsman documents and Gerber, Gerber X2, ODB++, IPC-2581, and PCB Print outputs.
For pads, you can also manually select from a standard set of predefined mask shapes or create your own custom shape –
learn more
.
### Pad and Via Tenting
Partial and complete tenting of pads and vias can be achieved by defining an appropriate value for Solder Mask Expansion. This expansion constraint can either be defined on an object-by-object basis in the *Properties* panel or by defining appropriate Solder Mask Expansion design rules. By setting the expansion value to a suitable value, you can achieve the following:
To partially tent a pad/via – covering the land area only, set the Expansion to a negative value that will close the mask right up to the pad/via hole.
To completely tent a pad/via – covering the land and hole, set the Expansion to a negative value equal to or greater than the pad/via radius.
To tent all pad/via on a single layer, set the appropriate Expansion value and ensure that the scope (Full Query) of a Solder Mask Expansion rule targets all pads/vias on the required layer.
To completely tent all pads/vias in a design in which varying via sizes are defined, set the Expansion to a negative value equal to or greater than the largest pad/via radius. When tenting an individual pad/via, options are available to follow the expansion defined in the applicable design rule or to override the rule and apply a specified expansion directly to the individual pad/via in question.
## Testpoints
*Related page:* [Assigning Testpoints on the Board](/documentation/altium-designer/pcb/adding-testpoints)
The software provides full support for testpoints, allowing pads (thru-hole or SMD) and vias to be specified for use as testpoint locations in fabrication and/or assembly testing. A pad/via is nominated for use as a testpoint by setting its relevant testpoint properties – should it be a fabrication or assembly testpoint, and on which side of the board should it be used as a testpoint. These properties can be found in the **Testpoint** region of the *Properties* panel.
To streamline the process and alleviate the need for setting the testpoint properties manually, the software provides a method to automatically assign testpoints based on defined design rules and using the [Testpoint Manager](/documentation/altium-designer/pcb/adding-testpoints#MT) ( **Tools » Testpoint Manager** ). In each case, this automated assignment sets the relevant testpoint properties for the pad/via.
## Targeting Pads and Vias Using Layer-specific Query Language Keywords
When using the [query language](/documentation/altium-designer/query-language) to return pads and vias on specific layers (for example, when defining a [Clearance design rule's](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) scope to constrain clearances on specific layers), you can use `OnLayer` and `ExistsOnLayer` query language keywords.
Note that these keywords treat multi-layer objects, including through-hole pads and vias, differently:
`OnLayer('<LayerName>')` returns objects whose *own layer property is that layer* . SMD pads belong to one layer, so they are returned. Through-hole pads and vias have their layer set to `Multi-Layer` , so a query such as `OnLayer('Top Layer')` will not return them.
`ExistsOnLayer('<LayerName>')` returns objects that *are present on that layer* , even if their layer property is `Multi-Layer` . A through-hole pad or via that has copper on the Top Layer, therefore, is returned by the `ExistsOnLayer('Top Layer')` query. SMD pads placed on that layer are returned too.
Some examples:
`IsPad And OnLayer('Top Layer')` returns SMD pads on the top layer, but not through-hole pads.
`IsPad And ExistsOnLayer('Top Layer')` returns both SMD and through-hole pads with copper on the top layer.
Therefore, use `OnLayer` when you only need objects whose layer property is that specific layer; use `ExistsOnLayer` when you also need objects that are present on that layer but placed on Multi-Layer, such as through-hole pads and vias.
A number of query language keywords that allows targeting objects on specific layers or groups of layers is also available, such as:
`OnTopLayer` – returns all objects on the Top Layer.
`OnOutside` – returns all objects on the 'outside' signal layers – Top Layer and Bottom Layer.
`OnMid` – returns all objects on any internal signal layers.
For more information about query language keywords from the **Layer Checks** category, refer to the [Layer Checks](/documentation/altium-designer/pcb/query-functions/layer-checks) page.
## Pad Specifics
### Pad Designators
Each pad should be labeled with a designator (usually representing a component pin number) of up to 20 alphanumeric characters in length. Pad designators will auto-increment by one during placement if the initial pad has a designator ending with a numeric character. Change the designator of the first pad, prior to placement, from the *Properties* panel.
To achieve alpha increments, e.g., `1A` , `1B` , or numeric increments other than `1` , use the [Setup Paste Array dialog](/documentation/altium-designer/pcb/placement-editing-techniques#paste_array) accessed by pressing the **Paste Array** button in the [Paste Special dialog](/documentation/altium-designer/pcb/placement-editing-techniques#paste_special) ( **Edit » Paste Special** ).
[![](../../../reference-pics/Setup_Paste_Array_AD18.webp)](../../../reference-pics/Setup_Paste_Array_AD18.webp)
### Paste Array Feature
By setting the designator of the pad prior to copying it to the clipboard, you can use the *Setup Paste Array* dialog to automatically apply a designation sequence during pad placement. By using the **Text Increment** field in the *Setup Paste Array* dialog, the following pad designator sequences can be placed:
Numeric (1, 3, 5)
Alphabetic (A, B, C)
Combination of alpha-numeric (A1 A2, 1A 1B, A1 B1, or 1A 2A, etc.)
To increment numerically, set the **Text Increment** field to the amount by which you want to increment. To increment alphabetically, set the **Text Increment** field to the letter in the alphabet that represents the number of letters you want to skip. For example, if the initial pad has a designator of 1A, set the field to `A` , (first letter of the alphabet) to increment designators by 1. If you set the field to `C` (third letter of the alphabet), the designators will become 1A, 1D (three letters after A), 1G, etc.
### Jumper Connections
Jumper connections define electrical connections between component pads that are not physically routed with primitives on the PCB. These are especially useful on single-layer boards where a wire is used to jump over tracks on the one physical layer.
Pads within a component can be labeled with a **Jumper** value from within the *Properties* panel. Pads that share the same Jumper and electrical net tell the system that there is a legitimate, although physically unconnected, connection between them.
Jumper connections are shown as curved connection lines in the PCB Editor. The Design Rules Checker will not report jumper connections as unrouted nets.
## Via Specifics
### Defining the Via Properties
While the layer-spanning (Z-plane) requirements of each via type are defined on [the Via Types tab of the Layer Stack Manager](/documentation/altium-designer/pcb/blind-buried-micro-vias) , the size properties of the via are defined by:
manually editing a placed via in the Properties panel , or
the [PCB default primitives](/documentation/altium-designer/preferences/pcb-editor#defaults_pcb) , when a via is placed manually ( **Place » Via** ), or
the [Routing Via Style design rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style) , if the via is placed during interactive routing, ActiveRouting, or autorouting.
#### Configuring the Routing Via Style Design Rule
*Main page:* [Defining, Scoping & Managing PCB Design Rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules)
Vias that are placed during interactive routing, ActiveRouting, or autorouting, have their size properties controlled by the applicable Routing Via Style design rule. To help target vias in the design rule, there is a set of via-related query keywords that you can use in the rule scope ( **Where the Object Matches** ); these are detailed below .
When you perform a layer change as you route, the software looks at the start and stop layers for this layer change, and chooses an allowed Via Type from the *Layer Stack Manager* . It then identifies the highest priority applicable Routing Via Style design rule and applies the via size settings from the **Constraints** section of that rule to the via about to be placed.
For example, you might have a set of `DRAM_DATA` nets that require µVias for the `TopLayer` - to - `S2` layer transition and the `S2` - to - `S3` layer transition and a drilled thru-hole via for all other layer transitions (which is also different to the via required by other nets). This can be handled by creating two Routing Via Style design rules to target these `DRAM_DATA` nets. An example of a suitable µVia design rule is shown below, hover the cursor over the image to show the thru-hole design rule.
![Design rules can be scoped to apply to specific types of vias.](../../../reference-pics/Rule_ViaStyle_MicroVia.webp)
Design rules can be scoped to apply to specific types of vias.
When a via is placed in free space, it is not possible for the software to apply a routing style design rule during placement. In this situation, the default via will be placed.
**Query Keywords**
To simplify the process of scoping Routing Via Style design rules, the following via-related query keywords are available:
| Via Type Query | Returns |
|---|---|
| IsVia | All via objects, regardless of the Via Type. |
| IsThruVia | All vias that span from the top layer to the bottom layer. |
| IsBlindVia | All vias that start on a surface layer and end on an internal layer that are not a µVia. |
| IsBuriedVia | All vias that start on an internal layer and end on another internal layer that are not a µVia. |
| IsMicroVia | All vias that have the µVia option enabled, and connect adjacent layers. |
| IsSkipVia | All vias that have the µVia option enabled, and span 2 layers. |
Use the Mask feature in the Query Helper to find available via-related keywords. Press F1 when a query keyword is selected in the list for help with that keyword.
[![](../../../reference-pics/Dlg_QueryHelper_IsMicroVia.webp)](../../../reference-pics/Dlg_QueryHelper_IsMicroVia.webp)
### Via Placement during Interactive Routing
When you change layers during interactive routing, the software will automatically insert a via. The via that is chosen depends on the following:
The available Via Type(s) for the layers being spanned in the layer change.
The applicable Routing Via Style design rule for the Via Type selected for that layer change.
To change layers during interactive routing:
Press the * key on the numeric keypad to step to the next signal layer.
Use the Ctrl+Shift+WheelRoll combination to step up or down through the layers.
Stacked µVias being placed during a layer change from L1 to L4. The **Interactive Routing** mode of the *Properties* panel displays the Via Type (s) that will be placed; press **6** to cycle through the possible via stacks; press **8** to display a list of possible via stacks.
#### Controlling the Via Placed during Interactive Routing
As you change routing layers the software automatically chooses the most suitable Via Type to suit that layer span.
If there are multiple Via Types/combinations (via stacks) that can be used - press the **6** shortcut key to interactively cycle through all via stacks available for that layer change, press the **8** shortcut to display a list. Via stacks are presented in the order: use µVia(s), use Skip µVia, use Blind via, use Thruhole via. Stacked vias can be placed if the layer change is more than one layer, and suitable Via Types are defined. The proposed Via Type(s) are detailed on the Status bar and in the Heads Up display, for example [µVia 1:2, µVia 2:3, µVia 3:4], as shown in the image above.
The last-used via stack is retained as the default for the next net you route. The default via stack is retained for the current editing session only.
The via size properties are specified by the applicable [Routing Via Style design rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style) , strategies for defining a suitable Routing Via Style design rule are discussed above .
To interactively change the via's size as a layer-change is being performed, press the **4** shortcut. This will cycle through the Via Size modes: `Rule Minimum` ; `Rule Preferred` ; `Rule Maximum` ; `User Choice` ; with the current Via-Size mode being displayed on the Heads Up display and the Status bar (as shown in the image above). If User Choice is selected, press **Shift+V** to open the [Choose Via Sizes dialog](/documentation/altium-designer/pcb/routing/interactive#Choose_Via_Sizes_Dlg) , and select a preferred via size. The list of available via sizes displayed in the dialog is taken from the list of vias already used in the design, inspect these in the [Pad and Via Templates mode](/documentation/altium-designer/pcb/pcb-panel#pad_via_templates) of the *PCB* panel. If the **Template preferred** mode is used in the applicable [Routing Via Style design rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style) , using the **4** shortcut will cycle through the enabled via templates.
A side view of the proposed Via Type(s) is shown in the *Properties* panel, as shown above.
To place a via and continue routing on the same layer, press the **2** shortcut.
To place a via and suspend routing of this connection, press the **/** shortcut on the numeric keypad.
If the net being routed is to connect to an internal power plane, press the **/** key (on the numeric keypad) to place a via connecting to the appropriate power plane. This will work in all track placement modes except Any Angle mode.
Press **Shift+F1** as you route for a menu of all in-command shortcuts.
### Working with Stacked Vias
Stacked vias that form a continuous connection can be worked with as if they are a single via, **click and drag** on the stack to move them all, with the attached routing.
Click once to select the uppermost Via in the stack. If the mouse is not moved, subsequent single-clicks will select each of the other Vias in the stack, in turn. If the **Display popup selection dialog** option is enabled on [PCB Editor – General page](/documentation/altium-designer/preferences/pcb-editor#general_pcb) of the *Preferences* dialog, clicking a stack of vias will open a selection popup from which you can select the required via.
**Ctrl+Click and drag** to move only the selected Via with its attached routing.
To select all Vias in a stack, click once to select one, then press **Tab** to extend that selection to include all Vias in that stack.
### Configuring the Display of Vias
There are a number of display features available to help you work with vias.
#### Via Colors
Via colors are configured in the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) . The copper ring of the via is shown in the current **Multi-Layer** setting in the **Layers** section. The via hole color is shown in the **Via Holes** setting in the **System Colors** section. You can also disable the display of holes by toggling the ![](../../../reference-pics/Pnl_ViewConfiguraion_SystemColors_EyeIcon_AD22.webp) for the desired setting(s).
![A thru-hole via is shown on the first image. The via on the second image is a blind via; the hole is shown in the start and end layer colors.](../../../reference-pics/HoleColour_Thruhole.webp) ![](../../../reference-pics/HoleColour_Blind.webp)
A thru-hole via is shown on the first image. The via on the second image is a blind via; the hole is shown in the start and end layer colors.
#### Vias and the Solder Mask
The default presentation of layers in the PCB editor is to always show the Multi-Layer as the topmost layer. That can make it difficult to accurately view the contents of the solder mask layers especially when a pad or via uses a negative mask expansion since the solder mask layer contents will disappear under the multi-layer object. You can change this by changing the layer drawing order on the [PCB Editor – Display](/documentation/altium-designer/preferences/pcb-editor#display) page of the *Preferences* dialog. Set the current layer to be drawn as the top-most layer.
By changing the layer drawing order to show the Current Layer on top, when you make the Top Solder the current layer, the mask openings are accurately presented as shown in the image below. The green arrows show the size of the solder mask opening for a via on the left, a pad where the mask opening is contracted in the center, and a pad where the opening is expanded on the right.
![Configure the display settings to be able to examine the solder mask openings.](../../../reference-pics/SolderMaskOpening_AD20__.webp)
Configure the display settings to be able to examine the solder mask openings.
#### Display of Stacked Vias
If there are stacked vias, the displayed numbers are the start and end layers of all vias in the stack. Hover the cursor over the image below to show the vias in 3D, on the right of the image is a stack of three vias.
![The spanned layers can be displayed in the vias. Hover the cursor to show the vias in 3D.](../../../reference-pics/StackedVias_2D.webp) The spanned layers can be displayed in the vias. Hover the cursor to show the vias in 3D.
#### Other Via Display Settings
To display the via net name and layer numbers in the via span, enable the **Via Nets** and **Via Span** options respectively in the **Additional Options** region on the **View Options** tab of the *View Configuration* panel.
[![](../../../reference-pics/Pnl_ViewConfiguration_ViaNets_ViaSpan_AD22.webp)](../../../reference-pics/Pnl_ViewConfiguration_ViaNets_ViaSpan_AD22.webp)
## Browsing Pad and Via Holes
In the [PCB panel’s](/documentation/altium-designer/pcb/pcb-panel) **Hole Size Editor** mode, its three main regions change to reflect (in order from the top):
The general filtering for hole types and their status, with a sub-section for the layer drill-pairs currently defined for the board.
Unique Holes arranged in groups as determined by size and shape.
Individual Pads/Vias that constitute each group of hole objects.
![The panel sections show the cumulative filtering applied to hole types, styles and status.](../../../reference-pics/Using_Hole_Size_Editor.webp)
The panel sections show the cumulative filtering applied to hole types, styles and status.
The groups of holes can be collectively edited in the **Unique Holes** region of the panel by entering values in the appropriate column cell. You can enter a numeric value to change the current hole size for pads and vias in the **Hole Size** column.
![Editing the hole size for the selected group of six matching hole styles.](../../../reference-pics/Editing_Hole_Size.webp)
Editing the hole size for the selected group of six matching hole styles.
You can also change the corresponding **Hole Length** , **Hole Type** , and **Plated** entries for holes where applicable.
![Changing the hole type for the selected group of six matching hole styles.](../../../reference-pics/Changing_Hole_Type.webp)
Changing the hole type for the selected group of six matching hole styles.
Individual pad/via objects belonging to the selected holes group are listed in the lower **Pad/Via** section of the *PCB* panel. Right-click on an object in the list then select **Properties** (or double-click on the entry directly) to open the associated mode of the *Properties* panel for that primitive where its properties can be viewed and edited.
To update the *PCB* panel in its **Hole Size Editor** mode with the current drill symbol data from the PCB, right-click within a region of the panel in this mode and select the **Refresh** command.
The drill symbol data is updated automatically when saving the PCB document and for any outputs that contain this data.
The drill symbol data is not updated in the *PCB* panel automatically for better performance. The ability to update the drill symbol data manually is available when the `PCB.LiveDrillSymbols` option is disabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
### Support for Back Drilling
The **Hole Size Editor** mode of the *PCB* panel can also be used to examine pads and vias that are targeted for back drilling. Back drill layer pairs are displayed in the **Layer Pairs** list denoted by the addition of the text `[BD]` .
When a back drill hole size is selected, the objects have their **Kind** displayed as `Backdrill` . Use this ability to quickly locate and examine back drilled holes. Note that back drill settings cannot be edited in the panel.
#### Back Drill Report
To generate a report of all back drill events, right-click in the Unique Holes list then select **Backdrill Report** from the context menu.
The report details each back drill event, including the location, drill size and drill depth.
To learn more about back drilling, see
Controlled Depth Drilling, or Back Drilling
.
### Support for Counterholes
The **Hole Size Editor** mode of the *PCB* panel can also be used to examine pads with counterhole features enabled. When the PCB design has pad objects with counterhole (counterbore/countersink) features enabled for one or both sides, the associated **Counterholes Top** and/or **Counterholes Bottom** groups are displayed in the **Layer Pairs** list. The **Counterhole Depth** and **Counterhole Angle** columns can be displayed in the **Unique Holes** region of the panel. Note that counterhole settings cannot be edited in the panel.
![Information about counterholes in the design is displayed in the PCB panel’s Hole Size Editor mode.](../../../reference-pics/Pnl_PCB_HoleSizeEditor_CH_support_AD22_2.webp)
Information about counterholes in the design is displayed in the *PCB* panel’s **Hole Size Editor** mode.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.