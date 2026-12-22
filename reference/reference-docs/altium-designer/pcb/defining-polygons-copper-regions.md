# Polygons & Copper Regions

_Source: https://www.altium.com/documentation/altium-designer/pcb/defining-polygons-copper-regions_

A common requirement on a printed circuit board is large areas of copper. It could be a hatched region of grounding copper on an analog design, a large, solid region of copper for carrying heavy power supply currents, or a solid ground area for EMC shielding.
In Altium Designer, areas of copper can be defined using different design objects. In simple cases, Fills and Solid Regions can be used. These are rectangular and polygon-type objects that will not pour around other objects such as pads, vias, tracks, or text. Fill and Solid Region objects are described below on this page.
In more complex cases, Polygon Pours are used. The advantage of a Polygon Pour is that it automatically pours around copper objects that belong to another net in accordance with the applicable Electrical Clearance and Polygon Connect Style Design Rules. To learn more about Polygon Pours, see the [Polygons on Signal Layers](/documentation/altium-designer/pcb/signal-layer-polygons) page.
To provide an electrically-stable ground or power reference throughout the PCB, power planes are used. To learn more about power planes, see the [Internal Power & Split Planes](/documentation/altium-designer/pcb/internal-power-split-planes) page.
## Working with Fills
[![An example of a selected solid region](../../../reference-pics/SolidRegion1.webp)](../../../reference-pics/SolidRegion1.webp)
An example of a selected solid region
A fill ( **Place » Fill** ) is a rectangular-shaped design object that can be placed on any layer, including copper (signal) layers. Fills are limited to a rectangular shape and will not avoid other objects, such as pads, vias, tracks, regions, other fills or text. If a Fill is placed on a signal layer, it can be connected to a Net.
**Fill**
![A placed Fill](../../../reference-pics/PCB_Obj-Fill_Placed.webp) A placed Fill
A fill is a rectangular object that can be placed on any layer. When placed on a signal layer, a fill becomes an area of solid copper that can be used to provide shielding or to carry large currents. Fills of varying size can be combined to cover irregularly shaped areas and can also be combined with track or arc segments and be connected to a net.
Fills also can be placed on non-electrical layers. For example, place a Fill on the Keep-Out layer to designate a 'no-go' area for auto-routing. Place a Fill on a Power Plane, Solder Mask or Paste Mask layer to create a void on that layer. In the PCB Library Editor, fills can be used to define component footprints.
## Availability
Fills are available for placement in both the PCB and PCB Library editors in the following ways:
PCB Editor - the following methods of access are available:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
F
i
l
l
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
F
i
l
l
 
b
u
t
t
o
n
 
(
 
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
2
8
1
4
/
F
i
l
l
_
B
u
t
t
o
n
.
w
e
b
p
)
 
)
 
i
n
 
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
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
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
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
 
 
R
i
g
h
t
-
c
l
i
c
k
 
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
 
t
h
e
n
 
c
l
i
c
k
 
P
l
a
c
e
 
»
 
F
i
l
l
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
 
 
C
l
i
c
k
 
t
h
e
 
b
u
t
t
o
n
 
o
n
 
t
h
e
 
W
i
r
i
n
g
 
t
o
o
l
b
a
r
.
PCB Library Editor - the following methods of access are available:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
F
i
l
l
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
F
i
l
l
 
b
u
t
t
o
n
 
(
 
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
2
8
1
4
/
F
i
l
l
_
B
u
t
t
o
n
.
w
e
b
p
)
 
)
 
i
n
 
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
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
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
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
 
 
R
i
g
h
t
-
c
l
i
c
k
 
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
 
t
h
e
n
 
s
e
l
e
c
t
 
P
l
a
c
e
 
»
 
F
i
l
l
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
 
 
C
l
i
c
k
 
t
h
e
 
b
u
t
t
o
n
 
o
n
 
t
h
e
 
P
C
B
 
L
i
b
 
P
l
a
c
e
m
e
n
t
 
