# Data Management Preferences

_Source: https://www.altium.com/documentation/altium-designer/preferences/data-management_

The pages in the **Data Management** category of the *Preferences* dialog provide access to preferences relating to data management features and functionality.
## Version Control
The **Data Management – Version Control** page of the *Preferences* dialog allows you to set up version control options. **SVN - Subversion** is built-in and is, therefore, installed by default. This extension delivers the implementation of version control functionality through the use of SharpSVN. This implementation has full support for Unicode (multi-byte) characters in file names. As an example, this allows you to add files to your SVN VCS repository that include Russian characters in their names.
[![The Data Management – Version Control page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_VersionControl_AD23.webp?VersionId=RAtdL4xSb6vLsPnv_C7YPTOLnV4iElV4)](../../../reference-pics/Prefs_DataManagement_VersionControl_AD23.webp?VersionId=RAtdL4xSb6vLsPnv_C7YPTOLnV4iElV4)
The **Data Management – Version Control** page of the *Preferences* dialog
##### Providers
Provider - lists the version control providers available.
Enabled - check to enable SVN - Subversion to enable the default provider.
##### SVN version control provider, which supports Unicode file name
**Choose the SVN Version format for your local working copy when checking out new projects from all design repositories** - select the desired SVN version working copy format.
If a format other than 1.9 is selected, the working copy format should be used for checkout of new projects only. For example, if you already have a project using the 1.9 version and the 1.7 version is selected, you might encounter problems with your working copy.
## Design Repositories
The **Data Management – Design Repositories** page of the *Preferences* dialog allows you to create or connect to a design repository.
[![The Data Management – Design Repositories page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_DesignRepositories_AD23.webp?VersionId=ddh8zaHLH1zFgoVFpno0.E7sXyaCal5J)](../../../reference-pics/Prefs_DataManagement_DesignRepositories_AD23.webp?VersionId=ddh8zaHLH1zFgoVFpno0.E7sXyaCal5J)
The **Data Management – Design Repositories** page of the *Preferences* dialog
##### Design Repositories
A design repository is a version control system that contains your team's design document.
Design Repository List - displays all the current available design repositories.
Create New - use to create a new design repository.
Connect to - use to connect to an existing design repository.
Properties - click to open a dialog in which you can edit the selected design repository's properties.
Remove - click to remove the selected design repository.
After successful migration of an external VCS project to the Altium 365 Workspace, the link to the external repository is removed automatically. If the project has been made available in the Altium 365 Workspace using a previous version of Altium Designer, an entry for the repository can appear on the **Data Management - Design Repositories** page of the *Preferences* dialog. If you are an administrator of the Workspace, and the repository has no reference to a Workspace project, the repository can be removed from the Workspace by selecting its entry and clicking the **Remove** button. Note that if a project has been soft deleted (i.e., moved to Trash), it must be deleted permanently so the repository referencing it can be removed. The Workspace's **Versioned Storage** repository cannot be removed.
## Servers
The **Data Management – Servers** page of the *Preferences* dialog includes controls to configure current Workspace usage and project release options.
[![The Data Management – Servers page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_Servers_AD23.webp?VersionId=8W3SFnExacRAXb2kAvoWLoIyq3eSSK5R)](../../../reference-pics/Prefs_DataManagement_Servers_AD23.webp?VersionId=8W3SFnExacRAXb2kAvoWLoIyq3eSSK5R)
The **Data Management – Servers** page of the *Preferences* dialog
| Servers |
|---|
| Active | This region displays information for the currently active connected Workspace. Off/On – click to toggle between connecting and disconnecting to/from the Workspace. When Off is selected, a confirmation dialog opens to confirm your decision to disconnect from the Workspace. Clicking Yes in the confirmation dialog will immediately disconnect you from the Workspace. In order to reconnect to the Workspace, use the Sign In command in the upper-right corner of the design space as stated in this region of the dialog. Active – shows that the Workspace that is currently active. Properties – click to access a drop-down to access the properties edit commands. Server configuration – click to access the Workspace's browser interface in your default browser. If you are an Administrator for the Workspace, you will be taken to the Admin – Settings page of the browser interface. Lifecycles – click to open the Edit Lifecycle Definitions dialog in which you can manage the lifecycle definitions for the Workspace. Naming schemes – click to open the Edit Revision Naming Schemes dialog in which you can manage the defined revision naming schemes for the Workspace. Operations – click to open the Edit Operation Permissions dialog in which you can define and manage global operation permissions for the Workspace. Dictionaries – click to access the Settings – Vault – Dictionaries page of the Workspace's browser interface in which a Workspace administrator can manage the Workspace's dictionaries (custom component parameter types with several defined values). The dictionaries can then be used when defining a component template: learn more . Note that only administrators of the connected Workspace can manage dictionaries. As such, the Dictionaries option is only available for administrator users. Connection – click to open the Connection Properties dialog to configure your connection to the Workspace. The Connection Properties dialog when connected to an Altium 365 Workspace The Connection Properties dialog when connected to an Enterprise Server Workspace When connected to an Enterprise Server Workspace, enter the address for the Workspace. The format is: <ComputerName>:<PortNumber> (or localhost:9780 if accessed from the same machine on which the Enterprise Server is installed), along with your login credentials. If you want to use your Windows login credentials, enable the Use Windows Session Credentials option (the User Name field will present your Windows user name). If you are will be frequently using the Workspace, it is a good idea to enable the Automatically sign in after start option as well, so that you connect to it automatically after launching Altium Designer. If you have environment configurations defined as part of your Workspace, you can elect to use a specific configuration (as applicable and available to you) using the Use the following configuration option and drop-down field. |
| Known Servers | Click to open drop-down information for any available (yet not currently active) Workspaces. Off/On – click to toggle between connecting and disconnecting to/from the Workspace. When Off is selected, a confirmation dialog opens to confirm your decision to disconnect from the Workspace. Clicking Yes in the confirmation dialog will immediately disconnect you from the Workspace. In order to reconnect to the Workspace, use the Sign In command in the upper-right corner of the design space as stated in this region of the dialog. Connected / Disconnected – when Connected is displayed, you are connected to this Workspace but it is not currently the active Workspace. When Disconnected is displayed, you are not connected to this Workspace. Properties – click to access a drop-down to access the properties edit commands. Server configuration – click to access the Workspace's browser interface in your default browser. If you are an Administrator for the Workspace you will be taken to the Admin – Settings page of the browser interface. Dictionaries – click to access the Settings – Vault – Dictionaries page of the Workspace's browser interface. Connection – click to open the Connection Properties dialog (detailed above) to configure your connection to an Enterprise Server Workspace. |
| Automatically connect Altium Content Vault | Enable to automatically connect to the Altium Content Vault. |
| Clear Cache | Click to delete any locally-cached component data that has been retrieved from a Workspace. After clearing the cache and restarting Altium Designer, cached components from the Workspace library will not be available for use from the Components panel. Refer to the Searching for & Placing Components page to learn more about component data caching. |
| Project Release |
|---|
| Folder for temporary files storage during release generation | Automatically (in system %temp% folder) – select to automatically generate a folder for file storage during release. Manually – select to manually generate a folder for file storage during release. When enabled, use the browse icon to search for and select the desired folder. Delete contents after exiting release mode – enable to delete the contents of the folder after completing release. Prepend revision HRID to file names – add revision prefixes to file names. |
## Publishing Destinations
The **Data Management – Publishing Destinations** page of the *Preferences* dialog provides controls to set up publishing destinations or storage spaces where data can be published. Publishing Destinations offer you the ability to publish release data for a revision of a PCB Fabrication Data Item, PCB Assembly Data Item, or PCB Project Design Item, directly from a Workspace, or Output Job, to storage space – such as Box.com, Amazon S3, an FTP server, or a simple folder location on a shared network.
[![The Data Management – Publishing Destinations page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_PublishingDestinations_AD23.webp?VersionId=EIhF5qHb.Px4WiKOIzZIDBycmfmdK3AI)](../../../reference-pics/Prefs_DataManagement_PublishingDestinations_AD23.webp?VersionId=EIhF5qHb.Px4WiKOIzZIDBycmfmdK3AI)
The **Data Management – Publishing Destinations** page of the *Preferences* dialog
The
Data Management – Publishing Destinations
page enables you to host generated release data securely, while providing access to it on a global scale. For more information, see
Working with Publishing Destinations
.
##### Publishing Destinations
Publishing Destinations List – lists the name, type, and status of any existing Publishing Destinations. Double-click on an entry to open the Edit Connection dialog for that publishing destination.
Add Destination – click to select one of the following options:
 
 
A
m
a
z
o
n
 
