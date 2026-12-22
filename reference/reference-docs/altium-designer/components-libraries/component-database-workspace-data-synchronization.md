# Component Database to Workspace Data Synchronization

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/component-database-workspace-data-synchronization_

Database component libraries, which derive their component parameters from a master database, can be synchronized with that database when the library has been migrated to an [Altium 365 Workspace](/documentation/altium-365/workspace) or [Enterprise Server Workspace](/documentation/enterprise-server) .
Using the Altium Designer **Components Synchronization** feature, as outlined below, the data from a selected table within the master database is used to create a fully configured and mapped synchronization profile that may be run on-demand or as a timed process. The result is that data updates in the master database will propagate to the matching component parameters in a connected Workspace.
The feature allows companies that centrally manage component data in an enterprise system database to harness the benefits of a Workspace while maintaining synchronization with their enterprise system (PLM, PDM, ERP, etc) – or simply a shared database or CSV file. In auto-synchronization mode, a Windows Task schedule will perform the database to Workspace data update independently of the Altium Designer design client.
See [Importing Existing Libraries to Your Connected Workspace](/documentation/altium-designer/components-libraries/importing-existing-libraries-workspace) for information on importing database libraries to your Workspace.
To access components synchronization capabilities in Altium Designer, the **Custom Data Synchronization** feature must be enabled for your installation of Altium Designer. This feature can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
## Creating a Component Synchronization Configuration
Database to Workspace synchronization is established through the creation and setup of a *Components Synchronization Configuration* document ( `*.CmpSync` ) in Altium Designer. When connected to your Workspace, create the new document from the **File » New » Components Synchronization Configuration** menu command.
Add the desired master data source to the synchronization configuration from the ![](../../../reference-pics/AD-But_AddCmpSync.webp) button, or by dragging and dropping suitable files onto the **Data Sources** area of the interface. The configuration accommodates the following component parameter data sources:
Database Library files ( `*.dBLib` ) – which link to a master database source.
Access database files ( `*.mdb` , `*.accdb` )
Excel spreadsheets ( `*.xlsx` )
CSV files ( `*.csv` )
Other data sources, such as server-based OLE DB compatible interfaces (including PostgreSQL databases), via a proprietary connection string.
For database connectivity, the Parts Provider Synchronizer requires access to the 64-bit version of the *Microsoft OLE DB Provider* .
**Database connectivity and problem solving**
The required 64-bit version of the *Microsoft OLE DB Provider* is available on the host PC if:
the 64-bit version of Microsoft Access is installed, or where...
the Microsoft Access Database Engine redistributable (64-bit version) has been installed.
In situations where a 32-bit version of Microsoft Access is installed however, the operating system will not accept the 64-bit Access Database Engine installation. See [Using Database Libraries with 32-bit and 64-bit Altium Designer on the Same Computer](/documentation/altium-designer/components-libraries/database-libraries/using-32-64-bit-altium-designer-same-computer) for information on the options available.
In the below example, a database library for `Zener` diode components has been added to the configuration – note that this dBLib has previously been migrated to the Workspace. The library's source database ( `Semi_8.mdb` ) contains `DiodeGP` and `Zeners` tables, where the latter table is enabled for synchronization.
![](../../../reference-pics/CmpSync_CreateNew1_AD25.webp?s6610d1753094244907)
![](../../../reference-pics/CmpSync_CreateNew2_AD25.webp?s15482d1753094269839)
Select the data table (or tables) to be synchronized in the Properties panel , which is then accessed as a parametric data source that populates the **Components Preview** listing. The system will attempt to establish the type of component (resistor, capacitor, etc.) from the parameter data, and then apply that **Component Type** and its matching **Component Template** to the configuration – if required, these settings can be manually selected. Select a table entry under **Data Sources** to see the current configuration in the *Properties* panel.
[![](../../../reference-pics/CmpSync_TableSelected_AD26_2.webp?s19490d1764925798845)](../../../reference-pics/CmpSync_TableSelected_AD26_2.webp?s19490d1764925798845)
In this example the component type ( `Zeners` ) has been identified and its [Component Template](/documentation/altium-designer/components-libraries/workspace-component-templates) applied. The template then determines the target Workspace folder, component Naming Scheme and applied Lifecycle definition. Component entries are matched to source Database entries using a unique identifier, as specified by the **Key Parameter** entry in the *Properties* panel – in this case `Part Number` is used, although `Name` or even `Description` would be equally effective.
When a Database Library ( `*.dBLib` ) is used as a data source rather than a direct database type source ( `*.mdb` , `*.xlsx` , etc), the following information is extracted from the dBLib file and applied to the configuration:
The source database connection and path.
The database Table selection.
The Key lookup field (parameter).
These configuration settings will therefore match those used when the dBLib was generated, ensuring correct synchronization between migrated dBLib components and the source database.
## Synchronization
Once satisfied with the synchronization setup, save the configuration document and perform the database to Workspace library components synchronization from the ![](../../../reference-pics/AD-But_ExecuteConfig.webp) button, or set up a scheduled synchronization ( ![](../../../reference-pics/AD-But_ScheduleConf.webp) ).
In the example case shown below, the description parameter for two component entries has been updated in the source/master database. These changes can be observed by clicking the refresh button ( ![](../../../reference-pics/AD-But_Refresh.webp) ) in the configuration interface – this is optional, and does not affect the synchronization of updated data.
[![](../../../reference-pics/CmpSync_RefreshFromSource_AD25.webp?s18674d1753094947407)](../../../reference-pics/CmpSync_RefreshFromSource_AD25.webp?s18674d1753094947407)
A subsequent synchronization will update the Workspace component parameters from the current database field data. This change can be observed in the [Components](/documentation/altium-designer/schematic/searching-placing-components) and [Explorer](/documentation/altium-designer/connected-workspace#explorer_panel) panels. Refresh their views using the **F5** key or ![](../../../reference-pics/AD-But_Refresh.webp) button, respectively.
Detailed synchronization log files are available in the system's
C:\Users\Public\Documents\Altium\Logs\ComponentSync
folder.
As can be seen in the *Explorer* panel, new revisions have been created for the two updated components. Which parameters will create new component revisions when updated from the master database is determined by the **Parameter Mapping** settings in the synchronization configuration.
[![](../../../reference-pics/AD_CompSyncPerformed1_21.webp)](../../../reference-pics/AD_CompSyncPerformed1_21.webp)
Component Item revisions created during the component synchronization process will have the `Created by component synchronization` or `Modified by component synchronization` note (depending on whether a new item or a new revision of an existing item has been created). Display the **Note** column for the component type being browsed in the *Components* panel or the Workspace folder being browsed in the *Explorer* panel to easily identify components created/modified by component synchronization.
[![Display the Note column when browsing components. Shown here is an example in the Components panel. Hover the cursor over the image to see the Explorer panel.](../../../reference-pics/CmpSync_Notes_Pnl_Components_AD23.webp)](../../../reference-pics/CmpSync_Notes_Pnl_Components_AD23.webp)
Display the **Note** column when browsing components. Shown here is an example in the *Components* panel. Hover the cursor over the image to see the *Explorer* panel.
## Parameter Mapping
Control of the synchronized parameters is available in the **Parameter Mapping** region of the *Properties* panel, which offers a grid listing of the relationship between target Workspace parameters and source database parameters (fields). Also available are settings for the transferred parameter Type (text or unit-aware) and control of new Revision creation for updated parameters.
In terms of parameter mapping, the table columns represent the Workspace target ( **Parameter** ) and the source/master database fields ( **Column** ) – as in the column data shown in the **Components Review** grid of the main configuration interface. Parameters can be removed from the synchronization (skipped) or remapped to another available parameter. Parameter names can be edited, and parameter sets can be added, edited and removed. The base component parameters ( `ID` , `Name` , `Description` ) may be remapped but are otherwise read-only.
[![](../../../reference-pics/CmpSync_Pnl_Properies_ParameterMapping_AD25_9.webp?s23878d1753096275519)](../../../reference-pics/CmpSync_Pnl_Properies_ParameterMapping_AD25_9.webp?s23878d1753096275519)
The image above shows three states of parameter mapping in the *Properties* panel. On the left is when no Component Template is applied, the center image is the result when a template has been specified, and the image on the right demonstrates modified parameter mapping and Revision control.
Left image: By default, with no template applied, parameters are essentially mapped on a one-to-one basis between the master database and Workspace components. The `ID` parameter set to `<Auto>` here represents the automatic creation (if required) of the Workspace `Revision ID` parameter, which relates to the current Item **Revision Naming Scheme** setting – under **Advanced** in the panel. Also note that the database `Comment` field is automatically mapped to the Workspace `Name` parameter.
Center image: When a Component Template is applied ( `Zeners` here), database parameter fields are mapped to their equivalent template parameters. The system will automatically interpret common parameter mappings, such as `Pin Count` to `Pins` (a template parameter) in this case. Parameters that are not defined in the template are mapped on a one-to-one basis – the nine parameters at the bottom of the list in this example.
Right image: A range of database parameters have been removed from the synchronization configuration by setting their column modes to `<Skip>` . The `PackageReference` parameter has been mapped to the master database `Footprint` field. The **Revision** option has been unchecked for parameters `VZ(Max)` , `VZ(Min)` and `ZZ(Max)` , which means that a change in their value in the master database will not cause a new Workspace revision to be created when synchronization occurs – the changed value, however, is propagated to the Workspace component as normal.
## Part Choice Mapping
Using the components synchronization configuration document, you can define and sync part choice information. Control of the synchronized parameters is available in the **Part Choices Mapping** region of the *Properties* panel. Use the buttons at the bottom of the region to add and remove part choice parameter pairs ( **Manufacturer** / **Part Number** ) and drop-down menu options to define the mapping. When mappings are defined, the corresponding parameters appear under **Part Choice n** columns in the document grid area.
[![](../../../reference-pics/CmpSync_Pnl_Properties_PartChoicesMapping_AD25_9.webp?s21272d1753098592939)](../../../reference-pics/CmpSync_Pnl_Properties_PartChoicesMapping_AD25_9.webp?s21272d1753098592939)
Note that after executing a synchronization process, a component’s part choice list will be overwritten with the freshly mapped part choices, with the exception of any part choices that have been manually added.
## Properties Panel
When the active document is a Components Synchronization Configuration document ( `*.CmpSync` ), the *Properties* panel presents the configuration options. The following collapsible sections contain information about the options and controls available.
**Component Type Table**
[![](../../../reference-pics/CmpSync_Pnl_Properies_ParameterMapping_AD25_9.webp?s23878d1753096327838)](../../../reference-pics/CmpSync_Pnl_Properies_ParameterMapping_AD25_9.webp?s23878d1753096327838)
The image above shows three states of parameter mapping in the *Properties* panel. On the left is when no Component Template is applied, the center image is the result when a template has been specified, and the image on the right demonstrates modified parameter mapping and Revision control.
**Reset to Default** – used to revert all changes made.
**General**
 
 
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
 
–
 
l
i
s
t
s
 
t
h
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
.
 
 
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
 
l
i
s
t
s
 
t
h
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
 
w
h
i
c
h
 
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
 
t
a
r
g
e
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
 
f
o
l
d
e
r
,
 
c
o
m
p
o
n
e
n
t
 
N
a
m
i
n
g
 
S
c
h
e
m
e
 
a
n
d
 
a
p
p
l
i
e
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
.
 
 
*
*
K
e
y
 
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
 
–
 
l
i
s
t
s
 
t
h
e
 
k
e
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
 
m
a
t
c
h
e
d
 
t
o
 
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
a
t
a
b
a
s
e
 
e
n
t
r
y
 
u
s
i
n
g
 
a
 
u
n
i
q
u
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
r
.
**Advanced**
 
 
*
*
F
o
l
d
e
r
*
*
 
–
 
t
h
e
 
t
a
r
g
e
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
 
f
o
l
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
m
p
o
n
e
n
t
 
r
e
s
i
d
e
s
.
 
 
*
*
R
e
v
i
s
i
o
n
 
N
a
m
i
n
g
 
S
c
h
e
m
e
*
*
 
–
 
t
h
e
 
n
a
m
i
n
g
 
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
 
u
s
e
d
 
f
o
r
 
t
h
e
 
o
b
j
e
c
t
'
s
 
W
o
r
k
s
p
a
c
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
,
 
a
s
 
s
e
t
 
b
y
 
t
h
e
 
a
p
p
l
i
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
 
o
r
 
s
e
l
e
c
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
 
e
n
t
r
y
'
s
 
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
 
o
p
t
i
o
n
s
.
 
O
n
l
y
 
t
h
o
s
e
 
s
c
h
e
m
e
s
 
e
n
a
b
l
e
d
 
b
y
 
t
h
e
 
s
y
s
t
e
m
 
w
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
 
a
s
 
a
n
 
o
p
t
i
o
n
.
 
 
*
*
L
i
f
e
c
y
c
l
e
 
D
e
f
i
n
i
t
i
o
n
*
*
 
–
 
t
h
e
 
[
L
i
f
e
c
y
c
l
e
 
s
y
s
t
e
m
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
d
e
f
i
n
i
n
g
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
-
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
)
 
t
h
a
t
 
i
s
 
u
s
e
d
 
f
o
r
 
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
 
a
s
 
s
e
t
 
b
y
 
t
h
e
 
a
p
p
l
i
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
 
o
r
 
s
e
l
e
c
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
 
e
n
t
r
y
'
s
 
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
 
o
p
t
i
o
n
s
.
 
O
n
l
y
 
t
h
o
s
e
 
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
 
e
n
a
b
l
e
d
 
b
y
 
t
h
e
 
s
y
s
t
e
m
 
w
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
 
a
s
 
a
n
 
o
p
t
i
o
n
.
 
 
*
*
P
r
e
s
e
r
v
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
e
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
s
e
r
v
e
 
c
u
r
r
e
n
t
 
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
 
r
e
v
i
s
i
o
n
s
.
 
W
h
e
n
 
t
h
e
 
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
 
t
h
e
 
n
e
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
 
r
e
v
i
s
i
o
n
s
 
c
r
e
a
t
e
d
 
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
l
l
 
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
 
b
e
 
s
e
t
 
t
o
 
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
e
 
o
f
 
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
 
r
e
v
i
s
i
o
n
.
 
T
h
i
s
 
a
b
i
l
i
t
y
 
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
 
f
o
r
 
t
h
o
s
e
 
w
i
t
h
 
a
s
s
i
g
n
e
d
 
*
*
A
l
l
o
w
 
t
o
 
s
k
i
p
 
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
 
c
h
a
n
g
e
 
f
o
r
 
n
e
w
 
r
e
v
i
s
i
o
n
s
*
*
 
o
p
e
r
a
t
i
o
n
a
l
 
p
e
r
m
i
s
s
i
o
n
 
(
l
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
S
e
t
t
i
n
g
 
G
l
o
b
a
l
 
O
p
e
r
a
t
i
o
n
 
P
e
r
m
i
s
s
i
o
n
s
 
f
o
r
 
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
s
e
t
t
i
n
g
-
g
l
o
b
a
l
-
o
p
e
r
a
t
i
o
n
-
p
e
r
m
i
s
s
i
o
n
s
)
 
)
.
**Parameter Mapping** – offers a grid listing of the relationship between target Workspace parameters and source database parameters (fields). Also available are settings for the transferred parameter **Type** (text or unit-aware) and control of new Revision creation for updated parameters. In terms of parameter mapping, the table columns represent the Workspace target ( **Parameter** ) and the source/master database fields ( **Column** ).
 
 
*
*
A
d
d
*
*
 
