# Capturing Your Design Idea as a Schematic

_Source: https://www.altium.com/documentation/altium-designer/schematic_

Schematic capture is the process of creating a logical representation of an electronic circuit. When you capture a schematic, you are connecting a collection of component symbols together in a unique way, creating your unique electronic product. When you perform your schematic capture electronically, you can create more than a high-quality printed representation of the design, perform related design tasks, such as a circuit simulation, and transfer the design to a PCB layout tool.
[![](../../reference-pics/Heirarchy-straight1200.webp)](../../reference-pics/Heirarchy-straight1200.webp)
## Setting Up the Schematic Editor
The **Schematic** category of the *Preferences* dialog (accessed by clicking the ![](../../reference-pics/Btn_Preferences_AD23.webp) icon at the top-right of the design space) provides access to pages of preferences affecting the behavior of the Schematic editor, such as the cursor type, selection color, and autopan behavior. You can access these preferences at any moment to configure settings as required.
The **Schematic** category of the *Preferences* dialog can also be accessed by selecting the **Tools » Preferences** command from the main menus when a schematic is the active document.
[![Use the Schematic category of Altium Designer's Preferences to set up the Schematic editor.](../../reference-pics/Prefs_Schematic_AD23.webp)](../../reference-pics/Prefs_Schematic_AD23.webp)
Use the **Schematic** category of Altium Designer's *Preferences* to set up the Schematic editor.
Learn more about schematic preferences: [Schematic Preferences](/documentation/altium-designer/preferences/schematic) .
## Setting Up a Schematic Document
To start capturing the schematic for your PCB design, add a new schematic document to the PCB project. To do this, right-click the project's entry in the *Projects* panel and select **Add New to Project » Schematic** command from the context menu. The default schematic document will open in the design space.
[![A newly created schematic document will be the active document in the design space.](../../reference-pics/Pnl_Projects_AddNewToProject_Schematic_AD23.webp)](../../reference-pics/Pnl_Projects_AddNewToProject_Schematic_AD23.webp)
A newly created schematic document will be the active document in the design space.
Options for a schematic document are configured in the *Properties* panel when no objects are selected in the design space. The main options are configured on the **General** tab of the panel. Many of the options/controls are straightforward and require no further explanation. Those that do are described below.
Grid and snap settings – set the required values for easier navigation and object placement. Sets of grid values can be configured on the [Schematic – Grids page](/documentation/altium-designer/preferences/schematic#grids) of the *Preferences* dialog. You can cycle through the configured sets in a schematic sheet using the **G** shortcut.
**Page Options** – configure the **Formatting and Size** , as well as **Margins and Zones** for the document. You can select an available **Template** , choose a **Standard** sheet size or define a **Custom** size.
[![Configure options of the schematic document in the Properties panel.](../../reference-pics/Pnl_Properties_DocumentOptions_SCH_General_General_PageOptions_AD23.webp)](../../reference-pics/Pnl_Properties_DocumentOptions_SCH_General_General_PageOptions_AD23.webp)
Configure options of the schematic document in the *Properties* panel.
Learn more about configuring a schematic document:
Setting Up a Schematic Document
.
## Searching for and Placing Components
Components are essential elements of each electronic design. When you place a component onto your schematic, you place its schematic symbol linked to other models (such as a PCB footprint and simulation model) and equipped with the list of parameters.
The *Components* panel provides access to available component libraries so you can search and place required components. The main features of the panel are shown and described below.
| ❯ ❮ 1 Javascript |
|---|
| The Components panel can operate in two modes: normal and compact. Use the / button at the top-right of the panel to switch between these modes. Use the Categories list to choose a specific component category you want to browse. Access the list by clicking the button at the top-left of panel (in its normal mode) or using the drop-down at the top of the panel (in its compact mode). Use the Search field at the top of the panel to search components in the chosen category by their parameters. For your Workspace library components, use Filters accessed by clicking the button at the top-left of panel to narrow the list of components by the required parameter values. Click the button at the top-right of the panel to display the Component Details pane (normal mode) or click the at the bottom of the panel (compact mode) to browse detailed information for a component selected in the list. Ctrl+Click two components in the list to compare their details, with differences highlighted in red. Right-click a component in the list and select Place to place the component onto the schematic sheet. |
By default, designators of components placed in schematics do not have specific numeric values – for example, a capacitor would have a designator `C?` . To individually identify each component in the design, unique designators should be assigned. This can be done by defining designator values manually using the *Properties* panel (during or after component placement) or by automation using the [annotation process](/documentation/altium-designer/schematic#annotating_components) .
Learn more about component search and placement:
Searching for & Placing Components
.
## Wiring the Circuit
Components are connected by wiring the pins together. This can be done by placing wires between pins using the following steps.
1. Select the **Place » Wire** command from the main menus.
2. Position the cursor over a component pin's hotspot, i.e. a connection marker (red cross) will appear at the cursor location. This indicates that the cursor is over a valid electrical connection point on the component.
3. Click to anchor the starting point for the wire.
4. Position the cursor, then click in the design space to anchor a series of vertex points that define the shape of the wire. If the wire is forming a corner in the wrong direction, press **Spacebar** to toggle the corner direction.
5. Position the cursor over the hotspot of the target component pin until you see the cursor change to a red connection marker.
6. Click to connect the wire to the pin. The cursor will release from that wire.
7. Place another wire or right-click to exit wire placement mode.
It is the **wire** that is used to make an electrical connection. A common mistake is using the **line** object ( **Place » Line** ) instead. A line is purely a drawing object, and does not create connectivity between component pins.
To make it easy to identify important nets in the design, you can add net labels to assign names.
1. Select the **Place » Net Label** command from the main menus.
2. Press **Tab** to edit the properties of the net label in the *Properties* panel before placing it.
3. In the **Net Name** field of the *Properties* panel, enter the required name.
4. Click the ![](../../reference-pics/Btn_Pause-NoBG.webp) button in the design space to return to placement mode.
5. Position the cursor over a wire to which you want to assign the net label; a connection marker (red cross) will appear at the cursor location.
6. Click to place the net label.
7. Place another net label or right-click to exit placement mode.
Net labels can also be used to create connectivity between two separate points on the same schematic sheet. Place a short wire and a net label on each component pin. Pins will be logically connected, without needing to place a wire between the pins through the schematic.
Learn more about creating connectivity:
Creating Circuit Connectivity in Your Schematics
.
## Creating a Multi-sheet Design
To keep the schematic design manageable and readable, it can be spread over multiple sheets. As soon as you add a second schematic sheet to your project, the design is considered a multi-sheet design.
There are two approaches to organizing a design over multiple sheets: flat or hierarchical.
*Flat design* – the connectivity between nets that span sheets is directly from one sheet to any other sheet. All sheets exist on the same level. The use of a top sheet is optional in a flat design. If one is included, it will have a sheet symbol ( **Place » Sheet Symbol** ) for each sheet in the design but cannot include any wiring. [![A diagram demonstrating connectivity in a flat design. Use of the top-level sheet is optional.](../../reference-pics/Connectivity_Flat.webp)](../../reference-pics/Connectivity_Flat.webp)
A diagram demonstrating connectivity in a flat design. Use of the top-level sheet is optional.
*Hierarchical design* – the design is arranged in a tree-like, or hierarchical structure, using a sheet symbol to represent each lower-level sheet, and the sheet entries ( **Place » Sheet Entry** ) in it represent or connect to the ports ( **Place » Port** ) on the sheet below. The connectivity is through the sheet entries in those sheet symbols, not directly from the ports on one sheet to the ports on another sheet. [![A diagram demonstrating connectivity in a hierarchical design.](../../reference-pics/Connectivity_Hierarchical.webp)](../../reference-pics/Connectivity_Hierarchical.webp)
A diagram demonstrating connectivity in a hierarchical design.
To determine how to establish connectivity between the schematic sheets, Altium Designer uses the current setting of the **Net Identifier Scope** option configured on the [Options tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#options) accessed by right-clicking the project entry in the *Projects* panel and selecting **Project Options** .
[![](../../reference-pics/Dlg_ProjectOptions_NetIdentifierScope_AD23.webp)](../../reference-pics/Dlg_ProjectOptions_NetIdentifierScope_AD23.webp)
While you can place sheet symbols and sheet entries and define their properties manually, the Schematic editor includes commands that allow you to build a hierarchical structure quickly and efficiently.
**Design » Create Sheet Symbol From Sheet** – use to create a symbol from the nominated schematic sheet. To use this command, first switch to the sheet that will hold the new sheet symbol, then launch the command. The *Choose Document to Place* dialog will open in which you can choose the target schematic document that is to be referenced by the newly-created sheet symbol. The sheet symbol will include a sheet entry to match each port it finds. [![](../../reference-pics/SCH_CreateSheetSymbolFromSheet_AD23.webp)](../../reference-pics/SCH_CreateSheetSymbolFromSheet_AD23.webp)
**Design » Create Sheet From Sheet Symbol** – use to create a new schematic sheet below the nominated sheet symbol. The matching ports to the sheet entries on the symbol will be located in the bottom left corner of the new document. [![](../../reference-pics/SCH_CreateSheetFromSheetSymbol_AD23.webp)](../../reference-pics/SCH_CreateSheetFromSheetSymbol_AD23.webp)
Learn more about multi-sheet designs:
Multi-sheet & Hierarchical Designs
.
## Annotating the Design
Design annotation is the process of ensuring that each component in the design can be individually identified by means of a unique designator. Schematic annotation is configured using the *Annotate* dialog. The dialog provides controls to systematically assign designators to all or selected parts in selected project sheets and ensures that designators are unique and ordered based on their position.
Learn about component annotation: [Annotating the Components in a Design](/documentation/altium-designer/schematic/annotating-design-components) .
## Validating the Design
Altium Designer can check the design for logical, electrical and drafting errors in accordance with the settings on the [Error Reporting](/documentation/altium-designer/accessing-defining-managing-project-options#error_reporting) and [Connection Matrix](/documentation/altium-designer/accessing-defining-managing-project-options#connection_matrix) tabs of the *Project Options* dialog accessed by right-clicking the project entry in the *Projects* panel and selecting **Project Options** . To validate your design, right-click the project entry in the *Projects* panel and select **Validate PCB Project** . Detected violations will be listed in the *Messages* panel.
Note that the
Messages
panel will only open automatically if there is at least one
Error
or
Fatal Error
violation. To check for a
Warning
, open the panel manually (click the
Panels
button on the bottom-right of the design space, then choose
Messages
).
If there are no violations of the **Error** and **Fatal Error** levels, the `Compile successful, no error found` message will display in the panel.
Learn about validating the design and available violation checks: [Validating Your Design Project](/documentation/altium-designer/schematic/design-validation) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.