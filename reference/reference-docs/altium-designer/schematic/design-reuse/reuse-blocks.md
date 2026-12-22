# Working with Reuse Blocks

_Source: https://www.altium.com/documentation/altium-designer/schematic/design-reuse/reuse-blocks_

The *Design Reuse* panel that is used to manage reuse blocks and described on this page is in Open Beta and available when the `UI.ModernDesignReusePanel` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When this option is disabled, the previous iteration of the panel described on the [Working with Reuse Blocks & Snippets](/documentation/altium-designer/schematic/design-reuse/reuse-blocks-snippets) page is used.
If your designs often include common 'sections' of schematic and PCB circuitry, Altium Designer provides simple and easy ways to save and reuse these sections, eliminating the need to create them from scratch each time.
When connected to a [Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , you can create a *reuse block* that can contain both schematic circuitry and its physical representation for the PCB. When such a reuse block is placed on a schematic sheet, its physical representation will be placed automatically in the PCB document during the ECO process.
The *Design Reuse* panel allows you to quickly access all of the controls needed to work with and manage your reuse blocks.
![](../../../../reference-pics/Pnl_DesignReuseModern_AD26.webp?s102834d1788520853878)
The panel also provides means to access your [managed schematic sheets](/documentation/altium-designer/schematic/design-reuse/workspace-managed-schematic-sheets) and [snippets](/documentation/altium-designer/schematic/design-reuse/snippets) .
Among other standard methods of accessing a panel (the ![](../../../../reference-pics/Btn_Panels_AD24.webp) button menu and the **View » Panels** sub-menu of the main menus), the *Design Reuse* panel can be accessed by selecting the **Place » Reuse Block** command from the main menus when in the Schematic or PCB editor.
To work with reuse blocks through the *Design Reuse* panel, make sure that the panel is configured to browse Workspace resources. To do this, click the left-most icon in the address bar at the top of the panel and select the entry of your connected Workspace. The icon will be shown as ![](../../../../reference-pics/Pnl_DesignReuse_Icn_Workspace.webp?s266d1745491193795) .
![](../../../../reference-pics/Pnl_DesignReuse_Source_Workspace_AD26_1.webp?s9256d1763032313004)
## Creating a Reuse Block
A new reuse block can be created as described below.
1. Click the ![](../../../../reference-pics/Pnl_DesignReuse_Btn_CreateNew.webp?s132d1744898945452) button at the top-right of the *Design Reuse* panel. Alternatively, select the **File » New » Reuse Block** command from the main menus.
2. A temporary editable PCB project-like structure of the reuse block will open in the *Projects* panel (under an entry for the connected Workspace), and the temporary Schematic editor will open, ready for defining the schematic document of the reuse block. Use the standard placement commands and techniques to define the schematic document of the reuse block. If you would like to create a schematic-only or PCB-only reuse block, you can remove the PCB or schematic document from the structure of the snippet by right-clicking the PCB or schematic document, respectively, in the *Projects* panel and selecting the **Remove from Project** command.
3. Use the **Design » Update PCB Document** command and the ECO process to transfer the captured schematic to the PCB document of the reuse block, then apply the changes needed to that document (defining component locations, routing, etc.). Multiple PCB documents can be added to the reuse block being defined. To do this, use the **Add New to Project » PCB** command from the right-click menu of the reuse block's entry in the *Projects* panel. [![](../../../../reference-pics/Pnl_Projects_ReuseBlock_AddPCB.webp?s12472d1745492498657)](../../../../reference-pics/Pnl_Projects_ReuseBlock_AddPCB.webp?s12472d1745492498657) Use the **Rename** command from the right-click menu of the added PCB document's entry in the *Projects* panel to define a meaningful name for it. Use a **Design » Update** command from the schematic editor main menu to update the required PCB document.
4. When both schematic and PCB documents of the reuse block are defined, save the reuse block to the Workspace using the **Save to Server** command from the right-click menu of the reuse block's entry in the *Projects* panel or the **Save to Server** control at the right of the entry. Because reuse blocks are stored in the connected Workspace, it is recommended to use components from that Workspace in the reuse block. That way, you get the full benefit of the content system the Workspace provides. Both schematic and PCB documents of the reuse block must contain at least one component in order to be saved to the Workspace. If the reuse block's schematic and PCB documents are not synchronized (differences between the schematic and PCB documents are detected), a warning dialog will be shown when you attempt to save the reuse block to the Workspace. You can cancel saving to return to the reuse block and address the differences or proceed with saving.
5. The *Create New Reuse Block* dialog will appear, in which you can define **Name** , **Description** , and the Workspace **Folder** into which the new reuse block will be saved. ![](../../../../reference-pics/Dlg_CreateNewReuseBlock_AD26_1.webp?s2908d1760107996521)
6. After clicking **OK** in the *Create New Reuse Block* dialog, the reuse block will be saved to the Workspace, and its temporary structure will be closed.
## Searching for and Placing a Reuse Block
Reuse blocks stored in your connected Workspace can be browsed and used from the *Design Reuse* panel when it is set to display Workspace resources ( ![](../../../../reference-pics/Pnl_DesignReuse_Icn_Workspace.webp?s266d1745491193795) ). In this mode, the panel presents the folder structure of your Workspace so you can browse folders where your reuse blocks are stored. Each folder and reuse block are presented in the list at the top of the panel by its name and description.
To find the required reuse block, you can navigate through the folders or use the **Search** field at the top of the *Design Reuse* panel to search for a reuse block by its name or description ( ![](../../../../reference-pics/Pnl_DesignReuse_Search_AD26_1.webp?s5154d1763034302479) ).
Only the latest revision of each reuse block is presented in the *Design Reuse* panel.
If the latest revision of a reuse block is in a lifecycle state that has its **Visible in Vault panels** option disabled ( [learn more](/documentation/altium-designer/connected-workspace/defining-lifecycle-definitions#controlling_item_revision_visibility_and_applicability) ), that reuse block, by default, will not be displayed in the panel. To display the reuse blocks that are currently not visible, click the ![](../../../../reference-pics/Pnl_DesignReuse_Btn_Settings.webp?s224d1745494176211) button at the top right of the panel, then enable the **Show Hidden Revisions** option on the associated menu.
Click the **Details** control at the bottom of the panel to expand the **Details** pane that displays details for the selected reuse block, including:
Reuse block name.
The lifecycle state icon and revision (click the link to open the [detailed History view](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) of the Reuse Block Item with the latest revision selected).
Reuse block description.
Reuse block general information and its parameters.
Preview images of the reuse block's schematic and PCB documents.
List of projects ( ![](../../../../reference-pics/Pnl_DesignReuse_WhereUsed_Icn_Project.webp?s356d1745504669540) ) and project releases ( ![](../../../../reference-pics/Pnl_DesignReuse_WhereUsed_Icn_ProjectRelease.webp?s278d1745504703276) ) where the reuse block is used (the **Where Used** region).
![](../../../../reference-pics/Pnl_DesignReuse_Details_AD26.webp?s102964d1788520951645)
Using [controlled access to Workspace content](/documentation/altium-designer/connected-workspace/controlling-content-access) , in conjunction with suitable lifecycle schema, authorized personnel (librarians, senior design management) can ratify, and make available, only those reuse blocks that are to be used in designs. This allows the designer to design away, reassured that they are using only those reuse blocks authorized to be used.
To place a reuse block in a design, hover the cursor over its entry in the *Design Reuse* panel, click the ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button (or right-click the entry), and select one of the following commands from the menu:
**Place** – select to place the reuse block directly on the active schematic or PCB document. Depending on the type of document that is active when running the command, the schematic or PCB document of the reuse block will be placed. [![](../../../../reference-pics/Pnl_DesignReuse_Modern_SCH_Place_AD26_1.webp?s36492d1763033570680)](../../../../reference-pics/Pnl_DesignReuse_Modern_SCH_Place_AD26_1.webp?s36492d1763033570680) [![](../../../../reference-pics/Pnl_DesignReuse_Modern_PCB_Place_AD26_1.webp?s48746d1763034159367)](../../../../reference-pics/Pnl_DesignReuse_Modern_PCB_Place_AD26_1.webp?s48746d1763034159367)
**Place as Sheet Symbol** – when a schematic document is active, select to place the reuse block as a sheet symbol on the schematic sheet. The placed sheet symbol will include sheet entries corresponding to ports in the reuse block. The content of the reuse block will be placed on an automatically created child schematic sheet referenced by the sheet symbol. The sheet symbol of a placed reuse block will have a distinctive icon. [![](../../../../reference-pics/Pnl_DesignReuse_Modern_SCH_PlaceSheetSymbol_AD26_1.webp?s51292d1763033669655)](../../../../reference-pics/Pnl_DesignReuse_Modern_SCH_PlaceSheetSymbol_AD26_1.webp?s51292d1763033669655)
If the reuse block includes more than one PCB documents, select the required PCB document by clicking its tab below the PCB document preview image in the **Preview** region of the **Details** pane before placing the reuse block ( ![](../../../../reference-pics/Pnl_DesignReuse_SelectPCB_AD26_1.webp?s72618d1763033927815) ). When the reuse block is placed in the schematic, the selected PCB document will be associated with the reuse block and placed in the PCB when it is updated through the ECO process.
After placing the schematic document of a reuse block, its PCB document can be placed in the PCB document through the ECO process. From the Schematic editor, use the **Design » Update PCB Document** command from the main menus, then validate and execute changes using the *Engineering Change Order* dialog.
## Editing a Reuse Block
To edit a reuse block, hover the cursor over its entry in the *Design Reuse* panel and click the ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button (or right-click the entry) and select the **Edit** command from the menu.
![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Edit_AD26_1.webp?s8454d1763032622338)
The temporary project structure of the reuse block that contains the latest revision of the Reuse Block Item will open for editing. Make changes as required, then save the reuse block into the next revision of the reuse block ( **File » Save to Server** ).
## Other Reuse Block Actions
The ![](../../../../reference-pics/Pnl_DesignReuse_ReuseBlock_Btn_Actions.webp?s102d1744904153954) button menu (and the right-click menu) of a reuse block entry in the *Design Reuse* panel also provides access to the following commands:
**Rename** – use to change the name of the reuse block. After selecting the command, enter the desired new name in the *Rename Reuse Block* dialog that appears, then click **OK** .
**Move** – use to change the location of the Reuse Block Item in the Workspace folder structure. Launching a command will give access to the *Move Item* dialog in which to select the target folder under which the Item should be placed into.
**Share** – use to define the sharing permissions for the reuse block. After selecting the command, the *Share For Item* dialog will open in which you can configure sharing as required. Learn more about [Item-level sharing](/documentation/altium-designer/connected-workspace/controlling-content-access#item_level_sharing) .
**Operations** – use to access a drop-down menu of additional functions for reuse blocks as described below.
 
 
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
 
r
e
u
s
e
 
b
l
o
c
k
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
 
p
r
o
j
e
c
t
 
s
t
r
u
c
t
u
r
e
 
o
f
 
t
h
e
 
r
e
u
s
e
 
b
l
o
c
k
 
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
 
r
e
u
s
e
 
b
l
o
c
k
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
 
r
e
u
s
e
 
b
l
o
c
k
 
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
 
r
e
u
s
e
 
b
l
o
c
k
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
 
r
e
u
s
e
 
b
l
o
c
k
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
 
r
e
u
s
e
 
b
l
o
c
k
 
(
i
t
s
 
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
/
o
r
 
P
C
B
 
d
o
c
u
m
e
n
t
s
)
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
 
R
e
u
s
e
 
B
l
o
c
k
 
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
s
 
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
**Delete** – use to delete the reuse block from your connected Workspace. After selecting the command, the *Delete Items* dialog will appear, in which to confirm the deletion. You can also opt to delete the reuse block's related content (i.e., schematic and PCB snippets). The action is actually a 'soft delete', whereby the reuse block will be moved into the **Trash** area of the Workspace. Learn more about [soft deletion](/documentation/altium-designer/connected-workspace/organizing#soft_deletion) .
**History** – use to access a [detailed view](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) for the reuse block, opened as a new tabbed view within Altium Designer.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.