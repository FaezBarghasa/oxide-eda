# AutoCAD-DXF Import-Export Support

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/autocad-dxf-import-export_

Altium Designer provides capabilities to import a DXF/DWG file to and from a schematic, schematic library, PCB or PCB library document.
To access DXF/DWG file import/export capabilities in Altium Designer, the **DXF - DWG** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
## Import
To import a DXF/DWG file to the active Altium Designer schematic or PCB document, select **File » Import » DXF/DWG** from the main menu of the corresponding editor. To import a DXF/DWG file to the active Altium Designer schematic or PCB library, select the **File » Import » AutoCAD** command from the main menus of the corresponding editor. The *Import File* dialog opens. Browse to and select the required DXF/DWG file. The *Import from AutoCAD* dialog opens and provides controls to import graphic data.
![The Import from AutoCAD dialog (schematic or schematic symbol)](../../../reference-pics/Import_From_AutoCAD1_SCH_AD19.webp)
The *Import from AutoCAD* dialog (schematic or schematic symbol)
**Options and Controls of the Import from AutoCAD (SCH) Dialog**
### Blocks
**Import as components** – the importer will attempt to parse AutoCAD Blocks (grouped collections of primitive objects) as singular components then add them to a schematic library.
**Import as primitives** – the importer will parse all AutoCAD object data, including objects in Blocks as primitive/base objects (lines, arcs, etc.).
### AutoCAD to Altium Designer Line Width Mapping (mm)
When AutoCAD Line data uses nominal, non-numerical width definitions ( **Smallest** , **Small** , etc.,), the Importer will map these to the width dimensions (in `mm` ) specified. The **Large** line width is automatically determined.
### Scale
Set the AutoCAD import scaling factor to suit the target document. The associated text is colored red when the boundary definition of the imported graphic (reported as `Size` ) is larger than the target schematic sheet ( `Sheet size` ).
Source DXF/DWG files that have been created with the units set to
Mils
are more likely to scale at a 1:1 ratio when imported.
### Locate AutoCAD (0,0) at
X , Y – map the zero point from the imported AutoCAD drawing to the specified X/Y point on the target schematic sheet.
Select – use the cursor to graphically set the import zero point on the schematic.
![The Import from AutoCAD dialog (PCB or PCB footprint)](../../../reference-pics/Import_From_AutoCAD_PCB_AD23.webp)
The *Import from AutoCAD* dialog (PCB or PCB footprint)
**Options and Controls of the Import from AutoCAD (PCB) Dialog**
### Blocks
**Import as components** – The importer will attempt to parse AutoCAD [Blocks](https://knowledge.autodesk.com/support/autocad/learn-explore/caas/CloudHelp/cloudhelp/2015/ENU/AutoCAD-Core/files/GUID-2DA2ADA1-C8CC-4E61-9598-06580FFD3544-htm.html) (grouped collections of primitive objects) as compound objects and place them on the document as PCB components.
**Import as primitives** – The importer will parse all AutoCAD object data, including objects within blocks, as primitive/base objects (lines/tracks, arcs, etc.).
### Drawing Space
The AutoCAD DXF/DWG format allows for the inclusion of two Drawing environments – the **Model** space and **Paper** space. In AutoCAD, the drawing source is in the limitless 3D **Model** space, and can also be resized into the 2D **Paper** space in preparation for page printing. The saved DXF/DWG file can include the **Model** space data or data from both the **Model** and **Paper** spaces.
**Model** – select to set the drawing source graphic and its dimensional information to be extracted from the file's model space data. The dimensional data is at true scaling (1:1). This is the recommended setting for a reliable import process.
**Paper** – select to set the drawing source graphic and its dimensional information to be extracted from the file's paper space data. In the source file, the paper space dimensional information is scaled to suit a specified page size and layout. Note that paper space data might not be included in the DXF/DWG file, resulting in no drawing data being imported when this option is selected.
### Fonts
Select the font type of text objects into which text objects from the DXF/DWG file will be converted.
### Default Line Width
This is the default line width that will be applied when a line object in the source AutoCAD file does not include width data.
### Scale
The units scaling is used when importing data from the DXF/DWG file. If possible, choose the Unit option that matches the units used in the source data file as specified when the source file was originally generated. An incorrect unit selection will usually result in an obvious scaling error when the file is imported.
**1 AutoCAD unit =** – The indicated scaling dimension will dynamically change according to the selected units option. You can also enter a custom scale setting; the units setting will change to **other** . The associated text shows the projected, scaled size of the imported graphics, in both Imperial and Metric units.
Source DXF/DWG files that have been created with the units set to
mm
are more likely to scale at a 1:1 ratio when imported.
### Locate AutoCAD (0,0) at
**X** and **Y** – map the zero point from the imported AutoCAD drawing to the specified X/Y point on the target PCB layout.
**Select** – use the cursor to graphically set the import zero point on the PCB layout.
### Layer Mappings and Donut To Pad Conversion table
Use this region to specify how named layers in the AutoCAD file are mapped to Altium Designer layers, and if donut shapes (arc circles) are converted to pads.
Layer Mappings – lists the current input-to-output layer mappings:
 
 
*
*
S
o
u
r
c
e
 
L
a
y
e
r
 
N
a
m
e
*
*
 
–
 
t
h
e
 
n
a
m
e
s
 
o
f
 
t
h
e
 
l
a
y
e
r
s
 
i
n
 
t
h
e
 
D
X
F
/
D
W
G
 
s
o
u
r
c
e
 
f
i
l
e
.
 
 
*
*
P
C
B
 
L
a
y
e
r
*
*
 
–
 
u
s
e
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
a
s
s
o
c
i
a
t
e
d
 
w
i
t
h
 
t
h
e
 
*
*
P
C
B
 
L
a
y
e
r
*
*
 
e
n
t
r
y
 
(
a
c
c
e
s
s
e
d
 
b
y
 
c
l
i
c
k
i
n
g
 
i
n
 
t
h
e
 
c
e
l
l
)
 
t
o
 
s
e
l
e
c
t
 
t
h
e
 
t
a
r
g
e
t
 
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
 
P
C
B
 
l
a
y
e
r
.
 
I
f
 
s
e
t
 
t
o
 
*
*
N
o
t
 
I
m
p
o
r
t
e
d
*
*
 
,
 
t
h
e
 
i
m
p
o
r
t
e
r
 
w
i
l
l
 
i
g
n
o
r
e
 
t
h
e
 
r
e
l
a
t
e
d
 
s
o
u
r
c
e
 
l
a
y
e
r
.
Donut To Pad Conversion – when enabled by the below settings, arc circles (donuts) will be converted to pads that are sized to match the donut outline (outer diameter).
 
 
*
*
C
o
n
v
e
r
s
i
o
n
 
C
o
n
d
i
t
i
o
n
*
*
 
–
 
u
s
e
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
a
s
s
o
c
i
a
t
e
d
 
w
i
t
h
 
t
h
e
 
*
*
C
o
n
v
e
r
s
i
o
n
 
C
o
n
d
i
t
i
o
n
*
*
 
e
n
t
r
y
 
(
a
c
c
e
s
s
e
d
 
b
y
 
c
l
i
c
k
i
n
g
 
i
n
 
t
h
e
 
c
e
l
l
)
 
t
o
 
s
e
l
e
c
t
 
w
h
e
n
 
a
 
d
o
n
u
t
 
i
s
 
c
o
n
v
e
r
t
e
d
 
t
o
 
a
 
p
a
d
.
 
T
h
i
s
 
c
a
n
 
b
e
 
s
e
t
 
f
o
r
 
`
A
l
l
`
 
d
o
n
u
t
s
 
t
o
 
b
e
 
c
o
n
v
e
r
t
e
d
 
o
r
 
`
N
o
n
e
`
 
,
 
o
r
 
o
n
l
y
 
t
h
o
s
e
 
d
o
n
u
t
s
 
t
h
a
t
 
a
r
e
 
a
b
o
v
e
 
o
r
 
b
e
l
o
w
 
(
 
`
L
a
r
g
e
r
 
T
h
a
n
`
 
,
 
`
S
m
a
l
l
e
r
 
T
h
a
n
`
 
)
 
a
 
s
p
e
c
i
f
i
e
d
 
s
i
z
e
.
 
S
e
e
 
*
*
O
u
t
e
r
 
D
i
a
m
e
t
e
r
*
*
 
.
 
 
*
*
O
u
t
e
r
 
D
i
a
m
e
t
e
r
*
*
 
–
 
e
n
t
e
r
 
a
 
d
o
n
u
t
 
o
u
t
e
r
 
d
i
a
m
e
t
e
r
 
s
i
z
e
,
 
o
r
 
u
s
e
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
o
p
t
i
o
n
s
 
(
a
c
c
e
s
s
e
d
 
b
y
 
c
l
i
c
k
i
n
g
 
i
n
 
t
h
e
 
c
e
l
l
)
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
i
z
e
 
c
o
n
d
i
t
i
o
n
 
f
o
r
 
t
h
e
 
`
L
a
r
g
e
r
/
S
m
a
l
l
e
r
 
T
h
a
n
`
 
d
o
n
u
t
 
t
o
 
p
a
d
 
c
o
n
v
e
r
s
i
o
n
.
Right-click Menu – right-click context menu options apply to the currently selected table row.
 
 
*
*
L
a
y
e
r
*
*
 
o
p
t
i
o
n
s
 
–
 
c
o
n
v
e
r
s
i
o
n
 
t
a
r
g
e
t
 
l
a
y
e
r
s
 
a
r
r
a
n
g
e
d
 
i
n
 
f
u
n
c
t
i
o
n
a
l
 
g
r
o
u
p
s
 
(
 
`
S
i
g
n
a
l
`
 
,
 
`
M
e
c
h
a
n
i
c
a
l
`
 
,
 
e
t
c
.
)
.
 
U
s
e
 
t
h
e
 
s
u
b
-
m
e
n
u
s
 
f
r
o
m
 
e
a
c
h
 
g
r
o
u
p
 
t
o
 
s
e
l
e
c
t
 
t
h
e
 
m
a
p
p
e
d
 
l
a
y
e
r
.
 
I
f
 
s
e
t
 
t
o
 
*
*
N
o
t
 
I
m
p
o
r
t
e
d
*
*
 
,
 
t
h
e
 
i
m
p
o
r
t
e
r
 
w
i
l
l
 
i
g
n
o
r
e
 
t
h
e
 
r
e
l
a
t
e
d
 
s
o
u
r
c
e
 
l
a
y
e
r
.
 
 
*
*
C
o
n
v
e
r
t
.
.
.
*
*
 
-
 
t
h
e
 
o
p
t
i
o
n
s
 
a
r
e
 
t
h
e
 
s
a
m
e
 
t
h
a
t
 
a
r
e
 
a
v
a
i
l
a
b
l
e
 
f
r
o
m
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
a
s
s
o
c
i
a
t
e
d
 
w
i
t
h
 
e
a
c
h
 
*
*
C
o
n
v
e
r
s
i
o
n
 
C
o
n
d
i
t
i
o
n
*
*
 
e
n
t
r
y
 
(
s
e
e
 
a
b
o
v
e
)
.
### Additional Controls
Load Settings – click to load import mapping and donut conversion settings from an existing *.ini file.
Save Settings – click to save the current import mapping and donut conversion settings to a plain text *.ini file.
Export
An Altium Designer schematic or PCB document can be exported to the DXF/DWG file format. In an [Outputjob file](/documentation/altium-designer/preparing-for-manufacture/output-jobs) , click **[Add New Export Output]** and select an entry in the **AutoCAD dwg/dxf PCB** or **AutoCAD dwg/dxf Schematic** menu. The export outputs can then be generated directly from the file or as part of the [Project Release](/documentation/altium-designer/preparing-for-manufacture/design-release) process.
![](../../../reference-pics/Outjob_ExportOutputs_DXFDWG_AD24.webp)
Alternatively, select the **File » Export » DXF/DWG** command from the main menus of Altium Designer's schematic or PCB editor.
To export an Altium Designer schematic or PCB library to the DXF/DWG file format, select the
File » Export » AutoCAD
command from the main menus of the corresponding library editor.
Whether exporting as part of an OutJob file, or directly from the **File** menu, you will be able to configure options for the export in the associated *Export to AutoCAD* dialog.
When exporting from a schematic (or schematic library), configuration is performed using the following dialog: ![](../../../reference-pics/ExportToAutoCAD_AD19.webp) Set the version, format and units as required. For a schematic, to include the current template graphics in the exported AutoCAD file, ensure the **Include Template** option is enabled. After clicking **OK** , the [Export Documents dialog](../../../reference-pics/Export_Documents.webp) will open from where you can set the scope of Schematic documents to be exported.
When exporting from a PCB (or PCB library), configuration is performed using the following dialog: [![](../../../reference-pics/Dlg_ExportToAutoCAD_AD22.webp)](../../../reference-pics/Dlg_ExportToAutoCAD_AD22.webp) Options and Controls of the Export to AutoCAD Dialog **Options** **AutoCAD Version** – use the drop-down to select the version of AutoCAD that applies to the exported file. **Format** – use the drop-down to select the format ( **DWG** or **DXF** ) of the exported AutoCAD file. **Units** – select either **Imperial** or **Metric** units for the export conversion's dimensional data. **Holes** **Export pads and via holes** – enable to enable the export of Pad and Via hole data. **Degrees** - use the drop-down to choose the orientation of the pad and via holes in degrees. **Components** **Export as blocks** – components will be exported as single AutoCAD-compliant [Blocks](https://knowledge.autodesk.com/support/autocad/learn-explore/caas/CloudHelp/cloudhelp/2015/ENU/AutoCAD-Core/files/GUID-2DA2ADA1-C8CC-4E61-9598-06580FFD3544-htm.html) (grouped collections of primitive objects). **Export as primitives** – components will be exported as the primitive objects that form the component. **Tracks and Arcs** **Export with rounded ends** – enable to create AutoCAD line/arc objects with rounded ends. Note that the rounded ends are created by placing a small circular arc. If you intend to extract the line geometries in MCAD, use the square ends option. **Export with square ends** – enable to create AutoCAD line/arc objects with square ends. **Export With Zero Line Widths** **None** – no primitives will be exported with zero line widths. The line/arc width data in the DXF/DWG file will match the corresponding line/arc width data in the source PCB layout. **All** – all primitives in the PCB layout will be exported with a zero line width. **Selected** – only the selected primitives in the PCB workspace will be exported with a zero line width. **Pads And Vias** **Export with hatches** – pads and vias will be exported as AutoCAD hatch objects. **Export with polylines** – pads and vias will be exported as AutoCAD polyline objects. **Layers** **All On** – use the drop-down to determine what layers to include. For instance, if you would like to only include Signal Layers, select **&SignalLayers** . The included layers will be checked in the **Include** column. **Name -** displays the name of the available layer. A list of layers can be minimized by clicking on the parent layer name. **Type** - displays the layer type of each layer. Layers with the same types are usually listed alongside each other. **Include -** check the box corresponding to the selected layer to include it within the export process. Layer names that are used in AutoCAD export PCB outputs are the layer names defined in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . This feature is available when the `Exporters.AutoCAD.LayerNames` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
A DXF format file can also be imported to or exported from a [Draftsman document](/documentation/altium-designer/draftsman) using the **File » Import from DXF** and **File » Export to Dxf** commands from the main menus.
## Supported Versions of AutoCAD
Import/export of designs in DXF/DWG format is supported in the following versions of AutoCAD:
AutoCAD 2018 (DWG 2018 file format was introduced in this release).
AutoCAD 2013 (DWG 2013 file format was introduced in this release).
AutoCAD 2010 (DWG 2010 file format was introduced in this release).
AutoCAD 2007 (DWG 2007 file format was introduced in this release).
AutoCAD 2004 (DWG 2004 file format was introduced in this release).
AutoCAD 2000 (DWG 2000 file format was introduced in this release).
AutoCAD R14 (DWG R14 file format was introduced in this release).
AutoCAD R13 (DWG R13 file format was introduced in this release).
AutoCAD R12 (DWG R11/R12 file format was introduced in this release).
## Supported Object Types
The following DWG/DXF object types are supported when importing a design into or exporting a design from Altium Designer:
Arc
Circle
Dimension
Ellipse
Elliptical Arc
Hatch
Insert
Leader
Line
Multileader
Multiline
Multitext
Point
Polyline
Rectangle
Region
Solid
Spline
Text
Trace
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.