S
3
 
–
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
A
d
d
 
A
m
a
z
o
n
 
S
3
 
P
u
b
l
i
s
h
i
n
g
 
D
e
s
t
i
n
a
t
i
o
n
 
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
 
e
n
t
e
r
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
t
h
e
i
r
 
A
m
a
z
o
n
 
W
e
b
 
S
e
r
v
i
c
e
s
 
A
c
c
o
u
n
t
 
i
n
 
o
r
d
e
r
 
t
o
 
s
e
t
 
t
h
e
 
a
c
c
o
u
n
t
 
a
s
 
a
 
p
u
b
l
i
s
h
i
n
g
 
d
e
s
t
i
n
a
t
i
o
n
.
 
 
B
o
x
.
c
o
m
 
–
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
A
d
d
 
B
o
x
.
c
o
m
 
P
u
b
l
i
s
h
i
n
g
 
D
e
s
t
i
n
a
t
i
o
n
 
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
 
e
n
t
e
r
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
a
n
 
e
x
i
s
t
i
n
g
 
B
o
x
.
c
o
m
 
a
c
c
o
u
n
t
 
f
o
r
 
u
s
e
 
w
i
t
h
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
 
a
s
 
a
 
p
u
b
l
i
s
h
i
n
g
 
d
e
s
t
i
n
a
t
i
o
n
.
 
 
F
o
l
d
e
r
 
–
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
A
d
d
 
F
o
l
d
e
r
 
P
u
b
l
i
s
h
i
n
g
 
