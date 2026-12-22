# Exporting a Design to PADS Logic

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/pads-logic-export_

Altium Designer includes a software extension for exporting design project schematics to a format of Siemens EDA ® PADS™ Logic 5.0. The PADS Logic Exporter extension creates outputs compatible with PADS Logic 5.0 using a text file format, which should also be supported by future versions of PADS.
To access the PADS Logic Exporter in Altium Designer, the **PADS Logic Exporter** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
Altium Designer also offers a PADS Logic *Importer* . For more information, refer to the [Importing a Design from PADS Logic & PADS Layout](/documentation/altium-designer/design-tools-interfacing/pads-logic-import) page.
## Using the Exporter
To use the export functionality:
1. Make a schematic the active document **.**
2. Choose the **File » Export » PADS Logic 5.0** command from the main menus. If the command is not available in the menus, it means the exporter is not installed. In this situation, select **Add Exporter** from the **Export** menu to switch to the **Extensions and Updates** view and follow the instructions detailed previously on this page to install the extension.
3. In the dialog that opens, specify the name and where you want the exported PADS file to be saved.
4. In the *Export settings* dialog that opens, choose between exporting the entire project (all sheets) or only the selected (active) sheet.
5. Another dialog will open to confirm a successful export. The exported txt file is then available in the nominated location.
The exporter may also produce a corresponding log file ( `[project_name].log` ) if schematic export errors are encountered. Note that a `Warning! xxx not connected!` log entry (where `xxx` is a component/pin name) indicates that the component pin is connected *directly* to another component pin or net, rather than connected via an intervening Wire object.
### Export Restrictions
The extension does not support harness export because PADS does not have a compatible entity.
Multi-level hierarchies are not supported because PADS only allows one level.
All exported pins will have the same length regardless of source data. Pins have a parametrized length in Altium Designer, while PADS pins are standalone objects whose lengths are defined as graphics coordinates.
Since PADS does not support junction points over buses, a T connection for two buses is not compatible. Only single nets are supported.
Repeat modifiers in sheet symbols are not supported because PADS does not have a compatible entity.
Ports set directly to buses are not compatible, however, ports set to corresponding nets will be exported.

Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.