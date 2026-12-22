# Browsing Items

_Source: https://www.altium.com/documentation/altium-designer/connected-workspace/items/browsing_

You can navigate the content in a Workspace in several ways:
Click on a folder whose contents you want to peruse in the Server Folders region of the Explorer panel.
Use the Address Bar at the top of the panel. The Address Bar reflects the current folder being browsed along with the hierarchical path to that folder.
Use a Workspace's search feature. Enter a keyword-based on a comment or description then press **Enter** or click the magnifying glass icon. The entire Workspace will be scanned and the results of the search listed in terms of matching Items. When performing a search in the panel, the results default to showing the latest version only.
You also will come across various places that offer the ability to access the
Explorer
panel directly for a given Item through an associated
Show in Explorer
or
Show in Server
command. For example, right-click over a Workspace library component placed in a schematic or PCB document and choose the
Part Actions » Show <ItemID-RevisionID> [<ItemName>] in Server
or
Component Actions » Show <ItemID-RevisionID> [<ItemName>] in Server
command, respectively, from the context menu, to open the
Explorer
panel with the specific revision of the corresponding Component Item selected/presented.
The entire folder structure can be expanded or collapsed using corresponding commands (
Expand All
and
Collapse All
) available on the panel's right-click menu. To expand fully a particular folder and all its descendant sub-folders, right-click on that folder and use the
Expand Subtree
command.
The content of the selected folder will be shown in the Items region of the panel.
**Commands for the Items Region**
![](../../../../reference-pics/RC_Explorer_AD_20_1.webp?VersionId=TkLG8n.57j8RZtnjDUi2NmdHui0IsVpr)
**Place** – use to place an instance of the currently selected Item-Revision where such placement is supported, for example, placement of a component or managed sheet onto an active schematic sheet. The symbol for the component or the managed sheet symbol will appear floating on the cursor ready for placement.
**Edit** – use to open an item, such as a component, managed sheet, or template, in its associated editor. Once edited, it is saved back to the Workspace as a new revision of the item.
**Upload** – use to upload a constituent object into an Item, such as a schematic document into a Managed Schematic Sheet or an OutJob file into an Output Job Template, via the [Create New Revision dialog](/documentation/altium-designer/workspace-content-types#Create_New_Revision_Dlg) .
**Operations** – use to access a sub-menu of commands including:
 
 
*
*
A
d
d
 
t
o
 
C
o
n
t
e
n
t
 
C
a
r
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
d
d
 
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
 
I
t
e
m
(
s
)
 
t
o
 
y
o
u
r
 
C
o
n
t
e
n
t
 
C
a
r
t
 
u
s
i
n
g
 
t
h
e
 
[
C
o
n
t
e
n
t
 
C
a
r
t
 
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
a
c
q
u
i
r
i
n
g
-
d
a
t
a
-
u
s
i
n
g
-
c
o
n
t
e
n
t
-
c
a
r
t
)
 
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
 
I
t
e
m
 
a
n
d
 
s
a
v
e
 
i
t
 
t
o
 
a
n
o
t
h
e
r
 
l
o
c
a
t
i
o
n
 
u
s
i
n
g
 
t
h
e
 
*
B
r
o
w
s
e
 
f
o
r
 
F
o
l
d
e
r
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
 
s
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
 
o
p
e
n
 
t
h
e
 
B
a
t
c
h
 
S
t
a
t
e
 
C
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
 
u
s
e
 
t
o
 
c
o
p
y
 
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
 
I
t
e
m
-
R
e
v
i
s
i
o
n
.
 
A
 
c
o
p
i
e
d
 
I
t
e
m
 
i
s
 
o
p
e
n
e
d
 
f
o
r
 
e
d
i
t
i
n
g
 
i
n
 
i
t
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
 
e
d
i
t
o
r
,
 
s
u
c
h
 
a
s
 
t
h
e
 
[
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
 
w
h
e
n
 
c
l
o
n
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
 
W
h
e
n
 
i
n
 
t
h
e
 
P
r
o
j
e
c
t
 
V
i
e
w
 
(
r
a
t
h
e
r
 
t
h
a
n
 
C
l
a
s
s
i
c
 
V
i
e
w
)
 
m
o
d
e
,
 
t
h
e
 
P
r
o
j
e
c
t
 
c
o
p
y
 
o
p
e
r
a
t
i
o
n
 
i
s
 
i
n
v
o
k
e
d
 
f
r
o
m
 
t
h
e
 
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
 
c
o
m
m
a
n
d
 
o
f
 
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
4
5
5
8
/
d
o
t
s
_
2
1
_
0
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
Q
6
G
E
s
3
r
7
E
B
k
V
5
j
9
0
8
o
v
Q
r
r
M
u
M
v
p
7
h
q
u
.
)
 
b
u
t
t
o
n
 
m
e
n
u
 
(
t
o
p
 
r
i
g
h
t
)
.
 
A
 
c
o
p
i
e
d
 
P
r
o
j
e
c
t
 
i
s
 
o
p
e
n
e
d
 
f
o
r
 
c
o
n
f
i
g
u
r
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
 
*
C
o
p
y
 
P
r
o
j
e
c
t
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
,
 
w
h
e
r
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
y
 
b
e
 
s
e
t
 
t
o
 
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
 
t
y
p
e
.
 
 
*
*
E
x
p
o
r
t
 
G
r
i
d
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
 
S
e
l
e
c
t
 
c
o
l
u
m
n
s
 
f
o
r
 
d
a
t
a
 
e
x
p
o
r
t
 
d
i
a
l
o
g
 
t
o
 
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
 
c
o
l
u
m
n
 
d
a
t
a
 
t
o
 
b
e
 
e
x
p
o
r
t
e
d
.
 
T
h
e
 
e
x
p
o
r
t
e
d
,
 
s
e
m
i
c
o
l
o
n
-
d
e
l
i
m
i
t
e
d
,
 
C
S
V
 
f
i
l
e
 
w
i
l
l
 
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
 
d
a
t
a
 
f
o
r
 
a
l
l
 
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
 
c
u
r
r
e
n
t
 
l
i
s
t
 
g
r
i
d
 
v
i
e
w
.
**Create Item** – use to add a new content item of the type that matches the current folder (Components, Templates, Managed Schematic Sheets, etc), which then will be opened in its associated editor. To create a different type of item, select the **Other Item Type** sub-option and then select an alternative type from the **Content Type** menu of the [Create New Item dialog](/documentation/altium-designer/workspace-content-types#create_new_item_dlg) .
**Move Item** – use to access the *Move Item* dialog to determine the new placement of Items. **Note:** Moving a Component entry to a different Components Folder does not change the **Category** it is listed under in the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . This is because the **Category** a component is listed under in the *Components* panel is defined by its **Component Type** parameter, and is not related to the Workspace folder it resides in. To specify or change a component's type on-the-fly , right-click on its entry in the *Explorer* panel and then select the **Operations » Change Component Type** option from the context menu to open the *Choose component type* dialog.
**Delete Item** – use to delete an Item.
**History** – use to access a detailed view for the currently selected Item, opened as a new tabbed view within the software. The [Item View](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) provides a highly detailed view of the Revision and Lifecycle history of a specific Item, as well as showing all of the elements that make up that Item. The view also includes a Timeline. Use the Timeline to examine the exact time and date of any change made to the Revision level or Lifecycle State of that Item and who made the change.
**Properties** – use to access the *View Item Properties* dialog in which you can view the properties for the currently selected Item. If no revisions for that Item have yet been released, the properties can be modified.
**Navigate To <item>** – from the **Item ID** column, use to open the selected item preview in the *Explorer* panel.
For each Item revision in a Workspace, the *Explorer* panel allows you to browse different aspects of that revision, where applicable. This is done using one or more views for that revision by using the tabs at the bottom of the panel.
[![](../../../../reference-pics/Pnl_Explorer_Tabs_AD22_4.webp?VersionId=zCjGZ7KRqS5rWoN_fZwpzx8iDqgeP6bK)](../../../../reference-pics/Pnl_Explorer_Tabs_AD22_4.webp?VersionId=zCjGZ7KRqS5rWoN_fZwpzx8iDqgeP6bK)
The default-level view is the **Preview** . Click additional tabs to view more information (the available tabs will depend upon the type of Item that is currently selected):
**Preview** – view a composite depiction of the selected Item that includes graphic representations of documents and models, parameter data, associated sub-items, etc. The view is automatically set for different types of Items and whether the Classic or interpreted view modes (see above) are selected for Components and Projects.
**Lifecycle** – explore the Item's revisions levels and [Lifecycle](/documentation/altium-designer/connected-workspace/defining-lifecycle-definitions) state change. The Lifecycle may be progressed through the states that are assigned to the item type – for example, the Component Lifecycles states ( `Draft` , `Prototype` , etc) for a component.
**Children** – view sub-elements of an Item, such as the generated fabrication documents (Gerber, NC Drill, etc) in the Fabrication package ( `FAB-<project name>` ) of a released project or the schematic document and components used in a Managed Schematic Sheet.
**Part Choices** – view or add to the [Part Choices](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#part-choices) (manufacturer part entries with associated supplier data) that are assigned to a component. To be able to manage part choices, a user must have **Part Choice Management** permission. Refer to the [Setting Global Operation Permissions for a Workspace](/documentation/altium-designer/connected-workspace/setting-global-operation-permissions) page to learn more. If you have the [Part Choice Revision Control](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#part_choice_revision_control) feature enabled for your Workspace, the **Part Choices** aspect view can be used only to view the part choices. To modify part choices for a component, it must be opened for editing and saved to the next revision.
**Where-used** – view where the selected Item revision is used by another Workspace item, for example, a project that uses the currently selected component. Usage of components in Workspace projects is tracked at the level of specific component revisions. When browsing component revisions in the *Explorer* panel, the **Where-used** aspect view tab shows entries of projects highlighted when this specific revision is used in these projects. Otherwise, the project entries will be dimmed. [![](../../../../reference-pics/Pnl_Explorer_WhereUsed_Revisions1_AES8_0.webp?s27610d1758615427555)](../../../../reference-pics/Pnl_Explorer_WhereUsed_Revisions1_AES8_0.webp?s27610d1758615427555) In this example, the latest revision (revision 2) of a component is used in two projects, so project entries on the **Where-used** aspect view tab are highlighted when revision 2 of the component is selected but not for revision 1. [![](../../../../reference-pics/Pnl_Explorer_WhereUsed_Revisions2_AES8_0.webp?s25742d1758615453859)](../../../../reference-pics/Pnl_Explorer_WhereUsed_Revisions2_AES8_0.webp?s25742d1758615453859) In this example, an older revision (revision 1) of a component is used in a project, so the project entry on the **Where-used** aspect view tab is highlighted when revision 1 of the component is selected but not for revision 2.
**Origin** – view from where the Item originated, such as a Component that has been acquired from Altium's cloud resources. Full details of the source item are shown, where possible.
**Data Sheet** – view or add file-based [datasheets](/documentation/altium-designer/components-libraries/adding-datasheets-component) stored with the selected component.
Double-clicking on the entry for a child Item in the
Preview
aspect view tab, or on an Item entry in the
Children
or
Where-used
aspect view tabs, will take you to that Item within the applicable Workspace in which it resides.
[![Browse different aspects of an Item revision using its associated views.](../../../../reference-pics/Pnl_Explorer_Tabs_combo_AD23_8.webp?VersionId=dvSFsWKfiaZ0NYK1sgyOTYB3NDbdmGSY)](../../../../reference-pics/Pnl_Explorer_Tabs_combo_AD23_8.webp?VersionId=dvSFsWKfiaZ0NYK1sgyOTYB3NDbdmGSY)
Browse different aspects of an Item revision using its associated views.
## Clickable URLs
Further improving the usability of Workspaces, the *Explorer* panel supports clickable URLs. This functionality can be found in a variety of relevant areas, including:
Clicking on a component parameter whose value is a URL, opening the target page in an external web browser.
Clicking on a URL in the supply chain data for a component, opening the target page in an external web browser.
Clicking on a document in the Released Documents region – from the Preview aspect view tab for a revision of a PCB Fabrication Data Item, PCB Assembly Data Item, or PCB Project Design Item – to open that document.
For component parameters and Released Documents of a Project-related Item, this functionality is also available when viewing the full details for an Item, directly in Altium Designer. To access this view, right-click on the Item's entry in the
Explorer
panel, and choose
History
from the context menu.
**Clickable Component Parameter URLs**
For a released component in a Workspace, the **Preview** aspect view tab presents a region for that component's parameters. For a parameter whose value is a URL – such as a datasheet, package specification, or manufacturer's website - click the URL to open it in an external web browser.
The value for such a parameter can be a URL-link (starting
http://
or just
www.
), an FTP-link, a link to a shared network folder, or a link to a local folder.
If the link is to a PDF document, that document will either open within the browser or in an external PDF reader – in accordance with options configured for your browser.
[![Example clickable Parameter URLs on the Preview aspect view tab for a Component Item in the Explorer panel.](../../../../reference-pics/EP_ClickableURLsEx-ComponentParams_20_1.webp?VersionId=DTBBV1YbFchoKEm9ExNMG8aPaR6uhCV4)](../../../../reference-pics/EP_ClickableURLsEx-ComponentParams_20_1.webp?VersionId=DTBBV1YbFchoKEm9ExNMG8aPaR6uhCV4)
Example clickable Parameter URLs on the **Preview** aspect view tab for a Component Item in the *Explorer* panel.
**Clickable Supply Chain URLs**
Each released component in a Workspace can have defined supply chain data, in the form of Part Choices. These are presented on the **Part Choices** aspect view tab. The actual supply chain intelligence is sourced from the Workspace's local *Part Catalog* and the relevant Part Source – either the aggregate parts database of the **Altium Parts Provider** (which itself interfaces to, and gathers the parts from, enabled Suppliers), or a linked local parts database (a Part Source configured as a Custom Database Parts Provider, and where supported by your specific type of the Workspace). Clickable URLs associated with each part choice are:
Manufacturer Name and Manufacturer Part Number – a clickable link to the manufacturer site, providing detailed information on that manufacturer part.
Supplier part number (in an SPN tile) – a clickable link to that part on the supplier's site.
Click a URL to open it in an external browser.
[![Example clickable URLs associated with a defined Part Choice for a component in the Workspace.](../../../../reference-pics/Pnl_Explorer_ClickableURLsEx_PartChoices_AD23_8.webp?VersionId=TPRL7yyZz7Spllft2F.aFH5DIRVEcOYI)](../../../../reference-pics/Pnl_Explorer_ClickableURLsEx_PartChoices_AD23_8.webp?VersionId=TPRL7yyZz7Spllft2F.aFH5DIRVEcOYI)
Example clickable URLs associated with a defined Part Choice for a component in the Workspace.
**Clickable Released Document URLs**
After releasing a board design project – either the fabricated bare board (PCB Fabrication Data Item) or an assembled board (PCB Assembly Data Item) – you can open any of that design's documents. First, ensure you are viewing the folder for the required project in its Classic View (click the ![](../../../../reference-pics/EP_PreferencesButton.webp?VersionId=_TbutGWzyHmNfHRPpM63idYoO7I3O59s) button at the top right of the *Explorer* panel and choose the **Classic View** command from the context menu). Browse to the applicable Item Revision and switch to that revision's **Preview** aspect view tab. Then, in the **Released Documents** region, hover over a generated output document – the cursor will change to a hand cursor, synonymous with URLs. Click on one of these URLs to open that document. Those documents native to Altium Designer will be opened directly for viewing within Altium Designer. For non-Altium Designer documents, such as output PDF files, or Excel-format BOMs, these will be opened directly in the relevant software application (provided it is installed).
This functionality is also supported for the design source – released automatically into the next revision of the relevant PCB Project Design Item when using the
Project Releaser
. Documents are opened for viewing in non-editable, Read-only fashion. For individually-opened schematic documents, a watermark is used to reinforce this fact.
A document can also be opened for viewing by using the
View
command from the right-click context menu.
[![Click to open a released document. Those document types that are not native to Altium Designer will be opened in their respective applications (where available).](../../../../reference-pics/EP_ClickableURLsEx-ReleasedDocuments_20_1.webp?VersionId=rBHZlFdVrSQLa0tfiE6on.fLrAEGEXpQ)](../../../../reference-pics/EP_ClickableURLsEx-ReleasedDocuments_20_1.webp?VersionId=rBHZlFdVrSQLa0tfiE6on.fLrAEGEXpQ)
Click to open a released document. Those document types that are not native to Altium Designer will be opened in their respective applications (where available).
## Viewing Revisions
You can configure the revisions that are displayed in the panel by clicking the ![](../../../../reference-pics/Revisions_Button.webp?VersionId=eHZWlH1Z5ZFcvHC3isRKgcQ_sN2KuSGR) icon to access a drop-down of revision choices.
![](../../../../reference-pics/Pnl_Explorer_Menu_AD22_4.webp?VersionId=oUscPw09R1yrDmjmv3R0gehmolJEo1Gh)
Load all pages – select to load all revisions.
Show Hidden Revisions – select to show any hidden revisions.
Show only latest – select to only show the latest revisions.
View – select whether you'd like to view the items in Classic View or interpreted view ( Components View / Project View ).
### Folder Content Loading
When you click on any folder within the **Server Folders** structure region of the *Explorer* panel, only a portion of that folder content will be initially loaded, where applicable to do so. This greatly decreases the folder's initial load time. As you scroll to the end of the initial content, an additional portion of the folder content will be loaded.
To have all content for the folder loaded, click the
button at the top of the panel, and use the
Load all pages
option on the associated menu to switch from portion loading of folder content (option disabled) to full loading of folder content (option enabled).
### Showing Hidden Revisions
*Related page:* [Defining Lifecycle Definitions for a Workspace – Controlling Item Revision Visibility and Applicability](/documentation/altium-designer/connected-workspace/defining-lifecycle-definitions#controlling-item-revision-visibility-and-applicability)
For an Item Revision entering a lifecycle state that has its **Visible in Vault panels** attribute disabled, that revision will, by default, not be displayed in the *Explorer* panel. And if it is the latest revision of the Item, then the entire entry for that Item will effectively be hidden from view. This visibility state – defined at the state level – can be overridden globally for all Items.
To display all Item Revisions that are currently not visible, click the ![](../../../../reference-pics/EP_PreferencesButton.webp?VersionId=_TbutGWzyHmNfHRPpM63idYoO7I3O59s) control, at the top-right of the **Items** region of the panel, and enable the **Show Hidden Revisions** option, on the associated menu.
[![Displaying hidden Item Revisions while browsing content in the Explorer panel. Hover over the image to see the result.](../../../../reference-pics/MCS_State_RevealHiddenRevisions1_20_1.webp?VersionId=3lMrw7LywpCAIFZPzymESzdwEkxmXeKW)](../../../../reference-pics/MCS_State_RevealHiddenRevisions1_20_1.webp?VersionId=3lMrw7LywpCAIFZPzymESzdwEkxmXeKW)
Displaying hidden Item Revisions while browsing content in the *Explorer* panel. Hover over the image to see the result.
### Showing Only the Latest Item Revisions
Over time, the content in your Workspace may undergo changes as they evolve, with each change resulting in a new revision to accommodate the modified data. When browsing Items, it is typically only the latest revision that is required. All other previous revisions tend to become a level of noise, cluttering the designer's field of view. To alleviate this, the *Explorer* panel defaults to show only the latest revisions of Items.
To display all revisions of Items in the *Explorer* panel, click the ![](../../../../reference-pics/EP_PreferencesButton.webp?VersionId=_TbutGWzyHmNfHRPpM63idYoO7I3O59s) control at the top-right of the **Items** region of the panel, and disable the **Show only latest** option from the associated menu.
This option is a global setting that applies to all Items in the Workspace, irrespective of type and the visual folder in which they reside.
[![By default, the Explorer panel shows only the latest revisions of Items. Hover over the image to see an example of the command disabled.](../../../../reference-pics/EP_ShowOnlyLatest1_AD21_7.webp?VersionId=MlQAPjCsdCjqE5Ho6LAlRx5GnBH6OPOn)](../../../../reference-pics/EP_ShowOnlyLatest1_AD21_7.webp?VersionId=MlQAPjCsdCjqE5Ho6LAlRx5GnBH6OPOn)
By default, the *Explorer* panel shows only the latest revisions of Items. Hover over the image to see an example of the command disabled.
To declutter and return to only presenting the latest revisions, click on the option again to toggle it ON.
### Interpreted Views
The panel also offers two special, interpreted views that apply to Components and Projects. The view will automatically switch to this style when a Component or Project is selected unless the panel display option has been changed to the **Classic View** mode.
The Classic or interpreted view ( **Component View** / **Project View** ) options are available from the view menu when one of the special item types has been selected.
![](../../../../reference-pics/Pnl_Explorer_InterpretedView_AD22_4.webp?VersionId=WrH5UfmGPHAjb7hX5ivLIZ5VlZR3h90R)
Classic View – select to show just Items and their Revisions.
Components View – select to show revisions and interpreted component data. See Component View for more information.
Project View – select to show a structured graphic version of the project that includes access to Project Release data and project Parameters. See Project View for more information.
## Item Revision Comparison
Using the power of Altium Designer's native file format comparison technology, the Workspace supports the visual comparison of two revisions – of the same, or different Items – for a range of supported content types, directly from within the *Explorer* panel. Revisions of Items of the following content types can be compared:
Component Item
Symbol Item
Footprint Item
Managed Schematic Sheet Item
Schematic Template Item
PCB Fabrication Data Item
PCB Assembly Data Item
PCB Project Design Item
Within the *Explorer* panel, browse to the relevant folder, select the two Item-Revisions that you wish to compare, then right-click and choose **Operations » Compare** from the context menu.
**Comparing Two Component Item Revisions**
When comparing two Component Item revisions, after clicking **Compare** a sequence of events takes place:
The referenced Footprint Item revisions are compared.
The referenced Symbol Item revisions are compared.
The parametric data for the two Component Item revisions are compared.
The results of the comparison are presented in the *Compare component revisions* dialog.
[![Example comparison of two revisions of a component.](../../../../reference-pics/EP_CompareRevisions-Component_AD21_7.webp?VersionId=qWKxrh32QydHv3vPiT42ezdTZsnsy2cd)](../../../../reference-pics/EP_CompareRevisions-Component_AD21_7.webp?VersionId=qWKxrh32QydHv3vPiT42ezdTZsnsy2cd)
Example comparison of two revisions of a component.
The dialog is divided into three distinct sections, showing the results of comparison for the parametric data, footprints, and symbols. If values for parameters are not identical, they will be highlighted with a reddish background. For footprints and symbols, the text will either state they are Identical or Not identical .
Disable the
Show unchanged
option to leave only those elements that are not identical.
For symbols and footprints, you can run a comparison on the corresponding referenced Item Revisions – directly from the Compare component revisions dialog – by clicking the associated Compare control. For footprints, clicking Compare will open the Compare components dialog to run a comparison of the two referenced footprints. For symbols, clicking Compare will perform a graphical comparison; any differences that are detected will be listed in the Differences panel . The schematic library documents for the two revisions are opened within the workspace by displaying them side by side in the design editor window. Clicking on a top-level folder for a detected difference will highlight that difference on both documents simultaneously.
If you have the Part Choice Revision Control feature enabled for your Workspace, parametric data comparison results in the Compare component revisions dialog will also include the results of the comparison of part choice lists for the selected component revisions. Comparison is performed based on the <Manufacturer Name> + <Manufacturer Part Number> combination and the sorting of Part Choices in the Compare component revisions dialog is in descending order by Key: <Rank>_<Manufacturer Name>_<Manufacturer Part Number> .
**Comparing Two Symbol Item Revisions**
When comparing two revisions of Symbol Items, after clicking **Compare** a graphical comparison is made and any differences that are detected will be listed in the [Differences panel](/documentation/altium-designer/sch-pcb/keeping-synchronized#differences_panel) . The SchLib documents for the two revisions are opened within the design space – by displaying them side by side in the design editor window, you can peruse the differences graphically. Clicking on a top-level folder for a detected difference will highlight that difference on both documents simultaneously.
This is the same functionality as if running the
Project » Show Physical Differences
command on the two source documents.
[![Example comparison of two revisions of a symbol.](../../../../reference-pics/EP_CompareRevisions-Symbol_24_7.webp?VersionId=vmXA3VZ1j8zPxYY_QNGiwn8M5Gv.80Hc)](../../../../reference-pics/EP_CompareRevisions-Symbol_24_7.webp?VersionId=vmXA3VZ1j8zPxYY_QNGiwn8M5Gv.80Hc)
Example comparison of two revisions of a symbol.
**Comparing Two Footprint Item Revisions**
When comparing two revisions of Footprint Items, after clicking **Compare** a graphical comparison is made and the differences detected are listed in the *Compare Components* dialog.
This is similar comparison functionality to that when running the
Tools » Update From PCB Libraries
command in the PCB Editor, which detects the differences between a placed instance of a footprint and its source in the relevant PCB Library.
Note that the PcbLib documents for the two revisions are not opened for perusal in the design space.
[![Example comparison of two revisions of a footprint. The source libraries are not opened in the design space – previews of the footprints are included here to show the differences that actually exist.](../../../../reference-pics/EP_CompareRevisions-Footprint_24_7.webp?VersionId=yN7T2FlQH9DKg0i.KsLrPQUTJnn9vIaQ)](../../../../reference-pics/EP_CompareRevisions-Footprint_24_7.webp?VersionId=yN7T2FlQH9DKg0i.KsLrPQUTJnn9vIaQ)
Example comparison of two revisions of a footprint. The source libraries are not opened in the design space – previews of the footprints are included here to show the differences that actually exist.
The footprint is divided up into square cells and each cell has been analyzed for the differences. Cells where differences exist are shown in full color, with the differences highlighted. The layer tabs show how many primitive objects have differences for each layer that was compared, and clicking on a tab allows you to browse the differences more thoroughly.
Use the Highlight Cell Density slider bar to increase (to the right) or decrease (to the left) the size of the cells in the display area.
**Comparing Two Managed Schematic Sheet Item Revisions**
When comparing two revisions of Managed Schematic Sheet Items, after clicking **Compare** a graphical comparison is made and the differences detected are listed in the *Differences* panel. The SchDoc documents for the two revisions are opened within the design space – by displaying them side by side in the design editor window, you can peruse the differences graphically. Clicking on a top-level folder for a detected difference will highlight that difference on both documents simultaneously.
This is the same functionality as if running the
Project » Show Physical Differences
command on the two source documents.
[![Example comparison of two revisions of a Managed Schematic Sheet Item.](../../../../reference-pics/EP_CompareRevisions-SchematicSheet_24_7.webp?VersionId=qC4KugNdQw9SiVYJuJXX5mBLcMq.D_3e)](../../../../reference-pics/EP_CompareRevisions-SchematicSheet_24_7.webp?VersionId=qC4KugNdQw9SiVYJuJXX5mBLcMq.D_3e)
Example comparison of two revisions of a Managed Schematic Sheet Item.
**Comparing Two Schematic Template Item Revisions**
When comparing two revisions of Schematic Template Items, after clicking **Compare** a graphical comparison is made and the differences detected are listed in the *Differences* panel. The SchDot documents for the two revisions are opened within the design space – by displaying them side by side in the design editor window, you can peruse the differences graphically. Clicking on a top-level folder for a detected difference will highlight that difference on both documents simultaneously.
This is the same functionality as if running the
Project » Show Physical Differences
command on the two source documents.
[![Example comparison of revisions of two different Schematic Template Items.](../../../../reference-pics/EP_CompareRevisions-SchematicTemplate_AD21_7.webp?VersionId=W37sUDmpRYj0T0bHMOia4_Ff2VkLulxw)](../../../../reference-pics/EP_CompareRevisions-SchematicTemplate_AD21_7.webp?VersionId=W37sUDmpRYj0T0bHMOia4_Ff2VkLulxw)
Example comparison of revisions of two different Schematic Template Items.
**Comparing Released Board Content**
When comparing two revisions of a PCB Fabrication Data Item, PCB Assembly Data Item, or PCB Project Design Item, the results of the comparison will be presented in the *Compare Project Revisions* dialog. This will simply be a comparison of the generated file structure, and a check of the files within that structure. Color-coded options are used to show files that have changed, or not changed, and those that have been added, or removed. Enable/disable to toggle the display of these entries.
Ensure you are viewing the folder for the required project in its Classic View (click the
button at the top right of the
Explorer
panel, and choose the
Classic View
command from the context menu).
[![Example comparison of two revisions of a PCB Assembly Data Item.](../../../../reference-pics/EP_CompareRevisions-Project_AD21_7.webp?VersionId=4lgjepSu0fbHgHZHM7F_OYg1.zfuUrAd)](../../../../reference-pics/EP_CompareRevisions-Project_AD21_7.webp?VersionId=4lgjepSu0fbHgHZHM7F_OYg1.zfuUrAd)
Example comparison of two revisions of a PCB Assembly Data Item.
## Export of Grid Data
The *Explorer* panel supports the export of data from grid views, to a csv- or xls-formatted file. Examples of where this functionality is available include:
Component Items grid (both Classic and Component views).
Items grid.
Linked models grid on the Preview aspect view tab (for a selected Component Item).
Search results grid.
Item grid on the Where-used aspect view tab.
Item grid on the Children aspect view tab.
Right-click within a grid and choose the **Operations » Export Grid** command from the context menu. The *Select columns for data export* dialog will appear. Enable/disable the desired data you want to export by using the checkboxes in the column list or by clicking the **Select All** / **Deselect All** buttons. The dialog contains all possible columns for the grid, with those that are currently displayed in the panel enabled for export by default. After clicking **OK** , the standard Windows *Save As* dialog will appear. Use the dialog to define where, and with what name, the exported file is to be saved. Use the **Save as type** field to choose the format of the file – either Comma-Separated Values Files ( `*.csv` ) or Excel Files ( `*.xls` ).
Progress of the export is displayed in the *Export Data* dialog. Once successfully exported, use the **Explore** button to quickly explore the export folder. Alternatively, use the **Open** button to open the exported file directly.
When exporting the data with selected components (in Classic View or Components View) and the **Show only latest** option is enabled ( [learn more](/documentation/altium-designer/connected-workspace/items/browsing#showing_only_the_latest_item_revisions) ), only the latest revisions of those components will be exported and not all revisions, as was the case previously.
[![An example of exporting data – the linked models for a selected Component Item revision – to an Excel-formatted file.](../../../../reference-pics/EP_ExportDataEx_24_7.webp?VersionId=7e1wqklI4ad7F8xsiRRHvSVtKXZmte_l)](../../../../reference-pics/EP_ExportDataEx_24_7.webp?VersionId=7e1wqklI4ad7F8xsiRRHvSVtKXZmte_l)
An example of exporting data – the linked models for a selected Component Item revision – to an Excel-formatted file.
## Project View
The panel's interpreted **Project View** displays the selected project in a process-orientated view that provides direct access to the relevant project data and its releases.
[![](../../../../reference-pics/KamePDB_Explorer_Panel_21.webp?VersionId=uwWA0z.rdA.TAzUF5EUqwmFe2_GhaBZU)](../../../../reference-pics/KamePDB_Explorer_Panel_21.webp?VersionId=uwWA0z.rdA.TAzUF5EUqwmFe2_GhaBZU)
The **Project View** will show a preview of the project, core descriptions, parameters, and releases.
The **Releases** region will display a compilation of the [Project Release(s)](/documentation/altium-designer/preparing-for-manufacture/design-release) associated with the selected project, which includes a summary of each release and its constituent packages. Click the ![](../../../../reference-pics/dots_21_0.webp?VersionId=Q6GEs3r7EBkV5j908ovQrrMuMvp7hqu.) button in this region to open the [Batch state change dialog](/documentation/altium-designer/connected-workspace/items/managing-revision-lifecycle#batch_lifecycle_state_changes) , which you may use to change the lifecycle state of multiple items related to the same release at once in a single batch process.
Controls at the top-right of the project view include:
Open – use to open the target project in Altium Designer.
Open in Web – use to open the project in the Workspace's browser-based interface.
Share – use to open the Share dialog , which supports the ability to share your design projects with others, anywhere around the world, directly from within the software.
– click the button to access the following commands:
 
 
M
a
k
e
 
a
 
c
o
p
y
 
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
 
C
r
e
a
t
e
 
P
r
o
j
e
c
t
 
C
o
p
y
 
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
p
y
 
a
 
p
r
o
j
e
c
t
,
 
w
h
i
c
h
 
i
s
 
t
h
e
n
 
s
t
o
r
e
d
 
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
 
o
r
i
g
i
n
a
l
 
p
r
o
j
e
c
t
 
n
a
m
e
 
w
i
l
l
 
b
e
 
u
s
e
d
 
w
i
t
h
 
t
h
e
 
s
u
f
f
i
x
 
'
 
-
 
C
o
p
y
'
 
.
 
 
H
i
s
t
o
r
y
 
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
 
H
i
s
t
o
r
y
 
v
i
e
w
 
f
o
r
 
a
 
p
r
o
j
e
c
t
 
i
s
 
g
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
d
e
t
a
i
l
e
d
 
C
A
D
-
c
e
n
t
r
i
c
 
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
 
p
a
g
e
 
f
o
r
 
t
h
a
t
 
p
r
o
j
e
c
t
.
 
 
D
e
l
e
t
e
 
–
 
u
s
e
 
t
h
i
s
 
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
 
p
r
o
j
e
c
t
,
 
i
t
s
 
f
o
l
d
e
r
,
 
a
n
d
 
a
l
l
 
p
r
o
j
e
c
t
 
c
o
n
t
e
n
t
.
 
B
e
f
o
r
e
 
t
h
e
 
d
e
l
e
t
i
o
n
 
i
s
 
c
o
m
p
l
e
t
e
,
 
y
o
u
'
l
l
 
b
e
 
a
s
k
e
d
 
t
o
 
c
o
n
f
i
r
m
.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.