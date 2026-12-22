# PCB CoDesign

_Source: https://www.altium.com/documentation/altium-designer/pcb/codesign_

As the saying goes, many hands make light work. One of the long-held dreams of board designers is to be able to have multiple people working on the same board at the same time. While this task might not seem overly complex to the layman – take Bob’s routing from that part of the board and bring it into my copy of the board – delivering it requires a mixture of certain key capabilities.
These include:
A system that allows multiple designers access to the same PCB design that they can work on and save their own changes without affecting the work of other designers.
A mechanism to accurately compare and identify differences between versions of the same board.
Tools that can be used to resolve differences that are detected that allow the designer to choose whose changes win.
Tools that can automatically handle a large number of differences and resolve them without creating conflicts.
To resolve these tasks, Altium Designer provides PCB CoDesign features that allow you to explore the differences between the revision of the board you checked out from the Workspace and the latest available in the Workspace revision of the same board. The PCB CoDesign functionality can detect changes in data stored in the PCB document: PCB layout, object properties, layer stack, design rules, and constraints.
If any conflicts are detected, you can choose whether to keep your local changes or accept the remote changes of the latest commit, then merge to confidently resolve the design overlap.
The PCB CoDesign features are accessed and operated through the *PCB CoDesign* panel. It requires that the PCB project is currently under version control of the connected Workspace.
The PCB CoDesign functionality is available when the `PCB.CollaborativeEditing` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
You must be connected to a Workspace in order to use this feature.
Note that only Git repository-hosted projects are supported. To leverage the PCB CoDesign features when working on an SVN repository-hosted project, it must be migrated to the Git repository first. When the project is stored in an external SVN repository and mirrored in the Altium 365 Workspace using the [Simple Sync](/documentation/altium-designer/simple-sync) arrangement or when the project is stored in an SVN repository managed through the Enterprise Server Workspace's [Version Control Service](/documentation/enterprise-server/local-version-control-service) , you can migrate this project to the Workspace's built-in Git repository. Learn more about [Moving from External VCS to Workspace Native VCS](/documentation/altium-designer/making-existing-project-available-in-workspace#EVCSTONVCS) and [Moving from the Workspace's SVN to the Workspace's Git](/documentation/altium-designer/making-existing-project-available-in-workspace#moving_from_workspace_svn_to_git) .
It is recommended that designers using the PCB CoDesign features have the same Altium Designer version.
[![](../../../reference-pics/PCBCoDesign_AD24_7.webp)](../../../reference-pics/PCBCoDesign_AD24_7.webp)
Use the
Leave Feedback
control at the bottom of the
PCB CoDesign
panel to send feedback directly to Altium Developers with suggestions or issues related only to the PCB CoDesign feature.
## Compare and Merge Workflow
Whenever Altium Designer detects that your PCB document is out-of-date (i.e. someone saved their work to the Workspace since you checked the document out) or in the conflict state (i.e. someone saved the document to the Workspace before you have saved your own edited and saved version of that document, see details below ), you will need to perform an update to the latest revision of the board or merge to bring their changes into your version of the board. This can be done by:
clicking the VCS status icon in the *Projects* panel and selecting the corresponding command from the menu that appears:
 
 
*
*
O
u
t
 
o
f
 
d
a
t
e
*
*
 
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
2
5
/
v
c
s
_
o
u
t
o
f
d
a
t
e
_
x
2
.
w
e
b
p
)
 
)
 
–
 
t
h
e
 
*
*
C
o
m
p
a
r
e
 
T
o
 
R
e
m
o
t
e
 
D
o
c
u
m
e
n
t
 
V
e
r
s
i
o
n
*
*
 
c
o
m
m
a
n
d
 
 
*
*
M
o
d
i
f
i
e
d
*
*
 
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
2
5
/
v
c
s
_
m
o
d
i
f
i
e
d
_
x
2
.
w
e
b
p
)
 
)
 
–
 
t
h
e
 
*
*
C
o
m
p
a
r
e
 
T
o
 
R
e
m
o
t
e
 
D
o
c
u
m
e
n
t
 
V
e
r
s
i
o
n
*
*
 
c
o
m
m
a
n
d
 
 
*
*
C
o
n
f
l
i
c
t
 
P
r
e
v
e
n
t
i
o
n
*
*
 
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
2
5
/
v
c
s
_
c
o
n
f
l
i
c
t
_
x
2
.
w
e
b
p
)
 
)
 
–
 
t
h
e
 
*
*
C
o
m
p
a
r
e
 
T
o
 
R
e
m
o
t
e
 
