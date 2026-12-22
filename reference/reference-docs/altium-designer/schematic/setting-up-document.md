# Setting Up a Schematic Document

_Source: https://www.altium.com/documentation/altium-designer/schematic/setting-up-document_

To start capturing the schematic for your PCB design, add a new schematic document to the PCB project. To do this, right-click the project's entry in the *Projects* panel and select **Add New to Project » Schematic** command from the context menu (or use the **File » New » Schematic** command from the main menus).
## Grids and Cursors
Before placing objects in the schematic editor, set the grids to enable easier placement. There are three grid types: visible grids for navigation, snap grids for placement, and electrical grids that help when creating connections. Grids are document options, meaning that they are saved with the individual design, and therefore, grid settings may differ between one design document and the next. Set the grids initially in the **General** region of the *Properties* pane, which is accessed when no objects are selected in the design space.
![](../../../reference-pics/GridsCursors_SCH.webp?s8180d1746051136470)
The **Visible Grid** appears whenever the zoom level allows sufficient spacing and is displayed as either lines or dots. To turn the visible grid on or off in the current document, click the toggle **Visible Grid** button ( ![](../../../reference-pics/Btn_Visible2.webp) ) in the panel, choose the **View » Grids »** **Toggle Visible Grid** command from the main menus, or use the `Shift+Ctrl+G` keyboard shortcut.
The **Snap Grid** is the grid that the cursor is locked to when placing or moving schematic design objects. The current value of the snap grid is displayed on the left-hand side of the status bar. You can also use the **View » Grids » Set Snap Grid** command to set a specific value for the snap grid using the [Choose a snap grid size dialog](../../../reference-pics/Choose_a_Snap_Grid_Size.webp) .
Electrical grids override snap grids since they allow connections to be made to off-grid parts. Enable **Snap to Electrical Object Hotspots** (using the **View » Grids »** **Toggle Electrical Grid** command from the main menus or the `Shift+E` shortcut) so that when moving an electrical object in the design space, if it falls within the electrical grid range of another electrical object to which it could connect, it will snap to the fixed object and a hotspot (red cross) will appear. The electrical grid should be set slightly lower than the current snap grid otherwise it becomes difficult to position electrical objects one snap grid apart.
Grids can be quickly modified or toggled between enabled and disabled through keyboard or mouse shortcuts. For example, press `G / Shift+G` to cycle forward or back through the snap grid settings defined on the [Schematic - Grids](/documentation/altium-designer/preferences/schematic#grids) page of the *Preferences* dialog for the current measurement system in force (Imperial or Metric). You can also use the **View » Grids » Cycle Snap Grid** and the **View » Grids » Cycle Snap Grid (Reverse)** commands from the main menus. If you change the grid size in this manner, your entered setting (through the *Choose a snap grid size* dialog) will be lost since cycling only involves the currently chosen preset interval settings.
You can change the cursor type to suit your needs in the **Cursor** region of the [Schematic - Graphical Editing](/documentation/altium-designer/preferences/schematic#graphical_editing) page of the *Preferences* dialog. For example, a large 90-degree cross that extends to the edges of the design window ( `Large Cursor 90` option) can be useful when placing and aligning design objects.
Altium Designer components are designed on an Imperial grid. If you choose to use a metric grid, be aware that the pins will not fall on logical grid increments. You can use an Imperial grid with a Metric sheet. The sheet template and units are set in the Document Options Properties panel , which is displayed when nothing is selected on the schematic sheet.
## Applying a Schematic Template to the Schematic Sheet
A schematic template is a document that holds user-defined sheet size, border and title block descriptions that can be referenced by (i.e. linked to) a schematic sheet, which removes the need to define common attributes repeatedly. Available schematic templates can be applied to the active schematic sheet document as described below.
A schematic template can be selected as a default template for new schematic sheet documents. On the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog, either hover the cursor over the required template in the list on the **Templates** tab and click the **Set as Default** control in the **Default** column, or click the **Add** button on the **Defaults** tab and select **Schematic** in the **From Server** menu (to choose a Workspace Schematic Template from the connected Workspace) or **From File** menu (to choose a schematic document file ( `*.SchDoc` ) or schematic template file ( `*.SchDot` ) from your hard drive). The default schematic template will be shown in the list on the **Defaults** tab of the page.
To learn more about creating a schematic template, refer to the
Schematic Templates Creation
page.
### Applying a Template from the Properties Panel
The *Properties* panel for the active schematic document with no design objects selected in the design space displays the **Document Options** . In the **Formatting and Size** region of the **Page Options** section of the panel on the **General** tab, choose **Template** and then use the **Template** field to choose which template to use for the sheet. The list is grouped into Workspace templates (shared with you in the Workspace) and local, file-based templates.
[![When browsing the panel for the active schematic sheet, the](../../../reference-pics/SchematicTemplates_ReuseDocOptions_Template_AD21_9.webp)](../../../reference-pics/SchematicTemplates_ReuseDocOptions_Template_AD21_9.webp)
When browsing the panel for the active schematic sheet, the *Properties* panel reflects the revision chosen for a schematic template . After selecting a template (or updating a template ), the *Update Template* dialog opens that allows you to update to the current template. Afterward, an *Information* dialog opens, displaying that the template was updated.
![The Update Template dialog](../../../reference-pics/Update_Template_AD19.webp)
The *Update Template* dialog
**Options and Controls of the Update Template Dialog**
Choose Document Scope – choose one of the following options to determine the scope of the update:
 
 
*
*
J
u
s
t
 
t
h
i
s
 
d
o
c
u
m
e
n
t
*
*
 
–
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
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
 
d
o
c
u
m
e
n
t
 
o
n
l
y
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
i
t
s
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
.
 
 
*
*
A
l
l
 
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
s
 
i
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
 
p
r
o
j
e
c
t
*
*
 
–
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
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
 
d
o
c
u
m
e
n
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
s
 
i
n
 
t
h
e
 
a
c
t
i
v
e
 
p
r
o
j
e
c
t
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
t
h
e
i
r
 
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
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
s
.
 
S
c
h
e
m
a
t
i
c
s
 
t
h
a
t
 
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
 
c
l
o
s
e
d
 
w
i
l
l
 
b
e
 
o
p
e
n
e
d
.
 
 
*
*
A
l
l
 
o
p
e
n
 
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
s
*
*
 
–
 
c
h
o
o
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
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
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
 
d
o
c
u
m
e
n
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
 
o
p
e
n
 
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
s
 
(
r
e
g
a
r
d
l
e
s
s
 
o
f
 
p
a
r
e
n
t
 
p
r
o
j
e
c
t
)
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
t
h
e
i
r
 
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
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
s
.
Choose Parameter Actions – choose one of the following options to determine how parameter changes are handled:
 
 
*
*
D
o
 
n
o
t
 
u
p
d
a
t
e
 
a
n
y
 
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
*
*
 
–
 
c
h
o
o
s
e
 
t
o
 
l
e
a
v
e
 
a
l
l
 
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
 
s
o
u
r
c
e
d
 
f
r
o
m
 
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
 
t
e
m
p
l
a
t
e
 
u
n
c
h
a
n
g
e
d
.
 
 
*
*
A
d
d
 
n
e
w
 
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
 
t
h
a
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
 
t
e
m
p
l
a
t
e
 
o
n
l
y
*
*
 
–
 
c
h
o
o
s
e
 
t
o
 
a
d
d
 
a
n
y
 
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
 
t
h
a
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
 
t
e
m
p
l
a
t
e
 
b
u
t
 
d
o
 
n
o
t
 
c
u
r
r
e
n
t
l
y
 
e
x
i
s
t
 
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
 
 
*
*
R
e
p
l
a
c
e
 
a
l
l
 
m
a
t
c
h
i
n
g
 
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
*
*
 
–
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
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
f
 
e
a
c
h
 
p
a
r
a
m
e
t
e
r
 
f
o
u
n
d
 
t
o
 
e
x
i
s
t
 
i
n
 
b
o
t
h
 
t
h
e
 
t
e
m
p
l
a
t
e
 
a
n
d
 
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
 
p
r
e
s
e
n
t
 
i
n
 
t
h
e
 
t
e
m
p
l
a
t
e
.
Note that text and graphical objects defined in the schematic template cannot be selected or edited when the template is applied to a schematic sheet. These objects become a kind of watermark.
The only aspect in which an applied template can be changed is updating the placeholder text strings set as special strings with the values of the document, project, or variant parameters by changing these values in relevant locations: the **Parameters** tab of the **Documents Options** *Properties* panel, the [Parameters tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#parameters) , and the [Edit Project Variant dialog](/documentation/altium-designer/variant-management-dialog#Edit_Project_Variant_Dlg) , respectively.
### Applying a Template from the Design Menu
On the Schematic editor's main **Design » Sheet Templates** sub-menu, you have the ability to select a different Workspace or local template.
[![](../../../reference-pics/SchematicTemplates_DesignMenu_Local_AD23.webp)](../../../reference-pics/SchematicTemplates_DesignMenu_Local_AD23.webp)
[![](../../../reference-pics/SchematicTemplates_DesignMenu_Workspace_AD23.webp)](../../../reference-pics/SchematicTemplates_DesignMenu_Workspace_AD23.webp)
Select the **Load From File** command from the **Design » Sheet Templates » Local** sub-menu to browse and select a schematic template file on your hard drive. Select the **Manage Templates** command to open the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog
### Applying a Workspace Template when Using an Environment Configuration
In addition, a Workspace schematic template can be used as a configuration data item in one or more defined *Environment Configurations* . When connected to the Workspace and using an environment configuration that does not control the use of schematic templates, you can manually choose a revision of a schematic template. To do so, use the **Design » Sheet Templates » Set Template from server** command. This opens the *Choose Template* dialog, in which you can browse and select the required template in the Workspace.
[![Use the Set Template from server command to manually reuse (and switch between) schematic templates that are available to you.](../../../reference-pics/DwaCWS_SchematicTemplates_ManuallySetTemplate_AD21_9.webp)](../../../reference-pics/DwaCWS_SchematicTemplates_ManuallySetTemplate_AD21_9.webp)
Use the **Set Template from server** command to manually reuse (and switch between) schematic templates that are available to you.
You can also use local schematic templates in addition to using those from your Workspace should this be required.
For more information, see
Environment Configuration Management
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
### Updating a Template
To update a Workspace schematic template that is currently being used in the active schematic sheet to the latest revision of the associated schematic template item (or to refresh the local template that may have had its information changed in some way), use the ![](../../../reference-pics/Pnl_Properties_Schematic_DocumentOptions_UpdateTemplate_AD23.webp) button next to the **Template** drop-down in the **Document Options** *Properties* panel or select the **Design » Sheet Templates » Update Current Template** command from the main menus.
### Removing a Template from the Schematic Sheet
To remove the current schematic template used, choose the **Design** **» Sheet Templates »** **Remove Current Template** command from the main menus. After launching the command, the *Remove Template Graphics* dialog will open.
![The Remove Template Graphics dialog](../../../reference-pics/Remove_Template_Graphics.webp)
The *Remove Template Graphics* dialog
Use this dialog to define from which documents the current template will be removed - either the current document only, all schematic documents in the current (active) project (schematics that are currently closed will be opened), or all open schematic documents (regardless of parent project). After using this command, the entry for the currently used template will be blank.
When removing the current template from all schematic documents in the current project, all documents that are currently closed will be opened as the removal is performed. When removing the current template from all open schematic documents, it is removed regardless of the project to which a document belongs.
Alternatively, you can remove the template from use by switching to a different **Formatting and Size** mode ( **Standard** or **Custom** ) in the *Properties* panel.
## Document-level Parameters
Document-level parameters can be configured for each schematic document. The document parameters are defined in the *Properties* panel, which is accessed when no objects are selected in the schematic. The **Parameters** tab of the panel is where you add, edit or delete parameters for the schematic. Use the buttons above the list of parameters to display only parameters in the list, as shown in the image below.
Adding a parameter is done by clicking the **Add** button and then selecting **Parameter,** as shown in the image below. A new parameter named `Parameter n` will appear in the list. Click on the name, then enter the desired parameter name. Click in the **Value** column then enter the desired value of the parameter.
![](../../../reference-pics/Sch_Params_Doc2.webp)
To edit a parameter's value, click the cell in the **Value** column, then edit as needed.
To delete a parameter, select it in the list then click ![](../../../reference-pics/Trash_Can_Icon_Enabled_AD191.webp) . Within the panel, you will be asked to confirm the deletion. You can select one or more parameters in the list to delete at one time.
## Properties Panel
When the active document is a schematic document ( `*.SchDoc` ) and no design object is selected in the design space, the *Properties* panel presents the **Document Options** .
The **Document Options** *Properties* panel can also be accessed by double-clicking on the sheet border.
Many of this panel's options/controls are straightforward and require no further explanation. Those that do are described in the following sections.
**General Tab**
**Selection Filter**
![](../../../reference-pics/Schematic_Properties_AD20.webp)
The options in this section of the panel determine which schematic objects can be selected in the design space.
**General**
![](../../../reference-pics/General_Properties_AD_20_0.webp)
**Units** – quickly verify the active units from the Status Bar by looking at the **Grid** entry at the left-hand end of the bar. To toggle between the use of mils and mm measurement units for the active schematic sheet, use the **View » Toggle Units** command from the main menus.
**Visible Grid** – use the eye icon to show/hide the grid in the design space.
**Snap Grid** – enter the desired grid in the text box or use the `G` shortcut to cycle through the different grids.
 
 
*
*
S
n
a
p
 
t
o
 
E
l
e
c
t
r
i
c
a
l
 
O
b
j
e
c
t
 
H
o
t
s
p
o
t
s
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
u
s
e
 
t
h
e
 
s
n
a
p
 
g
r
i
d
 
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
 
o
b
j
e
c
t
'
s
 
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
 
h
o
t
s
p
o
t
s
 
o
r
 
u
s
e
 
t
h
e
 
`
S
h
i
f
t
+
E
`
 
s
h
o
r
t
c
u
t
.
**Snap Distance** – when the cursor is within the entered distance from an enabled object snap point (and snapping is enabled for the active layer), it will snap to that point.
**Page Options**
[![](../../../reference-pics/Page_Options_Properties_AD22_2.webp)](../../../reference-pics/Page_Options_Properties_AD22_2.webp)
Several options in this region need no explanation. The ones that do are described below.
Formatting and Size
 
 
*
*
T
e
m
p
l
a
t
e
*
*
 
m
o
d
e
 
–
 
s
e
t
 
t
h
e
 
p
a
g
e
 
s
i
z
e
 
a
n
d
 
f
o
r
m
a
t
 
b
y
 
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
 
a
 
r
a
n
g
e
 
o
f
 
p
r
e
d
e
f
i
n
e
d
 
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
 
t
e
m
p
l
a
t
e
s
.
 
A
 
s
c
h
e
m
a
t
i
c
 
t
e
m
p
l
a
t
e
 
i
s
 
a
 
d
o
c
u
m
e
n
t
 
t
h
a
t
 
h
o
l
d
s
 
u
s
e
r
-
d
e
f
i
n
e
d
 
s
h
e
e
t
 
s
i
z
e
,
 
b
o
r
d
e
r
 
a
n
d
 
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
 
d
e
s
c
r
i
p
t
i
o
n
s
 
t
h
a
t
 
c
a
n
 
b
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
d
 
b
y
 
(
l
i
n
k
e
d
 
t
o
)
 
a
 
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
,
 
r
e
m
o
v
i
n
g
 
t
h
e
 
n
e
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
 
t
h
e
s
e
 
c
o
m
m
o
n
 
a
t
t
r
i
b
u
t
e
s
 
r
e
p
e
a
t
e
d
l
y
.
 
T
h
e
 
l
i
s
t
 
i
n
c
l
u
d
e
s
 
l
o
c
a
l
 
a
n
d
 
W
o
r
k
s
p
a
c
e
 
t
e
m
p
l
a
t
e
s
 
f
o
u
n
d
 
i
n
 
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
 
[
D
a
t
a
 
M
a
n
a
g
e
m
e
n
t
 
–
 
T
e
m
p
l
a
t
e
s
 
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
d
a
t
a
-
m
a
n
a
g
e
m
e
n
t
#
t
e
m
p
l
a
t
e
s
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
 
N
o
t
e
 
t
h
a
t
 
a
 
d
e
f
a
u
l
t
 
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
 
n
e
w
 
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
s
 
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
 
o
n
 
t
h
a
t
 
p
a
g
e
 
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
T
e
m
p
l
a
t
e
*
*
 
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
 
m
e
n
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
 
a
 
l
i
s
t
 
o
f
 
W
o
r
k
s
p
a
c
e
 
a
n
d
 
l
o
c
a
l
 
t
e
m
p
l
a
t
e
s
,
 
a
n
d
 
i
f
 
r
e
q
u
i
r
e
d
,
 
u
s
e
 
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
6
1
0
/
R
e
f
r
e
s
h
_
B
u
t
t
o
n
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
)
 
b
u
t
t
o
n
 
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
 
t
e
m
p
l
a
t
e
 
t
h
a
t
 
m
a
y
 
h
a
v
e
 
h
a
d
 
i
t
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
 
c
h
a
n
g
e
d
 
i
n
 
s
o
m
e
 
w
a
y
.
Margin and Zones – defines the size of the sheet border graphics and its zone divisions. Uncheck the Show Zones box to hide the zone divisions in the border graphics.
 
 
V
e
r
t
i
c
a
l
 
–
 
s
e
t
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
d
i
v
i
s
i
o
n
s
 
(
r
o
w
s
)
 
i
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
s
h
e
e
t
 
m
a
r
g
i
n
.
 
T
h
e
 
a
l
p
h
a
-
n
u
m
e
r
i
c
 
z
o
n
e
 
l
a
b
e
l
i
n
g
 
t
y
p
e
 
i
s
 
d
e
f
i
n
e
d
 
b
y
 
t
h
e
 
O
r
i
g
i
n
 
s
e
t
t
i
n
g
.
 
 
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
 
–
 
s
e
t
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
d
i
v
i
s
i
o
n
s
 
(
c
o
l
u
m
n
s
)
 
i
n
 
t
h
e
 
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
 
s
h
e
e
t
 
m
a
r
g
i
n
.
 
 
O
r
i
g
i
n
 
–
 
s
e
t
s
 
w
h
i
c
h
 
c
o
r
n
e
r
 
o
f
 
t
h
e
 
d
o
c
u
m
e
n
t
 
s
h
e
e
t
(
s
)
 
t
h
e
 
p
e
r
i
m
e
t
e
r
 
z
o
n
e
 
a
l
p
h
a
-
n
u
m
e
r
i
c
 
i
n
d
i
c
a
t
o
r
s
 
w
i
l
l
 
b
e
g
i
n
 
f
r
o
m
 
(
z
o
n
e
 
p
o
s
i
t
i
o
n
 
A
-
1
 
o
r
 
1
-
A
 
)
.
 
 
M
a
r
g
i
n
 
W
i
d
t
h
 
–
 
s
e
t
 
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
 
(
i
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
 
u
n
i
t
s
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
 
p
a
g
e
 
e
d
g
e
 
a
n
d
 
e
a
c
h
 
o
f
 
t
h
e
 
f
o
u
r
 
b
o
r
d
e
r
 
l
i
n
e
s
 
a
s
 
i
n
d
i
c
a
t
e
d
 
b
y
 
t
h
e
 
a
r
r
o
w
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
 
w
i
t
h
 
e
a
c
h
 
e
n
t
r
y
 
f
i
e
l
d
.
**Parameters Tab**
**Parameters**
![](../../../reference-pics/Properties_Parametertab_AD20_Schematic.webp)
The *Properties* panel **Parameters** tab lists all available **Parameters** and **Rules** available in the current project document.
When using the
Constraint Manager
functionality, note that rules added in the
Properties
panel will not be detected and transferred when updating the PCB from the schematic. Only the design rules defined in the
Constraint Manager
will be transferred.
**All** button – select to view both **Parameters** and **Rules** .
**Parameters** button – select to only view **Parameters** .
**Rules** button – select to only view **Rules** .
Parameters When the same parameter exists in more than one location (Variant, Document, Project) and the Document parameter has no value, the parameter's value is inherited from the highest priority parameter that has a value (the parameter value defined in the schematic document overrides the value defined in the project options; the value defined in the variant overrides the value defined in the schematic document). When a Document parameter value is inherited (is being sourced from a Variant or Project parameter of the same name), the value is displayed in the *Properties* panel in gray italics, indicating that the parameter value is inherited. The Document parameter value can still be edited as required. The following parameters are reserved for internal use: `ConfigurationParameters` `IsUserConfigurable` While these parameters are not shown in the list, it is not possible to add user-defined parameters with these names.
 
 
N
a
m
e
 
a
n
d
 
V
a
l
u
e
 
c
o
l
u
m
n
s
 
–
 
l
i
s
t
s
 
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
 
g
r
o
u
p
e
d
 
b
y
 
t
y
p
e
.
**Rules**
 
 
N
a
m
e
 
a
n
d
 
V
a
l
u
e
 
c
o
l
u
m
n
s
 
–
 
t
h
e
s
e
 
l
i
s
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
 
s
p
e
c
i
f
i
e
d
 
r
u
l
e
s
 
a
n
d
 
t
h
e
i
r
 
v
a
l
u
e
s
.
**Add** – use the drop-down menu to select to add a **Parameter** or a **Rule** . Selecting to add a new **Rule** will open the *Choose Design Rule Type* dialog to specify the type of rule to be used when adding a parameter as a rule to a supported design object in the schematic domain or a schematic document.
![](../../../reference-pics/Pencil_Icon_AD18.webp) – only accessible when a rule is selected. Click to open the *Edit PCB Rule* dialog to edit the selected rule.
![](../../../reference-pics/Trash_Can_AD18.webp) – click to delete the currently selected parameter or rule.
When a design object is selected, the panel presents options specific to that object type. The following table lists the object types available for placement on a schematic sheet. Click a link to access the properties page for that object.
| Arc | Bezier |
|---|---|
| Blanket | Bus |
| Bus Entry | Comment |
| Compile Mask | Designator |
| Ellipse | Graphic |
| Generic Component | Harness Connector |
| Harness Connector Type | Harness Entry |
| Net Label | No ERC |
| Note | Offsheet Connector |
| Parameter | Parameter Set |
| Part | Polygon |
| Polyline | Port |
| Power Object | Probe |
| Rectangle | Round Rectangle |
| Sheet Entry | Sheet Symbol |
| Sheet Symbol Designator | Sheet Symbol Filename |
| Signal Harness | Text Frame |
| Text String | Wire |
| Pin |  |
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.