t
o
o
l
b
a
r
.
## Placement
After launching the command, the cursor will change to a cross-hair and you will enter fill placement mode. Placement is made by performing the following sequence of actions:
1. Click or press Enter to anchor the first corner of the fill.
2. Move the cursor to adjust the size of the fill then click or press Enter to anchor the diagonally-opposite corner and complete placement of the fill.
3. Continue placing further fills or right-click or press Esc to exit placement mode.
A fill will 'adopt' a net name if it touches an object that has a net name.
Additional actions that can be performed during placement are:
Press the Tab key to pause the placement and access the Fill mode of the Properties panel from where its properties can be changed on the fly. Click the pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the L key to flip the fill to the other side of the board – note that this is only possible prior to anchoring the fill's first corner.
Press the + and - keys (on the numeric keypad) to cycle forward and backward through all visible layers in the design to change placement layer quickly.
Press the Alt key to constrain the direction of movement to the horizontal or vertical axis depending on the initial direction of movement.
While attributes can be modified during placement (
Tab
to access the
Properties
panel), keep in mind that these will become the default settings for further placement unless the
Permanent
option on the
PCB Editor – Defaults
page of the
Preferences
dialog is enabled. When this option is enabled, changes made will affect only the object being placed and subsequent objects placed during the same placement session.
## Graphical Editing
This method of editing allows you to select a placed fill object directly in the design space and change its size, shape or location graphically.
When a fill object is selected, the following editing handles are available:
![A selected Fill](../../../reference-pics/PCB_Obj-Fill_Edit.webp) A selected Fill
Click and drag A to resize the fill in the vertical and horizontal directions simultaneously.
Click and drag B to resize the fill in the vertical and horizontal directions separately.
Click and drag C to rotate the fill about its center point.
Click anywhere on the fill away from editing handles and drag to reposition it. While dragging, the fill can be rotated or mirrored:
 
 
P
r
e
s
s
 
t
h
e
 
S
p
a
c
e
b
a
r
 
t
o
 
r
o
t
a
t
e
 
t
h
e
 
f
i
l
l
 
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
 
o
r
 
S
h
i
f
t
+
S
p
a
c
e
b
a
r
 
f
o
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
.
 
R
o
t
a
t
i
o
n
 
i
s
 
i
n
 
a
c
c
o
r
d
a
n
c
e
 
w
i
t
h
 
t
h
e
 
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
 
R
o
t
a
t
i
o
n
 
S
t
e
p
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
P
C
B
 
E
d
i
t
o
r
 
–
 
G
e
n
e
r
a
l
 
p
a
g
e
 
o
f
 
t
h
e
 
P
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
 
d
i
a
l
o
g
.
 
 
P
r
e
s
s
 
t
h
e
 
X
 
o
r
 
Y
 
k
e
y
s
 
t
o
 
m
i
r
r
o
r
 
t
h
e
 
f
i
l
l
 
a
l
o
n
g
 
t
h
e
 
X
-
a
x
i
s
 
o
r
 
Y
-
a
x
i
s
.
**Fill Properties**
[![The Fill mode of the Properties panel](../../../reference-pics/Pnl_Properties_PCB_Fill_AD22_8.webp)](../../../reference-pics/Pnl_Properties_PCB_Fill_AD22_8.webp)
The **Fill** mode of the *Properties* panel
## Net Information
This region provides information about the net that the fill belongs to, as well as the differential pair if that net is a member. Class information is shown where appropriate.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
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
 
-
 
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
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
f
i
l
l
,
 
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
 
f
i
l
l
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
 
-
 
T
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
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
f
i
l
l
,
 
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
 
