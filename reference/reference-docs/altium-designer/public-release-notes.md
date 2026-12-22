# Public Release Notes

_Source: https://www.altium.com/documentation/altium-designer/public-release-notes_

This page lists the release notes for publicly released versions of Altium Designer 26, Altium Designer Develop 26 and Altium Designer Agile 26.
For a summary of new features and subsequent improvements in Altium Designer 26, Altium Designer Develop 26 and Altium Designer Agile 26, see [New in Altium Designer](/documentation/altium-designer/new) . EndFragment
Looking for public release notes for previous versions of Altium Designer? For Altium Designer 25 down to 20.0, see [Historical Public Release Notes](/documentation/altium-designer/public-historical-release-notes) . In addition, visit the [Legacy Documentation](/documentation/other_installers#altium_designer_legacy_documentation) section of the [Other Installers](/documentation/other_installers) page, where you will find downloadable Zip packages providing offline, HTML 'snapshots' of the documentation for previous versions of Altium Designer down to 15.1.
## Version 26.12.2
*Altium Designer Develop – Released: 19 November 2026, Version 26.12.2 (build 8)
Altium Designer Agile – Released: 19 November 2026, Version 26.12.2 (build 42)
Altium Designer – Released: 19 November 2026, Version 26.12.2 (build 9)*
Due to technical difficulties when releasing extensions to public for the Altium Designer 26.12 release, some older versions of extensions were being served incorrectly that did not match the versions required by this latest release of Altium Designer. New extensions have been released. You will need to update all extensions to ensure errors in the form "Method not found" no longer arise. ( [BC:28437](https://bugcrunch.live.altium.com/#/Bug/28437) , [BC:28441](https://bugcrunch.live.altium.com/#/Bug/28441) )
[New in Altium Designer](/documentation/altium-designer/new#ad_26_12)
###### Schematic
| 72049 | After selecting all components across the schematic source documents of the MiniPC example project, using the command to 'Clear Filter' would take a considerably long time. |
|---|---|
###### PCB
| 71521 | Double-clicking on a placed text frame would not select the frame's complete text ready for modification in the Properties panel, instead placing the cursor before the first character. ( BC:27812 ) |
|---|---|
| 71827 | When setting the IPC 4761 Via Type (in the 'Via Types & Features' region of the Properties panel, with a via selected) to either 'Type2a - Tenting & Covering' or 'Type2b - Tenting & Covering', Tenting and Covering component layer pairs were not being automatically generated. |
| 72001 | In some cases while rendering the 3D view of a board, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 72054 | When editing a local or Workspace-based footprint model through in the PCB Library editor, it was no longer possible to add a new row to the Description field for the footprint (when accessing Library Options through the Properties panel) when using the Shift+Enter or Ctrl+Enter keyboard shortcuts. |
| 72079 | When moving a design rule between rule sets (in the PCB Rules and Constraints Editor dialog) and a rule in the Default Rule Set is selected for moving, the redundant command to move it to the 'Default Rule Set' has now been removed from the 'Move to' sub-menu. |
| 72286 | With the PCB.Polygon.AdvancedPour option enabled (Advanced Settings), an internal rounding error in the Board Outline Clearance rule (when converting values from mil to mm) resulted in true violations detected by the DRC - between track/polygon and the edge of a board cutout - being incorrectly displayed as 'N < N' violations (e.g., 1.6mm < 1.6mm). Violations are now displayed with the necessary decimal places to make the DRC violation message clear. ( BC:28095 ) |
| 72411 | When glossing selected track within a room or when interactively routing into a room (using 'Any Angle' style), the applicable Width rule was not being respected, leading to violations. |
| 72551 | When creating/editing a footprint in a PCB Library, it was not possible to enter a value for the Designator of a newly-placed pad. ( BC:28163 ) |
| 72552 | When creating/editing a footprint in a PCB Library, it was not possible to add a pad without a Designator. |
| 72634 | With the PCB.Polygon.AdvancedPour option enabled (Advanced Settings), polygon pours are no longer included as part of Online DRC during actions for which they are not updated dynamically (e.g., when dragging a component across existing, placed polygon pours). This removes the 'noise' of clearance violations when trying to place a component. The violation overlay is, once again, only displayed over solid polygon pours detected to be in violation of a 'Modified Polygon' design rule. |
| 72708 | After deleting a via template from the Pad Via Library panel, and that template had the same name as one already existing, clicking on any other template in the panel's listing would lead to the error "Index was out of range. Must be non-negative and less than the size of the collection. (Parameter "index")" being encountered. |
| 72751 | If a Net Class or Component Class name was blank/empty in the Object Class Explorer, attempting to synchronize changes back to the schematics would result in the error "Object reference not set to an instance of an object" being encountered. |
| 72899 | For a CSV-format Pick and Place file previously generated from Altium Designer, attempting to import it (using the Tools » Component Placement » Place From File command) would result in the error "Could not read pick and place file header..." being encountered. In addition, import of a TXT-format Pick and Place file would fail to import the rotation values for components. |
| 72925 | For a specific PCB and with the PCB.Polygon.AdvancedPour option enabled (Advanced Settings), attempting to switch from 2D Layout view to 3D Layout view would result in an Access Violation (in module "ADVPCB.DLL") being encountered, accompanied by a "Runtime error 216" message. |
| 72952 | With the PCB.Polygon.AdvancedPour option enabled (Advanced Settings) and for a specific Rigid-Flex design, a specific polygon pour could not be repoured. ( BC:28281 ) |
###### Wire Bonding
| 72835 | Where a bond wire, connecting from a die pad to a bond finger, had been specified as having 'No Net', DRC would incorrectly trigger an Un-Connected Pin rule violation. |
|---|---|
###### 3D-MID Design
| 72714 | With a specific 3D-MID design, attempting to export the board as a STEP file (using the File » Export » 3D-MID command) would result in an Access Violation (in module "A3dEntry.dll") being encountered. |
|---|---|
| 72719 | In a specific 3D-MID design, a placed custom pad with a donut-like shape, was being presented in the design space with a circular pad shape. |
| 72907 | With a specific 3D-MID design, attempting to export the board as an IGES or Parasolid file (using the File » Export » 3D-MID command) would result in an Access Violation (in module "A3dEntry.dll") being encountered. |
| 72909 | With a specific 3D-MID design, attempting to export the board as an IGES file (using the File » Export » 3D-MID command) after routing new traces on the 3D substrate, would result in an Access Violation (in module "A3dEntry.dll") being encountered. |
###### Multi-board Design
| 72413 | With the PCB.UseOpenCascade790 option enabled (Advanced Settings) and after exporting a child PCB of a multi-board design to STEP 3D format, attempting to open the multi-board assembly document would lead to the error "Unable to load DLL 'Altium.MultiBoardAssembly.Engine.dll' or one of its dependencies: The specified procedure could not be found..." being encountered. |
|---|---|
| 73231 | The feature to use the Open CASCADE library for geometric modeling of a multi-board assembly document (*.MbaDoc), delivered by the System.MBAEngine.UseOpenCascade option (Advanced Settings), is now officially made Public with this release (ON by default). |
###### Harness Design
| 72637 | As part of Harness Design - Defaults (within Altium Designer's Preferences), the default 'Pin Length' for the Pin primitive has been increased from 0.5 mm to 7.5 mm. |
|---|---|
###### Platform
| 69301 | With this release, Altium Designer switches from using .NET 8 to .NET 10. |
|---|---|
| 72022 | When attempting to sign in to Altium Designer in China using a WeChat account that was not linked to an Altium 365 account, the sign-in dialog would remain stuck with the message "Signing in, please wait...", instead of advising the user to link their Wechat account to their Altium 365 account and try again. |
| 72658 | A change made to the Name or Value of a project parameter (on the Parameters tab of the Project Options dialog) was being applied, even if the change was cancelled, and the dialog was backed out of without clicking OK. ( BC:28367 ) |
| 73235 | The feature to use version 7.9.0 of the Open CASCADE library for processing of 3D geometry in Altium Designer, delivered by the PCB.UseOpenCascade790 option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 73239 | When attempting to show differences between a PCB document and a specific Protel netlist (using the Choose Documents To Compare dialog in its Advanced mode), the error "startIndex ('-3') must be a non-negative value. (Parameter 'startIndex') Actual value was -3..." would be encountered. |
| 73684 | Due to technical difficulties when releasing extensions to public for the Altium Designer 26.12 release, some older versions of extensions were being served incorrectly that did not match the versions required by this latest release of Altium Designer. New extensions have been released. You will need to update all extensions to ensure errors in the form "Method not found" no longer arise. ( BC:28437 , BC:28441 ) |
###### Data Management
| 60639 | In some cases, and for a Workspace project or project under external version control, attempting to compare revisions of a library file (e.g., a PCBLib) through the Storage Manager panel and cross-probe to any difference listed in the subsequent Differences panel, would lead to the error "Object reference not set to an instance of an object..." being encountered. ( BC:27168 ) |
|---|---|
| 62359 | After importing Preferences after an update (or after having removed Preferences from the installation), the 'Cache Folder', defined on the Data Management - SVN Libraries page of the Preferences, would revert back to the default path. |
| 63368 | When configuring a project for release with the Project Releaser, changing the target revision for any given data set would take two attempts to be fully applied. |
| 68731 | When creating a Jira issue through a placed comment in the design space, additional fields are now available for specifying 'Fix versions', 'Labels' and 'Components'. |
| 69282 | The design release process (using the Project Releaser) would fail if an Output Job included a 'Copy Files' PostProcess output configured to copy a folder that included at least one .html file. ( BC:25277 ) |
| 71184 | When attempting to release a PCB design project with the Project Releaser, and with a configured Output Job file that included an Ansys EDB export output, the release would fail at the EDB generation step. |
| 72210 | When defining a variant and using the Drawing Style dialog to configure appearance of component/parameter variations on schematic documents, changes to the 'Font' for text-related options could be set but would not be applied, and would be reset when the dialog was next accessed. ( BC:28083 ) |
| 72474 | Updated the naming for a couple of violation types associated with validating a Workspace component (on the Data Management - Component Rule Checks page of the Preferences). 'Duplicate Component by PCL' is now 'Duplicate Component by Part Choices' and 'Model revision is Out Of Date' is now 'Model Revision is Out Of Date'. |
| 72549 | In a specific case, it was not possible to save a change to the value of a Link-type parameter, when editing a Workspace component in the Component editor (in its Single Component Editing mode). ( BC:28206 ) |
| 72617 | With multiple Workspace components open for editing in the Component editor (in its Batch Component Editing mode), columns were being presented for entities in the lower grid even though their associated 'Show' option was disabled (in the Required Models/Parameters region of the editor). ( BC:28191 ) |
| 72726 | Where a defined component uses parameters to define its Name and/or Description, making a change to its associated component template and saving back to the connected Workspace, with the option to update items related to it, would result in the Name/Description losing their parameter references and becoming static text values. ( BC:28216 ) |
| 72829 | When creating an ActiveBOM document for a design, based on a default ActiveBOM document (defined on the Defaults tab, on the Data Management - Templates page of the Preferences), the document would appear blank on first open, with no components presented. ( BC:28230 ) |
| 72868 | When using an applicable and enabled process workflow to create a new PCB design project with initialization in a PLM, it was not possible to enter login credentials, in the Login Credentials dialog, in order to sign in to that PLM instance. |
| 72978 | In a specific case and with a specific connected Workspace, there were considerable delays experienced when initially accessing folders and items through the Explorer panel, initially accessing the Component editor to create a new Workspace Library component and, within the Component editor, initially adding an existing symbol/footprint. |
| 73052 | In some cases, closing an Output Job document while fabrication data from it was still being generated and loaded into a CAM document, would result in an Access Violation (in module "WorkspaceManager.DLL") being encountered. |
| 73154 | In some cases when attempting to create a new variant for a PCB design project, using the Variant Management dialog (UI.ModernVariantsManager option disabled in the Advanced Settings dialog), Altium Designer would either throw an exception or terminate. |
###### Import/Export
| 67766 | The name and designator text for pins have been restored to their original font size, when opening and viewing the schematics for an imported OrCAD design within Altium 365's Web Viewer. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
|---|---|
| 69922 | In some cases when importing an Allegro design, the Dielectric Constant (Dk) for top and bottom solder layers was being imported with the incorrect value. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 70278 | When importing an OrCAD design, empty footprint parameters were being incorrectly populated with values, instead of remaining empty as expected. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
| 71451 | When importing an Allegro design, with solder mask layers set to dielectric with LPI material, the layer stack for the generated PCB in Altium Designer would incorrectly show the thickness for these layers (Top Solder and Bottom Solder) as 0, resulting in an incorrect calculation of the total board thickness. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 71943 | When exporting a specific PCB into Ansys EDB format, some solid regions were being incorrectly converted to voids. |
| 72452 | After importing a specific Allegro design, certain pads of a particular component were shifted with respect to their coordinates, in relation to the original source design. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 72454 | When importing an Allegro design, components using rounded rectangular pads would be imported with incorrect corner rounding. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 72455 | When importing a specific Allegro design, some component pads were being imported with incorrect pad shape. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 72458 | When importing a KiCad design, mounting pads declared as 'np_thru_hole' (non-plated through holes (NPTH)), were incorrectly being converted to plated through holes (multi-layer pads with the 'Plated' property enabled). |
| 72463 | After importing a specific Allegro design, certain pads of a particular component were missing solder mask openings on the Top Solder layer. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 73016 | The Allegro2Altium.bat file, a batch file included in your Altium Designer installation and used to convert an Allegro binary (*.brd or *.dra) file to ASCII format (*.alg) when Allegro is not on the same PC as Altium Designer, was found to be not working correctly. The entries for 'SYM_BOX_X3' and 'SYM_BOX_X4' have now been corrected to 'SYM_BOX_Y1' and 'SYM_BOX_Y2', respectively. |
## Version 26.11.1
*Altium Designer Develop – Released: 14 October 2026, Version 26.11.1 (build 5)
Altium Designer Agile – Released: 14 October 2026, Version 26.11.1 (build 28)
Altium Designer – Released: 14 October 2026, Version 26.11.1 (build 5)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_11)
###### Schematic
| 71187 | In some cases when attempting to add a footprint to a component from an Integrated Library, using the Footprint Manager, an Access Violation (in module "WorkspaceManager.DLL") would be encountered. |
|---|---|
| 71993 | In a specific design, the pin parameters for a particular connector on one of the design's schematic documents were not being displayed. |
| 72050 | With a hierarchical VCS-controlled project open locally and one of its remote documents also open using the History & Version Control » Open Remote Document Version command (opening that document as a free document), attempting to jump from a sheet entry to a corresponding port (or vice versa) in the local project would result in an Access Violation (in module "AdvSch.dll") being encountered. |
| 72266 | The Parameter Table Editor dialog would show all objects, even when the option to include 'Selected Objects Only' was enabled. ( BC:28074 ) |
###### PCB
| 69927 | For a specific design, Online DRC failed to observe a defined Board Outline Clearance design rule, allowing track to be routed inside a clearance boundary. |
|---|---|
| 70815 | In a specific case and when attempting to open a particular PCB, the error "Object reference not set to an instance of an object" would be encountered. |
| 70982 | In some cases when working within a PCB document, an Access Violation (in module "Altium.PCB.DataModel.X.dll") would be encountered. |
| 71068 | For a via defined with 'Direct' connection style to polygon pours, if that via was placed within a same-net hatched polygon pour (set to 'Pour Over All Same Net Objects'), but did not touch any of the pour's hatching tracks, it was electrically unconnected, resulting in an Un-Routed Net rule violation. This release enhances support for when a pad/via is placed inside a hatched polygon pour of the same net but in a way that it does not touch tracks of the polygon pour. Now, connection is made to the nearest tracks of the polygon pour using additional tracks. (Requires the PCB.Polygon.AdvancedPour advanced settings option to be enabled). ( BC:26380 , I:26384 ) |
| 71081 | When viewing a PCB in 3D Layout mode, double-clicking on a component (with an associated 3D body) and choosing to select the component from the pop-up selection window, would always result in the 3D body being presented in the Properties panel, rather than that component. |
| 71542 | When interactively routing with the Auto Shrinking option enabled and routing Width set to its maximum value, the track would not observe constraints defined in the Board Outline Clearance design rule. |
| 71641 | In some cases when working with a PCB in 3D Layout View mode, an Access Violation (in module "NvPresent64.dll") would be encountered. |
| 71749 | In some cases when attempting to save an older format PCB document into a later format, the error "EIntfCastError: Interface not supported..." would be encountered. |
| 71820 | In a specific design and with the PCB.Polygon.AdvancedPour option enabled (Advanced Settings), repouring all polygon pours, then closing the PCB without saving changes, would result in a silent crash of Altium Designer. |
| 71917 | In some cases when attempting to merge detected differences when using the PCB CoDesign feature, the error "object reference not set to an instance of an object" would be encountered. |
| 71998 | In some cases when moving/editing design primitives in such a way as to cause a design rule violation, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 72194 | Where keepout track passed through a hatched polygon pour and the applicable Clearance rule for was set to zero, attempting to repour would result in only partial repour of the polygon. ( BC:3579 , mentioned as an issue in the Comments) |
| 72197 | In some cases, with the PCB.Polygon.AdvancedPour option enabled (Advanced Settings) and after performing an interactive process such as routing through a polygon pour, repouring of polygon pours would not work on the first attempt. ( BC:28029 , BC:28041 ) |
| 72222 | When removing teardrops from selected pads within the area of a polygon pour cutout and with the Objects option set to 'Selected only', teardrops for other, non-selected pads within the cutout, were being incorrectly removed. |
| 72224 | For a specific PCB, and where the 'Pad Vertices' and 'Pad Edges' options were enabled ('Objects for snapping' region of Board Options) and placed pads existed on the Multi-Layer with pad size (X/Y dimensions) = 0 and Hole Size = 0, a memory leak was experienced, with memory usage for Altium Designer continually increasing during PCB editing and retained until the software was completely restarted. ( BC:27907 ) |
| 72228 | For a PCB library component with donut-shaped pads defined for its Top and Bottom layers, flipping the component from Top to Bottom layer during placement from the library (or placing from the library directly onto the Bottom layer) would result in the X-Size and Y-Size values for the Bottom layer pads incorrectly becoming the same as those defined for the Top layer. ( BC:27439 ) |
| 72236 | When deleting a polygon pour using the Polygon Pour Manager dialog, whatever was under the 'Delete' command ,on the dialog's right-click context menu, was being erroneously acted upon. If the Delete command was over another polygon entry, that polygon was also being incorrectly deleted (in addition to deleting the correct one). If the Delete command was over a layer heading entry, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 72298 | In some cases, with the PCB.Rendering.DrawArcBaseGeometry option enabled (Advanced Settings) and for a PCB library containing a footprint model with placed graphics (e.g., a defined company logo), the 3D view of the footprint model was not able to be rendered in the Components panel, resulting in an Access Violation (in module "ADVPCB.DLL") being encountered. |
| 72616 | With Windows system locale (in Region Settings) set to 'Chinese (Simplified, Mainland China)' and the 'Use localized resources' option enabled on the System - General page of Preferences, restarting Altium Designer and attempting to open any PCB document would result in an Access Violation (in module "ADVPCB.DLL") being encountered. |
| 72715 | Attempting to edit the physical nets for a PCB, through the Configure Physical Nets dialog, would result in an Access Violation (in module "ADVPCB.DLL") being encountered. ( BC:28181 ) |
| 72746 | With the PCB.Polygon.AdvancedPour option enabled (Advanced Settings) and in a design featuring a board region with added stiffener, adding coverlay would incorrectly create 'Zero Area Polygons', with the coverlay not visible with the board in 3D View nor included in generated fabrication files. ( BC:28219 ) |
###### Constraint Manager
| 72052 | In some cases when creating differential pairs from xNets, it was possible to create a duplicate xNet differential pair, resulting in the error "An item with the same key has already been added..." being encountered. |
|---|---|
###### Wire Bonding
| 71824 | Wire bonding was not being displayed correctly in the Board Section View, Component View and Board Isometric View of a Draftsman-based manufacturing drawing document (*.PCBDwf). |
|---|---|
###### Harness Design
| 72478 | In some cases, the Layout Drawing view was not visible after importing changes from a harness design's layout drawing into its harness manufacturing drawing. ( BC:28069 ) |
|---|---|
| 72562 | For a specific harness design, attempting to import changes into the harness manufacturing drawing from the underlying layout drawing would result in the error "System.ArithmeticException: Function does not accept floating point Not-a-Number values" being encountered. |
###### Platform
| 71586 | In some cases when viewing a browser-related element within Altium Designer using WebView2 (e.g., the Home page), the error "System.Runtime.InteropServices.COMException: The object invoked has disconnected from its clients..." would be encountered. |
|---|---|
| 72010 | For users of the extensions 'EMI Design Rule Checker' or 'Plane Resonance Analyzer', attempting to launch those features from the main menus in a PCB document would result in termination of Altium Designer. |
| 72208 | Where multiple users are using the same computer, only the user who originally installed Altium Designer would be able to start it successfully. Other users would encounter the error "Runtime Error 217". |
| 72437 | With the UI.ProjectOptions.SearchPaths option enabled (Advanced Settings) and having added a search path to the Search Paths tab of the 'Options for Project' dialog, clicking on the Refresh List button would result in the error "Type 'Altium.WorkspaceManager.DataModel.SourceDocumentAdapter' has a ComVisible(false) parent..." being encountered. ( BC:28114 ) |
| 72461 | Additional 'Third Party' notices, that were removed from the Copyright notices dialog in Altium Designer 26.10, have been added back in this release. |
###### Data Management
| 59358 | In some cases while working with the Project Releaser, an Access Violation (in module "ProjectReleaser.dll") would be encountered. |
|---|---|
| 63077 | It was not possible to rename a harness wiring model through the Component editor, when configured in its Single Component Editing mode. In some cases, the preview of the model would also disappear. |
| 63161 | When placing a comment in a document of a design that had been shared and assigning it as a task to a specific user, the task was being created without the assignee. |
| 64044 | After sharing a Workspace project with an external user (not a member of that Workspace) and adding a task (assigned to them) through the browser interface, that task was not displayed for them in Altium Designer's Comments and Tasks panel (after opening the 'Shared With Me' project) unless they were connected to the Workspace. |
| 65819 | When creating a new Jira Issue from a placed comment, '(optional)' labels have been added to better indicate which fields (Description and Assignee) are optional. |
| 69464 | When releasing changes to a Workspace model into a new revision, you now have the ability (for those with assigned operational permission) to preserve the current lifecycle state for associated Workspace components that reference that model. The current lifecycle state of the model itself is no longer preserved. Note that this applies only to a Workspace on the Altium Platform. ( BC:27174 ) |
| 70222 | It was not possible to paste fractional values into existing template-sourced parameters, when editing components in the Component editor (in its Batch Component Editing mode). Such values would be rounded to the nearest integer value. |
| 71432 | Defined process-based workflows for a connected Workspace, available from the Project Activities and Project Releaser sub-menus, were not being updated when switching between connected Workspaces, resulting in the error "Process definition not available", when attempting to invoke them. |
| 71524 | When releasing a component or design project into a connected Workspace for the first time and creating the related item(s) in that Workspace, a CMD script is no longer run in the temporary folder (e.g., C:\Users\<UserName>\AppData\Local\Temp) to create a Zip (using 7za.exe) of those items for upload to the Workspace. |
| 71783 | When releasing a design project using the Project Releaser, it was incorrectly possible to get into a state where existing data for a previous release (e.g. Fabrication data set) was being modified with that of a later release. |
| 71798 | Enhanced the filtering controls in the Comments and Tasks panel. The default filtering state is for all types to be enabled (Comments, Tasks and Jira Issues), the scope ('Current document'; moved from the settings window) to be disabled and all assignees (assigned tasks or Jira issues) to also be disabled. The filter button will now turn blue only if the filtering state is not the default. In addition, a 'Clear Filters' control is available to quickly return filtering to its default state. |
| 71807 | Added the ability to copy-paste system parameters when editing a component template, with the ability to paste between template documents. ( I:27691 ) |
| 71893 | When using the Component editor in its Batch Component Editing mode, and where a defined component uses parameters to define its Name and/or Description, making a copy of that component now keeps the use of those parameters in the Name/Description fields for the new component, instead of plain text. |
| 72320 | When defining operation permissions for a connected Workspace (through the Edit Operation Permissions dialog), it was not possible to add the 'Workspace Members' entity back, if removed from a particular operation type. |
| 72354 | When using the Operations » Export Grid command with selected components in the Explorer panel (in Classic View or Components View) and the 'Show only latest' option is enabled, only the latest revisions of those components will now be exported and not all revisions, as was the case previously. |
| 72566 | When configuring a Bill of Materials report (direct or through an OutJob), attempting to modify filtering through the Filter Editor dialog would lead to the error "Object reference not set to an instance of an object" being encountered. |
###### Import/Export
| 68628 | When importing a KiCad version 9 or 10 design file, layer mapping was incorrect, with mechanical layers being mapped to signal layers. |
|---|---|
| 72009 | When importing a KiCad version 10 design file, net information was not being imported, resulting in copper primitives set to 'No Net'. |
## Version 26.10.1
*Altium Designer Develop – Released: 9 September 2026, Version 26.10.1 (build 6)
Altium Designer Agile – Released: 9 September 2026, Version 26.10.1 (build 26)
Altium Designer – Released: 9 September 2026, Version 26.10.1 (build 5)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_10)
###### Schematic
| 70630 | It was not possible to add/edit the Pin Swap Group for a pin of the active symbol in the Schematic Library editor, through the SCHLIB List panel. In addition, if Pin Swapping had not yet been defined for a pin, clicking on the Pin Swap Group cell for that pin in the SCHLIB List panel would result in the error "List index out of bounds" being encountered. ( BC:27524 ) |
|---|---|
| 70843 | When placing a blanket on a schematic, if the last left-click didn't create a corner before right-clicking, the feature would end without blanket creation, rather than closing the loop automatically. ( BC:27593 ) |
| 71848 | When opening a design project created prior to Altium Designer 21.9, the 'New Indexing of Sheet Symbols' option (on the Options tab of the Project Options dialog), while displayed as enabled, was confusingly treated as being disabled by the Compiler unless the dialog was saved with any changes being made. Now, this option is disabled by default when opening such a legacy design and must explicitly be enabled to avoid unexpected changes in the compilation results. |
###### PCB
| 70006 | In some cases when working with the via shielding feature in a PCB document, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
|---|---|
| 70007 | In some cases when using the Query Builder while defining a custom query for a rule in the PCB Rules and Constraints Editor dialog, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 70192 | Introduced the concept of 'Rule Sets' to the PCB Rules and Constraints Editor dialog, allowing for the efficient grouping and reuse of a set of design rules specific to, for example, an interface or manufacturer. You can quickly view and manage constituent rules within a set, switch between applied sets of rules, and export/import rule sets for optimal portability. |
| 70730 | In some cases when attempting to import a PCB document created with Altium CircuitMaker, the error "Object reference not set to an instance of an object" would be encountered. |
| 71136 | In a specific case, deleting a particular Matched Lengths design rule (through the PCB Rules and Constraints Editor dialog) and then saving the PCB, would result in an Access Violation (in module "ADVPCB.DLL") being encountered. |
| 71456 | For a specific design, using the automatic length tuning feature to match phase (set to 'Within Pair Matching' and with specific constraints) would result in one side of a differential pair becoming 'over tuned', rather than phase matched as expected. ( BC:27828 ) |
| 71617 | When configuring advanced object visibility for objects on the silkscreen layers (via the View Configuration panel), changes to the visibility of track was not reflected back in the design space. ( BC:28130 ) |
| 71639 | In some cases when creating a new polygon pour from a board outline (through the Polygon Pour Manager dialog), and with the default pour mode for a polygon set to 'Hatched' in preferences, the error "Object accessed after being destroyed..." would be encountered. This error would also be encountered when attempting to close the Polygon Pour Manager dialog while the auto-generation of polygons was still in-progress. ( BC:28154 ) |
| 71642 | In some cases when moving placed primitives from a signal layer to a non-signal layer and then using the Undo command, an Access Violation (in module "X2.EXE") would be encountered. |
| 71694 | When creating a BGA, BQFP, CAPAE, CHIP, Chip Array, CQFP, DFN, LCC, LGA, MOLDED, PLCC, PQFP, PQFN, QFN, QFN-2ROW, SOIC, SON, SOP/TSOP, SOT143/343, SOT223, SOT23, SOT89, SOTFL, or Wire Wound package footprint model using the IPC Compliant Footprint Wizard, the generated STEP model was being incorrectly created using 'Nominal' dimensions, instead of 'Maximum' dimensions as expected. ( BC:27929 ) |
| 71739 | Added a new advanced settings option 'PCB.IPCWizard.DedicatedLayerAssignment' that, when enabled, assigns dedicated layers for Component Center and Designator primitives and automatically creates Assembly/Courtyard layer pairs, when creating footprint packages through the IPC Compliant Footprint Wizard. Keep this option disabled to prevent compatibility issues with existing libraries and templates that were created prior to Altium Designer 26.7. |
| 71740 | In some cases when generating ODB++ fabrication data, small size arcs would be incorrectly exported as circles, causing unexpected short circuits between different nets in a design. |
| 71808 | Due to an issue raised that affects NC Drill and ODB++ outputs, the 'Via Instancing' feature, delivered by the PCB.ViaInstancing option (Advanced Settings), is now returned to the Open Beta state with this release, to allow for investigation. |
| 71869 | For a specific PCB and for some vias of type IPC 4761 Type 7, the 'Capping' via feature, defined through a via template in a Pad Via Library, was not being brought into the PCB design after placing such vias from the PCB Pad Via Templates panel. The 'Capping' feature was not present for such a selected via in the Properties panel and, as a result of this feature missing, nothing was displayed for these vias on the Capping layer within the PCB design space, nor in generated outputs. |
| 71967 | In some cases when switching to the Document View from within the PCB Rules and Constraints Editor dialog, the error "Object reference not set to an instance of an object" would be encountered. |
| 72015 | In some cases, with the PCB.ViaInstancing option enabled (Advanced Settings) and after using the 'Remove Unused Pad Shapes' feature, the annular rings for some pads were not being displayed correctly in the design space (all was correctly present in generated manufacturing files). ( BC:28010 ) |
| 72204 | For a specific board, deleting a particular component would result in an Access Violation (in module "ADVPCB.DLL") being encountered. In addition, and for the same board, attempting to fix issues after running a health check of the board, would result in Altium Designer 'freezing'. |
###### Wire Bonding
| 71242 | When exporting a design containing wire bonding to the HyperLynx ASCII file format (*.HYP), an additional layer was being added under the bottom layer, rendering the stackup unusable. ( BC:27701 ) |
|---|---|
###### Harness Design
| 71006 | Added the ability to freely adjust the Width and Height of a cable, shield or twist object placed in a wiring diagram. With an object selected, a new control in the Properties panel allows you to switch between locked dimensions (default, keeping a height:width aspect ratio of 2:1) or unlocked (freely changing the dimensions as desired). Graphical editing of the object (through dragging of its editing handles) follows the setting of this control accordingly. ( I:25518 ) |
|---|---|
| 71303 | A layout label attached to a bundle now follows the orientation of that bundle. |
| 71865 | After selecting the segment view for a bundle in a layout drawing and deleting it, the selection 'circle' would incorrectly remain displayed in the design space. |
###### Platform
| 69062 | Added a new advanced settings option 'PCB.UseOpenCascade790' that, when enabled, switches to use version 7.9.0 of the Open CASCADE library for processing of 3D geometry in Altium Designer. |
|---|---|
| 71469 | When using Altium Designer Develop with the Chinese UI localization, the warning text that appears when all authoring spots are taken was incorrectly translated. |
| 71710 | The detailed section containing copyright trademarks and registered trademarks has been removed from the Help » About window. In addition, the content in the Copyright notices dialog has been streamlined, with a link to the Copyrights & Trademarks page on altium.com. |
| 71832 | With the System.ViewOnlyMode.Support option disabled (Advanced Settings), attempting to create or open a harness or multi-board project would result in an Access Violation (in module "WorkspaceManager.DLL") being encountered. ( BC:28124 ) |
| 71845 | Attempting to create a new project in a folder where the user has no write access, would result in the error "Could not find a part of the path "<Path>"..." being encountered. |
| 71982 | In some cases, off-site installation of Altium Designer would fail with the error "Server SSL certificate is invalid" being encountered. |
| 72028 | In some cases when generating PDF documentation using the Smart PDF feature and the same PDF is already open in a third party PDF viewer, the error "One or more errors occurred. (Index was outside the bounds of the array)..." would be encountered, rather than an indication that the PDF is in use by another program, and to close it in that other program first. |
| 72314 | When Windows Smart App Control is enabled, "Runtime error 216" would be encountered on startup due to blocking module Altium.PlatformAPIClient.dll as not signed. ( BC:28113 ) |
###### Data Management
| 57463 | The Open Project (and associated Select columns) dialogs were employing case sensitivity for column naming, so would display multiple, separate columns instead of a single column. |
|---|---|
| 70907 | The Custom Parts Provider Synchronization feature has been enhanced to include additional Category and Datasheet system parameters in an underlying Custom Parts Provider Synchronization Configuration document (*.PrtSync). |
| 70911 | The Custom Parts Provider Synchronization feature has been enhanced to include support for custom parameters in a Custom Parts Provider Synchronization Configuration document (*.PrtSync). |
| 71005 | In some cases, Altium Designer would freeze while attempting to reconnect to the previous Workspace. |
| 71193 | In some cases when accessing the Explorer panel with the Library Health view or a project view active, selection of Workspace Items/Revisions during Part Request (through workflows) submission would not be possible and active Part Request workflows would become non-functional for the remainder of the current Altium Designer session. |
| 71286 | When using the Altium Designer Custom Parts Provider Synchronization feature to map supplier data from a specified database source to Workspace supply chain data, support has been added for presenting Category and Datasheet system parameters, as well as any custom parameters (defined in an underlying Custom Parts Provider Synchronization Configuration document (*.PrtSync)) in the Manufacturer Part Search panel. This requires the 'EDMS.CustomOffersMerge' advanced settings option to be enabled, which merges supplier data from your configured Custom Parts Provider with the Altium Parts Provider, to present all supplier information combined (Note: The 'Supplier Data Merging' feature is only available when connected to a Workspace on the Altium Platform that has BOM Portal enabled). |
| 71373 | After manually adding a managed component (from the connected Workspace) to a project's ActiveBOM, if that component was subsequently edited and released as a later revision, it was not possible to update it to that later revision from within the ActiveBOM (the Operations » Update to the Latest Revision command was unavailable (grayed out) on the right-click menu). ( BC:27687 ) |
| 71457 | It is now possible to use parameters to define the Name and/or Description when creating a new component (or editing an existing released component) in the connected Workspace (e.g., [ParameterName1]_[ParameterName2]), provided the parameters (with values) have been defined for the component. |
| 71598 | The 'JWT for user identification/authentication' feature, delivered by the EDMS.CloudLoginByJWT option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 71724 | In a specific case, attempting to access the Design Reuse panel would result in the error "Additional non-parsable characters are at the end of the string..." being encountered. |
| 71795 | For a specific design and after making changes to component parameters through the Properties panel when using the Variant Manager (UI.ModernVariantsManager option enabled in Advanced Settings), attempting to generate a PDF of schematic prints from an Output Job file would result in the error "Object reference not set to an instance of an object..." being encountered. |
| 71830 | When using the Component editor in its Single Component Editing mode, the Name field has been enhanced with respect to its search functionality. Searching will now only begin after entering at least two characters, with hint text to highlight this. |
| 71841 | When creating a Database Library, it was not possible to enable the 'Visible On Add' option for a parameter directly in the parameters grid. In addition, while it was possible to enable the option using a command on the right-click context menu, the option would be disabled after saving and reopening the DbLib file. |
| 72173 | For a specific design and after making changes to component parameters through the Variant Management dialog using the old Variants Management feature (UI.ModernVariantsManager option disabled in Advanced Settings), attempting to generate a PDF of schematic prints from an Output Job file would result in the error "Object reference not set to an instance of an object..." being encountered. |
###### Import/Export
| 71440 | When importing some Allegro designs, the Top Paste layer was incorrectly being presented for some components, even though the layer was absent for them in the original Allegro source. |
|---|---|
| 71445 | When importing a specific Allegro design, incorrect pad sizes were being generated for a particular component on the Top layer. |
## Version 26.9.1
*Altium Designer Develop – Released: 5 August 2026, Version 26.9.1 (build 9)
Altium Designer Agile – Released: 5 August 2026, Version 26.9.1 (build 46)
Altium Designer – Released: 5 August 2026, Version 26.9.1 (build 10)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_9)
###### PCB
| 66357 | Introduced a new, advanced polygon pour engine that not only improves quality and performance, but also produces 'true arcs' instead of approximations. In conjunction, a new, advanced 'Dynamic Polygon Pour' feature is also introduced, enabling the ability to repour polygons on-the-fly (dynamic pouring) during interactive commands (e.g., interactive routing or interactive sliding), when the 'Repour Polygons After Modification' option is chosen (PCB Editor - General page of Preferences). Note that this is an early preview of the new pour engine which, in this first-step implementation, applies to solid polygon pours only. |
|---|---|
| 67639 | In a specific design, copying and pasting a skip via would result in the via layers being changed. ( BC:26449 ) |
| 70679 | Added a new advanced settings option 'PCB.Rendering.DrawArcBaseGeometry' that, when enabled, adds support for the rendering of true arcs in both the PCB editor and PCB Library editor design space, instead of approximations. This support extends across 2D/3D Layout Modes (and Board Planning Mode for the PCB editor) and can be seen for polygon pours (solid, hatched, none), polygon pour cutouts, the selection contour for polygon pours and regions, regions, solder mask and paste mask expansions, net highlighting, clearance boundaries, and violation overlay (separate polygon pour on region or polygon pour). Note: True arc rendering requires the Advanced Polygon Pour engine to also be enabled – available when the PCB.Polygon.AdvancedPour option is enabled in the Advanced Settings dialog. |
| 70893 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings) and a group of pads selected in the design space, attempting to use string substitution in the Designator field (in the Properties panel) would result in literal use of the entry for all pad designators, rather than substitution performed as expected. ( BC:27612 ) |
| 71113 | Enhanced handling of rules when importing one or more rule sets (in a .rul file) with the same name(s) as those that already exist. Three actions are now available to handle the imported rules within a set: 'Add to existing rules' (add the imported rules, renaming those with duplicate names), 'Add and replace matching rules' (add the imported rules, replacing existing rules with the same names), and 'Replace all' (remove all existing rules in the set and import the selected rules). ( BC:27821 ) |
| 71331 | When interactively routing using the 'Any Angle' corner style, weak glossing and conflict resolution set to 'HugNPush Obstacles', setting a high Miter Ratio (e.g., 20x) would cause Altium Designer to freeze, requiring termination by the Windows Task Manager. ( BC:27782 ) |
| 71349 | In some cases, keepout regions placed on signal layers (i.e., not the Keepout Layer) were not being rendered in the design space. They could, however, still be selected and functioned correctly. ( BC:27919 ) |
| 71412 | After using the Edit » Move » Rotate Selection command, the value entered in the Rotation Angle dialog was not being remembered. ( BC:27805 ) |
| 71427 | When generating a PDF of PCBLIB Prints through an Output Job file, for a project containing more than one PCB Library and with the Data Source set to 'All PCBLIB Documents', the error "Object reference not set to an instance of an object..." would be encountered. |
| 71543 | In a specific case when using the IPC Compliant Footprint Wizard to create a PQFN footprint, disabling the 'Use calculated footprint values' option on the PQFN Footprint Dimensions page of the Wizard, and setting X1 to 0.25 and Y1 to 0.6, would lead to Altium Designer freezing. ( BC:27875 ) |
| 71595 | Polygon pours were not being displayed in the Members region of any defined Polygon Classes, in the Object Class Explorer dialog. ( BC:27899 ) |
| 71638 | When generating outputs for a PCB directly from the PCB editor's File menu (e.g., Gerber, ODB, etc.), and with the option to 'Use separate folder for each output type' enabled on the Options tab of the Project Options dialog, the generated output was not being created in the expected sub-folders. |
| 71669 | In some cases after adding stitching vias to a net in a design, false Clearance Constraint rule violations would be flagged by the Online DRC. ( BC:27917 ) |
| 71809 | In a specific design and with the PCB.ViaInstancing option enabled (Advanced Settings), some IPC 4761 via drill holes were not being exported in generated NC Drill and ODB++ outputs. |
###### CAMtastic
| 67163 | If attempting to import, twice, ODB++ data (without signal layers) into a new CAMtastic document, an Access Violation (in module "CAMDXP.dll") would be encountered. |
|---|---|
| 70762 | In some cases when working with generated ODB++ fabrication data in the CAMtastic editor, an Access Violation (in module "CAMDXP.dll") would be encountered. |
###### Wire Bonding
| 66450 | For a specific design with embedded components, die pads were not being correctly rendered on the 3D die bodies in those cavities, when viewing the board in 3D Layout mode. |
|---|---|
###### Harness Design
| 58777 | Added support for the ‘free’ rotation of a physical model view of a component within a layout drawing. Now, you can set a custom rotation angle – either by graphical rotation of the model in the design space itself, or by direct entry of the required angle in the Properties panel (with the physical model view selected). ( I:25235 ) |
|---|---|
| 68450 | Added support for reassignment of bundle objects in a layout drawing, where a wire could traverse more than one path between its source and destination connectors. By default, that wire will automatically be assigned to the shortest bundle path, but now you have the ability to override this. A new control - 'Assign Objects to Bundle' - will appear at the bottom of the Bundle Objects section of the Properties panel (with the Bundle selected in the design space), and only when an alternative routing path exists. This gives you access to a dialog with which to move objects (wires/cables) between the applicable and valid bundles. As part of this functionality, the previous 'Objects assigned to the bundle' drop-down field (and its related object selection entries), has been removed. |
| 70569 | Added support for placing a 'Segment View' of a chosen bundle segment into a layout drawing, presenting the wires that are inside that segment (individual wires, twisted pairs of wires and wires that are part of cables), allowing to see clearly how those wires physically fit together inside the harness bundle segment. Each wire is labeled, colored using the wire's defined color, as well as its thickness scaled based on the value for its 'Thickness' parameter. |
###### Platform
| 70878 | A vertical scrollbar has been added to the menu associated with the Active Server control at the top right of the design space, allowing you to easily access all of the Workspaces available to you, especially where you have shared access to a considerable number of Workspaces. |
|---|---|
| 71353 | In some cases, where the software had been configured to auto save into a folder that had not been created yet, the error "Access to the path "<PathName>" is denied." would be encountered. |
| 71518 | Where the project file for a PCB design somehow contained duplicate sections, attempting to open it through the Open Project dialog would result in an exception being encountered. If the project was dragged from the Windows File Explorer onto the Projects panel, the project would appear empty, with no documents loaded. |
| 71605 | Issues had been experienced with the automated backup feature. In some cases with the feature enabled, only a single backup would ever be created. In other cases, disabling the feature would result in a backup being created. ( BC:27924 , BC:27992 ) |
###### Data Management
| 70755 | The Components panel has been enhanced with respect to its usability when initially accessed. The 'All' category is now expanded by default (in normal and compact modes) and the Categories pane made visible when switching to Normal mode. In addition, the details section is made visible/expanded in both modes. |
|---|---|
| 70863 | When connected to a Workspace with no valid subscription, choosing that Workspace in the Locations region of the Open Project dialog would result in the error "Object reference not set to an instance of an object" being presented (within the dialog itself). |
| 70944 | When attempting to release a properly defined net tie component to a connected Workspace, running a Component Rule Check would result in false 'Shorted Copper Connection' violations. |
| 71092 | The 'Supplier Data Merging' feature, delivered by the EDMS.CustomOffersMerge option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 71325 | The search feature in the Explorer panel would return a lot of unrelated components when the search string included the equals ('=') character. ( BC:27743 ) |
| 71356 | When attempting to generate output from an Output Job file, into a specified folder (in the linked Output Container) that had no write access at the OS level, the error "Access to the path "<PathName>" is denied." would be encountered. |
| 71421 | When releasing a specific PCB design project using the Project Releaser, and using the Compare Gerber feature for generated Gerber fabrication data at the 'Review Data' stage, the error "Unable to cast COM object of type 'System.__ComObject' to interface type 'DelphiObjects_Interfaces.IWSM_DelphiServiceConcentrator'..." would be encountered. |
| 71438 | After checking out a design project from an external SVN VCS repository, that project would not be automatically opened in the Projects panel. ( BC:27835 ) |
| 71541 | When attempting to generate a PDF of schematic prints through an Output Job file, and where naming (e.g., of ports) used incorrect ordering of square brackets (e.g., ][, [[, or ]], instead of []), an error would be encountered. |
| 71640 | When running a script within an active Output Job file, to change output path for a Folder Structure output container, the last directory/folder in the initial path would be lost. ( BC:27900 ) |
###### Import/Export
| 70329 | The OrCAD Importer has been enhanced with support for the import of variants defined in an OrCAD design. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
|---|---|
| 70733 | For a specific OrCAD design, the DNP (Do Not Populate) parameter (added to specific components) was not being imported. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
###### SI Analyzer by Keysight
| 71019 | For a specific PCB design, attempting to access the SI Analyzer by Keysight tool would result in the error "Index was out of range. Must be non-negative and less than the size of the collection. (Parameter 'index')" being encountered. |
|---|---|
## Version 26.8.1
*Altium Designer Develop – Released: 9 July 2026, Version 26.8.1 (build 9)
Altium Designer Agile – Released: 9 July 2026, Version 26.8.1 (build 50)
Altium Designer – Released: 9 July 2026, Version 26.8.1 (build 31)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_8)
###### Schematic
| 69676 | In some cases when switching between comments in a schematic, the error "Cannot set Visibility or call Show, ShowDialog, or WindowInteropHelper.EnsureHandle after a Window has closed" would be encountered. |
|---|---|
| 70448 | With a non-default path specified for 'Local Templates folder' (on the Data Management - Templates page of Preferences), navigating to that folder when loading a template for an open schematic document (using Tools » Design » Sheet Templates » Local » Load From File) would revert to the default template folder (\Users\Public\Documents\Altium\AD<Version>\Templates) between sessions of Altium Designer. |
| 71126 | In some cases when adding a footprint to a selected schematic component using the Footprint Manager, the error "Object reference not set to an instance of an object" would be encountered. ( BC:27729 ) |
| 71170 | In some cases when attempting to reset board level annotation after removing some components from a source schematic (or masking them with a compile mask), the error "Unable to cast object of type "Altium.WorkspaceManager.DataModel.DesignatorRecordAdapter" to type "Altium.WorkspaceManager.DataModel.DesignatorRecord"..." would be encountered. In another case, the error "startIndex ('-9') must be a non-negative value. (Parameter 'startIndex')..." was encountered. ( BC:27716 ) |
###### PCB
| 65296 | Added the ability to increase the number of signal layers in a PCB design from 32 to 128, using the advanced settings option 'PCB.IncreaseSignalLayers'. ( I:8785 ) |
|---|---|
| 65724 | For a specific design, adding via stitching or via shielding to a net with rule-driven solder mask expansion, would result in incorrect bottom solder mask expansion and the 'link' control being displayed in the wrong state. ( BC:27568 ) |
| 69160 | There was noticeable performance degradation when adding teardrops to a PCB, with the process taking a very long time and consuming a considerably higher amount of memory. ( BC:27045 ) |
| 69996 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings) and the 'Repour Polygons After Modification' option enabled (on the PCB Editor - General page of Preferences), moving a component onto a polygonal pour, enabling Thermal Relief for a selected pad and changing the Connect Style, would result in the error "Value cannot be null. (Parameter 'source')" being encountered. |
| 70430 | In some cases when running a DRC of the Acute Angle design rule, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 70570 | When creating a new rule (by adding or duplicating) in the PCB Rules and Constraints Editor dialog, the Name field is now given focus by default. |
| 70658 | When using the teardropping feature, copper keepout tracks were being ignored and incorrect teardrops created, if the area with those keepouts was panned to be outside of the visible display area. |
| 70676 | In some cases when recalculating impedances for an impedance profile in the Layer Stack Manager (e.g., Type 'Differential-Coplanar', with Roughness Model Type 'Hemispherical'), the error "The transaction has aborted. --- System.Reflection.TargetInvocationException: Exception has been thrown by the target of an invocation..." would be encountered. |
| 70709 | The 'ODB++ Intellectual Property Protection' feature, delivered by the ODB.IntellectualPropertyProtection option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 70727 | When using the PCB CoDesign feature, a silent crash would be encountered when comparing empty length tuning accordions. |
| 70874 | In some cases when working with a PCB Library document, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 70983 | In some cases when defining a board region or board shape in Board Planning mode, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 70986 | In some cases when importing rules into the PCB Rules and Constraints Editor dialog, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 71135 | In some cases when attempting to access the Edit Rule Priorities dialog (from within the PCB Rules and Constraints Editor dialog), an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 71137 | In some cases when working with the search/filter field in the PCB Rules and Constraints Editor dialog, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 71163 | When using the 'Show Differences' tool to compare the netlist for a design project with its PCB document, the error "Object reference not set to an instance of an object..." would be encountered. ( BC:27726 ) |
###### Constraint Manager
| 66118 | When creating an advanced Clearance rule (from the All Rules view when accessing the Constraint Manager from the PCB), you now have controls to switch between ‘Simple’ and ‘Advanced’ modes of operation for the minimum clearance matrix (as per the PCB Rules and Constraints Manager dialog). ( I:23850 ) |
|---|---|
| 69940 | For a specific design, attempting to access the Constraint Manager from a schematic document would result in the error "An item with the same key has already been added..." being encountered and subsequently all views becoming empty and unusable. |
###### Draftsman
| 69992 | Added a 'hand' cursor when panning a Draftsman-based manufacturing drawing document (.PCBDwf, .HarDwf, .MbDwf) using Right-Click, Hold&Drag, bringing consistency with the Schematic and PCB editors. |
|---|---|
###### Wire Bonding
| 66236 | In some cases when viewing a footprint incorporating wire bonding (die pads and bond wires) in 3D within a PCB Library, there was a noticeable gap between the die pads and the extruded 3D surface to which they were placed. ( BC:27016 ) |
|---|---|
###### Multi-board Design
| 68881 | When attempting to place a harness branch in a multi-board schematic, and the associated group connection had 'No Mated Entry' in the 'From' or 'To' column, the error "Value cannot be null. (Parameter "key")" would be encountered. |
|---|---|
###### Harness Design
| 71277 | When importing changes from a multi-board design into a harness wiring diagram, the value for the harness project's 'HarnessDesignator' parameter was not being taken into account, resulting in erroneous differences being detected by the comparison engine. ( BC:27708 ) |
|---|---|
###### Platform
| 71139 | When opening a Project Group (.DsnWrk) from within a folder of different project groups, empty files with GUID strings for names would be randomly, and erroneously, created in the parent folder. ( BC:27759 ) |
|---|---|
| 71266 | After initially opening a project, that project would not be reopened on subsequently restarting Altium Designer, if the Windows current system locale was set to 'Korean' and the project path contained Korean symbols. |
###### Data Management
| 70324 | When using the BOM CoDesign feature to compare the ActiveBOM against a generated Managed BOM (from design), a placed component in a design would falsely be shown as having differences in the 'Modified Parameters - Comments' field, if that component had an empty symbol at the end of its name. ( BC:27443 ) |
|---|---|
| 70326 | When using the BOM CoDesign feature, and with Altium Designer set to use the UI Theme 'Altium Light Gray', elements on the Related BOMs tab (of the Properties panel) were not easily readable (white text on a light gray background). ( BC:27443 ) |
| 70479 | When attempting to release a new component to a connected Workspace, the Component Rule Check would incorrectly flag a false 'Duplicate component by Name' error, if the name of that component had the same starting string as that of an existing component's name. ( BC:27448 ) |
| 70859 | The 'Requirements Management' feature, delivered by the EDMS.Requirements option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 71159 | Where an Output Job document included an output container featuring a custom name utilizing a special string (e.g., =Item), attempting to open that document directly, or run the Project Releaser, would result in the error "Object reference not set to an instance of an object..." being encountered. ( BC:27705 ) |
| 71269 | Attempting to generate a PDF of schematic prints for a project through an output job file, and where at least one sheet symbol was set to use a local source with no specified 'File Name', would result in the error "One or more errors occurred. (Value cannot be null. (Parameter 'path1'))..." being encountered. |
###### Import/Export
| 63690 | When attempting to import a specific OrCAD design, a number of components were not imported and therefore missing from the generated schematic documents. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
|---|---|
| 65953 | When attempting to import a specific OrCAD design, the names for various power ports were hidden on the generated schematic document(s). (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
| 66570 | When attempting to import a specific OrCAD design, the import would fail with 'Invalid Component' errors. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
| 67943 | Added a new advanced settings option 'Importer.Orcad.AdvancedEngine' that, when enabled, switches to using the new Advanced OrCAD Engine when importing OrCAD designs and libraries through the Import Wizard. |
| 69318 | When attempting to import a specific OrCAD design, some components were being imported without their 'Value' parameter, resulting in the corresponding Comment field being blank when selecting such a component on a generated schematic document. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
| 70109 | When importing a specific OrCAD design, solder mask layers were being imported incorrectly, with the generated Top Solder Mask layer containing extra openings and the Bottom Solder Mask layer missing some openings. (Requires the Importer.Orcad.AdvancedEngine advanced settings option to be enabled). |
## Version 26.7.1
*Altium Designer Develop – Released: 8 June 2026, Version 26.7.1 (build 13)
Altium Designer Agile – Released: 8 June 2026, Version 26.7.1 (build 25)
Altium Designer – Released: 8 June 2026, Version 26.7.1 (build 11)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_7)
###### Schematic
| 70565 | In some cases when pausing (Tab) an interactive process (e.g., placing a wire or rotating a selected object) in a schematic or harness wiring diagram, an Access Violation (in module "AdvSch.dll") would be encountered. |
|---|---|
###### PCB
| 66901 | When exporting a PCB to STEP format, the Route Tool Path was not present in the exported model if a mechanical layer greater than '16' had been used as the 'Route Tool Path' layer. |
|---|---|
| 69812 | In a specific case, attempting to re-route from existing track (using the Interactive Routing or Quick Routing tools and with the 'Automatically Remove Loops' option enabled) would lead to Altium Designer completely freezing. |
| 69873 | For a specific design, pushing changes from the PCB to the source schematics would result in the error "The given key "eModification_AddNode" was not present in the dictionary" being encountered. |
| 70031 | With the PCB.Polygon.AdvancedPour option enabled (Advanced Settings) and after adding outline vertices to a placed polygon through import of a CSV file, adding another vertex would result in the polygon becoming broken. |
| 70059 | The feature to control the version of Simbeor used in the calculation of delay and impedance within the PCB editor, delivered by the PCB.SimbeorVersion option (Advanced Settings), is now officially made Public with this release (1 by default). |
| 70207 | For a specific PCB, attempting to export the board to STEP 3D format (using File » Export » STEP 3D) would result in Altium Designer hanging in an 'infinite loop'. In another case, mechanical layer objects were being incorrectly exported as board cutouts. ( BC:25654 ) |
| 70213 | With the PCB.ViaInstancing option enabled (Advanced Settings), the 'Via Nets' and 'Via Span' controls (in the Additional Options region, on the View Options tab of the PCB editor's View Configuration panel) were not functioning correctly. ( BC:26989 ) |
| 70573 | In some cases and with the PCB.ViaInstancing option enabled (Advanced Settings), a back drill via would incorrectly connect directly to a polygon plane, ignoring the clearance defined in the applicable Power Plane Clearance design rule. ( BC:27450 ) |
| 70607 | The 'Via Instancing' feature, delivered by the PCB.ViaInstancing option (Advanced Settings), is now officially made Public with this release (ON by default). |
###### Draftsman
| 57465 | In some cases when working with a manufacturing drawing document (.PCBDwf/.HarDwf/.MbDwf), the error "Object reference not set to an instance of an object" would be encountered. |
|---|---|
###### CAMtastic
| 69776 | When attempting to import ODB++ data generated from a specific KiCad design into Altium Designer's CAM editor (CAMtastic), the error "The specified file path: <FilePath> - doesn't exist" would be encountered and the CAM document would remain empty. |
|---|---|
###### Wire Bonding
| 69905 | When viewing a PCB or footprint in 2D Layout Mode, you can now control the visibility of bond wires using the new 'Bond Wires' entry (and associated controls) in the Object Visibility region, on the View Options tab of the View Configuration panel. When viewing a PCB or footprint in 3D Layout Mode, the visibility of bond wires and die pads is now controlled as part of the 'Show 3D Bodies' option in the General Settings region, on the View Options tab of the View Configuration panel. (Requires the PCB.Wirebonding.3DImprovements advanced settings option to be enabled). ( BC:25470 ) |
|---|---|
###### Multi-board Design
| 69427 | In some cases when importing changes from a child harness design project into a multi-board schematic, and with the harness connection selected and the Connections section expanded for it in the Properties panel, the error "Object reference not set to an instance of an object" would be encountered. |
|---|---|
###### Harness Design
| 70566 | Clicking on a netline in a wiring diagram would result in the error "The given key "eHarnessLogicalSignal" was not present in the dictionary" being encountered. |
|---|---|
###### Platform
| 69822 | Added the ability for an Administrator of an Altium Develop Workspace to reserve an author seat for a specified Workspace Member when working with Altium Designer Develop (26.7 and later), essentially allowing them to roam offline for the duration of subscription, with the ability to revoke that roamed seat at any time. |
|---|---|
###### Data Management
| 69142 | In some cases when editing multiple components using the Component editor (in its Batch Component Editing mode), copying content from any editable cell would result in the error "Control "" has no parent window..." being encountered. |
|---|---|
| 69378 | After batch editing a large number (1500+) of footprints in a connected Workspace (e.g., changing mechanical layer assignment), release back to that Workspace would take a very long time, after which Altium Designer would not release the considerable amount of RAM used. |
| 70220 | When editing a large number of components (500+) through the Component editor (in its Batch Component Editing mode) and adding part choices to those components, a timeout error would be encountered and the components would eventually release but without the added part choices. |
| 70315 | With the EDMS.CloudLoginByJWT option enabled (Advanced Settings), it was not possible to connect to a Chinese Workspace on the Altium Platform (through the portal: portal.altium365.com.cn), from within Altium Designer. |
| 70849 | In some cases when making a PCB project available online to a connected Workspace on the Altium Platform, all source documents (with the exception of ActiveBOM) were not visible when opening and browsing the project through the Workspace's Web Viewer interface. |
###### Import/Export
| 69921 | When importing a specific Allegro design, the value for the thickness of each layer in the layer stack was incorrect. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
|---|---|
## Version 26.6.0
*Altium Designer Develop – Released: 19 May 2026, Version 26.6.0 (build 14)
Altium Designer Agile – Released: 19 May 2026, Version 26.6.0 (build 21)
Altium Designer – Released: 19 May 2026, Version 26.6.0 (build 10)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_6)
###### Schematic
| 68892 | In some cases and after clearing the name of a net on a schematic (through the Properties panel), subsequent dynamic compilation would result in the error "Null or empty argument" being encountered. |
|---|---|
| 69519 | For a blanket whose shape is 'stepped' (not rectangular), it was not possible to graphically edit the shape to make it fully rectangular, since the edge being moved could not be 'dropped'. ( BC:27250 ) |
| 69781 | In a specific case, attempting to open any schematic document in a design project would result in the error "Object reference not set to an instance of an object" being encountered. |
###### PCB
| 57322 | In a specific case when attempting to drag some diff pair routing, an Access Violation (in module 'ADVPCB.DLL') was encountered. |
|---|---|
| 61449 | In a specific case, the STEP model generated for a BGA package using the IPC Compliant Footprints Batch Generator did not match with its footprint. |
| 61450 | In a specific case when creating a PLCC square package using the IPC Compliant Footprint Wizard, the value for 'Lead Span Range (D)' was not being reflected correctly in the generated 3D STEP model preview, resulting in the long side of the chip's legs not touching the pads. |
| 61495 | When creating an LCC package using the IPC Compliant Footprint Wizard and with 'Number of pins (E)' different to 'Number of pins (D)', the generated 3D STEP model preview was incorrect. |
| 61496 | When creating a CFP package using the IPC Compliant Footprint Wizard, a change in the value for the Minimum Standoff Height was not being reflected correctly in the generated 3D STEP model preview. |
| 61500 | When creating a MOLDED (polarized) or SODFL package using the IPC Compliant Footprint Wizard, the polarized pin (cathode) is now identified on the generated 3D STEP model by a white bar. ( I:16813 , I:17014 ) |
| 61503 | When creating a CAPAE package using the IPC Compliant Footprint Wizard, the 3D STEP model was generated incorrectly when using settings to ensure the model had worse-case dimensions. The cylinder part of the model was being pushed through the bottom of the part. ( BC:7032 ) |
| 61538 | When creating an SOT89 package using the IPC Compliant Footprint Wizard, the height of the central region defined manually by the Y3 parameter (on the Footprint Dimensions page of the Wizard, and with the 'Use calculated footprint values' option disabled) was not reflected correctly in the generated footprint. |
| 61596 | When creating an LCC package using the IPC Compliant Footprint Wizard, a thermal pad was not created as part of the generated footprint, even though minimum and maximum values for the related properties ('Thermal Pad Size (D Side)' and 'Thermal Pad Size (E Side)') had been defined. |
| 61597 | When creating an SOT89 package with the IPC Compliant Footprint Wizard, the center pad in the generated footprint was separated into two objects that were not electrically connected (a pad and a copper region), ultimately resulting in clearance errors internal to the footprint when placed within a PCB. |
| 61598 | In some cases when creating a QFN package using the IPC Compliant Footprint Wizard, using calculated values for dimensions resulted in a footprint with touching pads. ( BC:20868 ) |
| 61600 | Added a new 'Lead Span Range (L)' parameter when defining the dimensions for a MOLDED package using the IPC Compliant Footprint Wizard. This allows specification of minimum and maximum values for the distance between the outer sides of leads. Dimension imagery has been updated and the 'Body Length Range (L)' parameter has been renamed 'Body Length Range (L1)'. ( BC:2423 ) |
| 61601 | When generating a footprint using the IPC Compliant Footprint Wizard or IPC Compliant Footprints Batch Generator, the PCB pin reference marker was being generated over pad primitives for customized parameters. |
| 61602 | When generating a gullwing package footprint using the IPC Compliant Footprint Wizard, the Footprint Dimensions page of the Wizard has been enhanced with the ability to control whether or not pad trimming is applied when using calculated footprint values. In addition, and when generating a gullwing package footprint using the IPC Compliant Footprints Batch Generator, a new 'PadTrimming' parameter has been added to the Footprint Specifications section on the Data tab of the associated Excel template file, to control whether or not pad trimming is applied. |
| 61805 | When creating CFP packages with the IPC Compliant Footprints Batch Generator, STEP models were being generated incorrectly, with widths not equal to those specified in the processed Excel-based file. |
| 61806 | In two specific cases, it was not possible to create DPAK packages using the IPC Compliant Footprints Batch Generator. In the first case, an "Invalid stream format" error would be encountered on trying to add the Excel-based file for processing. In the second case, processing would complete with the error "Invalid quantity "" in field "DensityLevel"". ( BC:23015 ) |
| 61807 | When creating Chip Array packages at multiple density levels with the IPC Compliant Footprints Batch Generator, the 'DensityLevel' field, along with manually entered footprint specifications, were being ignored in an Excel-based file added for processing. ( BC:8328 ) |
| 61808 | When creating a CHIP, CAPAE, MOLDED, or WIRE WOUND package with the IPC Compliant Footprint Wizard, the footprint name would be generated incorrectly and not in accordance with the naming conventions of the IPC-7351B standard. ( BC:2613 ) |
| 61809 | When creating a CHIP package with the IPC Compliant Footprint Wizard, the preview of the generated footprint did not follow the 'X' and 'Y' parameter values as expected, incorrectly presenting X as vertical and Y as horizontal. When ultimately placed within a PCB, the component footprint was rotated by 90 degrees by default (instead of zero rotation, as expected). |
| 61810 | When creating a DFN package with the IPC Compliant Footprint Wizard, the preview of the generated footprint did not correctly follow changes to the 'Body Width Range (E)' and 'Body Length Range (D)' parameter values, changing the wrong dimension in each case. |
| 61812 | In a specific case when creating a QFN-2ROW package using the IPC Compliant Footprint Wizard, calculated values for dimensions resulted in pad spacing that was larger than the 'Body Span Range (D)'. |
| 61814 | When creating a SOIC package using the IPC Compliant Footprint Wizard, using calculated values for footprint dimensions was trimming too much off the pads in the generated footprint, leading to minimum solder (contact to pad) issues. |
| 61893 | In a specific case when using the IPC Compliant Footprints Batch Generator to create a DIP package, the footprint failed to generate if no footprint name was specified in the processed Excel-based file, instead of generating a footprint using an auto-generated name. |
| 61894 | When creating DIP packages with the IPC Compliant Footprints Batch Generator and the footprint name is not specified in the Excel-based file added for processing, the footprint would fail to generate. In addition, and when the 'Produce STEP model' option was enabled, an extruded body would be generated, rather than a generic 3D STEP model. |
| 62111 | When generating a Chip Array footprint using the IPC Compliant Footprint Wizard, the prefix for the Footprint Name was incorrect (when compared to the IPC-7351 B Naming Convention) when the 'Hull side type' was set to 'Concave', 'ConvexE' or 'ConvexS'. |
| 62112 | For various packages, the IPC Compliant Footprint Wizard did not calculate the Courtyard correctly when the 'Use calculated footprint values' feature was disabled and values for 'Pad Dimensions' and 'Pad Spacing' were entered manually. |
| 62254 | Updated the IPC Compliant Footprint Wizard when creating a PQFP or CQFP package footprint, to build the package outline based on maximum dimension values (rather than nominal values), as per SOIC, SOP, TSSOP, and SOT packages. |
| 62283 | When creating an SOT-type package using the IPC Compliant Footprint Wizard, the generated footprint did not have the correct value for the Courtyard excess. |
| 62319 | Updated the IPC Compliant Footprint Wizard when creating a PQFP package footprint, to generate a silkscreen outline using the same style/approach as for the QFN package. The outline now follows the maximum package outline with an offset towards the outside of the package outline of one half of the silkscreen line width (default silkscreen line width is 0.127 mm). |
| 62378 | When creating a SOIC package using the IPC Compliant Footprint Wizard, the generated footprint did not have the correct value for the Courtyard excess. |
| 62430 | The IPC Compliant Footprint Wizard has been updated, for all existing supported packages, to ensure footprint generation in accordance with Revision B of the IPC standard 7351 - 'Generic Requirements for Surface Mount Design and Land Pattern Standard'. |
| 62669 | When creating a BGA package using the IPC Compliant Footprint Wizard or IPC Compliant Footprints Batch Generator, the pad diameter reduction percentage (for collapsible solder balls) did not comply with Revision B of the IPC standard 7351 - 'Generic Requirements for Surface Mount Design and Land Pattern Standard'. |
| 67406 | When creating an LCC package with the IPC Compliant Footprint Wizard and with the 'Chamfer Shape' option disabled, the STEP model preview and the generated footprint itself, incorrectly included a chamfer on the 3D body. In addition, when creating a BGA or LGA package and with the 'Chamfer Shape' option enabled, the STEP model preview and the generated footprint itself, were missing a chamfer on the 3D body. |
| 67407 | When creating a PQFN package with the IPC Compliant Footprint Wizard, the STEP model preview and the generated footprint itself, did not include vias for the thermal pad. |
| 68167 | After making changes in the Layer Stack Manager that would affect propagation delay, such as changing the value for the dielectric constant (Dk) for a layer, the Delay value for tracks was not being recalculated. ( BC:26356 ) |
| 69594 | When modifying the outline vertices of a polygonal-shaped object featuring an arc, through the Properties panel, the arc end point would be missing or incorrect, resulting in the object's shape being incorrect. |
| 69836 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings) and a pad selected in the design space, the 'Center Offset (X/Y)' fields were missing from the relevant section in the Pad Stack region of the Properties panel. |
| 69891 | In the PCB Rules and Constraints Editor dialog, after switching between a newly-created Width rule (with 'Default Stack' chosen) and the blank area for the Unconnected Pin rule (no rule of this type created) and then back again, an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 69895 | After editing an OLE object placed within a PCB and then saving and closing the document, on attempting to open the PCB again, Altium Designer would 'freeze' completely. ( BC:27320 ) |
| 70013 | For a component whose designator and/or comment text was set to be hidden, and where such strings had been edited to become multi-line in nature, those strings were incorrectly visible in generated ODB++ fabrication output. ( BC:25162 ) |
###### Constraint Manager
| 64638 | After renaming a net class in the Physical view of the Constraint Manager, copying and then pasting the associated parameter set (in which the net class is defined) on a schematic, would result in the previous net class name still being used. |
|---|---|
###### Draftsman
| 69217 | In some cases when attempting to import a DXF file into a manufacturing drawing document (.PCBDwf/.HarDwf/.MbDwf), the error "Object reference not set to an instance of an object" would be encountered. |
|---|---|
###### CAMtastic
| 69260 | Implemented default layer color assignment, based on layer type, when importing Gerber files into the CAM editor (CAMtastic), if the information regarding layer coloring is missing from the files being imported. This brings consistency and avoids assignment of random coloring, as was the case previously. |
|---|---|
| 69875 | Implemented default layer color assignment, based on layer type, when importing ODB++ data into the CAM editor (CAMtastic), if the information regarding layer coloring is missing from the data being imported. This brings consistency and avoids assignment of random coloring, as was the case previously. |
###### Harness Design
| 69256 | When attempting to compare logical differences between a harness layout drawing and its harness design project, the error "The method or operation is not implemented..." would be encountered. |
|---|---|
| 69632 | Added ability to 'split' a connection table in a Harness Draftsman document to be presented over a number of 'pages', along with control to limit the page height. ( I:27127 ) |
| 69804 | After changing a harness component in the wiring diagram (using the Replace Component feature from the Properties panel) and importing changes to the layout drawing, while the Design Item ID was correctly updated, the Comment and Description were still those of the previous component. This was also the case in the BOM. |
###### Platform
| 68978 | 'WebView2' functionality, delivered by the System.UseWebView2 option (Advanced Settings), is now officially made Public with this release (ON by default). |
|---|---|
###### Data Management
| 69356 | In some cases and when working with a project's ActiveBOM open as a free document, the error "Object reference not set to an instance of an object" would be encountered. |
|---|---|
| 69382 | With a component template defined featuring a dictionary parameter (with a default value but not marked as 'Required'), the default value could not be removed when creating/editing a component based on this template. |
| 69489 | When connecting to an Altium Platform Workspace that has defined Environment Configurations, and where a user is assigned to several groups (multiple environment configurations can apply), it was not possible to change the applied configuration after having initially selected one and enabled the 'Remember my choice' option in the Select a Configuration dialog. Catering for this, a new Connection Properties dialog, accessed from the Properties menu for the Workspace, on the Data Management - Servers page of Preferences, enables you to quickly change the configuration to use, from those available to you. |
| 69576 | Added support for an additional unit-aware data type – Temperature coefficient (ppm/°C) – when defining a user parameter as part of a component template in a connected Workspace on the Altium Platform. |
| 69840 | When importing a specific library using the Library Importer, datasheets from all related components were incorrectly being added (as ComponentLink parameter pairs) to the newly-created component template document. |
| 69842 | In a specific case and when opening a large ActiveBOM document that was part of a Workspace project, and that project was in a connected Workspace with enabled SiliconExpert functionality, the error "Exception of type 'Altium.Rest.Http.RestHttpClientUnexpectedResponseException' was thrown" would be encountered. |
| 69845 | There was noticeable performance degradation when working within a large ActiveBOM document that was part of a Workspace project, and that project was in a connected Workspace with enabled SiliconExpert functionality (e.g., clicking, scrolling, accessing dialogs and refreshing). In addition, interacting with various elements of the ActiveBOM document through the Properties panel (e.g., changing BOM sets and toggling parameter visibility) was also noticeably slow. |
| 69917 | In specific cases and when attempting to show a document's history (History & Version Control » Show Document History), Altium Designer would 'freeze'. ( BC:27282 ) |
###### Import/Export
| 61517 | When importing an Allegro library (*.dra), the correct 3D Body height information (inner and outer) for a specific footprint, was not being imported. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
|---|---|
| 61945 | When importing an Allegro design with defined 'Layers - Components - Dev type' sub-class on Top or Bottom layers, a component layer pair ("DEVICE_TYPE_TOP" and "DEVICE_TYPE_BOTTOM") is now created in the generated PCB document to accommodate values from these Top and Bottom layers, with these layers hidden by default with respect to their visibility. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 62242 | When importing a specific Allegro design, a particular 'net class' to 'net class' clearance design rule was missing from the PCB Rules and Constraints Editor in the generated PCB document. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 66324 | When importing an Allegro design, a solid-filled shape defined as a Route Keepout on all layers was incorrectly imported as a region on the Multi-Layer, instead of the Keep-Out Layer as expected. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 66325 | When importing an Allegro design, a solid-filled shape defined as a Package Keepout on the Top Layer was incorrectly imported as copper track, instead of a keepout region as expected. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 66593 | When importing an Allegro design, defined Differential Pairs Routing rules were missing from the PCB Rules and Constraints Editor in the generated PCB document. Instead, only a single rule was created with incorrect (default) values. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67082 | When importing an Allegro design, the hole shapes for rectangular-shaped pads were being incorrectly imported as slots rather than rectangles. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67128 | In some cases when importing an Allegro design, component 3D bodies were not being correctly positioned/located. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67146 | When importing a specific Allegro library file (*.dra), a particular component was not being imported correctly. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67177 | Added a new advanced settings option 'Importer.Allegro.AdvancedEngine' that, when enabled, enhances the Allegro Import Wizard with support for the import of padstack-level solder and paste masks for pads (regular and custom shapes, including tented pads) and vias (involving the calculation of expansions and including tented sides). |
| 67482 | When importing an Allegro design, multiple net-level rules were being created for a design-level CSet, with identical values and varying priorities (for 'Spacing' and 'Same Net Spacing'), instead of a single 'All-All' rule. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67844 | When attempting to import a specific Allegro design, the importer would get stuck for a very long time (around 22hrs) at the 'Fixup polygons' stage. As an interim improvement, this import time has been greatly improved (now down to around 40mins), but is still a lengthy delay. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67945 | When importing an Allegro design with defined 'Layers - Components - Comp value' sub-class on Top or Bottom layers, a component layer pair ("COMPONENT_VALUE_TOP" and "COMPONENT_VALUE_BOTTOM") is now created in the generated PCB document to accommodate values from these Top and Bottom layers, with these layers hidden by default with respect to their visibility. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 67990 | In some cases when importing an Allegro design, text on the Bottom Silkscreen layer was being imported incorrectly, either mirrored and/or mirrored and rotated. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 68013 | When importing a specific Allegro design, the hole shape for pads of a particular component was being incorrectly imported as 'Slot' rather than 'Round', and also with incorrect dimensions. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 68115 | When importing an Allegro design featuring spacing (space characters) between two blocks of text on the silkscreen, the spacing was being ignored by the importer, resulting in the two text blocks being placed at the same origin in the generated PCB document. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 68884 | When importing a specific Allegro design, an instance of a solid region on the silkscreen was not getting filled. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 68900 | When importing an Allegro design with defined 'Layers - Components - Tolerance' or 'Layers - Components - User part' sub-classes on Top or Bottom layers, respective component layer pairs ("TOLERANCE_TOP" and "TOLERANCE_BOTTOM") and ("PART_NUMBER_TOP" and "PART_NUMBER_BOTTOM") are now created in the generated PCB document to accommodate values from these Top and Bottom layers, with these layers hidden by default with respect to their visibility. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
| 69672 | When attempting to import a specific Xpedition design library, the solder mask for some component pads was not being imported correctly in the generated PCB Library document. |
| 69946 | When attempting to import a specific Allegro design, layers were being imported incorrectly. (Requires the Importer.Allegro.AdvancedEngine advanced settings option to be enabled). |
## Version 26.5.1 - Additional Update
*Altium Designer Develop – Released: 6 May 2026, Version 26.5.1 (build 12)
Altium Designer Agile – Released: 6 May 2026, Version 26.5.1 (build 30)
Altium Designer – Released: 6 May 2026, Version 26.5.1 (build 12)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_5)
###### PCB
| 70303 | When attempting to run the 'Create Primitives From Board Shape' command with the 'Include Cutouts' option enabled, an Access Violation (in module "ADVPCB.DLL") would be encountered. ( BC:27399 ) |
|---|---|
| 70304 | In some cases when moving a component (with text) on a PCB, and with the 'Component re-route' option enabled and 'Move component with relevant routing option' disabled (PCB Editor - Interactive Routing page of Preferences), an Access Violation (in module 'ADVPCB.DLL') would be encountered. ( BC:27415 , BC:27416 ) |
| 70305 | In a specific case and when generating Gerber X2 data from a board through an Output Job file, an Access Violation (in module 'PolygonClipper.dll') would be encountered. ( BC:27391 ) |
| 70306 | After pushing a schematic featuring components and at least one defined differential pair (and automatic room creation enabled) to a PCB, attempting to move the generated room (with the 'No Net Objects' option enabled in the subsequent dialog) would result in an Access Violation (in module "ADVPCB.DLL") being encountered. In some cases, "Runtime error 216" would be encountered or Altium Designer would shut down completely. ( BC: 27413 ) |
| 70307 | In some cases when moving a component on a PCB, and with the 'Component re-route' option enabled (PCB Editor - Interactive Routing page of Preferences), attempting to right-click 'cancel' the process would result in an Access Violation (in module 'ADVPCB.DLL') being encountered. |
## Version 26.5.0
*Altium Designer Develop – Released: 8 April 2026, Version 26.5.0 (build 11)
Altium Designer Agile – Released: 8 April 2026, Version 26.5.0 (build 17)
Altium Designer – Released: 8 April 2026, Version 26.5.0 (build 11)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_5)
###### Schematic
| 66133 | In some cases, when drawing a selection window (from right-to-left) around primitives on a schematic or schematic library document, some arcs would fail to be selected. ( BC:27379 ) |
|---|---|
| 67140 | Added the ability to define a custom vertical margin for a pin's Designator and Name, at both the global level (as part of Schematic Preferences) and the local level (as part of pin properties). You now have full control over horizontal (X) and vertical (Y) margins for these two properties, appearing as 'Margin (X/Y)' fields in the relevant places. When using the List panels or Find Similar Objects dialog, the vertical margin is defined using the two new fields 'Pin Designator Vertical Margin' and 'Pin Name Vertical Margin' respectively. |
###### PCB
| 66537 | Added the ability to configure ODB++ setup to protect intellectual property by restricting what is generated. Decide which signal layers to include, control whether the netlist is included and, if so, whether to neutralize net names (replacing with 'Net_[1-…]'), and control whether to include components, with possibility to remove component properties (parameters). Folder path information will also be removed from generated report ([Design name].REP) and rule (odb\user\[Design name].RUL) files. ( I:18317 ) |
|---|---|
| 69147 | It was not possible to change the layer for a placed room. |
| 69371 | With a placed text string selected in the design space (in a PCB or PCB Library document), text autofill functionality was not working when starting to type text for a special string (e.g., .<somecharacters>) in the Text field of the Properties panel. ( BC:27130 ) |
| 69405 | With a placed standard dimension selected in the design space (in a PCB or PCB Library document), it was not possible to change the width of the dimension using the Width field in the Properties panel. |
| 69540 | The 'Pad/Via Template Loading Optimization' feature, delivered by the PCB.Performance.PadViaTemplate.LoadingOptimization option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 69564 | In some cases when generating a testpoint report from a panelized PCB (including an embedded board array), some data was missing. ( BC:27003 ) |
| 69581 | When interactively routing and with the 'Apply Trace Centering' option enabled (and 'Adjust Vias' option disabled), dropping a via would result in that via incorrectly inheriting clearance based on the centering (objects to trace and clearance ratio), rather than the applicable design rule. |
| 69635 | In some cases when dragging non-45 degree routing, an error (in module "RouterEntry.dll") would be encountered. |
| 69681 | In some cases when opening a PCBLib file containing counterholes in later versions of Altium Designer, all counterbores and countersinks were not present. In addition, after adding new counterholes, saving and reopening the library, those counterholes were not present. ( BC:27221 ) |
| 69774 | In some cases, copying-pasting a rectangle and then attempting to change that pasted rectangle's size, would lead to an Access Violation (in module 'ADVPCB.DLL') being encountered. |
###### Draftsman
| 65656 | When adding a new Draftsman document to a PCB design and created using a specific Draftsman Document Template in a connected Workspace, the error "Width and Height must be non-negative..." would be encountered. |
|---|---|
###### Wire Bonding
| 65571 | Added a new advanced settings option 'PCB.Wirebonding.3DImprovements' that, when enabled, provides enhanced support for bond wires in the 3D view of a board. This includes additional editing controls for defining the shape/profile of a bond wire (with the ability to define an override color, facilitating being able to distinguish between different bond wire 'tiers' associated with different cycles of a wire bonding machine), the ability to place die pads and bond wires on generic 3D bodies, the inclusion of bond wire objects when exporting a PCB to STEP and Parasolid formats, and the inclusion of bond wire objects in Component Clearance checking, to detect clearance violations between bond wires and other (non bond wire) objects in the 3D space. Override colors used for bond wires in the PCB design are also taken into account when placing a board fabrication view, board assembly view and component view into a PCB manufacturing drawing. ( BC:24977 , BC:25032 ) |
|---|---|
| 69457 | In some cases, when interactively routing from a finger pad that has a bond wire coming into it, another bond wire would automatically (and incorrectly) be created from the newly-routed track. |
| 69701 | In some cases and for a PCB including wire bonding, rotating the board in 3D view before the bond wires have been rendered would result in an Access Violation (in module "ADVPCB.DLL") being encountered. |
###### Platform
| 69028 | When attempting to load 'System - Templates' settings from a specific Preferences file (*.DXPPrf), the error "Value cannot be null. (Parameter 'value')..." would be encountered. ( BC:27007 ) |
|---|---|
###### Data Management
| 67003 | Added a new advanced settings option 'UI.ModernDesignReusePanel' that, when enabled, uses the latest, enhanced Design Reuse panel when working with reuse blocks and snippets. |
|---|---|
| 69326 | For a Workspace containing more than 10,000 components, all additional added components above that level were being presented in the 'Uncategorized' category in the Components panel, with a negative count. |
| 69385 | The Item Manager has been enhanced to handle the case where a Workspace component has multiple footprint models defined and the currently assigned model subsequently has its name changed. The 'Auto-matching' and 'Update to Latest' features now correctly assign the latest revision of the footprint model (whose name has changed). ( I:10242 ) |
| 69424 | Added a new advanced settings option 'VCS.AllowLFSRepos' that, when enabled, restores previous, partial ability to use LFS repositories when working with Git version control. CAUTION: Altium Designer does not fully support working with LFS repositories and, in some cases, doing so can lead to loss of user data. ( BC:27158 ) |
| 69444 | It was not possible for a standard (non-Admin) user to release a project in a project sub-folder, when they did not have access rights to the top-most project folder in a Workspace. Release of the project using the Project Releaser would fail, with the error "Current user doesn't have sufficient rights to create a folder with path..." being encountered. |
| 69456 | A solution marked as 'NOT USED' in the list of part choices for a component in an ActiveBOM would remain listed, even after deleting it. |
| 69476 | Part choices data was not being presented in the Components panel for components in a file-based library. |
| 69514 | When editing one or more Workspace components, the component rule check "Revision that is being edited is not latest" is now correctly observed when using the Component editor in its Batch Component Editing mode, ensuring violations are flagged when editing a component that is not the latest revision. |
| 69531 | When browsing a PCB Library through the Components panel (with Models enabled for display), 'Description', 'Height' and 'Pad Count' columns were not available for selection in the Select Columns dialog. |
###### Import/Export
| 56381 | In some cases when attempting to import a KiCad design, the error "Object reference not set to an instance of an object" would be encountered. |
|---|---|
###### Power Analyzer by Keysight
| 68908 | After running an analysis for a specific design, saving and accessing the full report would lead to the error "System.MissingMethodException: Method not found..." being encountered. |
|---|---|
###### SI Analyzer by Keysight
| 69664 | In some cases when attempting to analyze nets for the active PCB from the SI Analyzer by Keysight document, the error "The given key 'SIAnalyzer.Engine.Keysight.SectionKeys.ResultSectionKeyBase' was not present in the dictionary" would be encountered. ( BC:26953 ) |
|---|---|
## Version 26.4.1
*Altium Designer Develop – Released: 19 March 2026, Version 26.4.1 (build 13)
Altium Designer Agile – Released: 19 March 2026, Version 26.4.1 (build 25)
Altium Designer – Released: 19 March 2026, Version 26.4.1 (build 12)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_4)
###### Schematic
| 67749 | In some cases when adding a new schematic document to a project after having changed to a Viewer license, the error "EIntfCastError: Interface not supported" would be encountered. |
|---|---|
###### PCB
| 61119 | For a specific and large design, there was a noticeable lag when toggling visibility of various layers ON and OFF through the View Configuration panel. |
|---|---|
| 64931 | Added a new 'Z-Axis Clearance' design rule to both the Constraint Manager and older ‘PCB Rules and Constraints Editor dialog’ (not accessible in Document View), which can be used to check the minimum clearances between various primitives on different copper layers. ( I:922 ) |
| 68736 | After deleting sub-stacks in the stackup of an advanced rigid-flex design, Coverlay and Solder Mask layers from those sub-stacks would incorrectly be added to the main, default 'Board Layer Stack'. After removing any duplicates and attempting to save, the error "Maximum layers of type Coverlay for stack Board Layer Stack reached..." would be encountered, because a combination of coverlay and soldermask on the same sub-stack was not possible. |
| 68820 | When exporting a PCB as a Specctra Design File (*.dsn), keepouts were not being included in the generated file. |
| 68973 | Where the scoping query expressions used in a binary design rule were very long, it was not viable to use the Applicable Binary Rules check between primitives because the scoping in the subsequent dialog appeared unreadable, with no ability to adjust the dialog size or column widths. ( I:10041 ) |
| 68983 | In some cases when working in a PCB document with the PCB.Polygon.AdvancedPour and PCB.Polygon.AdvancedDynamicPour options enabled (Advanced Settings), an Access Violation (in module "ADVPCB.DLL") would be encountered. |
| 69010 | The 'Solder Mask Zero Expansion' feature, delivered by the PCB.SolderMaskZeroExpansion option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 69031 | In a PCB or PCB Library, placing a rectangle with a small Track Width (e.g., 0.01 mm) would result in its size becoming smaller (both width and height) after clicking to define its second anchor point. In addition, clicking on any of the placed rectangle's corners, while still in placement mode, would result in a square being created. Also, copy-pasting a rectangle in a PCB Library would also result in its size becoming smaller. ( BC:27033 , BC:27046 ) |
| 69059 | For a specific design, attempting to access the Layer Stack Manager would result in the error "Layer type not found..." being encountered. |
| 69121 | When using the PCB CoDesign feature, after merging changes between two users with respect to a polygon (geometry change by one user and shelving the polygon by the other), the result would be a 'No-Net' polygon. |
| 69155 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings), it was not possible to modify the size of a selected text frame through the Properties panel. ( BC:27044 ) |
| 69423 | In a PCB Library, after setting one of the available IPC 4761 options for a placed via, that setting would revert to 'None' after saving and reopening the library. In another case, vias added to a footprint from a Pad Via Library would lose connection to that library after saving and reopening the PCB Library. The vias were also missing in the Local Pad & Via Library region of the PCB Pad Via Templates panel. ( BC:27157 ) |
###### Constraint Manager
| 63142 | Added the ability to specify Minimum, Maximum and Preferred values for Diameter and Hole Size, when defining a Routing Via Style rule in the Physical view, in addition to template-preferred definition. ( BC:26530 ) |
|---|---|
| 67865 | Object icons have been refreshed and unified across all pages in the Constraint Manager (both schematic and PCB sides), as well as in the ‘Import Directives’ and ‘Refresh Constraint Manager’ dialogs (when importing directives from schematic source documents into the Constraint Manager) and the Object Class Explorer dialog. |
| 68405 | In the Physical view of the Constraint Manager (when accessed from the schematic side) and for classes imported from the schematic, the associated expand control (to access objects in a class) was not working. |
| 69384 | When attempting to remove multiple selected Advanced Rules from the All Rules view (when accessed from the PCB), having added each subsequent rule to the selection using Ctrl+click and then using the 'Remove Advanced Rules' command from the right-click context menu, the error "Object reference not set to an instance of an object" would be encountered. |
###### Draftsman
| 68897 | After creating a new Draftsman document (.PCBDwf) for a PCB design project, using a Draftsman document template (.DwfDot) featuring a placed Board Assembly View, the display of that view in the design space did not correctly follow the initial settings defined in the Component Display Properties region of the Properties panel. |
|---|---|
###### Multi-board Design
| 66922 | Added a new advanced settings option 'System.MBAEngine.UseOpenCascade' that, when enabled, switches from using the C3D library for geometric modeling of a multi-board assembly document (*.MbaDoc) to using the Open CASCADE library. Note that when opening an older multi-board assembly document (from a previous version of the software) in this release (with the option enabled), created mates will be removed (you can choose between keeping relative positions of assembly parts or placing them in a line). You will have the option to create a backup of that older version at the time of opening. |
|---|---|
| 68125 | When placing a component whose symbol included an arc primitive (e.g., polarized capacitor) onto a multi-board schematic, the arc would be drawn incorrectly in the design space. Subsequently clicking on the incorrectly-rendered graphics to select the component, would result in the error "Object reference not set to an instance of an object" being encountered. |
| 68890 | When placing a component whose symbol included an arc primitive (e.g., polarized capacitor) onto a multi-board schematic, the arc would be drawn incorrectly in the design space. Subsequently clicking on the incorrectly-rendered graphics to select the component, would result in the error "Object reference not set to an instance of an object" being encountered. |
| 69173 | For a specific multi-board design project, attempting to import from the child PCB project for a particular selected module on the multi-board schematic would result, on occasion, in the error "An item with the same key has already been added..." being encountered. |
###### Harness Design
| 59289 | Dragging a wire over a splice in a wiring diagram would erroneously duplicate that splice object. ( BC:27442 ) |
|---|---|
| 64350 | In some cases when generating printed output for a Harness design, an Access Violation (at address 0000000139490BC8 in module "WorkspaceManager.DLL") would be encountered. |
| 68050 | For a component on a layout drawing set to display its Physical Model in Solid style, the coloring defined for the Selection/Highlight System Colors entry (in the View Configuration panel of the PCB editor) was being used, regardless of whether the model was selected or not. |
###### Platform
| 47582 | In some cases, the Components and Manufacturer Part Search panels would exhibit display/sizing issues when switching between normal and compact views in both Docked and Floating modes. In addition, and when these panels were in Popup mode, accessing them again would lead to their height suddenly decreasing. |
|---|---|
| 68635 | Altium Designer would become totally unresponsive after temporary Wi-Fi connection loss, resulting in the need to close it using the Windows Task Manager. ( BC:26379 , BC:26854 ) |
| 68981 | In some cases when attempting to reset all preferences back to their defaults, an Access Violation (in module "PCBDLGS.DLL") would be encountered. |
| 69364 | With the WSM.DotNetECOImplementation option enabled (Advanced Settings), attempting to import pin-swap changes in a child project to a multi-board schematic would result in the detected changes listed in and processed by the subsequent ECO not being applied, no matter how many times the ECO was executed. |
| 69375 | With the WSM.DotNetECOImplementation option enabled (Advanced Settings) and when attempting to compare the physical differences between two versions of a PCB Library document, the error "The process cannot access the file "C:\Users\<UserName>\AppData\Local\Temp\Compare HierarchicalPCBObjects.Log" because it is being used by another process..." would be encountered. |
###### Data Management
| 61335 | When using the BOM CoDesign feature and in particular the 'Explore Suggested Component' command (from the Differences section of the Properties panel), if the suggested component is not the latest revision, that specific revision will now be opened in the Components panel. |
|---|---|
| 63880 | For a Workspace library component whose name included two or more underscore characters, the first underscore was incorrectly being removed from its name in the entry for the 'Place <ComponentName>' command, in the menu accessed when right-clicking on that component in the Components panel. |
| 63966 | The 'Create Tag' command has been added back to the History & Version Control sub-menu, when accessing project-related menus. In addition, validation has been added when entering a value for the tag, with an associated hint that only letters, numbers, dot (‘.’), dash (‘-’), number sign (‘#’) and underscore (‘_’) are allowed. |
| 65936 | Added the ability to batch change the lifecycle state of selected components directly from within an ActiveBOM. Note that the process will only include components from your connected Workspace. |
| 68242 | Added a new advanced settings option 'EDMS.CloudLoginByJWT' that, when enabled, uses a JWT (JSON Web Token) for user identification and authentication when connecting from Altium Designer to a Workspace on the Altium Platform. |
| 68709 | When changing the revision state of an Item in a connected Workspace (through the Batch state change dialog), the process would fail if a note was entered of more than 255 characters. ( BC:24819 ) |
| 68762 | After adding a part choice to a component in an ActiveBOM document and refreshing, not all offers from the same supplier were being displayed. |
| 68814 | Altium Designer's Custom Parts Provider Synchronization and Components Synchronization features have been improved to now support PostgreSQL databases. |
| 68961 | Added a new advanced settings option 'EDMS.CustomOffersMerge' that, when enabled, merges supplier data from the Custom Parts Provider with the Altium Parts Provider (for a Workspace on the Altium Platform that has BOM Portal enabled) to present all supplier information combined, wherever supplier data (SPNs) is presented in the software UI. |
| 68962 | When sharing a live design or design snapshot through the Share dialog, the former dialog accessed from the Advanced Settings control has been redesigned as a pop-up window. In the case of sharing a live design, share and download options are now gathered by 'Member Rights' (for Workspace members) and 'Guest and External Share Rights' (for external guest users with whom projects have been shared). |
| 69007 | When adding a comment/reply to a document, if text was entered, followed by a pasted web URL, the text would be removed if a space character was added after that URL, leaving only the URL in the posted comment/reply. ( BC:26998 ) |
| 69149 | A default Workspace footprint template (added through the Data Management - Templates page of the Preferences) was not being applied when creating a new Workspace component, after updating from a previous version of Altium Designer (pre 26.1) to a later version (26.1 or later). ( BC:26847 , BC:27173 ) |
| 69186 | There was noticeable performance degradation when working within an ActiveBOM document that was part of a Workspace project, and that project was in a connected Workspace with enabled SiliconExpert functionality. |
| 69287 | When opening a large ActiveBOM document that was part of a Workspace project, and that project was in a connected Workspace with enabled SiliconExpert functionality, SiliconExpert parameters were not being populated correctly and timeout errors would be encountered. |
| 69298 | When attempting to save preferences to a connected Workspace and changing the folder in which to create a new Altium Designer Preferences item, the error "ShowDialog can be called only on hidden windows..." would be encountered. |
| 69430 | For a PCB design project including a PCB Library document, attempting to generate a PDF of PCBLIB Prints, directly from an Output Job added to that project, would result in an Access Violation (in module 'WorkspaceManager.DLL') being encountered. |
| 69447 | In some cases when working with, and saving changes to, a project that has been shared with editing rights to a user who is not a member of that project's parent Workspace, that user would encounter the notification "Trying to Reconnect to Notification Service" frequently and at random times. |
###### Import/Export
| 68875 | When importing a specific xDX Designer library, symbol pin numbers were being duplicated for multi-part components. |
|---|---|
| 68896 | When attempting to import a specific Xpedition (Expedition) design, an Access Violation (in module 'Importer_Expedition.IWZ') would be encountered. |
| 68977 | When attempting to import an OrCAD PCB footprint library (*.LLB), an Access Violation (in module 'ADVPCB.DLL') would be encountered. ( BC:26983 ) |
## Version 26.3.0
*Altium Designer Develop – Released: 5 February 2026, Version 26.3.0 (build 5)
Altium Designer Agile – Released: 5 February 2026, Version 26.3.0 (build 18)
Altium Designer – Released: 5 February 2026, Version 26.3.0 (build 6)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_3)
###### PCB
| 66876 | Added support for SOLIDWORKS 2024 and 2025 models (*.SldPrt) when working with 3D bodies. In addition, export of a PCB into Parasolid file format now uses Parasolid version 35.1. |
|---|---|
| 67334 | After exporting a specific PCB to Parasolid format, the 3D models for some components could not be converted when opening the exported file in SOLIDWORKS, resulting in the error "The data in this file may be invalid" being encountered. ( BC:25813 ) |
| 68348 | In some cases and with the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings), placing a layer stack table into the design space would result in the error "Object accessed after being destroyed..." being encountered. |
| 68359 | In some cases when using the Loop Removal feature while interactively routing, an error (in module "RouterEntry.dll" or module "ADVPCB.DLL") would be encountered. |
| 68901 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings), adding/removing the Route Tool Path layer multiple times for a PCB Library document (or opening a PCB Library document where this has been performed) would result in the error "Exception has been thrown by the target of an invocation..." being encountered. ( BC:26959 ) |
| 68942 | In a specific case, attempting to save a PCB document after making changes would result in an Access Violation (in module 'ADVPCB.DLL') being encountered. |
| 68945 | When defining a Fabrication/Assembly Testpoint Style rule in the PCB Rules and Constraints Editor dialog, changes made to the Min/Max Size constraints were not being saved. ( BC:26969 ) |
| 69025 | For a specific PCB document and with the 'Component re-route' option enabled (on the PCB Editor - Interactive Routing page of Preferences), moving any component would result in the error "Object accessed after being destroyed..." being encountered. ( BC:27027 ) |
###### Multi-board Design
| 68356 | When attempting to map pins between the inline connectors of a harness within a multi-board schematic, Altium Designer would completely freeze and could not be terminated via the Windows Task Manager. ( BC:26806 ) |
|---|---|
###### Harness Design
| 67903 | Enhanced the 'Update From Libraries' feature to now also include wires, cavity components and associated parts (when accessed from a wiring diagram), and coverings, labels and associated parts (when accessed from a layout drawing). Note that for an aforementioned object to be included in the update, a component assigned to the object must include a link to a schematic symbol. ( BC:27779 ) |
|---|---|
| 68314 | Jumper wires defined in a wiring diagram are now correctly accommodated in the associated layout drawing. With a bundle selected in the layout drawing, the Bundle Objects region of the Properties panel will now include such jumper wires that start and end at the same connection point as part of that bundle. Such wires will only have the option to define their length manually. The entered value will then be included in the harness project's ActiveBOM document and manufacturing drawing (BOM table and wiring list). ( I:23859 ) |
###### Platform
| 67522 | Improved notifications appearing in Altium Designer Develop relating to cases where subscription is nearing expiry, subscription has already expired (and the Altium Develop Workspace is in view-only mode) and when there are no Author seats available. |
|---|---|
| 68634 | The End User License Agreement (EULA) has now been replaced with the Master Services Agreement (MSA), when installing Altium Designer Develop and Altium Designer Agile. Altium Designer remains using the EULA (which has also been updated). |
###### Data Management
| 63778 | When using the Manufacturer Part Search panel, only the last filter to be applied would be correctly displayed (name and parameter) above the results list. Any previously selected filters would be displayed in name only, with parametric information missing. |
|---|---|
| 63779 | It was not possible to scroll the content of the Manufacturer Part Search panel's Details pane, when the cursor was positioned over certain areas. |
| 66024 | When sharing an item in a Workspace with a new user, the entry for that user (in the Share For Item dialog) would initially (and incorrectly) display their email rather than their organization. |
| 66242 | While browsing components in the 'Where-used' view of a component template (in the Explorer panel), changing the Revision State for one or more selected components would not automatically be reflected back in the view. |
| 66867 | Placing a reuse block from the Explorer panel would result in the error "Value cannot be null. (Parameter 'pcbSnippetGUID')..." being encountered. ( BC:26812 ) |
| 67416 | After refreshing the Components panel, revision states for models were not being updated. ( BC:24630 ) |
| 68164 | The Custom Parts Provider Synchronization feature, used to map - through a Custom Parts Provider Synchronization Configuration document (*.PrtSync) - supplier data from a specified database source to Workspace supply chain data, can now be used when connected to a Workspace hosted on Altium 365 GovCloud. |
| 68245 | For a component in an ActiveBOM, the ranking specified for an added manual solution would be lost after updating to use a later revision of that component in the design. |
| 68247 | When using the Library Importer to import footprints in a PCB Library document into a connected Workspace, any footprint whose description exceeded 256 characters would fail to import, even though the Importer reported that the import had been successful. |
| 68705 | In some cases when attempting to release changes made to an existing component (through the Component editor in its Single Component Editing mode), the error "Interface not supported" would be encountered. |
| 68708 | When attempting to add a specific part choice (LM2940IMP-15 from Texas Instruments) to any component in a Workspace library, the error "Value cannot be null. (Parameters 'source')" would be encountered. |
| 68907 | In the specific case of working with Altium Designer 26.1 and connected to a Workspace, when viewing placed comments in any design project, the user name, in both the contextual commenting window and the Comments and Tasks panel, was showing as "Anonymous" instead of the person who placed the comment. |
###### Import/Export
| 68664 | When exporting a PCB into Ansys EDB format, capacitor values specified in fF (femto Farad) were not being recognized, defaulting instead to 1nF. ( BC:24118 ) |
|---|---|
## Version 26.2.0
*Altium Designer Develop – Released: 8 January 2026, Version 26.2.0 (build 10)
Altium Designer Agile – Released: 8 January 2026, Version 26.2.0 (build 28)
Altium Designer – Released: 8 January 2026, Version 26.2.0 (build 7)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_2)
###### Schematic
| 65661 | In some cases when trying to create an integrated library (from project documents) from an active schematic document, an Access Violation (in module "IntegratedLibrary.DLL") would be encountered. |
|---|---|
| 67949 | Alpha-numeric sorting of pins by Designator was not working correctly in the Schematic Library editor's Symbol Wizard, resulting in "A1, A10, A11,...A19, A2, A20, A3, A4,...A9" for example, rather than "A1, A2, A3,...A18, A19, A20" as expected. |
| 67982 | When replacing a file-based component with a Workspace Library component, using the '...' control associated to the Design Item ID field in the Properties panel, the parameters did not update to those of the Workspace component. |
###### PCB
| 67160 | With the 'Live Highlighting' option enabled (on the PCB Editor - Board Insight Display page of Preferences) and during placement of a via, repeatedly switching between possible nets highlighted in the background would lead to the error "List index out of bounds" being encountered. |
|---|---|
| 67883 | When exporting a PCB containing text with height '0' to DXF format, the error "eInvalidInput" would be encountered. |
| 68177 | After selecting and deleting multiple Component Layer Pair entries on the Layers & Colors tab of the View Configuration panel, the entries would still remain displayed. ( BC:26733 ) |
| 68420 | For a specific design, when copying a component (with defined die pads, bond finger pads, and bond wires as part of its footprint) and pasting it multiple times, attempting to then save the PCB document would result in the error "Duplicates not allowed..." being encountered. |
| 68627 | With the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings) and a component placed on a polar grid selected, the options associated with that grid (Range/Angle and Rotation) were missing from the Properties panel. ( BC:26858 ) |
| 68640 | In some cases, with the PCB.Performance.InteractivePropertyPanel.Optimization option enabled (Advanced Settings) and after repouring a selected polygon pour multiple times from the Properties panel, switching to the 'Assign net' action and clicking back in the design space would result in the error "Value cannot be null. (Parameter 'source')" being encountered. |
| 68661 | The geometry (width and height) of rectangles used within PCB footprints was incorrectly altered (due to rounding errors) when the track width was specified in mm. ( BC:26867 , BC:26885 ) |
###### PCB CoDesign
| 67921 | In some cases when working with the PCB CoDesign feature, after completion of a comparison an error relating to a memory leak (an assertion failure in file "Adv3D_GeometryMaker.pas") would be encountered. |
|---|---|
###### Wire Bonding
| 62571 | Added support for generation of a Wire Bonding Table Report from a panelized PCB document. |
|---|---|
| 63094 | The DRC check for Un-Routed Net violations was incorrectly being applied to bond wires. ( BC:25803 ) |
| 66918 | Bond wires and die pads are now displayed when viewing a panelized PCB document in 3D. |
| 67657 | On applying changes to constraints for a Wire Bonding design rule in the PCB Rules and Constraints Editor dialog, the rule was displayed as not having been saved (asterisk next to its name) and it was not possible to export and import rules. ( BC:25810 ) |
| 68042 | A new 'IsBondwire' query keyword (PCB Object Type Check) is available, when constructing logical query expressions to use in the filtering of objects in a PCB/PcbLib or in the scoping of a design rule. |
###### Multi-board Design
| 67619 | Where multiple entries (representing linked components) exist on the same side of a custom part placed on a multi-board schematic document, attempting to multi-select entries and drag them, would result in the error "Unable to cast object..." being encountered. ( BC:26133 ) |
|---|---|
###### Harness Design
| 61558 | When placing a bundle in a layout drawing, the bundle now 'tracks' its drawn length, with the value entered into the Length field by default. When the Length field (actual physical length) is set and this differs to the drawn length, the bundle will display a break symbol at the center of its longest segment, to indicate that the bundle is Not to Scale (NTS). The 'Drawn Length' is displayed in the Properties panel, along with a new 'Add Break Symbol' option, providing the ability to control the display of the break symbol. ( I:25610 ) |
|---|---|
| 62933 | After selecting a connection point (with no assigned objects) in a layout drawing, the 'Add' button associated to the Assigned Objects region of the Properties panel would display as 'disabled' until clicked. ( BC:26250 ) |
| 65333 | In some cases, the drawing order of labels was incorrect for a layout drawing view placed in a harness manufacturing drawing document (HarDwf), compared with the source layout drawing document (LdrDoc), resulting in a label appearing 'behind' a bundle instead of in front of it. ( BC:26470 ) |
| 67904 | In some cases when importing a component (connector) from a project's wiring diagram into its layout drawing, the associated connection point was created but pins were not automatically assigned, resulting in an empty bundle object. |
###### Data Management
| 66497 | In a specific case and when connected to a particular Altium 365 Workspace, the part choices displayed for a certain component were different when viewed between the Components and Properties panels. |
|---|---|
| 66581 | Added the ability (for those with assigned operational permission) to preserve lifecycle state when performing component synchronization between a Workspace and a component database. |
| 67302 | The part choices list for a component would be overwritten if the 'Part Choices Revision Control' option was enabled (on the Admin-Settings-Components page of the Workspace's browser interface) and changes to the part choices list made to that component (and released to a new revision), without restarting Altium Designer first. |
| 67806 | If the Document Path field was cleared/empty on the System - Default Locations page of the Preferences and Altium Designer restarted, opening a project from the connected Workspace (fresh, no local copy previously), modifying and attempting to save it back to the Workspace, would result in the error "Invalid URI: The format of the URI could not be determined..." being encountered. |
| 67950 | Azure SQL Schema tables were not accessible in Altium Designer's Custom Parts Provider Synchronization Configuration document (*.PrtSync), with the errors "ERROR [42000] [Microsoft][ODBC Driver 18 for SQL Server][SQL Server]Incorrect syntax near '`'" and "ERROR [42000] [Microsoft][ODBC Driver 18 for SQL Server][SQL Server]Statement(s) could not be prepared" being encountered. This was due to Altium Designer sending backticks (`) in a query, which the SQL Server/Azure SQL does not support. |
| 68005 | In a specific case, attempting to generate a Bill of Materials report from a PCB design project's ActiveBOM would result in the error "Unable to sort because the IComparer.Compare() method returns inconsistent results..." being encountered. |
| 68037 | The 'BOM CoDesign' feature, delivered by the BOM.CoDesign option (Advanced Settings), is now officially made Public with this release (ON by default). In addition, the feature 'Including/Excluding Supplier Data in a BOM Comparison', delivered by the BOM.CoDesign.Comparison.IncludeSupplierData option (Advanced Settings), is also now officially made Public with this release (OFF by default). |
| 68583 | A default Workspace template was not being loaded when creating the associated new entity, if that template had been added through the Data Management - Templates page of the Preferences. ( BC:26847 ) |
###### Import/Export
| 63867 | When importing a specific xDX Designer design, the project's library (*.lmc) could not be imported and an empty project was generated as a result. |
|---|---|
| 67825 | When importing a specific OrCAD design, the footprint linked to instances of a particular component on the generated schematic document was incorrect. |
## Version 26.1.1
*Altium Designer Develop – Released: 3 December 2025, Version 26.1.1 (build 6)
Altium Designer Agile – Released: 3 December 2025, Version 26.1.1 (build 13)
Altium Designer – Released: 3 December 2025, Version 26.1.1 (build 7)*
[New in Altium Designer](/documentation/altium-designer/new#ad_26_1)
###### Schematic
| 62751 | Added a new advanced settings option 'WSM.DotNetECOImplementation' that, when enabled, optimizes and accelerates ECO processing functionality. |
|---|---|
| 66529 | Double-clicking on a placed component would correctly access the Properties panel with the Designator text selected, ready for change. However, double-clicking on a subsequent component would not result in the designator text being selected, but rather the cursor placed at the start of the field. ( BC:25802 ) |
| 67151 | In some cases when working with a schematic document, crossing of signal harnesses under a compile mask (with the 'Display Cross-Overs' option enabled on the Schematic - General page of Preferences), would result in the error "EOleException: Index was outside the bounds of the array" being encountered. |
| 67186 | There was a noticeable delay in the loading of properties into the Properties panel when switching between symbols in a schematic library (.SchLib). ( BC:25112 ) |
| 67514 | In some cases when switching between comments in a schematic, the error "Cannot set Visibility or call Show, ShowDialog, or WindowInteropHelper.EnsureHandle after a Window has closed" would be encountered. |
| 67618 | After making the name of a parameter visible in the design space, it would display twice while dragging that parameter to a different location. |
###### PCB
| 52067 | With Violation Overlay Style set to 'None (Layer Color)' and Overlay Zoom Out Behaviour set to 'Base Pattern Scales' (on the PCB Editor - DRC Violations Display page of the Preferences), opening or creating a PCB would result in an Access Violation (in module 'ADVPCB.DLL') being encountered. ( BC:19367 ) |
|---|---|
| 58670 | Added option (PCB.Performance.PadViaTemplate.LoadingOptimization) to store Pad Via templates not linked to an external Pad Via Library, inside the PCB document, enabling faster load times. |
| 61493 | Added an Advanced Settings option (PCB.ViaInstancing) that when enabled, enhances performance when building the geometry of an instance of a via, reducing both memory consumption and scene building time. |
| 63635 | There was a noticeable delay when starting to pan within the design space, when an interactive command (e.g. Move Object, Interactive Routing, etc...) was running. |
| 65474 | Observing the IPC-7351B standard in relation to padstack defaults, where the solder mask openings are typically a 1:1 ratio of the land size, default values for the Solder Mask Expansion rule (in PCB documents) and rule-driven solder mask expansion (in PCB library documents) are now set to 0 mil (previously 4 mil). |
| 65539 | After adding comments to a PCB, switching to 3D viewing mode, changing to orthographic projection and rotating the PCB, would result in PCB artifacts being displayed. |
| 65636 | Added a new advanced settings option 'PCB.SimbeorVersion' to control the version of Simbeor used in the calculation of delay and impedance (Simbeor 2020.3 (option '0') or Simbeor 2023.1 (option '1')). |
| 65828 | With a polygonal-shaped object selected on a PCB and when using the Paste command from the right-click context menu in free space within the Outline Vertices section of the Properties panel, the error "Exception has been thrown by the target of an invocation..." would be encountered. |
| 65866 | As part of the PCB.Performance.InteractivePropertyPanel.Optimization option (Advanced Settings), the Properties panel has been further enhanced when working with the Interactive Routing/Differential Pair Routing/Multi-Routing, Quick Routing, Interactive Sliding and Interactive Via Dragging features, to increase performance and optimize access to properties, especially with larger designs. |
| 65971 | Placing (or copying/pasting) from a PCBLIB to a PCB document did not follow the physical order of the layers, resulting in primitives being placed on the wrong layers on the PCB document. Note that as part of the fix for this issue, you must resave your PCB libraries using Altium Designer 22.11 or later. |
| 66010 | When routing to a pad that was previously impacted by running the 'Remove Unused Pad Shapes' feature, the missing annular ring was no longer being detected by DRC. ( BC:24704 ) |
| 66318 | When using the PCB Library panel's 'Select All' command (on the right-click context menu), all footprints in the list would only be selected if the command was used on the first (top) footprint in the list. |
| 66319 | Design Rule Check (DRC) would incorrectly report Un-Routed Net violations on multiple SMT pads thermally connected to a polygon pour, when Thermal Relief was set to 'Auto' and overlapping Polygon Connect Style rules were present. |
| 66678 | In some cases when using the automatic diff pair length tuning tool to phase match between the sides of a differential pair, the actual measured Tooth Width of the generated sawtooth-based pattern differed from that specified in the Auto Tuning Process dialog. ( BC:25941 ) |
| 66726 | With the PCB.Performance.InteractivePropertyPanel.Optimization option disabled (Advanced Settings) and multiple parameters (component designators and/or comments) selected in the design space (or multiple components selected and clicking through to child Designator or Comment in the Properties panel), the Autoposition property and Value visibility control ('eye' button) were missing from the Properties panel. ( BC:26018 ) |
| 66879 | Delay values for nets and xSignals that included a length tuning pattern were not being calculated and were incorrectly displayed as 0 ps in both the Properties and PCB panels. ( BC:26054 ) |
| 66948 | For a Clearance design rule defined through the PCB Rules and Constraints Editor dialog and where the clearance matrix contains differing values for primitive combinations, the Gap value in the Applicable Binary Rules dialog did not correctly reflect the clearance value defined for the selected primitives in the rule's clearance matrix. |
| 67027 | In some cases, copying-pasting a rectangle and then attempting to change that pasted rectangle's size, would lead to an Access Violation (in module 'ADVPCB.DLL') being encountered. ( BC:26086 ) |
| 67094 | With the PCB.DRC.OnlineOptimization option enabled (Advanced Settings), running a DRC for a rule class from within the PCB Rules And Violations panel would result in the violations for other rule classes becoming cleared. |
| 67123 | When exporting a PCB as a Specctra design file, the export process had, in some cases, become considerably slower. |
| 67161 | In some cases when working with a selected polygon pour, the error "Object accessed after being destroyed" would be encountered. |
| 67207 | When modifying the assigned layer numbers of existing Component Layer pairs in the PCB Library or PCB editors, Altium Designer new mechanical layers would be incorrectly generated. Deleting these layers would result in the associated Layer Type being lost, reverting to 'N/A'. |
| 67224 | It was not possible to gloss differential pairs with rounded corners (Hugging Style = Rounded) when the glossing Effort was set to Weak. ( BC:26265 ) |
| 67238 | The 'PCB Properties Panel Optimizations' feature, delivered by the PCB.Performance.InteractivePropertyPanel.Optimization option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 67466 | Added a 'hand' cursor when panning (Right-Click, Hold&Drag) during an interactive process within a PCB document. |
| 67534 | For a rigid-flex design with coverlay layers defined and added to a board region with assigned flex stack, setting the Active Layer field to a coverlay layer (on the Layers & Colors tab of the View Configuration panel) would result in Altium Designer becoming unresponsive. ( BC:26402 ) |
| 67894 | In some cases when working within the Properties panel, the error "Object reference not set to an instance of an object" would be encountered. |
###### PCB CoDesign
| 64925 | For a specific PCB design, attempting to run the PCB Comparison feature would result in the error "System.NullReferenceException: Object reference not set to an instance of an object" being encountered. |
|---|---|
| 67414 | In some cases when running a comparison, the error "Object reference not set to an instance of an object" would be encountered. |
###### Constraint Manager
| 64463 | Introduced a ‘Class Filtering’ capability when working with the Clearances view. This enables the construction of filters (or groupings) of classes to allow switching between, and working with, focused sub-sets of the clearances matrix. |
|---|---|
| 65702 | When working with a Workspace project that uses Constraint Management, if the project's constraints.xml file was deleted locally (through Windows File Explorer), the Save to Server dialog would no longer appear when using the control (Save to Server) to save the project back to the Workspace. |
| 65937 | It is now possible to set/edit a Creepage value when multiple cells are selected in the Clearances Matrix. Changes made are reflected by the Creepage rule(s) being created/updated in the All Rules view (when the Constraint Manager is accessed from the PCB). |
| 66146 | For a parameter set associated to a signal harness whose directives have already been imported to the Constraint Manager, subsequent selection of the parameter set object on the schematic would result in the error "Exception has been thrown by the target of an invocation..." being encountered. ( BC:25707 ) |
| 66590 | Enhanced handling of clearance rules with custom query expressions when migrating from the older design rules system to the Constraint Manager. This includes better handling of rules with scope expressions targeting inner (mid) layers and ensuring such rules are made Advanced Rules (and not Basic Rules). |
| 66788 | For a specific design, attempting to access the Constraint Manager from a schematic document would result in the error "An item with the same key has already been added..." being encountered and subsequently all views becoming empty. |
| 67392 | After creating a new clearance rule in the Clearance view of the Constraint Manager, the interactive multi-routing tool did not respect the minimum clearance boundary during routing. |
###### Draftsman
| 49410 | For a specific project, the software would crash when updating the Draftsman document with changes from the PCB, then selecting a placed Ordinate dimension. |
|---|---|
| 63602 | When editing a Workspace Draftsman Document Template, placing a drill drawing view or a transmission line table would result in the error "Object reference not set to an instance of an object" being encountered. ( BC:24492 ) |
| 65278 | Added support for importing DXF files including splines, into a manufacturing drawing document (.PCBDwf/.HarDwf/.MbDwf). (Requires the Draftsman.TeighaNet advanced settings option to be enabled). |
| 65704 | Added support for importing DXF files (version R12 and later) into a manufacturing drawing document (.PCBDwf/.HarDwf/.MbDwf). (Requires the Draftsman.TeighaNet advanced settings option to be enabled). |
###### Wire Bonding
| 63827 | In the primitives region of the PCB panel (with a selected component in Components mode) and PCB Library panel (with a selected footprint), bond wires are now presented with the correct type (Bond Wire). Selecting a bond wire primitive will select/highlight that bond wire within the main design space. In addition, a corresponding "Show Bond Wires" option is now available on a region's right-click context menu, for toggling bond wire visibility. |
|---|---|
| 63869 | After running a DRC and browsing length violations for bond wires in the PCB Rules And Violations panel, those violations would unexpectedly have changed after saving-closing-reopening the PCB document. |
###### 3D-MID Design
| 65950 | For a selected track, it was possible to type a new value into the Length field (in the Properties panel) which did not change the actual length. Resolving this, the Length field has been made non-editable. |
|---|---|
| 67570 | Added a new advanced settings option '3DLayout.DRC' that, when enabled, provides batch Design Rule Checking (DRC) for Width, Clearance, Length and Matched Lengths rule violations, in respect to routed tracks on your 3D substrate. Note that while a generated DRC report will provide information for all of these checks, only clearance violations will be highlighted within the main design space. |
###### Multi-board Design
| 64949 | Added the ability to define the 'Termination Type' for a selected harness entry on a multi-board schematic. Choose from 'Connector', 'Crimps/Ferrules' and 'Wire termination'. The information is reflected in the properties for the selected harness itself and in the properties for the selected corresponding module entry. ( I:25312 ) |
|---|---|
| 67391 | When using custom parts in a multi-board schematic, it was possible for the data to become corrupted, leading to data loss and experiencing one of various errors/crashes, depending on the nature and extent of the corruption. |
###### Harness Design
| 61571 | Added the ability to generate, through an OutputJob, a single Excel Workbook containing data for use by harness manufacturers. The generated Workbook includes sheets for ‘Bill of Materials’ (useful for quick quote generation), ‘Wiring List’ (for use with wire processing machines), ‘Labels’ (a summary of the physical labels to be printed for harness bundles, for use with Zebra or other printers) and ‘Coverings’ (a summary of the coverings to be applied over harness bundles). ( I:25365 ) |
|---|---|
| 63973 | Harness wires connected with a wire break are now recognized even if they have different Design Item IDs. In addition, all wire segments with the same designator and connected by the same wire break are now compared (for part number, comment, color and all parameters) and, if any differences are found, a new 'Mismatched parameters in connected wire segments' violation will be reported. In conjunction, a conflict banner will appear in the Properties panel, offering the ability to synchronize all wire segments to use the same parameters as those of the chosen wire. ( I:26785 ) |
| 65569 | Added the ability to apply/extend a covering over a junction point (a connection point in the layout drawing where two or more bundles come together). In addition, the start of a covering is now taken as the left-most, top-most point of its path, and that path now includes only the bundles the covering lays on. ( I:24932 ) |
| 66016 | For a harness component with a defined crimp cavity whose part contained no symbol and one or more parameters with empty values, using the 'Update From Libraries' command would result in the error "System.ArgumentNullException: Value cannot be null. (Parameter "value")" being encountered. |
| 66323 | For wire, cable and covering entries in the ActiveBOM or a BOM Table in a manufacturing drawing document (*.HarDwf), the entry in the Quantity field is now 'As Required'. |
| 66740 | Enhanced the pin ordering for a wiring list placed in a harness manufacturing document. Now, for the connector with the most wires, automatic grouping is applied and all of its cavities are correctly grouped in the From column. |
| 66741 | After placing and configuring a connection table or wiring list in a harness manufacturing drawing document (*.HarDwf), a subsequent copy-paste of the object would result in the columns and other configured parameters being reset to their defaults. ( BC:22637 ) |
| 67130 | For a wire break with a defined Wire Designator, the designator was not preserved when connecting a wire to that break. |
| 67214 | After locking the Length parameter for a selected bundle on a layout drawing, it was not possible to then unlock it again. ( BC:26239 ) |
###### Platform
| 60238 | Added a new advanced settings option 'System.UseWebView2' to enable use of WebView2 for browser-related elements within Altium Designer (e.g., the Home page). This delivers access to the latest web browser engine within Altium Designer, just by updating Windows. Note that when disabled or if a connected Workspace does not support WebView2, CefSharp v.126 will automatically be used . |
|---|---|
| 65737 | With this release, Altium Designer switches from using .NET 6 to .NET 8. |
| 65961 | Whenever required to sign in to your Altium account through your default Web browser (driven by the 'Unified Login' feature), Altium Designer will now automatically be presented (given focus) once the log-in process completes. |
###### Data Management
| 59401 | When a comment is added as part of a design review, a link to that review ('From <DesignReviewName>') is now presented in the contextual commenting window for that comment (within the design space). |
|---|---|
| 63542 | Cross-selection between a selected part on a schematic and the corresponding line in the project's ActiveBOM document, was not working. ( BC:24441 ) |
| 63990 | For a specific component, it was not possible to open its associated data sheet from within the Manufacturer Part Search panel or Add Part Choices dialog. |
| 64571 | In some cases during poor internet connectivity, the warning "Push notifications service was not properly initialized. Connection Timeout" would appear and Altium Designer would become unresponsive, requiring termination through the Task Manager. ( BC:24707 ) |
| 64777 | After adding a new column for a component type to the Manufacturer Part Search panel, that column was not visible until switching to another component type and back again. |
| 64783 | Added the ability to define and sync part choice information using the Components Synchronization feature and its related Components Synchronization Configuration document (*.CmpSync). |
| 65063 | In some cases when working with the Project Releaser, an Access Violation (in module "ProjectReleaser.dll") would be encountered. |
| 65126 | In some cases when generating a BOM report from an ActiveBOM, adding data columns from the source PCB would lead to the error "The method or operation is not implemented" being encountered. |
| 65397 | A new control "Refresh VCS Statuses" (with associated tool-tip warning) is now presented next to a project’s entry in the Projects panel if there is an issue connecting to a Workspace and the latest VCS states of project documents are not able to be refreshed. Once connection resumes, click the control to bring the VCS states back into sync and to see the latest changes. |
| 65690 | After changing the name of a connected Workspace, a PCB design's project file (*.PrjPcb) would still refer to the old Workspace name in any alternate parts defined for variants. The Variant Manager and the Item Manager would therefore incorrectly present the old naming. |
| 65696 | Added a new advanced settings option 'VCS.HideProjectExternalRepositoriesLinks' that, when enabled, hides links to external VCS repositories (created automatically when making a project under external VCS available to a connected Workspace). |
| 66071 | Added support for making a copy of a Workspace project (from the Projects panel's right-click context menu) using defined (and enabled) process workflows. |
| 66123 | In a specific case and when getting advanced part data from SiliconExpert for a selected part in the Manufacturer Part Search panel, the error "Object reference not set to an instance of an object" would be encountered. ( BC:25701 ) |
| 66241 | After batch-updating the lifecycle state for all components in a design project, the first component's lifecycle was not updated at all. In addition, the display of the new lifecycle state for all other components was not refreshed until after a restart of the software. |
| 66273 | Where the Explorer panel is configured to present the Altium Content Vault ('Explorer.ShowContentVault' option enabled in the Advanced Settings dialog), the Library Health entry (in the listing of server folders) is no longer displayed. |
| 66293 | For a specific project, attempting to access its history would result in the catastrophic error "Object reference not set to an instance of an object..." being encountered. ( BC:25786 ) |
| 66358 | Attempting to add a solution from a custom part provider source (defined in a connected Enterprise Server Workspace) to a component in an ActiveBom, using the 'Add Solution » Create/Edit Manufacturer Links' feature, would lead to the error "Failed to pull data" and result in the solution not being displayed for the component. |
| 66419 | When attempting to export the active Project History view for a project to PDF using the Smart PDF feature, the 'Current Document' option was incorrectly available for choice as the export target which, when enabled, led to an Access Violation (in module 'WorkspaceManager.DLL') being encountered . |
| 66445 | When attempting to create a harness template document in a connected Workspace without rights to create a folder, a crash would be encountered. |
| 66510 | In a specific case, trying to detach a project folder that did not have permissions inheritance enabled, when that folder was inside of a folder with inherit permissions enabled, resulted in an Access Violation being encountered. |
| 66532 | When saving the active PCB Library, with a single footprint, to a connected Workspace, the subsequent dialog had a typo for the intended word 'Planned' in its header ("Choose Planed Item Revision"). ( BC:25864 ) |
| 66683 | After creating a component with a part choice through use of the Database to Workspace component synchronization (.CmpSync) feature, when editing that component in the Component editor (in its Single or Batch Component Editing modes), data for its part choice was not being displayed (description, associated supplier solutions (SPNs) and pricing). |
| 66701 | Added ability (for those with assigned operational permission) to preserve a model's current lifecycle state when releasing into a new revision. |
| 66910 | For multiple instances of a component being used in a design, changing the component to a different one, through the ActiveBOM, would not apply that change to all instances in the subsequent ECO. ( BC:26132 ) |
| 66964 | In some cases when attempting to create a new Workspace Library component (via File » New » Component), the error "EOleException: Object reference not set to an instance of an object" would be encountered. |
| 66995 | Improved the performance of the Open Project dialog when loading the project folder view for projects in a connected Workspace and the user has access to many projects. |
| 67009 | Since nested reuse blocks are not supported, commands to place a reuse block have been removed from menus and the Active Bar in both the Schematic and PCB editors, after having created a new reuse block or when editing an existing one. |
| 67074 | When editing a component in the Component editor (in its Single or Batch Component Editing modes) and adding a part choice from a Custom Parts Provider, data for that part choice was not being displayed (description, associated supplier solutions (SPNs) and pricing). |
| 67195 | When a comment is added as part of a design review, a link to that review ('From <DesignReviewName>') is now presented within its corresponding entry in the Comments and Tasks panel. |
| 67357 | Added a new advanced settings option 'BOM.CoDesign.Comparison.IncludeSupplierData' that gives you control over whether or not supplier-related data is included in results when comparing an ActiveBOM with a selected Managed BOM, using the BOM CoDesign feature. When disabled, supplier-related data is excluded from the Differences section (on the Related BOMs tab of the Properties panel, when accessed from a project’s ActiveBOM document) and also in the generated comparison in the Altium Platform’s Web Viewer interface. |
| 67410 | Added support for additional unit-aware data types – Area (mm2), Bar (bar), Bit, Candela (cd), Decimal, Integer, Joule (J), Lumen (lm), Millimetre (mm), Pascal (Pa), Pounds per square inch (psi), Rotations per minute (rpm), Siemens (S), Tesla (T) – when defining a user parameter as part of a component template in a connected Workspace on the Altium Platform. |
| 67803 | Attempting to generate PDF data from a specific Output Job configuration file would result in Altium Designer freezing and needing to be terminated using the Windows Task Manager. |
| 67948 | For non-Workspace Library parts, after creation of a solution for a component in an ActiveBOM, SPNs relating to DigiKey were not being presented in the solutions region. |
###### Import/Export
| 57602 | When importing a specific, hierarchical KiCad design, components were missing from an imported child schematic sheet in the hierarchy. |
|---|---|
| 61888 | When importing a KiCad v.8 design, arc primitives were not being imported on the generated schematic documents. |
| 61963 | When importing a KiCad design, curved tracks were being imported incorrectly, with start and end angles for associated arcs inverted. ( BC:20658 ) |
| 63187 | When importing a specific v8.x KiCad design, polygons were not being imported. |
| 63467 | When importing a KiCad design, the view of the PCB Documents (on the General Import Options page of the Import Wizard) was clipped and could not be adjusted, meaning it was not possible to review the output project structure. |
| 63776 | When importing a version 8.x KiCad design, net classes were not being imported. |
| 65163 | Alternate view modes for components are now supported, in both generated schematic and schematic library documents, when importing an xDX Designer design. |
| 65451 | When importing a specific xDX Designer design, designators were being imported incorrectly. |
| 65907 | When importing a specific Allegro design, package geometry silkscreen objects were missing from the generated Top Overlay and Bottom Overlay layers. |
| 65913 | When importing a specific Allegro design, pads with slot holes were not being imported correctly into the generated Altium Designer PCB document, both in terms of their shape and their coordinates. (Requires the Importer.Allegro.ReadPadLayers advanced settings option to be enabled). |
| 65925 | In some cases when importing an xDX Designer design, images were not being imported/displayed on a generated schematic document. |
| 66138 | When importing a specific Allegro design, the footprint pads of some components were not being imported correctly. |
| 66139 | When importing a specific Allegro design, board outline geometry was not being imported correctly into the generated PCB document. |
| 66664 | When importing an OrCAD design, Japanese (shift_jis charset) and Korean (hangeul charset) symbols in text were not being faithfully imported. |
| 66961 | When importing a specific OrCAD design, power port names would be incorrectly placed to overlap their associated symbol graphics, in the generated schematic documents. |
| 67038 | The Allegro2Altium.bat file, a batch file included in your Altium Designer installation and used to convert an Allegro binary (*.brd or *.dra) file to ASCII format (when such a design/library is not on the same PC as Altium Designer), has been improved to include all configuration files necessary for its use. ​​​​​ |
| 67084 | In some cases when importing an Allegro design, text on a Silkscreen layer would be imported incorrectly. |
| 67101 | When importing a specific OrCAD design, some custom ports were appearing rotated in the generated schematic document and not visually connected to wires (even though they were actually connected to their relevant nets). |
| 67106 | In some cases when importing an OrCAD design, the designator and parameter for some components were being incorrectly placed overlapping on a generated schematic document. |
| 67139 | When importing an Allegro design containing a mechanical component with identical geometry defined on both top and bottom Silkscreen layers (at the library level), text on the Bottom Silkscreen layer would be incorrectly duplicated. |
| 67143 | The 'Import Detailed Allegro Pad Stack' feature, delivered by the Importer.Allegro.ReadPadLayers option (Advanced Settings), is now officially made Public with this release (ON by default). |
| 67176 | When importing a specific OrCAD design, a hidden parameter for a component was being incorrectly displayed on a generated schematic document. |
| 67182 | When importing an Allegro design, component values were incorrectly being displayed on silkscreen layers of the generated PCB document, even though visibility on these layers (for the 'Layers - Components - Comp value' sub-class) was disabled in the original design. |
| 67585 | When attempting to export a PCB to the Protel PCB 2.8 ASCII file format, an Access Violation "Object accessed after being destroyed" (in module 'ADVPCB.DLL') would be encountered. |
###### Power Analyzer by Keysight
| 65355 | When viewing the details for any network in an analysis report, the value presented for the 'Power Consumption for This Network' field was always displayed as "0 Watts", instead of the actual power consumption. |
|---|---|
| 66130 | When increasing the Work Temperature, the resulting Voltage Drop was incorrectly decreasing rather than also increasing. ( BC:20248 ) |
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.