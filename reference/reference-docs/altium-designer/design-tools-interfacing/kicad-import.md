# Importing a Design from KiCad

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/kicad-import_

Altium Designer includes the capability to import KiCad ® files through the [Import Wizard](/documentation/altium-designer/design-tools-interfacing#import_wizard) . The *Wizard* is a quick and simple way to convert KiCad design files to Altium Designer files. The *Wizard* takes you through the import process and handles both the schematic and PCB parts of the project, as well as managing the relationship between them.
To access the KiCad importer in Altium Designer, the **KiCad Importer** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
## Using the KiCad Importer
The KiCad design file importer is available through Altium Designer's *Import Wizard* ( **File » Import Wizard** ) by selecting the **KiCad Design Files** option on the **Select Type of Files to Import** page. The *Wizard* provides options for nominating design files (schematic and PCB) and library files, which will be imported as Altium PCB and Schematic documents.
[![](../../../reference-pics/KiCad_Import_20_1.webp)](../../../reference-pics/KiCad_Import_20_1.webp)
The *KiCad Import Wizard* guides you through the steps involved when importing these types of files including:
KiCad pro Files ( *.pro )
KiCad kicad_pro Files ( *.kicad_pro )
KiCad sch Files ( *.sch )
KiCad kicad_sch Files ( *.kicad_sch )
KiCad kicad_pcb Files ( *.kicad_pcb )
KiCad lib Files ( *.lib )
KiCad kicad_sym Files ( *.kicad_sym )
KiCad kicad_mod Files ( *.kicad_mod )
You have full control over where the generated Altium Designer project(s) and associated documents are to be located by specifying an output directory.
The proposed output structure is also displayed so you can see exactly what you will get with the import. If all is as required, proceed with the import by clicking **Next** . If you need to change anything, click the **Back** button. If you want to cancel the import, click **Cancel** .
**Import Wizard - KiCad Design Files**
## KiCad Design Files
[![](../../../reference-pics/ImpWiz_FileType_Kicad_AD21.webp)](../../../reference-pics/ImpWiz_FileType_Kicad_AD21.webp)
**Importing KiCad Design Files**
![](../../../reference-pics/KiCad_Sch_File_20_1_2.webp?s55258d1750764037741)
Click **Add** to choose which KiCad design files to include in the import process. You can delete a selected file by clicking **Remove** .
**Importing KiCad Libraries**
![](../../../reference-pics/KiCad_Lib_File_20_1_2.webp?s56928d1750764091393)
Click **Add** to choose which KiCad library files to include in the import process. You can delete a selected file by clicking **Remove** .
**General Options**
[![](../../../reference-pics/KiCad_Importer_General_Options_20_1.webp)](../../../reference-pics/KiCad_Importer_General_Options_20_1.webp)
Use the **General Options** page to set up general log reporting options.
**Log of Analyzing**
![](../../../reference-pics/KiCad_Log_Analyzing_20_1_2.webp?s43852d1750764151658)
The **Log of Analyzing** page lists any errors/warnings found during the scanning of the KiCad files that are being imported.
**General Import Options**
![](../../../reference-pics/KiCad_General_Options_20_1_2.webp?s47460d1750764229480)
Use this page to review the output project structure and specify the **Output Directory** in which to import the files. Use the **Browse Folder** icon to search for and choose the **Output Directory** .
**Setting the Schematic Import Options**
[![](../../../reference-pics/KiCad_Schematic_Options_20_1.webp)](../../../reference-pics/KiCad_Schematic_Options_20_1.webp)
This page is used to set the import options for your schematic. Check the desired options.
If the KiCad project includes a PCB, there will be additional **PCB Import Options** and **Current Board Layer Mapping** pages displayed. Complete these as required and click **Next** .
Once the above options have been specified, the **Importing Progress** page will display, when the progress bars reach 100% the **KiCad Import Wizard** has been completed. Once the import process completes, click **Finish** in the Wizard to close it. The result of the import can be seen in the [Projects panel](https://www.altium.com/documentation/altium-designer/workspacemanager-pnl-projectsprojects-ad) .
[![](../../../reference-pics/KiCad_Finished_20_1.webp)](../../../reference-pics/KiCad_Finished_20_1.webp)
The *KiCad Import Wizard* has completed. The *Messages* panel opens with any relevant messages. Click **Finish** to close the *Wizard* .
The files will be grouped into an Altium Designer PCB project ( `*.PrjPcb` ) that is automatically created and available in the *Projects* panel.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.