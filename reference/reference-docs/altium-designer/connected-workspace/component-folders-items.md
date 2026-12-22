# Working with Component Folders and Items

_Source: https://www.altium.com/documentation/altium-designer/connected-workspace/component-folders-items_

An important distinction to make between the *Explorer* panel and the *Components* panel:
In the *Explorer* panel, you are browsing in the tree on the left by **Folder Name** . When you click on a Folder in the *Explorer* panel, the components *stored* in that folder are listed in the panel. These components *do not* have to be of the same Component Type.
When you are browsing your Workspace components in the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) (or via the [browser-based interface](/documentation/altium-365/exploring-browser-based-interface#components) ), you are browsing by **Component Type** - not by the name of the folder the components are stored in. The *Components* panel and the browser-based interface automatically search all Component Folders in the Workspace, and group the components by Component Type.
[![](../../../reference-pics/WorkspaceFolder_ComponentType.webp?VersionId=0xqiYDPnKSiOWlcYuSg_lMn1CRGzn_Jw)](../../../reference-pics/WorkspaceFolder_ComponentType.webp?VersionId=0xqiYDPnKSiOWlcYuSg_lMn1CRGzn_Jw)
The association between the Component Type and the Component Folder is defined in the [Data Management - Component Types page of the Preferences dialog](/documentation/altium-designer/preferences/data-management#component_types) . It is these settings that are used when you create a new component. When you create a component, you select a Component Type in the *Create new component* dialog. Your new component is then assigned the Component Type that you just chose and is stored in the Default Folder defined for that Component Type in the *Preferences* dialog. These settings can be checked by expanding the Advanced Settings section of the component properties during editing. ( [show image ![](null)](../../../reference-pics/Component_AdvancedSettings.webp) )
## Component Folder Type Controls
When a folder of the `Components` type has no components in it yet, a number of controls will be presented here to assist you in populating the folder with components.
![](../../../reference-pics/Pnl_Explorer_NoComponents_AD22_4.webp?VersionId=U9qOoEUMVkG6O84_mzyYjKQ5ToLJ871i)
Use these controls to perform an appropriate action:
Import Library – click to open the standard Windows Open dialog and select a database or file-based library saved on your local or network folder. After opening a library file, the Library Importer in its Simple mode will launch with the selected library loaded.
Create Component – click to open the Component Editor in its Single Component Editing mode ready to define a new component.
Create Other Item Type – click to open the Create New Item dialog and create a new item of any type.
Irrespective of if there are components in the folder or not, these actions can also be performed using the options of the menu associated with the **Add Component** button at the top-right of the panel.
![](../../../reference-pics/Pnl_Explorer_AddComponentMenu_AD22_4.webp?VersionId=kQTJsNhq8k1EdNd6ikHubCaEHEpwm.M3)
## Library Health View
This feature is available when the `LibraryHealth` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When browsing the content of a connected Altium 365 Workspace, the *Explorer* panel provides access to the **Library Health** view from where you can run health checks and inspect component health issues. Select the **Library Health** entry in the **Server Folder** region of the panel to access this view in the panel.
[![The Library Health view accessed from the Explorer panel](../../../reference-pics/Explorer_LibraryHealth_AD21_9.webp?VersionId=mRymCrjbOLNl9ri7cm5yiU1rcVKvlOcC)](../../../reference-pics/Explorer_LibraryHealth_AD21_9.webp?VersionId=mRymCrjbOLNl9ri7cm5yiU1rcVKvlOcC)
The **Library Health** view accessed from the *Explorer* panel
The top region of the view provides a summary of the health of your components, since last running a health check. Below are the health check analyses that are supported, gathered into various *Issue Themes* . Clicking on a health check analysis tile will provide a more detailed description of the check with steps to resolve (where available), as well as a detailed listing of all components failing that health check.
The
Library Health
view shares the same interface and functionality as the detailed
Library Health
dashboard page accessed from Altium 365 Workspace browser interface. See
Accessing the Main Library Health Dashboard
for more information on this page.
## Component View
The `Components` type folder supports two viewing modes – the *Classic View* and the *Components View* . The latter, which is the default view for this folder type, allows you to browse the parametric data associated with all components in the current folder. What's more, you can set up the view exactly how you like it for different folders of components, and those configurations will remain between sessions.
To toggle between these two viewing modes, browse to a Components folder in the *Explorer* panel, click the ![](../../../reference-pics/EP_PreferencesButton.webp?VersionId=TdZLegM3a6_e1ZOaFbJLflqRCuD.77we) button at the top-right of the components listing, and choose either the **View » Classic View** , or **View » Components View** command from the associated menu.
[![Access the Components View for a Components-type folder, presenting the components in terms of their parametric data. Hover over the image to see the result of switching back to the Classic View.](../../../reference-pics/EP_ComponentsFolder-ComponentsView_20_1.webp?VersionId=JneABFlGng.HpN0ZjSPGwQIgFsfTqzQj)](../../../reference-pics/EP_ComponentsFolder-ComponentsView_20_1.webp?VersionId=JneABFlGng.HpN0ZjSPGwQIgFsfTqzQj)
Access the **Components View** for a Components-type folder, presenting the components in terms of their parametric data. Hover over the image to see the result of switching back to the **Classic View** .
Take a look at the following sections for more information on working with the **Components View** .
**Controlling the Display of Columns**
Each column in the view corresponds to a specific parameter. Configuration of which columns are displayed – so which parametric information is presented – is performed from the *Select Columns* dialog. Access this dialog by right-clicking within the column headers area, and choosing the **Select Columns** command from the context menu that appears.
By default, the following parameters are presented –
Revision ID
,
Revision State
,
Name
,
Description
,
Note
.
[![The Select Columns dialog is control central for defining which parametric data is presented in the Components View.](../../../reference-pics/EP_CompView-SelectColumns_20_1.webp?VersionId=8F3QupydMxZWOx24SSjToPGxx1MYTVNB)](../../../reference-pics/EP_CompView-SelectColumns_20_1.webp?VersionId=8F3QupydMxZWOx24SSjToPGxx1MYTVNB)
The *Select Columns* dialog is control central for defining which parametric data is presented in the **Components View** .
**Options and Controls of the Select Columns Dialog:**
Search - type characters in the text box to filter the list of columns, showing only those columns whose name includes the typed characters.
Visibility column - the left-most column is used to control if a column is visible in the Explorer panel. Click the eye icon to toggle a column between being visible ( ![](../../../reference-pics/Enable_Icon_AD18.webp?VersionId=Ap6H.YUGVeHntkYT9apFnDf0nrR6o06Q) ) and not visible ( ![](../../../reference-pics/Hidden_Icon_AD18.webp?VersionId=AibyrHHAHVjrllvX7KXGmmYBzmcjYuuw) ). Visible columns are always listed at the top of the dialog.
Column Name - this column displays the title of the column name in the Explorer panel.
Up / Down - these buttons are used to move the currently selected column up or down the list. The result is that column will move left or light in the Explorer panel when OK is clicked. Note that only visible columns can have their position in the order changed.
- click to open a drop-down then choose the desired item by which to filter the grid region.
**Column Ordering and Sizing**
The order of the columns is customizable. Click on a column's header and drag it horizontally to the required new position. Valid positions are highlighted by vertical positional arrows.
Alternatively, change the ordering in the
Selected Columns
list of the
Select Columns
dialog. Drag and drop the entry for a visible parameter to the required new position – relative to other visible parameters – within the list. Alternatively, use the
Up
and
Down
buttons.
With the exception of the column containing the icon for the component type, the width of a column can be modified by clicking and dragging the right-hand separator (in that column's header).
**Grouping Components**
Components can be grouped based on any of the visible column headings. To do this, click and hold on a column header, then drag and drop it onto the text that says `Drag a column header here to group by that column` .
A hierarchy of groups can be created, by nesting the column headers. Within the grouped columns region, use drag and drop to redefine the grouping 'sort order' as required, with the left-most header entry being the top of the hierarchy.
[![An example of customized grouping (by the Case/Package and Value parameters).](../../../reference-pics/EP_CompView_GroupingEx_AD21_7.webp?VersionId=R67x4tecEGp0dUsA7Ik8OzzKQ6.vbdRZ)](../../../reference-pics/EP_CompView_GroupingEx_AD21_7.webp?VersionId=R67x4tecEGp0dUsA7Ik8OzzKQ6.vbdRZ)
An example of customized grouping (by the `Case/Package` and `Value` parameters).
**Sorting**
Parameters can be sorted by a specific column by clicking on that column's header. Click once to sort in ascending order (based on the content of that column). Click again to sort in descending order.
You can sort by multiple columns. With the parameters already sorted by a specific column, **Shift+Click** on another column to 'sub-sort' by the content of that column.
To remove sorting for a column,
Ctrl+Click
on its header.
**Column-based Filtering**
Like an Excel spreadsheet, the parameters can be further filtered by the contents of each column. To do this, click the small funnel (filter) icon, that appears at the right-hand side of a column header on hover ( ![](../../../reference-pics/filterdisabledicon.webp?VersionId=0kaFxbjXH4XItxDAbr9Dw1.Ry_3VX9y3) ). A menu will appear containing a checkbox for each value present in that column. Enable the required checkbox(es), then click **OK** to reduce the list to only include parameters with that value (those values).
When a column filter is applied, the filter icon is displayed in blue ( ![](../../../reference-pics/filterenabledicon.webp?VersionId=aCY2o7IyZBqdSFyTC_NVbjWrXsjN1YKG) ) , indicating that there is filtering applied based on that column. Filtering can be applied to multiple data columns. Each 'column filter' becomes an ANDed condition in the overall filter. A textual representation of the filtering currently in effect will be presented at the bottom of the region.
[![An example of column filtering in action.](../../../reference-pics/EP_CompViewFilteringEx_20_1.webp?VersionId=LwmRgehDO08FMacTlumIMpFmumfHww5Z)](../../../reference-pics/EP_CompViewFilteringEx_20_1.webp?VersionId=LwmRgehDO08FMacTlumIMpFmumfHww5Z)
An example of column filtering in action.
To clear filtering for a column, choose the
(Select All)
entry from the filtering drop-down. To clear filtering completely, click the
control, at the far right of the textual representation of the filter. To disable the filter, uncheck the check box to the left of its textual representation. To enable again, check the check box.
A history of just used filters is available. Click the drop-down button to the right of the textual representation of the current filter to display the history. This button will display when at least one previous filter has been applied.
## Support for Multi-Part Components
When viewing the symbol for a multi-part component, the **Preview** aspect view tab will present each part – each with its own distinct symbol graphic – as a separate tab. In addition, the **Place** menu will present a sub-menu of all applicable parts that can be placed for that component.
**Previewing**
Browse to the multi-part Component Item of interest, in the Workspace, and ensure the **Preview** aspect view tab is active. Each distinct part's symbol can be browsed in the symbol viewing region. Click on a tab along the bottom to switch between parts.
[![Browsing the parts of a multi-part component, at the component level.](../../../reference-pics/EP_MultiPartComp-Preview_20_1.webp?VersionId=EB1A6QoZSPTMHitiJQmiTS74tbI1Accp)](../../../reference-pics/EP_MultiPartComp-Preview_20_1.webp?VersionId=EB1A6QoZSPTMHitiJQmiTS74tbI1Accp)
Browsing the parts of a multi-part component, at the component level.
Double-click on the entry for the child symbol to browse the constituent parts for the component at the symbol level. Again, ensure the **Preview** aspect view tab is active.
[![Browsing the parts of a multi-part component, at the child symbol level.](../../../reference-pics/EP_MultiPartComp-PreviewSymbolLevel_AD21_7.webp?VersionId=kE_Ey49sLCwsq5Yhtp8Z0TXNL5V0P.ZH)](../../../reference-pics/EP_MultiPartComp-PreviewSymbolLevel_AD21_7.webp?VersionId=kE_Ey49sLCwsq5Yhtp8Z0TXNL5V0P.ZH)
Browsing the parts of a multi-part component, at the child symbol level.
**Placing**
When placing a revision of a multi-part component onto a schematic sheet, right-clicking on the revision's entry and hovering over the **Place** command on the menu will present a sub-menu containing all parts for that component. Select the required part to place.
If using the
Explorer
panel's drag and drop placement functionality, be aware that only the first part (
Part A
) for the component can be placed.
[![A placement sub-menu offers all parts in a multi-part component.](../../../reference-pics/EP_MultiPartComp-Placing_20_1.webp?VersionId=CBshwaL5gEld5w7YmP3w9qzdSuNp7GTr)](../../../reference-pics/EP_MultiPartComp-Placing_20_1.webp?VersionId=CBshwaL5gEld5w7YmP3w9qzdSuNp7GTr)
A placement sub-menu offers all parts in a multi-part component.
## Controlling Parameter Visibility when Placing Components
When placing Workspace library components (from the *Components* or *Explorer* panel), control over the visibility of parameters associated with those components – or more specifically, their values – is performed from within the properties dialog for the parent folder.
The folder must be of type
Components
.
Right-click on the parent folder and choose the **Properties** command. The *Edit Folder* dialog will appear. Enable the **Configure Parameters Visibility on Add** option on the right-hand side. The parameters, taken from all components in the folder, will appear listed in the region. Use the **Visible On Add** checkbox associated with each parameter to control its visibility, when a component that has that parameter is placed on a schematic sheet.
The
Name/Comment
parameter is also included in the list. This is a system parameter.
Parametric visibility data is stored as part of the Workspace folder properties, in the Workspace itself, and is global to all users of the Workspace, and with whom the relevant folder(s) have been shared. Folder hierarchy is also taken into account, so parameter visibility configured for a parent folder will be passed down to (inherited by) all child folders below.
[![Determine, at the folder level, which parameters should be visible when components that use them are placed in a design.](../../../reference-pics/EP_VisibleOnAddEx_20_1.webp?VersionId=H_xGtVw7UMI.cjyrlRK3PSxEw96lo_iA)](../../../reference-pics/EP_VisibleOnAddEx_20_1.webp?VersionId=H_xGtVw7UMI.cjyrlRK3PSxEw96lo_iA)
Determine, at the folder level, which parameters should be visible when components that use them are placed in a design.
## Copying Component Parameter Information to the Clipboard
Parametric information for a revision of a component can be copied to the clipboard for subsequent use elsewhere in the design, or for pasting to an external application (such as Microsoft Excel). When browsing the **Preview** aspect view tab for a Component Item revision, select the required parameters – in the **Parameters** region of the view – and either use the **Ctrl+C** keyboard shortcut or right-click in the region and use the **Copy** command on the context menu.
Select multiple parameters as required using standard multi-select techniques (
Ctrl+Click
,
Shift+Click
).
[![Copy a Component Item revision's parametric information to the clipboard, for use elsewhere as required.](../../../reference-pics/EP_CopyParametricInfoEx_20_1.webp?VersionId=wuHOZbwCSicZTvNup1DxSuY_lUg_CcKI)](../../../reference-pics/EP_CopyParametricInfoEx_20_1.webp?VersionId=wuHOZbwCSicZTvNup1DxSuY_lUg_CcKI)
Copy a Component Item revision's parametric information to the clipboard, for use elsewhere as required.
## Changing a Released Component Type On-the-Fly
It is possible to change the component type for one or more components after release to a completely different type, on-the-fly. In the *Explorer* panel, select the component revision(s) that you want to change, then right-click and choose the **Operations » Change component type** command from the context menu. The *Choose component type* dialog will appear from which you can select the new component type.
![An example of changing the component type for selected revisions of Component Items that have already been released – with the wrong type to begin with, to underline the feature!](../../../reference-pics/EP_ComponentTypeChangeEx_20_1_static.webp?VersionId=wGj6PcutBbu7bMqAF4J17rfNHNS6ckgI)
An example of changing the component type for selected revisions of Component Items that have already been released – with the wrong type to begin with, to underline the feature!
## Searching for Components
The *Explorer* panel caters for powerful searching functionality. You can either perform generic-level searching, or targeted searching through the use of saved search configurations. The latter allows you to search, with respect to your components, by a particular component type and also use ranged searching – a nice aspect of searching facilitated through unit-aware component parameter data types (supported through a referenced component template). Additionally, you can add a keyboard shortcut to your saved searches that allows you to quickly perform a search from outside of the *Explorer* panel.
[![](../../../reference-pics/Explorer_Generic_Search_AD21_7.webp?VersionId=rb7Guw86heub53X1ZkrCCU4BzWxaUDfg)](../../../reference-pics/Explorer_Generic_Search_AD21_7.webp?VersionId=rb7Guw86heub53X1ZkrCCU4BzWxaUDfg)
While the search facility provided through the *Explorer* panel is powerful, a far more convenient search facility is provided through the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) – right where you need it and within the same panel you will typically be using day-in, day-out, as you manage and place components within your design projects. The *Components* panel allows you to enter a search phrase, and/or use the panel's category and filter selections to narrow the component listing to your specific needs. Filters are supported for [Workspace Library](/documentation/altium-designer/components-libraries#WSL) only, and like the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) , the *Components* panel supports unit-aware (text to number) search filters.
### Prerequisites for Search
*Related pages:* [Building & Maintaining Your Components and Libraries](/documentation/altium-designer/components-libraries#creating_a_new_workspace_library_component) , [Component Template](/documentation/altium-designer/components-libraries/workspace-component-templates)
To be able to fully appreciate and use all aspects of the *Explorer* panel's search facility when searching across your components, you need to meet the following requirements:
Be running Altium Designer and ensure the **Component Template Editor** and **Explorer** software extensions are installed as part of that installation. These software extensions are installed with Altium Designer by default. They can be installed or removed manually. For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
Be using a Workspace to store your Workspace components.
If you have not already created your components with referenced [component templates](/documentation/altium-designer/components-libraries/workspace-component-templates) – delivering the support for unit-aware component parameter data types – you will need to edit and re-save them to the Workspace. This can be achieved by:
 
 
1
.
 
E
d
i
t
i
n
g
 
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
,
 
t
o
 
a
c
c
e
s
s
 
i
t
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
 
i
n
 
a
 
t
e
m
p
o
r
a
r
y
 
i
n
s
t
a
n
c
e
 
o
f
 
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
.
 
 
2
.
 
C
r
e
a
t
i
n
g
 
a
n
d
 
r
e
l
e
a
s
i
n
g
 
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
e
m
p
l
a
t
e
 
(
C
M
P
T
)
 
w
i
t
h
:
 
 
3
.
 
A
s
s
i
g
n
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
 
t
o
 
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
 
–
 
f
r
o
m
 
t
h
e
 
T
e
m
p
l
a
t
e
 
f
i
e
l
d
 
u
n
d
e
r
 
A
d
v
a
n
c
e
d
 
S
e
t
t
i
n
g
s
 
,
 
w
h
e
n
 
u
s
i
n
g
 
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
 
m
o
d
e
,
 
o
r
 
f
r
o
m
 
t
h
e
 
A
d
d
 
»
 
T
e
m
p
l
a
t
e
s
 
s
u
b
-
m
e
n
u
 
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
o
 
t
h
e
 
R
e
q
u
i
r
e
d
 
M
o
d
e
l
s
/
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
 
r
e
g
i
o
n
,
 
w
h
e
n
 
u
s
i
n
g
 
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
 
m
o
d
e
.
 
 
4
.
 
T
w
e
a
k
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
s
 
o
f
 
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
 
a
r
e
 
s
h
o
w
n
 
i
n
 
r
e
d
 
(
i
.
e
.
 
v
a
l
u
e
 
n
o
t
 
v
a
l
i
d
,
 
o
r
 
m
a
r
k
e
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
,
 
b
u
t
 
n
o
t
 
y
e
t
 
d
e
f
i
n
e
d
)
.
 
 
5
.
 
C
o
m
m
i
t
t
i
n
g
 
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
 
t
o
 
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
,
 
i
n
t
o
 
t
h
e
 
n
e
x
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
### Accessing the Search Facility
The interface for the search facility – the **Search** view – is accessed through the *Explorer* panel by clicking the **Search** tab at the bottom-left of the panel. The view is comprised of three key elements, as shown in the following image and detailed thereafter.
Alternatively, the
Search
view is accessed when performing a generic search – using the
Search
field at the top of the panel, or if a keyboard shortcut assigned to a saved search is invoked. The view can also be accessed from the
Folders
view, by clicking the
Search Results
entry, within the
Server Folders
region (available after a search has been performed).
[![The Search view – a dedicated user interface within the Explorer panel.](../../../reference-pics/MCS_CS_SearchTab_20_1.webp?VersionId=4diC3WxDId2r15ZaVWNDKFIm4OhbAIKr)](../../../reference-pics/MCS_CS_SearchTab_20_1.webp?VersionId=4diC3WxDId2r15ZaVWNDKFIm4OhbAIKr)
The **Search** view – a dedicated user interface within the *Explorer* panel.
1. Generic Search field – facilitating standard-type searching. Enter a search string and press Enter .
2. Saved Searches – facilitating targeted searches that can be saved for reuse. These types of searches can target components by their type and also cater for enhanced searches based on the values of unit-aware parameters.
3. Search Results.
Double-clicking on the
Generic Search
entry in the
Saved Searches
pane will apply the last search term entered into the generic search field at the top of the
Explorer
panel. This applies only to the current session of the design software.
### Creating a Saved Search
To create a new saved search, right-click in the **Saved Searches** region and choose **New** from the context menu. The *New Search* dialog will appear, in which to define the search.
[![Creating a new saved search.](../../../reference-pics/CS_CreatingNewSavedSearch_20_1.webp?VersionId=hw.bx3knEdFpbHWQCbfhveFScFFWDXZl)](../../../reference-pics/CS_CreatingNewSavedSearch_20_1.webp?VersionId=hw.bx3knEdFpbHWQCbfhveFScFFWDXZl)
Creating a new saved search.
Use the dialog to configure a component search as follows:
Give the search a meaningful name (e.g. `Resistors` ) using the **Saved Search Name** . You will be prevented from adding a new search with the same name as that of an existing saved search.
Define an optional keyboard **Shortcut** for quick access to the search (populate the field by clicking inside it, then performing the required shortcut on the keyboard).
Set the **Content Type** field to `Component` . The drop-down listing includes all supported content types for the Workspace (allowing other searches to be created based on other content types). ![Select Component in the Content Type field drop-down for searching by components in the Workspace.](../../../reference-pics/Search_SpecifyComponentAsContentType.webp?VersionId=OgQsQ2GWSoG3YN6GB1Q_6RKlKSk8drCK)
Select Component in the **Content Type** field drop-down for searching by components in the Workspace.
Use the **Parameters** region to configure search parameters as required. All parameters detected for the `Component` content type will be listed. For each parameter, the following three options can be defined:
 
 
*
*
S
h
o
w
 
F
i
l
t
e
r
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
 
s
h
o
w
 
a
 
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
 
f
i
l
t
e
r
 
f
i
e
l
d
 
f
o
r
 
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
 
a
b
o
v
e
 
t
h
e
 
*
*
S
e
a
r
c
h
 
R
e
s
u
l
t
s
*
*
 
r
e
g
i
o
n
 
o
n
 
t
h
e
 
*
*
S
e
a
r
c
h
*
*
 
t
a
b
.
 
I
t
 
i
s
 
t
h
r
o
u
g
h
 
s
u
c
h
 
a
 
f
i
e
l
d
 
t
h
a
t
 
y
o
u
 
c
a
n
 
f
i
n
e
-
t
u
n
e
 
y
o
u
r
 
s
e
a
r
c
h
e
s
,
 
b
a
s
e
d
 
o
n
 
v
a
l
u
e
 
c
r
i
t
e
r
i
a
 
s
t
i
p
u
l
a
t
e
d
 
f
o
r
 
t
h
a
t
 
p
a
r
a
m
e
t
e
r
.
 
 
*
*
D
e
f
a
u
l
t
 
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
 
h
a
v
e
 
a
 
c
o
l
u
m
n
 
f
o
r
 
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
r
e
s
e
n
t
e
d
 
b
y
 
d
e
f
a
u
l
t
 
i
n
 
t
h
e
 
*
*
S
e
a
r
c
h
 
R
e
s
u
l
t
s
*
*
 
r
e
g
i
o
n
 
o
n
 
t
h
e
 
*
*
S
e
a
r
c
h
*
*
 
t
a
b
.
 
C
o
l
u
m
n
s
 
f
o
r
 
p
a
r
a
m
e
t
r
i
c
 
d
a
t
a
 
c
a
n
 
b
e
 
h
i
d
d
e
n
,
 
o
r
 
m
a
d
e
 
v
i
s
i
b
l
e
 
a
t
 
a
n
y
 
s
t
a
g
e
,
 
d
i
r
e
c
t
l
y
 
f
r
o
m
 
t
h
e
 
v
i
e
w
.
 
 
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
*
*
 
-
 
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
 
p
a
r
a
m
e
t
e
r
.
 
T
h
i
s
 
c
o
u
l
d
 
b
e
 
a
 
s
y
s
t
e
m
 
p
a
r
a
m
e
t
e
r
 
o
r
 
a
 
u
s
e
r
 
p
a
r
a
m
e
t
e
r
.
 
R
e
m
e
m
b
e
r
 
t
h
a
t
 
i
n
 
o
r
d
e
r
 
t
o
 
u
s
e
 
r
a
n
g
e
 
s
e
a
r
c
h
e
s
,
 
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
 
m
u
s
t
 
b
e
 
d
e
f
i
n
e
d
 
t
h
r
o
u
g
h
 
a
n
 
a
s
s
i
g
n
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
 
b
e
 
u
n
i
t
-
a
w
a
r
e
 
(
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
 
d
a
t
a
 
t
y
p
e
)
.
 
 
*
*
T
y
p
e
*
*
 
-
 
t
h
e
 
d
a
t
a
 
t
y
p
e
 
f
o
r
 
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
.
 
F
o
r
 
r
a
n
g
e
d
 
s
e
a
r
c
h
e
s
,
 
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
 
s
h
o
u
l
d
 
b
e
 
s
e
t
 
t
o
 
a
 
u
n
i
t
-
a
w
a
r
e
 
d
a
t
a
 
t
y
p
e
.
 
T
h
i
s
 
c
a
n
 
b
e
 
d
o
n
e
 
o
n
l
y
 
t
h
r
o
u
g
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
 
i
s
 
t
h
e
n
 
a
s
s
i
g
n
e
d
 
t
o
 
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
i
b
r
a
r
y
 
p
r
i
o
r
 
t
o
 
r
e
l
e
a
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
p
o
n
e
n
t
 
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
 
 
*
*
D
e
f
a
u
l
t
 
V
a
l
u
e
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
 
f
i
e
l
d
 
t
o
 
c
o
n
s
t
r
a
i
n
 
u
s
e
 
o
f
 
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
 
t
o
 
a
 
p
a
r
t
i
c
u
l
a
r
 
v
a
l
u
e
,
 
o
r
 
r
a
n
g
e
.
 
A
 
l
i
t
e
r
a
l
 
s
t
r
i
n
g
 
s
e
a
r
c
h
 
i
s
 
p
e
r
f
o
r
m
e
d
 
o
n
 
t
h
e
 
c
o
n
t
e
n
t
s
 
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
 
w
i
t
h
 
t
h
e
 
s
e
a
r
c
h
 
s
u
p
p
o
r
t
i
n
g
 
b
o
t
h
 
t
h
e
 
s
i
n
g
l
e
 
(
 
`
?
`
 
)
 
a
n
d
 
m
u
l
t
i
p
l
e
-
c
h
a
r
a
c
t
e
r
 
(
 
`
*
`
 
)
 
w
i
l
d
c
a
r
d
s
 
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
4
3
8
8
/
G
T
D
-
1
3
3
1
9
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
N
K
U
C
T
_
D
P
n
1
W
L
v
i
d
h
6
j
7
K
x
A
6
h
d
y
T
V
i
V
O
_
)
 
)
.
 
W
h
e
n
 
d
e
f
i
n
i
n
g
 
a
 
v
a
l
u
e
:
 
A
 
r
a
n
g
e
 
i
s
 
d
e
p
i
c
t
e
d
 
u
s
i
n
g
 
t
h
e
 
h
y
p
h
e
n
 
c
h
a
r
a
c
t
e
r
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
 
`
1
k
O
h
m
-
1
0
k
O
h
m
`
 
,
 
o
r
 
`
1
k
-
1
0
k
`
 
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
 
u
s
e
 
g
r
e
a
t
e
r
 
t
h
a
n
 
(
 
`
>
`
 
)
 
a
n
d
 
l
e
s
s
 
t
h
a
n
 
(
 
`
<
`
 
)
.
 
G
r
e
a
t
e
r
 
t
h
a
n
 
a
n
d
 
l
e
s
s
 
t
h
a
n
 
a
r
e
 
i
n
c
l
u
s
i
v
e
.
 
A
 
l
i
t
e
r
a
l
 
s
t
r
i
n
g
 
s
e
a
r
c
h
 
i
s
 
p
e
r
f
o
r
m
e
d
,
 
w
i
t
h
 
t
h
e
 
f
i
e
l
d
 
s
u
p
p
o
r
t
i
n
g
 
b
o
t
h
 
t
h
e
 
s
i
n
g
l
e
 
(
 
`
?
`
 
)
 
a
n
d
 
m
u
l
t
i
-
c
h
a
r
a
c
t
e
r
 
(
 
`
*
`
 
)
 
w
i
l
d
c
a
r
d
s
.
 
T
o
 
n
a
r
r
o
w
 
t
h
e
 
s
e
a
r
c
h
 
t
o
 
a
 
s
p
e
c
i
f
i
c
 
t
y
p
e
 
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
,
 
e
n
s
u
r
e
 
t
o
 
e
n
t
e
r
 
i
t
s
 
t
y
p
e
 
i
n
t
o
 
t
h
e
 
*
*
D
e
f
a
u
l
t
 
V
a
l
u
e
*
*
 
f
i
e
l
d
 
f
o
r
 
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
 
p
a
r
a
m
e
t
e
r
 
(
e
.
g
.
 
`
R
e
s
i
s
t
o
r
s
`
 
)
.
 
I
t
 
i
s
 
v
e
r
y
 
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
h
a
t
 
t
h
e
 
`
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
`
 
h
a
s
 
b
e
e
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
 
f
o
r
 
y
o
u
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
 
p
r
i
o
r
 
t
o
 
s
a
v
i
n
g
 
t
o
 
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
.
 
T
h
i
s
 
i
s
 
t
y
p
i
c
a
l
l
y
 
s
e
t
 
i
n
 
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
 
t
e
m
p
l
a
t
e
,
 
b
u
t
 
c
a
n
 
m
a
n
u
a
l
l
y
 
b
e
 
s
e
t
 
i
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
,
 
w
h
i
l
e
 
e
d
i
t
i
n
g
 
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
.
 
R
e
m
e
m
b
e
r
 
t
h
a
t
 
i
n
 
o
r
d
e
r
 
t
o
 
u
s
e
 
r
a
n
g
e
 
s
e
a
r
c
h
e
s
,
 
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
 
m
u
s
t
 
b
e
 
d
e
f
i
n
e
d
 
t
h
r
o
u
g
h
 
a
n
 
a
s
s
i
g
n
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
 
b
e
 
u
n
i
t
-
a
w
a
r
e
 
(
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
 
d
a
t
a
 
t
y
p
e
)
.
 
!
[
E
x
a
m
p
l
e
 
d
e
f
i
n
e
d
 
s
e
a
r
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
s
.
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
3
8
8
/
C
S
_
D
e
f
i
n
e
d
S
e
a
r
c
h
P
a
r
a
m
s
E
x
_
2
0
_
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
u
Z
X
5
P
C
C
G
p
Z
h
r
i
d
O
Y
S
Y
U
Z
H
R
A
C
W
x
V
L
A
q
b
M
)

E
x
a
m
p
l
e
 
d
e
f
i
n
e
d
 
s
e
a
r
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
s
.
If you want any user of your Workspace to see and use your saved search, leave the **Public** option enabled. If you want the search private to only yourself, disable this option.
With the search defined as required, click the **Add** button. The search will be saved as an entry under `Generic Search` in the **Saved Searches** region of the view.
A set of saved searches can quickly be generated by right-clicking in the **Saved Searches** region then choosing the **Generate From Component Types** command from the context menu. The set covers all supported component types.
By enabling the **CreatedBy** and/or **ModifiedBy** parameters, you can create a saved search that performs a search by a specified user who created/modified the content ( ![](../../../reference-pics/WS_SavedSearch_CreatedByModifiedBy.webp?s39000d1752064491142) ).
### Applying a Saved Search
A saved search can be applied in the following ways:
After clicking Add for a newly defined search, or Save after modifications to an existing search, the search will be automatically applied.
Select the search in the Saved Searches region, then press Enter .
Use the assigned shortcut to switch to the required saved search, then press Enter .
Double-click on the entry for the saved search.
Filtering of components will be performed based on the defined search criteria, and the results presented in the corresponding results region. If any parameters have their option to **Show Filter** enabled, as part of the applied saved search, dedicated fields for those parameters will be available above the results list.
[![Example results after application of a defined saved search – Resistors. The search has four parameters that have their Show Filter option enabled, so fields for those parameters are presented as part of the search interface.](../../../reference-pics/MCS_CS_ResultsEx_20_1.webp?VersionId=.Nv0qpEvYU5kGdfKGpmP0ateDbMZ3AMS)](../../../reference-pics/MCS_CS_ResultsEx_20_1.webp?VersionId=.Nv0qpEvYU5kGdfKGpmP0ateDbMZ3AMS)
Example results after application of a defined saved search – `Resistors` . The search has four parameters that have their **Show Filter** option enabled, so fields for those parameters are presented as part of the search interface.
For those parameters whose filter fields are shown:
If the parameter has a default value specified as part of the search, its field will initially be prefilled with that value, and that value will be applied when the search itself is applied.
A new value (specific or ranged) can be specified for the parameter by direct entry in the field.
Make any adjustments as necessary and press **Enter** to apply the revised filtering.
Use the standard controls available in the search results region to further sort, filter, and group results as required:
Click on a header to sort by that entity – once to sort ascending, again to sort descending.
Hover over a header to access a filter control with which to filter by that entity.
Click & Drag a header to change order of displayed columns.
Drag a column header to the region above the headers, to group results by that column.
### Editing a Saved Search
To modify an existing saved search, select it in the **Saved Searches** region, right-click and choose **Edit** from the context menu. The *Edit: [<SavedSearchName>]* dialog will appear, from where to make any changes to the search as required.
Once changes have been made, click the **Save** button – the search will be applied in accordance with its new settings.
### Deleting a Saved Search
To remove an existing saved search, select it in the **Saved Searches** region, right-click and choose **Delete** from the context menu. Click **Yes** in the subsequent confirmation dialog – the search will be removed from the listing of saved searches.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.