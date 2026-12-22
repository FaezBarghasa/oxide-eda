# Preparing Printed Data

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/output-jobs/printed-data_

Print-based output for your PCB project in Altium Designer is available by creating an output job configuration file ( `*.OutJob` ). When you create a job output, there is a range of manufacturing documentation available for output including common two-dimensional PCB printouts, such as composite drawings and schematic drawings.
While OutputJob files facilitate streamlined preparation of outputs for your designs and their subsequent generation using the high-integrity project release process, print-based outputs for the active document can also be generated directly from the appropriate editor using the
File » Print
command from the main menus. Configuration options defined here are distinct and separate from those defined for the same output type in an Output Job file. In the case of the former, the settings are stored in the project file; for the latter, they are stored in the Output Job file. Setup options accessed from the
File
menu with respect to page and printer are also separate from those defined when accessed from within an Output Job file. Again, the former will be stored with the project file, the latter with the Output Job file.
## Preparing Schematic Print-based Output
Schematic print-based outputs can be added to the active Output Job file by selecting an option from the **Schematic Prints** menu of the `[Add New Documentation Output]` control in the **Documentation Outputs** region of the file or from the **Edit » Add Documentation Outputs » Schematic Prints** sub-menu of the main menus.
[![](../../../../reference-pics/OutJob_SchematicPrints_AD22_11.webp?VersionId=3F8OXjzYM5M5LX1nlWDnXhaupTFW8OI7)](../../../../reference-pics/OutJob_SchematicPrints_AD22_11.webp?VersionId=3F8OXjzYM5M5LX1nlWDnXhaupTFW8OI7)
The schematic prints are configured in the *Print* dialog.
**Options and Controls of the Print Dialog for Schematic Prints**
### General Tab
[![](../../../../reference-pics/Dlg_Print_SCH_General_AD22_5.webp?VersionId=B_6XVODO.wrdHX8F7TayYMvlX9BV5zAr)](../../../../reference-pics/Dlg_Print_SCH_General_AD22_5.webp?VersionId=B_6XVODO.wrdHX8F7TayYMvlX9BV5zAr)
The **General** tab has options to configure your printer and page settings.
#### Print & Presets Settings
Printer – this field reflects the current printer to which the printed output will be sent. Use the drop-down to choose another printer from all those currently installed for your computer. Click the button to access the following options: This option is not available when the dialog is accessed from an Outjob file. In this case, the printer options are defined by the output container(s) enabled for the selected output.
 
 
P
r
i
n
t
e
r
 
S
e
t
t
i
n
g
s
 
–
 
u
s
e
 
t
o
 
o
p
e
n
 
t
h
e
 
M
i
c
r
o
s
o
f
t
 
P
r
i
n
t
 
t
o
 
P
D
F
 
D
o
c
u
m
e
n
t
 
P
r
o
p
e
r
t
i
e
s
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
c
o
n
f
i
g
u
r
e
 
p
r
i
n
t
e
r
 
f
i
l
e
s
 
b
a
s
e
d
 
o
n
 
y
o
u
r
 
p
r
i
n
t
e
r
 
o
r
 
O
p
e
r
a
t
i
n
g
 
S
y
s
t
e
m
.
 
 
S
e
t
 
a
s
 
D
e
f
a
u
l
t
 
–
 
u
s
e
 
t
o
 
s
e
t
 
t
h
e
 
s
e
l
e
c
t
e
d
 
p
r
i
n
t
e
r
 
a
s
 
d
e
f
a
u
l
t
.
 
 
A
d
d
 
P
r
i
n
t
e
r
 
–
 
u
s
e
 
t
o
 
a
d
d
 
a
 
n
e
w
 
p
r
i
n
t
e
r
 
f
r
o
m
 
y
o
u
r
 
W
i
n
d
o
w
s
 
s
y
s
t
e
m
.
 
 
P
r
i
n
t
 
t
o
 
f
i
l
e
 
–
 
u
s
e
 
t
o
 
c
r
e
a
t
e
 
a
n
 
O
u
t
 
f
o
l
d
e
r
 
w
i
t
h
i
n
 
y
o
u
r
 
p
r
o
j
e
c
t
 
f
i
l
e
.
 
Y
o
u
 
m
a
y
 
p
r
o
d
u
c
e
 
(
 
*
.
i
n
i
 
)
 
f
i
l
e
s
 
r
e
g
a
r
d
i
n
g
 
a
l
l
 
p
a
g
e
s
 
a
n
d
 
e
x
p
o
r
t
 
a
l
l
 
p
a
g
e
s
 
t
o
 
(
 
*
.
e
m
f
 
)
 
f
o
r
m
a
t
.
Copies – use this field to specify the number of copies of the page (or page set) to be printed.
Print Range – use the controls in this region to specify which pages are to be printed when the prospective print job includes multiple pages. Choose one of the following options:
 
 
A
l
l
 
P
a
g
e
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
 
p
r
i
n
t
 
a
l
l
 
p
a
g
e
s
 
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
 
t
h
e
 
p
r
i
n
t
-
b
a
s
e
d
 
o
u
t
p
u
t
 
b
e
i
n
g
 
g
e
n
e
r
a
t
e
d
.
 
 
C
u
r
r
e
n
t
 
P
a
g
e
 
–
 
w
h
e
n
 
t
h
e
 
d
i
a
l
o
g
 
i
s
 
a
c
c
e
s
s
e
d
 
f
r
o
m
 
t
h
e
 
s
c
h
e
m
a
t
i
c
 
e
d
i
t
o
r
,
 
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
 
p
r
i
n
t
 
t
h
e
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
 
f
r
o
m
 
w
h
i
c
h
 
t
h
e
 
d
i
a
l
o
g
 
w
a
s
 
o
p
e
n
e
d
.
 
 
P
a
g
e
 
F
r
o
m
 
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
 
p
r
i
n
t
 
a
 
r
a
n
g
e
 
o
f
 
p
a
g
e
s
.
 
U
s
e
 
t
h
e
 
f
i
e
l
d
s
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
t
a
r
t
 
a
n
d
 
e
n
d
 
p
a
g
e
s
 
(
i
n
c
l
u
s
i
v
e
)
 
i
n
 
t
h
e
 
r
e
q
u
i
r
e
d
 
