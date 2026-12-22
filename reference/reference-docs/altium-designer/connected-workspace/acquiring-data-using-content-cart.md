# Acquiring Workspace Data Using the Content Cart

_Source: https://www.altium.com/documentation/altium-designer/connected-workspace/acquiring-data-using-content-cart_

A Workspace's Data Acquisition feature provides a streamlined utility with which to essentially copy data between two Workspaces ( see compatibility information ). The vehicle through which this is done – your interface to the Data Acquisition Service – is the *Content Cart* . This is control-central for defining what is to be acquired from the source Workspace, and transferred into the nominated target Workspace – a trusty removal van that 'carts' your nominated data between established Workspace residences.
For more information about the service and its mechanics, see the
Data Acquisition Service
page (
Altium 365 Workspace
,
Enterprise Server Workspace
).
Now there's no better way to illustrate the workings of a feature than by example. So to illustrate the ins and outs of the *Content Cart* , and its use in acquiring data, this article takes a look at acquiring some components between the following Workspaces:
Source Server – a Workspace named Company Workspace .
Target Server – a second Workspace named Secondary Company Workspace .
## Accessing the Cart
Access to the *Content Cart* dialog is made from within the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) . While browsing the source Workspace from which you wish to obtain data, right-click on an Item Revision that you wish to acquire, and choose the **Operations » Add to Content Cart** command from the context menu. You can add one or more selected Item Revisions, or even a folder of Items. Initial access to the cart loads it with the Item Revision(s) that are selected in the source Workspace at the time of access:
A single specific revision of an Item.
Multiple specific revisions of the same Item.
The latest revisions of multiple Items.
The latest revisions of all Items in the selected folder (and its descendent structure). This allows you to load an entire folder onto the cart while preserving its folder structure. To acquire a folder (and its descendant structure), select it in the Server Folders region of the source Workspace (within the Explorer panel), then right-click and choose the Operations » Add to Content Cart command from the context menu.
Selecting the top-level entry for an Item will load the latest revision of that Item onto the cart.
You can also access the
Content Cart
from various aspect views within the
Explorer
panel, including the
Where-used
and
Children
aspect views. It can also be accessed from the
Search Results
window.
[![An example of accessing the Content Cart.](../../../reference-pics/WS_CC_access_AD21.webp)](../../../reference-pics/WS_CC_access_AD21.webp)
An example of accessing the *Content Cart* .
**Items That Can Be Acquired**
The following Item types can be acquired from a source Workspace, into a target Workspace, using the Data Acquisition feature:
3D Model
Altium Designer Preferences
Component (including associated Part Choices )
Component Template
Datasheet
Footprint
Managed Schematic Sheet
Outputjob
Schematic Template
Script
Simulation Model
Symbol
In addition, when acquiring a folder of items from the source Workspace, the following folder types are supported:
Components
Generic Folder
**Acquisition Considerations**
Things to take into consideration when acquiring data:
Only data Items in a released state in the source Workspace can be acquired.
Only the chosen revision of a source Item is acquired, and not all revisions that may exist for that Item.
When acquiring a revision of a source Component or Managed Schematic Sheet Item, all linked child Items will also be acquired:
 
 
C
o
m
p
o
n
e
n
t
 
I
t
e
m
 
–
 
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
 
r
e
v
i
s
i
o
n
s
 
o
f
 
f
o
l
l
o
w
i
n
g
 
l
i
n
k
e
d
 
c
h
i
l
d
 
o
b
j
e
c
t
s
:
 
S
y
m
b
o
l
 
I
t
e
m
,
 
F
o
o
t
p
r
i
n
t
 
I
t
e
m
(
s
)
,
 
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
(
s
)
,
 
S
i
m
u
l
a
t
i
o
n
 
M
o
d
e
l
 
I
t
e
m
,
 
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
 
I
t
e
m
,
 
D
a
t
a
s
h
e
e
t
 
I
t
e
m
(
s
)
,
 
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
 
