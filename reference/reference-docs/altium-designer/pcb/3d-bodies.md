# Working with 3D Bodies

_Source: https://www.altium.com/documentation/altium-designer/pcb/3d-bodies_

![A PCB component footprint completed with a 3D Body.](../../../reference-pics/3DBody_Generic.webp)
A PCB component footprint completed with a 3D Body.
A 3D body is a primitive design object that is used as a container into which a standard-format generic 3D model can be imported to represent the three-dimensional shape of the physical component that is mounted on the assembled PCB. The actual 3D shape is displayed when the editor is switched to 3D display mode (click **View » 3D Layout Mode** or press the **3** shortcut).
3D models are available from many component manufacturers and community websites. The following file formats are supported:
**STEP** – `*.Stp` and `*.Step`
**SOLIDWORKS parts** – `*.SldPrt` For information on SOLIDWORKS versions from which exported `*.SldPrt` files are supported by import to Altium Designer, refer to the [Mechanical Data Import-Export Support](/documentation/altium-designer/design-tools-interfacing/mechanical-data-import-export#solidworks_part_files_import_support) page.
**Parasolid Models** – `*.x_t` and `*.x_b`
Placing 3D Body objects to define the components' shape allows you to get a real sense of the arrangement of the components on the assembled board. As well as being able to see what the finished board will look like, real-time 3D clearance checking can be performed, allowing component-to-component and component-to-housing collisions to be detected during the design stage.
A 3D Body is normally placed in the PCB footprint editor as part of the PCB footprint. The footprint defines the connection points and the area-of-board that the component occupies and is the minimum required for board design. The 3D Body is optional; it can be added to the footprint to define the envelope of the component that mounts on that footprint.
3D model support is not limited to components. It also can be used to import other mechanical detail such as a bracket or the finished enclosure. Import the enclosure directly into the PCB editor.
While placing generic 3D models is a recommended way of using 3D Body objects as this provides an accurate and detailed component representation on the PCB and gives more accurate 3D collision testing in the PCB editor, a 3D Body object can also be used for placing extruded polygon, cylindrical and spherical 3D Body shapes either in the PCB editor or into a PCB library component footprint. For information about working with these objects, see the
Working with Extruded, Spherical & Cylindrical 3D Bodies in Altium Designer
page.
## 3D Body Object Placement
A generic model, such as a STEP-format component model, is placed by linking or embedding it in a 3D Body object.
To place a generic model embedded inside the PCB footprint or PCB document:
1. Choose the Place » 3D Body command from the main menus or use the 3D Body command ( ![](../../../reference-pics/Pcb_Obj-3dBodyBtn.webp) ) on the Active Bar .
2. In the standard Windows Open dialog that appears after launching the 3D Body placement command, select the required file type from the drop-down then browse and locate the required model file, and click Open . The cursor will change to a crosshair, with the selected 3D model floating on it.
3. Press Tab to pause placement and display the Properties panel in 3D Body mode. The pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) will appear in the design space, indicating that you can access the fields of the Properties panel. The Generic 3D Model Type will be selected in the panel, along with Embed Model as the 3D Body source (means that the 3D model file is to be embedded inside the PCB library or PCB file).
4. The default model color can be overridden if required. In the Display section of the panel, enable the Override Color checkbox then set the Color and the Opacity as required.
5. Once editing in the panel is complete, click the pause button overlay to return to the design space.
6. The model will be floating on the cursor; position it then click to place.
7. The default behavior of the software is to remain in placement mode. Position further models if needed or right-click to exit model placement mode.
8. It is quite likely that the generic model will need to be re-oriented; refer to the Orienting and Positioning the 3D Model section of the Additional Tools for Working with 3D Bodies page to learn more.
To place a generic model that uses a source other than **Embed Model** ( **Server** or **Link to Model** ):
1. Select the Place » Extruded 3D Body command from the main menus or the icon on the Active Bar . The cursor will change to a crosshair and you will be in the default placement mode, placing an Extruded 3D Body object.
2. Press Tab to pause placement and display the Properties panel in 3D Body mode. The pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) will appear in the design space, indicating that you can access the fields of the Properties panel.
3. In the 3D Model Type region of the Properties panel, click the Generic button.
4. In the Source section of the Properties panel, click to set the source to:
  Server – the 3D model is to be retrieved from a Workspace. Then click the Choose button to open the Choose Item dialog in which you can access content in a connected Workspace . Refer to the Referencing a Workspace-based 3D Model section below to learn more.
  Link to Model – the 3D model file is linked to the PCB, this option is not available in the PCB library editor. Then click the Choose button to open the Choose Model dialog in which you can select the required model. If the required model location is not listed in the Choose Model dialog, refer to the Working with a Linked Model section below to learn more.
