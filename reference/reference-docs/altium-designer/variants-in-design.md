# Working with Variants in the Design

_Source: https://www.altium.com/documentation/altium-designer/variants-in-design_

## Configuring Display of Varied Components in Design Documents
The way in which varied components are presented in schematic design documents (and PCB outputs) is configured in the *Drawing Style* dialog. Those settings subsequently affect how the component variations are presented in printed or PDF outputs, and in PCB printouts such as assembly drawings. To access the *Drawing Style* dialog, click the ![](../../reference-pics/Dlg_DrawingStyle_Btn_DrawingStyle.webp?s510d1793703432403) button at the bottom of the [Variant Management dialog](/documentation/altium-designer/variant-management-dialog) or at the bottom left of the [Variant Manager](/documentation/altium-designer/variant-manager) .
[![](../../reference-pics/Dlg_DrawingStyle_Access_Dlg_VariantManagement_AD26.webp?s31254d1793703508466)](../../reference-pics/Dlg_DrawingStyle_Access_Dlg_VariantManagement_AD26.webp?s31254d1793703508466)
[![](../../reference-pics/Dlg_DrawingStyle_Access_VariantManager_AD26.webp?s29452d1793703544898)](../../reference-pics/Dlg_DrawingStyle_Access_VariantManager_AD26.webp?s29452d1793703544898)
**Options and Controls of the Variant Options Dialog**
### Schematic Drawing Options
These options are used to control which graphics are drawn on top of the schematic components that are not fitted. The components themselves will automatically be drawn as if they are being masked.
Use Graphics - enable to have graphics displayed over schematic components that are not fitted while the documents are being displayed or printed. Choose from the following options:
 
 
U
s
e
 
R
e
d
 
C
r
o
s
s
 
-
 
s
e
l
e
c
t
 
t
o
 
o
v
e
r
l
a
y
 
n
o
n
-
f
i
t
t
e
d
 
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
 
w
i
t
h
 
a
 
r
e
d
 
c
r
o
s
s
.
 
 
U
s
e
 
G
r
a
y
 
B
o
x
 
a
n
d
 
M
e
s
h
 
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
v
e
r
l
a
y
 
n
o
n
-
f
i
t
t
e
d
 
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
 
w
i
t
h
 
a
 
g
r
a
y
 
m
e
s
h
 
b
o
x
.
Use Text - enable to display a string of characters over the not-fitted logical component. If this option is checked, the following options are available:
 
 
T
e
x
t
 
B
o
x
 
–
 
e
n
t
e
r
 
t
h
e
 
t
e
x
t
 
t
h
a
t
 
w
i
l
l
 
b
e
 
o
v
e
r
l
a
y
e
d
 
o
n
 
n
o
n
-
f
i
t
t
e
d
 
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
 
 
F
o
n
t
 
-
 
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
l
o
r
 
s
w
a
t
c
h
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
C
h
o
o
s
e
 
C
o
l
o
r
 
d
i
a
l
o
g
 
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
 
c
o
l
o
r
 
o
f
 
t
h
e
 
o
v
e
r
l
a
y
 
t
e
x
t
.
 
C
l
i
c
k
 
t
h
e
 
C
h
a
n
g
e
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
a
 
d
i
a
l
o
g
 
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
 
a
p
p
e
a
r
a
n
c
e
 
o
f
 
t
h
e
 
o
v
e
r
l
a
y
 
t
e
x
t
.
These options are used to control the appearance of varied parameters.
Modify Text and Font - enable this option to modify the appearance of varied parameters, both in the compiled document view of the schematic and in schematic prints. If this option is checked, the following options are available:
 
 
S
u
f
f
i
x
 
-
 
e
n
t
e
r
 
a
 
s
u
f
f
i
x
 
t
h
a
t
 
w
i
l
l
 
b
e
 
a
d
d
e
d
 
t
o
 
a
l
l
 
v
a
r
i
e
d
 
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
.
 
 
F
o
n
t
 
-
 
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
l
o
r
 
s
w
a
t
c
h
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
C
h
o
o
s
e
 
C
o
l
o
r
 
d
i
a
l
o
g
 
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
 
c
o
l
o
r
 
o
f
 
t
h
e
 
t
e
x
t
 
d
i
s
p
l
a
y
e
d
 
i
n
 
r
e
l
a
t
i
o
n
 
t
o
 
v
a
r
i
e
d
 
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
.
 
