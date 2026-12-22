# Searching for & Placing Components

_Source: https://www.altium.com/documentation/altium-designer/schematic/searching-placing-components_

The heart of any electronics design is the components. The component that you ultimately solder onto the board needs to be represented, or modeled, in each design domain as a symbol on the schematic, as a SPICE model in the simulator, as a footprint on the board, and as a 3D STEP model in the file you hand off to the mechanical designer.
Learn more about [Building & Maintaining Your Components and Libraries](/documentation/altium-designer/components-libraries) .
Altium Designer's *Components* panel provides a powerful interface that you can use to interact with all your components - both Workspace and non-Workspace. You can search for the required component by specifying the category and using straightforward search mode by entering a query (a full or partial component name, value, etc.) in the search field. Additionally, the panel provides a filter-based parametric (faceted) search capability for specifying target component parameters for your Workspace components. The panel also offers options to edit a Workspace component through the [Component Editor in its Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing) , view the component in its source Workspace, and perform component management functions such as component creation and cloning or editing the selected component's Part Choices and Type. A component can be placed on the schematic by dragging it or using the **Place** command from the component's right-click menu.
And while you can, of course, create your own components, Altium Designer provides a powerful Manufacturer Part Search panel that can be used to search for real-world manufactured parts. If you have a Workspace, you can save those parts in that Workspace and then access them through the *Components* panel. This process involves creating a new Workspace component - using the Component Editor in its Single Component Editing mode - and saving to your Workspace.
The *Components* panel provides direct access to available [Workspace components](/documentation/altium-designer/components-libraries#WSL) and [database](/documentation/altium-designer/components-libraries/database-libraries) and [file-based](/documentation/altium-designer/components-libraries/file-based-libraries) library components in Altium Designer.
The panel sources components from a [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) and any open or installed libraries. The panel offers full details of the selected component (Parameters, Models, Part Choices, Supplier data, etc.), component comparison, and for Workspace components, a filter-based parametric search capability for specifying target component parameters.
[![](../../../reference-pics/Pnl_Components_NormalMode_AD26.webp)](../../../reference-pics/Pnl_Components_NormalMode_AD26.webp)
The *Components* panel in its normal mode
[![](../../../reference-pics/Pnl_Components_CompactMode_AD26_9.webp)](../../../reference-pics/Pnl_Components_CompactMode_AD26_9.webp)
The *Components* panel in its compact mode
The *Components* panel uses the basic search engine functionality and view that is applied in the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) . While the *Manufacturer Part Search* panel harnesses the *Altium Parts Provider* service and focuses on the component manufacturer and supplier data searches, the *Components* panel is populated with ready-to-place components from your [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) and database and file-based library sources.
For Workspace components, only the latest revision of each component is presented in the panel.
While much of the functionality for working with components is available through the
Components
panel, you can also use the
Explorer panel
– essentially the former provides a subset of the functionality available through the latter, and focused with respect to component management. There will be some features relating to components themselves that can still only be performed through the
Explorer
panel (adding datasheets without editing, changing states, deletion of components and models en masse, etc), but these would be more for atypical, edge cases, or as part of administration/Workspace structuring activities. Remember that the component is just one content type – the
Explorer
panel comes into its own for the entire gamut of content types supported by a Workspace. For example, the creation and management of component templates – very much a relevant entity for components – can be carried out only from within the
Explorer
panel (unless templates are created at the time of library import using the
Library Importer
).
## Components Panel Access
To open the *Components* panel, select **View » Panels » Components** from the main menus or the **Components** option from the ![](../../../reference-pics/AD-But_Panels.webp) button menu at the lower right of the main screen. Using a responsive design configuration, the panel layout will dynamically adapt between full-screen normal mode ( ![](../../../reference-pics/ExpandedButton_AD21.webp) ) and its compact mode ( ![](../../../reference-pics/CollapseExpandbutton_AD21.webp) ) where the Categories/Filters options collapse to menus.
From within a schematic document, use the **P, P** keyboard shortcut to open the *Components* panel. You can also use the **Place » Part** command from the main menus, the **Place** **»** **Part** command from the right-click menu of the schematic editor design space, or the **Part** button ( ![](../../../reference-pics/Component_SCH_ActiveBar_AD22_10.webp) ) on the **Active Bar** .
From within a PCB document, use the **P, C** keyboard shortcut to open the *Components* panel. You can also use the **Place » Component** command from the main menus, the **Place** **»** **Component** command from the right-click menu of the PCB editor design space, or the **Component** command ( ![](../../../reference-pics/Component_PCB_ActiveBar_AD22_10.webp) ) on the **Active Bar** .
At the first launch of the *Components* panel in the current Altium Designer session, the following controls are available when connected to a Workspace:
**Use Existing Components** – click to browse the component type currently selected in the panel's top drop-down.
**Delete Existing Components** – click to open the *Delete Existing Components* dialog followed by the **Data Cleanup** page of your Workspace's **Settings** where you can select the content types to be removed.
**Import Library** – click to open the standard Windows *Open* dialog then select a database or file-based library saved on your local or network folder. After opening a library file, the [Library Importer in its Simple mode](/documentation/altium-designer/components-libraries/importing-existing-libraries-workspace#SimpleMode) will launch with the selected library loaded.
**Create Component** – click to open the [Create New Component dialog](/documentation/altium-designer/unifiedcomponent-dlg-createnewcomponentcreate-new-component-ad) followed by the Component Editor in [Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing) ready to define a new component.
[![](../../../reference-pics/Pnl_Components_Welcome_AD24_2.webp)](../../../reference-pics/Pnl_Components_Welcome_AD24_2.webp)
The panel’s **Categories** pane (or the drop-down menu in compact mode) lists all available Workspace components under the **All** category entry and any available libraries. When the panel is in its normal mode, click the **Categories** list icon ![](../../../reference-pics/Component_Filter_20.webp) or the **«** icon to collapse or expand the display of the column and use the ![](../../../reference-pics/AD-But_Info-Details.webp) button (top right) to toggle the visibility of the component **Details** pane. When sifting through the **Categories** pane, the **Up/Down** and **PgUp/PgDn** keyboard shortcuts may be used to walk through the list. The **Left/Right** keyboard shortcuts may be used to open and close the individual branches.
The **Categories** grouping for Workspace components is derived from the **Component Type** parameters associated with each component. For example, if the `Component Type` for a component has been specified as `Resistor` , then that component will be listed under the **Resistor** category in the *Components* panel (regardless of the workspace folder it resides in).
To specify or change a component's type
on-the-fly
, right-click on its entry then select the
Operations » Change Component Type
option from the context menu to open the
Choose component type dialog
.
A component's Type parameter is established:
when creating a new component, in the initial Create new component dialog.
during a library import process , or when Acquiring a part from the Manufacturer Part Search panel.
when editing a component in the Single Component Editor ( Advanced Settings ) or with the Batch Component Editor .
Component Types are managed (created/edited/removed) on the [Data Management – Component Types page](/documentation/altium-designer/preferences/data-management#component_types) of the *Preferences* dialog. The dialog's **Templates** button opens the *Edit Templates* dialog, where the [Component Template](/documentation/altium-designer/components-libraries/workspace-component-templates) associated with each Component Type can be specified or changed.
**NOTE:** The **Category** a component is listed under is defined by its Component Type parameter, and is not related to the Workspace folder it resides in. Therefore, if you move a component to a different folder through the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , such a change will not be reflected in the *Components* panel.
## Operations Menu
The operations menu options provide you the ability to set file-based libraries preferences, perform searches, and specify if component models collection is visible. To access these options, select the operations menu ![](../../../reference-pics/AD-But_LibraryManagement.webp) button at the top right of the panel.
Create Component – select to open the Create new component dialog followed by the Component Editor in Single Component Editing mode ready to define a new component.
Import Library – select to open the standard Windows Open dialog and select a database or file-based library saved on your local or network folder. After opening a library file, the Library Importer in its Simple mode will launch with the selected library loaded.
Clean-up Library – select to open the Delete Existing Components dialog followed by the Data Cleanup page of your Workspace's Settings where you can select the content types to be removed.
Models – select to include library model collection entries in the Categories listing. The additional entries in this browsing mode include Symbol, Footprint and Simulation model collections sourced from the connected Workspace, and also installed PCB footprint libraries ( *.PcbLib ).
File-based Libraries Preferences – select to open the Available File-based Libraries dialog, where you may view controls to add database and file-based libraries to or remove libraries from the current project, install libraries, and specify library search paths. Refer to the Managing Available Database and File-based Libraries section of the Searching for Components in File-based & Database Libraries page to learn more.
File-based Library Search – select to open the File-based Libraries Search dialog, where you may search for a component when you do not know which database or file-based library contains it or if it is even available. Refer to the Searching for Components in Database and File-based Libraries section of the Searching for Components in File-based & Database Libraries page to learn more.
Refresh – click to quickly refresh the panel. The current component selection will be saved.
## Components List
Within the component listing grid itself, the content that is included in the list is managed by:
Setting the component listing sort order – click a column heading to sort the component listing by that column data. Click the heading again to reverse the sort order.
Setting the order of the displayed columns – drag and drop a column heading to a new position.
Specifying which parameter columns are shown – right-click in a column header and choose **Select Columns** to open the *Select Columns* dialog using which you can control a parameter column’s visibility and move its positional order. ![The Select columns dialog](../../../reference-pics/Pnl_Components_Dlg_SelectColumns_AD26.webp)
The *Select columns* dialog
 
 
T
h
e
 
d
i
a
l
o
g
 
l
i
s
t
s
 
a
l
l
 
p
o
s
s
i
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
 
t
h
a
t
 
c
a
n
 
d
i
s
p
l
a
y
 
i
n
 
t
h
e
 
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
s
*
 
p
a
n
e
l
.
 
W
h
e
n
 
a
n
 
i
t
e
m
 
d
i
s
p
l
a
y
s
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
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
l
e
.
w
e
b
p
?
s
1
4
0
d
1
7
8
5
4
1
3
9
3
4
5
8
7
)
 
,
 
t
h
a
t
 
c
o
l
u
m
n
 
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
 
t
h
e
 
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
s
*
 
p
a
n
e
l
.
 
W
h
e
n
 
a
n
 
i
t
e
m
 
d
i
s
p
l
a
y
s
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
I
c
n
_
H
i
d
d
e
n
.
w
e
b
p
?
s
1
3
6
d
1
7
8
5
4
1
3
9
7
2
5
4
0
)
 
