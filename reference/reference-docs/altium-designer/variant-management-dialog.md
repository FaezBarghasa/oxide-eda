# Working with the Variant Management Dialog

_Source: https://www.altium.com/documentation/altium-designer/variant-management-dialog_

Variants are created and configured in the *Variant Management* dialog. To open the dialog, select **Variants** from the **Project** menu (shortcut: **C** , **V** ) or right-click on the project name in the *Projects* panel then select **Variants** .
The dialog can also be accessed by right-clicking on a placed component in the Schematic editor, then selecting **Part Actions » Variants** . In this case, the dialog will be populated with the parts that are currently selected in the Schematic editor.
The *Variant Management* dialog is available when the `UI.ModernVariantsManager` option is disabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . When the `UI.ModernVariantsManager` option is enabled, the [Variant Manager](/documentation/altium-designer/variant-manager) is used for creating and configuring design variants.
## Features of the Dialog
The dialog has two main regions:
The upper **Components for project** region, which lists all of the components in the base design, and if applicable, columns for the applied variants.
The lower **Component Parameters** region, which details all of the parameters of the component(s) currently selected in the upper region, and if applicable, columns for the applied variants.
![Variants are created and configured in the Variant Management dialog.](../../reference-pics/Dlg_VariantManagement_NoVariants.webp?VersionId=ZlIw8lA_mUzqy82TJWgSSsUECdFRg9b3)
Variants are created and configured in the *Variant Management* dialog.
**Options and Controls of the Variant Management Dialog**
Some of this dialog's options/controls are straightforward and require no further explanation. Those that do are described below.
| Components |
|---|
| Project Components | This region lists each component in the project. For each component, the Hierarchy Path and Logical designator are listed as well as Name and physical Designator . The Document and Original Library Link lists where source documents are located. Double-click on a co mpone nt or right-click then select the Cross Probe option to jump to that component on the schematic. |
| Variant of | After a new variant is added, a column appears to the right of Project Components. The name given the new variant appears as the title and the Component Variation column lists any variations for each component. Once the variant has been created, you can configure the state of each component. This is done by clicking the component cell in the new column to reveal or by right-clicking to access the context menu commands. When is clicked, the Edit Component Variation dialog opens with three choices: Fitted – the original component as used in the base design is also fitted/used in this variant of that design. For a newly-added variant, all components are Fitted by default and the cell is empty. Note that individual parameters can also be varied for a Fitted component – type in the new parameter value. Varied par ameters are shown in bold. Not Fitted – the original component as used in the base design is not fitted/used in this variant of that design. For a Not Fitted component, the cell displays the text Not Fitted . Alternate Part – this option gives access to browsing and selecting the alternate part. Once chosen, the cell displays the alternate part's Library Link or server component, whichever was chosen. The lower region of the dialog will display all of the parameters in the alternate part. To make a variant active in the dialog, either click on that variant's name in the column header or click in any of that variant's cells. When variations are configured in this dialog, the settings are saved in the project file. This includes the Not Fitted state, local parameter variations to a Fitted component, and the parameter values of Alternate Parts . The Alternate Parts are stored in the <ProjectName>.PrjPcbVariants file. To change the order the variants are listed, click and hold on the column heading then drag the column to a new location. Use this in combination with the Fit to Width checkbox to position and size the variant of interest in your preferred working location. |
| Right-click Commands | The following are some of the commands available on the Components region's right-click menu. Columns – click to see/hide columns that are not needed. Edit Selected – make changes to the selected component. Filter – click to filter components listed by Show Fitted with Varied Parameters , Show Not Fitted , or Show Alternate . If you have been experimenting with the Filter options and have applied different filters, you may need to reset the filter before attempting another update. To do this, disable the Only Show Varied Components option to clear the filter system, then re-apply it and clear the Filter options as required. Report – click to open the Report Preview dialog to create a printout of the Components region. Save All – click to open a dialog to save a listing of all project components to another location as a tab formatted text file. Save Selected – click to open a dialog to save a listing of all selected project components to another location as a tab formatted text file. Select All – click to select all cells. Invert Selection – click to select all components other than those that are currently selected. Cross Probe – click to show the selected component's location on the schematic. Standard Windows multi-select techniques are supported so you can use them to select and configure multiple components simultaneously. |
**Component Parameters**
Each component in the dialog can have **Parameter Variations** . The **Parameter Name** and its **Original Value** are listed along with **New Value** listings for columns representing variants that have been added. The **New Value** that appears is a copy of the base design component value until changes are made. Parameters that are varied from the base design are shown in **bold** in this region, making them easy to identify. Access the right-click menu for the following additional options.
| Edit Selected, Reset Selected, Reset All | Click to change, restore or reset (all) New Value (s) of the selected variant cell. Edit Selected , Reset Selected , and Reset All are available only when right-clicking in an added variant column. |
|---|---|
| Update Values From Library | Click to bring any parameter changes made to a library component that has been used as an Alternate Part into the variant definitions. Note that this updates the parameters only and not the component. |
| Only Show Varied Values | Click to show only those values that have been varied from the original values. |
| Cut | Click to delete cell contents. A Confirm dialog opens for confirmation before deletion occurs. This option is available only when right-click is done in the Component Variation and New Value columns. |
| Report | Click to open the Report Preview dialog to create a printout of the Component Parameters region. |
| Save All, Save Selected | Click to open a dialog to save all/selected parameters for the selected component to a formatted text file in another location. |
| Invert Selection | Click to select all parameters other than those that are currently selected. |
| Additional Controls |
|---|
| Add Variant | Click to open the Edit Project Variant dialog to create a new variant of the base design. Use this dialog to add, edit or remove a variant and specify any required variant-level parametric data. This button includes a drop-down that is used to access the Make a copy of the Selected Variant command. Copying is particularly useful when you need to define a number of variants that are very similar. |
| Delete Variant | Click to delete selected variant(s). A dialog opens for confirmation before deletion occurs. |
| Edit Variant | Click to open Edit Project Variant dialog to edit a variant. |
| Detailed Report | Click to open the Variant Report dialog to generate a detailed variant report in HTML format. |
| Drawing Style | Click to access the Variant Options dialog in which you can define how non-fitted components and varied parameters will appear, both in the compiled document view of the schematic and in schematic prints. You can also define the appearance for these components in PCB assembly drawings. |
| Fit To Width | Enable this option to automatically adjust the width of the columns based on the content. |
For information regarding how to add and view variants to an Output Job file, visit the [Preparing Manufacturing Data with Output Jobs](/documentation/altium-designer/preparing-for-manufacture/output-jobs) page.
Double-click on a component in the *Variant Management* dialog to jump to that component on the schematic or select **Cross Probe** from the right-click context menu.
## Creating a New Variant
Click the ![Add Variant button](../../reference-pics/Btn_AddVariant.webp?VersionId=x4JWId83.yq07BYUym7gz6xrpAL0hoVJ) button in the *Variant Management* dialog to create a new variant of the base design. The *Edit Project Variant* dialog will open.
![](../../reference-pics/EditProjectVariant_dlg.webp?s4298d1779135776480)
At the very minimum, enter a name for the variant in the **Description** field, which, by default, will have the entry `Variant of <ProjectName>` .
If fabrication variants need to be generated from the design, enable the **Allow variation of fabrication outputs** option in the *Edit Project Variant* dialog. If paste mask outputs need to be generated for a design that includes variants with 'Not Fitted' components, enable the **Allow variation for paste mask** option. These components will no longer have paste mask included on their pads.
You can choose if an alternate part needs its symbol to be changed on a schematic, or its footprint to be added to the PCB using the following options in the *Edit Project Variant* dialog:
**Do not overwrite schematic symbol** – when enabled, non-varied symbols will be used for components for which alternate parts are selected in the variant. Note that this option affects only the representation of the symbol on the schematic sheet. The alternate part symbol is considered when the design connectivity model is built. Therefore, the base and alternate components need to pin-compatible even is the option is enabled. Refer to the Choosing an Alternate Part section to learn more about pin compatibility.
**Do not overwrite PCB footprint** – when enabled, non-varied footprints will be used for components for which alternate parts are selected in the variant. A footprint of an alternative part applied to a variant will not be transferred to the PCB as part of the PCB update (an ECO to add the footprint to the PCB will not be generated).
Regardless whether these two parameters are enabled or not, parameters for the chosen alternate are presented in the ActiveBOM.
You can also define parameters for the variant. For details on how and how variant-level parameters fit into the parametric hierarchy within Altium Designer, see Working with Variant Parameters .
With the variant defined as required, click **OK** . An additional column will open on the right side of the *Variant Management* dialog, with the new variant name as the column title. All the cells will be empty; an empty cell indicates that the component is Fitted and unchanged from the base design. The components can now be configured for the new variant. The image below shows a project that has had two variants created: BGA and TSOP.
![Region 1 details the components in the base design; region 2 details the components in the BGA variant; and region 3 details the components in the TSOP variant.](../../reference-pics/Dlg_VariantManagement_TwoVariants.webp?VersionId=k90PezzNuNWN55demzOEgEk4xbNHZUTa)
Region 1 details the components in the base design; region 2 details the components in the BGA variant; and region 3 details the components in the TSOP variant.
To make a variant the active selection, click its variant name in the column header or click in any of the variant's cells.
The *Variant Management* dialog includes a number of interface features that allow the display of useful information. These are configured via the right-click context menu.
![Right-click context menu, Variant Management dialog](../../reference-pics/ContextMenu_VariantManagement_Columns.webp?VersionId=alblQBlfeOH9JmTqa53ejaotylO8b8a9)
Useful commands not defined previously include:
**Columns**
 
 
*
*
H
i
e
r
a
r
c
h
y
 
