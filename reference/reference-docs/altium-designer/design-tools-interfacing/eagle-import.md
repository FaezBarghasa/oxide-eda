# Importing a Design from EAGLE

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/eagle-import_

Altium Designer provides an importer for Autodesk® EAGLE™ (Easily Applicable Graphical Layout Editor) design files and libraries ( `*.sch` , `*.brd` , `*.lbr` ).
To access EAGLE import capabilities in Altium Designer, the **EAGLE** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
For information regarding Migrating from Autodesk EAGLE to Altium Designer, click [here](https://resources.altium.com/p/migrating-autodesk-eagletm-altium-designerr) .
## Version Support
The EAGLE Importer can import XML-format EAGLE design files saved with EAGLE versions 6.4 through 9.4. These are XML-format in nature; EAGLE binary-format design files cannot be imported directly using the EAGLE Importer. For these older, binary version design files, it is advised to save them in this later (XML) format through your EAGLE software before attempting to import into the software.
## Accessing and Running the EAGLE Importer
Import is performed using the [Import Wizard](/documentation/altium-designer/design-tools-interfacing#import_wizard) ( **File » Import Wizard** ). Select the `EAGLE Projects and Designs` entry to access to the *EAGLE Import Wizard* then click **Next** .
[![Access the EAGLE Import Wizard through the Import Wizard dialog.](../../../reference-pics/ImportedWizard.webp)](../../../reference-pics/ImportedWizard.webp) Access the *EAGLE Import Wizard* through the *Import Wizard* dialog.
The *EAGLE Import Wizard* will guide you through the steps involved when importing the files including:
Specifying which EAGLE design archives ( *.BRD , *.SCH ) to include in the process.
Specifying which EAGLE library files ( *.LBR ) to include in the process.
Setting options to control the reports manager.
Setting options related to project structure.
Specifying the location of the output directory in which to import the files
Schematic hierarchy is supported.
You have full control over where the generated Altium Designer project(s) and associated documents will be be located by specifying an output directory.
The proposed output structure is also displayed so you can see exactly what you will be getting with the import. If all is as required, proceed with the import by clicking **Next** . If you need to change anything, click the **Back** button. If you want to cancel out of the import, click **Cancel** .
![](../../../reference-pics/Eagle_DesignFiles1_AD20_2.webp?s329114d1750760327241)
Specify which EAGLE design files and/or libraries are to be imported and other options as required.
Check the output directory and proposed structure, before proceeding with the import process.
The **Reporting Options** page of the importer is used to review and edit the layer mapping for each Eagle PCB. Default mapping is provided to build the layer mapping for each PCB. Layer mapping can be customized for each of your designs to be imported.
The **Eagle Layer Name,** **Eagle Layer Type** , **Altium Layer Type** , and **Altium Layer Name** are listed in the grid region. Click on the ![](../../../reference-pics/Filtericon_AD20.webp) icon on the right-hand side of each region to filter the displayed list of that region.
If desired, you can edit the layer mapping for any or all Eagle Import PCB designs or library files on this page of the *Wizard* . To group by a column, drag the column header into the area at the top of the table specified.
Right-clicking in the grid region provides a sub-menu where you can:
**Load Mapping from file** - select to open a dialog to select and load the desired mapping files.
**Save Mapping to file** - select to open a dialog to name the file and choose the path in which you want to save the layer mapping.
On the **Output Projects** page of the importer, the **Schematic settings** become available only if you attach a `.sch` file on the **Importing EAGLE Design Files** page. The **PCB settings** on the **Output Projects** page is only available when a `.brd` file is attached on the **Importing EAGLE Design Files** page. These files determine which options can be toggled. The options include choosing to log all errors, warning, and events. For `.brd` files, you may choose to generate PCB settings through a 3D body and by layers. Schematics settings options allow you to choose aspects of the files to recognize, hide and ignore. **Library settings** options allow you to choose to add the libraries being imported to the PCB project if one exists or to not add the libraries.
By default, the output directory will target the location of the original source EAGLE design/library files.
![](../../../reference-pics/Eagle_Executing_AD20_2.webp?s50468d1750760351645)
Once the import process completes, click **Finish** in the *Import Wizard* dialog to close it. The results of the import can be seen in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) and can be summarized as follows:
An Altium Designer PCB Project ( *.PrjPcb ) is created per EAGLE .sch , .brd and .lbr involved in the import.
An EAGLE schematic design archive ( *.sch ) is imported into an Altium Designer Schematic document ( *.SchDoc ).
An EAGLE PCB design archive ( *.brd ) is imported into an Altium Designer PCB document ( *.PcbDoc ).
An EAGLE library ( *.lbr ) is imported as Altium Designer Schematic Library ( *.SchLib ) and PCB Library ( *.PcbLib ) documents. In addition, an integrated Library ( *.IntLib ) is compiled based on these source libraries.
A Log file ( *.log ) is generated for each imported file, which shows the results of analysis on the original EAGLE file, as well as any errors and warnings (if enabled for inclusion).
**Import Wizard - EAGLE Projects and Designs**
## EAGLE Projects and Designs
[![](../../../reference-pics/Eagle_Importer_21_3.webp)](../../../reference-pics/Eagle_Importer_21_3.webp)
**Importing EAGLE Design Files**
[![](../../../reference-pics/Eagle2_AD181.webp)](../../../reference-pics/Eagle2_AD181.webp)
Click **Add** to choose which EAGLE design archives (BRD and/or SCH) to include in the process. You can delete a selected file by clicking **Remove** .
**Importing EAGLE Library Files**
[![](../../../reference-pics/Eagle3_AD181.webp)](../../../reference-pics/Eagle3_AD181.webp)
Click **Add** to choose which EAGLE library files (LBR) to include in the process. You can delete a selected file by clicking **Remove** .
A progress window will open and close quickly before the next page of the Wizard appears.
**Reporting Options**
[![](../../../reference-pics/ImportWizard_EagleImportWizard_ReportingOptionsMapping_AD20.webp)](../../../reference-pics/ImportWizard_EagleImportWizard_ReportingOptionsMapping_AD20.webp)
Use the **Reporting Options** page to control the reports manager.
**Output Projects**
[![](../../../reference-pics/ImportWizard_EagleImportWizard_ReportingOptions_AD20.webp)](../../../reference-pics/ImportWizard_EagleImportWizard_ReportingOptions_AD20.webp)
Use the **Output Projects** page to review the output project structure and specify the output directory to import the files.
Most of this dialog's options/controls are straightforward and require no further explanation. Those that do are described below.
**Executing Import Process**
![](../../../reference-pics/Eagle5_AD181_2.webp?s67238d1750760376264)
You have full control over where the generated Altium Designer project(s) and associated documents are to be located by specifying the **Output Directory** . Use the Browse Folder icon to search for and select the desired location for the output.
By default, the output directory will target the location of the original source EAGLE design/library files.
The proposed **Output Structure** is also displayed so you can see exactly the files and structure tree that will be generated. If everything is correct, proceed with the import by clicking **Next** .
**Executing Import Process**
![](../../../reference-pics/Eagle6_AD181_2.webp?s54884d1750760394373)
The **Executing Import Process** page displays the document that is currently being processed with a green bar to show the progress of the import.
**Closing the Wizard**
[![](../../../reference-pics/Eagle7_AD181.webp)](../../../reference-pics/Eagle7_AD181.webp)
The EAGLE Import Wizard has completed. Click **Finish** to close the Wizard.
**Imported EAGLE files:**
The result of the import can be seen in the *Projects* panel and can be summarized as follows:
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
 
I
f
 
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
 
i
n
 
y
o
u
r
 
E
A
G
L
E
 
d
e
s
i
g
n
s
 
a
r
e
 
n
a
m
e
d
 
u
s
i
n
g
 
t
h
e
 
f
o
r
m
a
t
 
P
+
?
,
 
a
c
c
e
p
t
i
n
g
 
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
e
t
t
i
n
g
 
f
o
r
 
t
h
e
 
r
e
c
o
g
n
i
t
i
o
n
 
o
f
 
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
 
(
w
i
t
h
 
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
 
s
e
t
 
t
o
 
P
O
R
T
?
;
P
+
?
)
 
w
i
l
l
 
r
e
s
u
l
t
 
i
n
 
t
h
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
 
b
e
i
n
g
 
i
n
c
o
r
r
e
c
t
l
y
 
t
r
a
n
s
l
a
t
e
d
 
a
s
 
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
,
 
l
e
a
d
i
n
g
 
t
o
 
s
h
o
r
t
s
 
i
n
 
t
h
e
 
c
i
r
c
u
i
t
r
y
.
 
I
n
 
s
u
c
h
 
a
 
c
a
s
e
,
 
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
 
s
e
t
t
i
n
g
 
t
o
 
"
P
O
R
T
?
"
.
## Post-Import Considerations
After importing EAGLE design files, it is fairly common to possibly require to change a few things. The following is an example of a post-import procedure that might be done. This is by no means an exhaustive, or even mandatory requirement, but more of a thought-provoking aid for possible items to consider post-import.
When schematic and PCB files are present and imported into separate projects, move (or copy) the imported design files into a single Altium Designer PCB project.
Check component links (again, when both schematic source and PCB board have been imported). From the imported PCB for the design, use the **Project » Component Links** command. Use the subsequent [Edit Component Links dialog](/documentation/altium-designer/sch-pcb/keeping-synchronized#Manually_Linking_Components) to match (link) schematic and PCB components.
Check the Design Rules using the [PCB Rules and Constraints Editor dialog](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) ( **Design » Rules** ) fixing any that are not quite targeting the intended objects, and simplifying where ever possible (especially [Clearance](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) and [Width](/documentation/altium-designer/pcb/design-rule-types/routing#width) rules).
;If not already present on import, make a PCB Library from the PCB design ( **Design » Make PCB Library** ), fix any parts as needed according to the required standards for your company, and also add [3D models](/documentation/altium-designer/the-advantage-of-3d-in-ecad-mcad-integration-ad) .
Update the PCB Design from the update PCB Library (if applicable).
Run a DRC ( **Tools » Design Rule Check** ) using the [Design Rule Checker dialog](/documentation/altium-designer/pcb/drc/setting-up-running#CTD) and fix any errors.
Clean up any imported polygons into larger pours with associated rules.
Add a keepout boundary to the board.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.