r
a
n
g
e
.
#### Page Settings
Color Set – use this option to choose which color set you want to use for the printed output. Available color sets are: Gray , Mono , and Color .
Page Size – select a paper size from the drop-down.
Orientation – use these options to choose between printing in Portrait or Landscape orientation.
#### Scale & Position Settings
Scale Mode – use the drop-down to select the mode of scaling desired. Choose from Actual Size or Fit On Page .
Scale – this field is available when Scale Mode is set to Actual Size . Use it to define how much the document is scaled. Entering a value greater than 1 will essentially enlarge the print (a zoomed-in effect), while entering a value less than 1 will shrink it (a zoomed-out effect).
Horizontal Offset – use to manually adjust the position of the printed content on the page in the horizontal plane. Enter a positive value to shift the printed content to the right on the page or a negative value to shift it left. If the field is set to zero, the minimum horizontal left-hand margin required by the printer is used. Enable the Center option to automatically position the printed content so that it is centered horizontally on the page.
Vertical Offset – use to manually adjust the position of the printed content on the page in the vertical plane. Enter a positive value to shift the printed content upward on the page or a negative value to shift it downward. If the field is set to zero, the minimum vertical bottom margin required by the printer is used. Enable the Center option to automatically position the printed content so that it is centered vertically on the page.
### Drawings Tab
[![](../../../../reference-pics/Dlg_Print_SCH_Drawing_AD22_5.webp?VersionId=nWLIMbjD.Q5v1LHNWCty1yOgn5ZPoYh1)](../../../../reference-pics/Dlg_Print_SCH_Drawing_AD22_5.webp?VersionId=nWLIMbjD.Q5v1LHNWCty1yOgn5ZPoYh1)
#### Drawings
Use these controls to configure the following objects' inclusion in the printed outputs:
No-ERC Markers with Symbols – disable/uncheck to exclude all No ERC markers from generated prints; enable/check to include No ERC markers. When this option is enabled, the sub-options are used to fine-tune the types of No ERC markers to be included in relation to their displayed symbol types: Thin Cross , Thick Cross , Small Cross , Checkbox , and Triangle .
Parameter Sets – check to include parameter sets in the printout.
Probes – check to include probes in the printout.
Blankets – check to include blankets in the printout.
Notes – disable this option to exclude all note objects from generated prints; enable to include note objects. When this option is enabled, use Include collapsed notes to control whether all notes are drawn (enabled/checked) or only those notes that are fully expanded (disabled/unchecked).
When the dialog is accessed from a Schematic Prints output in an Outjob file and the `[Project Physical Documents]` option is selected as the output's **Data Source** , the **Name Expansions** options are available to choose the item for which the physical names should be expaneded during printing.
![](../../../../reference-pics/Dlg_Print_SCH_Drawing_NameExpansions_AD22_5.webp?VersionId=Cg9VU2XW86AIKmQPZH1nDv17OUvrXIab)
Note that the
Net Labels
option also determines the expansion of Power Port objects.
### Preview Right-Click Menu
Right-click within the Preview area to access the following menu:
Copy – use this command to copy the current preview to the Windows Clipboard.
Zoom In – use this command to incrementally zoom in.
Zoom Out – use this command to incrementally zoom out.
Show Print Region – use this command to show the region that will print.
Show Grid – use this command to show grid lines in the preview area. Note the grid lines will not be displayed on your printout.
Export to Image – use this command to export the current preview as an image (PNG, JPEG, BMP, GIF, WMF, EMF).
### Additional Controls
**Set as Default** – when the dialog is accessed from the schematic editor, use to set the predetermined settings on the **Drawings** tab of the dialog as default.
PDF generation from a source schematic document provides a clear presentation of text and other drawing objects when placed over a graphic image. This feature is available when the `Schematic.ExportPDF.UseBitmapTransparency` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Preparing 2D Print-based PCB Output
PCB printouts differ from other printouts, in that they can be configured to include any number of printouts (pages), and each printout can include any combination of layers used in the design, including mechanical and system layers.
Print-based PCB outputs can be added to the active Output Job file from the menus of the following controls:
the [Add New Documentation Output] control in the Documentation Outputs region (or the Edit » Add Documentation Outputs sub-menus of the main menus) - Composite Drawing , PCB Prints .
the [Add New Assembly Output] control in the Assembly Outputs region (or the Edit » Add Assembly Outputs sub-menus of the main menus) - Assembly Drawings .
the [Add New Fabrication Output] control in the Fabrication Outputs region (or the Edit » Add Fabrication Outputs sub-menus of the main menus) - Composite Drill Guide , Drill Drawings , Final , Mask Set , Power-Plane Set .
Right-click on the desired output then choose **Configure** to access the *Print* dialog in which you can define what is printed, view printouts, and edit their setup definitions.
Note that the preview will not be generated automatically when accessing the Print dialog from an Outjob file. Press the F5 key or click the Refresh (F5) link above or within the Preview area to generate the preview.
Note that copper shapes and solder masks for not fitted components are displayed in PCB printouts even if their variant(s) is/are set as Not Fitted. This feature is available when the `PCB.PrintNotFittedComponents` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
[![](../../../../reference-pics/PrintDialog_AD22_5.webp?VersionId=CgrDjfN1Ak6ObmRp1Q1mV_lL8ZnhZv4k)](../../../../reference-pics/PrintDialog_AD22_5.webp?VersionId=CgrDjfN1Ak6ObmRp1Q1mV_lL8ZnhZv4k)
The options and controls of the *Print* dialog are located on three tabs:
The General tab has options to configure your printer and page settings.
The Pages tab includes display options, options to manage layer settings, and allows you to add/remove pages.
The Advanced tab provides designator setting options as well as font and color options.
The preview region on the right-hand side of the dialog reflects changes in the settings. Refreshing ( **F5** ) is needed when settings change.
### Configuring General Settings of the Printout
Basic settings of the printout are configured on the **General** tab of the *Print* dialog.
[![](../../../../reference-pics/Print_GeneralSettings2_AD22_5.webp?VersionId=8VvVHkj9EraTcshSz38ItVysRdwoJeA9)](../../../../reference-pics/Print_GeneralSettings2_AD22_5.webp?VersionId=8VvVHkj9EraTcshSz38ItVysRdwoJeA9)
The settings on this tab include:
Printer and presets settings (note that when accessing the Print dialog from an OutJob file, the Printer field is not configurable as the printer settings are defined in the OutJob file itself).
Page settings, including the color set you want to use for the printed output (grayscale, monochrome, or color), page size and orientation.
Scale and position settings.
Area of the PCB document to print (entire sheet or a specific area that can be defined by typing in the coordinates of the area's opposite points or interactively in the PCB document).
### Adding a New Page
A new printout page can be added to the current configuration by clicking the **Add Page** button on the **Pages** tab of the dialog.
[![Adding a new page to the printout.](../../../../reference-pics/PagesTabAddPage_AD22_5.webp?VersionId=MlK8tgUQJc.8KHqJuRtWn.eMOKV64op5)](../../../../reference-pics/PagesTabAddPage_AD22_5.webp?VersionId=MlK8tgUQJc.8KHqJuRtWn.eMOKV64op5)
Adding a new page to the printout.
The page will be added beneath existing printouts and will be given a default name of `New PrintOut` . Use **Move Page Up/Move Page Down** (accessed by clicking ![](../../../../reference-pics/Dots_AD22.webp?VersionId=dFheXIcp._wvcvbt8Y.ieCVBFP4v3eua) ) to move the selected page upward or downward in the list, which changes the page printing order.
### Configuring a Page
A newly added printout page can be configured (and an existing page's configuration can be edited) through the associated **Printout Properties** region when the page is selected in the page list of the dialog's **Pages** tab.
[![Configure the selected page through the Printout Properties region of the dialog.](../../../../reference-pics/Print_PrintoutProperties_AD22.webp?VersionId=UKku2kuO8xgKMXN4ntX1ja0H7QEfgVt_)](../../../../reference-pics/Print_PrintoutProperties_AD22.webp?VersionId=UKku2kuO8xgKMXN4ntX1ja0H7QEfgVt_)
Configure the selected page through the **Printout Properties** region of the dialog.
The following options and controls are available when configuring the selected page:
The Edit command (accessed by clicking ![](../../../../reference-pics/Dots_AD22.webp?VersionId=dFheXIcp._wvcvbt8Y.ieCVBFP4v3eua) ) allows you to change the name for the page as required to assign a more meaningful name that will readily identify the nature and purpose of the page.
The options below the page name can be enabled to control which components are included in associated printouts (such as whether or not you choose to show surface-mountable components), as well as additional controls (such as showing mirror layers).
The Pad Display Options region provides options that allow you to control the display of pads on the printout, i.e. whether or not pad numbers and associated nets are shown.
The Pad Font Size option allows you to determine the size of the font used for pad numbers and net text.
### Managing Page Layers
The 'heart' of page configuration is the layer management area of the *Print* dialog, which provides the necessary controls to define the layer set of the page, order the layers that are to make up the page and configure the settings of each layer. To access this area, select a page in the list on the dialog's **Pages** tab then click the **Edit Layer** button, or double-click the page directly in the list.
[![Configure layers of the selected page by accessing the appropriate area of the Print dialog.](../../../../reference-pics/Print_DisplayedLayers1_AD22.webp?VersionId=EVpOrVJzmvo4._KuVdrAhQFDjAeJlLYS)](../../../../reference-pics/Print_DisplayedLayers1_AD22.webp?VersionId=EVpOrVJzmvo4._KuVdrAhQFDjAeJlLYS)
Configure layers of the selected page by accessing the appropriate area of the *Print* dialog.
Enable the layers intended to be printed using the checkbox. Use the color swatch to control the coloring that is used for that layer.
### Configuring a Layer
A layer in the layer set of a printout page can be configured through the associated **Settings** region when the layer is selected in the layer list.
[![Configure the selected layer through the Settings region.](../../../../reference-pics/Print_Settings_AD22.webp?VersionId=culGiI_l6irzi3zHi46xs9E_1XhZ7vfH)](../../../../reference-pics/Print_Settings_AD22.webp?VersionId=culGiI_l6irzi3zHi46xs9E_1XhZ7vfH)
Configure the selected layer through the **Settings** region.
The following options and controls are available when configuring the selected layer:
First Drill Layer – use the drop-down to specify the starting layer for the required drill pair. The drop-down lists all available signal and internal plane layers defined in the board's layer stack.
Last Drill Layer – use the drop-down to specify the finishing layer for the required drill pair. The drop-down lists all available signal and internal plane layers defined in the board's layer stack.
Configure Drill Symbols – click to open the Drill Symbol dialog in which you can assign symbols/letters to each drill size.
Free Primitives – select to determine how the free primitives on a layer are displayed on the printout.
Component Primitives – select to determine how the component primitives on a layer are displayed on the printout.
Other – select to determine how other objects on a layer are displayed on the printout.
Consider, as an example, an assembly drawing that includes the following layers:
Component overlay
Top layer (for surface mount pads)
Multilayer (for through-hole pads)
The top layer would be configured to display the component primitives so the surface mount pads are visible and hide the free primitives so the routing is not visible. The multilayer would also be configured to display the component primitives so the through-hole component pads are visible and hide the free primitives so that the vias are not visible.
### Configuring Advanced Settings of the Printout
Advanced settings of the printout are configured on the **Advanced** tab of the *Print* dialog.
[![Advanced settings of the printout are configured on the Advanced tab of the Print dialog.](../../../../reference-pics/Print_AdvancedTab_AD22_5.webp?VersionId=J_MVlrAUhzg1VWigG8xIG2kUqwMsuQHJ)](../../../../reference-pics/Print_AdvancedTab_AD22_5.webp?VersionId=J_MVlrAUhzg1VWigG8xIG2kUqwMsuQHJ)
Advanced settings of the printout are configured on the **Advanced** tab of the *Print* dialog.
The settings on this tab include:
Designator Print Settings - select the type of designator information to be included on the printouts.
The Print Keepout Objects option gives you full control over whether keepout design objects are included on the printed document or not.
Font replacement – each of the three standard fonts used in the PCB Editor ( Default , Serif , and SansSerif ) can be replaced with a different Windows font when the printout is generated. Use the options in the Replace Stroke fonts by TT fonts region to enable font replacement and fonts.
Color settings – use controls in the Color Settings region to define global settings of coloring that will be used for the current printout. The options include using the net override color rather than the layer color (the Use Net override color option) and applying the colors configured for the PCB design in the PCB Editor (the Retrieve Layer Colors from PCB button). Controls for setting the current color configuration as the default one and resetting the current configuration to the default one are also provided.
**Options and Controls of the Print Dialog for 2D PCB Prints**
### General Tab
[![](../../../../reference-pics/Dlg_Print_PCB_General_AD22_5.webp?VersionId=hb7LFCVsf16DaR.spAlE5KGhCFS703x.)](../../../../reference-pics/Dlg_Print_PCB_General_AD22_5.webp?VersionId=hb7LFCVsf16DaR.spAlE5KGhCFS703x.)
The **General** tab has options to configure your printer and page settings.
#### Print & Presets Settings
Printer – this field reflects the current printer to which the printed output will be sent. Use the drop-down to choose another printer from all those currently installed for your computer. Click the button to access the following options: This option is not available when the dialog is accessed from an Outjob file. In this case, the printer options are defined by the output container(s) enabled for the selected output.
 
 
P
r
i
n
t
e
r
 
S
e
t
t
i
n
g
s
 
–
 
u
s
e
 
t
o
 
o
p
e
n
 
t
h
e
 
M
i
c
r
o
s
o
f
t
 
P
r
i
n
t
 
t
o
 
P
D
F
 
D
o
c
u
m
e
n
t
 
P
r
o
p
e
r
t
i
e
s
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
c
o
n
f
i
g
u
r
e
 
p
r
i
n
t
e
r
 
f
i
l
e
s
 
b
a
s
e
d
 
o
n
 
y
o
u
r
 
p
r
i
n
t
e
r
 
o
r
 
O
p
e
r
a
t
i
n
g
 
S
y
s
t
e
m
.
 
 
S
e
t
 
a
s
 
D
e
f
a
u
l
t
 
–
 
u
s
e
 
t
o
 
s
e
t
 
t
h
e
 
s
e
l
e
c
t
e
d
 
p
r
i
n
t
e
r
 
a
s
 
d
e
f
a
u
l
t
.
 
 
A
d
d
 
P
r
i
n
t
e
r
 
–
 
u
s
e
 
t
o
 
a
d
d
 
a
 
p
r
i
n
t
e
r
 
f
r
o
m
 
y
o
u
r
 
W
i
n
d
o
w
s
 
s
y
s
t
e
m
.
 
 
P
r
i
n
t
 
t
o
 
f
i
l
e
 
–
 
u
s
e
 
t
o
 
c
r
e
a
t
e
 
a
n
 
O
u
t
 
f
o
l
d
e
r
 
w
i
t
h
i
n
 
y
o
u
r
 
p
r
o
j
e
c
t
 
f
i
l
e
.
 
Y
o
u
 
m
a
y
 
p
r
o
d
u
c
e
 
(
 
*
.
i
n
i
 
)
 
f
i
l
e
s
 
r
e
g
a
r
d
i
n
g
 
a
l
l
 
p
a
g
e
s
 
a
n
d
 
e
x
p
o
r
t
 
a
l
l
 
p
a
g
e
s
 
t
o
 
(
 
*
.
e
m
f
 
)
 
f
o
r
m
a
t
.
Copies – use this field to specify the number of copies of the page (or page set) to be printed.
Print Range – use the controls in this region to specify which pages are to be printed when the prospective print job includes multiple pages. Choose one of the following options:
 
 
A
l
l
 
P
a
g
e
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
 
p
r
i
n
t
 
a
l
l
 
p
a
g
e
s
 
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
 
t
h
e
 
p
r
i
n
t
-
b
a
s
e
d
 
o
u
t
p
u
t
 
b
e
i
n
g
 
g
e
n
e
r
a
t
e
d
.
 
 
P
a
g
e
s
 
F
r
o
m
 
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
 
p
r
i
n
t
 
a
 
r
a
n
g
e
 
o
f
 
p
a
g
e
s
.
 
U
s
e
 
t
h
e
 
f
i
e
l
d
s
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
t
a
r
t
 
a
n
d
 
e
n
d
 
p
a
g
e
s
 
(
i
n
c
l
u
s
i
v
e
)
 
i
n
 
t
h
e
 
r
e
q
u
i
r
e
d
 
r
a
n
g
e
.
#### Page Settings
Color Set – use this option to choose which color set you want to use for the printed output. Available color sets are: Gray , Mono , and Color .
Page Size – select a paper size from the drop-down.
Orientation – use these options to choose between printing in Portrait or Landscape orientation.
#### Scale & Position Settings
Scale Mode – use the drop-down to select the mode of scaling desired. Choose from Actual Size or Fit On Page .
Scale – this field is available when Scale Mode is set to Actual Size . Use it to define how much the document is scaled. Entering a value greater than 1 will essentially enlarge the print (a zoomed-in effect), while entering a value less than 1 will shrink it (a zoomed-out effect).
Horizontal Offset – use to manually adjust the position of the printed content on the page in the horizontal plane. Enter a positive value to shift the printed content to the right on the page or a negative value to shift it left. If the field is set to zero, the minimum horizontal left-hand margin required by the printer is used. Enable the Center option to automatically position the printed content so that it is centered horizontally on the page.
Vertical Offset – use to manually adjust the position of the printed content on the page in the vertical plane. Enter a positive value to shift the printed content upward on the page or a negative value to shift it downward. If the field is set to zero, the minimum vertical bottom margin required by the printer is used. Enable the Center option to automatically position the printed content so that it is centered vertically on the page.
#### Area to Print
Type – use the controls in this region to determine the area of the board to be printed. Choose from:
 
 
E
n
t
i
r
e
 
S
h
e
e
t
 
–
 
p
r
i
n
t
 
t
h
e
 
w
h
o
l
e
 
b
o
a
r
d
.
 
 
S
p
e
c
i
f
i
c
 
A
r
e
a
 
–
 
o
n
l
y
 
p
r
i
n
t
 
t
h
e
 
d
e
f
i
n
e
d
 
a
r
e
a
.
 
W
i
t
h
 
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
 
f
o
l
l
o
w
i
n
g
 
c
o
n
t
r
o
l
s
 
b
e
c
o
m
e
 
a
v
a
i
l
a
b
l
e
:
 
 
 
 
S
t
a
r
t
 
P
o
i
n
t
 
(
X
/
Y
)
 
–
 
u
s
e
 
t
h
e
s
e
 
f
i
e
l
d
s
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
X
 
a
n
d
 
Y
 
c
o
o
r
d
i
n
a
t
e
s
 
f
o
r
 
t
h
e
 
b
o
t
t
o
m
-
l
e
f
t
 
c
o
r
n
e
r
 
o
f
 
t
h
e
 
r
e
q
u
i
r
e
d
 
p
r
i
n
t
 
a
r
e
a
.
 
 
 
 
E
n
d
 
P
o
i
n
t
 
(
X
/
Y
)
 
–
 
u
s
e
 
t
h
e
s
e
 
f
i
e
l
d
s
 
t
o
 
d
e
f
i
n
e
 
t
h
e
 
X
 
a
n
d
 
Y
 
c
o
o
r
d
i
n
a
t
e
s
 
f
o
r
 
t
h
e
 
t
o
p
-
r
i
g
h
t
 
c
o
r
n
e
r
 
o
f
 
t
h
e
 
r
e
q
u
i
r
e
d
 
p
r
i
n
t
 
a
r
e
a
.
 
 
 
 
S
e
l
e
c
t
 
A
r
e
a
 
o
n
 
P
C
B
 
–
 
u
s
e
 
t
h
i
s
 
b
u
t
t
o
n
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
d
e
f
i
n
e
 
t
h
e
 
a
r
e
a
 
t
o
 
b
e
 
p
r
i
n
t
e
d
 
i
n
 
t
h
e
 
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
 
d
e
s
i
g
n
 
s
p
a
c
e
.
### Pages Tab
[![](../../../../reference-pics/Dlg_Print_PCB_Pages_AD22_5.webp?VersionId=mH48DgpPYGGTgMLSXa_VcDpNxvAEeAmY)](../../../../reference-pics/Dlg_Print_PCB_Pages_AD22_5.webp?VersionId=mH48DgpPYGGTgMLSXa_VcDpNxvAEeAmY)
The **Pages** tab includes display options, options to manage layer settings, and allows you to add/remove pages.
Add Page – click the button to add a new page with default settings and no layer selected. Click the drop-down arrow associated to the button to access the available options as follows:
 
 
C
r
e
a
t
e
 
F
i
n
a
l
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
e
 
a
 
c
o
m
p
l
e
t
e
,
 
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
 
f
i
n
a
l
 
a
r
t
w
o
r
k
 
p
r
i
n
t
-
s
e
t
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
C
o
m
p
o
s
i
t
e
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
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
 
m
u
l
t
i
-
l
a
y
e
r
 
c
o
m
p
o
s
i
t
e
 
p
r
i
n
t
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
P
o
w
e
r
-
P
l
a
n
e
 
S
e
t
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
e
 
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
 
p
o
w
e
r
-
p
l
a
n
e
 
d
r
a
w
i
n
g
s
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
M
a
s
k
 
S
e
t
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
e
 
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
 
s
o
l
d
e
r
/
p
a
s
t
e
 
m
a
s
k
 
d
r
a
w
i
n
g
s
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
D
r
i
l
l
 
D
r
a
w
i
n
g
s
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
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
 
s
e
t
 
o
f
 
d
r
i
l
l
 
d
r
a
w
i
n
g
s
 
a
n
d
 
g
u
i
d
e
s
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
A
s
s
e
m
b
l
y
 
D
r
a
w
i
n
g
s
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
e
 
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
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
 
 
C
r
e
a
t
e
 
C
o
m
p
o
s
i
t
e
 
D
r
i
l
l
 
G
u
i
d
e
 
–
 
u
s
e
 
t
o
 
q
u
i
c
k
l
y
 
c
r
e
a
t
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
 
c
o
m
p
o
s
i
t
e
 
d
r
i
l
l
 
d
r
a
w
i
n
g
 
f
o
r
 
t
h
e
 
s
o
u
r
c
e
 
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
.
Page list – the list of pages to be printed. Each page is represented by its tile where from the following options can be accessed:
 
 
–
 
u
s
e
 
t
h
e
 
e
l
l
i
p
s
i
s
 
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
 
t
h
e
 
p
a
g
e
 
m
a
n
a
g
e
m
e
n
t
 
o
p
t
i
o
n
s
:
 
 
 
 
E
d
i
t
 
–
 
u
s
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
 
c
h
a
n
g
e
 
t
h
e
 
n
a
m
e
 
o
f
 
t
h
e
 
p
a
g
e
 
a
s
 
d
e
s
i
r
e
d
,
 
g
i
v
i
n
g
 
a
 
m
o
r
e
 
m
e
a
n
i
n
g
f
u
l
 
n
a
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
 
r
e
a
d
i
l
y
 
i
d
e
n
t
i
f
y
 
i
t
s
 
n
a
t
u
r
e
 
a
n
d
 
p
u
r
p
o
s
e
.
 
 
 
 
M
o
v
e
 
P
a
g
e
 
U
p
 
/
 
M
o
v
e
 
P
a
g
e
 
D
o
w
n
 
–
 
u
s
e
 
t
h
e
s
e
 
o
p
t
i
o
n
s
 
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
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
p
a
g
e
 
i
n
 
t
h
e
 
l
i
s
t
,
 
w
h
i
c
h
 
c
h
a
n
g
e
s
 
t
h
e
 
p
r
i
n
t
 
r
e
n
d
e
r
i
n
g
 
o
r
d
e
r
.
 
 
 
 
D
e
l
e
t
e
 
P
a
g
e
 
–
 
u
s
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
 
r
e
m
o
v
e
 
t
h
e
 
p
a
g
e
 
f
r
o
m
 
t
h
e
 
l
i
s
t
.
 
 
*
*
P
r
i
n
t
o
u
t
 
P
r
o
p
e
r
t
i
e
s
*
*
 
–
 
u
s
e
 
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
 
a
t
 
t
h
e
 
r
i
g
h
t
 
t
o
 
a
c
c
e
s
s
 
v
a
r
i
o
u
s
 
p
r
i
n
t
o
u
t
 
p
r
o
p
e
r
t
y
 
o
p
t
i
o
n
s
.
 
D
e
p
e
n
d
i
n
g
 
o
n
 
t
h
e
 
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
s
e
 
o
p
t
i
o
n
s
,
 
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
 
w
i
l
l
 
b
e
 
s
h
o
w
n
 
a
s
 
*
*
D
e
f
a
u
l
t
*
*
 
o
r
 
*
*
C
u
s
t
o
m
*
*
 
.
 
T
h
e
 
o
p
t
i
o
n
s
 
m
a
y
 
b
e
 
e
n
a
b
l
e
d
 
t
o
 
c
o
n
t
r
o
l
 
w
h
i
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
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
i
n
 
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
 
p
r
i
n
t
o
u
t
s
 
(
s
u
c
h
 
a
s
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
y
o
u
 
c
h
o
o
s
e
 
t
o
 
s
h
o
w
 
s
u
r
f
a
c
e
-
m
o
u
n
t
s
)
,
 
a
s
 
w
e
l
l
 
a
s
 
a
d
d
i
t
i
o
n
a
l
 
c
o
n
t
r
o
l
s
 
(
s
u
c
h
 
a
s
 
m
i
r
r
o
r
i
n
g
 
l
a
y
e
r
s
 
a
n
d
 
t
h
e
 
s
i
z
e
 
o
f
 
t
h
e
 
f
o
n
t
 
u
s
e
d
 
f
o
r
 
p
a
d
 
n
u
m
b
e
r
s
 
a
n
d
 
n
e
t
 
t
e
x
t
)
.
 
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
4
2
6
1
/
D
l
g
_
P
r
i
n
t
_
P
C
B
_
P
a
g
e
s
_
P
r
i
n
t
o
u
t
P
r
o
p
e
r
t
i
e
s
_
A
D
2
2
_
5
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
g
H
1
5
l
.
D
T
h
f
5
A
T
c
s
Y
3
o
h
H
p
A
c
e
U
V
t
s
.
1
d
e
)
 
 
*
*
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
s
*
*
 
–
 
u
s
e
 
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
 
a
t
 
t
h
e
 
r
i
g
h
t
 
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
 
o
p
t
i
o
n
s
 
t
o
 
m
a
n
a
g
e
 
t
h
e
 
l
i
s
t
 
o
f
 
l
a
y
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
 
d
i
s
p
l
a
y
 
s
e
t
t
i
n
g
s
 
f
o
r
 
t
h
e
 
c
u
r
r
e
n
t
 
p
a
g
e
.
 
T
h
e
 
n
u
m
b
e
r
s
 
i
n
 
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
 
r
e
p
r
e
s
e
n
t
 
h
o
w
 
m
a
n
y
 
l
a
y
e
r
s
 
f
r
o
m
 
t
h
e
 
o
v
e
r
a
l
l
 
n
u
m
b
e
r
 
o
f
 
P
C
B
 
l
a
y
e
r
s
 
a
r
e
 
s
e
l
e
c
t
e
d
 
f
o
r
 
t
h
e
 
p
a
g
e
.
 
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
4
2
6
1
/
D
l
g
_
P
r
i
n
t
_
P
C
B
_
P
a
g
e
s
_
D
i
s
p
l
a
y
e
d
L
a
y
e
r
s
_
A
D
2
2
_
5
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
A
E
O
p
1
R
8
d
E
H
1
3
n
k
t
e
m
9
0
9
U
F
K
Z
I
n
c
7
z
Y
T
6
)
 
 
 
 
–
 
