# Importing a Design from Allegro

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/allegro-import_

To support the need to load and work with Cadence ® Allegro ™ Design files, Altium Designer’s [Import Wizard](/documentation/altium-designer/design-tools-interfacing#import_wizard) includes the capability to import Allegro PCB designs in binary ( `*.brd` - check the import prerequisites ), ASCII ( `*.alg` ) forms (which are translated to Altium Designer PCB files ( `*.PcbDoc` )), and Allegro footprint files ( `*.dra` ) (which are translated into Altium Designer PCB library files ( `*.PcbLib` ).
The Allegro PCB files (up to version 17.4) are translated to Altium Designer PCB files by the Wizard’s Allegro importer, which is included as an Altium Designer platform extension.
To access Allegro import capabilities in Altium Designer, the **Allegro** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
## Import Prerequisites
The Altium Designer Import Wizard can directly import Allegro ASCII format PCB files ( `*.alg` ). To import a binary Allegro PCB ( `*.brd` ) or footprint ( `*.dra` ) file, the file must be translated from binary to ASCII. The binary-to-ASCII translation is performed by the Cadence utility called Extracta, a configurable command-line utility that is capable of extracting and translating data from the binary PCB file, with the extraction process controlled by a Command file that details the data required to be extracted. Learn [more about Extracta](https://community.cadence.com/cadence_blogs_8/b/pcb/posts/extracting-layout-data) .
### Supported Binary File Versions
Extracta will only extract data from Allegro binary PCB ( `*.brd` ) and footprint ( `*.dra` ) files whose version is the same as, or lower, than the version of Extracta being used. To check the version of Extracta, open a Windows Command prompt and enter `Extracta -version` .
Note: If this command fails it may be that Extracta.exe does not have the correct Windows Path defined, refer to this [Altium Knowledge Base article](https://www.altium.com/documentation/knowledge-base/altium-designer/import-allegro-files-to-altium) for detailed information on configuring the Path System Environment Variable for Extracta.
### Importing When Allegro is On the Same PC as Altium Designer
If Altium Designer is installed on the same PC as Cadence Allegro, the extraction process can be handled automatically by the Altium Designer *Import Wizard* . The process of running the Wizard is outlined below . Note that the Wizard also performs file version checking, Allegro files up to 17.4 are currently supported by the Wizard.
### Importing When Allegro is Not on the Same PC as Altium Designer
If Extracta.exe is not installed on the same PC as Altium Designer, you can manually run the extraction process on the PC where the Extracta utility is installed. Altium Designer runs the extraction process using the `Allegro2Altium.bat` file.
To manually extract the ASCII board data:
1. Copy the `Allegro2Altium.bat` file from the `<Altium_Designer_Installation_Folder>\System` folder to a known location on the PC that has Allegro installed.
2. Copy the Allegro binary ( `*.brd` or `*.dra` ) file that you want to convert, into the same folder.
3. Launch a Windows Command Prompt and use the `cd` command to get into the folder that contains the copied files. Example: `cd C:\Documents\Files\Test`
4. Once in the right directory, run the Altium batch file using the `Allegro2Altium` command. For example: `Allegro2Altium your_file.brd` or `Allegro2Altium your_file.dra` where `your_file.brd` or `your_file.dra` is the name of the binary file you want to convert. Surround the filename with double quotes if the filename contains spaces, for example `Allegro2Altium "your file.brd"` .
5. The process will create an ASCII file ( `your_file.brd.alg` or `your_file.dra.alg` ) in the folder. Copy this ASCII board file back to the PC where it can be imported into Altium Designer using the *Import Wizard* .
[![The ASCII Allegro design conversion process is controlled by the special Allegro2Altium batch file.](../../../reference-pics/AllegroExtractTool_AD26.webp?s206258d1782880975139)](../../../reference-pics/AllegroExtractTool_AD26.webp?s206258d1782880975139) The ASCII Allegro design conversion process is controlled by the special `Allegro2Altium` batch file.
In a standard Allegro installation, the proprietary `extracta.exe` translation program is added as a system environment path and is therefore accessible from all locations. The `Allegro2Altium` batch file and the pending conversion process will fail if this program cannot be accessed. Refer to the [Altium Knowledge Base article](https://www.altium.com/documentation/knowledge-base/altium-designer/import-allegro-files-to-altium) for detailed information on configuring the Path System Environment Variable for Extracta if the program cannot be accessed.
## Accessing and Running the Importer
The Allegro PCB design file importer is available through Altium Designer's *Import Wizard* ( **File » Import Wizard** ), where the option is selected in the wizard's **Select Type of Files to Import** page – choose the **Allegro Design Files** option.
When adding files to the import file list, use the file browser's filter drop-down menu to choose between binary ( `*.brd` ) or ASCII ( `*.alg` ) Allegro files.
![Select either binary or ASCII Allegro design files for import. Allegro must be installed on the local machine to import binary Allegro files (*.brd).](../../../reference-pics/AllegroImportWizard_4_2.webp?s32390d1750846195477) Select either binary or ASCII Allegro design files for import. Allegro must be installed on the local machine to import binary Allegro files ( `*.brd` ).
If you attempt to import a binary Allegro Design File ( `*.brd` ) using the Import Wizard and you do not have Allegro installed locally, the import process is suspended and a warning dialog is displayed. In this case, import an ASCII version of the design file that has been created through the Allegro ASCII file extraction process (as outlined above).
[![](../../../reference-pics/AD-ImportWizard_AllegroNotInstalled_AD21.webp?VersionId=.i95OvZ4sx_jEwnTapGnPrRp5Rgwjn4K)](../../../reference-pics/AD-ImportWizard_AllegroNotInstalled_AD21.webp?VersionId=.i95OvZ4sx_jEwnTapGnPrRp5Rgwjn4K)
To complete the file import and translation process, follow through the remaining pages of the Import Wizard to customize and finish the conversion of the Allegro Design Files into Altium Designer design files.
Note that the Import Wizard offers a default Layer Mapping setup, which can be modified and saved as a
*.ini
file. The mapping is used by the Import Wizard to build the layer mapping for each PCB in the imported design, so during the import of several PCB files, a saved mapping configuration file can be loaded and applied to individual (or all) PCB files.
**Import Wizard - Allegro Design Files**
## Allegro Design Files
[![](../../../reference-pics/Allegro_Files_21_3.webp?VersionId=ayCghZkhC4hYfir50JRpGV6HlIm0Gfc9)](../../../reference-pics/Allegro_Files_21_3.webp?VersionId=ayCghZkhC4hYfir50JRpGV6HlIm0Gfc9)
The **Import Wizard** handles both Allegro PCB Design files ( `*.brd` ) and Allegro ASCII Extract files ( `*.alg` ). To translate Allegro PCB Design files ( `*.brd` ), you must have a licensed installation of the appropriate version of the Allegro PCB Editor (the Import Wizard supports up to version 17.4). Learn more about [Allegro Import](/documentation/altium-designer/design-tools-interfacing/allegro-import) .
**Selecting the Design Files to Import**
[![](../../../reference-pics/Allegro2_AD181.webp?VersionId=.6ug7zpKgHAKNqRvbxFwc0nzo1gOnI2Q)](../../../reference-pics/Allegro2_AD181.webp?VersionId=.6ug7zpKgHAKNqRvbxFwc0nzo1gOnI2Q)
Click **Add** to choose which Allegro design files to import. You can delete a selected file by clicking **Remove** .
**Selecting the Constraint Files to Import**
[![](../../../reference-pics/ImportWizard_AllegroConstraintsFiles_AD20.webp?VersionId=_4kC24p0Ba.TNMqWTLotOD5wdmAnJPTX)](../../../reference-pics/ImportWizard_AllegroConstraintsFiles_AD20.webp?VersionId=_4kC24p0Ba.TNMqWTLotOD5wdmAnJPTX)
Click **Add** to choose which Allegro *.DCFX constraint files to import. You can delete a selected file by clicking **Remove** .
Note that the constraint file(s) include the board design rules, so must be included to correctly import the board(s). Constraint files can be exported from the Allegro Constraint Manager.
**Selecting the Footprint Files to Import**
[![](../../../reference-pics/AnalyzingFiles_Allegro1.webp?VersionId=8ZjnBczzRVcGUz6oCVyILAdtXK8chCBt)](../../../reference-pics/AnalyzingFiles_Allegro1.webp?VersionId=8ZjnBczzRVcGUz6oCVyILAdtXK8chCBt)
Click **Add** to choose which Allegro footprint files ( `*.dra` ) to import. You can delete a selected file by clicking **Remove** .
**Setting the Reporting Options**
[![](../../../reference-pics/AllegroImportWizard_ReportingOptions_AD20.webp?VersionId=nyK1ZO8Xbw5x6GRxrQGGcFg1x6_jFftA)](../../../reference-pics/AllegroImportWizard_ReportingOptions_AD20.webp?VersionId=nyK1ZO8Xbw5x6GRxrQGGcFg1x6_jFftA)
Use the **Reporting Options** page to set up general log reporting options. A Log Report in ASCII file format ( `*.LOG` ) is generated for each translated Allegro PCB file. This log is saved in the \Imported subfolder of your original Allegro files. Open the Log Report after translation in a text editor to examine the details.
Under **General Settings** , enable the desired option(s).
**Setting PCB Specific Options**
[![](../../../reference-pics/Dlg_ImportWizard_Allegro_CurrentPCBLayerMappings_AD24_6.webp?VersionId=TpQxElAVrH.a2q7dtAlTdoFhJn2pDiW2)](../../../reference-pics/Dlg_ImportWizard_Allegro_CurrentPCBLayerMappings_AD24_6.webp?VersionId=TpQxElAVrH.a2q7dtAlTdoFhJn2pDiW2)
This page of the Wizard is used to specify options specific to the PCB import process.
Select the desired **Polygon Connect Options** : either **Use direct connect for default polygon connect style** or **Use relief connect for default polygon connect style** .
Select the **Plane Connect Options** : either **Use direct connect for default plane connect style** or **Use relief connect for default plane connect style** .
Enable the **Import Auto-Generated Copper Pour Cutouts** option in the **Import Auto-Generated Objects Options** region to import the voids that are auto-generated in the Allegro PCB Editor as cutouts when the file is translated.
Enable the **Optimize Clearance Rules** option to use optimization for the clearance rules.
Enable the **Force signal layers** option to import plane layers as signal layers.
**Editing the Layer Mapping**
[![](../../../reference-pics/AllegroImportWizard_EditLayerMapping_AD20.webp?VersionId=KJ50r6SXfz1YAvuh00VmpXuPXd2O_mZm)](../../../reference-pics/AllegroImportWizard_EditLayerMapping_AD20.webp?VersionId=KJ50r6SXfz1YAvuh00VmpXuPXd2O_mZm)
This page of the Wizard is used to review and edit the layer mapping for each Allegro PCB. Default mapping is provided by the Wizard to build the layer mapping for each PCB. Layer mapping can be customized for each of your designs to be imported. You may wish to import multiple Allegro PCB designs and map the same Allegro layer to the same Altium Designer layer. You can set your layer mapping once and use this layer mapping for all of your files to be imported. The advantage of importing in this manner is that batch layer management can save time when importing multiple designs. The disadvantage to using this is that Default Layer Mapping is not always intelligent with differing structures in designs, and therefore, some manual changes may be required.
The **Allegro Layer Name,** **Allegro Layer Type** , **Altium Layer Type** , and **Altium Layer Name** are listed in the grid region. Click on the ![](../../../reference-pics/Filtericon_AD20.webp?VersionId=zkDFCRTJXGTP4El4JGWQ4QZR3tm4Ui.G) icon on the right-hand side of each region to filter the displayed list of that region.
If desired, you can edit the layer mapping for any or all Allegro Import PCB designs or library files on this page of the Wizard. To group by a column, drag the column header into the area at the top of the table specified.
Right-clicking in the grid region provides you with a sub-menu where you can:
Load Layer Mapping – select to open the Load Configuration dialog to load the desired mapping files.
Save Layer Mapping – select to open the Choose File to Save Layer Mapping dialog and choose the path in which to save the layer mapping.
**Specifying the Output Directory**
![](../../../reference-pics/ImportWizard_CurrentPCBoptions_AD20_2.webp?s94844d1750846217661)
Use this page of the Wizard to review the output project structure and specify the output directory in which to import the files. Use the **Browse Folder** icon to search for and choose the **Project Output Directory** .
Click **Menu** to access options to edit the project structure:
**Create Project** – click to open the *Create Project* dialog to add a project. ![Use the Create Project dialog to add a new project.](../../../reference-pics/Create_Project_Import_Wizard_AD181.webp?VersionId=eVvkj_LC6.3cEFzIE9I5EbKq2sGiaqVZ)
Use the *Create Project* dialog to add a new project.
Rename Project – click to rename the selected project. This option is available only when a *.PrjPcb file is selected.
Remove Selected Projects – click to remove the selected project from the PCB Projects structure.
Reset Structure to Default – click to reset the PCB Projects structure to the defaults.
Add Designs to Project – click to add a design(s) to the project. This option is available only when a *.PrjPcb file is selected.
**Remove Selected Designs** -​ click to remove the selected design files. Right-clicking in the **PCB Projects** region gives access to the same menus and sub-menus as clicking the **Menu** button.
**Closing the Wizard**
[![](../../../reference-pics/Allegro7_AD181.webp?VersionId=S2NPSP6xIgOnnRikZThfzbH.Dqkmbb0_)](../../../reference-pics/Allegro7_AD181.webp?VersionId=S2NPSP6xIgOnnRikZThfzbH.Dqkmbb0_)
The Allegro Import Wizard has completed. Click **Finish** to close the Wizard.
**Imported Allegro files:**
Allegro files translate as follows:
Allegro Binary PCB Design files ( `*.brd` ) translate to Altium Designer PCB files ( `*.PcbDoc` ).
Allegro ASCII Extract files ( `*.alg` ) translate to Altium Designer PCB files ( `*.PcbDoc` ).
Allegro footprint files ( `*.dra` ) translate to Altium Designer PCB library files ( `*.PcbLib` ).
## Notes
Check out the detailed Knowledgebase article on [importing Allegro files into Altium Designer](https://www.altium.com/documentation/knowledge-base/altium-designer/import-allegro-files-to-altium) .
In Altium Designer, 3D STEP models are stored inside a 3D Body object, which is placed in the PCB footprint.
 
 
L
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
[
C
r
e
a
t
i
n
g
 
a
 
P
C
B
 
F
o
o
t
p
r
i
n
t
 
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
-
l
i
b
r
a
r
i
e
s
/
c
r
e
a
t
i
n
g
-
p
c
b
-
f
o
o
t
p
r
i
n
t
)
 
.
 
 
L
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
[
W
o
r
k
i
n
g
 
w
i
t
h
 
3
D
 
B
o
d
i
e
s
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
p
c
b
/
3
d
-
b
o
d
i
e
s
)
 
a
n
d
 
[
A
d
d
i
t
i
o
n
a
l
 
T
o
o
l
s
 
f
o
r
 
W
o
r
k
i
n
g
 
w
i
t
h
 
3
D
 
B
o
d
i
e
s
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
p
c
b
/
3
d
-
b
o
d
i
e
s
/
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
-
t
o
o
l
s
)
 
.
The Allegro Importer supports importing custom pad stacks defined in an Allegro board design. Import of such a design will create [custom pad shapes](/documentation/altium-designer/pcb/custom-pad-stack#working_with_custom_pad_shapes) in Altium Designer. In addition, where thermal tie legs are defined as part of the custom pad stack in Allegro, these will be imported as [custom thermal relief connections](/documentation/altium-designer/pcb/custom-pad-stack#defining_custom_thermal_reliefs) .
When thermal relief of the orthogonal, diagonal, or full contact type is set in the *Properties* panel for a pad in the Allegro Constraint Manager, these pads are imported into Altium Designer with [custom thermal reliefs](/documentation/altium-designer/pcb/custom-pad-stack#defining_custom_thermal_reliefs) configured accordingly. Note that if the thermal relief width or gap is not set for a pad in the Allegro Constraint Manager, values for the **Conductor Width** and **Air Gap Width** in Altium Designer will be taken from the rules for the minimum line width and pin spacing rule defined in the Allegro design, respectively.
In order to provide consistency with the Allegro design, values of width-related rules are imported to Altium Designer as follows: If a value is absent (or equals zero) in the Allegro design, it inherits the value of the previous range.
 
 
M
i
n
 
N
e
c
k
 
W
i
d
t
h
 
–
>
 
M
i
n
 
W
i
d
t
h
 
 
L
i
n
e
 
M
i
n
 
W
i
d
t
h
 
–
>
 
P
r
e
f
e
r
r
e
d
 
W
i
d
t
h
 
 
L
i
n
e
 
M
a
x
 
W
i
d
t
h
 
–
>
 
M
a
x
 
W
i
d
t
h
When importing an Allegro design, you can import more detailed pad stack information. This enables importing of more accurate pad properties to Altium Designer, aligning them more closely with their equivalents in the originating Allegro design. As part of this ability, different copper shapes on layers when importing an Allegro footprint file are supported. This feature is available when the `Importer.Allegro.ReadPadLayers` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When importing an Allegro design, if a polygon pour is less than 2500 sq.mil in size, its **Remove Islands Less Than** option is automatically disabled.
When importing an Allegro design, the import of padstack-level solder and paste masks for pads (regular and custom shapes, including tented pads) and vias (involving the calculation of expansions and including tented sides) can be supported. Also, when importing an Allegro design with the listed below defined sub-classes on Top or Bottom layers, a component layer pair is created in the generated PCB document to accommodate values from these Top and Bottom layers, with these layers hidden by default with respect to their visibility. Allegro Design Sub-class Altium Component Layer Pair Layers - Components - Comp value **COMPONENT_VALUE_TOP** and **COMPONENT_VALUE_BOTTOM** Layers - Components - Dev type **DEVICE_TYPE_TOP** and **DEVICE_TYPE_BOTTOM** Layers - Components - Tolerance **TOLERANCE_TOP** and **TOLERANCE_BOTTOM** Layers - Components - User part **PART_NUMBER_TOP** and **PART_NUMBER_BOTTOM** This feature is in Open Beta and available when the `Importer.Allegro.AdvancedEngine` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.