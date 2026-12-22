# CAM Editor Preferences

_Source: https://www.altium.com/documentation/altium-designer/preferences/cam-editor_

The pages in the **CAM Editor** category of the *Preferences* dialog provide access to preferences relating to features and functionality of the CAM Editor.
## General
The **CAM Editor – General** page of the *Preferences* dialog includes controls relating to the general settings of the CAM editor within the CAM design space.
![The CAM Editor – General page of the Preferences dialog](../../../reference-pics/CAMEditor_GeneralPrefs.webp?s15230d1759434669986)
The **CAM Editor – General** page of the *Preferences* dialog
| Load |
|---|
| Default PCB Width | Use to determine the width placement of the origin and how much the initial area will be positive when a new session is started. The extent of a working area is 65" x 65", so any initial positive area between zero and the full extent will be accepted. |
| Default PCB Height | Use to determine the height placement of the origin and how much the initial area will be positive when a new session is started. The extent of a working area is 65" x 65", so any initial positive area between zero and the full extent will be accepted. |
| Center image in database | Enable this option to ensure that the extents of the loaded entire image are calculated and centered within the CAM document. |
| Edit/Info/Aperture |
|---|
| Auto Repeat Functions | Enable to ensure that repeat editing and drawing functions occur until you either press Esc or choose Cancel from the right-click menu. This can be useful when you require a series of similar draws or edits and want to avoid restarting each function manually. |
| Display Aperture List in MILS (English Units) | Enable to display inches in MIL (1 = 0.001") units for all aperture sizes (including DRC, and other features that request sizes to be input). |
| Object Snap within pickbox (Fuzzy Mode) | Enable to allow you to snap to any existing endpoints within the pickbox. |
| Log file generation preferences |
|---|
| Default log files location | Use to define the default log files location to store generated log files. Click the button to set the path. Ensure the Enable log file generation option is enabled if you want to store generated log files. |
| Enable log file creation (information, warnings, errors) | Enable to store generated log files. |
| Open log file after process ends | Use the drop-down to choose when you want the log file to open. |
| Polygon Options |
|---|
| Select Polygons when Highlights Nets | if you have extracted nets from Gerber data, enable this option to select target polygons when related nets are highlighted. |
## View / Language
The **CAM Editor – View / Language** page of the *Preferences* dialog includes controls to choose translucent viewing, how to display the current layer and layer sorting, the language to be used for drawing text, and customize layer colors when in the CAM design space.
[![The CAM Editor – View / Language page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_ViewLanguage_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_ViewLanguage_AD23.webp)
The **CAM Editor – View / Language** page of the *Preferences* dialog
| View |
|---|
| Translucent Viewing Default | Enable to start the CAM document editing session with the translucent viewing enabled. |
| Draw Current Layer Last | When enabled, the current layer is displayed on top of all other layers. |
| Arc(s) slicing resolution (Degrees) | Use the drop-down to control the displayed arc resolution for circular interpolation (true arcs). Arcs will always retain their true arc information but will be displayed as straight line segments to boost display speed. At any time, you can query on an arc to check the arc information is still preserved. |
| Sort Layers Tree (Alphabetically) | Use the drop-down to choose how the layers are sorted alphabetically. |
##### Language For Drawing Text
Use the drop-down to choose the language when drawing the text on the CAM document.
##### Colors
**Colors** - click to select the color to customize the CAM editor's layers.
## DRC
The **CAM Editor – DRC** page of the *Preferences* dialog allows you to set the minimum clearance distance between a thermal and another flash on a plane layer within the CAM design space.
[![The CAM Editor – DRC page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_DRC_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_DRC_AD23.webp)
The **CAM Editor – DRC** page of the *Preferences* dialog
##### Starved Thermals Clearance
**Clearance Value** - use to set the minimum allowable distance between a thermal and another flash on a plane layer. This distance is specified as a percentage value from the thermal outer dimension.
## Import / Export
The **CAM Editor – Import / Export** page of the *Preferences* dialog includes options to configure your imports and exports within the CAM design space.
[![The CAM Editor – Import / Export page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_ImportExport_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_ImportExport_AD23.webp)
The **CAM Editor – Import / Export** page of the *Preferences* dialog
| Gerber Import (Default) |
|---|
| RS-274 | Click to cycle through (therefore, select) the available Gerber formats. |
| Import Settings | Click to open the Gerber Import Settings dialog in which you can determine various options when importing Gerber files. |
| Advanced Options | Click open the Import Gerber Options dialog to set up options to use 360 degree arcs as default and define the end of Gerber block settings. |
| Gerber Export (Default) |
|---|
| RS-274 | Click to cycle through (therefore, selecting) the available Gerber formats. |
| Export Settings | Click to open the Gerber Export Settings dialog in which you can determine various options when exporting Gerber files. |
| Advanced Options | Click to open the Export Gerber(s) dialog in which you can configure to use arcs, convert polygons to vector fill, choose to separate composite layers to individual files, and configure Fire9000 resolution. |
| Suppress comments (remove G04 commands) | Enable to suppress G04 commands as comments when Gerber data is exported from a CAM editor document. |
| Export 2 PCB - Options |
|---|
| Create Fills (only if rectangular) | Enable to create fills for rectangular polygons when exporting CAM editor designs. |
| Created Hatched Polygons | Enable to ensure copper pours consisting of tracks and arcs are created when exporting CAM editor designs. Click the Hatched Polygon Options button to open the Polygon Options dialog in which you can configure the grid size, track width, minimum primitive length, and choose to remove dead copper when importing or exporting designs that contain polygons. |
| Create Solid Polygons | Enable to ensure polygons (copper pours) are created when exporting CAM editor designs. Click the Solid Polygon Options button to open the Solid Polygon Options dialog in which you can define the attributes for the solid polygon, such as copper islands, narrow copper necks, and how to pour polygons over the same net. |
| Create PCB DRC Rules from CAM DRC Checks | Enable to create PCB DRC rules from the CAM DRC checks. |
| Select the imported layer that will be used to create the PCB BoardOutline (from the biggest closed primitive) | Use the drop-down to select the desired layer. |
##### Options
**Optimize Exported Gerber, Drill, Rout file size** - enable to optimize the size of the exported file of Gerber, Drill, or Route data.
##### Import - handling of identical layer types
**Use existing layer** - enable to use the same existing layer when Gerber, NC Drill, or IPC-356-D files are imported with identical layer types.
**Create new layer** - enable to create a new layer when Gerber, NC Drill, or IPC-356-D files are imported with identical layer types.
## Miscellaneous
The **CAM Editor – Miscellaneous** page of the *Preferences* dialog includes options relating to the miscellaneous settings of the CAM editor, such as setting file extension names that need to be imported, quick load settings, and custom aperture accuracy.
[![The CAM Editor – Miscellaneous page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_Miscellaneous_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_Miscellaneous_AD23.webp)
The **CAM Editor – Miscellaneous** page of the *Preferences* dialog
##### File Extensions
**Gerber** - enter the file extension(s) separated by a semicolon for which Gerber files are to be imported.
**Aperture** - enter the file extension(s) separated by a semicolon for which aperture files are to be imported.
**NC Data** - enter the file extension(s) separated by a semicolon for which NC Data (numerical control) drill files are to be imported.
**Netlist** - enter the file extension(s) separated by a semicolon for which Netlist files are to be imported.
##### Quick Load
**Max. Size (Inches)** - edit this field to determine the maximum size of the imported Gerber extents in inches.
**Load Gerber** - enable to load Gerber files when using the Quick Load importer. You can also load other formats as well by enabling the other options.
**Load NC Data** - enable to load the NC files when using the Quick Load importer. You can also load other formats as well by enabling the other options.
**Load Netlist** - enable to load the netlist files when using the Quick Load importer. You can also load other formats as well by enabling the other options.
##### Custom Aperture(s) Accuracy
**1 Digit (e.g. NNN.N)** - choose this option if you want to have one-digit accuracy (in the NNN.N format) for the custom apertures.
**2 Digits (e.g. NNN.NN)** - choose this option if you want to have two-digit accuracy (in the NNN.NN format) for the custom apertures.
## Drawing Modes
The **CAM Editor – Drawing Modes** page of the *Preferences* dialog provides controls relating to the preferred object snap method, the display of the grid, and the ability to draw, edit, and measure in specific modes.
[![The CAM Editor – Drawing Modes page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_DrawingModes_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_DrawingModes_AD23.webp)
The **CAM Editor – Drawing Modes** page of the *Preferences* dialog
Some of this dialog's options/controls are straightforward and require no further explanation. Those that do are described below.
| Grid |
|---|
| On/Off | Enable to display the grid. The cursor will not snap to the displayed grid unless the Object Snap setting has been set to the grid. |
| Size: X:Y (mil) | Enter X:Y values (the X,Y values display the grid). You can use independent X and Y values (e.g., X=100.0, Y=50.0). |
| Object Snap |
|---|
| Object Snap | Use the drop-down to select the desired object snap point. The cursor will be 'pulled' into position based on cursor proximity to the selected object snap point. |
| Modes |
|---|
| Ortho | Enable to activate 'ortho' mode in which you can draw, edit, or measure at 90-degree increments on the CAM document. |
| Blips | Enable this mode , which is used to help you see the location that is selected by the mouse. A reference '+' symbol will appear for each left-click. These reference symbols are temporary and will disappear when the CAM document is refreshed. |
## Film Box
The **CAM Editor – Drawing Modes** page of the *Preferences* dialog provides controls for controlling the film box name, display, and dimensions.
[![The CAM Editor – Film Box page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_FilmBox_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_FilmBox_AD23.webp)
The **CAM Editor – Film Box** page of the *Preferences* dialog
Many of this dialog's options/controls are straightforward and require no further explanation. Those that do are described below.
##### Box Name
**Box Name** - use the drop-down to select one of the following values from the box name. This field must contain a valid name (e.g., "box1").
##### Display
**Display Box At Start Up** - enable if you want the film box to appear when the CAM editor starts up.
## Draw Dimension
The **CAM Editor – Draw Dimension** page of the *Preferences* dialog includes options relating to the display, accuracy, and scale of dimension objects.
[![The CAM Editor – Draw Dimension page of the Preferences dialog](../../../reference-pics/Prefs_CAMEditor_DrawDimension_AD23.webp)](../../../reference-pics/Prefs_CAMEditor_DrawDimension_AD23.webp)
The **CAM Editor – Draw Dimension** page of the *Preferences* dialog
##### Settings
**Height** - enter a value for the height of the dimension text.
**Accuracy (Decimal)** - use the drop-down to choose the accuracy in the number of digits for the dimension objects. You can choose between 0 to 6 digits.
**X Scale** - enter an X scaling value for the dimension text.
**Offset Text from Dimline** - enter a value in inches from the dimension line to the dimension text.
**Style** - click to choose one of the autocad text and shape files with an SHX extension as a font style for the dimension objects.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.