u
s
e
 
t
h
i
s
 
c
o
n
t
r
o
l
 
t
o
 
s
w
i
t
c
h
 
b
e
t
w
e
e
n
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
s
 
m
o
d
e
 
t
o
 
s
e
l
e
c
t
 
l
a
y
e
r
s
 
t
o
 
b
e
 
p
r
i
n
t
e
d
 
a
n
d
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
 
O
r
d
e
r
 
m
o
d
e
 
t
o
 
d
e
f
i
n
e
 
o
r
d
e
r
 
o
f
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
s
.
 
 
 
 
 
 
I
n
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
s
 
m
o
d
e
,
 
u
s
e
 
t
h
e
 
/
 
i
c
o
n
 
f
o
r
 
a
 
l
a
y
e
r
 
o
r
 
a
 
l
a
y
e
r
 
g
r
o
u
p
 
t
o
 
e
n
a
b
l
e
/
d
i
s
a
b
l
e
 
i
t
 
f
o
r
 
t
h
e
 
c
u
r
r
e
n
t
 
p
a
g
e
.
 
 
 
 
 
 
I
n
 
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
 
O
r
d
e
r
 
m
o
d
e
,
 
u
s
e
 
t
h
e
 
b
u
t
t
o
n
s
 
t
o
 
m
o
v
e
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
 
