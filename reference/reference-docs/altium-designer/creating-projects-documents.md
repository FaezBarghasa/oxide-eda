# Creating Projects and Documents

_Source: https://www.altium.com/documentation/altium-designer/creating-projects-documents_

The starting point for every design created in Altium Designer is a project. An Altium Designer project collects together a set of design documents whose output ultimately defines a single implementation of what you intend to create. For example, the schematics and PCB in a PCB project include the file set required to manufacture a printed circuit board. In contrast, the file set you output from a harness project is used to purchase and assemble a wiring harness, and the logical schematic and physical assembly files in a multi-board project output the file set to manufacture and assemble a complete product with multiple connected PCBs.
The project's set of design documents can be brought together from any accessible source, local to the machine or otherwise, the project file relating them together as a unified design. The software uses dynamic compilation to create and manage a unified data model of the project's components and their connectivity. This data model can then be used to propagate design changes between the design domains – for example, synchronizing to resolve differences between documents in the Schematic and PCB domains.
The project documents can be created and stored in your Altium Workspace, within your version control system, or locally as files on the available network.
The sections below describe how to create a new project and add design documents to an existing project.
## Creating a New Project Using the Create Project Dialog
A new project can be created within Altium Designer using the *Create Project* dialog ( **File » New » Project** ).
The
Create Project
dialog supports creating a new project in your connected Workspace, adding a new project to an existing external version control repository (with a working copy in your preferred location), and creating a new project in a specified folder on your local hard drive.
![](../../reference-pics/CreateProject_24_6.webp?VersionId=oWV9b5ld87cSA2Z1tGhJL5F8NkfY7dGZ)
1. In the **Locations** list, select the entry for your Workspace (it will appear with the name defined for it) – you must be actively connected to the Workspace to see this option in the listing. This will be the target server in which to store your new Workspace project. In a nutshell, project management is focused on securely storing and tracking changes throughout the design process, and ultimately, channeling the resulting design through to the creation of a physical item – such as an assembled PCB to be used in the final product. To meet these needs, Altium Designer provides a range of project management approaches that offer increasing levels of sophistication and capabilities, yet simplify the process from a designer's perspective. These range from local file-based storage and management, to local/remote Version Control System (VCS) storage approaches, and through to its advanced and recommended form where the management of design data is centered on the capabilities of a Workspace. A [connected Workspace](/documentation/altium-designer/workspace-access) and its internal VCS service hosts and manages Altium Designer projects, and also provides simplified VCS operations, inherent design collaboration capabilities, advanced design data sharing, history tracking, Lifecycle management, and much more. Projects that are integrated with a Workspace are accessed directly from Altium Designer, such as from the *Projects* panel, or from the Workspace itself through its browser-based interface. Thanks to the intelligence built into the services provided by a Workspace, tasks such as VCS operations are simplified and automated, and additional design collaboration features such as user access control (sharing), commenting and history are available directly from within Altium Designer. The end result is a robust and secure project storage format and location that can become the central point for collaborative project design. When connected to a Workspace with one or more active process definitions for the Project Creations process theme, the ability to create a new project throu cke_bookmark_552S cke_bookmark_552E gh the *Create Project* dialog is restricted to Local and VCS type projects only. Instead, the creation of Workspace-based projects comes under the control of active process definitions. Learn more about [Process-based Project Creation](/documentation/altium-designer/interactive-process-workflows/project-creation) .
2. In the **Project Type** list, choose the type of project you wish to create, and choose from the applicable templates available as required. The `<Empty>` entry will create a shell project with no initial source documents. Learn more about [Creating a Project Template](/documentation/altium-designer/creating-project-template) .
3. Enter a **Project Name** and, optionally, a project **Description** . The project name should start with and can contain A-Z, a-z, or 0-9. Underscores, dashes, and spaces are allowed, but the latter can only be used within the middle of the name (leading and trailing spaces will be ignored). You can not use the following words: `AUX` , `COM1` - `COM9` , `LPT1` - `LPT9` , `CON` , `NUL` , and `PRN` . In addition, the name cannot contain the following characters: `\ . / ? % * : | " < >` .
The *Create Project* dialog includes further options:
Check the **Version Control** option (the default) to impose all VCS capabilities on the project, such as history and advanced sharing capabilities. When unchecked, the project is stored in the Workspace and synchronized with the local copy – a 'mirrored' project in the [Simple Sync](/documentation/altium-designer/simple-sync) format. The **Version Control** option is available only when connected to an [Altium 365 Workspace](/documentation/altium-365/workspace) . When connected to an [Enterprise Server Workspace](/documentation/enterprise-server) , this option is effectively checked.
When creating a project of the PCB type, check the **Constraint Management** option to manage design constraints for this project using the [Constraint Manager](/documentation/altium-designer/sch-pcb/constraint-manager) . When the option is disabled, the [design rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) system will be used for this project. The **Constraint Management** option is enabled in the *Create Project* dialog by default when the `System.ConstraintManager` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When connected to an Enterprise Server Workspace, the **Repository** drop-down menu (if present) will list all design repositories managed through Workspace's [Version Control Service](/documentation/enterprise-server/local-version-control-service) , and which have been shared with you to use. Choose the repository in which to store the new project and its files – there is a single Git-based repository ( `Versioned Storage` ) available by default. If an SVN type repository is selected, an additional **Repository Folder** option is available for specifying or browsing to an alternative target folder within the repository itself. The **Repository** drop-down menu only presents if you have upgraded your Enterprise Server from a version or server product where use of SVN repositories was enabled. Alternatively, the Enterprise Server provides a single Git-based design repository for accommodating all of your Workspace design projects, and the **Repository** drop-down menu will not present in this case. SVN is not supported in the Altium On-Prem Enterprise Server starting from version 7.2. To avoid limitations of managing an SVN project, it is recommended that SVN projects be migrated to the Enterprise Server Workspace's built-in Git repository. This can be done prior to upgrading the server as described [here](/documentation/altium-designer/making-existing-project-available-in-workspace#moving_from_workspace_svn_to_git) . For more information about SVN retirement in the Altium On-Prem Enterprise Server, refer to the [SVN Discontinuation with Altium On-Prem Enterprise Server 7.2.1](https://www.altium.com/documentation/knowledge-base/altium-enterprise-server/svn-discontinuation-with-aes-721) Knowledge Base article.
Click the **Advanced** control to specify folder paths.
 
 
U
s
e
 
t
h
e
 
F
o
l
d
e
r
 
f
i
e
l
d
 
t
o
 
s
p
e
c
i
f
y
 
w
h
e
r
e
 
t
h
e
 
f
o
l
d
e
r
 
f
o
r
 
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
 
–
 
w
i
t
h
i
n
 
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
'
s
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
 
–
 
i
s
 
t
o
 
b
e
 
c
r
e
a
t
e
d
.
 
T
h
e
 
d
e
f
a
u
l
t
 
p
a
t
h
 
f
o
r
 
n
e
w
 
p
r
o
j
e
c
t
s
 
i
s
 
s
p
e
c
i
f
i
e
d
 
o
n
 
t
h
e
 
A
d
m
i
n
 
–
 
S
e
t
t
i
n
g
s
 
–
 
P
r
o
j
e
c
t
s
 
p
a
g
e
 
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
'
s
 
b
r
o
w
s
e
r
 
i
n
t
e
r
f
a
c
e
 
(
b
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
i
s
 
w
i
l
l
 
b
e
 
P
r
o
j
e
c
t
s
\
<
P
r
o
j
e
c
t
N
a
m
e
>
 
)
.
 
C
l
i
c
k
 
t
h
e
 
b
u
t
t
o
n
 
t
o
 
b
r
o
w
s
e
 
t
o
 
a
n
d
 
s
e
l
e
c
t
 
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
.
 
I
f
 
t
h
e
 
u
s
e
r
 
t
h
a
t
 
c
r
e
a
t
e
s
 
a
 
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
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
w
r
i
t
e
 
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
 
t
o
 
t
h
e
 
d
e
f
a
u
l
t
 
p
r
o
j
e
c
t
 
f
o
l
d
e
r
,
 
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
 
c
r
e
a
t
e
 
a
 
u
s
e
r
-
s
p
e
c
i
f
i
c
 
*
P
e
r
s
o
n
a
l
 
F
o
l
d
e
r
*
 
s
t
r
u
c
t
u
r
e
 
f
o
r
 
s
t
o
r
i
n
g
 
t
h
e
 
n
e
w
 
p
r
o
j
e
c
t
.
 
T
h
i
s
 
a
p
p
e
a
r
s
 
a
s
 
a
 
t
o
p
-
l
e
v
e
l
 
f
o
l
d
e
r
 
b
a
s
e
d
 
o
n
 
t
h
e
 
m
e
m
b
e
r
’
s
 
e
m
a
i
l
 
a
d
d
r
e
s
s
 
(
f
o
r
 
a
n
 
A
l
t
i
u
m
 
3
6
5
 
W
o
r
k
s
p
a
c
e
)
 
o
r
 
u
s
e
r
n
a
m
e
 
(
f
o
r
 
a
n
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
W
o
r
k
s
p
a
c
e
)
,
 
w
i
t
h
 
a
 
*
*
M
y
 
P
r
o
j
e
c
t
s
*
*
 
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
 
t
h
a
t
 
s
t
o
r
e
s
 
t
h
a
t
 
u
s
e
r
’
s
 
p
r
o
j
e
c
t
s
.
 
T
h
e
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
/
h
i
e
r
a
r
c
h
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
 
o
n
l
y
 
t
o
 
t
h
e
 
s
i
g
n
e
d
-
i
n
 
u
s
e
r
 
a
n
d
 
a
d
m
i
n
i
s
t
r
a
t
o
r
s
 
–
 
i
t
 
i
s
 
n
o
t
 
v
i
s
i
b
l
e
 
t
o
 
o
t
h
e
r
 
u
s
e
r
s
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
 
*
M
a
n
a
g
i
n
g
 
P
r
o
j
e
c
t
 
C
r
e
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
*
 
(
 
[
A
l
t
i
u
m
 
3
6
5
 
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
3
6
5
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
c
o
n
t
e
n
t
-
s
t
r
u
c
t
u
r
e
-
a
c
c
e
s
s
#
m
a
n
a
g
i
n
g
_
p
r
o
j
e
c
t
_
c
r
e
a
t
i
o
n
_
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
 
,
 
[
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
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
e
n
t
e
r
p
r
i
s
e
-
s
e
r
v
e
r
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
c
o
n
t
e
n
t
-
s
t
r
u
c
t
u
r
e
-
a
c
c
e
s
s
#
m
a
n
a
g
i
n
g
_
p
r
o
j
e
c
t
_
c
r
e
a
t
i
o
n
_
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
 
 
U
s
e
 
t
h
e
 
L
o
c
a
l
 
S
t
o
r
a
g
e
 
f
i
e
l
d
 
t
o
 
s
p
e
c
i
f
y
 
w
h
e
r
e
 
t
h
e
 
l
o
c
a
l
 
v
e
r
s
i
o
n
 
o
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
 
w
i
l
l
 
b
e
 
s
t
o
r
e
d
 
o
n
 
y
o
u
r
 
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
 
T
h
e
 
d
e
f
a
u
l
t
 
l
o
c
a
t
i
o
n
 
i
s
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
S
y
s
t
e
m
 
–
 
D
e
f
a
u
l
t
 
L
o
c
a
t
i
o
n
s
 
p
a
g
e
 
o
f
 
t
h
e
 
P
r
e
f
e
r
e
n
c
e
s
 
d
i
a
l
o
g
.
 
C
l
i
c
k
 
t
h
e
 
b
u
t
t
o
n
 
t
o
 
b
r
o
w
s
e
 
t
o
 
a
n
d
 
s
e
l
e
c
t
 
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
 
f
o
l
d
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
,
 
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
.
 
T
h
i
s
 
i
s
 
t
h
e
 
'
w
o
r
k
i
n
g
'
 
f
o
l
d
e
r
 
f
o
r
 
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
 
a
n
d
 
t
h
e
 
l
o
c
a
l
 
G
i
t
 
r
e
p
o
s
i
t
o
r
y
 
i
t
 
i
s
 
c
o
m
m
i
t
t
e
d
 
t
o
.
 
T
h
e
 
p
r
o
j
e
c
t
 
i
s
 
u
l
t
i
m
a
t
e
l
y
,
 
o
r
 
a
t
 
t
h
e
 
t
i
m
e
 
o
f
 
c
o
m
m
i
t
t
a
l
,
 
p
u
s
h
e
d
 
t
o
 
t
h
e
 
c
e
n
t
r
a
l
i
z
e
d
 
d
e
s
i
g
n
 
r
e
p
o
s
i
t
o
r
y
 
i
n
 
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
 
(
 
V
e
r
s
i
o
n
e
d
 
S
t
o
r
a
g
e
 
)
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
 
r
e
m
o
t
e
 
G
i
t
 
r
e
p
o
s
i
t
o
r
y
.
Use the **Parameters** list area to add or remove custom Name/Value parameter pairs that are associated with the project and saved in the Workspace. Use the ![](../../reference-pics/ADWMP_Addbutton.webp?VersionId=9LaZuPTknUvoVvrF4ZQk5BVDIkB4dg9l) button to add a new parameter Name-Value pairing to the list or the ![](../../reference-pics/Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp?VersionId=sA_NkyxU4mCZsURPW1tdBYNXXdrrNPEY) button to remove a selected pairing. The Name and Value fields allow a maximum of 255 characters. When creating a Workspace project, these Workspace project parameters are saved in the Workspace with the new project as Workspace-side project-level parameters. When a project template is selected in the **Project Type** list of the dialog, the **Parameters** list area will be loaded with parameters from this template. If required, you can change these parameters (names and/or values) or remove them. When creating a Workspace project, a parameter from the selected template will be saved as a design-side project-level parameter if the parameter name has not been changed. Otherwise, it will be saved as a Workspace-side project-level parameter. Workspace-side project-level parameters can be edited within the Workspace. By contrast, design-side parameters are saved in the project file ( `*.PrjPcb` ), and can be edited in Altium Designer. Project-level parameters of both types can be viewed on the [Parameters](/documentation/altium-designer/accessing-defining-managing-project-options#parameters) tab of the *Project Options* dialog ( **Project » Project Options** ) and may be used as [Special Strings](/documentation/altium-designer/schematic/text-objects#special_strings) in Altium Designer.
With the project defined as required, click the ![](../../reference-pics/ADWMP_Createbutton.webp?VersionId=mfPvWSu_i7ab.cFFhnW7QiRQ34y03bTm) button. The new project structure will be created in the specified local and Workspace folders. The project will be opened in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) , which will reflect the fully synchronized state that exists between the files in the remote design repository (in the Workspace) and the local (working copy) repository – as indicated by the associated ![](../../reference-pics/vcs_normal.webp?VersionId=bIk_PEt4dts7ZyOerGxRo5m3IYWaPpg9) icons. If created with the **Version Control** option unchecked (available in an Altium 365 Workspace only), the mirrored project will be shown in the *Projects* panel with an associated ![](../../reference-pics/AD-Ico_SyncOK.webp?VersionId=89MsT5S5bVMU7MRefKbY22b_IedvTVTZ) icon.
![The newly created project committed to the Versioned Storage design repository in the Workspace.](../../reference-pics/AD-Pnl_ProjectUnderVCS.webp?VersionId=kpkNW1Yh.pOM9hT0tR7llUcOdm.NKujD) The newly created project committed to the `Versioned Storage` design repository in the Workspace.
Alternatively, if the new project has *not* been assigned a template with constituent documents, the project file ( `*.PrjPcb` ) and therefore, the structure of the project only will be created. The project is then opened in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) , which will show it as being `Scheduled for addition` , denoted by the associated ![](../../reference-pics/vcs_add.webp?VersionId=Y_HPCphG3Uumkr715g7bxMIaXl5J8OGt) icon. At this point you can add documents to the project, or simply save the structure to the Workspace in its current shell state. To do so, click the **Save to Server** control associated with the project entry in the *Projects* panel – also available from the right-click context menu, and from the main **File** menu. In the following [Save to Server dialog](/documentation/altium-designer/saving-projects-documents#save_project) , select/deselect files for inclusion, add an optional **Comment** , and then confirm the save process with the ![](../../reference-pics/ACP-But_OK.webp?VersionId=JO5xbOwV5bm3ueZc_vACgrlxjcdeaQWd) button. Once the project is added to the server, the *Projects* panel will reflect the fully synchronized state that exists between the files in the server repository and the local working copy, as indicated by the ![](../../reference-pics/vcs_normal.webp?VersionId=bIk_PEt4dts7ZyOerGxRo5m3IYWaPpg9) icons.
The project will appear in the *Projects* panel under an entry for the target Workspace, reflecting the name of that Workspace.
In addition, an entry for the project will appear on the **Projects** page of the Workspace's browser interface.
The project will initially be shared for Read/Write access with the designer who created it (Owner), and all Administrators for the Workspace. See [Sharing a Design](/documentation/altium-designer/sharing-design) for more information on configuring project access permissions.
A new project also can be created directly in a Workspace through its browser interface on the designs page (select **Projects** ), and subsequently opened for editing and addition in Altium Designer.
Along with the project file ( `*.PrjPcb` ), the project structure file ( `*.PrjPCBStructure` ) is created. This file contains information about the project hierarchy whether it is flat or hierarchical. This file is regenerated upon the dynamic compilation of the project (when a project document opens).
The *Create Project* dialog can also be accessed by right-clicking on the Workspace entry within the *Projects* panel and choosing the **Create Project** command from the menu.
## Copying a Project
To copy a Workspace project from within Altium Designer, right-click on the entry for the project in the *Projects* panel and choose the **Make a copy** command from the context menu. Use the *Create Project Copy* dialog to determine the **Project Name** (by default, this will be the original project name with the suffix `- Copy` ), **Description** (which is not pre-populated), the **Folder** path (within the Workspace), and the **Local Storage** path (to the working copy).
No special permissions are required to copy a project. The copied project is an exact copy of the original Workspace project and has the same editing properties with no restrictions, i.e., you cannot create a 'read-only' project. Also note that the copied project will be made in the same design repository as the original, i.e. you cannot change this as part of the copying process.
The Workspace
Folder
will, by default, be the same folder in which the original project is stored. Click
to open the
Choose Folder
dialog (a trimmed-down version of the
Explorer
panel) to change folder as required. The
Local Storage
will, by default, be set to use the location defined on the
System - Default Locations
page of the
Preferences
dialog. Click
to open a standard Windows dialog with which to change this location as required.
[![Copy a Workspace project from within Altium Designer.](../../reference-pics/CreateProjectCopy_24_7.webp?VersionId=zd.OdOu.NSQ3SRTsQb86ajOy7dOYEWuI)](../../reference-pics/CreateProjectCopy_24_7.webp?VersionId=zd.OdOu.NSQ3SRTsQb86ajOy7dOYEWuI)
Copy a Workspace project from within Altium Designer.
Each time you copy the project, a
Project Copied
event tile will be added to the timeline of the copied project's history. Also, the
Project Created
tile of the project copy will include a link to the original project. Learn more about
Project History
.
You can copy an existing Workspace project from the
Open Project dialog
. Select the project within your connected Workspace, then click on the
Open Project As Copy
control at the bottom of the right-hand
Information
pane. In addition, when browsing the project through Altium Designer's
Explorer
panel – configured in its default
Project View
rather than
Classic View
– the project can be copied by clicking the
Copy
button at the top-right of the panel.
You can only copy a Workspace project that has been opened from the currently connected Altium Workspace. If Altium Designer is not currently connected to the project's Workspace, or the project is not a Workspace project, the
Make a copy
command will not be available in the right-click menu.
## Adding and Removing a Design Document
Once a project is established design documents can be added, edited or removed from the active project. The simplest way to add new design documents to a project is to right-click on the project name in the *Projects* panel and select **Add New to Project** from the context menu options. Alternatively, choose the required document type from the **Project » Add New to Project** sub-menu of the main menus to add a new document to the active project.
If the chosen document type can have defaults specified on the Data Management - Templates of the Preferences dialog, the chosen document type will be created using that default as a template.
The document is initially unsaved.
[![Add a specific or another type of document to a project.](../../reference-pics/AddExistingtoProject_24_7.webp?VersionId=YfZsdv1_CTsx72KHVYlIICY1LWg3xydr)](../../reference-pics/AddExistingtoProject_24_7.webp?VersionId=YfZsdv1_CTsx72KHVYlIICY1LWg3xydr)
Add a specific or another type of document to a project.
Other types of project-relevant documents can also be added to a project, such as text files, PDFs, spreadsheets, etc. To do so, use the **Add Existing to Project** option (or the **Project » Add Existing to Project** command from the main menu of the active document's editor) and set the **File Type** drop-down list in the *Choose Document to Add* browser dialog to **All Files (*.*)** so all file types can be accessed.
Design projects are not limited to only containing files that have been created by Altium Designer - just about any document can be included in a project. When the document is accessed from within Altium Designer, the system will attempt to determine the corresponding authoring/viewing tool based on the file's extension and settings in the Windows registry. Assuming a match can be found, Altium Designer will then launch the associated editor, either within its own editing environment or as a separate application. This means that you can include all manner of test, documentation, background, and specification documents with your design projects, and have the confidence that wherever the design project goes, all the supporting documentation will travel with it.
When adding existing documents to an Altium 365 Workspace project, note that there is a limitation for
zip
,
7z
and
rar
files larger than 256 MB. Projects containing such files cannot be saved to the Workspace – you will receive a Git Error. Refer to the
How to fix project data after Git Error with status code 471
Knowledge Base article to learn how to fix this issue.
To remove a document from the project structure, right-click on its name in the *Projects* panel and select the **Remove from Project** menu option or choose the **Project » Exclude from Project** command from the main menus. You will be prompted to choose:
Delete File – to permanently remove the source document file itself.
**Exclude from Project** – to remove the project's link to that document (and not delete the source document file itself). If it is currently open in the design editor window, it will be removed from its parent project but remain open in the panel as a free document. If, however, it is not currently open in the design space, removal will effectively close it. [![](../../reference-pics/Dlg_RemoveFromProject_AD22.webp?VersionId=eSHP2ie6qHTVDeihtqQIZQpfyu77UHwc)](../../reference-pics/Dlg_RemoveFromProject_AD22.webp?VersionId=eSHP2ie6qHTVDeihtqQIZQpfyu77UHwc)
You can also remove all documents within the focused category (sub-folder) from their parent project by right-clicking on the entry for the required category and choosing the
Remove All
command, from the context menu.
## Removing a Project
For local projects, removing a project is a case of deleting files from your hard drive. Open the project folder in Windows Explorer and delete its content.
To quickly open an instance of Windows Explorer at the location where the project is stored, right-click the project's entry in the
Projects
panel and select the
Explore
command.
For Workspace projects (and other Workspace content such as components and released data), flexible functionality is available for removing directly from within Altium Designer, from the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) . Operating as a 'soft delete', the removal process provides increased options and information as you proceed, including relevant links to source items for review purposes. In the Workspace, deleted content is moved to a dedicated *Trash* location, where it can be retrieved or completely removed from the **Trash** page of the Workspace's browser interface.
For a Project, only the owner or an administrator can permanently delete or restore from the
Trash
.
To soft-delete a Workspace project, navigate to the project folder in the *Explorer* panel, right-click its entry and select the **Delete Folder** command from the context menu. Confirm the deletion in the *Confirm Delete* dialog that appears. If the project contains released data, another confirmation dialog will open, notifying you about the fact that this data will be deleted as well. Click **Delete** to proceed.
To quickly open the *Explorer* panel with the project folder selected, right-click the project's entry in the *Projects* panel and select the **Show in Explorer** command.
[![Soft delete in action. Here, a project is being deleted, along with its related release (if manufacturing packages had been created from any releases, those would also be deleted).](../../reference-pics/Pnl_Explorer_Project_SoftDelete.webp?s99594d1747400971787)](../../reference-pics/Pnl_Explorer_Project_SoftDelete.webp?s99594d1747400971787)
Soft delete in action. Here, a project is being deleted, along with its related release (if manufacturing packages had been created from any releases, those would also be deleted).
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.