a
s
s
o
c
i
a
t
i
o
n
s
.
Note that the [Component Type](/documentation/altium-designer/components-libraries/component-types) parameter is not transferred during the acquisition process, so transferred components will appear in the target's **Uncategorized** location in both the Altium Designer [Components panel](/documentation/altium-designer/schematic/searching-placing-components) and the Workspace [Components page](/documentation/altium-365/workspace-components#browsing-components) . You can apply the desired Component Type to single or multiple component entries using the [Change Component Type operation](/documentation/altium-designer/connected-workspace/component-folders-items#changing-a-released-component-type-on-the-fly) in the Altium Designer *Explorer* panel.
Managed Schematic Sheet Item – applicable revisions of following linked child objects: Component Item(s), Symbol Item(s), Footprint Item(s), 3D Model Item(s), Simulation Model Item(s), Component Template Item(s), Datasheet Item(s), Schematic Template Item.
The lifecycle of an acquired source Item revision will assume the initial 'post-release' state, as determined by the assigned lifecycle definition for the target Item. Any lifecycle history for the source Item revision will simply be ignored.
If a child Item of a chosen source Component/Managed Schematic Sheet Item can not, for whatever reason, be acquired, then acquisition of that chosen Component/Managed Schematic Sheet Item will not proceed.
A child Item Revision that is used by multiple parent Items – for example, a shared Symbol Item or Footprint Item – is only acquired once, and not for each parent Item Revision that is acquired.
**Acquiring Data Process - Summary**
Use the *Content Cart* to acquire all the data content you need. The process of acquiring data Items from a source server is straightforward, and can be summarized in the following steps:
1. The source server is automatically determined as the currently active server, but can be changed to another connected server from the selector menu available at the upper left of the *Explorer* panel.
2. Use the Content Cart's target server name drop down menu (highlighted in blue) to select an alternative target server from the list, which is populated with currently connected servers – choose the [Server Administration](/documentation/altium-designer/preferences/data-management#servers) option to enable/disable server connections. For Components, the target also can be specified as an Integrated Library file (IntLib) saved locally.
3. The original Item Revision is listed in the main grid. Any number of additional Item Revisions can be added to the cart. To do so, click the **Add More Items** control at the top-right of the dialog and choose the **Select** entry to access the *Choose Item* dialog (an incarnation of the *Explorer* panel). From here you can browse the source server for more Items, adding either one at a time, or in batch-style using standard multi-select tools. Alternatively, choose the **Add manually** entry to access the [Add new items dialog](/documentation/altium-designer/connected-workspace/acquiring-data-using-content-cart#Add_New_Items_Dlg) . This dialog allows you to paste an external list of items that you require (one item per line), and which can then be searched for within the source server, using a chosen search criteria ( **GUID** , **Item ID** , **Name** , or **MPN** ). Select and remove Item Revisions from the list (click the ![](../../../reference-pics/ContentCart-RemoveButton.webp) button) if you decide they are not to be acquired after all.
4. Click the **Change Settings** control at the bottom-right of the *Content Cart* dialog to access the [Content Cart Structure dialog](/documentation/altium-designer/connected-workspace/acquiring-data-using-content-cart#Content_Cart_Structure_Dlg) . From here you can define default options for each of the Data Item types supported for acquisition by the feature. This involves specifying a default folder in the target server, as well as default Lifecycle Definition, Item and Revision Naming Schemes, and a starting index. You also have the option to add a note, which can provide useful information about the acquisition to others, when browsing your acquired content.
5. Once the desired source Items have been chosen, click the ![](../../../reference-pics/PrepareCartButton.webp) button. This prepares the target server for acquisition, checking the status of the chosen Item revisions involved (in case they have been acquired previously), the parent-child links, and proposing the action required which, for new acquisitions, will be `Transfer new revision and item` . While the previously specified default acquisition options are applied during this preparation phase, properties of proposed target Items can be modified on an individual basis, as and if required. To do so, select an Item in the list and click the ![](../../../reference-pics/EditButton.webp) button.
6. With preparation complete, clicking on the ![](../../../reference-pics/DeliverCartButton.webp) button will proceed with the acquisition. An initial confirmation dialog will appear – click **Yes** to proceed with transfer of the content between source and target servers. A secondary confirmation dialog will confirm the result of the acquisition – browse the acquired Items in the target server through the *Explorer* panel.
Use the options in the *Content Cart Structure* dialog to modify default acquisition settings in-line with schemes employed (and preferred!) for those Item types in the target server. By default, these settings are defined to acquire each Item type in a distinct folder under a root folder, referred to as the name of the Content Cart. The default name is in the format `Content Cart – <Current Date> – <Current Time>` , and is reflected in the *Content Cart* dialog.
This can be changed to a more meaningful name as required. Alternatively, you can choose a folder in the target server, into which content on the Cart is to be delivered. This can be an existing folder, or a completely new one, created on-the-fly. The acquisition settings in the *Content Cart Structure* dialog are coarse-level defaults – properties at the individual Item-level can be defined if needed, giving finer-level control.
If an Item Revision has already been acquired, and the source Item has not been re-released since that acquisition, its
Status
will be
Already Exists
to reflect this. Since there is no action to be taken, the
Action
field will display as
Nothing to do
. Note that Item Revisions in the
Trash
are detected as acquired (
Already Exist
).
Acquired data points back to its original source. This ancestral link information can be seen by changing the aspect view tab for the target Item revision to its **Origin** aspect view tab.
## Specifying Source & Target Workspaces
The two Workspaces involved in the acquisition are specified in the top region of the *Content Cart* dialog. The source Workspace is automatically determined, based on the residence of the Item Revision(s) you have specified to acquire – typically, the Workspace you are currently signed into ( `Company Workspace` in this example). If connected to multiple Workspaces, click on the target Workspace's name, or on the ![](../../../reference-pics/CC_TargetDropDownControl.webp) control to its right, to access a drop-down listing of currently connected Workspaces. Switch Workspaces as required.
While you may be connected to more than one Workspace, remember that you can only ever be signed into one Workspace at any given time – this will be your Active Server .
The drop-down menu associated with the target Workspace also provides quick access to the Data Management – Servers page of the Preferences dialog, through the Server Administration entry. This can be useful if you haven't connected/signed-in to the intended target Workspace yet.
[![Specification of the source and target Workspaces, involved in the acquisition.](../../../reference-pics/WS_CC_SourceandTargetServers_AD21.webp)](../../../reference-pics/WS_CC_SourceandTargetServers_AD21.webp)
Specification of the source and target Workspaces, involved in the acquisition.
Note that the Workspace that will receive content data (the target Workspace) must be able to connect to the source Workspace. This means that an on-premises Altium Enterprise Server cannot act as the source of content data for an Altium 365 Workspace, since the latter cannot connect to the former – which is within a local LAN/WAN and not exposed to the internet.
Data Acquisition between Workspaces Summary:
| SOURCE |  | TARGET | SUPPORTED |
|---|---|---|---|
| Altium 365 Workspace | → | Altium Enterprise Server Workspace |  |
| Altium Enterprise Server Workspace | → | Altium Enterprise Server Workspace |  |
| Altium Enterprise Server Workspace | → | Altium 365 Workspace |  |
| Altium 365 Workspace | → | Altium 365 Workspace |  |
Also, note that the content data cannot be transferred between an Altium 365 Workspace and an Altium 365 GovCloud Workspace.
## Naming the Cart
Acquired data from the source Workspace will be copied into new revisions of Items in the target Workspace. By default, these Items will be located in a defined, and newly-created folder structure within that target Workspace. The top-level folder for this acquired content is named using the name of the cart itself. The default name is in the format `Content Cart - <Current Date> - <Current Time>` , and is determined at the moment the cart is accessed. This can be changed to a more meaningful name as required by clicking the **Change** control, to the right of the cart's name.
Use the subsequent *Content Cart Name Selection* dialog to directly enter the preferred name for the cart. Alternatively, you can choose a folder in the target Workspace, into which content on the Cart is to be delivered. This can be an existing folder, or a completely new one created on the fly. Browse to, and select an existing folder for the cart, using the *Choose Folder* dialog – accessed by clicking the ![](../../../reference-pics/dotdotdotbutton.webp) button, at the far right of the **Content Cart Name** field. Or, create a new folder within the folder structure, using commands from the right-click menu.
[![A Content Cart can be named as required. Either change the name of the cart (which will be delivered into a top-level folder with that name) or choose to deposit the content of the cart into a specific folder.](../../../reference-pics/WS_CC_ChangeCartNameorTargetFolder_AD21.webp)](../../../reference-pics/WS_CC_ChangeCartNameorTargetFolder_AD21.webp)
A *Content Cart* can be named as required. Either change the name of the cart (which will be delivered into a top-level folder with that name) or choose to deposit the content of the cart into a specific folder.
Any number of Content Cart 'folders' can be created when acquiring data into the target Workspace, giving maximum flexibility over where the acquired content is stored. Remember that no matter where in the target Workspace's folder structure the acquired data is initially stored, you are free to move Items and folders around as required.
## Specifying Items to Acquire
The main area of the *Content Cart* dialog presents an 'acquisition grid' – listing all Item Revisions that you have chosen to acquire from the source Workspace. Any number of Data Item Revisions can be 'loaded' onto the *Content Cart* for acquisition from the source Workspace. Initial access to the cart loads it with the Item Revision(s) that were selected in the source Workspace at the time of access, but any number of additional Items can be loaded. To do so, click the **Add More Items** control at the top-right of the dialog and choose the **Select** entry to access the *Choose Item* dialog (a 'trimmed-down' version of the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) ). From here you can browse the source Workspace for more Items. Remember, you can choose to add:
A single specific revision of an Item.
Multiple specific revisions of the same Item.
The latest revisions of multiple Items.
The latest revisions of all Items in the selected folder (and its descendent structure).
Alternatively, choose the **Add manually** entry to access the *Add new items* dialog. This dialog allows you to paste an external list of items that you require (one item per line), and which can then be searched for within the source Workspace, using a chosen search criteria ( **GUID** , **Item ID** , **Name** , or **MPN** ).
![](../../../reference-pics/Add_new_items1_AD18.webp)
[![The main acquisition grid, listing all Item Revisions chosen for acquisition from the source Workspace.](../../../reference-pics/MCS_CC_AcquisitionGrid_20_1.webp)](../../../reference-pics/MCS_CC_AcquisitionGrid_20_1.webp)
The main acquisition grid, listing all Item Revisions chosen for acquisition from the source Workspace.
Any Item Revision can be removed from the list by selecting it and clicking the
button.
## Cart Preparation
With the source Item Revisions chosen, the *Content Cart* now has to be 'prepared for delivery' to the target Workspace. To do this, click the ![](../../../reference-pics/PrepareCartButton.webp) button. This prepares the target Workspace for acquisition – checking the status of the chosen Item Revisions involved (in case they have been acquired previously), the parent-child links, and proposing the action to be taken. The results of this preparation phase are presented back in the main acquisition grid.
[![An example Content Cart, prepared ready for delivery to the target Workspace.](../../../reference-pics/MCS_CC_CartPrepared_20_1.webp)](../../../reference-pics/MCS_CC_CartPrepared_20_1.webp)
An example *Content Cart* , prepared ready for delivery to the target Workspace.
For each Item Revision involved in the acquisition, the **Source** region of the grid expands to present all applicable child Item Revisions and, optionally, the folder in which they reside within the source Workspace. For each Item Revision (parent and child alike) the following information can be presented in the **Target** region of the grid:
Revision ID – the full identifier for the Item Revision in the target Workspace, based on the defined Item Naming and Revision Scheme for that Item type.
Folder – the destination folder in the target Workspace in which the acquired Item Revision will be created/delivered.
Life Cycle – the lifecycle definition defined for the parent Item.
Naming Scheme – the revision naming scheme defined for identifying revisions of the parent Item.
Note – an optional note that can be used to provide useful information about the acquisition to others, when browsing the acquired content in your Workspace.
**Status** – the current state of the Item Revision in the target Workspace. Possible states are:
 
 
N
o
t
 
f
o
u
n
d
 
–
 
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
 
h
a
s
 
n
e
v
e
r
 
b
e
e
n
 
a
c
q
u
i
r
e
d
.
 
 
A
l
r
e
a
d
y
 
E
x
i
s
t
s
 
–
 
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
 
h
a
s
 
b
e
e
n
 
a
c
q
u
i
r
e
d
 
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
.
Note that the acquisition process also will detect an item residing in the target
Workspace Trash
, which is regarded as acquired and set to an
Already Exists
status. Empty the Trash and run the acquisition process again if you wish to re-acquire that Item.
**Action** – the action that needs to be taken in order to achieve synchronization between source and target Workspaces. Possible actions are:
 
 
T
r
a
n
s
f
e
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
 
a
n
d
 
i
t
e
m
 
–
 
f
o
r
 
c
o
m
p
l
e
t
e
l
y
 
n
e
w
 
a
c
q
u
i
s
i
t
i
o
n
s
,
 
w
h
e
r
e
 
t
h
e
 
I
t
e
m
 
h
a
s
 
n
e
v
e
r
 
b
e
e
n
 
a
c
q
u
i
r
e
d
 
b
e
f
o
r
e
.
 
I
n
 
o
t
h
e
r
 
w
o
r
d
s
,
 
c
r
e
a
t
e
 
a
n
 
I
t
e
m
 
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
 
a
n
d
 
a
 
n
e
w
 
p
l
a
n
n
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
 
t
o
 
a
c
c
o
m
m
o
d
a
t
e
 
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
.
 
 
T
r
a
n
s
f
e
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
 
o
f
 
e
x
i
s
t
i
n
g
 
i
t
e
m
 
–
 
w
h
e
n
 
a
c
q
u
i
r
i
n
g
 
a
n
o
t
h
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
 
a
n
 
I
t
e
m
,
 
a
n
d
 
a
 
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
a
t
 
I
t
e
m
 
h
a
s
 
b
e
e
n
 
a
c
q
u
i
r
e
d
 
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
.
 
 
N
o
t
h
i
n
g
 
t
o
 
d
o
 
–
 
t
h
e
 
c
h
o
s
e
n
 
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
 
h
a
s
 
a
l
r
e
a
d
y
 
b
e
e
n
 
a
c
q
u
i
r
e
d
 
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
.
Click on a column header to sort by the data in that column in ascending order. Click again to sort in descending order. Click-and-drag a column header to change the order of the columns themselves – valid locations are distinguished by vertical positional arrows. Right-click to access controls for toggling the display of data columns in both
Source
and
Target
regions (some of the listed above columns might be disabled by default).
### Cart Structure
As part of the preparation phase, the cart uses default settings defined for each Item type that can be acquired. These settings are defined in the *Content Cart Structure* dialog, accessed by clicking the **Change Settings** control at the bottom-right of the *Content Cart* dialog.
[![Default acquisition settings are defined in the Content Cart Structure dialog.](../../../reference-pics/MCS_CC_ContentCartStructureDialog_20_1.webp)](../../../reference-pics/MCS_CC_ContentCartStructureDialog_20_1.webp)
Default acquisition settings are defined in the *Content Cart Structure* dialog.
These settings are used to determine the properties of newly-created Item Revisions in the target Workspace – created ready, and in the planned state, to receive data from the original Item Revisions in the source Workspace. They include a default folder in the target Workspace, as well as default Lifecycle Definition, Item and Revision Naming Schemes, and a starting index. A default note is also defined, in the format `Acquired from <SourceWorkspaceName>` .
In terms of destination folders in the target Workspace, each Item type will be acquired into a distinct folder under:
A parent, top-level folder, named after the Content Cart itself
An existing folder, defined through the Content Cart Name selection dialog .
Modify these default acquisition settings in-line with schemes employed (and preferred!) for those Item types in your target Workspace. Click on a cell to access edit controls.
Note that Part Choices associated with a component are automatically propagated to the target Workspace. The Part Choice List entry in the Content Cart structure dialog applies only to the legacy Altium Vault and earlier versions of Altium Designer.
Restore structure settings back to their defaults by clicking the button.
The acquisition settings in the *Content Cart Structure* dialog are coarse-level defaults. For Items that have never been acquired before – so the parent Item and initial revision are being newly-created ( **Action** is `Transfer new revision and item` ) – properties at the individual Item-level can be defined if needed, giving finer-level control. To do so, select an Item Revision in the main acquisition grid, and click the ![](../../../reference-pics/EditButton.webp) button. This will give you access to the *Edit Item* dialog, from where you can modify Item properties as required – overriding default settings.
[![For greater control, you can define properties at the individual Item level.](../../../reference-pics/MCS_CC_EditItemEx_20_1.webp)](../../../reference-pics/MCS_CC_EditItemEx_20_1.webp)
For greater control, you can define properties at the individual Item level.
Any changes to the cart's name, its default structure settings, or individual Items themselves, require preparation to be performed again – to update the acquisition grid with those changes.
## Cart Delivery
Once preparation is complete, click on the ![](../../../reference-pics/DeliverCartButton.webp) button to proceed with the acquisition. A confirmation dialog will appear, notifying you that the *Content Cart* is about to be transferred from source to target Workspaces – click **Yes** to proceed. A second confirmation dialog will confirm the result of the acquisition, with the acquired Items available to browse in the target Workspace through the *Explorer* panel.
If, before closing the
Content Cart
dialog, you run the preparation again – clicking
– the
Status
and
Action
fields will update to reflect the result – displaying
Already Exists
and
Nothing to do
, respectively.
Acquired data points back to its original source. This ancestral link information can be seen by switching to the
Origin
aspect view tab for the target Item Revision. To quickly jump to the original source Item Revision, click the
button.
## Acquiring Data in IntLib Format
You also have the ability to acquire components from your Workspace, into an Integrated Library ( `*.IntLib` ). And when placing components from such an Integrated Library, the actual links are back to the components in the Workspace. This gives you the ability to effectively use your company's Workspace components in an offline fashion, while ensuring the design still maintains a true connection to those components in the source Workspace.
### Acquisition to an IntLib
From the *Content Cart* dialog, the process to acquire into an IntLib is as follows:
1. Click on the **Select target server** link and choose **IntLib file** from the menu. [![Set the target of the Content Cart to be an IntLib file.](../../../reference-pics/WS_CC_SettoAqcuireinIntLib_AD21.webp)](../../../reference-pics/WS_CC_SettoAqcuireinIntLib_AD21.webp)
Set the target of the *Content Cart* to be an IntLib file.
2. Specify the name, and location, for the generated IntLib file. By default, the file will be named in the format `Integrated_Library - <Date> - <Time>.IntLib` , and generated in the location `\Users\Public\Documents\Altium\AD<Solution/Version>\Library\ExportCmpLib` . Modify this as required through the *Save As* dialog – accessed by clicking the **Change** link. [![Accept the default target folder and filename, or change as required.](../../../reference-pics/WS_CC_ChangeIntLibGenerationFolderandFilename_AD21.webp)](../../../reference-pics/WS_CC_ChangeIntLibGenerationFolderandFilename_AD21.webp)
Accept the default target folder and filename, or change as required.
3. If you need to acquire additional components into the same IntLib, click the **Add More Items** link, and choose the **Select** entry to access the *Choose Item* dialog (a 'trimmed-down' version of the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) ). From here you can browse the source Workspace for more Items. Alternatively, choose the **Add manually** entry to access the *Add new items* dialog. This dialog allows you to paste an external list of items that you require (one item per line), and which can then be searched for within the source Workspace, using a chosen search criteria ( **GUID** , **Item ID** , **Name** , or **MPN** ).
4. Once ready, click the ![](../../../reference-pics/DeliverCartButton.webp) button to proceed with generation of the IntLib. A temporary Integrated Library Package ( `*.LibPkg` ) will be created, with source SchLib (with symbols, parameters, and model links) and PcbLib (with footprint models) files generated and added. This is then compiled to produce the IntLib file, which is generated in the specified folder. An information dialog will confirm the successful generation of the file. [![Deliver the cart to the target folder, which will contain the required Integrated Library file.](../../../reference-pics/WS_CC_GeneratedIntLib_AD21.webp)](../../../reference-pics/WS_CC_GeneratedIntLib_AD21.webp)
Deliver the cart to the target folder, which will contain the required Integrated Library file.
### Use of the IntLib
After generation, the IntLib can be added as part of the available non-Workspace libraries for the software (through the **Installed** tab of the [Available File-based Libraries dialog](/documentation/altium-designer/schematic/components-file-based-database-libraries#AvailableLibraries) ). It will then be available for use from the [Components panel](/documentation/altium-designer/schematic/searching-placing-components#components_panel) . Place components from the IntLib into your design as required. While effectively working with the components 'offline', the links back to the original Workspace components ensure continuity when you come back to working 'online' directly from your Workspace.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.