D
e
s
t
i
n
a
t
i
o
n
 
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
 
e
n
t
e
r
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
a
 
n
e
w
 
o
r
 
e
x
i
s
t
i
n
g
 
r
o
o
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
 
t
o
 
b
e
 
u
s
e
d
 
a
s
 
a
 
p
u
b
l
i
s
h
i
n
g
 
d
e
s
t
i
n
a
t
i
o
n
.
 
 
F
T
P
 
–
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
A
d
d
 
F
T
P
 
P
u
b
l
i
s
h
i
n
g
 
D
e
s
t
i
n
a
t
i
o
n
 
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
 
e
n
t
e
r
 
i
n
f
o
r
m
a
t
i
o
n
 
f
o
r
 
a
n
 
F
T
P
 
s
e
r
v
e
r
 
t
o
 
b
e
 
u
s
e
d
 
a
s
 
a
 
p
u
b
l
i
s
h
i
n
g
 
d
e
s
t
i
n
a
t
i
o
n
.
Edit Connection – select a publishing destination from the table then click this button to edit information for that entry in the Edit Connection dialog.
Remove – select an entry from the publishing destination table then click this button to remove that entry. Only one entry can be removed at a time.
The
Publishing
option on the
System – Network Activity page
of the
Preferences
dialog allows you to disable access to specified Box.com, Amazon S3 and FTP server Publishing Destinations when working offline.
## Backup
The **Data Management – Backup** page of the *Preferences* dialog provides controls to set up data backup location and frequency. The Auto Save feature saves a copy of every open document that has been modified but not saved (indicated by the ***** symbol on the document Tab). Note that a copy of the document is saved, not the actual open file, which will continue to display the modified document flag ( ***** symbol) until you initiate a Save. A new recovery file is created only when the document has been modified since the last Auto Save event.
![The Data Management – Backup page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_Backup_AD26.webp?s11940d1759752119441)
The **Data Management – Backup** page of the *Preferences* dialog
##### Auto Save
Auto save every - check this option to enable the auto save function. Use the associated Minutes control to set the desired backup interval.
Number of versions to keep - enter or scroll to the maximum number of versions you want to keep. You can only access previous versions up to the number entered. Other versions are overwritten.
Path - this displays the path location where the files will be saved. Click to open a dialog in which you can search for the desired location to save the files.
For a default installation, the Path for the Auto Save feature will be: *Altium Designer Develop / Altium Designer Agile:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <Solution> <GUID>\Recovery` *Altium Designer:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <GUID>\Recovery`
The software also includes a separate Local History feature that saves a copy of the previous version, each time a document is saved. Learn more about Local History .
## File Locking
The **Data Management – File Locking** page of the *Preferences* dialog includes controls related to file locking.
![The Data Management – File Locking page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_FileLocking_AD26.webp?s18328d1759751844193)
The **Data Management – File Locking** page of the *Preferences* dialog
Note that file locking managed by these settings is applicable only to the same local files opened in different instances of Altium Designer. For Workspace projects (hosted in a connected Workspace), the Conflict Prevention feature is available to control concurrent document access and editing in real-time. Refer to [Collaborators Visualization & Conflict Prevention](/documentation/altium-designer/collaborators-visualization-conflict-prevention) to learn more.
| Options |
|---|
| Enable File Locking | When enabled, the current Altium Designer instance will try to acquire ownership of files while they are open. In the Projects panel , this state is indicated by a lock icon ( ) associated with each open file. If any of the files are simultaneously opened by another instance of Altium Designer, they will be associated with a red lock icon in the Projects panel ( ) and any changes cannot be saved, i.e. the file is currently 'owned' by the first instance of Altium Designer. Enable File Locking in Project Output Directory – check this option to enable file locking in the Project Output Directory, which is the default location for files generated by the project (when releasing a project locally). The default output directory path for the current project is as specified in the Project Options dialog under the Options tab ( Output Path ). If the Enable File Locking in Project Output Directory option is checked, all files in the Project Output Directory and their sub-directories will be locked. |
| Warning Level | You will receive a warning when opening or saving files that are owned by another instance of Altium Designer. Use the following options to select the type of warning message you want to receive in each case. Select Warning in Dialog box to receive a warning dialog; select Warning in Message Panel to receive the warning message in the Messages panel. Warning level for locked files during Open – use the drop-down menu to set the type of warning message you want to receive upon opening a locked file. Warning level for locked files during Save – use the drop-down menu to set the type of warning message you want to receive upon saving a locked file. |
## Local History
The **Data Management – Local History** page of the *Preferences* dialog allows you to set up local history-related features. When enabled, each time you perform a save, the software will also save a copy of the previous version of the document into the Local History folder, before overwriting the working file with the just-saved version. This allows you to perform recovery operations, such as **Revert to** a specific version, in the [Storage Manager panel](/documentation/altium-designer/using-external-version-control/storage-manager-panel) . Local History files are stored using the ZIP-compression format.
![The Data Management – Local History page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_LocalHistory_AD26.webp?s15274d1759752217421)
The **Data Management – Local History** page of the *Preferences* dialog
##### Local History
**Number of days to keep documents in history** - use the up/down arrows to change the number of days to keep the documents in the history repository. Once the number of days have been exceeded, those documents that are older than the defined number of days are erased from the repository.
**Add autosaved documents to history** - enable this option to also add documents saved by the auto save feature , to the local history repository. However, their life span is limited by the number of days the documents are allowed to remain in the local history repository.
##### Repository
Use global repository - enable this option if you want to have all local histories of documents in different projects in Altium Designer stored in one global repository. If this option is not enabled, the default behavior is to save the Local History files into a \History folder within each project folder.
Global repository - edit the path to the global repository or click the Browse Folder button on the far right of the path field to open a dialog and choose the folder in which you want the global repository to be stored.
For a default installation, the path for the global repository will be:
*Altium Designer Develop / Altium Designer Agile:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <Solution> <GUID>\Repository`
*Altium Designer:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <GUID>\Repository`
## Templates
The **Data Management – Templates** page of the *Preferences* dialog allows you to specify the default templates used for new projects and documents and allows you to specify the path for the document template directory.
##### Templates Tab
![The Data Management – Templates page of the Preferences dialog (the Templates tab)](../../../reference-pics/Prefs_DataManagement_Templates_Templates_AD26.webp?s23138d1759753073265)
The **Data Management – Templates** page of the *Preferences* dialog (the **Templates** tab)
This tab lists the local file-based/Workspace-based templates and the associated **Name** , **Revision ID** , **Description** , **Revision State** (see note below), **Note** , and **Default** . Workspace-based templates and local file-based templates are listed under the **<Workspace>** and **Local** regions.
|  | Use the drop-down menu to choose a new template type to be added or loaded. Templates are created and edited in their corresponding document type editor. |
|---|---|
|  | Use to open the selected template in the corresponding document type editor. |
|  | Use to delete the selected template. Templates can be removed in batches using multi-selection. You will be prompted to confirm the deletion before it is finalized. |
The following options are available when an entry is right-clicked.
| Edit | Use to open a template in its associated editor. Once editing is complete, you can send the template back to the Workspace by using the Save to Server command. After launching the command, the Create or Edit Revision (When Releasing) dialog will open. The dialog allows you to add release notes and modify the name and description for the next revision of the item that is being released to the Workspace. If desired, revisions of parent items related to (i.e. referencing) the current revision of the item being released can also be updated. Once editing is complete and the template has been sent back to the Workspace, it will appear on the Templates tab. |
|---|---|
| Migrate to Server | This option is only available for local file-based templates. Use to migrate the local file-based template to the connected Workspace. Once the migration is complete, the template will be available as a Workspace-based template of the same name, while the existing local template will be archived as a zip file in its source folder (shown in the Local Templates folder field). |
| Upload | Use to upload a constituent object into a template, such as a schematic document into a Schematic Template Item, or an OutJob file into an OutputJob Template Item, from your computer. |
| Set as Default | Use to set the selected entry as your default. Once set, the chosen template will reflect My Default in the Default column. Only schematic and Draftsman documents, PCB footprints, and Output Jobs can be set as default templates. Only one default at a time can be chosen. If you want to change your default, another template must be chosen and set as default. |
| Operations | Use to access a sub-menu of commands including: Make a copy – use to automatically open a copy of the currently selected template in its associated editor. The copy may be altered and sent back to the Workspace by using the Save to Server command. After launching the command, the Create or Edit Revision (When Releasing) dialog opens. The dialog allows you to add release notes and modify the name and description for the next revision of the template that is being released to the Workspace. If desired, revisions of parent items related to (referencing) the current revision of the template being released can also be updated. Once editing is complete and the template has been sent back to the Workspace, it will appear on the Templates tab. Change state – use to open the Batch State Change dialog to change the state of the currently selected template. Download – use to download the currently selected template and save it to another location using the Choose destination folder dialog. The Download option is only available for Workspace-based templates. |
| Add | Select the template you want to add. A new template will be reflected by displaying a Planned revision state and appear grayed-out in the list. |
| Delete | Use to delete the selected template. Depending on whether you are deleting a Workspace-based or local file-based template, this command will vary. When deleting a Workspace-based template, you will be asked to confirm the deletion. Once deleted, the template will be moved to the Trash area of your Workspace. When deleting a local file-based template, you will be asked to confirm the deletion. Once deleted, the template will be removed from your Windows system. |
| History | Use to access a detailed view for the currently selected template that will open as a new tabbed view within the software. The Item View provides a highly-detailed view of the Revision and Lifecycle history of a specific template, as well as all of the elements that make up the template. The view also includes a Timeline . Use the Timeline to examine the exact time and date of any change(s) made to the Revision level or Lifecycle State of the template and who made the change. |
| Properties | Use to access the View Item dialog in which you can view the properties for the currently selected template. If no revisions for the template have yet been released, the properties can be modified. |
##### Defaults Tab
![The Data Management – Templates page of the Preferences dialog (the Defaults tab)](../../../reference-pics/Prefs_DataManagement_Templates_Defaults_AD26.webp?s19576d1759753123253)
The **Data Management – Templates** page of the *Preferences* dialog (the **Defaults** tab)
Use this tab to manage, edit, or remove any of the default templates that have been specified. This tab allows you to contain your desired templates in one location. Workspace-based and local file-based templates are separated within the **Document Type** column. The **Template Location** column shows the location of the file and Workspace location of each default template.
For a default installation, the **Template Location** is `\Users\Public\Documents\Altium\AD<Solution/Version>\Templates\` .
| Replace | Select an entry then hover over it to reveal the Replace command. Click the link to open a trimmed-down version of the Explorer panel in which you can choose a new template from the list to replace the currently selected template. |
|---|---|
|  | Use the drop-down menu to choose a new default template type to be added or loaded. The following templates can be added: From Server – select from the list of Workspace-based templates type you would like to add as your default. A trimmed-down version of the Explorer panel will open in which you can navigate to add the template of your choice. Once added, it will appear on the Defaults tab and replace the previous default template. The new template will also appear on the Templates tab. The Workspace-based template will appear under the <Workspace> region of both the Templates and Defaults tabs. From File – select from the list of local file-based template types you would like to add as your default. A Windows dialog will open in which you can navigate to add the template of your choice. Once added, it will appear in the Defaults tab and replace the previous default template. The new template will also appear on the Templates tab. The local file-based template will appear under the Local region of both the Templates and Defaults tabs. Only one default can be chosen at a time. If you'd like to change your default, another template must be chosen and set as default. This option is also available from the right-click menu. |
|  | Use the icon to revoke the selected template as a default. This template will still appear on the Templates tab. This option is also available from the right-click menu. |
| Additional Controls |
|---|
| Templates visibility | Use the drop-down menu to specify whether to display both Workspace and local file-based templates or only Workspace-based templates on the Templates and Defaults tabs. |
|  | Click to refresh either the Templates or Defaults tab to reflect changes. |
| Local Templates folder | Use to find and set the path to the directory that contains your document templates. To change the location, you must be logged out of the Workspace. To set a new path to the directory, click |
Many types of Workspace templates can be used as configuration data items in one or more defined *Environment Configurations* . An environment configuration is used to constrain a designer's working environment to only use company-ratified design elements. Environment configurations are defined and stored within the Team Configuration Center – a service provided through the Workspace. Once you have connected to the Workspace and chosen (if applicable) from the selection of environment configurations available to you, Altium Designer will be configured, with respect to use of templates. If the chosen environment configuration has one or more defined templates of a specific type, then *only* those defined definitions can be used. If the chosen environment configuration applicable to you does not have any specified/added revisions of templates of a specific type (or is set not to control), then all available saved revisions (shared with you) of templates of this type will be available (automatic reuse). If there are no revisions of templates of a specific type in the Workspace, then you will be able to use local, file-based templates. For more information, see *Environment Configuration Management* ( [Altium 365 Workspace](/documentation/altium-365/environment-configuration-management) , [Enterprise Server Workspace](/documentation/enterprise-server/environment-configuration-management) ).
## File-based Libraries
The **Data Management – File-based Libraries** page of the *Preferences* dialog provides controls to manage the file-based libraries. The libraries defined are part of the Altium Designer environment, and therefore, components/models within are available to all open projects.
![The Data Management – File-based Libraries page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_FileBasedLibraries_AD26.webp?s15306d1759753364383)
The **Data Management – File-based Libraries** page of the *Preferences* dialog
The file-based libraries are reflected in and also affected by changes made in the
Installed
tab of the
Available File-based Libraries
dialog. This dialog is accessed by clicking
at the top right of the
Components panel
then choosing
File-based Libraries Preferences
.
The order of the libraries in the list will be the order they appear within the corresponding drop-down in the *Components* panel.
| File-based Libraries | This region displays the file libraries that are available to your design projects in Altium Designer. The following supported library types can be added. Integrated Libraries Schematic Libraries Database Libraries SVN Database Libraries Simulation Libraries Protel Footprint Libraries PCB 3D Model Libraries For each entry, the following information is presented: Library Name Activated - use to determine whether the library is activated and therefore available for use (enabled), or deactivated and therefore not available for use (disabled). A deactivated library is treated as though it has been uninstalled but remains in the file library so it can be quickly reactivated. Path - displays where the library resides relative to the nominated path specified in the Library Path Relative To field. Type |
|---|---|
| A ddit ional Controls |  |
| Library Path Relative To | Any libraries added to the File-based Libraries are installed relative to the folder specified in this field. Click on the folder icon to the right of this field to browse to the required folder or enter the path to it directly. For a default installation, library paths are relative to the following folder: \Users\Public\Documents\Altium\<Solution/Version>\Library . While you can enter a full path to a library by editing its Path entry, be aware that the path will change to be relative to the specified path in the Library Path Relative To field after closing and opening the Preferences dialog. The use of a relative path makes it easy to switch between different sets of libraries and control the source of components in your designs. Changing the entry for the path in the Library Path Relative To field will automatically reload those existing libraries in the list that are found at the new location. When a library is not found along the specified relative path, its entry in the list will display in red text. The entry in its Type field will change to Not Found , and it will be automatically deactivated. A library that cannot be found cannot be activated. |
| Move Up | Click to move the selected library up in the list (where possible). |
| Move Down | Click to move the selected library down in the list (where possible). The order of the libraries in the list will be the order they appear within the corresponding drop-down in the Components panel. |
| Install | Click to access a standard dialog in which you can browse to and open the required standard, file-based library type. |
| Remove | Click to remove the currently selected library(ies) from the list. You can select multiple libraries in the list using standard multi-select controls ( Ctrl+click , Shift+click ). |
## Device Sheets
The **Data Management – Device Sheets** page of the *Preferences* dialog allows you to manage the device sheet related features.
![The Data Management – Device Sheets page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_DeviceSheets_AD26.webp?s13424d1759753459097)
The **Data Management – Device Sheets** page of the *Preferences* dialog
Device Sheets are building blocks developed with the intent of being re-used in different designs. They usually contain predefined circuits that are useful in multiple projects, for example, a power supply. A Device Sheet is created and stored as a normal schematic document in a declared Device Sheet Folder. Rather than being added as a document, they are placed and referenced in a project in a similar way as a component. When the project is compiled, Device Sheets are included in the project hierarchy and can be distinguished from standard schematic documents by a different document icon in the *Projects* Panel.
By default, Device Sheets are usually configured to be read-only. This gives all designers in the team confidence that they are complete and ready for use and also ensures that no one in the design team can inadvertently modify them. Because they are configured to be read-only, the component designators and schematic sheet number cannot be changed. The fundamental difference between a Device Sheet and a regular schematic sheet is that the software has additional features to handle component annotation and the schematic sheet numbering when the project includes Device Sheets.
For more information, see [Working with Device Sheets](/documentation/altium-designer/schematic/design-reuse/device-sheets) .
##### Device Sheet Folders
**Device Sheet Folder List** - lists all the added device sheet folder locations.
 
 
`
I
n
c
l
u
d
e
 