f
i
l
l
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
Rotation - the fill's angle of rotation (in degrees), measured counterclockwise from zero (the 3 o'clock horizontal). Edit to change the rotation of the fill. Minimum angular resolution is 0.001°.
## Properties
Component – this field is shown in the PCB editor only when the selected Fill is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable Component link to open the Component mode of the Properties panel for the parent component.
Net - use to choose a net for the fill. All nets for the active board design will be listed in the drop-down list. Select No Net to specify that the fill is not connected to any net. The Net property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the Assign Net icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space - the net of that object will be assigned to selected fill(s).
Layer - the layer on which the fill is placed. Fills can be placed on any layer other than the system layers. Use the drop-down to select a different layer.
Area - specifies the area value of the fill object.
Length - displays the length.
Width - displays the width.
## Paste Mask Expansion
Rule - select to have the paste mask expansion for the fill follow the defined value in the applicable Paste Mask Expansion design rule. The associated expansion value will be disabled if this option is chosen.
Manual - select to override the applicable design rule and specify the paste mask expansion value for the fill in the field below.
## Solder Mask Expansion
Rule - select the checkbox to have the solder mask expansion for the fill follow the defined value in the applicable Solder Mask Expansion design rule. The associated expansion value will be disabled if this option is chosen.
Manual - select the checkbox to override the applicable design rule and specify the solder mask expansion value for the fill in the field below.
## Working with Solid Regions
A region ( **Place » Solid Region** ) is a design object that is used for defining polygonal shapes. A Solid Region (commonly called Region) can be placed on any layer including signal (copper) layers. Like a Fill, a Region does not avoid other objects, such as pads, vias, tracks, fills, other regions or text. If a region is placed on a signal layer, it can be connected to a Net.
A region object has a number of special properties that allow it to be used for:
Polygon cutouts - where it is essentially a negative (empty) object that the surrounding polygon pours around.
Board shape cutouts - where it also acts as a negative (empty) object to define an irregular cutout or hole in the board. Board cutout regions are transferred to Gerber and ODB++ files for manufacturing purposes.
Custom pad shapes - where it defines the copper area of an unusual pad, giving the ability to define automatically matched-shape solder and paste mask contractions/expansions.
**Region**
![Examples of the various types of placed region objects](../../../reference-pics/PCB_Obj-Region_Examples_CS.webp)
Examples of the various types of placed region objects
## Summary
A Region, also known as a Solid Region, is a polygonal-shaped primitive object that can be placed on any layer.
A region can have any number of sides and vertices (corners). It can be placed on a signal layer to define an area of solid copper to be used to provide shielding or to carry large currents. Positive regions can be combined with tracks or arc segments and be connected to a net. In the PCB Library editor, regions can be used to create custom pad shapes on copper layers or special mask shapes on the solder and paste masks. On non-electrical layers, regions can be used to define custom shapes for tasks such as logos.
When placed as a negative, a region can create a cutout (a void) in a polygon pour. In this mode, the region will not be filled with copper when the polygon is poured. When used as a negative region for a board cutout (by placing it on the multi-layer), it defines an area that becomes a hole through the finished board. Board cutout regions are transferred to Gerber and ODB++ files for manufacturing purposes through the use of a dedicated Rout layer.
## Availability
Regions are available for placement in both the PCB editor and the PCB Library editors in one of the following ways:
PCB Editor:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
S
o
l
i
d
 
R
e
g
i
o
n
 
,
 
P
l
a
c
e
 
»
 
P
o
l
y
g
o
n
 
P
o
u
r
 
C
u
t
o
u
t
 
o
r
 
D
e
s
i
g
n
 
»
 
B
o
a
r
d
 
S
h
a
p
e
 
»
 
D
e
f
i
n
e
 
B
o
a
r
d
 
C
u
t
o
u
t
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
S
o
l
i
d
 
R
e
g
i
o
n
 
b
u
t
t
o
n
 
(
 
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
2
8
1
4
/
S
o
l
i
d
_
R
e
g
i
o
n
_
b
u
t
t
o
n
.
w
e
b
p
)
 
)
 
i
n
 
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
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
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
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
 
 
R
i
g
h
t
-
c
l
i
c
k
 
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
 
t
h
e
n
 
c
l
i
c
k
 
P
l
a
c
e
 
»
 
S
o
l
i
d
 
R
e
g
i
o
n
 
o
r
 
P
o
l
y
g
o
n
 
P
o
u
r
 
C
u
t
o
u
t
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
PCB Library Editor:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
S
o
l
i
d
 
R
e
g
i
o
n
 
o
r
 
P
o
l
y
g
o
n
 
P
o
u
r
 
C
u
t
o
u
t
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
S
o
l
i
d
 
R
e
g
i
o
n
 
b
u
t
t
o
n
 
(
 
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
2
8
1
4
/
S
o
l
i
d
_
R
e
g
i
o
n
_
b
u
t
t
o
n
.
w
e
b
p
)
 
)
 
