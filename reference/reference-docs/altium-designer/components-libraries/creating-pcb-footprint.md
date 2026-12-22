# Creating a PCB Footprint

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/creating-pcb-footprint_

The area that the component occupies on the fabricated board is defined by the component footprint. A typical footprint includes pads and a component overlay, and can also include any other mechanical details required. In the example footprint below, most of the component outline is defined on a mechanical layer (the green lines) rather than the (yellow) overlay, because this component will be mounted so that it hangs over a cutout in the board.
[![The footprint defines the space the component occupies and provides the points of connection from the component pins/pads to the routing on the board.](../../../reference-pics/Footprint_LED_2d_AD18_0.webp?VersionId=SJcyLQxwD7oNKrn_qLa0jr9eTVoWdUL9)](../../../reference-pics/Footprint_LED_2d_AD18_0.webp?VersionId=SJcyLQxwD7oNKrn_qLa0jr9eTVoWdUL9) [![](../../../reference-pics/Footprint_LED_3d_AD18_0.webp?VersionId=G23_LzwfP7XYGR1t.HjGR88nxtzHFO_W)](../../../reference-pics/Footprint_LED_3d_AD18_0.webp?VersionId=G23_LzwfP7XYGR1t.HjGR88nxtzHFO_W)
The footprint defines the space the component occupies and provides the points of connection from the component pins/pads to the routing on the board.
The component that is mounted on that footprint can be modeled using [3D Body](/documentation/altium-designer/pcb/3d-bodies) objects. The 3D Body object is used as a container into which a generic MCAD format model can be imported, as shown in the image below.
![A suitable MCAD model can be imported into a 3D Body object.](../../../reference-pics/Led_Step_AD18_0.webp?VersionId=lNPDJywqBEcKG.VmDbY6NZUsDALEhuQn)
A suitable MCAD model can be imported into a 3D Body object.
Even with a rich set of resources providing ready-made PCB components (such as the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) ), it is likely that at some point in your career, you will need to create a custom PCB component. PCB component footprints are created in the PCB Footprint editor using the same set of primitive objects available in the PCB editor. In addition to footprints, company logos, fabrication definitions, and other objects required during board design can also be saved as PCB components.
## Creating a New PCB Footprint
Footprints can be created directly in your connected Workspace. To do this:
1. Select **File » New » Library** from the main menus, then in the *New Library* dialog that opens, select **Create Library Content » Footprint** from the **Workspace** region of the dialog. [![Create a new Workspace Footprint using the New Library dialog](../../../reference-pics/Dlg_NewLibrary_Workspace_CreateFootprint_AD23.webp?VersionId=OgZVIeiZPZXsnlyu0KiqiC5y3BntyhKW)](../../../reference-pics/Dlg_NewLibrary_Workspace_CreateFootprint_AD23.webp?VersionId=OgZVIeiZPZXsnlyu0KiqiC5y3BntyhKW)
Create a new Workspace Footprint using the *New Library* dialog
2. In the *Create New Item* dialog that opens, enter the required information, make sure that the **Open for editing after creation** option is enabled and click **OK** . The Workspace Footprint will be created and the temporary PCB Footprint editor will open, presenting a `.PcbLib` document as the active document. This document will be named according to the Item-Revision, in the format: `<Item><Revision>.PcbLib` (e.g., `PCC-001-0001-1.PcbLib` ). Use the document to define the footprint as described below . [![Example of editing the initial revision of a Workspace Footprint – the temporary PCB footprint editor provides the document with which to define your footprint.](../../../reference-pics/Footprints_DirectEditingEx_AD21_8.webp?VersionId=hx7aQQfiFAyAzLAPN51W6vBHfLEYL_0T)](../../../reference-pics/Footprints_DirectEditingEx_AD21_8.webp?VersionId=hx7aQQfiFAyAzLAPN51W6vBHfLEYL_0T)
Example of editing the initial revision of a Workspace Footprint – the temporary PCB footprint editor provides the document with which to define your footprint.
3. When the footprint is defined as required, save it to the Workspace using the Save to Server control to the right of the footprint's entry within the Projects panel. The Edit Revision dialog will appear, in which you can change Name, Description, and add release notes as required. The document and editor will close after saving.
A saved Workspace Footprint can be used when defining a component using the Component Editor in its [Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing#M) or [Batch Component Editing mode](/documentation/altium-designer/components-libraries/batch-component-editing#ML) .
Workspace Footprints can be browsed using the *Components* panel. Enable visibility of models by clicking the ![](../../../reference-pics/AD-But_LibraryManagement.webp) button at the top of the panel and selecting **Models** , then select the **Footprints** category.
[![](../../../reference-pics/Pnl_Components_BrowseFootprints_AD23.webp?VersionId=57WYlC_CeJAxt0MGES9_sGD4DmrmpI8f)](../../../reference-pics/Pnl_Components_BrowseFootprints_AD23.webp?VersionId=57WYlC_CeJAxt0MGES9_sGD4DmrmpI8f)
To edit a Workspace Footprint, right-click its entry in the *Components* panel and select the **Edit** command. Once again, the temporary editor will open, with the footprint opened for editing. Make changes as required, then save the document into the next revision of the Workspace Footprint.
When you make a change to a Workspace footprint, the moment you save that change into a new revision of the footprint, any Workspace components that use that footprint will become effectively out of date, still using the previous revision. In most cases, you will no doubt want to re-save those Workspace components, with the respective model links updated to use the latest revisions available. To streamline this process, a Workspace, in conjunction with Altium Designer, facilitates the ability to update parent components – at the point of re-saving a Workspace footprint – after having made any modifications to that footprint through the direct editing feature. For more information about updating parent components when saving a domain model, refer to the [Creating & Editing Content](/documentation/altium-designer/connected-workspace/items/creating-editing-content#updating_parent_components_when_saving_a_domain_model) page.
You can also update the Workspace Footprint being used by a Workspace Component directly on-the-fly, as part of editing that Workspace Component in the Component Editor in its [Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing#direct_editing_of_linked_models) or [Batch Component Editing mode](/documentation/altium-designer/components-libraries/batch-component-editing#direct_editing_of_linked_models) .
From a designer's perspective, a Workspace Component gathers together all information needed to represent that component across all design domains, within a single entity. It could therefore be thought of as a container in this respect – a 'bucket' into which all domain models and parametric information is stored. In terms of its representation in the various domains, a Workspace Component doesn't contain the Workspace domain models themselves, but rather links to these models. These links are specified when defining the component.
PCB footprints can also be created in the Workspace as part of importing existing, older generation (SchLib, PcbLib, IntLib, DbLib, SVNDbLib) libraries of components. The interface to this process – the **Library Importer** – presents an intuitive flow that takes initial selected libraries, and imports them to your Workspace. Learn more about the [Library Importer](/documentation/altium-designer/components-libraries/importing-existing-libraries-workspace) .
A new Workspace Footprint can also be created when defining a Workspace Component in the [Component Editor in its Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing#M) .
A footprint can also be created as part of a [file-based PCB footprint library](/documentation/altium-designer/components-libraries/file-based-libraries/pcb) .
## Defining a PCB Footprint
Footprints are always built on the top side, regardless of which final side of the board they are placed, using the same set of tools and design objects available in the PCB editor. Layer-specific attributes, such as surface mount pads and solder mask definitions, are automatically transferred to appropriate bottom-side layers when you flip the footprint to the other side of the board during component placement.
Design objects can be placed on any layer, however, the outline is normally created on the Top Overlay (silkscreen) layer and the pads on the multi-layer (for thru-hole component pins) or the top signal layer (for surface mount component pins). When you place the footprint on a PCB, all objects that make up the footprint will be assigned to their defined layers.
![2D and 3D views of a footprint for a joystick component. The 3D image shows the imported STEP model for the component. Note that the pads and component overlay can be seen below the STEP model.](../../../reference-pics/2D-3DJoystickcomponent.webp?VersionId=I0S0rBfngSoMBa1Euc0UQ_UcOfgvCjw3)
2D and 3D views of a footprint for a joystick component. The 3D image shows the imported STEP model for the component. Note that the pads and component overlay can be seen below the STEP model.
The footprints shown on this page are only to illustrate the procedures required; they are not dimensionally accurate. Always check the specifications of a new footprint against the manufacturer's datasheet.
The typical sequence for manually creating a component footprint is:
1. Prepare the design space: define snap options, configure grids and guides - learn more .
2. Footprints should be built around the design space reference point at the center of the PCB footprint editor. This reference point is actually the relative origin for the design space and is the point by which the component footprint is picked-up by the cursor in Place and Move operations (depending on the current Object Snap Options in the PCB Editor – General page of the Preferences dialog). Use the J, R shortcut keys to jump directly to the reference point. If you have forgotten to move to the reference point before beginning to build your footprint, you can bring the reference pad to your footprint using the Edit » Set Reference sub-menu commands: The chosen point will be set to `0,0` - it becomes the new relative origin and all primitives will have their locations updated relative to this point.
  **Pin 1** - set the component reference point to be pin 1 of the component footprint.
  **Center** - set the component reference point to be the center of the component footprint.
  **Location** - set the component reference point to a user-defined location.
3. Place the [pads](/documentation/altium-designer/pcb/pads-vias) ( **Place** **»** **Pad** ) according to the component requirements. After running the Place Pad command but prior to placing the first pad, press the **Tab** key to open the *Properties* panel to define all the pad properties, including the pad **Designator** , **Size and Shape** , **Layer** , and **Hole Size** (for a thru-hole pad). The Designator automatically increments for subsequent pad placements. For a surface mount pad, set the **Layer** to `Top Layer` . For a thru-hole pad, set the **Layer** to `Multi-Layer` . Some footprints require pads that have an irregular shape. This can be done using pad objects of Custom Shape. To learn more, refer to the [Customizing a Pad Stack](/documentation/altium-designer/pcb/custom-pad-stack#working_with_custom_pad_shapes) page. One of the most important procedures in creating a new component footprint is placing the pads that will be used to solder the component to the PCB. These must be placed in exactly the right positions to correspond to the pins on the physical device. Some care should also be exercised when designating pads since it is this property that Altium Designer uses when mapping from pin numbers on the schematic symbol.
4. To ensure accurate placement of the pads, consider setting up a grid specifically for the task. Use the **Ctrl+G** shortcut keys to open the [Cartesian Grid Editor dialog](/documentation/altium-designer/pcb-dlg-gridmanagerformgrid-manager-ad) and the **Q** key to toggle the grid from Imperial to Metric.
5. To accurately place a pad while moving it with the mouse, use the keyboard arrow keys to move the cursor in current grid increments. Additionally, holding **Shift** will move in steps of 10 times the grid. The current X, Y location is displayed on the Status bar and also in the Heads Up display. The Heads Up Display contains both the location and the delta from the last click location to the current cursor location. Use the **Shift+H** shortcut to toggle the Heads Up display on and off. Alternatively, double-click to edit a placed pad and enter the required X and Y locations in the *Properties* panel.
6. To check a distance between two points in the design space, use the **Reports » Measure Distance** (shortcut **Ctrl+M** ). Follow the prompts on the Status bar.
7. Pad-specific attributes, such as solder mask and paste mask, are automatically calculated based on the pad dimensions and applicable mask design rules. While mask settings can be defined manually for each pad, doing so makes it difficult to modify these settings later during the board design process. Typically this is done only when it is not possible to target the pads by design rules. Note that rules are defined in the PCB editor during board design.
8. Use tracks, arcs and other primitive objects to define the component outline that appears on the PCB silkscreen on the Top Overlay layer. If the component is flipped to the bottom of the board during placement, the overlay is automatically transferred to the Bottom Overlay layer.
9. Place tracks and other primitive objects on a mechanical layer to define extra mechanical detail, such as a placement courtyard. Mechanical layers are general-purpose layers. You should allocate the function of these layers and use them consistently across their footprints.
10. Place [3D Body objects](/documentation/altium-designer/pcb/3d-bodies) to define the three-dimensional shape of the physical component to be mounted on the PCB. A 3D Body object added to a footprint may make reference to a [3D model uploaded to the connected Workspace](/documentation/altium-designer/pcb/3d-bodies/additional-tools#uploading_3d_models_to_connected_workspace) .
11. The Designator and Comment strings are automatically added to the footprint’s Overlay layer during placement into the PCB design space. Additional Designator and Comment strings can be included by placing the `.Designator` and `.Comment` special strings on a mechanical layer. When placing Designator and Comment strings, a Layer Pair needs to be defined in the PCB editor. This ensures that the strings will be tied to the side of the board on which the component is mounted and must flip to the other side of the board when the component is flipped. For more information, see the Handling Special Layer-specific Requirements section below.
12. Define the properties of the footprint (e.g., its name and description) on the **Footprint** tab of the *Properties* panel in its **Library Options** mode (active when no object is selected in the design space, can be accessed using the **Tools » Footprint Properties** command from the main menus). Refer to the section below to learn more about the options and controls available under the panel's **Footprint** tab.
For a standardized pad/via definition across all footprints, the Pad/Via library ( *.PvLib ) can be used for Pad/Via placement – learn more .
The PCB Footprint editor also provides some Wizards to expedite the footprint creation process:
 
 
T
h
e
 
I
P
C
 
C
o
m
p
l
i
a
n
t
 
F
o
o
t
p
r
i
n
t
 
W
i
z
a
r
d
 
–
 
g
e
n
e
r
a
t
e
s
 
a
 
P
C
B
 
f
o
o
t
p
r
i
n
t
 
t
h
a
t
 
i
s
 
t
r
u
l
y
 
c
o
m
p
l
i
a
n
t
 
w
i
t
h
 
R
e
v
i
s
i
o
n
 
B
 
o
f
 
t
h
e
 
I
P
C
 
s
t
a
n
d
a
r
d
 
7
3
5
1
 
–
 
G
e
n
e
r
i
c
 
R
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
 
f
o
r
 
S
u
r
f
a
c
e
 
M
o
u
n
t
 
D
e
s
i
g
n
 
a
n
d
 
L
a
n
d
 
P
a
t
t
e
r
n
 
S
t
a
n
d
a
r
d
 
–
 
l
e
a
r
n
 
m
o
r
e
 
.
 
 
T
h
e
 
I
P
C
 
C
o
m
p
l
i
a
n
t
 
F
o
o
t
p
r
i
n
t
s
 
B
a
t
c
h
 
G
e
n
e
r
a
t
o
r
 
–
 
w
h
e
n
 
w
o
r
k
i
n
g
 
w
i
t
h
 
a
 
f
i
l
e
-
b
a
s
e
d
 
P
C
B
 
f
o
o
t
p
r
i
n
t
 
l
i
b
r
a
r
y
 
,
 
u
s
e
 
t
h
e
 
I
P
C
 
C
o
m
p
l
i
a
n
t
 
F
o
o
t
p
r
i
n
t
s
 
B
a
t
c
h
 
G
e
n
e
r
a
t
o
r
 
t
o
 
q
u
i
c
k
l
y
 
g
e
n
e
r
a
t
e
 
m
u
l
t
i
p
l
e
 
f
o
o
t
p
r
i
n
t
s
,
 
a
t
 
m
u
l
t
i
p
l
e
 
d
e
n
s
i
t
y
 
l
e
v
e
l
s
 
–
 
l
e
a
r
n
 
m
o
r
e
 
.
 
 
T
h
e
 
F
o
o
t
p
r
i
n
t
 
W
i
z
a
r
d
 
–
 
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
 
s
e
l
e
c
t
 
f
r
o
m
 
v
a
r
i
o
u
s
 
p
a
c
k
a
g
e
 
t
y
p
e
s
 
a
n
d
 
f
i
l
l
 
i
n
 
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
 
a
n
d
 
i
t
 
w
i
l
l
 
t
h
e
n
 
b
u
i
l
d
 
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
 
f
o
o
t
p
r
i
n
t
 
f
o
r
 
y
o
u
 
–
 
l
e
a
r
n
 
m
o
r
e
 
.
## Preparing the Design Space
The default is to display the grids using dots. If you prefer, grids can be displayed using lines. This is configured in the *Grid Editor* dialog, accessed by clicking the **Properties** button in the *Properties* panel as shown in the image below. Alternatively, press the **Ctrl+G** shortcut to open the dialog.
[![In the image, the fine grid is displayed as dots, and the coarse grid is displayed as lines.](../../../reference-pics/GridManager-combo.webp?VersionId=h.GeXnb7o93OERLSorzH4HCGErQg6hwv)](../../../reference-pics/GridManager-combo.webp?VersionId=h.GeXnb7o93OERLSorzH4HCGErQg6hwv)
In the image, the fine grid is displayed as dots, and the coarse grid is displayed as lines.
### Properties Panel
When editing a footprint in the PCB footprint editor and when no design object is currently selected in the design space, the *Properties* panel presents the **Library Options** .
The following collapsible sections contain information about the options and controls available under the panel's **General** tab:
**Selection Filter**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_General_SelectionFilter_AD23_0.webp?VersionId=cbBdPc7URmaPsmCWfPYpDiTKu5m6p6xF)
The options in this section of the panel determine which PCB footprint objects may be selected in the design space.
All Objects button – select remove object filtering so that all types of objects may be selected.
Object buttons – toggle each object button to enable/disable the ability to select that object type.
**Snap Options**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_General_SnapOptions_AD23_0.webp?VersionId=SAgSzGpX0uYe0Qe7GUegvMJ7rQ2zZDeH)
Grids – used to toggle whether the cursor will snap to the active design space grid. When this option is enabled the cursor will pull, or snap, to the nearest snap grid location. The active snap grid is displayed on the Status bar, and in the PCB editor Heads Up display ( Shift+H shortcut to toggle on/off).
Guides – used to toggle whether the cursor will snap to manually placed linear or point Snap Guides. A Snap Guide will override the Snap Grid.
Axes – used to toggle whether the cursor will axially align (in either the X or Y direction) to the enabled Objects for snapping. The Axis Snap Range defines the distance within which X or Y axial alignment will occur. A dynamic alignment guideline is displayed when alignment is achieved from the current cursor location to the axially-aligned object snap point (hotspot).
Snapping – select directly or use the Shift+E shortcut to select whether you want to snap to objects on:
 
 
A
l
l
 
L
a
y
e
r
s
 
–
 
e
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
 
a
l
l
o
w
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
s
n
a
p
 
t
o
 
a
n
y
 
e
l
e
c
t
r
i
c
a
l
 
o
b
j
e
c
t
 
o
n
 
a
n
y
 
v
i
s
i
b
l
e
 
l
a
y
e
r
.
 
 
C
u
r
r
e
n
t
 
L
a
y
e
r
 
–
 
e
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
 
a
l
l
o
w
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
o
n
l
y
 
r
e
c
o
g
n
i
z
e
 
a
n
d
 
s
n
a
p
 
t
o
 
o
b
j
e
c
t
s
 
p
l
a
c
e
d
 
o
n
 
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
l
y
 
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
 
 
O
f
f
 
–
 
e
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
 
t
u
r
n
 
o
f
f
 
s
n
a
p
p
i
n
g
 
t
o
 
h
o
t
s
p
o
t
s
.
Objects for snapping
 
 
O
n
/
O
f
f
 
–
 
c
h
e
c
k
 
t
o
 
e
n
a
b
l
e
 
s
n
a
p
p
i
n
g
 
f
o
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
 
o
b
j
e
c
t
s
.
 
 
O
b
j
e
c
t
s
 
–
 
a
 
l
i
s
t
 
o
f
 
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
 
o
b
j
e
c
t
s
.
Snap Distance – when the cursor is within this distance from an enabled object snap point (and snapping is enabled for the active layer), the cursor will snap to that point.
Axis Snap Range – when the cursor is axially aligned and within this distance from an enabled object snap point (and the Axes button is enabled), a dynamic guideline will display to indicate that alignment has been achieved.
**Grid Manager**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_General_GridManager_AD23_0.webp?VersionId=2dzNGKqmZ.PS8kRL6IqIGHK2sPlaFmQJ)
Grid Manager – where local customized grids can be defined and managed, as well as the default Snap Grid for the board.
 
 
P
r
i
o
r
i
t
y
 
–
 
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
 
p
r
i
o
r
i
t
y
 
i
s
 
d
i
s
t
i
n
g
u
i
s
h
e
d
 
b
y
 
d
r
a
w
i
n
g
 
o
r
d
e
r
.
 
T
h
e
 
h
i
g
h
e
s
t
 
p
r
i
o
r
i
t
y
 
g
r
i
d
 
(
p
r
i
o
r
i
t
y
 
1
 
)
 
w
i
l
l
 
b
e
 
d
r
a
w
n
 
i
n
 
f
r
o
n
t
 
o
f
 
a
l
l
 
o
t
h
e
r
 
g
r
i
d
s
,
 
t
h
e
n
 
t
h
e
 
g
r
i
d
 
w
i
t
h
 
p
r
i
o
r
i
t
y
 
l
e
v
e
l
 
2
 
,
 
e
t
c
.
,
 
d
o
w
n
 
t
o
 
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
 
G
l
o
b
a
l
 
B
o
a
r
d
 
S
n
a
p
 
G
r
i
d
 
,
 
w
h
i
c
h
 
i
s
 
d
r
a
w
n
 
b
e
h
i
n
d
 
a
l
l
 
o
t
h
e
r
 
c
u
s
t
o
m
 
g
r
i
d
s
.
 
 
N
a
m
e
 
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
 
n
a
m
e
 
o
f
 
t
h
e
 
g
r
i
d
.
 
 
C
o
l
o
r
 
–
 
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
 
a
 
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
t
/
c
h
a
n
g
e
 
t
h
e
 
c
o
l
o
r
 
o
f
 
t
h
e
 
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
 
g
r
i
d
.
 
 
E
n
a
b
l
e
d
 
–
 
c
h
e
c
k
 
t
o
 
e
n
a
b
l
e
 
t
h
e
 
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
 
g
r
i
d
.
Add
 
 
A
d
d
 
C
a
r
t
e
s
i
a
n
 
G
r
i
d
 
–
 
c
l
i
c
k
 
t
o
 
a
d
d
 
a
 
C
a
r
t
e
s
i
a
n
 
g
r
i
d
.
 
 
A
d
d
 
P
o
l
a
r
 
G
r
i
d
 
–
 
c
l
i
c
k
 
t
o
 
a
d
d
 
a
 
P
o
l
a
r
 
g
r
i
d
.
 
P
o
l
a
r
 
g
r
i
d
s
 
e
n
a
b
l
e
 
y
o
u
 
t
o
 
m
o
r
e
 
e
a
s
i
l
y
 
d
e
s
i
g
n
 
n
o
n
-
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
 
f
e
a
t
u
r
e
s
 
a
n
d
 
b
o
a
r
d
s
.
Properties – click to open the respective grid editor dialog ( Cartesian Grid Editor or Polar Grid Editor ) to modify properties for the selected grid.
– click to delete the currently selected grid.
**Guide Manager**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_General_GuideManager_AD23_0.webp?VersionId=gZefWqfKLwz721NNZpPtdIkhi5su0oGJ)
Guide Manager – where a range of manual Snap Guides and Snap Points for the board can be defined and managed.
 
 
E
n
a
b
l
e
d
 
–
 
w
h
e
t
h
e
r
 
t
h
e
 
g
u
i
d
e
 
i
s
 
v
i
s
i
b
l
e
 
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
 
(
c
h
e
c
k
e
d
)
 
o
r
 
n
o
t
 
(
u
n
c
h
e
c
k
e
d
)
.
 
 
N
a
m
e
 
–
 
t
h
e
 
n
a
m
e
 
o
f
 
t
h
e
 
g
u
i
d
e
.
 
 
X
 
–
 
t
h
e
 
x
-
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
 
(
w
h
e
r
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
)
 
s
p
e
c
i
f
i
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
 
t
h
a
t
 
t
h
e
 
g
u
i
d
e
 
i
s
 
t
o
 
p
a
s
s
 
t
h
r
o
u
g
h
 
o
r
 
p
o
i
n
t
 
i
s
 
t
o
 
b
e
 
l
o
c
a
t
e
d
 
a
t
.
 
 
*
*
Y
*
*
 
–
 
t
h
e
 
y
-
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
 
(
w
h
e
r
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
)
 
s
p
e
c
i
f
i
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
 
t
h
a
t
 
t
h
e
 
g
u
i
d
e
 
i
s
 
t
o
 
p
a
s
s
 
t
h
r
o
u
g
h
 
o
r
 
p
o
i
n
t
 
i
s
 
t
o
 
b
e
 
l
o
c
a
t
e
d
 
a
t
.
 
A
 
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
 
o
n
 
t
h
e
 
r
e
l
e
v
a
n
t
 
f
i
e
l
d
 
t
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
 
t
h
e
 
v
a
l
u
e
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
n
d
 
w
h
e
r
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
/
a
v
a
i
l
a
b
l
e
,
 
c
l
i
c
k
 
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
9
1
0
/
D
o
t
s
_
A
D
1
8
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
p
x
r
J
9
u
G
l
P
r
2
c
p
x
e
X
v
Y
B
n
J
M
D
D
G
u
P
L
C
T
z
N
)
 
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
e
 
f
i
e
l
d
,
 
t
h
e
n
 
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
 
r
e
q
u
i
r
e
d
 
p
o
i
n
t
 
d
i
r
e
c
t
l
y
 
i
n
 
t
h
e
 
P
C
B
 
f
o
o
t
p
r
i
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
.
 
 
C
o
l
o
r
 
–
 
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
 
a
 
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
t
/
c
h
a
n
g
e
 
t
h
e
 
c
o
l
o
r
 
o
f
 
t
h
e
 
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
 
g
u
i
d
e
.
Add – click to add a new snap guide or snap point. Choose the corresponding command for the required guide type from the associated menu; an entry for the new guide/point will be added to the grid. The following guide types are available:
 
 
A
d
d
 
H
o
r
i
z
o
n
t
a
l
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
a
d
d
 
a
 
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
 
g
u
i
d
e
l
i
n
e
 
a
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
 
Y
-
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
 
l
o
c
a
t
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
 
 
A
d
d
 
V
e
r
t
i
c
a
l
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
a
d
d
 
a
 
v
e
r
t
i
c
a
l
 
g
u
i
d
e
l
i
n
e
 
a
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
 
X
-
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
 
l
o
c
a
t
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
 
 
A
d
d
 
+
4
5
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
a
d
d
 
a
 
4
5
 
d
e
g
r
e
e
 
(
 
y
=
x
 
)
 
g
u
i
d
e
l
i
n
e
 
t
h
a
t
 
p
a
s
s
e
s
 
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
 
d
e
s
i
r
e
d
 
X
,
Y
 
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
 
l
o
c
a
t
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
 
 
A
d
d
 
-
4
5
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
a
d
d
 
a
 
-
4
5
 
d
e
g
r
e
e
 
(
 
y
=
-
x
 
)
 
g
u
i
d
e
l
i
n
e
 
t
h
a
t
 
p
a
s
s
e
s
 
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
 
d
e
s
i
r
e
d
 
X
,
Y
 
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
 
l
o
c
a
t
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
 
 
A
d
d
 
S
n
a
p
 
P
o
i
n
t
 
–
 
u
s
e
 
t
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
 
t
o
 
a
d
d
 
a
 
p
o
i
n
t
 
s
n
a
p
 
g
u
i
d
e
.
 
T
h
i
s
 
i
s
 
a
 
h
o
t
s
p
o
t
 
t
h
a
t
 
y
o
u
 
m
a
n
u
a
l
l
y
 
m
a
r
k
 
w
i
t
h
i
n
 
t
h
e
 
c
o
n
f
i
n
e
s
 
o
f
 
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
 
s
n
a
p
 
g
r
i
d
.
 
D
u
r
i
n
g
 
a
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
 
p
r
o
c
e
s
s
 
s
u
c
h
 
a
s
 
p
l
a
c
i
n
g
 
o
r
 
m
o
v
i
n
g
 
a
n
 
o
b
j
e
c
t
,
 
t
h
a
t
 
o
b
j
e
c
t
s
'
 
h
o
t
s
p
o
t
 
w
i
l
l
 
'
s
n
a
p
'
 
t
o
 
a
 
p
o
i
n
t
 
s
n
a
p
 
g
u
i
d
e
 
w
h
e
n
 
i
t
 
p
a
s
s
e
s
 
i
n
t
o
 
c
l
o
s
e
 
p
r
o
x
i
m
i
t
y
 
w
i
t
h
 
i
t
.
Place – click to place a guide. Select the guide type from the drop-down:
 
 
P
l
a
c
e
 
H
o
r
i
z
o
n
t
a
l
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
p
l
a
c
e
 
a
 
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
 
g
u
i
d
e
l
i
n
e
 
a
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
 
Y
-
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
 
l
o
c
a
t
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
 
 
P
l
a
c
e
 
V
e
r
t
i
c
a
l
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
p
l
a
c
e
 
a
 
v
e
r
t
i
c
a
l
 
g
u
i
d
e
l
i
n
e
 
a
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
 
X
-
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
 
l
o
c
a
t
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
 
 
P
l
a
c
e
 
+
4
5
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
p
l
a
c
e
 
a
 
4
5
 
d
e
g
r
e
e
 
(
 
y
=
x
 
)
 
g
u
i
d
e
l
i
n
e
 
t
h
a
t
 
p
a
s
s
e
s
 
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
 
d
e
s
i
r
e
d
 
X
,
Y
 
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
 
l
o
c
a
t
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
 
 
P
l
a
c
e
 
-
4
5
 
G
u
i
d
e
 
–
 
u
s
e
 
t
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
 
t
o
 
p
l
a
c
e
 
a
 
-
4
5
 
d
e
g
r
e
e
 
(
 
y
=
-
x
 
)
 
g
u
i
d
e
l
i
n
e
 
t
h
a
t
 
p
a
s
s
e
s
 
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
 
d
e
s
i
r
e
d
 
X
,
Y
 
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
 
l
o
c
a
t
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
 
 
P
l
a
c
e
 
S
n
a
p
 
P
o
i
n
t
 
–
 
u
s
e
 
t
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
 
t
o
 
p
l
a
c
e
 
a
 
p
o
i
n
t
 
s
n
a
p
 
g
u
i
d
e
.
 
T
h
i
s
 
i
s
 
a
 
h
o
t
s
p
o
t
 
t
h
a
t
 
y
o
u
 
m
a
n
u
a
l
l
y
 
m
a
r
k
 
w
i
t
h
i
n
 
t
h
e
 
c
o
n
f
i
n
e
s
 
o
f
 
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
 
s
n
a
p
 
g
r
i
d
.
 
D
u
r
i
n
g
 
a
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
 
p
r
o
c
e
s
s
 
s
u
c
h
 
a
s
 
p
l
a
c
i
n
g
 
o
r
 
m
o
v
i
n
g
 
a
n
 
o
b
j
e
c
t
,
 
t
h
a
t
 
o
b
j
e
c
t
s
'
 
h
o
t
s
p
o
t
 
w
i
l
l
 
'
s
n
a
p
'
 
t
o
 
a
 
p
o
i
n
t
 
s
n
a
p
 
g
u
i
d
e
 
w
h
e
n
 
i
t
 
p
a
s
s
e
s
 
i
n
t
o
 
c
l
o
s
e
 
p
r
o
x
i
m
i
t
y
 
w
i
t
h
 
i
t
.
– click to delete the currently selected guide.
**Other**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_General_Other_AD23_0.webp?VersionId=ZBqucZjpZkh8blrbfVJ8Lbj9C2gy_mnp)
Units – use to select the default measurement units for the current PCB footprint document. Default units are used to display any distance-related information on screen or in reports. The default units are always used if a unit's suffix (mm or mil) is not entered when specifying any distance-related information.
Route Tool Path – use the drop-down to choose the mechanical layer (from all those currently enabled for use in the design) on which to define the route tool path for the board.
The following collapsible sections contain information about the options and controls available under the panel's **Footprint** tab:
The ability to define footprint properties using the **Footprint** tab of the *Properties* panel is available when the `PCB.FootprintParameters` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, footprint properties are defined using the *PCB Library Footprint* dialog ( ![](../../../reference-pics/Dlg_PCBLibraryFootprint_AD24_8.webp?VersionId=bfAYYt_4yTQI7mPfEZvr9AuDKw0L.gNV) ) accessed by selecting the **Tools » Footprint Properties** command from the main menus, or by selecting a footprint entry in the **Footprints** region of the *PCB Library* panel and clicking the **Edit** button, or by double-clicking a footprint entry in the **Footprints** region of the *PCB Library* panel.
**Properties**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_Footprint_Properties_AD23_1.webp?VersionId=tyDJqKmvLN8iAl7t0h9TAN.5WcZHeIGu)
**Name** – use this field to specify the footprint's name.
**Description** – use this field to add a meaningful description for the footprint.
Type – use this field to determine the type of footprint. Choose from the following types: The **Type** setting allows you to set the type for a footprint that is placed directly from the PCB footprint document onto the PCB design document. However, if the footprint has been placed on the schematic side and brought across to the PCB through the synchronization process, then the **Type** setting defined for that footprint – on the schematic side – will always take precedence.
 
 
S
t
a
n
d
a
r
d
 
