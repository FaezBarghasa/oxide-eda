# Placing Components and Routing the Board

_Source: https://www.altium.com/documentation/altium-designer/tutorial/component-placement-routing-board_

It is time to position the components in suitable locations on the board and then route it.
## Positioning the Components on the PCB
*Main page:* [Component Placement](/documentation/altium-designer/pcb/placing-components)
There is a saying that PCB design is 90% placement and 10% routing. While you could argue about the percentage of each, it is generally accepted that good component placement is critical for good board design. Keep in mind that you may need to also tune the placement as you route.
To move a component, `Click, Hold&Drag` to move the component to the required location, rotate it with the `Spacebar` (in increments of 90º counterclockwise), then release the mouse button to place it. The connection lines are automatically reoptimized as you move a component. Use them to help orient and position the components to reduce the number of connection line cross-overs.
Once you have placed the components, the PCB should look like the image below.
[![Components have been positioned on the board, ready for routing.](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_ComponentsPlaced_AD24.webp)](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_ComponentsPlaced_AD24.webp)
Components have been positioned on the board, ready for routing.
1. Zoom to display the board and the component.
2. The components will be positioned on the current snap grid. For a simple design such as this, there are no specific design requirements that dictate what placement grid should be used. As the designer, you decide what a suitable placement grid would be. To simplify the process of positioning the components, you can work with a large placement grid. Check the Status Bar to confirm that the **Snap Grid** is set to 1 mm. Use the **View » Grids » Set Global Snap Grid** command from the main menus if required. ![](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_ComponentPlacement_Grid_AD24.webp)
3. To place connector P1:
  1. Position the cursor over the middle of the outline of the connector and use `Click, Hold&Drag` . The cursor will change to a crosshair and jump to the center of the nearest pad of the component.
  2. While continuing to hold down the mouse button, move the mouse to drag the component. Note how the connection lines drag with the component.
  3. Press the `Spacebar` to rotate the component if required, and position the component towards the left-hand side of the board as shown in the image above.
  4. When the connector component is in position, release the mouse button to drop it into place.