–
 
u
s
e
 
t
o
 
a
d
d
 
a
n
 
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
3
0
/
B
t
n
_
D
e
l
e
t
e
.
w
e
b
p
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
 
–
 
u
s
e
 
t
o
 
d
e
l
e
t
e
 
t
h
e
 
s
p
e
c
i
f
i
e
d
 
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
**Part Choices Mapping** – offers controls using which you can define part choice parameter pairs ( **Manufacturer** / **Part Number** ) for the part choice information to be synchronized. Use drop-down menu options to define the mapping.
 
 
*
*
A
d
d
*
*
 
–
 
u
s
e
 
t
o
 
a
d
d
 
a
n
 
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
.
 
 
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
3
0
/
B
t
n
_
D
e
l
e
t
e
.
w
e
b
p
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
 
–
 
u
s
e
 
t
o
 
d
e
l
e
t
e
 
t
h
e
 
s
p
e
c
i
f
i
e
d
 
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
.
**Table Inclusion**
![](../../../reference-pics/comp_synch_properties.webp)
**Table Inclusion** – lists inclusion of database tables that you may check to be synchronized in the *Properties* panel, which is then accessed as a parametric data source that populates the **Components Preview** listing in the **Component Synchronization Configuration** menu.
## Scheduled Synchronization
Saved Synchronization Configurations are setup for automated database to Workspace component processing through the *Auto Synchronization Schedule* dialog, opened from the ![](../../../reference-pics/AD-But_ScheduleConf.webp) button in the main interface.
Scheduled synchronization, in compliance with the current configuration profile, can be set to a specific time of each day, at a particular time on various days of the week, or when you log on to Windows. You can also disable synchronization for when you are not logged on. When your settings are confirmed with the ![](../../../reference-pics/AD-But_Update.webp) button, the configuration will be added as a repeating task in the *Windows Task Scheduler* . Set to **No automatic synchronization** to remove an existing sync schedule.
[![](../../../reference-pics/CmpSync_SetSyncSchedule_AD25.webp?s34032d1753098354646)](../../../reference-pics/CmpSync_SetSyncSchedule_AD25.webp?s34032d1753098354646)
Database to components synchronization also can be run from the command line using the `ComponentSync.Executor.exe` application, found in the software installation's `\System` folder. The command syntax is `ComponentSync.Executor.exe [configuration file name]` . A typical example might be:
`C:\Program Files\Altium\AD<Solution/Version>\System\ComponentSync.Executor.exe C:\Users\Public\Documents\Altium\CmpSync\MySyncConfig.CmpSync`
[![](../../../reference-pics/CmpSync_CommandLine_AD26.webp?s25746d1758881998670)](../../../reference-pics/CmpSync_CommandLine_AD26.webp?s25746d1758881998670)
Depending on the operating system, surrounding quote characters may be required for paths that include spaces.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.