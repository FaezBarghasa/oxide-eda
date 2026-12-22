# Creating the BOM Document

_Source: https://www.altium.com/documentation/altium-designer/activebom/creating-document_

## Creating the BOM Document
ActiveBOM's working BOM document is referred to as a BomDoc. Add a new BomDoc to the project via the **File » New** sub-menu or right-click on the project in the *Projects* panel. When there is at least one component in the project, a new BomDoc can be created by clicking the **+ Create** control next to the **ActiveBOM** entry within the project structure in the *Projects* panel. Note that each PCB project can only include one BomDoc.
The **+ Create** control is available when the `BOM.ActiveBOMDesignPreview` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When you add a new BomDoc to your project, the schematic is automatically compiled, and all existing components are listed in the BomDoc. For Workspace Library components that include Part Choices, Solutions will be detailed in the lower region of the interface, as explained in the Understanding the Solution section below.
As additional components are placed on the schematic, they are automatically added to the BomDoc. Additional BOM Items and additional parameters can also be manually added directly in ActiveBOM via the **Add new** button located above the component list. Refer to the Custom BOM Items and Columns section to learn more.
When the BomDoc is opened, the project is automatically compiled, and the list of design parts and their supply chain details are refreshed. This can take some time when a large design is initially opened and can result in the BomDoc being flagged as a modified file, even though it was just opened.
The BomDoc is automatically refreshed upon activating if the project contains components edited and saved back to the connected Workspace. The Revision Status column displays the Out of date status for changed components, so you can immediately see what components should be updated to their latest revisions.
Each design project can only include one BomDoc.
### The BOM Items List
The upper region of the BomDoc is a tabular list of all of the components detected in the PCB design project, as well as additional BOM Items you have added directly into the BomDoc. This region is referred to as the BOM Items list.
[![The components, or BOM Items list, displayed in the Base view.](../../../reference-pics/CompList1_AD18_1.webp)](../../../reference-pics/CompList1_AD18_1.webp)
The components, or BOM Items list, displayed in the Base view.
There are 3 view modes available to display the BOM Items. Select the required mode using the buttons located above the list:
![Flat view button, click to display each BOM Item in its own row in the BOM Item list](../../../reference-pics/Btn_Flat.webp) **Flat view** - a row for every component.
![Base view button, click to cluster common BOM Items into the same row in the BOM Item list](../../../reference-pics/Btn_Base.webp) **Base view** - a row for each unique component in the project; the Designator column lists the designators of all components of this type. Multiple presentation options are available for grouped designators. Select the required **Designator Grouping** mode in the *Properties* panel.
![Consolidated view button, click to display a consolidated BOM when the project includes variants](../../../reference-pics/Btn_Consolidated.webp) **Consolidated view** - used when the project includes variants to display a consolidated BOM for all variants.
#### BOM Items List Editing Features
The component list supports a number of spreadsheet-like editing features, including:
Use the Column tab of the Properties panel to display/hide a column and define a name Alias for a column. An alias can also be defined using the Enter Column Properties dialog , accessed by right-clicking on a column name in the column header region of the BomDoc and then selecting the Rename Column command from the context menu. Note that the alias is the column name in generated BOM outputs.
Columns can also be added and removed by using the *Select Columns* dialog accessed by right-clicking on a column name in the column header region of the BomDoc and then choosing **Select Columns** . [![The Select Columns dialog](../../../reference-pics/Dlg_Activebom_SelectColumns.webp)](../../../reference-pics/Dlg_Activebom_SelectColumns.webp)
The *Select Columns* dialog Options/Controls of the Select Columns dialog **Search** - type characters in the field to filter the list of columns, showing only those columns whose name includes the typed characters. *Visibility column* - this is used to control if an ActiveBOM column is visible in the ActiveBOM document ( `*.BomDoc` ). Click the eye icon to toggle a column between being visible and not visible. Visible columns are always listed at the top of the dialog in the order they appear in the BomDoc. *Data Source column* - displays the data source of the column. Supported data sources include: ![](../../../reference-pics/Icon_DataSource_Bom.webp) - items added directly into the BOM ![](../../../reference-pics/Icon_DataSource_Schematic.webp) - schematic component parameters ![](../../../reference-pics/Icon_DataSource_Server.webp) - Workspace component parameters ![](../../../reference-pics/Icon_DataSource_Database.webp) - Linked Database parameters (DbLink, DbLib) ![](../../../reference-pics/Icon_DataSource_Document.webp) - Schematic Document parameters ![](../../../reference-pics/Icon_DataSource_Cloud.webp) - Altium Cloud Services *Column Name* - displays the name of the data source, which displays as the column name in the BomDoc. **Up / Down** - use to move the currently selected column ip or down the list. The result is that column will move left or right in the BomDoc when **OK** is clicked. Note that only visible columns can have their position in the order changed. ![](../../../reference-pics/Icon_FilterThisList.webp) - click the Filter symbol next to each heading to filter the information in the grid by the chosen list item. If you use the SiliconExpert or Z2Data integration functionality, you can also select columns of SiliconExpert or Z2Data parameters, respectively. Refer to the [Pulling Part Data from SiliconExpert](/documentation/altium-designer/components-libraries/pulling-siliconexpert-part-data) and [Pulling Part Data from Z2Data](/documentation/altium-designer/components-libraries/pulling-z2data-part-data) pages to learn more.
Drag and drop to change the order of columns.
Sort by any column, hold Shift to sub-sort on subsequent column(s).
Click the Filter icon to filter by column values
Select cells using standard Windows selection techniques.
Copy cell contents from ActiveBOM, and paste values from an external spreadsheet editor into custom ActiveBOM columns.
User-configurable line numbers can be defined when the BOM is in Base view. In the Base view, click the Set line numbers button ( ![Set Line Numbers button, click the arrow to configure line numbering](../../../reference-pics/Btn_SetLineNumbers.webp) ) to add a line number to each row. Click the dropdown icon on the right of the button to open the Line # Options dialog , where the start and increment values can be defined. Refer to the Line Number Column section to learn more.
Click the Add New drop-down ( ![Add new button, click to add an additonal row or column to the BomDoc](../../../reference-pics/Btn_AddNew.webp) ) to add additional rows or columns. Refer to the Custom BOM Items and Columns section to learn more.
Click the Group by button ( ![Group by button, use this to group the grid by the enabled column](../../../reference-pics/Btn_GroupBy.webp) ) to group the grid by the enabled column. Multiple Group By columns can be enabled ( show image ), and their order changed using drag and drop. This is a grid display feature, the grouping is not transferred to the Report Manager dialog when the Bill of Materials command is run.
Click the Reset Supply Chain button ( ![](../../../reference-pics/Btn_ResetSupplyChain.webp) ) to remove user-defined solution ranking and manually assigned SPN priorities from the selected BOM Items.
The current configuration of the BOM Items grid can be saved as a BOM Set. Refer to the Configuring and Saving the Display of the BOM Items Grid section to learn more.
Use the standard Windows shortcuts to scroll through the list of BOM Items:
 
 
V
e
r
t
i
c
a
l
 
