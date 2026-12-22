# Including Design Details

_Source: https://www.altium.com/documentation/altium-designer/pcb/including-design-details_

Many of the outputs that you generate will require additional details. For example, the manufacturing drawing will need dimensions, the assembly drawing might need an enlarged view of a specific area of the board, and the fabrication drawing will need a Layer Stack Table and a Drill Table . These types of detail can be added in the PCB editor or in the [PCB Library editor](/documentation/altium-designer/components-libraries/creating-pcb-footprint) .
Note that while a PCB design can be documented right in the PCB editor, the software also includes an advanced, yet flexible graphical editing environment for creating board design production documents, called Draftsman. Complete with a dedicated set of drawing tools, the Draftsman drawing system provides an interactive approach to bringing together fabrication and assembly drawings with custom templates, annotations, dimensions, callouts, and notes.
► Learn more about [Draftsman](/documentation/altium-designer/draftsman)
## General Purpose Drawing Layers
In the PCB editor, detail such as dimensions, and fabrication and assembly instructions are added on mechanical layers. The software supports an unlimited amount of general purpose mechanical layers, which are enabled in the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) . These layers can be named as required (right-click on the name then select **Edit Layer** ), and included in printouts and layer-based fabrication outputs.
To learn more about mechanical layers, see
Working with Mechanical Layers
.
## Layer Stack Table
[![A Layer Stack Table can be placed on a PCB document alongside the design itself. It provides a detailed summary of the board layer stackups and how the layer groups are assigned.](../../../reference-pics/PCB_Obj-LayerStackTable.webp)](../../../reference-pics/PCB_Obj-LayerStackTable.webp)
A Layer Stack Table can be placed on a PCB document alongside the design itself. It provides a detailed summary of the board layer stackups and how the layer groups are assigned.
A Layer Stack Table is a tabular graphic object that documents the layers, materials, thicknesses, and dielectric constants implemented in the current PCB design. It is placed and positioned alongside the board design in the design space and also includes a graphical key and option map that shows the layer stack used in each region of the board. A Layer Stack Table reflects the layer configurations defined through the *Layer Stack Manager* and is an important documentation asset for designs with a complex layer stack structure, such as a rigid-flex design.
The Layer Stack Table is available in the PCB editor when the design space view is set to normal 2D mode (shortcut **2** ). After launching the Layer Stack Table placement command ( **Place » Layer Stack Table** ), the cursor will change to a cross-hair and you will enter Layer Stack Table placement mode. Placement is made by performing the following sequence of actions:
1. Click to place the table.
2. The editor remains in Layer Stack Table placement mode, ready to place another table if required. If not, right-click or press Esc to exit placement mode.
Note the Board Map that appears below the table. This is an outline of the board showing how the various layer stacks are assigned to regions of the board. The Board Map can be disabled or scaled by using the
Show Board Map
option in the
Layer Stack Table mode
of the
Properties
panel.
Additional actions that can be performed during placement while the layer stack table is still floating on the cursor and before the center point of the layer stack table is anchored are:
Press the Alt key to constrain the direction of movement to the horizontal or vertical axis, depending on the initial direction of movement.
Press the Spacebar to rotate the layer stack table counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in increments of 90°.
To move a Layer Stack Table, click, hold and drag the table to the desired location.
![Select and drag to reposition a Layer Stack Table.](../../../reference-pics/PCB_Obj-LayerStackTable_Moving.webp)
Select and drag to reposition a Layer Stack Table.
**Layer Stack Table Properties**
[![The Layer Stack Table mode of the Properties panel.](../../../reference-pics/Layer_Stack_Table_Properties_AD191.webp)](../../../reference-pics/Layer_Stack_Table_Properties_AD191.webp)
The **Layer Stack Table** mode of the *Properties* panel.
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
 
o
b
j
e
c
t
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
 
o
b
j
e
c
t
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
 
o
b
j
e
c
t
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
 
o
b
j
e
c
t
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
Rotation - the object's angle of rotation (in degrees), measured counterclockwise from zero (the 3 o'clock horizontal). Edit to change the rotation of the object. Minimum angular resolution is 0.001°.
## Properties
Layer - the layer to which the table is currently assigned. Use the drop-down to select a different layer.
Alignment - use the drop-down to select the desired alignment.
Units - use the drop-down to select either Metric (mm) or Imperial (mil) .
Show Board Map - enable to display an outline of the board showing how the various layer stacks are assigned to regions of the board. Use the slider bar to change the scale of the visualized board outline.
Show Total Board Thickness - enable to display the thickness of the total board under the grid in the layer stack table.
Line Width - specify the line width of the text within table. Line Width affects the line thickness of the text.
Text Height - the current height of the text characters. Specify the text height within the table. Text Height also affects the table size. If the text height is set larger, the table will be expanded automatically.
### Font Type
TrueType - use this field to choose the required TrueType font. The Font drop-down list is populated with TrueType and OpenType (a superset of TrueType) fonts found in the \Windows\Fonts folder. Note that the list will include only entries for detected (and uniquely named) root fonts. Use the B ( bold ) and I ( Italic ) options to add emphasis to the text.
Stroke
 
 
F
o
n
t
 
-
 
u
s
e
 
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
o
o
s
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
 
S
t
r
o
k
e
 
f
o
n
t
.
 
A
v
a
i
l
a
b
l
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
:
 
 
 
 
D
e
f
a
u
l
t
 
-
 
a
 
s
i
m
p
l
e
 
v
e
c
t
o
r
 
f
o
n
t
 
t
h
a
t
 
s
u
p
p
o
r
t
s
 
p
e
n
 
p
l
o
t
t
i
n
g
 
a
n
d
 
v
e
c
t
o
r
 
p
h
o
t
o
-
p
l
o
t
t
i
n
g
.
 
 
 
 
S
e
r
i
f
 
-
 
a
 
m
o
r
e
 
c
o
m
p
l
e
x
 
f
o
n
t
 
t
h
a
t
 
w
i
l
l
 
s
l
o
w
 
d
o
w
n
 
v
e
c
t
o
r
 
o
u
t
p
u
t
 
g
e
n
e
r
a
t
i
o
n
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
.
 
 
 
 
S
a
n
s
 
S
e
r
i
f
 
-
 