5. You will return to the Properties panel, with the chosen model information displayed.
![Accurate and detailed component models are available.](../../../reference-pics/GenericModel_Example.webp)
Accurate and detailed component models are available.
A 3D model is imported into a 3D Body object. If you click to select an MCAD model in the PCB library editor, the Properties panel will show the properties of the 3D Body object containing that MCAD model.
Prior to the placement of a 3D Body, you can allocate a component layer pair of the 3D Body type that will contain 3D bodies. Refer to the Working with Mechanical Layers page to learn more about mechanical layers and component layer pairs.
Various options are available for checking clearance between components, including a mode that allows one 3D model to fit within another. Refer to the Component Clearance design rule to learn more.
3D mechanical models can sometimes be sourced from the component manufacturer.
There are excellent community portal websites, such as 3D Content Central and GrabCAD , where designers share models.
There is also a growing number of commercial 3D sites, including PCB 3D .
If you cannot see the 3D bodies in the PCB or PCB footprint editor, press
L
to open the
View Configuration panel
and ensure the
Show 3D Bodies
option is set to
On
in the
General Settings
region on the
View Options
tab (shortcut:
Shift+Z
).
### Working with a Linked Model
Typically this feature is used to link to a large MCAD model, such as the product case, that you want to place in the PCB editor to check the loaded board for fit. The advantage of linking the model is that if the software detects that an external linked model file has been updated, it will warn on file-open, allowing the linked model to be refreshed.
Linked models must be stored in a location that is defined on the [PCB Editor – Models page](/documentation/altium-designer/preferences/pcb-editor#models) of the *Preferences* dialog. If the required location is not listed in the *Choose Model* dialog, click the **Add Directories** button to open the *Preferences* dialog.
To add a new location in the **PCB Editor – Models** *Preferences* page:
1. Either type in the full path or click the button to the right of the Model Search Path field ( ![](../../../reference-pics/3dModel_ModelSearchPath.webp) ) to open the Windows Browse for Folder dialog.
2. After locating the required folder and clicking OK in the dialog, you will return to the Preferences dialog. Click the Add button to include this location in the list of available model search paths.
3. Note that only the specified folder is searched for model files; sub-folders are not searched.
4. Once the required location has been specified, click OK to close the Preferences dialog and return to the Choose Model dialog.
### Referencing a Workspace-based 3D Model
To reference a 3D model that is stored in a [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) :
1. Select Server in the Source region of the 3D Body mode of the Properties panel.
2. Click the Choose button to the right of the Item Revision field.
3. The Choose Item dialog will open; use this dialog to browse to and select the revision of the required Workspace 3D Model.
4. After clicking OK , a link will be created between the 3D Body and the target revision of the Workspace 3D Model. Evidence of this link can be seen back in the Properties panel. Note that the Identifier field for the 3D body will be filled with the Item-Revision ID of the linked Workspace 3D Model.
[![Linking a 3D Body object to a revision of a Workspace 3D Model](../../../reference-pics/DwaCWS_3DModels_ChooseBodyItemEx_AD21_9.webp)](../../../reference-pics/DwaCWS_3DModels_ChooseBodyItemEx_AD21_9.webp)
Linking a 3D Body object to a revision of a Workspace 3D Model
The Workspace 3D Model being used can be changed at any time. Click Choose and select a revision of a different 3D model.
The status of the linked 3D model is reflected in the 3D Body mode of the Properties panel. If a newer revision of the linked Workspace 3D Model is available, click the Update button to use that latest revision.
When directly editing the source 2D footprint model stored within a revision of a Workspace Footprint – within a temporary PCB footprint editor – you can define a 3D Body object for it, with that body referencing (linked to) a revision of a Workspace 3D Model. Upon saving of that Workspace Footprint:
 
 
T
h
e
 
W
o
r
k
s
p
a
c
e
 
3
D
 
M
o
d
e
l
 
l
i
n
k
 
i
s
 
d
e
t
e
c
t
e
d
 
a
n
d
 
t
h
e
 
r
e
v
i
s
i
o
n
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
e
 
3
D
 
M
o
d
e
l
 
w
i
l
l
 
a
p
p
e
a
r
 
l
i
s
t
e
d
 
a
s
 
a
 
c
h
i
l
d
 
I
t
e
m
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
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
 
i
n
 
i
t
s
 
*
*
C
h
i
l
d
r
e
n
*
*
 
a
s
p
e
c
t
 
v
i
e
w
 
i
n
 
t
h
e
 
*
E
x
p
l
o
r
e
r
*
 
p
a
n
e
l
.
 
(
 
[
s
h
o
w
 
i
m
a
g
e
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
0
6
3
5
/
3
D
M
o
d
e
l
s
_
F
o
o
t
p
r
i
n
t
M
o
d
e
l
C
h
i
l
d
I
t
e
m
_
A
D
2
1
_
9
.
w
e
b
p
)
 
)
 
 
T
h
e
 
r
e
v
i
s
i
o
n
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
e
 
3
D
 
M
o
d
e
l
 
i
s
 
d
e
t
e
c
t
e
d
 
a
s
 
'
b
e
i
n
g
 
u
s
e
d
'
 
a
n
d
 
w
i
l
l
 
t
h
e
r
e
f
o
r
e
 
l
i
s
t
 
t
h
e
 
p
a
r
e
n
t
 
W
o
r
k
s
p
a
c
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
 
i
n
 
i
t
s
 
*
*
W
h
e
r
e
-
u
s
e
d
*
*
 
a
s
p
e
c
t
 
v
i
e
w
 
i
n
 
t
h
e
 
*
E
x
p
l
o
r
e
r
*
 
p
a
n
e
l
.
 
(
 
[
s
h
o
w
 
i
m
a
g
e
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
0
6
3
5
/
3
D
M
o
d
e
l
s
_
3
D
M
o
d
e
l
W
h
e
r
e
U
s
e
d
_
A
D
2
1
_
9
.
w
e
b
p
)
 
)
Refer to the [Additional Tools for Working with 3D Bodies](/documentation/altium-designer/pcb/3d-bodies/additional-tools#uploading_3d_models_to_connected_workspace) page to learn about uploading 3D models to a connected Workspace.
## Graphical Editing
The graphical method of editing allows you to select a placed 3D body object directly in the design space and change its location graphically.
Click on the 3D body then drag to reposition it. While dragging, the 3D body can be rotated or mirrored:
Press the Spacebar to rotate the 3D body counterclockwise or Shift+Spacebar for clockwise rotation. The Rotation Step size is defined on the PCB Editor – General page of the Preferences dialog.
Press the X or Y keys to mirror the 3D body along the X-axis or Y-axis.
## Non-Graphical Editing
This method of editing uses the associated *Properties* panel mode to modify the properties of a 3D Body object.
**3D Body Properties**
[![The 3D Body mode of the Properties panel.](../../../reference-pics/3DBody_Properties_AD22_1.webp)](../../../reference-pics/3DBody_Properties_AD22_1.webp)
The **3D Body** mode of the *Properties* panel.
## Location
The
![](../../../reference-pics/Lock_Icon_AD18.webp)
(locked) icon to the right of this region must be displayed as
![](../../../reference-pics/Unlock_Icon_AD18.webp)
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
 
3
D
 
B
o
d
y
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
 
3
D
 
B
o
d
y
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
 
3
D
 
B
o
d
y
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
 
3
D
 
B
o
d
y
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
## Properties
Component – this field is shown in the PCB editor only when the selected 3D Body is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable Component link to open the Component mode of the Properties panel for the parent component.
Identifier - enter a human-readable name used to identify the 3D Body object. Identifiers are useful for selecting a 3D body in the PCB panel.
Board Side - use the drop-down to select from which side of the board the 3D Body will project. This setting is automatically changed if the 3D Body object is flipped to the other side of the board as part of a component flip.
Layer - use the drop-down to select on which layer the 3D Body exists. Only layers that are currently enabled are available. If the chosen layer is paired, then when the body is flipped to the other side of the board as part of its component, it will also be moved to the paired layer.
### 3D Model Type
Select a model type for the 3D body object from the available options: `Generic` , `Extruded` , `Cylinder` , or `Sphere` . The options vary for each type and provide controls necessary for sizing and positioning in the 3D design space.
Generic - when this option is chosen, the 3D Body object acts as a container for it and it is automatically resized to enclose the chosen model.
 
 
R
o
t
a
t
i
o
n
 
X
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
3
D
 
m
o
d
e
l
 
a
r
o
u
n
d
 
t
h
e
 
X
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
R
o
t
a
t
i
o
n
 
Y
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
3
D
 
m
o
d
e
l
 
a
r
o
u
n
d
 
t
h
e
 
Y
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
R
o
t
a
t
i
o
n
 
Z
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
3
D
 
m
o
d
e
l
 
a
r
o
u
n
d
 
t
h
e
 
Z
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
S
t
a
n
d
o
f
f
 
H
e
i
g
h
t
 
-
 
t
h
e
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
u
r
f
a
c
e
 
t
o
 
t
h
e
 
u
n
d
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
 
3
D
 
m
o
d
e
l
.
 
C
l
i
c
k
 
t
h
e
 
+
/
-
 
b
u
t
t
o
n
s
 
t
o
 
i
n
c
r
e
a
s
e
 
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
 
t
h
e
 
v
a
l
u
e
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
U
s
e
 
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
 
f
o
r
 
a
 
m
o
d
e
l
 
t
h
a
t
 
m
u
s
t
 
p
a
s
s
 
d
o
w
n
 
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
 
P
C
B
.
 
 
S
o
u
r
c
e
 
 
 
 
S
e
r
v
e
r
 
 
 
 
 
 
I
t
e
m
 
R
e
v
i
s
i
o
n
 
-
 
t
h
e
 
r
e
v
i
s
i
o
n
 
o
f
 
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
 
3
D
 
M
o
d
e
l
 
I
t
e
m
.
 
C
l
i
c
k
 
t
h
e
 
C
h
o
o
s
e
 
b
u
t
t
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
e
 
I
t
e
m
 
R
e
v
i
s
i
o
n
 
f
i
e
l
d
 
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
o
o
s
e
 
I
t
e
m
 
d
i
a
l
o
g
.
 
U
s
e
 
t
h
i
s
 
d
i
a
l
o
g
 
t
o
 
b
r
o
w
s
e
 
t
o
 
a
n
d
 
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
 
r
e
v
i
s
i
o
n
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
O
K
 
,
 
a
 
l
i
n
k
 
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
 
3
D
 
B
o
d
y
 
a
n
d
 
t
h
e
 
t
a
r
g
e
t
 
r
e
v
i
s
i
o
n
 
o
f
 
t
h
e
 
3
D
 
M
o
d
e
l
 
i
t
e
m
.
 
 
 
 
 
 
V
a
u
l
t
 
-
 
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
 
t
a
r
g
e
t
 
s
e
r
v
e
r
.
 
U
s
e
 
t
h
e
 
S
h
o
w
 
i
n
 
E
x
p
l
o
r
e
r
 
b
u
t
t
o
n
 
t
o
 
o
p
e
n
 
t
h
e
 
E
x
p
l
o
r
e
r
 
p
a
n
e
l
.
 
 
 
 
 
 
D
e
t
a
i
l
s
 
-
 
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
 
r
e
v
i
s
i
o
n
 
d
e
t
a
i
l
s
.
 
 
 
 
 
 
R
e
v
i
s
i
o
n
 
S
t
a
t
e
 
-
 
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
 
s
t
a
t
u
s
 
o
f
 
t
h
e
 
l
i
n
k
e
d
 
3
D
 
M
o
d
e
l
 
i
t
e
m
.
 
 
 
 
 
 
U
p
d
a
t
e
 
-
 
i
f
 
a
 
n
e
w
e
r
 
r
e
v
i
s
i
o
n
 
o
f
 
t
h
e
 
l
i
n
k
e
d
 
I
t
e
m
 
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
,
 
c
l
i
c
k
 
t
o
 
u
s
e
 
t
h
e
 
l
a
t
e
s
t
 
r
e
v
i
s
i
o
n
.
 
 
 
 
E
m
b
e
d
 
M
o
d
e
l
 
-
 
u
s
e
 
t
o
 
s
e
l
e
c
t
 
a
 
3
D
 
m
o
d
e
l
 
(
S
T
E
P
,
 
P
a
r
a
s
o
l
i
d
,
 
S
o
l
i
d
W
o
r
k
s
 
P
a
r
t
)
 
t
o
 
e
m
b
e
d
.
 
 
 
 
 
 
P
a
t
h
 
-
 
c
l
i
c
k
 
C
h
o
o
s
e
 
t
o
 
s
e
a
r
c
h
 
f
o
r
 
a
n
d
 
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
t
h
 
o
f
 
t
h
e
 
m
o
d
e
l
.
 
 
 
 
L
i
n
k
 
t
o
 
M
o
d
e
l
 
-
 
u
s
e
 
t
o
 
l
i
n
k
 
t
o
 
a
 
3
D
 
M
o
d
e
l
.
 
 
 
 
 
 
P
a
t
h
 
-
 
c
l
i
c
k
 
C
h
o
o
s
e
 
t
o
 
s
e
a
r
c
h
 
f
o
r
 
a
n
d
 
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
t
h
 
o
f
 
t
h
e
 
m
o
d
e
l
.
 
C
l
i
c
k
 
t
o
 
r
e
f
r
e
s
h
 
t
h
e
 
p
a
t
h
.
Extruded
 
 
O
v
e
r
a
l
l
 
H
e
i
g
h
t
 
-
 
t
h
e
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
u
r
f
a
c
e
 
t
o
 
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
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
 
 
S
t
a
n
d
o
f
f
 
H
e
i
g
h
t
 
-
 
t
h
e
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
u
r
f
a
c
e
 
t
o
 
t
h
e
 
u
n
d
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
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
 
C
l
i
c
k
 
t
h
e
 
+
/
-
 
b
u
t
t
o
n
s
 
t
o
 
i
n
c
r
e
a
s
e
 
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
 
t
h
e
 
v
a
l
u
e
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
U
s
e
 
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
 
f
o
r
 
e
x
t
r
u
d
e
d
 
b
o
d
i
e
s
 
t
h
a
t
 
m
u
s
t
 
p
a
s
s
 
d
o
w
n
 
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
 
P
C
B
.
 
 
T
e
x
t
u
r
e
 
 
 
 
T
e
x
t
u
r
e
 
F
i
l
e
 
-
 
d
e
f
i
n
e
s
 
a
n
 
i
m
a
g
e
 
t
o
 
b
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
n
 
t
h
e
 
t
o
p
 
s
u
r
f
a
c
e
 
o
f
 
t
h
e
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
 
A
c
c
e
p
t
e
d
 
f
i
l
e
 
f
o
r
m
a
t
s
 
a
r
e
 
*
.
b
m
p
 
,
 
*
.
d
d
s
 
,
 
*
.
d
i
b
 
,
 
*
.
h
d
r
 
,
 
*
.
j
p
g
 
,
 
*
.
p
f
m
 
,
 
*
.
p
n
g
 
,
 
*
.
p
p
m
 
,
 
a
n
d
 
*
.
t
g
a
 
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
 
d
i
a
l
o
g
 
t
o
 
s
e
a
r
c
h
 
f
o
r
 
a
n
d
 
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
 
f
i
l
e
.
 
 
 
 
C
e
n
t
e
r
 
-
 
t
h
e
 
X
 
a
n
d
 
Y
 
o
f
f
s
e
t
s
 
t
h
a
t
 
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
 
t
e
x
t
u
r
e
 
i
m
a
g
e
 
w
i
l
l
 
h
a
v
e
 
w
i
t
h
 
r
e
s
p
e
c
t
 
t
o
 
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
 
t
o
p
 
s
u
r
f
a
c
e
 
o
f
 
t
h
e
 
e
x
t
r
u
d
e
d
 
b
o
d
y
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
 
v
a
l
u
e
 
o
f
 
1
0
0
m
i
l
,
 
0
m
i
l
 
w
i
l
l
 
s
h
i
f
t
 
t
h
e
 
c
e
n
t
e
r
 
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
 
i
m
a
g
e
 
1
0
0
m
i
l
s
 
i
n
 
t
h
e
 
X
 
d
i
r
e
c
t
i
o
n
 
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
 
t
o
p
 
s
u
r
f
a
c
e
 
o
f
 
t
h
e
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
 
 
 
 
S
i
z
e
 
-
 
t
h
e
 
w
i
d
t
h
 
(
X
-
d
i
r
e
c
t
i
o
n
)
 
a
n
d
 
h
e
i
g
h
t
 
(
Y
-
d
i
r
e
c
t
i
o
n
)
 
o
f
 
t
h
e
 
t
e
x
t
u
r
e
 
i
m
a
g
e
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
 
t
h
e
 
t
e
x
t
u
r
e
 
i
m
a
g
e
 
w
i
l
l
 
b
e
 
u
n
i
f
o
r
m
l
y
 
s
c
a
l
e
d
 
t
o
 
f
i
t
 
t
h
e
 
b
o
u
n
d
s
 
o
f
 
t
h
e
 
t
o
p
 
s
u
r
f
a
c
e
 
o
f
 
t
h
e
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
 
 
 
 
R
o
t
a
t
i
o
n
 
-
 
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
 
o
f
 
t
h
e
 
e
x
t
r
u
d
e
d
 
b
o
d
y
.
Cylinder
 
 
H
e
i
g
h
t
 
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
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
.
 
 
R
a
d
i
u
s
 
-
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
.
 
 
R
o
t
a
t
i
o
n
 
X
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
 
a
r
o
u
n
d
 
t
h
e
 
X
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
R
o
t
a
t
i
o
n
 
Y
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
 
a
r
o
u
n
d
 
t
h
e
 
Y
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
R
o
t
a
t
i
o
n
 
Z
°
 
-
 
t
h
e
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
(
i
n
 
d
e
g
r
e
e
s
)
 
o
f
 
t
h
e
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
 
a
r
o
u
n
d
 
t
h
e
 
Z
-
a
x
i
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
 
+
/
-
 
b
u
t
t
o
n
s
 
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
 
a
n
g
u
l
a
r
 
r
o
t
a
t
i
o
n
 
i
n
 
9
 
0
°
 
i
n
c
r
e
m
e
n
t
s
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
 
S
t
a
n
d
o
f
f
 
H
e
i
g
h
t
 
-
 
t
h
e
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
u
r
f
a
c
e
 
t
o
 
t
h
e
 
u
n
d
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
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
.
 
C
l
i
c
k
 
t
h
e
 
+
/
-
 
b
u
t
t
o
n
s
 
t
o
 
i
n
c
r
e
a
s
e
 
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
 
t
h
e
 
v
a
l
u
e
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
U
s
e
 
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
 
f
o
r
 
a
 
c
y
l
i
n
d
r
i
c
a
l
 
b
o
d
y
 
t
h
a
t
 
m
u
s
t
 
p
a
s
s
 
d
o
w
n
 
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
 
P
C
B
.
Sphere
 
 
R
a
d
i
u
s
 
-
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
s
p
h
e
r
i
c
a
l
 
b
o
d
y
.
 
 
S
t
a
n
d
o
f
f
 
H
e
i
g
h
t
 
-
 
t
h
e
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
u
r
f
a
c
e
 
t
o
 
t
h
e
 
l
o
w
e
s
t
 
e
d
g
e
 
o
f
 
t
h
e
 
s
p
h
e
r
i
c
a
l
 
b
o
d
y
.
 
C
l
i
c
k
 
t
h
e
 
+
/
-
 
b
u
t
t
o
n
s
 
t
o
 
i
n
c
r
e
a
s
e
 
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
 
t
h
e
 
v
a
l
u
e
 
o
r
 
t
y
p
e
 
i
n
 
t
h
e
 
v
a
l
u
e
 
m
a
n
u
a
l
l
y
.
 
U
s
e
 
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
 
f
o
r
 
a
 
s
p
h
e
r
i
c
a
l
 
b
o
d
y
 
t
h
a
t
 
m
u
s
t
 
p
a
s
s
 
d
o
w
n
 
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
 
P
C
B
.
## Snap Points
Grid region - displays the X , Y , and Z snap points for the sphere.
Add - click to add a new snap point.
Average - click to use the averages of all selected snap points for one individual snap point. This option is available only when two or more snap points are selected in the grid.
- click to delete the selected snap point.
## Display
Override Color - enable if desired, then click the color box to access options to specify the object's color.
**Opacity** - use the slider bar or enter the percentage directly to specify the transparency of the 3D body from invisible (left-most) to completely opaque (right-most). This setting is a permanent setting for this object, however, it is also possible to adjust the object opacity *temporarily* in the *PCB* panel when it is set to **3D Models** mode.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.