P
a
t
h
*
*
 
–
 
s
h
o
w
s
 
t
h
e
 
l
o
c
a
t
i
o
n
 
o
f
 
t
h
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
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
h
i
e
r
a
r
c
h
y
.
 
 
*
*
O
r
i
g
i
n
a
l
 
L
i
b
r
a
r
y
 
L
i
n
k
*
*
 
–
 
d
e
t
a
i
l
s
 
w
h
e
r
e
 
t
h
e
 
b
a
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
 
w
a
s
 
s
o
u
r
c
e
d
 
f
r
o
m
.
**Set Selected As** – use the sub-menu to choose the type of variation (Fitted, Not Fitted, Alternate). Can be used instead of clicking the ![Ellipsis control used to configure a variation](../../reference-pics/Ellipsis_VariantManagementDlg.webp?VersionId=FD8bzypWqrTqfOm723TVlePrtf8_Df6k) control in the component cell. Only available when you right-click on a variant's component cell.
**Only Show Varied Parameters** – only display components that have some form of variation applied in the *Variant Management* dialog.
**Filter** – use the sub-menu to control of which types of variations are displayed in the *Variant Management* dialog. (Works well in combination with the **Only Show Varied Parameters** command.)
## Defining Component Variations
Once the variant has been created, the [state](/documentation/altium-designer/design-variants#Types_of_Variations) of each component is ready to be varied. This can be done by clicking on a component cell in the variant column to reveal the ![Ellipsis control used to configure a variation](../../reference-pics/Ellipsis_VariantManagementDlg.webp?VersionId=FD8bzypWqrTqfOm723TVlePrtf8_Df6k) control, or by right-clicking on the cell and choosing the required entry from the **Set Selected As** context sub-menu.
The ![Ellipsis control used to configure a variation](../../reference-pics/Ellipsis_VariantManagementDlg.webp?VersionId=FD8bzypWqrTqfOm723TVlePrtf8_Df6k) control opens the *Edit Component Variation* dialog.
The *Edit Component Variation* dialog can also be accessed from the compiled tab of a schematic by right-clicking on a component with a defined variant, then choosing **Part Actions » Choose Alternate Part** .
![](../../reference-pics/EditComponentVariation_Dialog_FittedSelected_AD20.webp?VersionId=T3oYUGXhNW9wHQ2rn6m9ieSUu3JEAAB0)
Three choices are offered:
**Fitted** – the original component as used in the base design is also fitted/used in this variant of the design. For a newly added variant, all components are fitted by default, and the cells for the fitted components are empty. Note that individual parameters can also be varied for a fitted component by typing in a new parameter value in the dialog's **Component Parameters** region for the variant.
**Not Fitted** – the original component used in the base design is not fitted/used in this variant of the design. For a Not Fitted component status, the cell displays the text `Not Fitted` and the dialog's lower **Component Parameters** region is blank.
**Alternate Part** – this option allows a different (alternate) part to be selected. The dialog will expand to include controls to browse and locate the required replacement component. Once the part is chosen, the cell displays the alternate part's source link. The **Component Parameters** region of the dialog will display all of the parameters in the alternate part. See the next section for more information.
Standard Windows multi-select techniques are supported. Use these to select and configure multiple components simultaneously.
## Choosing an Alternate Part
When the **Alternate Part** option is selected, the *Edit Component Variation* dialog expands to show the base parameters of the existing part. Use the ![](../../reference-pics/AD-But_ReplaceComponent.webp?VersionId=eMZ_CiH0CpEN3fb9RJl3bpiQ1DTSY5T.) button to browse and locate the required alternate part component in the [Replace Component dialog](/documentation/altium-designer/schematic/placed-components#replace_component) , which is a modal dialog version of the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . All of Altium Designer's component storage models are supported, such as independent libraries, database libraries, as well as Workspace Library components (as shown in the example below).
After selecting an alternate part, the software checks for pin compatibility between the selected alternate component and the original base design component. To be pin-compatible, the alternate must have the same number of pins as the original component, and those pins must be identical in their location and electrical type. The graphical primitives used in the symbols for the two components are not required to match. If the software detects that the alternate component is not pin-compatible, a *Confirm* dialog must be dismissed before the replacement is accepted. In this case, be mindful of the potential impact on the wiring and that an error violation may occur as the design is validated ( **Project » Validate <project name>** ).
![An example of an Alternate Part variation.](../../reference-pics/AD_Dlg-VariantManager-AlternatePart_20-0.webp?VersionId=xQNYrcu.a7PLRBNXra0Assdwe.zoSlJJ)
An example of an Alternate Part variation.
The newly-applied alternative component can be checked in the design space. Refer to the [Working with Variants in the Design](/documentation/altium-designer/variants-in-design#examine_varied_components) page to learn more.
## Resetting and Updating Variant Data
Design variations set up in the V *ariant Management* dialog are ultimately saved in the project file. This includes the 'Not Fitted' state, local parameter variations to a Fitted component, and the parameter values of Alternate Parts. The actual Alternate Parts are stored in a [ `ProjectName].PrjPcbVariants` file. The *Variant Management* dialog includes commands for resetting parameters and updating components, which helps to ensure that they are in sync with the source component libraries.
### Updating a Varied Component Parameter
Parameters modified locally in the *Variant Management* dialog can be restored to their original value by right-clicking on the modified parameter (shown in bold) in the Variant Parameter list, and then choosing **Reset Selected** from the context menu – as shown below. Note that multiple parameters can be selected at once then reset in a single action, or **Reset All** used to reset all parameters for that component.
![Modified parameter(s) can have their value(s) restored using the Reset Selected command.](../../reference-pics/ResetSelected_AD18_x.webp?VersionId=AFxcqmMI5D6FAs3ootEYenrMl_9SaozB)
Modified parameter(s) can have their value(s) restored using the **Reset Selected** command.
### Updating an Alternate Part Parameter
If a library component that is used as an Alternate Part has had parameters changed in the library, you can bring those changes directly into the variant definitions in your project by right-clicking in that Variant's Parameter list and selecting **Update Values from Library** from the menu (as shown below). Note that this updates the parameters; if you need to update the graphic, use the technique described below.
![If an Alternate Part component has been modified in the library, use the Update Values from Library command to refresh the copy used in the project.](../../reference-pics/UpdateValuesFromLibrary_AD18_x.webp?VersionId=GGUE.31DoHa3wiQf2nNQ2cKSYBiF1mJa)
If an Alternate Part component has been modified in the library, use the **Update Values from Library** command to refresh the copy used in the project.
Following the **Update Values from Library** command, browse to and locate the component in the source library in the *Browse Libraries* dialog and click **OK** to open the *Update Project Variants From Library* dialog. Select/deselect the **Parameters from Library Component** and **Variants to Update** , then click **OK** to complete the update process.
If the component selected for a parameter update is a Workspace component, a basic modal dialog version of the
Components panel
will be opened rather than the
Browse Libraries
dialog. Browse or Search to locate the component, click
OK
to open the
Update Project Variants From Library
dialog then select the desired parameters for updating, as described here.
![Updating a varied component from the source library. Here you configure which parameters are updated, and to which variant the updates are applied.](../../reference-pics/UpdateValuesFromLibrary2_AD19_x.webp?VersionId=vWj3jOiFO.v8rABMOPKj37FLoBz.WkD_)
Updating a varied component from the source library. Here you configure which parameters are updated, and to which variant the updates are applied.
**Options and Controls of the Browse Libraries Dialog**
Libraries - displays the current library. Use the drop-down arrow to access a list of available libraries then select the desired target library. Click the button to open the Available File-based Libraries dialog in which you can add or remove libraries.
Find - click to open the File-based Libraries Search dialog to locate additional libraries.
Mask - enter the desired key words to mask results in the Component Name list. The drop-down lists previously used key words.
#### Upper Grid
Component Name - displays the name of the component.
Library - displays in which library the component is located.
Description - a brief description of the component.
Footprint - displays the associated footprint (if any).
<nn> components - displays the total number ( nn ) of components.
#### Lower Grid
Model Name - displays the model name of a component currently selected in the upper grid.
Type - displays the model type of a component currently selected in the upper grid.
#### Preview Windows
Upper Window - displays the schematic symbol of the component currently selected in the upper grid.
Lower Window - displays the footprint of the component currently selected in the upper grid.
 
 
2
D
/
3
D
 
-
 
u
s
e
 
t
o
 
t
o
g
g
l
e
 
b
e
t
w
e
e
n
 
2
D
 
a
n
d
 
3
D
 
p
r
e
v
i
e
w
 
i
m
a
g
e
s
.
**Options and Controls of the Update Project Variants From Library Dialog**
**Parameters from Grid** - lists of all parameters and their values of the selected component. Check the box to select the parameters to be updated. Parameters are grayed out if they cannot be used to update (e.g., when no components contain a parameter of that name).
Project Variants To Update Grid - a list of all variants that currently exist in the project. Check the box to select the variants to be updated.
Choose Component - click to open a dialog in which you can search for components.
All parameters are listed on the left of the *Update Project Variants From Library* dialog – if required, any parameter can be deselected to exclude it from the update process. On the right of the dialog, the target project variant can be changed ( **Project Variant To Update** ). This will default to select the variant that was selected when the **Update Values from Library** command was activated.
Note that this parameter update process brings parameter values directly from the library into the *Variant Management* dialog, and does not update the copy of the component that is stored in the `[ProjectName].PrjPcbVariants` file. If you later perform one of the **Reset** commands to reset parameter values, which retrieves values from the `PrjPcbVariants` file, it may revert a parameter value to an earlier value and overwrite any current changes. To ensure that this cannot happen, update the component in the `PrjPcbVariants` file using the process described below.
### Completely Updating an Alternate Part
If the source component for an Alternate Part has been edited in its library, it can be updated in the design by running the [Update from Library dialog](/documentation/altium-designer/schematic/updating-components-database-file-based-libraries#updating_schematic_components_from_libraries) .
Launched from the **Tools** menu in the schematic editor, the dialog includes an option to **Include Variants** . When this option is enabled, the component list will expand to include any components that have been used as Alternate Parts. Check the components in the list to be updated, and then complete the Wizard to update the required parts from the source.
[![To fully update an Alternate Part, including its graphic, enable the Include Variants checkbox and enable the part to be updated.](../../reference-pics/UpdateFromLibrary_AD21.webp?VersionId=S4NtgpVIcGZGflUWVbfFg8lhEjI8fdXt)](../../reference-pics/UpdateFromLibrary_AD21.webp?VersionId=S4NtgpVIcGZGflUWVbfFg8lhEjI8fdXt)
To fully update an Alternate Part, including its graphic, enable the **Include Variants** checkbox and enable the part to be updated.
If there have been changes made to library components used in the base design, these are also updated in the usual way:
via the Schematic editor Tools » Update from Library command
or the Schematic Library editor Tools » Update Schematics command.
### Change Multiple Parameters for Multiple Components
The *Variant Management* dialog supports multi-select, which means that any number of components can be selected simultaneously in the upper (Component) part of the dialog, and then updates performed on any number of parameters selected in the lower (Parameters) part of the dialog. The dialog also offers Filters (via the right-click context menu), to further refine the selection and the displayed data.
By way of example, to reset the manually-varied parameters for all components, in all variants:
1. In the upper (Component) part of the dialog, use the **Only Show Varied Components** right-click menu option in combination with the right-click **Filter** options to only **Show Fitted with Varied Parameters** . The component list should now display only those components that have manually varied parameters.
2. Right-click in the component list and choose **Select All** from the context menu. All components currently displayed in the upper part of the dialog will be selected.
3. Then right-click in the lower (Parameters) part of the dialog and choose **Select All** from that context menu. All parameters for all components will now be selected. Note that the **Select Column** command could have been chosen instead, which would allow an action (such as Reset) to be applied to the components in a specific variant (column).
4. Right-click again in the parameters list and choose **Reset Selected** from the context menu. Hover the cursor over the image below to show steps 2, 3 and 4.
![Resetting all manually varied parameters, for all components, in all variants. Hover the cursor over the image to show steps 2, 3 and 4.](../../reference-pics/ResetSelected_OnlyVariedParameters.webp?VersionId=I8pSTT_G5.IAjVK0.PQbvuZY9R7q.oVF)
Resetting all manually varied parameters, for all components, in all variants. Hover the cursor over the image to show steps 2, 3 and 4.
If you have been experimenting with the Filter options and have applied different filters, you may need to reset the filter before attempting another update. To do this, disable the **Only Show Varied Components** option to clear the filter system, then re-apply it and clear the **Filter** options as required.
## Working with Variant Parameters
Altium Designer supports parameters at various levels of a project. For example, document-level parameters can be added to each schematic sheet in the **Parameters** tab of the Schematic editor *Properties* panel (available when nothing is selected). Project-level parameters can also be added to a project on the **Parameters** tab of the [Project Options](/documentation/altium-designer/accessing-defining-managing-project-options#parameters) dialog ( **Project » Options** ).
Further to this, parameters can also be added to a variant via the Edit Project Variant dialog. In the *Variant Management* dialog, select the variant column and click the **Edit Variant** button to open this dialog. To add a new parameter, click the **Add** button. Use the *Parameter Properties* dialog that opens to enter the **Name** and set the **Value** of the new parameter then click **OK** . The new parameter is now displayed in the *Edit Project Variant* dialog.
![](../../reference-pics/VariantParameter1.webp?VersionId=iOL.vG0CB8KKz35tXl9JjhMjLwM5hyjq)
Parameters included at various levels in a project exist in a hierarchy, which means you can create a parameter with the same name at different levels in the project, where each has a different value. Altium Designer resolves this situation using priorities in the following way:
1. Variant (highest priority)
2. Schematic document
3. Project
This arrangement means that the parameter value defined in a schematic document overrides the value defined in the Project options, and the parameter's value defined in a Variant overrides the value defined in the schematic document. Note that schematic-level parameters are not available on the PCB or in the BOM. For those types of outputs, project or variant parameters should be used.
A variant parameter can be shown in a schematic or PCB document by placing a special string. Learn more about
Special Strings on a Schematic
and
Special Strings on a PCB
.
In the images below, a parameter called `ProjectTitle` has been defined for the project, and also for each variant. The video shows the behavior on the PCB as the **Variants** selector is used to show the base design, then each variant.
![A ProjectTitle parameter added to the project (via the Project Options dialog) has also been added to each design variant, but with a different value in each case.](../../reference-pics/VariantManagement_ParameterVariation_AD22.webp?VersionId=hpvVCPnFaMpAxdy8NkPanDsTzAYfzjs5)
A `ProjectTitle` parameter added to the project (via the *Project Options* dialog) has also been added to each design variant, but with a different value in each case.
![A special string .ProjectTitle has been placed on the PCB overlay, which is automatically linked to project and variant parameters of the same name.](../../reference-pics/VariantParameters_AD19_x.gif?VersionId=EhCDCe2_4HCrJnm_aSpDYbrCHKWtEH2T) A special string `.ProjectTitle` has been placed on the PCB overlay, which is automatically linked to project and variant parameters of the same name.
## Variants When a DbLink File is Used
Altium Designer supports several ways of storing and working with components, including the use of a DBLink file with the project. A DBLink file is an interface between the components on the schematic and a company database.
Rather than just creating a reference from each component to a specific database record (as is typically done when you place a component from a DBLib-type library), the DBLink model relies on you to initiate a query action based on one or more component parameters. The software then searches the database for a record with fields that contain matching values. When a match occurs, other field values from that record (such as the Part Number) can be returned to the Altium Designer component. The *component parameter-to-database field* mapping is defined in the DBLink document, as is the target database.
► Learn more about [Database Libraries](/documentation/altium-designer/components-libraries/database-libraries)
In a design that does not use variants, the query action is performed using the [Update Parameters from Database](/documentation/altium-designer/schematic/updating-components-database-file-based-libraries#updating_parameters_from_a_database) command, and can also be performed during BOM generation by enabling the **Include Parameters from Database** option (see below), to extract BOM-specific component data, such as price.
For a design that includes variants, the parameters used to query the database are varied in the *Variant Management* dialog. Since those parameter values only exist in the *Variant Management* dialog, the **Update Parameters from Database** command is not used to retrieve database information. Instead, the parameters are extracted from the database when the BOM is being generated.
## Generating a Variant Report
The *Variant Report* dialog accessed by clicking the **Detailed Report** button at the bottom of the *Variant Management* dialog allows you to configure and generate a detailed HTML-formatted report of the defined project variants.
![The Variant Report dialog](../../reference-pics/Variant_Report_AD18.webp?VersionId=HR_1pF3hZP1YFQrzxEa0GbW6rCdNh5ig)
The *Variant Report* dialog
**Options and Controls of the Variant Report Dialog**
Report Only Varied Components - use this option to determine the exact information featured in the report:
 
 
F
u
l
l
 
N
o
n
-
V
a
r
i
e
d
 
I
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
 
(
o
p
t
i
o
n
 
d
i
s
a
b
l
e
d
)
 
-
 
a
l
l
 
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
 
a
r
e
 
l
i
s
t
e
d
,
 
s
h
o
w
i
n
g
 
t
h
e
i
r
 
i
n
c
l
u
s
i
o
n
 
s
t
a
t
e
 
i
n
 
e
a
c
h
 
e
n
a
b
l
e
d
 
v
a
r
i
a
n
t
.
 
F
o
r
 
e
a
c
h
 
c
o
m
p
o
n
e
n
t
,
 
a
l
l
 
p
a
r
a
m
e
t
e
r
s
 
a
n
d
 
t
h
e
i
r
 
v
a
l
u
e
s
 
a
r
e
 
l
i
s
t
e
d
.
 
 
F
u
l
l
 
V
a
r
i
e
d
 
I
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
 
(
o
p
t
i
o
n
 
e
n
a
b
l
e
d
)
 
-
 
o
n
l
y
 
t
h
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
s
 
t
h
a
t
 
v
a
r
y
 
i
n
 
s
o
m
e
 
w
a
y
 
b
e
t
w
e
e
n
 
e
n
a
b
l
e
d
 
v
a
r
i
a
n
t
s
 
a
r
e
 
l
i
s
t
e
d
,
 
s
h
o
w
i
n
g
 
t
h
e
i
r
 
i
n
c
l
u
s
i
o
n
 
s
t
a
t
e
 
i
n
 
e
a
c
h
 
v
a
r
i
a
n
t
.
 
F
o
r
 
e
a
c
h
 
c
o
m
p
o
n
e
n
t
,
 
o
n
l
y
 
t
h
o
s
e
 
p
a
r
a
m
e
t
e
r
s
 
t
h
a
t
 
v
a
r
y
 
i
n
 
s
o
m
e
 
w
a
y
 
b
e
t
w
e
e
n
 
v
a
r
i
a
n
t
s
 
a
r
e
 
l
i
s
t
e
d
,
 
a
l
o
n
g
 
w
i
t
h
 
t
h
e
i
r
 
v
a
l
u
e
s
.
Project Variants - this region lists the original base design ( <Original Base> ) and all defined variants. The generated report could compare one specific variant against the base design, compare one variant against another, or compare all variants against the base design. By default, all defined variants, as well as the original base design, will be enabled for inclusion into the report. Use the associated checkbox to include/exclude entities as required.
Run - click this button to generate the report. The report will be created and opened as the active document within the main design window.
## Variant Errors
Variant settings are stored in the project file ( `*.PrjPcb` ), and this data is read, analyzed and loaded into the *Variant Management* dialog when the dialog is opened. If issues are detected when the data loads, such as any mismatches between component designators or component UIDs, an *Information* dialog will open to outline the problem.
![Resolve designator and UID mismatches before continuing with the design process.](../../reference-pics/Dlg_VariantErrorInfo_AD18_x.webp?VersionId=HttSVp0.B0CKa_yamNb7cBIF4k5DkZxg)
Resolve designator and UID mismatches before continuing with the design process.
Component UID mismatches are automatically resolved, and the corrections will be retained when the project is saved. Duplicate designators must be corrected at the schematic level. To resolve these, validate the project ( **Project » Validate <project name>** ) and check the *Messages* panel for warning/error details.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.