a
 
m
o
r
e
 
c
o
m
p
l
e
x
 
f
o
n
t
 
t
h
a
t
 
w
i
l
l
 
s
l
o
w
 
d
o
w
n
 
v
e
c
t
o
r
 
o
u
t
p
u
t
 
g
e
n
e
r
a
t
i
o
n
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
.
Stroke-based fonts are built into the software and cannot be changed. All three fonts have the full IBM extended ASCII character set that supports English and other European languages.
**Stroke Width** - displays the current stroke width.
## Columns
Use this region to specify which columns you want displayed in the layer stack table, the alignment of the text in that column, and the overall column width.
Caption - the title of the column to be displayed.
Align - click the alignment cell for the caption you want to align. You can continue clicking to cycle through the alignment options (i.e left, center, and right). Each click of the alignment field will change the alignment of the text for that column in the table.
Width - click in the field to edit the width of the selected caption. When Auto is specified, the system automatically adjusts the column width according to the entered text in that column. You can enter the required width if desired.
Add - use the drop-down to add a column in the layer stack table from the available options. In the drop-down, click the desired caption you want to appear in the table.
Up - click to move the selected caption to move it one column to the left in the table. Use the Up button repeatedly to move the selected column additional columns to the left.
Down - click to move the selected caption to move it one column to the right in the table. Use the Down button repeatedly to move the selected column additional columns to the right.
- click to delete the selected caption from the table. A confirmation appears in the table asking if you want to delete the selected item. Click Yes if you do want to delete it; No if you do not.
## Drill Table
[![The Drill Table presents a live summary of all drill holes present in the board](../../../reference-pics/Drill_Table_AD18_big.webp)](../../../reference-pics/Drill_Table_AD18_big.webp)
The Drill Table presents a live summary of all drill holes present in the board
A drill table (also known as a drill drawing table or a drill drawing legend) is a standard element required for the manufacture of a Printed Circuit Board. The drill table lists the size and number of holes for each drill used on the board. Each drill size can be represented by a symbol, a letter, or the actual hole size. When a drill drawing is generated for the board, each actual drill site is marked by a symbol. The drill table updates in real time, i.e. as hole-containing objects such as pads and vias are placed or removed from the PCB design, the table updates.
A Drill Symbol is displayed at each drill site on the Drill Drawing layer when the **Show Drill Symbols** option is enabled in the Drill Symbols dialog .
A Drill Table can be placed only in the PCB Editor. After launching the command, a drill table will appear attached to the cursor. Position the table in a suitable location outside the board then click or press **Enter** to place it.
Note that the drill table must be placed on the Drill Drawing layer. It will be automatically placed on the Drill Drawing layer even if this is not the currently active layer.
Additional actions that can be performed during placement while the drill table is still floating on the cursor and before the drill table is anchored are:
Press the Tab key to pause the placement and access the Drill Table mode of the Properties panel, from where its properties can be changed on the fly. Click the pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the Alt key to constrain the direction of movement to the horizontal or vertical axis depending on the initial direction of movement.
### Moving a Drill Table
Click and hold anywhere within the drill table then move it to the desired location in the PCB editor design space.
### Interactively Resizing a Drill Table
The drill table is automatically sized based on the specified **Text Height** setting, as well as the number of different hole sizes (rows) and the number of defined columns. To interactively resize the table, click once to select it then click and hold on a corner vertex then move to resize as required. Note that interactively resizing the table will also increase/decrease the font size.
### Interactively Switching the Layer Pair to Preview
When the board includes layer-pairs, the displayed layer-pair is controlled by the **Layers Pairs** option in the **Drill Table** mode of the *Properties* panel.
This chosen layer-pair also can be switched using the:
PCB Editor right-click menu - right-click on the Drill Table then select the required layer-pair in the **Drill Table** sub-menu as shown in the image below. [![Right-click on the Drill Table to switch it to display another layer-pair](../../../reference-pics/DrillTable_RightClickAD21.webp)](../../../reference-pics/DrillTable_RightClickAD21.webp)
Right-click on the Drill Table to switch it to display another layer-pair Selecting the **Show All** entry on the sub-menu is equivalent to setting the **Layer Pairs** field (when viewing the drill table's properties in the *Properties* panel) to `All Layer Pairs (Composite table)` . If you want all information in separate tables, this can be achieved through the *Properties* panel only by setting the **Layer Pairs** field to `All Layer Pairs (Separate tables)` .
Layer-pair selection menu accessed via the Layer Tab at the bottom of the design space as shown in the image below. ![](../../../reference-pics/Pcb_DrillPairSelectMenu_AD180-highlight.webp)
**Drill Table Properties**
[![The Drill Table mode of the Properties panel](../../../reference-pics/Pnl_Properties_PCB_DrillTable_AD24_5.webp)](../../../reference-pics/Pnl_Properties_PCB_DrillTable_AD24_5.webp)
The **Drill Table** mode of the *Properties* panel
#### Actions
**Refresh** – click the button to update the drill table with the current drill symbol data from the PCB.
The drill symbol data is updated automatically when saving the PCB document and for any outputs that contain this data.
To provide better performance, the drill symbol data is not updated in drill tables automatically. The ability to update the drill symbol data manually is available when the `PCB.LiveDrillSymbols` option is disabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
#### Location
The
![](../../../reference-pics/PCB_Component_Locked.webp)
icon to the right of this region must be displayed as
![](../../../reference-pics/PCB_Component_Unlocked.webp)
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y) – the current X and Y locations of the Drill Table reference point. The reference point is the bottom left corner if Alignment = Bottom , or top left corner if Alignment = Top .
Rotation – angle in degrees that the Drill Table is rotated.
#### Properties
Layer Pairs – the drill table supports multi-layer boards that use layer-pair drilling. Use the drop-down to select a layer pair defined on the Via Types tab of the Layer Stack Manager or one of the following options: The **Counterhole Bottom** and **Counterhole Top** options are available only when the design includes [Pad](/documentation/altium-designer/pcb/pads-vias) objects with Counterhole features enabled on corresponding sides of the PCB. Note that counterholes are excluded from layer pairs other than **Counterhole Bottom** and **Counterhole Top** , including **All Layer Pairs (Composite table)** and **All Layer Pairs (Separate tables)** .
 
 
A
l
l
 
