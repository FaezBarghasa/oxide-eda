# Exporting a Design to Ansoft Neutral Format

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/ansoft-neutral-export_

Altium Designer provides an exporter to export your PCB layouts to the Ansoft™ Neutral file format.
Ansoft was acquired by ANSYS™ and, therefore, the Ansoft Neutral file format is known as the ANSYS Neutral file format after that time
## Version Support
Altium Designer's *Ansoft Exporter* exports into version 4.0 Ansoft/ANSYS Neutral file format.
## Accessing and Running the Ansoft Exporter
To access Ansoft Neutral file export capabilities in Altium Designer, the **Ansoft** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
The AnsoftTo access this feature, choose the **File » Export » Ansoft Neutral** command from the PCB editor's main menus. In the dialog that opens, specify where and under what name the file is to be stored. By default, the file will be named using the PCB document name and stored in the same folder as the parent project.
The Ansoft exporter extracts component value parameters from the components on the project's schematics. Open the entire project rather than just the board for the exporter to access these parameters.
With name and location specified as required, click **Save** . The *Ansoft Export* dialog opens. Configure the options relating to component naming then click **OK** to proceed with the export. Once the export has completed, a dialog will open to confirm; click **OK** in this dialog.
![The Ansoft Export dialog](../../../reference-pics/AnsoftExport.webp?s3562d1796253330719) The *Ansoft Export* dialog
## Importing to Ansoft/ANSYS Tools
After the PCB design is exported, you can import the design into the required Ansoft/ANSYS tool. These include:
ANSYS™ SIwave™ (which can also import data generated from Altium Designer in ODB++ format).
ANSYS™ HFSS™
Ansoft™ DesignerSI™
Ansoft™ HFSS™
### Notes on Supported Layers and Objects
All appropriate Altium Designer PCB layers and objects are exported to the file, with the following exceptions:
All enabled copper, power plane, mechanical and overlay layers are exported.
Layer-stack details, including copper thickness and dielectric properties (material, thickness and dielectric constant) are exported.
Text strings are exported as objects rather strings, ensuring that their shapes are accurately represented in the ANF file, regardless of the font used in Altium Designer.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.