i
n
 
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
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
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
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
Note that Graphic objects placed in the PCB editor and PCB Library editors will automatically be converted to Region objects.
A Board Cutout Region can also be placed in Board Planning Mode of the PCB document when Advanced Rigid-Flex Mode is being used. Refer to the
Creating a Board Cutout Region
section of the
Planning Rigid & Flex Regions - Advanced Mode
page to learn more.
## Placement
After launching the command, the cursor will change to a crosshair and you will enter region placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor then click to anchor the starting vertex for the region.
2. Move the cursor ready to place the second vertex. The default behavior is to place two edges with each click, with a user-defined corner shape between them. Refer to the Editing Polygonal Shaped PCB Design Objects page for more details.
3. Continue to move the mouse and click to place further vertices.
4. After placing the final vertex, right-click or press Esc to close and complete placement of the region. There is no need to manually close the region as the software will automatically complete the shape by connecting the start point to the final point placed.
5. Continue placing further regions or right-click or press Esc to exit placement mode.
A region will adopt a net name if it is placed over an object that is already connected to a net.
Additional actions that can be performed during placement include:
Press the Tab key to pause the placement and access the Region mode of the Properties panel from where its properties can be changed on the fly. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the + and - keys on the numeric keypad to cycle forward and backward through all layers currently visible in the design.
Press the * key to cycle through the visible signal layers.
While attributes can be modified during placement (
Tab
to bring up associated properties panel), keep in mind that these will become the default settings for further placement unless the
Permanent
option on the
PCB Editor – Defaults page
of the
Preferences
dialog is enabled. When this option is enabled, changes made will affect only the object being placed and subsequent objects placed during the same placement session.
### Creating a Region from a Set of Tracks
As well as defining areas of electrical copper on a board, solid regions are also used to define other polygonal-shaped design objects, such as a special symbol or a company logo. If an outline of the required shape has been defined in another design tool, such as AutoCAD, it can be exported as DXF and then imported into Altium Designer. That outline can then be converted into a solid region.
To convert a closed boundary made up of selected track and/or arc objects to a region, select the track segments and then select:
Tools » Convert » Create Polygon from Selected Primitives - to define a solid (copper) region object (a region object that has its Kind property set to Copper ).
Tools » Convert » Create Cutout from Selected Primitives - to define a polygon pour cutout region object (a region object that has its Kind property set to Polygon Cutout ).
Tools » Convert » Create Board Cutout from Selected Primitives - to define a board cutout region object (a region object that has its Kind property set to Board Cutout ).
After launching a command, a region will be created from the closed boundary formed by the track primitives. The region's boundary follows the center line of the bounding track objects and it is not selected.
Note that:
When selecting the Create Polygon from Selected Primitives or Create Cutout from Selected Primitives command, the region will be created on the current (or active) layer, not the layer that the selected tracks are on. When selecting the Create Board Cutout from Selected Primitives command, the region will be created on the Multi-Layer. This means you can define the shape on a mechanical layer then create the region on a signal layer/Multi-layer, respectively.
The selected tracks will still exist after the region has been created and will remain selected.
For Altium Designer to be a able to perform a track to region conversion, the outline must be correctly defined. That means the outline must form a closed shape, with the ends of touching track segments correctly meeting (starting/ending in the same X, Y location).
## Graphical Editing
### Move Region Vertices
Regions contain two points, or "handles", with which to edit the shape of the region.
Full Handles - located at the corners of the region.
Empty Handles - located in the centers of the segments created by the Full Handles.
An existing region can be re-shaped by moving these handles, or vertices, located at each corner or at the center of each edge.
To modify the region shape, click and select a region, which will highlight the vertices for the region and change the cursor to a crosshair.
Click on a Full Handle to move that corner.
Click along an edge to move the entire edge.
Click on an Empty Handle to move the whole side (for track and for arc).
Ctrl+Click on an Empty Handle to break that edge into two edges. Ctrl only needs to be held at the beginning of movement. The Shift+Spacebar hotkeys can then be used to cycle through modes (arc, miter, and any angle).
![The various methods of moving region vertices.](../../../reference-pics/Moveregionvertices_static.webp) The various methods of moving region vertices.
### Modify Region Border
In addition to vertex editing, you also can use the **Modify Region Border** command to easily change the shape of polygons. The command is run by right-clicking on the desired polygon then selecting **Polygon Actions » Modify Polygon Border** . Once the command is launched, the cursor becomes a crosshair. Each time you click, a new vertex is added. As during region placement, the **Shift+Spacebar** shortcuts can be used to change corner shapes.
![Modifying a region border.](../../../reference-pics/modifyregionborder_static.webp)
Modifying a region border.
**Region Properties**
[![The Region mode of the Properties panel](../../../reference-pics/Pnl_Properties_PCB_Region_AD22_8.webp)](../../../reference-pics/Pnl_Properties_PCB_Region_AD22_8.webp)
The **Region** mode of the *Properties* panel
## Net Information
This region provides information about the net that the region belongs to, as well as the differential pair and/or xSignal if that net is a member. Class information is shown where appropriate.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Properties
Component – this field is shown in the PCB editor only when the selected Region is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable Component link to open the Component mode of the Properties panel for the parent component.
Net - use to choose a net for the region. All nets for the active board design will be listed in the drop-down list. Select No Net to specify that the region is not connected to any net. The Net property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the Assign Net icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space - the net of that object will be assigned to selected region(s).
Layer - this field is available only when Kind is set to Copper , Polygon Cutout , or Cavity . Use it to specify the layer on which the region is placed. For Copper and Polygon Cutout , all defined (and enabled) layers for the active board design are listed in the drop-down list. For Cavity , only enabled mechanical layers are listed.
Kind - use the drop-down to select the function of the region:
 
 
C
o
p
p
e
r
 
