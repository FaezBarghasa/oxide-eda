# Defining Design Requirements Using the Constraint Manager

_Source: https://www.altium.com/documentation/altium-designer/sch-pcb/constraint-manager_

**Do I have the Constraint Manager?**
The Constraint Manager is available in a PCB design project only if the **Constraint Management** option was enabled in the [Create Project dialog](/documentation/altium-designer/creating-projects-documents#Creating_a_New_Project_Using_the_Create_Project_Dialog) when this project was created. Note that: When the `System.ConstraintManager` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) , the **Constraint Management** option is enabled in the *Create Project* dialog by default.
 
 
I
f
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
w
a
s
 
e
n
a
b
l
e
d
 
f
o
r
 
t
h
e
 
P
C
B
 
p
r
o
j
e
c
t
,
 
t
h
e
 
[
P
C
B
 
R
u
l
e
 
a
n
d
 
C
o
n
s
t
r
a
i
n
t
s
 
E
d
i
t
o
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
e
f
i
n
i
n
g
-
s
c
o
p
i
n
g
-
m
a
n
a
g
i
n
g
-
d
e
s
i
g
n
-
r
u
l
e
s
#
d
e
f
i
n
i
n
g
_
a
n
d
_
m
a
n
a
g
i
n
g
_
d
e
s
i
g
n
_
r
u
l
e
s
)
 
(
 
*
*
D
e
s
i
g
n
 
»
 
R
u
l
e
s
*
*
 
)
 
i
s
 
*
*
n
o
t
*
*
 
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
 
P
C
B
 
e
d
i
t
o
r
.
 
 
I
f
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
w
a
s
 
*
*
n
o
t
*
*
 
e
n
a
b
l
e
d
 
f
o
r
 
t
h
e
 
P
C
B
 
p
r
o
j
e
c
t
,
 
o
n
l
y
 
t
h
e
 
p
r
e
v
i
o
u
s
 
a
p
p
r
o
a
c
h
e
s
 
t
o
 
d
e
f
i
n
e
 
d
e
s
i
g
n
 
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
s
 
(
u
s
e
 
o
f
 
[
d
e
s
i
g
n
 
d
i
r
e
c
t
i
v
e
s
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
s
c
h
e
m
a
t
i
c
/
d
i
r
e
c
t
i
v
e
s
#
p
c
b
_
r
e
l
a
t
e
d
_
d
i
r
e
c
t
i
v
e
s
)
 
a
n
d
 
t
h
e
 
*
P
C
B
 
R
u
l
e
 
a
n
d
 
C
o
n
s
t
r
a
i
n
t
s
 
E
d
i
t
o
r
*
 
d
i
a
l
o
g
)
 
c
a
n
 
b
e
 
u
s
e
d
.
To quickly check which approach to defining design constraints is used in the current PCB project, check if the **Design » Constraint Manager** command is available in the main menus of the Schematic or PCB editor when a schematic/PCB document of the project is opened. If the command is there, the Constraint Manager is used for this project. Otherwise, the *PCB Rule and Constraints Editor* dialog ( **Design » Rules** in the PCB editor) is used for this project.
If a PCB project uses the previous rules management system, you can perform migration to the Constraint Manager – learn more .
If the Constraint Manager was enabled for the PCB project, the Constraint Manager will present in **View Only** mode when opened by a user with no access to the functionality. In this case, the user will have the ability to see, but not modify, defined constraints. The message at the top of the Constraint Manager notifies you when the Constraint Manager is in **View Only** mode ( ![](../../../reference-pics/ConstraintManager_ViewOnly_AD26_4.webp?s7260d1771848048613) ).
The Constraint Manager is a document-based, spreadsheet-like user interface that allows you to view, create, and manage the design constraints used for your PCB designs.
[![](../../../reference-pics/ConstaintManager_AD26_4.webp?s42410d1753434666794)](../../../reference-pics/ConstaintManager_AD26_4.webp?s42410d1753434666794)
Some of the advantages of using the Constraint Manager, especially for complex designs with many nets, classes, etc., are:
Availability at the project level that makes the access to the design constraint management similar from both schematic capture and PCB design domains.
A shift from query-based rule scoping to an applied object type matching simplifies constraint rule creation.
Use of constraint sets to expedite the process of defining the constraints.
Rule priority is automatic based on the natural hierarchy of design objects.
Using a document-based presentation interface rather than a dialog means that the schematic and PCB editor and its associated functions remain active and accessible.
## Accessing the Constraint Manager
The Constraint Manager is accessed by selecting the **Design » Constraint Manager** command from the main menus of the schematic or PCB editor.
Is the **Constraint Manager** command not in the **Design** menu? Check if you have the Constraint Manager available – learn more .
![Access the Constraint Manager from the schematic editor](../../../reference-pics/CM_DesignMenu_24_8.webp)
Access the Constraint Manager from the schematic editor
![Access the Constraint Manager from the PCB editor](../../../reference-pics/ConstaintManager_Access_PCB_AD24.webp)
Access the Constraint Manager from the PCB editor
The document tabs of the Constraint Manager relate to how it was accessed as shown in the following image.
![](../../../reference-pics/CM_DistinguishIcons_25_5.webp?s3640d1741038836219)
## Constraint Types
Using the buttons at the top left of the Constraint Manager, you can switch between its views to define different constraint types.
[![](../../../reference-pics/ConstaintManager_Views_Clearances_AD26_4.webp?s27636d1753436238551)](../../../reference-pics/ConstaintManager_Views_Clearances_AD26_4.webp?s27636d1753436238551)
**Clearances** – a matrix that allows defining electrical clearances between classes of nets and/or differential pairs.
[![](../../../reference-pics/ConstaintManager_Views_Physical_AD26_4.webp?s14074d1753436657279)](../../../reference-pics/ConstaintManager_Views_Physical_AD26_4.webp?s14074d1753436657279)
**Physical** – a list of nets, differential pairs, xNets and their classes where you can define physical constraints for the design: widths of conductors, the gap in differential pairs, etc. When the Constraint Manager is accessed from the PCB, [rooms](/documentation/altium-designer/pcb/rooms) currently defined in the PCB document are listed here, and you can define physical constraints for the rooms.
[![](../../../reference-pics/ConstaintManager_Views_Electrical_AD26_4.webp?s16670d1753436757719)](../../../reference-pics/ConstaintManager_Views_Electrical_AD26_4.webp?s16670d1753436757719)
**Electrical** – a list of nets, xNets, and net and xNet classes, where you can define electrical constraints for the design: topology, impedance, etc. Differential pairs and xSignals are also listed on their dedicated tabs.
When the Constraint Manager is accessed from the PCB editor, an additional **All Rules** view is available. This is a rule-oriented view of the design constraints, a list of all rules in the PCB design where you can create custom rules based on queries – learn more .
Notes on working with the Constraint Manager:
Use the **Units** option in the *Properties* panel (or the corresponding options in the **Tools » Measurement Units** sub-menu in the main menus; shortcut: `Ctrl+Q` ) to switch between the measurement units ( **mm** or **mils** ) in which the values are shown in the Constraint Manager grid area.
Use the **Show Default Values** option in the *Properties* panel (or the corresponding option in the **View** main menu or the **View Options** sub-menu of the grid area's right-click menu) to toggle the visibility of default values (e.g., values inherited from a net class or differential pair) in the Constraint Manager. When shown, these default values are displayed in the Constraint Manager grid area in grey. Custom values are displayed in the Constraint Manager grid area in white.
When in the **Physical** or **Electrical** view, use the **Show Only Object Custom Values** option in the *Properties* panel (or the corresponding option in the **View** main menu or the **View Options** sub-menu of the grid area's right-click menu) to toggle the visibility of object entries with the default values (effectively, to filter out entries with default values when the option is enabled).
Copying and pasting values from/to cells is supported – use the commands of the **Copy/Paste Values** sub-menu from the context menu or the `Ctrl+C` and `Ctrl+V` shortcuts.
Use the **Search** field at the top-right of the Constraint Manager to filter the list of objects by entering a search string. Click the ![](../../../reference-pics/Dlg_OpenProject_RemoveSearch_AD24_1.webp) icon at the right of the **Search** bar to remove the currently defined search string.
Use the **Comment** field at the bottom of the Constraint Manager when a cell for a constraint/rule is selected to add a comment to this constraint/rule, for example, a meaningful description of what it is being used for ( ![](../../../reference-pics/CM_Comments_AD26_4.webp?s13740d1771849546720) ). When the lower part of the Constraint Manager allows defining constraints for different rules, you can define an individual comment to each of them by switching the current rule using the **Rule** drop-down ( ![](../../../reference-pics/CM_Comments_Multiple_AD26_4.webp?s17032d1734597570977) ).
A save action must be performed in the Constraint Manager before changes are reflected in the design. Use the **File » Save** (when the Constraint Manager is accessed from the schematic) or **File » Save to PCB** (when the Constraint Manager is accessed from the PCB) command from the main menus of the Constraint Manager or the `Ctrl+S` shortcut to do this.
On first save of the Constraint Manager when accessed from the schematic side, the schematic constraints document ( `Constraints.xml` ) is added to the project and made available through the *Projects* panel (in the **Settings/Constraints** sub-folder – ![](../../../reference-pics/CM_Pnl_Projects_ConstraintsFile_AD25_4.webp?s7220d1739962809764) ). In addition, constraints data in the document is reloaded/refreshed after updating the project from the connected Workspace.
If there are any changes in the schematic design or in the PCB layer stack (changes affected layers and/or impedance profiles), click the ![](../../../reference-pics/CM_Btn_Refresh_AD24_10.webp) button at the top of the Constraint Manager (accessed from the respective editor) to reflect these changes in the Constraint Manager. Clicking this button also allows you to import directives from schematics to the Constraint Manager – learn more . If you have changes in the Constraint Manager not saved yet, a dialog that warns you that these changes will be lost appears for confirmation. If changes to the impedance profile are made in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) , clicking ![](../../../reference-pics/CM_Btn_Refresh_AD24_10.webp) in the Constraint Manager will only update the **Preferred Width** value in the corresponding rule, and not its **Min Width** and **Max Width** (where applicable) values. An incorrect constraint definition is highlighted by the width values becoming red in the top grid of the **Physical** view. You should view and update/adjust these values as necessary. A save action must also be performed in the Constraint Manager before these changes are reflected in the design and available for routing.
The following global options are available in the **Clearances Settings** region of the *Properties* panel from the **Clearances** and **Physical** views when the Constraint Manager is accessed from either the schematic or PCB:
 
 
*
*
I
g
n
o
r
e
 
P
a
d
 
t
o
 
P
a
d
 
c
l
e
a
r
a
n
c
e
s
 
w
i
t
h
i
n
 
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
*
*
 
–
 
u
s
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
p
p
l
y
 
t
h
e
 
s
e
t
t
i
n
g
 
t
o
 
a
l
l
 
d
e
f
i
n
e
d
 
c
l
e
a
r
a
n
c
e
 
r
u
l
e
s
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
p
e
c
i
f
y
 
w
h
e
t
h
e
r
 
c
l
e
a
r
a
n
c
e
s
 
b
e
t
w
e
e
n
 
p
a
d
s
 
i
n
 
t
h
e
 
s
a
m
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
r
e
 
i
g
n
o
r
e
d
.
 
 
*
*
A
p
p
l
y
 
z
e
r
o
 
K
e
e
p
o
u
t
 
c
l
e
a
r
a
n
c
e
*
*
 
–
 
w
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
 
e
n
a
b
l
e
d
,
 
a
 
d
e
f
a
u
l
t
 
c
l
e
a
r
a
n
c
e
 
r
u
l
e
 
i
s
 
a
p
p
l
i
e
d
,
 
w
i
t
h
 
a
 
g
a
p
 
o
f
 
‘
0
’
,
 
b
e
t
w
e
e
n
 
a
 
k
e
e
p
o
u
t
 
a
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
 
r
u
l
e
 
i
s
 
n
o
t
 
v
i
s
i
b
l
e
 
o
n
 
a
n
y
 
o
f
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
v
i
e
w
s
 
a
n
d
,
 
t
h
e
r
e
f
o
r
e
,
 
c
a
n
n
o
t
 
b
e
 
m
o
d
i
f
i
e
d
.
 
I
f
 
d
i
s
a
b
l
e
d
,
 
t
h
e
 
r
e
g
u
l
a
r
 
c
l
e
a
r
a
n
c
e
 
m
a
t
r
i
x
 
v
a
l
u
e
s
 
w
i
l
l
 
b
e
 
f
o
l
l
o
w
e
d
.
You can quickly undo or redo changes made in the Constraint Manager by using ![](../../../reference-pics/CM_Undo_Redo.webp?s424d1744912732333) in the upper left of the design space or using **Edit » Undo/Redo** from the main menus and is available in most areas including rules, scopes and constraint sets. As in other areas of the software, the icons/commands are only available if an action (for undo) or undo action (for redo) has been performed.
### Working with the Clearance Matrix
By default, the clearance matrix in the **Clearances** view of the Constraint Manager includes a single **All Net Classes** to **All Net Classes** entry with which you can define a default clearance value between any nets in the design. Use the **Add** control at the top left of the matrix (or right-click any cell in the clearance matrix and use the **Add** command from the context menu) to show a pop-up with a list of currently defined net and differential pair classes. Select one or more required classes (multiple class entries can be selected using the `Shift+Click` or `Ctrl+Click` technique) and click the **Add** button. A row and a column for each selected class will be added to the matrix.
![](../../../reference-pics/ConstaintManager_Clearances_AddClass_AD26_4.webp)
Click a cell where the row and column of two classes intersect to select it and show the detailed clearance settings at the lower part of the Constraint Manager, where you can define specific clearance values between different objects and on different layers.
[![](../../../reference-pics/ConstaintManager_Clearances_SelectCell_AD26_4.webp?s27922d1753439458120)](../../../reference-pics/ConstaintManager_Clearances_SelectCell_AD26_4.webp?s27922d1753439458120)
Use the **Clearance** field in the lower part to enter the required value that will be applied to all object pairings and all layers for this class pair. Alternatively, double-click a cell in the matrix in the upper part to directly enter the required value.
Enter the required clearance values for specific object pairs in the table. Note that the cell in the clearance matrix shows the range of minimum and maximum values defined in the table.
[![](../../../reference-pics/ConstaintManager_Clearances_Range_AD26_4.webp?s30344d1753439563988)](../../../reference-pics/ConstaintManager_Clearances_Range_AD26_4.webp?s30344d1753439563988)
Multi-editing within a selected row/column is supported in the detailed clearance settings. Click the header of a row or column to select it, type the required value, and press `Enter` or click to apply this value to all cells of the row/column.
Note that if you change a track-to-primitive value, that same clearance will be applied to text-to-primitive.
Notes on working with the **Clearances** view:
Entering a value into a cell in the clearance matrix or into the **Clearance** field will automatically apply that value to all of the fields in the grid region in the lower part of the Constraint Manager when a cell in the clearance matrix is selected. You only need to edit in the grid region when you need to define a clearance based on the object type.
In the detailed clearance settings at the lower part of the Constraint Manager, you can also enable the **Creepage** constraint for the selected classes and define the creepage value ( ![](../../../reference-pics/ConstaintManager_Clearances_Creepage_AD26_4.webp?s26664d1753440041689) ). This constraint tests the creepage distance between the targeted signals across the board surface through unplated holes, cutouts, and around the board edge.
In the detailed clearance settings at the lower part of the Constraint Manager, you can also enable the **Z-Axis Clearance** constraint for the selected classes and define the Z-axis clearance value ( ![](../../../reference-pics/ConstaintManager_Clearances_ZAC_AD26_4.webp?s26680d1753440127013) ). This constraint is used to check the minimum clearances between primitives on different copper layers. This feature is in Open Beta and available when the `PCB.Rules.ZAxisClearanceRule` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
To reset the clearance value for a specific object pair (for example, a **Track** to **Track** pair) to its default (i.e., to the value defined for the **All Net Classes** to **All Net Classes** entry), select its cell in the bottom table and press the `Delete` key or right-click the cell and select the **Reset to Default** command from the context menu.
To reset the clearance value for all object pairs of a specific entry in the clearance matrix (for example, a net class and another net class entry) to their defaults, right-click the corresponding cell in the clearance matrix and select the **Remove Rule** command from the context menu.
To remove a class from the clearance matrix, right-click any cell in the row for this class in the clearance matrix and select the **Remove Scope** command from the context menu.
When a class-to-class clearance is set in the Constraint Manager, you can examine relevant net classes of objects in the PCB document design space using the *Applicable Binary Rules* dialog. The dialog is accessed in the PCB editor by right-clicking in the design space, selecting **Applicable Binary Rules** from the context menu, then clicking two objects in the design. The **Clearance Constraint** entry in the dialog will show the object’s relevant net classes for which clearance rules have been defined in the Constraint Manager ( ![](../../../reference-pics/CM_ApplicableBinaryRules_25_5.webp?s10338d1742833408177) ).
#### Configuring Clearances per Layer
Using the tabs below the table, you can also define clearance values by layers. Use the **Add** control to add a tab for a specific layer.
[![](../../../reference-pics/ConstaintManager_Clearances_ByLayer_AD26_4.webp?s27230d1753440238014)](../../../reference-pics/ConstaintManager_Clearances_ByLayer_AD26_4.webp?s27230d1753440238014)
Note that when the Constraint Manager is accessed from the schematic editor, only the Top and Bottom layers can be added as specific layers. When the Constraint Manager is accessed from the PCB editor, any signal layer currently present in the PCB design can be added.
To quickly define values for the inner and outer layers, you can also enter two values delimited by a slash (e.g., `5/6` ) in a cell in the clearance matrix at the top. The first value will be applied to the inner layers, and the second value will be applied to the outer layers.
Constraints applied to more specific layers / groups of layers have a higher priority, i.e. a value applied to a pair of objects on a specific layer (e.g., **Top Layer** or **Bottom Layer** ) will have a higher priority than a value applied to the same pair of objects in the corresponding group ( **Inner Layers** or **Outer Layers** ), and a value applied to a pair of objects in the **Inner Layers** or **Outer Layers** group will have a higher priority than a value applied to the same pair of objects in the **All Layers** group.
#### Filtering Classes
To leverage your work with a large number of classes in the **Clearances** view, you can use the filtering/grouping feature. This enables the construction of filters (or groupings) of classes to allow switching between, and working with, focused sub-sets of the clearance matrix.
Use the ![](../../../reference-pics/CM_Clearances_Btn_Filter.webp?s154d1753345240589) button at the top right of the **Clearances** view to access a pop-up from where you can create, edit, remove, and enable/disable filters.
[![](../../../reference-pics/CM_Clearances_FilterGroup1_AD26_4.webp?s13256d1753449858489)](../../../reference-pics/CM_Clearances_FilterGroup1_AD26_4.webp?s13256d1753449858489)
To create a new filter, click the ![](../../../reference-pics/CM_Clearances_Btn_Filter.webp?s154d1753345240589) button and then click the ![](../../../reference-pics/CM_Clearances_Btn_NewFilter.webp?s396d1753346834406) button in the pop-up that appears.
[![](../../../reference-pics/CM_Clearances_FilterGroup2_AD26_4.webp?s11342d1753429851668)](../../../reference-pics/CM_Clearances_FilterGroup2_AD26_4.webp?s11342d1753429851668)
Define a unique name for the new filter, enable the required group of classes. Use the **Search** field to filter the list according to the entered search string and use the **Reset** control to quickly disable all enabled entries in the list. Once the required classes are selected, click ![](../../../reference-pics/CM_Clearances_Btn_Save.webp?s396d1753346834406) .
[![](../../../reference-pics/CM_Clearances_FilterGroup3_AD26_4.webp?s11342d1753429851668)](../../../reference-pics/CM_Clearances_FilterGroup3_AD26_4.webp?s11342d1753429851668)
With a filter created, use the available controls in the pop-up to enable, disable, edit, or remove it as needed. Use the **Clear All** control to quickly disable all enabled filters. Note that when at least one filter is enabled, the button at the top right is shown as ![](../../../reference-pics/CM_Clearances_Btn_Filter_Active.webp?s222d1753347261292) .
### Working with Physical and Electrical Constraints
When in the **Physical** or **Electrical** view of the Constraint Manager, click a cell in the grid area to show the settings of the corresponding rule(s) at the lower part of the Constraint Manager, where you can define their constraint values.
![](../../../reference-pics/CM_Physical_SelectCell_AD26_4.webp)
![](../../../reference-pics/CM_Electrical_SelectCell_AD26_4.webp)
The following constraints can be configured in the **Physical** view:
**Width** – this constraint specifies the width of tracks placed on the signal layers.
**Diff Pair Gap** – this constraint specifies the clearance (or gap) between the nets in the scoped differential pair(s).
**Clearance** – this constraint specifies minimum clearance allowed between objects of the scoped net(s) and objects of other nets in the design.
**Via Style** – this constraint specifies the style of vias that can be used when routing. You can define specific Min/Max/Preferred values for the via's diameter and hole size ( **Min/Max Preferred** ) or, when the Constraint Manager is accessed from the PCB or when configuring constraints for a specific layer stack ( [learn more](/documentation/altium-designer/sch-pcb/constraint-manager#constraint_values_per_layer) ), use templates available to the board design ( **Templates** ).
**Polygon Connect** – this constraint specifies the style of the connection from a component pad, or routed via, to a polygon pour. Use the **Advanced** control to switch between simple mode to define a generic connection style that applies to all pads and vias and advanced mode, whereby different connection styles can be specified for each of the connecting entities (thru-hole pads, SMD pads, and vias). For more information about constraint values, refer to the [Plane Rule Types](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) page.
**Same Net Clearance** – this constraint specifies minimum clearance allowed between any two primitive objects belonging to the same net (e.g., between a via and pad on the same net, or two track segments in the same net).
**Routing Neck Down** – this constraint specifies the maximum allowed length of continuous routes whose width is between the **Min Width** and **Preferred Width** defined by the applicable Width constraint.
The following constraints can be configured in the **Electrical** view:
The **Nets** tab:
 
 
*
*
T
o
p
o
l
o
g
y
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
t
o
p
o
l
o
g
y
 
t
o
 
b
e
 
e
m
p
l
o
y
e
d
 
w
h
e
n
 
r
o
u
t
i
n
g
 
n
e
t
s
 
o
n
 
t
h
e
 
b
o
a
r
d
.
 
T
h
e
 
t
o
p
o
l
o
g
y
 
o
f
 
a
 
n
e
t
 
i
s
 
t
h
e
 
a
r
r
a
n
g
e
m
e
n
t
 
o
r
 
p
a
t
t
e
r
n
 
o
f
 
t
h
e
 
p
i
n
-
t
o
-
p
i
n
 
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
.
 
F
o
r
 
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
a
t
i
o
n
 
a
b
o
u
t
 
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
 
v
a
l
u
e
s
,
 
r
e
f
e
r
 
t
o
 
t
h
e
 
[
R
o
u
t
i
n
g
 
R
u
l
e
 
T
y
p
e
s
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
e
s
i
g
n
-
r
u
l
e
-
t
y
p
e
s
/
r
o
u
t
i
n
g
#
r
o
u
t
i
n
g
_
t
o
p
o
l
o
g
y
)
 
p
a
g
e
.
 
A
 
c
u
s
t
o
m
 
t
o
p
o
l
o
g
y
 
c
a
n
 
b
e
 
u
s
e
d
 
t
o
 
d
e
f
i
n
e
 
x
S
i
g
n
a
l
s
.
 
F
o
r
 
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
a
t
i
o
n
,
 
r
e
f
e
r
 
t
o
 
t
h
e
 
[
D
e
f
i
n
i
n
g
 
x
S
i
g
n
a
l
s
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
s
c
h
-
p
c
b
/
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
-
m
a
n
a
g
e
r
#
d
e
f
i
n
i
n
g
_
x
s
i
g
n
a
l
s
)
 
s
e
c
t
i
o
n
 
b
e
l
o
w
.
 
 
*
*
I
m
p
e
d
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
m
i
n
i
m
u
m
 
a
n
d
 
m
a
x
i
m
u
m
 
n
e
t
 
i
m
p
e
d
a
n
c
e
 
a
l
l
o
w
e
d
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
 
S
e
t
s
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
w
h
i
c
h
 
l
a
y
e
r
s
 
a
r
e
 
a
l
l
o
w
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
 
f
o
r
 
r
o
u
t
i
n
g
.
 
 
*
*
M
a
x
i
m
u
m
 
V
i
a
 
C
o
u
n
t
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
p
e
r
m
i
t
t
e
d
 
m
a
x
i
m
u
m
 
n
u
m
b
e
r
 
o
f
 
v
i
a
s
.
 
 
*
*
M
i
n
 
/
 
M
a
x
 
T
o
t
a
l
 
L
e
n
g
t
h
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
m
i
n
i
m
u
m
 
a
n
d
 
m
a
x
i
m
u
m
 
l
e
n
g
t
h
s
 
o
f
 
a
 
n
e
t
.
 
 
*
*
M
a
x
 
S
t
u
b
 
L
e
n
g
t
h
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
m
a
x
i
m
u
m
 
p
e
r
m
i
s
s
i
b
l
e
 
s
t
u
b
 
l
e
n
g
t
h
 
f
o
r
 
a
 
n
e
t
 
w
i
t
h
 
a
 
d
a
i
s
y
 
c
h
a
i
n
 
t
o
p
o
l
o
g
y
.
 
 
*
*
M
a
x
 
V
i
a
 
S
t
u
b
 
L
e
n
g
t
h
*
*
 
–
 
a
 
s
t
u
b
 
i
s
 
t
h
e
 
l
e
n
g
t
h
 
o
f
 
v
i
a
 
o
r
 
p
a
d
 
b
a
r
r
e
l
 
t
h
a
t
 
p
r
o
t
r
u
d
e
s
 
b
e
y
o
n
d
 
t
h
e
 
l
a
s
t
-
u
s
e
d
 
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
 
t
h
a
t
 
t
h
e
 
v
i
a
/
p
a
d
 
c
o
n
n
e
c
t
s
 
o
n
.
 
B
a
c
k
 
d
r
i
l
l
i
n
g
 
w
i
l
l
 
b
e
 
a
p
p
l
i
e
d
 
t
o
 
s
u
i
t
a
b
l
e
 
v
i
a
s
/
p
a
d
s
 
i
n
 
t
h
e
 
t
a
r
g
e
t
e
d
 
n
e
t
s
,
 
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
 
e
n
a
b
l
e
d
 
s
i
d
e
-
o
f
-
b
o
a
r
d
 
*
*
L
a
y
e
r
*
*
 
c
h
e
c
k
b
o
x
e
s
,
 
a
n
d
 
t
h
e
 
b
a
c
k
 
d
r
i
l
l
 
p
a
i
r
s
 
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
 
*
*
B
a
c
k
 
D
r
i
l
l
s
*
*
 
t
a
b
 
o
f
 
t
h
e
 
*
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
 
M
a
n
a
g
e
r
*
 
.
 
F
o
r
 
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
a
t
i
o
n
 
a
b
o
u
t
 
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
 
v
a
l
u
e
s
,
 
r
e
f
e
r
 
t
o
 
t
h
e
 
[
H
i
g
h
 
S
p
e
e
d
 
R
u
l
e
 
T
y
p
e
s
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
e
s
i
g
n
-
r
u
l
e
-
t
y
p
e
s
/
h
i
g
h
-
s
p
e
e
d
#
m
a
x
_
v
i
a
_
s
t
u
b
_
l
e
n
g
t
h
_
b
a
c
k
_
d
r
i
l
l
i
n
g
)
 
p
a
g
e
.
 
F
o
r
 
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
a
t
i
o
n
 
a
b
o
u
t
 
b
a
c
k
 
d
r
i
l
l
i
n
g
,
 
r
e
f
e
r
 
t
o
 
t
h
e
 
[
C
o
n
t
r
o
l
l
e
d
 
D
e
p
t
h
 
D
r
i
l
l
i
n
g
 
(
B
a
c
k
 
D
r
i
l
l
i
n
g
)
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
h
i
g
h
-
s
p
e
e
d
-
d
e
s
i
g
n
/
c
o
n
f
i
g
u
r
i
n
g
-
s
t
a
c
k
u
p
-
c
o
n
t
r
o
l
l
e
d
-
d
e
p
t
h
-
d
r
i
l
l
i
n
g
-
b
a
c
k
-
d
r
i
l
l
i
n
g
)
 
p
a
g
e
.
The **Diff Pairs** tab:
 
 
*
*
I
m
p
e
d
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
m
i
n
i
m
u
m
 
a
n
d
 
m
a
x
i
m
u
m
 
n
e
t
 
i
m
p
e
d
a
n
c
e
 
a
l
l
o
w
e
d
.
 
 
*
*
G
a
p
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
c
l
e
a
r
a
n
c
e
 
(
o
r
 
g
a
p
)
 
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
 
n
e
t
s
 
i
n
 
t
h
e
 
s
c
o
p
e
d
 
d
i
f
f
e
r
e
n
t
i
a
l
 
p
a
i
r
(
s
)
.
 
 
*
*
W
i
d
t
h
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
p
e
r
m
i
s
s
i
b
l
e
 
w
i
d
t
h
 
t
o
 
b
e
 
u
s
e
d
 
f
o
r
 
t
r
a
c
k
s
 
w
h
e
n
 
r
o
u
t
i
n
g
 
t
h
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
i
a
l
 
p
a
i
r
.
 
 
*
*
M
a
x
 
U
n
c
o
u
p
l
e
d
 
L
e
n
g
t
h
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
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
o
r
 
t
h
e
 
m
a
x
i
m
u
m
 
p
e
r
m
i
s
s
i
b
l
e
 
u
n
c
o
u
p
l
e
d
 
l
e
n
g
t
h
 
b
e
t
w
e
e
n
 
p
o
s
i
t
i
v
e
 
a
n
d
 
n
e
g
a
t
i
v
e
 
n
e
t
s
 
w
i
t
h
i
n
 
t
h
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
i
a
l
 
p
a
i
r
.
 
 
*
*
T
o
l
e
r
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
a
 
l
e
n
g
t
h
 
t
o
l
e
r
a
n
c
e
 
w
h
e
n
 
c
o
m
p
a
r
i
n
g
 
t
h
e
 
l
o
n
g
e
s
t
 
n
e
t
 
i
n
 
t
h
e
 
d
i
f
f
 
p
a
i
r
.
 
 
*
*
D
y
n
a
m
i
c
 
P
h
a
s
e
 
T
o
l
e
r
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
t
h
e
 
p
e
r
m
i
s
s
i
b
l
e
 
p
h
a
s
e
 
m
i
s
m
a
t
c
h
 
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
 
t
r
a
c
k
s
 
i
n
 
a
 
d
i
f
f
 
p
a
i
r
 
a
b
o
v
e
 
w
h
i
c
h
 
c
o
m
p
e
n
s
a
t
i
o
n
 
i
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
 
 
*
*
M
a
t
c
h
i
n
g
 
D
i
s
t
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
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
 
a
f
t
e
r
 
e
x
c
e
e
d
i
n
g
 
t
h
e
 
t
o
l
e
r
a
n
c
e
,
 
f
o
r
 
w
h
i
c
h
 
c
o
m
p
e
n
s
a
t
i
o
n
 
m
u
s
t
 
b
e
 
a
p
p
l
i
e
d
.
The **xSignals** tab:
 
 
*
*
T
o
l
e
r
a
n
c
e
*
*
 
–
 
t
h
i
s
 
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
 
s
p
e
c
i
f
i
e
s
 
a
 
l
e
n
g
t
h
 
t
o
l
e
r
a
n
c
e
 
w
h
e
n
 
c
o
m
p
a
r
i
n
g
 
e
a
c
h
 
x
S
i
g
n
a
l
 
w
i
t
h
i
n
 
t
h
e
 
x
S
i
g
n
a
l
 
c
l
a
s
s
 
w
i
t
h
 
t
h
e
 
x
S
i
g
n
a
l
 
s
e
l
e
c
t
e
d
 
a
s
 
t
h
e
 
*
*
M
a
t
c
h
i
n
g
 
T
a
r
g
e
t
*
*
 
f
o
r
 
t
h
e
 
c
l
a
s
s
.
Notes on working with the **Physical** or **Electrical** views:
The Constraint Manager defines the priorities of the rules in these views automatically: the priority is ordered from **All** (lowest) to object class to object (highest).
To remove custom constraint values defined by a specific rule (effectively, reset values for this rule to its defaults), right-click the corresponding cell in the grid and select the **Remove rule** command from the context menu.
To remove custom constraint values by all rules for an object, right-click any cell in the row for this object in the grid and select the **Remove rules from scope** command from the context menu.
All nodes, except those predefined (e.g., **All Nets** ), are collapsed in the **Physical** and **Electrical** views by default. You can use the **Expand All** and **Collapse All** right-click menu commands to control the grid nodes.
When a value is entered in the **Physical** view's top grid for a single net or xNet ( **Min Width** or **Preferred Width** ), differential pair ( **Min Width** , **Preferred Width** , or **Preferred Diff Pair Gap** ) or net/xNet/diff pair class, this value will be propagated to corresponding width ( **Min Width** / **Preferred Width** / **Max Width** ) or gap ( **Min Gap** / **Preferred Gap** / **Max Gap** ) fields in the constraint regions below. Note that an entered value will be propagated to other fields only if the object does not have the specific rule defined.
When defining values for the minimum, maximum, and preferred routing widths and differential pair gaps in the **Physical** view, the **Values by Layer** table at the bottom of the view will highlight invalid entries using red text. This could happen, for example, when you specify a minimum constraint value that is greater than the maximum constraint value. The incorrect constraint definition is further highlighted by the width/gap values becoming red in the top grid of the view.
#### Configuring Constraint Values per Layer
When accessing the Constraint Manager from the schematic, you can configure the Width and Differential Pairs Routing constraints for layers in a chosen layer stack.
Using the drop-down at the top of the Constraint Manager, select an entry for a specific PCB document of the design project. If the selected PCB contains multiple layer stacks, you can choose the required stack for which constraints need to be configured using tabs in the lower part of the Constraint Manager when the corresponding rule is selected. Also, you can use a chosen Impedance Profile (where defined as part of the selected PCB’s layer stack).
![](../../../reference-pics/CM_ConstraintsPerLayer_IP_AD26_4.webp)
## Defining Differential Pairs
Differential pairs are created from the **Physical** view or from the **Diff Pairs** tab of the **Electrical** view of the Constraint Manager. For the Constraint Manager to create differential pairs from nets, the nets to be paired must have a consistent naming scheme (i.e., they have a common root followed by a consistent positive/negative suffix, for example, `TX0_P` and `TX0_N` ).
Right-click anywhere in the grid area of the **Physical** view or the **Diff Pairs** tab of the **Electrical** view and select the **Differential Pairs » Create Differential Pairs From Nets** command from the context menu to open the *Create Differential Pairs From Nets* dialog to define differential pair creation options. The filters at the top of the dialog enable you to quickly target these nets in terms of the net class to which they belong and the particular differentiating factor that has been used to distinguish the positive and negative nets in an intended pairing, for example, `_P` and `_N` . You can also define a prefix to be added to the differential pair objects created and determine to which differential pair class they will be added.
For each differential pair object, the dialog lists its constituent positive and negative nets. By default, all prospective differential pair objects are selected for creation, and individual ones can be excluded by clearing the associated **Create** check box.
When all options are set as required, click the ![](../../../reference-pics/CM_Dlg_CreateDifferentialPairsFromNets_Btn_Execute.webp?s326d1742821373925) button – the differential pair objects will be created and shown in the **Physical** view of the Constraint Manager, with constituent nets listed under their entries.
![](../../../reference-pics/CM_CreateDiffPAirs_AD26_4.webp)
Differential pairs can also be created from xNets . Use the drop-down at the top of the *Create Differential Pairs From Nets* dialog to select **All xNets** or a specific xNet class. When other options in the dialog are configured as required, click the ![](../../../reference-pics/CM_Dlg_CreateDifferentialPairsFromNets_Btn_Execute.webp?s326d1742821373925) button to create differential pairs accordingly.
[![](../../../reference-pics/CM_CreateDiffPairsFromXNets_AD26_4.webp?s29922d1742821748104)](../../../reference-pics/CM_CreateDiffPairsFromXNets_AD26_4.webp?s29922d1742821748104)
Note that the notion of an xNet diff pair exists only within the Constraint Manager. When saved to the PCB, it is 'unpacked' as regular diff pairs (for all net pairs contained within the xNets and with all rules replicated between them). On accessing the Constraint Manager again, the constituent (regular) diff pairs are re-combined, if possible, into the xNet diff pair. Note also that xNet diff pairs are unpacked and re-combined during import from schematic directives and document sync operations. In terms of the latter, the **Constraint Manager Data** ECO object is used to carry xNet diff pair definitions and thereby facilitate the re-combination of diff pairs into xNet diff pairs.
To remove a differential pair, right-click its entry and select the **Differential Pairs » Remove Differential Pair** command from the context menu. You can also remove multiple differential pairs by selecting their entries using the `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` technique, right-clicking the selection, and choosing the **Differential Pairs » Remove Differential Pair** command from the context menu.
The **Diff Pairs** tab of the **Electrical** view can also be used for explicitly managing differential pairs. A hierarchical list of the differential pairs in the design is shown on this tab. Select a cell for a differential pair or differential pair class to present constraints for it in the lower part of the Constraint Manager.
[![](../../../reference-pics/CM_Electrical_DiffPairs_AD26_4.webp)](../../../reference-pics/CM_Electrical_DiffPairs_AD26_4.webp)
## Defining xNets
A path from a source component to a destination component passing through one or more series components can be defined as an xNet.
Comma-separated lists of prefixes for designators of components that can be used as source or destination components ( **Sources/Destinations** ) and series components ( **Discretes** ) can be defined in the **xNets Creation** region of the [Options tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#options) .
[![The xNets Creation region of the Options tab of the Project Options dialog](../../../reference-pics/Dlg_ProjectOptions_Options_xNetsCreation_AD23_10.webp)](../../../reference-pics/Dlg_ProjectOptions_Options_xNetsCreation_AD23_10.webp)
The **xNets Creation** region of the **Options** tab of the *Project Options* dialog
[![An example path that can be defined as an xNet in the Constraint Manager (according to the xNet creation settings shown above)](../../../reference-pics/ConstaintManager_PotentialxNet.webp)](../../../reference-pics/ConstaintManager_PotentialxNet.webp)
An example path that can be defined as an xNet in the Constraint Manager (according to the xNet creation settings shown above)
In the **Physical** or **Electrical** view of the Constraint Manager (when it is accessed from either a schematic or PCB), right-click a net to be included in a new xNet and select the **xNets » Create xNets From Selected Nets** command from the context menu. A new xNet will be created and shown in the **Physical** or **Electrical** views of the Constraint Manager, with constituent nets listed under its entry.
[![](../../../reference-pics/CM_CreateXNets_AD26_4.webp)](../../../reference-pics/CM_CreateXNets_AD26_4.webp)
Generation of xNets also supports serial components with more than two pins. The following serial components are supported:
*Dual-inline component with an even number of pins* – xNets can be generated from nets connected to the first and the last pins of the component, then to the second and the second to last pins, etc. ( ![](../../../reference-pics/CM_xNetCreation_DIP_AD26_4.webp) )
*Single-inline component with an even number of pins* – xNets can be generated from nets connected to the first and the second pins of the component, then to the third and the fourth pins, etc. ( ![](../../../reference-pics/CM_xNetCreation_SIP_AD26_4.webp) ) Note that the component must include a parameter named `PinPairsConfiguration` with value `SIP` ; otherwise, xNets will be generated as in the case of the dual-inline component.
*Component with an odd number of pins* – an xNet is generated from nets connected to all pins of the component. ( ![](../../../reference-pics/CM_xNetCreation_Odd_AD26_4.webp) )
To remove an xNet, right-click its entry and select the **xNets » Remove xNet** command from the context menu. You can also remove multiple xNets by selecting their entries using the `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` technique, right-clicking the selection, and choosing the **xNets » Remove xNet** command from the context menu.
## Defining xSignals
From the Constraint Manager, you can also define [xSignals](/documentation/altium-designer/pcb/high-speed-design/xsignals) – user-defined signal paths between two nodes in the PCB. When in the **Electrical** view of the Constraint Manager, select the cell in the **Topology** column for a net or xNet, choose **Custom** from the drop-down in the lower part of the Constraint Manager, and then use the provided controls to define the custom topology and select corresponding xSignals.
An example of defining xSignals for an xNet shown below is described and demonstrated thereafter.
[![An example of xNet for which xSignals should be created.](../../../reference-pics/ConstraintManager_xSignalsCreation_1_AD23_10.webp)](../../../reference-pics/ConstraintManager_xSignalsCreation_1_AD23_10.webp)
An example of xNet for which xSignals should be created.
A custom topology can be defined using the topology graph in the lower part of the Constraint Manager. Use the right-click menu in the graph area to add and remove nodes and change their type from **Source** to **Destination** and back and `Click , Hold&Drag` the nodes to define the tolopogy.
The list of proposed xSignals (named using the `<SourceNetName> ( <SourcePinDesignator> → <DestinationPinDesignator> )` scheme) appear at the right of the grid area. The list is divided into two groups: xSignals going from a source to a destination ( **S-T** ) and xSignals going from one destination to another ( **T-T** ). Use checkboxes for groups or individual xSignals to select/deselect xSignals to be created. Selected xSignals will appear on the **xSignals** tab of the **Electrical** view.
An example of creating xSignals using the topology graph
Alternatively, a custom topology can be defined using the table. Add the required pins and serial components using the **Pin** column, select their roles ( **Source** , **Destination** , or **Discrete** ) using the **Role** column, and define the desired order using the **Order** column.
An example of creating xSignals using the table user interface
The topology graph functionality is available when the `ConstraintManager.TopologyGraphAvailable` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When the option is disabled, the table user interface is used.
For names of created xSignals that can be seen on the **xSignals** tab to the Constraint Manager or in the PCB document, the following scheme is used: `<SourceNetName> _ <SourcePinDesignator> _ <DestinationPinDesignator>`
To quickly propagate defined custom topology to xNets/nets and create multiple xSignals of a similar structure, you can create a Constraint Set for an xNet/net with a custom topology and then apply this Constraint Set to other xNets/nets. When editing a Constraint Set that includes a custom topology, changes to the topology will be propagated to other objects to which this Constraint Set is applied.
An xSignal can be removed from the **xSignals** tab of the **Electrical** view. To do this, right-click an xSignal and select the **xSignals » Remove xSignal** command from the context menu.
Associated xSignals are automatically removed when changing from the **Custom** topology to one of the predefined topologies for the selected net/xNet.
When the **Custom** topology is selected for a 2-pin net or a simple xNet (that with one source, one destination, and a discrete component between each pair of nets), its pins are automatically added as nodes of the custom topology, and the proposed xSignal is automatically selected. Cases when an xNet traverses discrete elements with more than two pins (e.g., a bank of resistors in a single part) are also supported.
For a created xSignal class (refer to the Defining Classes section below for details), the **Tolerance** constraint can be defined, and an xSignal within this class can be selected as **Matching Length** . When the Constraint Manager is accessed from the PCB side, the **Actual Value** and **Margin** columns are also available.
![](../../../reference-pics/ConstaintManager_Electrical_xSignals_ToleranceMatchingLength_PCB_AD25.webp?s5894d1741611738592)
In the PCB document, the defined xSignals can be browsed from the [PCB panel in its xSignals mode](/documentation/altium-designer/pcb/high-speed-design/xsignals/managing) . Also, corresponding From-Tos will be created and can be browsed from the [PCB panel in its From-To Editor mode](/documentation/altium-designer/pcb/understanding-connectivity#applying_a_custom_topology_using_the_pcb_from_to_editor_panel) .
[![](../../../reference-pics/ConstraintManager_Pnl_PCB_xSignals_AD23_11.webp)](../../../reference-pics/ConstraintManager_Pnl_PCB_xSignals_AD23_11.webp)
In the PCB document, the generated xSignals can be browsed from the *PCB* panel in its **xSignals** mode.
[![](../../../reference-pics/ConstraintManager_Pnl_PCB_FromTos_AD23_11.webp)](../../../reference-pics/ConstraintManager_Pnl_PCB_FromTos_AD23_11.webp)
From-Tos will also be generated, and they can be browsed from the *PCB* panel in its **From-To Editor** mode.
## Defining Classes
The Constraint Manager allows you to define classes of nets, differential pairs, xNets, and xSignals.
To add objects in the **Physical** or **Electrical** view of the Constraint Manager to an existing class, select multiple object entries using the `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` technique, then right-click the selection and choose the required class from the **Classes » Add Selected to Class** sub-menu of the context menu. [![](../../../reference-pics/ConstraintManager_AddSelectedToClass_Existing_Few_AD24_1.webp)](../../../reference-pics/ConstraintManager_AddSelectedToClass_Existing_Few_AD24_1.webp) When there are more than 30 classes, the **Classes » Add Selected to Class** **» Existing Class** command is presented instead of the list of classes. Use this command to access a dialog where you can select an existing class to which the selected object(s) are to be added. [![](../../../reference-pics/ConstraintManager_AddSelectedToClass_Existing_AD24_1.webp)](../../../reference-pics/ConstraintManager_AddSelectedToClass_Existing_AD24_1.webp)
To add a new class of objects listed in the **Physical** or **Electrical** view of the Constraint Manager, select them, then right-click the selection and choose the **Classes » Add Selected to Class** **» New Class** command from the context menu to open the *Add Class* dialog. Define the class **Name** (which must be unique and not empty) and the set of class members. The objects selected prior to accessing the dialog will be already in the **Member** list. If required, further configure the set of class members by moving object entries between **Non-Members** and **Member** lists using the arrow buttons. [![](../../../reference-pics/ConstraintManager_AddSelectedToClass_New_AD24_1.webp)](../../../reference-pics/ConstraintManager_AddSelectedToClass_New_AD24_1.webp)
Alternatively, right-click in the grid area and select the **Classes » Add Class** command in the **Clearances** or **Electrical** view or a command from the (to add a net class) or the **Classes » Add Class** sub-menu to access the *Add Class* dialog. When accessing the dialog this way, the **Member** lists will initially be empty.
To remove objects from a class to which they are currently added, select them, then right-click the selection and choose the **Classes » Remove Selected from Class** command from the context menu.
To edit a class, right-click its entry and select the **Classes » Edit Class** command from the context menu to access the *Edit Class* dialog, where you can edit the name and members of the class.
To remove an existing class, right-click its entry and choose the **Classes » Remove Class** command from the context menu. You can also remove multiple classes by selecting their entries using the `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` technique, right-clicking the selection, and choosing the **Classes » Remove Class** command from the context menu.
Alternatively, you can use the *Object Class Explorer* dialog to add, edit, and remove classes. Right-click in the grid area and select the **Classes » Class Explorer** command from the context menu to open the dialog.
[![](../../../reference-pics/CM_Dlg_ObjectClassExplorer_AD26_4.webp)](../../../reference-pics/CM_Dlg_ObjectClassExplorer_AD26_4.webp)
The folder-tree pane on the left side of the dialog lists supported object class types and existing object classes of each type.
Click on the root Object Classes folder to access a summary listing in the main editing region of the dialog of all specific classes that have been defined across all object class types.
Click on a child object class type folder to access a summary listing of all specific classes that have been defined for that type.
Click on the entry for a specific class (or double-click on its entry in a summary list) to access controls for managing the object membership of that class.
To add a new user-defined class from the *Object Class Explorer* dialog, right-click within the category of class you want to create and choose **Add Class** from the context menu. To rename or delete a user-defined class, right-click its name and choose **Rename Class** or **Delete Class** , respectively.
Default system classes ( **All Nets** , **All Differential Pairs** , **All xNets** , **All xSignals** ) cannot be edited, renamed, or deleted. In the *Object Class Explorer* dialog, these classes are distinguished by their names being enclosed in `<>` .
## Constraint Sets
To expedite the process of defining constraints for objects, the Constraint Manager provides the ability to save a set of constraints as a Constraint Set and then apply this Constraint Set to objects.
To save the set of constraints currently defined for an object as a Constraint Set, right-click a cell for this object and select the **Save as Constraint Set** command from the context menu. In the **New Constraint Set** pop-up, enter the desired name of the Constraint Set (which must be unique and not empty) and click **Create** .
[![](../../../reference-pics/ConstaintManager_NewConstraintSet_AD24_1.webp)](../../../reference-pics/ConstaintManager_NewConstraintSet_AD24_1.webp)
A newly created Constraint Set will be applied to the object from which the Constraint Set has been created. To apply a Constraint Set to another object, right-click its cell and select the required Constraint Set from the **Select Constraint Set** sub-menu of the context menu. The cells to which a Constraint Set is applied are distinguished with a symbol in their top-left corner (e.g., ![](../../../reference-pics/ConstaintManager_CellConstraintSet.webp) ) , and, in the **Physical** or **Electrical** views, the name of the applied Constraint Set will be reflected in the **Constraint Set** column.
[![](../../../reference-pics/ConstaintManager_SelectConstraintSet_AD24_1.webp)](../../../reference-pics/ConstaintManager_SelectConstraintSet_AD24_1.webp)
To edit the values of an existing Constraint Set, select an object to which this Constraint Set is applied and click the ![](../../../reference-pics/ConstaintManager_Btn_EditConstrinatSet.webp) button. Change the constraint values as required and then click the **Save** button in the pop-up that appears to save the changes. The changes will be applied to all objects to which that Constraint Set is currently selected.
[![](../../../reference-pics/ConstaintManager_EditConstraintSet_AD23_10.webp)](../../../reference-pics/ConstaintManager_EditConstraintSet_AD23_10.webp)
Currently defined Constraint Sets are listed in the **Constraint Sets** region of the *Properties* panel. Click the entry of a Constraint Set to show its constraint values. A Constraint Set selected in the *Properties* panel can be removed by clicking the ![](../../../reference-pics/ConstaintManager_Btn_RemoveConstrinatSet.webp) button at the bottom of the **Constraint Sets** region. Objects to which the removed Constraint Set has been selected will keep the constraint values applied by this Constraint Set before its removal.
![](../../../reference-pics/ConstaintManager_Pnl_Properties_ConstraintSets_AD23_10.webp)
When accessing the Constraint Manager from the schematic and configuring constraints for different layer stacks (see Configuring Constraint Values per Layer for details), constraint sets remember which layer stack they were created in. For the currently chosen layer stack, it is not possible to assign or modify a constraint set that was created for a different layer stack. The message **This Constraint Set was created for a different layer stack** will appear in the *Properties* panel when this is the case ( ![](../../../reference-pics/CM_CS_DifferentLS_AD24_9.webp) ).
## Importing Directives from Schematics
This feature is available when the `ConstraintManager.ImportFromDirectives` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
You can import net and diff pair classes, differential pairs, and constraints from [parameter set](/documentation/altium-designer/schematic/directives#pcb_related_directives) and [differential pair](/documentation/altium-designer/schematic/defining-differential-pairs) design directives, placed and defined on your schematic source documents, into the Constraint Manager. To perform this, click the ![](../../../reference-pics/CM_Btn_Refresh_AD24_10.webp) button when the Constraint Manager is accessed from the schematic side. The *Refresh Constraint Manager* dialog will display a summary of the import from the schematic to the Constraint Manager that will be completed by clicking the ![](../../../reference-pics/Dlg_RefreshConstraintManager_Btn_Import_AD25_0.webp) button in the dialog.
There is an indication of sync status between a constraint in the Constraint Manager and the equivalent defined in a directive placed on a schematic.
When an object in the schematic has a parameter set or differential pair directive placed on it, and this directive has constraint values that differ from values defined for the same object in the Constraint Manager, these values will be marked with an orange bar at the left side of the corresponding cell in the **Physical** or **Electrical** view of the Constraint Manager when the Constraint Manager is accessed from a schematic (e.g., ![](../../../reference-pics/CM_Directives_NoSync_AD24_4.webp) ).
When values of the constraint are in sync between the Constraint Manager and the directive, the indication changes to a green bar (e.g., ![](../../../reference-pics/CM_Directives_InSync_AD24_4.webp) ).
There is also an indication of sync status between net classes, differential pairs, and differential pair classes imported from directives. Changes (new/removed elements) are detected, with an indication of inconsistencies requiring synchronization with an orange bar at the left of the corresponding object name (e.g., ![](../../../reference-pics/CM_Directives_Class_NoSync_AD25_0.webp) ). The in-sync status is indicated by a green bar (e.g., ![](../../../reference-pics/CM_Directives_Class_InSync_AD25_0.webp) ).
Notes on importing directives to the Constraint Manager:
Any existing constraints already defined for nets/net classes/diff pairs/diff pair classes through the Constraint Manager will take precedence and are kept when an import is processed. Therefore, if a constraint value that has been synchronized with a directive is edited in the Constraint Manager after importing, it will not be synchronized after subsequently importing again.
After synchronizing data by importing data from directives to the Constraint Manager and saving changes in the Constraint Manager:
 
 
I
m
p
o
r
t
e
d
 
d
i
r
e
c
t
i
v
e
s
 
a
r
e
 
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
 
b
y
 
b
l
u
e
 
c
o
l
o
r
i
n
g
 
a
n
d
 
u
s
i
n
g
 
a
 
s
l
i
g
h
t
l
y
 
d
i
f
f
e
r
e
n
t
 
s
y
m
b
o
l
 
(
 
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
2
5
3
/
C
M
_
I
m
p
o
r
t
D
i
r
e
c
t
i
v
e
s
_
I
m
p
o
r
t
e
d
_
A
D
2
4
_
5
.
w
e
b
p
)
 
)
.
 
 
E
n
t
r
i
e
s
 
f
o
r
 
c
l
a
s
s
e
s
 
a
n
d
 
r
u
l
e
s
 
i
m
p
o
r
t
e
d
 
t
o
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
c
a
n
 
b
e
 
f
i
l
t
e
r
e
d
 
o
u
t
 
u
s
i
n
g
 
t
h
e
 
*
*
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
*
*
 
b
u
t
t
o
n
 
a
t
 
t
h
e
 
t
o
p
 
o
f
 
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
'
s
 
*
*
P
a
r
a
m
e
t
e
r
s
*
*
 
r
e
g
i
o
n
.
 
 
F
o
r
 
a
 
p
a
r
a
m
e
t
e
r
 
s
e
t
 
d
i
r
e
c
t
i
v
e
 
a
t
t
a
c
h
e
d
 
t
o
 
a
 
s
i
n
g
l
e
 
w
i
r
e
,
 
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
 
d
a
t
a
 
f
r
o
m
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
(
n
e
t
/
d
i
f
f
 
p
a
i
r
 
c
l
a
s
s
 
n
a
m
e
 
a
n
d
 
r
u
l
e
 
s
e
t
t
i
n
g
s
)
 
c
a
n
 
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
 
n
e
a
r
 
t
o
 
t
h
a
t
 
d
i
r
e
c
t
i
v
e
 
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
 
s
h
e
e
t
.
 
F
o
r
 
a
 
p
a
r
a
m
e
t
e
r
 
s
e
t
 
d
i
r
e
c
t
i
v
e
 
i
n
c
l
u
d
i
n
g
 
d
e
f
i
n
e
d
 
n
e
t
 
c
l
a
s
s
e
s
,
 
t
h
a
t
 
i
s
 
a
t
t
a
c
h
e
d
 
t
o
 
a
 
b
l
a
n
k
e
t
,
 
a
f
t
e
r
 
s
y
n
c
i
n
g
/
i
m
p
o
r
t
i
n
g
 
w
i
t
h
/
t
o
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
,
 
i
t
 
i
s
 
a
l
s
o
 
p
o
s
s
i
b
l
e
 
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
s
p
l
a
y
 
o
f
 
n
e
t
 
c
l
a
s
s
 
d
i
r
e
c
t
i
v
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
 
F
o
r
 
a
 
d
i
f
f
e
r
e
n
t
i
a
l
 
p
a
i
r
 
d
i
r
e
c
t
i
v
e
 
t
h
a
t
 
i
s
 
a
t
t
a
c
h
e
d
 
t
o
 
a
 
b
l
a
n
k
e
t
,
 
i
t
 
i
s
 
p
o
s
s
i
b
l
e
 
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
s
p
l
a
y
 
o
f
 
d
i
f
f
 
p
a
i
r
 
c
l
a
s
s
 
a
n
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
 
r
u
l
e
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
 
a
f
t
e
r
 
s
y
n
c
i
n
g
/
i
m
p
o
r
t
i
n
g
 
w
i
t
h
/
t
o
 
d
i
r
e
c
t
i
v
e
s
 
t
o
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
.
 
U
s
e
 
t
h
e
 
v
i
s
i
b
i
l
i
t
y
 
c
o
n
t
r
o
l
 
(
 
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
2
5
3
/
P
n
l
_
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
_
P
a
r
a
m
e
t
e
r
S
e
t
_
P
a
r
a
m
e
t
e
r
s
_
I
c
n
_
V
i
s
i
b
i
l
i
t
y
_
A
D
2
5
.
w
e
b
p
)
 
)
 
a
t
 
t
h
e
 
l
e
f
t
 
o
f
 
t
h
e
 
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
 
d
a
t
a
 
e
n
t
r
y
 
i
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
 
w
h
e
n
 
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
v
e
 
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
.
 
 
T
h
e
 
c
o
n
t
r
o
l
s
 
t
o
 
a
d
d
 
a
 
n
e
w
 
o
r
 
r
e
m
o
v
e
 
a
n
 
e
x
i
s
t
i
n
g
 
n
e
t
 
c
l
a
s
s
,
 
d
i
f
f
 
p
a
i
r
 
c
l
a
s
s
,
 
o
r
 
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
 
c
l
a
s
s
 
w
i
l
l
 
b
e
 
g
r
a
y
e
d
 
o
u
t
 
i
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
 
f
o
r
 
t
h
e
 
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
 
d
i
r
e
c
t
i
v
e
s
.
 
 
T
h
e
 
c
o
n
t
r
o
l
s
 
t
o
 
a
d
d
 
a
 
n
e
w
 
o
r
 
e
d
i
t
/
r
e
m
o
v
e
 
a
n
 
e
x
i
s
t
i
n
g
 
r
u
l
e
 
w
i
l
l
 
s
t
i
l
l
 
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
 
i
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
 
f
o
r
 
t
h
e
 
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
 
d
i
r
e
c
t
i
v
e
s
.
 
A
l
s
o
,
 
y
o
u
 
c
a
n
 
e
d
i
t
 
t
h
e
 
n
a
m
e
 
o
f
 
a
 
n
e
t
 
c
l
a
s
s
.
 
T
o
 
a
p
p
l
y
 
c
h
a
n
g
e
s
 
m
a
d
e
 
i
n
 
r
u
l
e
s
 
a
n
d
/
o
r
 
n
e
t
 
c
l
a
s
s
 
n
a
m
e
 
o
f
 
a
n
 
a
l
r
e
a
d
y
 
i
m
p
o
r
t
e
d
 
d
i
r
e
c
t
i
v
e
 
t
o
 
t
h
e
 
d
a
t
a
 
i
n
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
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
3
2
5
3
/
C
M
_
B
t
n
_
R
e
f
r
e
s
h
_
A
D
2
4
_
1
0
.
w
e
b
p
)
 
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
 
t
h
e
 
C
o
n
s
t
r
a
i
n
t
 
M
a
n
a
g
e
r
 
i
s
 
a
c
c
e
s
s
e
d
 
f
r
o
m
 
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
 
s
i
d
e
.
For rules added to a parameter set directive that are not presented in the **Physical** and **Electrical** views, those rules will automatically be created as advanced rules presented on the All Rules view when the Constraint Manager is accessed from the PCB. The advanced rules are created upon completion of importing directives and subsequent ECO from the schematic to the PCB .
To allow net classes defined using directives to be imported to the Constraint Manager, the **Generate Net Classes** option must be enabled in the [Class Generation tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#class_generation) . Note that if net classes were imported to the Constraint Manager and then the **Generate Net Classes** option was disabled, a subsequent import to the Constraint Manager will suggest removal of the imported net classes.
[![](../../../reference-pics/CM_ImportDirectives_1_AD25_2.webp)](../../../reference-pics/CM_ImportDirectives_1_AD25_2.webp)
On a schematic, parameter set and differential pair directives are placed. These directives define the following:
A Width constraint for net `A00` .
A net class ( `Control` ) and Width constraint for net `A09` .
A diff pair of nets `DQS0R_P` and `DQS0R_N` .
[![](../../../reference-pics/CM_ImportDirectives_2_AD26_4.webp)](../../../reference-pics/CM_ImportDirectives_2_AD26_4.webp)
In the **Physical** view of the Constraint Manager, cells related to width constraints of nets `A00` and `A09` have an orange bar that indicates these values are not in sync with the directives.
[![](../../../reference-pics/CM_ImportDirectives_3_AD26_4.webp)](../../../reference-pics/CM_ImportDirectives_3_AD26_4.webp)
Click the ![](../../../reference-pics/CM_Btn_Refresh_AD24_10.webp) button. The *Refresh Constraint Manager* dialog will open in which you can review data to be imported to the Constraint Manager. After review, click the ![](../../../reference-pics/Dlg_RefreshConstraintManager_Btn_Import_AD25_0.webp) button to import all data from directives.
[![](../../../reference-pics/CM_ImportDirectives_4_AD26_4.webp)](../../../reference-pics/CM_ImportDirectives_4_AD26_4.webp)
Width constraints, the net class, and the diff pair are now imported to the Constraint Manager. Cells related to Width constraints of `A00` and `A09` , as well as cells of the net class `Control` and the diff pair `DQS0R` , now have a green bar that indicates that their values/members are in sync with the directive.
[![](../../../reference-pics/CM_ImportDirectives_5_AD25_2.webp)](../../../reference-pics/CM_ImportDirectives_5_AD25_2.webp)
Directives will change their appearance in the schematic design space. While it is still possible to add, edit, and remove rules in directive properties, the controls to add, edit, and remove classes are now grayed out.
### Modifying Directives Imported from Read-only Documents
Directives that have been imported from read-only documents (for example, device sheets and managed sheets) cannot be modified if the **Make Device Sheets In Projects Read-Only** option is enabled (checked) on the [Data Management - Device Sheets](/documentation/altium-designer/preferences/data-management#device-sheets) page of the *Preferences* dialog.
![](../../../reference-pics/DataMgt_DeviceSheets_Preferences_24_8.webp)
When the option is disabled (unchecked), the directives can be modified. After directives have been imported (with the option enabled), the rule is highlighted in blue in the Constraint Manager.
![](../../../reference-pics/CM_ImportFromDirectives_ReadOnly_AD24_8.webp)
## Importing and Exporting Constraints and Constraint Sets
You can import and export constraints and constraint sets between designs. To access this, right-click in the **Clearances** , **Physical,** or **Electrical** view of the Constraint Manager, then select **Import** or **Export** .
After selecting **Import** , the standard *File Explorer* dialog opens in which you can select the desired constraint/constraint set ( `*.CstrDot` ) to import into your design. The *Constraints to Import* dialog opens in which you can select the constraints/constraint sets to import into the currect design. The selected constraints/constraint sets will be applied to corresponding objects in the target design.
[![](../../../reference-pics/CM_Import_Constraints_Sets_AD26_4.webp?s19940d1737491268479)](../../../reference-pics/CM_Import_Constraints_Sets_AD26_4.webp?s19940d1737491268479)
If a net selected for import does not exist in the target design, an entry for it will be added to the Constraint Manager. Since there is no such net in the design, the entry will be marked with the ![](../../../reference-pics/CM_ConstraintImportExport_Icn_NotMatched_AD24_8.webp) icon. Constraint values can be copied from this entry and pasted into an existing object. The issue can be resolved by adding a net with the same net to the design and then refreshing the data in the Constraint Manager. Alternatively, an unmatched object can be removed from the Constraint Manager by right-clicking its entry and selecting **Delete unmatched object** ( ![](../../../reference-pics/CM_ConstraintImportExport_DeleteUnmatched_AD26_4.webp) ).
If a diff pair or xNet selected for import does not exist in the target design, it will not be added to the design.
If a net / diff pair / xNet class selected for import does not exist in the target design, it will be added to the design automatically.
**Exporting Constraints and Constraint Sets**
After selecting one or more cells in the **Clearances** view or one or more lines in the **Physical** or **Electrical** view and then choosing **Export** , the *Constraints to Export* dialog opens with constraints and constraint sets for all objects that have been selected prior to choosing the command listed in the grid. Select the constraints/constraint sets you want to export using checkboxes (constraints related to the current view will be selected in the dialog by default). After clicking the **Export items** button, the standard *File Explorer* dialog opens in which you can name and save the constraints/constraint sets. The file will be exported with the extension `*.CstrDot` and can then be imported into another design.
[![](../../../reference-pics/CM_Export_Constraints_Sets_AD26_4.webp?s22840d1737491695616)](../../../reference-pics/CM_Export_Constraints_Sets_AD26_4.webp?s22840d1737491695616)
## Working with All Rules on the PCB Side
When the Constraint Manager is accessed from the PCB editor, the **All Rules** view is available, where a list of all rules in the PCB design is present. From here, you can create advanced rules that feature more complex query expressions in their matching scope.
[![](../../../reference-pics/CM_AllRules_AD25_2.webp?s19448d1734604999367)](../../../reference-pics/CM_AllRules_AD25_2.webp?s19448d1734604999367)
Advanced rules (listed under the **Advanced Rules** lists in the **All Rules** view) take precedence over the rules defined in other views of the Constraint Manager (and listed under the **Basic Rules** lists in the **All Rules** view). Priorities of advanced rules can be redefined by typing the required priorities ( `1` is the highest priority) into the **Priority** column ( ![](../../../reference-pics/ConstaintManager_AllRules_CustomRulePriorities_AD24.webp?s24270d1739891250072) ). Priorities of rules listed under the **Basic Rules** lists cannot be redefined.
Each pair of classes for which clearance constraints are configured in the clearance matrix will be presented with its own basic rule in the **All Rules** view when the **Clearance** rule type from the **Electrical** category is selected. Note that if constraint values are configured for different layers in the clearance matrix (see details above ), the corresponding pair will still be presented by a single basic rule in the **All Rules** view, and values applied to more specific layers / groups of layers will have a higher priority.
Use the **Comment** column to add a comment to a rule, for example, a meaningful description of what the rule is being used for.
### Creating a New Advanced Rule
To create a new advanced rule in the **All Rules** view of the Constraint Manager, select **Add Advanced Rule** from the right-click context menu (or use the ![](../../../reference-pics/CM_AllRules_Btn_AddAdvancedRule_AD25_2.webp?s504d1734603446485) button at the lower part of the Constraint Manager when no rule is selected in the grid area), then enter a query-based matching scope and the constraint parameters in the column grid or the lower graphical representation.
[![](../../../reference-pics/CM_AllRules_AddAdvancedRule_1_AD25_8.webp?s14544d1780944896302)](../../../reference-pics/CM_AllRules_AddAdvancedRule_1_AD25_8.webp?s14544d1780944896302)
[![](../../../reference-pics/CM_AllRules_AddAdvancedRule_AD26_8.webp?s143838d1780944997709)](../../../reference-pics/CM_AllRules_AddAdvancedRule_AD26_8.webp?s143838d1780944997709)
Configuring a new advanced rule in the Constraint Manager is similar to constructing a rule in the [PCB Rules and Constraints Editor dialog](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) . Refer to the [PCB Design Rule Types](/documentation/altium-designer/pcb/design-rule-types#design_rule_categories) page to learn more about rule types available in the dialog as well as in the **All Rules** view of the Constraint Manager.
If a scope query expression is deemed invalid due to syntax, etc., a warning dialog is displayed.
![](../../../reference-pics/InvalidScopeExpression_25_8.png?s5650d1750712941199)
To keep the invalid scope, click **Yes** in the dialog. This will cause the invalid rule to be highlighted in red as shown below. Click **No** to revert to the previous (valid) scope.
### Managing Scopes Library
To simplify the repeated process of creating advanced rules, the *Constraints Manager* allows you to store query-based object-matching scopes in the Scopes Library. The library is managed using the *Scopes Library* dialog accessed by clicking the **Edit Library** button in the **Scopes Library** region of the *Properties* panel. The library is presented in the *Properties* panel, where custom scopes can be imported and exported as an XML file, which can then be used to populate the Scopes Library of another Altium Designer installation.
[![](../../../reference-pics/ConstaintManager_ScopesLibrary_AD23_9.webp)](../../../reference-pics/ConstaintManager_ScopesLibrary_AD23_9.webp)
To export a scope to or import one from the library, use the commands of the menu of the ![](../../../reference-pics/verifying-board-design__ConstaintManager_Btn_CustomRuleScope.webp) button next to the **Object Match** / **Second Object Match** field in the lower part of the Constraint Manager. Once a library-based scope has been applied to a rule, the name of the scope will be shown in the **Object Match** / **Second Object Match** column in the grid area and above the **Object Match** / **Second Object Match** field. You can use the field's ![](../../../reference-pics/verifying-board-design__ConstaintManager_Btn_CustomRuleScope.webp) menu to revert the scope to its query-based format ( **Detach Scope** ).
[![](../../../reference-pics/ConstaintManager_AppliedLibraryScope_AD23_9.webp)](../../../reference-pics/ConstaintManager_AppliedLibraryScope_AD23_9.webp)
### Enabling/Disabling Rules
You can enable/disable basic and advanced rules listed in the **All Rules** view. The **Enabled** column reflects the state of a rule: **True** (enabled) or **False** (disabled). Double-click a cell in the column and toggle the state of a specific rule. Cells corresponding to disabled basic rules are labeled **(Disabled)** and grayed out in the **Physical** and **Electrical** views.
The enabled state of advanced rules of a particular type, category, or all advanced rules can also be toggled using commands available from the right-click context menu for the corresponding entry in the **Rule Class** tree.
| ❯ ❮ 1 Javascript ID: CM_EnableDisableAdvancedRules_AD25_8 |
|---|
| Right-click a rule type entry in the Rule Class tree to enable/disable advanced rules of this type. Right-click a rule category entry in the Rule Class tree to enable/disable advanced rules in this category. Right-click the Rule Class heading to enable/disable all advanced rules. |
### Importing and Exporting Rules
From the **All Rules** view, you can import and export rules (advanced and/or basic).
To export, select multiple rules in the list by using `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` , then right-click and select the **Export Selected Rules (x)** command ( **x** represents the number of selected rules). You can also export rules using commands available from the right-click context menu for the corresponding entry in the **Rule Class** tree:
Right-click an entry of a rule type in the tree and select the **Export <RuleType> Rules** command to export rules of this rule type.
Right-click an entry of a rule category in the tree and select the **Export <RuleCategory> Rules** command to export rules of this rule category.
Right-click the **Rule Class** heading of the tree and select the **Export All Rules** command to export all rules.
After choosing an **Export** command, the *Constraints to Export* dialog opens in which you can select which rule to export into a `*.CstrDot` file that can be later imported into another project. After clicking the **Export x Items** button ( **x** represents the number of items selected in the dialog), the standard *File Explorer* dialog opens in which you can define the name and location of the file. The rules will be exported into a `*.CstrDot` file that then be later imported into another design.
| ❯ ❮ 1 Javascript ID: CM_ImportExport_AllRules_Export_AD25_8 |
|---|
| Right-click one or multiple selected rules to export them. Right-click a rule type entry in the Rule Class tree to export rules of this type. Right-click a rule category entry in the Rule Class tree to export rules in this category. Right-click the Rule Class heading to export all rules. |
To import, right-click in the list region or the **Rule Class** tree of the **All Rules** view and select the **Import Rules** command. The standard *File Explorer* window opens in which you select the desired `*.CstrDot` file; then click **Open** . The *Constraints to Import* dialog opens in which you can select the rules to import into the current design. When imported, associated custom scopes are applied automatically.
[![](../../../reference-pics/CM_ImportExport_AllRules_Import_AD25_8.webp?s20658d1751287166137)](../../../reference-pics/CM_ImportExport_AllRules_Import_AD25_8.webp?s20658d1751287166137)
### Deleting Advanced Rules
To delete the currently selected advanced rule, right-click it and select **Remove Advanced Rule** . To delete multiple advanced rules at a time, select multiple rules by using `Ctrl+Click` , `Shift+Click` , or `Click, Hold&Drag` , then right-click and select **Remove Advance Rules (x)** . 'x' represents the number of rules that will be removed. You can also remove all advanced rules of a particular type, category, or all advanced rules using commands available from the right-click context menu for the corresponding entry in the **Rule Class** tree.
| ❯ ❮ 1 Javascript ID: CM_RemoveAdvancedRules_AD25_8 |
|---|
| Right-click multiple selected rules to remove them. Right-click a rule type entry in the Rule Class tree to remove advanced rules of this type. Right-click a rule category entry in the Rule Class tree to remove advanced rules in this category. Right-click the Rule Class heading to remove all advanced rules. |
In each case, the rules will be deleted immediately without any confirmation.
## Cross-Probing
The Constraint Manager includes a cross-probe feature that will show the associated objects by visually highlighting them in the corresponding document. To cross probe to any object, right-click on its entry, then choose the **Cross Probe** option from the context menu or select **Cross Probe** from an advanced rule's ![](../../../reference-pics/verifying-board-design__ConstaintManager_Btn_CustomRuleScope.webp) menu.
| ❯ ❮ 1 Javascript ID: CM_CrossProbe_AD24_1 |
|---|
Set the **Cross Probe View Settings** in the *Properties* panel to configure cross-probing settings.
![](../../../reference-pics/ConstaintManager_Pnl_Properties_CrossProbeViewSettings_AD23_9.webp)
Use the schematic/PCB editor **Clear Filter** option (right-click in the design space and select **Clear Filter** , shortcut: `Shift+C` ) to reset cross-probe highlighting.
Refer to the [Cross-Probing & Selecting](/documentation/altium-designer/sch-pcb/cross-probing-selecting#cross_probing) page to learn more about cross-probing in Altium Designer.
## Cross Selecting
The cross selecting feature facilitates dynamic, bi-directional object selection. When cross select mode is enabled (using the **Cross Select Mode** command from the **Tools** main menu of the Constraint Manager, the schematic or PCB editor), objects selected in the Constraint Manager are also selected in the schematic and PCB documents, and vice versa.
![](../../../reference-pics/ConstraintManager_CrossSelect_AD25_4.webp)
Refer to the [Cross-Probing & Selecting](/documentation/altium-designer/sch-pcb/cross-probing-selecting#cross_selecting) page to learn more about cross selecting in Altium Designer.
## Transferring Constraints between Schematic and PCB
Changes applied in the Constraint Manager are transferred between the schematic and PCB designs using the Engineering Change Order (ECO) process. Select a command to update the constraints on the other side.
To transfer changes from the schematic to the PCB – select the **Design » Update PCB Document <PCBDocumentName>** command from the main menus of the schematic editor.
To transfer changes (made in the **Clearances** , **Physical** , and/or **Electrical** views of the Constraint Manager) from the PCB to the schematic – select the **Design » Update Schematics in <PCBProjectName>** command from the main menus of the PCB editor.
Use the subsequential *Engineering Change Order* dialog to explore, validate, and execute the changes.
The Constraint Manager is automatically refreshed with changes made to rules/classes when the ECO dialog is accessed when pushing changes from the schematic to the PCB. Note that if the Constraint Manager is already open, this synchronization will only occur provided no unsaved changes have been made.
When transferring changes from the schematic to the PCB, note that only those rules, net classes, differential pairs and differential pair classes defined in the Constraint Manager are transferred. The following will not be detected and transferred:
Rules defined using the Parameter Set and Differential Pair directives or the *Properties* panel for the schematic document options.
Automatically generated net classes (according to the settings on the [Class Generation tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#class_generation) ).
Net and differential pair classes defined using Parameter Set and Differential Pair directives.
Differential pairs defined using Differential Pair directives.
Note that net classes defined in the Constraint Manager will be transferred irrespective of settings on the **Class Generation** tab of the *Project Options* dialog.
You can import rules, net classes, differential pairs, and differential pair classes from directives placed in schematics to the Constraint Manager – learn more .
When synchronizing schematics and PCB, you will be alerted in the *Engineering Change Order* dialog if changes made in the Constraint Manager have not been saved. The warning will include on which side the changes have not been saved – schematics, PCB, or both ( ![](../../../reference-pics/CM_Dlg_ECO_WarningUnsavedChanges_AD23.webp?s7568d1742820822394) ).
The *Engineering Change Order* dialog will show a warning if there are design directives that exist on the schematics that were not previously imported to the Constraint Manager ( ![](../../../reference-pics/CM_Dlg_ECO_WarningDirectivesNotImported_AD24_10.webp?s8466d1742820894004) ).
For the situation where scopes (lists of members) of some classes have changed but are unsynchronized between the source schematics and the Constraint Manager, the *Engineering Change Order* dialog will show a warning when attempting to update the PCB from schematics ( ![](../../../reference-pics/CM_Dlg_ECO_WarningUnsyncedScopes_AD25_5.webp?s11542d1742821044098) ).
Refer to the [Keeping the Schematics & PCB Synchronized](/documentation/altium-designer/sch-pcb/keeping-synchronized) page to learn more.
## Migrating from Design Rules to the Constraint Manager
This feature is available when the `ConstraintManager.ProjectMigrationWizard` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
If a PCB project uses the old rules management system (i.e., *PCB Rules and Constraints Editor* dialog), you can perform a one-time, one-way migration to the Constraint Manager.
Use the **Design » Migrate Project to Constraint Manager Flow** command from the main menus in the PCB and schematic editors. The *Migration Required* dialog opens to warn that the migration will take place and it cannot be undone after the ![](../../../reference-pics/Dlg_MigrationRequired_Btn_MigrateProject_AD24_10.webp) button is clicked.
[![](../../../reference-pics/Dlg_MigrationRequired_Access_AD25_0.webp)](../../../reference-pics/Dlg_MigrationRequired_Access_AD25_0.webp)
Both PCB design rules and schematic directives will be transferred into applicable corresponding constraints within the Constraint Manager. Once the migration has successfully concluded, the Constraint Manager will be opened (in the context of which editor was active when you performed the migration).
If a design rule with a default scope does not exist in the *PCB Rules and Constraints Editor* dialog (e.g., there is no Width rule with the scope **All** ), it will be created in the Constraint Manager as part of the migration process.
When first and second scope expressions ( **Where the First Object Matches** and **Where the Second Object Matches** ) of a Clearance rule are set to **All** , the net scope / connective checking option is taken into account when migrating the project to the Constraint Manager as follows:
 
 
*
*
D
i
f
f
e
r
e
n
t
 
N
e
t
s
 
O
n
l
y
*
*
 
–
 
t
h
e
 
r
u
l
e
 
i
s
 
a
d
d
e
d
 
t
o
 
t
h
e
 
*
*
A
l
l
 
N
e
t
s
*
*
 
–
 
*
*
A
l
l
 
N
e
t
s
*
*
 
c
e
l
l
 
o
f
 
t
h
e
 
c
l
e
a
r
a
n
c
e
 
m
a
t
r
i
x
 
i
n
 
t
h
e
 
*
*
C
l
e
a
r
a
n
c
e
s
*
*
 
v
i
e
w
.
 
 
*
*
D
i
f
f
e
r
e
n
t
 
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
*
*
 
–
 
t
h
e
 
r
u
l
e
 
i
s
 
a
d
d
e
d
 
t
o
 
t
h
e
 
*
*
A
l
l
 
N
e
t
s
*
*
 
–
 
*
*
A
l
l
 
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
s
*
*
 
c
e
l
l
 
o
f
 
t
h
e
 
c
l
e
a
r
a
n
c
e
 
m
a
t
r
i
x
 
i
n
 
t
h
e
 
*
*
C
l
e
a
r
a
n
c
e
s
*
*
 
v
i
e
w
.
 
 
*
*
S
a
m
e
 
N
e
t
 
O
n
l
y
*
*
 
–
 
t
h
e
 
r
u
l
e
 
i
s
 
a
d
d
e
d
 
t
o
 
t
h
e
 
*
*
S
a
m
e
 
N
e
t
 
C
l
e
a
r
a
n
c
e
*
*
 
c
e
l
l
 
f
o
r
 
*
*
A
l
l
 
N
e
t
s
*
*
 
i
n
 
t
h
e
 
*
*
P
h
y
s
i
c
a
l
*
*
 
v
i
e
w
.
 
 
*
*
S
a
m
e
 
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
*
*
 
–
 
t
h
e
 
r
u
l
e
 
i
s
 
a
d
d
e
d
 
t
o
 
t
h
e
 
*
*
S
a
m
e
 
N
e
t
 
C
l
e
a
r
a
n
c
e
*
*
 
c
e
l
l
 
f
o
r
 
*
*
A
l
l
 
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
s
*
*
 
i
n
 
t
h
e
 
*
*
P
h
y
s
i
c
a
l
*
*
 
v
i
e
w
.
If there are rules that have been added to a parameter set directive prior the migration and that are not presented in the **Physical** and **Electrical** views of the Constraint Manager, those rules will automatically be created as advanced rules presented on the All Rules view when the Constraint Manager is accessed from the PCB. The advanced rules are created upon migrating from the older rules management system and subsequent ECO from the schematic to the PCB .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.