–
 
s
t
a
n
d
a
r
d
 
e
l
e
c
t
r
i
c
a
l
 
f
o
o
t
p
r
i
n
t
 
l
o
a
d
e
d
 
o
n
t
o
 
t
h
e
 
b
o
a
r
d
;
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
,
 
a
l
w
a
y
s
 
i
n
 
t
h
e
 
B
O
M
.
 
 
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
 
–
 
n
o
n
-
e
l
e
c
t
r
i
c
a
l
 
f
o
o
t
p
r
i
n
t
,
 
e
.
g
.
,
 
h
e
a
t
 
s
i
n
k
 
o
r
 
m
o
u
n
t
i
n
g
 
b
r
a
c
k
e
t
.
 
S
y
n
c
h
r
o
n
i
z
e
d
 
i
f
 
i
t
 
e
x
i
s
t
s
 
o
n
 
b
o
t
h
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
d
o
c
u
m
e
n
t
s
 
a
n
d
 
a
l
w
a
y
s
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
 
G
r
a
p
h
i
c
a
l
 
–
 
n
o
n
-
e
l
e
c
t
r
i
c
a
l
 
f
o
o
t
p
r
i
n
t
 
u
s
e
d
 
f
o
r
 
a
 
c
o
m
p
a
n
y
 
