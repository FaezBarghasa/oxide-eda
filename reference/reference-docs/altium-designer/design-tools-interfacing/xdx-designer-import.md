# Importing a Design from xDX Designer or DxDesigner

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/xdx-designer-import_

## xDX Designer Schematic and Library Import Support
Support for the transfer of binary format designs captured using Siemens EDA ® Xpedition ® xDX Designer ® (formerly DxDesigner ® ), to Altium Designer, is available courtesy of the latter's *Import Wizard* . Essentially formed from the separation of the binary importer from the existing ASCII importer (which remains unchanged), not only has the binary importer interface been upgraded to support data transfer from the latest version of xDX Designer, a wider range of object types are also now supported.
To access xDxDesigner file import in Altium Designer, the **xDX Designer Importer** software extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
The xDX Designer design and library file importer is available through Altium Designer's *Import Wizard* ( **File » Import Wizard** ) by selecting the **Mentor xDxDesigner Designs and Libraries** option on the Wizard's **Select Type of Files to Import** page.
[![Select Mentor xDxDesigner Designs and Libraries in the Import Wizard to import xDX Designer files.](../../../reference-pics/Dlg_ImportWizard_Select_xDxDesignerFiles_AD22.webp)](../../../reference-pics/Dlg_ImportWizard_Select_xDxDesignerFiles_AD22.webp)
Select **Mentor xDxDesigner Designs and Libraries** in the *Import Wizard* to import xDX Designer files.
**Import Wizard - Mentor xDxDesigner Projects and Designs**
## Mentor xDxDesigner Projects and Designs
[![](../../../reference-pics/Mentor_Designs_21_3.webp)](../../../reference-pics/Mentor_Designs_21_3.webp)
**Importing Mentor xDxDesigner Design Files**
![](../../../reference-pics/Mentor_xDxDesigner2_AD181.webp)
Click **Add** to choose which Mentor xDX Designer design files to include in the import process. You can delete a selected file by clicking **Remove** .
xDX Designer Importer supports importing project variants from xDX Designer projects. To import xDX Designer project variants, the following steps should be performed:
1. Using Variant Manager in xDX Designer, export variants via Report » Delimited Text Document .
2. Make sure that Unplaced is defined as the Unplaced keyword in the Settings dialog.
3. Save the variant file as ProjectVariants.txt in the same location as the .prj project file to be imported in Altium Designer.
4. On the Importing Mentor xDxDesigner Design Files page of Import Wizard , choose the xDX Designer project file ( .prj ) – design variants will be imported automatically.
**Importing Mentor xDxDesigner Library Files**
![](../../../reference-pics/Mentor_xDxDesigner4_AD181.webp)
Click **Add** to choose which Mentor xDX Designer library files to include in the import process. You can delete a selected file by clicking **Remove** .
**Reporting Options**
![](../../../reference-pics/Mentor_xDXDesigner_OffSheetConnectors_25_6.webp?s36550d1744909715513)
Use the **Reporting Options** page to configure the reports manager.
**General Settings**
 
 
E
n
a
b
l
e
 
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
 
l
o
g
g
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
.
 
 
*
*
D
o
 
n
o
t
 
r
u
n
 
c
o
m
p
i
l
e
 
a
f
t
e
r
 
i
m
p
o
r
t
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
n
o
t
 
c
o
m
p
i
l
e
 
a
f
t
e
r
 
t
h
e
 
i
m
p
o
r
t
 
i
s
 
d
o
n
e
.
 
 
*
*
T
r
e
a
t
 
s
a
m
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
s
 
a
s
 
m
u
l
t
i
p
a
r
t
s
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
t
r
e
a
t
 
a
l
i
k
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
s
 
a
s
 
m
u
l
t
i
p
a
r
t
s
.
 
 
*
*
I
m
p
o
r
t
 
p
i
n
 
c
u
s
t
o
m
i
z
a
t
i
o
n
s
 
(
f
o
n
t
 
s
i
z
e
)
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
i
m
p
o
r
t
 
