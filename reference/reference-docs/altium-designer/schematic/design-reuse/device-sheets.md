# Working with Device Sheets

_Source: https://www.altium.com/documentation/altium-designer/schematic/design-reuse/device-sheets_

There is a strong incentive to reuse sections of circuitry from existing designs. The design is proven, so the engineering is complete, it saves time, it can help reduce component inventory, and it frees up your design team to focus on the development of new concepts and products.
Designers are clever people - they already reuse existing designs all the time. It might be a proven circuit that they recapture, or perhaps they copy and paste from an existing design, or link an existing schematic sheet into a new design.
Device sheets simplify the design process by providing modularized and consistent building blocks that can be reused between projects. Device sheet symbols are placed and referenced similarly to components. They are connected to and function in the same way as a sheet symbol that references a standard schematic document but are not explicitly added to a project.
## Device Sheets
Device sheets are building blocks developed to be reused in different designs. They usually contain predefined circuits that are useful in multiple projects, for example, a power supply.
[![One device sheet can be used across multiple projects.](../../../../reference-pics/DeviceSheet1_AD19.webp)](../../../../reference-pics/DeviceSheet1_AD19.webp)
One device sheet can be used across multiple projects.
A device sheet is created and stored as a normal schematic document in a declared device sheet folder. Rather than being added as a document, they are placed and referenced in a project in a similar way as a component. Device sheets are included in the project hierarchy and can be distinguished from standard schematic documents by a different document icon in the *Projects* panel.
Device sheets are usually configured to be read-only by default. This gives all designers on the team confidence that they are complete and ready for use and also ensures that no one on the design team can inadvertently modify them. Because they are configured to be read-only, the component designators cannot be changed, nor can the schematic sheet number.
The fundamental difference between a device sheet and a regular schematic sheet is that the software has additional features to handle component annotation and the schematic sheet numbering when the project includes device sheets.
### Device Sheets Versus Managed Sheets
While learning about design reuse, you might have come across the terms *device sheets* and *managed sheets* . In terms of what they deliver, they are very similar. Both provide a straightforward mechanism to reuse existing design content, and both have support for project-level component re-annotation and schematic sheet numbering.
The main difference between device sheets and managed sheets is the storage, revisioning, sharing, and access control. Device sheets must be managed by the designer on a local/shared drive. Managed sheets are stored and managed with a connected Workspace, which provides the benefits of secure data integrity, advanced content sharing, interactive history, and full revision and lifecycle management.
► Learn more about [Working with Managed Schematic Sheets](/documentation/altium-designer/schematic/design-reuse/workspace-managed-schematic-sheets)
► Learn more about [Designing with a Connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace)
## Enabling Device Sheet Support
1. Using Windows File Explorer, create a folder in a suitable location to hold your device sheets. If required, you can create a parent folder called `Device Sheets` with sub-folders to suit your company's requirements, such as `Data Conversion` , `Power` , and so on.
[![](../../../../reference-pics/FileExplorer_DeviceSheets.webp)](../../../../reference-pics/FileExplorer_DeviceSheets.webp)
1. The device sheet parent folder is declared on the [Data Management - Device Sheets](/documentation/altium-designer/preferences/data-management#device_sheets) page of the *Preferences* dialog, as shown below. Enable the **Include Sub-folders** option if required.
[![](../../../../reference-pics/dm_ds_hl.webp)](../../../../reference-pics/dm_ds_hl.webp)
## Creating a Device Sheet
A device sheet can be any normal schematic sheet, including a schematic that contains sheet symbols that reference other schematic sheets. It is the fact that they are placed as a device sheet from the device sheet folder that flags to the software that this schematic sheet is a device sheet, that the device sheet control options defined in the *Preferences* dialog must be applied, and the special annotation and sheet numbering commands obeyed.
As stated previously, device sheets are usually configured to be read-only. The challenge of working with device sheets is not protecting that chunk of design from modification; it is dealing with the design finalization tasks that are carried out when the design is complete, namely schematic sheet numbering and component annotation.
There are some preparatory steps that should be taken before a schematic is copied or moved into the device sheet storage folder:
Think of the device sheet as a completed piece of work; make sure it has the correct template applied, with the required company annotations and [special strings](/documentation/altium-designer/schematic/text-objects#special_strings) defined.
Using a systematic naming scheme for device sheets can help order them in the *Select Device Sheet* dialog.
Annotate the device sheet schematic ( **Tools » Annotation » Annotate Schematics** ) before putting it into the device sheets folder. Some designers use a simple, flat component numbering scheme, while others include a suffix reflecting the circuitry's function. When the design is complete, all of the sheets and components can be renumbered across the project.
## Using a Device Sheet in Your Project
A device sheet is used in a project by placing the sheet symbol that represents it. To do this:
1. Run the command **Place » Device Sheet Symbol** from the main menus, using the **Device Sheet Symbol** command ( ![](../../../../reference-pics/SCH_Cmd-DeviceSheetSymbolButton.webp) ) on the **Active Bar** , or right-click in the design space then choose the **Place » Device Sheet Symbol** command from the context menu.
2. The *Select Device Sheet* dialog will open. The tree on the left displays the folder structure below the folder chosen in the **Data Management - Device Sheets** page of the *Preferences* dialog. Any schematic sheets detected in the selected folder will be listed on the right, as shown below. Enter the desired characters in the **Filter** field to filter the target device sheets. [![Select the correct device sheet folder on the left, then the required device sheet on the right.](../../../../reference-pics/Dlg_SelectDeviceSheet2_AD18_0.webp)](../../../../reference-pics/Dlg_SelectDeviceSheet2_AD18_0.webp) Select the correct device sheet folder on the left, then the required device sheet on the right. Click the **Device Sheet Folders** button to access the [Device Sheet Folders dialog](../../../../reference-pics/DeviceSheetFoldersDlg.webp) . This dialog lists all existing device sheet folders and allows you to add, remove, or reorder them.
3. Select the required device sheet, then click **OK** . You will be returned to the schematic editor with the sheet symbol for that device sheet floating on the cursor.
4. Click to place the sheet symbol in the desired location. Note that the device sheet symbol is different from a sheet symbol that references a regular schematic sheet and has rounded corners and a recycled symbol. You can resize the placed symbol and relocate the sheet entries. ![A placed device sheet symbol](../../../../reference-pics/PlaceDeviceSheet_after1_AD19.webp)
A placed device sheet symbol
5. Note that a different document icon is used to represent a device sheet when compared to a regular schematic sheet. [![The device sheet appears in the project hierarchy with a special device sheet icon.](../../../../reference-pics/Device_Sheet_in_ProjectsPanel_AD19_1.webp)](../../../../reference-pics/Device_Sheet_in_ProjectsPanel_AD19_1.webp) The device sheet appears in the project hierarchy with a special device sheet icon.
The device sheet symbol will be assigned the designator `U_<DeviceSheetFileName>` ; edit as required.
The device sheet can now be wired like a standard sheet symbol. All of the standard wiring features, such as Net Labels, Ports and Sheet Entries, Power Ports, and Wiring Harnesses, are supported.
After a device sheet symbol has been placed in a schematic document, it will act in the same way as a standard sheet symbol but has different graphical properties to distinguish that it references a device sheet. Note that the **File Name** property for a device sheet does not use the `.SchDoc` file extension.
► Learn more about [Creating Connectivity](/documentation/altium-designer/schematic/creating-circuit-connectivity) .
## Device Sheet Properties
![](../../../../reference-pics/DeviceSheet_Ex21_AD19_0.webp)
A read-only device sheet. Note the **Editor** tab at the bottom of the design window has the suffix (ReadOnly) to indicate that you are viewing a device sheet
that cannot be edited. There is also an option to display a read-only watermark and a device sheet (recycle) watermark.
Once you have placed a device sheet symbol, open the device sheet to view its graphical properties. The default setting for device sheets is read-only as configured in the **Options** section of the [Data Management - Device Sheets](/documentation/altium-designer/preferences/data-management#device_sheets) page of the *Preferences* dialog. Note that the **Read-Only** option is independent of the display of the **Read Only Watermark** across the sheet. Check the **Editor** tab at the bottom of the design window to see if a sheet is **ReadOnly** (as shown above).
## Editing a Device Sheet
You can edit device sheets in one of two ways: either from the source schematic documents in the device sheet folders or directly in your project.
### Edit a Device Sheet from the Device Sheet Folder
This is the recommended approach to modifying a device sheet.
To edit device sheets from your device sheet folders:
Close all open projects that reference the device sheet. You will not be able to open a device sheet as a source schematic if there is a project currently open that references it.
Use the **File » Open** command to open the Device Sheet from its source in the Device Sheet folder. The sheet will present as a standard schematic, without any watermarks.
Make the modifications as required, save the changes then close the Device Sheet.
Note that once you have modified a Device Sheet, all projects referencing it will also be updated.
### Edit Device Sheets Directly in Your Project
This approach to device sheet editing is not recommended since it means all device sheets can be edited in the current installation of the software.
To edit device sheets directly in your project:
Click the ![](../../../../reference-pics/Preferences_Access_Button_AD18.webp) at the top right to open the *Preferences* dialog.
Open the **Data Management - Device Sheets** page.
Disable the **Make Device Sheets in Projects Read-Only** checkbox, then click **OK** .
[![](../../../../reference-pics/dm_ds_hl2.webp)](../../../../reference-pics/dm_ds_hl2.webp)
Configure the device sheet options as required. Note that these are environment settings, which means they apply to all device sheets in all designs in this installation of the software.
You will notice that once your device sheets are editable, the Read-Only watermark is removed, and the **Editor** tab no longer has the **(ReadOnly)** suffix.
## Hierarchical Design with Device Sheets
A device sheet may contain device sheet symbols, although it cannot be the top sheet in a project due to its hierarchical implications. There are no limitations to the depth of the hierarchical structure when using device sheets.
To prepare hierarchical device sheets:
Prepare and save all of the relevant child schematic documents as device sheets in the device sheet folder.
Place the device sheet symbol in the parent schematic and save it in the device sheet folder.
![This schematic is a device sheet, and it also has a device sheet symbol placed on it referencing a child device sheet.](../../../../reference-pics/NestedDeviceSheets1_AD19.webp)
This schematic is a device sheet, and it also has a device sheet symbol placed on it referencing a child device sheet.
Device sheets can also be used in multi-channel designs – a feature that allows a section of circuitry to be repeated without copying/pasting that section.
► Learn more about [Multi-Sheet and Multi-Channel Design](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs) .
## Refactoring Your Design with Device Sheets
*Main article:* [Design Refactoring](/documentation/altium-designer/schematic/design-refactoring)
The design process is often unstructured and organic. Te designer could formulate ideas for multiple parts of the design at the same time, capturing sections as their ideas evolve. That means that what started out as a well-organized, neatly laid-out set of schematics can become crowded and poorly organized. While you can cut, copy and paste to reorganize the schematic design, this is not always the best approach.
Why not cut and copy? As each component is placed, it is assigned a unique identifier, and this identifier is automatically reset whenever a component is cut, copied and pasted. This UID management is done to ensure that there is only one instance of each UID used in the design, as it is the key field that links the schematic component to the PCB component. The cut/copy/paste approach is fine if the design has not been transferred to the PCB editor, but if it has, then it is better to use the refactoring tools.
### Moving a Sub-circuit to Another Sheet
The easiest way to move a section of circuitry from one sheet to another is to select it and then run the **Edit » Refactor » Move Selected Subcircuit to Different Sheet** command from the main menus (also available via the right-click menu when there is a selection). The *Choose Destination Document* dialog will open. When you select the target sheet and then click **OK** , that sheet will appear with the sub-circuit floating on the cursor, ready for positioning.
![Using the Move Selected Subcircuit to Different Sheet command, a selected section of circuitry can be easily moved to a different sheet in the project](../../../../reference-pics/MoveSelectedSubcircuit1_AD19.webp)
Using the **Move Selected Subcircuit to Different Sheet** command, a selected section of circuitry can be easily moved to a different sheet in the project .
The refactoring commands support:
Converting an existing schematic into a device sheet.
Converting a device sheet into a regular schematic sheet.
Moving a section of circuitry to another sheet.
Converting a part to a sheet symbol.
► Learn more about [Design Refactoring](/documentation/altium-designer/schematic/design-refactoring) .
## Annotating the Components and the Sheets
To guarantee the integrity of the circuitry used in a device sheet, it should not be edited during normal design use. That means the sheet number and designator assignments should not be modified on the sheet. So just how do you number all the sheets in the project and annotate all of the components?
These tasks are managed by two commands: sheets are numbered using the **Annotate Compiled Sheets** command, and components are annotated using the **Board Level Annotation** command. Sheet number and designator assignments are stored in a separate file, `<ProjectName>*.annotation` .
The component annotation tools need to know the order in which the schematic sheets are to be processed. For this reason, it is better to number the sheets before numbering the components.
### Annotating Compiled Device Sheets
*Main article:* [Numbering the Sheets](/documentation/altium-designer/schematic/numbering-sheets)
Complementing the Board Level Annotation feature, the **Tools » Annotation » Annotate Compiled Sheets** command is used to uniquely number device sheets without modifying the source schematics. As with component annotations, the sheet numbers are stored in the `<ProjectName>*.annotation` file.
![](../../../../reference-pics/Dlg_AnnotateCompiledSheets.webp)
Notes about sheet numbering:
Sheets can be numbered according to the order they appear in the *Projects* panel. This order can be changed in the *Projects* panel using drag-and-drop. Save the project after changing the order so that the project file reflects the latest order when an annotation dialog is used. Note that drag-and-drop order changing is not supported for device sheets.
Number the non-device sheets using the **Tools » Annotation » Number Schematic Sheets** . Press **F1** over the dialog to learn more about the options and controls.
Number all sheets, including device sheets, using the **Tools » Annotation » Annotate Compiled Sheets** .
The 'annotate' dialogs support entering values directly, which can sometimes be more efficient.
Many of the 'annotate' dialogs have dual-purpose buttons, such as the **Annotate Sheet** button (shown above):
 
 
C
l
i
c
k
 
t
h
e
 
d
o
w
n
 
a
r
r
o
w
 
o
n
 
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
 
r
e
v
e
a
l
 
t
h
e
 
n
u
m
b
e
r
i
n
g
 
o
p
t
i
o
n
s
;
 
c
o
n
f
i
g
u
r
e
 
t
h
e
s
e
 
a
s
 
r
e
q
u
i
r
e
d
 
 
T
h
e
n
 
c
l
i
c
k
 
t
h
e
 
a
c
t
u
a
l
 
b
u
t
t
o
n
 
t
o
 
n
u
m
b
e
r
 
i
n
 
a
c
c
o
r
d
a
n
c
e
 
w
i
t
h
 
t
h
e
 
o
p
t
i
o
n
s
 
j
u
s
t
 
s
e
l
e
c
t
e
d
.
► Learn more about [Annotating Compiled Sheets](/documentation/altium-designer/schematic/numbering-sheets#NumberingtheSheets-AnnotatingCompiledSheets) .
### Component Annotation
To allow the component designators to be uniquely assigned across the entire project, the software includes a feature called Board Level Annotation. This command does not edit the source schematic sheets. Instead, it stores mapping information, mapping each logical schematic designator to a physical PCB designator as they will appear on the PCB. These designator mappings are stored in a project file called `<ProjectName>*.annotation` . There is a broad range of annotation options available in the [Board Level Annotate](/documentation/altium-designer/schematic/board-level-annotation) dialog.
![Board Level Annotation allows the completed design to be re-annotated, assigning a unique physical designator to each component.](../../../../reference-pics/BoardLevelAnnotation1_AD19.webp)
Board Level Annotation allows the completed design to be re-annotated, assigning a unique physical designator to each component.
Notes about working with Board Level Annotation (using the image above as a reference):
All schematic components must be assigned a designator before running the **Board Level Annotate** command by using the **Tools » Annotation » Annotate Schematics** command. This ensures that the schematic source data, including packaged options for multi-part components, is available as input for the Board Level Annotation process. Note that components on device sheets should have already been annotated when the device sheet was opened for editing as a source file.
Board Level Annotation is performed by running the **Tools » Annotation » Board Level Annotate** command.
In the image above, the schematic **Editor** tab is active. This tab always shows the logical designators at the standard size with the assigned physical (PCB) designators shown in superscript. The compiled tab of the schematic ( **U_CVE** in this example) is the opposite; it shows the physical designators at the standard size, with the logical designators shown in superscript. This behavior is configured on the [Schematic - Compiler](/documentation/altium-designer/preferences/schematic#compiler) page of the *Preferences* dialog, as shown below.
![](../../../../reference-pics/CompilerNamingOptions.webp)
The default behavior is to display the physical designators in the PCB editor. This can be changed in the *Properties* panel in **Board** mode as shown below (displayed when nothing is selected in the PCB design space).
![](../../../../reference-pics/Board_Properties_DesignatorDisplay1.webp?s9488d1738279977198)
► Learn more about [Board Level Annotation](/documentation/altium-designer/schematic/board-level-annotation) .
## Troubleshooting
If you open a project containing device sheets and their location has not been declared, you will see the following dialog with a list of the device sheets that cannot be found.
![](../../../../reference-pics/Dlg_ManagedSheetsNotFound_AD18_0.webp)
If you click **Yes** , the device sheet folders section of the **Data Management -** **Device Sheets** page of the *Preferences* dialog will open. The **Include Sub-Folders** option might not have been enabled. Otherwise, add the new path if the device sheets used in the project are stored in a different location.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.