l
o
g
o
,
 
t
i
t
l
e
 
b
l
o
c
k
,
 
e
t
c
;
 
n
e
v
e
r
 
s
y
n
c
h
r
o
n
i
z
e
d
 
a
n
d
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
 
N
e
t
 
T
i
e
 
(
I
n
 
B
O
M
)
 
–
 
f
o
r
 
s
h
o
r
t
i
n
g
 
t
w
o
 
(
o
r
 
m
o
r
e
)
 
n
e
t
s
 
t
o
g
e
t
h
e
r
 
i
n
 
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
.
 
T
y
p
i
c
a
l
l
y
 
u
s
e
d
 
i
f
 
a
 
j
u
m
p
e
r
 
t
y
p
e
 
f
o
o
t
p
r
i
n
t
 
n
e
e
d
s
 
t
o
 
b
e
 
f
i
t
t
e
d
 
a
n
d
 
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
 
s
h
o
r
t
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
 
l
o
c
a
t
i
o
n
;
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
a
n
d
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
 
N
e
t
 
T
i
e
 
–
 
a
s
 
a
b
o
v
e
 
b
u
t
 
d
e
s
i
g
n
e
d
 
s
o
 
y
o
u
 
c
o
u
l
d
 
n
o
t
 
t
e
l
l
 
