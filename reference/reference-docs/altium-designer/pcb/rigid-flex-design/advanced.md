# Designing a Rigid-Flex PCB - Advanced Mode

_Source: https://www.altium.com/documentation/altium-designer/pcb/rigid-flex-design/advanced_

## Defining the Substacks
The structure of your board is defined in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack#layer_stack_manager) ( **Design » Layer Stack Manager** ). From here, you can enable the required rigid-flex mode and define the substacks needed in your rigid-flex design.
Defining the substacks:
To enable the features needed to design a rigid-flex board in advanced mode, select the **Tools » Features »** **Rigid-Flex (Advanced)** command from the main menus of the *Layer Stack Manager* .
Board mode of the *Layer Stack Manager* is used to visually edit and organize the various substacks in the rigid-flex design. An individual substack can be edited by double-clicking on it. When you do, the Stackup mode is displayed for that substack.
Add a new substack by selecting the required layers in an existing substack in the Board mode using **Shift+Click** and selecting the appropriate command from the ![](../../../../reference-pics/LSM_RFAdvanced_Board_Btn_Add.webp) button menu. A board can include any number of substacks.
Define the properties of the substack in the *Properties* panel.
If the design has a structure of stackups that cannot be modeled in Board mode, additional branches can be added.
Learn more about [Defining the Substacks - Advanced Mode](/documentation/altium-designer/pcb/rigid-flex-design/advanced/defining-substacks)
## Defining the Board Shape and Regions
The layer stack defines the board in the vertical direction, or Z plane. In the PCB editor, the area that the board occupies in the X and Y planes is defined by the *Board Shape* . The board shape can be a polygonal region of any shape, with straight or curved edges that lie at any angle, that can also include cutouts (internal holes) of any shape.
[![](../../../../reference-pics/BoardShape_RF2_AD21_0.webp)](../../../../reference-pics/BoardShape_RF2_AD21_0.webp)
There are two techniques that can be used to defining the overall board shape and the various rigid and flex regions:
1. Define the overall board shape, and then slice it into regions. Learn more about [Slicing the Board Outline into Regions](/documentation/altium-designer/pcb/rigid-flex-design/advanced/planning-regions#slicing_board_outline_into_regions) .
2. Place each rigid and flex Board Region in the design space to build up the final board shape. Learn more about [Placing a Board Region](/documentation/altium-designer/pcb/rigid-flex-design/advanced/planning-regions#placing_board_region) .
The final shape can be created using a mixture of the two techniques.
The overall Board Shape is defined by the set of Board Regions, the video shows two ways these regions can be created.
Defining the Board Shape and Regions:
The board shape can be defined interactively in Board Planning Mode ( **View » Board Planning Mode** ), or it can be defined based on an existing outline in 2D layout mode ( **View » 2D Layout Mode** ).
To define the board shape from an existing outline, select the outline in 2D layout mode and run the **Design » Board Shape » Define from selected objects** command (or the **Tools » Convert » Create Board Region from selected primitives** command). The software will trace along the centerline of the selected track/arc objects to define the outer edge of the board shape.
To define the board shape interactively, switch to Board Planning Mode and select the **Place » Board Region** command (or click the ![](../../../../reference-pics/Btn_PlaceBoardRegion.webp) button on the **Active Bar** ). The standard [region object](/documentation/altium-designer/pcb/defining-polygons-copper-regions#region) placement behaviors apply, use the Snap Grid and Work Guides to help with this process. Enable the Board Shape option in the [Snap Options palette](../../../../reference-pics/SnapOptions_BoardShape.webp) to give the best level of control during Board Region editing. Learn more about [Understanding the Snap Behavior](/documentation/altium-designer/pcb/cursor-snap-system#understanding_snap_behavior) .
Place the required number of Regions. Regions can be drawn so they are overlapped, note that this does not define the extent that a flex region overlaps into a rigid region, that is defined by the **Intrusion** values in the Stackup definition.
To define the **Name** and assign a **Layer stack** for each region, select the region and edit the properties in the **Board Region** mode of the *Properties* panel.
To slice a Board Region into two smaller regions, use the **Design » Slice Board Region** command (or click the ![](../../../../reference-pics/Btn_SliceBoardRegion.webp) button on the **Active Bar** ). The Slicing tool uses the standard line placement cornering modes, including 45°, 90°, 45° arc, 90° arc and any angle, press **Shift+Spacebar** to change the mode during slicing.
The location and shape of an existing Board Region can be edited, using the standard [polygonal object editing techniques](/documentation/altium-designer/pcb/editing-polygonal-shaped-design-objects) .
In the standard rigid-flex mode, the boundary between two Board Regions is defined by placing a Split Line. The Advanced rigid-flex mode does not use Split Lines, instead the edge of the Board Region defines where one Substack ends and the adjacent Substack begins. If two Board Regions are overlapped (and those regions have common layers), then the stack with more layers is applied in the overlapping area.
When overlapped regions do not have common layers they can be folded independently.
Learn more about [Planning Rigid & Flex Regions - Advanced Mode](/documentation/altium-designer/pcb/rigid-flex-design/advanced/planning-regions)
## Defining Bends in the Flex Region
A bend in a flexible section of a rigid-flex board is defined by placing a Bending Line. A bending Line is a linear object, whose properties are edited in the **Bend** mode of the *Properties* panel.
### Placing Bending Lines
Bending Lines are placed in Board Planning Mode ( **1** shortcut).
To place a Bending Line run the **Place » Define Bending Line** command (or click the ![](../../../../reference-pics/Btn_DefineBendingLine.webp) button on the **Active Bar** ). Place the Bending Line across the flexible Board Region. It is not necessary to precisely touch each edge of the region with the start and end of the Bending Line, the software will automatically extend it (if too short) or reduce it (if too long). At least one end of the Bending Line must touch or pass over the edge of the Region.
To edit the properties of a Bend, select it and edit the settings in the **Bend** mode of the *Properties* panel:
 
 
T
h
e
 
B
e
n
d
 
z
o
n
e
 
i
s
 
d
i
s
p
l
a
y
e
d
 
i
n
 
a
 
g
r
e
e
n
-
o
r
a
n
g
e
 
c
o
l
o
r
,
 
c
l
i
c
k
 
a
n
y
w
h
e
r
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
 
z
o
n
e
 
t
o
 
s
e
l
e
c
t
 
t
h
a
t
 
B
e
n
d
.
 
 
E
a
c
h
 
B
e
n
d
 
c
a
n
 
b
e
 
n
a
m
e
d
 
s
o
 
i
t
 
c
a
n
 
b
e
 
e
a
s
i
l
y
 
i
d
e
n
t
i
f
i
e
d
.
 
 
C
o
n
f
i
r
m
 
t
h
a
t
 
t
h
e
 
B
e
n
d
 
i
s
 
b
e
i
n
g
 
a
p
p
l
i
e
d
 
t
o
 
t
h
e
 
c
o
r
r
e
c
t
 
S
u
b
s
t
a
c
k
 
R
e
g
i
o
n
,
 
a
v
a
i
l
a
b
l
e
 
r
e
g
i
o
n
s
 
a
r
e
 
l
i
s
t
e
d
 
i
n
 
t
h
e
 
*
*
S
t
a
c
k
 
R
e
g
i
o
n
s
*
*
 
s
e
c
t
i
o
n
.
 
 
S
e
t
 
t
h
e
 
B
e
n
d
 
Z
o
n
e
 
*
*
R
a
d
i
u
s
*
*
 
a
n
d
 
*
*
B
e
n
d
 
A
n
g
l
e
*
*
 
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
 
 
B
e
n
d
s
 
a
r
e
 
f
o
l
d
e
d
 
i
n
 
t
h
e
 
o
r
d
e
r
 
o
f
 
t
h
e
i
r
 
F
o
l
d
 
I
n
d
e
x
,
 
u
s
e
 
t
h
i
s
 
f
e
a
t
u
r
e
 
w
h
e
n
 
t
h
e
 
f
o
l
d
i
n
g
 
o
r
d
e
r
 
i
s
 
i
m
p
o
r
t
a
n
t
 
t
o
 
c
h
e
c
k
.
To move a Bending Line, click and drag on each end handle.
Bending Lines can be applied to board cutouts edges.
A selected Bend can be removed by clicking and holding on one of the vertices, then pressing **Delete** on the keyboard.
Learn more about [Defining Bending Lines - Advanced Mode](/documentation/altium-designer/pcb/rigid-flex-design/advanced/defining-bending-lines)
## Designing a Flex-only PCB
A flex-only board can only be created in Advanced Rigid-Flex mode.
To design a flex-only PCB, you can define a single-layer flex substack in the Layer Stack Manager, as shown below.
[![](../../../../reference-pics/FlexOnly_SingleLayer_LSM.webp?s14140d1774943083970)](../../../../reference-pics/FlexOnly_SingleLayer_LSM.webp?s14140d1774943083970)
[![](../../../../reference-pics/FlexOnly_SingleLayer_Substack_LSM.webp?s14124d1774943113050)](../../../../reference-pics/FlexOnly_SingleLayer_Substack_LSM.webp?s14124d1774943113050)
In Board Planning Mode, define the shape of the flex-only PCB and make sure that the flex substack is assigned to the board region in the *Properties* panel.
[![](../../../../reference-pics/FlexOnly_SingleLayer_Example_2D.webp?s15216d1774943531450)](../../../../reference-pics/FlexOnly_SingleLayer_Example_2D.webp?s15216d1774943531450)
[![](../../../../reference-pics/FlexOnly_SingleLayer_Example_3D.webp?s69248d1774943556038)](../../../../reference-pics/FlexOnly_SingleLayer_Example_3D.webp?s69248d1774943556038)
The ability to define a single-layer substack is possible when the `PCB.SingleLayerStack.Support` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, designing a flex-only PCB requires at least one rigid substack to be defined in the Layer Stack Manager. First define the rigid substack then [add a flex substack](/documentation/altium-designer/pcb/rigid-flex-design/advanced/defining-substacks#adding_and_editing_new_substack) ( [![](../../../../reference-pics/FlexOnly_LSM.webp)](../../../../reference-pics/FlexOnly_LSM.webp) ). In Board Planning Mode, define the shape of the flex-only PCB and assign the flex substack in the Board Region mode of the *Properties* panel ( ![](../../../../reference-pics/FlexOnly_2dExample.webp) , ![](../../../../reference-pics/FlexOnly_3dExample.webp) ).
If the flex-only design has multiple bends, the rigid substack is used when you need to configure which of the flexible regions is to be locked (does not move when the board is folded). The **3D Locked** option is not accessible when a region has a flexible substack assigned - in this situation, assign the rigid substack to the board region you want locked, then enable the **3D Locked** option in the *Properties* panel, then switch the **Layer stack** setting back to the required flexible substack.
## Designing a Board with a Flex Region Inside a Cutout
It is possible to design a rigid-flex board that has a flexible region within a cutout in the main PCB.
A board with a flex region inside a cutout can only be created in Advanced Rigid-Flex mode.
![](../../../../reference-pics/FlexInCutout.webp)
Notes about creating this type of board:
The video below demonstrates the process.
The board cutout must trace the outline of the flex region(s) within the cutout.
Place the cutout before placing the flex region(s) inside the cutout zone.
Any region within the cutout that does not use the same substack as the outer rigid region must have its priority set to a higher value than the value assigned to the outer rigid region.
Configure the **Used Stack Regions** options for Bending lines placed on internal flex regions so that they only apply to that flex region.
It can be easier and more accurate to define the shapes required for the cutout and the flex region(s) as outlines on a mechanical layer, using tracks and arcs. Then use the tools available to convert a selected outline to a board cutout, or a board region. Note that the conversion tool follows the centerline of the selected tracks and arcs, and requires the end points of adjacent tracks/arcs to exactly meet.
 
 
*
*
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
 
C
r
e
a
t
e
 
B
o
a
r
d
 
R
e
g
i
o
n
 
f
r
o
m
 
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
 
(
i
n
 
2
D
 
M
o
d
e
)
 
 
*
*
T
o
o
l
s
 
»
 
C
o
n
v
e
r
t
 
»
 
C
r
e
a
t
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
 
F
r
o
m
 
S
e
l
e
c
t
e
d
 
P
r
i
m
i
t
i
v
e
s
*
*
 
(
i
n
 
2
D
 
M
o
d
e
)
 
 
*
*
T
o
o
l
s
 
»
 
C
o
n
v
e
r
t
 
»
 
C
o
n
v
e
r
t
 
S
e
l
e
c
t
e
d
 
L
i
n
e
 
t
o
 
B
e
n
d
 
L
i
n
e
*
*
 
(
i
n
 
2
D
 
M
o
d
e
)
Creating a flex region within a board cutout.
[Download the PcbDoc file used in the video](https://files.doc.altium.com/sites/default/files/wiki_attachments/322348/FlexInCutout.zip)
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.