-
 
a
 
s
o
l
i
d
,
 
p
o
s
i
t
i
v
e
 
a
r
e
a
 
t
h
a
t
 
c
a
n
 
b
e
 
p
l
a
c
e
d
 
o
n
 
a
n
y
 
d
e
s
i
g
n
 
l
a
y
e
r
,
 
s
u
c
h
 
a
s
 
a
 
s
i
g
n
a
l
 
(
c
o
p
p
e
r
)
 
l
a
y
e
r
.
 
 
P
o
l
y
g
o
n
 
C
u
t
o
u
t
 
-
 
f
u
n
c
t
i
o
n
s
 
a
s
 
a
 
p
o
l
y
g
o
n
 
c
u
t
o
u
t
 
d
e
f
i
n
i
n
g
 
a
 
n
e
g
a
t
i
v
e
 
o
r
 
n
o
-
c
o
p
p
e
r
 
a
r
e
a
 
w
i
t
h
i
n
 
a
 
p
o
l
y
g
o
n
.
 
R
e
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
 
a
f
t
e
r
 
p
l
a
c
i
n
g
 
a
 
C
u
t
o
u
t
.
 
 
B
o
a
r
d
 
C
u
t
o
u
t
 
-
 
f
u
n
c
t
i
o
n
s
 
a
s
 
a
 
b
o
a
r
d
 
c
u
t
o
u
t
 
d
e
f
i
n
i
n
g
 
a
 
n
e
g
a
t
i
v
e
 
a
r
e
a
 
o
r
 
h
o
l
e
 
w
i
t
h
i
n
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
.
 
 
`
C
a
v
i
t
y
`
 
-
 
u
s
e
d
 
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
 
e
m
b
e
d
d
e
d
 
c
a
v
i
t
y
 
w
i
t
h
i
n
 
w
h
i
c
h
 
a
 
c
o
m
p
o
n
e
n
t
 
w
i
l
l
 
r
e
s
i
d
e
 
'
i
n
s
i
d
e
 
t
h
e
 
b
o
a
r
d
'
.
 
A
 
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
i
s
 
k
i
n
d
 
o
n
l
y
 
c
a
n
 
b
e
 
p
l
a
c
e
d
 
o
n
 
a
 
s
u
i
t
a
b
l
e
 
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
 
l
a
y
e
r
 
a
n
d
 
m
u
s
t
 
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
 
e
n
c
l
o
s
e
 
t
h
e
 
3
D
 
b
o
d
y
 
o
f
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
w
i
t
h
 
s
u
f
f
i
c
i
e
n
t
 
c
l
e
a
r
a
n
c
e
 
o
n
 
e
a
c
h
 
s
i
d
e
.
 
C
h
e
c
k
 
w
i
t
h
 
t
h
e
 
f
a
b
r
i
c
a
t
o
r
 
t
o
 
f
i
n
d
 
o
u
t
 
h
o
w
 
m
u
c
h
 
c
l
e
a
r
a
n
c
e
 
i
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
 
N
o
t
e
 
t
h
a
t
 
t
h
e
 
`
C
a
v
i
t
y
`
 
*
*
K
i
n
d
*
*
 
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
 
w
h
e
n
 
i
n
 
t
h
e
 
P
C
B
 
L
i
b
r
a
r
y
 
