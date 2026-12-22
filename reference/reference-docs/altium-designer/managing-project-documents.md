# Managing Project Documents

_Source: https://www.altium.com/documentation/altium-designer/managing-project-documents_

## Projects Panel
The *Projects* panel displays all projects that are currently open and their constituent documents and structure. The panel's right-click context menus offer the majority of commands required for working with design documents.
![The Projects panel](../../reference-pics/Pnl_Projects_AD25.webp)
The *Projects* panel
Note that the presentation of documents in the *Projects* panel does not reflect how they are stored on the hard drive or elsewhere. The panel's contents can be considered as a logical representation of the project, whereas the physical location and organization of the document file storage (and its type) are up to you – the documents might be stored in a folder on your local machine or a LAN, and of course, hosted in a version-controlled repository provided by a basic Git/SVN VCS system or a fully managed system such a Workspace.
The behavior of the
Projects
panel can be configured using the options on the
System – Projects panel
page of the
Preferences
dialog. These options can also be accessed using the
control at the top of the panel.
When connected to a Workspace, the Workspace icon ( ![](../../reference-pics/workspace-connected.webp) / ![](../../reference-pics/server-connected.webp) ) is shown next to the uppermost entry of this Workspace. When the local working copy of a project is opened but the Workspace where the project resides is not connected, a grayed-out Workspace icon ( ![](../../reference-pics/workspace_nc.webp) / ![](../../reference-pics/server_nc.webp) ) will appear.
A Workspace project can also be shared with you without inviting you to the team of the Workspace where this project resides. A project that has been opened from shared access is indicated by an associated **Shared with me** label with the icon next to it.
If a project was [shared with you](/documentation/altium-designer/sharing-design) so you can only view it, the **View Only** label will be shown next to the project entry in the panel to indicate this – [show example](../../reference-pics/Pnl_Projects_ViewOnly_AD22_9.webp) .
Local projects are listed under the entry of the project group ( ![](../../reference-pics/ProjectGroup_x2.webp) `*.DsnWrk` ) – either the default one ( `Project Group 1.DsnWrk` ), or one you have created or opened.
To access the context menu regarding your currently connected Workspace, right-click on your Workspace name or click the ![](../../reference-pics/Pnl_Projects_DotDotDot.webp) control at its far right. These commands include:
Open Project – opens the Open Project dialog .
Create Project – opens the Create Project dialog .
Show in Explorer – opens the Explorer panel .
Show in Web Browser – opens the Projects page of the Workspace's browser interface in your default browser.
Sign out – signs you out of the Workspace.
Sign in – signs you in to the Workspace. This command is available provided that you have at least one Workspace item (e.g., project) opened in the Projects panel and you are currently disconnected from the Workspace where this item resides.
You must be connected to a Workspace to access these commands. When signed out of a Workspace, right-click the Workspace you want to connect to, and click the **Sign In** command.
To open the *Web Viewer* of a Workspace project listed in the *Projects* panel, right-click its entry and select the **Show in Web Browser** command or choose the **Project » Show In Web Browser** command from the main menus. To show the project in the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , select the **Show in Explorer** command or choose the **Project » Show In Explorer** command from the main menus.
The **Assembly** view of the *Web Viewer* for the active Workspace project can be accessed using the **Project » Assembly Assistant** command from the main menus.
To work with Workspace design projects, the **VCS Provider - Git** software extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
### Project Documents Tree
When you open an existing project or create a new one, its entry will appear in the *Projects* panel. Any existing documents that are part of a project (and any new ones that have been added) will appear under sub-folders according to their purpose and/or type. For example, the following common folders and content document types can appear under a project:
Source Documents – core design documents such as schematics, PCBs, etc.
Settings – provides various files used within the project, including Output Job Files, Harness Definitions Files, and Annotation Documents, among other pertinent files.
Libraries – local source library documents. Documents are further subdivided based on library type (e.g., schematic libraries, PCB libraries, etc.).
Documentation – additional documents that have been added to the project, of a type that is known by Altium Designer (e.g., text, PDF, etc.).
Other Documents – additional documents that have been added to the project, of a type that is not known by Altium Designer. These can be opened by Altium Designer if the owner application is known by Windows (e.g., Word documents, Excel spreadsheets, etc.).
Generated – documents generated as output. Documents are further subdivided based on type (e.g., BOM documents, text documents, etc.). As project output is generated, the corresponding sub-folders in the main tree will be created and become populated.
Components – this folder lists each component and the number of components in each group. Validate the project if this folder does not appear ( Project » Validate ). Components are grouped by the first letter in the designator by default - right-click on the entry for a component (or component grouping folder) and choose the Component Grouping command from the context menu to quickly access the Components Grouping controls for the Projects panel and change the style of grouping, or disable grouping, as required. See the Searching for Components and Nets in the Project Structure section of the Creating Circuit Connectivity in Your Schematics page to learn more.
Nets – this folder lists each net used in the project. Validate the project if this folder does not appear ( Project » Validate ). See the Searching for Components and Nets in the Project Structure section of the Creating Circuit Connectivity in Your Schematics page to learn more.
Documents that are stored in the project folder or a sub-folder of the project folder are associated in the project file using relative referencing. Documents that are stored in a different folder path are associated in the project file using absolute referencing. These documents include a small arrow in the bottom corner to indicate that they are linked to the project, as shown by the ![](../../reference-pics/Icon_LinkedDocument.webp) ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ file in the image above.
Note that when working with a Workspace project, it is recommended to store all documents associated with the project in the project folder or its sub-folder.
**Notes on working in the documents tree:**
Any documents that are independent of a project will appear as Free Documents and will appear under corresponding sub-folders. By right-clicking on a free document and choosing the Add to Project <ActiveProjectName> command from the context menu, you can add a currently open free document to the active project. Alternatively, you can drag and drop it onto the required project name, in the Projects panel.
Along with allowing multiple documents to be open for editing, the environment also supports multiple projects being open at the same time. These could be related or unrelated projects.
Documents in the Projects panel are automatically arranged in logical groups or 'folders', such as Source Documents (Schematic, PCB, etc.), Settings documents (Harness, Outjob, etc.,) and, in the case of a hierarchical design, top-level schematic documents. The documents within each folder group are displayed by default in the order they were added but can be dragged and dropped to a new order position within the group.
In the case of a new hierarchical design, the parent-child relationship between documents will be displayed in the panel. Note that the connectivity relationships cannot be defined by dragging and dropping schematic documents since the inter-sheet connections and design hierarchy are in fact defined by Sheet Symbols and Port definitions.
Right-click a project document sub-folder, whether expanded or closed, to access additional document management commands, such as opening, closing, or saving all documents within the focused project document sub-folder.
Documents can be transferred between projects in the panel by clicking and dragging. The document does not have to be dragged into the correct sub-folder; it will be placed correctly within the project structure automatically.
The keyboard shortcuts Up Arrow , Home , End , and Down Arrow can be used to display the previous, first, last, and next entry in the panel, respectively. Use the Right Arrow and Left Arrow keys to expand and collapse a top-level entry or its sub-folder, respectively.
To cross-probe from the selected component or net entry in the Projects panel, to that entity on the schematic or PCB document of the parent PCB design project, right-click on the entry and choose the Cross Probe to Schematic or Cross Probe to PCB command from the context menu.
To open an instance of Windows Explorer, at the location where a project document is stored, right-click its entry in the Projects panel and select the Explore command. For the document focused in the Projects panel, it can be done by clicking the control at the top of the panel.
## Project Options
An existing or newly created Project is associated with a range of Option settings that are specific to that project. These are stored in the project file ( `*.PrjPcb` , for example) and will vary depending on the type of project.
The option settings are configured in the [Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#options) , which can be accessed from **Project » Project Options** on the main menu or by right-clicking on the project name in the *Projects* panel and then selecting **Project Options** from the context menu. For the project focused in the *Projects* panel, the dialog can be accessed by clicking the ![](../../reference-pics/Project_Options_AD21.webp) control at the top of the panel.
Other project settings that are defined in other dialogs and then stored in the project file include:
Schematic annotation settings.
Output settings such as reports, print, Gerber, and so on. Note that these are the output settings accessed via the schematic or PCB editor menus, rather than the output settings defined in an OutJob document .
## Indicating Document Status
As you work with project documents in Altium Designer, the *Projects* panel provides a visual summary of which document files are modified or saved through status icons that are associated with each design document, and the main project file. This provides a quick visual summary of which documents are modified, saved, whether they are Workspace or local, and their version control status. The document icons and meanings are listed below.
### Open/Modified Status Icons
| [blank] | The document is closed. |
|---|---|
|  | Open – The document is open as a tabbed document in the design editor window. |
|  | Open/Modified – The document is open and has been modified (yet to be saved). A modified document is flagged by an asterisk suffix next to its entry in the Projects panel. A modified document also has an asterisk next to its name in its open document tab (or on the associated pop-up menu if documents are grouped). |
|  | The document file is open and locked by this instance of Altium Designer. |
|  | The document file is open and has been locked by another instance of Altium Designer. |
|  | The document is being edited by another user. This status condition is enabled by the Collaborators Visualization & Conflict Prevention feature. |
|  | The document being edited by another user is currently open in the editor. This status condition is enabled by the Collaborators Visualization & Conflict Prevention feature. |
|  | The document is missing ( learn more about missing documents ). |
A modified document or project that has yet to be saved locally is distinguished by an asterisk next to its entry in the
Projects
panel. Modified documents are also indicated by an asterisk inside their tab in the main editor window. When file locking is enabled (see
Data Management – File Locking
), the icons associated with documents in the panel indicate when a file is open, modified, open, and locked by this instance of Altium Designer, or open and locked by another instance of Altium software. Regardless of file locking, a modified document is indicated by an asterisk associated with its file name.
### Version Control Status Icons
The version control system essentially monitors and compares the document files in the working folder to their counterparts in the design repository. Altium Designer both requests and exchanges information with the version control system via its VCS interface, and responds to the comparative file status conditions accordingly. In practice, this manifests itself in the *Projects* file icons, through a range of VCS alerts, and by appropriate changes in the available file management commands.
Select the **History & Version Control » Refresh** option from the panel's right-click menu or select the **Project » History & Version Control » Refresh** command from the main menus (or press **F5** ) to refresh the current VCS status of each document entry. It compares the documents in the working folder to their counterparts in the design repository, refreshing the status of each document accordingly.
 
 
I
f
 
t
h
e
r
e
 
i
s
 
a
n
 
i
s
s
u
e
 
c
o
n
n
e
c
t
i
n
g
 
t
o
 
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
 
a
n
d
 
t
h
e
 
l
a
t
e
s
t
 
V
C
S
 
s
t
a
t
e
s
 
o
f
 
p
r
o
j
e
c
t
 
d
o
c
u
m
e
n
t
s
 
a
r
e
 
n
o
t
 
a
b
l
e
 
t
o
 
b
e
 
r
e
f
r
e
s
h
e
d
,
 
a
n
 
e
r
r
o
r
 
w
i
l
l
 
b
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
 
w
h
e
n
 
a
t
t
e
m
p
t
i
n
g
 
t
o
 
r
e
f
r
e
s
h
 
d
o
c
u
m
e
n
t
 
V
C
S
 
s
t
a
t
u
s
.
 
I
n
 
t
h
i
s
 
c
a
s
e
,
 
t
h
e
 
*
*
R
e
f
r
e
s
h
 
V
C
S
 
S
t
a
t
u
s
e
s
*
*
 
c
o
n
t
r
o
l
 
(
w
i
t
h
 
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
o
l
-
t
i
p
 
w
a
r
n
i
n
g
)
 
a
p
p
e
a
r
s
 
n
e
x
t
 
t
o
 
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
 
e
n
t
r
y
 
i
n
 
t
h
e
 
*
P
r
o
j
e
c
t
s
*
 
p
a
n
e
l
 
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
3
4
/
P
n
l
_
P
r
o
j
e
c
t
s
_
R
e
f
r
e
s
h
I
s
s
u
e
.
w
e
b
p
?
s
2
8
3
6
4
d
1
7
5
3
2
6
4
8
0
2
4
0
6
)
 
)
.
 
