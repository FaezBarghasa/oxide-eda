# Planning Rigid & Flex Regions - Advanced Mode

_Source: https://www.altium.com/documentation/altium-designer/pcb/rigid-flex-design/advanced/planning-regions_

There are two rigid-flex design modes available in Altium's PCB design software. The original, or standard mode, referred to as Rigid-Flex, supports simple rigid-flex designs. If your design has more complex rigid-flex requirements, such as overlapping flex regions, then you need the Advanced Rigid-Flex mode (also known as rigid-flex 2.0). The mode is chosen in **Tools** menu in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) .
![](../../../../../reference-pics/LSM_RF_Selection.webp)
The fundamental difference between the modes is that in the original mode, the board shape is split into separate board regions by placing a Split Line, and that Split Line remains as an object defining where one board region ends and another begins. In the Advanced mode, each board region is placed separately, or if a larger region is Sliced it becomes two separate region objects. In the Advanced mode, the edges of adjacent board regions define where those two regions meet, not the presence of a Split Line. Because of this difference, there is no Split Line object when the board is in the Advanced Rigid-Flex mode.
► Learn more about [Designing a Rigid-Flex PCB](/documentation/altium-designer/pcb/rigid-flex-design)
The **View** menu has three PCB editor working modes with easy-to-remember shortcuts, allowing you to quickly switch between:
Board Planning Mode ( 1 )
2D Layout Mode ( 2 )
3D Layout Mode ( 3 )
The default behavior when switching between 2D and 3D view modes is to retain separate zoom and orientation settings for each view mode. If you want to see the same location and orientation of the board as you switch, press **Ctrl+Alt+2** or **Ctrl+Alt+3** , instead of **2** or **3** .
You've just opened a PCB and are wondering if it is using the standard rigid-flex mode or the advanced rigid-flex mode?
You could open the Layer Stack Manager to check. Alternatively, switch to Board Planning Mode ( **1** shortcut) and have a look at the Active Bar:
|  | Standard Rigid-Flex mode |
|---|---|
|  | Advanced Rigid-Flex mode |
## Placing a Board Region
A Board Region is a polygonal object that is placed using the standard polygonal object placement techniques. The board shape must be precisely defined, so it is important that the regions that make up the board are created exactly as required. The video below demonstrates creating Board Regions by aligning their edges against pre-placed design space guides. The advantage of this technique is that the location of design space guides can be precisely defined by editing their coordinates in the *Properties* panel.
Pre-defined workspace guides are used as references for the placement of the Board Regions.
Board Regions are placed and modified in *Board Planning Mode* :
1. Select View » Board Planning Mode (or press the 1 shortcut) to enter Board Planning Mode . The default existing Board Region will display as a green rectangle.
2. Select Place » Board Region to place a new region (or click the button on the Active Bar ).
3. Position the cursor and click to anchor the starting vertex for the Board Region. The Board Region is a polygonal object, like a Region or Polygon, and has the same placement (and editing) process.
4. Move the cursor ready to place the second vertex. The default behavior is to place 2 edges with each click with a user-defined corner shape between them, press the Spacebar to toggle the corner direction. Refer to the Placement Modes section below for more details on changing corner modes.
5. Continue to move the mouse and click to place vertices, creating the edges required to define the overall shape of the Board Region.
6. After placing the final vertex, right-click or press Esc to close and complete the definition of the board shape. There is no need to manually close the board shape as the software will automatically complete the shape by connecting the last point placed back to the start point.
7. Each Board Region is named to uniquely identify it. Enter a suitable name in the Name field in the Board Region mode of the Properties panel (the Board Region must be selected in the design space to display its properties in the panel).
8. Each Board Region must have a layer stack assigned. When a new Board Region is created it will be assigned the default layer stack, named Board Layer Stack . Assign the required Layer stack in the Board Region mode of the Properties panel. Layer stacks are defined and named in the Layer Stack Manager .
9. If the final PCB requires multiple Board Regions, continue to define additional regions.
Each region displays a label that shows the region name and the name of the layer stack assigned to it in the form Region Name - Layer Stack Name . The Board Region is named in the Board Region mode of the Properties panel, and the Layer Stack is named in the Layer Stack Manager.
Any number of Board Regions can be placed to build up the required Board Shape. Board Regions can overlap, note that this does not define the distance that one region intrudes into its neighbor region, that is defined as part of the layer stack configuration in the Layer Stack Manager.
A Board Region is a polygonal object, to modify the shape click once to select it, then click and drag on an edge or editing handle. Learn more about editing a polygonal object . Note that in Advanced Mode, because the Board Regions are edited interactively there are no longer any editing-type commands in the Design menu in Board Planning Mode.
To remove a Board Region, select it then press the Delete key on the keyboard. There must always be at least one Board Region, you will not be able to delete the last one.
As well as drawing the Board Region, they can also be created from primitives - learn more in the Converting between 2D Drawing Primitives and Board Definition Objects section of this page.
During placement or editing of a Board Region the cursor is constrained by the cursor snap settings, which includes: the current Snap Grid, the available Objects for Snapping, the presence of Workspace Guides, and the Axes Snapping settings - use these features to help achieve the required shape. ► Learn more about [Understanding the Snap Behavior](/documentation/altium-designer/pcb/cursor-snap-system#understanding_snap_behavior) .
Additionally, you can press the **Tab** key to pause the placement and access the Board Region mode of the *Properties* panel from where its properties can be changed on the fly. Click the design space pause button overlay ( ![](../../../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
**Placement Modes**
When redefining the board shape there are five available corner modes, four of which also have corner direction sub-modes. During redefinition:
Press Shift+Spacebar to cycle through the five available corner modes.
Press Spacebar to toggle between the two corner direction sub-modes.
When in either of the arc corner modes, hold the key to shrink or the key to grow the arc. Hold the Shift key as you press to accelerate arc resizing.
Press the 1 shortcut key to toggle between placing two edges per click, or one edge per click. In the second mode, the dashed edge is referred to as the look-ahead segment (as shown in the last image in the set below).
Press the Backspace key to remove the last vertex.
![Press Shift+Spacebar to cycle through the five available corner modes, press the 1 shortcut to toggle placement between two edges or one edge.](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_45.webp) ![](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_45Arc.webp)
![](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_90.webp) ![](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_90Arc.webp)
![](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_AnyAngle.webp) ![](../../../../../reference-pics/Pcb_Obj-BoardShape_BoardShapeCornerMode_SingleEdge.webp)
Press **Shift+Spacebar** to cycle through the five available corner modes, press the 1 shortcut to toggle placement between two edges or one edge.
**Board Region Properties**
[![The Board Region mode of the Properties panel.](../../../../../reference-pics/BoardProperties_AD_21_3.webp)](../../../../../reference-pics/BoardProperties_AD_21_3.webp)
The **Board Region** mode of the *Properties* panel.
## Actions
These controls are used to add or remove the coverlay from the current Board Region. To enable the **Add** and **Remove Coverlay** buttons, the Board Region must have a Layer Stack assigned that has the **Is Flex** option enabled and has Coverlay layers included in its set of layers.
Add Coverlay - Add auto-created coverlay polygons to the selected Board Region.
Remove Coverlay - Remove auto-created and manually defined coverlay polygons from the selected Board Region.
► Learn more about [Including Coverlay on a Flex Region](/documentation/altium-designer/pcb/rigid-flex-design/including-coverlay-flex-region) of a [Rigid-Flex Design](/documentation/altium-designer/pcb/rigid-flex-design)
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the location fields. Toggle the lock/unlock icon to change its lock status.
(X/Y) - the X and Y location coordinates of the first vertex placed when the Board Region was created, relative to the current design space origin. Edit to change the X or Y position of the Board Region. Values can be entered in either metric or imperial; include the units when entering a value whose units are not the current default.
## Properties
Name - user-definable name of this Board Region. Naming each Board Region is helpful when there are multiple regions in the design.
Layer Stack - specifies which Layer Stack is assigned to this Board Region. The drop-down list will include all Layer Stacks (substacks) defined in the Layer Stack Manager .
Color - click to open a color palette to set/change the color of the selected Board Region(s). Note that color changes are applied to all board regions that share the Layer stack used by the selected Board Region.
Priority - the Priority value is used to determine which Board Region is rendered last. Use this when designing a board with a flex region within a board cutout in a rigid region - the flex region must have a higher Priority value than the surrounding rigid region (and the board cutout must trace around the flex-within-cutout region).
3D Locked - check this box to fix this Board Region when folding the board in 3D view mode. Only one rigid Board Region can be locked.
## Outline Vertices
This region is used to modify the individual vertices of the currently selected Board Region object. You can modify the locations of existing vertices, add new vertices or remove them as required. Arc connections between vertex points can be defined and support is also provided for exporting vertex information to and importing from a CSV-formatted file (via the right-click menu).
Vertices Grid - lists all of the vertex points currently defined for the Board Region in terms of:
 
 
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
 
 
*
*
A
r
c
 
A
n
g
l
e
*
*
 
*
*
(
N
e
g
 
=
 
C
W
)
*
*
 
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
 
S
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
 
a
r
e
 
u
s
e
d
 
t
o
 
c
o
n
n
e
c
t
 
o
n
e
 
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
 
I
f
 
y
o
u
 
w
o
u
l
d
 
r
a
t
h
e
r
 
h
a
v
e
 
a
n
 
a
r
c
 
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
,
 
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
 
f
o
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
 
*
*
A
r
c
 
A
n
g
l
e
*
*
 
.
 
E
n
t
r
y
 
i
s
 
m
a
d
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
 
a
s
s
o
c
i
a
t
e
d
 
w
i
t
h
 
t
h
e
 
s
o
u
r
c
e
 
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
 
w
i
t
h
 
t
h
e
 
a
r
c
 
b
e
i
n
g
 
f
r
o
m
 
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
 
t
o
 
t
h
e
 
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
 
v
e
r
t
e
x
 
b
e
l
o
w
 
i
n
 
t
h
e
 
l
i
s
t
.
Add - click to add a new vertex point. The new vertex will be added below the currently focused vertex entry and will initially have the same X,Y coordinates as the focused entry. Click the to remove the currently selected vertex.
### Create a Board Region from a 3D Body
Board Regions can also be created from 3D Body objects by using the **Create Board Region from 3D Body** command while in 3D mode. The procedure is as follows:
1. Ensure that you are viewing the board in 3D (use the 3 keyboard shortcut to quickly change to this mode, if not).
2. Choose the Design » Board Shape » Create Board Region from 3D body command from the main menus.
3. Position the cursor over the 3D model that you wish to use in generating the board region for the PCB and click, or press Enter . The model will become transparent.
4. Move the cursor over the 3D model to locate a face. Where a flat surface is found under the cursor, it will become opaque with a thin blue border.
5. Once the appropriate face has been found, click, or press Enter - the new board region will be created (replacing the previously defined board region in the design space).
6. The Board Outline Creation Successful dialog will appear confirming successful creation. This dialog gives you the opportunity to hide the model part and disable it from DRC checking. It also provides options to modify the model height to align the face with the top surface, the bottom surface, or no modification to the position.
The board outline of the selected face must be aligned with the PCB board in order to define the board region.
## Creating a Board Cutout Region
To create an internal cutout in the board, place a Board Cutout Region ( **Place » Define Board Cutout** , or click the ![](../../../../../reference-pics/Btn_PlaceBoardCutoutRegion.webp) button on the **Active Bar** ). A Board Cutout is also a polygonal object, so has the same placement process as the Board Region itself. The images below show a Board Region with two Board Cutouts, these become holes in the board when it is fabricated.
[![A Board Cutout placed on a Board Region becomes a hole in the finished board.](../../../../../reference-pics/BoardCutout_BLM.webp)](../../../../../reference-pics/BoardCutout_BLM.webp) [![](../../../../../reference-pics/BoardCutout_2d.webp)](../../../../../reference-pics/BoardCutout_2d.webp) A Board Cutout placed on a Board Region becomes a hole in the finished board.
## Slicing the Board Outline into Regions
You can divide an existing Board Region into two regions by slicing it. This is done when the PCB editor is in *Board Planning Mode* .
The board has been split into three Board Regions using the Slice Region command.
To slice a Board Region:
1. Select View » Board Planning Mode (or press the 1 shortcut) to enter Board Planning Mode .
2. Select Design » Slice Board Region (or click the ![](../../../../../reference-pics/Btn_ActiveBar_SliceRegion.webp) button on the Active Bar) to enter Slice Board Region mode.
3. When you select the command you are in slice mode, which is similar to track placement mode. Starting outside of the region to be sliced, click to anchor a series of vertex points that define the slice line. When defining the slice, press Shift+Spacebar to cycle through the corner modes; press the Spacebar to toggle between the Start and End corner modes and use the Backspace key to remove the last placed corner. Place the end of the slice line beyond the edge of the Board Region. When you have finished defining the slice, right-click or press Esc to terminate the command.
4. A confirmation dialog opens stating the number of polygons (regions) being split by your action, and the number of polygons (regions) that will be created. Click **Yes** to confirm their creation. ![](../../../../../reference-pics/Dlg_ConfirmSplit.webp)
Each new region created may inherit one or more of the components contained in the original region. Where such components belong to a component class, a new class will be created for each new region and membership will be updated accordingly.
## Creating Board Regions from Selected Objects
Depending on the shape of your board, it can be more efficient to build up the shape by creating multiple Board Regions. As mentioned above, the regions can be interactively placed, or created by tracing an outline defined from track and arc objects. The video below demonstrates defining three Board Regions from selected objects. In the video you will note that the same object is used to define the adjacent edges where the regions touch, ensuring that these regions are exactly positioned.
A common approach is to define the outline of the regions using tracks and arcs, and then create the Board Regions from the selected outlines.
## Converting between 2D Drawing Primitives and Board Definition Objects
A common approach to defining the Board Shape, and the Board Regions needed in that shape, is to import a drawing from a mechanical CAD package. For example, you might import mechanical detail in a DWG file, giving you a set of lines (tracks) on a mechanical layer that define: the board shape, the regions within the shape, and for a rigid-flex design, lines that define the location of bend lines in the flexible regions.
The software includes a number of commands to help create board definition objects (Region, Cutout, Bend Line) from 2D drawing primitives, and also partner commands to convert board definition objects back to drawing primitives.
| Object | From selected 2D Drawing Primitives | From Board Design Objects |
|---|---|---|
| Board Region | Create Board Region from Selected Objects ( Design » Board Shape submenu) | Explode Region to Free Primitives |
| Board Cutout | Create Board Cutout from Selected Primitives | Explode Board Cutout to Free Primitives |
| Bend Line | Convert Selected Line to Bend Line | Explode Bend Line |
Notes:
Commands for both directions are available in the Tools » Convert submenu of the relevant View mode (apart from the Create Board Region from Selected Objects command, which is in the Design » Board Shape submenu).
To convert 2D drawing primitives to board definition objects, switch the view to 2D Layout Mode .
 
 
T
h
e
 
p
r
i
m
i
t
i
v
e
(
s
)
 
m
u
s
t
 
b
e
 
s
e
l
e
c
t
e
d
 
b
e
f
o
r
e
 
r
u
n
n
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
.
 
 
T
h
e
 
p
r
i
m
i
t
i
v
e
s
 
m
u
s
t
 
f
o
r
m
 
a
 
c
l
o
s
e
d
 
s
h
a
p
e
 
t
o
 
c
r
e
a
t
e
 
a
 
R
e
g
i
o
n
 
o
r
 
C
u
t
o
u
t
.
 
C
h
e
c
k
 
t
h
e
 
w
a
r
n
i
n
g
 
b
o
x
 
b
e
l
o
w
 
t
o
 
l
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
m
e
n
t
s
 
o
f
 
t
h
i
s
 
s
h
a
p
e
.
To convert board definition objects to 2D drawing objects, switch the view to Board Planning Mode .
 
 
T
h
e
s
e
 
c
o
m
m
a
n
d
s
 
d
o
 
n
o
t
 
r
e
q
u
i
r
e
 
t
h
e
 
o
b
j
e
c
t
(
s
)
 
t
o
 
b
e
 
p
r
e
-
s
e
l
e
c
t
e
d
 
b
u
t
 
w
i
l
l
 
a
c
t
 
o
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
e
d
 
o
b
j
e
c
t
 
i
f
 
o
n
e
 
i
s
 
a
l
r
e
a
d
y
 
s
e
l
e
c
t
e
d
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
 
m
u
l
t
i
p
l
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
s
 
p
r
e
s
e
n
t
,
 
t
h
e
 
R
e
g
i
o
n
 
d
i
s
a
p
p
e
a
r
s
 
w
h
e
n
 
i
t
 
i
s
 
e
x
p
l
o
d
e
d
 
t
o
 
p
r
i
m
i
t
i
v
e
s
.
 
I
f
 
t
h
e
r
e
 
i
s
 
o
n
l
y
 
o
n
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
 
p
r
e
s
e
n
t
,
 
t
h
e
 
p
r
i
m
i
t
i
v
e
s
 
w
i
l
l
 
b
e
 
c
r
e
a
t
e
d
 
a
n
d
 
t
h
e
 
c
h
o
s
e
n
 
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
 
w
i
l
l
 
r
e
m
a
i
n
 
(
t
h
e
r
e
 
m
u
s
t
 
a
l
w
a
y
s
 
b
e
 
o
n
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
)
.
 
 
2
D
 
d
r
a
w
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
 
a
r
e
 
c
r
e
a
t
e
d
 
o
n
 
t
h
e
 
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
.
 
I
f
 
a
 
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
 
L
a
y
e
r
 
T
y
p
e
 
d
o
e
s
 
n
o
t
 
e
x
i
s
t
 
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
,
 
a
 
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
 
w
i
l
l
 
b
e
 
a
d
d
e
d
 
w
i
t
h
 
i
t
s
 
L
a
y
e
r
 
T
y
p
e
 
s
e
t
 
t
o
 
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
 
M
e
c
h
a
n
i
c
a
l
 
L
a
y
e
r
s
 
a
n
d
 
L
a
y
e
r
 
T
y
p
e
s
 
.
 
 
A
l
t
h
o
u
g
h
 
t
h
e
r
e
 
i
s
 
n
o
 
a
c
t
u
a
l
 
c
o
m
m
a
n
d
 
t
o
 
r
e
g
r
o
u
p
 
a
n
 
e
x
p
l
o
d
e
d
 
o
b
j
e
c
t
,
 
y
o
u
 
c
a
n
 
u
s
e
 
t
h
e
 
U
n
d
o
 
c
o
m
m
a
n
d
 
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
i
s
.
All of the commands that create a polygonal shape based on an outline constructed from lines (tracks) and arcs, will attempt to find the shape by following the centerline of the selected objects. If the coordinates for the end of one track/arc segment do not exactly match the coordinates of the next track/arc segment then the boundary identification algorithm will fail and a message will be displayed showing the failure location. It will then offer to use a tracing algorithm instead. Note that the tracing algorithm follows the outer edge of the track/arc objects so the shape will be slightly different than the one created from the centerlines, only choose this option if your design can accept the impact of this difference.
## Modifying the Board Regions
When the PCB is configured to use the standard rigid-flex mode, the location where two adjoining regions meet was defined by a movable blue split line. This approach is not used in the advanced rigid-flex mode, instead, each region is a separate, closed polygonal shape. As a polygonal shape, each region can be adjusted as required using the standard [polygonal shape editing techniques](/documentation/altium-designer/pcb/editing-polygonal-shaped-design-objects) . Note that not all polygonal editing commands are available for modifying a Board Region, including the adding and subtracting polygons commands.
If you reshape a Board Region and it overlaps an adjacent region, the software will assume that the region with the greatest number of layers is the region that exists in that overlapping area.
Points to remember about editing a polygonal object:
When you click and drag on a vertex or polygon edge there are 3 reshaping modes available, sliding, breaking, and incurvating - press Shift+Spacebar to cycle through the modes as you are dragging. The current mode is displayed on the Status bar and in the Heads-Up display.
The cursor snapping behavior is controlled by the current cursor snap settings, which include the current Snap Grid, the available Objects for Snapping, the presence of Workspace Guides, and the Axes Snapping settings - use these features to help you achieve the required shape. Learn more about Understanding the Snap Behavior .
## Assigning a Layer Stack and Editing the Board Region Name
*Related page:* [Defining the Layer Stack](/documentation/altium-designer/pcb/defining-layer-stack)
When a new board is created, it will have a single region, named `Default Layer Stack Region` . This region will be assigned the default layer stack named `Board Layer Stack` .
When you split a board shape into multiple regions, each new region is also assigned the default layer stack. Once the required layer stacks have been defined in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) , then each region can have its stack assigned and also can be given a meaningful name.
Each region displays a label that shows its name and the name of the layer stack assigned to it in the form `Region Name - Layer Stack Name` . If the selected layer stack is flex-enabled, this will also be indicated by `(flex)` . Enabling the flex setting for a stack is done in the *Layer Stack Manager* .
To assign a layer stack and name a region:
1. Select View » Board Planning Mode or press the 1 shortcut to enter Board Planning Mode .
2. Click the Multi-Layer tab at the bottom of the workspace to make it the active layer (if the layer tab is not visible, press L to open the View Configuration panel to enable it).
3. Double-click on the Board Region to open the Board Region dialog, or single-click on the Board Region and open the Properties panel. If the region does not select and the dialog open, make sure that the Selection Filter is not excluding Regions.
4. Assign the Layer Stack by selecting the required stack from the Layer stack drop-down.
5. Edit the Name as required.
![The Board Region's Name and assigned Layer stack are displayed in the geometric center of that region. (Flex) is also displayed when the assigned stack is configured as flexible.](../../../../../reference-pics/Name_and_Layer_Stack_AD21.webp)
The Board Region's Name and assigned Layer stack are displayed in the geometric center of that region. (Flex) is also displayed when the assigned stack is configured as flexible.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.