4. Reposition the remaining components, using the image above as a guide. Use the `Spacebar` to rotate components as you drag them so that the connection lines are as shown in the image.
5. Reposition the component designators. This can be done in a similar fashion. Use `Click, Hold&Drag` to move the text and press the `Spacebar` to rotate it. Alternatively, use the **Autoposition** option in the *Properties* panel when the designator(s) are selected in the design space ( ![](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_Designator_Location_AD24.webp) ).
6. Save the PCB document locally by right-clicking its entry in the *Projects* panel and selecting **Save** from the context menu.
With the components positioned, it is time to do some routing!
## Interactively Routing the Board
*Main page:* [Interactive Routing](/documentation/altium-designer/pcb/routing/interactive)
In this part of the tutorial, you will route the board.
Routing is the process of laying tracks and vias on the board to connect the component pins. The PCB editor makes this job easy by providing sophisticated interactive routing tools. These tools help maximize routing efficiency and flexibility in an intuitive way, including cursor guidance for track placement, single-click routing of the connection, pushing obstacles, and automatically following existing connections, all in accordance with applicable design constraints.
**Notes on Interactive Routing**
Use the [PCB Editor – Interactive Routing page](/documentation/altium-designer/preferences/pcb-editor#interactive_routing) of the *Preferences* dialog to configure the interactive routing options.
To start interactive routing, select the **Route » Interactive Routing** command from the main menus (shortcut: `Ctrl+W` ), then click a net object (e.g., pad).
Move the cursor to see routes following the cursor. Routes on a PCB are made from a series of straight segments and/or arcs. Each time there is a change of direction, a new track/arc begins.
Click to place hatched track segments. Placed segments are shown as solid.
When you click on the destination pad to finish a route, the cursor is released from the current route. You will remain in interactive routing mode, ready to select the next connection to be routed.
As you place tracks on the board, use connection lines to guide you.
Useful shortcuts during routing: Refer to the [PCB Editor & PCB Footprint Editor Shortcuts](/documentation/altium-designer/shortcut-keys/pcb-editors#interactive_routing_shortcuts) page to learn more.
 
 
`
S
h
i
f
t
+
F
1
`
 
–
 
p
o
p
 
u
p
 
a
 
m
e
n
u
 
o
f
 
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
 
s
h
o
r
t
c
u
t
s
.
 
M
o
s
t
 
s
e
t
t
i
n
g
s
 
c
a
n
 
b
e
 
c
h
a
n
g
e
d
 
o
n
 
t
h
e
 
f
l
y
 
b
y
 
p
r
e
s
s
i
n
g
 
t
h
e
 
a
p
p
r
o
p
r
i
a
t
e
 
s
h
o
r
t
c
u
t
 
o
r
 
s
e
l
e
c
t
i
n
g
 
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
.
 
 
`
T
a
b
`
 
–
 
o
p
e
n
 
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
 
r
o
u
t
i
n
g
 
s
e
t
t
i
n
g
s
.
 
 
`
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
`
 
–
 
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
 
v
a
r
i
o
u
s
 
t
r
a
c
k
 
c
o
r
n
e
r
 
m
o
d
e
s
.
 
 
`
S
p
a
c
e
b
a
r
`
 
–
 
t
o
g
g
l
e
 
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
 
c
o
r
n
e
r
 
d
i
r
e
c
t
i
o
n
.
 
 
`
S
h
i
f
t
+
R
`
 
–
 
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
 
r
o
u
t
i
n
g
 
c
o
n
f
l
i
c
t
 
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
 
m
o
d
e
s
 
a
s
 
y
o
u
 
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
 
r
o
u
t
e
.
 
 
`
3
`
 
–
 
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
 
r
o
u
t
i
n
g
 
w
i
d
t
h
 
c
h
o
i
c
e
s
:
 
R
u
l
e
 
M
i
n
i
m
u
m
 
/
 
R
u
l
e
 
P
r
e
f
e
r
r
e
d
 
/
 
R
u
l
e
 
M
a
x
i
m
u
m
 
/
 
U
s
e
r
 
C
h
o
i
c
e
.
 
 
`
*
`
 
(
o
n
 
t
h
e
 
n
u
m
e
r
i
c
 
k
e
y
p
a
d
)
 
o
r
 
`
C
t
r
l
+
S
h
i
f
t
+
M
o
u
s
e
 
W
h
e
e
l
`
 
–
 
s
w
i
t
c
h
 
t
o
 
t
h
e
 
n
e
x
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
 
s
i
g
n
a
l
 
l
a
y
e
r
.
 
A
 
v
i
a
 
i
s
 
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
d
d
e
d
 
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
 
v
i
a
 
s
t
y
l
e
 
c
o
n
s
t
r
a
i
n
t
.
 
 
`
B
a
c
k
s
p
a
c
e
`
 
–
 
r
i
p
 
u
p
 
t
h
e
 
l
a
s
t
-
p
l
a
c
e
d
 
s
e
g
m
e
n
t
 
f
o
r
 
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
 
t
h
a
t
 
y
o
u
 
a
r
e
 
c
u
r
r
e
n
t
l
y
 
r
o
u
t
i
n
g
.
 
 
`
C
t
r
l
+
C
l
i
c
k
`
 
–
 
a
u
t
o
-
c
o
m
p
l
e
t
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
 
b
e
i
n
g
 
r
o
u
t
e
d
.
 
A
u
t
o
-
c
o
m
p
l
e
t
e
 
w
i
l
l
 
n
o
t
 
s
u
c
c
e
e
d
 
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
 
u
n
r
e
s
o
l
v
a
b
l
e
 
c
o
n
f
l
i
c
t
s
 
w
i
t
h
 
o
b
s
t
a
c
l
e
s
.
 
 
`
R
i
g
h
t
-
C
l
i
c
k
`
 
–
 
d
r
o
p
 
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
 
a
n
d
 
r
e
m
a
i
n
 
i
n
 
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
 
r
o
u
t
i
n
g
 
m
o
d
e
.
 
`
R
i
g
h
t
-
C
l
i
c
k
`
 
a
g
a
i
n
 
t
o
 
e
x
i
t
 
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
 
r
o
u
t
i
n
g
 
m
o
d
e
.
If it is required to modify an existing route, you can `Click, Hold&Drag` a placed track segment to interactively slide routing across the board.
A video that shows the board being routed. Some connections are finished using `Ctrl+Click` to autocomplete.
1. Before starting to route, configure the interactive routing options in the **PCB Editor – Interactive Routing** page of the *Preferences* dialog. ![](../../../reference-pics/component-placement-routing-board__Tutorial_Preferences_PCBEditor_InteractiveRouting_AD24.webp)
  1. Click the ![](../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp) button at the top of the design space to open the *Preferences* dialog and then expand the **PCB Editor** category in the left tree and select the **Interactive Routing** entry in this category to open the page.
  2. In the **Routing Conflict Resolution** region of the page, set **Current Mode** to **Walkaround Obstacles** .
  3. In the **Interactive Routing Width Sources** region of the page, make sure that the **Track Width Mode** and **Via Size Mode** options are both set to **Rule Preferred** .
  4. Click **OK** to save changes and close the dialog.
2. Set the snap grid to 0.25 mm using the *Snap Grid* dialog ( **View » Grids » Set Global Snap Grid** ).
3. Click on the **Top Layer** tab at the bottom of the design space to make it the active layer, ready to route on. ![](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_ActiveLayer_TopLayer_AD24.webp)
4. Select the **Route » Interactive Routing** command from the main menus (shortcut: `Ctrl+W` ). The cursor will change to a crosshair, indicating you are in interactive routing mode.
5. Position the cursor over the lower pad on connector P1.
6. Click to anchor the first point of the track.
7. Move the cursor below the pad and click to place a vertical segment.
8. Route by clicking to commit track segments, finishing on the lower pad of R2.
9. Continue to route all the connections on the board. The video above shows the board being interactively routed.
10. When you finish routing, save the PCB document locally by right-clicking its entry in the *Projects* panel and selecting **Save** from the context menu.
A powerful feature of Altium Designer is the ability to view your board as a 3-dimensional object. To switch to 3D, run the **View » 3D Layout Mode** command from the main menus (shortcut: `3` ). The board will be displayed as a 3-dimensional object. The tutorial board is shown below.
To navigate a board in 3D, you can use the following controls:
Zooming – `Ctrl+Mouse Wheel`
Panning – `Right-Click, Hold&Drag` .
Rotation – `Shift+Right-Click, Hold&Drag` . Rotational movement of the model is made about the center of a directional sphere that appears at the current cursor position when you press `Shift` .
![](../../../reference-pics/component-placement-routing-board__Tutorial_PCB_3D_DirSphere.webp)
Refer to the [Controlling the 3D View](/documentation/altium-designer/pcb/3d-view) page to learn more.
The PCB design is complete. Now, confirm that the PCB complies with the defined constraints by [verifying the board design](/documentation/altium-designer/tutorial/verifying-board-design) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.