O
n
c
e
 
c
o
n
n
e
c
t
i
o
n
 
r
e
s
u
m
e
s
,
 
c
l
i
c
k
 
t
h
e
 
c
o
n
t
r
o
l
 
t
o
 
b
r
i
n
g
 
t
h
e
 
V
C
S
 
s
t
a
t
e
s
 
b
a
c
k
 
i
n
t
o
 
s
y
n
c
 
a
n
d
 
t
o
 
s
e
e
 
t
h
e
 
l
a
t
e
s
t
 
c
h
a
n
g
e
s
.
Hover over a VCS icon to see a definition of its meaning.
Click a VCS icon to receive more information on the VCS status of the document and access options to perform relevant actions.
The icons and their meaning are as follows:
| [blank] | N/A | The document is not under version control in a VCS repository. |
|---|---|---|
|  | No modification | The local copy of the document matches the document in the repository and is up to date. |
|  | Scheduled for Addition | A document has been added to version control but not yet Committed (checked in) to the VCS repository. |
|  | Modified | The local copy of the document has been modified and saved to the working folder. Commit the document to create a new revision in the repository. For a PCB document, you can also use the PCB CoDesign functionality to compare local changes with the latest commit in the Workspace using the Local Changes to Remote Document Version command from the History & Version Control » Compare To right-click menu of the Projects panel or the Projects » History & Version Control » Compare To main menu. |
|  | Out of date | The local copy of the document (in the working folder) is older than its counterpart in the repository and is therefore out of date. Use the Update Project From Server command from the History & Version Control right-click menu of the Projects panel or the Projects » History & Version Control main menu to retrieve the latest document from the Workspace. Note that saving a document in this state will create a conflict condition. When the project contains only documents in Out of date and No Modification states, you can also use the Update from Server control that appears next to the project name in the Projects panel to retrieve the latest documents of outdated documents from the Workspace – show image . |
|  | Conflict Prevention | Another user has committed the document before you have committed your own edited and locally saved version of that document. Use the Version Control Revert Local Changes command to discard local modifications for the project document. For a PCB document, you can also use the PCB CoDesign functionality to compare and merge changes. |
|  | Conflict Detected | When attempting to save a project to the Workspace when the project contains documents in the Conflict Prevention state, these documents will be in the Conflict Detected state. The Action Required information dialog will be presented, listing the conflicting document(s) that need resolution. Use the following commands from the History & Version Control » Resolve Conflict right-click menu of the Projects panel to resolve the conflict: Compare To Remote Version & Merge – use this command to resolve the conflict for a PCB document by comparing and merging changes using the PCB CoDesign functionality. Use Remote Version – use this command to resolve the conflict by updating the document with its latest revision from the Workspace. Keep Local Version – use this command to resolve the conflict by using the local version of the document. |
|  | Ahead of server (Git) | The document in the local working repository is newer than its counterpart in the remote Git repository. This occurs when a local document has been modified, saved and committed to the local repository, but not yet Pushed to the remote repository. |
|  | Scheduled for Deletion | The project document has been removed from version control and will be deleted from the VCS repository and database during the Version Control Commit process. This icon also appears when a document is missing from the local working folder (it has been deleted, renamed or moved), which is resolved by re-populating the folder from the repository with the Restore document from VCS command of the VCS context menu. |
|  | Merged | The PCB document has been merged with a newer revision from the repository using the PCB CoDesign functionality. Commit the project to the Workspace to save the merged PCB document to the Workspace's repository. |
The *Projects* panel's **History & Version Control** right-click menu for a document and the VCS context menu of a document in the **Out of date** , **Conflict Prevention** , or **Conflict Detected** state includes the **Open Remote Document Version** command that opens the latest document revisions from the Workspace in a new document tab.
For documents that have a graphical design space (schematic document, Draftsman document, etc.), a notification banner that shows the document's **Out of date** , **Conflict Prevention** , or **Conflict Detected** state and provides controls to perform appropriate actions is presented at the bottom of the design space ( ![](../../reference-pics/Draftsman_NotificationBanner_ConflictPrevention_AD24_5.webp?s51476d1742831254555) ). Note that the **Conflict Detected** notification banner shows the author and timestamp of the user who last modified that document, rather than the user who last saved the project to the Workspace.
For schematic and PCB documents in **Modified** , **Out of date** , **Conflict Prevention,** and **Conflict Detected** states, the VCS context menu includes a command to compare the local document with the latest document revisions in the Workspace using the Workspace's schematic comparison functionality for a schematic document or the [PCB CoDesign](/documentation/altium-designer/pcb/codesign) functionality for a PCB document.
## Change Project Document Order
Documents in the *Projects* panel are automatically arranged in logical groups or 'folders', such as Source documents (Schematic, PCB, etc.), Settings documents (Harness, Outjob, etc.,) and in the case of a hierarchical design, top-level schematic documents. The documents within each folder group are displayed, by default, in the order they were added, but can be dragged and dropped to a new order position within the group.
In the case of a new hierarchical design, the parent-child relationship between documents will be displayed in the *Projects* panel. Note that the connectivity relationships cannot be defined by dragging and dropping schematic documents since the inter-sheet connections and design hierarchy are in fact defined by Sheet Symbols and Port definitions.
► For more information about project hierarchy, see [Creating Connectivity](/documentation/altium-designer/schematic/creating-circuit-connectivity) and the **Net Identifier Scope** section in the [Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) tab of the *Project Options* dialog.
## Document Renaming
You can directly change the name of any of PCB project constituent design documents ( `*.PcbDoc` , `*.SchDoc` , etc.), the PCB project itself ( `*.PrjPcb` ) or the project group ( `*.DsnWrk` ) by using the **Rename** command – available from the right-click context menu for a project in the Projects panel – and the subsequent *Rename* dialog.
[![Examples of renaming a project and one of its design documents, locally from within Altium Designer. Those changes will be synchronized with the Workspace when you save and send the changes to that Workspace.](../../reference-pics/AD_RenameFile.webp)](../../reference-pics/AD_RenameFile.webp) Examples of renaming a project and one of its design documents, locally from within Altium Designer. Those changes will be synchronized with the Workspace when you save and send the changes to that Workspace.
Using the *Rename* dialog, you can change the case of characters in a name (e.g., renaming from `Myexamplepcb.PcbDoc` to `MyExamplePCB.PcbDoc` ).
Clicking **OK** without making a change to the current name will not cause any changes to be made (as though the **Cancel** button was clicked).
With renaming performed, save the changes to the Workspace using the **Save to Server** command (available from the same context menu for the project). File rename synchronization is maintained between the local working copy of the project and its counterpart in the Workspace. Additionally, when the project file name has been renamed and the project saved to the server, the Workspace automatically changes the managed project's Name parameter to match.
Conversely, when the name of a managed project is updated through the Workspace's browser interface, the change is propagated to Altium Designer when the project is next opened.
To edit the properties of an existing managed project in the Workspace, select its entry on the
Projects
page, click the
control above the listing of projects, and choose the
Edit
entry on the associated menu. Change the name for the project in the subsequent
Edit Project
window that appears.
When the updated project is opened in Altium Designer ( **File » Open Project** ), an initial dialog provides the option to align the local project file name with the new project Name, or force the server project Name to match the existing project file name.
[![Options available if you have renamed the project on the Workspace side.](../../reference-pics/AD_ProjectName-FileAlignment.webp)](../../reference-pics/AD_ProjectName-FileAlignment.webp) Options available if you have renamed the project on the Workspace side.
## Share Documents Between Projects
Because an Altium Designer project defines and saves links to stored document files, any number of projects can be created that link to those same document files.
While this may be a convenient way to re-use established design documents – say, including a standard power supply schematic in several projects – it is not recommended practice because a change in the document will affect all projects it is linked to. A far better approach for design reuse is to establish and apply **Managed Sheets** .
For more information about design document reuse and Managed Schematic Sheets, see the [Working with Managed Schematic Sheets](/documentation/altium-designer/schematic/design-reuse/workspace-managed-schematic-sheets) page.
## Managing Missing Documents
This feature is available when the `WSM.ManageMissingFiles` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
If a project document defined within the project file is not found within the project folder (for example, the document was removed from within Windows Explorer), it is considered missing. Upon opening a project containing a missing file, a corresponding notification will be shown in the *Messages* panel. The document entry will be grayed out and marked as missing with a distinguishing icon in the *Projects* panel.
![](../../reference-pics/Pnl_Projects_MissingDocuments_Icon_AD22_11.webp)
Associated commands are available that give you full control over handling missing documents. Use the right-click menu of a missing document in the *Projects* panel to remove the selected or all missing files from the project or to update the path to the file (i.e. to replace the missing file with a selected one). For a project under version control, you also can revert local modifications to restore a missing file from the project's VCS repository.
![](../../reference-pics/Pnl_Projects_MissingFiles_RC_AD22_11.webp)
When adding an existing file to the project using the **Add Existing to Project** command from the project entry's right-click menu and the name and the path of the file being added are the same as the name and the path of a missing file (which is possible when, for example, the missing file was added to the project folder after opening the project in Altium Designer), a confirmation dialog will open asking if you would like to replace the missing file with the selected one.
![](../../reference-pics/Pnl_Projects_MissingFile_ReplaceConfirmation_AD22_11.webp)
## Compare Local Documents with Commit or Release Data
For projects hosted by a Workspace, you can compare locally saved schematic, PCB and BOM documents with the data of a commit or release of this project. Commands for selecting a required data set with which the local documents should be compared can be chosen from the following locations:
The History & Version Control » Compare To right-click menu of the project document in the Projects panel .
The Compare button menu in the Save to Server dialog .
The control menu of the Local Changes tile of the Project History view .
| ❯ ❮ 1 Javascript ID: LocalCompare_AD24 |
|---|
When the Latest Commit or Latest Release command is selected, the project data comparison with those from the latest commit/release entry will start.
When the Select Document Version or Release command (from the Projects panel) or Select Commit or Release command (from the Save to Server dialog) is selected, the Document History or Project History view, respectively, will open for the selected document/project. Select the tile of a commit or release to compare the locally saved data with the data of this commit/release.
Once complete, the comparison results are presented in the Compare view, which opens as a new tab in your default browser.
To learn more about design data comparison features provided by the Workspace, see
Design Data Comparisons
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
## Clipboard Panel
The *Clipboard* panel is available when the `UI.PanelClipboard` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
To store and display copied objects that can be added (pasted) to Altium Designer documents at any stage, allowing for multiple copy/paste operations, the *Clipboard* panel can be used.
[![View and apply (paste) Clipboard panel content for all design data types.](../../reference-pics/ClipboardPanel_AD20_.webp)](../../reference-pics/ClipboardPanel_AD20_.webp) View and apply (paste) *Clipboard* panel content for all design data types.
**Clipboard Panel Contents and Use**
### Panel Contents
The *Clipboard* panel supports a variety of data formats depending on the origin and object type. It can be set to display either only objects copied or cut from within the Altium Designer environment, or the entire Windows clipboard (this setting is accessed through **Preferences** on the **System - General** page of the *Preferences* dialog). Note that not all data types are supported by each design editor (PCB editor, schematic editor, etc.).
The data types supported are:
Any design object copied or cut from a schematic-based (schematic/schematic library) or PCB-based (PCB/PCB library) document.
Uni-code text copied or cut from any text-based document (e.g., text file, scripting file, constraint file, Microsoft Word/Excel document, etc.).
Bitmap images created from 3D view modes for pasting into other applications.
Windows enhanced meta-file image formats (e.g., simple bitmap images/text cut/copied from Microsoft Word/Excel documents). This data type is supported in the PCB editor only.
### Panel Use
As objects or text are copied/cut; a matching entry will appear in the main list area of the panel in their native formats - that is, graphics or text.
[![](../../reference-pics/ClipboardPanel_Images_AD20.webp)](../../reference-pics/ClipboardPanel_Images_AD20.webp)
To paste an item into the active document in the design editor window, click on the item in the *Clipboard* panel. The nature of the paste depends on the object being pasted and the target document type as described below:
When pasting schematic-based or PCB-based objects into a document, the object will appear floating with the cursor. Position the object as required in the workspace and click to place.
When pasting text into a text-based document, the text will be placed at the current cursor position in the document.
Use the **Paste All** button at the top of the panel to paste all objects in the panel into the active document. Again, the nature of the paste depends on the target document:
The target document will only paste compatible objects to the document type. Each object in the panel will appear floating, in turn, on the cursor in the main design workspace. Place each object at the desired location and click to place.
When pasting into PCB documents, if the object is re-sizeable, handles will appear that can be dragged to resize. Right-click to enable the resizing and progress to the next pasting object.
When the target document is text-based, only text entries will be pasted. Each text entry in the panel will be pasted, in order, starting from the current position of the text cursor.
Right-click over an entry in the panel to open a context menu allowing you to either paste that entry or delete it.
![](../../reference-pics/PasteDelete_Clipboard_AD20.webp)
To delete all current entries from the panel, click the **Clear All** button.
### Notes
You can only paste objects from the panel if they are supported in the target document that is open (the active document) in the design editor window. For example, if you try to paste a schematic-based object into a text-based document, there is no result, and vice versa.
Text objects copied to the panel will appear as though they are unformatted. However, when pasted they will appear with the original formatting that existed before they were copied.
It is advisable to place the text cursor in the required position before pasting text from the panel into a text-based document.
When using Paste All to paste multiple text entries into a text-based document, the pasted text will, in effect, be concatenated - that is, each subsequent text entry is pasted immediately after the last.
Clipboard panel content is not persistent across design sessions. All content will be cleared when the software is closed and restarted.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.