L
a
y
e
r
 
P
a
i
r
s
 
(
C
o
m
p
o
s
i
t
e
 
t
a
b
l
e
)
 
–
 
d
i
s
p
l
a
y
s
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
a
l
l
 
l
a
y
e
r
 
p
a
i
r
s
.
 
 
*
*
A
l
l
 
L
a
y
e
r
 
P
a
i
r
s
 
(
S
e
p
a
r
a
t
e
 
t
a
b
l
e
s
)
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
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
e
a
c
h
 
l
a
y
e
r
 
p
a
i
r
 
i
n
 
a
 
s
e
p
a
r
a
t
e
 
t
a
b
l
e
.
 
W
h
e
n
 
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
,
 
t
h
e
 
s
e
p
a
r
a
t
e
 
t
a
b
l
e
s
 
f
o
r
 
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
 
p
a
i
r
s
 
a
r
e
 
d
i
s
p
l
a
y
e
d
 
o
v
e
r
l
a
p
p
e
d
.
 
W
h
e
n
 
g
e
n
e
r
a
t
i
n
g
 
t
h
e
 
o
u
t
p
u
t
s
,
 
t
h
e
 
d
r
i
l
l
 
t
a
b
l
e
 
f
o
r
 
a
 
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
 
l
a
y
e
r
 
p
a
i
r
 
w
i
l
l
 
b
e
 
p
r
o
d
u
c
e
d
.
 
F
o
r
 
s
h
o
w
i
n
g
 
t
h
e
 
d
r
i
l
l
 
t
a
b
l
e
 
f
o
r
 
a
 
s
p
e
c
i
f
i
c
 
l
a
y
e
r
 
p
a
i
r
 
i
n
 
t
h
e
 
P
C
B
 
e
d
i
t
o
r
 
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
 
y
o
u
 
c
a
n
 
s
e
l
e
c
t
 
t
h
e
 
l
a
y
e
r
 
p
a
i
r
 
f
r
o
m
 
t
h
e
 
m
e
n
u
 
o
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
2
4
4
1
/
D
r
i
l
l
D
r
a
w
i
n
g
L
a
y
e
r
_
i
c
o
n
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
 
*
*
D
r
i
l
l
 
D
r
a
w
i
n
g
*
*
 
l
a
y
e
r
 
t
a
b
 
a
t
 
t
h
e
 
b
o
t
t
o
m
 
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
4
4
1
/
D
r
i
l
l
D
r
a
w
i
n
g
L
a
y
e
r
_
m
e
n
u
.
w
e
b
p
)
 
 
T
o
p
 
-
 
B
o
t
t
o
m
 
–
 
o
n
l
y
 
s
h
o
w
 
t
h
e
 
t
h
r
u
-
h
o
l
e
s
.
 
 
C
o
u
n
t
e
r
h
o
l
e
 
B
o
t
t
o
m
 
–
 
o
n
l
y
 
s
h
o
w
 
t
h
e
 
c
o
u
n
t
e
r
h
o
l
e
s
 
(
c
o
u
n
t
e
r
b
o
r
e
s
/
c
o
u
n
t
e
r
s
i
n
k
s
)
 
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
 
s
i
d
e
 
o
f
 
t
h
e
 
P
C
B
.
 
 
C
o
u
n
t
e
r
h
o
l
e
 
T
o
p
 
–
 
o
n
l
y
 
s
h
o
w
 
t
h
e
 
c
o
u
n
t
e
r
h
o
l
e
s
 
(
c
o
u
n
t
e
r
b
o
r
e
s
/
c
o
u
n
t
e
r
s
i
n
k
s
)
 
o
n
 
t
h
e
 
t
o
p
 
s
i
d
e
 
o
f
 
t
h
e
 
P
C
B
.
Text Height – displays the text height.
#### Font Type
TrueType – select to use fonts available on your PC (in the \Windows\Fonts folder). TrueType fonts offer full Unicode support. By default, the software links to a used TrueType font (they are not stored in the PCB file), which means the same font must be present on each PC that the design is moved to. Alternatively, embed used TrueType fonts in the PCB file using the options in the PCB Editor – True Type Fonts page of the Preferences dialog, where you can also select a Substitution Font to be used if a non-embedded Font is not available.
 
 
F
o
n
t
 
–
 
u
s
e
 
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
o
 
s
e
l
e
c
t
 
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
 
T
r
u
e
T
y
p
e
 
f
o
n
t
.
 
U
s
e
 
t
h
e
 
B
 
t
o
 
b
o
l
d
 
o
r
 
*
I
*
 
t
o
 
i
t
a
l
i
c
i
z
e
 
t
e
x
t
.
Stroke
 
 
F
o
n
t
 
–
 
u
s
e
 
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
o
 
s
e
l
e
c
t
 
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
 
S
t
r
o
k
e
 
f
o
n
t
.
 
C
h
o
i
c
e
s
 
a
r
e
:
 
 
 
 
D
e
f
a
u
l
t
 
–
 
a
 
s
i
m
p
l
e
 
v
e
c
t
o
r
 
f
o
n
t
 
d
e
s
i
g
n
e
d
 
f
o
r
 
p
e
n
 
p
l
o
t
t
i
n
g
 
a
n
d
 
v
e
c
t
o
r
 
p
h
o
t
o
 
p
l
o
t
t
i
n
g
.
 
 
 
 
S
a
n
s
 
S
e
r
i
f
 
 
 
 
S
e
r
i
f
 
 
S
t
r
o
k
e
 
W
i
d
t
h
 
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
 
