# Laying Out Your PCB

_Source: https://www.altium.com/documentation/altium-designer/pcb_

Inside every electronics product is a printed circuit board or PCB. Today, the components have shrunken so much they are measured in fractions of a millimeter rather than centimeters, and track widths have shrunken from being 10 mil wide, well-spaced lines, to thin, 2 or 3 mil hair-like lines that are tightly packed together. Rising signal speeds have also seen the PCB interconnects change from being simple copper conduits that carry electrical energy, to behaving as high-speed transmission lines, requiring design techniques to cater to this. The mechanical requirements have also become more complex. Compact, unusually shaped modern electronic products require compact, unusually shaped printed circuit boards which are often implemented as rigid-flex structures – these boards can have curved edges and cutouts, requiring carefully positioned components.
These challenges can be met with Altium PCB design technologies. Altium Designer's PCB editor allows you to create, edit, and verify your PCB designs.
## Setting up the PCB Editor
The **PCB Editor** category of the *Preferences* dialog (accessed by clicking the ![](../../reference-pics/Btn_Preferences_AD23.webp) icon at the top-right of the design space) provides access to pages of preferences affecting the behavior of the PCB editor. Access these preferences at any moment to configure settings as required.
![Use the PCB Editor category of Altium Designer's Preferences to set up the PCB editor.](../../reference-pics/pcb__PCBEditor_General1_ADD.webp)
Use the **PCB Editor** category of Altium Designer's *Preferences* to set up the PCB editor.
Learn more about PCB preferences: [PCB Editor Preferences](/documentation/altium-designer/preferences/pcb-editor) .
## Setting up a PCB Document
To start laying out your PCB, add a new PCB document to the PCB project. To do this, right-click the project's entry in the *Projects* panel and select **Add New to Project » PCB** command from the context menu. The default PCB document will appear in the design space.
[![A newly created PCB document will be the active document in the design space.](../../reference-pics/pcb__Pnl_Projects_AddNewToProject_PCB_AD23.webp)](../../reference-pics/pcb__Pnl_Projects_AddNewToProject_PCB_AD23.webp)
A newly created PCB document will be the active document in the design space.
Options for a PCB document are configured in the *Properties* panel when no object is selected in the design space. The main options are configured on the **General** tab of the panel:
Grid setting (the **Grid Manager** region) – configure options of the default global grid or add additional grids (cartesian and polar) as required. Grids ensure accurate movement and placement of objects. When in the design space, press **G** to open a menu from where you can quickly set the global grid to one of the standard values.
Units (the Other region) – select the preferred measurement units ( mm or mils ) for the document.
[![Configure options of the PCB document in the Properties panel.](../../reference-pics/pcb__Pnl_Properties_DocumentOptions_PCB_General_GridManager_Other_AD23.webp)](../../reference-pics/pcb__Pnl_Properties_DocumentOptions_PCB_General_GridManager_Other_AD23.webp)
Configure options of the PCB document in the *Properties* panel.
Learn more about configuring a PCB document: [PCB Environment Setup](/documentation/altium-designer/pcb/environment-setup) .
## Defining the Board Shape and the Origin
The board shape, also referred to as the board outline, defines the overall extents of the board. By default, the board is a rectangle of 6000 x 4000 mil (152.4 x 101.6 mm). The PCB editor provides a number of tools to define the board shape as required.
You can interactively define a new board shape in the following process:
1. Enter the editor's Board Planning Mode by selecting the **View » Board Planning Mode** command from the main menus.
2. Select the **Design » Redefine Board Shape** command from the main menus.
3. Position the cursor and click to anchor the starting vertex for the board shape.
4. Move the cursor ready to place the second vertex and click to place it. Press **Shift+Spacebar** to cycle through the five available corner modes: 45 degree, 45 degree with arc, 90 degree, 90 degree with arc, and Any Angle. Press **Spacebar** to toggle between the two corner direction sub-modes. When in either of the arc corner modes, hold the " **,** " or " **.** " keys to shrink or grow the arc. Hold the **Shift** key as you press to accelerate arc resizing.
5. Continue to move the mouse and click to place further vertices.
6. After placing the final vertex, right-click to close and complete the definition of the board shape. There is no need to manually close the board shape as the PCB editor will automatically complete the shape by connecting the start point to the final point placed.
You can also edit the existing shape instead of redefining it using the following process:
1. Enter the editor's Board Planning Mode by selecting the View » Board Planning Mode command from the main menus.
2. Select the Design » Edit Board Shape command from the main menus.
3. Click, hold and drag a board shape side or vertex to move it. When moving a vertex, use **Shift+Spacebar** to change modes. **Ctrl+Click** anywhere along an edge away from editing handles to insert a new end vertex.
4. Exit editing mode by clicking anywhere in the design space (on or away from the board shape).
Use the **View » 2D Layout Mode** command from the main menus to return to the editor's 2D Layout Mode.
Positions of objects placed in the PCB document are displayed/defined relative to the current origin shown in the design space as a white cross in a circle. Use the
Edit » Origin » Set
command from the main menus to define a location in the design space as the new current origin and set its coordinates to (0,0).
Learn more about available board shape definition techniques: [Defining the Board Shape](/documentation/altium-designer/pcb/defining-board-shape) .
## Configuring the Display of Layers
As well as the layers used to fabricate the board, which include signal, power plane, mask, and silkscreen layers, the PCB editor also supports numerous other non-electrical layers. The layers are often grouped in the following way:
**Electrical Layers** – includes 128 signal layers and 16 internal power plane layers.
**Component Layers** – layers used in the design of the components including Overlay (silkscreen), Solder, and Paste layers. If an object is placed in a component footprint on one of these layers in the library editor, when the component is flipped from the top side to the bottom side of the board, all objects detected on a Component layer are flipped to their partner Component layer. This includes objects on user-defined Component Layer Pairs (paired mechanical layers).
**Mechanical Layers** – the software supports unlimited general-purpose mechanical layers, which are used for design tasks such as dimensions, fabrication details, assembly instructions, and so on. These layers can be selectively included in print and Gerber output generation if required. Mechanical layers can also be paired; when they are paired, they behave as Component Layers. Paired Component Layers are used for tasks such as 3D body placement, glue dots, and selective gold plating on edge connectors.
**Other Layers** – these include the Keep-Out layer (used to define keepouts that apply on all copper layers), the multi-layer (used for objects present on all signal layers, such as pads and vias), the Drill Drawing layer (used to place drilling information, such as a drill table), and the Drill Guide layer (used to display markers that indicate drill locations and sizes).
The copper layers are added and removed from the design in the Layer Stack Manager, which is discussed in the next section. All other layers are enabled and configured in the *View Configuration* panel.
[![The two tabs of the View Configuration panel](../../reference-pics/pcb__Pnl_ViewConfiguration_LayersColors_AD21_6.webp)](../../reference-pics/pcb__Pnl_ViewConfiguration_LayersColors_AD21_6.webp) [![View Configuration panel, View Options tab](../../reference-pics/pcb__Pnl_ViewConfiguration_ViewOptions_AD21_6.webp)](../../reference-pics/pcb__Pnl_ViewConfiguration_ViewOptions_AD21_6.webp)
The two tabs of the *View Configuration* panel
As well as the layer display state and color settings, the *View Configuration* panel also gives access to other display settings including:
Color and visibility of **System Colors** , such as the Selection color, or if Connection Lines are visible.
How each type of object is displayed (solid or draft), and its transparency ( **Object Visibility** section).
Various view options, such as if the **Origin Marker** , **Pad Net** names, and **Pad Numbers** are to be displayed ( **Additional Options** section).
The amount the display is faded when objects are dimmed or masked ( **Mask and Dim Settings** section).
The creation of Layer Sets, which provide a quick way of switching which layers are currently visible, using the ![PCB editor design space, Layer Set control](../../reference-pics/pcb__Icon_LayerSet-combo2.webp) control ( **Layers** section).
The creation and selection of View Configurations, which are used to pre-configure all of the layer properties, such as color, visibility, object transparency, and so on ( **General Settings** section).
Some notes on layers:
The currently enabled layers are shown as a series of tabs across the bottom of the PCB design space, as shown in the image below. Right-click on a tab to access frequently used layer display commands. [![](../../reference-pics/pcb__PCB_Layers_Tabs_AD23.webp)](../../reference-pics/pcb__PCB_Layers_Tabs_AD23.webp)
When placing objects on a PCB, you should consider which layer they will be placed on. Objects are placed on the current layer, shown as the active layer tab at the bottom of the design space. In the image above, the **Top Layer** is the active layer.
To switch the active layer:
 
 
C
l
i
c
k
 
t
h
e
 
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
,
 
o
r
 
 
P
r
e
s
s
 
t
h
e
 
*
*
+
*
*
 
o
r
 
*
*
-
*
*
 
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
s
 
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
 
a
l
l
 
l
a
y
e
r
s
,
 
o
r
 
 
P
r
e
s
s
 
t
h
e
 
*
*
*
*
*
 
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
s
,
 
o
r
 
 
U
s
e
 
t
h
e
 
*
*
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
s
.
In a busy design, it can help to only display the layer currently being worked on; this is referred to as *Single Layer Mode* . To toggle the display in/out of single layer mode, press the **Shift+S** shortcut. The **Available Single Layer Modes** are configured in the [PCB Editor – Board Insight Display](/documentation/altium-designer/preferences/pcb-editor#board_insight_display) page of the *Preferences* dialog. Each press of **Shift+S** will cycle to the next enabled single layer mode.
Learn more about configuring the view of a PCB: [Your View of the PCB](/documentation/altium-designer/pcb/your-view-of-the-board) .
## Defining the Layer Stack
The PCB is designed and formed as a stack of layers defined in the Layer Stack Manager ( **Design » Layer Stack Manager** ). The *Layer Stack Manager* opens in a document editor in the same way as a schematic sheet, the PCB, and other document types do. The functionality is divided over the tabs displayed across the bottom of the *Layer Stack Manager* . The main configuration operations are performed on the **Stackup** and **Via Types** tabs.
The **Stackup** tab details the fabrication layers. Layers are added, removed and configured in this tab.
| ❯ ❮ 1 Javascript |
|---|
| To add a layer, select a layer above/below which a new layer should be added in the grid area and click the Add button at the top of the Layer Stack Manager and use the pop-up that appears. To delete a layer, select it in the grid area and click the Delete button. To select a layer material from the material library, select the required layer in the grid area and click the Modify button. The properties defined for the chosen material will be applied to the layer. The properties of the currently selected layer can also be edited directly in the grid area or the Properties panel. |
To access the material library, select the Design » Layer Stack Manager command from the main menus.
A number of pre-defined layer stacks are available in the Tools » Presets menu.
The **Via Types** tab is used to define the allowed Z-plane layer-spanning requirements of the vias used in the design.
| ❯ ❮ 1 Javascript |
|---|
| The default thru-hole via type is always present in a PCB design. To add an additional via type (blind, buried, or micro via), click the Add button at the top of the Layer Stack Manager and then select the layers that this via type spans in the First layer and Last layer drop-downs in the Properties panel when the via type is selected in the grid area. To delete an added via type, select it in the grid area and click the Delete button. |
Note that the diameter and hole size (X&Y properties) of the vias placed in the design is controlled by the applicable Routing Via Style design rule if the via is placed during
interactive routing
.
Use the **File » Save to PCB** command in the *Layer Stack Manager* to reflect the changes in the PCB.
Learn more about the *Layer Stack Manager* : [Defining the Layer Stack](/documentation/altium-designer/pcb/defining-layer-stack) , [Blind, Buried & Micro Via Definition](/documentation/altium-designer/pcb/blind-buried-micro-vias) .
## Configuring Design Rules
Design rules monitor and test your design for different design requirements, such as clearances between copper objects, widths of routes, lengths of nets, etc. Collectively, the design rules form an instruction set for the PCB editor to follow.
Design rules are defined and managed from within the *PCB Rules and Constraints Editor* dialog is accessed by choosing the **Design » Rules** command from the main menus.
Note that if the
Constraint Manager
functionality was available at the moment of creating the PCB project, the
Constraint Manager
is used to define design constraints for that project. In this case, the
PCB Rule and Constraints Editor
dialog will not be available in the PCB editor. Otherwise, the previous approaches to define design constraints (
design directives
and the
PCB Rule and Constraints Editor
dialog) can only be used.
The *PCB Rules and Constraints Editor* dialog has two sections:
The left-hand side of the dialog presents a tree that lists available rule categories, rule types in each category, and individual rules of each type that are currently defined.
The right-hand side of the dialog presents information in relation to what is currently selected in the tree. For example, select an individual rule to show the settings for that rule.
| ❯ ❮ 1 Javascript |
|---|
| Click the Design Rules entry to access a summary listing of all specific rules that have been defined for the design. Click a category entry to access a summary listing of all specific rules that have been defined for all associated design rule types of that category. Click on the entry for a specific rule to access controls for managing its definition. |
Design rules have three groups of settings described below and shown on the images afterward:
1. Main attributes of the rule – here, you can give the rule a meaningful name and add an optional comment.
2. Rule scope – defines specific objects within a design that the rule targets. Depending on the rule type, one (for a unary rule that defines the required behavior of an object) or two (for a binary rule that defines the interaction between two objects) scopes should be defined.
3. Rule constraints – specific constraints for the rule.
| ❯ ❮ 1 Javascript |
|---|
| Rules of the Width type are unary rules. A single scope ( Where the Object Matches ) should be defined for a unary rule. Rules of the Clearance type are binary rules. Two scopes ( Where the First Object Matches and Where the Second Object Matches ) should be defined for a binary rule. |
To create a new rule, right-click the required rule type in the dialog's tree and select the **New Rule** command from the context menu. The new rule will be added to the tree under the selected category. Select the rule's entry in the tree to edit it.
[![](../../reference-pics/pcb__Dlg_PCBRulesAndConstraints_NewRule_AD23.webp)](../../reference-pics/pcb__Dlg_PCBRulesAndConstraints_NewRule_AD23.webp)
When there are multiple rules of the same type targeting the same object(s), the PCB editor uses the rule priority to ensure the highest priority applicable rule is applied. Click the **Priorities** button at the bottom of the *PCB Rules and Constraints Editor* dialog to open the *Edit Rule Priorities* dialog and change the priorities as required. 1 is the highest priority. When a new rule is added (using the **New Rule** command), it is given the highest priority.
[![](../../reference-pics/pcb__Dlg_PCBRulesAndConstraints_EditRulePriorities_AD23.webp)](../../reference-pics/pcb__Dlg_PCBRulesAndConstraints_EditRulePriorities_AD23.webp)
Learn more about working with PCB design rules and specific rule types: [Defining, Scoping & Managing PCB Design Rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) , [PCB Design Rule Types](/documentation/altium-designer/pcb/design-rule-types) .
## Placing Components
When the design data is transferred from the PCB project's schematics to the PCB document (using the **Design » Update PCB Document** command from the main menus of the schematic editor and the following ECO execution process), the default footprints of components used in the schematics will be placed in arbitrary positions in the PCB document. Component pads will be connected by connection lines, according to the nets (connected component pins) defined in schematics.
[![A PCB after updating from schematics.](../../reference-pics/pcb__PCB_ComponentsAfterECO_AD23.webp)](../../reference-pics/pcb__PCB_ComponentsAfterECO_AD23.webp)
A PCB after updating from schematics.
The basic techniques to define location of a component on a PCB are:
To move a component to the required location, Click, Hold&Drag then release the mouse button to place it.
To rotate a component, press Spacebar while dragging it.
To flip a component to the other side of the board, press L while dragging it.
The connection lines are automatically re-optimized as you move a component. Use them to help orient and position the components to reduce the number of connection line cross-overs.
Selected objects can also be moved using the keyboard rather than the mouse. To do this, hold `Ctrl` , then each time you press an `arrow key` , the selection will move one grid step in the direction of that arrow. Include the `Shift` key to move selected objects in 10 snap grid steps.
As you move a component with the mouse, you can constrain it to an axis by holding the `Alt` key. The component will attempt to hold the same horizontal axis (if moving horizontally) or vertical axis (if moving vertically); move it further from the axis to override this behavior or release the `Alt` key.
Learn more about connectivity on a PCB and placing components: [Understanding Connectivity on Your PCB](/documentation/altium-designer/pcb/understanding-connectivity) , [Component Placement](/documentation/altium-designer/pcb/placing-components) .
## Routing the Board
Routing is the process of laying tracks, arcs, and vias on the board to connect the component pads. The PCB editor suggests tools, including interactive routing tools, to help with routing connections on your board.
Because the routing tools are rule-driven, it is essential to configure the design rule before you start routing. The main design rules used during the interactive routing process are:
The Clearance rule (the Electrical category) – defines how close the routes for the net being routed are allowed to get to other objects on the board.
The Width rule (the Routing category) – defines the width of routes for the net being routed.
The Routing Via Style (the Routing category) – defines the diameter and hole size of vias placed when switching layers during routing.
It is also recommended to set a snap grid suitable for routing.
While it might be tempting to select a very fine routing grid so that routing can effectively be placed anywhere, this is not a good approach. Why? Because the point of setting the grid to be equal to or a fraction of the track+clearance is to ensure that the tracks are placed so that they do not waste potential routing space, which can happen if a very fine grid is used.
To route a single connection, the Interactive Routing tool is used. The process is as follows:
1. Select the **Route » Interactive Routing** command from the main menus.
2. Click a component pad from which you want to start routing.
3. Position the cursor, then click in the design space to place the routes up to the cursor. Continue to define the route path.
4. Click the target pad to finish routing the connection. The connection will be automatically released, and you will remain in interactive routing mode, ready to route the next connection.
5. Right-click to exit interactive routing mode.
Notes on interactive routing:
As you move the cursor close to a pad during interactive routing, it will automatically snap to the center of the pad. This is the object hotspot feature pulling the cursor to the hotspot of the nearest electrical object. Sometimes, the feature pulls the cursor when you do not want it to. In this situation, press the `Ctrl` key to temporarily inhibit snapping. Alternatively, use the `Shift+E` shortcut to cycle the **Hotspot Snap** mode through the three possible states – **Hotspot Snap (All Layers)** / **Hotspot Snap** (only snaps on the current layer) / **Off** . The current mode is displayed on the Status Bar (nothing is displayed there when the feature is off). Learn more about [Working with the Cursor-Snap System](/documentation/altium-designer/pcb/cursor-snap-system) .
During interactive routing, you can use the following shortcuts:
 
 
*
*
T
a
b
*
*
 
t
o
 
p
a
u
s
e
 
r
o
u
t
i
n
g
 
a
n
d
 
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
 
o
p
t
i
o
n
s
.
 
W
h
e
n
 
d
o
n
e
,
 
c
l
i
c
k
 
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
4
2
5
6
/
B
t
n
_
P
a
u
s
e
-
N
o
B
G
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
U
0
i
N
k
s
n
2
x
k
G
t
o
v
G
e
b
y
H
Q
C
s
D
R
O
D
M
8
F
s
X
M
)
 
!
[
C
l
i
c
k
 
a
n
d
 
d
r
a
g
 
t
o
 
m
o
v
e
]
(
d
a
t
a
:
i
m
a
g
e
/
g
i
f
;
b
a
s
e
6
4
,
R
0
l
G
O
D
l
h
A
Q
A
B
A
P
A
B
A
P
/
/
/
w
A
A
A
C
H
5
B
A
E
K
A
A
A
A
L
A
A
A
A
A
A
B
A
A
E
A
A
A
I
C
R
A
E
A
O
w
=
=
)
 
​
 
b
u
t
t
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
 
t
o
 
r
e
t
u
r
n
 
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
 
s
t
y
l
e
s
:
 
T
r
a
c
k
 
4
5
,
 
L
i
n
e
 
4
5
/
9
0
 
W
i
t
h
 
A
r
c
,
 
A
n
y
 
A
n
g
l
e
,
 
e
t
c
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
 
 
*
*
S
h
i
f
t
+
R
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
:
 
W
a
l
k
a
r
o
u
n
d
 
O
b
s
t
a
c
l
e
s
,
 
P
u
s
h
 
O
b
s
t
a
c
l
e
s
,
 
I
g
n
o
r
e
 
O
b
s
t
a
c
l
e
s
,
 
e
t
c
.
 
 
*
*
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
W
h
e
e
l
 
S
c
r
o
l
l
*
*
 
t
o
 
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
 
a
n
d
 
i
n
s
e
r
t
 
a
 
v
i
a
.
 
 
*
*
S
h
i
f
t
+
F
1
*
*
 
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
 
l
i
s
t
 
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
 
r
o
u
t
i
n
g
 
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
During routing, track segments are displayed in different ways (as shown in the images below): ![Solid segments are placed, hatched are proposed but not committed, and hollow is the look-ahead segment.](../../reference-pics/pcb__Tutorial_PCB_Routing_LookAheadOn_AD24.webp) ![](../../reference-pics/pcb__Tutorial_PCB_Routing_LookAheadOff_AD24.webp)
Solid segments are placed, hatched are proposed but not committed, and hollow is the look-ahead segment.
 
 
*
*
S
o
l
i
d
*
*
 
–
 
t
h
e
 
s
e
g
m
e
n
t
 
h
a
s
 
b
e
e
n
 
p
l
a
c
e
d
.
 
 
*
*
H
a
t
c
h
e
d
*
*
 
–
 
h
a
t
c
h
e
d
 
s
e
g
m
e
n
t
s
 
a
r
e
 
p
r
o
p
o
s
e
d
 
b
u
t
 
u
n
c
o
m
m
i
t
t
e
d
;
 
t
h
e
y
 
w
i
l
l
 
b
e
 
p
l
a
c
e
d
 
w
h
e
n
 
y
o
u
 
c
l
i
c
k
.
 
 
*
*
H
o
l
l
o
w
*
*
 
–
 
t
h
i
s
 
i
s
 
r
e
f
e
r
r
e
d
 
t
o
 
a
s
 
t
h
e
 
l
o
o
k
-
a
h
e
a
d
 
s
e
g
m
e
n
t
,
 
i
t
 
a
l
l
o
w
s
 
y
o
u
 
t
o
 
w
o
r
k
 
o
u
t
 
w
h
e
r
e
 
t
h
e
 
l
a
s
t
 
p
r
o
p
o
s
e
d
 
s
e
g
m
e
n
t
 
s
h
o
u
l
d
 
e
n
d
.
 
T
h
i
s
 
s
e
g
m
e
n
t
 
i
s
 
*
n
o
t
*
 
p
l
a
c
e
d
 
w
h
e
n
 
y
o
u
 
c
l
i
c
k
 
u
n
l
e
s
s
 
t
h
e
 
n
e
x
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
 
r
o
u
t
e
.
 
I
n
 
t
h
i
s
 
s
i
t
u
a
t
i
o
n
,
 
t
h
e
 
*
*
A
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
 
T
e
r
m
i
n
a
t
e
 
R
o
u
t
i
n
g
*
*
 
o
p
t
i
o
n
 
k
i
c
k
s
 
i
n
 
a
n
d
 
o
v
e
r
r
i
d
e
s
 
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
 
l
o
o
k
-
a
h
e
a
d
 
b
e
h
a
v
i
o
r
.
 
T
h
e
 
l
o
o
k
-
a
h
e
a
d
 
m
o
d
e
 
c
a
n
 
b
e
 
t
o
g
g
l
e
d
 
o
n
/
o
f
f
 
u
s
i
n
g
 
t
h
e
 
`
1
`
 
s
h
o
r
t
c
u
t
 
d
u
r
i
n
g
 
r
o
u
t
i
n
g
.
An excellent feature to help visualize the amount of space available for routing is the ability to display clearance boundaries around all other net objects ( ![](../../reference-pics/pcb__Tutorial_PCB_Routing_ClearanceBoundaries_AD24.webp) ). Use the `Ctrl+W` shortcut to toggle the clearance boundaries off and on. When the feature is enabled and a net is being routed, all other net objects display a clearance boundary defined by the applicable electrical clearance constraint. It is not possible to cross this boundary during routing.
During routing, a wealth of useful details, including the name of the net and the current width setting, is available in the Heads-Up display and on the Status Bar ( ![](../../reference-pics/pcb__Tutorial_PCB_Routing_HUD_StatusBar_AD24.webp) ).
Rather than routing all the way to the target pad, you can also press `Ctrl+Click` to use the *Auto-Complete* function and instruct the routing engine to attempt to route the entire connection. Auto-complete behaves in the following ways:
 
 
I
t
 
t
a
k
e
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
 
p
a
t
h
,
 
w
h
i
c
h
 
m
a
y
 
n
o
t
 
b
e
 
t
h
e
 
b
e
s
t
 
p
a
t
h
 
a
s
 
y
o
u
 
n
e
e
d
 
t
o
 
a
l
w
a
y
s
 
c
o
n
s
i
d
e
r
 
p
a
t
h
s
 
f
o
r
 
o
t
h
e
r
 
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
 
y
e
t
 
t
o
 
b
e
 
r
o
u
t
e
d
.
 
I
f
 
y
o
u
 
a
r
e
 
i
n
 
P
u
s
h
 
m
o
d
e
,
 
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
 
c
a
n
 
p
u
s
h
 
e
x
i
s
t
i
n
g
 
r
o
u
t
e
s
 
t
o
 
r
e
a
c
h
 
t
h
e
 
t
a
r
g
e
t
.
 
 
O
n
 
l
o
n
g
e
r
 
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
,
 
t
h
e
 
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
 
p
a
t
h
 
m
a
y
 
n
o
t
 
a
l
w
a
y
s
 
b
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
 
a
s
 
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
 
p
a
t
h
 
i
s
 
m
a
p
p
e
d
 
s
e
c
t
i
o
n
 
b
y
 
s
e
c
t
i
o
n
,
 
a
n
d
 
c
o
m
p
l
e
t
e
 
m
a
p
p
i
n
g
 
b
e
t
w
e
e
n
 
s
o
u
r
c
e
 
a
n
d
 
t
a
r
g
e
t
 
p
a
d
s
 
m
a
y
 
n
o
t
 
b
e
 
p
o
s
s
i
b
l
e
.
 
 
Y
o
u
 
c
a
n
 
a
l
s
o
 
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
 
(
 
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
 
)
 
d
i
r
e
c
t
l
y
 
o
n
 
a
 
p
a
d
 
o
r
 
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
 
l
i
n
e
.
There is no single solution to routing a board, so it is inevitable that you will want to change the routing. The PCB editor includes features and tools to help with this. There are two approaches: reroute or rearrange.
*Reroute* – select the **Route » Interactive Routing** command and start routing at any point of an existing route to redefine the connection path. The Loop Removal feature will automatically remove any redundant track segments (and vias) as soon as you close the loop and right-click to indicate you are finished.
*Rearrange* – `Click, Hold&Drag` to interactively slide or drag track segments across the board.
Learn more about routing the PCB: [Routing the PCB](/documentation/altium-designer/pcb/routing) .
## Placing Polygons
To cover a signal layer of the PCB with a large area of copper, a polygon pour can be used. A polygon pour automatically pours around existing objects, connecting only to objects on the same net as the polygon pour. Clearances and connection properties are controlled by the applicable Clearance and Polygon Connection Style design rules.
To place a polygon pour:
1. Select the Place » Polygon Pour command from the main menus.
2. During placement, you can press the Tab key to open the Properties panel and configure the properties of the polygon being placed: net, layer, fill mode, etc. When done, click the button in the design space to return to placement mode.
3. Position the cursor and click to anchor the starting vertex for the polygon pour.
4. Move the cursor ready to place the second vertex and click to place it. Press **Shift+Spacebar** to cycle through the five available corner modes: 45 degree, 45 degree with arc, 90 degree, 90 degree with arc, and Any Angle. Press **Spacebar** to toggle between the two corner direction sub-modes. When in either of the arc corner modes, hold the " **,** " or " **.** " keys to shrink or grow the arc. Hold the **Shift** key as you press to accelerate arc resizing.
5. Continue to move the mouse and click to place further vertices.
6. After placing the final vertex, right-click to close and complete the polygon pour placement. There is no need to manually close the polygon shape as the PCB editor will automatically complete the shape by connecting the start point to the final point placed.
7. Continue placing further polygon pours or right-click to exit placement mode.
When a polygon pour is modified (for example, its shape or properties have been changed), it must be repoured to reflect the modifications. To repour a polygon, click the **Repour** button at the top of the *Properties* panel when the polygon is selected.
Learn more about polygon pours: [Polygons on Signal Layers](/documentation/altium-designer/pcb/signal-layer-polygons) .
## Performing a Design Rule Check
The PCB editor provides Design Rules Checking (DRC) functions to check that your design conforms to the enabled design rules.
Configuration for design rule checking is performed in the *Design Rule Checker* dialog accessed through the **Tools » Design Rule Check** command from the main menus.
Click the **Report Options** entry in the tree on the left-hand side of the dialog to configure additional options that are available when running a Batch DRC.
Click the **Rules to Check** entry or an entry for a specific rule category to load the dialog with a list of rule types and enable each rule type for Online and/or Batch DRC as required:
 
 
O
n
l
i
n
e
 
D
R
C
 
–
 
t
h
e
 
c
h
e
c
k
 
w
i
l
l
 
b
e
 
p
e
r
f
o
r
m
e
d
 
i
n
 
r
e
a
l
-
t
i
m
e
 
a
s
 
y
o
u
 
d
e
s
i
g
n
.
 
 
B
a
t
c
h
 
D
R
C
 
–
 
t
h
e
 
c
h
e
c
k
 
w
i
l
l
 
b
e
 
p
e
r
f
o
r
m
e
d
 
a
s
 
a
 
b
a
t
c
h
 
p
r
o
c
e
s
s
 
b
y
 
c
l
i
c
k
i
n
g
 
t
h
e
 
*
*
R
u
n
 
D
e
s
i
g
n
 
R
u
l
e
 
C
h
e
c
k
*
*
 
b
u
t
t
o
n
 
i
n
 
t
h
e
 
d
i
a
l
o
g
,
 
w
i
t
h
 
r
e
s
u
l
t
s
 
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
M
e
s
s
a
g
e
s
*
 
p
a
n
e
l
 
a
n
d
 
a
n
 
o
p
t
i
o
n
a
l
 
g
e
n
e
r
a
t
e
d
 
r
e
p
o
r
t
.
A long list of violations can initially seem overwhelming. A good approach to managing this is to disable and enable rule types in the *Design Rule Check* dialog at different stages of the design process. It is not advisable to disable the design rules themselves if there are violations, just the checking of them. For example, you would always disable the **Un-Routed Net** check until the board is fully routed.
| ❯ ❮ 1 Javascript |
|---|
When running an Online or Batch DRC, detected rule violations will be indicated in the design space (using the custom violation graphics and/or violation overlay). Some examples of violations in the design space are shown below:
[![Tracks offending a Width rule. The violation is indicated by both custom violation graphics and violation overlay.](../../reference-pics/pcb__DRC_ViolationGraphics_ViolationLayout_AD23.webp)](../../reference-pics/pcb__DRC_ViolationGraphics_ViolationLayout_AD23.webp)
Tracks offending a Width rule. The violation is indicated by both custom violation graphics and violation overlay.
[![A track offending a Net Antennae rule. The violation is indicated by custom violation graphics.](../../reference-pics/pcb__DRC_ViolationGraphics_AD23.webp)](../../reference-pics/pcb__DRC_ViolationGraphics_AD23.webp)
A track offending a Net Antennae rule. The violation is indicated by custom violation graphics.
You can configure how violations of different rule types are displayed in the design space using the [PCB Editor – DRC Violations Display page](/documentation/altium-designer/preferences/pcb-editor#drc_violations_display) of the *Preferences* dialog.
Based on information on how much a violation has failed, you can decide how best to resolve the violation. For example, if the minimum solder mask sliver constraint is set to 0.25 mm and the actual sliver is 0.24 mm, then the situation is not that bad and you may be able to adjust the constraint to accept this value. But if the actual sliver value is 0.02, then that is probably not a situation that can be resolved by adjusting the constraint.
The detail is included in the *Messages* panel. The actual value is detailed along with the specified value (for example, **0.017mm < 0.254mm** ).
You can also right-click on a violation and open the **Violations** sub-menu to examine what constraint is being violated and the violation conditions ( ![](../../reference-pics/pcb__Tutorial_ViolationsRCEx.webp) ).
The PCB editor also includes handy measurement tools that allow you measuring distance between two points, measuring selected objects (length of selected tracks and arcs), and measuring distance between two primitives. Refer to the [Measuring Distances on a PCB](/documentation/altium-designer/pcb/measuring-distances) page to learn more.
The *PCB Rules And Violations* panel is an excellent feature for locating and understanding violation conditions. It will default to show **[All Rules]** in the **Rule Classes** list. Once you have identified a rule type of interest, select that specific rule class so that only those violations are shown at the bottom of the panel. The panel details the violation type, the measured value, the constraint, and the objects that are in violation. Detected rule violations for the selected rule class or specific rule are also listed in the **Violations** region of the panel. Click a violation entry to highlight the violation in the design space, according to the setting at the top of the panel: **Mask** / **Dim** / **Normal** , **Select** , **Zoom** . Double-click on a violation to open the *Violation Details* dialog.​​​
[![](../../reference-pics/pcb__Pnl_PCBRulesAndViolations_NavigateToViolation_AD23.webp)](../../reference-pics/pcb__Pnl_PCBRulesAndViolations_NavigateToViolation_AD23.webp)
DRC can also be run for all rules, rules of a specific type, or a specific rule by right-clicking the associated entry in the *PCB Rules And Violations* panel and selecting the **Run DRC** command.
![Run DRC right from the PCB Rules And Violations panel. Running DRC for all defined Clearance rules is shown here.](../../reference-pics/pcb__Pnl_PCBRulesAndViolations_RunDRC_RuleClass_AD23.webp)
Run DRC right from the *PCB Rules And Violations* panel. Running DRC for all defined Clearance rules is shown here.
Learn more about DRC: [Design Rule Check (DRC)](/documentation/altium-designer/pcb/drc) .
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.