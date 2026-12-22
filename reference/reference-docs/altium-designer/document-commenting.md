# Document Commenting

_Source: https://www.altium.com/documentation/altium-designer/document-commenting_

When integrated with a connected Workspace, Altium Designer projects enable a dispersed design team to work collaboratively on centrally stored and managed projects. The design interface supports commenting on various design documents to enhance the design collaboration process. Comments, i.e., user-added notes, can be placed in documents and replied to by other users.
![The Comments and Tasks panel](../../reference-pics/Comments_25_7.webp?s228160d1745441696513)
The *Comments and Tasks* panel
Placed comments are available in real-time to collaborating users (those that have shared access to the document) and are saved to the server independently of the project without altering its constituent documents in any way. The commenting feature is managed through the *Comments and Tasks* panel. When a comment entry is selected in the *Comments and Tasks* panel, the system will open (and load, if necessary) the associated design document.
The *Comments and Tasks* panel allows you to add comments to a defined area or point in the active document of a Workspace project and assign these comments to Workspace members, essentially creating tasks for them. The panel allows all users who are working on the document to add comments and view all comments without actually modifying the document itself. This feature allows for the facilitation of strong collaboration processes and is invaluable when issues within the document need to be pointed out without physically merging and receiving conflicts. The *Comments and Tasks* panel can essentially be used to create a 'to-do' list, and as the design matures, the comments can be resolved and closed. Placed comments are available in real-time to collaborating users – those that have shared access to the document – and are saved to the Workspace independently of the project without altering its constituent documents in any way.
If you do not have access to the functionality for creating and managing tasks, this functionality will not be available, and the panel will be named *Comments* .
For information on Projects from a Workspace perspective, see
Workspace Projects
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
Note that comments and tasks can be added and managed in both Altium Designer and in the related Workspace via its browser interface design view. The functionality of the two commenting systems is essentially the same, and since both the project and commenting data are stored in the Workspace, the systems work together in real time.
See *Commenting in the Web Viewer* ( [Altium 365 Workspace](/documentation/altium-365/viewers/web-viewer#comments) , [Enterprise Server Workspace](/documentation/enterprise-server/web-viewer#comments) ) for detailed information on the commenting system in a Workspace's browser interface.
## Where Commenting is Supported
##### Schematic
A comment can be applied to an object, a specific point, or an area in a schematic document.
##### PCB
A comment can be applied to an object, a specific point, or an area in a PCB document (in 2D layout mode) – ![](../../reference-pics/Support_PCB_25_7.webp?s258100d1745449000569) .
Note that focusing a comment in a PCB document will auto-switch to the same view the reviewer had (visible layers, active layer, top/bottom view). An example of view configuration switch when focusing a comment is shown below.
| ❯ ❮ 1 Javascript ID: PCB_Support1 |
|---|
| The view configuration before focusing on a comment: all signal layers are enabled, Bottom is the active layer, and the board is shown from the bottom side. The board after focusing on a comment (the same view is applied as it was when the comment was added): Top is the only signal layer enabled, Top is the active layer, and the board is shown from the top side. |
##### Draftsman
A comment can be applied to a specific point or an area in a Draftsman document of a PCB, Multi-board, or Harness Design project – ![](../../reference-pics/Support_Draftsman_25_7.webp?s102372d1745449062893) .
##### Multi-board Schematic
Comments in Multi-board Schematic documents are available when the `MBS.Comments` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
A comment can be applied to an object or a specific point in a Multi-board Schematic document – ![](../../reference-pics/Support_MBS_25_7.webp?s238640d1745449093295) .
##### Multi-board Assembly
Comments in Multi-board Assembly documents are available when the `MBA.Comments` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
A comment can be applied to a specific point in the Multi-board Assembly document – ![](../../reference-pics/MBA_Comments_AD25_7.webp?s176760d1747759651227) .
##### Harness Wiring Diagram and Layout Drawing
Comments in Harness Wiring Diagram and Layout Drawing documents are available when the `Harness.Comments` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
A comment can be applied to an object, a specific point, or an area in a Wiring Diagram or Layout Drawing document of a harness design project.
##### ActiveBOM
Comments in ActiveBOM documents are available when the `BOM.Comments` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
A comment can be applied to a row in an ActiveBOM document – ![](../../reference-pics/Support_ActiveBOM_25_7.webp?s300498d1745449163616) .
## Comments and Tasks Panel Access
The panel is accessed from a Workspace project in the following ways:
Click the **Panels** button on the bottom-right of the design space, then select **Comments and Tasks** . The Workspace icon next to a panel's name in the menu at the bottom-right of the design space indicates that a connection to a Workspace is required to view the associated panel's data. A blue icon ( ![](../../reference-pics/PanelsMenu_ConnectedWS.webp) ) signifies that there is currently a connection to a Workspace. A gray icon ( ![](../../reference-pics/PanelsMenu_UnconnectedWS.webp) ) indicates that there is currently no connection to a Workspace, and you will be directed to connect to a Workspace before the panel's data can be accessed.
Select the **View » Panels » Comments and Tasks** command from the main menus.
Double-click on the marker pin of a comment placed in the design space.
In order to access the
Comments and Tasks
panel, the active document must be a schematic, PCB, ActiveBOM, Multi-board schematic, or Draftsman document of an opened Workspace project. Only those projects currently shared with you will be available for selection.
## Adding a Comment When Not Connected to a Workspace
Before using the commenting feature, ensure that you are connected to your [Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) and have opened a project and one of the document kinds that supports comments (including schematic, 2D PCB, Draftsman, and ActiveBOM). Use the **File » Open Project** command to choose a Workspace project from those that have been shared with you. The *Comments and Tasks* panel will provide hints for these prerequisites.
If you enjoy the benefits of your subscription but have not created an Altium 365 Workspace for your company yet, you can test commenting features in demo mode. When signed in to your Altium account from Altium Designer and working with a local project, you can place up to three comments. For using the commenting feature in full functionality mode and for saving the placed comments, the project must be made available to the Workspace – an appropriate control will be provided for doing this in the message box under the pop-up comment dialog in the design space.
[![Try the commenting feature in its demo mode when not having an activated Altium 365 Workspace yet.](../../reference-pics/Comments_DemoMode_AD21_9.webp)](../../reference-pics/Comments_DemoMode_AD21_9.webp)
Try the commenting feature in its demo mode when not having an activated Altium 365 Workspace yet.
## Comments and Tasks Panel Options
Use the buttons at the top of the *Comments and Tasks* panel to set the availability of comments in the panel and editor space and to specify if mentioned users are notified.
![](../../reference-pics/CommentsandTasksPanel_Options_26_11.webp?s15000d1789759146617)
The panel's ![](../../reference-pics/Pnl_CommentsAndTasks_Btn_Visibility_AD22_1.webp) button toggles the visibility of comment marker pins on the document. Comment entries in the Comments and Tasks panel listing may still be selected as usual.
Use the filter drop-down menu in the panel ( ![](../../reference-pics/Comments-But_Options.webp) ) to configure comment filtering and the associated ![](../../reference-pics/Comments-But_ShowAll.webp) button to toggle between the filtered and unfiltered view.
**TYPE** - enable the type to display. All are enabled by default.
**SCOPE** - enable **Current document** to only display comments for the current document.
**ASSIGNEE** - all options are disabled by default. Therefore, all tasks/comments are shown and sorted by name (the first entry in the list is the current user). When checkboxes are enabled for a user(s), the entries of those enabled will be displayed.
**Clear Filters** - use to quickly return filtering the the defaults.
Use the options of the ![](../../reference-pics/Pnl_CommentsAndTasks_Btn_Settings_AD22_1.webp) button menu to configure comment visibility and notifications:
**Unresolved Only** – comments that have been resolved are not included in the listing.
**Notification settings** – click to open the *Notification Settings* dialog and configure email alerts receiving for all comment activity in this design ( **All** ), for only those comments where you are mentioned or assigned ( **My** ), or not receiving email alerts at all ( **None** ). ► [Email content example ![](../../reference-pics/Comments_EmailContent_AD22_3.webp)](../../reference-pics/Comments_EmailContent_AD22_3.webp) .
**Export Comments** – click to open the *Comment Export Configuration* dialog to configure the export of comments into a PDF file. ![](../../reference-pics/CommentExportConfiguration_AD21.webp)
The output PDF will include information about comments in the design: comment ID, author, date and time of creation, comment text, assignee (for tasks), and status (for a comment, if it is `Resolved` ; for a task, its `To Do` / `In Progress` / `Resolved` status). You can choose to export all comments associated with the design, irrespective of when those comments were made or only comments made between specific design releases. There are also a few options to define which screenshots to include in the generated PDF document. Together, both give information on where a comment is and what it applies to (point, component, area). If you leave both unchecked, you'll get just the comments themselves. Once configured, click **Export** to generate the PDF, using the subsequent dialog to determine where and with what name (by default, that of the project).
Exporting comments to a PDF can also be configured and generated through an Output Job file as part of releasing the project. Add an **Export Comments** outputter as part of the **Report Outputs** category.
Note that the comment export feature is only available for members of the Workspace where the project resides. It is unavailable for users with whom the project has been shared outside the Workspace.
Entire designs snapshots - include a snapshot of each source document with a comment within the nominated time Period . This provides a visual confirmation of where on the document the comment resides by numbered comment marker.
Original design screenshots - include the Original Snapshot that was taken when a comment was created (and is the snapshot available from the Contextual Commenting window when a comment marker is clicked in the main design space). This shows the point, area or component to which the comment applies.
## Placement
To place a comment in the design space of an object-based graphical editor, such as schematic, 2D PCB or Draftsman, run the command for it first. This can be done by performing one of the following:
Click the ![](../../reference-pics/Pnl_CommentsAndTasks_Btn_Comment_AD22_1.webp) button available in the *Comments and Tasks* panel.
Click ![](../../reference-pics/Btn_PlaceAComment_AD22_1.webp) near the top right-hand corner of the design space.
Click **Place » Comment** from the main menus.
Using the `Ctrl+Alt+C` keyboard shortcut.
Right-click, then select **Comment** from the design space.
Depending on the document type ( see above ), comments can be assigned to an object, a specific point, or an area on the active document. The command invokes the comment placement mode, and the cursor changes to a crosshair with a blue circle that detects and highlights objects for selection:
Click a highlighted object to attach (pin) a comment to that object.
Click in a non-highlighted area to attach a comment to that specific point on the document.
Click away from an object and drag the cursor to create a rectangular highlighted area and attach a comment to the specified area ( ![](../../reference-pics/Comments_PlaceArea_AD25_7.gif?s270106d1747660596104) ).
In an ActiveBOM document, click on a cell in an ActiveBOM document to add a comment to that row of the BOM. Right-click on a row and then select the **Comment** command to add a comment to this row.
The placement action then opens a comment entry dialog that offers a field for entering the comment text and, for graphical documents, also an additional option for adding a freehand drawing to the comment where applicable ( ![](../../reference-pics/Comments-But_FreehandDraw.webp) ). Select the **Assign a task to** option to assign a task to yourself or to one of the users mentioned in the comment (see details below). Click ![](../../reference-pics/Comments-But_PostComment.webp) to confirm the comment creation, which will associate the comment with a numbered pin marker on the document, and also add a comment summary entry to the *Comments and Tasks* panel.
Placing a comment on an object, mentioning another registered user in the comment, moving the comment's pin indicator, and adding a freehand drawing to the comment.
A placed comment is immediately available to all users with access to the project and will also be available in the browser-based project view of the connected Workspace.
The number of characters that can be entered into a standard comment and task is limited to 2000.
### Mentions and Task Assignments
Along with text in the comment entry dialog, a 'mention' reference can be added for any other user or role registered with the connected Workspace by entering the **@** character. Select a name/email from the dropdown list to add the user (Workspace member) reference to the comment, and also as an **Assign a task to** entry – essentially, a *task* will be assigned to the user. Uncheck the latter option if you do not wish the comment to be regarded as specifically assigned to that user. A Role group (e.g., 'Engineers'), and therefore its constituent users, may also be added as a mention.
[![](../../reference-pics/Pnl_CommentsAndTasks_MentionsAssignments_AD23_1.webp)](../../reference-pics/Pnl_CommentsAndTasks_MentionsAssignments_AD23_1.webp)
If a mentioned user does not have access to the current project, you will be invited to share it with that user. This option is available if you are the project owner or a Workspace administrator. User Access Rights are granted through the [Share dialog](/documentation/altium-designer/sharing-design) ; the user will receive an email notifying them of the shared access. If you cancel the Share dialog, the project will not be shared, but the comment will be placed as usual.
► [See more information about sharing a design](/documentation/altium-designer/sharing-design#sharing-with-new-people) .
When a task is assigned to a user, the image/photo of this user will be shown at the top-left of the comment dialog and the comment tile in the *Comments and Tasks* panel. Also, the task will be named with the project name and the sequence number (e.g., `Kame_FMU-1` ) instead of a simple number as is done for normal comments. This name is also shown in the comment dialog and the comment tile. Click it to open the **Tasks** page of the project in the Workspace's browser interface with the selected task focused in the task list.
A task can be referenced to a project commit when saving the project to the connected Workspace. As the hint in the [Save to Server dialog](/documentation/altium-designer/saving-projects-documents#save_project) states, add the task ID to the **Comment** field (as it appears in the *Comments and Tasks* panel); the task will be linked to the project commit that will be created after clicking **OK** in the dialog.
![](../../reference-pics/SaveToServer_TaskID_25_7.webp?s97022d1745447921733)
The link to the commit will be shown in the task detail pane when the task tile is selected on the **Tasks** page of the Workspace's browser interface ( [Altium 365 Workspace](/documentation/altium-365/exploring-browser-based-interface#tasks) , [Enterprise Server Workspace](/documentation/enterprise-server/browser-based-access-management#tasks) ) or the **Tasks** view of the project's detailed management page ( [Altium 365 Workspace](/documentation/altium-365/management-specific-project#tasks) , [Enterprise Server Workspace](/documentation/enterprise-server/management-specific-project#tasks) ). Click the link to open the project's **History** view with the related commit highlighted on the timeline.
[![The link to the connected commit will be shown in the task detail pane. Hover the cursor over the image to see the History page that opens after clicking the link and the related commit highlighted on the timeline.](../../reference-pics/A365WS_Tasks_CommitLink_0423.webp)](../../reference-pics/A365WS_Tasks_CommitLink_0423.webp)
The link to the connected commit will be shown in the task detail pane. Hover the cursor over the image to see the **History** page that opens after clicking the link and the related commit highlighted on the timeline.
### Positioning
A comment's location in the editor space is moved by dragging its associated 'pin' to a new position – during or after its placement. When selected, the comment pin includes a connecting line to its associated object or area.
While you can move (drag) a comment pin around in the document editor, the initial defined point or area cannot be modified.
Note that a comment may also be positioned during its initial placement by clicking and dragging when in placement mode ( ![](../../reference-pics/Comment_PlacementPosition_AD25_7.gif?s239903d1747661149868) ).
### Pasting Images
You can add an image to a comment by first copying the image from an *Explorer* window or a browser page by right-clicking on the image, which copies the image to the clipboard. To attach the image, use right-click **Paste** (or the **Ctrl+V** shortcut) in the comment itself (in the field that states `Add others with @ or paste images` ).
Each image can be a maximum of 2MB. After it is pasted into the comment, click the image to display the full image, as shown in the image on the right.
[![](../../reference-pics/CommentImages1_23_1.webp)](../../reference-pics/CommentImages1_23_1.webp)
You also can post a comment if it includes only a pasted image without any text, as shown below.
![](../../reference-pics/Comment_ImageWithoutText_AD23_2.webp)
### Drawing
When placing or editing a comment, select the ![](../../reference-pics/Comments-But_FreehandDraw.webp) option button to add a freehand drawing with the resulting pen cursor. Click and drag to create lines, and then right-click to finish and associate the drawing with the currently selected comment.
![](../../reference-pics/FreeHand_Drawing_21_0.webp)
To access the **Freehand Drawing** mode of the *Properties* panel, press the **Tab** key when freehand drawing mode is active (this is indicated by the ![](../../reference-pics/FreehandDrawingAD_21_0.webp) icon in the design space). These options allow you to undo and redo comments under the **Commands** drop-down and change the width, size and color under the **Properties** drop-down.
### General Tasks
General tasks (tasks applied to the current project but are not associated with a project comment or document) are listed in the panel in a separate group under the entry of the project. The same content and attributes are shown in the panel for general tasks (assignee, priority, etc.).
![General tasks are listed in the Comments and Tasks panel.](../../reference-pics/GeneralTasks_25_7.webp?s90362d1745448091264)
General tasks are listed in the *Comments and Tasks* panel.
Click a General Task entry in the panel to access its commenting dialogs. Use the dialog to post comments (including those with pasted images ) for the selected General Task.
A general task for a project can be created from the **Tasks** page of the Workspace browser interface when accessing the detailed management page for the project. To learn more, see *Management of a Specific Project* ( [Altium 365 Workspace](/documentation/altium-365/management-specific-project#tasks) , [Enterprise Server Workspace](/documentation/enterprise-server/management-specific-project#tasks) ).
### Detached Comments
When a project document is removed, or its UniqueID has changed, the comments for the document can become "detached." Those comments can still be accessed from the panel's **Detached Comments** collapsible region. Click on a detached comment's tile in the *Comments and Tasks* panel to show its dialog in the design space of the currently opened document.
![](../../reference-pics/Detached_25_7.webp?s114716d1745448238286)
## Working with Comments
Comments placed in a design document are registered in both the *Comments and Tasks* panel (as a sequence of numbered entries) and in the corresponding document editor (as numbered pin graphics). Each panel entry represents a comment thread and provides summary information, including who placed the comment and when, the initial comment text, any applied mentions/assignments, and the number of thread replies.
A comment thread is opened by selecting its entry in the *Comments and Tasks* panel or by clicking on its associated pin in the design space. This highlights the comment in the document editor and opens the comment entry dialog, which includes the initiating comment and any user replies. If a selected comment is associated with another design document, the system will open (and load, if necessary) that document.
Navigating comments by selecting pin markers in the design space, and by selecting entries in the *Comments and Tasks* panel.
## Comments Dialog
Interaction with a placed comment is through the pop-up comment dialog, which shows all entries in the selected comment thread and includes options to preview, reply, edit, resolve, and delete an entry. The dialog is opened when initially placing a comment or when a placed comment is selected in the *Comments and Tasks* panel or in the design space. Press **Esc** or click in the design space to close the comment dialog.
![](../../reference-pics/CommentsDialog_25_7.webp?s67016d1745448363037)
Step through all available comments sequentially using the previous/next buttons
( ![](../../reference-pics/Comment_StepThrough_AD22_3.webp) )
in the dialog's header.
### Preview
Select the **Original Snapshot** option in the initial comment to see a graphical capture of the editor area when the comment was placed. Click the ![](../../reference-pics/Comments-But_FullScreen.webp) icon at the top-right of the screenshot or the screenshot itself to open a full-size preview (click the ![](../../reference-pics/Comments-But_CloseFullScreen.webp) icon at the top-right of this preview or the image itself to close it).
![](../../reference-pics/Pnl_CommentsAndTasks_Preview_AD23_10.webp)
### Reply
Enter text, and optionally a user mention (' `@` ') in the **Reply** field to add a new entry to the comment thread. Select the **Assign a task to** option to create a task assigned to a user specified in the drop-down. Click ![](../../reference-pics/Comments-But_PostReply.webp) to confirm the entry.
![](../../reference-pics/Pnl_CommentsAndTasks_Reply_23_10.webp)
### Edit and Delete
An existing comment may be edited by the author of that comment using the **Edit** option available from the comment's ![](../../reference-pics/Comments-But_Menu.webp) menu. Click the ![](../../reference-pics/Comments-But_UpdateComment.webp) button to confirm the comment edit.
Use the **Delete** option to remove the currently selected comment. Note that the entire thread will be removed if the initial comment (instead of a Reply) is deleted.
Use the **Convert to Task** option to convert the comment to a task assigned to yourself.
Use the **Copy Link** option to copy the URL to the comment thread. This link can be used to open this project in the *Web Viewer* of the Workspace's browser interface, with an object, point, or area of the comment zoomed and centered.
![](../../reference-pics/Pnl_CommentsAndTasks_Edit_23_10.webp)
### Resolve
Click the ![](../../reference-pics/Comments-But_Resolve_AD21_7.webp) / ![](../../reference-pics/Comments-But_Resolved_AD21_7.webp) button to toggle the comment state between `Resolved` and `Unresolved` (the default). A resolved comment (closed as complete) is inactive and non-editable, and both its entry in the *Comments and Tasks* panel and its pin marker on the document are grayed out.
![](../../reference-pics/Pnl_CommentsAndTasks_Resolve_23_10.webp)
### Setting Task Priorities and Statuses
If a task comment has been assigned to a user, its priority and status can be set. A task is initially immediately set to `Medium` priority and to `To Do` status, but they can be changed by clicking an associated control at the top of the comment dialog.
![](../../reference-pics/Pnl_CommentsAndTasks_PriotitiesStatuses_AD23_1.webp)
### Commit Tag, Release Revision ID, and Design Review Information
Commit tags and release revision IDs are displayed when viewing the applicable comments/tasks in both the *Comments and Tasks* panel and the commenting dialog in Altium Designer.
Comments created in the Web Viewer when viewing the design snapshot of a tagged commit will include the associated tag name. Click the tag name link to open the related commit snapshot in the Web Viewer.
Comments created in the Web Viewer when viewing a specific release will include the release revision ID. Click the release revision ID link to open the Manufacturing Portal for this release.
Comments created in the Web Viewer when viewing a Design Review snapshot will include the design review entry. Click the design review link to open the review's page.
![](../../reference-pics/CommentsAndTasks_TagLabelReleaseID_AD25_10.webp?s7658d1756480579006)
## Working with Jira Tasks
If Jira Integration is enabled and configured for your Altium 365 Workspace, then a placed comment will include the additional option of placing and linking with a Jira issue in your Atlassian Jira® service. Like conventional comments and their associated tasks, placed Jira issues can be viewed, edited, and commented on from within the design documents, and viewed/selected via the *Comments and Tasks* panel.
A placed Jira task instance is synchronized with its respective issue in the Jira space. The bidirectional data synchronization between Jira issues and Workspace tasks allows design project management to be conducted through the Jira space in conjunction with Altium 365.
Refer to the [Jira Integration](https://www.altium.com/capabilities/engineering-management/jira) page for a functionality overview.
Refer to the [Exploring the Browser-based Interface](/documentation/altium-365/exploring-browser-based-interface#jira-application) page for details on configuring Jira Integration for your Altium 365 Workspace.
Refer to the [Web Viewer](/documentation/altium-365/viewers/web-viewer#working-with-jira-tasks) page for details on working with Jira tasks in the Altium 365 Workspace browser interface's Web Viewer.
### Create a Jira Issue
To place a Jira Issue task for a design project, first place a comment instance in the usual way and then select the **Jira Issue** option in the comment dialog. Follow by choosing an Issue type and adding a summary to create the synchronized Jira issue task.
[![](../../reference-pics/JiraIntegration_CreateIssue1_25_7.webp?VersionId=xcj6MSqNxo2Jcau5VPtOQz8CYdyLAMDh)](../../reference-pics/JiraIntegration_CreateIssue1_25_7.webp?VersionId=xcj6MSqNxo2Jcau5VPtOQz8CYdyLAMDh)
Place a Jira task in the current project document by first placing a comment instance . The alternative Jira mode is available from the **Comment** drop-down menu.
[![](../../reference-pics/JiraIntegration_CreateIssue2_25_7.webp?VersionId=czuDubEJYJB56Z2lsCjkqFAlSfBdH355)](../../reference-pics/JiraIntegration_CreateIssue2_25_7.webp?VersionId=czuDubEJYJB56Z2lsCjkqFAlSfBdH355)
Invoke the Jira task placement by selecting the **Jira Issue** option from the dialog's **Comment** menu.
[![](../../reference-pics/JiraIntegration_CreateIssue3_25_7.webp?VersionId=IQmgb7gEgiuD2f.NW_i2y39ofXyxe33v)](../../reference-pics/JiraIntegration_CreateIssue3_25_7.webp?VersionId=IQmgb7gEgiuD2f.NW_i2y39ofXyxe33v)
Click the **Create Issue** option if not already selected.
[![](../../reference-pics/JiraIntegration_CreateIssue4_25_7.webp?VersionId=CBs9xhJbFps13aqy5M_QYgkoJQjwDcye)](../../reference-pics/JiraIntegration_CreateIssue4_25_7.webp?VersionId=CBs9xhJbFps13aqy5M_QYgkoJQjwDcye)
Select the type of issue to be created from the **Issue Type** drop-down list, which includes those available in your Jira service.
[![](../../reference-pics/JiraIntegration_CreateIssue5_AD26_11.webp?s18422d1790684285437)](../../reference-pics/JiraIntegration_CreateIssue5_AD26_11.webp?s18422d1790684285437)
Enter an issue **Summary** and optional description/assignee. The **Assignee** drop-down list will include only those users who are registered members of your Jira account. Select **Post** to confirm.
[![](../../reference-pics/JiraIntegration_CreateIssue6_25_7.webp?VersionId=792U5s_TSEfLTtOjXQLivj5_noHRXRu2)](../../reference-pics/JiraIntegration_CreateIssue6_25_7.webp?VersionId=792U5s_TSEfLTtOjXQLivj5_noHRXRu2)
The Jira issue is placed in the initial document comment position, is included in the *Comments and Tasks* panel, provides a link to the issue in the Jira space, and includes interactive access to its task priority ( `Medium` , `High` , etc.) and status ( `To Do` , `In Progress` , etc.) settings.
The number of characters that can be entered when posting/replying to a Jira-related comment is limited to 20,000.
When creating a Jira task through Altium Designer, the following fields are supported: Also, additional fields are available for specifying **Components** , **Fix versions** , and **Labels** ( ![](../../reference-pics/CommentsAndTasks_JiraIntegration_ComponentsFixVersionsLabels_AD26_12.webp?s6962d1792506971080) ).
 
 
T
e
x
t
 
 
N
u
m
b
e
r
 
 
U
R
L
 
f
i
e
l
d
 
 
D
r
o
p
-
d
o
w
n
 
 
D
r
o
p
-
d
o
w
n
 
w
i
t
h
 
s
e
a
r
c
h
 
(
f
o
r
 
u
s
e
r
 
(
a
s
s
i
g
n
e
e
)
,
 
J
i
r
a
 
I
s
s
u
e
 
s
e
a
r
c
h
,
 
a
n
d
 
s
e
a
r
c
h
 
o
f
 
a
 
p
a
r
e
n
t
 
t
a
s
k
 
w
h
e
n
 
c
r
e
a
t
i
n
g
 
a
 
s
u
b
t
a
s
k
)
 
 
M
u
l
t
i
-
s
e
l
e
c
t
 
f
i
e
l
d
 
(
c
h
e
c
k
b
o
x
e
s
 
w
i
t
h
 
a
 
'
w
a
r
n
i
n
g
'
 
t
o
 
s
e
l
e
c
t
 
a
t
 
l
e
a
s
t
 
o
n
e
 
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
t
i
n
u
e
 
a
r
e
 
p
r
e
s
e
n
t
e
d
 
–
 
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
0
/
J
i
r
a
T
a
s
k
_
M
u
l
t
i
S
e
l
e
c
t
_
A
D
2
6
_
1
1
.
w
e
b
p
?
s
6
1
2
6
d
1
7
9
0
6
8
4
1
3
8
5
4
1
)
 
)
.
Select the **Task ID** of the Workspace Jira issue in the comment dialog or *Comments and Tasks* panel to directly open that issue in the Jira space in a new tab of your default browser. The Workspace `Task ID` maps to the `Issue Key` in the Jira space, and the main Jira parameters, such as Summary, Description, Assignee, and Comments, are mapped between the two instances. The Workspace user who created the Jira Issue is the Issue Reporter on the Jira side. Note that a snapshot image of the current Workspace document is included as a Jira attachment if the **Attach original snapshot** option was selected when creating the Workspace Jira issue (see above).
[![A placed Workspace Jira task will create a synchronized Jira issue in the Jira space. The two are linked by the mapping of the Workspace Task ID with the Jira Issue Key.](../../reference-pics/CommentsAndTasks_JiraIntegration_JiraWorspaceSync_AD24_8.webp)](../../reference-pics/CommentsAndTasks_JiraIntegration_JiraWorspaceSync_AD24_8.webp)
A placed Workspace Jira task will create a synchronized Jira issue in the Jira space. The two are linked by the mapping of the Workspace **Task ID** with the Jira **Issue Key** .
Along with the parameters mapped between the Workspace and Jira issues, the task-related **Priority** and **Progress** status settings are also synchronized. For example, moving the Workspace issue task from a `Medium` to `High` priority state will immediately be reflected in the issue on the Jira side, and changing the progress state from `To Do` to `In Progress` on the Jira side will similarly change the state of the Workspace Jira issue. A data refresh (run by clicking the ![](../../reference-pics/Pnl_CommentsAndTasks_JiraIntegration_Btn_Refresh_AD24_8.webp) button at the top of the *Comments and Tasks* panel) may be required to see updated data.
### Link to a Jira Issue
Altium 365 Jira Integration also allows a Workspace Task to be linked to an existing Jira issue in your Atlassian Jira service through the comment dialog’s **Jira Issue** mode. You can link to any issue in the specified Jira project, which is then synchronized with the Workspace Jira task.
| ❯ ❮ 1 Javascript ID: LinkJiraIssue |
|---|
| Place a comment instance on the document area or object you would like to associate with an existing Jira issue, then select the Jira Issue mode and the Link Issue option in the comment dialog. Use the Select or search issues drop-down to select the Jira issue (shown as a Summary text) that will link to the newly placed Jira task instance. Begin typing in the text field to search for a required Jira issue. The dialog’s Jira Issue drop-down will show the selected issue from the Jira space. If required, check the Attach original snapshot option to transfer an image of the current document view to Jira. Click the Post button to establish the link between the Workspace Jira task and the selected Jira issue. The new Jira issue task is shown in the Comments and Tasks panel and the comment dialog, which will include any existing (or added) comments – select the dialog’s Show all Replies option to see the full list. |
The linked Jira issue is now synchronized with the Workspace Jira task, which includes the issue **Comments** and is set to the **Progress** and **Priority** states defined by the Jira issue – `In Progress` and `High` in this example. Note the Jira issue **Web links** entries will now indicate that an Altium 365 Workspace Jira task has been linked (or re-linked) to this issue.
[![An existing Jira issue is linked to a Workspace task by specifying its Jira Issue entry in the Workspace comment dialog's Link Issue mode.](../../reference-pics/CommentsAndTasks_JiraIntegration_JiraWorspaceLink_AD24_8.webp)](../../reference-pics/CommentsAndTasks_JiraIntegration_JiraWorspaceLink_AD24_8.webp)
An existing Jira issue is linked to a Workspace task by specifying its **Jira Issue** entry in the Workspace comment dialog's **Link Issue** mode.
## To-Do Panel
The *To-Do* panel is available when the `UI.PanelToDoList` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
While your connected Workspace provides a comprehensive set of features for commenting and task assignment described above, you can also access the *To-Do* panel to keep track of your tasks. The *To-Do* panel lists all To-Do items that are currently defined for the active project. A To-Do item is used as a reminder for a task that needs to be carried out later in relation to a document.
![The To-Do panel](../../reference-pics/To-Do_PanelItems_AD20.webp)
The *To-Do* panel
**To-Do Panel Content and Use**
The *To-Do* panel can list two varieties of 'to-do' items for the active project:
A project-level To-Do item.
A document-level To-Do item - added to a text-based document within the project.
For each To-Do item, the following information is displayed:
Done - this check box lets you check the item when its defined task has been completed.
Action Item - the actual task that needs to be performed.
Priority - the importance of the task to be performed ( Lowest , Low , Normal (default), High , Highest ).
Document - a reference to the source document to which a document-level To-Do item has been added.
Owner - this could be the name of the person entering the task or who is actually to perform the task.
Category - this could be the particular area within the project that the task to be performed falls under (e.g., schematics, design rules, routing, constraints, etc.).
### Adding Project-level To-Do Items
Project-level To-Do items are added from within the panel itself. Before adding any items, ensure that the active document in the design editor window is one of the design documents for the project for which you want to define To-Do items.
To add a new To-Do item, right-click within the panel and choose the **Add Project To-Do Item** entry from the subsequent context menu that appears. The *Edit To-Do Item* dialog will open.
![](../../reference-pics/EditTo-DoItem_Dialog_AD20.webp)
Use this dialog to enter suitable text for the task that must be carried out for the project. Use the available fields in the dialog to define a **task's Priority, Owner, and Category** . After defining the item as required, click **OK** to add the new item to the panel.
### Adding Document-level To-Do Items
Document-level To-Do items are added to a text-based source document (e.g., VHDL file, Constraint file, Embedded Source code document, etc.). Before adding any items, ensure that the required document is active in the design editor window and that this document belongs to the project whose overall To-Do items you are currently defining.
To add a new To-Do item, place the text cursor at the required position within the document at which you wish to place a To-Do item, right-click and choose the **Add To-Do Item** entry from the subsequent pop-up menu that appears. The *Edit To-Do Item* dialog appears. Use this dialog to enter suitable text pertaining to the task that must be carried out in the document. Use the available fields in the dialog to define a **Priority** , **Owner** and **Category** for the task (e.g., Formatting pass, Code Review pass, etc.). After defining the To-Do item as required, click **OK** to close the dialog and return focus to the current document. An entry for the To-Do item will appear in the *To-Do* panel and also at the point marked by the current text cursor position. The entry will appear as a comment (between the comment delimiter(s) defined for that document type), including the actual text for the item and a unique identifier, as shown in the image below.
[![](../../reference-pics/To-Do_Panel_DocumentLevel_AD20.webp)](../../reference-pics/To-Do_Panel_DocumentLevel_AD20.webp)
### Right-click Menu
The right-click menu provides the following commands:
Goto Source - this command becomes available when the selected item in the panel is a document-level To-Do item. Use this command to open (if not already) the associated source document referenced in the Document field of the item and make it the active document in the design editor window. The text cursor will be placed at the beginning of the To-Do item text.
Add Project To-Do Item - add a project-level To-Do item to the panel for the active project.
Edit - edit the selected To-Do item. The Edit To-Do Item dialog will appear, allowing you to make the required changes.
Delete - delete the selected To-Do item from the panel.
Show Completed Items - with this option enabled, only To-Do items that have been marked as complete ( Done option enabled) will remain displayed in the panel.
Report - generate a report containing all To-Do items currently displayed in the panel. After launching the command, the Report Preview dialog will open in which you can configure, print and export the report in various file formats.
### Notes
If a document-level To-Do item has been defined in the panel and the corresponding source document is the active document in the design editor window, the text for the entire To-Do entry in the panel will become bold.
Double-clicking on a To-Do item entry in the panel will open the Edit To-Do Item dialog, enabling you to modify the task's definition.
The entries in the panel may be sorted by any column by clicking on the header for that column. Click once to sort in ascending order; click again to sort in descending order.
Direct filtering lets you quickly jump to a To-Do item entry by directly typing within the panel. You can filter based on any data column in the panel. Use the Right Arrow and Left Arrow keys to switch between columns for filtering, or click directly on a field within a column. To use this filter feature, click within a data column and type the first letter of the entry to which you want to jump. The first entry in that column, starting with the letter you type, will become selected, and the letter will be highlighted to show that filtering of the column content is based upon the letter typed.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.