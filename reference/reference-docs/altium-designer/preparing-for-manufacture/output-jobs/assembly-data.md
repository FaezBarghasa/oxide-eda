# Preparing Assembly Data

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/output-jobs/assembly-data_

A number of assembly file formats can be prepared and generated for your PCB design, including:
Assembly Drawings
Pick and Place Files
Assembly Testpoint Reports
Wire Bonding Table Reports
Assembly outputs can be added to the active Output Job file from the menu of the `[Add New Assembly Output]` control in the **Assembly Outputs** region of the file or from the **Edit » Add Assembly Outputs** sub-menus of the main menus.
[![](../../../../reference-pics/OutJob_AddAssemblyOutput_AD24_7.webp)](../../../../reference-pics/OutJob_AddAssemblyOutput_AD24_7.webp)
While OutputJob files facilitate streamlined preparation of outputs for your designs and their subsequent generation using the high-integrity project release process, assembly outputs for the active PCB design can also be generated directly from the PCB editor using commands from the
File » Assembly Outputs
sub-menu.
## Preparing Assembly Drawings
The **Assembly Drawings** output is a print-based output with predefined settings for pages and layers thereon. Access the *Print* dialog to examine and adjust the configuration of the output.
Refer to the [Configuring PCB Printouts](https://www.altium.com/documentation/altium-designer/configuring-pcb-printouts) page to learn more.
## Preparing Pick and Place Files
The **Generates pick and place** output generator produces a report that details the location, rotation, and side of the board for each component on the board. The report can be generated in either CSV or text format. All components that have a component type of `Standard` are included in the report. Components whose type is set to any other value, such as `Graphical` , are not included.
The required report is configured in the *Pick and Place Setup* dialog.
[![The Pick and Place Setup dialog](../../../../reference-pics/PandPlace_22_9.webp)](../../../../reference-pics/PandPlace_22_9.webp)
The *Pick and Place Setup* dialog
**Options and Controls of the Pick and Place Setup Dialog**
All Columns - a list of parameters from which you can choose to be included in the output file. Enable the Show column of the parameters you want to include in the output. The location information is expressed in three ways, corresponding to the three methods by which a component footprint's reference point can be specified in the source PCB library:
 
 
C
e
n
t
e
r
 
X
 
,
 
C
e
n
t
e
r
 
Y
 
-
 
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
 
c
o
m
p
o
n
e
n
t
'
s
 
c
e
n
t
e
r
 
p
o
i
n
t
 
(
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
 
a
s
 
t
h
e
 
m
i
d
d
l
e
 
p
o
i
n
t
 
i
n
 
b
e
t
w
e
e
n
 
t
h
e
 
m
o
s
t
 
o
u
t
e
r
 
p
a
d
 
l
o
c
a
t
i
o
n
s
)
 
 
R
e
f
 
X
 
,
 
R
e
f
 
Y
 
-
 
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
 
c
o
m
p
o
n
e
n
t
'
s
 
u
s
e
r
-
d
e
f
i
n
e
d
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
(
t
h
e
 
f
o
o
t
p
r
i
n
t
'
s
 
o
r
i
g
i
n
)
 
 
P
a
d
 
X
 
,
 
P
a
d
 
Y
 
-
 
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
 
P
a
d
 
1
 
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
.
Grid region - this region is a preview of the information that will be included in the output file.
Output Settings
 
 
U
n
i
t
s
 
-
 
u
s
e
 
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
t
h
e
r
 
t
o
 
u
s
e
 
I
m
p
e
r
i
a
l
 
o
r
 
M
e
t
r
i
c
 
u
n
i
t
s
 
o
f
 
m
e
a
s
u
r
e
m
e
n
t
 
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
 
l
o
c
a
t
i
o
n
 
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
.
 
 
S
h
o
w
 
U
n
i
t
s
 
-
 
e
n
a
b
l
e
 
t
o
 
s
h
o
w
 
t
h
e
 
u
n
i
t
s
.
 
 
S
e
p
a
r
a
t
o
r
 
-
 
s
e
l
e
c
t
 
t
h
e
 
d
e
s
i
r
e
d
 
u
n
i
t
 
s
e
p
a
r
a
t
o
r
 
f
r
o
m
 
t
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
.
Formats - select in which format ( CSV and/or Text ) you want to generate output.
Exclude Filter Parameters - enable to exclude parameters being used for filtering (refer to the Tips section below for more information).
Include Variation Component - enable to include variants.
Distinguish different footprints with the same name - when enabled, if one of the footprints with the same name has been modified, only the modified footprint is changed in the output. When the option is not enabled, all footprints with the same name will show as modified in the output.
Include Standard (No BOM) Items - enable to include standard components to support fiducials.
Y-Flip Bottom Side Components - enable this option to reverse a sign of the Ref-Y and Pad-Y values of components on the bottom layer.
### Filtering
[![](../../../../reference-pics/PandP_Filtered_22_9.webp)](../../../../reference-pics/PandP_Filtered_22_9.webp)
When filtering has been applied, the *Pick and Place Setup* dialog appears as shown above. Additional controls in this variation include:
- click to delete the filtering displayed to the right. Use the checkbox to the right to enable/disable the filtering rather than deleting it fully.
Down arrow - click to access a list of the previous filtering. Choose the desired filtering to filter the current grid.
Customize - click to open the Filter builder dialog to create more sophisticated and complex filters.
To exclude specific parts from the report, the dialog provides the ability to apply custom filtering. To apply filtering, click the filter icon (
![](../../../../reference-pics/Icon_ColumnFilter.webp)
) in a column header. Notice that the subsequent menu lists all individual row entries for quick selective filtering. Click the
(Custom…)
entry to access the
Custom Filter
dialog. Use the dialog to specify which rows of data to show in the BOM based on the filtering criteria defined for that column. Once applied, the filter icon turns blue (
![](../../../../reference-pics/Icon_GridFilter_Applied.webp)
) to indicate custom filtering is in force for that column. Apply custom filtering to other columns of data as required – the full filter currently applied is reflected at the bottom-left of the data region. Columns being used for filtering can also be excluded from the generated pick and place files by enabling the
Exclude Filter Parameters
option.
## Preparing Assembly Testpoint Reports
The assembly testpoint report generator produces a report (in txt and/or csv and/or IPC-D-356A formats) of all pads and vias that are setup for use as assembly testpoints.
Refer to the [Assigning Testpoints on the Board](/documentation/altium-designer/pcb/adding-testpoints) page to learn more about assigning testpoints in a PCB design.
The testpoint report supports embedded board arrays. Multiple IPC-D-356A netlist files are produced when exported from a PCB document that contains multiple embedded board arrays.
Assembly Testpoint Report output options are configured using the *Assembly Testpoint Setup* dialog.
![The AssemblyTestpoint Setup dialog](../../../../reference-pics/AssemblyTestpointSetup_AD19.webp)
The *AssemblyTestpoint Setup* dialog
An assembly testpoint report will only use pad and via **Assembly** testpoint settings, while a [fabrication testpoint report](/documentation/altium-designer/preparing-for-manufacture/output-jobs/fabrication-data#fabrication_testpoint_report) will use only **Fabrication** testpoint settings. Note that the *Assembly Testpoint Setup* dialog used to configure an Assembly Fabrication Report has the same set of options as the [Fabrication Report Setup dialog](/documentation/altium-designer/preparing-for-manufacture/output-jobs/fabrication-data#options_and_controls_of_the_testpoint_setup_dialog) .
## Preparing Wire Bonding Table Reports
The **Wire Bonding Table Report** output provides information in relation to bond wire connections. The report can be generated in the CSV format.
[![An example of a generated Wire Bonding Table Report](../../../../reference-pics/WB_ReportEx_AD25_1.webp?s29130d1791883673519)](../../../../reference-pics/WB_ReportEx_AD25_1.webp?s29130d1791883673519)
An example of a generated Wire Bonding Table Report
Entries in a wire bonding table report are sorted as follows:
1. First, bond wires that start from component primitives are listed. Entries within this group are sorted alphabetically by component designators and then by pad designators.
2. Then, bond wires that start from free primitives and end on component primitives are listed. Entries within this group are sorted alphabetically by primitive names and/or designators.
3. Then, bond wires that start from and end on free primitives are listed. Entries within this group are also sorted alphabetically.
For more information about wire bonding, refer to the [Wire Bonding](/documentation/altium-designer/pcb/wire-bonding) page.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.