s
t
r
o
k
e
.
Show Footer – toggle to enable/disable displaying the footer of the table.
Alignment – the table can be built from the bottom-up ( Bottom ), or from the top-down ( Top ). Use this setting to allow for table size changes without impacting surrounding objects in the design space.
Table Border Width – width of the lines used to create the table border.
**Drill Symbols** – click to open the *Drill Symbols* dialog in which you can assign symbols/letters to hole sizes. [![](../../../reference-pics/Drill_Symbols_AD19.webp)](../../../reference-pics/Drill_Symbols_AD19.webp) Options and Controls of the Drill Symbols Dialog **Grid Area** The grid area displays detailed information about the mapping of a symbol to a hole size. It can be customized by clicking on and dragging a column header to change the order of columns and right-clicking on a column header and enabling/disabling the checkbox to show/hide the column.​ To sort the drill symbols, click once on a column heading to sort by that column. A small triangle will appear indicating the current sort direction. Click a second time to reverse the sort direction. **Grouping** Click the **Grouping** button to set which properties are to be used to control the assignment of symbol-to-drill events (holes). Holes are clustered initially by hole size and then assigned separate symbols whenever a grouping option that uniquely identifies them is enabled. For example, the design could include a round pad with a 1mm hole and another square pad with a 1mm hole. If **Pad Shape** is not enabled in **Grouping** , they will be assigned the same symbol. But if **Pad Shape** is enabled in **Grouping** , they will be assigned separate symbols. **Graphic Symbol** Each hole site can be represented by a symbol, a letter or a string showing the actual hole size. These options control the symbol style and size: **Draw Symbols** These options control the style of drill symbol and when they should be shown:
 
 
*
*
S
y
m
b
o
l
*
*
 
-
 
s
e
l
e
c
t
 
t
o
 
u
s
e
 
a
 
s
y
m
b
o
l
 
a
t
 
e
a
c
h
 
h
o
l
e
 
s
i
t
e
.
 
T
h
e
 
s
o
f
t
w
a
r
e
 
i
n
c
l
u
d
e
s
 
1
5
 
p
r
e
-
d
e
f
i
n
e
d
 
s
y
m
b
o
l
 
s
t
y
l
e
s
 
a
s
 
s
h
o
w
n
 
i
n
 
t
h
e
 
i
m
a
g
e
 
b
e
l
o
w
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
o
r
e
 
t
h
a
n
 
1
5
 
h
o
l
e
 
s
i
z
e
s
,
 
a
l
p
h
a
 
c
h
a
r
a
c
t
e
r
s
 
a
r
e
 
a
u
t
o
m
a
t
i
c
a
l
l
y
 
a
s
s
i
g
n
e
d
.
 
[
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
4
4
1
/
D
e
f
a
u
l
t
D
r
i
l
l
S
y
m
b
o
l
s
.
w
e
b
p
)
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
4
4
1
/
D
e
f
a
u
l
t
D
r
i
l
l
S
y
m
b
o
l
s
.
w
e
b
p
)
 
 
C
h
a
r
a
c
t
e
r
 
-
 
s
e
l
e
c
t
 
t
o
 
u
s
e
 
a
n
 
A
l
p
h
a
 
c
h
a
r
a
c
t
e
r
 
a
t
 
e
a
c
h
 
h
o
l
e
 
s
i
t
e
.
 
 
S
y
m
b
o
l
 
S
i
z
e
 
-
 
t
h
e
 
h
e
i
g
h
t
 
o
f
 
t
h
e
 
s
y
m
b
o
l
/
l
e
t
t
e
r
 
d
i
s
p
l
a
y
e
d
 
o
n
 
t
h
e
 
D
r
i
l
l
 
D
r
a
w
i
n
g
 
l
a
y
e
r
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
i
s
 
s
e
t
t
i
n
g
 
a
p
p
l
i
e
s
 
t
o
 
a
l
l
 
o
f
 
t
h
e
 
s
y
m
b
o
l
s
/
l
e
t
t
e
r
s
 
u
s
e
d
 
o
n
 
t
h
e
 
d
r
i
l
l
 
d
r
a
w
i
n
g
.
 
 
S
h
o
w
 
S
y
m
b
o
l
s
 
-
 
s
h
o
w
 
a
 
s
y
m
b
o
l
 
a
t
 
e
a
c
h
 
h
o
l
e
 
s
i
t
e
.
 
 
S
h
o
w
 
H
o
l
e
 
S
i
z
e
 
-
 
s
h
o
w
 
t
h
e
 
a
c
t
u
a
l
 
d
r
i
l
l
 
s
i
z
e
 
a
t
 
e
a
c
h
 
h
o
l
e
 
s
i
t
e
 
a
s
 
a
 
n
u
m
e
r
i
c
a
l
 
v
a
l
u
e
.
 
 
S
h
o
w
 
D
r
i
l
l
 
S
y
m
b
o
l
s
 
-
 
t
h
e
 
d
e
f
a
u
l
t
 
b
e
h
a
v
i
o
r
 
i
s
 
t
o
 
n
o
t
 
s
h
o
w
 
d
r
i
l
l
 
s
y
m
b
o
l
s
 
o
n
 
t
h
e
 
D
r
i
l
l
 
D
r
a
w
i
n
g
 
l
a
y
e
r
.
 
E
n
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
 
t
o
 
d
i
s
p
l
a
y
 
t
h
e
 
d
r
i
l
l
 
s
y
m
b
o
l
s
.
– click to refresh the table whenever there are design changes that affect the drill table. Note that the table is automatically updated during output generation.
#### Units
Primary Units – use the drop-down to set the primary units to either Metric (mm) or Imperial (mil) .
Dual Units – use the drop-down to set the dual units to either Metric (mm) or Imperial (mil) . Use or to determine whether these units are displayed or hidden (respectively) in the design space.
#### Precision
Primary Precision – use the drop-down to set the required precision (number of digits after the decimal point).
Dual Precision – use the drop-down to set the dual precision (number of digits after the decimal point).
#### Columns
Grid – displays all column headings ( Caption ) in the drill table, the Align setting, which repositions contents within the grid, the Width , and the Order in which the information in each column is displayed. To change from ascending to descending order and vice versa, click in the Order column to access a drop-down menu then select the desired order: Asc – ascending or Dsc – descending.
**Edit Columns** – click to open the *Columns* dialog, with which to add new columns to the drill table or edit existing columns. [![](../../../reference-pics/Columns_DrillTable_Prop_panel.webp)](../../../reference-pics/Columns_DrillTable_Prop_panel.webp) The dialog presents all existing columns, along with associated (read-only) data. Use the following buttons beneath the grid to curate the data to be presented in the table: The following additional commands are available from the right-click context menu:
 
 
A
d
d
 
C
o
l
u
m
n
 
-
 
u
s
e
 
t
o
 
a
d
d
 
a
 
n
e
w
 
c
o
l
u
m
 
t
o
 