u
p
 
a
n
d
 
d
o
w
n
 
i
n
 
t
h
e
 
l
i
s
t
.
 
 
 
 
–
 
c
l
i
c
k
 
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
 
s
e
a
r
c
h
 
f
i
e
l
d
.
 
S
t
a
r
t
 
t
y
p
i
n
g
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
s
h
o
w
 
o
n
l
y
 
t
h
e
 
l
a
y
e
r
s
 
c
o
n
t
a
i
n
i
n
g
 
t
h
e
 
s
e
a
r
c
h
 
s
t
r
i
n
g
 
i
n
 
t
h
e
i
r
 
n
a
m
e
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
 
c
o
l
o
r
 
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
a
t
 
l
a
y
e
r
'
s
 
c
o
l
o
r
.
 
 
 
 
C
l
i
c
k
 
t
h
e
 
n
a
m
e
 
o
f
 
a
n
 
e
n
a
b
l
e
d
 
t
o
 
s
h
o
w
 
t
h
e
 
s
e
t
t
i
n
g
s
 
p
o
p
-
u
p
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
c
o
n
f
i
g
u
r
e
 
a
d
d
i
t
i
o
n
a
l
 
s
e
t
t
i
n
g
s
 
f
o
r
 
t
h
e
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
.
 
W
h
e
n
 
t
h
e
 
n
a
m
e
 
o
f
 
a
 
c
o
m
p
o
n
e
n
t
 
l
a
y
e
r
 
p
a
i
r
 
w
i
t
h
 
b
o
t
h
 
l
a
y
e
r
s
 
s
e
l
e
c
t
e
d
 
i
s
 
c
l
i
c
k
e
d
 
i
n
 
`
D
i
s
p
l
a
y
e
d
 
L
a
y
e
r
s
`
 
m
o
d
e
,
 
u
s
e
 
t
h
e
 
t
a
b
s
 
a
t
 
t
h
e
 
b
o
t
t
o
m
 
o
f
 
t
h
e
 
p
o
p
-
u
p
 
t
o
 
s
w
i
t
c
h
 
b
e
t
w
e
e
n
 
s
e
t
t
i
n
g
s
 
f
o
r
 
t
h
e
 
*
*
T
o
p
*
*
 
a
n
d
 
*
*
B
o
t
t
o
m
*
*
 
l
a
y
e
r
s
 
o
f
 
t
h
e
 
p
a
i
r
.
 
[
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
4
2
6
1
/
D
l
g
_
P
r
i
n
t
_
P
C
B
_
P
a
g
e
s
_
D
i
s
p
l
a
y
e
d
L
a
y
e
r
s
_
S
e
t
t
i
n
g
s
_
A
D
2
2
_
5
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
X
T
X
x
M
h
g
Z
f
X
F
V
E
9
K
O
s
X
W
2
A
N
W
R
C
b
m
i
S
8
9
j
)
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
4
2
6
1
/
D
l
g
_
P
r
i
n
t
_
P
C
B
_
P
a
g
e
s
_
D
i
s
p
l
a
y
e
d
L
a
y
e
r
s
_
S
e
t
t
i
n
g
s
_
A
D
2
2
_
5
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
X
T
X
x
M
h
g
Z
f
X
F
V
E
9
K
O
s
X
W
2
A
N
W
R
C
b
m
i
S
8
9
j
)
 
 
 
 
 
 
F
i
r
s
t
 
D
r
i
l
l
 
L
a
y
e
r
 
/
 
L
a
s
t
 
D
r
i
l
l
 
L
a
y
e
r
 
–
 
u
s
e
 
t
h
e
s
e
 
f
i
e
l
d
s
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
t
a
r
t
i
n
g
 
a
n
d
 
f
i
n
i
s
h
i
n
g
 
l
a
y
e
r
 
f
o
r
 
t
h
e
 
r
e
q
u
i
r
e
d
 
d
r
i
l
l
 
p
a
i
r
.
 
T
h
e
 
d
r
o
p
-
d
o
w
n
 
l
i
s
t
s
 
a
l
l
 
a
v
a
i
l
a
b
l
e
 
s
i
g
n
a
l
 
a
n
d
 
i
n
t
e
r
n
a
l
 
p
l
a
n
e
 
l
a
y
e
r
s
 
d
e
f
i
n
e
d
 
i
n
 
t
h
e
 
b
o
a
r
d
'
s
 
l
a
y
e
r
 
s
t
a
c
k
.
 
 
 
 
 
 
C
o
n
f
i
g
u
r
e
 
D
r
i
l
l
 
S
y
m
b
o
l
s
 
–
 
c
l
i
c
k
 
t
h
i
s
 
c
o
n
t
r
o
l
 
t
o
 
o
p
e
n
 
t
h
e
 
D
r
i
l
l
 
S
y
m
b
o
l
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
a
s
s
i
g
n
 
