# Streamlining Board Design Documentation with Draftsman

_Source: https://www.altium.com/documentation/altium-designer/draftsman_

Draftsman provides an advanced, yet flexible graphical editing environment for creating design production documents. Based on a dedicated file format and set of drawing tools, the Draftsman drawing system provides an interactive approach to bringing together fabrication and assembly drawings with custom templates, annotations, dimensions, callouts, and notes. It offers automated placement of assembly and fabrication drawings on-demand and includes a wide range of manual drawing tools that can be used to add important details to its multi-page documents.
[![Place drawing views, objects, and automated annotations on single or multi-page Draftsman documents.](../../reference-pics/Draftsman_DrawingEx.webp?VersionId=cLzGugL5kNRsCafax_UGnz3z5F3fPITs)](../../reference-pics/Draftsman_DrawingEx.webp?VersionId=cLzGugL5kNRsCafax_UGnz3z5F3fPITs)
Place drawing views, objects, and automated annotations on single or multi-page Draftsman documents.
To access Draftsman capabilities in Altium Designer, the **Draftsman** software extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
Creating drawings with Draftsman is supported for PCB, multi-board, and harness design projects. This documentation page and its child pages provide information about the general principles of working with Draftsman and the features specific to PCB projects.
For information about Draftsman features specific to multi-board and harness design projects, refer to the following pages:
[Creating a Manufacturing Drawing for a Multi-board Design](/documentation/altium-designer/multi-board-design/manufacturing-drawing)
[Creating a Manufacturing Drawing for a Harness Design](/documentation/altium-designer/harness-design/manufacturing-drawing)
## Setting Up a Draftsman Document
To start creating a drawing, add a new Draftsman document to the PCB project. To do this, right-click the project's entry in the *Projects* panel and select **Add New to Project » Draftsman Document** command from the context menu. The *New Document* dialog opens from where you can select a predefined document template or the **[Default]** option that creates a blank A4 document. After clicking **OK** , a new Draftsman document will appear in the design space.
[![A newly created Draftsman document will be the active document in the design space.](../../reference-pics/Pnl_Projects_AddNewToProject_Draftsman_AD25.webp?s33170d1737972638264)](../../reference-pics/Pnl_Projects_AddNewToProject_Draftsman_AD25.webp?s33170d1737972638264)
A newly created Draftsman document will be the active document in the design space.
Options for a Draftsman document are configured in the *Properties* panel when no object is selected in the design space. The main options for the overall Draftsman document are configured on the **General** tab of the panel:
Grid and snapping options (the **General** region) – configure options of the visible grid and snapping behavior that aids when placing and moving objects on the sheets of the document.
Sourcing options (the **Source** region) – select the source PCB document for the current document, the default design variant, and scale that will be used for newly placed views.
Units and precision (the **Units** region) – select primary/secondary units and precision values for the standard measurements and measurement tolerances in the document.
![Configure options of a Draftsman document in the Properties panel.](../../reference-pics/Pnl_Properties_DocumentOptions_Draftsman_General_Source_Units_AD25_7.webp?s16436d1747403496213)
Configure options of a Draftsman document in the *Properties* panel.
Draftsman documents can include multiple sheets (pages). Sheets can be added to and removed from the current document using the **Tools » Add New Sheet** and **Tools » Remove Sheet** commands from the main menus.
The settings for individual sheets in a Draftsman document can be defined on the **Page Options** tab of the *Properties* panel when no object is selected in the design space. Configure the **Formatting and Size** , as well as **Margins and Zones** for the current sheet. You can select an available **Template** , choose a **Standard** sheet size or define a **Custom** size.
![Configure options of individual sheets on the Page Options tab of the Properties panel.](../../reference-pics/Pnl_Properties_DocumentOptions_Draftsman_PageOptions_AD25_7.webp?s8224d1747401935886)
Configure options of individual sheets on the **Page Options** tab of the *Properties* panel.
Draftsman extracts design data directly from the PCB document. When the PCB data has changed, you can refresh the data in a Draftsman document by selecting the **Tools » Import Changes From <PCBDocumentName>.PcbDoc** command from the main menus.
For more information, refer to the [Setting Up a Draftsman Document](/documentation/altium-designer/draftsman/setting-up) page.
## Placing Drawing Views
Draftsman provides a broad range of drawing views: board assembly view, board fabrication view, board section view, drill drawing view, component view, etc.
To place a drawing view, select a command for the required view type from the **Place** main menu: **Board Assembly View** , **Board Fabrication View** , a command from the **Additional View** menu, or **Layer Stack Legend** .
![Place drawing views using commands from the Place main menu.](../../reference-pics/Draftsman_Menu_Place_Views_AD23.webp?s14576d1737972833976)
Place drawing views using commands from the **Place** main menu.
After selecting a view placement command, you will enter the placement mode indicated by a crosshair and the view under the cursor. Click in the design space to place the view.
After selecting the **Board Section View** or **Board Detail View** command, define the position of the cut line on a board assembly view or define the detail view area on a placed drawing view of supported type, respectively.
When a drawing view is placed, its properties can be configured in the *Properties* panel when the view is selected in the design space.
[![A sheet of a Draftsman document with some placed views: a board assembly view and an applied to it board section view, a board fabrication view and an applied to it board detail view.](../../reference-pics/Draftsman_Views_Example_AD25.webp?s76274d1737972988116)](../../reference-pics/Draftsman_Views_Example_AD25.webp?s76274d1737972988116)
A sheet of a Draftsman document with some placed views: a board assembly view and an applied to it board section view, a board fabrication view and an applied to it board detail view.
For more information, refer to the [Working with Views](/documentation/altium-designer/draftsman/views) page.
## Dimensioning and Annotating the Drawing
To add important details to drawings, Draftsman provides additional annotation and dimensioning tools.
To indicate the lengths, sizes, and angles of the object outlines or the distance between objects, dimension graphics can be placed on board views. Use the group of dimension placement commands in the **Place** main menu to select the required dimension type.
To add important information to your drawings, additional annotation tools, such as callout, surface finish indicator and automated note list, are provided. Use the commands of the **Place » Annotation** menu from the main menus to select the required annotation tool.
To place basic, free-form drawing elements in a drawing document, a range of graphical element tools is also provided. Use the group of graphical object placement commands in the **Place** main menu to select the required object type.
![Place dimensions, annotations, and graphical elements using commands from the Place main menu.](../../reference-pics/Draftsman_Menu_Place_DimensionsAnnotationsGraphics.webp?s12332d1737972865754)
Place dimensions, annotations, and graphical elements using commands from the **Place** main menu.
[![A sheet of a Draftsman document with some placed dimensions and annotation elements: linear dimensions, radial dimension, X, Y axis scales, callouts, center marks, and a note.](../../reference-pics/Draftsman_DimensionsAnnotationsGraphics_Example_AD25.webp?s88622d1737972960817)](../../reference-pics/Draftsman_DimensionsAnnotationsGraphics_Example_AD25.webp?s88622d1737972960817)
A sheet of a Draftsman document with some placed dimensions and annotation elements: linear dimensions, radial dimension, X, Y axis scales, callouts, center marks, and a note.
For more information, refer to the [Working with Annotations](/documentation/altium-designer/draftsman/drawing-annotation) , [Working with Dimensions](/documentation/altium-designer/draftsman/dimensioning-tolerances) , and [Graphical Tools](/documentation/altium-designer/draftsman/graphical-tools) pages.
## Placing Tables
The Draftsman editor provides a range of data tables whose data is drawn directly from the applicable source design project document. The available tables are a bill of materials (BOM), a drill table, a transmission line table, and a generic table that can be filled with custom data. Use the group of table placement commands in the **Place** main menu to select the required table type.
![Place tables using commands from the Place main menu.](../../reference-pics/Draftsman_Menu_Place_Tables.webp?s9804d1737972889968)
Place tables using commands from the **Place** main menu.
[![A sheet of a Draftsman document with a placed BOM table (split into two pages).](../../reference-pics/Draftsman_BOM_Example_AD25.webp?s131116d1737972921001)](../../reference-pics/Draftsman_BOM_Example_AD25.webp?s131116d1737972921001)
A sheet of a Draftsman document with a placed BOM table (split into two pages).
For more information, refer to the [Working with Tables](/documentation/altium-designer/draftsman/tables) page.
## Generating Outputs
Draftsman documents can be printed or generated as output files.
A Draftsman document can be added to an [Output Job file](/documentation/altium-designer/preparing-for-manufacture/output-jobs) . For the added output, configure the [print options](/documentation/altium-designer/preparing-for-manufacture/output-jobs/printed-data#preparing_draftsman_print_based_output) and assign it to a PDF container or print job. While Output Job files facilitate streamlined preparation of outputs for your designs and their subsequent generation using the [high-integrity project release process](/documentation/altium-designer/preparing-for-manufacture/design-release) , the active Draftsman document can also be printed directly from the Draftsman editor using the **File » Print** command from the main menus.
To export a Draftsman document to a single or multi-page PDF file (as determined by the document structure), select **File » Export to PDF** from the main menu and use the *Save As* dialog that opens to define the file name and location.
Draftsman documents can be exported to the DXF format. This allows exporting Draftsman documents in a vectorial format. Select the **File » Export to Dxf** command from the main menus and use the *Save As* dialog that opens to define the file name and location.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.