t
h
e
 
d
r
i
l
l
 
t
a
b
l
e
.
 
C
l
i
c
k
 
t
o
 
o
p
e
n
 
a
 
m
e
n
u
 
o
f
 
a
v
a
i
l
a
b
l
e
 
c
o
l
u
m
n
s
.
 
C
o
l
u
m
n
s
 
t
h
a
t
 
a
r
e
 
a
l
r
e
a
d
y
 
u
s
e
d
 
o
r
 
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
 
a
r
e
 
g
r
a
y
e
d
-
o
u
t
 
i
n
 
t
h
e
 
m
e
n
u
.
 
T
h
i
s
 
c
o
m
m
a
n
d
 
a
l
s
o
 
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
 
t
h
e
 
r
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
 
m
e
n
u
.
 
 
R
e
m
o
v
e
 
C
o
l
u
m
n
 
-
 
c
l
i
c
k
 
t
o
 
r
e
m
o
v
e
 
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
 
c
o
l
u
m
n
(
s
)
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
r
e
 
i
s
 
n
o
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
;
 
w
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
 
c
l
i
c
k
e
d
,
 
t
h
e
 
c
o
l
u
m
n
 
i
s
 
d
e
l
e
t
e
d
.
 
T
h
i
s
 
c
o
m
m
a
n
d
 
a
l
s
o
 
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
 
t
h
e
 
r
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
 
m
e
n
u
.
 
 
C
h
a
n
g
e
 
H
e
a
d
e
r
 
-
 
c
l
i
c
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
 
C
h
a
n
g
e
 
c
o
l
u
m
n
 
h
e
a
d
e
r
 
d
i
a
l
o
g
 
i
n
 
w
h
i
c
h
 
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
i
t
l
e
 
o
f
 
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
 
c
o
l
u
m
n
.
 
T
h
i
s
 
c
o
m
m
a
n
d
 
(
t
i
t
l
e
d
 
C
h
a
n
g
e
 
c
o
l
u
m
n
 
h
e
a
d
e
r
 
)
 
a
l
s
o
 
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
 
t
h
e
 
r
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
 
m
e
n
u
.
 
 
T
e
x
t
 
A
l
i
g
n
m
e
n
t
 
-
 
u
s
e
 
t
o
 
a
l
i
g
n
 
t
h
e
 
t
e
x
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
e
d
 
c
o
l
u
m
n
.
 
C
h
o
i
c
e
s
 
i
n
c
l
u
d
e
:
 
L
e
f
t
 
,
 
C
e
n
t
e
r
 
,
 
a
n
d
 
R
i
g
h
t
 
.
 
 
S
e
t
 
c
o
l
u
m
n
 
w
i
d
t
h
 
-
 
u
s
e
 
t
o
 
s
e
t
 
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
 
s
e
l
e
c
t
e
d
 
c
o
l
u
m
n
.
 
C
h
o
i
c
e
s
 
i
n
c
l
u
d
e
:
 
A
u
t
o
s
i
z
e
 
(
d
e
f
a
u
l
t
)
,
 
a
n
d
 
M
a
n
u
a
l
 
.
 
C
l
i
c
k
i
n
g
 
M
a
n
u
a
l
 
o
p
e
n
s
 
t
h
e
 
S
e
t
 
C
o
l
u
m
n
 
W
i
d
t
h
 
d
i
a
l
o
g
 
i
n
 
w
h
i
c
h
 
y
o
u
 
c
a
n
 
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
 