s
y
m
b
o
l
s
/
l
e
t
t
e
r
s
 
t
o
 
e
a
c
h
 
d
r
i
l
l
 
s
i
z
e
.
 
 
 
 
 
 
F
r
e
e
 
P
r
i
m
i
t
i
v
e
s
 
–
 
t
h
i
s
 
d
r
o
p
-
d
o
w
n
 
p
r
o
v
i
d
e
s
 
c
o
n
t
r
o
l
s
 
t
o
 
d
e
t
e
r
m
i
n
e
 
h
o
w
 
t
h
e
 
f
r
e
e
 
p
r
i
m
i
t
i
v
e
s
 
o
n
 
a
 
l
a
y
e
r
 
a
r
e
 
d
i
s
p
l
a
y
e
d
 
o
n
 
t
h
e
 
p
r
i
n
t
o
u
t
.
 
F
o
r
 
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
 
f
r
e
e
 
p
r
i
m
i
t
i
v
e
 
o
b
j
e
c
t
s
,
 
u
s
e
 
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
 
d
r
o
p
-
d
o
w
n
 
f
i
e
l
d
 
t
o
 
c
h
o
o
s
e
 
w
h
e
t
h
e
r
 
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
 
o
b
j
e
c
t
 
f
u
l
l
y
 
(
 
F
u
l
l
 
)
,
 
i
n
 
o
u
t
l
i
n
e
 
m
o
d
e
 
o
n
l
y
 
(
 
D
r
a
f
t
 
)
,
 
o
r
 
h
i
d
e
 
t
h
e
 
o
b
j
e
c
t
 
(
 
H
i
d
e
 
)
.
 
C
h
o
o
s
e
 
S
e
l
e
c
t
 
P
r
i
m
i
t
i
v
e
 
t
o
 
s
e
t
 
i
n
d
i
v
i
d
u
a
l
 
s
e
t
t
i
n
g
s
 
f
o
r
 
e
a
c
h
 
r
e
l
e
v
a
n
t
 
o
b
j
e
c
t
 
t
y
p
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
 
P
r
i
m
i
t
i
v
e
s
 
–
 
t
h
i
s
 
d
r
o
p
-
d
o
w
n
 
p
r
o
v
i
d
e
s
 
c
o
n
t
r
o
l
s
 
t
o
 
d
e
t
e
r
m
i
n
e
 
h
o
w
 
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
 
p
r
i
m
i
t
i
v
e
s
 
o
n
 
a
 
l
a
y
e
r
 
a
r
e
 
d
i
s
p
l
a
y
e
d
 
o
n
 
t
h
e
 
p
r
i
n
t
o
u
t
.
 
F
o
r
 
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
 
c
o
m
p
o
n
e
n
t
 
p
r
i
m
i
t
i
v
e
 
o
b
j
e
c
t
s
,
 
u
s
e
 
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
 
d
r
o
p
-
d
o
w
n
 
f
i
e
l
d
 
t
o
 
c
h
o
o
s
e
 
w
h
e
t
h
e
r
 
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
 
o
b
j
e
c
t
 
f
u
l
l
y
 
(
 
F
u
l
l
 
)
,
 
i
n
 
o
u
t
l
i
n
e
 
m
o
d
e
 
o
n
l
y
 
(
 
D
r
a
f
t
 
)
,
 
o
r
 
h
i
d
e
 
t
h
e
 
o
b
j
e
c
t
 
(
 
H
i
d
e
 
)
.
 
C
h
o
o
s
e
 
S
e
l
e
c
t
 
P
r
i
m
i
t
i
v
e
 
t
o
 
s
e
t
 
i
n
d
i
v
i
d
u
a
l
 
s
e
t
t
i
n
g
s
 
f
o
r
 
e
a
c
h
 
r
e
l
e
v
a
n
t
 
o
b
j
e
c
t
 
t
y
p
e
.
 
 
 
 
 
 
O
t
h
e
r
 
–
 
t
h
i
s
 
r
e
g
i
o
n
 
p
r
o
v
i
d
e
s
 
c
o
n
t
r
o
l
s
 
t
o
 
d
e
t
e
r
m
i
n
e
 
h
o
w
 
o
t
h
e
r
 
o
b
j
e
c
t
s
 
o
n
 
a
 
l
a
y
e
r
 
a
r
e
 
d
i
s
p
l
a
y
e
d
 
o
n
 
t
h
e
 
p
r
i
n
t
o
u
t
.
 
F
o
r
 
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
b
j
e
c
t
s
,
 
u
s
e
 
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
 
d
r
o
p
-
d
o
w
n
 
f
i
e
l
d
 
t
o
 
c
h
o
o
s
e
 
w
h
e
t
h
e
r
 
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
 
o
b
j
e
c
t
 
f
u
l
l
y
 
(
 
F
u
l
l
 
)
,
 
i
n
 
o
u
t
l
i
n
e
 
m
o
d
e
 
o
n
l
y
 
(
 
D
r
a
f
t
 
)
,
 
o
r
 
h
i
d
e
 
t
h
e
 
o
b
j
e
c
t
 
(
 
H
i
d
e
 
)
.
 
C
h
o
o
s
e
 
S
e
l
e
c
t
 
P
r
i
m
i
t
i
v
e
 
t
o
 
s
e
t
 
i
n
d
i
v
i
d
u
a
l
 
s
e
t
t
i
n
g
s
 
f
o
r
 
e
a
c
h
 
r
e
l
e
v
a
n
t
 
o
b
j
e
c
t
 