,
 
t
h
a
t
 
c
o
l
u
m
n
 
w
i
l
l
 
*
n
o
t
*
 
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
 
t
h
e
 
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
s
*
 
p
a
n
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
 
s
y
m
b
o
l
s
 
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
 
s
h
o
w
/
h
i
d
e
 
f
u
n
c
t
i
o
n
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
 
c
o
n
t
r
o
l
 
d
i
s
p
l
a
y
 
o
f
 
a
l
l
 
c
o
l
u
m
n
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
H
e
a
d
e
r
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
l
e
.
w
e
b
p
?
s
1
4
0
d
1
7
8
5
4
1
4
1
4
3
9
1
7
)
 
/
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
H
e
a
d
e
r
_
I
c
n
_
H
i
d
d
e
n
.
w
e
b
p
?
s
1
3
2
d
1
7
8
5
4
1
4
1
8
5
7
2
8
)
 
i
c
o
n
 
i
n
 
t
h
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
 
b
a
r
.
 
W
h
e
n
 
s
o
m
e
 
c
o
l
u
m
n
s
 
a
r
e
 
v
i
s
i
b
l
e
 
a
n
d
 
o
t
h
e
r
s
 
a
r
e
 
h
i
d
d
e
n
,
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
H
e
a
d
e
r
_
I
c
n
_
P
a
r
t
V
i
s
i
b
l
e
.
w
e
b
p
?
s
1
4
0
d
1
7
8
5
4
1
4
2
7
4
6
4
0
)
 
i
c
o
n
 
i
s
 
s
h
o
w
n
.
 
 
H
o
v
e
r
 
t
h
e
 
c
u
r
s
o
r
 
o
v
e
r
 
t
h
e
 
h
e
a
d
e
r
 
b
a
r
 
o
f
 
t
h
e
 
s
e
c
o
n
d
 
c
o
l
u
m
n
 
a
n
d
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
I
c
n
_
F
i
l
t
e
r
.
w
e
b
p
?
s
1
1
2
d
1
7
8
5
4
1
4
5
1
9
3
4
0
)
 
i
c
o
n
 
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
 
