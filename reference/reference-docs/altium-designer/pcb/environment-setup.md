# PCB Environment Setup

_Source: https://www.altium.com/documentation/altium-designer/pcb/environment-setup_

The schematic is complete and you are ready to start designing the PCB.
You have a new PCB file – you are now ready to configure the design space, for example the origin, the board units, and object placement grids, as well as the color display and visibility of the required layers. You also need to know how to work with the various elements of the board design, such as the components and nets, as well as examine and edit the design objects used to build up the routed board design. The pages in this section cover the various tools and features needed to do that.
Explore the following pages to learn more about configuring the PCB environment:
| Working with the Cursor-Snap System | The PCB editor includes a number of snap features, designed to help you accurately position and align design objects. Complementing the snap grid system is a hotspot snap feature, overriding the snap grid and pulling the cursor to an object's hotspot when it is within the user-definable range. This feature makes it easy to work with off-grid objects, for example routing up to the pads of an imperial component on a metric board. Together, these features are referred to as the Unified Cursor-Snap System . |
|---|---|
| Working with Grids & Guides | The PCB editor is a grid-based design environment - design objects are placed on what is referred to as the placement, or snap grid. As well as user-definable grids, there are also user-definable snap points and snap guides, as well as object axis alignment guides, all useful for the accurate positioning and alignment of objects. |
| Your View of the PCB | Modern PCBs are dense multi-layer entities that require their clear representation in the PCB editor design space. Altium Designer features a comprehensive set of tools facilitating the display of the objects and layers, as well as the nets that you need right now, in both 2D and 3D modes. |
| PCB Panel | The PCB panel allows you to browse the dense and busy PCB design using a range of filter modes to locate, highlight and select objects or design elements. Filter modes include: components, nets, differential pairs, hole sizes, 3D models, polygons, split planes, and others. |
| Properties Panel | The Properties panel gives access to the properties of the selected object(s), and when nothing is selected, the properties of the design space. This design-space mode of the Properties panel is described on this page. |
## Properties Panel
When there is no design object selected in the PCB editor space, the *Properties* panel contains options and controls to configure the current PCB document. The features are organized across the **General** , **Parameters** and **Health Check** tabs.
### General Tab
The following collapsible sections contain information about the options and controls available on the panel's **General** tab:
**Selection Filter**
| Selection Filter ( ) |
|---|
| Purpose | This section of the panel is used to configure which object-kinds are available for selection in the design space. If the button for an object-kind has been switched off, you cannot select an object of that kind. Note that the Selection Filter is also available in the Active bar ( ). This is a pre-selection filter, configure it before performing a selection in the design space. There is also a post-selection filter available. |
| Object buttons | Toggle each object button to enable/disable the ability to select that type of object in the design space. |
| All-On / All - Off / Custom | Click this button to cycle through the three states that the set of Object buttons can be in. A mix of buttons-on and buttons-off it is called the state. Each click of the button cycles through to the next of the three possible states: click to move to (allow all selected objects), click again to move to (block all selected objects). |
| Post-selection filter | As well as filtering the objects that are available for selection before you perform a selection, you can also filter down the set of objects after making the selection. This is done using the post-selection filter, accessed by clicking the Down-arrow button ( ) at the top right of the Properties panel ( ). In the image just shown, all objects on a mid layer were selected, then the post-selection filter was used to only select the Polygon objects on that layer. To clear the post-selection filter, click the Filter button ( ). |
**Snap Options**
| Snap Options ( ) |
|---|
| Grids | When enabled, the editing cursor (cross-hair) will pull, or snap, to the nearest grid location on the active design space grid. The active snap grid is displayed on the Status bar, and in the PCB editor Heads Up display ( ). Learn more about snap grids . |
| Guides | Toggle whether the cursor will snap to manually placed linear or point Snap Guides ( ). A Snap Guide will override the snap grid. Learn more about snap guides . |
| Axes | Toggles whether the editing cursor will axially align (in either the X or Y direction) to the enabled Objects for snapping , when it is within the Axis Snap Range . Dynamic alignment guide lines are displayed when alignment is achieved, from the current cursor location to the axially-aligned object snap points ( ). Learn more about axes snapping . |
| Snapping | When object snapping is enabled, this option defines which layers that it applies on: All Layers – snap the cursor to any electrical object on any visible layer. Current Layer – snap the cursor to any electrical object on the current (active) layer. Off – turn off snapping to hotspots. Use the Shift+E shortcut to cycle through the 3 options. Learn more about object snapping . |
| Objects for snapping | Snap the editing cursor to the enabled objects for snapping hotspots, when it is within the Snap Distance ( ). On/Off – check to enable snapping for the desired object hotspots. Objects – a list of the available object hotspots. |
| Snap Distance | When the editing cursor is within this distance from an enabled object snap point (and snapping is enabled for the active layer), the cursor will snap to that point. |
| Axis Snap Range | When the cursor is axially-aligned and within this distance from an enabled object snap point (and the Axes feature is enabled), a dynamic guide line will display to indicate that alignment has been achieved. |
Learn more about [Working with the Cursor-Snap System](/documentation/altium-designer/pcb/cursor-snap-system) .
**Board Information**
| Board Information ( ) |
|---|
| Board Size | Physical properties of the board: Horizontal/Vertical – the overall length of the board in the horizontal (X) and vertical (Y) directions. Area – the area of the board as defined by the board shape (the black region). Components Area – the sum total area occupied by all components on the board. Learn more about how the component area is calculated . Density – the percentage of the total board Area (sum of both top and bottom board side areas) occupied by the Components Area ( ). |
| Components / Layers / Nets / Primitives & Others | Information for each listed category, such as the total number of the listed item. Each blue value is a link to more information about that item. |
| Reports | Click to open the Board Report dialog, as described below. The dialog can also be accessed by selecting the Reports » Board Information command from the main menus. |
| Options and Controls of the Board Report dialog ( ) |
|---|
| Board Specifications | General information about the board size and the number of components on the board. |
| Layer Information | How many primitives (arcs, pads, vias, tracks, texts, fills, regions, and component bodies) are on each used layer of the board, along with total usage for each primitive type. |
| Layer Pair | The defined drill layer pairs, along with a breakdown of the number of vias starting and stopping between those pairs. |
| Copper Area | The number of layers that contain copper areas for objects (such as board regions, board shapes, and polygon pours), the size of the copper areas (provided in inches and millimeters), and the percentage of copper areas used within each layer. |
| Non-Plated Hole Size | The number of pads and vias for each hole size of this type. |
| Plated Hole Size | The number of pads and vias for each hole size of this type. |
| Non-Plated Slot Size | The number of pads for each slot size of this type. |
| Plated Slot Size | The number of pads for each slot size of this type. |
| Non-Plated Square Holes Size | The number of pads for each hole size of this type. |
| Plated Square Holes Size | The number of pads for each hole size of this type. |
| Top Layer Annular Ring Size | The number of objects (pads and vias) for each annular ring size on the top layer. |
| Mid Layer Annular Ring Size | The number of objects (pads and vias) for each annular ring size on a mid-layer. |
| Bottom Layer Annular Ring Size | The number of objects (pads and vias) for each annular ring size on the bottom layer. |
| Pad Solder Mask | The number of pads for each specified and unique solder mask expansion value. |
| Pad Paste Mask | The number of pads for each specified and unique paste mask expansion value. |
| Pad Pwr/Gnd Expansion | The number of pads associated with unique Clearance values specified in defined power plane clearance rules. |
| Pad Relief Conductor Width | The number of pads associated with unique Conductor Width values specified in defined power plane connect style rules. |
| Pad Relief Air Gap | The number of pads associated with unique Air-Gap values specified in defined power plane connect style rules. |
| Pad Relief Entries | The number of pads associated with unique Conductors values specified in defined power plane connect style rules. |
| Via Solder Mask | The number of vias for each specified and unique solder mask expansion value. |
| Via Pwr/Gnd Expansion | The number of pads associated with unique Clearance values specified in defined power plane clearance rules. |
| Track Width | The number of objects for each unique track width used in the design. |
| Arc Line Width | The number of objects for each unique arc line width used in the design. |
| Arc Radius | The number of objects for each unique arc radius used in the design. |
| Arc Degrees | The number of objects for each unique arc angle used in the design. |
| Text Height | The number of objects for each unique text height used in the design. |
| Text Width | The number of objects for each unique text width used in the design. |
| Polygon Clearance | The number of polygons of each clearance used in the design. |
| Net Track Width | The number of net tracks of each width used in the design. |
| Net Via Size | the number of net vias of each size used in the design. |
| Routing Information | Information on routing completion (as a percentage), along with a breakdown of the total number of connections, how many have been routed, and how many remain. |
| Selected objects only | Enable to have the report generated only for design objects currently selected in the design space. Note that this option can only be used if the Board Report dialog has been accessed from the Reports » Board Information command (it is not possible to access the dialog via the Properties panel when there are objects selected). |
| Report | Click the Report button to generate the report: The report is generated in Text and/or HTML formats, according to the settings in the PCB Editor – Reports page of the Preferences dialog. The report files are named <PCBDocumentName>.txt and/or <PCBDocumentName>.htm , and are created in the same folder as the PCB file. The HTML version has the HTML Title, Board Information Report . |
**Grid Manager**
| Grid Manager ( ) |
|---|
| Grid Manager | The default and custom snap grids are defined and managed in the Grid Manager. |
| Priority | The active grid is the highest priority grid present under the cursor at its current location. The highest priority grid (priority 1 ) is drawn in front of all other grids, then the grid with priority level 2 , etc., down to the default Global Board Snap Grid , which is drawn behind all other custom grids. Right-click on a grid to change its priority. |
| Name | User-defined name of the grid, double-click to edit. |
| Color | Click to change both the Fine and Course colors of the associated grid. To edit the colors independently, double-click on the grid in the Grid Manager to open the Grid Editor dialog. |
| Origin | Controls the display of this grid's origin marker in the design space. The origin marker for the default Global Board Snap Grid is configured in the View Configuration panel ( ). Learn more about configuring the system colors . |
| Comp | Enable to apply the selected grid to components only. |
| Non Comp | Enable to apply the selected grid to objects that are not components. |
| Add | Click to: Add Cartesian Grid – add a Cartesian grid (a regular vertical/horizontal grid). Add Polar Grid – click to add a Polar grid. Polar grids enable you to more easily design circular or curved features and boards. |
| Properties | Click to open the respective grid editor dialog ( Cartesian Grid Editor or Polar Grid Editor ) where you can modify the properties of the selected grid (shortcut, double-click on the grid in the Grid Manager). |
| Delete | Click to delete the currently selected grid. |
Grids are only visible when the **Show Grid** option is enabled in the **View Options** tab of the *View Configurations* panel ( ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ ![](../../../reference-pics/ShowGridOption.webp) ).
Learn more about [working with grids](/documentation/altium-designer/pcb/grids-guides) .
**Guide Manager**
| Guide Manager ( ) |
|---|
| Guide Manager | Where a range of user-defined Snap Guides and Snap Points can be defined and managed. |
| Enabled | Determines whether the guide is visible in the design space (checked), or not (unchecked). |
| Name | User-defined name of the guide. |
| X & Y | The X and Y coordinates (where applicable) in the design space that the guide passes through, or point is to be located at. Click once on an X or Y value to edit it in the table, or click the ellipsis button to interactively define both the X and Y locations directly in the design space ( ). |
| Color | click to open a color palette to set/change the color of the associated guide. |
| Add | Click to add a new snap guide or snap point. Choose the corresponding command for the required guide type from the associated menu; an entry for the new guide/point will be added as a new row at the end of the grid. The following guide types are available: Add Horizontal Guide – use this command to add a horizontal guideline at the desired Y-coordinate location in the design space. Add Vertical Guide – use this command to add a vertical guideline at the desired X-coordinate location in the design space. Add +45 Guide – use this command to add a 45 degree ( y=x ) guideline that passes through the desired X,Y coordinate location in the design space. Add -45 Guide – use this command to add a -45 degree ( y=-x ) guideline that passes through the desired X,Y coordinate location in the design space. Add Snap Point – use this command to add a point snap guide. This is a hotspot that you manually mark within the confines of the default snap grid. During an interactive process such as placing or moving an object, that objects' hotspot will 'snap' to a point snap guide when it passes into close proximity with it. Use this approach to define the guide by typing values in. |
| Place | Click to interactively place a guide in the design space. Select the guide type from the drop-down: Place Horizontal Guide – use this command to place a horizontal guideline at the desired Y-coordinate location in the design space. Place Vertical Guide – use this command to place a vertical guideline at the desired X-coordinate location in the design space. Place +45 Guide – use this command to place a 45 degree ( y=x ) guideline that passes through the desired X,Y coordinate location in the design space. Place -45 Guide – use this command to place a -45 degree ( y=-x ) guideline that passes through the desired X,Y coordinate location in the design space. Place Snap Point – use this command to place a point snap guide. This is a hotspot that you manually mark within the confines of the default snap grid. During an interactive process such as placing or moving an object, that objects' hotspot will 'snap' to a point snap guide when it passes into close proximity with it. Use this approach to interactively define the guide in the design space. |
| Delete | Click to delete the currently selected guide. |
Guides are only visible when the **Show Grid** option is enabled in the **View Options** tab of the *View Configurations* panel ( ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ ![](../../../reference-pics/ShowGridOption.webp) ).
Learn more about [working with snap guides](/documentation/altium-designer/pcb/grids-guides#snap_guides) .
**Other**
| Other Design Space Settings ( ) |
|---|
| Units | Select the default measurement units for the current PCB. Default units are used to display any distance-related information on screen or in reports. The default units are always used if a unit's suffix (mm or mil) is not entered when specifying any distance-related information. Select View » Toggle Units (or press the Q shortcut) to switch the design space units between imperial and metric. When a dialog or panel is active, press Ctrl+Q to toggle the units of all measurements in that dialog or panel. Regardless of the current setting for the units, you can include the units when entering a value in a dialog or panel to force that value to be used. |
| Polygon Naming Scheme | Select one of four naming schemes to define the system-assigned name that is given to each new polygon. The template elements function as follows: NET NAME – name of the net to which the polygon is connected. If the polygon is not connected to a net, the name NONET is used. LAYER NAME – user-defined name of that layer from the Layer Stack . LXX – system assigned copper layer number based on the current order of layers in the Layer Stack where Top Layer is L01 . This value is updated whenever the order of copper layers is changed. PXXX – system-assigned numerical index; unique for each polygon on the board. Any system-assigned name can be replaced by a user-defined name. If this naming scheme is changed, any design change made to a polygon that requires a repour will result in the automatic update of a system-assigned name. Affected design rules are automatically updated. User-defined names are not updated. |
| Designator Display | Altium Designer supports multi-channel design, a design approach that allows a repeated section of circuitry to be captured once as a schematic, then logically repeated multiple times. This system means that one logical component on the schematic (for example R45 ) , can become unique multiple physical components on the board ( R45_1 R45_2 and so on). If the design has many repeated channels, or multiple layers of repeated channels, the physical designator strings can become long and complex, making them difficult to position on the board. This option allows the designer to choose between displaying the shorter logical designator, or the full physical designator for each component on the board. For example, C30_CIN1 would display as C30 . This would of course necessitate some other notation being added to the board to indicate the separate channels, such as a box being drawn around the components in each channel on the component overlay. The following options are available: Physical – display the physical designators. These are the designators displayed on the compiled tab views of the schematic source documents ( ). Physical designators are unique, for example, R45_1 . Logical – display the logical designators. These are the designators displayed on the Editor tab views of the schematic source documents ( ). Logical designators are not unique; for example, on the PCB the R45_1 physical designator becomes R45 . For a multi-channel design, designator format is determined by the Designator Format field on the Multi-Channel tab of the Project Options dialog. Learn more about multi-channel design . |
| Sheet Settings | Use this region to configure the PCB sheet background. The sheet provides an area that emulates the traditional drawing sheet and is useful for placing information such as dimensions, notes and title blocks. Information placed on mechanical layers can be linked to the sheet so that they only display when the sheet is being displayed. Sheet origin (X/Y) and size can be defined in either metric or imperial units regardless of the default units (which are determined by the Units setting). To specify the units when entering a size, add the mm or mil suffix to the value. X/Y – enter the X and Y coordinates for the bottom left corner of the sheet. This distance is measured from the absolute origin, which is the bottom left corner of the design space. Width – enter a width for the sheet here. Height – enter a height for the sheet here. Get Size From Sheet Layer – enable this option to size the sheet to be the smallest rectangle that encloses all objects on the Sheet layer ( ). The Sheet layer is a mechanical layer that has its Layer Type set to Sheet . The sheet area color and visibility are configured in the View Options tab of the View Configurations panel. The sheet detail (border, grid references, title block, etc) are created from objects placed on the Sheet layer. |
### Parameters Tab
The PCB editor supports a large number of system-derived parameters, such as `.Component_Count` and `.Pcb_File_Name_No_Path` , that can be placed onto the board design. Each is placed as a *special string* . When a special string is detected, it is automatically replaced by the actual name or value. The Parameters tab of the *Properties* panel gives access to all of the system-derived parameters, as well as any user-defined project parameters detected in the **Parameters** tab of the *Options for Project* dialog.
The following collapsible section contains information about the options and controls available on the panel's **Parameter** tab.
**Parameters Tab**
| Parameters tab ( ) |
|---|
| Buttons | Toggle each button to show/hide related parameters in the grid table below. |
| List of Parameters | Lists the Name and Value of the parameters detected in the current PCB project. The grid lists both system parameters (for example the PCB file name), parameters calculated from the PCB (for example the board thickness), as well as user-defined project parameters. Learn more about project parameters . |
| Place | Click to place the currently selected parameter as a special string on the active layer in the design space. Learn more about special strings . |
### Health Check
The panel's **Health Check** tab provides an interface to the PCB Health Check Monitor. The PCB Health Check Monitor is a feature that detects potential design flaws that might not actually be design violations that fail DRC.
Learn more about the [PCB Health Check Monitor](/documentation/altium-designer/pcb/health-check-monitor) .
### When an Object is Selected
When a design object is selected, the *Properties* panel will present options specific to that object type. The following table lists the object types available for placement within a PCB document – click a link to access the properties page for that object.
**Properties of the Selected Object**
| 3D Body | Arc |
|---|---|
| Bending Line | Board Region |
| Comment | Component |
| Designator | Design View |
| Dimension – Angular | Dimension – Baseline |
| Dimension – Center | Dimension – Leader |
| Dimension – Linear | Dimension – Linear Diameter |
| Dimension – Ordinate | Dimension – Radial |
| Dimension – Radial Diameter | Dimension – Standard |
| Embedded Board Array | Fill |
| Graphic | Keepout – Arc |
| Keepout – Fill | Keepout – Region |
| Keepout – Track | OLE Object |
| Pad | Polygon Pour |
| Rectangle | Region |
| Room | Table – Drill |
| Table – Layer Stack | Text (String, Text Frame) |
| Track | Tuning Pattern – Accordion |
| Tuning Pattern – Sawtooth | Tuning Pattern – Trombone |
| Via |  |
Although **Tracks** and **Lines** are actually the same object, the difference is how the software behaves during their placement, which is why there are different commands. Tracks are net-aware objects are automatically assigned an underlying net name during paste. Lines do not inherit a net name on paste. Place Tracks on copper layers, and Lines on all non-electrical layers.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.