p
i
n
 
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
s
 
a
n
d
 
n
a
m
e
s
 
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
 
w
i
t
h
 
t
h
e
 
s
a
m
e
 
f
o
n
t
 
s
i
z
e
 
a
s
 
i
n
 
x
D
X
 
D
e
s
i
g
n
e
r
.
**Schematic Settings**
 
 
*
*
R
e
c
o
g
n
i
z
e
 
p
o
w
e
r
p
o
r
t
s
*
*
 
–
 
e
n
a
b
l
e
 
t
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
 
s
c
h
e
m
a
t
i
c
 
p
o
w
e
r
p
o
r
t
s
.
 
E
n
s
u
r
e
 
t
h
a
t
 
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
 
v
a
l
u
e
s
 
i
n
 
t
h
e
 
*
*
P
o
w
e
r
 
p
o
r
t
 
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
s
*
*
 
t
e
x
t
b
o
x
 
a
r
e
 
c
o
r
r
e
c
t
.
 
I
f
 
n
o
t
,
 
e
n
t
e
r
 
c
o
r
r
e
c
t
 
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
s
 
d
i
r
e
c
t
l
y
 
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
 
 
*
*
R
e
c
o
g
n
i
z
e
 
p
o
r
t
s
*
*
 
–
 
e
n
a
b
l
e
 
t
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
 
s
t
a
n
d
a
r
d
 
p
o
r
t
s
.
 
E
n
s
u
r
e
 
t
h
a
t
 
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
 
v
a
l
u
e
s
 
i
n
 
t
h
e
 
*
*
P
o
r
t
 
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
s
*
*
 
t
e
x
t
b
o
x
 
a
r
e
 
c
o
r
r
e
c
t
.
 
I
f
 
n
o
t
,
 
e
n
t
e
r
 
c
o
r
r
e
c
t
 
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
s
 
d
i
r
e
c
t
l
y
 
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
 
 
*
*
I
m
p
o
r
t
 
M
e
n
t
o
r
 
O
f
f
-
P
a
g
e
 
c
o
n
n
e
c
t
o
r
s
 
a
s
 
A
l
t
i
u
m
 
P
o
r
t
s
 
(
i
n
s
t
e
a
d
 
o
f
 
d
e
f
a
u
l
t
 
O
f
f
-
s
h
e
e
t
 
c
o
n
n
e
c
t
o
r
s
)
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
c
o
n
v
e
r
t
 
o
f
f
-
p
a
g
e
 
c
o
n
n
e
c
t
o
r
s
 
t
o
 
p
o
r
t
s
 
(
r
a
t
h
e
r
 
t
h
a
n
 
d
e
f
a
u
l
t
 
o
f
f
-
s
h
e
e
t
 
c
o
n
n
e
c
t
o
r
s
)
 
o
n
 
g
e
n
e
r
a
t
e
d
 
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
 
a
n
d
 
t
o
 
e
n
a
b
l
e
 
c
o
m
p
a
t
i
b
i
l
i
t
y
 
b
e
t
w
e
e
n
 
x
D
X
D
e
s
i
g
n
e
r
 
a
n
d
 
A
l
t
i
u
m
 
c
o
n
n
e
c
t
o
r
s
.
 
E
n
a
b
l
i
n
g
 
t
h
i
s
 
n
e
w
 
o
p
t
i
o
n
 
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
 
e
n
a
b
l
e
s
 
t
h
e
 
*
*
A
l
l
o
w
 
P
o
r
t
s
 
t
o
 
N
a
m
e
 
N
e
t
s
*
*
 
o
p
t
i
o
n
 