t
y
p
e
.
### Advanced Tab
[![](../../../../reference-pics/Dlg_Print_PCB_Advanced_AD22_5.webp?VersionId=bjHQ6d1E6D387x.g8LD2ngQrOtM9VreI)](../../../../reference-pics/Dlg_Print_PCB_Advanced_AD22_5.webp?VersionId=bjHQ6d1E6D387x.g8LD2ngQrOtM9VreI)
The **Advanced** tab provides designator setting options as well as font and color options.
#### Designator Print Settings
Use the control in this region to specify the type of designator information to be included on the printouts. Choose from the drop-down to either **Print Physical Designators** or **Print Logical Designators** .
#### Options
**Print Keepout Objects** – enable this option to have keepout-designated design objects included on the printed document.
#### Replace Stroke fonts by TT fonts
Enable Fonts Replacement – check this box to enable the ability to replace fonts.
Default – check the box to use default settings. You may use the drop-down to change the font.
Serif – check this box to use the Serif font. You may use the drop-down to change the font.
Sans Serif – check this box to use the Sans Serif font. You may use the drop-down to change the font.
#### Colors Settings
Use Net override color – enable this option to have the net color used in prints rather than the layer color.
Retrieve Layer Colors from PCB – click this button if you want to print using the same colors configured for the PCB design in the PCB Editor .
Save as Default – click to overwrite default color set with your local color set.
### Preview Right-Click Menu
Right-click within the Preview area to access the following menu:
Copy – use this command to copy the current preview to the Windows Clipboard.
Zoom In – use this command to incrementally zoom in.
Zoom Out – use this command to incrementally zoom out.
Show Print Region – use this command to show the region that will print.
Show Grid – use this command to show grid lines in the preview area. Note the grid lines will not be displayed on your printout.
Export to Image – use this command to export the current preview as an image (PNG, JPEG, BMP, GIF, WMF, EMF).
### Additional Controls
**Set as Default** – use to set the predetermined settings on **Pages** and **Advanced** tabs of the dialog as default.
## Preparing 3D Print-based PCB Output
The *PCB 3D Print Settings* dialog enables you to select or create 3D printouts of your PCB for inclusion in the job output file. Remember, you can have multiple instances of any printout (use the **Add New Documentation Output** control from the OutJob in the **Output Containers** region to do this), which is particularly useful for 3D since you can print out views of the board from differing perspectives if you wish.
![The PCB 3D Print Settings dialog](../../../../reference-pics/PCB3DPrintSettingsdlg_KamuFMU_AD21.webp?VersionId=RUs1zXL7CZZKdHOzL.wmwrKInyeBvvTD)
The *PCB 3D Print Settings* dialog
The dialog is divided into four regions:
Render Resolution – includes options for the quality of the "picture" of the 3D model to be printed. The available resolutions are not printer-dependent.
View to Print – enables you to select from flat views of the board, that is, the camera perspective perpendicular to the board, either from above or from below, or a Custom view.
View Configuration – enables you to apply the current view configuration for surface colors, visibility, opacity, and board thickness.
Preview – shows you exactly what will be printed.
**Options and Controls of the PCB 3D Print Settings Dialog**
### Render Resolution
Use this region to specify the quality of the 3D model to be printed in terms of resolution. Supported resolutions are **75 DPI** , **150 DPI** , **300 DPI** , and **600 DPI** .
The available resolutions are not printer dependent.
### View to Print
Use this region to select the view of the board to be printed. Choose from the following options:
Entire Board From Above – choose to print the 3D view of the board looking directly down from above the board (camera perspective is perpendicular to the board).
Entire Board From Below – choose to print the 3D view of the board looking directly up from below the board (camera perspective is perpendicular to the board).
Custom – choose this option then click Take Current Camera Position to print the 3D view of the board as it is currently displayed in the PCB editor.
If you make a change to the orientation of the board in the 3D design space, you will need to access this dialog then click
Take Current Camera Position
again to update the print configuration.
The
Custom
view option allows you to print out views of the board from different perspectives.
### View Configuration
Click **Take Current View Configuration** to apply the current design space view configuration settings for surface colors, visibility, opacity, and board thickness.
View Configuration
settings are defined on the
View Configuration panel
.
If you make a change to the 3D view configuration, you will need to access this dialog then click
Take Current View Configuration
again to update the print configuration.
### Image Format for Folder Output
Use the drop-down menu to select the image format for the generated print. Choose from `.bmp` , `.jpg` , and `.png` .
### Preview
This region displays a preview of what will be printed. It will dynamically update as changes are made in the **View to Print** and/or **View Configuration** regions of the dialog.
### Creating Custom 3D Printouts
A custom view of your board can include it being rotated to an angle, zoomed, and having various settings for surface colors, visibility, opacity, and board thickness. You can use these options to generate views that provide high levels of detail to highlight areas of your design or even create effects.
To create a custom 3D view of your board as a printout, perform the following steps:
1. Go to the PCB Editor window and enter 3D mode (shortcut: 3 ).
2. Use the 3D view controls to achieve the desired perspective.
3. Return to the job output file and double-click anywhere on the PCB 3D Print row (or right-click on it and select Configure from the shortcut menu) to open the PCB 3D Print Settings dialog.
4. Click the Custom option then press the Take Current Camera Position button. The Preview pane will update with the new perspective.
5. Click OK to apply the custom setting to the current PCB 3D printout.
If you would like to apply custom surface colors, etc., perform the following steps:
1. Go to the PCB Editor window and open the View Configuration panel ( View » Panels » View Configuration from the main menus, or click the Panels button at the bottom right of the main editor and select View Configuration , or use the L shortcut.
2. Set the options required. Note that you do not have to save the options to apply it to a PCB 3D printout.
3. Return to the job output file, open the PCB 3D Print Settings dialog, enable the Custom option then press the Take Current View Configuration button. The Preview pane will update with the new view configuration settings. Once you apply the view configuration, it will apply to all of the View to Print options.
4. Click OK to apply the view configuration to the current PCB 3D printout.
5. Save the OutJob file to keep any new 3D printouts.
## Preparing Draftsman Print-based Output
Draftsman print-based outputs can be added to the active Output Job file by selecting an option from the **Draftsman** menu of the `[Add New Documentation Output]` control in the **Documentation Outputs** region of the file or from the **Edit » Add Documentation Outputs » Draftsman** sub-menu of the main menus.
[![](../../../../reference-pics/OutJob_AddDraftsmanOutput_AD22.webp?VersionId=vwlznuumtmmrddqABnqTToIYSKko5gA1)](../../../../reference-pics/OutJob_AddDraftsmanOutput_AD22.webp?VersionId=vwlznuumtmmrddqABnqTToIYSKko5gA1)
Right-click on the desired output then choose **Page Setup** to access the *PCBDrawing Properties* dialog in which you can configure the printout in terms of paper, scaling, and color settings.
When generating output directly from Draftsman using the **File » Print** menu command, the *Print* dialog is used to configure the output.
**Options and Controls of the Print Dialog for Draftsman Prints**
### General Tab
[![](../../../../reference-pics/Dlg_Print_Draftsman_General_AD22_5.webp?VersionId=hr2QBJ9uHgE9e.s..Gdkjgip3e_aDbIZ)](../../../../reference-pics/Dlg_Print_Draftsman_General_AD22_5.webp?VersionId=hr2QBJ9uHgE9e.s..Gdkjgip3e_aDbIZ)
The **General** tab has options to configure your printer and page settings.
Printer – this field reflects the current printer to which the printed output will be sent. Use the drop-down to choose another printer from all those currently installed for your computer. Click the button to access the following options:
 
 
P
r
i
n
t
e
r
 
S
e
t
t
i
n
g
s
 
–
 
u
s
e
 
t
o
 
o
p
e
n
 
t
h
e
 
M
i
c
r
o
s
o
f
t
 
P
r
i
n
t
 
t
o
 
P
D
F
 
D
o
c
u
m
e
n
t
 
P
r
o
p
e
r
t
i
e
s
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
m
a
y
 
c
o
n
f
i
g
u
r
e
 
p
r
i
n
t
e
r
 
f
i
l
e
s
 
b
a
s
e
d
 
o
n
 
y
o
u
r
 
p
r
i
n
t
e
r
 
o
r
 
O
p
e
r
a
t
i
n
g
 
S
y
s
t
e
m
.
 
 
S
e
t
 
a
s
 
D
e
f
a
u
l
t
 
–
 
u
s
e
 
t
o
 
s
e
t
 
t
h
e
 
s
e
l
e
c
t
e
d
 
p
r
i
n
t
e
r
 
a
s
 
d
e
f
a
u
l
t
.
 
 
A
d
d
 
P
r
i
n
t
e
r
 
–
 
u
s
e
 
t
o
 
a
d
d
 
a
 
p
r
i
n
t
e
r
 
f
r
o
m
 
y
o
u
r
 
W
i
n
d
o
w
s
 
s
y
s
t
e
m
.
 
 
P
r
i
n
t
 
t
o
 
f
i
l
e
 
–
 
u
s
e
 
t
o
 
c
r
e
a
t
e
 
a
n
 
O
u
t
 
f
o
l
d
e
r
 
w
i
t
h
i
n
 
y
o
u
r
 
p
r
o
j
e
c
t
 
f
i
l
e
.
 
Y
o
u
 
m
a
y
 
p
r
o
d
u
c
e
 
(
 
*
.
i
n
i
 
)
 
f
i
l
e
s
 
r
e
g
a
r
d
i
n
g
 
a
l
l
 
p
a
g
e
s
 
a
n
d
 
e
x
p
o
r
t
 
a
l
l
 
p
a
g
e
s
 
t
o
 
(
 
*
.
e
m
f
 
)
 
f
o
r
m
a
t
.
Copies – use this field to specify the number of copies of the page (or page set) to be printed.
Print Range – use the controls in this region to specify which pages are to be printed when the prospective print job includes multiple pages. Choose one of the following options:
 
 
A
l
l
 
P
a
g
e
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
 
p
r
i
n
t
 
a
l
l
 
p
a
g
e
s
 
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
 
t
h
e
 
p
r
i
n
t
-
b
a
s
e
d
 
o
u
t
p
u
t
 
b
e
i
n
g
 
g
e
n
e
r
a
t
e
d
.
 
 
P
a
g
e
s
 
F
r
o
m
 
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
 
p
r
i
n
t
 
a
 
r
a
n
g
e
 
o
f
 
p
a
g
e
s
.
 
U
s
e
 
t
h
e
 
f
i
e
l
d
s
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
t
a
r
t
 
a
n
d
 
e
n
d
 
p
a
g
e
s
 
(
i
n
c
l
u
s
i
v
e
)
 
i
n
 
t
h
e
 
r
e
q
u
i
r
e
d
 
r
a
n
g
e
.
#### Page Settings
Page Size – select a paper size from the drop-down.
Orientation – use these options to choose between printing in Portrait or Landscape orientation.
#### Scale & Position Settings
Scale Mode – use the drop-down to select the mode of scaling desired. Choose from Actual Size or Fit On Page .
Scale – this field is available when Scale Mode is set to Actual Size . Use it to define how much the document is scaled. Entering a value greater than 1 will essentially enlarge the print (a zoomed-in effect), while entering a value less than 1 will shrink it (a zoomed-out effect).
#### Preview Right-Click Menu
Right-click within the Preview area to access the following menu:
Copy – use this command to copy the current preview to the Windows Clipboard.
Zoom In – use this command to incrementally zoom in.
Zoom Out – use this command to incrementally zoom out.
Show Print Region – use this command to show the region that will print.
Show Grid – use this command to show grid lines in the preview area. Note the grid lines will not be displayed on your printout.
## Preparing Printed Material with the Smart PDF Wizard
The *Smart PDF Wizard* generates a single PDF for either a selected document(s) or the entire project, including schematics, PCB, and Bill Of Materials. PDF bookmarks are created for each net and component in the design. You can save the Smart PDF settings to an OutJob file so your PDF can be regenerated with a single click.
[![The Smart PDF Wizard](../../../../reference-pics/Dlg_SmartPDFWizard_combo.webp?VersionId=jP2k1wObWBSXik51Hbblygy9738ySs5q)](../../../../reference-pics/Dlg_SmartPDFWizard_combo.webp?VersionId=jP2k1wObWBSXik51Hbblygy9738ySs5q)
The *Smart PDF Wizard*
The *Smart PDF Wizard* is launched by selecting **File** **»** **Smart PDF** from the main menus.
After launching the command, the *Smart PDF Wizard* will appear. Follow the wizard's set of progressive (and intuitive) pages to collectively gather the information to effectively export your design to a single PDF document, as you require. The wizard supports:
Documenting either the active document, or any or all documents in the entire project - including schematics, PCB and Bill Of Materials.
Configuring printout settings when exporting a PCB document.
Adding additional information including net information (added as pin and/or net label and/or port bookmarks), component parameters, and global bookmarks for components and nets.
Controlling coloring for schematic and PCB content - either color, greyscale, or monochrome.
Managing specific items that can be included on, or excluded from, schematic sheets - No ERC Markers, Parameter Sets, Probes, Blankets, Notes.
Ability to define a print quality, in terms of dots per inch ( dpi ).
Choosing whether to export the logical or physical design. For the latter, you have control over which design variant is used, and whether expanded physical names are used for various net identifiers.
Saving the settings to an Output Job Configuration File ( *.OutJob ) - in this way you can publish the same job, with the same settings, over and over, without having to step through the wizard each time.
With the various pages of the wizard configured as required, click **Finish** to generate the PDF. If you opted to have the PDF opened after generation, it will be presented in the default Acrobat Reader installed on your PC. The generated PDF groups documents according to their type: Schematic, PCB or BOM:
For each Schematic, bookmarks are provided based on your settings which enable you to browse documents as well as individual components and nets residing on that document. If the source schematics are hierarchical, the hierarchy will be reflected in the PDF bookmarks with the top-level sheet appearing at one level and all sub-sheets appearing as sub-bookmarks. If you enabled the option to Use Physical Structure as part of the export process, the resulting PDF document will contain separate sheets for each channel in a multi-channel design.
For a PCB document, bookmarks are provided for each of the exported printouts.
For the Bill of Materials, bookmarks are provided so you can browse to each component.
If you have enabled Additional Bookmark settings to generate net information for Pins, Net Labels and Ports, you will see these when browsing a Schematic or a PCB (pins only).
Clicking on a bookmark will zoom to the area of the document where that object resides. The level of zoom applied is determined by the zoom control slider bar setting configured in the wizard. Where possible, the object will be centered within the main display window of the PDF Viewer. Highlighting will be applied when browsing by Components, Pins, Ports or Net Labels for ease of reference.
Only schematic, PCB, and BOM documents may be exported in PDF format using the Smart PDF Wizard.
If you did not enable the option to generate net information, only component information will be available in the generated PDF.
Export options defined within the wizard are stored with the design project.
The same Smart PDF generator is used when generating PDF output from an Output Job file, as when generating a PDF directly using the Smart PDF wizard.
The settings for the outputs can be re-configured from the generated OutJob document. For example, the BOM can be re-configured to use a different template and re-published with the Publish to PDF command.
**Options and Controls of the Smart PDF Wizard**
[![](../../../../reference-pics/Smart_PDF_Wizard11_AD18.webp?VersionId=QAh7m7qn4Y4cFFB6V.126EGWgY9D8tXU)](../../../../reference-pics/Smart_PDF_Wizard11_AD18.webp?VersionId=QAh7m7qn4Y4cFFB6V.126EGWgY9D8tXU)
Follow the pages of the *Smart PDF* *Wizard* to output the design in PDF format.
## Wizard Navigation
Click Cancel to close the Smart PDF Wizard .
Click Back to navigate to the previous screen.
Click Next to navigate to the next screen.
Click Finish anywhere in the wizard to create a PDF with your previously entered settings. All settings are remembered except for **Output File Name** .
## Choose Export Target
[![](../../../../reference-pics/SmartPDF_ExportTarget_AD20.webp?VersionId=1Oh.1eU6TffzR762brI4FXXRZfE4yXZc)](../../../../reference-pics/SmartPDF_ExportTarget_AD20.webp?VersionId=1Oh.1eU6TffzR762brI4FXXRZfE4yXZc)
The **Choose Export Target** page allows you to specify what is to be exported and where it will be saved. Choose to export either the **Current Project** or **Current Document** . Both selections list the name of the current project and current document.
If you choose to export the current project, you will be presented with further options for selecting documents on the next page of the wizard.
Use the **Output File Name** text box to specify the name of the PDF and where it will be saved. Click the browse button to open a dialog in which you can choose the desired path.
## Choose Project Files
[![](../../../../reference-pics/ChooseProjectFiles_SmartPDF_AD20_2.webp?VersionId=V.kQAdEGzABoCqlGw2fBUI4W2dFCSUSk)](../../../../reference-pics/ChooseProjectFiles_SmartPDF_AD20_2.webp?VersionId=V.kQAdEGzABoCqlGw2fBUI4W2dFCSUSk)
If you chose
Current Document
on the previous page (
Choose Export Target
), this page is not displayed.
If you chose **Current Project** on the previous page ( **Choose Export Target** ), the **Choose Project Files** page will appear and allows you to further define which documents are to be included in your PDF. Select the files required using standard multi-select features ( **Ctrl** **+click** , **Shift** **+click** ). You also can use the selection options available from the right-click menu: **Select All** to select all listed documents, **Select All PCB** to select all listed PCB documents, and **Select All Schematic** to select all schematic documents.
## Export Bill of Materials
[![](../../../../reference-pics/Smart_PDF_Wizard14_AD18.webp?VersionId=TGtF3gGpjAtPsfs8LU7Icye1s_wJf98N)](../../../../reference-pics/Smart_PDF_Wizard14_AD18.webp?VersionId=TGtF3gGpjAtPsfs8LU7Icye1s_wJf98N)
On the **Export Bill of Materials** page, enable the **Export a Bill of Materials** option to export a BOM with the PDF.
Use the **Variant** drop-down menu to select an assembly variant and template, if required.
Use the **Template** drop-down menu to select the desired template or click ![](../../../../reference-pics/Dots_AD18.webp) to open a standard dialog in which you can choose the desired template. Enable the **Relative Path to Template File** checkbox to show the relative path of the selected template.
## PCB Printout Settings
If no PCB documents were selected for export on the
Choose Export Target
page, this page is not displayed.
[![](../../../../reference-pics/Smart_PDF_Wizard15_AD18.webp?VersionId=CU.IHQdLBn0CTi9FO.zFBTp3P4Alw978)](../../../../reference-pics/Smart_PDF_Wizard15_AD18.webp?VersionId=CU.IHQdLBn0CTi9FO.zFBTp3P4Alw978)
If you chose to export PCB documents on the **Choose Project Files** page, the **PCB Printout Settings** page will appear in which you can configure the printout.
This page consists of three main regions (described in detail below):
Printouts & Layers Grid - configure the printout for each layer.
Designator Print Settings - configure the component designator data to print.
Area to Print - specify the area to print.
### Printouts & Layers Grid
Enable the desired **Include Components** and **Printout Options** checkboxes for the **Multilayer Composite Print** .
#### Right-click Menu
Use the right-click menu to further configure the printout for each layer. Right-click menu options include:
Create Final - use to create a complete final artwork set. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Composite - use to create a multi-layer composite print set. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Power-Plane Set - use to create a power-plane drawing set. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Mask Set - use to create paste/solder mask drawings. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Drill Drawings - use to create a set of drill drawings and guides. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Assembly Drawings - use to create assembly drawings. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
Create Composite Drill Guide - use to create a composite drill drawing. A dialog will appear asking for confirmation before proceeding. Selecting this option will remove all the current print settings.
**Insert Printout** - use to insert a new printout at the top of the list. The name of new printouts are numbered sequentially in the form `New Printout x` , where `x` equals `1, 2, 3,` etc. To rename new printouts, click in the **Name** field and enter the desired new name.
**Insert Printout Set** - use to insert a new `Printout Set for Class All Layers` .
**Insert Drill Printout Set** - use to insert a new `Drill Guide Printout Set` .
**Insert Layer** - use to insert a new layer. The *Layer Properties* dialog opens in which you can configure the new layer. ![The Layer Properties dialog](../../../../reference-pics/Dlg_LayerProperties.webp?s6444d1745916963170)
The *Layer Properties* dialog
**Insert Layer Class** - use to insert a new layer class. The *Layer Class Properties* dialog opens in which you can configure the new layer class. ![The Layer Class Properties dialog](../../../../reference-pics/Dlg_LayerClassProperties.webp?s6612d1745917040458)
The *Layer Class Properties* dialog
**Move Up** - move the selected layer one position up in the list.
**Move Down** - move the selected layer one position down in the list.
**Delete** - delete the selected layer.
**Properties** - use to open the *Layer Properties* dialog in which you can edit the layer properties of the selected layer.
**Preferences** - use to open the *PCB Print Preferences* dialog in which you can edit print preferences. ![The PCB Print Preferences dialog](../../../../reference-pics/Dlg_PCBPrintPreferences.webp?s7588d1745917127526)
The *PCB Print Preferences* dialog
### Designator Print Settings
Use the drop-down to select which component designator data to print. Choices include:
Print Physical Designators
Print Logical Designators
### Area to Print
**Entire Sheet** - select to print the entire sheet.
**Specific Area** - select to print specific areas. Use the available controls to configure the area then use **Define** to set the print area.
### Additional Controls
**Preferences** - click to open the *PCB Print Preferences* dialog in which you can configure print preferences.
## Additional PDF Settings
[![](../../../../reference-pics/AdditionalPDFSettings_AD20.webp?VersionId=PIpCTYlOrua3iiGFYjpnSty8IcEiyQ7l)](../../../../reference-pics/AdditionalPDFSettings_AD20.webp?VersionId=PIpCTYlOrua3iiGFYjpnSty8IcEiyQ7l)
The **Additional PDF Settings** page provides several additional export options:
Zoom - use the slider bar to control the zoom level used in the PDF when browsing components and nets.
Additional Information - allows you to control whether or not net information is generated in the PDF. If this option is enabled, you can select whether or not to generate additional bookmarks in the PDF for nets for Pins , Net Labels , and Ports .
Include Component Parameters - enable to include parameters for components. Refer to the Component Parameters in PDF Output section below for more information regarding the use of this option.
 
 
*
*
E
x
c
l
u
s
i
o
n
s
*
*
 
-
 
c
l
i
c
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
E
x
c
l
u
d
e
 
P
a
r
a
m
e
t
e
r
s
*
 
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
 
c
h
o
o
s
e
 
s
p
e
c
i
f
i
c
 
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
o
 
b
e
 
e
x
c
l
u
d
e
d
 
f
r
o
m
 
t
h
e
 
g
e
n
e
r
a
t
e
d
 
P
D
F
.
 
!
[
T
h
e
 
E
x
c
l
u
d
e
 
P
a
r
a
m
e
t
e
r
s
 
d
i
a
l
o
g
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
4
2
6
1
/
E
x
c
l
u
d
e
P
a
r
a
m
e
t
e
r
s
_
d
i
a
l
o
g
_
A
D
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
D
A
v
i
I
c
5
d
n
A
o
U
S
0
f
5
3
X
e
x
t
6
X
W
K
q
s
k
N
p
h
y
)
 
T
h
e
 
*
E
x
c
l
u
d
e
 
P
a
r
a
m
e
t
e
r
s
*
 
d
i
a
l
o
g
 
 
 
 
P
a
r
a
m
e
t
e
r
 
N
a
m
e
s
 
-
 
e
n
t
e
r
 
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
 
n
a
m
e
(
s
)
 
y
o
u
 
w
a
n
t
 
t
o
 
e
x
c
l
u
d
e
.
 
 
 
 
A
d
d
 
-
 
c
l
i
c
k
 
t
h
i
s
 
b
u
t
t
o
n
 
t
o
 
a
d
d
 
t
h
e
 
e
n
t
e
r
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
(
s
)
.
 
 
 
 
-
 
c
l
i
c
k
 
t
h
i
s
 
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
m
o
v
e
 
t
h
e
 
s
e
l
e
c
t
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
.
Global Bookmarks for Components and Nets - enable to use global bookmarks for components and nets. The resulting global bookmarks can be found beneath the list of schematic sheets included in the generated PDF. Global Bookmarks for nets will only be generated if the **Generate nets information** option is also enabled.
Schematics include - use the checkboxes to include (checked) or not include (unchecked) the following in the PDF:
 
 
*
*
N
o
 
E
R
C
 
M
a
r
k
e
r
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
N
o
 
E
R
C
 
d
i
r
e
c
t
i
v
e
 
m
a
r
k
e
r
s
 
g
e
t
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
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
 
a
r
e
 
a
v
a
i
l
a
b
l
e
:
 
 
 
 
`
T
h
i
n
 
C
r
o
s
s
`
 
 
 
 
`
T
h
i
c
k
 
C
r
o
s
s
`
 
 
 
 
`
S
m
a
l
l
 
C
r
o
s
s
`
 
 
 
 
`
C
h
e
c
k
b
o
x
`
 
 
 
 
`
T
r
i
a
n
g
l
e
`
 
 
*
*
P
a
r
a
m
e
t
e
r
 
S
e
t
*
*
 
*
*
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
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
e
t
 
o
b
j
e
c
t
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
.
 
 
*
*
P
r
o
b
e
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
p
r
o
b
e
 
o
b
j
e
c
t
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
.
 
 
*
*
B
l
a
n
k
e
t
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
b
l
a
n
k
e
t
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
.
 
 
*
*
N
o
t
e
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
n
o
t
e
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
.
 
 
 
 
*
*
C
o
l
l
a
p
s
e
d
 
n
o
t
e
s
*
*
 
-
 
c
o
n
t
r
o
l
s
 
w
h
e
t
h
e
r
 
n
o
t
e
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
w
h
e
n
 
e
x
p
o
r
t
i
n
g
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
s
.
Schematics Color Mode - allows you to specify the coloring used when exporting schematic sheets. Choose from either Color , Greyscale , or Monochrome . This option is only accessible when exporting schematic documents.
PCB Color Mode - allows you to specify the coloring used when exporting PCB printouts. Choose from Color , Greyscale , or Monochrome . This option is only accessible when exporting PCB documents.
Quality - use the drop-down to select the desired quality of the PDF printout. Choices include:
 
 
H
i
g
h
 
(
6
0
0
 
d
p
i
)
 
 
M
e
d
i
u
m
 
(
3
0
0
 
d
p
i
)
 
 
L
o
w
 
(
1
5
0
 
d
p
i
)
 
 
D
r
a
f
t
 
(
7
5
 
d
p
i
)
This option also is available in the applicable
Print Properties
dialog with a PDF Output Container being the target medium.
## Configure Structure Settings
[![](../../../../reference-pics/Smart_PDF_StructureSettings_AD18.webp?VersionId=dZpz2DZXg0HowNIPxEDNA7tJEMh2HhXG)](../../../../reference-pics/Smart_PDF_StructureSettings_AD18.webp?VersionId=dZpz2DZXg0HowNIPxEDNA7tJEMh2HhXG)
The **Structure Settings** page is used to configure the structure of the PDF.
If **Use Physical Structure** is checked, the exported schematic sheets will be expanded to physical sheets rather than logical sheets. If the option is not checked, further options are not available.
Use the **Variant** drop-down to select which variant to use, if desired.
Enable the following checkboxes if you want to display the expanded physical names of:
Designators
**Net Labels** Note that the **Net Labels** option also determines the expansion of Power Port objects.
Ports and Sheet Entries
Sheet Number Parameter
Document Number Parameter
## Final Steps
[![](../../../../reference-pics/FinalSteps_SmartPDF_AD20.webp?VersionId=84GFYRnw.zFAvJ9q0hoki6jkzZJnHQGa)](../../../../reference-pics/FinalSteps_SmartPDF_AD20.webp?VersionId=84GFYRnw.zFAvJ9q0hoki6jkzZJnHQGa)
The **Final Steps** page presents some additional configuration options before generating the PDF.
Open PDF file after export - enable to open the generated PDF after the export is complete.
Save Settings to Output Job document - enable to save your settings to an output job document. By enabling this option, you can publish the same job with the same settings repeatedly without using the Smart PDF Wizard.
File Name of Output Job Document - specify the file name of the output job document including the file path. You can choose to overwrite an existing Output Job document or create a new one.
Open Output Job file after export - enable to open the output Job file after the PDF has exported.
### The OutputJob Editor
Your Smart PDF settings can be saved to an Output Job document. Modify this document in the OutputJob Editor, which becomes active when the active document is an `*.OutJob` file.
[![](../../../../reference-pics/outputjobeditor.webp?VersionId=WwJiQIcTAPmAMMItyV5RiyrYfAl.aEfh)](../../../../reference-pics/outputjobeditor.webp?VersionId=WwJiQIcTAPmAMMItyV5RiyrYfAl.aEfh)
### Paper Sizes for Generated PDF
The paper sizes used by the PDF Generator are not 'acquired' from your computer's current Windows Default Printer. The sizes available for PDF generation are fixed and independent of those offered by the default printer, and remain independent regardless of the type of printer chosen as the default. In other words, selecting an A3 paper size when generating a PDF through an Output Job file will remain at that size, even if you switch your default printer to the small A4 Inkjet down the hall. The following fixed set of paper sizes are available for use by the PDF Printer:
A0
A1
A2
A3
A4
A5
A6
A
B
C
D
E
Legal
Letter
Tabloid
### System Printer Settings
You can also define custom page sizing with respect to output generated in PDF format. Custom page sizing is defined on the [System - Printer Settings](/documentation/altium-designer/preferences/system#printer_settings) page of the *Preferences* dialog. The drop-down menu associated with the **Add** button on the *Preferences* dialog presents a variety of predefined custom sizes:
ARCH A
ARCH B
ARCH C
ARCH D
ARCH E
ARCH E1
C5 Envelope (162 x 229 mm)
DL Envelope (110 x 220 mm)
Folio (8.5 x 13 in)
JIS B1
JIS B2
JIS B3
JIS B4
JIS B5
Ledger (17 x 11 in)
Monarch Envelope (3.87 x 7.5 in)
No.10 Envelope (4.125 x 9.5 in)
Note (7.5 x 10 in)
Statement (5.5 x 8.5 in)
Choose an entry to have that size added to the list. If you need a different sizing, simply add a predefined sizing, select its entry in the list then click the **Edit Page** button. A dialog will appear from where you can specify:
A Title for the custom page sizing - something meaningful, perhaps containing the width and height (and units!) for easy reference.
The page Width and Height .
Units of measurement (mm or in).
The defined custom page sizes will be presented on the **Size** field menu when configuring page properties prior to exporting to PDF.
#### Indication of Unsupported Paper Size in Target
When the target for an applicable output generator is changed from a PDF Output Container to a physical printer (Hard Copy), it is quite possible that the paper size defined for the generator - through the relevant properties dialog (right-click, **Page Setup** ) - may not be supported by the target medium. In this case, the connecting line from generator to medium is colored red.
You will be prevented from generating content (PDF Output Container) or previewing/printing (Hard Copy) in this state. You can either change the paper size for the output generator (and thus return the connecting line to a green state) before the applicable output can be successfully generated, or simply change the target medium to one that does support your chosen paper size.
When a paper size mismatch exists and you opt to change the paper size for the configured output generator, using the
Page Setup
command for the generator will bring up an information dialog. This alerts you to the issue and notifies you that the paper sizing has been restored to its default. What this means is that the paper size drop-down in the configuration dialog is refreshed with the standard set of supported paper sizes (PDF Output Container) or the set of paper sizes supported by the target printer (Hard Copy).
### Browsing the Generated PDF
The generated PDF groups documents according to their type: Schematic, PCB and BOM. For each schematic, bookmarks are provided based on your settings, which enables you to browse documents as well as individual components and nets residing on that document.
If the source schematics are hierarchical, the hierarchy will be reflected in the PDF bookmarks with the top-level sheet appearing at one level and all sub-sheets appearing as sub-bookmarks. If you have enabled the option to **Use Physical Structure** as part of the export process, the resulting PDF document will contain separate sheets for each channel in a multi-channel design.
For a PCB document, bookmarks are provided for each of the exported printouts.
For the Bill of Materials, bookmarks are provided so you can browse to each component.
If you enabled additional bookmarks on the **Additional PDF Settings** page of the Wizard to generate net information for Pins, Net Labels, and Ports, you will see these when browsing a schematic or a PCB (pins only).
Clicking on a bookmark will zoom to the area of the document where that object resides. The level of zoom applied is determined by the zoom control slider bar setting on the **Additional PDF Settings** page. Where possible, the object will be centered within the main display window of the PDF Viewer. Highlighting will be applied when browsing by Components, Pins, Ports, or Net Labels for ease of reference.
If you did not enable the option to generate net information, only component information will be available in the generated PDF.
### Component Parameters in PDF Output
Altium Designer includes component parameters in generated PDF output. Once generated, you can click on a component on a sheet in your PDF and peruse its parameters in a convenient pop-up. If you do not want to allow component parameters to be viewed in this way, disable (uncheck) the **Include Component Parameters** option in the **Additional Information** region of the **Additional PDF Settings** page.
This feature works regardless if generating a PDF of a single schematic sheet or of the entire project.
If a component contains a parameter whose value is a URL to a web page in the format `http://<siteaddress>` , that entry will be a live link in the parameter pop-up. You can click it to follow the link and access the URL in your external Web browser.
Inclusion of the "
http://"
prefix is required. Shortened forms of URL are not supported, such as
www.altium.com
, or
live.altium.com
.
## Note
When generating a print-based output directly from the appropriate editor using the **File » Print** menu command, this facility is configured separately to configurations defined in an OutJob file. In this case, use the [Default Prints tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#default_prints) ( **Project » Project Options** ) to configure the default print configuration and page layout for each of the print-related outputs that can be generated.
To access the
Default Prints
tab of the
Project Options
dialog, the
Value
field for the
UI.ProjectOptions.DefaultPrints
on the
Advanced Settings dialog
must be enabled.
[![The Default Prints tab of the Project Options dialog](../../../../reference-pics/ProjectOptions-DefaultPrints_AD21.webp?VersionId=6yEqNUrEBbbqeGPz.S2keiSLVlFjU2eM)](../../../../reference-pics/ProjectOptions-DefaultPrints_AD21.webp?VersionId=6yEqNUrEBbbqeGPz.S2keiSLVlFjU2eM)
The **Default Prints** tab of the *Project Options* dialog
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.