a
 
f
o
o
t
p
r
i
n
t
 
e
x
i
s
t
e
d
 
a
t
 
t
h
e
 
l
o
c
a
t
i
o
n
 
w
h
e
r
e
 
t
h
e
 
s
h
o
r
t
i
n
g
 
i
s
 
t
o
 
o
c
c
u
r
;
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
b
u
t
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
W
h
e
n
 
p
l
a
c
i
n
g
 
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
 
o
f
 
t
h
i
s
 
t
y
p
e
,
 
u
s
e
 
t
h
e
 
V
e
r
i
f
y
 
S
h
o
r
t
i
n
g
 
C
o
p
p
e
r
 
o
p
t
i
o
n
 
i
n
 
t
h
e
 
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
e
r
 
d
i
a
l
o
g
 
(
w
h
e
n
 
p
e
r
f
o
r
m
i
n
g
 
a
 
D
R
C
 
i
n
 
t
h
e
 
P
C
B
)
 
t
o
 
v
e
r
i
f
y
 
t
h
e
 
s
h
o
r
t
 
(
i
.
e
.
 
t
h
a
t
 
n
o
 
u
n
c
o
n
n
e
c
t
e
d
 
c
o
p
p
e
r
 
e
x
i
s
t
s
 
i
n
 
t
h
e
 
f
o
o
t
p
r
i
n
t
)
.
 
 
S
t
a
n
d
a
r
d
 
(
N
o
 
B
O
M
)
 
–
 
s
t
a
n
d
a
r
d
 
e
l
e
c
t
r
i
c
a
l
 
f
o
o
t
p
r
i
n
t
 
l
o
a
d
e
d
 
o
n
t
o
 
b
o
a
r
d
;
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
,
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
 
J
u
m
p
e
r
 
–
 