f
r
o
m
 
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
o
o
s
e
 
t
h
e
 
c
o
l
u
m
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
.
 
 
U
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
3
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
B
t
n
_
U
p
.
w
e
b
p
?
s
2
6
2
d
1
7
8
5
4
1
4
7
3
6
2
2
5
)
 
/
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
s
_
B
t
n
_
D
o
w
n
.
w
e
b
p
?
s
2
6
2
d
1
7
8
5
4
1
4
7
3
6
2
2
5
)
 
b
u
t
t
o
n
s
 
t
o
 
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
 
i
t
e
m
 
u
p
 
o
r
 
d
o
w
n
 
i
n
 
t
h
e
 
l
i
s
t
.
 
O
n
l
y
 
i
t
e
m
s
 
s
e
t
 
t
o
 
v
i
s
i
b
l
e
 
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
3
8
1
/
P
n
l
_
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
_
D
l
g
_
S
e
l
e
c
t
C
o
l
u
m
n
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
l
e
.
w
e
b
p
?
s
1
4
0
d
1
7
8
5
4
1
3
9
3
4
5
8
7
)
 
)
 
m
a
y
 
b
e
 
m
o
v
e
d
.
 
T
h
i
s
 
d
e
t
e
r
m
i
n
e
s
 
t
h
e
 
o
r
d
e
r
 
i
n
 
w
h
i
c
h
 
t
h
e
 
c
o
l
u
m
n
s
 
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
 
i
n
 
t
h
e
 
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
s
*
 
p
a
n
e
l
.
Grouping the list by column data – right-click in a column header, select the **Enable Columns Grouping** option then drag a column header (e.g., `Footprint` ) into the grouping space at the top of the list. The list entries will be collected under each unique parameter (e.g., type of footprint) from the specified grouping column. When using **Grouping** to collate components in the listing, there is a limit of 10,000 entries that can be accommodated.
Filtering the listing by a specific column entry – select ![](../../../reference-pics/AD-But_ColumnFilter.webp) in a column header to display a list of its unique parameter entries then select an entry to constrain the listed components to those that include the specified parameter (e.g., a footprint type code). Select the **All** option to reset the filter. Select **(Custom)** to open the *Filter Editor* dialog in order to further refine the filtering in the selected column.
### Displaying Columns
There are various manners in which you may display the contents within the *Components* panel. When right-clicking on the names of each column (Name, Description, Footprint) you may select from the following options, depending on how you wish to display the components:
![](../../../reference-pics/Components_Column_20.webp)
**Best Fit** – merges the contents from the **Name** and **Descriptions** columns together so they are closely placed, with no excess room between each column.
**Best Fit All Columns** – merges the contents from all columns together so they are closely placed, with no excess room between each column.
**Clear Sorting** – used to undo the sorting of columns.
**Enable Columns Grouping** – allows you to drag column headers by a specific column, allowing you to change the order of the **Name** , **Description** , and **Footprint** columns.
**Select Columns** – opens the *Select Columns* dialog, which allows you to select other columns you would like visible in this section.
**Apply Column Visibility to Child Categories** – in cases when the selected category has a child category, use this command to ensure the possibility of pushing column visibility settings from parent categories to child categories. This command is available only when a child category exists.
## Component Search and Functions
### Searching for Components
To search for available components in the *Components* panel, enter a phrase in the **Search** field and/or use the panel's **Categories** and **Filters** selections to narrow the component listing to your specific needs. Filters are supported for [Workspace components](/documentation/altium-designer/components-libraries#WSL) only, and as in the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) , the *Components* panel supports unit-aware (text to number) search filters. The search functionality prioritizes results according to the entered search criteria.
The *Search* function allows you to select then edit or add to an active *Search* string.
![](../../../reference-pics/Pnl_Components_SearchQuery_AD24_2.webp)
Click the 'active' search string to enter it into the *Search* field. You can reuse or edit that search from the *Search* field.
The
Search
field also supports searching with wildcards, denoted by an asterisk (*) in the string.
The *Find Similar Components* dialog accessed by right-clicking on a listed component, then selecting **Find Similar Components** , provides the possibility to define search preferences based on the selected component.
[![](../../../reference-pics/Find_Similar_Components_AD191.webp)](../../../reference-pics/Find_Similar_Components_AD191.webp)
The final search results will depend on the selected component type, be it Workspace or non-Workspace components, and your Workspace connection status. For example, Workspace components will often display more parameters than a non-Workspace component. To specifically gather components and parameters that are the same or different from the one selected, the drop-downs may be utilized to select **Same** , **Any** , or **Different** choices.
**Options and Controls of the Find Similar Components Dialog**
The dialog is divided into three primary sections that list the attributes of the chosen component, sectioned off by **Component** , **Parameters** , and **Models.**
Use the
Apply
button to test and fine tune search criteria to yield the desired results without closing the dialog.
### Attribute Grid
The data displayed in this region will depend upon the component that was clicked on while accessing the dialog.
The grid of attributes for the chosen component is divided into three columns:
Left Column - lists the names of all the attributes of the chosen component.
*Center Column* - lists the value of those attributes taken from the chosen component. To search for components with different values, enter the search pattern into the attribute value column directly; the '*' character can be used as a wildcard for finding any group of characters. For example, `C*` will find `C1` , `C2` , `C20` , `C397` , `Cap5` , etc. Edits made to the attribute value in the dialog will not alter the attributes of the reference component.
Right Column - provides a drop-down list of options used for specifying how the associated attribute should be used to find similar components. The options are:
 
 
A
n
y
 
-
 
f
i
n
d
 
s
i
m
i
l
a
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
 
w
i
t
h
 
a
n
y
 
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
i
s
 
a
t
t
r
i
b
u
t
e
.
 
 
S
a
m
e
 
-
 
f
i
n
d
 
s
i
m
i
l
a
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
 
w
i
t
h
 
t
h
e
 
s
a
m
e
 
v
a
l
u
e
 
s
e
t
 
f
o
r
 
t
h
i
s
 
a
t
t
r
i
b
u
t
e
 
a
s
 
t
h
a
t
 
o
f
 
t
h
e
 
c
h
o
s
e
n
 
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
 
 
D
i
f
f
e
r
e
n
t
 
-
 
f
i
n
d
 
s
i
m
i
l
a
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
 
w
i
t
h
 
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
 