s
c
r
o
l
l
 
=
 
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
 
R
o
l
l
 
 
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
 
s
c
r
o
l
l
 
=
 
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
 
R
o
l
l
Many of the configuration and BOM display options are set in the ActiveBOM Properties panel .
### Identifying Identical Components
To be able to group identical components in the Base and Consolidated views, ActiveBOM uses the following mechanisms:
For Workspace Library components - by DesignItemID .
For non-Workspace Library components - by DesignItemID and Library Name , and also by the component parameters enabled in the Component Grouping dialog . This approach allows designers to create generic non-Workspace Library components in the library, and then populate them with specific component detail once they have been placed. The default parameters enabled in the Component Grouping dialog are Comment , Description , and Value . Click the Component Grouping Edit button in the ActiveBOM Properties panel to open the dialog. Note that this button is only available when there are non-Workspace Library components in the design.
Notes about Component Grouping:
The Component Grouping dialog is used to identify identical components so they can be grouped. Although other parameters/properties, such as PCB component properties, can be listed in the Component Grouping dialog, only component parameters can be used to define identical components.
If you want to group components in the BomDoc or in a custom BOM for some other purpose, for example to group top-side components and bottom-side components, switch to the List view and then use the Group by button in ActiveBOM ( show image ), or use the Column grouping feature in the Report Manager ( show image ). The parameters available in the ActiveBOM Group by dropdown list are those parameters that are currently set to visible in the Columns tab of the Properties panel.
### The Column Groups
[![The ActiveBOM components list has distinct groups of columns that present in each view mode, the image above shows the Base view.](../../../reference-pics/ActiveBOM_ColumnGroups_AD23.webp)](../../../reference-pics/ActiveBOM_ColumnGroups_AD23.webp)
The ActiveBOM components list has distinct groups of columns that present in each view mode, the image above shows the Base view.
The BOM Items grid is clustered into the following major groups:
1. Item Details (orange highlight in the image) - these columns display parametric component details, such as the Designator, Description, Library Reference, and other component parameters.
2. Solutions (green highlight in the image) - the highest-ranked manufacturer + supplier(s) from the Supply Chain. The number of solutions (manufacturer parts), and the number of suppliers of each solution, are configured in the ActiveBOM Properties panel - these are indicated by a solid, colored banner in the supplier tile. Ranking is automatic, and can also be manually defined, as discussed in the Understanding the Solution section below.
3. BOM Status (cyan highlight in the image) - an indication of the current risk associated with each component. Hover over an icon for a description, or alternatively, enable the detailed BOM Status column in the Properties panel to display the description.
In Consolidated View, an additional Group, titled
Variants
, is added just before the BOM Status column. This group includes a pair of columns for each variant, displaying the quantity and price (per unit) of each component (
show image
). Refer to the
Working with Variants
section for more information.
The display of columns and the definition of Aliases can be managed in the
Columns
section of the ActiveBOM
Properties
panel. To add a custom row, component, or column, click the
Add new
button above the component list.
### Custom BOM Items and Columns
![Image showing a custom row being added to a BomDoc](../../../reference-pics/ItemGrid_AddNew_AD19_0.webp)
BOM management for a PCB design project requires the management of components and BOM Items beyond those placed in the schematic and PCB, for example, yet-to-be-detailed parts, fasteners, the blank board, or the mounting glue. There are many cases when custom BOM Items or parameters are used in the PCB design project. For these situations, ActiveBOM supports adding additional BOM Items and columns (parameters), which can then be included in the generated BOM:
Custom row - an easy way to add a custom BOM Item that needs to be accounted for in the design (bare board, glue, etc). All fields in a custom row are user-defined. Custom rows are not managed by ActiveBOM, for example, if the quantity is set to 3, there will not be 3 separate items displayed in Flat view. Supply chain searching is also not supported for custom rows.
Custom column - additional BOM column, managed in ActiveBOM, that can contain any user-defined text.
Custom Item - an additional BOM Item, this is typically for those items that will be needed but are as yet not fully known or do not yet exist in the library. This allows these items to have their cost included in the overall board cost estimation.
**Managed Component** - an additional BOM Item, that is managed manually in the BOM document. The *Component Search* dialog will open, listing the components in the currently connected Workspace. The *Component Search* dialog uses the basic search engine functionality and view that is applied in the [Manufacturer Part Search](/documentation/altium-designer/manufacturer-part-search-panel) panel. While the *Manufacturer Part Search* panel harnesses the **Altium Parts Provider** service and focuses on component manufacturer and supplier data searches, the *Component Search* dialog is populated with ready-to-place components from your Workspace library and file-based library sources. [![](../../../reference-pics/Component_Search_AD19.webp)](../../../reference-pics/Component_Search_AD19.webp) Options and Controls of the Component Search Dialog **Search** - use the search text box to manually search for a specific component. ![](../../../reference-pics/3lines.webp) - click to access a menu and select from: **File-based Libraries Preferences** - click to open the [Available File-based Libraries dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#AvailableLibraries) to add or remove libraries. **File-based Libraries Search** - click to open the [File-based Libraries Search dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#SearchLibraries) to search for libraries. **Refresh** - click to refresh the dialog. ![](../../../reference-pics/info.webp) - click to open/close the **Details** region of the dialog (described below). Categories Use this filter to show certain types of components, or to display all available components. Use ![](../../../reference-pics/doublearrow.webp) to access the **Categories** search bar, which allows you to manually search for a specific component or `.IntLib` file. Filters Click the **Filters** icon ( ![](../../../reference-pics/AD-But_Filters.webp) ) to open the **Filters** region, where you can further filter the categories that are selected in the **Components** list. Filters may only be used for Workspace components. Components **Name -** the name of the component. **Description -** the description of each component. **Footprint -** the footprint of the component. **Operating Temperature Range -** the appropriate temperature range in which these components operate. **Package Description -** the package description of the component. **Manufacturer Part Search** - click to open the [Manufacturer Part Search](/documentation/altium-designer/manufacturer-part-search-panel) panel to search for and choose the most suitable component part. **Create component** - click to open the *Create new component* dialog to select the type of component. **Results -** lists the total number of components found/listed in the search. Details Click ![](../../../reference-pics/info.webp) to display the **Details** region for the selected component. **Component Revision ID -** lists the Revision ID and price of a given component. Click the Revision ID to open the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) for further information regarding a component. **References -** click to open reference information in a web browser for the component. Use the drop-down to access the **Manufacturer URL** or **Datasheet** . **Place** - click to place the selected component on a schematic document. *Component information* - lists relevant information about the component, including manufacturer, release date, and descriptive information. Click the **Show More** link to view all information; click **Show Less** to collapse the information. **Models -** expand to view the provided models. Use the available links to display various parts of a single model. **References -** expand to access the **Manufacturer URL** or **Datasheet** . **Part Choices -** expand to view the part choices. A name, price, and description is provided. The Datasheet of the component also will be listed. **Where Used** - expand to view the projects that utilize the component. Right-click Menu **Place <component>** - click to place the component in the appropriate document. **Edit** - click to open the selected component's Component Library Documents. **Navigate to <revision>** - click to open the selected component within the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) . **Operations** - hover to access the ability to **Submit Request** , **Create** , **Download** , **Make a copy** , **Change Component Type** , **Create / Edit PCL** , and **Full Item History** . **Refresh** - click to refresh to view recent updates or edits. You may also refresh by using the **F5** shortcut. The chosen additional BOM Item can be changed at any time via the right-click **Operations** sub-menu. Use the **Column** tab of the *Properties* panel to quickly find, view and manage column visibility, name or aliases. When there is an alias defined for a column name, this is displayed in the BOM Items grid. All additional BOM Items and parameters added in ActiveBOM are available for other BOM-outputs, and also via the software API.
Fields of a custom row, column, or item can only be edited when the ActiveBOM document is in Base View mode.
#### Adding Instances of a Managed Component or Custom Item
After adding a Managed Component or a Custom Item, right-click on it and select the **Operations » Add Instances of** command to access the *Add to BOM Components* dialog. Use this dialog to define the number of instances of the component to the BOM.
![](../../../reference-pics/Dlg_Activebom_AddToBomComponents.webp)
Specify the **Designator prefix** , optional **Separator** (which can be defined to give results such as `X-1` , or `X:1` ) and the **Quantity** of components required (this value is used to define the designator range and will also appear in the ActiveBOM **Quantity** column). All other parameters, such as the Description, can be edited directly in the BOM Items grid.
#### Changing/Removing a Managed Component or Custom Item
To edit the designator, or to remove an instance of a managed component or a Custom Item, right-click on it and select the **Operations » Edit item** command. The *Change / Remove* dialog will open.
[![](../../../reference-pics/Dlg_Activebom_ChangeRemove.webp)](../../../reference-pics/Dlg_Activebom_ChangeRemove.webp)
**Options and Controls of the Change/Remove Dialog**
BOM Components - the grid region of the dialog lists each Instance of the new item. To edit the designator prefix or value, click in the appropriate New Designator cell and edit it as required.
Remove All - clicking this button will select all Instances of the additional BOM Item listed in the dialog and flag them to be removed. When the dialog's OK button is clicked, all items flagged Remove will be removed from ActiveBOM's BOM Items grid. Note that as there are no longer any instances of that new item; the item is also removed. This action cannot be undone.
Remove None - click this button to clear all Remove flags.
Remove Selected - when an instance is selected that is not flagged to be removed, the third button can be used to set the Remove flag for the currently selected instance(s).
Restore Selected - when an instance is selected that is currently flagged for removal, the third button can be used to clear the Remove flag from the currently selected instance(s).
### Data Sources
The default data sources available in ActiveBOM are the schematic component parameters ( ![Icon indicating that this parameter was sourced from a schematic component](../../../reference-pics/Icon_DataSource_Schematic.webp) ) , the Workspace component parameters for Workspace content ( ![Icon indicating that this parameter was sourced from a Workspace Library component stored](../../../reference-pics/Icon_DataSource_Server.webp) ) , and data provided by ActiveBOM ( ![Icon indicating that this parameter was sourced from the ActiveBOM document (BomDoc)](../../../reference-pics/Icon_DataSource_Bom.webp) ). From these sources, ActiveBOM generates the main project BOM Item grid. Data sources are enabled and their display controlled in the **Columns** tab of the ActiveBOM Properties panel .
By enabling the relevant **Sources** button (above the Columns list), the BOM can also include information taken from the following additional data sources:
![Click the PCB source button to include parameters from the PCB](../../../reference-pics/Btn_DataSource_Pcb.webp) **The PCB** - enable these to include PCB location/rotation/side of board data in the available **Columns** , for each of the components. If the project contains multiple PCB documents, the [Choose PCB to Use dialog](../../../reference-pics/Dlg_Activebom_ChoosePcbToUse.webp) will open, from which to select the required PCB.
![Click the Database source button to include parameters from the database (database components only)](../../../reference-pics/Btn_DataSource_Db.webp) **Database** - to load additional component parameters from an external database (via *.DbLib, *.SVNDbLib, or *.DbLink).
![Click the Altium Cloud Services source button to include parameters from the Altium Parts Provider](../../../reference-pics/Btn_DataSource_AltiumCloudServices.webp) **Altium Cloud Services** - enable this to access a broad range of additional component data, for those BOM Items that have been identified by the Altium Parts Provider and show a supply chain solution.
![Click the Document Parameters source button to include parameters from the project schematic documents](../../../reference-pics/Btn_DataSource_DocParams.webp) **Document Parameters** - enable this to include all detected schematic document parameters, across all schematics in the PCB project in the available **Columns** .
![The source of each parameter is indicated by the icon in the list of columns.](../../../reference-pics/Pnl_Properties_DataSources2.webp)
The source of each parameter is indicated by the icon in the list of columns.
**Data Source Parameter Priority**
If the same parameter is present in more than one data source, the following priorities are applied in ActiveBOM (highest to lowest):
1. BOM
2. PCB
3. Documents
4. Server
5. Database
6. Cloud
7. Schematic
8. Manual
The buttons above the Columns list enable/remove that data source, if a source is disabled then all data from that source is removed from the grid.
The checkboxes below the Columns list are convenient filters for the Columns list, use these to add/remove a data source from the Columns list, without removing the data from the grid.
As well as using the Altium Parts Provider it is also possible to connect to an existing company database via an ODBC connection. This is achieved by enabling the **Custom Parts Provider Synchronization** feature in Altium Designer (select the **Custom Data Synchronization** option in the [Configure Platform page](/documentation/altium-designer/installation-management/extending#browsing-and-modifying-the-core-feature-set) (under **Importers\Exporters** )) and enabling it as a provider in the [Data Management - Parts Providers](/documentation/altium-designer/data-management-parts-providers-preferences) page of the *Preferences* dialog. This feature effectively allows the company database to behave as a Workspace parts provider.
To learn more, read about Custom Database Parts Providers on the *Part Source Configuration* page ( [Altium 365 Workspace](/documentation/altium-365/part-source-configuration) , [Enterprise Server Workspace](/documentation/enterprise-server/part-source-configuration) ).
### Line Number Column
For PCB designs with assembly drawings, or for BOM data exchange between design engineers, cost engineers or purchasing specialists, the BOM line number (BOM Item position No) is a simple method used to individually distinguish BOM lines, which can then be used to explicitly identify or *find* the corresponding callout, component and depiction in the design.
As the project BOM data source, ActiveBOM supports user-defined Line #’s for the project BOM and has both manual and automatic Line # (BOM Item position No) management features.
To automatically set the position number for all project BOM Items (in Base view), click the **Set Line #** ![](../../../reference-pics/Btn_SetLineNumbers.webp) button. Line numbers are displayed in the **Line #** column, in the Item Details group of columns. Click the dropdown icon on the right of the button to open the *Line # Options* dialog, where the start and increment values can be defined. ![The Line Number Options dialog](../../../reference-pics/Dlg_Activebom_LineNumberOptions.webp)
The *Line Number Options* dialog The values entered in the dialog are retained for subsequent uses of the **Line #** command.
 
 
S
t
a
r
t
 
n
u
m
b
e
r
 
-
 
t
h
e
 
v
a
l
u
e
 
t
o
 
u
s
e
 
i
f
 
t
h
e
 
f
i
r
s
t
 
L
i
n
e
 
#
 
c
e
l
l
 
i
s
 
e
m
p
t
y
.
 
 
I
n
c
r
e
m
e
n
t
 
-
 
i
n
c
r
e
m
e
n
t
 
e
a
c
h
 
b
l
a
n
k
 
L
i
n
e
 
#
 
f
i
e
l
d
 
b
y
 
t
h
i
s
 
a
m
o
u
n
t
.
To manually change Line #'s, switch to Base view mode then select the required cell(s) in the Line # column and:
 
 
P
r
e
s
s
 
D
e
l
e
t
e
 
o
n
 
t
h
e
 
k
e
y
b
o
a
r
d
 
t
o
 
c
l
e
a
r
 
t
h
e
 
c
e
l
l
s
,
 
t
h
e
n
 
 
m
a
n
u
a
l
l
y
 
t
y
p
e
 
i
n
 
n
e
w
 
v
a
l
u
e
s
,
 
o
r
 
 
p
a
s
t
e
 
a
 
r
a
n
g
e
 
o
f
 
v
a
l
u
e
s
 
f
r
o
m
 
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
 
c
l
i
p
b
o
a
r
d
.
To renumber or continue numbering from a custom-added number, click on the required item Line # cell, then click the **Set Line #** ![Set Line Number button](../../../reference-pics/Btn_SetLineNumbers.webp) button. The *Line Numbering* dialog will open, where you can use the existing numbers as references and continuously number the selected or all empty cells, starting with the nearest non-empty cells above ( *Continue numbering* ) or delete all existing numbers and renumber all rows ( *Renumber all* ). The base and increment values last defined in the *Line # Options* dialog are used to calculate the numbers added, if required you can enter a seed value in the selected Line # cell to define the start number. The *Continue numbering* variation of the *Line numbering* dialog opens when SOME of the line numbers in an ActiveBOM document ( `*BomDoc` ) have already been defined. The *Renumber all* variation of the *Line numbering* dialog opens when ALL of the line numbers in an ActiveBOM document ( `*BomDoc` ) have already been defined.
The Line # management features are only available in Base view mode.
### Configuring and Saving the Display of the BOM Items Grid
Like any good spreadsheet application, the BOM Items grid can be configured to suit your requirements. As well as the traditional column ordering and sorting features, the current configuration can be saved as a BOM Set.
**Grid configuration features**
Display / hide any column - via the Columns feature in the Properties panel. Use the Search field at the top of the panel to quickly locate a column.
Change the order of columns - click and hold on the column title and drag and drop.
Change the width of a column - hover over the column edge in the title region and click and drag (look for the cursor), or double click at that location to auto-size to suit the column's contents.
Sort the entire grid by a column:
 
 
C
l
i
c
k
 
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
i
t
l
e
 
t
o
 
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
a
l
l
y
 
s
o
r
t
 
t
h
e
 
g
r
i
d
 
b
y
 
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
'
s
 
c
o
n
t
e
n
t
s
.
 
 
C
l
i
c
k
 
a
 
s
e
c
o
n
d
 
t
i
m
e
 
t
o
 
s
o
r
t
 
i
n
 
t
h
e
 
r
e
v
e
r
s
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
.
 
 
H
o
l
d
 
S
h
i
f
t
 
a
n
d
 
c
l
i
c
k
 
o
n
 
a
n
o
t
h
e
r
 
c
o
l
u
m
n
 
t
i
t
l
e
 
t
o
 
s
u
b
-
s
o
r
t
 
b
y
 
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
'
s
 
c
o
n
t
e
n
t
s
.
Filter the grid by a specific value - click the Filter icon ![Filter icon, click to filter the grid by values present in this column](../../../reference-pics/Icon_FilterThisList.webp) to filter the grid by a value used in that column. Select `(Custom)` to access the *Filter Editor* dialog to define the condition, operator, value, operator type, etc., to filter the selected column. [![The Filter Editor dialog](../../../reference-pics/Filter_Editor1_AD19.webp)](../../../reference-pics/Filter_Editor1_AD19.webp)
The *Filter Editor* dialog
Store the configuration as a BOM Set - more on this below.
#### Working with BOM Sets
Any number of BOM Item grid configurations can be saved - each of these is referred to as a BOM Set. After configuring the grid to your requirements, click the **Add** button in the **BOM Sets** region of the ActiveBOM *Properties* panel to add a BOM Set to the list.
![Click the eye icon to enable a BOM Set.](../../../reference-pics/Pnl_ActivebomProperties-BomSets-select.webp)
Click the eye icon to enable a BOM Set.
BOM Sets are configured in the ActiveBOM Properties panel .
The preferred BOM Set can be selected during BOM generation in the [Report Manager](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager#creating_a_bom) .
## Replacing a Component
It's not uncommon to identify an issue with a component when the BomDoc is being checked and made ready for ordering the parts. For example, the designer may have forgotten to finalize the selection of a component, or a component has gone EOL and the designer wants to explore the price and availability of potential replacements. Previously the only way to resolve this was to return to the schematic and edit the component, select a suitable part, then refresh the BomDoc.
Alternatively, you can change a component in the BomDoc, and then pushing that change back to the schematic via an Engineering Change Order. Right-click on the selected component(s) and select the **Operations » Change <ComponentName>** command. The [Replace Component dialog](/documentation/altium-designer/schematic/placed-components#replace_component) will open, where the replacement component can be searched for.
[![An existing part can be replaced via the right-click menu](../../../reference-pics/ChangeComponent3.webp)](../../../reference-pics/ChangeComponent3.webp) [![The Replace Component dialog is used to replace an existing component](../../../reference-pics/Dlg_ReplaceComponent_AD19_1.webp)](../../../reference-pics/Dlg_ReplaceComponent_AD19_1.webp)
When the *Replace Component* **OK** button is clicked the *Engineering Change Order* dialog will open, detailing the changes needed to synchronize the schematic with the BomDoc.
The Replace Component feature searches for a new component in the currently connected Workspace. If a suitable component is not returned by your search, the dialog will display a link to open the Manufacturer Part Search panel, where you can right-click and either: Acquire the component to your own Workspace (via the Create New Component dialog and Component Editor ); or Download the component locally as an Integrated Library Package in a zip archive. These commands will only be available if the part you choose in the Manufacturer Part Search panel includes Altium Designer models (look for the icon).
As an alternative to using the Search, Categories and Filters features in the Replace Component dialog, you can also right-click on a result and access the Find Similar Components dialog. The power of this dialog is that it takes the values of the component you right-clicked on and based on that, you can quickly locate multiple components that share common properties and parameters, over a range of values ( show image ).
If the component change also affects the board design, an Update PCB should also be performed from the schematic.
Learn more about [Applying the ECOs](/documentation/altium-designer/sch-pcb/keeping-synchronized#resolving_differences_applying_the_ecos) .
## Working with Variants
ActiveBOM supports PCB projects that include Design Variants. The Design Variants feature allows a single base PCB design to be created, which is then populated (loaded) in different ways. Each different loading of the assembled board is called a [*design variant*](/documentation/altium-designer/design-variants) .
Working with Design Variants:
Design variants are configured in the Variant Management dialog or the Variant Manager ( Project » Variants ).
To examine a variant, double-click on its name in the project's Variants folder in the Projects panel, as shown in the image below.
[![Image showing how to select a variant of the project](../../../reference-pics/Variants1-highlight.webp)](../../../reference-pics/Variants1-highlight.webp)
ActiveBOM supports variants in the following ways:
Display the BOM for a specific variant in Base view mode or Flat view mode
Option to include the Not Fitted items in the BOM Items list
Display a consolidated list of all parts used in all variants, in Consolidated view mode
Define manual solutions for both base components and varied components
### Variants in Base View Mode
For the selected variant, enable the **Show Not Fitted** option in the *Properties* panel to include these parts in the BOM Items grid. When this option is enabled, the **Fitted** column is automatically displayed in the Item Details.
In Base view mode the **Fitted** column will display either `Fitted` or `Not Fitted` . If a part is varied (an alternate part was chosen in this variant), the details of the alternate part are automatically displayed for that BOM Item.
[![Note that the current variant is displayed in the ActiveBOM status line.](../../../reference-pics/Variant_Base-highlighted.webp)](../../../reference-pics/Variant_Base-highlighted.webp)
Note that the current variant is displayed in the ActiveBOM status line.
### Variants in Consolidated View Mode
The Consolidated view mode displays all components used in all variants. The Consolidated view offers the following features:
If a component is varied, there will be a BOM Item for each alternate component that is used, with each of these BOM Items having the same designator. For example, in the image below, components DS1 and DS2 are each list twice, as the BGA variant uses a different colored LED from the TSOP variant. Component R1 appears three times because both the BGA and TSOP variants use a different resistor than the original in the base design.
In Consolidated view mode, when the Show Not Fitted option is enabled the Fitted column will display Fitted or Varied . Because the Consolidated view shows all components used in all variants, every component displayed is fitted in either the base or a variant.
For each variant, there is a <VariantName> - Qty column (indicating how many of this component are used in this variant) and a <VariantName> - Price column, which is the unit price times the value in the quantity column.
Because some designers create build documentation off the base design as well as the variants, there is also a Quantity column, reflecting the number of instances of this component used in a build of the base design. Hide this column if you do not generate build documentation off the base design.
The grid in Consolidated view mode uses color to indicate a cell whose value is different from that cell's value in the base design, as shown below.
[![Color in a cell indicates that the value in this cell is different from the value for that cell in the base design.](../../../reference-pics/Variant_Consolidated_AD18_1.webp)](../../../reference-pics/Variant_Consolidated_AD18_1.webp)
Color in a cell indicates that the value in this cell is different from the value for that cell in the base design.
To learn more about variants, refer to the [Design Variants](/documentation/altium-designer/design-variants) page.
## Working Between the BomDoc, the Schematic and the PCB
There are two features available to help you work between the BomDoc, the schematic and the PCB design: Cross Select and Cross Probe. The behavior of these features is configured in the [System - Navigation page](/documentation/altium-designer/preferences/system#navigation) of the *Preferences* dialog.
Both of these features can be used to locate the same component in other documents. The difference between Cross Select and Cross Probe is that Cross Select Mode selects the component in the target document but does not actively present that document, whereas Cross Probe actively presents the target document, and can also switch and make the target document's editor the active editor.
You can Cross Select or Cross Probe from the BomDoc to the schematic and PCB, you can not Cross Select or Cross Probe from the schematic or PCB, to the BomDoc.
### Cross Select Mode
Cross Select Mode must be enabled in each editor in which you wish to use it. Select the **Tools » Cross Select Mode** command ( **Shift+Ctrl+X** ). When Cross Select Mode is enabled the menu icon will be highlighted with an outline ![Cross Select icon, displays in the Tools menu when Cross Selection is enabled in an editor](../../../reference-pics/Icon_CrossSelectMode-Enabled.webp) .
Cross Select Mode requires the target document to be open. When you select a component in the BOM Items list of the BomDoc, that component will be selected and centered in the target schematic and PCB documents (if **Zooming** is enabled in the **Cross Select Mode** options on the [System - Navigation page](/documentation/altium-designer/preferences/system#navigation) of the *Preferences* dialog). Note that the target document will not present as the active document.
If the BomDoc is in Base view mode, then all instances of that part are selected on the schematic and PCB, as shown in the image below.
Cross Select Mode display behavior is controlled using the **Cross Select Mode** options on the [System - Navigation page](/documentation/altium-designer/preferences/system#navigation) of the *Preferences* dialog.
The target document will not be made the active document. It is therefore a good idea to have both source and target documents open side-by-side.
Cross selection from the schematic (or PCB) to the BomDoc is also supported.
[![Use the Cross Select feature to locate and select the component chosen in the BOM Item list, in the schematic and on the PCB.](../../../reference-pics/CrossSelect.webp)](../../../reference-pics/CrossSelect.webp)
Use the Cross Select feature to locate and select the component chosen in the BOM Item list, in the schematic and on the PCB.
### Cross Probing
Where Cross Select is simply a mode, which when enabled, displays the result each time you click in the BOM Items list, Cross Probe is a deliberate action.
Choose the **Tools » Cross Probe** command from the main menus or right-click on a BOM Item and select **Cross Probe** from the context menu to cross probe to that component on the schematic, the PCB component will also be cross probed to if the board file is open.
A key feature of Cross Probe is the ability to switch to the target document's editor. To Cross Probe and switch editors, hold the **Ctrl** key as you select the **Cross Probe** command.
[![Right-click to access the Cross Probe command, there will be an entry for the designator of each component present in that BOM Item.](../../../reference-pics/CrossProbe_AD19_1.webp)](../../../reference-pics/CrossProbe_AD19_1.webp)
Right-click to access the Cross Probe command, there will be an entry for the designator of each component present in that BOM Item.
During Cross Probing, it is more efficient to have the BomDoc (source) and schematic (target) documents displayed side-by-side, either by splitting the main design window, or opening the schematic in a new window. Commands for both of these are available in the document tab right-click menu.
## Properties Panel
When the active document is a BOM document ( `*.BomDoc` ), the *Properties* panel presents the **Document Options** .
The following collapsible sections contain information about the options and controls available:
**General**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_General_General_AD23_11.webp)
Production Quantity – the number of boards to be built. It is important to define this field as this is used during supply chain searching to check component availability from the suppliers.
Currency – the preferred currency to display component prices. Exchange rates for currency conversion are refreshed daily provided you are signed in to your Altium account. When you disconnect from Altium (on the System – Account Management page of the Preferences dialog), access to these updated rates is lost. In this situation, there is an option in the BOM reports dialog to use cached data.
Price Per Board – derived from the supplier-based data, this is the sum of Supplier Subtotals per Board , as described below. Note that the Price Per Board does not consider any Minimum Order Quantities (MOQs).
Order Price – Sum of Supplier Subtotals . Note that the Order Price factors in any MOQs, this is what the supplier is paid.
The following supplier-based data is used to derive the Price Per Board and the Order Price. This data can be included in a Bill of Materials by enabling the checkbox of each desired item in the **Columns** region:
Manufacturer n - name of the manufacturer.
Manufacturer Lifecycle n - manufacturer lifecycle status, if available.
Manufacturer Part Number n - manufacturer part number.
Supplier n - name of the Supplier.
Supplier Currency n – alphabetic code for the chosen currency used for pricing data.
Supplier Order Qty n – the higher value of either: (Item Quantity * Production Qty ), or; Minimum Order Qty (MOQ)
Supplier Part Number n – part number for the Supplier Item.
Supplier Stock n – how many units of the item the Supplier has in stock.
Supplier Subtotal per Board n – Supplier Unit Price multiplied by the Item Quantity , resulting in the subtotal for that item. Note that this value does not consider MOQ.
Supplier Subtotal n – Supplier Unit Price multiplied by the Supplier Order Quantity , resulting in the subtotal for that item with MOQ taken into consideration.
Supplier Unit Price n – cost per unit of the Supplier Item (without regard to any MOQ).
If target prices have been defined for each BOM Item, the **Target** column reflects these. To enter a target price for each BOM Item, enable the **TargetPrice** column on the **Columns** tab of the panel, then enter the price of each item in the Item grid.
**Supply Chain**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_General_SupplyChain_AD23_11.webp)
Supply Chain information is presented in the lower region of the ActiveBOM interface, showing a manufacturer component on the left with one or more colored supplier tiles to the right of it. This region displays data when valid supply chain information can be identified for a BOM Item. Each of these *Manufacturer & Supplier(s) Details* rows is referred to as a Solution. The manufacturer details are abbreviated to MPNs (Manufacturer Part Numbers) and the supplier details are abbreviated to SPNs (Supplier Part Numbers).
Refer to the [Managing the Solutions](/documentation/altium-designer/activebom/managing-solutions) to learn more about the Supply Chain.
Solutions per Item – the number of manufacturer parts you would like to be located for each BOM Item.
Suppliers per Solution – the number of suppliers you would like to be located for each manufacturer part.
Solutions
 
 
E
x
c
l
u
d
e
 
I
n
v
a
l
i
d
 
S
P
N
s
 
–
 
s
e
l
e
c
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
 
i
n
v
a
l
i
d
 
S
P
N
s
.
 
 
F
a
v
o
r
i
t
e
 
S
u
p
p
l
i
e
r
s
 
L
i
s
t
 
–
 
o
p
e
n
s
 
t
h
e
 
F
a
v
o
r
i
t
e
 
S
u
p
p
l
i
e
r
s
 
d
i
a
l
o
g
 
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
 
o
v
e
r
a
l
l
 
l
i
s
t
 
o
f
 
S
u
p
p
l
i
e
r
s
 
c
a
n
 
b
e
 
c
o
n
f
i
g
u
r
e
d
 
f
o
r
 
t
h
i
s
 
B
o
m
D
o
c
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
n
k
 
–
 
o
p
e
n
s
 
t
h
e
 
D
e
f
i
n
e
 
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
n
k
 
F
i
e
l
d
s
 
d
i
a
l
o
g
 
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
 
s
c
h
e
m
a
t
i
c
 
c
o
m
p
o
n
e
n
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
s
 
t
h
a
t
 
h
o
l
d
 
t
h
e
 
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
 
N
a
m
e
 
a
n
d
 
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
 
P
a
r
t
 
N
u
m
b
e
r
 
a
r
e
 
i
d
e
n
t
i
f
i
e
d
.
 
I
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
n
-
W
o
r
k
s
p
a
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
r
t
s
 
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
 
d
e
s
i
g
n
 
(
p
a
r
t
s
 
n
o
t
 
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
 
a
 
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
h
a
t
 
a
l
s
o
 
d
o
 
n
o
t
 
h
a
v
e
 
s
u
p
p
l
i
e
r
 
d
e
t
a
i
l
s
)
,
 
A
c
t
i
v
e
B
O
M
 
c
a
n
 
q
u
e
r
y
 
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
 
t
o
 
i
d
e
n
t
i
f
y
 
s
u
i
t
a
b
l
e
 
s
u
p
p
l
y
 
c
h
a
i
n
 
s
o
l
u
t
i
o
n
s
.
 
M
u
l
t
i
p
l
e
 
N
a
m
e
 
/
 
P
a
r
t
 
N
u
m
b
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
 
p
a
i
r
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
.
 
I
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
 
c
l
i
c
k
 
t
h
e
 
D
e
t
e
c
t
 
f
i
e
l
d
s
 
b
u
t
t
o
n
 
t
o
 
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
 
p
a
i
r
s
 
t
h
a
t
 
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
 
t
e
r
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
 
i
n
 
t
h
e
i
r
 
n
a
m
e
 
a
n
d
 
c
a
n
 
b
e
 
l
o
g
i
c
a
l
l
y
 
p
a
i
r
e
d
.
**BOM Items**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_General_BOMItems_AD23_11.webp)
This region is used to configure how the BOM Items should be grouped in the BOM Items grid.
Items
 
 
S
h
o
w
 
n
o
t
 
F
i
t
t
e
d
 
–
 
i
f
 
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
 
i
n
c
l
u
d
e
s
 
v
a
r
i
a
n
t
s
 
a
n
d
 
t
h
e
 
c
h
o
s
e
n
 
v
a
r
i
a
n
t
 
h
a
s
 
p
a
r
t
s
 
s
e
t
 
t
o
 
N
o
t
 
F
i
t
t
e
d
 
,
 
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
 
N
o
t
 
F
i
t
t
e
d
 
i
t
e
m
s
 
i
n
 
t
h
e
 
B
O
M
 
I
t
e
m
s
 
g
r
i
d
.
 
 
D
e
s
i
g
n
a
t
o
r
 
G
r
o
u
p
i
n
g
 
–
 
t
h
e
 
B
a
s
e
 
a
n
d
 
C
o
n
s
o
l
i
d
a
t
e
d
 
v
i
e
w
 
m
o
d
e
s
 
s
h
o
w
 
c
o
m
m
o
n
 
p
a
r
t
s
 
o
n
 
a
 
s
i
n
g
l
e
 
r
o
w
 
i
n
 
t
h
e
 
B
O
M
 
I
t
e
m
s
 
g
r
i
d
.
 
U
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
a
t
o
r
s
 
a
r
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
d
i
v
i
d
u
a
l
l
y
 
o
r
 
i
n
 
r
a
n
g
e
s
 
w
h
e
n
 
a
 
r
o
w
 
d
i
s
p
l
a
y
s
 
m
u
l
t
i
p
l
e
 
p
a
r
t
s
.
 
 
C
o
m
p
o
n
e
n
t
 
G
r
o
u
p
i
n
g
 
–
 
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
 
E
d
i
t
 
b
u
t
t
o
n
 
o
p
e
n
s
 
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
 
G
r
o
u
p
i
n
g
 
d
i
a
l
o
g
.
 
I
n
 
B
a
s
e
 
v
i
e
w
 
o
r
 
C
o
n
s
o
l
i
d
a
t
e
d
 
v
i
e
w
,
 
A
c
t
i
v
e
B
O
M
 
i
d
e
n
t
i
f
i
e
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
s
 
a
s
 
b
e
i
n
g
 
t
h
e
 
s
a
m
e
 
w
h
e
n
 
t
h
e
y
 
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
 
I
t
e
m
I
D
 
(
W
o
r
k
s
p
a
c
e
 
l
i
b
r
a
r
y
)
 
o
r
 
L
i
b
R
e
f
 
(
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
)
.
 
E
n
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
 
t
o
 
f
u
r
t
h
e
r
 
r
e
f
i
n
e
 
h
o
w
 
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
 
a
r
e
 
t
o
 
b
e
 
g
r
o
u
p
e
d
.
 
N
o
t
e
 
t
h
a
t
 
i
f
 
t
h
e
 
p
r
o
j
e
c
t
 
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
s
 
m
a
n
a
g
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
 
t
h
e
 
E
d
i
t
 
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
 
n
o
t
 
b
e
 
a
c
c
e
s
s
i
b
l
e
,
 
a
s
 
m
a
n
a
g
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
 
a
r
e
 
a
l
w
a
y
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
 
I
t
e
m
I
D
.
![](../../../reference-pics/Dlg_Activebom_ComponentGrouping.webp)
When adding an additional parameter, after clicking the
Add
button the text
Select parameter
will appear in the list. Double-click on the text to display a list of all parameters detected across all current BOM Items then select the required parameter from the list. Return to the default parameters (as shown in the image above) at any time by clicking the
Defaults
button.
**BOM Sets**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_General_BOMSets_AD23_11.webp)
BOM Sets provide a way of capturing the layout and configuration of the BOM Items grid and saving it as a named Set. Any number of BOM Sets can be defined.
**Current BOM Set** – click the eye icon to apply that BOM Set to the BOM Items grid.
**Add** – configure the visibility, order, and width of the columns, then click **Add** to capture that configuration as a BOM Set. To edit the BOM Set name click once to select it, then click a second time to edit the string.
**Update** – if the configuration of the BOM Items grid is changed, click **Update** to re-save this configuration.
**Delete** – click ![](../../../reference-pics/Btn_Delete.webp) to remove the currently selected BOM Set.
**BOM Checks**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_General_BOMChecks_AD23_11.webp)
ActiveBOM performs comprehensive checking of each BOM Item and any supply chain data that has been detected for that item.
Violation Type grid – displays a list of each type and quantity of violations currently present in the BomDoc. Click the filter icon to display only those BOM Items that fail that BOM Check. Note that a BOM Item can fail multiple BOM Checks.
BOM Checks – click to open the BOM Checks dialog in which the Report Mode can be configured for each possible Violation Type.
**Columns**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_Columns_AD23_11.webp)
This region of the panel is used to configure which parameters are displayed for each BOM Item and the data sources that are available for those parameters.
If you use the SiliconExpert or Z2Data integration functionality, you can also select columns of SiliconExpert or Z2Data parameters, respectively. Refer to the
Pulling Part Data from SiliconExpert
and
Pulling Part Data from Z2Data
pages to learn more.
Sources – in addition to the data added directly into the BomDoc ( ![](../../../reference-pics/Icon_DataSource_Bom.webp) ) , the default data sources available in ActiveBOM are the schematic component parameters ( ![](../../../reference-pics/Icon_DataSource_Schematic.webp) ) and the Workspace library component parameters for Workspace content ( ![](../../../reference-pics/Icon_DataSource_Server.webp) ). From these sources, ActiveBOM generates the main project BOM Item grid. The BOM also can also include information taken from the following additional data sources:
 
 
P
C
B
 
–
 
e
n
a
b
l
e
 
t
o
 
i
n
c
l
u
d
e
 
P
C
B
 
l
o
c
a
t
i
o
n
/
r
o
t
a
t
i
o
n
/
s
i
d
e
 
o
f
 
b
o
a
r
d
 
d
a
t
a
 
i
n
 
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
 
e
a
c
h
 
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
s
.
 
 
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
 
l
o
a
d
 
a
d
d
i
t
i
o
n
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
 
f
r
o
m
 
a
n
 
e
x
t
e
r
n
a
l
 
d
a
t
a
b
a
s
e
 
(
 
*
.
D
b
L
i
b
 
,
 
*
.
S
V
N
D
b
L
i
b
 
,
 
o
r
 
*
.
D
b
L
i
n
k
 
)
.
 
 
D
o
c
u
m
e
n
t
 
–
 
e
n
a
b
l
e
 
t
o
 
i
n
c
l
u
d
e
 
a
l
l
 
d
e
t
e
c
t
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
 
d
o
c
u
m
e
n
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
s
 
a
c
r
o
s
s
 
a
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
s
 
i
n
 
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
 
i
n
 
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
 
C
o
l
u
m
n
s
 
.
 
 
A
l
t
i
u
m
 
C
l
o
u
d
 
S
e
r
v
i
c
e
s
 
–
 
e
n
a
b
l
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
 
b
r
o
a
d
 
r
a
n
g
e
 
o
f
 
a
d
d
i
t
i
o
n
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
 
d
a
t
a
 
f
o
r
 
t
h
o
s
e
 
B
O
M
 
I
t
e
m
s
 
t
h
a
t
 
h
a
v
e
 
b
e
e
n
 
i
d
e
n
t
i
f
i
e
d
 
b
y
 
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
 
a
n
d
 
s
h
o
w
 
a
 
s
u
p
p
l
y
 
c
h
a
i
n
 
s
o
l
u
t
i
o
n
.
Columns – list of all available sources of part information available to ActiveBOM. The Columns region can be sorted by clicking on any of the heading fields.
 
 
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
 
–
 
e
a
c
h
 
r
o
w
 
h
a
s
 
a
n
 
e
y
e
 
i
c
o
n
;
 
c
l
i
c
k
 
t
o
 
c
o
n
t
r
o
l
 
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
 
o
f
 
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
 
i
n
 
t
h
e
 
m
a
i
n
 
B
O
M
 
I
t
e
m
s
 
g
r
i
d
.
 
 
S
o
u
r
c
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
 
a
n
 
i
c
o
n
 
t
o
 
s
h
o
w
 
f
r
o
m
 
w
h
e
r
e
 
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
 
i
s
 
s
o
u
r
c
e
d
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
 
p
r
o
p
e
r
t
y
/
p
a
r
a
m
e
t
e
r
 
a
s
 
d
e
f
i
n
e
d
 
i
n
 
t
h
e
 
s
o
u
r
c
e
 
d
o
c
u
m
e
n
t
 
o
r
 
a
s
 
e
n
t
e
r
e
d
 
f
o
r
 
a
 
u
s
e
r
-
c
r
e
a
t
e
d
 
B
o
m
D
o
c
 
c
o
l
u
m
n
.
 
 
A
l
i
a
s
 
–
 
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
 
a
n
 
a
l
i
a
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
 
t
o
 
r
e
n
a
m
e
 
a
 
c
o
l
u
m
n
.
Add – click to add a new Custom Column to the BOM Items grid.
**Related BOMs**
![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_AD26.webp?s11750d1764928371698)
The **Related BOMs** tab of the *Properties* panel for an Altium 365 Workspace project's ActiveBOM document is the user interface to the BOM CoDesign functionality. Refer to the [BOM CoDesign](/documentation/altium-designer/activebom/bom-codesign) page to learn more.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.