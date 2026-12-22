# Working with Rooms on a PCB

_Source: https://www.altium.com/documentation/altium-designer/pcb/rooms_

## Summary
![](../../../reference-pics/Room-object2.webp?VersionId=7XQgbyvV6GbkIX2KoeYowUSWvMiYMDnv) A room is a defined area on one of the PCB surface layers. A room is used to define design requirements within that area of the board, such as: *these components must be in this area* , or, *route these nets this width* , or, *use routing vias of this size* .
A room is placed like other polygonal objects, either as a rectangular shape, or as a polygonal shape.
As well as existing as a named X-Y shape on the board, each room automatically becomes a named Room Definition design constraint ( ![](../../../reference-pics/Constraint-Room-2.webp?VersionId=9pUk7Dg0IZIiw5cni9fLp6.ma9td.wB4) ). The settings in the Room Definition constraint define: the *objects* that the room applies to, if those objects are to be kept *inside or outside* of the room, and the *layer* the room is applied on.
Beyond the simple, *keep these objects in (or out)* requirement that the Room Definition constraint specifies directly, the room can also be used to define an area of the board where other design constraints are applied. For example, the routing under a BGA might need to be a specific width ( [![](../../../reference-pics/Constraint-Width_Room-2.webp?VersionId=qfmFcb0z_lPuR.WfIy0Z5o1tZydcjHJD)](../../../reference-pics/Constraint-Width_Room-2.webp?VersionId=qfmFcb0z_lPuR.WfIy0Z5o1tZydcjHJD) ) , or, the differential pair routing under a BGA might require a specific impedance profile to be applied ( [![](../../../reference-pics/Constraint-DiffPair_Class_Room-2.webp?VersionId=oTd_UMEdfFEslUxBajZLkLHpjohnmLoo)](../../../reference-pics/Constraint-DiffPair_Class_Room-2.webp?VersionId=oTd_UMEdfFEslUxBajZLkLHpjohnmLoo) ).
## Availability
Rooms are only available for placement/creation in the PCB Editor. Use the following methods to create rooms:
Select the required command from the **Design » Rooms** submenu, then either interactively define the room shape (if you selected a **Place** command), or automatically create the room (if you selected a **Create** command).
Add a new **Room Definition** design constraint, then edit the new room constraint, then click the **Define** button to interactively define the shape of the polygonal room.
Create a room based on a (selected) closed outline formed by a set of tracks / arcs, using the **Tools » Convert » Create Room from Selected Primitives** command.
Automatically create rooms during schematic to PCB design synchronization. Learn more about automatically generated rooms (including how to disable them).
For each room that is placed or created, an associated Room Definition design constraint is automatically created. The converse is true too, if you add a new constraint of this type, the corresponding room object will appear in the design space.
## Creating a Room
The procedure used to create a room on the PCB document depends on whether you are interactively placing or creating the room, and which particular method of placement/creation you have chosen to use.
[![Different techniques are available to place or create a room.](../../../reference-pics/Place-complex-room.webp?VersionId=C0GzluQDHVpR82KIamdYTxy9qofH2hxZ)](../../../reference-pics/Place-complex-room.webp?VersionId=C0GzluQDHVpR82KIamdYTxy9qofH2hxZ) Different techniques are available to place or create a room.
**Interactive Room Placement**
Rectangular or polygonal-shaped rooms can be placed on the top or bottom layers of the design. Note that even though they can be placed when any layer is active, the layer they apply to is assigned as part of the Room Definition design constraint.
#### Rectangular Room
![](../../../reference-pics/Room-rectangle.webp?VersionId=IzU9khx16y80QwiPY05.vSguuDnUBXWC)
After launching the **Design » Rooms » Place Rectangular Room** command, the cursor will change to a crosshair, and you will enter room placement mode. Placement is made by performing the following sequence of actions:
1. Click or press **Enter** to anchor the first corner of the room.
2. To edit the properties of the associated [Room Definition constraint](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition) on-the-fly, press the **Tab** key during placement.
3. Move the cursor to adjust the size of the room then click or press **Enter** to anchor the diagonally opposite corner and complete placement of the room.
4. Continue placing further rooms or right-click or press **Esc** to exit placement mode.
A room can be locked to prevent accidentally moving it. To lock a room, double-click on it and enable the **Room Locked** option.
#### Polygonal Room
![](../../../reference-pics/Room-polygonal.webp?VersionId=weoIbo58Z8OA6cPZcw0vX2fxRKD54W9G)
After launching the **Design » Rooms » Place Polygonal Room** command, the cursor will change to a crosshair and you will enter room placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor then click to anchor the starting point for the room.
2. Position the cursor then click to anchor a series of vertex points that define the polygonal shape of the room.
3. After placing the final vertex point, right-click or press **Esc** to complete placement of the room. There is no need to close the polygon since the software will automatically complete the shape by connecting the start point to the final point placed.
4. Continue placing further polygonal rooms or right-click or press **Esc** to exit placement mode.
Press the **Tab** key during placement to access the *Edit Room Definition* dialog, from where you can change properties for the room's associated [Room Definition constraint](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition) on-the-fly (if your design uses the *PCB Rules and Constraints Editor* ). If your design uses the *Constraint Manager* , pressing **Tab** will open the properties in the Constraint Manager once placement is complete. More on this in the Adding a Room Definition Design Constraint section.
While defining the polygonal shape:
 
 
P
r
e
s
s
 
*
*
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
*
*
 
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
 
v
a
r
i
o
u
s
 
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
,
 
a
n
d
 
t
h
e
 
*
*
S
p
a
c
e
b
a
r
*
*
 
t
o
 
t
o
g
g
l
e
 
t
h
e
 
d
i
r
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
 
c
o
r
n
e
r
.
 
 
A
r
c
s
 
c
a
n
 
b
e
 
i
n
c
r
e
a
s
e
d
 
o
r
 
d
e
c
r
e
a
s
e
d
 
i
n
 
r
a
d
i
u
s
 
u
s
i
n
g
 
*
*
S
h
i
f
t
+
.
*
*
 
(
p
e
r
i
o
d
)
 
o
r
 