(
p
a
r
t
 
o
f
 
t
h
e
 
*
*
N
e
t
l
i
s
t
 
O
p
t
i
o
n
s
*
*
 
,
 
o
n
 
t
h
e
 
[
O
p
t
i
o
n
s
 
t
a
b
 
o
f
 
t
h
e
 
P
r
o
j
e
c
t
 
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
d
e
s
i
g
n
e
r
/
a
c
c
e
s
s
i
n
g
-
d
e
f
i
n
i
n
g
-
m
a
n
a
g
i
n
g
-
p
r
o
j
e
c
t
-
o
p
t
i
o
n
s
#
o
p
t
i
o
n
s
)
 
f
o
r
 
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
 
P
C
B
 
p
r
o
j
e
c
t
)
.
 
 
*
*
I
g
n
o
r
e
 
d
o
c
u
m
e
n
t
 
t
e
m
p
l
a
t
e
s
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
i
g
n
o
r
e
 
a
n
y
 
d
o
c
u
m
e
n
t
 
t
e
m
p
l
a
t
e
s
.
 
 
*
*
H
i
d
e
 
d
e
f
a
u
l
t
 
s
h
e
e
t
 
t
e
m
p
l
a
t
e
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
h
i
d
e
 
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
 
s
h
e
e
t
 
t
e
m
p
l
a
t
e
.
 
 
*
*
D
o
 
n
o
t
 
t
r
a
n
s
l
a
t
e
 
h
i
d
d
e
n
 
n
e
t
 
n
a
m
e
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
n
o
t
 
t
r
a
n
s
l
a
t
e
 
h
i
d
d
e
n
 
n
e
t
 
n
a
m
e
(
s
)
.
 
 
*
*
F
o
r
c
e
 
p
a
s
s
i
v
e
 
P
i
n
T
y
p
e
 
f
o
r
 
I
M
,
O
U
T
,
B
I
 
p
i
n
s
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
f
o
r
c
e
 
p
a
s
s
i
v
e
 
p
i
n
t
y
p
e
.
**Library settings**
 
 
*
*
G
e
n
e
r
a
t
e
 
H
e
t
e
r
o
 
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
s
 
m
u
l
t
i
-
p
a
r
t
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
i
m
p
o
r
t
 
h
e
t
e
r
o
g
e
n
e
o
u
s
 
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
s
 
m
u
l
t
i
-
p
a
r
t
s
.
 
 
*
*
I
m
p
o
r
t
 
s
y
m
b
o
l
s
 
o
n
l
y
*
*
 
–
 
e
n
a
b
l
e
 
t
o
 
i
m
p
o
r
t
 
s
y
m
b
o
l
s
 
o
n
l
y
.
 
W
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
 
i
d
e
n
t
i
c
a
l
 
s
y
m
b
o
l
s
 
f
r
o
m
 
t
h
e
 
l
i
b
r
a
r
y
 
d
a
t
a
b
a
s
e
 
w
i
l
l
 
b
e
 
i
m
p
o
r
t
e
d
 
a
s
 
a
 
s
i
n
g
l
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
y
m
b
o
l
,
 
e
v
e
n
 
i
f
 
i
t
 
i
s
 
u
s
e
d
 
b
y
 
m
a
n
y
 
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
 
t
h
e
 
o
r
i
g
i
n
a
l
 
l
i
b
r
a
r
y
,
 
a
n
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
 
a
r
e
 
n
o
t
 
i
m
p
o
r
t
e
d
 
t
o
 
s
y
m
b
o
l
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
**Property names to link with Altium fields** – use the provided fields to define substitution parameters for component mapping for corresponding properties. You can list multiple parameters in the text box by using `;` as a separator. If the first parameter does not exist, the next will be used in sequence.
 
 
*
*
F
o
o
t
p
r
i
n
t
 
l
i
n
k
 
n
a
m
e
*
*
 
–
 
u
s
e
 
t
o
 
d
e
f
i
n
e
 
s
u
b
s
t
i
t
u
t
i
o
n
 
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
 
f
o
r
 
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
 
l
i
n
k
 
p
r
o
p
e
r
t
y
.
 
 
*
*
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
 
p
r
o
p
e
r
t
y
 
n
a
m
e
*
*
 
-
 
u
s
e
 
t
o
 
d
e
f
i
n
e
 
s
u
b
s
t
i
t
u
t
i
o
n
 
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
 