w
i
d
t
h
.
## Design View
[![Place a Design View to show a specific area of the board. This example has been scaled to 200%.](../../../reference-pics/PCB_Obj-DesignView.webp)](../../../reference-pics/PCB_Obj-DesignView.webp)
Place a Design View to show a specific area of the board. This example has been scaled to 200%.
The PCB Design View object is a graphic snapshot of any rectangular-shaped region of the current board or another board. It can be placed anywhere in the design space and scaled to any size.
A Design View can be placed only in the PCB Editor. After launching the Design View placement command ( **Place » Design View** ), a design view will appear attached to the cursor. Position the design view in a suitable location then click or press **Enter** to place it.
Additional actions that can be performed during placement while the design view is still floating on the cursor and before the design view is anchored are:
Press the Alt key to constrain the direction of movement to the horizontal or vertical axis, depending on the initial direction of movement.
After placement of the design view, you can define the display of desired layers by performing the following steps:
1. With the Design View selected in the design space, open the Properties panel by double-clicking or right-clicking then choosing Properties from the context menu.
2. Use the Define button in the Properties panel to interactively define the area of interest.
3. In the Layers section of the Properties panel, click (toggle) the icon to enable the display of the desired layers. When enabled in the Properties panel, the desired layer(s) will display the icon.
Design Views are included in printed and PDF output. The Design View retains its own layer visibility settings in the output allowing it to present as required in the printed/PDF output. Note that the primitives on layers used in the Design View continue to obey the display settings defined for that layer in the [Print dialog](/documentation/altium-designer/preparing-for-manufacture/output-jobs/printed-data#preparing_2d_print_based_pcb_output) . For example, if the Top Overlay is displayed in the Design View and the Top Overlay is configured to display tracks in Draft mode for that output in the Output Job, then the Top Overlay tracks in the Design View will also present in Draft mode.
Note that Design Views are not included in Gerber or ODB++ output.
Once a Design View has been placed in the design space, you can interactively adjust the position, scale, size and focus of the View.
Change the position – Click+Drag the Design View object to a new location on the PCB design space.
Adjusting the Scale – click once to select the Design View then Click+Drag on a corner handle to scale the Design View up (drag out) or down (drag in).
Adjusting the View Size – click once to select the Design View then Ctrl+Click+Drag on a corner handle to resize the Design View.
Changing the Focus – Ctrl+Click+ Drag anywhere within the Design View to slide the currently viewed area around within the Design View window.
[![Ctrl+Click+Drag to slide and adjust the area currently being viewed in the Design View.](../../../reference-pics/Pcb_Obj-DesignView_Adjust_View_Area.webp)](../../../reference-pics/Pcb_Obj-DesignView_Adjust_View_Area.webp)
**Ctrl+Click+Drag** to slide and adjust the area currently being viewed in the Design View.
**Design View Properties**
[![The Design View mode of the Properties panel.](../../../reference-pics/Design_View_Properties.webp)](../../../reference-pics/Design_View_Properties.webp)
The **Design View** mode of the *Properties* panel.
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y) - the current X and Y locations of the Design View reference point.
## Properties
This document - select to specify the properties for the currently active document.
Specify document - select to specify the properties for a different document. When selected, click in the Document field then browse for the desired document.
Document - click to search for and select the desired document when Specify document is selected.
Mirrored - click to enable a flipped (mirrored) image of the board area in the Design View.
Scale - click to define the object size as a multiplying factor.
Title - enter the title of the Design View.
Text Height - enter the Design View's title text height.
Font - use the drop-down to select the desired font for the title. Use the color box to open a color chooser for the title text. Note that the color must contrast the design space background color for visibility.
Define - click to return to the design space with a cross-hair cursor then use click-drag to define the rectangular region of the view.
## Layers
This region provides a list of all board layers that can be configured to show specific layers in the Design View.
Name - the name of the layer. Use the or icon to show or hide (respectively) the listed layer in the Design View.
Type - the layer type.
## OLE Object
![A placed sequence of OLE objects – an image, spreadsheet cells and word document text (top to bottom)](../../../reference-pics/PCB_OLE-PlacePaste.webp)
A placed sequence of OLE objects – an image, spreadsheet cells and word document text (top to bottom)
Object Linking and Embedding (OLE) technology in the PCB editor allows data supplied by Windows OLE applications to be embedded in a PCB design while actively linking back to the source application. In many cases, this allows the embedded PCB data to be edited from within the application that created it.
Typical OLE objects that might be placed in a PCB document include common Excel documents, Word documents, or graphics objects from a suitable OLE image application. The supported file types include universal formats such as CSV and XLS format spreadsheets, DOC and RTF word documents, and BMP image files.
OLE objects are available for placement/embedding in the PCB Editor. After launching the **Place » Object From File** command, choose the desired file from the *Choose File* dialog then click to place the object in the design space.
Altium’s Smart Paste capability also allows a selection in an OLE application to be copied and pasted ( **Edit » Paste** ) into the PCB document as an OLE object. The text paste option ( **Edit » Paste Text** ) can be used to strip the text elements from an OLE object if required. These will be placed as PCB text objects.
Once placed, embedded objects can be proportionally scaled by clicking, holding and dragging their selection handles. With text-based objects such as Word and Excel documents, the embedded text is automatically scaled in size and thickness to suit the new dimensions.
An OLE Object also can be converted to a collection of free primitive objects using the Tools » Convert » Explode OLE Object to Free Primitives command. This will break the object into appropriate Regions and/or Text objects.
A convert to free primitives option is also offered if the matching OLE application cannot be found when attempting to edit an OLE Object.
**OLE Object Properties**
[![The OLE Object mode of the Properties panel.](../../../reference-pics/OLE_Object_Properties1_AD18.webp)](../../../reference-pics/OLE_Object_Properties1_AD18.webp)
The **OLE Object** mode of the *Properties* panel.
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y) - the current X (horizontal) coordinate and current Y (vertical) coordinate of the reference point of the object relative to the current design space origin. Edit to change the position of the object.
Rotation - the object's angle of rotation (in degrees), measured counterclockwise from zero (the 3 o'clock horizontal). Edit to change the rotation of the object. Minimum angular resolution is 0.001°.
## Properties
Layer - the layer to which the object is currently assigned. Use the drop-down to select a different layer.
Edit Data - click to open the object (in the associated application) and make any required edits. After making the edits and closing the associated application, in the Properties panel, click Save to save the edits or Cancel .
## Dimensions
The PCB and PCB Library editors include a range of dimensioning tools to cater to different design requirements.
[![](../../../reference-pics/PCB_Dimensions_Objects_AD23.webp)](../../../reference-pics/PCB_Dimensions_Objects_AD23.webp)
| Dimension Object | Description |
|---|---|
| Angular Dimension | Allows for the dimensioning of angular distances. |
| Baseline Dimension | Allows for the dimensioning of a linear distance of a collection of references, relative to a single base reference. The first point chosen is the 'base'. All subsequent points are relative to this first point. The dimension value in each case is therefore the distance between each reference point and the 'base', measured in the default units. The references may be tracks, arcs, pads, vias, text, fills, polygons, or components. |
| Center Dimension | Allows for the center of an arc or circle to be marked. |
| Leader Dimension | Allows for the labeling of an object, point or area. There are three types of leader available: Automatic, Round and Square, which reflect the label text either being encapsulated in a circle or square or not at all. The pointer can be an arrow or a dot. |
| Linear Dimension | Allows for the dimensioning of a linear distance. The dimension value is the distance between the start and end markers (reference points selected by the user) measured in the default units. The references may be objects (tracks, arcs, pads, vias, text, fills, polygons, or components) or points in free space. |
| Linear Diameter Dimension | Allows for the dimensioning of an arc or circle with respect to the diameter, rather than the radius. The dimension can be placed either internally or externally. |
| Ordinate Dimension | Allows for the dimensioning of a linear distance of a collection of objects relative to a single reference object. The first object chosen is the 'base'. All subsequent objects are relative to this first object. The dimension value in each case is, therefore, the distance between each reference object and the 'base' measured in the default units. The references may be tracks, arcs, pads, vias, text, fills, polygons, or components. |
| Radial Dimension | Allows for the dimensioning of a radius with respect to an arc or circle. The dimension can be placed either internally or externally. |
| Radial Diameter Dimension | Allows for the dimensioning of an arc or circle with respect to the diameter, rather than the radius. The dimension can be placed either internally or externally, in relation to the circumference of the arc/circle. |
| Standard Dimension | Places dimensioning information on the current PCB layer. The dimension value is the distance between the start and end markers measured in the default units. The Standard Dimension is considered a legacy dimensioning tool, superseded with the enhanced functionality provided by the linear and other dimension objects. |
Dimensions placed in a component footprint in the PCB Library editor are not transferred to the PCB editor when that footprint is used on a board.
Dimension objects are available in the **Place » Dimension** sub-menu of the main menus. When dimensioning an object, anchor points become available to you that highlight where the dimension can be attached. The Status bar displays information about the actions needed for each step throughout the process. The point nearest the cursor will be the one used and where the dimension will attach if you proceed to click or press **Enter** .
Use the editor's unified cursor-snap system for precise placement. Refer to the
Working with the Cursor-Snap System
page to learn more.
Examples of placing some dimensions are shown in the video below.
Additional actions that can be performed during placement are:
Press the + and - keys (on the numeric keypad) to cycle forward and backward through all visible layers in the design respectively – to change placement layer quickly.
When placing a Baseline, Center, Linear Diameter, Linear or Ordinate Dimension, press Spacebar to rotate the dimension counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in accordance with the value for the Rotation Step defined on the PCB Editor – General page of the Preferences dialog.
When placing a Standard Dimension, press the L key to flip the dimension to the other side of the board – note that this is only possible prior to anchoring the dimension's start point.
A dimension's value (where applicable) automatically updates as its start or end points are moved. Likewise, if the position of an object that a reference point of the dimension is anchored to is changed, the dimension will update and expand/contract to reflect this. For a radius/diameter-based dimension, the value automatically updates as the diameter of the reference arc or circle changes.
When the reference or references to which a dimension object is attached are deleted, a dialog will open asking whether the dimension should also be deleted. If the dimension is not deleted, it remains in the design space, but non-referenced.
A dimension object can be moved in the following ways:
Selecting both the dimension object and the dimensioned object(s). The whole can be dragged to a new location as required.
Selecting a dimensioned object only. The dimension text will follow the object in its alignment plane only. The dimension extensions (or, for a Radial Diameter or Radial Dimension, its pointer and tail) will expand/contract to keep the relationship between dimension and object being dimensioned. For a Center or Leader Dimension, it will move with the object. The segment of the Leader Dimension (between the arrow/dot and the first defined elbow) will expand/contract to keep the relationship between the dimension and the object being dimensioned.
Selecting the dimension object only. It is important to note that the dimension cannot be moved on its own if it is referenced by a design object. To move the dimension only, it must first be detached from the object(s) it is dimensioning.
When a dimension object is selected, editing handles are available with which you can edit the placed dimension object directly in the design space by changing properties such as the position of its text and its reference points graphically. Examples of editing handles for some dimensions are shown below.
| ❯ ❮ 1 Javascript ID: PCB_Dimensions_Handles |
|---|
| When a linear dimension object is selected, the following editing handles are available: Click & drag A or B to adjust the dimension text position and extension line length. Click & drag C or D to move the start or end reference points of the dimension. When an angular dimension object is selected, the following editing handles are available: Click & drag A or B to change the position of the dimension text and extension line length. Click & drag C or E to detach the dimension from the first reference object. Click & drag D or F to detach the dimension from the second reference object. When a radial dimension object is selected, the following editing handles are available: Click & drag A to adjust the dimension text position relative to the 'tail' of the arrow pointer. Click & drag B to adjust the position of the arrow pointer around the circumference of the circle or arc. Click & drag C to move the start point of the dimension. If the dimension text is placed within the circumference of the arc or circle, only two of the three editing handles will be available for use – A and C . Editing handle A will assume the additional role of editing handle B . When an ordinate dimension object is selected, the following editing handles are available. Click & drag handle A to move the dimension text. Click & drag the handles at B to move that reference individually with respect to the base. |
Handles on (or nearest to) the object(s) being dimensioned (for example, **C** and **D** for a Linear Dimension or **C** & **E** and **D** & **F** for an Angular Dimension, as shown above) allow for redefinable references – once the dimension is detached from a reference object, it becomes non-referenced and can be moved for attachment to a different reference point or object. As you drag any of the editing handles of a non-referenced Linear, Ordinate or Baseline Dimension, it may be rotated.
### Properties of Dimension Objects
Dimensions have a range of configuration options, offering a high-level of customization of the arrows and text. Open the *Properties* panel for one or more selected dimension objects to edit their properties.
| Property | Applies To Objects | Description |
|---|---|---|
| Style |  |  |
| Width | All, except for Center and Ordinate Dimensions | The current dimension line width. |
| Width (in the Extension Line region) | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension | The current width for the dimension extension lines. |
| Gap | Angular Dimension Baseline Dimension Leader Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension | For a Leader Dimension, this is the current gap value, which is the distance between the leader dimension arrow/dot and the object/point with which the leader is associated. For other dimensions, this is the distance between a dimension extension line and the object being dimensioned. |
| Offset | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension | The current arrow line offset with respect to the dimension extension line. |
| Text Gap | All, except for Center and Standard Dimensions | For a Leader Dimension, this is the current gap between the dimension text and the last 'leg' of the leader line. When the Leader Shape for a Leader Dimension is set to Round or Square , this becomes the gap between the dimension text and the right-hand edge of the encapsulating shape. In this case, increasing the gap will actually bring the text closer to the end of the leader line. For other dimensions, this is the current gap to the left and right of the dimension value text. |
| Leader Shape | Leader Dimension | Use the drop-down to determine which shape is used to encapsulate the dimension text. Available options are Automatic , Round , and Square . If Round or Square are selected, enter the desired Size . |
| Arrow Style | Leader Dimension | Use the drop-down to select the desired leader style. Choices are Arrow or Dot . Enter the desired Size . |
| Height | Standard Dimension | The current extension line height. |
| Arrow Size | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Radial Dimension Radial Diameter Dimension | The current arrowhead size. The size is measured as the distance between the arrow tip and the end of the arrow 'legs'. |
| Arrow Length | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Radial Dimension Radial Diameter Dimension | The current arrow length. Note that the value entered into this field is applied only when the Arrow Position (in the Properties region) is set to Outside . |
| Properties |  |  |
| Text | Leader Dimension | Enter the desired text. |
| Layer | All | The layer to which the dimension is currently assigned. Use the drop-down to select the desired layer. Dimensions can be assigned to any available layer. |
| Text Position | All, except for Center and Standard Dimensions | The current position of the dimension text. Use the associated drop-down list to choose one of the following options (the set of available options depends on the dimension object type): Automatic – the dimension text will be placed in the most appropriate location with respect to the dimension so that the text itself is always readable. Aligned - Center – the dimension text will be aligned to the center of the dimension line. Aligned - Top – the dimension text will be aligned above the dimension line and centered. Aligned - Bottom – the dimension text will be aligned below the dimension line and centered. Aligned - Right – the dimension text will be aligned to the right of the dimension line (outside of the extension line). Aligned - Left : For an Angular, Baseline, Linear, Linear Diameter, or Radial Diameter Dimension, the dimension text will be aligned to the left of the dimension line (outside of the extension line). For a Leader Dimension, the dimension text will be aligned with the angle of the last 'leg' of the leader line. For an Ordinate or Radial Dimension, the dimension text will be aligned with the angle of the dimension line. Aligned - Inside Right – the dimension text will be aligned to the right of the dimension line (inside the extension line). Aligned - Inside Left – the dimension text will be aligned to the left of the dimension line (inside the extension line). Unidirectional : For an Angular, Baseline, Linear, Linear Diameter, or Radial Diameter Dimension, the dimension text will be aligned to the center of the dimension line but will remain horizontal regardless of the dimension alignment angle. For a Leader Dimension, Ordinate, or Radial Dimension, the dimension text will remain horizontal regardless of the dimension alignment angle. Manual – the dimension text will be available for manual placement directly in the design space. |
| Arrow Position | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Radial Dimension Radial Diameter Dimension | The current position of the dimension arrows. The available options are: Inside – arrows will be positioned inside the dimension's extension lines (pointing outwards). Outside – arrows will be positioned outside the dimension's extension lines (pointing inwards). |
| Angular Step | Radial Diameter Dimension | The current angular step setting for the dimension. This is the rotation step used when placing the arrow portion of the dimension. Moving the arrow around the circle or arc during placement of the dimension, the number and position of possible places to anchor the dimension are determined by this angular step value. |
| Text Height | All, except for Center Dimension | The current height of the dimension text characters. The character width used to display or print the text is automatically proportioned to this height. A minimum height of 36mil ( 0.9mm ) will allow the text to be legibly photo-plotted. |
| Rotation | Center Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension | The angle of alignment of the dimension, measured counterclockwise in degrees from the horizontal. |
| Size | Center Dimension | The current length of the dimension's crosshair lines (or the diameter of the encompassing circle). |
| Font Type | All, except for Center Dimension | TrueType – use the drop-down field to choose the required TrueType font. The drop-down list is populated with TrueType and OpenType (a superset of TrueType) fonts found in the \Windows\Fonts folder. Note that the list will only include entries for detected (and uniquely named) root fonts. Use the B ( bold ) and I ( Italic ) options to add emphasis to the text. Learn more about True Type Font Support . The use of TrueType fonts in PCB documents will result in more complex Gerber outputs. Stroke – stroke-based fonts are built into the software and cannot be changed. All three fonts have the full IBM extended ASCII character set that supports English and other European languages. Font – use the drop-down to choose the required Stroke font. Available options are Default , Serif , and Sans Serif . The Default style is a simple vector font that supports pen plotting and vector photo-plotting. The Sans Serif and Serif fonts are more complex and will slow down vector output generation, such as Gerber. Stroke Width – the current stroke width. |
| Units |  |  |
| Primary Units | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension Radial Dimension Radial Diameter Dimension | The current unit that is selected for the calculation and display of the dimension value. For an Angular Dimension, choose either Degrees (display the dimension value in Degrees/Minutes/Seconds) or Radians . For other applicable dimensions, choose either Mils , Millimeters , Inches , Centimeters , or Automatic . The Automatic setting follows the actual measurement unit employed for the board as determined by the Units setting in the Other region of the Properties panel for the board (when no object is selected in the design space). |
| Value Precision | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension Radial Dimension Radial Diameter Dimension | The current setting for the number of decimal places to the right of the decimal point for which the dimension will be displayed. |
| Value |  |  |
| Format | All, except for Center and Leader Dimensions | The current setting for the format of the dimension text. Use the associated drop-down to change the format as required. The options listed will depend on the chosen Unit and present based on the actual value for the current dimension. In generic terms, the available options are (the set of available options depends on the dimension object type): None – no dimension text is displayed. Value Only – no units are displayed, only the dimension value (e.g., 600.00 , ø 600.00 or 45 ). Value and Unit – units are displayed after the dimension value (e.g., 600.00mil or ø 600.00mil ). Value and Bracketed Unit – units are displayed in brackets after the dimension value (e.g., 600.00 (mil) or ø 600.00 (mil) ). Degrees Only – units of degrees are displayed after the dimension value (e.g., 45° ). Degrees/Minutes – units of degrees and minutes are displayed after the dimension value (e.g., 45°12' ). Degrees/Minutes/Seconds – units of degrees/minutes/seconds are displayed after the dimension value (e.g., 45°12'0.61" ). When a Linear Diameter or Radial Diameter Dimension is selected, the fixed prefix of ø is also displayed for all formats other than None . When the chosen unit is Radians for the selected Angular Dimension, the available options are None and Value Only . |
| Prefix | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension Radial Dimension Radial Diameter Dimension | The prefix to the dimension value. For a Linear Diameter or Radial Diameter Dimension, this field is fixed with the character ø . |
| Suffix | Angular Dimension Baseline Dimension Linear Dimension Linear Diameter Dimension Ordinate Dimension Radial Dimension Radial Diameter Dimension | The suffix to the dimension value. |
| Sample | All, except for Center and Leader Dimensions | This field presents a sample of how the dimension text will appear in accordance with the specified Format and any defined Prefix and/or Suffix . |
| Start point (X/Y) | Standard Dimension | The start point of the dimension for X (first value) and Y (second value). |
| End point (X/Y) | Standard Dimension | The end point of the dimension for X (first value) and Y (second value). |
### Converting Dimensions to Primitives
Dimensions are group design objects, i.e. they are comprised of one or more string and track segments. A dimension can be converted to its constituent primitive objects using the **Tools » Convert » Explode Dimension to Free Primitives** command.
Although there is no actual command to regroup an exploded dimension, you can use the Undo command to achieve this.
The Tools » Convert sub-menu of the main menus also includes the Explode Coordinate to Free Primitives command. While Coordinate objects cannot be placed in current versions of Altium Designer, you can use this command to convert a Coordinate object placed in a design created in a previous version to its original set of primitives.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.