# Importing a Design from LTspice

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/ltspice-import_

Simulation designs saved from [LTspice ®](https://www.analog.com/en/design-center/design-tools-and-calculators/ltspice-simulator.html) are able to be imported into Altium Designer with the *LTSpice Import Wizard* .
To access LTspice file import capabilities in Altium Designer, the **LTSpice Importer** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
Invoke the wizard with the **File » Import Wizard** menu command, select **LTSpice Design Files** as the file type option, and then complete the subsequent wizard steps.
[![Select LTSpice Design Files in the Import Wizard to import LTspice files.](../../../reference-pics/Dlg_ImportWizard_Select_LTspice_AD22.webp)](../../../reference-pics/Dlg_ImportWizard_Select_LTspice_AD22.webp)
Select **LTSpice Design Files** in the *Import Wizard* to import LTspice files.
Component symbol files referenced by the LTspice design file ( `*.asc` ) are automatically added as library files, and in turn, the simulation models referenced within the component library files are also added to the import.
The import process results in an Altium Designer PCB project that also includes a Schematic Library containing the design's components and a set of generated simulation models in the general `*.mdl` format. LTspice Voltage Sources are imported as an equivalent Altium Designer Simulation Stimulus type.
[![](../../../reference-pics/LTSpice_DesignImport.webp?s84988d1750765542255)](../../../reference-pics/LTSpice_DesignImport.webp?s84988d1750765542255)
**Library and Model files**
The successful import of an LTspice design relies on the availability of the design's component library data files, such as the supporting component symbol files ( *.asy ) and simulation model files ( *.sub or *.lib , etc). All the required files should exist in the same source folder as the LTspice design file ( *.asc ) that is being imported.
Contrary to the above, if the LTspice application has been installed on the PC that hosts Altium Designer, then the library files will automatically be detected in the LTSpice installation and added to the import process.
Note that the Import Wizard also supports importing LTspice component library files ( *.asy ) only, without the need for a corresponding design file ( *.asc ).
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.