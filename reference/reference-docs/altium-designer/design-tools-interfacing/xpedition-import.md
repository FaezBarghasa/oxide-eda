# Importing a Design from Xpedition

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/xpedition-import_

Altium Designer can import binary format PCB and PCB libraries designed in Siemens EDA ® Xpedition™ (formerly Expedition ® ) software.
To access Xpedition file import capabilities in Altium Designer, the **Expedition** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
Run the Importer via Altium Designer's Import Wizard ( **File » Import Wizard** ).
The Xpedition file importer is available through Altium Designer's *Import Wizard* ( **File » Import Wizard** ) by selecting the **Mentor Expedition Designs and Libraries** option on the Wizard's **Select Type of Files to Import** page.
[![Select Mentor Expedition Designs and Libraries in the Import Wizard to import Xpedition files.](../../../reference-pics/Dlg_ImportWizard_Select_Expedition_AD22.webp)](../../../reference-pics/Dlg_ImportWizard_Select_Expedition_AD22.webp)
Select **Mentor Expedition Designs and Libraries** in the *Import Wizard* to import Xpedition files.
**Import Wizard - Mentor Expedition Designs and Libraries**
## Mentor Expedition Designs and Libraries
[![](../../../reference-pics/Mentor_Expedition_21_3.webp)](../../../reference-pics/Mentor_Expedition_21_3.webp)
**Importing Mentor Expedition Design Files**
![](../../../reference-pics/Mentor_Expedition2_AD181.webp)
Click **Add** to choose which Xpedition design files to include in the process. You can delete a selected file by clicking **Remove** .
**Importing Mentor Expedition Library Files**
![](../../../reference-pics/Mentor_Expedition3_AD181.webp)
Click **Add** to choose which Xpedition library files ( `*.lmc` ) to include in the process. You can delete a selected file by clicking **Remove** .
For an Xpedition library whose schematic symbols (only) were previously imported using the [xDX Designer Import Wizard](/documentation/altium-designer/design-tools-interfacing/xdx-designer-import) with the **Import Symbols Only** option enabled, you can choose to import footprint models into a PCBLib as part of the existing project structure. Footprints will be renamed in accordance with the naming defined in the existing CSV file.
When adding an Xpedition library file on the **Importing Mentor Expedition Library Files** page of the *Import Wizard* , if previously imported libraries are detected, a confirmation dialog will ask if you would like to import footprints as described above – [show image](../../../reference-pics/Dlg_ImportWizard_Xpedition_MigrationMode_AD24_2.webp) . If you click **No** , footprints will be imported into a separate folder for generated PCBLib files, and no footprint renaming will be performed.
**Current User Layer Mappings**
![](../../../reference-pics/Dlg_ImportWizard_Xpedition_CurrentUserLayerMappings_AD24_4.webp)
If desired, you can edit the layer mapping for any or all Xpedition PCB designs or library files on this page of the Wizard. To group by a column, drag the column header into the area at the top of the table specified.
Note that
Placement Outline
layer types are mapped as
Courtyard
layer types and the
Insertion Outline
layers are mapped to the
Component Outline
layer types in Altium Designer. Learn more about
Working with Mechanical Layers
in Altium Designer.
Right-clicking in the grid region provides you with the following sub-menu.
Right-clicking in the grid region gives access to the same menus and sub-menus as clicking the **Menu** button.
**Load Layer Mapping** – select to open the *Load Configuration* dialog to load the desired mapping files.
Save Layer Mapping – select to open the Choose File to Save Layer Mapping dialog and choose the path in which to save the layer mapping.
**Toggle selected** – select to toggle the selected layers for inclusion or exclusion from the import.
Use the **Create extruded body from** drop-down to select the desired layer for the extruded body.
Use the **Import Pad/Via Template names** option to control the import of pad/via template names:
When the option is disabled, default automatic names based on the pad/via attributes will be used, in accordance with the *IPC-7251/7351 Padstack naming conventions* ( [described here](/documentation/altium-designer/pcb/pad-via-templates#the_pad_via_template_and_how_it_is_named) ).
When the option is enabled, original padstack names from Xpedition will be used.
**Output Projects**
![](../../../reference-pics/Mentor_Expedition5_AD181_2.webp?s75066d1750845364093)
Use this page of the Wizard to review the output project structure and specify the output directory in which to import the files. Use the **Browse Folder** icon to search for and choose the **Output Directory** .
**Executing Import Process**
![](../../../reference-pics/Mentor_Expedition6_AD181_2.webp?s56540d1750845380021)
On this page of the Wizard, a green progress bar shows the progress of the import process while also listing each file at the process continues.
**Closing the Wizard**
![](../../../reference-pics/Mentor_Expedition7_AD181.webp)
The Mentor Expedition Import Wizard has completed. Click **Finish** to close the Wizard.
## Notes on Using the Importer
The following notes summarize the functionality of the importer:
In Xpedition, a PCB design or library does not exist as a single file, but rather, as a structure of interdependent folders and files. Altium Designer's importer requires the entire folder/file structure to be intact to successfully import a PCB or library.
To import a PCB design file, select the `*.prj` or `*.pcb` file in the design structure. Note that:
 
 
W
h
e
n
 
t
h
e
 
`
*
.
p
r
j
`
 
f
i
l
e
 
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
,
 
t
h
e
 
`
.
x
m
l
`
 
c
o
n
s
t
r
a
i
n
t
 
f
i
l
e
 
i
s
 
a
l
s
o
 
r
e
c
o
g
n
i
z
e
d
,
 
a
n
d
 
t
h
e
 
X
p
e
d
i
t
i
o
n
 
c
o
n
s
t
r
a
i
n
t
s
 
a
r
e
 
c
o
n
v
e
r
t
e
d
 
i
n
t
o
 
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
 
r
u
l
e
s
 
i
n
 
t
h
e
 
i
m
p
o
r
t
e
d
 
P
C
B
 
f
i
l
e
.
 
 
W
h
e
n
 
t
h
e
 
`
*
.
p
c
b
`
 
f
i
l
e
 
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
,
 
t
h
e
 
X
p
e
d
i
t
i
o
n
 
c
o
n
s
t
r
a
i
n
t
s
 
a
r
e
 
n
o
t
 
c
o
n
v
e
r
t
e
d
.
 
A
l
l
 
o
f
 
t
h
e
 
X
p
e
d
i
t
i
o
n
 
r
u
l
e
 
d
e
f
i
n
i
t
i
o
n
s
 
a
r
e
 
e
n
u
m
e
r
a
t
e
d
 
i
n
 
a
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
`
*
.
l
o
g
`
 
f
i
l
e
,
 
s
o
 
y
o
u
 
c
a
n
 
t
h
e
n
 
e
x
a
m
i
n
e
 
t
h
i
s
 
l
i
s
t
 
a
n
d
 
c
r
e
a
t
e
 
a
p
p
r
o
p
r
i
a
t
e
 
r
u
l
e
s
 
i
n
 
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
.
To import a library file, select the `*.lmc` file in the library's top-level folder.
Problems during import are detailed in the `*.log` file report.
The *Import Wizard* supports custom pad shapes. When such pads are imported into Altium Designer, they are imported as pads of the custom shape type. Learn more about [Customizing a Pad Stack](/documentation/altium-designer/pcb/custom-pad-stack#working_with_custom_pad_shapes) in Altium Designer.
The *Import Wizard* supports custom thermal reliefs defined in an Xpedition board design. In addition, where a predefined ‘8-leg’ (8-spoke) thermal relief is defined in Xpedition, this will also be imported as a custom thermal relief. Note that Xpedition’s support for the custom rotation of spikes is not supported when imported into Altium Designer. Learn more about [Defining Custom Thermal Reliefs](/documentation/altium-designer/pcb/custom-pad-stack#defining_custom_thermal_reliefs) in Altium Designer.
The *Import Wizard* supports rounded/chamfered rectangle-shaped pads with pad corner radius/chamfer defined in an Xpedition as an absolute value. When such pads are imported into Altium Designer, their **Corner Radius** property is defined as an absolute value. Learn more about [Working with Pads & Vias](/documentation/altium-designer/pcb/pads-vias) in Altium Designer.
The *Import Wizard* supports 'Round Donut' pad shapes when importing an Xpedition design/library.
Defined pad hole tolerances are included when importing an Xpedition library.
Replicated text strings in footprints (i.e., mounting hole 'A's) are supported when importing an Xpedition library. The original string, its replicates, and associated parameters are imported.
Zero-width lines defined for a footprint on the Placement Outline layer are supported when importing an Xpedition library.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.