f
o
r
 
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
 
p
r
o
p
e
r
t
y
.
 
 
*
*
C
o
m
m
e
n
t
 
n
a
m
e
*
*
 
-
 
u
s
e
 
t
o
 
d
e
f
i
n
e
 
s
u
b
s
t
i
t
u
t
i
o
n
 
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
 
f
o
r
 
t
h
e
 
c
o
m
m
e
n
t
 
p
r
o
p
e
r
t
y
.
 
 
*
*
D
e
s
c
r
i
p
t
i
o
n
 
n
a
m
e
*
*
 
-
 
u
s
e
 
t
o
 
d
e
f
i
n
e
 
s
u
b
s
t
i
t
u
t
i
o
n
 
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
 
f
o
r
 
t
h
e
 
d
e
s
c
r
i
p
t
i
o
n
 
p
r
o
p
e
r
t
y
.
**Executing Import Process**
![](../../../reference-pics/Dlg_ImportWizard_ExecutingImportProcess1_AD23_11.webp)
This page of *Import Wizard* will open if the **Import symbols only** option is enabled on the previous **Reporting Options** page. Use it to configure generation of a CSV file that contains data on pin mapping and component models/parameters.
Note that footprint names with specific prefixes (
BGA
,
CAP
,
CAPC
,
CGA
,
COUP
,
DFN
,
DIO
,
DR
,
FILT
,
FUSE
,
INDC
,
INDM
,
ISOL
,
LEDC
,
LEDS
,
LGA
,
MECM
,
OSC
,
PQ
,
PS
,
QFN
,
QFP
,
RESC
,
RESM
,
SO
,
TO
,
VAR
, and
XTA
) will include the component height values multiplied by 100 in the generated CSV file to uniquely name footprints with differing 3D Body heights. For example, a footprint with height of
1.4
and named
CAPC2013N
will be added to the CSV file as
CAPC2013 **X140** N
.
Generate Pin Mapping and Component Models/Parameters Combined CSV – enable to generate the CSV file. When this option is enabled, the other options on the page become available:
 
 
O
r
a
c
l
e
 
D
B
 
C
o
n
n
e
c
t
i
o
n
 
S
e
t
t
i
n
g
s
 
–
 
e
n
t
e
r
 
d
a
t
a
 
r
e
q
u
i
r
e
d
 
t
o
 
c
o
n
n
e
c
t
 
t
o
 
y
o
u
r
 
O
r
a
c
l
e
 
D
B
:
 
S
e
r
v
e
r
 
A
d
d
r
e
s
s
 
,
 
P
o
r
t
 
,
 
D
a
t
a
b
a
s
e
 
N
a
m
e
 
,
 
U
s
e
r
 
N
a
m
e
,
 
a
n
d
 
P
a
s
s
w
o
r
d
 
.
 
 
P
a
r
a
m
e
t
e
r
 
M
a
p
p
i
n
g
 
–
 
d
e
f
i
n
e
 
t
h
e
 
p
a
t
h
 
t
o
 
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
 
m
a
p
p
i
n
g
 
C
S
V
 