C
l
i
c
k
 
t
h
e
 
C
h
a
n
g
e
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
a
 
d
i
a
l
o
g
 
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
 
a
p
p
e
a
r
a
n
c
e
 
o
f
 
t
h
e
 
t
e
x
t
.
**Preview region** – this region of the dialog displays of preview according to your settings. Note that the Preview region displays the presentation of both the Not Fitted components and the Parameter Variation options. However, because a component can not be both **Not Fitted** and **Varied** , these options are not displayed together on the actual schematic sheet.
### PCB Drawing Options
Hide Not Fitted Components – enable to have not-fitted components excluded on generated assembly drawings.
Display Not Fitted Components in Draft Mode - use to enable the display of non-fitted components in assembly drawings in draft mode. Any combination of the following options can be enabled and configured when this option is enabled:
 
 
S
t
r
i
k
e
-
t
h
r
o
u
g
h
 
D
e
s
i
g
n
a
t
o
r
 
–
 
e
n
a
b
l
e
 
t
o
 
d
i
s
p
l
a
y
 
t
h
e
 
d
e
s
i
g
n
a
t
o
r
 
t
e
x
t
 
f
o
r
 
a
 
n
o
n
-
f
i
t
t
e
d
 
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
i
t
h
 
a
 
s
t
r
i
k
e
-
t
h
r
o
u
g
h
.
 
 
U
s
e
 
G
r
a
p
h
i
c
s
 
–
 
e
n
a
b
l
e
 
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
 
t
o
 
a
p
p
l
y
 
a
 
g
r
a
p
h
i
c
a
l
 
o
v
e
r
l
a
y
 
f
o
r
 
n
o
n
-
f
i
t
t
e
d
 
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
 
i
n
 
a
s
s
e
m
b
l
y
 
d
r
a
w
i
n
g
s
.
 
C
h
o
o
s
e
 
o
n
e
 
o
f
 
t
h
e
 
f
o
l
l
o
w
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
:
 
 
 
 
U
s
e
 
C
r
o
s
s
 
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
v
e
r
l
a
y
 
n
o
n
-
f
i
t
t
e
d
 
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
 
w
i
t
h
 
a
 
c
r
o
s
s
.
 
 
 
 
C
o
l
o
r
 
–
 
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
l
o
r
 
s
w
a
t
c
h
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
C
h
o
o
s
e
 
C
o
l
o
r
 
d
i
a
l
o
g
 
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
 
c
o
l
o
r
 
o
f
 
t
h
e
 
o
v
e
r
l
a
y
 
c
r
o
s
s
/
m
e
s
h
 
b
o
x
.
 
 
 
 
U
s
e
 
M
e
s
h
 
B
o
x
 
-
 
s
e
l
e
c
t
 
t
o
 
o
v
e
r
l
a
y
 
n
o
n
-
f
i
t
t
e
d
 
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
 
w
i
t
h
 
a
 
m
e
s
h
 
b
o
x
.
Use Text – enable this option to apply a textual overlay for non-fitted components in assembly drawings.
 
 
T
e
x
t
 
B
o
x
 
–
 
e
n
t
e
r
 
t
h
e
 
t
e
x
t
 
t
h
a
t
 
w
i
l
l
 
b
e
 
o
v
e
r
l
a
y
e
d
 
o
n
 
n
o
n
-
f
i
t
t
e
d
 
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
 
 
F
o
n
t
 
–
 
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
l
o
r
 
s
w
a
t
c
h
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
C
h
o
o
s
e
 
C
o
l
o
r
 
d
i
a
l
o
g
 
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
 
c
o
l
o
r
 
o
f
 
t
h
e
 
o
v
e
r
l
a
y
 
t
e
x
t
.
 
C
l
i
c
k
 
t
h
e
 
C
h
a
n
g
e
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
a
 
d
i
a
l
o
g
 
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
 
a
p
p
e
a
r
a
n
c
e
 
o
f
 
t
h
e
 