S
u
b
-
f
o
l
d
e
r
s
`
 
-
 
c
h
e
c
k
 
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
 
s
o
 
a
l
l
 
s
h
e
e
t
s
 
i
n
 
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
s
 
a
l
s
o
 
c
a
n
 
b
e
 
u
s
e
d
 
a
s
 
a
 
d
e
v
i
c
e
 
s
h
e
e
t
.
**Move Up** - click to move the selected entry up in the list of device sheet folders.
**Move Down** - click to move the selected entry down in the list of device sheet folders.
**Add** - click to search for and select a folder containing device sheet files to add.
**Remove** - click to remove a selected device sheet folder from the list.
##### Options
Make Device Sheets In Projects Read-Only - disable this option to edit the objects on the device sheet that is associated with the device sheet symbol on a parent sheet. By default, this option is enabled, meaning you cannot edit device sheets. When this option is enabled, Constraint Manager directives that have been imported from read-only documents cannot be modified. When the option is disabled (unchecked), the directives can be modified.
**Display "Read Only" Watermark** - enable this option so the device sheets will have 'Read Only' as the watermark for the background and denote that device sheets are not editable. If the **Display "Read Only" Watermark** option is enabled, you will quickly see if the device sheet is read-only or editable. This option is accessible only when **Make Device Sheets In Projects Read-Only** is enabled.
Display Device Sheets Watermark - enable this option so the device sheets will have the recycle symbol as the watermark for the background.
## SVN Libraries
The **Data Management – SVN Libraries** page of the *Preferences* dialog provides controls relating to the use of SVN Database Libraries.
[![The Data Management – SVN Libraries page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_SVNLibraries_AD23.webp?VersionId=vMBMdjXArW.jXaOSdbAPdbzJmVI8RdIV)](../../../reference-pics/Prefs_DataManagement_SVNLibraries_AD23.webp?VersionId=vMBMdjXArW.jXaOSdbAPdbzJmVI8RdIV)
The **Data Management – SVN Libraries** page of the *Preferences* dialog
##### Repository Working Copy for Library Editing
**Working Folder** - the working SVN libraries containing component symbols and models are stored in a specified working directory of your choice. You can work with the files in your local working folder and when you need the latest copies, you can check out the refreshed files from the repository into your working folder. When you make changes to these files, they can be saved in this folder and then committed (pass changes) to the repository. Edit the field to change the working folder or press the browse button at the end of this field if you want to change the default working folder directory.
For a default installation, the
Working Folder
will be:
\Users\<ProfileName>\Documents\My Designs\SVNDBlib Working Folder
.
##### Repository Cache for Designer
Do not check files more often than xx minutes - if the elapsed time between the last update and the action is greater than the time threshold, the repository update WILL be performed. Use this field to change the time interval as required.
Cache Folder - repository files are cached in a temporary folder on the Designer's computer. Cached files are updated either at the Designer's request, or each time an action requiring the Repository latest copy is performed.
For a default installation, the Cache Folder will be:
\Users\<ProfileName>\AppData\Local\Altium\SVNDBlib Cache.
## Parts Providers
The **Data Management – Parts Providers** page of the *Preferences* dialog provides controls to configure parts providers including currency, suppliers, and supplier links.
![The Data Management – Parts Providers page of the Preferences dialog when connected to a Workspace. Hover over the image to view the page when not connected to a Workspace.](../../../reference-pics/Prefs_DataManagement_PartsProviders_Connected_AD26.webp?s29304d1759751979441)
The **Data Management – Parts Providers** page of the *Preferences* dialog when connected to a Workspace. Hover over the image to view the page when not connected to a Workspace.
| Altium Parts Options When connected to a Workspace, this region is read-only and adopts the settings defined for the Workspace on the Admin – Part Providers page of its browser interface. For more information on configuring Part Providers for a Workspace, see Part Source Configuration ( Altium 365 Workspace , Enterprise Server Workspace ). |
|---|
| Location | Check the Enabled box(es) of the locations for which you want to search for your parts. |
| Currency | Check the Enabled box(es) of your preferred currency for your parts. |
| Supplier | Check the Enabled option for each required supplier to be able to search the supplier's database from within Altium Designer and link Altium Designer components to matching supplier items. You can choose to enable any combination of the suppliers for use with the Live Links to Supplier Data feature. By including more suppliers for use with the feature, you are able to compare and shop for the best deals on the components required by your design. A supplier with a in the Verified column denotes that Altium receives data directly from that supplier. Use the scroll controls to the right of the field to scroll through the list of suppliers. |
| Suggested Keywords To make searching for parts in Suppliers' databases more efficient, the software fills a suggested keyword into the Keywords field at the top of the Add Supplier Links dialog based on the parameters from the source Altium Designer design component. The following fields/parameters are used by default: Comment , Description , and Name . Parameter Name is listed in order of Priority . By default, the Comment will be used as the search criteria first. If the source component has no comment, then the next attempt uses its Description . If this is also blank, the component's Name will be used. Further refine the initial Keywords entry, as required, in the Add Supplier Links dialog to better target the desired Supplier Item(s). Use the standard options at the bottom of this region to add/edit/delete, etc., parameters as needed. |
|---|
| Parameter Import Options Add any parameter name(s) that you would like renamed on import or made visible by enabling the Visible option. Parameters imported along with supplier links or for new components also can be excluded (enable Exclude ) or suffixed (enable Suffix ). To edit a Supplier Parameter Name or an Imported Parameter Name , click in the text box. Note that any parameter names displayed in gray are not editable. Use the standard options at th e bottom of this region to add/edit/delete, etc., parameters as needed. For more information on Parameter Import Options, see Linking to Supply Chain Data for Database and File-based Component Libraries . |
|---|
## Component Types
The **Data Management – Component Types** page of the *Preferences* dialog provides controls to create and edit the list of component types available in the currently active connected Workspace. Each component type is assigned a component template (click the **Templates** button). In that Template, the **Default Folder** property defines the default storage location for new components of that type. The component templates are stored in the connected Workspace, and are created and edited through the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) . Learn more about [Workspace Component Templates](/documentation/altium-designer/components-libraries/workspace-component-templates) .
[![The Data Management – Component Types page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_ComponentTypes_AD23.webp?VersionId=Yr7xhygFI.CwhPJdkgHZ21lDCT_zfbDS)](../../../reference-pics/Prefs_DataManagement_ComponentTypes_AD23.webp?VersionId=Yr7xhygFI.CwhPJdkgHZ21lDCT_zfbDS)
The **Data Management – Component Types** page of the *Preferences* dialog
You must be connected to a [Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) in order to access the information on this page of the *Preferences* dialog.
► Learn more about [Accessing Your Workspace](/documentation/altium-designer/workspace-access)
If you do not have permission from your company to add, delete, or edit component types, you may still view the contents of this page, but will not have any rights to change its contents.
► Learn more about [Setting Global Operation Permissions for a Workspace](/documentation/altium-designer/connected-workspace/setting-global-operation-permissions)
A trimmed variant of this page (without ability to modify the list of component types) is presented in the software wherever the ability to change the component type for the active/selected component is made available (e.g., from the *Components* panel, *Explorer* panel, Component Template Editor, Component Editor (in its Batch Component Editing mode) and the Library Importer). An example of this is the *Choose component type* dialog, which can be found on the right-click **Operations** sub-menu for the *Components* panel by using the [Change Component Type command](/documentation/altium-designer/schematic/searching-placing-components#Choose_Component_Type_Dlg) .
| Component Types |
|---|
| Name | The name of the available component type (or sub-type) parameter. A component type can also have sub-types. You can drag and drop a component type entry to a new location to change its position in the hierarchy. An entry becomes a subtype of another when dropped onto it. Close and reopen the dialog to restore the alphabetical listing order if it has been disrupted. |
| Template | The name(s) of the component template(s) assigned to each component type. Click the Templates button to change the current assignments. More information on this button is below. Learn more about creating a new Component Template . |
| Default Folder | The default Workspace folder location in which components of that type are stored when a new component of that type is created. The Default Folder name entry will be replaced with an asterisk (*) if component types have been merged and each of the pre-merged component types already had a unique template assigned (with each template having its own storage location). When a new Workspace component is created, it will be assigned the Type selected in the Create New Component dialog. Based on the selection, this list of Component Types defined in the Preferences dialog is searched, the Template specified for a component of the type is applied, and the new component is stored in the specified Default Folder . Click the Advanced Settings drop-down in the Single Component Editor to show and edit the properties ( show image ). When the Create New Component dialog is opened, there may be different component type icons displayed. A component type that has a template defined uses the icon, while a component type that does not have a template defined uses the icon. If you create a component of a type that does not have a template defined ( ), you must manually configure the Folder location where the component is to be stored in the Workspace in the Single Component Editor ( show image ). Merged Component Types (displayed with an asterisk in the Default Folder column) present in the Create New Component dialog as a component type named as the type you elected to merge into with a SubType of each of the component types that were merged together. Think of the parent as a component type folder (with no specific template assigned), holding a number of component types (each with a unique template assigned). |
| Additional Options |
|---|
| Search Filter | Enter text in the textbox by which to filter the Name list. |
| Add | Click to add a new component type in the list, which will be added with the default name New Type . Enter the new name in the highlighted text box. The named type is automatically repositioned alphabetically in the list. Use the drop-down to access these additional options. Add Type – click to manually add a new component type entry. Add Subtype – click to manually add a new component subtype, which will reside in the drop-down under a component type entry. |
| Remove | Click to remove the selected component type. A dialog opens asking for confirmation. |
| Templates | Cli ck to open the Edit templates dialog , where you configure the assignment of Component Type to each Template. Note that a Template can only be assigned to one Component Type, but a Component Type can be assigned to multiple Templates. The default storage location ( Default Folder ) is a property of the Template. Learn more about Workspace Component Templates . |
| Right-click Menu |
|---|
| Rename | Click to rename the component type or subtype. |
| Move | Indent – click to indent the selected component type entry in the list hierarchy. An indented entry will become a subtype of the next (lower) entry in the list. Outdent – click to outdent the selected component type entry in the list hierarchy. |
| Remove | Click to remove the selected component tpe. A dialog opens asking for confirmation. |
| Merge | Click to open the Merging dialog, in which you can merge component types. The process changes the component type for components of the merged type to that of the merge target type. Note that the component entries are not affected in any other way. They remain in their existing folders, which are associated with the component template; the templates remain available. When component types have been successfully merged, the folder column of the merged component types will be replaced with an asterisk ( * ) showing that the folder entry for the component type corresponds to the target folders of the multiple templates. Learn more about Merging Component Types . |
## Component Rule Checks
The **Data Management – Component Rule Checks** page of the *Preferences* dialog provides a range of violation types to check for issues with a component and its defined models when committing/releasing the component to your connected Workspace.
[![The Data Management – Component Rule Checks page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_ComponentRuleChecks_AD26_12.webp?s16856d1792505315487)](../../../reference-pics/Prefs_DataManagement_ComponentRuleChecks_AD26_12.webp?s16856d1792505315487)
The **Data Management – Component Rule Checks** page of the *Preferences* dialog
##### Component Rule Checks
**Violation Type Description** – displays all violation types in three categories: `Violations Associated with Components` , `Violations Associated with Footprints` , and `Violations Associated with Symbols` .
**Report Mode** – displays the current report mode for the associated violation. Click the current mode to access a drop-down from where you can select the desired mode: `No Report` , `Warning` , `Error` , `Fatal Error` . Any of the user-defined checks at a level of `Error` or above that fail *will* prevent the release of a component to the connected Workspace.
Hover the cursor over an entry to show its brief description:
![](../../../reference-pics/Prefs_DataManagement_ComponentRuleCheck_Tooltip_AD23.webp?VersionId=ex9KrG9ERN2ex8CswyGTazIQmeRyRFuK)
Refer to the [Validating a Component](/documentation/altium-designer/components-libraries/workspace-component-validation) page to learn more about each Rule Check.
## Dictionaries
The **Data Management – Dictionaries** page of the *Preferences* dialog provides the **Manage Dictionaries** control to access the **Settings – Vault – Dictionaries** page of the Workspace's browser interface from which a Workspace administrator can manage the Workspace's dictionaries – custom component parameter types with several defined values. The dictionaries can then be used when defining a component template: [learn more](/documentation/altium-designer/components-libraries/workspace-component-templates#dictionary_defined_parameter_data_types) .
[![The Data Management – Dictionaries page of the Preferences dialog](../../../reference-pics/Prefs_DataManagement_Dictionaries_AD23.webp?VersionId=kJAC1GFg4MnrDa0kTrx1jr1wsnFM5Iuz)](../../../reference-pics/Prefs_DataManagement_Dictionaries_AD23.webp?VersionId=kJAC1GFg4MnrDa0kTrx1jr1wsnFM5Iuz)
The **Data Management – Dictionaries** page of the *Preferences* dialog
Note that only the administrators of the connected Workspace can manage dictionaries. As such, the **Data Management – Dictionaries** page of the *Preferences* dialog is available only for administrator users.
Learn more about managing dictionaries from the Workspace's browser interface (
Altium 365 Workspace
,
Enterprise Server Workspace
).
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.