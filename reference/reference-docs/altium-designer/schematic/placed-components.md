# Working with Placed Components

_Source: https://www.altium.com/documentation/altium-designer/schematic/placed-components_

A component within a library represents the physical device that is placed on the actual printed circuit board. On a schematic sheet, a component is represented by its schematic symbol model. Each component can contain one or more parts.
**Part**
[![The Part represents the actual physical electronic component.](../../../reference-pics/Components_20_0.webp?VersionId=VD3T066SwJdWTIkdqkv452hnzQD4shTs)](../../../reference-pics/Components_20_0.webp?VersionId=VD3T066SwJdWTIkdqkv452hnzQD4shTs)
The Part represents the actual physical electronic component.
## Summary
A Part is an electrical design primitive. It is a schematic symbol that represents an electronic device, such as a resistor, a switch, an operational amplifier, a voltage regulator, etc. Parts are stored within components in schematic component libraries. Note that each component can contain one or more parts. Along with a symbolic representation of the component, the part also includes links to models, such as the PCB footprint, and also parameters that are used to document details such as component parameters and supplier information. How the model links and parameters are added to the part depends on the type of library storage being used.
The terms
Part
and
Component
are both used to describe the symbol that represents the actual electronic device. The term
Part
is used because some components contain multiple parts. For example, a quad Op Amp component contains four separate Op Amps, or a resistor network can contain eight independent resistors. For these types of devices, you can create a separate schematic symbol to represent each Part during the component definition and place each of these parts independently. The terms
Part
and
Component
are used interchangeably on this page unless a multi-part component is being discussed.
## Availability
Parts are available for placement in both the schematic and schematic library editors.
In the schematic editor, click Place » Part .
Right-click in the design space then choose Place » Part from the context menu.
From the Components panel , right-click on a component and select Place <ComponentName> .
From the Components panel, select a Generic Component as a placeholder.
Dragging and dropping a component from the Components panel.
Select the Place button in the Details pane of the Components panel, or by using the Enter hotkey.
From the SCH Library panel when in the schematic library editor, select a component, then click Place .
### Placement from the Components Panel
In the schematic editor, the part selection and placement process may be done from the *Components* panel.
[![](../../../reference-pics/Components_CategoriesPane_AD21.webp?VersionId=aOqjlKLlj2cxzGQpnW7uw4YPuORWzYXt)](../../../reference-pics/Components_CategoriesPane_AD21.webp?VersionId=aOqjlKLlj2cxzGQpnW7uw4YPuORWzYXt)
The panel displays the contents of the currently selected library. Use the drop-down next to the library name to choose another library.
Use the mask field below the currently selected library field to filter the list and speed the searching process or scroll and select the required part.
Click Place , double-click, or click and drag to place the selected component onto the active schematic sheet. While the part is floating on the cursor, it can be rotated (press Spacebar ), mirrored along an axis (press X or Y ), or edited (press Tab ) before placement.
The columns shown in the list of components in the currently selected library can be reorganized (click and drag) or reconfigured (right-click, then choose Select Columns ).
Click the button within a Generic Component tile to attach the component to the cursor for placement in the active Schematic document. Selecting the tile itself will open that component type category in the Components panel.
#### Searching for a Component
The non-Workspace library menu options provide you the ability to set preferences, perform searches, and migrate database and file-based library content. To access these options, select the library menu ![](../../../reference-pics/AD-But_LibraryManagement-26x21.webp?VersionId=_K81y_Kh8fn7Edyr.Ky.DydJfISLccVO) button at the top right of the *Components* panel.
Select **File-based Libraries Preferences** to open the [Available File-based Libraries dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#AvailableLibraries) , where you may view controls to add or remove libraries, install libraries, and specify library search paths.
The current listing of database and file-based library components may be filtered by entering a search phase in the *Components* panel **Search** field. To access more advanced search capabilities for component libraries, select the **File-based Libraries Search** option from the panel’s ![](../../../reference-pics/AD-But_LibraryManagement-26x21.webp?VersionId=_K81y_Kh8fn7Edyr.Ky.DydJfISLccVO) menu (top right), which opens the [File-based Libraries Search dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#SearchLibraries) . The dialog offers flexible search options including query-based filter constraints, and the ability to search through all available database and file-based libraries or those within a specified path.
[![](../../../reference-pics/FileBasedLibrariesSearch_AD21.webp?VersionId=XoJwIPltORESkHbyYrQpGWdX2pKy3jk5)](../../../reference-pics/FileBasedLibrariesSearch_AD21.webp?VersionId=XoJwIPltORESkHbyYrQpGWdX2pKy3jk5)
The default search Scope is to search for Components in the Available File-based Libraries .
Alternatively, the dialog also supports searching through Libraries on path stored in folders on a drive. To do this, enable the Libraries on path option then configure the Path options as required.
The Filters use "AND" and, therefore, it is better to start with a simple filter and if there are many results, use the Refine last search mode to search within the results.
Query search results are presented in the File-based Libraries Search dialog when selecting Helper .
### Placing from the Schematic Library Editor
A Part also can be placed directly from a library that is open in the schematic library editor from the [SCH Library panel](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#sch_library_panel) . Note that:
Clicking the Place button in the panel will place the selected part (component) in the last active schematic sheet.
While the part is floating on the cursor, it can be rotated (press Spacebar ), mirrored along an axis (press X or Y ), or edited (press Tab ) before placement. The action can also be performed while dragging the object. Rotation is in increments of 90°.
If a part is placed directly from a library, that library does not need to be added in the [Available File-based Libraries dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#AvailableLibraries) first. [![](../../../reference-pics/SCH_Library_Panel_AD20.webp?VersionId=wrxGg4Ww3XzQgz8cK8bI2SGH.fP40NMx)](../../../reference-pics/SCH_Library_Panel_AD20.webp?VersionId=wrxGg4Ww3XzQgz8cK8bI2SGH.fP40NMx)
## Graphical Editing
Graphical editing for a part is limited to moving, rotating, and mirroring. When a part is selected in the design space, a dashed selection box will appear around it. To graphically manipulate a selected component:
Press Delete to remove the selected part from the design.
Click and hold to move the selected part. The cursor will jump to the nearest electrical hotspot (the wiring end of the nearest pin).
Press the Spacebar to rotate the arc counterclockwise or Shift+Spacebar for clockwise rotation. The action can also be performed while dragging the object. Rotation is in increments of 90°.
While a part is moving on the cursor, press the X or Y key to mirror it along that axis.
[![A selected Part](../../../reference-pics/Components1_20_0.webp?VersionId=ExjVt1hrocGRV3NOWU8Qjz4gKtuQx_Ge)](../../../reference-pics/Components1_20_0.webp?VersionId=ExjVt1hrocGRV3NOWU8Qjz4gKtuQx_Ge)
A selected Part
When a component is rotated, its text strings are automatically repositioned to suit the new orientation. This behavior can be disabled if required. To do this, edit the string then clear the
Autoposition
checkbox in the Parameters Properties panel. Note that manually positioned text strings are denoted by a dot. These dots can be hidden if required by clearing the
Mark Manual Parameters
option on the
Schematic – Graphical Editing page
of the
Preferences
dialog.
### Working Between the Schematic Component and the PCB Component
The software includes tools to help work between the component on the schematic and that same component on the PCB. These tools include Cross Probing, Cross Selection, and Selecting the PCB Components from the schematic.
#### Cross Probe
As the name implies, Cross Probe allows you to click on a component in one editor and jump to that component in the other editor. To Cross Probe:
Click Cross Probe located on the schematic or PCB editor menu on the Tools menu.
When you click the component in the schematic editor, it will be centered and zoomed in the PCB editor. The zoom level is set on the System – Navigation page of the Preferences dialog.
The default behavior is to remain in the same editor, ready to cross probe another component. To switch to the other editor as you Cross Probe, hold the Ctrl key.
#### Cross Select Mode
Cross Select Mode selects the same component in the other editor. Note that it does not zoom and center. Cross Selection is either on or off. Click **Tools » Cross Select Mode** to toggle the mode on/off. Select multiple components by holding the **Shift** key as you click to select.​
#### Selecting the PCB Components
This feature allows you to select multiple schematic components in a specific order, then place those same components in the PCB editor in the same order. To use this feature:
Select the components on the schematic one by one (hold Shift as you click to select multiple components).
Switch to the PCB editor then press the I, C shortcut to launch the Reposition Selected Components command. The Reposition Selected Components command is also available on the right-click menu after pressing the I shortcut.
**Part Properties**
[![](../../../reference-pics/component_prop_20_1.webp)](../../../reference-pics/component_prop_20_1.webp)
## General Tab
### General
**Reuse Block** – when the component is a part of a reuse block, this field shows the name of the parent reuse block. Click the **Reuse Block** hyperlink to see the properties of this reuse block.
**Designator** – enter the designator. Toggle the eye icon to show/hide the designator. Use the lock icon to lock/unlock the designator. Learn more about the Designator .
**Comment** – enter a name or comment. Toggle the eye icon to show/hide the name. Use the lock icon to lock/unlock the name. The Comment field can also be used to display the value of a user-defined or system parameter. Learn more about the Comment .
**Part <x> of Parts** – displays the number of the selected part and the total number of parts. Click ![](../../../reference-pics/Lock.webp?VersionId=lot.G_k9al8UnjhnUEEcuT1aBq_KG5aT) to lock/unlock the fields then use the drop-down to select the number of the associated part. It is not possible to select a sub-part when that sub-part has no primitives for the currently selected alternate display mode.
**Description** – the component/part description.
**Type** – select one of the following component types for the component footprint here. The available types are:
 
 
`
S
t
a
n
d
a
r
d
`
 
–
 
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
 
t
h
a
t
 
p
o
s
s
e
s
s
 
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
 
p
r
o
p
e
r
t
i
e
s
,
 
a
r
e
 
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
e
t
w
e
e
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
 
a
n
d
 
P
C
B
 
(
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
,
 
p
i
n
s
/
p
a
d
s
,
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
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
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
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
 
c
o
m
p
o
n
e
n
t
,
 
s
u
c
h
 
a
s
 
a
 
r
e
s
i
s
t
o
r
.
 
 
`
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
`
 
–
 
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
 
t
h
a
t
 
d
o
 
n
o
t
 
h
a
v
e
 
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
 
p
r
o
p
e
r
t
i
e
s
,
 
a
r
e
 
n
o
t
 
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
 
(
y
o
u
 
m
u
s
t
 
m
a
n
u
a
l
l
y
 
p
l
a
c
e
 
t
h
e
m
 
i
n
 
b
o
t
h
 
e
d
i
t
o
r
s
)
,
 
a
n
d
 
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
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
h
e
a
t
s
i
n
k
.
 
 
`
G
r
a
p
h
i
c
a
l
`
 
–
 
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
 
t
h
a
t
 
d
o
 
n
o
t
 
h
a
v
e
 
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
 
p
r
o
p
e
r
t
i
e
s
 
a
r
e
 
n
o
t
 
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
 
(
y
o
u
 
m
u
s
t
 
m
a
n
u
a
l
l
y
 
p
l
a
c
e
 
t
h
e
m
 
i
n
 
b
o
t
h
 
e
d
i
t
o
r
s
)
,
 
a
n
d
 
a
r
e
 
*
n
o
t
*
 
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
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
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
.
 
 
`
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
`
 
–
 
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
 
t
h
a
t
 
a
r
e
 
u
s
e
d
 
t
o
 
s
h
o
r
t
 
t
w
o
 
o
r
 
m
o
r
e
 
d
i
f
f
e
r
e
n
t
 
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
,
 
a
r
e
 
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
e
t
w
e
e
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
 
a
n
d
 
P
C
B
 
(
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
,
 
p
i
n
s
/
p
a
d
s
,
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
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
 
T
h
e
y
 
d
i
f
f
e
r
 
f
r
o
m
 
a
 
S
t
a
n
d
a
r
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
 
i
n
 
t
h
a
t
 
c
o
n
n
e
c
t
i
v
i
t
y
 
c
r
e
a
t
e
d
 
b
y
 
c
o
p
p
e
r
 
w
i
t
h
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
 
i
s
 
n
o
t
 
c
h
e
c
k
e
d
;
 
i
t
 
i
s
 
t
h
i
s
 
c
o
p
p
e
r
 
t
h
a
t
 
a
l
l
o
w
s
 
t
h
e
 
n
e
t
s
 
t
o
 
b
e
 
s
h
o
r
t
e
d
.
 
N
o
t
e
:
 
e
n
a
b
l
e
 
t
h
e
 
*
*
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
*
*
 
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
 
[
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
d
r
c
/
s
e
t
t
i
n
g
-
u
p
-
r
u
n
n
i
n
g
#
C
T
D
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
m
p
o
n
e
n
t
.
 
 
`
N
e
t
 
T
i
e
 
(
N
o
 
B
O
M
)
`
 
–
 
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
 
t
h
a
t
 
a
r
e
 
u
s
e
d
 
t
o
 
s
h
o
r
t
 
t
w
o
 
o
r
 
m
o
r
e
 
d
i
f
f
e
r
e
n
t
 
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
,
 
a
r
e
 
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
e
t
w
e
e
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
 
a
n
d
 
P
C
B
 
(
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
,
 
p
i
n
s
/
p
a
d
s
,
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
*
n
o
t
*
 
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
 
T
h
e
y
 
d
i
f
f
e
r
 
f
r
o
m
 
a
 
S
t
a
n
d
a
r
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
 
i
n
 
t
h
a
t
 
c
o
n
n
e
c
t
i
v
i
t
y
 
c
r
e
a
t
e
d
 
b
y
 
c
o
p
p
e
r
 
w
i
t
h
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
 
i
s
 
n
o
t
 
c
h
e
c
k
e
d
;
 
i
t
 
i
s
 
t
h
i
s
 
c
o
p
p
e
r
 
t
h
a
t
 
a
l
l
o
w
s
 
t
h
e
 
n
e
t
s
 
t
o
 
b
e
 
s
h
o
r
t
e
d
.
 
N
o
t
e
:
 
e
n
a
b
l
e
 
t
h
e
 
*
*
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
*
*
 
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
 
[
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
d
r
c
/
s
e
t
t
i
n
g
-
u
p
-
r
u
n
n
i
n
g
#
C
T
D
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
 
i
n
 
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
.
 
 
`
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
`
 
–
 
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
 
t
h
a
t
 
p
o
s
s
e
s
s
 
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
 
p
r
o
p
e
r
t
i
e
s
,
 
a
r
e
 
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
e
t
w
e
e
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
 
a
n
d
 
P
C
B
 
(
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
,
 
p
i
n
s
/
p
a
d
s
,
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
*
n
o
t
*
 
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
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
t
e
s
t
p
o
i
n
t
 
c
o
m
p
o
n
e
n
t
 
t
h
a
t
 
y
o
u
 
w
a
n
t
 
t
o
 
e
x
c
l
u
d
e
 
f
r
o
m
 
t
h
e
 
B
O
M
.
 
 
`
J
u
m
p
e
r
`
 
–
 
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
 
t
h
a
t
 
a
r
e
 
u
s
e
d
 
t
o
 
i
n
c
l
u
d
e
 
w
i
r
e
 
l
i
n
k
s
 
i
n
 
a
 
P
C
B
 
d
e
s
i
g
n
,
 
f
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
 
P
C
B
 
t
h
a
t
 
c
a
n
n
o
t
 
b
e
 
f
u
l
l
y
 
r
o
u
t
e
d
 
o
n
 
o
n
e
 
l
a
y
e
r
.
 
F
o
r
 
t
h
i
s
 
c
o
m
p
o
n
e
n
t
 
t
y
p
e
,
 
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
 
a
n
d
 
p
i
n
s
 
a
r
e
 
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
e
t
w
e
e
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
 
a
n
d
 
P
C
B
 
b
u
t
 
t
h
e
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
a
r
e
 
n
o
t
,
 
a
n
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
 
i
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
 
A
s
 
w
e
l
l
 
a
s
 
s
e
l
e
c
t
i
n
g
 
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
 
a
t
 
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
 
l
e
v
e
l
,
 
b
o
t
h
 
o
f
 
t
h
e
 
p
a
d
s
 
i
n
 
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
 
m
u
s
t
 
h
a
v
e
 
t
h
e
i
r
 
J
u
m
p
e
r
I
D
 
s
e
t
 
t
o
 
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
 
v
a
l
u
e
.
 
J
u
m
p
e
r
 
t
y
p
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
 
o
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
;
 
t
h
e
y
 
o
n
l
y
 
n
e
e
d
 
t
o
 
b
e
 
i
n
c
l
u
d
e
d
 
o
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
 
i
f
 
t
h
e
y
 
a
r
e
 
r
e
q
u
i
r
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
 
I
f
 
t
h
e
y
 
a
r
e
 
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
d
 
i
n
 
t
h
e
 
B
O
M
,
 
t
h
e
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
 
w
h
e
r
e
 
t
h
e
 
*
*
C
o
m
p
o
n
e
n
t
 
T
y
p
e
*
*
 
i
s
 
s
e
t
,
 
t
h
e
 
*
*
J
u
m
p
e
r
I
D
s
*
*
 
a
r
e
 
s
e
t
,
 
a
n
d
 
t
h
e
 
*
*
N
e
t
s
*
*
 
m
a
n
u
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
 
f
o
r
 
t
h
e
 
p
a
d
s
.
**Design Item ID** – this field lists the name of the component selected (for a Workspace component), the chosen key field defined in the **Field Settings** region of the DbLib/SVNDbLib file (for a database library component), or the **Design Item ID** parameter defined for the component symbol (for a file-based library component). Click ![](../../../reference-pics/Dots_AD18.webp) to open the Replace Component dialog . This dialog grants access to full details of the selected component (Parameters, Models, Part Choices, Supplier data, etc.), component comparison, and the ability to replace the current component with another, among other possibilities. If another component is selected as a replacement, this field will then display the full **Design Item ID** for the newly selected component. Click the **Validate** button ( ![](../../../reference-pics/Validate_20.webp?VersionId=OFmbfVyGKcdwFB7mTPzjvX6tSTyoBscx) ) to display information regarding where the component resides. If it is a non-Workspace component, the file path in which it is saved on your computer will appear. If it is a Workspace component, the information will indicate that the component was simply found.
**Source** – displays the name of the source library of the component. Click ![](../../../reference-pics/Dots_AD18.webp) to search for and select the desired library.
*Revision state* – this field displays the current lifecycle state of the selected component revision, with the color icon and name of the revision state. If a component used in a design (or managed schematic sheet) has been deleted, this will be indicated at the bottom of the **General** tab in the *Properties* panel by the associated ![](../../../reference-pics/DeletedIcon_AD22.webp?VersionId=WkJ7kKzBZnk8hlUe2oaQ4HqDB8T_ox45) icon.
*Revision status* – if the selected component revision is in an applicable state (allowed for use in designs) the entry will either reflect that the revision is the latest ( `Up to date` ) or not ( **`Out of date`** ). If the revision is in an inapplicable state (not allowed for use in designs) the entry will display **`Not applicable`** . Click the ![](../../../reference-pics/UptoDate_20.webp?VersionId=31ojwZxm8DWAmtrrjDsD_kOjtccdOGAC) button to update the component to the latest revision. When clicking the ![](../../../reference-pics/UptoDate_20.webp?VersionId=31ojwZxm8DWAmtrrjDsD_kOjtccdOGAC) button and not all parts of an out-of-date multipart component are selected, you will be prompted to update all parts of this component. Click **Yes** in the *Confirm* dialog that opens to continue. The revision state and status are available in the *Properties* panel even when connected to a Workspace that is different from where the selected component has been placed.
*Component issues* ( *Properties* panel only) – if a selected component sourced from the connected [Altium 365 Workspace](/documentation/altium-365) has any health issues, an indication of this will be presented by the ![](../../../reference-pics/ErrorIcon_AD21_9.webp) (for errors) or ![](../../../reference-pics/FatalErrorIcon_AD21_9.webp) (for fatal errors) icon. The number at the right of the icon indicates the number of found issues. Click the down arrow at the right of the number to see the short descriptions of the issues. ![An example of library health issues found.](../../../reference-pics/PartProperties_ComponentIssues.webp?VersionId=kXv6M2StFMK6Cell3oZRIbg7JzYSXsif)
An example of library health issues found. Your Workspace library health can be explored in more detail through the Library Health dashboard page accessible from the Altium 365 Workspace browser interface. Learn more about [Library Health Dashboard](/documentation/altium-365/workspace-components#CHD) . Note that the selected component's *Properties* panel reflects the current state of the Library Health reports. These reports are updated automatically within a day in response to a changed component part. You can also update the reports manually. Learn more about [Refreshing the Dashboard](/documentation/altium-365/workspace-components#refreshing_the_dashboard) .
Supply Chain Data ( Properties panel only) – displays the supply chain information from related Part Choice: If you use the SiliconExpert or Z2Data integration functionality, additional data may be available in the supply chain data field. Refer to the [Pulling Part Data from SiliconExpert](/documentation/altium-designer/components-libraries/pulling-siliconexpert-part-data) and [Pulling Part Data from Z2Data](/documentation/altium-designer/components-libraries/pulling-z2data-part-data) pages to learn more.
 
 
M
e
d
i
a
n
 
u
n
i
t
 
p
r
i
c
e
.
 
T
h
i
s
 
e
n
t
r
y
 
w
i
l
l
 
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
 
i
n
 
r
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
 
n
o
 
p
r
i
c
e
s
 
o
r
 
t
h
e
 
p
r
i
c
e
 
=
 
0
.
 
 
S
t
o
c
k
.
 
T
h
i
s
 
e
n
t
r
y
 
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
o
t
a
l
 
s
u
m
 
o
f
 
t
h
e
 
s
t
o
c
k
 
a
v
a
i
l
a
b
l
e
 
f
r
o
m
 
t
h
e
 
s
u
p
p
l
i
e
r
s
 
e
n
a
b
l
e
d
 
a
s
 
p
a
r
t
 
o
f
 
t
h
e
 
A
l
t
i
u
m
 
P
a
r
t
s
 
P
r
o
v
i
d
e
r
 
s
o
u
r
c
e
 
f
o
r
 
y
o
u
r
 
W
o
r
k
s
p
a
c
e
.
 
 
M
a
n
u
f
a
c
t
u
r
e
r
 
L
i
f
e
c
y
c
l
e
 
B
a
r
.
 
H
o
v
e
r
 
o
v
e
r
 
t
h
e
 
b
a
r
 
f
o
r
 
a
n
 
i
n
f
o
r
m
a
t
i
v
e
 
t
o
o
l
 
t
i
p
.
 
T
h
i
s
 
c
a
n
 
a
p
p
e
a
r
 
i
n
 
o
n
e
 
o
f
 
f
o
u
r
 
s
t
a
t
e
s
:
 
T
h
e
 
m
a
n
u
f
a
c
t
u
r
e
r
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
u
s
 
i
s
 
d
e
s
i
g
n
e
d
 
t
o
 
b
e
 
u
s
e
d
 
a
s
 
a
n
 
*
i
n
d
i
c
a
t
o
r
*
 
f
o
r
 
a
 
n
u
m
b
e
r
 
o
f
 
r
e
a
s
o
n
s
:
 
A
l
t
i
u
m
 
m
a
i
n
t
a
i
n
s
 
a
 
d
a
t
a
b
a
s
e
 
o
f
 
m
a
n
y
 
m
i
l
l
i
o
n
s
 
o
f
 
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
 
p
r
o
d
u
c
e
d
 
b
y
 
t
h
o
u
s
a
n
d
s
 
o
f
 
c
o
m
p
o
n
e
n
t
 
m
a
n
u
f
a
c
t
u
r
e
r
s
.
 
S
i
n
c
e
 
t
h
e
r
e
 
i
s
 
n
o
 
s
i
n
g
l
e
,
 
c
o
n
s
i
s
t
e
n
t
 
m
e
t
h
o
d
 
u
s
e
d
 
b
y
 
t
h
o
s
e
 
m
a
n
u
f
a
c
t
u
r
e
r
s
 
t
o
 
r
e
f
l
e
c
t
 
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
'
s
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
e
,
 
t
h
e
 
s
t
a
t
u
s
 
i
s
 
b
a
s
e
d
 
o
n
 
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
g
g
r
e
g
a
t
e
d
 
f
r
o
m
 
m
a
n
u
f
a
c
t
u
r
e
r
s
,
 
g
l
o
b
a
l
 
d
i
s
t
r
i
b
u
t
o
r
s
 
a
n
d
 
g
l
o
b
a
l
 
s
a
l
e
s
 
a
n
a
l
y
s
i
s
.
 
A
 
p
a
r
t
 
i
s
 
o
n
l
y
 
r
e
p
o
r
t
e
d
 
a
s
 
*
E
O
L
*
 
o
r
 
*
O
b
s
o
l
e
t
e
*
 
w
h
e
n
 
t
h
e
r
e
 
i
s
 
a
t
 
l
e
a
s
t
 
o
n
e
 
a
u
t
h
o
r
i
z
e
d
 
d
i
s
t
r
i
b
u
t
o
r
 
o
r
 
m
a
n
u
f
a
c
t
u
r
e
r
 
t
h
a
t
 
h
a
s
 
c
o
n
f
i
r
m
e
d
 
t
h
i
s
 
s
t
a
t
u
s
.
 
D
e
t
e
r
m
i
n
i
n
g
 
t
h
e
 
*
N
o
t
 
R
e
c
o
m
m
e
n
d
e
d
 
f
o
r
 
N
e
w
 
D
e
s
i
g
n
*
 
s
t
a
t
u
s
 
i
s
 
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
.
 
M
a
n
u
f
a
c
t
u
r
e
r
s
 
s
o
m
e
t
i
m
e
s
 
j
u
s
t
 
r
e
p
o
r
t
 
i
f
 
a
 
p
a
r
t
 
i
s
 
a
c
t
i
v
e
 
o
r
 
n
o
t
 
a
n
d
 
m
a
y
 
n
o
t
 
g
i
v
e
 
a
d
v
a
n
c
e
 
w
a
r
n
i
n
g
 
t
h
a
t
 
a
 
p
a
r
t
 
i
s
 
t
o
 
b
e
 
d
i
s
c
o
n
t
i
n
u
e
d
 
o
r
 
r
e
p
l
a
c
e
d
.
 
T
h
e
r
e
f
o
r
e
 
t
h
i
s
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
u
s
 
d
o
e
s
 
n
o
t
 
a
l
w
a
y
s
 
c
o
n
c
u
r
 
w
i
t
h
 
t
h
e
 
s
t
a
t
u
s
 
p
r
o
v
i
d
e
d
 
b
y
 
t
h
e
 
m
a
n
u
f
a
c
t
u
r
e
r
.
 
T
h
e
 
s
t
a
t
u
s
 
a
l
g
o
r
i
t
h
m
 
u
s
e
s
 
v
a
r
i
o
u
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
,
 
i
n
c
l
u
d
i
n
g
 
r
e
a
l
 
t
i
m
e
 
a
n
d
 
h
i
s
t
o
r
i
c
a
l
 
s
t
o
c
k
 
a
v
a
i
l
a
b
i
l
i
t
y
 
f
r
o
m
 
a
l
l
 
d
i
s
t
r
i
b
u
t
o
r
s
,
 
t
o
 
t
r
y
 
t
o
 
d
e
t
e
r
m
i
n
e
 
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
i
l
i
t
y
 
o
f
 
t
h
e
 
p
a
r
t
.
 
P
a
r
t
s
 
t
h
a
t
 
h
a
v
e
 
c
o
n
s
i
s
t
e
n
t
l
y
 
p
o
o
r
 
a
v
a
i
l
a
b
i
l
i
t
y
 
(
w
h
e
n
 
t
h
e
y
 
h
a
v
e
 
b
e
e
n
 
g
e
n
e
r
a
l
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
 
i
n
 
t
h
e
 
p
a
s
t
)
,
 
o
r
 
c
a
n
n
o
t
 
b
e
 
s
o
u
r
c
e
d
 
o
v
e
r
 
a
 
p
e
r
i
o
d
 
o
f
 
t
i
m
e
 
a
f
t
e
r
 
h
a
v
i
n
g
 
p
r
e
v
i
o
u
s
l
y
 
h
a
v
i
n
g
 
g
o
o
d
 
a
v
a
i
l
a
b
i
l
i
t
y
 
w
i
l
l
 
e
v
e
n
t
u
a
l
l
y
 
b
e
 
f
l
a
g
g
e
d
 
a
s
 
N
o
t
 
R
e
c
o
m
m
e
n
d
e
d
 
f
o
r
 
N
e
w
 
D
e
s
i
g
n
 
(
i
f
 
t
h
e
y
 
a
r
e
 
n
o
t
 
a
l
r
e
a
d
y
 
E
O
L
 
o
r
 
O
b
s
o
l
e
t
e
)
.
 
T
h
e
 
i
d
e
a
 
o
f
 
t
h
e
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
u
s
 
i
n
d
i
c
a
t
o
r
 
i
s
 
t
o
 
p
r
o
v
i
d
e
 
s
i
m
p
l
e
-
t
o
-
u
n
d
e
r
s
t
a
n
d
 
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
 
t
h
a
t
 
h
e
l
p
s
 
y
o
u
 
t
o
 
m
a
k
e
 
m
o
r
e
 
i
n
f
o
r
m
e
d
 
d
e
c
i
s
i
o
n
s
 
a
b
o
u
t
 
a
 
p
a
r
t
,
 
b
y
 
h
i
g
h
l
i
g
h
t
i
n
g
 
t
h
o
s
e
 
p
a
r
t
s
 
w
h
i
c
h
 
m
a
y
 
b
e
 
p
r
o
b
l
e
m
a
t
i
c
.
 
H
o
w
e
v
e
r
,
 
d
u
e
 
t
o
 
t
h
e
 
s
h
e
e
r
 
v
o
l
u
m
e
 
o
f
 
d
a
t
a
 
a
n
d
 
n
u
m
b
e
r
 
o
f
 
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
 
t
h
a
t
 
a
r
e
 
m
a
n
a
g
e
d
,
 
t
h
e
r
e
 
i
s
 
a
l
w
a
y
s
 
a
 
c
h
a
n
c
e
 
t
h
a
t
 
t
h
e
 
A
l
t
i
u
m
 
s
t
a
t
u
s
 
l
a
g
s
 
b
e
h
i
n
d
 
t
h
e
 
i
n
s
t
a
n
t
a
n
e
o
u
s
 
m
a
n
u
f
a
c
t
u
r
e
r
 
s
t
a
t
u
s
,
 
a
n
d
 
i
s
 
t
h
e
r
e
f
o
r
e
 
n
o
t
 
u
p
-
t
o
-
d
a
t
e
.
 
I
t
 
i
s
 
n
o
t
 
p
o
s
s
i
b
l
e
 
f
o
r
 
A
l
t
i
u
m
 
t
o
 
g
u
a
r
a
n
t
e
e
 
t
h
e
 
a
c
c
u
r
a
c
y
 
o
f
 
t
h
e
 
l
i
f
e
c
y
c
l
e
 
s
t
a
t
u
s
;
 
i
t
 
i
s
 
r
e
c
o
m
m
e
n
d
e
d
 
t
h
a
t
 
i
f
 
t
h
e
r
e
 
i
s
 
a
n
y
 
d
o
u
b
t
 
y
o
u
 
d
o
u
b
l
e
-
c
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
 
m
a
n
u
f
a
c
t
u
r
e
r
 
f
o
r
 
a
u
t
h
o
r
i
z
e
d
 
l
i
f
e
c
y
c
l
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
.
 
 
 
 
W
h
i
t
e
/
G
r
a
y
 
=
 
D
e
f
a
u
l
t
,
 
u
n
k
n
o
w
n
 
o
r
 
n
o
 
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
 
 
 
 
G
r
e
e
n
 
=
 
N
e
w
 
o
r
 
V
o
l
u
m
e
 
P
r
o
d
u
c
t
i
o
n
 
s
t
a
t
e
s
 
 
 
 
O
r
a
n
g
e
 
=
 
N
o
t
 
R
e
c
o
m
m
e
n
d
e
d
 
f
o
r
 
N
e
w
 
D
e
s
i
g
n
 
 
 
 
R
e
d
 
=
 
O
b
s
o
l
e
t
e
 
o
r
 
E
O
L
### Location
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
 
–
 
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
 
–
 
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
Rotation – use the drop-down to select the rotation. Choices are 0 Degrees , 90 Degrees , 180 Degrees , and 270 Degrees .
### Parameters
**Grid** – lists the **Name** and **Value** of the parameters associated with the currently selected component. Use ![](../../../reference-pics/Lock.webp?VersionId=lot.G_k9al8UnjhnUEEcuT1aBq_KG5aT) to lock/unlock a listed parameter and prevent it from being updated. Parameter values can be manually entered, or selected from a drop-down menu list that offers values sourced from all the available components of that type. You may toggle the eye icon to show/hide the parameter. **Support for Dynamic Parameters** When a placed component is selected on a schematic sheet, its dynamic (item-level) parameters are also presented in the **Parameters** list within the *Properties* panel. ![](../../../reference-pics/Pnl_Properties_Component_Parameters_DynamicParameters_AD25_4.webp?s12062d1739894067537) Control over visibility of dynamic parameters in the *Properties* panel when a schematic component is selected uses a combination of two advanced settings options in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) – `Schematic.UI.ShowMoreOrLessParameters` and `Schematic.ForceLoadDynamicParametersInIPP` . With `Schematic.UI.ShowMoreOrLessParameters` enabled and with a placed component selected on a schematic, such parameters are accessed by clicking the **Show More** control associated with the list of parameters. The `Schematic.ForceLoadDynamicParametersInIPP` option, when enabled, forces all dynamic parameters to be loaded in the panel, even if the other option is disabled (and no **Show More** control is visible). Dynamic parameters are those whose values can be changed in the source database/PLM system and synced through to placed Workspace library components, without having to create new component revisions, which in turn would affect related designs in which those components are used. This functionality is available when synchronizing component database and Workspace data using a [components synchronization configuration](/documentation/altium-designer/components-libraries/component-database-workspace-data-synchronization) document ( `*.CmpSync` ), synchronizing a PLM instance and your Workspace ( [Altium 365 Workspace](/documentation/altium-365/plm-integration) , [Enterprise Server Workspace](/documentation/enterprise-server/plm-integration) ), or through use of the [CSV uploader](/documentation/enterprise-server/command-line-tool-component-data-import) . When defining parametric attributes, you can determine whether a parameter should be pushed to the item or the revision.
**Favorites** – parameters marked as Favorites will be shown in the Parameters list, while those not marked will be hidden. Hover to the right of a parameter filter’s name and click the ![](../../../reference-pics/Star_Favorite_AD191.webp) icon to set the filter as a Favorite. To remove a parameter as a Favorite, click the icon again. To see all hidden parameters, click the **Show More** control at the bottom of the list. Click the **Show Less** control to view Favorite parameters only. The **Show More** / **Show Less** control is available when the `Schematic.UI.ShowMoreOrLessParameters` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, the Favorite parameters and the **Show More** / **Show Less** control features are disabled, resulting in all of the component parameters always being displayed in the **Component** mode of the *Properties* panel. Note that displaying all parameters may affect software performance.
**Font** – click on the displayed font to change the font style.
**Other** – click to open a drop-down to change additional options:
 
 
S
h
o
w
 
P
a
r
a
m
e
t
e
r
 
N
a
m
e
 
–
 
e
n
a
b
l
e
 
t
o
 
s
h
o
w
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
n
a
m
e
.
 
 
A
l
l
o
w
 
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
a
t
i
o
n
 
w
i
t
h
 
D
a
t
a
b
a
s
e
 
–
 
e
n
a
b
l
e
 
t
o
 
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
 
w
i
t
h
 
t
h
e
 
d
a
t
a
b
a
s
e
.
 
T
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
 
u
s
e
d
 
t
o
 
c
o
n
t
r
o
l
 
i
f
 
t
h
e
 
c
o
m
m
e
n
t
 
c
a
n
 
b
e
 
u
p
d
a
t
e
d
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
s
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
 
e
n
a
b
l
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
 
a
l
l
o
w
 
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
a
t
i
o
n
 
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
 
l
i
b
r
a
r
y
/
d
a
t
a
b
a
s
e
.
 
Y
o
u
 
m
a
y
 
d
i
s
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
 
p
r
e
v
e
n
t
 
t
h
a
t
 
c
o
m
m
e
n
t
 
f
r
o
m
 
b
e
i
n
g
 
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
 
a
n
 
u
p
d
a
t
e
 
p
r
o
c
e
s
s
.
 
 
(
X
/
Y
)
 
–
 
e
n
t
e
r
 
t
h
e
 
X
 
a
n
d
 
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
s
.
 
 
R
o
t
a
t
i
o
n
 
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
 
r
o
t
a
t
i
o
n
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
 
0
°
 
,
 
9
0
°
 
,
 
1
8
0
°
 
,
 
a
n
d
 
2
7
0
°
 
.
 
 
A
u
t
o
p
o
s
i
t
i
o
n
 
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
 
a
u
t
o
-
p
o
s
i
t
i
o
n
i
n
g
,
 
m
e
a
n
i
n
g
 
t
h
a
t
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
i
s
 
p
o
s
i
t
i
o
n
e
d
 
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
 
e
v
e
r
y
 
t
i
m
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
 
c
o
m
p
o
n
e
n
t
 
i
s
 
r
o
t
a
t
e
d
.
 
D
i
s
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
 
k
e
e
p
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
p
o
s
i
t
i
o
n
 
t
o
 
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
h
e
n
 
i
t
 
i
s
 
r
o
t
a
t
e
d
.
**Add** – click to add a parameter, such as a footprint, model, or rule, among others. Click ![](../../../reference-pics/Trash_Can_AD18.webp?VersionId=GAU7Cw19eBl6CHBt2s6gEJfDsy2v0jl6) to delete a selected entry from the grid. Click ![](../../../reference-pics/Pencil_Icon_AD18.webp?VersionId=cEUDIsVBHvVGDxiHYo2JLd5ZUlYGp6XF) to edit the parameter via the parameter's respective dialog.
### Graphical
**Mode** – use the drop-down to select the desired mode. If no modes other than **Normal** are available, this drop-down will be grayed out. It is not possible to select an alternate display mode when that mode has no primitives for the currently selected sub-part.
Mirrored – enable to mirror the part.
Local Colors – enable the local color option and the schematic component's fill, line, and pin colors are overridden with the colors from the Fill , Lines , and Pins color boxes respectively. Disable this option to use the predefined colors from the library.
### Part Choices
This region provides information about part choices and supplier links assigned to the selected component. Refer to the [Adding Supply Chain Information to a Component](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#anatomy_of_a_part_choice) page to learn more about information provided by entries in this section.
If no part choices are available, a button that will open the
Edit Supplier Links dialog
will be made available, which you may use to add supplier links for a component.
## Pins Tab
![](../../../reference-pics/PinsTab_22_10.webp?VersionId=H8zr44D7.YheiGrFSfngQZki2x9eoZ4n)
*Grid* – this region lists the **Pins** and **Names** for all the pins of the selected component. Use the eye icon to show/hide the pin. Use the lock icon to lock/unlock the pins. For a multi-functional pin (a pin that has functions specified in the **Functions** filed in the [Pins mode of the Properties panel](/documentation/altium-designer/components-libraries/creating-schematic-symbol#pin_properties) ), click in the pin's cell in the **Name** column and select the pin function in the drop-down that appears. The selected function will be shown as the pin name on the schematic sheet. Note that you can not only select a pin function from the drop-down but also manually enter a new pin name in the **Name** column of that pin. If the entered pin name differs from the pin name and functions defined for that pin, this name will be considered temporary and highlighted in yellow in the grid. Display of pin names on schematic symbols can be managed by clicking on the name of a pin with custom names defined. In the pop-up window that opens, check the function names you would like to display on the schematic symbol. If no custom pin name is selected in the list, the default name will be shown. Note that the names of pins with custom names use a background color different from the component body color to distinguish such pins in the design space (this will not affect the schematic printouts). ![Example of a pop-up menu for a pin with custom pin names. Hover the cursor over the image to see this pin after selecting some custom names.](../../../reference-pics/SelectAlternatePinNames_AD22_5.webp?VersionId=vISz8BJA4xt9BAgUFwXme0WQHMvWdDKA)
Example of a pop-up menu for a pin with custom pin names. Hover the cursor over the image to see this pin after selecting some custom names. When a component placed on a schematic sheet is being updated from its source library, and pins of the component have custom naming defined on the schematic sheet only, updating will not remove the custom pin naming.
Show Full/Show Short - in Show Full the full extended pin names of all listed pins are displayed; in Show Short mode, the current pin name is displayed.
– when the button is enabled (the closed lock icon), the component pins cannot be edited in the schematic editor (but can in the schematic library editor). Disable this option to edit a component pin on the schematic sheet.
– click to display all hidden pins and pin properties (names and numbers), including those pins with their Show property disabled in the Component Pin Editor . Note that if you are working in the schematic library editor, the View » Show Hidden Pins option must also be enabled to display any hidden pins in the library editor.
– click to add a pin to the component. Configure the pin in the Properties panel, click and drag to position it.
– click to delete the selected pin(s) from the component.
– click to open the Component Pin Editor dialog . The dialog provides a convenient way of viewing/editing all pins for the component currently open in the schematic library editor, or the selected component (or part thereof) in the schematic editor.
**Generic Component Properties**
## Generic Components
[![Placing a Generic Component from the Components panel](../../../reference-pics/GenericComponents_AccessPlacement_AD21.webp?VersionId=2edQn5bqI7Ox5uANXcWeSelm40_5zwfA)](../../../reference-pics/GenericComponents_AccessPlacement_AD21.webp?VersionId=2edQn5bqI7Ox5uANXcWeSelm40_5zwfA)
Placing a Generic Component from the *Components* panel
When Altium Designer is [connected to a Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , the available Generic Components can be accessed from the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) where they are exposed when the **All** option is selected in the **Categories** pane – or from the top drop-down menu when the panel is in its compact mode. Click on the ![](../../../reference-pics/AD-But_Place.webp?VersionId=mXgdSFyQvEDfqvlVaFKl1KL61jcEkFRY) button within a Generic Component tile to attach the component to the cursor for placement in the active schematic. Selecting the tile itself will open that component type category in the *Components* panel.
## Generic Component Properties
[![](../../../reference-pics/GenericComponentDialogProperties_AD21.webp?VersionId=ZXrSc85aSM25taWvGJvRtnfNPNzT7nZ2)](../../../reference-pics/GenericComponentDialogProperties_AD21.webp?VersionId=ZXrSc85aSM25taWvGJvRtnfNPNzT7nZ2)
### General
Designator – enter the designator. Toggle the eye icon to show/hide the designator. Click the lock icon to lock/unlock the designator.
Comment – enter the name. Toggle the eye icon to show/hide the name.
Description – the generic component/part description.
 
 
R
e
p
l
a
c
e
 
–
 
s
e
l
e
c
t
 
t
h
e
 
R
e
p
l
a
c
e
 
b
u
t
t
o
n
 
w
h
e
n
 
a
 
d
e
s
i
g
n
 
h
a
s
 
p
r
o
g
r
e
s
s
e
d
 
t
o
 
t
h
e
 
p
o
i
n
t
 
w
h
e
r
e
 
a
 
G
e
n
e
r
i
c
 
C
o
m
p
o
n
e
n
t
 
c
a
n
 
b
e
 
r
e
p
l
a
c
e
d
 
w
i
t
h
 
a
 
s
p
e
c
i
f
i
c
 
p
h
y
s
i
c
a
l
 
c
o
m
p
o
n
e
n
t
 
u
s
i
n
g
 
t
h
e
 
R
e
p
l
a
c
e
 
C
o
m
p
o
n
e
n
t
 
d
i
a
l
o
g
 
.
### Location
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
 
–
 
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
 
–
 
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
Rotation – use the drop-down to select the rotation.
### Parameters
Grid – lists the Name and Value of the parameters associated with the currently selected component. Use the lock icon to lock/unlock a listed parameter. Parameter values can be manually entered, or selected from a drop-down menu list that offers values sourced from all the available components of that type. You may the eye icon to show/hide the parameter.
Font – click on the displayed font to change the font style.
Other – click to open a drop-down to change additional options:
 
 
S
h
o
w
 
P
a
r
a
m
e
t
e
r
 
N
a
m
e
 
–
 
e
n
a
b
l
e
 
t
o
 
s
h
o
w
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
n
a
m
e
.
 
 
A
l
l
o
w
 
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
a
t
i
o
n
 
w
i
t
h
 
D
a
t
a
b
a
s
e
 
–
 
e
n
a
b
l
e
 
t
o
 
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
 
w
i
t
h
 
t
h
e
 
d
a
t
a
b
a
s
e
.
 
T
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
 
u
s
e
d
 
t
o
 
c
o
n
t
r
o
l
 
i
f
 
t
h
e
 
c
o
m
m
e
n
t
 
c
a
n
 
b
e
 
u
p
d
a
t
e
d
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
s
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
 
e
n
a
b
l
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
 
a
l
l
o
w
 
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
a
t
i
o
n
 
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
 
l
i
b
r
a
r
y
/
d
a
t
a
b
a
s
e
.
 
Y
o
u
 
m
a
y
 
d
i
s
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
 
p
r
e
v
e
n
t
 
t
h
a
t
 
c
o
m
m
e
n
t
 
f
r
o
m
 
b
e
i
n
g
 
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
 
a
n
 
u
p
d
a
t
e
 
p
r
o
c
e
s
s
.
 
 
(
X
/
Y
)
 
–
 
e
n
t
e
r
 
t
h
e
 
X
 
a
n
d
 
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
s
.
 
 
R
o
t
a
t
i
o
n
 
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
 
r
o
t
a
t
i
o
n
.
 
 
A
u
t
o
p
o
s
i
t
i
o
n
 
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
 
a
u
t
o
-
p
o
s
i
t
i
o
n
i
n
g
,
 
m
e
a
n
i
n
g
 
t
h
a
t
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
i
s
 
p
o
s
i
t
i
o
n
e
d
 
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
 
e
v
e
r
y
 
t
i
m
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
 
c
o
m
p
o
n
e
n
t
 
i
s
 
r
o
t
a
t
e
d
.
 
D
i
s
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
 
k
e
e
p
 
t
h
e
 
p
a
r
a
m
e
t
e
r
 
p
o
s
i
t
i
o
n
 
t
o
 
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
h
e
n
 
i
t
 
i
s
 
r
o
t
a
t
e
d
.
**Designator**
![The Designator uniquely identifies each component in the design.](../../../reference-pics/Placed_Designator_SCH.webp?VersionId=eJyFMhOrN0tddkFohhay_7hLyBw699cy) The Designator uniquely identifies each component in the design.
## Summary
The designator field is a child parameter object of a schematic component (part). It is used to uniquely identify each placed part to distinguish it from all other parts placed in all the schematic sheets in the project.
## Availability and Placement
The designator is automatically placed when the parent component part object is placed. It is not a design object that you can directly place.
## Graphical Editing
The designator string can be edited graphically using what is known as *in-place* editing. To edit a designator string in place, select the designator by dragging your cursor around it, then hit enter.
![An example of in-place editing](../../../reference-pics/Designator_Gif_20_static.webp?VersionId=2QxD3ToapQ4DK6SmMOa020pG9NWEuzt0)
An example of in-place editing
Once editing is complete, press **Enter** or click away from the string to exit in-place editing mode.
## Non-Graphical Editing
There are two aspects to consider in relation to editing the designator: editing the value of the designator and editing the display properties of the designator.
Rather than manually editing each component designator, it is more practical to leave the assignment of the designators until the schematic is complete. After that, all designators can be logically assigned for the entire project using one of the Schematic Editor **Annotate** commands ( **Tools » Annotation** ) which offer full control for sheet-by-sheet positional annotation. For more information about annotation, see [Annotating the Components](/documentation/altium-designer/schematic/annotating-design-components) .
The designator (and comment) strings can be displayed in the schematic library editor then doubled-clicked on to edit the properties. The ![](../../../reference-pics/Enable_Icon_AD18.webp?VersionId=Rzw5w4OQk5phqbenCXfiCdrZTDZWlnX2) icon associated with the field in the *Properties* panel is used to show or hide the designator.
### Editing the Designator Value in the Schematic Editor
The designator can be defined in the schematic editor as the component is being placed or after the component has been placed on a schematic sheet in the *Properties panel* .
[![](../../../reference-pics/Component_Designator_20.webp?VersionId=1rogHmp2V4_UB58zRYMeG0rQERLfNtPn)](../../../reference-pics/Component_Designator_20.webp?VersionId=1rogHmp2V4_UB58zRYMeG0rQERLfNtPn)
To edit the designator during component placement, press the Tab key while the component is floating on the cursor. The Properties panel will open; enter the required designator string. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp?VersionId=q.68rFMAz07pW7h6mh2RVUkLJhjDgAEQ) ) to resume placement.
Continue to place components or press Esc to terminate placement.
Press the Spacebar to rotate the arc counterclockwise or Shift+Spacebar for clockwise rotation. The action can also be performed while dragging the object. Rotation is in increments of 90°.
To edit the designator after placement, double-click on the placed component to open the Properties panel where the designator can be edited.
### Editing the Designator Display Properties
The appearance of the designator string, which includes the font type, size, and color, can be configured on the [Schematic - Defaults](/documentation/altium-designer/preferences/schematic#defaults_sch) page of the *Preferences* dialog. These settings will apply unless overridden by settings defined in the component symbol in the Schematic Library Editor.
​ [![](../../../reference-pics/Pref_Designator_20.webp?VersionId=40RAMY7PXU5hyoqRrUMsUOVQvX3xPBOo)](../../../reference-pics/Pref_Designator_20.webp?VersionId=40RAMY7PXU5hyoqRrUMsUOVQvX3xPBOo)
### Fixing the Location of the Designator String
The default behavior of the Designator is to auto-position it as a component is rotated during placement. If this behavior is not required, turn off the **Autoposition** option in the *Preferences* dialog (refer to the previous image) either during symbol creation or after the component has been placed on a schematic sheet. Note that doing this sets this parameter to be classified as a *manual parameter* (meaning manually positioned parameter). Manual parameters are identified by a dot on the lower left corner of their selection box.
Control the display of manual parameter marker dots using the
Mark Manual Parameters
option on the
Schematic - Graphical Editing
page of the
Preferences
dialog.
## Notes
The Schematic Editor includes a simple auto-increment feature for the designator that can be used during the placement of multiple instances of the same part. To use this, press Tab while the first component is floating on the cursor and enter a suitable designator, for example R1 . Subsequent components will then be designated R2 , R3 , etc. Note that when you switch to placing a different component type you must again press Tab and enter a suitable designator prefix.
When placing multi-part components and the initial designator is assigned as just described, a part suffix will automatically be assigned, for example, U3A , U3B , etc. If the initial designator is not assigned, all parts will have the same suffix. This is resolved by the Schematic Editor's Annotation command. The part suffix can be alpha or numeric. Use the Alpha Numeric Suffix option on the Schematic - General page of the Preferences dialog to configure.
**Designator Properties**
![](../../../reference-pics/Designator_Prop_AD21.webp?VersionId=I9DZgcu_LmiqZCQGhavQLY_SXJ9_HCzc)
## Location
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
 
w
o
r
k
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
Rotation - use the drop-down to select the rotation.
## Properties
*Object* - displays the associated object.
Name - enable this field by clicking the visibility icon ( ![](../../../reference-pics/Disabled_Visibility_Icon_19.webp?VersionId=fJS1xU3UcTurF5ppyifS3hf9cFMaYwfJ) ) to add the prefix "Designator:" to the designator value itself. Doing so visually distinguishes and confirms that the text value is a designator within the schematic document.
Value - displays the designator name itself. Toggle the eye icon to show/hide the value.
 
 
A
u
t
o
p
o
s
i
t
i
o
n
 
-
 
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
 
a
u
t
o
-
p
o
s
i
t
i
o
n
i
n
g
,
 
m
e
a
n
i
n
g
 
t
h
a
t
 
t
h
e
 
t
e
x
t
 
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
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
p
o
s
i
t
i
o
n
 
a
s
 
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
 
i
s
 
m
o
v
e
d
 
a
n
d
 
r
o
t
a
t
e
d
.
 
 
L
o
c
k
 
P
a
r
a
m
e
t
e
r
 
-
 
c
h
e
c
k
 
t
o
 
l
o
c
k
 
t
h
e
 
p
a
r
a
m
e
t
e
r
,
 
w
h
i
c
h
 
p
r
e
v
e
n
t
s
 
t
h
e
 
v
a
l
u
e
 
f
r
o
m
 
b
e
i
n
g
 
e
d
i
t
e
d
 
f
r
o
m
 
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
 
o
r
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
.
 
 
A
l
l
o
w
 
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
a
t
i
o
n
 
w
i
t
h
 
D
a
t
a
b
a
s
e
 
-
 
e
n
a
b
l
e
 
t
o
 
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
 
w
i
t
h
 
t
h
e
 
d
a
t
a
b
a
s
e
.
 
T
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
 
u
s
e
d
 
t
o
 
c
o
n
t
r
o
l
 
i
f
 
t
h
e
 
c
o
m
m
e
n
t
 
c
a
n
 
b
e
 
u
p
d
a
t
e
d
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
s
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
 
e
n
a
b
l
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
 
a
l
l
o
w
 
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
a
t
i
o
n
 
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
 
l
i
b
r
a
r
y
/
d
a
t
a
b
a
s
e
.
 
Y
o
u
 
m
a
y
 
d
i
s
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
 
p
r
e
v
e
n
t
 
t
h
a
t
 
c
o
m
m
e
n
t
 
f
r
o
m
 
b
e
i
n
g
 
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
 
a
n
 
u
p
d
a
t
e
 
p
r
o
c
e
s
s
.
Font - use the controls to select the font, font size, font color, and add any desired special characteristics to the font, such as bold, italics, and underlines.
Justification - click the arrows to configure the justification of the text or circle to center.
Override Library Primitive ( Preferences dialog only) - enable this checkbox to override the primitive settings defined for the designator object in a library. Therefore, when a component is placed, it will adopt the primitive settings you have defined in the Preferences dialog, rather than those that have been defined for the component in the library.
**Comment**
![A Comment allows for displaying additional information for a component.](../../../reference-pics/Placed_Comment_SCH.webp?VersionId=n9MlOd8C6bKN6hXmrMrYoJ.BnroaU_D9) A Comment allows for displaying additional information for a component.
## Summary
The Comment field is a child parameter object of a schematic component (part). It displays additional information about the component.
Note that in addition to displaying the string that has been typed in, the Comment field can also display a user-defined or system parameter, using a technique known as Special Strings. Special Strings can also be concatenated, allowing multiple parameters to be displayed, and also include user-defined fixed strings.
Learn more about [Special Strings](/documentation/altium-designer/schematic/text-objects#special-strings) .
## Availability and Placement
The Comment is configured when the parent component part object is placed. It is not a design object that you can directly place.
## Graphical Editing
The Comment can be edited graphically using what is known as *in-place* editing. To edit a Comment in place, click once to select, pause for a second, then click a second time to enter edit mode.
[![Click once to select the string.](../../../reference-pics/Selected_Comment_SCH.webp?VersionId=8HxADW40TnxLxawHLQdiW6Dflw04JX.G)](../../../reference-pics/Selected_Comment_SCH.webp?VersionId=8HxADW40TnxLxawHLQdiW6Dflw04JX.G) Click once to select the string.
Once editing is complete, press **Enter** or click away from the string to exit in-place editing mode.
## Non-Graphical Editing
There are two aspects to consider in relation to editing the Comment: editing the value of the Comment and editing the display properties of the Comment.
### Editing the Comment in the Schematic Editor
The Comment can be defined in the schematic editor as the component is being placed or after the component has been placed on a schematic sheet in the **Comment** field of the *Properties* panel.
![](../../../reference-pics/Comment_Component_20.webp?VersionId=ltlr45Z8WjTaA7rOXNBbvy2HOZNUDGrR)
To edit the comment during component placement, press the Tab key while the component is floating on the cursor. The Properties panel will open; enter the required Comment. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp?VersionId=q.68rFMAz07pW7h6mh2RVUkLJhjDgAEQ) ) to resume component placement.
Continue to place components or press Esc to terminate placement.
To edit the Comment after placement, double-click on the placed component to open the Properties panel where the Comment can be edited.
### Editing the Comment Display Properties
The appearance of comments, which includes the font type, size, and color, can be configured on the [Schematic - Defaults](/documentation/altium-designer/preferences/schematic#defaults_sch) page of the *Preferences* dialog.
[![](../../../reference-pics/Comment_Pnl_20.webp?VersionId=00k1Pgpn_bInFyCn97AIWU9lSXUp6g_w)](../../../reference-pics/Comment_Pnl_20.webp?VersionId=00k1Pgpn_bInFyCn97AIWU9lSXUp6g_w)
### Fixing the Location of the Comment
The default behavior of the Comment is to auto-position it as a component is rotated during placement. If this behavior is not required, disable the **Autoposition** option in the *Preferences* dialog (refer to the previous image) either during symbol creation or after the component has been placed on a schematic sheet. Note that doing this sets this parameter to be classified as a *manual parameter* (meaning manually positioned parameter). Manual parameters are identified by a dot on the lower-left corner of their selection box.
Control the display of manual parameter marker dots using the
Mark Manual Parameters
option on the
Schematic - Graphical Editing
page of the
Preferences
dialog.
**Comment Properties**
![](../../../reference-pics/CommentProp_AD21.webp?VersionId=cc4Lu66N9o9cRAee_n10fg7thzz8Ftbw)
## Location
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
Rotation - use the drop-down to select the rotation. Choices are: 0 Degrees , 90 Degrees , 180 Degrees , and 270 Degrees .
## Properties
Component - displays the name of the associated component. Click the Component link to open the Part Properties panel , where you may edit component options, as well as the comment itself, which will be defined in the Comment field of that panel.
Name - enable this field by clicking the visibility icon ( ![](../../../reference-pics/Disabled_Visibility_Icon_19.webp?VersionId=fJS1xU3UcTurF5ppyifS3hf9cFMaYwfJ) ) to add the prefix "Comment:" to the comment value itself. Doing so visually distinguishes and confirms that the text value is a comment within the schematic document.
Value - displays the comment name itself. Toggle the ( ![](../../../reference-pics/Visibility_20.webp?VersionId=CITM1H.R4XPYi6WtQTG09k79bB8eOdwV) ) to show/hide the value.
 
 
A
u
t
o
p
o
s
i
t
i
o
n
 
-
 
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
 
a
u
t
o
-
p
o
s
i
t
i
o
n
i
n
g
,
 
m
e
a
n
i
n
g
 
t
h
a
t
 
t
h
e
 
t
e
x
t
 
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
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
p
o
s
i
t
i
o
n
 
a
s
 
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
 
i
s
 
m
o
v
e
d
 
a
n
d
 
r
o
t
a
t
e
d
.
 
 
L
o
c
k
 
P
a
r
a
m
e
t
e
r
 
-
 
c
h
e
c
k
 
t
o
 
l
o
c
k
 
t
h
e
 
p
a
r
a
m
e
t
e
r
,
 
w
h
i
c
h
 
p
r
e
v
e
n
t
s
 
t
h
e
 
v
a
l
u
e
 
f
r
o
m
 
b
e
i
n
g
 
e
d
i
t
e
d
 
f
r
o
m
 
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
 
o
r
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
.
 
 
A
l
l
o
w
 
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
a
t
i
o
n
 
w
i
t
h
 
D
a
t
a
b
a
s
e
 
-
 
e
n
a
b
l
e
 
t
o
 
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
 
w
i
t
h
 
t
h
e
 
d
a
t
a
b
a
s
e
.
 
T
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
 
u
s
e
d
 
t
o
 
c
o
n
t
r
o
l
 
i
f
 
t
h
e
 
c
o
m
m
e
n
t
 
c
a
n
 
b
e
 
u
p
d
a
t
e
d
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
 
e
n
a
b
l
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
 
a
l
l
o
w
 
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
a
t
i
o
n
 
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
 
l
i
b
r
a
r
y
/
d
a
t
a
b
a
s
e
.
 
Y
o
u
 
m
a
y
 
d
i
s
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
 
p
r
e
v
e
n
t
 
t
h
e
 
c
o
m
m
e
n
t
 
f
r
o
m
 
b
e
i
n
g
 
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
 
a
n
 
u
p
d
a
t
e
 
p
r
o
c
e
s
s
.
Font - use the controls to select the font, font size, font color, and add any desired special characteristics to the font, such as bold, italics, and underlines.
Justification - click the arrows to configure the justification of the text or circle to center.
Override Library Primitive ( Preferences dialog only) - enable this checkbox to override the primitive settings defined for the comment object in a library. Therefore, when a component is placed, it will adopt the primitive settings you have defined in the Preferences dialog, rather than those that have been defined for the component in the library.
## Updating and Replacing Components from a Library
Having initially placed components onto schematic sheets of a board design, there now needs to be some way of updating those component instances, with any changes to their linked source components in the applicable Workspace. In other words, a means by which to keep the design synchronized with the Workspace entities that it uses.
For example, a component may have been re-saved to the Workspace, perhaps reflecting a change to a child model. This results in a new revision of that component. The placed instance of that component is now using an older revision and you may want to update it to use the latest revision instead. Alternatively, you may have decided to use a different component altogether and simply need to change the existing component in the design for an alternate one.
This page outlines updating a component placed from your [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) . For information on how to update a component placed from a database or file-based library, refer to the [Updating Components from Database and File-based Libraries](/documentation/altium-designer/schematic/updating-components-database-file-based-libraries) page.
Components placed in a design project from your connected Workspaces can be locally changed (for example, parameters can be added, changed, or removed from the [Properties panel](/documentation/altium-designer/schematic/placed-components#part_properties) when a placed component is selected in the design space). If it is required that the placed component is matched to its counterpart in the Workspace library (in other words, if it is required to revert local changes), you can use the [Update From Library dialog](/documentation/altium-designer/schematic/updating-components-database-file-based-libraries#updating_schematic_components_from_libraries) ( **Tools » Update From Libraries** ).
There are various methods available by which to manage the components after initial placement into a design.
### Single Instance Component Change
Each placed component has a link back to the component revision in the Workspace. This information can be found on the Properties panel , when browsing the properties for the selected component.
[![Each placed instance of a component has a link back to the specific revision of that component in the Workspace.](../../../reference-pics/ManagingComponents-ServerLinkinPropsPanel_20_1.webp?VersionId=F25YRrsNhJkGMMpE35pjo6RXbO2fcmu_)](../../../reference-pics/ManagingComponents-ServerLinkinPropsPanel_20_1.webp?VersionId=F25YRrsNhJkGMMpE35pjo6RXbO2fcmu_) Each placed instance of a component has a link back to the specific revision of that component in the Workspace.
If there is a later revision of the existing component available, the entry for the revision status (on the
Properties
panel) will reflect this using the text
**Out of date**
, to the right of the current revision's lifecycle state. Note that if the lifecycle state has been marked as not being allowed for design (
Allowed to be used in designs
option disabled for it in the
State Properties dialog
), then the entry will instead show as
Inapplicable
.
At this lowest, individual component level, the placed instance can be:
Updated to the latest revision of the existing component, by clicking the button.
[![Example of updating the same component to its latest revision – hover over the image to see the result.](../../../reference-pics/ManagingComponents-UpdateExistingComponentEx1_20_1.webp?VersionId=85YQGOa5fysmwenfRfBOjPtnL7JC5pQW)](../../../reference-pics/ManagingComponents-UpdateExistingComponentEx1_20_1.webp?VersionId=85YQGOa5fysmwenfRfBOjPtnL7JC5pQW) Example of updating the same component to its latest revision – hover over the image to see the result.
Switched out for the latest revision of a different (a replacement) Workspace component or a file-based library component by clicking the ![](../../../reference-pics/DotDotDotButton.webp?VersionId=HDQJH9Svbce2rUT761nku.K1W5O8qvi4) button at the right of the **Design Item ID** field. The *Replace Component* dialog will open, presenting components in your connected Workspace and available file-based libraries. The current component is shown at the top of the list. Search for the replacement component required, select it, then click **OK** . [![Example of replacing the existing component with a different one (an alternate)](../../../reference-pics/ManagingComponents-ReplaceExistingComponentEx_20_1.webp?VersionId=EOZeZ.yf1sUp7LjVG8nSXZAh.CV.t5aj)](../../../reference-pics/ManagingComponents-ReplaceExistingComponentEx_20_1.webp?VersionId=EOZeZ.yf1sUp7LjVG8nSXZAh.CV.t5aj) Example of replacing the existing component with a different one (an alternate) The *Replace Component* dialog provides direct access to all available Workspace library components and file-based library components. The dialog offers full details of the selected component (Parameters, Models, Part Choices, Supplier data, etc.,), component comparison, and for [Workspace Library Components](/documentation/altium-designer/components-libraries#WSL) , a filter-based parametric search capability for specifying target component parameters. The *Replace Component* dialog can also be accessed from other places of Altium Designer when performing a component replacement operation, e.g. from an ActiveBOM document or the Item Manager dialog. Options and Controls of the Replace Component Dialog **Search** - use the search text box to manually search for a specific component. ![](../../../reference-pics/CategoriesExpansionbutton_AD20.webp?VersionId=vXZsTAr86Y.dyvKv_RGxPFeoe1v6bM.1) - click to expand or collapse the **Categories** pane - to show certain types of components, or to display all available components. Use the search bar underneath the **Categories** pane to manually search for a specific component category or available file-based component library. ![](../../../reference-pics/3lines.webp?VersionId=wHeAFmD33.oawxo3qhKda_JOJKQQ4RIV) - click to access a menu and select from: **File-based Libraries Preferences** - click to open the [Available File-based Libraries dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#AvailableLibraries) to add or remove libraries. **File-based Libraries Search** - click to open the [File-based Libraries Search dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#SearchLibraries) to search for libraries. **Refresh** - click to refresh the dialog. ![](../../../reference-pics/info.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA) - click to open/close the **Details** region of the dialog (described below). Filters When a category of Workspace components is selected, click the **Filters** icon ( ![](../../../reference-pics/AD-But_Filters.webp?VersionId=7X80Ga0BYIMVkFKrNJ9LFaVPt7x16PG6) ) to open the **Filters** region, where you can further filter the categories that are selected in the **Components** list. The panel **Filters** options can be tailored your needs by selecting particular parameter types as **Favorites** , which then shift to the top of the list for the current component Category. Hover to the right of a parameter filter’s name and click the ( ![](../../../reference-pics/Star_Favorite_AD191.webp) ) icon to set the filter as a Favorite. Favorite filter settings apply to and are saved for individual component **Categories** . Components **Name** - the name of the component. **Description** - the description of each component. **Footprint** - the footprint of the component. **Results** - lists the total number of components found/listed in the search. Details Click ![](../../../reference-pics/info.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA) to display the **Details** region for the selected component. **Component Revision ID** - lists the Revision ID and price of a given component. Click the Revision ID to open the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) for further information regarding a component. **References** - click to open reference information in a web browser for the component. Use the drop-down to access the **Manufacturer URL** or **Datasheet** . **Place** - click to place the selected component on a schematic document. *Component information* - lists relevant information about the component, including manufacturer, release date, and descriptive information. Click the **Show More** link to view all information; click **Show Less** to collapse the information. **Models** - expand to view the provided models. Use the available links to display various parts of a single model. **References** - expand to access the **Manufacturer URL** , **Datasheet** , and **Package Specification** . **Part Choices** - expand to view the part choices. A name, price, and description is provided. The Datasheet of the component also will be listed. **Where Used** - expand to view the projects that utilize the component. Right-Click Menu **Find Similar Components** - click to open the [Find Similar Components dialog](/documentation/altium-designer/schematic/searching-placing-components#find_similar_components_dlg) , where you may search for several other components with similar characteristics. **Place <component>** - click to place the component in the appropriate document. **Edit** - click to open the selected component's Component Library Documents. **Navigate to <revision>** - click to open the selected component within the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) . **Operations** - hover to access the ability to **Submit Request** , **Create** , **Download** , **Clone** , **Change Component Type** , **Create / Edit PCL** , and **Full Item History** . **Refresh** - click to refresh to view recent updates or edits. You may also refresh by using the **F5** shortcut. **Library Report** - when a file-based library is selected in the **Categories** pane, click to access the [Library Report Settings](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#library_report) dialog, in which you can use the provided co ntrols to configure a library report.
### Effecting Batch Component Changes – the Item Manager
*Related page:* [Managing Content with the Item Manager](/documentation/altium-designer/schematic/item-manager)
Individual component change is great, however, it soon becomes tiresome when dealing with a more sizable number of components. For this, you need a single, centralized place from which to effect multiple changes in a batch-like manner. Enter the [Item Manager](/documentation/altium-designer/schematic/item-manager) ( **Tools » Item Manager** ).
The *Item Manager* is 'command-central' for synchronizing Workspace design entities – placed on schematic sheets – with the source content they are linked to in a Workspace. It automatically detects and lists all components, flagging if they are Workspace entities or not, and then compares the Item-Revision of each Workspace component on the schematics against the available revisions of that component in the Workspace. For each entity, information about the current linked Item is given, in terms of revision, lifecycle state, and the source Workspace in which it resides.
The automated comparison of revisions for Workspace content flags any that is out of date. That can then be selected and prepared for update to the latest revision with minimal effort. For more detail, see
Detecting when Updates are Required
.
You have full control over which of these Workspace entities to update, and how. For example:
Select an individual entry and update it to use the latest revision of the linked Item, or choose to use the latest revision of a completely different Item.
Select a group of entries that utilize the same linked Item and either update them to the latest revision of that Item, or choose to use the latest revision of a completely different Item.
All proposed changes are reflected in the manager.
Once changes have been set up as required, generate an Engineering Change Order (ECO) and browse the actions that will be taken to implement those changes. Disable any actions if required – you are always in the driving seat! When ready, execute the ECO and the changes will be affected. Fast and efficient, your placed Workspace content is managed with simplistic ease.
If you're confident in the changes you are making, you can use the
Item Manager's
Apply ECO
feature – effecting the changes quietly, without popping the
Engineering Change Order
dialog.
The following examples illustrate use of the *Item Manager* :
To update multiple components to use the latest revision of the existing Workspace component.
[![Update a group of out-of-date components to their latest revisions.](../../../reference-pics/ManagingComponents-UpdateExistingComponentswithItemManagerEx_20_1.webp?VersionId=UahJ0JCFC6p9JVkpK16I_syrbrLuwqES)](../../../reference-pics/ManagingComponents-UpdateExistingComponentswithItemManagerEx_20_1.webp?VersionId=UahJ0JCFC6p9JVkpK16I_syrbrLuwqES)
Update a group of out-of-date components to their latest revisions.
To change a couple of components for the latest revision of a different Workspace component – chosen through the Replace Component dialog .
[![Replace one or more components with a different Workspace component.](../../../reference-pics/ManagingComponents-ReplaceExistingComponentswithItemManagerEx_20_1.webp?VersionId=2tgX86jKugKs5hkCDY3jrE81nGrXgTl7)](../../../reference-pics/ManagingComponents-ReplaceExistingComponentswithItemManagerEx_20_1.webp?VersionId=2tgX86jKugKs5hkCDY3jrE81nGrXgTl7)
Replace one or more components with a different Workspace component.
Not only can the *Item Manager* be used to keep your components in your designs in sync with changes to the source content in the connected Workspace(s), it is also a powerful tool to aid in the migration of your existing board designs – from using local design items to using Workspace design content. Once you have migrated your design components to a Workspace, and any schematic sheets (device sheets), you use the *Item Manager* to 'replace' the existing components and sheet symbols with their newly migrated Workspace incarnations. In other words, the components remain the same, from the design perspective, but the source of those components changes.
Powerful auto-matching capabilities enable you to quickly match local components and sheet symbols to Items in the Workspace.
### Changing a Component from a BomDoc
It's not uncommon to identify an issue with a component when the BomDoc is being checked and made ready for ordering the parts. For example, the designer may have forgotten to finalize the selection of a component, or a component has gone EOL and the designer wants to explore the price and availability of potential replacements. While you could resolve this by returning to the schematic and editing the component, selecting a suitable part, then refreshing the BomDoc, [ActiveBOM](/documentation/altium-designer/activebom) supports performing this directly from within the BomDoc – then pushing that change back to the schematic via an Engineering Change Order.
From within the BomDoc, right-click on the selected component(s) and select the **Operations » Change <ComponentName>** command. The Replace Component dialog will open, from where the replacement component can be searched for. After finding the desired replacement component select it, then click **OK** . The *Engineering Change Order* dialog will open, detailing the changes needed to synchronize the schematic with the BomDoc.
[![Example of component replacement directly from within a BomDoc.](../../../reference-pics/ManagingComponents-ReplaceExistingComponentthroughBomDocEx_20_1.webp?VersionId=i0zgKlnWUSk7JiIXE_ftQlYZYxQTUxsm)](../../../reference-pics/ManagingComponents-ReplaceExistingComponentthroughBomDocEx_20_1.webp?VersionId=i0zgKlnWUSk7JiIXE_ftQlYZYxQTUxsm)
Example of component replacement directly from within a BomDoc.
The replace component feature searches for a new component in the currently active Workspace.
If the component change also affects the board design, an update to the PCB should also be performed from the schematic.
The Replace Component dialog has a similar layout and shares many of the features with the Components panel .
### Replacing a Generic Component
When a design has progressed to the point where a Generic Component can be replaced with a specific physical component, invoke the Replace Component dialog by selecting the ![](../../../reference-pics/AD-But_ReplaceComp.webp?VersionId=naF5N9.1kHaBuSzK_po3ORI4JBlbdDk_) button in the *Properties* panel. Note this also can be done from the [Item Manager](/documentation/altium-designer/schematic/item-manager) or through the project's [ActiveBOM document](/documentation/altium-designer/activebom) .
Parameter values that have been applied to the Generic Component (here, power and resistance values) are automatically used as search terms in the *Replace Generic Component* dialog, allowing you to choose a suitable replacement component from the filtered results – in the example case here, two component entries fit the search criteria.
| ❯ ❮ 1 Javascript ID: GenericComponents_Replace_AD23 |
|---|
| Replacing a Generic Component through the Properties panel. Replacing a Generic Component through the Properties panel. |
Note that the component replacement logic also supports multiple selections. When a number of generic components are selected for replacement via the
Properties
panel, the manufacturer component chosen in the
Replace Generic Component
dialog will replace all of those selected components.
## Managing Footprints Across the Entire Design
Altium Designer's Schematic Editor includes a powerful *Footprint Manager* . Launched from the Schematic Editor's Tools menu ( **Tools » Footprint Manager** ), the *Footprint Manager* lets you review all the footprints associated with every component in the entire project. Multi-select support makes it easy to edit the footprint assignment for multiple components, change how the footprint is linked, or change the current footprint assignment for components that have multiple footprints assigned. The *Footprint Manager* facilitates reviewing and detecting problems with footprint assignments across the entire design, particularly useful when you are working on a legacy design or one from another organization. Design changes are applied through the ECO system, updating both the schematic and the PCB if required.
[![](../../../reference-pics/Managing_Footprints.webp?VersionId=MU.7sCgwzoevG2cqGaO0T0kPCZhIqr4U)](../../../reference-pics/Managing_Footprints.webp?VersionId=MU.7sCgwzoevG2cqGaO0T0kPCZhIqr4U)
The *Footprint Manager* dialog presents a list of all components across all source design schematics in the active project. Use the controls available on the right-hand side of the dialog to manage the footprints available to, and in current use by, the design's components. Features include:
Ability to add, edit, and remove footprint models for one or more selected components.
Copy footprints between components.
Changing current footprint assignment (the footprint that will currently be used to represent a component in the PCB domain, from multiple that may be available to that component).
Footprint validation - to ensure that footprint models are truly available, and especially those set to be the current model.
Once all changes to footprint model assignments have been made as required, those changes are then implemented through a standard Engineering Change Order (ECO). To do this, simply click on the **Accept Changes (Create ECO)** button, at the bottom-right of the *Footprint Manager* dialog.
For a design containing device sheets, the components on those sheets will only be listed provided the sheets are not marked as being Read-only. Toggle the Read-only state for device sheets in projects from the
Data Management - Device Sheets page
of the
Preferences
dialog.
If the design has been captured using a range of libraries and the footprints have been manually attached or edited, it is imperative that a careful review of all footprint data is undertaken. The
Footprint Manager
can be used to help rationalize footprints across the design, but some level of sanity checking will also be required. There is no way for the system to catch design errors, such as specifying a 20W resistor onto a 0603 footprint. These all need to be reviewed carefully, and recognize that footprint names can vary across component suppliers. Do not assume anything!
**Options and Controls of the Footprint Manager Dialog**
### Component List
This is a list of all components from the schematic sheets of the currently focused PCB design project. Information includes:
Designator
Comment
Current Footprint
Design Item ID
Part Count
Sheet Name
​
Click a component in this list to review its footprints in the list on the right. You can add, remove or edit footprints for the selected component.
To group the list, drag a column header to the area above the list where specified. The information will be grouped into a concise listing for easier readability. Click +/- to expand/contract grouped items.
Select All is available from the right-click menu to quickly select all components in the list.
### View and Edit Footprints
This is a list of footprints associated with the selected component on the **Component List** . Use the controls at the bottom of the region or the right-click menu commands to manipulate the footprints in the list.
Click on a footprint to see a graphical view of that footprint in the region below.
Note that the Add , Remove and Edit commands/buttons are not available when a Workspace component is selected. Learn more about Workspace Components .
#### Right-click Menu
**Add** - click to open the [PCB Model dialog](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#adding_models_to_the_schematic_component) to choose a new footprint model to add for the highlighted schematic component. Not available when a managed component is selected.
**Remove** - click to remove the selected footprint. Not available when a managed component is selected.
**Edit Footprint** - click to open the [PCB Model dialog](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#adding_models_to_the_schematic_component) . The *PCB Model* dialog defines which footprint model is linked to the schematic component, and in which libraries the schematic editor can look for the footprint. Not available when a managed component is selected.
**Validate Footprint Paths** - click to confirm that the highlighted footprint can be found in the allowed location. If the footprint cannot be found, `Not Validated` appears in the **Found In** field. If the footprint is validated, a full path to this footprint is displayed.
**Change PCB Library** - click to open the *Edit PCB Library* dialog to change the PCB library of the selected footprint. This dialog is a simpler version of the *PCB Model* dialog, giving access to the **PCB Library** options to define where the software can look for footprint models. ![The Edit PCB Library dialog](../../../reference-pics/EditPCBLib19.0.webp?VersionId=NL17WllaIe_ZudCGPfX8q.dZdFKuNJ5F)
The *Edit PCB Library* dialog
 
 
A
n
y
 
-
 
s
e
a
r
c
h
e
s
 
a
l
l
 
a
v
a
i
l
a
b
l
e
 
l
i
b
r
a
r
i
e
s
 
f
o
r
 
a
 
m
a
t
c
h
i
n
g
 
m
o
d
e
l
.
 
 
L
i
b
r
a
r
y
 
n
a
m
e
 
-
 
o
n
l
y
 
s
e
a
r
c
h
e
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
 
l
i
b
r
a
r
i
e
s
 
o
f
 
t
h
i
s
 
n
a
m
e
 
f
o
r
 
a
 
m
a
t
c
h
i
n
g
 
m
o
d
e
l
.
 
 
L
i
b
r
a
r
y
 
p
a
t
h
 
-
 
o
n
l
y
 
s
e
a
r
c
h
e
s
 
a
 
l
i
b
r
a
r
y
 
o
f
 
t
h
i
s
 
n
a
m
e
,
 
i
n
 
t
h
i
s
 
l
o
c
a
t
i
o
n
,
 
f
o
r
 
a
 
m
a
t
c
h
i
n
g
 
m
o
d
e
l
.
 
E
i
t
h
e
r
 
t
y
p
e
 
t
h
e
 
p
a
t
h
 
a
n
d
 
l
i
b
r
a
r
y
 
n
a
m
e
 
m
a
n
u
a
l
l
y
,
 
o
r
 
c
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
 
o
p
e
n
 
t
h
e
 
W
i
n
d
o
w
s
 
O
p
e
n
 
d
i
a
l
o
g
,
 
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
 
u
s
e
 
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
 
l
i
b
r
a
r
y
.
 
 
U
s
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
 
f
r
o
m
 
s
o
u
r
c
e
 
i
n
t
e
g
r
a
t
e
d
 
l
i
b
r
a
r
y
,
 
d
a
t
a
b
a
s
e
 
l
i
b
r
a
r
y
,
 
o
r
 
s
e
r
v
e
r
 
-
 
o
n
l
y
 
s
e
a
r
c
h
e
s
 
f
o
r
 
t
h
e
 
m
o
d
e
l
 
i
n
 
t
h
e
 
i
n
t
e
g
r
a
t
e
d
 
l
i
b
r
a
r
y
/
d
a
t
a
b
a
s
e
 
l
i
b
r
a
r
y
/
s
e
r
v
e
r
 
t
h
a
t
 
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
a
s
 
p
l
a
c
e
d
 
f
r
o
m
.
 
T
h
e
 
i
n
t
e
g
r
a
t
e
d
 
l
i
b
r
a
r
y
 
o
r
 
d
a
t
a
b
a
s
e
 
l
i
b
r
a
r
y
 
m
u
s
t
 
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
 
o
r
,
 
f
o
r
 
a
 
s
e
r
v
e
r
,
 
y
o
u
 
m
u
s
t
 
b
e
 
c
o
n
n
e
c
t
e
d
 
t
o
 
t
h
a
t
 
s
e
r
v
e
r
.
**Copy** - click to copy the details of the currently selected footprint.
**Paste** - click to paste (add) the copied footprint details to the currently selected schematic component.
**Select All** - click to select all footprints currently visible in the **View and Edit Footprints** list.
**Set As Current** - click to set the selected footprint as the current footprint (denoted by a ![](../../../reference-pics/Save%20checkmark.webp?VersionId=4tBhP3n6hXn2vtAKfxH2g9B_vBWB6Z.v) in the **Current** column).
**Add to All Parts** - click to add the selected footprint to all other Parts in the same schematic component (command only available if the selected component is a multi-part component, and one or more of the Parts in the component do not have this footprint specified).
### Additional Controls
**Menu** - click to view a menu with the same controls as the right-click menu above.
**Add, Remove, Edit, Validate** - these buttons perform the same functions as the menu entries described above.
**Accept Changes (Create ECO)** - click to accept the changes to schematic components and their linked footprint models and execute the *Engineering Change Order* dialog. With the ECO dialog, you can validate and execute the changes after reviewing the modifications made to the footprint values for the corresponding schematic components.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.