D
o
c
u
m
e
n
t
 
V
e
r
s
i
o
n
 
&
 
M
e
r
g
e
*
*
 
c
o
m
m
a
n
d
 
 
*
*
C
o
n
f
l
i
c
t
 
D
e
t
e
c
t
e
d
*
*
 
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
2
5
/
v
c
s
_
l
o
c
a
l
_
c
o
n
f
l
i
c
t
_
x
2
.
w
e
b
p
)
 
)
 
–
 
t
h
e
 
*
*
R
e
s
o
l
v
e
 
C
o
n
f
l
i
c
t
:
 
C
o
m
p
a
r
e
 
T
o
 
R
e
m
o
t
e
 
D
o
c
u
m
e
n
t
 
V
e
r
s
i
o
n
 
&
 
M
e
r
g
e
*
*
 
c
o
m
m
a
n
d
opening the *PCB CoDesign* panel and clicking the **Compare** , **Compare To Remote Document Version** or **Compare & Merge** button
for a PCB document in the **Modified** state ( ![](../../../reference-pics/creating-project-schematic-document__vcs_modified_x2.webp) ) , using the **Local Changes to Remote Document Version** command from the document entry's **History & Version Control » Compare To** right-click menu in the *Projects* panel or the **Projects » History & Version Control » Compare To** command of the main menu
for a PCB document in the **Conflict Detected** state ( ![](../../../reference-pics/vcs_local_conflict_x2.webp) ) , using the **Compare To Remote Version & Merge** command from the document entry's **History & Version Control » Resolve Conflict** right-click menu in the *Projects* panel
clicking the **Compare** or **Compare & Merge** button in the notification that appears at the bottom of the design space.
| ❯ ❮ 1 Javascript ID: PCBCoDesign_CompareMerge_AD24_7 |
|---|
Once the comparison is finished, the detected differences will be listed in the *PCB CoDesign* panel. The list presents differences detected between the base revision of the PCB document (the revision you checked out) and the latest revision in the Workspace (with changes performed by another user).
[![](../../../reference-pics/Pnl_PCBCoDesign_DifferencesFound_AD24_7.webp)](../../../reference-pics/Pnl_PCBCoDesign_DifferencesFound_AD24_7.webp)
When the comparison is in progress, click the **Cancel** button in the pop-up that is shown during the comparison process or use the `Esc` shortcut to cancel the comparison.
The list of differences is grouped by categories: **Rules** , **Components** , **Polygon pours** , **Copper** , etc. Expand a category to see the list of specific differences in this category, i.e. which objects in this category have been added, modified and/or removed:
![](../../../reference-pics/Pnl_CompareAndMerge_Icn_Added_AD23_8.webp) – the object has been added in the latest revision
![](../../../reference-pics/Pnl_CompareAndMerge_Icn_Modified_AD23_8.webp) – the object has been modified in the latest revision
![](../../../reference-pics/Pnl_CompareAndMerge_Icn_Removed_AD23_8.webp) – the object has been removed from the latest revision
![](../../../reference-pics/Pnl_PCBCoDesign_DifferencesCategory_AD25_2.webp?s10622d1734542969974)
For a difference of the **Modified** type, you can also hover the cursor over its entry or expand it to see details on the modification.
[![](../../../reference-pics/Pnl_PCBCoDesign_DiffModified_Details_AD25_2.webp?s9912d1734535830815)](../../../reference-pics/Pnl_PCBCoDesign_DiffModified_Details_AD25_2.webp?s9912d1734535830815)
You can traverse the list of differences using `Up Arrow` / `Down Arrow` keys. When a category of differences is selected, press `Spacebar` to expand/collapse it.
You can cross-probe from differences listed in the *PCB CoDesign* panel to the PCB editor design space.
Click a category in the list in the *PCB CoDesign* panel to highlight changes from this category in the design space.
Click a specific change in the list in the *PCB CoDesign* panel to highlight only this change in the design space.
Use `Shift+Click` and/or `Ctrl+Click` techniques to select multiple entries in the panel.
Color coding allows you to see which objects have been added, modified, removed, or not changed (unchanged objects of a pin-to-pin connection when it is selected in the *PCB CoDesign* panel).
[![](../../../reference-pics/Pnl_PCBCoDesign_ShowOnPCB_Layout_AD24_0.webp)](../../../reference-pics/Pnl_PCBCoDesign_ShowOnPCB_Layout_AD24_0.webp)
The comparison colors can be configured in the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) using color swatches of the **Not Changed / Modified Comparison Colors** and **Added / Removed Comparison Colors** entries in the **System Colors** region of the panel's **Layers & Colors** tab ( ![](../../../reference-pics/Pnl_ViewConfiguration_SystemColors_Comparison_AD24_0.webp) ).
Use settings accessed by clicking the ![](../../../reference-pics/Pnl_PCBCoDesigner_SettingsIcon_AD23_11.webp) control at the top of the panel to configure the display of changes.
![](../../../reference-pics/Pnl_PCBCoDesign_SettingsPopup_AD25_7.webp?s3284d1747404632015)
Enable the **Show on PCB** option (shortcut: `Ctrl+Shift+A` ) to highlight the differences in the PCB document design space.
When the **Show on PCB** option is enabled, you can also enable the **Zoom selected object** option to cross-probe to the affected object in the design space when clicking a difference entry in the *PCB CoDesign* panel. Use the slider to adjust the zoom factor used to close-in on the selected object.
To make it easier to understand changes in large nets (shown in the **Copper** category), copper objects in nets are split into smaller entities – pin-to-pin connections. This feature is available when the `PCB.CollaborativeEditing.Connections` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . ❯ ❮ [![](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_1_AD25_2.webp)](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_1_AD25_2.webp) [![](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_2_AD25_2.webp)](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_2_AD25_2.webp) [![](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_3_AD25_2.webp)](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_3_AD25_2.webp) [![](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_4_AD25_2.webp)](../../../reference-pics/Pnl_PCBCoDesign_Pin2Pin_4_AD25_2.webp) ~~Javascript~~ ID: **Pnl_PCBCoDesign_Pin2Pin_AD25_2**
The PCB CoDesign functionality supports the comparison of and application of changes to [unions](/documentation/altium-designer/pcb/unions) (defined groupings of primitives on the PCB). Union-related changes are shown in the **Unions** category in the *PCB CoDesign* panel's list of changes. Also, changes in other categories are grouped by unions if corresponding objects belong to any. ![](../../../reference-pics/PCBCoDesign_Unions_AD24_7.webp?s15828d1737368077223)
When the same object properties are changed from both sides and there are no conflicts in property values, these changes do not create conflicts and can be merged.
You can also toggle between the current state and the state before any changes by holding the `Shift+B` keyboard shortcut. The hint in the panel shows which state is currently active.
When the **Zoom selected object** option is enabled in the ![](../../../reference-pics/Pnl_PCBCoDesigner_SettingsIcon_AD23_11.webp) control pop-up, the design space will also zoom to show the corresponding area of changes when using the `Shift+B` shortcut.
| ❯ ❮ 1 Javascript ID: PCBCoDesign_States_24_7 |
|---|
Click the ![](../../../reference-pics/Pnl_PCBCoDesign_Btn_Merge.webp?s414d1747405098468) button at the bottom of the panel to merge all detected differences. A pop-up showing that merging is in progress will be displayed. Note that the differences will be merged into your local working copy of the PCB document, which should be saved to the Workspace to become available to other designers.
![](../../../reference-pics/Pnl_PCBCoDesign_Merge_AD25_0.webp)
When the changes are merged, the VCS status of the PCB document in the *Projects* panel will be changed to **Merged** , with the ![](../../../reference-pics/vcs_merged_x2.webp) icon. Click the icon to save the design to the Workspace or revert local changes.
![](../../../reference-pics/Pnl_Projects_Merged_AD24_5.webp)
The design can also be saved to the Workspace from the *Projects* panel using the **Save to Server** control next to the project name or from the *PCB CoDesign* panel using the **Save to Server** button.
The PCB document will remain in the **Merged** state until there is a new conflict. Saving changes locally will not change the state to **Modified** .
When comparison results are currently shown in the *PCB CoDesign* panel, and another user saves the project to the Workspace or you modify the PCB locally, a notification about the need to update the comparison appears in the *PCB CoDesign* panel, with a button to refresh the comparison data. ![](../../../reference-pics/Pnl_PCBCoDesign_Refresh_Remote_AD24_7.webp) ![](../../../reference-pics/Pnl_PCBCoDesign_Refresh_Local_AD24_7.webp)
When using the **Save to Server** button in the *PCB CoDesign* panel or the **Save to Server** command from the **Merged** icon in the *Projects* panel, note that only the merged PCB document is selected by default for saving to the Workspace in the *Save to Server* dialog that appears. Documents in the **Merged** state are always enabled for saving to the Workspace in the *Save to Server* dialog and cannot be disabled. Select other documents to be saved to the Workspace as required. [![](../../../reference-pics/PCBCoDesign_SaveToServer_Merged_AD25_0.webp)](../../../reference-pics/PCBCoDesign_SaveToServer_Merged_AD25_0.webp)
Note that from the Git version control perspective, the **Merged** status is still a conflict that will be resolved after saving the project to the Workspace (this is how Git works in case of merging conflicts).
Use the ![](../../../reference-pics/Pnl_PCBCoDesign_Btn_UndoMerge_AD25_0.webp) button that appears in the panel after performing a successful merge to revert merge results if needed.
## Conflict Resolution
Another way of working is a 3-way comparison, which you use if someone else is also working on the board. Imagine the scenario where both you and your colleague Bob check out a copy of the board from the Workspace. You both work on your own copy of the board, placing and routing components. Bob finishes the area of the board for which he is responsible and saves it back to the Workspace. At the same time, you also work on your area of the board and save the changes locally. This creates a conflict situation that can be handled with the *PCB CoDesign* panel.
To start comparison, you can click the **Conflict Prevention** ( ![](../../../reference-pics/vcs_conflict_x2.webp) ) or **Conflict Detected** ( ![](../../../reference-pics/vcs_local_conflict_x2.webp) ) VCS status icon in the *Projects* panel and select, respectively, the **Compare To Remote Document Version & Merge** or **Resolve Conflict: Compare To Remote Document Version & Merge** command from the menu that appears or click the **Compare & Merge** button in the *PCB CoDesign* panel. Once the comparison is finished, the list of detected differences will be listed in the panel, along with detected conflicts listed at the bottom of the panel.
![](../../../reference-pics/Pnl_PCBCoDesigner_ConflictDetected_AD25_6.webp?s13312d1745331351096)
You can cross-probe from conflicts listed in the *PCB CoDesign* panel to the PCB editor design space.
Click a category in the list in the *PCB CoDesign* panel to highlight conflicts from this category in the design space.
Click a specific conflict in the list in the *PCB CoDesign* panel to highlight only this conflict in the design space.
Use `Shift+Click` and/or `Ctrl+Click` techniques to select multiple entries in the panel.
For each detected conflict or all detected conflicts in a specific category, you can choose if your local changes ( **Local** ) or changes from the latest commit in the Workspace ( **Remote** ) should be applied. You can also quickly apply the desired setting to all currently selected change entries. To do this, select the required entries using `Shift+Click` and/or `Ctrl+Click` techniques and then choose the desired setting for an entry in the selection. Alternatively, use the drop-down in the banner area at the top of the detected conflict region to select the desired mode for all detected conflicts at once.
For conflicting polygon pours, you can also combine two conflicting objects into a single polygon pour ( **Combined** ).
For conflicting copper objects, you can choose if local or remote changes should be applied for each pin-to-pin connection.
You can traverse the list of conflicts using `Up Arrow` / `Down Arrow` keys. Use `Left Arrow` / `Right Arrow` keys to switch between modes ( **Combined** / **Local** / **Remote** ) for the selected conflict. When a category of conflicts is selected, press `Spacebar` to expand/collapse it.
Once the desired mode is chosen for all conflicts, you can merge changes into your local copy of the PCB document.
[![](../../../reference-pics/Pnl_PCBCoDesign_Conflict_Resolved_AD25_6.webp?s19262d1745331741028)](../../../reference-pics/Pnl_PCBCoDesign_Conflict_Resolved_AD25_6.webp?s19262d1745331741028)
When merging polygon pours and selecting the **Combined** or **Remote** option, note that a merged polygon needs to be repoured (which can be done by right-clicking the polygon in the design space and selecting **Polygon Actions » Repour Selected** from the context menu, for example). If the **Repour Polygons After Modification** option is enabled on the [PCB Editor – General page](/documentation/altium-designer/preferences/pcb-editor#general_pcb) of the *Preferences* dialog, the polygon pour will be automatically repoured after merging.
When listing the detected conflicts, the following properties are ignored:
 
 
T
h
e
 
*
*
P
o
u
r
I
n
d
e
x
*
*
 
p
r
o
p
e
r
t
y
 
o
f
 
p
o
l
y
g
o
n
 
p
o
u
r
s
.
 
 
T
h
e
 
*
*
C
h
a
n
n
e
l
O
f
f
s
e
t
*
*
 
p
r
o
p
e
r
t
y
 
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
s
.
 
 
T
h
e
 
*
*
R
u
l
e
P
r
i
o
r
i
t
y
*
*
 
p
r
o
p
e
r
t
y
 
o
f
 
r
u
l
e
s
.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.