E
d
i
t
o
r
.
Arc Approximation - enter the maximum deviation from a perfect arc.
Area - displays the area of the region object.
(X/Y)
 
 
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
 
-
 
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
 
-
 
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
The
icon to the right of this region must be displayed as
![](../../../reference-pics/Unlock_Icon_AD18.webp)
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
## Outline Vertices
This region is used to modify the individual vertices of the currently selected region object. You can modify the locations of existing vertices, add new vertices or remove them as required. Arc connections between vertex points can be defined and support is also provided for exporting vertex information to and importing from a CSV-formatted file.
Vertices Grid - lists all of the vertex points currently defined for the region in terms of:
 
 
I
n
d
e
x
 
-
 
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
 
i
n
d
e
x
 
o
f
 
t
h
e
 
v
e
r
t
e
x
 
(
n
o
n
-
e
d
i
t
a
b
l
e
)
.
 
 
X
 
-
 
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
 
c
o
o
r
d
i
n
a
t
e
 
f
o
r
 
t
h
e
 
v
e
r
t
e
x
.
 
C
l
i
c
k
 
t
o
 
e
d
i
t
.
 
 
Y
 
-
 
t
h
e
 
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
 
c
o
o
r
d
i
n
a
t
e
 
f
o
r
 
t
h
e
 
v
e
r
t
e
x
.
 
C
l
i
c
k
 
t
o
 
e
d
i
t
.
 
 
A
r
c
 
A
n
g
l
e
 
(
N
e
g
 
=
 
C
W
)
 
-
 
t
h
e
 
a
n
g
l
e
 
o
f
 
a
n
 
a
r
c
 
t
h
a
t
 
i
s
 
d
r
a
w
n
 
t
o
 
c
o
n
n
e
c
t
 
t
h
i
s
 
v
e
r
t
e
x
 
p
o
i
n
t
 
t
o
 
t
h
e
 
n
e
x
t
.
 
B
y
 
d
e
f
a
u
l
t
,
 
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
s
 
a
r
e
 
s
t
r
a
i
g
h
t
-
l
i
n
e
 
e
d
g
e
s
 
w
i
t
h
 
t
h
i
s
 
f
i
e
l
d
 
r
e
m
a
i
n
i
n
g
 
b
l
a
n
k
.
 
C
l
i
c
k
 
t
o
 
e
d
i
t
 
t
h
e
n
 
e
n
t
e
r
 
a
n
 
a
r
c
 
a
n
g
l
e
 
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
 
E
n
t
r
y
 
o
f
 
a
 
p
o
s
i
t
i
v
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
 
r
e
s
u
l
t
 
i
n
 
a
n
 
a
r
c
 
d
r
a
w
n
 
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
.
 
T
o
 
d
r
a
w
 
a
 
c
l
o
c
k
w
i
s
e
 
a
r
c
,
 
e
n
t
e
r
 
a
 
n
e
g
a
t
i
v
e
 
v
a
l
u
e
.
Straight-line edges are used to connect one vertex point to the next. If you would rather have an arc connection, enter a value for the required
Arc Angle
. Entry is made in the field associated with the source vertex point with the arc being from this vertex to the subsequent vertex below in the list.
Add - click to add a new vertex point. The new vertex will be added below the currently focused vertex entry and will initially have the same X,Y coordinates as the focused entry. Click to remove the currently selected vertex.
## Paste Mask Expansion
Rule/Manual - select the desired paste mask expansion configuration. When Manual is selected, you can enable and enter the desired measurement.
## Solder Mask Expansion
Rule/Manual - select the desired solder mask expansion configuration. When Manual is selected, you can enable and enter the desired measurement.
### Rendering of Self-intersected Regions
This feature is available when the `PCB.Rendering.SelfIntersectedRegions` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Self-intersecting regions render in the PCB editor in the same way as they will be exported to [fabrication outputs](/documentation/altium-designer/preparing-for-manufacture/output-jobs/fabrication-data) (Gerber/ODB++).
![Example of a self-intersecting region selected in the PCB editor design space. Hover the cursor over the image to see this region in the generated Gerber output.](../../../reference-pics/SelfIntersectingRegion_PCB_AD22_6.webp)
Example of a self-intersecting region selected in the PCB editor design space. Hover the cursor over the image to see this region in the generated Gerber output.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.