t
e
x
t
.
Preview region - this region displays of preview according to your settings. Click 2D / 3D to toggle between 2D and 3D images.
To see how the chosen options apply, ensure the preview window is set to display the component in 2D mode.
## Working with Variants in the Schematic Editor
Altium Designer's schematic editor includes a range of features that provide full visibility of component variations during the schematic capture process, as described below.
### Examine Varied Components
The actions to examine variant details on the schematic are:
1. Select the required variant in the **Variants** section in the *Projects* panel by double-clicking on its entry or by right-clicking its entry and selecting the **Set as current** command. The current variant is displayed in bold, white text.
2. Select the named compiled tab located at the bottom of the schematic sheet.
The Schematic editor will use the symbol graphics for the alternate component. The style configured in the *Drawing Style* dialog will be used (see the Configuring Display of Varied Components in Design Documents section above). If the component is pin-compatible and graphically similar, there may be little noticeable change. To help make it easy to visually identify varied components, the color and font of varied parameters (such as the component comment string) can also be varied. Note the green italic font used for the alternate component in the animation below.
![Graphically identifying the varied component; in this example, both variants use the same component symbol, but the BGA variant uses a different size SRAM.](../../reference-pics/Variants_ParameterHighlighting_AD19_x_static.webp) Graphically identifying the varied component; in this example, both variants use the same component symbol, but the BGA variant uses a different size SRAM.
The compiled tab displays a different **Active Bar** at the top of the design space, which includes variant-specific buttons. These buttons are only available when a variant is selected in the *Projects* panel.
Note that when you switch to a compiled tab the available menu entries will change, reflecting the commands that can be run when you are viewing the physical design. Click on the logical design tab (Editor) at the bottom of the schematic sheet to return to the standard editing menus.
If the **Do not overwrite schematic symbol** option is enabled in the variant settings, the symbol graphics of the base component will be used for the alternate component.
When viewing variants on a compiled tab of a schematic document, alternate part properties are displayed in the *Properties* panel (in a read-only state).
| ❯ ❮ 1 Javascript ID: AltComponentProperties |
|---|
### Selecting Variant Components from the Schematic
As opposed to scrolling through and selecting components from the list in the *Variant Management* dialog, it can be more convenient to make specific selections directly on the schematic. To do so, right-click over a placed component (not selected) and select **Part Actions » Variants** from the context menu or select the component(s) on the sheet, then right-click and select **Part Actions » Variants** . When in a **Compiled View** tab, you can also click the ![](../../reference-pics/SCH_Cmd-EditComponentVariationButton.webp?VersionId=skbFgl.OBiEV5JoAZR1YwxtA496h1XQ0) button in the **Active Bar** and then choose a component in the design space.
![Here, two components (LEDs) have been selected on the compiled tab of the schematic for the BGA variant – the right-click Variant command will open just those components in the Variant Management dialog.](../../reference-pics/VaryComponentsFromSchematic_AD21.webp?VersionId=qoGEo8b9mPM2tuZ7l0AF3UcfhSTC6kyB)
Here, two components (LEDs) have been selected on the compiled tab of the schematic for the BGA variant – the right-click Variant command will open just those components in the *Variant Management* dialog.
Note that the right-click **Part Actions** sub-menu also includes commands to **Toggle Fitted/Not Fitted** , and to **Choose Alternate Part** .
The **Variants** command on the right-click menu (above) will open the *Variant Management* dialog, where only the selected components will be listed, or the *Variant Manager* , where the selected component will be highlighted. The required variations can then be performed as usual and **OK** clicked to apply those variations to the design.
![Here, the Variant Management dialog has been opened from two selected components on the schematic sheet and therefore includes just those two (LED) components.](../../reference-pics/Dlg_VariantManagement_VaryFromSchematic_AD18_x.webp?VersionId=hnzmTACTnfuaEXAc68KL2SIswOQVVNdX)
Here, the *Variant Management* dialog has been opened from two selected components on the schematic sheet and therefore includes just those two (LED) components.
This selection technique can be used when first setting up component variations, or when an existing component variation needs to be modified.
When accessed from the Editor tab or [No Variations] is selected (i.e. the base design), the Variant Management dialog will present all defined variants. When accessed from a Compiled View tab, the dialog will present only the currently active variant, as chosen under the Variants folder for the project, in the Projects panel.
#### Graphically Editing Component Variations
Component Variants can also be created and edited by working directly in the schematic at a symbol level. Note that the Schematic Editor must be in compiled variant view (as selected by the lower tab), and the required variant selected in the *Projects* panel.
A command is provided to quickly toggle the `Fitted` or `Not Fitted` state of a component for the variant design. Launch this command using the ![Toggle Fitted State button](../../reference-pics/AD-But_VariantDoNotFit.webp?VersionId=RF1Y8k9RthS0H6peE908l08k4QY3YWVs) button on the Variant **Active Bar** (available when a variant is selected in the *Projects* panel).
When no component is selected in the design space, this will change the cursor to a cross-hair, where clicking on a component will cause it to toggle between the Fitted and Not Fitted states.
When there are components selected in the design space, clicking the button will toggle the Fitted / Not Fitted state of the selected components.
To quickly toggle the fitted/not fitted state of the component under the cursor, you can also right-click over the required placed component and choose the **Part Actions » Toggle Fitted/Not Fitted** command from the context menu.
The component’s fitted state will be graphically indicated as defined in the Variant Options dialog .
![Toggle a specific component's fitted state directly on the schematic.](../../reference-pics/Sch-FittedToggle_AD19_x.webp?VersionId=kvqMKXnplpLfKD9XYLe3an4DWcFHrjh1) Toggle a specific component's fitted state directly on the schematic.
To choose an alternate part for a component in the chosen variant of the design, you can use the **Choose Alternate Part** command available from the **Part Actions** menu of the component's right-click menu or by clicking the ![](../../reference-pics/Choose_Component_Alternate_Part.webp?VersionId=LZ8N1cAJRJgVOgYnHNod8VC52XLO_uBJ) button on the **Active Bar** . After launching the command, the [Edit Component Variation dialog](/documentation/altium-designer/variant-management-dialog#Edit_Component_Variation_Dlg) will open. Use the dialog to browse and locate the required alternate part component.
You can check the chosen alternate component in the design space. The Schematic Editor will use the symbol graphics for the chosen alternate component. If the component is pin-compatible and graphically similar, you should see very little change. The tell-tale sign for the use of a different component is the different comment for the alternate part.
If an alternate component is not already used elsewhere in the design, the symbol graphics for the alternate component are stored in a dedicated file – `<ProjectName>.PrjPcbVariants` . This file is stored in the same location as the project file. Parameters changes for the alternate components saved in the project file itself. Using the `.PrjPcbVariants` file keeps the project independent from the source libraries that were used to create the design.
If a base component uses a graphical display mode other than the default `Normal` mode, and it also has an alternate component defined in a variant, then the alternate component will attempt to use the same graphical display mode. Conversely, if the alternate component does not include this graphical display mode, then the `Normal` mode is used. Part view modes are defined in the Schematic Library editor and are selected for a placed component in the **Graphical** section of the *Properties* panel ( ![](../../reference-pics/GraphicalDisplayMode_AD18_x.webp?s7770d1734685957950) ). Refer to the [Creating a Schematic Symbol](/documentation/altium-designer/components-libraries/creating-schematic-symbol#display_modes) page to learn more about display modes.
#### Graphical Parameter Editing
Changes can be made directly to a displayed component variant parameter by selecting the parameter text then clicking the text a second time to enable editing mode. Any changes made will be adopted by that component’s entry in the *Variant Management* dialog.
Note that a component’s parameter visibility is configured in the
Properties
panel. With a component parameter selected, use the
icon associated with the parameter Value to toggle its visibility.
![Select a parameter, then click a second time to enable direct editing.](../../reference-pics/VariantParameter_Edit1_AD18_x.webp?VersionId=sjdOn0XuGPw3kyt9JTD3elyjiCT5hAte) Select a parameter, then click a second time to enable direct editing.
A variant parameter may also be directly edited in the *Parameter Variation* dialog, which is opened by double-clicking on the parameter text. As usual, this function is only available when in the compiled schematic view, and any changes made will also register in the *Variant Management* dialog.
![When in the compiled view, double click on a variant parameter access editing in the Parameter Variation dialog.](../../reference-pics/VariantParameter_Edit2_AD19_1.webp?VersionId=p0OeRIpotPb2X0CVty.IRWc_TaGhv4zK) When in the compiled view, double click on a variant parameter access editing in the *Parameter Variation* dialog.
**Options and Controls of the Parameter Variation Dialog**
Name – this is a non-editable field that is populated by the logical, as opposed to physical, component parameter information (the name of the parameter).
 
 
V
i
s
i
b
l
e
 
–
 
w
h
e
n
 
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
 
i
s
 
e
n
a
b
l
e
d
,
 
t
h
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
 
i
s
 
d
i
s
p
l
a
y
e
d
 
(
n
o
n
-
e
d
i
t
a
b
l
e
;
 
s
e
t
 
i
n
 
t
h
e
 
b
a
s
e
 
d
e
s
i
g
n
)
.
 
 
L
o
c
k
 
–
 
w
h
e
n
 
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
 
i
s
 
e
n
a
b
l
e
d
,
 
t
h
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
 
c
a
n
n
o
t
 
b
e
 
r
e
a
s
s
i
g
n
e
d
 
(
n
o
n
-
e
d
i
t
a
b
l
e
;
 
s
e
t
 
i
n
 
t
h
e
 
b
a
s
e
 
d
e
s
i
g
n
)
.
Value – this is a non-editable field that is populated with the logical component parameter data (the value of the parameter).
 
 
V
i
s
i
b
l
e
 
–
 
w
h
e
n
 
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
 
i
s
 
e
n
a
b
l
e
d
,
 
t
h
e
 
v
a
l
u
e
 
i
s
 
d
i
s
p
l
a
y
e
d
 
(
n
o
n
-
e
d
i
t
a
b
l
e
;
 
s
e
t
 
i
n
 
t
h
e
 
b
a
s
e
 
d
e
s
i
g
n
)
.
 
 
L
o
c
k
 
–
 
w
h
e
n
 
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
 
i
s
 
e
n
a
b
l
e
d
,
 
t
h
e
 
v
a
l
u
e
 
c
a
n
n
o
t
 
b
e
 
r
e
a
s
s
i
g
n
e
d
 
(
n
o
n
-
e
d
i
t
a
b
l
e
;
 
s
e
t
 
i
n
 
t
h
e
 
b
a
s
e
 
d
e
s
i
g
n
)
.
Variation (will be saved in <ProjectName>)
 
 
V
a
r
i
e
d
 
V
a
l
u
e
 
–
 
u
n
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
 
t
o
 
d
i
s
a
b
l
e
 
t
h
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
 
v
a
r
i
a
t
i
o
n
.
 
W
h
e
n
 
c
h
e
c
k
e
d
,
 
t
h
e
 
v
a
r
i
e
d
 
v
a
l
u
e
 
i
s
 
a
c
t
i
v
e
 
a
n
d
 
c
a
n
 
b
e
 
e
d
i
t
e
d
 
i
n
 
t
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
 
t
e
x
t
b
o
x
.
​
#### Graphical Designator Editing
To change a component's physical designator, directly within the compiled document view of a source schematic, simply click once on the designator to focus it, then click again to begin editing. Note that in-place designator editing is only possible when the **Enable In-Place Editing** option is enabled in the **Schematic – General** page of the [Preferences](/documentation/altium-designer/preferences/schematic#general_sch) dialog.
![Select the designator, then click a second time to enable direct editing.](../../reference-pics/AD_Dlg-VariantDesignator_Edit.webp?VersionId=8V4fDWSQAnUm2uLYxOQIae3amzkOpy5q) Select the designator, then click a second time to enable direct editing.
In-place editing of designators is essentially a graphical shortcut to defining a **Locked Physical Designator** , which can also be defined in the *Physical Component Properties* dialog by double-clicking on the component.
![Both the associated component and designator dialogs provide access to designator editing and annotation options.](../../reference-pics/Dlg_PhysicalComponentProperties_AD18_x.webp?VersionId=kMg275ne155XmzAuj1xcBg1XgaEu4U3f) Both the associated component and designator dialogs provide access to designator editing and annotation options.
**Options and Controls of the Physical Component Properties Dialog**
### Annotation
Logical Designator – this uneditable field displays the logical designator for the component.
**Visible** – this checkbox indicates the current display state of the component's Designator – whether it is visible in the workspace or not. The checkbox is not editable. You can change the visibility of designators from either the base design itself using the **Editor** tab or directly within a compiled document view using the [SCH List panel](/documentation/altium-designer/editing-multiple-design-objects#list_panels) .
Annotate – enable this option to access the following controls to define the desired annotation. These controls are available only when Annotate is checked:
 
 
L
o
c
k
 
P
h
y
s
i
c
a
l
 
D
e
s
i
g
n
a
t
o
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
 
e
n
t
e
r
 
a
 
c
u
s
t
o
m
 
p
h
y
s
i
c
a
l
 
d
e
s
i
g
n
a
t
o
r
 
i
n
 
t
h
e
 
t
e
x
t
 
b
o
x
.
 
T
h
e
 
t
e
x
t
 
b
o
x
 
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
 
w
h
e
n
 
L
o
c
k
 
P
h
y
s
i
c
a
l
 
D
e
s
i
g
n
a
t
o
r
 
i
s
 
s
e
l
e
c
t
e
d
.
 
 
A
p
p
l
y
 
N
a
m
i
n
g
 
S
c
h
e
m
e
 
–
 
s
e
l
e
c
t
 
t
o
 
g
e
n
e
r
a
t
e
 
a
 
d
e
s
i
g
n
a
t
o
r
 
u
s
i
n
g
 
a
 
c
u
r
r
e
n
t
 
n
a
m
i
n
g
 
s
c
h
e
m
e
 
(
u
s
e
 
t
h
e
 
A
n
n
o
t
a
t
e
 
O
p
t
i
o
n
s
 
b
u
t
t
o
n
 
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
 
s
c
h
e
m
e
)
.
 
 
A
n
n
o
t
a
t
e
 
O
p
t
i
o
n
s
 
–
 
u
s
e
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
B
o
a
r
d
 
L
e
v
e
l
 
A
n
n
o
t
a
t
i
o
n
 
O
p
t
i
o
n
s
 
d
i
a
l
o
g
 
i
n
 
w
h
i
c
h
 
y
o
u
 
c
a
n
 
e
i
t
h
e
r
 
c
h
o
o
s
e
 
a
 
p
r
e
d
e
f
i
n
e
d
 
n
a
m
i
n
g
 
s
c
h
e
m
e
 
o
r
 
s
p
e
c
i
f
y
 
y
o
u
r
 
o
w
n
 
c
u
s
t
o
m
 
s
c
h
e
m
e
.
 
 
C
o
m
p
o
n
e
n
t
 
–
 
t
h
i
s
 
u
n
e
d
i
t
a
b
l
e
 
f
i
e
l
d
 
i
s
 
p
o
p
u
l
a
t
e
d
 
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
 
l
o
g
i
c
a
l
 
d
e
s
i
g
n
a
t
o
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
 
c
o
m
p
o
n
e
n
t
.
 
T
h
e
 
f
i
e
l
d
 
a
n
d
 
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
 
s
h
o
w
n
 
w
i
l
l
 
d
e
p
e
n
d
 
o
n
 
t
h
e
 
c
h
o
s
e
n
 
n
a
m
i
n
g
 
s
c
h
e
m
e
.
 
 
R
o
o
m
 
N
a
m
e
 
–
 
t
h
i
s
 
u
n
e
d
i
t
a
b
l
e
 
f
i
e
l
d
 
i
s
 
p
o
p
u
l
a
t
e
d
 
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
 
l
o
g
i
c
a
l
 
d
e
s
i
g
n
a
t
o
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
 
c
o
m
p
o
n
e
n
t
.
 
T
h
e
 
f
i
e
l
d
 
a
n
d
 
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
 
s
h
o
w
n
 
w
i
l
l
 
d
e
p
e
n
d
 
o
n
 
t
h
e
 
c
h
o
s
e
n
 
n
a
m
i
n
g
 
s
c
h
e
m
e
.
 
 
P
h
y
s
i
c
a
l
 
D
e
s
i
g
n
a
t
o
r
 
–
 
t
h
i
s
 
u
n
e
d
i
t
a
b
l
e
 
f
i
e
l
d
 
p
r
e
s
e
n
t
s
 
t
h
e
 
c
a
l
c
u
l
a
t
e
d
 
p
h
y
s
i
c
a
l
 
d
e
s
i
g
n
a
t
o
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
 
l
o
g
i
c
a
l
 
d
e
s
i
g
n
a
t
o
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
 
a
n
d
 
t
h
e
 
s
p
e
c
i
f
i
e
d
 
n
a
m
i
n
g
 
s
c
h
e
m
e
 
t
h
a
t
 
w
i
l
l
 
b
e
 
a
s
s
i
g
n
e
d
 
w
h
e
n
 
y
o
u
 
c
l
i
c
k
 
O
K
 
.
Enable the **Annotate** option to specify either:
A custom designator, using the Lock Physical Designator option and entering the new designator. This is the option that is set when graphically editing a designator, as outlined above.
A designator generated using a specified Naming Scheme. In this case, enable the **Apply Naming Scheme** option and use the **Annotate Options** button to access the [Board Level Annotation Options](/documentation/altium-designer/schematic/board-level-annotation#Board_Level_Annotation_Options_Dlg) dialog. From here, you can either choose a predefined naming scheme or specify your own, custom scheme. The Physical designator will be generated based on the logical designator information and the specified naming scheme.
► Refer to [Annotating the Components](/documentation/altium-designer/schematic/annotating-design-components) for detailed information on Annotation and Naming Schemes.
The options defined in the
Board Level Annotation Options
dialog when defining a naming scheme are global to the project and override the naming scheme defined on the
Multi-Channel
tab of the
Project Options dialog
(
Project » Project Options
).
## Working with Variants in the PCB Editor
In Altium Designer's PCB editor all of the component footprints, for all variants, are always shown. This is necessary because all footprints, for all assembly variations, must be fabricated as part of the bare board. It is the loading of components during the assembly process that then determines which variant is being built.
Because all footprints are always visible on the PCB, it can be difficult to know which components belong to which variant. However, the only visible clue to tell if a particular component is fitted or not fitted in that variant is if the component includes a 3D Body model. The body will appear/disappear to indicate whether the component is fitted or not fitted. This visual behavior is more easily seen when the PCB is in 3D Layout Mode as demonstrated in the animated image below.
### Alternate Part PCB design
There is only one type of variation that affects component placement in the PCB design process – when an Alternate Part is specified, and that Alternate Part uses a different footprint from the base design. In this situation, two footprints must be placed on the board.
There are different ways that these two footprints might be positioned, such as:
The footprints are placed next to one another.
The smaller footprint is placed inside the larger footprint, as shown in the animation below, where an SRAM component is available in either a TSOP package or a BGA package.
The footprints are exactly stacked (placed one on top of the other). For example, when the footprints are identical but have different 3D models, and therefore must have different footprint names. This is also shown in the image below, where two LED footprints are stacked for both DS1 and DS2.
![A simple animation showing how Alternate Parts that use different footprints can be positioned on the board.](../../reference-pics/PcbVariants_AD19_x.gif?VersionId=7Hux.L6Ego1w3ZUjCYfpwF4pzmzMb7p6) A simple animation showing how Alternate Parts that use different footprints can be positioned on the board.
![The two instances of LED DS1 use exactly the same footprint pattern (but have different 3D models in each variant) and can therefore be stacked.](../../reference-pics/StackedLEDs_AD18_x.webp?VersionId=oqANrX64ucXknBtj966lwZpguQ6ixuEP)
The two instances of LED DS1 use exactly the same footprint pattern (but have different 3D models in each variant) and can therefore be stacked.
Altium Designer includes design rule checking support for stacked alternate components, so no additional design rules are required. The alternate parts share the same component UID, however, the software is aware that they are alternate parts and can prevent the rules engine from flagging stacked or overlapping alternate-part footprints.
If the **Do not overwrite PCB footprint** option is enabled in the variant settings, the PCB footprint of the base component will be used for the alternate component.
## Working with Variants in ActiveBOM
*Main article:* [BOM Management with ActiveBOM](/documentation/altium-designer/activebom)
Although a BOM can be generated directly from the schematic or from an OutputJob file, the recommended approach is to use ActiveBOM. Beyond the components fitted to the board, ActiveBOM allows additional components and BOM-specific data to be added directly in ActiveBOM, for example; yet-to-be-detailed parts, fasteners, the blank board, or the mounting glue. Custom columns can also be added, including a specific Line number column, which supports both auto and manual numbering, with full copy/paste support.
For design components that include manufacturer information, ActiveBOM can use the Altium Cloud Services to access detailed and up-to-date supply chain information. This support extends beyond components placed from a managed content server, also supporting Supplier-linked parts, as well as parts that already have suitable manufacturer details in their parameters.
ActiveBOM supports variants in the following ways:
Display the BOM for a specific variant in Base view mode or Flat view mode
Option to include the Not Fitted items in the BOM Items list
Display a consolidated list of all parts used in all variants, in Consolidated view mode
Define manual solutions for both base components and varied components
![ActiveBOM includes a consolidated view mode, allowing a single BOM to detail the parts in all variants.](../../reference-pics/VariantConsolidated_AD21.webp?VersionId=nEE4_RouZHNvzBnF0XpXJtQ9._YPfuOF) ActiveBOM includes a consolidated view mode, allowing a single BOM to detail the parts in all variants.
► Learn more about [working with variants in ActiveBOM](/documentation/altium-designer/activebom/creating-document#working-with-variants)
## Variant Output Generation
Assembly variants affect all output documentation that includes detail about the purchase or loading of components. This includes:
Bill Of Materials (using ActiveBOM or directly via the Report Manager)
Schematic Prints
PCB 3D Prints
PCB 3D Videos
Assembly Drawings
Pick and Place files
Test Point Report
Fabrication variants also affect the following outputs:
Gerber overlay layers
ODB++ overlay layers
### Selecting the Variant for Output
If you are running a command from the schematic editor or PCB editor, such as a schematic printout or Gerber files generated directly from the PCB editor, the output will be generated based on the variant currently selected in the *Projects* panel.
![Output generated directly from the schematic or PCB editor menus is based on the variant selected in the Projects panel.](../../reference-pics/VariantOutput_PcbEditorMenus_AD21.webp?VersionId=hle1vaxuB5GnyqOeJ6rgQAIi5wl07ppJ) Output generated directly from the schematic or PCB editor menus is based on the variant selected in the *Projects* panel.
If the output is generated via another interface, for example, the [Report Manager](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager#creating_a_bom) or an [OutputJob](/documentation/altium-designer/preparing-for-manufacture/output-jobs) , it will include a Variant selector.
[![Right-click in the Report Manager to switch from one variant to another.](../../reference-pics/VariantOutput_ReportManager_AD18_x.webp?VersionId=ZbiNiNdV0rfR.nNsf7Gd2FXUpraLB0jy)](../../reference-pics/VariantOutput_ReportManager_AD18_x.webp?VersionId=ZbiNiNdV0rfR.nNsf7Gd2FXUpraLB0jy) Right-click in the Report Manager to switch from one variant to another.
### Working with Variants in the OutputJob Editor
*Main page:* [Preparing Manufacturing Data with Output Jobs](/documentation/altium-designer/preparing-for-manufacture/output-jobs)
There are two approaches to configuring an OutputJob file to support variants:
Choose a single variant for the whole OutputJob file – use this when you prefer to use a separate OutputJob for each variant, or
Choose a different variant for each output – use this when you have a single OutputJob configured to generate outputs for multiple variants.
The option is selected in the **Variant Choice** region of the OutputJob editor. When the second option is enabled the required variant must be selected for each output that supports Variant-type output, as shown in the image below.
[![An OutputJob where the Choose a different variant option is selected and outputs for both variants have been set up for each Job in the OutputJob file.](../../reference-pics/Outjob_Variants_AD18_x.webp?VersionId=6Qw2BykGrfoPUuUMMj._Q.OIUoTKzZfO)](../../reference-pics/Outjob_Variants_AD18_x.webp?VersionId=6Qw2BykGrfoPUuUMMj._Q.OIUoTKzZfO)
An OutputJob where the **Choose a different variant** option is selected and outputs for both variants have been set up for each Job in the OutputJob file.
If the first 'blanket' approach is used, then every output file that is variant-specific will automatically be configured for that variant. The advantage of this option is that the variant does not need to be specifically selected, whereas the disadvantage is that an OutputJob file is required for each variant in the design.
If Fabrication Variants need to be generated from the design, enable the **Allow variation of fabrication outputs** option in the [Edit Project Variant dialog](/documentation/altium-designer/variant-management-dialog#Edit_Project_Variant_Dlg) . If an output job has a variant nominated for a fabrication output, and that variant does *not* have the option enabled, the job's variant name will be displayed in red.
Note that the red variant name is simply a warning flag, and the variant-specific output files will still be generated. If a fabrication variant is not required, ensure that the **Variant** dropdown menu for that output job is set to `[No Variations]` – in this mode, the output will be generated from the base design.
If Paste Mask outputs need to be generated for a design that includes variants with 'Not Fitted' components, enable the **Allow variation for paste mask** option in the *Edit Project Variant* dialog. These components will no longer have Paste Mask openings included on their pads.
► See [Preparing Manufacturing Data with Output Jobs](/documentation/altium-designer/preparing-for-manufacture/output-jobs) for more information on Variants in Output Jobs
## Viewing Variants in the Web Viewer
Design variants are also supported when viewing the project in a Workspace's *Web Viewer* .
To learn more, refer to the **Variant Support** section of the *Web Viewer* page ( [Altium 365 Workspace](/documentation/altium-365/viewers/web-viewer#variant-support) , [Enterprise Server Workspace](/documentation/enterprise-server/web-viewer#variant-support) ).
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.