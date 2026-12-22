# Working with Snippets

_Source: https://www.altium.com/documentation/altium-designer/schematic/design-reuse/snippets_

The *Design Reuse* panel that is used to manage snippets and described on this page is in Open Beta and available when the `UI.ModernDesignReusePanel` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, the previous iteration of the panel described on the [Working with Reuse Blocks & Snippets](/documentation/altium-designer/schematic/design-reuse/reuse-blocks-snippets) page is used.
The *snippets* feature allows you to save any selection of circuitry on a single schematic sheet or circuitry in a PCB design, including the components and the routing, and then reuse it in any design. The *Design Reuse* panel allows you to quickly access all of the controls needed to work with and manage your collection of snippets.
![](../../../../reference-pics/Pnl_DesignReuse_Snippets_AD26_1.webp?s41950d1763029442437)
## Creating a Snippet
A new schematic or PCB snippet can be created from an existing circuitry on a schematic sheet or a PCB document:
1. Select the required circuitry on the schematic or PCB editor.
2. Select the **Tools » Convert » Create Snippet from selected objects** command from the main menus (in the PCB editor, you can also right-click the selection and choose the **Snippets » Create Snippet from selected objects** from the context menu).
3. The *New Schematic Snippet* or *New PCB Snippet* dialog will appear, in which you can define the **Name** , **Description** , saving destination ( **Save to** – the connected Workspace or a local folder), and the folder into which the new snippet will be saved ( **Path** ). [![](../../../../reference-pics/Dlg_NewSchematicSnippet_NewPCBSnippet.webp?s4780d1763029300285)](../../../../reference-pics/Dlg_NewSchematicSnippet_NewPCBSnippet.webp?s4780d1763029300285) Click the ![](../../../../reference-pics/Dlg_NewSnippet_Btn_Path.webp?s120d1745393543313) button at the right of the **Path** field in the dialog to access the *Choose Folder* dialog (when saving a snippet to the Workspace) or *Choose Snippet Folder* dialog (when saving a snippet to a local folder) that allows you to select an existing folder into which the snippet will be saved or create a new folder on-the-fly. In the *Choose Snippet Folder* dialog, click the ![](../../../../reference-pics/Dlg_ChooseSnippetFolder_Btn_New_Folder.webp?s434d1745576103050) button and use the *Folder Properties* dialog that opens to add a new subfolder to the overall local snippet folder structure ( ![](../../../../reference-pics/Dlg_FolderProperties_Access.webp?s8884d1745576505065) ). In the dialog, you can specify a name for the new folder and determine under which parent folder it is to be created. For information about organizing local snippets into folders, see the Organizing Local Snippets section below.
4. Click ![](../../../../reference-pics/Dlg_NewSnippet_Btn_Create.webp?s336d1745510824166) in the dialog to save the snippet.
When saving a snippet to the connected Workspace, it is recommended to use components from that Workspace in the snippet. That way, you get the full benefit of the content system the Workspace provides.
## Searching for and Placing a Snippet
Workspace and local snippets are available for placement from the *Design Reuse* panel.
When the panel is set to display Workspace resources ( ![](../../../../reference-pics/Pnl_DesignReuse_Icn_Workspace.webp?s266d1745491193795) ) , it can be used to access snippets stored in your connected Workspace.
When the panel is set to display local resources ( ![](../../../../reference-pics/Pnl_DesignReuse_Icn_Local.webp?s156d1745485717001) ) , it provides access to snippets stored in folder on your hard drive (the folders are configured as described above ).
You can browse Workspace/local folders to find the required snippet. Alternatively, use the **Search** field at the top of the panel to search for a snippet by its name or description.
Only the latest revision of each Workspace snippet is presented in the *Design Reuse* panel.
If the latest revision of a Workspace snippet is in a lifecycle state that has its **Visible in Vault panels** option disabled ( [learn more](/documentation/altium-designer/connected-workspace/defining-lifecycle-definitions#controlling_item_revision_visibility_and_applicability) ), that snippet, by default, will not be displayed in the panel. To display the snippets that are currently not visible, click the ![](../../../../reference-pics/Pnl_DesignReuse_Btn_Settings.webp?s224d1745494176211) button at the top right of the panel, then enable the **Show Hidden Revisions** option on the associated menu.
Click the **Details** control at the bottom of the panel to expand the **Details** pane that displays details for the selected reuse block, including:
Snippet name.
The lifecycle state icon and revision (for a Workspace snippet only; click the link to open the [detailed History view](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) of the Reuse Block Item with the latest revision selected).
Snippet description.
Snippet general information.
Preview images of the snippet.
![](../../../../reference-pics/Pnl_DesignReuse_Snippet_Details_AD26_1.webp?s42060d1763029922717)
Using [controlled access to Workspace content](/documentation/altium-designer/connected-workspace/controlling-content-access) , in conjunction with suitable lifecycle schema, authorized personnel (librarians, senior design management) can ratify, and make available, only those Workspace snippets that are to be used in designs. This allows the designer to design away, reassured that they are using only those snippets authorized to be used.
Before placing a snippet, ensure you have the correct target document open as the active document. The place command will only be functional if the snippet can correctly be placed on that document, i.e., the snippet type and document type must be the same.
To place a snippet, hover the cursor over its entry in the *Design Reuse* panel, click the ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button (or right-click the entry), and select the **Place** (for a schematic or PCB snippet) or **Place as Sheet Symbol** (for a schematic snippet only) command from the menu. When the latter is selected, the snippet will be placed on the active schematic sheet as a sheet symbol. The placed sheet symbol will include sheet entries corresponding to ports in the snippet. The content of the snippet will be placed on an automatically created child schematic sheet referenced by the sheet symbol.
### Organizing Local Snippets
Local snippets can be organized into snippet folders, so that related snippets can be grouped together, making it easier for you to find them. Snippets folders are existing Windows folders that cannot be created from within the *Design Reuse* panel. Instead, they are 'opened' or 'closed' when browsing the local snippets they contain. These folders can only be created directly on your hard drive or network outside of Altium Designer.
When the *Design Reuse* panel is set to display local resources (click the left-most icon in the address bar at the top of the panel and select the **Local** entry – the icon will be shown as ![](../../../../reference-pics/Pnl_DesignReuse_Icn_Local.webp?s156d1745485717001) ) , snippets folders can be opened and closed from the *Available Snippets Folders* dialog accessed by clicking the ![](../../../../reference-pics/Pnl_DesignReuse_Btn_Settings.webp?s224d1745485752341) button at the top right of the panel and selecting the **Snippet Folders** command from the menu.
[![](../../../../reference-pics/AvailableSnippetsFolders_ADD.webp?s10502d1759357541123)](../../../../reference-pics/AvailableSnippetsFolders_ADD.webp?s10502d1759357541123)
Click ![](../../../../reference-pics/Dlg_AvailableSnippetsFolders_Btn_OpenFolder.webp?s408d1745396571438) to browse to the required folder on your hard drive or network. The selected folder will be added to the list in the dialog and subsequently appear in the *Design Reuse* panel.
To remove a snippets folder from the list (essentially closing it from a browsing perspective), select the folder in the list in the *Available Snippets Folders* dialog, then click ![](../../../../reference-pics/Dlg_AvailableSnippetsFolders_Btn_RemoveFolder.webp?s432d1745396601366) .
## Editing a Snippet
To edit a Workspace snippet, hover the cursor over its entry in the *Design Reuse* panel, click the ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button (or right-click the entry), and select the **Edit** command from the menu. A temporary editor will open, with the document snippet contained in the latest revision of the Snippet Item opened for editing. Make changes as required, then save the snippet into the next revision of the Item ( **File » Save to Server** ).
To edit the content of a local snippet, open the `<SCHSnippetName>.SchDoc` or `<PCBSnippetName>.PcbDoc` document from the Windows folder where the snippet is stored (using the **File » Open** command from Altium Designer's main menus or through the *Windows Explorer* ), make changes as required, and then save the document ( **File » Save** ).
The properties of a local snippet (its name, description, and path) can be edited using the *Snippet Properties* dialog. To access this dialog, hover the cursor over its entry in the *Design Reuse* panel and click the ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button (or right-click the entry) and select the **Edit** command from the context menu. Use the dialog to make the required changes.
![](../../../../reference-pics/Pnl_DesignReuse_EditLocalSnippet_Dlg_SnippetProperties_AD26_1.webp?s10022d1763030360792)
## Other Snippet Actions
The ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button menu (and the right-click menu) of a snippet entry in the *Design Reuse* panel also provides access to the following commands:
**Move** (for a Workspace snippet only) – use to change the location of the Snippet Item in the Workspace folder structure. Launching a command will give access to the *Move Item* dialog in which to select the target folder under which the Item should be placed into.
**Share** (for a Workspace snippet only) – use to define the sharing permissions for the snippet. After selecting the command, the *Share For Item* dialog will open in which you can configure sharing as required. Learn more about [Item-level sharing](/documentation/altium-designer/connected-workspace/controlling-content-access#item_level_sharing) .
**Operations** (for a Workspace snippet only) – use to access a drop-down menu of additional functions for snippets as described below.
 
 
*
*
M
a
k
e
 
a
 
C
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
 
s
n
i
p
p
e
t
.
 
A
 
t
e
m
p
o
r
a
r
y
 
e
d
i
t
o
r
 
o
f
 
t
h
e
 
s
n
i
p
p
e
t
 
w
i
l
l
 
o
p
e
n
,
 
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
 
c
o
n
t
e
n
t
 
a
s
 
i
n
 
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
 
s
n
i
p
p
e
t
.
 
M
a
k
e
 
r
e
q
u
i
r
e
d
 
c
h
a
n
g
e
s
 
a
n
d
 
s
a
v
e
 
t
h
e
 
s
n
i
p
p
e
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
.
 
 
*
*
C
h
a
n
g
e
 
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
n
i
p
p
e
t
'
s
 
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
 
A
f
t
e
r
 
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
 
s
n
i
p
p
e
t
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
 
d
a
t
a
 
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
 
s
n
i
p
p
e
t
.
 
T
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
 
d
a
t
a
 
w
i
l
l
 
b
e
 
d
o
w
n
l
o
a
d
e
d
 
i
n
t
o
 
a
 
s
u
b
-
f
o
l
d
e
r
 
u
n
d
e
r
 
t
h
e
 
c
h
o
s
e
n
 
d
i
r
e
c
t
o
r
y
,
 
n
a
m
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
 
I
D
.
 
T
h
e
 
f
i
l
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
 
i
n
 
t
h
e
 
*
*
R
e
l
e
a
s
e
d
*
*
 
f
o
l
d
e
r
(
s
)
 
t
h
e
r
e
i
n
.
**Delete** – use to delete the snippet.
 
 
F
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
 
s
n
i
p
p
e
t
,
 
t
h
e
 
*
D
e
l
e
t
e
 
I
t
e
m
s
*
 
d
i
a
l
o
g
 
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
,
 
i
n
 
w
h
i
c
h
 
t
o
 
c
o
n
f
i
r
m
 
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
.
 
T
h
e
 
a
c
t
i
o
n
 
i
s
 
a
c
t
u
a
l
l
y
 
a
 
'
s
o
f
t
 
d
e
l
e
t
e
'
,
 
w
h
e
r
e
b
y
 
t
h
e
 
s
n
i
p
p
e
t
 
w
i
l
l
 
b
e
 
m
o
v
e
d
 
i
n
t
o
 
t
h
e
 
*
*
T
r
a
s
h
*
*
 
a
r
e
a
 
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
.
 
L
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
s
o
f
t
 
d
e
l
e
t
i
o
n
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
o
r
g
a
n
i
z
i
n
g
#
s
o
f
t
_
d
e
l
e
t
i
o
n
)
 
.
 
 
F
o
r
 
a
 
l
o
c
a
l
 
s
n
i
p
p
e
t
,
 
t
h
e
 
*
C
o
n
f
i
r
m
*
 
d
i
a
l
o
g
 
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
 
t
o
 
c
o
n
f
i
r
m
 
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
.
 
T
h
e
 
a
c
t
i
o
n
 
w
i
l
l
 
r
e
m
o
v
e
 
t
h
e
 
s
n
i
p
p
e
t
 
f
i
l
e
s
 
f
r
o
m
 
t
h
e
 
h
a
r
d
 
d
r
i
v
e
.
**History** (for a Workspace snippet only) – use to access a [detailed view](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) for the snippet, opened as a new tabbed view within Altium Designer.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.