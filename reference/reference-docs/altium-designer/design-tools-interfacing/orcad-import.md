# Importing a Design from OrCAD

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/orcad-import_

Altium Designer includes a range of design file export options that allow native design files and data to be transferred to OrCAD ® design software. The exported files relate to schematic-based data, and apply to both older legacy (DOS) systems and more recent OrCAD programs.
The OrCAD design file exporter is accessed through Altium Designer's **Export** menu ( **File » Export** ), where the available range of export options is relative to the currently active design file.
To access OrCAD export capabilities in Altium Designer, the **OrCAD** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
## Export OrCAD Capture Schematic
To convert an Altium Designer Schematic document ( `*.SchDoc` ) to a binary OrCAD Capture ™ schematic file ( `*.dsn` ), use the **File » Export » Orcad v7 Capture Design** command when a schematic is the currently active document in Altium Designer. The exported file’s target name and folder can be specified in the dialog that opens.
An OrCAD schematic document may also be exported as part of an Altium Designer [Output Job](/documentation/altium-designer/preparing-for-manufacture/output-jobs) by adding the **Orcad v7 Capture Design (AutoSCH)** generator to the Output Job's **Export Outputs** category ( **Add New Export Output** ).
## Export OrCAD Capture Schematic Library
To convert an Altium Designer Schematic Library document ( `*.SchLib` ) to an OrCAD Capture Schematic Library file ( `*.olb` ), select the **File » Export » Orcad Capture Schematic library** command when a schematic library is the currently active document in Altium Designer. The exported file’s target name and folder can be specified in the browser dialog that opens.
## Export OrCAD SDT Schematic
To convert an Altium Designer Schematic document ( `*.SchDoc` ) to an OrCAD SDT ™ file ( `*.sch` ), select the **File » Export » Orcad SDT Schematic** command when a schematic design is the currently active document in Altium Designer. The exported file’s target name and folder can be specified in the browser dialog that opens. The exported schematic applies to legacy OrCAD products such as OrCAD SDT ™ , PC2 ™ and 386+ ™ .
## Export OrCAD Netlist
To generate and export an OrCAD-compatible netlist ( `*.net` ) from an Altium Designer Schematic document ( `*.SchDoc` ), select the **File » Export » Netlist Schematic** command when a schematic design is the currently active document in Altium Designer. Specify the exported file’s target name and folder in the browser dialog that opens.
In the *Export NetList* dialog that opens, select a **Scope** option to specify netlist generation for all available project schematics or only the current active schematic. Use the **NetList format** drop-down to select **OrCad/PCB2 netlist** .
An OrCAD Netlist may also be exported as part of an Altium Designer [Output Job](/documentation/altium-designer/preparing-for-manufacture/output-jobs) by adding the **OrCad/PCB2** generator to the Output Job's **Netlist Outputs** category ( **Add New Netlist Output** ).
As an alternative to *exporting* an OrCAD compatible netlist, the file can be generated and added to the current Altium Designer project via the **Design » Netlist For Project** or **Design » Netlist For Document** commands. In the same way as outlined above, use the **Netlist for Project** or **Netlist for Document** command to specify the scope of the schematic netlist generation, and the **OrCad/PCB2** sub-command to determine the file format.
For more information about creating a netlist, refer to the [Interfacing to Other Design Tools](/documentation/altium-designer/design-tools-interfacing#creating_a_netlist) page.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.