f
i
l
e
.
**Finish**
![](../../../reference-pics/Dlg_ImportWizard_Finish_AD23_11_2.webp?s62990d1750844276889)
This page of the *Wizard* displays the **Output Directory** and **Output Structure** for the imported files. A green progress bar shows the progress of the import process while also listing each file at the process continues.
![](../../../reference-pics/Mentor_xDxDesigner8_AD181.webp)
The Mentor xDX Designer Import Wizard has completed. The *Messages* panel appears with any relevant messages. Click **Finish** to close the Wizard. If any warnings were generated during the import process, a `*.LOG` file opens showing the warnings.
### Version Support
The Importer has been updated for, and tested against, version 7.9.4 of xDX Designer (Expedition Enterprise 7.9.4, or simply EE7.9.4).
### Supported Object Types
The following xDX Designer object types are supported when importing a design into Altium Designer:
Arc
Bus
Circle
Component Custom Parameter
Component Geometry
Component Pin
Line
Multi-Part Component (package)
Multi-Sheet Document
Offsheet Symbol
Polygon
Port and Power Port (existing as components)
Rectangle
Sheet Custom Parameter
Sheet Symbol
Sheet Template (stamp)
Text Label
Wire (with caption)
Altium Designer does not support multi-root references. Only a single top-level sheet is supported per design project. While the importer will often try to add an artificial 'root' sheet to accommodate, this can not be guaranteed for all combinations of complex, multi-level design structures.
For wire and bus objects, xDX Designer supports a degree of flexibility when positioning associated net labels. This freedom of positioning is not supported during the import.
### Notes for xDX Designer Import
When imported to Altium Designer, a multi-part symbol receives a Design Item ID combined with the first and last part names defined in xDX Designer. These combined Design Item IDs are also used in the generated CSV files.
The `~` characters used for negation in xDX Designer are transformed into `\` characters in pin names to correctly represent negation symbols in Altium Designer.
The generated schematic document supports custom ports, custom power ports, and custom off-sheet connectors. These objects will have the same graphics as in the original design. Imported power ports and off-sheet connectors will also have value **Custom** for their **Style** property. This feature is in Open Beta and available when the `Importer.UseCustomConnectors` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When importing an xDX Designer design, alternate view modes for components are supported, in both generated schematic and schematic library documents. For more information about display modes in Altium Designer, refer to the [Creating a Schematic Symbol](/documentation/altium-designer/components-libraries/creating-schematic-symbol#display_modes) page.
## DxDesigner Schematic and Library Import Support
Translating complete Siemens EDA DxDesigner designs, including schematics and library files can all be directly imported by having Altium Designer's *Import Wizard* without having to convert to an intermediary format - thus avoiding the need for having DxDesigner installed. Such files will be converted into Altium Designer schematic documents ( `*.SchDoc` ) - one schematic document per sheet defined within the Logic file - and added to a PCB project ( `*.PrjPcb` ).
To access DxDesigner file import capabilities in Altium Designer, the **DxDesigner** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
Many DxDesigner users use a combination of PADS Layout® for their PCB layout, and DxDesigner for their schematic capture. To learn more about importing from PADS Layout, refer to the [Importing a Design from PADS Logic & PADS Layout](/documentation/altium-designer/design-tools-interfacing/pads-logic-import) page.
The *Import Wizard* ( **File » Import Wizard** ) removes much of the headache normally found with design translation by analyzing your files and offering many defaults and suggested settings such as project folders, project links to other libraries, drawing styles, and output project structure. Complete flexibility is found in all pages of the wizard, giving you as little or as much control as you would like over the translation settings before committing to the actual translation process. Select the **DxDesigner Designs and Libraries Files** option on the Wizard's **Select Type of Files to Import** page.
[![Select DxDesigner Designs and Libraries Files in the Import Wizard to import DxDesigner files.](../../../reference-pics/Dlg_ImportWizard_Select_DxDesignerFiles_AD22.webp)](../../../reference-pics/Dlg_ImportWizard_Select_DxDesignerFiles_AD22.webp)
Select **DxDesigner Designs and Libraries Files** in the *Import Wizard* to import DxDesigner files.
### Using the Import Wizard for DxDesigner Designs
![You can drag and drop your designs directly from Windows Explorer project folders into the designs and libraries page of the Import Wizard.](../../../reference-pics/Dlg_ImportWizard_ImportDxDProject_AD22_2.webp?s86544d1750844320224)
You can drag and drop your designs directly from Windows Explorer project folders into the designs and libraries page of the Import Wizard.
You can use the *Import Wizard* whether using DxDesigner schematic files by themselves or in combination with a PADS Layout PCB. Because there is a difference in the way that project files and schematic files are named and organized between DxDesigner and Altium Designer, it's worth briefly reviewing this so that you understand exactly how your schematic design and libraries files will be translated after the import process.
DxDesigner manages the design project based on a user-defined directory path, and everything in the system uses this project path as the initial point of reference. For example, instead of using file extensions for a file's type, a folder called `sch` in the project path indicates that files under this folder are schematic files. The individual schematic files follow the naming convention of `Name.N` where `N` is a numeric number. An example of this would be `schematic_design.1` . DxDesigner identifies this as a schematic file only because it is in the specified project path and under the folder called `sch` . Likewise, the individual library files follow the naming convention of `Name.N` where `N` is a numeric number. An example of this would be `library_res.1` . DxDesigner identifies this as a library file only because it is in the specified project path and under the folder called `sym` .
Altium Designer uses specific file extensions for certain file types such as schematic design files, library files and project files. As you begin to import your DxDesigner files using the Import Wizard, you will be asked for your project directory name. The *Import Wizard* knows to look for the `sch` and `sym` folders inside the specified project path. If that directory does not exist, you will be given a warning message.
**Import Wizard - DxDesigner Designs and Libraries Files**
## DxDesigner Designs and Libraries Files
[![](../../../reference-pics/DxDesigner_Libraries_21_3.webp)](../../../reference-pics/DxDesigner_Libraries_21_3.webp)
**Importing DxDesigner Projects**
[![](../../../reference-pics/DxDesigner2_AD181.webp)](../../../reference-pics/DxDesigner2_AD181.webp)
Click **Add** to choose which DxDesigner project folders to include in the import process. You can delete a selected file by clicking **Remove** .
**Importing DxDesigner Libraries**
[![](../../../reference-pics/DxDesigner3_AD181.webp)](../../../reference-pics/DxDesigner3_AD181.webp)
Click **Add** to choose which DxDesigner library folders to include in the import process. You can delete a selected file by clicking **Remove** .
**Setting Reporting Options**
[![](../../../reference-pics/DxDesigner4_AD181.webp)](../../../reference-pics/DxDesigner4_AD181.webp)
Use the **Reporting Options** page to set up general log reporting options.
Under **General Settings** , enable the desired options: **Log All Errors** , **Log All Warnings** , **Log All Events** .
**Configuring Import Options**
[![](../../../reference-pics/DxDesigner5_AD181.webp)](../../../reference-pics/DxDesigner5_AD181.webp)
**General Options** DxDesigner projects can contain links to other libraries. Enable **Add Linked Libraries to the List of Libraries for Import** to import these libraries. This option can be customized on a project-by-project basis on another page in the Wizard. Boxes in Altium Designer only support hollow or solid drawing modes. Use the **Convert Gridded and Hatched Boxes to** drop-down to select how gridded or hatched boxes are translated: `Hollow` or `Solid` .
**Class Attribute Options** In the **No BOM** and **No ECO** textboxes, enter the Class attribute value(s) for the component that will not appear in either the BOM or ECO or both. You can enter multiple values separated by a comma.
**Setting Linked Library Options**
![](../../../reference-pics/DxDesigner6_AD181_2.webp?s72914d1750844340114)
For each project folder listed, enable **Import** to import linked libraries.
**Review Output Project Structure**
![](../../../reference-pics/DxDesigner7_AD181_2.webp?s104346d1750844355885)
Review the project structure listed on this page of the Wizard. Every design space document will reside in a separate directory within the specified output directory. The PCB projects and schematic documents imported from the DxDesigner designs also will be placed in the folder. Use the Browse Folder icon to search for and select the desired **Output Directory** .
**Closing the Wizard**
[![](../../../reference-pics/DxDesigner8_AD181.webp)](../../../reference-pics/DxDesigner8_AD181.webp)
The DxDesigner Import Wizard has completed. Click **Finish** to close the Wizard.
Imported DxDesigner project paths and schematic files translate as follows:
Project paths have an equivalent Altium Designer PCB ( *.PrjPCB ) project automatically created for them. Once translated, files are grouped into that PCB project. For example, if you specified C:\my_projects\LED_Matrix_Display as the DxDesigner project path, the Import Wizard will create LED_Matrix_Display.PcbPrj in Altium Designer.
Schematic files ( Name.N ) translate to Altium Designer schematic files ( *.SchDoc ). Each schematic file will be imported as a single Altium Designer schematic file. Design hierarchy is maintained, including complex hierarchy.
### Schematic Design File Translation
DxDesigner project paths and schematic files in the *Import Wizard* translate as follows:
**Project paths** have an equivalent Altium Designer PCB ( `*.PrjPCB` ) project automatically created for them. Once translated, files are grouped into that PCB project. For example, if you specified `C:\my_projects\LED_Matrix_Display` as the DxDesigner project path, the *Import Wizard* will create `LED_Matrix_Display.PcbPrj` in Altium Designer.
**Schematic files (Name.N)** translate to Altium Designer schematic files ( `*.SchDoc` ). Each schematic file will be imported as a single Altium Designer schematic file. Design hierarchy is maintained, including complex hierarchy. Once the schematics have been opened, the schematic hierarchy will be shown.
#### Schematic Design Object Translation
Most component attributes are translated into parameters with a few exceptions:
Power Objects - DxDesigner symbols that contain a NETNAME attribute are identified as and translated into power objects in Altium Designer.
Ports - similar to power objects, a symbol with an attached attribute represents it as a port. DxDesigner symbols that contain an IN, OUT, or BI attribute are identified and translated into Input, Output, or Bidirectional ports respectively.
Signal - symbols that contain a SIGNAL attribute are identified as and translated into hidden power pins.
Reference Designator - the REFDES attribute attached in the DxDesigner symbol usually has the format of: REFDES = R? When it is placed into a sheet, the user will specify the REFDES of the component in the sheet i.e. REFDES = R21.
Other common design objects translate as follows:
DxDesigner wire segments and busses translate to wires and busses respectively.
A wire or bus segment in DxDesigner can have a label attached to it. This is translated into a net label. Net label strings in DxDesigner with the following format D[0:8] are replaced with the following format D[0..8] .
Composite symbol types are identified and translated as Altium Designer sheet symbols. The symbol pin is translated as sheet entries and the sheet symbol file name will point to the list of schematic sheets that matches the symbol file prefix.
#### Schematic Library File Translation
DxDesigner symbol library files translate as follows: symbol files ( `Name.N` ) translate to Altium Designer library files ( `*.SchLib` ). Each symbol file will be imported into a single Altium Designer library file. Once translated, files are grouped into the Altium Designer PCB project ( `*.PrjPCB` ) that is automatically created.
#### Schematic Symbol Translation
**Component Name** - the following table describes how the DxDesigner symbol translates to the Altium Designer component:
| DxDesigner Symbol | Altium Designer Component |
|---|---|
| Symbol file name. For example, if the symbol file name is cap.1, the component name will be cap.1. The exception is for the hetero symbols that will be described later. | Component name |
| REFDES attribute | Designator |
| Use from the DEVICE attribute | Comment |
| Any other symbol attribute | Parameters |
**Pin Type** - the following table maps the PINTYPE attribute from DxDesigner to Altium Designer:
| DxDesigner Pin Type Attribute Value | Altium Designer Pin Type |
|---|---|
| BI | IO |
| TRI | HiZ |
| ANALOG | Passive |
| OCL | Open Collector |
| OEM | Open Emitter |
**Graphical Objects** - most objects have a direct translation from DXDesigner to Altium Designer. Boxes (as defined as lower left and upper right corners) translate to four-point polygons.
**Multiple-part symbols** - the PARTS attribute attached to the symbol indicates the number of parts this symbol represents and translates to the number sub-parts in Altium Designer.
**Annotate Symbol Type** - DxDesigner categorizes the symbol into four types: composite, pin, annotate, and module. The most common use of symbols in DxDesigner is for sheet borders and graphical annotation. Because of this reason, such symbols are translated in Altium Designer components with a TYPE = Graphical.
**Heterogeneous Symbols** - heterogeneous symbols in DxDesigner are any group of symbols that have the same HETERO attribute. When symbols are grouped under one HETERO type, they represent one device. Altium Designer translates these symbols to multiple parts or display modes under one component depending on the heterogeneous type. There are three distinct types:
 
 
H
E
T
E
R
O
 
T
Y
P
E
 
1
-
 
d
i
f
f
e
r
e
n
t
 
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
i
n
 
t
h
e
 
s
a
m
e
 
d
e
v
i
c
e
.
 
T
h
e
 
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
t
t
r
i
b
u
t
e
 
a
s
s
i
g
n
e
d
 
t
o
 
t
h
i
s
 
t
y
p
e
 
f
o
l
l
o
w
s
 
t
h
e
 
f
o
r
m
a
t
:
 
H
E
T
E
R
O
 
=
 
s
y
m
1
,
 
s
y
m
2
,
 
[
s
y
m
3
]
.
 
 
H
E
T
E
R
O
 
T
Y
P
E
 
2
 
-
 
d
i
f
f
e
r
e
n
t
 
g
a
t
e
s
 
w
i
t
h
i
n
 
t
h
e
 
s
a
m
e
 
d
e
v
i
c
e
.
 
T
h
e
 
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
t
t
r
i
b
u
t
e
 
a
s
s
i
g
n
e
d
 
t
o
 
t
h
i
s
 
t
y
p
e
 
f
o
l
l
o
w
s
 
t
h
e
 
f
o
r
m
a
t
:
 
H
E
T
E
R
O
 
=
 
s
y
m
,
 
(
s
y
m
P
)
 
w
h
e
r
e
 
P
 
=
 
P
A
R
T
S
 
n
u
m
b
e
r
.
 
 
H
E
T
E
R
O
 
T
Y
P
E
 
3
 
-
 
t
h
i
s
 
i
s
 
a
 
s
p
l
i
t
 
I
C
.
 
T
h
e
 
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
t
t
r
i
b
u
t
e
 
a
s
s
i
g
n
e
d
 
t
o
 
t
h
i
s
 
t
y
p
e
 
f
o
l
l
o
w
s
 
t
h
e
 
f
o
r
m
a
t
:
 
H
E
T
E
R
O
 
=
 
(
i
c
s
y
m
n
a
m
e
)
,
 
(
i
c
s
y
m
n
a
m
e
)
.
 
T
h
e
 
m
a
i
n
 
d
i
f
f
e
r
e
n
c
e
 
b
e
t
w
e
e
n
 
t
h
i
s
 
t
y
p
e
 
a
n
d
 
H
E
T
E
R
O
 
T
Y
P
E
 
1
 
i
s
 
o
n
l
y
 
t
h
e
 
c
o
n
t
e
x
t
 
u
s
e
d
 
b
y
 
D
x
D
e
s
i
g
n
e
r
 
r
e
l
a
t
e
d
 
t
o
 
I
C
s
.
### Working with Documents in Altium Designer
In Altium Designer, the logical design area begins with a document, and for each document there is a file stored on the hard drive. This means that for each Altium Designer schematic sheet (page) there is a file. There can also be multiple design documents of varying types, depending on the nature of the design you are working on. Getting started, most DxDesigner users will be interested in the schematic and PCB document types as these are the files that their designs will be translated to.
### The Schematic Symbol is the Part
In DxDesigner, a symbol block type is the logical entity that is described graphically by attributes, pins and various properties. As block types are placed in a schematic design, DxDesigner maintains the identity of the part for back annotation, net listing, bills of materials, and so forth. At the very minimum, a part requires a part name, a part reference prefix, and a name of a PCB footprint.
In Altium Designer, the logical symbol is assumed to be the essential starting point of a component. It can be initially defined at minimum as a name in a schematic library to which pins and any graphical symbols or alternative display options needed for implementation may be added. This flexibility allows a component to be represented in different ways during the design and capture process. This may not only be as a logical symbol on the schematic, but also be a footprint on the PCB or even as a SPICE definition for simulation.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.