u
s
e
d
 
t
o
 
r
e
p
r
e
s
e
n
t
 
a
 
w
i
r
e
 
l
i
n
k
,
 
t
y
p
i
c
a
l
l
y
 
u
s
e
d
 
o
n
 
a
 
s
i
n
g
l
e
-
s
i
d
e
d
 
b
o
a
r
d
.
 
O
n
 
t
h
e
 
s
c
h
e
m
a
t
i
c
,
 
J
u
m
p
e
r
-
t
y
p
e
 
f
o
o
t
p
r
i
n
t
s
 
d
o
 
n
o
t
 
n
e
e
d
 
t
o
 
b
e
 
w
i
r
e
d
 
i
n
.
 
T
h
e
y
 
a
r
e
 
o
n
l
y
 
i
n
c
l
u
d
e
d
 
t
o
 
e
n
s
u
r
e
 
t
h
a
t
 
t
h
e
 
J
u
m
p
e
r
s
 
g
e
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
O
n
 
t
h
e
 
P
C
B
,
 
s
e
t
 
t
h
e
 
j
u
m
p
e
r
 
p
a
d
s
 
t
o
 
s
h
a
r
e
 
t
h
e
 
s
a
m
e
 
n
o
n
-
z
e
r
o
 
J
u
m
p
e
r
I
D
 
v
a
l
u
e
;
 
t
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
 
r
e
c
o
g
n
i
z
e
s
 
t
h
i
s
 
s
t
a
t
e
,
 
a
d
d
s
 
a
 
s
y
m
b
o
l
i
c
 
l
i
n
k
 
b
e
t
w
e
e
n
 
t
h
e
 
j
u
m
p
e
r
 
p
a
d
s
 
t
o
 
r
e
p
r
e
s
e
n
t
 
t
h
e
 
w
i
r
e
 
l
i
n
k
,
 
a
n
d
 
f
a
c
t
o
r
s
 
t
h
e
 
l
i
n
k
 
i
n
t
o
 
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
 
c
h
e
c
k
s
.
 
R
e
f
e
r
 
t
o
 
t
h
e
 
W
o
r
k
i
n
g
 
w
i
t
h
 
J
u
m
p
e
r
 
C
o
m
p
o
n
e
n
t
s
 