*
*
S
h
i
f
t
+
,
*
*
 
(
c
o
m
m
a
)
,
 
r
e
s
p
e
c
t
i
v
e
l
y
.
 
 
U
s
e
 
t
h
e
 
*
*
B
a
c
k
s
p
a
c
e
*
*
 
k
e
y
 
w
h
i
l
e
 
i
n
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
 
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
 
l
a
s
t
 
p
l
a
c
e
d
 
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
.
 
R
e
p
e
a
t
e
d
l
y
 
u
s
e
 
t
h
e
 
*
*
B
a
c
k
s
p
a
c
e
*
*
 
k
e
y
 
t
o
 
'
u
n
w
i
n
d
'
 
t
h
e
 
o
u
t
l
i
n
e
 
f
o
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
 
b
a
c
k
 
t
o
 
t
h
e
 
i
n
i
t
i
a
l
 
s
t
a
r
t
i
n
g
 
p
o
i
n
t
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
p
l
a
c
i
n
g
 
a
 
p
o
l
y
g
o
n
a
l
 
s
h
a
p
e
d
 
o
b
j
e
c
t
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
e
d
i
t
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
a
l
-
s
h
a
p
e
d
-
d
e
s
i
g
n
-
o
b
j
e
c
t
s
)
 
.
If the polygonal shape is defined around existing components (completely enclosing their selection rectangles), those components are assigned to that room constraint, as a component class. If no component class already exists, then one is created. Note that this does not occur when a rectangular room is placed.
**Based on Selected Components**
If the components are already positioned on the board and you want to create a new room to suit their placement, use one of the three **Create xxx Room from selected components** commands. Non-orthogonal, orthogonal, and rectangular-shaped rooms can be created automatically using one of these commands, based on the components currently selected in the design space. In each case, the method of creation is the same:
1. Select all of components for which you want to create the room. To select the PCB components from the schematic, run the **Tools » Cross Select Mode** command then select the components on the schematic.
2. In the PCB editor, launch the relevant creation command ( **Design » Rooms » Create xxx Room from selected components** ). A component class will be automatically created that includes the selected components (unless one already exists).
3. The chosen room type is then created, with that room's Room Definition design rule automatically associated with the created component class.
4. The room will be sized accordingly to fit all of the components in the selection, based on the components' selection rectangles.
5. If you click and drag to move that room, all of the components in the associated component class will also move.
[![An orthogonal room is created from the selected PCB components, which were selected from the schematic.](../../../reference-pics/Room-Create_from_selected.webp?VersionId=lFx4XxhBwGT5PiN5.qDiBK6QhSiCKtOd)](../../../reference-pics/Room-Create_from_selected.webp?VersionId=lFx4XxhBwGT5PiN5.qDiBK6QhSiCKtOd) An orthogonal room is created from the selected PCB components, which were selected from the schematic.
**By Adding a Room Definition Design Constraint**
A new room can also be created by defining a new constraint in the *PCB Rule and Constraints Editor* or the *Constraint Manager* .
#### Which approach is being used to Define the Design Constraints?
Altium Designer supports two distinct approaches to defining design constraints: the [Constraint Manager](/documentation/altium-designer/pcb/constraints-editor) and the [PCB Rule and Constraints Editor](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) .
The *PCB Rule and Constraints Editor* was the initial interface developed for defining constraints in the PCB editor. If the *PCB Rule and Constraints Editor* is used, the designer defines: *what objects the constraint (rule) applies to* , and, *how those objects are to be constrained* . This approach is powerful in that it allows the designer to precisely target the objects they want to constrain; it could apply to everything (for example all nets), or zoom right in to a specific object on the board (that pad). This flexible method of targeting the design objects is achieved using a rules engine driven by a [query language](/documentation/altium-designer/pcb/query-functions) .
The *Constraint Manager* brings an object-centric focus to the task of defining the constraints. The designer works from the perspective of the objects, applying the various electrical and physical constraints required for the design, in a spreadsheet-like interface, with the object(s) highlighting in the graphical editor as they are selected in the *Constraint Manager* . This allows the designer to easily configure and examine all of the requirements for an object, for example: this net class, is to be routed at this width, with this clearance, using this routing via, and this polygon connection style. You might also require that net class to be: routed on these layers, with these impedances. This object-centric view is not possible in the *PCB Rule and Constraints Editor* . Ultimately the software converts the object-centric constraints into the same format of rules that is defined in the *PCB Rule and Constraints Editor* , switch to the **All Rules** view when the constraints have been opened from the PCB editor to view them.
The *Constraint Manager* is only available in the PCB design project if the **Constraint Management** option was enabled in the [Create Project dialog](https://www.altium.com/documentation/altium-designer/creating-projects-documents#Creating_a_New_Project_Using_the_Create_Project_Dialog) during project creation ( ![](../../../reference-pics/Dlg-CreateProject-CM.webp?VersionId=tUwj2FxZtsW5XA6fi6yUh8IZSorNckMn) ). If it was not, then the *PCB Rule and Constraints Editor* must be used. To quickly check which approach to design constraint management is used in the current PCB project, open the project's PCB document, click the **Design** menu, and check which command is available: **Constraint Manager** – the *Constraint Manager* is used for this project, or **Rules** – the *PCB Rule and Constraints Editor* dialog is used for this project.
This documentation page shows images of the constraints as they are defined in both the *PCB Rule and Constraints Editor* dialog and the *Constraint Manager* . Note that the terms *constraint* and *rule* are used interchangeably.
#### Adding a New Room Definition Design Constraint
##### In the PCB Rules and Constraints Editor
For each room that is placed or created, an associated Room Definition design constraint is automatically created. The converse is true too, if you add a new rule of this type, the corresponding room object will appear in the design space. Note that the opposite also applies, if you delete a room in the graphical editor the constraint is automatically deleted, or, if you delete the design constraint then the graphical object is deleted.
If the room constraint is being defined from the *PCB Rules and Constraint Editor* , then a default 5-inch by 5-inch room object is created, 1 inch from the Absolute Origin (the bottom left of the editing space). Note that the origin marker displays the user-defined Relative Origin, which can be set anywhere in the editing space.
[![When a new room constraint is added, a default room is defined in the editing space.](../../../reference-pics/Room-DefineFromConstraint.webp?VersionId=CaFBzmOGZ6TTE1PwyHNUiLpSaAcZA4zc)](../../../reference-pics/Room-DefineFromConstraint.webp?VersionId=CaFBzmOGZ6TTE1PwyHNUiLpSaAcZA4zc) When a new room constraint is added, a default room is defined in the editing space.
Once the constraint has been added you can return to the editing space and graphically edit the room . Alternatively, when you are in the **PCB Rules and Constraints Editor** you can edit the room constraint, then click the **Define** button to interactively define the shape. Since a room defines an area on the board, it is more common to interactively place the room and have the design constraint automatically created.
Learn more about how to add a new constraint in the [PCB Rules and Constraints Editor](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) .
##### In the Constraint Manager
To create a new confinement (room) constraint in the *Constraint Manager:* switch to the **All Rules** view, select **Room Definition** in the **Placement** category, then right-click in the Advanced Rules list and select **Add Advanced Rule** from the context menu, as shown below.
[![A new room constraint can be added in the Constraint Manager.](../../../reference-pics/CM-Add-Room-Constraint-2.webp?VersionId=3Xtr1U75PSRhpIcw_TVQWmPuvNgQ6JZP)](../../../reference-pics/CM-Add-Room-Constraint-2.webp?VersionId=3Xtr1U75PSRhpIcw_TVQWmPuvNgQ6JZP) A new room constraint can be added in the Constraint Manager.
At this stage the room object does not exist in the graphical editing space, you must now click the **Define** button (switching you to the PCB editor) and define the shape of the room. Once this has been done, both the room constraint and the room object exist, and the constraints can be saved.
If the room constraint is going to be used to constrain objects to be inside (or outside) that area of the board, the next step is to configure the **Object Match** and other constraint settings at the bottom of the *Constraint Manager* . Read on to learn more about that.
If the room constraint is going to be used as an area definition in another type of constraint, such as the routing width, refer to the Defining Constraints Within a Room section to learn more.
Learn more about how to add a new constraint in the [Constraints Manager](/documentation/altium-designer/pcb/constraints-editor) .
#### What is a Room Constraint?
As stated earlier, a room is a defined area on one of the PCB surface layers, that is used to define design requirements within that area of the board.
All design constraints have two key elements:
*what objects this constraint applies to* ( ![](../../../reference-pics/Rule-Width_Room2-WhatConstrained.webp?VersionId=T2pTrAHOO78GoXpbQ8eei6wk9e07t_.c) ) , and,
*how those objects are to be constrained* ( ![](../../../reference-pics/Rule-Width_Room2-HowConstrained.webp?VersionId=NP6N104CRJ3ZAmaztH_7ldNjQgI.SuAi) ).
If the room constraint is defined in an area of the board where there are no components, the **Object Match** criteria ( *the objects this constraint applies to* ) defaults to `False` , meaning this constraint applies to no objects. Edit this as required.
[![The newly created room definition. Note that the rule scope is False, meaning it applies to no objects.](../../../reference-pics/RoomDefinition_PCBRulesandConstraintsEditor_AD21_8.webp?VersionId=S8r6vIKb7fYTDKFerSrqwc_JIOrNIAYw)](../../../reference-pics/RoomDefinition_PCBRulesandConstraintsEditor_AD21_8.webp?VersionId=S8r6vIKb7fYTDKFerSrqwc_JIOrNIAYw) The newly created room definition. Note that the rule scope is False, meaning it applies to no objects.
#### Constraining a Class of Components
A common way to use a room constraint is to define the location of a component class, locking that class of components to a specific area of the board.
[![The Encoder class of components is constrained within the room called Room-Encoder, on the Top Layer of the board.](../../../reference-pics/Room-ComponentClass2.webp?VersionId=Vj9b.OaOHXYTeXp5TuQhEsXVGdUEXXAF)](../../../reference-pics/Room-ComponentClass2.webp?VersionId=Vj9b.OaOHXYTeXp5TuQhEsXVGdUEXXAF) The Encoder class of components is constrained within the room called Room-Encoder, on the Top Layer of the board.
The image above shows how the `Encoder` class of components is constrained `within` the `Room-Encoder` room, on the `Top side` of the board in the *PCB Rules and Constraints Editor* (essentially the same as in the *Constraint Manager* ![](../../../reference-pics/CM-Configure-Room-Constraint.webp?VersionId=cUbW8Mae.wSf6ClYkSRDBNiMvxwJNPgC) ). Once component(s) have been assigned to a room, they move when the room is moved. To move a room without moving the components, temporarily disable the associated Room Definition rule.
Learn more about the [Room Definition design constraint](/documentation/altium-designer/pcb/design-rule-types/placement#room-definition) .
The PCB editor includes a number of powerful tools for working with rooms, read more in the Working with Rooms section of this page.
As well as being a design constraint in its own right (Room Definition), a room can also be used as an object to focus the scope of another design constraint to an area of the board, such as Width, Clearance or Via Style. This topic is discussed in the the Defining Constraints Within a Room section of this page.
Rooms can also be used in a design that includes repeated sections of circuitry – known in Altium Designer as a multi-channel design. In a multi-channel design the engineer captures the schematic for the repeated channel once, and adds information on how many times the channel is repeated. When the design is transferred from schematic to PCB, the software automatically stamps that repeated circuitry out the required number of times, placing each channel in its own design room. Once the PCB designer has placed and routed one of those channels within its room, they can then instruct the software to replicate that placement and routing across all of the other channels.
Learn more about [multi-channel design](/documentation/altium-designer/schematic/creating-multi-channel-design) .
**Created During Schematic to PCB Design Synchronization**
As the design is transferred from the schematic to the PCB, you have the option to create a room containing the components on each schematic sheet. In a multi-level hierarchical design this may be of little value, but in a large flat design, having a room for each sheet can be helpful when it comes to positioning the components on the board.
The [Class Generation tab](/documentation/altium-designer/accessing-defining-managing-project-options#class_generation) of the *Project Options* dialog includes options to generate rooms for each sheet in the design ( ![](../../../reference-pics/ProjectOptions-CreateRooms.webp?VersionId=wJe.COtSWX4I9NMVytP75kVm3F6fpXYl) ). If the **Generate Rooms** option is checked, a room will be created for that sheet and a class of all the components within that sheet will be assigned to that room when the **Design » Update** command is run. Note that the components in each sheet are added to a component class, so the **Generate Rooms** option requires the corresponding **Component Class** option to also be enabled.
In the PCB, each room constraint is created with the scope of `InComponentClass('<SheetSymbolDesignator>')` . A room will not be created if the sheet does not contain any components. When the schematic is initially transferred to the PCB, the components in each component class are arranged in a row, and then a room is created around that component class, as shown in the image below.
Disable the **Generate Rooms** checkboxes in the *Project Options* dialog if automatically generated rooms are not required.
![The PCB after initial design synchronization - a room has been created for each sheet, with that sheet's component class assigned to it.](../../../reference-pics/Sync_Rooms.webp?VersionId=kow.lFt_PqSN73kiEa7M71jRSdVjTVNb) The PCB after initial design synchronization - a room has been created for each sheet, with that sheet's component class assigned to it.
Learn more about automatically generating [Rooms, Component Classes and Net Classes from the schematic project](/documentation/altium-designer/sch-pcb/classes) .
To learn more about design synchronization, refer to the [Keeping the Schematics & PCB Synchronized](/documentation/altium-designer/sch-pcb/keeping-synchronized) page.
**From Selected Tracks and Arcs**
A room object can be defined using a closed boundary made up of selected track and/or arc objects. To do this, select all constituent track and arc primitives of the closed boundary in the design space and choose the **Tools » Convert » Create Room from Selected Primitives** command from the main menus. The slideshow below demonstrates the steps involved.
| ❯ ❮ 1 Javascript ID: CR |
|---|
| Tracks have been placed on a mechanical layer to define the board space available for the Encoder components. Run the Tools » Convert » Create Room from Selected Primitives command to create a Room Definition of the same shape. The Edit Room Definition dialog appears so that the parameters of the constraint can be defined. The Encoder component class is being assigned to this room (tip: set the first dropdown to All to access the Component Class option). When the OK button is clicked, the room constraint and the room object are created. To adjust the shape of the room, click to select it, then run the Design » Rooms » Edit Polygonal Verticies command, and click on a vertex or an edge to re-shape the room. |
**Notes:**
The room will be created on the layer specified in the associated rule's constraints, not the layer that the selected tracks are on. This means you can define the shape on a mechanical Layer, then create the room on the required surface layer.
The boundary of the room follows the center line of the selected track objects.
The selected tracks will still exist after the room has been created and will remain selected.
The conversion algorithm requires the outline to be correctly defined. That outline must form a closed shape, and the ends of touching track segments must share the same coordinates (starting/ending in the same X, Y location).
## Editing a Room
The X-Y shape of the room and its location on the board can be modified interactively. Note that there are two different processes used to interactively edit a room, either: based on its selection rectangle (described in the Changing the Size and Location section ), or based on its shape editing vertices (described in the Changing the Shape section).
As well as accessing the commands using the **Design » Rooms** sub-menu, you can also access context-specific room commands by right-clicking on a placed room and selecting the **Room Actions** sub-menu.
[![Right-click on a room to access room-specific commands.](../../../reference-pics/Rooms-context-menu.webp?VersionId=rAZY658.NvK4kRuLGvNWyQLObE13P6nv)](../../../reference-pics/Rooms-context-menu.webp?VersionId=rAZY658.NvK4kRuLGvNWyQLObE13P6nv) Right-click on a room to access room-specific commands.
**Changing the Size and Location**
When you click once on a room to select it, the following editing handles become available – regardless of whether the room was originally placed as a rectangular or polygonal room:
![Editing handles appear when you click to select a room.](../../../reference-pics/handler1.webp?VersionId=Kf0ezVVbWyGIzBgw.X74vSm1LouM5JDh) ![](../../../reference-pics/handler2.webp?VersionId=4zwT0PAzWTQxXcs91UYs24uKyv4F6bpd) Editing handles appear when you click to select a room.
#### Changing the Size of the Room
Dragging corner handles ( **A** ) will scale the room horizontally and vertically simultaneously.
Dragging an edge handle ( **B** ) scales the object in that direction (either horizontally or vertically).
The room can be rotated or flipped while dragging by pressing the:
 
 
*
*
S
p
a
c
e
b
a
r
*
*
 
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
 
o
b
j
e
c
t
 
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
 
*
*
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
*
*
 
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
 
[
P
C
B
 
E
d
i
t
o
r
 
-
 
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
p
c
b
-
e
d
i
t
o
r
#
g
e
n
e
r
a
l
_
p
c
b
)
 
o
f
 
t
h
e
 
*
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
*
 
d
i
a
l
o
g
.
 
 
*
*
X
*
*
 
o
r
 
*
*
Y
*
*
 
k
e
y
s
 
t
o
 
f
l
i
p
 
t
h
e
 
o
b
j
e
c
t
 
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
 
 
*
*
L
*
*
 
k
e
y
 
t
o
 
f
l
i
p
 
t
h
e
 
o
b
j
e
c
t
 
t
o
 
t
h
e
 
o
t
h
e
r
 
s
i
d
e
 
o
f
 
t
h
e
 
b
o
a
r
d
.
 
I
f
 
t
h
e
 
r
o
o
m
 
h
a
s
 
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
 
c
o
m
p
o
n
e
n
t
s
,
 
t
h
o
s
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
s
 
w
i
l
l
 
b
e
 
f
l
i
p
p
e
d
 
a
l
o
n
g
 
w
i
t
h
 
t
h
e
 
r
o
o
m
.
#### Moving a Room
Click and drag on a room to move it to a new location. A room object can also be moved using the **Design » Rooms » Move Room** command from the main menus or the **Room Actions** **»** **Move Room** command from the room's context menu. After launching the command, the cursor will change to a cross-hair and you will enter room movement mode – click on the room to move it.
When you click on a room to move it:
1. The room will attach to the cursor. The point that the room is held by depends on the current **Object Snap Options** ( ![](../../../reference-pics/Pref_Room-snap-options.webp?VersionId=p1GE3NI5gYLrXJ5n_gsP_uzolnq24TB1) ) , with the cursor snapping to the nearest of the enabled snap points (component pad, component reference, or room vertex).
2. Move the room to the required position then click or press **Enter** to effect placement.
3. Continue moving further rooms or right-click or press **Esc** to exit.
4. If there are components in the room being moved, green dynamic alignment guides can be displayed during movement by pressing the **Shift** or **Ctrl** keys. Use **Shift** to keep snapping to the active grid, use **Ctrl** to temporarily inhibit the grid and align to an existing off-grid object.
5. If the room contains any no-net objects and/or locked objects, the *Room containing No Net/Locked Objects* dialog will open. Use this dialog to determine whether these objects should be moved with the room or not then click **OK** . For this dialog to appear, the **Ask when moving rooms containing No Net/Locked Objects** option must be enabled on the **PCB Editor - General** page of the *Preferences* dialog ( ![](../../../reference-pics/Pref_Ask-to-move-with-room.webp?VersionId=KjvjM8tZ6b1hESPJCNA22qVBSiW.pxMW) ).
![The Room containing No Net / Locked Objects dialog](../../../reference-pics/Room_Containing_NoNet_LockedObjects.webp?VersionId=c3pqHRVKJRRY0pEpYAZmreceNmVJl8.4)
The *Room containing No Net / Locked Objects* dialog
| Room containing No Net / Locked Objects dialog |
|---|
| No Net Objects | Enable to move objects with no nets with the room. |
| Locked Objects | Enable to move locked objects with the room. |
| Don't ask me about moving room's locked/no net objects until next PCB session (use currently selected settings) | Enable this option to save the selected settings and continue using them for the rest of your PCB session. The dialog will not open again until a new session is started. |
Since the movement of a room involves the room as well as any components and additional design objects, it is considered a complex selection. In this case, the only component push mode available is *Ignore* . Connection display is also disabled.
A room can also be locked to prevent accidentally moving it. To lock a room, double-click on it and enable the **Room Locked** option in the *Edit Room Definition* dialog.
Any nets associated to an object within the room will remain connected and the connection lines follow the object when the room is moved. Any routed track connected to the object that is outside the room will not be moved.
Once component(s) have been assigned to a room, they move when the room is moved. To move a room without moving the components, temporarily disable the associated [Room Definition Rule](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition) in the [PCB Rules and Constraints Editor dialog](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) .
*Do not* mirror a room along the X axis or Y axis if the room contains components, as this will also mirror the component pads (flipping their pattern over, but keeping them on the same layer).
To flip a room and its components from one side of the board to the other, press the **L** shortcut while you are moving the room.
**Changing the Shape**
The boundary shape of a room is modified by running the **Edit Polygonal Room Vertices** command. The command is accessed via the **Design » Rooms** sub-menu, or the right-click **Room Actions** context sub-menu.
![](../../../reference-pics/editroom_AD21.webp?VersionId=.RVSHnLqGbEDuYSQlgqE9UtYCtU9Emsk)
When you run the command the boundary editing handles for the room's polygonal shape i are displayed, you can then:
Click an **A** handle, then move the cursor to move that vertex. Click again at the new location to position the vertex.
While moving an **A** handle, press the **Delete** key on the keyboard to remove that vertex from the room.
Click **B** or click along an edge (in between handles), then move the cursor to slide that edge. Press **Shift+Spacebar** while moving the edge to cycle through the available [edge behavior modes](/documentation/altium-designer/pcb/editing-polygonal-shaped-design-objects#vertex-editing-modes) (sliding edge, breaking edge, incurvating edge).
**Ctrl+Click** **B** or **Ctrl+Click** along an edge, then move the cursor to add a vertex to that edge as well as move the vertex. Click again at the new location to position the vertex. In effect, the new vertex becomes an **A** vertex, and new **B** vertices are added between it and the original **A** vertices.
To access an off-grid handle, hold the **Ctrl** key down to temporarily inhibit grid snapping.
Continue modifying the shape of the room as required, or right-click or press **Esc** to stop. The display of the room will update in accordance with the new boundary shape.
This command can be used regardless of whether or not the target room is locked.
**Slicing a Room**
Commands are available to graphically *slice* a placed room object into two or more separate rooms. The slicing process is similar to placing a line and includes the same corner modes, (in fact the width of the slicing object is the current default line width). Note that the objects used to display the slice path are not objects being placed, they are only shown to display the slice path and are removed once the slicing process is complete. Also, there is no need to start slicing exactly on the edge of a room, it is easier to start slightly outside of the room, and to also finish slightly outside the room.
There are two slice commands available. The process of defining the slice path is the same for both, they differ in how they handle the components that are present in the room being sliced. The differences between the commands are explained after the slicing process is described.
| ❯ ❮ 1 Javascript ID: SR |
|---|
| Right-click on a room to access the Slice commands in the Room Actions menu. Two slices were defined, using the process described below. Three rooms have been created. |
#### The Slicing Process
After launching a **Slice** command:
The cursor changes to a crosshair, and you are prompted to select a start point for the slice.
Position the cursor just outside the room you want to slice then click or press **Enter** . You are now in slice mode (essentially line placement mode).
Move the cursor into the room to define the first slice edge, then click or press **Enter** to anchor the end of that edge.
Continue to move the cursor and click, defining a series of vertex points that define the shape of the slice. ![](../../../reference-pics/slice.webp?VersionId=lpoWWt5bApxUu26XSbezE4lrmzMcujNX)
After placing the final vertex point (just outside of the room), right-click or press **Esc** to complete placement of that slice.
You can now either start another slice of the room, or right-click or press **Esc** to exit slice mode.
A confirmation dialog will open, which states how many rooms the original room will divided into. Click **Yes** to commit the slice(s) you have made, or **No** to discard. The resulting new room object(s) will be updated accordingly and the relevant Room Definition rule(s) created and associated.
During slicing, press:
 
 
*
*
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
*
*
 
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
 
 
*
*
S
p
a
c
e
b
a
r
*
*
 
t
o
 
t
o
g
g
l
e
 
t
h
e
 
d
i
r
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
 
c
o
r
n
e
r
.
 
 
E
a
c
h
 
s
l
i
c
e
 
e
d
g
e
 
r
e
q
u
i
r
e
s
 
a
 
s
t
a
r
t
 
a
n
d
 
e
n
d
 
p
o
i
n
t
.
 
 
I
f
 
t
h
e
 
s
l
i
c
e
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
 
i
n
c
l
u
d
e
s
 
a
 
c
o
r
n
e
r
,
 
p
r
e
s
s
 
t
h
e
 
*
*
1
*
*
 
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
 
t
o
g
g
l
e
 
b
e
t
w
e
e
n
 
p
l
a
c
i
n
g
 
o
n
e
 
e
d
g
e
 
p
e
r
 
c
l
i
c
k
,
 
o
r
 
t
w
o
 
e
d
g
e
s
 
p
e
r
 
c
l
i
c
k
.
 
 
*
*
B
a
c
k
s
p
a
c
e
*
*
 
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
 
l
a
s
t
 
p
l
a
c
e
d
 
s
l
i
c
e
 
e
d
g
e
.
| Slice Room Commands |
|---|
| Slice Room | Also referred to as a Standard Slice , slice an existing room object into multiple rooms and apply the same constraints to all of the new rooms. If the original room has a component class assigned, then all of the new rooms will have that same component class assigned. To perform this type of slice, right-click over a room object and choose Room Actions » Slice Room from the context menu, or select Design » Rooms » Slice Room from the main menus. |
| Slice and Create Classes | Also referred to as a Smart Slice . If the members of the original room are part of a component class and slicing results in components residing inside the newly-generated rooms, then each new room will have a component class created and associated with it. The component class membership is updated accordingly so that each component in a new room will be added to the class for that room and removed from the original room class. Any room that is created that does not inherit a member component of the original room will have no component class created and assigned to it. To perform this type of slice, right-click over a room object and choose Room Actions » Slice and Create Classes from the context menu. |
**Re-Wrapping an Existing Room**
Another approach to modifying the shape of an existing room is to instruct the software to re-wrap the room around the component class assigned to that room. The right-click **Room Actions** sub-menu and the **Design » Rooms** sub-menu both include the three Wrap Room commands, as shown in the slideshow.
| ❯ ❮ 1 Javascript ID: WR |
|---|
| If you change the component placement within a room, use one of the three Wrap commands to update the room shape. The Wrap Non-Orthogonal command places room edges to join the extremities of the component boundaries. The Wrap Orthogonal command places vertical and horizontal room edges around the component boundaries. The Wrap Rectangular command places the smallest rectangular room that encloses the component boundaries. |
When using any of the **Wrap** commands, if the current room is already the shape that you are trying to change it to and was created based on its member components, it will already be optimally sized (wrapped) around the components, and using the command will have no effect.
If attempting to graphically modify an object that has its **Locked** property enabled, a dialog will appear asking for confirmation to proceed with the edit. If the **Protect Locked Objects** option is enabled on the [PCB Editor – Genera **l**](/documentation/altium-designer/preferences/pcb-editor#general_pcb) page of the *Preferences* dialog and the **Locked** option for that design object is enabled as well, then that object cannot be selected or graphically edited. Click the locked object to select it then disable the **Locked** property in the *List* panel or disable the **Protect Locked Objects** option to graphically edit the object.
**Editing in the Properties Panel**
The room object is unusual in that it is both an object and a design constraint.
#### Editing via the Properties Panel
The properties of the room object, including the location and shape in the editing space, can be edited in the *Properties* panel when the room is selected. The panel can be displayed via the Panels the **Panels** button at the bottom right of the design space, or the **View » Panels » Properties** command.
![The Properties panel can be used to edit the graphical properties of a room.](../../../reference-pics/Room_propertiespanel_AD21_8.webp?VersionId=X.p7SJ9wLo2udlbxBopqf4aUSub3nhTG) The *Properties* panel can be used to edit the graphical properties of a room.
| Properties |
|---|
| Name | The current name of the room (and the associated Room Definition rule). This can be changed as required. As well as helping identify each room, the name can be used to target a specific room in a design rule. |
| (X/Y) (two fields) | The current X and Y position of the first vertex of the room, relative to the current origin. Edit the value in the field to change the position of the room relative to the current origin. The value can be entered in either metric or imperial; include the units when entering a value whose units are not the current default. Default units (metric or imperial) are displayed on the Status bar and set in the Other region of the Properties panel (when there are no objects selected in the design space). These values can only be edited if the X/Y option is unlocked ( icon is displayed). |
| Outline Vertices |
| Vertices Grid | Lists all of the vertex points currently defined for the room, in the order they were defined as the room was placed. Straight line edges are used to connect one vertex point to the next. If you would rather have an arc connection, enter a value for the required Arc Angle . Entry is made in the field associated to the source vertex point with the arc being from this vertex to the subsequent vertex below in the list. Right-click to Copy / Paste or Import / Export to CSV . |
| Index | The assigned index of the vertex (non-editable, based on the order they were placed during room definition). |
| X | The X (horizontal) coordinate for the vertex. Click to edit. |
| Y | The Y (vertical) coordinate for the vertex. Click to edit. |
| Arc Angle (Neg = CW) | The angle of an arc that is drawn to connect this vertex point to the next. By default, connections are straight line edges with this field remaining blank. Click to edit then enter an arc angle as required. Entry of a positive value will result in an arc drawn counterclockwise. To draw a clockwise arc, enter a negative value. |
## Working with Rooms
The software includes a number of features to help you work with rooms, and the objects within them. This includes commands to: arrange the rooms in a grid pattern; move the rooms to the current snap grid; and for a design that includes repeated sections of circuitry, copy the placement and routing from one room to another.
You can also use a room to restrict other design constraints to an area of the board, requiring for example that in this room nets must be routed with a specific width and clearance, or differential pairs must be routed with a specific impedance profile.
[![An 8-channel mixer, the first input channel was placed and routed, which was then replicated across the other seven input channels using the Copy Room Format command.](../../../reference-pics/Copy-room-formats.webp?VersionId=W8SBSq6fSoxnRaT4nSn9Lv2sEjTHOLxo)](../../../reference-pics/Copy-room-formats.webp?VersionId=W8SBSq6fSoxnRaT4nSn9Lv2sEjTHOLxo) An 8-channel mixer, the first input channel was placed and routed, which was then replicated across the other seven input channels using the Copy Room Format command.
**Defining Constraints Within a Room**
As well as constraining objects to be inside or outside of a room (as discussed in the Room Definition Design Constraint section), a room can also be used as an area restriction in other design constraints. For example, the routing width constraint might require the routing under a BGA to be created with different widths, or the electrical clearance constraint might require different clearances in a specific area of the board.
The routing width and clearances are automatically adjusted within the room, in accordance with the settings in the Room Definition.
This is achieved by adding the Routing Width constraint and Electrical Clearance constraint shown in the slideshow below.
#### In the Constraint Manager
When a room constraint is added in the **All Rules** view in the *Constraint Manager* , that room object also becomes available in the **Physical** view. Using this view you can quickly define area-based constraints that must be applied within the room, including: the routing width, electrical clearance, routing via style, differential pair properties, routing neck-down and the polygon connection style. The slideshow below shows the constraints for the board in the video above.
| ❯ ❮ 1 Javascript ID: CM1 |
|---|
| Within this room, all routing objects must have a width within the specified range. Within this room, all routing objects must have at least this much clearance from objects belonging to other nets. Within this room, all routing objects must have at least this much electrical clearance. Within this room, all Differential Pairs must be routed using the D100 (BGA) Impedance Profile (a routed differential pair is visible at the top left of the video). |
#### In the PCB Rules and Constraint Editor
To achieve the same result in the *PCB Rules and Constraint Editor* you create a query that defines the area of the room. In terms of how the objects in the room are detected, it can be done in two ways, targeting objects that fall completely within the room (using the [WithinRoom](/documentation/altium-designer/pcb/query-functions/membership-checks#withinroom) keyword), or targeting objects that are touching the room (using the [TouchesRoom](/documentation/altium-designer/pcb/query-functions/membership-checks#touchesroom) keyword). The slideshow below demonstrates the same routing width, electrical clearance, routing via style, and differential pair properties that were shown in the previous *Constraint Manager* slideshow.
| ❯ ❮ 1 Javascript ID: DR1 |
|---|
**Arranging Selected Rooms**
To arrange selected rooms within the design space, the **Design » Rooms » Arrange Rooms** command can be used. Select the required rooms, then launch the command to open the *Arrange Rooms* dialog.
![The Arrange Rooms dialog.](../../../reference-pics/Arrange_Rooms.webp?VersionId=5SPr6pKiducZneQK1pAamyrCEhxieYqI) The *Arrange Rooms* dialog.
Specify how you want the rooms arranged, and in what order they are to be placed. You can also specify the starting position – either by entering the X-Y coordinates in the dialog or by clicking in the workspace – as well as the spacing between adjacent rooms. After clicking **OK** , the selected rooms will be moved into place.
Rooms that are locked will not be moved. A room can be locked/unlocked via the ![](../../../reference-pics/Unlock_Icon_AD21.webp?VersionId=LSViIBKnYENT7BnNeecVx999DMrqxrzz) icon in the *Properties* panel, or by using the **Room Locked** checkbox in the design constraint.
If a room's associated components are locked (the **Components Locked** option is enabled in the room's constraint) to that room, those components will move with the room.
| Columns/Rows |
|---|
| Columns | The number of columns used to place the rooms. Edit this field as required. |
| Rows | The number of rows used to place the rooms. Edit this field as required. If there are more rooms than will fit into the custom rows and columns arrangement, more rows will be added at the top. |
| Sort By |
| SortBy | Displays the chosen sort order, i.e. the criteria used to distinguish the first room from the next. The available options are detailed below. |
| Channel Name | Sort the rooms alpha-numerically, based on their channel name. Learn more about multi-channel design. |
| Room Area | Sort the rooms based on their area. |
| Room Component Count | Sort the rooms based on the number of components they contain. |
| Room Width | Sort the rooms by their X (horizontal) size. |
| Room Height | Sort the rooms by their Y (vertical) size. |
| Sort in Ascending order | Enable to sort the rooms in ascending (smallest to largest) order, according to the current SortBy criteria. If this option is disabled, the sort order is descending (largest to smallest). |
| Position |
| Origin X | Defines the X (horizontal) location where room placement will commence. Edit this field to change the X coordinate, which can be defined in either mm or mil units. To specify the units when entering a number, add the mm or mil suffix to the value. Default units (metric or imperial) are determined by the Units setting in the Properties panel and are used if no units are specified. |
| Origin Y | Defines the Y (vertical) location where room placement will commence. Edit this field to change the Y coordinate, which can be defined in either mm or mil units. To specify the units when entering a number, add the mm or mil suffix to the value. Default units (metric or imperial) are determined by the Units setting in the Properties panel and are used if no units are specified. |
| Select Origin Using Mouse | If enabled, you are prompted to manually set the origin for the room arrangement. The option must be disabled in order to edit Origin X and Origin Y . |
| X-Spacing | Defines the X (horizontal) distance to leave between adjacent rooms. |
| Y-Spacing | Defines the Y (vertical) distance to leave between adjacent rooms. |
| Auto Spacing | If enabled, the rooms are arranged with equal X (horizontal) and Y (vertical) spacing. The option must be disabled in order to edit X-Spacing and Y-Spacing . |
| Place On Grid | Enable to force the rooms to arrange in alignment with the current PCB snap grid. |
**Moving Rooms to the Grid**
To move each of the selected rooms to the nearest point on the current snap grid, use the **Design » Rooms » Move Rooms to Grid** command. After launching the command, a confirmation dialog will open asking whether you want to move objects with the selected rooms. Click **Yes** to move the room(s) and the contained objects to the nearest point on the snap grid, or click **No** to move the room(s) only.
Selected components that have been locked will be moved if you have chosen to include room objects in the move.
**Copying Room Formats**
One of the most powerful features of rooms is the ability to copy the room shape, placement and routing for one room, to other rooms that contains an identical set of components. The command is particularly useful during the layout of a multi-channel design, allowing the placement and routing made in one channel to be propagated to all other channels.
To replicate the layout of repetitive blocks of circuitry in a flat (non-multi-channel) PCB design, use the [PCB Layout Replication tool](/documentation/altium-designer/pcb/layout-replication) .
To copy the format of a room to other rooms:
1. Click **Design » Rooms » Copy Room Formats** from the main menus.
2. The Status bar will prompt to choose a source room. Position the cursor over the source room and click or press **Enter** .
3. The Status bar will prompt to choose a destination room. Position the cursor over the room that you wish to copy the formatting to, and click or press **Enter** . If you intend to apply the formatting to multiple rooms, this second click can be on any of the rooms.
4. The *Confirm Channel Format Copy* dialog opens. Use the options to define the format copying required. Format copying will default to be applied from the chosen **Source Room** to the chosen **Destination Room** . To copy from the Source Room to each of the rooms in the detected Channel Class, enable the **Apply to Specified Channels** option and confirm that the required **Copy** checkboxes are enabled for the target rooms.
5. Click **OK** in the dialog to update the destination room(s).
6. You can continue to select additional destination rooms, or right-click to finish.
To copy a room format and apply it to other rooms, the applicable Room Definition design constraints must be enabled. If you get component matching or channel offset error when you run the **Copy Room Formats** command, you might have one or more of the required Room Definition design constraints disabled in the *PCB Rules and Constraints Editor* .
![](../../../reference-pics/Dlg_Confirm-copy-room-format.webp?VersionId=GRfBPPC7sItKjZZgei4vj_Xx8sZfoVC4)
| Rooms |
|---|
| Source Room | The name of the source room (representing the channel from the schematic), whose component placement and routing will be copied. |
| Destination Room | This field contains the name of the destination room (representing the channel from the schematic), that the copied placement and routing will be applied to. If the project is a multi-channel design and the source and destination channels are members of the same Channel Class, then format copying will be applied to the channels enabled in the Channel Class region of the dialog ( ). Note that the source channel (room) and the destination channel (room) must belong to the same channel class if you want to copy the formatting of a source channel (room) to other channels (rooms). |
| Options |
| Copy Component Placement | Copy the component placement of the source room, to the destination room(s). |
| Copy Designator and Comment Formatting | Copy the designator and comment format of the source room, to the destination room. |
| Copy Routed Nets | Copy the routing layout (tracks/arcs & vias used to route the nets) of the source room, to the destination room. |
| Copy Room Size/Shape | Copy the source room shape and apply this shape to the destination room. If the Copy Room Orientation is enabled in the dialog, the destination room shape will be changed relative to its starting (bottom left) point, i.e. the bottom left point of the destination room will remain unchanged. |
| Copy Room Orientation | Copy the room orientation. Altium Designer detects the orientation of rooms (by the rotation angle of the component with the largest number of pins or, if there is more than one component with the same largest number of pins, the component of the largest area) and uses that to rotate the destination room. |
| Copy Selected Objects Only | Copy the formatting of selected objects of the source room to the destination room. |
| Touching Objects Options |
| Copy All Objects Touching the Room | Include objects (other than components and routing tracks/arcs & vias) that are fully or partially enclosed by the room. This option must be enabled to copy both net and non-net objects, such as regions, polygons and keepouts, from one room to another room. |
| Exclude NoNet Objects | Exclude objects that do not have a net assigned. |
| Fully Enclosed Only / Enclosed and Touching |
| Fully Enclosed Objects Only | If the Copy All Objects Touching the Room option is enabled, then enable this option to only copy fully enclosed objects. |
| Enclosed & Touching Objects | If the Copy All Objects Touching the Room option is enabled, then enable this option to copy both enclosed and touching objects. |
| Channel to Channel Component Matching |
| Match Components by Channel Offsets | Each component in a repeated channel is assigned a channel offset during schematic to PCB design transfer, use the channel offset to identify the same component in each channel. |
| Match Components by Source Designator | Alternatively, use the source (schematic) designator to identify the matching components in each channel. |
| Remove Affected Connections |
| Whole connections | After the channel format copy has been processed, the software needs to know how to remove the affected connections. If this option is chosen, then the affected connections within and outside the room are removed. |
| Touching parts of connections only | If this option is chosen, then only the affected connections touching the room are removed. |
| Contained parts of connections only | If this option is chosen, then only the affected connections within the room are removed. |
| Channel Class |
| Channel Class | When a multi-channel design is transferred from schematic to PCB, the repeated circuitry (channels) is identified as a Channel Class in the PCB editor's Object Class Explorer dialog ( ). It is this Channel Class that is used to identify which channels the format copying is to be applied to. If the Channel Class region of the dialog is empty, check that the Channel Class is correctly defined in the Object Class Explorer dialog ( Design » Classes ). If there is no Channel Class identified, the copy command is only applied from the Source Room to the Designation Room. |
| Channel Members | This list contains the channels, each identified by its room name. If the source room is part of a defined channel class, the class and all of its members will be listed. The layer (side of board that the room has been placed on), and number of components in each channel, is displayed. Each channel includes a checkbox used to control if format copying is to be applied to that channel, the checkbox becomes accessible if the Apply To Specified Channel option is enabled. |
| Apply To Specified Channel | The default behavior is to copy the format from the Source Room to all channels in the Channel Class that the source room (channel) is a member of. When this option is enabled the Copy checkbox for each channel becomes available, giving selective control over which channels in the class will be targeted by the format copy action. |
**Hiding Rooms**
Rooms within a given document can be globally displayed, hidden, or displayed in draft mode using options on the **View Options** tab of the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) .
![Adjust the Object Visibility slider for Rooms to fade or hide them in the editing space.](../../../reference-pics/ViewConfiguration_Rooms_ObjectVisibilityPercentage_AD20.webp?VersionId=QT0FbAO7XaaAVhfjVPZ2Qx4IvSswR_hD) Adjust the Object Visibility slider for Rooms to fade or hide them in the editing space.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.