# Defining Bending Lines - Standard Mode

_Source: https://www.altium.com/documentation/altium-designer/pcb/rigid-flex-design/standard/defining-bending-lines_

There are two rigid-flex design modes available in Altium's PCB design software. The original, or standard mode, referred to as Rigid-Flex, supports simple rigid-flex designs. If your design has more complex rigid-flex requirements, such as overlapping flex regions, then you need the Advanced Rigid-Flex mode (also known as rigid-flex 2.0). The mode is chosen in **Tools** menu in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) .
![](../../../../../reference-pics/LSM_RF_Selection.webp)
The fundamental difference between the modes is that in the original mode, the board shape is split into separate board regions by placing a Split Line, and that Split Line remains as an object defining where one board region ends and another begins. In the Advanced mode each board region is placed separately, or if a larger region is Sliced it becomes two separate region objects. In the Advanced mode, the edges of adjacent board regions define where those two regions meet, not the presence of a Split Line. Because of this difference, there is no Split Line object when the board is in the Advanced Rigid-Flex mode.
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
To define how a flex board should bend, you place one or more Bending Lines. The Bending Line defines where on the surface of the flex region that the bend is to take place. The Bending Line also defines the angle and radius of the bend as well as the width of the strip of board surface that is being bent. Bending Lines are placed and edited with the PCB editor in *Board Planning Mode* ( **View » Board Planning Mode** , or press the **1** shortcut).
A Bending Line can only be placed on a region that is configured as a **Flex** region in the *Layer Stack Manager* .
A Bending Line is placed over the flexible region and configured so the board can fold 180 degrees. This video demonstrates placing a Bending Line in Standard Rigid-Flex mode.
## Placing a Bending Line
To place a Bending Line:
1. Select **View » Board Planning Mode** or press the **1** shortcut to enter *Board Planning Mode* .
2. Bending lines are placed on the Multi-Layer. If the **Mutli-Layer** tab is not visible at the bottom of the editing space, enable the layer in the *View Configuration* panel ( **L** shortcut to display the panel).
3. Select the **Design » Define Bending Line** command.
4. Click inside the board region where the Bending Line is to be placed, one end of the line will attach to the edge of the region closest to the click location, the other end will attach to the cursor.
5. Position the second end in the required location then click once to place it.
6. You remain in Bending Line placement mode, ready to place another Bending Line if required. If not, right-click or press **Esc** to exit Bending Line placement mode.
The *PCB* panel in **Layer Stack Regions** mode displays **Bending Lines** data. Double-click on an entry to open the Bending Line dialog .
![Three Bending Lines have been placed on this flex board region. The width of the orange strip is the Affected area width.](../../../../../reference-pics/BoardRegions_BendingLineDlg_AD19_0.webp)
Three Bending Lines have been placed on this flex board region. The width of the orange strip is the **Affected area width** .
When a board region is set to use a Flex layer stack, a Bending Line is automatically added vertically down its geometric center. Remove or reposition and configure this Bending Line as required.
## Moving a Bending Line
To modify the location of an existing Bending Line:
1. Select View » Board Planning Mode (or press the 1 shortcut) to enter Board Planning Mode .
2. Click once to select the Board Region the contains the Bending Line. The handles for all bending lines within that region will be displayed.
3. To relocate the end of a line, click, hold and drag the node to the required location on the perimeter of the board region outline. The cursor will be constrained to the current snap grid and/or existing design objects.
4. The bend location will be redefined by the Bending Line's new position.
![Select and drag a Bending Line end node to change bend's positioning on the board.](../../../../../reference-pics/PCB_Obj-BendingLine_Edit_Bending_Line.webp)
Select and drag a Bending Line end node to change bend's positioning on the board.
## Precisely Locating a Bending Line
When a Bending Line is moved, the handle will snap to locations on the current Snap Grid. As it is moved, it can also be snapped to existing design objects, such as lines on a mechanical layer. The image below shows a Bending Line handle being positioned on the end of a line on layer Mechanical 2 (highlighted by the number 1). Note that the mechanical layer must be the active design layer for the snap behavior to work.
![The number 1 refers to a Bending Line handle being snapped to a line on Mechanical 2; note that this layer is the active layer.](../../../../../reference-pics/Position_Bending_Line1.webp)
The number 1 refers to a Bending Line handle being snapped to a line on Mechanical 2; note that this layer is the active layer.
To show the above process in more detail, the images below show the construction lines that have been placed on Mechanical 2 in *2D Layout Mode* that accurately define upper and lower reference points that can be used to place a 45 degree Bending Line.
![The board in 2D Layout Mode showing the construction lines to help accurately place the diagonal Bending Lines.](../../../../../reference-pics/PositionBendLine1.webp) The board in *2D Layout Mode* showing the construction lines to help accurately place the diagonal Bending Lines.
![The board in Board Planing Mode showing the diagonal Bending Lines that were snapped to the construction lines on Mechanical 2.](../../../../../reference-pics/PositionBendLine2.webp) The board in *Board Planing Mode* showing the diagonal Bending Lines that were snapped to the construction lines on Mechanical 2.
## Removing a Bending Line
To remove a Bending Line:
1. Select View » Board Planning Mode (or press the 1 shortcut) to enter Board Planning Mode .
2. Click and hold one of its end points then press the Delete key. Alternatively, select and delete a bending line entry in the PCB panel Bending Lines region.
When a board region is set to use a Flex layer stack, a Bending Line is automatically added, vertically down its geometric center. Remove, or reposition and configure this Bending Line as required.
## Configuring the Bending Line Properties
Board regions, Split Lines and Bending Lines are examined and edited in *Board Planning Mode* (press **1** ). Bending Lines can be edited interactively in the design space or they can be edited via the *PCB* panel when it is set to **Layer Stack Regions** mode. To display the panel, click the **Panels** button at the bottom-right of Altium Designer, then select **PCB** from the menu. In the panel, select **Layer Stack Regions** in the drop-down at the top of the panel. In this mode, the panel shows:
The available board layer stacks in the Layer Stacks region.
The Regions assigned to those stacks in the Stackup Regions region.
The Bending Lines defined in the selected Region in the Bending Lines region.
When entering *Board Planning Mode* , the *PCB* panel will automatically be configured to **Layer Stack Regions** mode.
To edit the properties of a Bending Line in the *PCB* panel:
1. Bending Lines can be edited in either 2D Layout Mode (press 2 ) or Board Planning Mode (press 1 ).
2. Enable the Select box at the top of the panel.
3. Select the Board Region that contains the Bending Line in the Stackup Regions area in the PCB panel.
4. Select the Bending Line from the list in the panel's Bending Lines region. The bending line will be highlighted (selected) on the board if the PCB panel's Select option is enabled. A Bending Line entry can also be deleted from the Bending Lines region.
5. Double-click on the Bending Line entry in the **Bending Lines** region to open the *Bending Line* dialog as shown in the image below. [![](../../../../../reference-pics/PCB_Panel_BendingLine.webp)](../../../../../reference-pics/PCB_Panel_BendingLine.webp)
6. In the Bending Line dialog, edit two of the first three properties, for example the Radius (the distance away from the bend surface that the bending center-point is located) and the Bending Angle (the angle that the surface of the flex region is to bend). The third property - Affected area width (the width of surface area that will be bent for the given Radius and Bending Angle ) - will be calculated automatically (more on this below). Note that each Bending Line's Affected area width is displayed as an orange shaded region.
7. In the Bending Line dialog, set the Fold Index as required to define the sequence that the bends are folded when the Fold State slider in the PCB panel or View » Fold/Unfold command is used, which are used to fold the board in 3D mode. The bend with the lowest value is applied first, through to the highest value.
One board region must have the **3D Locked** checkbox enabled in the *Board Region* dialog to define the physical ground reference for the 3D display mode (where Z = 0). If this is not done, the **Affected area width** for each defined Bending Line will not be displayed.
The *Bending Line* dialog can also be accessed by pressing **Tab** while placing or moving a Bending Line handle, or by double-clicking on a Bending Line handle.
## Summary of Defining Bends
A bending Line is a linear object that is placed across a region to define the location, radius and angle of the bend that is to be applied to that flex region of the board.
Defining a Bending Line:
Bending Lines are placed in Board Planning Mode ( 1 shortcut).
To place a Bending Line, run the Design » Define Bending Line command.
Place the Bending Line across the flexible board Region. It is not necessary to precisely touch each edge of the region with the start and end of the Bending Line, the software will automatically extend it (if too short) or reduce it (if too long). At least one end of the Bending Line must touch or pass over the edge of the Region.
To edit the properties of a Bending Line, click anywhere within the region to display the verticies for all Bending Lines within that region, then:
 
 
D
o
u
b
l
e
-
c
l
i
c
k
 
o
n
 
t
h
e
 
v
e
r
t
e
x
 
o
f
 
a
 
B
e
n
d
i
n
g
 
L
i
n
e
 
t
o
 
o
p
e
n
 
t
h
e
 
B
e
n
d
i
n
g
 
L
i
n
e
 
d
i
a
l
o
g
 
,
 
o
r
 
 
D
i
s
p
l
a
y
 
t
h
e
 
P
C
B
 
p
a
n
e
l
 
a
n
d
 
s
e
t
 
i
t
 
t
o
 
L
a
y
e
r
 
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
 
m
o
d
e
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
 
e
x
a
m
i
n
e
 
a
n
d
 
e
d
i
t
 
t
h
e
 
R
e
g
i
o
n
s
 
a
n
d
 
B
e
n
d
i
n
g
 
L
i
n
e
s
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
i
n
g
 
A
n
g
l
e
 
a
n
d
 
t
h
e
 
b
e
n
d
 
R
a
d
i
u
s
 
a
n
d
 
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
To move a Bending Line, click and drag on each vertex.
A Bending Line can be removed by clicking and holding on one of the vertices, then pressing Delete on the keyboard.
Bending Lines cannot be applied to the edge of a board cutout. If your board requires this, switch to Rigid-Flex Advanced mode.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.