p
a
g
e
 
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
.
**Height** – use this field to specify a height for the footprint. This value is used by the **Height** design rule (part of the *Placement* category of rules). Refer to the Adding Height to a PCB Footprint section to learn more.
**Area** – use this field to modify the area calculation of the component associated with the footprint.
The following options and controls are available only when defining a footprint from a Workspace:
Item Revision – the Item-Revision ID used for the footprint model being defined in the Workspace.
Source – provides the name of the Workspace in which the footprint model resides. Click to open the Explorer panel showing the footprint.
Revision Details – displays any defined description of the footprint revision.
**Revision State** – displays the current lifecycle state of the footprint revision.
**Parameters**
![](../../../reference-pics/Pnl_Properties_LibraryOptions_Footprint_Parameters_AD23_0.webp?VersionId=MV64zXhgUWHm2JQP_iyIbfzd4YQebOue)
Using this region of the panel, you can define the set of footprint parameters. Refer to the User-defined Footprint Parameters section to learn more.
When a design object is selected, the panel will present options specific to that object type. The following table lists the object types available for placement within the PCB footprint design space – click a link to access the properties page for that object.
| 3D Body | Arc |
|---|---|
| Arc Keepout | Fill |
| Fill Keepout | Pad |
| Region | Region Keepout |
| Text (String, Text Frame) | Track |
| Track Keepout | Via |
## Solder and Paste Mask Expansions
To check that solder and/or paste masks have been correctly defined in the PCB footprint editor, open the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) and enable the show option ( ![](../../../reference-pics/Enable_Icon_AD18.webp?VersionId=oeNSbxCrIqARhMGRwc.ydKNAJbr2iTA8) ) option for each mask layer.
The ring that appears around the edge of each pad in the color of the Top Solder Mask layer represents the edge of the solder mask shape protruding by the expansion amount from under the multi-layer pad because *multi-layer* is at the top of the layer drawing order; it is drawn on top. The **Layer Drawing Order** is set on the [PCB Editor - Display page](/documentation/altium-designer/preferences/pcb-editor#display) of the *Preferences* dialog).
The image below shows a PCB footprint with a purple (color of the Top Solder Mask layer) border that appears around the edge of each pad.
[![](../../../reference-pics/Pads_with_Solder_mask_AD23.webp?VersionId=0OUMfK807v5TKY6AHAP5_fbhCInOpjs4)](../../../reference-pics/Pads_with_Solder_mask_AD23.webp?VersionId=0OUMfK807v5TKY6AHAP5_fbhCInOpjs4)
To quickly walk through layers, use the Single Layer Mode ( **Shift+S** ) in combination with **Ctrl+Shift+Wheel roll** .
By default, the shape that is created on the mask layers is the pad shape, expanded or contracted by the amount specified by the [Solder Mask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#solder_mask_expansion) and [Paste Mask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#paste_mask_expansion) design rules set in the PCB on which the footprint is placed. In some cases, you might need to override the expansion design rules and specify a mask expansion as a pad attribute, select from a standard set of predefined mask shapes, or create your own custom shape. In these situations, you can configure paste/solder masks for a selected pad in its *Properties* panel - [learn more](/documentation/altium-designer/pcb/pads-vias#solder_and_paste_mask_expansions) . Alternatively, you can place suitable primitives (Regions, Tracks, etc.) on the required mask layer.
In a PCB library, all objects with rule-driven solder mask expansion will have the expansion value equal to 0 mil. This feature is available when the `PCB.SolderMaskZeroExpansion` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, the solder mask expansion value for such objects in a PCB library is 4 mils.
## Parameter Support
Parameters applied to objects in Altium Designer provide a powerful and flexible means of adding additional information to a PCB design. Applied as properties of the parent object, parameters can be applied at a range of levels, including projects, documents, templates, and individual objects within a design document.
See the
Parameter object
for more information.
Parameters that become available in the PCB space can be used to filter Queries, Design Rules, Scripts, and Variants, and can be applied in PCB component footprints for invoking custom strings in placed Footprints.
### Parameters via an Engineering Change Order
The PCB parameter capabilities are based on functionality included in the ECO mechanism and PCB document, which allow user-defined component parameters to be transferred to and retained in the PCB space. This is a one-way transfer and the passed parameters are read-only in the PCB domain.
The parameter transfer is done by creating an ECO from the schematic to PCB with the **Design » Update PCB Document** menu command.
[![](../../../reference-pics/PCBFootprint_ECO_AD19.webp?VersionId=PEIOiZwd4AhfDw5RS7y8tF_nsF0rXe.A)](../../../reference-pics/PCBFootprint_ECO_AD19.webp?VersionId=PEIOiZwd4AhfDw5RS7y8tF_nsF0rXe.A)
When the ECO is executed (by using the **Execute Changes** button), any new user-defined schematic component parameters will be transferred to the corresponding footprint reference in the PCB design.
The detection and migration of parameters to the PCB is determined by the project's options settings (
Project » Project Options
). In the
Project Options
dialog, set the difference detection and modification behavior in the
Differences Associated with Parameters
section of the
Comparator
tab and the
Modifications Associated with Parameters
section of the
ECO Generation
tab.
To view the transferred parameters in the PCB editor, double-click a component to open the *Properties* panel then choose the **Parameters** tab. The tab will list the current user parameters that have been assigned to the selected component footprint. Parameters for a selected component footprint also are available in the *Components* panel.
### Information Reference Links
The PCB domain automatically accepts the predefined `ComponentLink` parameters from the schematic. These are defined as parameter pairs (Description and link URL) that normally establish data reference links to specific files or internet locations – typically a manufacturer web site or datasheet URL.
See
Defining Clickable Links to Reference Information
in a schematic library and
Accessing Clickable Links to Reference Information
in a PCB document for information on Reference Link parameters.
In both the schematic and PCB design space, the links are accessed from the right-click context menu when hovering over a component (under the **References** sub-menu options). The specialized parameters are added in the *Properties* panel, and when transferred to the PCB space, they appear as a component footprint parameter.
[![](../../../reference-pics/ComponentLinks_AD19.webp?VersionId=ImQcxTYVEpgt3lgcT9qn2j.SDvha_HT8)](../../../reference-pics/ComponentLinks_AD19.webp?VersionId=ImQcxTYVEpgt3lgcT9qn2j.SDvha_HT8)
### Parameters in Source Footprints
Parameters passed to the PCB can be used for providing additional board production or functional information via component footprints. By adding special parameter strings to footprints at the source library level, the custom strings will be interpreted on the target mechanical layer or overlay.
A special string representing a user-defined parameter can be added to the source component footprint using the special strings button and drop-down ( ![](../../../reference-pics/Special_String_Dropdown.webp?VersionId=Atu8eY_27wd1CUg2dAkGTjZOwK3Y5gem) ) in the *Properties* panel.
[![](../../../reference-pics/Text_Properties_AD20.webp?VersionId=u14gga8YJj7hun2CLp0tlLOrQNOr3PdS)](../../../reference-pics/Text_Properties_AD20.webp?VersionId=u14gga8YJj7hun2CLp0tlLOrQNOr3PdS)
In the below library footprint, the special string `.Designator` has been placed on the Mechanical 2 layer.
[![](../../../reference-pics/SpecialStringAdded%20toFootprint_AD19.webp?VersionId=kshQETxQEqKfNryEJNhAKlAO.QUGQL6L)](../../../reference-pics/SpecialStringAdded%20toFootprint_AD19.webp?VersionId=kshQETxQEqKfNryEJNhAKlAO.QUGQL6L)
A special string representing a user parameter can be added to the component footprint.
When that custom parameter has also been applied to schematic components and the parameter data has been transferred to the PCB, the interpreted footprint strings will appear on both the board view and generated output files. In this case the special parameter string contains a custom component part identifier to aid assembly.
The application of the user parameters to component footprints as special strings can serve a range of other custom PCB requirements, including function labels for switches and connectors, where a 'function' parameter string might be placed on the Top Overlay in footprints for those component types.
To see the interpreted value of special strings on the board layout, enable
Special Strings
option under the
Additional Options
region of the
View Options
tab in the
View Configuration
panel. Special strings are always converted in generated output files.
In the schematic editor, if desired, enable the
Display Names of Special Strings that have No Value Defined
option on the
Schematic – Graphical Editing
page of the
Preferences
dialog.
### Parameter Queries
Parameter strings in the PCB domain are also accessible through the Altium Designer query language, and therefore, are available for object filtering functions, including the Find Similar Objects feature.
To perform a similar objects selection, right-click on a component then select **Find Similar Objects** from the context menu to open the *Find Similar Objects* dialog.
[![](../../../reference-pics/FSO_Bluetooth_AD20.webp?VersionId=plDHp3IUs.SUyZngPoytttoH3_JCxqZI)](../../../reference-pics/FSO_Bluetooth_AD20.webp?VersionId=plDHp3IUs.SUyZngPoytttoH3_JCxqZI)
The [Find Similar Objects dialog](/documentation/altium-designer/find-similar-objects-tools) includes a **Parameters** section where the filtering options can be selected as required.
[![](../../../reference-pics/FindingSimilarObjects_AD19.webp?VersionId=NvVjOrT4YhRr.CVoWwQc.9r0AChe2Th1)](../../../reference-pics/FindingSimilarObjects_AD19.webp?VersionId=NvVjOrT4YhRr.CVoWwQc.9r0AChe2Th1)
The *PCB Filter* panel can apply parameter-specific query words as filter criteria, and can be used for creating Design Rules based on PCB parameters.
[![](../../../reference-pics/PCBFilter_Query_AD19.webp?VersionId=nXwmE8davzedp.HsJG70Vh39HcR5lpCr)](../../../reference-pics/PCBFilter_Query_AD19.webp?VersionId=nXwmE8davzedp.HsJG70Vh39HcR5lpCr)
Several query words are available for working with PCB footprint parameters, including specific function words for converting string values to numbers (such as [StrToNumber](/documentation/altium-designer/pcb/query-functions/parameters#strtonumber) ). The string Value conversions are unit-aware (V, mA, mV, kOhm, etc.) and allow the query result to be determined by the numerical processing of a parameter value string.
The supported Unit Types that can be nominated in the queries are:
% – Percent
A – Current
C – Temperature
dB – Decibels
F – Capacitance
G – Conductance
H – Inductance
Hz – Frequency
Kg – Mass
m – Length
Ohm – Resistance
Q – Charge
s – Time
V – Voltage
W – Power
Z – Impedance
[![](../../../reference-pics/QueryHelper_PCBFootprints_AD19.webp?VersionId=6I98w.s031ZpVgGhL682Rz2aN5hVYCmV)](../../../reference-pics/QueryHelper_PCBFootprints_AD19.webp?VersionId=6I98w.s031ZpVgGhL682Rz2aN5hVYCmV)
Several Parameter query words are available for working with PCB component footprint parameters.
The example shown in the *Query Helper* dialog above processes the Voltage Rating parameter for each component (using the string-to-number conversion – `StrToNumber(Unit Value, Unit Type)` ) to determine if its value is greater than 50V. When applied in the *PCB Filter* panel, the example board layout exposes a single high-voltage component, `C1` `(` which has a Voltage Rating value of 3kV).
[![](../../../reference-pics/PCB-Filter_StrNumParameters1.webp?VersionId=.57Ee5mFppT3SbrVbSOWqHfM0nQ6q9eG)](../../../reference-pics/PCB-Filter_StrNumParameters1.webp?VersionId=.57Ee5mFppT3SbrVbSOWqHfM0nQ6q9eG)
Scientific E notation is also supported, so, for example, a query to filter capacitor values over 1nF would be similar to:
StrToNumber(ParameterValue('CapacitanceValue'), F) > 1e-9
Alternatively, the number conversion function could be used for both the returned ParameterValue
and
the comparison value:
StrToNumber(ParameterValue('CapacitanceValue'), F) > StrToNumber('1nF', F)
### Rules and Scripts
PCB parameter queries can also be applied to Altium Designer Scripts and Design Rules. The latter might perform layout validation checks, such as detecting footprint parameters in order to assess component placement or layer assignment. Note that the functions listed in the *Query Helper* dialog above are available to the Scripting language.
The below example shows the capacitor voltage rating query (see the filter query above) applied to a component placement rule, which, when run, checks for specific clearance values for components detected as high voltage ( `>50V` ) devices.
[![](../../../reference-pics/ComponentClearance_HV.webp?VersionId=jBUpkDJBPRnNYu6gekcoNZl_NRpxC1Zs)](../../../reference-pics/ComponentClearance_HV.webp?VersionId=jBUpkDJBPRnNYu6gekcoNZl_NRpxC1Zs)
Design rules defined by specific footprint parameters, as transferred from the schematic space, can be used for detecting custom layout conditions.
Similarly, custom PCB parameters can be used to check component layer compatibility, for example, where a component does not support wave soldering and therefore placement of the Bottom Layer. Here, an object matching query that processes a custom ‘WaveSoldering’ parameter ( `Yes/No` ) might be applied to the [Permitted Layers Rule](/documentation/altium-designer/pcb/design-rule-types/placement#permitted_layers) .
[![](../../../reference-pics/PermittedLayers_AD19.webp?VersionId=DhNT2u5.M84glTYhVqnjN9DkdPBf_Ecw)](../../../reference-pics/PermittedLayers_AD19.webp?VersionId=DhNT2u5.M84glTYhVqnjN9DkdPBf_Ecw)
The (batch) Rule will subsequently check the value of that component parameter and create a violation if a component is not compatible with placement on the Bottom Layer.
### Variants
Parameters transferred to the PCB that are included in variations of the design ( [Design Variants](https://www.altium.com/documentation/altium-designer/design-variants-ad) ) are processed with Variant selection.
In practice, a varied component parameter in the PCB space will be dynamically detected by a query string, or, for example, displayed on a board layer through a special string.
### User-defined Footprint Parameters
This feature is available when the `PCB.FootprintParameters` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
User-defined parameters for footprints are supported in Altium Designer. The **Parameters** region on the **Footprint** tab of the *Properties* panel in its **Library Options** mode can be used to view and edit footprint parameters when no object is selected in the PCB footprint editor design space.
[![](../../../reference-pics/Pnl_Properties_UseDefinedParameters_AD23_0.webp?VersionId=.KVDnHu58h5plPDl8j_dBuZuzZnHOQJd)](../../../reference-pics/Pnl_Properties_UseDefinedParameters_AD23_0.webp?VersionId=.KVDnHu58h5plPDl8j_dBuZuzZnHOQJd)
When the component is placed on the PCB, you can see these parameters in the *Properties* panel in the **Component** mode on the **Parameters** tab.
Footprint parameters of components placed on a PCB will be propagated to footprints in libraries generated by the Make PCB Library or Make Integrated Library command of the PCB editor's main menu.
Footprint parameters are supported by Altium Designer’s Comparison engine and for generated Pick and Place and ODB++ output.
Altium MCAD CoDesigner
supports the placement of native MCAD components in the MCAD according to the configured linking. In some cases, several footprints with different models are linked to one component (e.g., a LED that can be mounted on a PCB in two ways: vertically, with straight legs, or horizontally, with bent legs). Using the footprint parameters, you can now refer to the different MCAD models from those different footprints. Learn more about
Linking Native ECAD and MCAD Design Components
.
## Designator and Comment Strings
### Default Designator and Comment Strings
When a footprint is placed on a board, it is given a Designator and Comment based on information extracted from the schematic view of the design. Placeholders for the Designator and Comment strings do not need to be manually defined since they are added automatically when the footprint is placed on a board. The locations of these strings are determined by the Designator and Comment string **Autoposition** option in the *Properties* panel in **Parameter** mode when the designator or comment string is selected in the design space. The default position and size of Designator and Comment strings are configured in the respective Primitive on the [PCB Editor - Defaults page](/documentation/altium-designer/preferences/pcb-editor#defaults_pcb) of the *Preferences* dialog.
[![](../../../reference-pics/Parameter_Autoposition_AD20.webp?VersionId=9n9C05dcXukpC7PAkoCAFUNYTTeEyegm)](../../../reference-pics/Parameter_Autoposition_AD20.webp?VersionId=9n9C05dcXukpC7PAkoCAFUNYTTeEyegm)
### Additional Designator and Comment Strings
There may be situations when you want additional copies of the designator or comment strings. As an example, your assembly house wants a detailed assembly drawing with the designator shown within each component outline, while your company requires the designator to be located just above the component on the component overlay on the final PCB. This requirement for an additional designator can be achieved by including the `.Designator` special string in the footprint. A `.Comment` special string also is available for stipulating the location of the comment string on alternate layers or locations.
To cater to the assembly house's requirements, the `.Designator` string would be placed on a mechanical layer in the PCB Footprint editor and printouts that included this layer could then be generated as part of the design assembly instructions.
## Handling Special Layer-specific Requirements
There are a number of special requirements a PCB component can have, such as needing a glue dot or a peel-able solder mask definition. Many of these special requirements will be tied to the side of the board on which the component is mounted and must flip to the other side of the board when the component is flipped.
Rather than including a large number of special-purpose layers that may rarely be used, Altium Designer's PCB editor supports this requirement through a feature called layer pairs. A layer pair is two mechanical layers that have been defined as a pair. Whenever a component is flipped from one side of the board to the other, any objects on a paired mechanical layer are flipped to the other mechanical layer in that pair. Using this approach, you select a suitable mechanical layer to include the glue dot (or other special requirements) and define its shape using the available objects. When you place that footprint onto a board, you must set up the layer pairing. This instructs the software on which layer it must transfer objects to when this component is flipped to the other side of the board. You cannot define layer pairs in the PCB footprint editor; this is done in the PCB editor.
Layer Pairing needs to be defined
before
the component gets flipped. If the pairing is defined after the component has moved to the bottom side, the mechanical contents will flip but stay on their original layer. If you forget to create layer pairs before flipping, you can update from the library to refresh the instance of the component placed on the board.
The Names of Mechanical Layers can be edited directly from the *View Configurations* panel by right-clicking then selecting **Edit Layer** .
A common approach to managing mechanical layer usage is to assign a dedicated layer number for each required mechanical layer function. This approach requires all designers to adhere to the same layer assignment and numbering scheme. It can also create difficulties when components are obtained from other sources that do not follow the same assignment and numbering scheme. If a different scheme has been used, the design objects must be moved from their current mechanical layer to the mechanical layer assigned for that function.
This issue is resolved with the introduction of the **Layer Type** property. When a component is placed from a library into the PCB editor, or copied from one library to another, or created by the *IPC Footprint Wizard* , existing Layer Type assignments are automatically matched, regardless of the mechanical layer number(s) assigned to those Layer Types. The objects are relocated on the correct layer(s) according to their Layer Type. If the software is unable to match by Layer Type, it will fall back to matching by Layer Number.
For both individual mechanical layers and Component Layer Pairs, you can select a Layer Type from a pre-defined list of types. You may access the dialogs shown below by right-clicking on an individual layer, then selecting the **Edit Layer** or **Add Component Layer** command from the menu.
For detailed information about component-related mechanical layer types, refer to the
Working with Mechanical Layers
page.
## Adding Height to a PCB Footprint
At the simplest level of 3D representation, height information can be added to a PCB footprint. To do this, open the *Properties* panel in its **Library Options** mode (active when no object is selected in the design space) and enter the recommended height for the component in the **Height** field on the **Footprint** tab of the panel.
[![](../../../reference-pics/Pnl_Properties_LibraryOptions_Footprint_Height_AD23_6.webp?VersionId=p59WlOxiAf1cgbbm2ANXT7C6jH5Hsq9p)](../../../reference-pics/Pnl_Properties_LibraryOptions_Footprint_Height_AD23_6.webp?VersionId=p59WlOxiAf1cgbbm2ANXT7C6jH5Hsq9p)
Height design rules can be defined during board design (click **Design » Rules** in the PCB Editor), typically testing for maximum component height in a class of components or within a room definition.
A better option for defining height information would be to attach [3D Bodies](/documentation/altium-designer/pcb/3d-bodies) to the PCB footprint.
## Managing Components With Routing Primitives
When a design is transferred, the footprint specified in each component is extracted from the available libraries and placed on the board. Then each pad in the footprint has its net property set to the name of the net connected to that component pin in the schematic. All objects touching a pad connect to the same net as the pad.
The PCB editor includes a comprehensive net management tool. To launch it select **Design » Netlist » Configure Physical Nets** from the main menus to open the [Configure Physical Nets dialog](/documentation/altium-designer/pcb/placement-editing-techniques#configure_physical_nets) . Click the **Menu** button for a menu of options. Click the **New Net Name** header drop-down to select the net to assign to the unassigned primitives.
[![](../../../reference-pics/NewNetName.webp?VersionId=wJFLOvo7KTL2b5aIhh.6W0ENG82dmNEp)](../../../reference-pics/NewNetName.webp?VersionId=wJFLOvo7KTL2b5aIhh.6W0ENG82dmNEp)
### Footprints With Multiple Pads Connected to the Same Pin
The footprint shown below, a SOT223 transistor, has multiple pads that are connected to the same logical schematic component pin - Pin 2. To make this connection, two pads have been added with the same designator - '2'. When the **Design » Update PCB** command is used in the Schematic Editor to transfer design information to the PCB, the resulting synchronization will show the connection lines going to both pads in the PCB editor, i.e. they are on the same net. Both of these can be routed.
![SOT223 footprint showing two pads with a designator of 2.](../../../reference-pics/FootprintMultiplePadsonePin.webp?VersionId=eUDI.iy_Gr.SW.Ak6XbUBxeatUcbR.ag)
SOT223 footprint showing two pads with a designator of 2.
## Silkscreen Preparation
To assist in resolving common Design for Manufacture (DFM) issues faced by having silkscreen overlapping exposed copper and holes, the PCB footprint editor includes a dedicated feature for preparing the silkscreen for your footprints. These issues can be effectively addressed by:
automated clipping of silkscreen lines and arcs;
automated clipping or movement of fills and regions;
automated movement of silkscreen text strings.
The silkscreen preparation tool can also be accessed when designing a PCB –
learn more
.
To access the silkscreen preparation tool in the PCB footprint editor, use the **Tools » Silkscreen Preparation** command from the main menus. The *Silkscreen Preparation* dialog will open.
[![](../../../reference-pics/SilkscreenPreparation_Footprint_DialogAccess_AD23_6.webp?VersionId=IHTfB_iW9tZPEt3FUzpzY58lllMl4PRK)](../../../reference-pics/SilkscreenPreparation_Footprint_DialogAccess_AD23_6.webp?VersionId=IHTfB_iW9tZPEt3FUzpzY58lllMl4PRK)
Use the dialog to configure the settings of the silkscreen object clipping/movement. The available options are:
Clip to Exposed Copper – enable to automatically clip objects to exposed copper.
Clip to Solder Mask Openings – enable to automatically clip objects to solder mask openings.
Silkscreen Clearance – define the minimum acceptable value between silkscreen objects and exposed copper / solder mask openings and holes.
Min Remaining Length – if the line/arc length is less than the defined value after clipping, the objects will be removed from the footprint. Note that this length is the vertex-to-vertex length, not the edge-to-edge length – show image .
Move Text – enable to move silkscreen text strings away from exposed copper / solder mask openings and holes if the distance between them is less than the Silkscreen Clearance . The movement is limited by the Max Distance value.
Fill & Region – select an action to be performed for fills and regions when the distance between them and exposed copper / solder mask openings and holes is less than the Silkscreen Clearance :
 
 
N
o
n
e
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
r
e
m
a
i
n
 
u
n
t
o
u
c
h
e
d
.
 
 
C
l
i
p
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
w
i
l
l
 
b
e
 
c
l
i
p
p
e
d
 
t
o
 
m
a
i
n
t
a
i
n
 
t
h
e
 
S
i
l
k
s
c
r
e
e
n
 
C
l
e
a
r
a
n
c
e
 
.
 
F
i
l
l
s
 
a
r
e
 
c
o
n
v
e
r
t
e
d
 
t
o
 
r
e
g
i
o
n
s
 
i
f
 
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
.
 
 
M
o
v
e
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
w
i
l
l
 
b
e
 
m
o
v
e
d
 
a
w
a
y
 
f
r
o
m
 
e
x
p
o
s
e
d
 
c
o
p
p
e
r
 
/
 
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
s
 
a
n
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
 
m
o
v
e
m
e
n
t
 
i
s
 
l
i
m
i
t
e
d
 
b
y
 
t
h
e
 
M
a
x
 
D
i
s
t
a
n
c
e
 
v
a
l
u
e
.
Max Distance – define a maximum distance to which text strings, component designators, fills and regions can be moved to maintain the Silkscreen Clearance .
Click **OK** to perform clipping and/or movement of silkscreen objects according to the settings in the dialog.
If an action cannot be performed for an object (e.g., a text string cannot be moved due to the limitation of **Max Distance** ), a message for this object will appear in the *Messages* panel.
An example of the silkscreen preparation tool performance is shown below.
❯
❮
![](../../../reference-pics/SilkscreenPrep_PCBFootprint_Example1_AD23_6.webp?VersionId=GWyWCsV1PyayBCl90Gukh.1m8Ypk74E9)
![](../../../reference-pics/SilkscreenPreparation_PCBFootprint_Example2_AD22_11.webp?VersionId=Nn8TDdXRsejXejfxkZU54tDL6E9AN0Xa)
Javascript
## Creating a Footprint Using the IPC Compliant Footprint Wizard
The *IPC Compliant Footprint Wizard* generates a PCB footprint that is truly compliant with Revision B of the IPC standard 7351 - *Generic Requirements for Surface Mount Design and Land Pattern Standard* . Rather than working directly from footprint dimensions (as the Footprint Wizard does), the *IPC Compliant Footprint Wizard* uses dimensional information from the component itself, and then calculates suitable pad and other footprint properties in accordance with the algorithms released by the IPC.
Instead of requiring you to enter the properties of the pads and tracks that are used to define the footprint, the *Wizard* takes the actual component dimensions as its inputs. Based on the formulas developed for the IPC-7351 standard, the *Wizard* then generates the footprint using standard Altium Designer objects, such as pads and tracks.
This dialog is compliant with Revision B of the IPC standard 7351 - Generic Requirements for Surface Mount Design and Land Pattern Standard. IPC-7351B was released in 2010 and supersedes IPC-7351A (which was released in 2007).
To access the *IPC Compliant Footprint Wizard* in Altium Designer, the **IPC Footprint Generator** software extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually. For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
[![](../../../reference-pics/Dlg_IPCCompliantFootprintWizard_AD24.webp?VersionId=jVrM8OxUmX_m_UvfUmmCvHlKzcJbmTGN)](../../../reference-pics/Dlg_IPCCompliantFootprintWizard_AD24.webp?VersionId=jVrM8OxUmX_m_UvfUmmCvHlKzcJbmTGN)
To run the *IPC Compliant Footprint Wizard* , select **Tools » IPC Compliant Footprint Wizard** from the main menus in a PCB Library document.
On the **Select Component Type** page, choose the family of components for which you want to create a footprint on the **Select Component Type** page. The preview region on the right-hand side of the Wizard dynamically changes to show the currently selected component and also states the type of packages that are allowed to be generated. The following table lists the component types and packages that are supported in the Wizard.
| Name | Description | Included Packages |
|---|---|---|
| BGA | Ball Grid Array | BGA, CGA |
| BQFP | Bumpered Quad Flat Pack | BQFP |
| CAPAE | Electrolytic Aluminum Capacitor | CAPAE |
| CFP | Ceramic Dual Flat Pack - Trimmed and formed Gullwing Leads | CFP |
| Chip Array | Chip Array | Chip Array |
| DFN | Dual Flat No-lead | DFN |
| CHIP | Chip Components, 2-Pins | Capacitor, Inductor, Resistor |
| CQFP | Ceramic Quad Flat Pack - Trimmed and formed Gullwing Leads | CQFP |
| DPAK | Transistor Outline | DPAK |
| LCC | Leadless Chip Carrier | LCC |
| LGA | Land Grid Array | LGA |
| MELF | MELF Components, 2-Pins | Diode, Resistor |
| MOLDED | Molded Components, 2-Pins | Capacitor, Inductor, Diode |
| PLCC | Plastic Leaded Chip Carrier, Square - J Leads | PLCC |
| PQFN | Pullback Quad Flat No-Lead | PQFN |
| PQFP | Plastic Quad Flat Pack | PQFP, PQFP Exposed Pad |
| PSON | Pullback Small Outline No-Lead | PSON |
| QFN | Quad Flat No-Lead | QFN, LLP |
| QFN-2ROW | Quad Flat No-Lead, 2 Rows, Square | Double Row QFN |
| SODFL | Small Outline Diode, Flat Lead | SODFL |
| SOIC | Small Outline Integrated Package, 1.27mm Pitch - Gullwing Leads | SOIC, SOIC Exposed Pad |
| SOJ | Small Outline Package - J Leads | SOJ |
| SON | Small Outline Non-Lead | SON, SON Exposed Pad |
| SOP, TSOP | Small Outline Package - Gullwing Leads | SOP, TSOP, TSSOP |
| SOT143/343 | Small Outline Transistor | SOT143, SOT343 |
| SOT223 | Small Outline Transistor | SOT223 |
| SOT23 | Small Outline Transistor | 3-Leads, 5-Leads, 6-Leads |
| SOT89 | Small Outline Transistor | SOT89 |
| SOTFL | Small Outline Transistor, Flat Lead | 3-Leads, 5-Leads, 6-Leads |
| WIRE WOUND | Precision Wire Wound Inductor, 2-Pins | Inductor |
The subsequent pages of the Wizard change depending on the component type selected. Follow the Wizard's intuitive pages to set up the particular component footprint as required. Some notes on working with the *IPC Compliant Footprint Wizard* :
All dimensions are entered into the Wizard in metric (mm) units.
Overall packaging dimensions, pin information, heel spacing, solder fillets, and tolerances can be entered and immediately viewed. Modifying the IPC Tolerances may result in PCB footprints that are not IPC compliant.
Mechanical dimensions, such as Courtyard, Assembly, and Component (3D) Body Information, can be entered.
The *Wizard* is re-entrant and allows reviewing and making adjustments easy.
Previews of the footprint are shown at every stage. For each component type, the **Preview** region dynamically updates to show new location, size, etc., for several settings. In the **Preview** region, you can click ![](../../../reference-pics/2D_181.webp?VersionId=XHJfDM58QIU022JniNyNH.6q52x7qpXG) or ![](../../../reference-pics/3D_181.webp?VersionId=095mjP4NKzCCfYP6JGrzj9smcZkNyhug) to toggle between 2D and 3D preview images.
If desired, you can see a preview of the 3D STEP model before generating the model. Click **Generate STEP Model Preview** on any page in the *Wizard* after selecting the component type to see a preview of the 3D STEP model in the **Preview** region.
Paste masks are split into small fills for packages with a large thermal pad (sized 2.1mm x 1.6 mm or larger).
For packages involving gullwing leads, pads are trimmed to prevent them from otherwise extending under the package's body.
For small packages having a large central thermal pad, the peripheral pads are trimmed to ensure the required clearance between the pads in accordance with the IPC Standard.
When pad trimming is applied, a warning is displayed within the dialog.
The name and description for the footprint are automatically suggested based on the information you input in the *Wizard* but can be changed to suit organizational requirements.
In accordance with the IPC standard, the Wizard supports three footprint variants ( `_L` , `_N` , `_M` ), each tailored to suit a different board density.
The **Finish** button can be pressed at any stage to generate the currently previewed footprint. If you click **Finish** before completing the entire *Wizard* , the footprint will be created using the system defaults for the component type you selected.
When working with a file-based PCB footprint library, use the [IPC Compliant Footprints Batch Generator](/documentation/altium-designer/components-libraries/file-based-libraries/pcb#creating_footprint_using_ipc_footprint_batch_generator) to quickly generate multiple footprints, at multiple density levels.
When the Wizard is accessed from a file-based PCB footprint library, the **Footprint Destination** page is available, where you can select the location for the newly-created footprint to be stored – [show image](../../../reference-pics/Footprint_Destination_AD181.webp) :
Select Existing PcbLib File if you want the footprint stored in an existing PCB Library file. You can enter the file directly in the textbox or use the to open a dialog to search for the desired file.
Select New PcbLib File if you want to store the footprint in a new PCB Library file. Enter the name of the new PCB Library file in the textbox. The system will append the new library file name with the extension .PcbLib .
Select Current PcbLib File to store the footprint in the displayed PCB Library file.
Enable Produce 3D/STEP model to generate a 3D STEP model.
If you have a valid 'MCAD Co-Designer - SOLIDWORKS(R)' license, you can choose to save the model as file type Parasolid . Click the drop-down to the right of Format then select Parasolid . The file shown in the External File text box is now a *.x_t file. This is the name and location of the file that will be saved.
Select either Embedded (default) or External File . Select External File to save your 3D STEP model as an external file. The default file type is STEP and the file name appears in the External File text box with *.step as the file extension. If desired, click to browse and select the folder in which to save your generated 3D STEP model.
## Creating a Footprint Using the Footprint Wizard
The PCB footprint editor includes a *Footprint Wizard* . This *Wizard* allows you to select from various package types and fill in appropriate information and it will then build the component footprint for you. Note that in the *Footprint Wizard* , you enter the sizes required for the pads and component overlay.
[![](../../../reference-pics/Dlg_FootprintWizard_AD24.webp?VersionId=L9.nv91dyMUpyot43amGaabHsRy4mn3i)](../../../reference-pics/Dlg_FootprintWizard_AD24.webp?VersionId=L9.nv91dyMUpyot43amGaabHsRy4mn3i)
To launch the *Footprint Wizard* , select **Tools » Footprint Wizard** from the main menus or right-click in the design space and choose the **Tools** **»** **Footprint Wizard** command from the context menu.
Use the **Component patterns** page to specify the pattern of the component you want to create. Select the desired pattern from the list then use the drop-down to select the unit for the component ( **Imperial (mil)** or **Metric (mm)** ). Available patterns are:
Ball Grid Arrays (BGA)
Capacitors
Diodes
Dual In-line Packages (DIP)
Edge Connectors
Leadless Chip Carriers (LCC)
Pin Grid Arrays (PGA)
Quad Packs (QUAD)
Resistors
Small Outline Packages (SOP)
Staggered Ball Grid Arrays (SBGA)
Staggered Pin Grid Arrays (SPGA)
The subsequent pages of the Wizard change depending on the component pattern selected. Follow the Wizard's intuitive pages to set up the particular component footprint as required.
When setting up the pad naming style for a footprint of the
Edge Connectors
,
Leadless Chip Carriers (LCC)
or
Quad Packs (QUAD)
pattern, click the green arrow to change the naming order/direction –
show image
.
## Generating a Component Report
To generate a report for the active PCB footprint, choose the **Reports » Component** command from the main menus. After launching the command, the report will be generated ( `<PCBLibraryDocumentName>.CMP` ) in the same folder as the source PCB library document and will automatically be opened as the active document in the main design window. The report lists information including footprint dimensions and a breakdown of the primitive objects that constitute the footprint and the layers on which they reside.
The report will be added to the *Projects* panel as a free document under the `Documentation\Text Documents` sub-folder.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.