v
a
l
u
e
 
s
e
t
 
f
o
r
 
t
h
i
s
 
a
t
t
r
i
b
u
t
e
 
a
s
 
t
h
a
t
 
o
f
 
t
h
e
 
c
h
o
s
e
n
 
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
### Additional Controls
**OK** *-* click to save your selected criteria and close the dialog.
**Apply** *-* click to test your search criteria to yield the desired results without closing the dialog.
### Placing Components
A selected component is placed on a schematic by dragging and dropping, selecting **Place** from its right-click context menu, using the ![](../../../reference-pics/AD-But_Place.webp) button in the **Details** pane, double-clicking on the entry for the required component, or using the **Enter** hotkey.
To place a component from the panel, you can:
Click the **Place** button in the **Component Details** pane – the cursor automatically moves to be within the bounds of the schematic sheet and the component appears floating on the cursor; position it and click to place. After placing a component, another instance of the same component will appear on the cursor; right-click to drop out of placement mode. [![Components panel, placing from component details pane](../../../reference-pics/Tutorial_PCB_Pnl_Components_Place_AD24_2.webp)](../../../reference-pics/Tutorial_PCB_Pnl_Components_Place_AD24_2.webp)
Right-click on the component and select **Place** from the context menu. The component appears floating on the cursor; position it and click to place. Note that if the panel is floating over the design space, it will fade to allow you to see the schematic and place the component. After placing a component, another instance of the same component will appear on the cursor; right-click to drop out of placement mode.
**Click, Hold&Drag** – click and drag the component from the grid region of the panel onto a schematic sheet. This mode requires that the cursor is held down; the component is placed when the cursor is released. After placing the component, you are free to select another component or another command. Drag & drop places a single instance of the component. If you need to place multiple instances, use the **Place** command/button, or double-click on the component entry.
Placing a component truly is simplicity itself. But before you do anything, first ensure that the schematic sheet (or PCB document) that is to receive the component is open in Altium Designer and is the active document. If documents are open across multiple windows, ensure also that the window containing that active schematic document has focus.
When working with Altium Designer across multiple windows, if the *Components* panel or *Explorer* panel are docked in any mode to a window without the target schematic in it, the **Place** command will remain grayed-out. This is because clicking within a docked panel focuses the window to which that panel is attached. With the panel floating, however, the required Altium window can be focused (the one with the active target schematic), and that window will keep focus when working inside the panel.
#### Placing a Multi-part Component
If the component being placed has multiple parts, the part selected under the symbol preview image in the **Models** region of the panel will be initially placed.
Once a part of a multi-part component is placed, it can be changed to another part of this component using the **Part** drop-down in the *Properties* panel when the part is selected, or it can be switched to the next available part using **Edit » Increment Part Number** command from the main menus or the **Part Actions » Increment Part Number** command from the part's right-click menu.
Altium Designer supports presenting a multi-part component as either a single symbol (all sub-parts) or multiple symbols (one for each individual sub-part) using only a single component through defined Normal and Alternate [display modes](/documentation/altium-designer/components-libraries/creating-schematic-symbol#display_modes) ( ![Show example](../../../reference-pics/Symbol_MultiPart_DisplayModes_AD24_4.webp) ).
If a multi-part component has empty sub-parts in its display mode (normal or alternate), these sub-parts are omitted during placement ( ![Show example](../../../reference-pics/MultiPart_EmptySubPartsOmittedPlacement_AD24_9.webp) ).
If a multi-part component only has primitives defined in one sub-part, the designator suffix is hidden when that sub-part is placed on a schematic sheet ( ![Show example](../../../reference-pics/MultiPart_DisplayModes_Placed_AD24_7.webp) ).
When a sub-part has no primitives for the currently selected display mode or a display mode has no primitives for the currently selected sub-part, the corresponding entry in the **Part** of **Mode** drop-down in the component's *Properties* panel is grayed out ( ![](../../../reference-pics/MultiPart_EmptyPartOrDisplayMode_AD24_10.webp) ). When such an entry is selected in the drop-down, warning icons will be shown ( ![](../../../reference-pics/MultiPart_EmptyPartOrDisplayMode_Warning_AD24_10.webp) ).
An [Unused sub-part in component](/documentation/altium-designer/schematic/design-validation#unused_sub_part_in_component) violation will not occur when running a design validation if a component has sub-parts without primitives and these sub-parts are not placed on the schematic.
### Filtering Through Components
When viewing Workspace components, the **Filters** pane is populated by selected filter options based on the current search and available parameters. Parametric filtering of the listed components provides further options for locating a specific component or type of component. Open the **Filters** pane from the ![](../../../reference-pics/AD-But_Filter.webp) button above the **Categories** pane. In the panel's compact mode, click the ![](../../../reference-pics/AD-But_Filter.webp) button to pop out the **Filters** as a panel extension.
Note that filters are only supported for [Workspace components](/documentation/altium-designer/components-libraries#WSL) . Use the Filter **Search** field within the pane to find a specific parameter filter.
| ❯ ❮ 1 Javascript ID: Pnl_Components_Filter |
|---|
The parametric search capability of the panel's **Filters** relies on suitable component parameter data being passed from the Workspace that hosts the Workspace components. As a result, the Filter functionality may be disabled when the software is connected to an older Altium server product. To enable the Filter for previous server versions, enable the `ComponentSearch.LegacyAFS.Filters` option in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Note that for a parameter to appear in the **Filters** pane, at least two different values for that parameter must be used by components in the selected category. Also, note that only a maximum of 100 of the most popular parameters (those used by more components in the connected Workspace, across all component types) are shown in the **Filters** pane. The following parameters (or those starting with the following names) are always shown at the top of the pane: `Power` , `Value` , `Resistance` , `Res` , `Capacitance` , `Case` , `Package` , `Tolerance` , `RoHS` , `Lead` .
The panel **Filters** options can be tailored to your needs by selecting particular parameter types as **Favorites** , which then shift to the top of the list for the current component Category. Hover to the right of a parameter filter’s name and click the ![](../../../reference-pics/Star_Favorite_AD191.webp) icon to set the filter as a Favorite. Favorite filter settings apply to and are saved for individual component Categories.
![](../../../reference-pics/Pnl_Components_Filter_AddToFavorites1_AD24.webp)
For Workspace components, the right-click menu offers options to edit the component through the Component Editor ( **Edit** ) and perform component management functions such as component creation and cloning, or editing the selected component's Part Choices and Type ( **Operations** ).
![](../../../reference-pics/Components_Commands_24_7.webp)
Additional information options in the component **Details** pane include: viewing a model image, viewing online datasheets ( **References** ), live Supplier information ( **Part Choices** ), seeing where the part has been used in Workspace projects, managed sheets, and reuse blocks ( **Where Used** ), and through the right-click menu, the ability to copy selected or all component parameter data (technical details) in a tab-delimited format, and resetting parameters marked as favorites to the five default parameters.
[![](../../../reference-pics/Details_Components_Panel2_AD_20.webp)](../../../reference-pics/Details_Components_Panel2_AD_20.webp)
When browsing the components in a connected [Altium 365 Workspace](/documentation/altium-365) and if any issues regarding the health of the selected component are found, an indication of it will be presented by the ![](../../../reference-pics/ErrorIcon_AD21_9.webp) (for errors) or ![](../../../reference-pics/FatalErrorIcon_AD21_9.webp) (for fatal errors) icon in the **Component issues** line above the component parameter list. The number at the right of the icon indicates the number of found issues. Click the down arrow at the right of the number to see the short descriptions of the issues.
[![An example of library health issues found.](../../../reference-pics/Components_LibraryHealthIssues_AD21_9.webp)](../../../reference-pics/Components_LibraryHealthIssues_AD21_9.webp)
An example of library health issues found.
Your Workspace library health can be explored in more detail through the Library Health dashboard page accessible from the Altium 365 Workspace browser interface. See [Library Health Dashboard](/documentation/altium-365/workspace-components#CHD) to learn more.
You can use the custom filtering feature to further refine filtering in the *Components* panel. ​​​​​​
[![](../../../reference-pics/FilterRules.webp)](../../../reference-pics/FilterRules.webp)
The feature is available by:
1. clicking the filter ( ![](../../../reference-pics/Icon_Filter.webp) ) icon in the header to display the Filter dropdown,
2. which supports filtering by selecting a **Filter Value** (the default), or by configuring a user-defined **Filter Rule** . If you select a value from the list, it is automatically converted into an expression (which can then be edited).
3. If you select **Filter Rules** to define your own filter, you then choose an operator from the first dropdown,
4. then either select or enter a filter value in the second dropdown.
5. The current filter is displayed below the result list, click the ![](../../../reference-pics/Icon_EditFilter.webp) button to open the *Filter Editor* dialog and edit your filter.
### Where Used
Select a Workspace component in the *Components* panel to view information about where the latest revision of it is currently used in the **Where Used** region. The region provides quick-filter information for:
**Projects** – the Workspace projects in which the component has been used. Information is *only* presented once the project has been saved to the Workspace.
**Managed Sheets** – the managed schematic sheets on which the component has been used.
**Reuse Blocks** – the Reuse Blocks stored as part of a connected Workspace's library.
Note that the tabs will only be displayed if an entity exists in the Workspace that uses the selected component.
[![](../../../reference-pics/Pnl_Components_WhereUsed_AD23_10.webp)](../../../reference-pics/Pnl_Components_WhereUsed_AD23_10.webp)
If a component is used not in all [design variants](/documentation/altium-designer/design-variants) of a Workspace project, the project's entry in the **Where Used** region will show the number of variants in which the component is used and the total number of variants for this project, as well as the list of variants in which the component is used ( ![](../../../reference-pics/WhereUsed_Variants_Pnl_Components_AD25_1.webp) ).
### Component Data Caching
When using the *Components* panel, the data for Workspace components are cached to the local machine from the Workspace. This provides an offline access mode for Workspace components when Altium Designer is not connected to the Workspace, and therefore allows normal component browsing and placement, etc.
At the first launch of the *Components* panel in the current Altium Designer session, a warning will be shown in the panel when in offline mode, along with controls to keep using the cached component data or to clear the cache.
[![](../../../reference-pics/Pnl_Components_OfflineMode_AD24_2.webp)](../../../reference-pics/Pnl_Components_OfflineMode_AD24_2.webp)
Click the **Use Cached Data** to use the cached components. This condition will be indicated by the **Offline mode – cached data is being used** warning text in the lower bar of the panel’s component list pane. Note that **Filters** are not enabled in this mode.
The cache builds up component data over time and may be cleared at any time (for all Workspaces) using the **Clear Cache** option that is available under **Known Servers** in the [Data Management – Servers page](/documentation/altium-designer/preferences/data-management#servers) of the *Preferences* dialog.
Caching behavior will only present cached components from the currently connected Workspace(s), such as
Altium 365 Workspace
, meaning certain cached data may be disabled. This behavior may be managed from the
Data Management – Servers
page of the
Preferences
dialog.
### Part Choices List
Edit the [Part Choices List](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#part-choices) associated with a Workspace component by selecting the **Operations » Create/Edit Part Choices** option from the entry’s right-click menu.
Use the following *Edit Part Choices* dialog’s ![](../../../reference-pics/AD-But_Add.webp) button to open the *Add Part Choices* dialog, which will automatically search for part manufacturers by the selected component's `Name` parameter. Deselect the predefined search term to manually search for alternatives. Functionally, the dialog is a modal version of the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) .
[![](../../../reference-pics/Components_EditPartChoice_AddPartChoice_24_7.webp)](../../../reference-pics/Components_EditPartChoice_AddPartChoice_24_7.webp)
Part Choice list can be ranked by selecting an appropriate star icon level, where the list will automatically be reordered with the highest-ranked manufacturer choice at the top.
[![](../../../reference-pics/Dlg_EditPartChoices_AD23_8.webp)](../../../reference-pics/Dlg_EditPartChoices_AD23_8.webp)
Part Choices are carried with the component wherever its data is applied, such as in a Schematic design, BOM document, Output Report, and so on.
When a component is selected in the *Components* panel, its part choice list can be seen in the **Part Choices** region of the **Details** pane. Base information (stock, median unit price, and manufacturer lifecycle) on the related part choice is also available at the top of the **Details** pane. The associated colored stripe indicates the fundamental suitability of the part for use based on its deduced Lifecycle state – for example, a component flagged as `Obsolete` (red) is not recommended over one rated for `Volume Production` (green). Hover over a colored stripe to see its Manufacturer Lifecycle state.
![](../../../reference-pics/Pnl_Components_ManufacturerLC_AD24_2.webp)
If you use the SiliconExpert or Z2Data integration functionality, additional data and controls may be available at the top of the **Details** pane. Refer to the [Pulling Part Data from SiliconExpert](/documentation/altium-designer/components-libraries/pulling-siliconexpert-part-data) and [Pulling Part Data from Z2Data](/documentation/altium-designer/components-libraries/pulling-z2data-part-data) pages to learn more.
If you have the
Part Choice Revision Control
feature enabled for your Workspace, selecting the
Operations » Create/Edit Part Choices
option will open the Component Editor (in its
Single Component Editing
or
Batch Component Editing
mode) instead of the
Edit Part Choices
dialog. Apply any required changes to the part choices and save the component(s) back to the Workspace into the next component revision(s).
## Components Panel Right-click Menu
![](../../../reference-pics/Components_RCMenu_24_7.webp)
The right-click pop-up menu for the panel provides the following commands:
**Place [ComponentName/FootprintName/SimulationModelName]** – use to place the currently selected component or simulation model onto the active schematic document or currently selected footprint onto the active PCB document.
**Find Similar Components** – use to open the Find Similar Components dialog to set up search criteria to find components similar to the selected component.
**Navigate to [ComponentName]** – use to open the chosen Workspace component in the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , where you can access detailed Item information and manage the revision and lifecycle settings for the Items, as well as where-used and supply chain detail, amongst other options.
**Edit** – click to edit the selected Workspace component(s) through the Component Editor (in its [Single Component Editing](/documentation/altium-designer/components-libraries/single-component-editing) or [Batch Component Editing](/documentation/altium-designer/components-libraries/batch-component-editing) mode) or selected domain model (symbol, footprint, or simulation model) in its editor. If the current component type is different from the template that is currently being used, the ![](null) *Change component type* dialog will open ( ![](../../../reference-pics/ChangeComponentType_AD20.webp) ). Use the dialog to change the component type of the selected component.
**Create** – click to open the *Create new component* dialog to select the type of component when adding a new component.
**Delete** – click to delete the selected component(s) from your connected Workspace.
**Operations** – use to access a drop-down menu of additional functions for Workspace components as described below.
 
 
*
*
S
u
b
m
i
t
 
R
e
q
u
e
s
t
*
*
 
–
 
u
s
e
 
t
o
 
a
c
c
e
s
s
 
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
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
d
e
f
i
n
i
t
i
o
n
s
.
 
I
f
 
n
o
 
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
 
d
e
f
i
n
i
t
i
o
n
s
 
a
r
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
 
f
o
r
 
t
h
e
 
P
a
r
t
 
R
e
q
u
e
s
t
s
 
p
r
o
c
e
s
s
 
t
h
e
m
e
,
 
t
h
e
 
*
*
S
u
b
m
i
t
 
R
e
q
u
e
s
t
*
*
 
b
u
t
t
o
n
 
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
 
(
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
)
.
 
Y
o
u
 
m
a
y
 
n
e
e
d
 
t
o
 
s
i
g
n
 
o
u
t
 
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
 
a
n
d
 
b
a
c
k
 
i
n
 
a
g
a
i
n
 
o
r
 
r
e
s
t
a
r
t
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
 
t
o
 
r
e
f
r
e
s
h
.
 
 
*
*
D
o
w
n
l
o
a
d
*
*
 
–
 
u
s
e
 
t
o
 
d
o
w
n
l
o
a
d
 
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
m
p
o
n
e
n
t
(
s
)
 
t
o
 
a
 
z
i
p
p
e
d
 
c
o
m
p
i
l
e
d
 
[
I
n
t
e
g
r
a
t
e
d
 
L
i
b
r
a
r
y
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
-
l
i
b
r
a
r
i
e
s
/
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
-
l
i
b
r
a
r
i
e
s
/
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
)
 
(
 
`
*
.
I
n
t
L
i
b
`
 
)
,
 
w
i
t
h
 
i
t
s
 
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
 
p
a
c
k
a
g
e
 
(
 
`
*
.
L
i
b
P
k
g
`
 
)
 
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
 
f
i
l
e
s
.
 
S
e
l
e
c
t
 
m
u
l
t
i
p
l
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
 
e
n
t
r
i
e
s
 
t
o
 
d
o
w
n
l
o
a
d
 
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
 
i
n
 
a
 
s
i
n
g
l
e
 
s
e
s
s
i
o
n
.
 
 
*
*
M
a
k
e
 
a
 
c
o
p
y
*
*
 
–
 
c
l
i
c
k
 
t
o
 
c
o
p
y
 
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
m
p
o
n
e
n
t
.
 
T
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
 
e
d
i
t
o
r
 
o
p
e
n
s
 
i
n
 
t
h
e
 
*
S
i
n
g
l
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
 
E
d
i
t
o
r
*
 
m
o
d
e
.
 
 
*
*
C
h
a
n
g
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
 
T
y
p
e
*
*
 
–
 
u
s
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
 
!
[
]
(
n
u
l
l
)
 
*
C
h
o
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
 
t
y
p
e
*
 
d
i
a
l
o
g
 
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
3
8
1
/
C
h
o
o
s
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
T
y
p
e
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
.
B
M
G
E
T
f
G
9
q
g
a
D
g
1
r
Y
t
6
Y
o
D
E
C
8
H
.
6
u
V
e
n
)
 
)
 
,
 
f
r
o
m
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
a
l
t
e
r
 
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
m
p
o
n
e
n
t
'
s
 
t
y
p
e
 
t
o
 
o
n
e
 
o
f
 
t
h
e
 
o
t
h
e
r
 
e
x
i
s
t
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
 
t
y
p
e
s
 
i
n
 
t
h
e
 
l
i
s
t
.
 
T
h
e
 
d
i
a
l
o
g
 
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
 
r
e
g
a
r
d
i
n
g
 
a
n
y
 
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
e
m
p
l
a
t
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
 
w
i
t
h
 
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
 
t
y
p
e
 
a
n
d
 
t
h
e
 
f
o
l
d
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
n
n
e
c
t
e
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
 
i
n
t
o
 
w
h
i
c
h
 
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
a
t
 
t
y
p
e
 
c
a
n
 
b
e
 
f
o
u
n
d
/
s
a
v
e
d
.
 
C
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
3
8
1
/
A
D
-
B
u
t
_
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
-
8
4
x
2
1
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
l
w
Q
M
P
n
V
p
A
h
Z
s
1
z
w
h
r
m
T
6
.
Y
7
9
0
P
v
b
z
q
C
g
)
 
b
u
t
t
o
n
 
t
o
 
m
a
n
a
g
e
 
t
h
e
 
l
i
s
t
 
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
s
 
o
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
c
o
m
p
o
n
e
n
t
_
t
y
p
e
s
)
 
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
C
h
a
n
g
e
 
S
t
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
 
r
e
v
i
s
i
o
n
 
s
t
a
t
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
m
p
o
n
e
n
t
(
s
)
.
 
A
f
t
e
r
 
u
s
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
t
h
e
 
[
B
a
t
c
h
 
s
t
a
t
e
 
c
h
a
n
g
e
 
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
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
i
t
e
m
s
/
m
a
n
a
g
i
n
g
-
r
e
v
i
s
i
o
n
-
l
i
f
e
c
y
c
l
e
#
b
a
t
c
h
_
l
i
f
e
c
y
c
l
e
_
s
t
a
t
e
_
c
h
a
n
g
e
s
)
 
o
p
e
n
s
,
 
w
h
i
c
h
 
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
e
v
i
s
i
o
n
 
s
t
a
t
e
 
o
f
 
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
(
s
)
.
 
 
*
*
C
r
e
a
t
e
/
E
d
i
t
 
P
a
r
t
 
C
h
o
i
c
e
s
*
*
 
–
 
u
s
e
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
*
E
d
i
t
 
P
a
r
t
 
C
h
o
i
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
,
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
c
r
e
a
t
e
 
o
r
 
e
d
i
t
 
t
h
e
 
p
a
r
t
 
c
h
o
i
c
e
s
 
l
i
s
t
 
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
 
I
f
 
y
o
u
 
h
a
v
e
 
t
h
e
 
[
P
a
r
t
 
C
h
o
i
c
e
 
R
e
v
i
s
i
o
n
 
C
o
n
t
r
o
l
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
-
l
i
b
r
a
r
i
e
s
/
a
d
d
i
n
g
-
s
u
p
p
l
y
-
c
h
a
i
n
-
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
-
c
o
m
p
o
n
e
n
t
#
p
a
r
t
_
c
h
o
i
c
e
_
r
e
v
i
s
i
o
n
_
c
o
n
t
r
o
l
)
 
f
e
a
t
u
r
e
 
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
,
 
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
 
c
o
m
m
a
n
d
 
w
i
l
l
 
o
p
e
n
 
t
h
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
 
E
d
i
t
o
r
 
i
n
 
i
t
s
 
[
S
i
n
g
l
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
 
E
d
i
t
i
n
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
-
l
i
b
r
a
r
i
e
s
/
s
i
n
g
l
e
-
c
o
m
p
o
n
e
n
t
-
e
d
i
t
i
n
g
)
 
o
r
 
[
B
a
t
c
h
 
C
o
m
p
o
n
e
n
t
 
E
d
i
t
i
n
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
-
l
i
b
r
a
r
i
e
s
/
b
a
t
c
h
-
c
o
m
p
o
n
e
n
t
-
e
d
i
t
i
n
g
)
 
m
o
d
e
.
 
 
*
*
F
u
l
l
 
I
t
e
m
 
H
i
s
t
o
r
y
*
*
 
–
 
u
s
e
 
t
o
 
a
c
c
e
s
s
 
a
 
d
e
t
a
i
l
e
d
 
v
i
e
w
 
f
o
r
 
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
 
o
p
e
n
e
d
 
a
s
 
a
 
n
e
w
 
t
a
b
b
e
d
 
v
i
e
w
 
w
i
t
h
i
n
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
.
 
T
h
e
 
[
I
t
e
m
 
V
i
e
w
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
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
/
i
t
e
m
s
/
a
c
c
e
s
s
i
n
g
-
d
e
t
a
i
l
e
d
-
v
i
e
w
)
 
p
r
o
v
i
d
e
s
 
a
 
h
i
g
h
l
y
 
d
e
t
a
i
l
e
d
 
v
i
e
w
 
o
f
 
t
h
e
 
R
e
v
i
s
i
o
n
 
a
n
d
 
L
i
f
e
c
y
c
l
e
 
h
i
s
t
o
r
y
 
o
f
 
a
 
s
p
e
c
i
f
i
c
 
I
t
e
m
,
 
a
s
 
w
e
l
l
 
a
s
 
s
h
o
w
i
n
g
 
a
l
l
 
o
f
 
t
h
e
 
e
l
e
m
e
n
t
s
 
t
h
a
t
 
m
a
k
e
 
u
p
 
t
h
a
t
 
I
t
e
m
.
 
T
h
e
 
v
i
e
w
 
a
l
s
o
 
i
n
c
l
u
d
e
s
 
a
 
T
i
m
e
l
i
n
e
.
 
U
s
e
 
t
h
e
 
T
i
m
e
l
i
n
e
 
t
o
 
e
x
a
m
i
n
e
 
t
h
e
 
e
x
a
c
t
 
t
i
m
e
 
a
n
d
 
d
a
t
e
 
o
f
 
a
n
y
 
c
h
a
n
g
e
 
m
a
d
e
 
t
o
 
t
h
e
 
R
e
v
i
s
i
o
n
 
l
e
v
e
l
 
o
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
 
S
t
a
t
e
 
o
f
 
t
h
a
t
 
I
t
e
m
 
a
n
d
 
w
h
o
 
m
a
d
e
 
t
h
e
 
c
h
a
n
g
e
.
**Refresh** – click to quickly refresh the panel. The current component selection will be saved.
## Component Compare Feature
The *Compare* feature allows you to compare the parameters of two selected components (parts). This feature is accessed by selecting two components in the grid region with the ![](../../../reference-pics/AD-But_Info-Details.webp) icon enabled (blue). The **Selected Component Details** region opens to the right of the grid region. The upper region (region 1 in the image below) displays an image, the name, description, and price of the selected components side-by-side. Click the **Datasheet** button to open the manufacturer's datasheet (if available) for the associated component. Click the **Place** button to place the component in the design space. The component will appear floating in the design space; click to place the component in the desired location. You can continue to place additional components or right-click or **Esc** to leave placement mode and return to the *Components* panel.
The lower region (region 2 in the image below) displays a side-by-side view of the components' parameters, with differences highlighted in red text for easy comparison.
[![](../../../reference-pics/Pnl_Components_Compare_Normal_AD24_2.webp)](../../../reference-pics/Pnl_Components_Compare_Normal_AD24_2.webp)
The *Compare* feature is also available when the *Components* panel is in compact mode, though it works a tad differently. This feature is accessed by selecting two components in the grid region. The **Selected Component Details** region opens below the grid region. The upper region displays the name, price, and view of the components' parameters, with differences highlighted in red text for easy comparison. The lower region displays a side-by-side view of the components' **Symbols** and **Models** .
[![](../../../reference-pics/Pnl_Components_Compare_Compact_AD24_2.webp)](../../../reference-pics/Pnl_Components_Compare_Compact_AD24_2.webp)
The
Compare
feature and functionality also is available in the
Manufacturer Part Search panel
.
## Editing Component Symbols and Footprints
The symbol and footprint of a given component can be hidden within the **Models** section of the **Details** pane, which is accessed by clicking ![Info button](../../../reference-pics/AD-But_Info-Details.webp) on the upper right. Once hidden, the symbol and footprint will be replaced with clickable links that revert the hidden items to their original view. Also included is the ability to scale the size of the displayed models. For both the symbols and footprints, click and drag the lower perimeter of the model area to resize the image.
[![](../../../reference-pics/mouse-475x281.webp)](../../../reference-pics/mouse-475x281.webp) [![](../../../reference-pics/ResizePanelModels.webp)](../../../reference-pics/ResizePanelModels.webp)
Note that the ability to hide and rescale the model views is also available in the **Details** pane of the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) .
For a Schematic Library ( `*.SchLib` ) file being browsed in the *Components* panel, the symbol and footprint of the selected component can be edited using the ![](../../../reference-pics/Pencil_Btn.webp) button at the bottom-right of the model preview.
[![](../../../reference-pics/Pnl_Components_EditSymbolFootprint_AD24_2.webp)](../../../reference-pics/Pnl_Components_EditSymbolFootprint_AD24_2.webp)
The ability to edit a footprint is made available when accessing the *Components* , as long as valid and linked footprints are already present.
## Component Selection Dialogs
The search engine and view used in the *Components* panel is also applied in other Altium Designer applications where a component choice is made. The component search functionality is included in these (modal) dialogs, along with an **OK** confirmation button and minor variations in the available action commands. The dialog is typically called *Component Search* .
ActiveBOM document – the Components search view is used when changing a Workspace component to an alternative component. Right-click on a listed component item and select Change [component name] from the context menu to open the Replace Component dialog.
Item Manager – the Components search view is used when manually choosing a Workspace component to replace the current component. Right-click on a listed component item and select Choose manually from the context menu to open the Replace Component dialog .
Variant Management – the Components search view is used when choosing an alternate component project variation. Select an Alternate part as a Component Variation, then Choose in the Edit Component Variation dialog to open the Replace Component dialog .
## Accessing and Placing Generic Components
This feature is in Open Beta and available when the `ComponentSearch.GenericComponents` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
![](../../../reference-pics/Pnl_Components_GenericComponents_AD24_2.webp)
To expedite the process of laying out the early stages of a design, the concept of standard, basic **Generic Components** is available. Generic components can quickly be placed in a design without the need to find and choose a specific manufacturer part from the available component sources. Generic components are intended as placeholders that are easily [replaced by a suitable component](/documentation/altium-designer/schematic/placed-components#replacing_generic_component) later in the design process – they also can be considered as virtual or parametric components.
To learn more about generic component creation, refer to the [Creating Generic Components](/documentation/altium-designer/components-libraries/generic-components) page.
When Altium Designer is [connected to a Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , the available Generic Components can be accessed from the panel where they are exposed when the **All** option is selected in the **Categories** pane – or from the top drop-down menu when the panel is in its compact mode. Click on the ![](../../../reference-pics/AD-But_Place.webp) button within a Generic Component tile to attach the component to the cursor for placement in the active schematic document. When the component is placed in a schematic, the symbol's pin, line and border primitives – effectively its outline – are colored red to indicate that a generic component is being used. Selecting the tile itself in the *Components* panel will open that component type category in the panel.
[![Placing a generic component from the Components panel](../../../reference-pics/Pnl_Components_GenericComponents_AccessPlacement_AD24.webp)](../../../reference-pics/Pnl_Components_GenericComponents_AccessPlacement_AD24.webp)
Placing a generic component from the *Components* panel
Since Generic Components must not be used in a final design, they will cause an ERC violation –
Generic Component
– when placed in a schematic. The level of that violation – a
Fatal Error
by default – is determined in the
Violations Associated with Components
section of the
Error Reporting settings
in the
Project Options
dialog (
Project » Project Options
).
Select a placed Generic Component to access its properties in the [Properties panel](/documentation/altium-designer/schematic/placed-components#generic_component_properties) , which provides only those settings and parameters that are relevant to this type of component. The available parameters are determined by the related [Component Template](/documentation/altium-designer/components-libraries/workspace-component-templates) ( `Resistors` in the example shown here). Parameter values can be manually entered, or selected from a drop-down menu list that offers values sourced from all the available components of that type.
[![](../../../reference-pics/Pnl_Components_GenericComponents_Parameters_AD24_2.webp)](../../../reference-pics/Pnl_Components_GenericComponents_Parameters_AD24_2.webp)
Specifying parameters of a generic component – selecting parameter values from the drop-downs.
[![](../../../reference-pics/Pnl_Components_GenericComponents_Parameters_Selected_AD24_2.webp)](../../../reference-pics/Pnl_Components_GenericComponents_Parameters_Selected_AD24_2.webp)
Specifying parameters of a generic component – the result.
## Support for Jumper Components
Jumpers, also referred to as wire links, allow you to replace routing with a Jumper component, which is often an essential ingredient to successfully designing a single-sided board. Altium Designer supports use of jumper components through a special component type of `Jumper` .
While you can start by placing the Jumper footprints directly onto the PCB, a suggested workflow starts at the schematic. To learn more, refer to the [Working with Jumper Components](/documentation/altium-designer/components-libraries/working-with-jumper-components#placing_jumpers_onto_the_schematic) page.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.