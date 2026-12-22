# Creating Circuit Connectivity in Your Schematics

_Source: https://www.altium.com/documentation/altium-designer/schematic/creating-circuit-connectivity_

It is the components and how they connect to each other that create your unique, electronic circuit. In the schematic, you create the logical representation of your design by connecting the component pins together; to design the printed circuit board, you place the physical components and create the same connectivity with the routing.
If you're learning how to structure your design and create connectivity, you might find the following pages helpful.
► Learn about [Validating Your Design Project](/documentation/altium-designer/schematic/design-validation)
► Learn about [Multi-sheet & Hierarchical Designs](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs)
► Learn about [Creating a Multi-channel Design](/documentation/altium-designer/schematic/creating-multi-channel-design)
► Learn about [Bundling Multiple Nets into Buses & Signal Harnesses](/documentation/altium-designer/schematic/buses-signal-harnesses)
► Learn about [Design Synchronization](/documentation/altium-designer/sch-pcb/keeping-synchronized)
## Physical and Logical Connectivity
On the schematic, you can create that connectivity by drawing a wire from one component to another - this is referred to as physical connectivity.
You can also connect one pin to another by placing a short Wire and a Net Label on each component pin. The software identifies these two net sections and connects them to form a single net. This type of connectivity is referred to as logical connectivity.
Physical connectivity allows a user to follow each wire as they study the circuit, but a lot of wires can result in a dense and busy schematic. On the other hand, Net Labels reduce the amount of wiring, but the user must scan the sheet to find all potential connections. As the designer, you are free to decide which connectivity model best suits your design, including a mixture of both techniques.
Place wires to create physical connectivity or use net labels to create logical connectivity.
As well as creating logical connectivity *within* a schematic sheet, there are also objects for creating logical connectivity *between* schematic sheets. The way this connectivity is created will depend on how you structure your schematic: either as a flat design or as a hierarchical design. More about this below.
![There are a number of different net identifiers that can be used to connect between sheets.](../../../reference-pics/PortConnections2.webp)
There are a number of different net identifiers that can be used to connect between sheets.
### Connectivity Insight
The Altium Designer [Connectivity Insight](/documentation/altium-designer/design-insight#connectivity_insight) functionality (part of the Design Insight feature) displays an instant view of the connection relationships within a project. Shown as a document tree with optional schematic previews, the selectable elements provide a quick and visual way to navigate through a project's connectivity structure.
In its [default setup condition](/documentation/altium-designer/preferences/system#design_insight) , the Connectivity Insight feature displays:
The related net connection information when the cursor hovers over a schematic connectivity object (wire, port, etc.).
A tree-based connectivity preview map when Alt+Double-click is used on the object.
Adding to this capability is a feature that is accessed by hovering over an object that belongs to a signal net then pressing **Ctrl+Alt** . This opens a selectable tree view. Click the desired sheet in the tree to quickly jump to that document.
[![](../../../reference-pics/DesignInsight_SelectableTreeView1_AD21.webp)](../../../reference-pics/DesignInsight_SelectableTreeView1_AD21.webp)
This feature can be enabled/disabled on the [System - Design Insight page](/documentation/altium-designer/preferences/system#design_insight) of the *Preferences* dialog by checking/unchecking the **Mouse Hover** option for the **Document Tree** entry.
![](../../../reference-pics/DesignInsight_DocumentTree.webp?s22656d1759435171979)
The net connectivity throughout a design can also be highlighted in all schematics by holding the
Alt
key when selecting a net by clicking on a wire (
Alt+Click
).
To select all electrically connected objects for a chosen point in the circuit, you can use the
Edit » Select » Connection
command from the main menus or the
Select Connection
command on the
Active Bar
. After clicking an object whose connected electrical objects you wish to have selected, all objects that are electrically connected to that chosen object will be selected, with filtering applied to dim all other objects on the sheet.
## Objects Used to Create Connectivity
The schematic editor includes the following objects that are used to create connectivity. Collectively these objects are referred to as *net identifiers* .
| Net Identifier | Function |
|---|---|
| Bus | Used to bundle a set of nets , for example, Data[0..7]. Nets must be named sequentially using a specific naming scheme (e.g., Data0, Data1,... Data7). This naming then dictates the Bus name, for example, Data[0..7]. |
| Bus Entry | Graphical device provided to support ripping two different nets from opposite sides of a bus line without creating a short between the two nets. Not required in other situations. |
| OffSheet Connector | Used to connect a net from one schematic sheet to another sheet (not within the same sheet). Only supports horizontal connectivity (flat designs). OffSheet Connectors have limited functionality when compared to Ports. |
| Net Label | A net identifier used to create connectivity to other Net Labels with the same name on the same schematic sheet. The net is automatically named by the Net Label. Net Labels can be placed on component pins, wires and buses. Note that Net Labels do not connect between sheets unless the project options are configured to use a Net Identifier Scope of Global . |
| Pin | Pins are placed in the schematic symbol editor to represent the physical pins on the component. Only one end of the pin is electrically active, which is sometimes referred to as the hot end of the pin. |
| Port | Used to connect a net from one schematic sheet to another. Connectivity can be vertical in a hierarchical design, or horizontal in a flat design (vertical and horizontal designs are explained below). Port names are used to name nets if the Allow Ports to Name Nets option is enabled in the Options tab of the Project Options dialog. in this situation, Ports will also connect within a schematic sheet, but they will not connect to Net Labels with the same name ( learn more ). |
| Power Port | Creates connectivity to every other power port of the same name, throughout the schematic project, regardless of the design structure. The net is automatically named by the Power Port. This net can be localized to a specific schematic sheet if required ( learn more ). |
| Sheet Entry | Placed within a Sheet Symbol, to create connectivity to a Port of the same name on that Sheet Symbol's child sheet. Sheet Entries are used as net names if the Allow Sheet Entries to Name Nets option is enabled in the Options tab of the Project Options dialog. |
| Signal Harness | Used to bundle any combination of nets , buses and lower-level signal harnesses. |
| Wire | A polyline electrical design primitive that is used to form electrical connections between points on a schematic. A Wire is analogous to a physical wire. |
Different types of net identifiers that have the same name do not automatically connect to each other. It depends on how the net naming options are configured. These options are discussed below.
Note that net names defined by net identifiers are case-insensitive. For example, if two wires have net labels `abc` and `ABC` added to them, they will be assigned to the same net `abc` (if the project's **Net Identifier Scope** allows this).
Avoid using the apostrophe ( `'` ) at the end of a net name since this character is a functional operator in the [query language](/documentation/altium-designer/query-language) , so an error might occur because another parameter is expected after this character.
**Net Label**
[![](../../../reference-pics/Sch_Obj-NetLabel_Examples.webp)](../../../reference-pics/Sch_Obj-NetLabel_Examples.webp)
Net labels identify and electrically connect different points in a schematic.
## Summary
Electrical connectivity between schematic component pins can be created by placing a wire between those pins. This is called physical connectivity since the pins are *physically* connected with a wire. Connectivity also can be created logically by using suitable net identifiers, such as net labels. As well as providing a human-friendly identifier for a net, a net label allows you to connect points on a circuit without actually physically wiring them together.
## Availability
Net labels are available for placement in the Schematic Editor only in the following ways:
Choose **Place** **»** **Net Label** from the main menus.
Click the **Net Label** button ( ![](../../../reference-pics/Btn_NetLabel.webp) ) in the graphic objects drop-down on the **Active Bar** located at the top of the design space. (Click and hold an **Active Bar** button to access other related commands. Once a command has been used, it will become the top-most item on that section of the **Active Bar** .)
Right-click in the design space then choose **Place** **»** **Net Label** from the context menu.
Click the ![](../../../reference-pics/Btn_NetLabel.webp) button on the **Wiring** toolbar.
## Placement
After launching the command, the cursor will change to a cross-hair and you will enter net label placement mode with a net label floating on the cursor:
Press **Tab** to open the **Net Label** mode of the *Properties* panel with the **Net** **Name** field selected and ready for editing; enter the new net name.
Position the net label so that its bottom-left corner touches the object to which you want to assign it then click or press **Enter** to place the net label.
Continue placing further net labels, or right-click or press **Esc** to exit placement mode.
Additional actions that can be performed during placement while the net label is still floating on the cursor and before the center point of the net label is anchored are:
Press the Tab key to pause the placement and access the Net Label mode of the Properties panel in which its properties can be changed on the fly. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the X or Y keys to flip the net label along the X-axis or Y-axis.
Press the Spacebar to rotate the net label counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in increments of 90°.
Considerations during placement:
The electrical hotspot on a net label is the lower left corner, therefore, this corner must touch the wire, bus, or signal harness for a valid connection to be made.
If the Net property of the net label is entered before it is placed and the value entered has a numeric ending, each subsequent net label will auto-increment this numeric value. This behavior is configured in the Auto-Increment During Placement options on the Schematic – General page of the Preferences dialog. For net labels, only the Primary field applies; the Secondary field applies when the object has multiple fields, such as a Pin.
## Graphical Editing
The net label can be edited graphically using what is known as *in-place* editing. To edit a net label string in place, click once to select, pause then click a second time to enter edit mode.
|  | Click once to select the string. |
|---|---|
|  | Pause, then click a second time to enter in-place edit mode. |
|  | The string has been selected, ready to type in a replacement string. |
Once editing is complete, press **Enter** or click away from the string to exit in-place editing mode.
This feature is available only if the
Enable In-Place Editing
option is enabled on the
Schematic – General
page of the
Preferences
dialog.
## Notes
Net labels create logical connectivity within a single schematic sheet; they do not create connectivity between schematic sheets. To do this, Ports must be used.
To negate (include a bar over the top of) a net label, use one of the following methods:
 
 
I
n
c
l
u
d
e
 
a
 
b
a
c
k
s
l
a
s
h
 
c
h
a
r
a
c
t
e
r
 
a
f
t
e
r
 
e
a
c
h
 
c
h
a
r
a
c
t
e
r
 
i
n
 
t
h
e
 
n
e
t
 
n
a
m
e
 
(
e
.
g
.
,
 
E
\
N
\
A
\
B
\
L
\
E
 
)
.
 
 
E
n
a
b
l
e
 
t
h
e
 
S
i
n
g
l
e
 
'
\
'
 
N
e
g
a
t
i
o
n
 
o
p
t
i
o
n
 
o
n
 
t
h
e
 
S
c
h
e
m
a
t
i
c
 
-
 
G
r
a
p
h
i
c
a
l
 
E
d
i
t
i
n
g
 
p
a
g
e
 
o
f
 
t
h
e
 
P
r
e
f
e
r
e
n
c
e
s
 
d
i
a
l
o
g
,
 
t
h
e
n
 
i
n
c
l
u
d
e
 
o
n
e
 
b
a
c
k
s
l
a
s
h
 
c
h
a
r
a
c
t
e
r
 
a
t
 
t
h
e
 
s
t
a
r
t
 
o
f
 
t
h
e
 
n
e
t
 
n
a
m
e
 
(
e
.
g
.
,
 
\
E
N
A
B
L
E
 
)
.
When individual nets form a bus, there are specific requirements as to how they are named. For more information, refer to the Bus page.
Net identifiers of different types do not automatically connect to one another even if they share the same name. For example, a net label named AGND will not automatically connect to a power port named AGND ; a wire must be placed to connect them.
**Net Label Properties**
![](../../../reference-pics/NetLabel_Prop_AD21.webp)
## Location
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
s
i
g
n
 
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
t
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
Rotation - use the drop-down to select the rotation.
## Properties
Net Name - use the drop-down to select the net name or enter the name directly.
Font - use the controls to select the desired font, font size, color, and attributes to bold, italicize, etc., if desired.
Justification - select the justification by clicking on an arrow that corresponds with the desired justification, or the circle to center.
**Off Sheet Connector**
![](../../../reference-pics/Sch_Obj-OffSheetConnector_Examples.webp)
Off Sheet Connectors are used to create connections between schematic sheets.
## Summary
An off sheet connector is an electrical design primitive. Off sheet connectors are used to connect nets across multiple schematic sheets that are descended from the same parent sheet symbol.
## Availability
Off sheet connectors are available for placement in the Schematic Editor only in the following ways:
Choose **Place** **»** **Off Sheet Connector** from the main menus.
Locate and use the **Off Sheet Connector** command ( ![](../../../reference-pics/Btn_OffSheetConnector.webp) ) on the **Active Bar** .
Right-click in the design space then choose **Place** **»** **Off Sheet Connector** from the context menu.
## Placement
After launching the command, the cursor will change to a cross-hair and you will enter off sheet connector placement mode with an off sheet connector floating on the cursor:
Press Tab to open the Off Sheet Connector mode of the Properties panel with the Net Name selected and ready for editing; enter the new net name.
Position the off sheet connector so that its electrical hotspot (the end held by the cursor) touches the wire to which you want to connect then click or press Enter to effect placement.
Continue placing further off sheet connectors or right-click or press Esc to exit placement mode.
Additional actions that can be performed during placement while the off sheet connector is still floating on the cursor are:
Press the Tab key to pause the placement and access the Off Sheet Connector mode of the Properties panel in which its properties can be changed on-the-fly. Click the workspace pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the X or Y keys to flip the off sheet connector along the X-axis or Y-axis.
Press the Spacebar to rotate the off sheet connector counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in increments of 90°.
If the Net property of the off sheet connector is entered before it is placed and the value entered has a numeric ending, each subsequent off sheet connector will auto-increment this numeric value. This behavior is configured in the **Auto-Increment During Placement** options on the [Schematic – General](/documentation/altium-designer/preferences/schematic#general_sch) page of the *Preferences* dialog. For off sheet connectors, only the **Primary** field applies; the **Secondary** field applies when the object has multiple fields, such as a Pin.
Note that the Cross Reference feature can be used to identify the location of interconnected ports, sheet entries and off sheet connectors. Learn more about [adding Cross References](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs#adding-cross-references) to your design.
## Graphical Editing
The off sheet connector can be edited graphically using what is known as *in-place* editing. To edit an off sheet connector string in-place, click once to select, pause, then click a second time to enter edit mode.
[![](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit1.webp)](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit1.webp) Click once to select the string.
[![](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit2.webp)](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit2.webp) Pause, then click a second time to enter in-place edit mode.
[![](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit3.webp)](../../../reference-pics/Sch_Obj-OffSheetConnector_InPlaceEdit3.webp) The string has been selected, ready to type in a replacement string.
The Off Sheet Connector can be edited in-place.
Once editing is complete, press **Enter** or click away from the string to exit in-place editing mode.
This feature is available only if the
Enable In-Place Editing
option is enabled on the
Schematic – General
page of the
Preferences
dialog.
Off sheet connectors do not have independent font properties; they use the Document Font properties (also referred to as the System Font) of the schematic sheet on which they are placed. Double-click in the sheet border to edit the **Document Options** in the *Properties* panel including the font.
## Notes
It is important to remember that although there are times when an off sheet connector and a sub-divided sheet symbol can be useful, they do have limitations. They will not properly form automatic component classes and these need to be recreated manually in the PCB, if you choose to use them.
To successfully connect a particular net across two or more sheets, the off sheet connectors on each sheet must be assigned to the same net.
Port Cross-References cannot be applied to off sheet connectors, therefore [Ports](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs#port) should be used where possible.
**Off Sheet Connector Properties**
[![](../../../reference-pics/Offhseet_Properties_21.webp)](../../../reference-pics/Offhseet_Properties_21.webp)
## Location
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
w
o
r
k
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
T
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
Rotation - use the drop-down to select the rotation. Choices are: 0 Degrees , 90 Degrees , 180 Degrees , and 270 Degrees .
## Properties
**Net Name** - enter the net name.
**Cross Ref** - this field displays cross reference values that are applied to the offsheet connector.
**Style** - use the drop-down to select the default from the available choices: `Left` or `Right` . Click on the color box to access a drop-down from which you can select the default color. When an OrCAD design is imported through the use of the *Import Wizard* , custom bi-directional off-sheet connectors are supported on the generated schematic document. Such off-sheet connectors will have the same graphics as in the original design and value **Custom** for their **Style** property. Learn more about [Importing a Design from OrCAD](/documentation/altium-designer/design-tools-interfacing/orcad-import) . When an xDX Designer design is imported through the use of the *Import Wizard* , custom off-sheet connectors are supported on the generated schematic document. Such off-sheet connectors will have the same graphics as in the original design and value **Custom** for their **Style** property. Learn more about [Importing a Design from xDX Designer or DxDesigner](/documentation/altium-designer/design-tools-interfacing/xdx-designer-import) . This feature is in Open Beta and available when the `Importer.UseCustomConnectors` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## General (Net)
Displays the properties of the nets assigned to the off sheet connector. Update as needed.
The
Power Net
and
High Speed
fields become available after a directive has been added to the object.
## Parameters (Net)
Selection buttons - click the desired objects to display in the grid.
Add - use the drop-down to add the desired object(s) then define the values.
The
Add
button becomes available after a directive has been added to the object.
If the Net property of the off sheet connector is entered before it is placed and the value entered has a numeric ending, each subsequent off sheet connector will auto-increment this numeric value. This behavior is configured in the
Auto-Increment During Placement
options on the
Schematic – General
page of the
Preferences
dialog. For off sheet connectors, only the
Primary
field applies; the
Secondary
field applies when the object has multiple fields, such as a Pin.
Note that the
Cross Reference
feature identifies the locations of interconnected
Ports
and positional grid references for interconnected off sheet connectors. For both types of schematic connection objects, the existing
Reports » Port Cross Reference » Add To Project
command adds a cross-reference parameter based on the target sheet name and a positional grid reference.
**Power Port**
[![A placed Power Port](../../../reference-pics/Sch_Obj-PowerPort_Placed.webp)](../../../reference-pics/Sch_Obj-PowerPort_Placed.webp) A placed Power Port
## Summary
A power port is an electrical design primitive. It is a special schematic object used to define a power or ground net. Power ports allow you to conveniently indicate a power net at any location in the design, which can then be connected to pins or wires. Power nets of the same name automatically connect throughout the design, except in the following two situations:
If a Power Port is specifically wired to a Port object in a hierarchical design (i.e. in a design with the **Net Identifier Scope** set to `Hierarchical` or in a design that contains sheet entries on the top sheet and with the **Net Identifier Scope** set to `Automatic` ), then that power net becomes local to the sheet on which it is placed – net connections beyond the sheet must then be defined by the wiring of the Port/Sheet Entry combination ( learn more ).
If the **Net Identifier Scope** is set to `Strict Hierarchical` . This sets all power nets to be local within each sheet. L earn more about Setting the Net Identifier Scope .
## Availability
Power ports are available for placement in the Schematic Editor in the following ways:
Click **Place** **»** **Power Port** from the main menus.
Click the ![](../../../reference-pics/PowerPortVCC_AD18.webp) button on the **Wiring** toolbar to place a bar-style power port, pre-assigned to the `VCC` net.
Click the ![](../../../reference-pics/PowerPortGND_AD18.webp) button on the **Wiring** toolbar to place a power ground style power port pre-assigned to the `GND` net.
Select a command in the power port drop-down in the **Active Bar** .
Click the ![](../../../reference-pics/Power_Sources_AD18.webp) button on the **Utilities** toolbar to access a drop-down providing an array of power port commands, including the various styles and several net-pre-assigned power ports.
Right-click in the design space then choose **Place** **»** **Power Port** from the context menu.
## Placement
After launching the command, the cursor will change to a cross-hair and you will enter power port placement mode. A power port symbol will appear floating on the cursor.
1. Position the object then click or press Enter to effect placement.
2. Continue placing further power ports or right-click or press Esc to exit placement mode.
Additional actions that can be performed during placement while the power port is still floating on the cursor are:
Press the Tab key to pause the placement and access the Power Port mode of the Properties panel from where its properties can be changed on the fly. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the Alt key to constrain the direction of movement to the horizontal or vertical axis depending on the initial direction of movement.
Press the Spacebar to rotate the power port counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in increments of 90°.
Press the X or Y keys to mirror the power port along the X-axis or Y-axis.
## Graphical Editing
This method of editing allows you to select a placed power port object directly in the design space then change its location graphically. Power ports are fixed with respect to their size and shape. As such, editing handles are not available when the power port object is selected:
[![A selected Power Port](../../../reference-pics/Sch_Obj-PowerPort_Edit.webp)](../../../reference-pics/Sch_Obj-PowerPort_Edit.webp) A selected Power Port
Click anywhere inside the dashed box then drag to reposition the power port as required. While dragging, the power port can be rotated ( Spacebar / Shift+Spacebar ) or mirrored ( X or Y keys to flip along the X-axis or Y-axis).
The assigned net for a power port object can be edited in place by:
 
 
1
.
 
S
i
n
g
l
e
-
c
l
i
c
k
i
n
g
 
t
h
e
 
p
o
w
e
r
 
p
o
r
t
 
t
o
 
s
e
l
e
c
t
 
i
t
.
 
 
2
.
 
S
i
n
g
l
e
-
c
l
i
c
k
i
n
g
 
a
g
a
i
n
 
(
o
r
 
p
r
e
s
s
i
n
g
 
E
n
t
e
r
 
)
 
t
o
 
e
n
t
e
r
 
t
h
e
 
i
n
-
p
l
a
c
e
 
e
d
i
t
i
n
g
 
m
o
d
e
.
 
S
u
f
f
i
c
i
e
n
t
 
t
i
m
e
 
b
e
t
w
e
e
n
 
e
a
c
h
 
c
l
i
c
k
 
s
h
o
u
l
d
 
b
e
 
g
i
v
e
n
 
t
o
 
e
n
s
u
r
e
 
t
h
a
t
 
t
h
e
 
s
o
f
t
w
a
r
e
 
d
o
e
s
 
n
o
t
 
i
n
t
e
r
p
r
e
t
 
t
h
e
 
t
w
o
 
s
i
n
g
l
e
-
c
l
i
c
k
s
 
a
s
 
o
n
e
 
d
o
u
b
l
e
-
c
l
i
c
k
 
(
w
h
i
c
h
 
w
o
u
l
d
 
o
p
e
n
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
)
.
 
 
3
.
 
T
o
 
f
i
n
i
s
h
 
e
d
i
t
i
n
g
 
i
n
-
p
l
a
c
e
 
t
e
x
t
,
 
p
r
e
s
s
 
E
n
t
e
r
 
o
r
 
u
s
e
 
t
h
e
 
m
o
u
s
e
 
t
o
 
c
l
i
c
k
 
a
w
a
y
 
f
r
o
m
 
t
h
e
 
p
o
w
e
r
 
p
o
r
t
.
This feature is available only if the
Enable In-Place Editing
option is enabled on the
Schematic – General
page of the
Preferences
dialog.
## Power Port Styles
The following graphical styles of power port are available and can be set by editing the object's **Style** property in the *Properties* panel.
The graphical symbol selected for a power port does not determine the net to which it is assigned. The net name must be explicitly set.
|  | Arrow |
|---|---|
|  | Bar |
|  | Circle |
|  | Earth |
|  | GOST Arrow |
|  | GOST Bar |
|  | GOST Earth |
|  | GOST Power Ground |
|  | Power Ground |
|  | Signal Ground |
|  | Wave |
The GOST-related styles allow you to comply with the regional standards (GOST) maintained by the Euro-Asian Council for Standardization, Metrology and Certification (EASC). These standards are adhered to by designers throughout the Commonwealth of Independent States (CIS).
## Notes
To negate a power port (include a bar over the top of its name), use one of the following methods:
 
 
I
n
c
l
u
d
e
 
a
 
b
a
c
k
s
l
a
s
h
 
c
h
a
r
a
c
t
e
r
 
a
f
t
e
r
 
e
a
c
h
 
c
h
a
r
a
c
t
e
r
 
i
n
 
t
h
e
 
n
e
t
 
n
a
m
e
 
(
e
.
g
.
,
 
`
V
\
C
\
C
\
3
\
`
 
)
.
 
 
E
n
a
b
l
e
 
t
h
e
 
*
*
S
i
n
g
l
e
 
'
\
'
 
N
e
g
a
t
i
o
n
*
*
 
o
p
t
i
o
n
 
o
n
 
t
h
e
 
[
S
c
h
e
m
a
t
i
c
 
-
 
G
r
a
p
h
i
c
a
l
 
E
d
i
t
i
n
g
 
p
a
g
e
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
p
r
e
f
e
r
e
n
c
e
s
/
s
c
h
e
m
a
t
i
c
#
g
r
a
p
h
i
c
a
l
_
e
d
i
t
i
n
g
)
 
o
f
 
t
h
e
 
*
P
r
e
f
e
r
e
n
c
e
s
*
 
d
i
a
l
o
g
,
 
t
h
e
n
 
i
n
c
l
u
d
e
 
o
n
e
 
b
a
c
k
s
l
a
s
h
 
c
h
a
r
a
c
t
e
r
 
a
t
 
t
h
e
 
s
t
a
r
t
 
o
f
 
t
h
e
 
n
e
t
 
n
a
m
e
 
(
e
.
g
.
,
 
`
\
V
C
C
3
`
 
)
.
When [updating the PCB document from schematics](/documentation/altium-designer/sch-pcb/keeping-synchronized) , the [Supply Nets design rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#supply_nets) is suggested to be added to each net containing a power port. This feature is available when the `Schematic.AutoGenerateSupplyNetsRule` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
**Power Port Properties**
[![](../../../reference-pics/PowerPort_Props_AD21.webp)](../../../reference-pics/PowerPort_Props_AD21.webp)
## Location
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
s
i
g
n
 
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
T
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
o
b
j
e
c
t
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
o
b
j
e
c
t
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
Rotation - use the drop-down to select the rotation.
## Properties
**Name** - the name of the power port. Use the eye icon to show/hide the name.
**Style** - use the drop-down to select the style of the power object. The preview image updates according to your choice. Click the color box to choose the color. When an OrCAD design is imported through the use of the *Import Wizard* , custom power ports are supported on the generated schematic document. Such power ports will have the same graphics as in the original design and value **Custom** for their **Style** property. Learn more about [Importing a Design from OrCAD](/documentation/altium-designer/design-tools-interfacing/orcad-import) . When an xDX Designer design is imported through the use of the *Import Wizard* , custom power ports connectors are supported on the generated schematic document. Such power ports connectors will have the same graphics as in the original design and value **Custom** for their **Style** property. Learn more about [Importing a Design from xDX Designer or DxDesigner](/documentation/altium-designer/design-tools-interfacing/xdx-designer-import) . This feature is in Open Beta and available when the `Importer.UseCustomConnectors` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
**Font** - use the controls to select the desired font, font size, color, and attributes to bold, italicize, etc., if desired.
## General (Net)
Displays the properties of the nets assigned to the power port. Update as needed.
The
Power Net
and
High Speed
fields become available after a directive has been added to the object.
## Parameters (Net)
Selection buttons - click the desired objects to display in the grid.
Add - use the drop-down to add the desired object(s) then define the values.
The
Add
button becomes available after a directive has been added to the object.
**Wire**
[![Wires are used to create electrical connectivity in a schematic.](../../../reference-pics/Sch_Obj-Wire_Wire.webp)](../../../reference-pics/Sch_Obj-Wire_Wire.webp) Wires are used to create electrical connectivity in a schematic.
## Summary
A wire is a polyline electrical design primitive that is used to form electrical connections between points on a schematic. It is analogous to a physical wire.
## Availability
Wires are available for placement in the Schematic Editor only in the following ways:
Choose Place » Wire from the main menus.
Click the Wire button ( ![](../../../reference-pics/Wire_button.webp) ) in the drop-down on the Active Bar located at the top of the design space. (Click and hold an Active Bar button to access other related commands. Once a command has been used, it will become the topmost item on that section of the Active Bar ).
Click the button on the Wiring toolbar.
Right-click in the design space then choose the Place » Wire command from the context menu.​
Using the Ctrl+W shortcut.
## Placement
After launching the command, the cursor will change to a cross-hair and you will enter wire placement mode. Placement is made by performing the following sequence of actions:
1. Click or press Enter to anchor the starting point for the wire.
2. Position the cursor then click or press Enter to anchor a series of vertex points that define the shape of the wire.
3. After placing the final vertex point, right-click or press Esc to complete placement of the wire.
4. Continue placing further wire objects or right-click or press Esc to exit placement mode.
5. Use the Backspace or Delete keys to remove the last wire segment placed.
### Placement Modes
When placing a wire, there are three 'manual' placement modes, two of which have Start and End sub-modes. The mode specifies how corners are created when placing wires and the angles at which wires can be placed. During placement:
Press **Shift+Spacebar** to cycle through the modes.
While in the `90 Degree` or `45 Degree` mode (known as true orthogonal modes), press **Spacebar** to cycle between the Start and End sub-modes.
During placement, the current placement mode is displayed in the Status bar. You can change modes at any time during wire placement.
In modes other than `Any Angle` , the line segment attached to the cursor is a *look-ahead* segment. The segment you are actually placing precedes this look-ahead segment.
[![45 degree mode](../../../reference-pics/Sch_Obj-Wire_Mode_45.webp)](../../../reference-pics/Sch_Obj-Wire_Mode_45.webp) 45 degree mode
[![90 degree mode](../../../reference-pics/Sch_Obj-Wire_Mode_90.webp)](../../../reference-pics/Sch_Obj-Wire_Mode_90.webp) 90 degree mode
[![Any angle mode](../../../reference-pics/Sch_Obj-Wire_Mode_Any.webp)](../../../reference-pics/Sch_Obj-Wire_Mode_Any.webp) Any angle mode
[![Auto Wire mode](../../../reference-pics/Wire_Edit_20.webp)](../../../reference-pics/Wire_Edit_20.webp) Auto Wire mode
There is also an `Auto Wire` mode that can be used to route quickly from the previous segment end to the point where the cursor is clicked using the *Point to Point Router* . The path of the route will be the most efficient possible while avoiding existing placed objects on the sheet. When placing a wire, press **Shift+Space** to rotate through placement modes. After entering the **Auto Wire** placement mode, press **Tab** . Pressing **Tab** while in this mode to configure applicable options in the *Point to Point Router Options* dialog.
![The Point to Point Router Options dialog](../../../reference-pics/Point_to_point_Router_Options_AD18.webp)
The *Point to Point Router Options* dialog
Time Out After (s) - the time out setting prevents spending an indefinite amount of time trying to calculate a path. Enter the desired number of seconds; the default is 3.
Avoid cutting wires - use to avoid running new wire over many existing wires. At the L end of the scale, the wire placement will not discriminate against existing wires. At the H end of the scale, the wire placement will avoid existing wires. Drag the marker from one end of the scale to the other or to any desired location in-between.
### Guided Wiring
Schematics have a definable electrical grid that makes it easy to define electrical connections between objects. As you are placing a wire, when the wire falls within the electrical grid range of another electrical object, the cursor will snap to the fixed object and a Hot Spot (blue cross) will appear.
[![](../../../reference-pics/Sch_Obj-Wire_GuidedWiring_20.webp)](../../../reference-pics/Sch_Obj-Wire_GuidedWiring_20.webp)
The Hot Spot guides you to where a valid connection can be made and automatically snaps the cursor to electrical connection points.
The electrical grid can be defined on the **General** tab of the *Properties* panel in **Document Option** s mode. It is recommended that you set the electrical grid to be slightly smaller than the current snap grid or it can become difficult to position electrical objects one snap grid apart.
The range of attraction, or distance within which an object will electrically snap to the hotspot of another electrical object, can be defined using the
Snap Distance
field, in the
General
section of the
Properties panel
(when no objects are selected on the sheet). It is recommended that you set this 'object snapping' range to be slightly smaller than the current snap grid, or it becomes difficult to position electrical objects one snap grid apart. Object snapping can be toggled on or off using the
Shift+E
keyboard shortcut, or by enabling/disabling the
Snap
option (above the
Snap Distance
field in the
Properties
panel).
## Graphical Editing
This method of editing allows you to select a placed wire object directly in the design space and change its size and/or shape graphically.
When a wire object is selected, the following editing handles are available.
[![A selected Wire ready for graphical editing.](../../../reference-pics/Sch_Obj-Wire_Edit.webp)](../../../reference-pics/Sch_Obj-Wire_Edit.webp) A selected Wire ready for graphical editing.
Click and drag A to reposition the end points of the wire.
Click and drag B to move a wire vertex. The end points will remain anchored.
Click and drag on a wire segment to grab that segment and reposition it. The end points and other vertices will remain anchored.
Right-click on a vertex point then choose the Edit Wire Vertex n command to access the Wire dialog with the entry for the nth vertex selected ready for editing. Edit the vertex and/or other properties of the wire as needed. Refer to the Wire Properties section to learn more.
Click and hold on a vertex then press Delete on the keyboard to remove that vertex.
To move an entire wire, click and hold on the un-selected wire then move to the new location.
### Information About Dragging
While dragging, hotspots are used to provide a visual indication of where auto-junctions are going to be created.
Unnecessary/redundant auto-junctions are removed after dragging has ceased.
#### Indication of New Auto-Junction Creation
Depending on the affected wiring, performing a drag operation may result in the creation of auto-junctions at new locations. To provide visual feedback on where these new junction instances will be, hotspots are used. Enable the use of these hotspots and their color for wires and buses in the **Auto-Junctions** region on the [Schematic - Compiler](/documentation/altium-designer/preferences/schematic#compiler) page of the *Preferences* dialog.
### Selecting and Removing
With the wire selected, click on a segment to individually select that segment. This wire 'sub-selection' is distinguished by the associated editing handles becoming red in color.
[![Individual segment sub-selection.](../../../reference-pics/Sch_Obj-Wire_EditSegment.webp)](../../../reference-pics/Sch_Obj-Wire_EditSegment.webp) Individual segment sub-selection.
The associated vertices for the segment can then be edited directly using the [SCH List panel](/documentation/altium-designer/editing-multiple-design-objects#list_panels) with any changes appearing immediately on the schematic.
You also can perform removal of selected wire segments with the tap of the **Delete** key. You can delete multiple segments across different wires - ensure that each is selected ( **Shift+Click** twice on each subsequent segment to include it in the overall segment selection). Auto-junctions are also accounted for - allowing you to remove a segment of a wire up to that junction only (and including that junction if only two other wire segments would otherwise remain connected to it).
Considering a T-junction, which is formed by three wire segments and a junction - removal of one wire segment will result in the removal of the junction. The remaining two wire segments will be merged to form a single segment.
A wire segment also can be removed through the use of the [Break Wire feature](/documentation/altium-designer/schematic/placement-editing-techniques#break_wire) ( **Edit » Break Wire** ), by first setting the **Cutting Length** option to **Snap To Segment** on the [Schematic - Break Wire](/documentation/altium-designer/preferences/schematic#break_wire) page of the *Preferences* dialog.
## Autojunctions
A T-junction in a wire is automatically connected by a junction (Compiler-Generated Junction). If the **Break Wires At Autojunctions** option is enabled on the [Schematic - General](/documentation/altium-designer/preferences/schematic#general_sch) page of the *Preferences* dialog, an existing wire segment will be broken into two at the point where an autojunction is inserted. For example, when making a T-Junction, the perpendicular wire segment will be broken into two segments, one on each side of the junction. With the **Break Wires At Autojunctions** option disabled, the wire segment will remain unbroken at the junction.
**Wire Properties**
[![](../../../reference-pics/wire_prop_21_0.webp)](../../../reference-pics/wire_prop_21_0.webp)
## General (Net)
Displays the properties of the nets assigned to the wire.
Hover the cursor over a placed wire to display its Net Name and Physical Name in a tooltip.
The **Power Net** and **High Speed** fields become available after a [parameter set or differential pair directive](/documentation/altium-designer/schematic/directives#pcb_related_directives) has been added to the object.
When [updating the PCB document from schematics](/documentation/altium-designer/sch-pcb/keeping-synchronized) , the [Supply Nets design rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#supply_nets) is suggested to be added to each net with the **Power Net** parameter enabled. This feature is available when the `Schematic.AutoGenerateSupplyNetsRule` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Vertices
Width - use the drop-down to select the desired width. Click the color box to select the desired color for the object.
Vertices Grid - lists all of the vertex points currently defined for the object in terms of:
 
 
I
n
d
e
x
 
-
 
t
h
e
 
a
s
s
i
g
n
e
d
 
i
n
d
e
x
 
o
f
 
t
h
e
 
v
e
r
t
e
x
 
(
n
o
n
-
e
d
i
t
a
b
l
e
)
.
 
 
X
 
-
 
t
h
e
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
f
o
r
 
t
h
e
 
v
e
r
t
e
x
.
 
C
l
i
c
k
 
t
o
 
e
d
i
t
.
 
 
Y
 
-
 
t
h
e
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
f
o
r
 
t
h
e
 
v
e
r
t
e
x
.
 
C
l
i
c
k
 
t
o
 
e
d
i
t
.
Add - click to add a new vertex point. The new vertex will be added below the currently focused vertex entry and will initially have the same X,Y coordinates as the focused entry. Click to remove the currently selected vertex.
## Parameters (Net)
Selection buttons - click the desired objects to display in the grid.
Add - use the drop-down to add the desired object(s) then define the values.
The
Add
button becomes available after a directive has been added to the object.
**Compiler Generated Junction**
[![The schematic compiler automatically adds junctions at each T-junction to complete the electrical connection.](../../../reference-pics/Sch_Obj-CompilerGeneratedJunction_CompilerGeneratedJunction_highlighted.webp)](../../../reference-pics/Sch_Obj-CompilerGeneratedJunction_CompilerGeneratedJunction_highlighted.webp)
The schematic compiler automatically adds junctions at each T-junction to complete the electrical connection.
## Summary
A junction is an electrical design primitive. It is a small circular object used to join intersecting wires (or buses, or signal harnesses) on a schematic sheet. A Compiler generated junction is a junction that is automatically placed by the Auto-junctioning feature when two wires/buses/signal harnesses are connected in a T-type fashion, or when a wire/bus/signal harness connects orthogonally to a pin, power port or other electrical object.
## Availability
This type of junction is placed automatically by the Schematic Editor's Auto-junctioning feature. As such, it is not a design object that can be accessed and placed by the user.
## Placement
Compiler-generated junctions are placed automatically whenever a T-junction occurs during wiring, such as 2 wires/buses/signal harnesses meeting in a T, or a wire/bus/signal harness orthogonally crossing the end of a component pin or another electrical object, such as a Power Port.
If the
Break Wires At Autojunctions
option is enabled, on the
Schematic - General
page of the
Preferences
dialog, an existing wire/bus/signal harness segment will be broken into two at the point where an autojunction is inserted. For example, when making a T-Junction, the perpendicular wire/bus/signal harness segment will be broken into two segments, one each side of the junction. With this option disabled, the wire/bus/signal harness segment will remain unbroken at the junction.
## Editing
A Compiler generated junction cannot be edited in the usual manner (via a dialog or graphically on the schematic sheet). The display properties of compiler generated junctions are configured on the **Schematic - Compiler** page of the *Preferences* dialog, as shown in the image below. Note that disabling the display of compiler generated junctions does not break the electrical connection at that junction point.
[![Configure the display options for compiler generated junctions (auto-junctions) in the Preferences dialog.](../../../reference-pics/Comp_20.webp)](../../../reference-pics/Comp_20.webp) Configure the display options for compiler generated junctions (auto-junctions) in the *Preferences* dialog.
### Indication of New Auto-Junction Creation
Depending on the affected wiring, performing a drag operation may result in the creation of auto-junctions at new locations. To provide visual feedback on where these new junction instances will be, hotspots are used. Enable the use of these hotspots, and specify their color - for wires and buses - also as part of your preferences.
[![Control the display of predicted auto-junctioning during drag operations.](../../../reference-pics/Comp_20_0.webp)](../../../reference-pics/Comp_20_0.webp) Control the display of predicted auto-junctioning during drag operations.
![Example showing predicted new auto-junctions resulting from a drag operation.](../../../reference-pics/Auto_Generate_20_static.webp)
Example showing predicted new auto-junctions resulting from a drag operation.
### Visual Indication of Connectivity Change
While dragging a component, it is possible to inadvertently drag a little to far, or off-course, resulting in an unintended auto-junction, and a potentially fatal change to the connectivity of a circuit. To provide a timely and graphical indication of the status of connectivity while performing a drag, a couple of icons are used:
![](../../../reference-pics/ConnectivityOKIcon.webp) - *OK* - the drag operation is not altering the connectivity of the circuit.
![](../../../reference-pics/ConnectivityAlertIcon.webp) - *Alert* - the drag operation is causing a change to the connectivity of the circuit.
The applicable icon is displayed near to the cursor as you drag.
This feature requires the
Display When Dragging
option to be enabled in the
Auto-Junctions
region on the
Schematic - Compiler
page of the
Preferences
dialog.
The benefit of having the alert symbol displayed near the cursor, rather than at the point of connectivity change, is that you get a visual warning for a change that may well be occuring in an area of the circuit beyond the currently viewable area of the workspace.
[![Providing a visual warning that a drag operation will result in a change to connectivity.](../../../reference-pics/IMU_conn_20.webp)](../../../reference-pics/IMU_conn_20.webp)
Providing a visual warning that a drag operation will result in a change to connectivity.
### Converting Cross Junctions
You can quickly convert a 4-way junction (created with wire or bus objects), into two adjacent 3-way junctions. To do this, select the **Tools » Convert » Convert Cross Junctions** command from the main menus. After launching the command, the *Junctions Conversion* dialog will appear. Use this dialog to determine the scope of the conversion (current document, project documents, or all open schematic documents), and whether all potential 4-way junctions are considered, or only those associated to selected wires/busses in the target documents. Once conversion options are configured as desired, clicking **OK** in the dialog will effect conversion.
When converting based on selected objects, you must select all wire (or bus) segments that enter the 4-way junction.
![The Junctions Conversion dialog](../../../reference-pics/Junctions_Conversion_AD19.webp)
The *Junctions Conversion* dialog
#### Options/Controls of the Junctions Conversion dialog
##### Scope
Sheet Scope - choose one of the following options to determine the scope of the update:
 
 
C
u
r
r
e
n
t
 
D
o
c
u
m
e
n
t
 
-
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
e
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
 
o
n
l
y
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
i
t
s
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
.
 
 
P
r
o
j
e
c
t
 
D
o
c
u
m
e
n
t
s
 
-
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
e
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
 
a
s
 
w
e
l
l
 
a
s
 
a
l
l
 
o
t
h
e
r
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
s
 
i
n
 
t
h
e
 
a
c
t
i
v
e
 
p
r
o
j
e
c
t
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
t
h
e
i
r
 
r
e
s
p
e
c
t
i
v
e
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
s
.
 
S
c
h
e
m
a
t
i
c
s
 
t
h
a
t
 
a
r
e
 
c
u
r
r
e
n
t
l
y
 
c
l
o
s
e
d
 
w
i
l
l
 
b
e
 
o
p
e
n
e
d
.
 
 
O
p
e
n
 
D
o
c
u
m
e
n
t
s
 
-
 
u
p
d
a
t
e
 
t
h
e
 
a
c
t
i
v
e
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
 
a
s
 
w
e
l
l
 
a
s
 
a
l
l
 
o
t
h
e
r
 
o
p
e
n
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
s
 
(
r
e
g
a
r
d
l
e
s
s
 
o
f
 
p
a
r
e
n
t
 
p
r
o
j
e
c
t
)
 
w
i
t
h
 
c
h
a
n
g
e
s
 
t
o
 
t
h
e
i
r
 
r
e
s
p
e
c
t
i
v
e
 
c
u
r
r
e
n
t
 
t
e
m
p
l
a
t
e
s
.
Selection - use the drop-down to choose the desired objects of the scope:
 
 
S
e
l
e
c
t
e
d
 
O
b
j
e
c
t
s
 
-
 
s
e
l
e
c
t
 
o
n
l
y
 
t
h
e
 
o
b
j
e
c
t
s
 
t
h
a
t
 
a
r
e
 
s
e
l
e
c
t
e
d
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
s
h
e
e
t
(
s
)
 
f
r
o
m
 
S
h
e
e
t
 
S
c
o
p
e
 
.
 
 
A
l
l
 
O
b
j
e
c
t
s
 
-
 
s
e
l
e
c
t
 
a
l
l
 
o
b
j
e
c
t
s
 
i
n
 
t
h
e
 
s
e
l
e
c
t
e
d
 
s
h
e
e
t
(
s
)
 
f
r
o
m
 
S
h
e
e
t
 
S
c
o
p
e
 
.
##### Options
Miter Size - enter a value to define the size of the miter.
## How The Design Structure Affects the Connectivity
*Related page:* [Multi-sheet & Hierarchical Designs](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs)
If the design does not fit onto a single schematic sheet, it can be spread over multiple sheets. There are two distinct models for organizing and creating connectivity in a multi-sheet schematic: either as a flat design, which you can think of as one large schematic sheet that has been cut up into a number of smaller sheets; or as a hierarchical design, where the sheets are linked in a grandparent-parent-child type structure.
Multi-sheet designs are implemented by placing a [Sheet Symbol](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs#sheet_symbol) on the parent sheet, which represents and links to the child sheet, as shown in the image below.
[![Sheet Symbols represent (and link to) lower-level sheets. In a flat design, this structure can only be one level deep; in a hierarchical design, there is no limit to the depth.](../../../reference-pics/Heirarchy-1600.webp)](../../../reference-pics/Heirarchy-1600.webp)
Sheet Symbols represent (and link to) lower-level sheets. In a flat design, this structure can only be one level deep; in a hierarchical design, there is no limit to the depth.
So just what determines if a design is flat or hierarchical? This is done by setting the Net Identifier Scope to define how you want the sheet-to-sheet connectivity to be created. Set this in the [Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) tab of the *Project* *Options* dialog.
It is important to remember that for hierarchical designs, a project can contain only one top sheet. All other source documents must be referenced by sheet symbols. When performing a design validation, the
Multiple Top Level Documents violation check
can be used to flag if this is not the case. In addition, no sheet symbol may reference the sheet it's on or any sheet higher up the ladder, as this will create an irresolvable loop in the structure.
### Flat Design
*Related page:* [Multi-sheet & Hierarchical Designs](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs)
A design is referred to as a flat design when the connectivity is created directly from one sheet to another sheet. It does not pass through Sheet Symbols on the parent sheet. In a flat design, the sheet symbols simply represent (and reference) the child sheets. All sheets in the design appear at the same level in the *Projects* panel because there is no hierarchy. Both of the images below show a flat design.
Flat designs are simpler to create. A flat design can include a top sheet with a Sheet Symbol for each child sheet, but this is optional since this top sheet is not used to create sheet-to-sheet connectivity. For a small design that only has two or three schematic sheets in it, you might decide that a top sheet does not add any value. Once the sheet count gets higher, a top sheet can help the reader understand the functionality of the circuit design from the way that the logical blocks (Sheet Symbols) are arranged on the sheet.
![The same design, shown without a top sheet (left) and with a top sheet (right) - both are examples of a flat design.](../../../reference-pics/ProjectStructure_NoTopSheet_AD19_0.webp) ![Projects panel showing a simple project that is a flat design, with a top sheet](../../../reference-pics/ProjectStructure_TopSheet_AD19_0.webp)
The same design, shown without a top sheet (left) and with a top sheet (right) - both are examples of a flat design.
In a flat design, the connections between the sheets can be created by Ports, Offsheet Connectors, Power Ports, and Net Labels, as shown in the image above with the magnifying glass. The recommended approach is to use Net Labels *within* each sheet and Ports to connect *between* sheets. Ports offer more features than Off-Sheet Connectors, including the ability to add [Port Cross References](/documentation/altium-designer/sch-cmd-crossreferencecrossreference-ad#add_port_references_to_current_sheet) , which adds a `SheetName[GridReference]` to each port, referring to a matching port on another sheet, as shown in the image below.
There is no limit to the number of sheets in a flat design.
[![Port Cross References have been added next to each Port indicating the target sheet and grid reference for the matching Port.](../../../reference-pics/PortCrossReferences.webp)](../../../reference-pics/PortCrossReferences.webp)
Port Cross References have been added next to each Port indicating the target sheet and grid reference for the matching Port.
A design is flat when the connectivity is directly from one sheet to another. This connective behavior is defined by setting the Net Identifier Scope to `Automatic` , `Flat` or `Global` . Note that if you choose to use a mixture of Ports and Net Labels to create sheet-to-sheet connectivity, you cannot use the `Automatic` option. In this situation, you must manually set the **Net Identifier Scope** to `Global` .
### Hierarchical Design
*Main page:* [Multi-sheet & Hierarchical Designs](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs)
A design is referred to as hierarchical when the sheet-to-sheet connectivity is from a Sheet Symbol down to the child sheet referenced by that Sheet Symbol. At the net level, the connectivity is created between a Sheet Entry in that Sheet Symbol and a Port with the same name as the sheet entry on the child sheet. This type of connectivity is also referred to as vertical connectivity since the sheet-to-sheet connectivity that is created is only up and down between a parent sheet and its child sheet.
[![In a hierarchical design, the net-level connectivity is from a Sheet Entry on the parent sheet down to a matching Port on the child sheet.](../../../reference-pics/Heirarchy-NetConnectivity-1600.webp)](../../../reference-pics/Heirarchy-NetConnectivity-1600.webp)
In a hierarchical design, the net-level connectivity is from a Sheet Entry on the parent sheet down to a matching Port on the child sheet.
Hierarchical designs have two major strengths.
1. The first is the ability to show the reader the functionality of the design in the way that the schematic sheets have been structured and presented as logical blocks (Sheet Symbols). The top-level schematic presents the design as a set of high-level functional blocks with the arrangement of the blocks reflecting their place in the traditional left-to-right, input-to-output flow of the overall circuit. These blocks can be further broken down into smaller blocks. if required, allowing the lowest level schematics that carry the components to have a relatively simple structure with a low component count. Because each sheet is relatively simple, the measured sheet size can be kept small, which is a big advantage when it comes to printing the schematic.
2. The other major advantage is that it is generally much easier to trace a signal through a hierarchical design since the reader only needs to match a Sheet Entry on the parent sheet to the Port on the child sheet, and can trace the signal along the wiring within each sheet.
There is extra work in building up a hierarchical design. The Sheet Symbols require Sheet Entries and the top sheet must be wired to carry the signals from one Sheet Symbol to another. The software includes a tool to help keep the Sheet Entries synchronized with the child-sheet Ports ( **Design » Synchronize Sheet Entries and Ports** for all Sheet Symbols, or right-click on a Sheet Symbol then choose **Sheet Symbol Actions » Synchronize Sheet Entries and Ports** for a single Sheet Symbol). It also includes tools to help break down a larger design into small chunks ( **Edit » Refactor » Move Selected Subcircuit to Different Sheet** ). To learn more about these restructuring and refactoring tools, refer to the [Design Refactoring](/documentation/altium-designer/schematic/design-refactoring) page.
A hierarchical design can be any depth and include any number of schematic sheets.
A design is hierarchical when the sheet-to-sheet connectivity is only between Sheet Entries on the parent sheet and matching Ports on the child sheet. This connective behavior is defined by setting the Net Identifier Scope to `Automatic` , `Hierarchical` or `Strict Hierarchical` .
### Multi-channel Design
*Main article:* [Creating a Multi-channel Design](/documentation/altium-designer/schematic/creating-multi-channel-design)
It is not unusual for an electronic design to include repeated sections of circuitry. It might be a stereo amplifier or a 64-channel mixing desk. This type of design is fully supported by a feature set known as *multi-channel design* . In a multi-channel design, you capture the repeated circuit once then instruct the software to repeat it by either placing multiple Sheet Symbols that all reference the same child schematic, or by configuring a single Sheet Symbol to repeat the referenced child schematic the required number of times. The compiled design is expanded out in the computer's memory with all components and connectivity repeated the required number of times in accordance with the [user-defined naming scheme](/documentation/altium-designer/accessing-defining-managing-project-options#multi_channel) .
[![On the left, there are four Sheet Symbols all referencing the same child sheet (PortIO.SchDoc). On the right, the InputChannel.SchDoc is repeated eight times by the Repeat keyword.](../../../reference-pics/MultiChannel_Multiple.webp)](../../../reference-pics/MultiChannel_Multiple.webp) [![An example of a multi-channel design where the child schematic is repeated by including the Repeat keword in its Sheet Symbol](../../../reference-pics/MultiChannel_Repeat.webp)](../../../reference-pics/MultiChannel_Repeat.webp)
On the left, there are four Sheet Symbols all referencing the same child sheet (PortIO.SchDoc). On the right, the InputChannel.SchDoc is repeated eight times by the **Repeat** keyword.
The logical design that you capture is never actually flattened; it always remains as a multi-channel schematic. When you transfer it to PCB layout the physical components and nets are stepped out the required number of times, and you have full access to the cross-probing and cross-selecting tools available for [Working Between the Schematic and the Board](/documentation/altium-designer/sch-pcb) . There is also a tool in the PCB editor to replicate the placement and routing of one channel across all other channels, with the ability to easily move and reorient an entire channel. Refer to the [multi-channel design](/documentation/altium-designer/schematic/creating-multi-channel-design) document to learn more about multi-channel design.
A multi-channel design must be hierarchical because the software uses this structural model to instantiate the channels in memory.
For a multi-channel design, set the **Net Identifier Scope** to `Automatic` , `Hierarchical` or `Strict Hierarchical` .
The duplication of components and nets is resolved by the software using the naming scheme selected on the **Multi-Channel** tab of the *Project Options* dialog.
### Setting the Net Identifier Scope
*Dialog page:* [Options for Project](/documentation/altium-designer/accessing-defining-managing-project-options#options)
The software uses the current setting of the **Net Identifier Scope** to establish how connectivity is created between the schematic sheets. The **Net Identifier Scope** is configured in the [Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) tab of the *Project Options* dialog ( **Project » Project Options** ).
[![Select the Net Identifier Scope mode to suit the structure of your design.](../../../reference-pics/Options_NetIdentifierScope_AD20.webp)](../../../reference-pics/Options_NetIdentifierScope_AD20.webp)
Select the **Net Identifier Scope** mode to suit the structure of your design.
The behavior of the `Global` , `Flat` and `Hierarchical` options are shown in the images below.
[![Simple examples of how connectivity is created for each of the three main modes: Global, Flat, Hierarchical.](../../../reference-pics/Connectivity_NetsPortsGlobal.webp)](../../../reference-pics/Connectivity_NetsPortsGlobal.webp) [![Configuring the Net Identifier Scope, example of what connects with the Flat option](../../../reference-pics/Connectivity_Flat.webp)](../../../reference-pics/Connectivity_Flat.webp) [![Configuring the Net Identifier Scope, example of what connects with the Hierarchical option](../../../reference-pics/Connectivity_Hierarchical.webp)](../../../reference-pics/Connectivity_Hierarchical.webp)
Simple examples of how connectivity is created for each of the three main modes: Global, Flat, Hierarchical.
As well as the three options mentioned above, there is also an `Automatic` option. Generally, it is better to leave the **Net Identifier Scope** set to `Automatic` . The software will select the most appropriate of the three options based on the structure of the sheets and the presence/lack of Ports and Sheet Entries.
When set to `Automatic` , the software automatically selects which of the three main net identifier modes to use based on the following criteria:
If there are sheet entries on the top sheet, Hierarchical is used.
If there are no sheet entries but there are ports present, Flat is used.
If there are no sheet entries and no ports, Global is used.
The `Strict Hierarchical` mode localizes all power ports to each sheet. In this mode, you must wire all the power and ground nets onto each child sheet using Ports and Sheet Entries. You can also do this for selective sheet(s) by not using the `Strict Hierarchical` mode, but still placing Sheet Entry(s) + Port(s) for the power net(s) you want to localize. Learn more about Power Nets .
## How Nets are Named
Each time you place a wire between component pins, you are creating connectivity. Every net in the design is given a name. If you have not placed a net identifier that can be used to name the net, the software names that net based on one of the pins in the net, for example, `NetR7_1` as shown in the image below. If the component designator is changed at some stage, that system-generated net name is also changed and these changes must be passed between the schematic and PCB to keep everything in sync.
![Nets without a net identifier are assigned a system-generated name based on one of the pins in the net.](../../../reference-pics/NetName_SystemAssigned_AD18_0.webp)
Nets without a net identifier are assigned a system-generated name based on one of the pins in the net.
Net Labels always name the net to which they are attached. The default point of attachment is the bottom left corner of the Net Label, which is indicated by a small cross during movement.
For other net identifiers, they name the net if the appropriate option is enabled in the **Netlist Options** section of the [Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) tab of the *Project Options* dialog.
Different types of net identifiers do not automatically connect with each other. For example, a Port called `Inta` will not connect to a Net Label called `Inta` even if the **Allow Ports to Name Nets** option in the *Project* *Options* dialog is enabled. They must be connected by a wire. An example is shown in the images below.
[![](../../../reference-pics/NotConnected_port.webp)](../../../reference-pics/NotConnected_port.webp) [![](../../../reference-pics/connected_Port.webp)](../../../reference-pics/connected_Port.webp)
### Multiple Net Identifiers on a Net
You cannot have multiple Net Labels with different names on the same net within a schematic sheet. This situation will be detected and flagged as an error during validation. However, it is legitimate to have multiple net identifiers on a net on different sheets on which the net appears.
This ability allows you to:
Change the name of a net at different levels in the hierarchy to better reflect its function on that sheet.
Reuse a child schematic sheet without needing to rename nets on it.
The default setting is to assume that multiple net identifiers are not allowed. If they are detected during validation, a warning will be given. If you require them for your design, you will need to either:
Change the setting of the Nets with multiple names error check on the Error Reporting tab of the Project O ptions dialog or,
Suppress specific warnings by placing a No ERC Marker on each warning then choosing Specific Violations on the No ERC mode of the Properties panel to define the errors to suppress. Note that No ERC markers can be placed by right-clicking on a warning listed in the Messages panel or by right-clicking on the wavy colored line marking a violation on the schematic sheet. Their shape and color can be changed in the Properties panel when the No ERC marker is selected.
### Options for Controlling the Naming of the Nets
*Dialog page:* [Project Options](/documentation/altium-designer/accessing-defining-managing-project-options#options)
Ultimately, each net can have only one name on the PCB (one PCB net cannot have two names unless you are intentionally connecting two nets with a Net Tie). The software automatically resolves nets with multiple names to have only a single name in the project, but it may not be the name you expect. There are a number of options available to control how the name is chosen in the **Netlist Options** section of the **Options** tab of the *Project Options* dialog. Refer to the [Project Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) dialog page for more details about each of the options.
A good approach to setting these options is to enable the **Allow Ports to Name Nets** and the **Higher Level Names Take Priority** options. Combine these with sensible usage of Net Labels on significant nets on each sheet to ensure that all of the important nets, including those that traverse sheets, are named, and that the names assigned on the higher-level schematics are used on the lower-level schematics.
When there are multiple net naming options enabled, the precedence for naming nets is as follows:
If the Power Port Names Take Priority option is off, the order is Net Labels, Power Ports, Ports, Pins.
If the Power Port Names Take Priority option is on, the order is Power Ports, Net Labels, Ports, Pins.
## Two Separate Nets That Have the Same Name
Another net naming issue that can arise is when the same net name has been used on different schematic sheets to label different nets. This will be detected during validation by the `Duplicate Nets` error check. You cannot transfer a design to the PCB with this condition present. Those two separate nets will be merged into a single PCB net during design transfer.
This situation can be resolved by enabling the **Append Sheet Numbers to Local Nets** option on the [Options](/documentation/altium-designer/accessing-defining-managing-project-options#options) tab of the *Project Options* dialog. With this option enabled, all local nets have the value of the SheetNumber parameter appended to their name, as shown in the images below.
![Example of how a duplicated net name, Input, appears on the schematic Editor tab](../../../reference-pics/DuplicateNets1.webp) ![Example of how a duplicated net name, Input, appears on the schematic compiled tab](../../../reference-pics/DuplicateNets2.webp)
Since the net label **Input** has been used on multiple sheets, the **Append Sheet Numbers to Local Net** option has been enabled to prevent a Duplicate Nets error.
The effect of this can be seen by clicking on the complied sheet tab (right image), note that _2 has been appended to the net name.
The **Append Sheet Numbers to Local Nets** option will work only if each schematic sheet has been assigned a unique SheetNumber. The SheetNumber parameter is assigned on the **Parameters** tab of the [Document Options mode of the Properties panel](/documentation/altium-designer/schematic/setting-up-document#properties_panel) for each schematic sheet. As an alternative to manually assigning a unique number to each schematic sheet, run the **Tools » Annotation » Number Schematic Sheets** command, which opens the [Sheet Numbering for Project](/documentation/altium-designer/schematic/numbering-sheets) dialog. This dialog can be used to assign unique SheetNumbers (a simple numeric value for each sheet) and DocumentNumbers (typically used for company-assigned document numbering) to all sheets.
## Intentionally Connecting Two Nets
There are situations when you need to intentionally connect two different nets. This is not a simple naming issue. It is when two nets need to be shorted as a design requirement. An example could be when you need to connect an Analog ground and a Digital ground in a controlled way.
This is achieved by connecting the two nets through a Net Tie component. A Net Tie component is nothing more than a controlled short circuit, allowing you to decide the location on the board where the nets connect. On the schematic, the Net Tie component has two or more pins, with each pin connected to one of the nets to be shorted. The **Component Type** property of the component is set to `Net Tie` , as shown below.
[![A Net Tie component being used to route a single clock to two FPGA clock pins on the schematic.](../../../reference-pics/NetTie_SCH_AD20.webp)](../../../reference-pics/NetTie_SCH_AD20.webp)
A Net Tie component being used to route a single clock to two FPGA clock pins on the schematic.
Note that the pins are *not* wired to each other on the schematic (they are not shorted on the schematic), but they *are* connected together within the PCB footprint.
On the PCB side, the footprint has the same number of pads as the schematic symbol has pins with copper between them. In the example image below, this is achieved by connecting two square pads with a length of track. This is done within the footprint in the PCB library editor. The PCB **Component Type** property is also set to `Net Tie` .
The software automatically ignores short circuits created within a Net Tie PCB component, therefore, a DRC error is not created.
![The same Net Tie component on the PCB; the pads (selected) in the Net Tie footprint are shorted with a track.](../../../reference-pics/NetTie_PCB_AD19_0.webp)
The same Net Tie component on the PCB; the pads (selected) in the Net Tie footprint are shorted with a track.
When a Net Tie component is used to connect two different nets, each net retains its own name throughout the schematic and on the PCB.
When creating the Net Tie symbol and footprint, there are two Net Tie Component Type modes: one to include the Net Tie in the BOM (for example, if the Net Tie is a shorting jumper), the other to exclude it from the BOM (if the Net Tie is simply a length of copper) - select the required Component Type.
When routing the Net Tie on the board, any of the routing modes can be used to route away from a Net Tie pad. To route into a Net Tie pad, you must switch to the Ignore Obstacle mode.
► [Demonstration of routing a Net Tie component](/documentation/altium-designer/pcb/routing/interactive#connecting-two-nets-with-a-net-tie-component)
## 
## Power Nets
The default behavior of the settings is to assume that power nets are global, i.e. you want them to be available on every schematic sheet. To access a power net, place a [Power Port](/documentation/altium-designer/schematic/creating-circuit-connectivity#power_port) with the required net name, then wire the components to that power port. When the design is compiled, all of the pins connected to each power net will be connected, across all of the sheets in the project.
![It's the net name that determines to which net a power port is connected, not the Style of the symbol - the three highlighted power ports all connect to the GND power net.](../../../reference-pics/PowerNets1-highlight.webp)
It's the net name that determines to which net a power port is connected, not the Style of the symbol - the three highlighted power ports all connect to the GND power net.
### Localizing a Power Net - Globally
As mentioned previously, power nets can be localized to each schematic sheet in a hierarchical design by selecting the `Strict Hierarchical` option for the [Net Identifier Scope](/documentation/altium-designer/accessing-defining-managing-project-options#options) . This approach localizes all power nets on every sheet, so they must be manually wired together, using the same approach as signal nets. If they are not wired together, there will be a `Duplicate Net Name` error for each power net present on each schematic sheet. You will also need to adjust the [Connection Matrix](/documentation/altium-designer/accessing-defining-managing-project-options#connection_matrix) settings to allow Ports to be connected to Power Ports.
![If the Net Identifier Scope is set to Strict Hierarchical,](../../../reference-pics/Sch_StrictPowerNets-combo_AD18_0.webp)
If the **Net Identifier Scope** is set to `Strict Hierarchical` , every power net must be wired to every sheet on which they are used.
#### Connecting a Localized Power Net Between Sheets
You connect a power net that has been localized in a hierarchical design in the same way as any other net, from a port on the child sheet to a sheet entry in the sheet symbol on the parent sheet. Note that for power nets, this technique only supports individual power nets, not power nets that have been bundled into a bus ( ![](../../../reference-pics/PowerNets_NetlistNo.webp) ).
If you are creating a multi-channel design and want to supply a unique, individual power net to each channel using the `Repeat` statement (as shown below), this is supported because you are only passing one net into each channel through the sheet entry-port combination. As long as the design only attempts to connect an individual power net from parent to child through each sheet entry-port combination, it will netlist correctly.
[![Localized power nets can be distributed to each channel in a multi-channel design, if they travel up-down the hierarchy as individual nets, not as a bus.](../../../reference-pics/PowerNets_NetlistYes.webp)](../../../reference-pics/PowerNets_NetlistYes.webp) Localized power nets can be distributed to each channel in a multi-channel design, if they travel up-down the hierarchy as individual nets, not as a bus.
If you prefer to bundle multiple power nets into a bus and transfer that bus through the design hierarchy, those nets must be standard nets, they cannot connect using power ports.
### Localizing a Power Net - Individually
A specific power net in a hierarchical design (i.e. in a design with the **Net Identifier Scope** set to `Hierarchical` or in a design that contains sheet entries on the top sheet and with the **Net Identifier Scope** set to `Automatic` – learn more about Setting the Net Identifier Scope ) can also be localized on a specific sheet by wiring the Power Port to a Port on that schematic sheet.
![Here the 3V3 power net has been localized for just this sheet, so it must also be manually wired on the parent sheet. The GND and 5V nets remain as global power nets.](../../../reference-pics/Sch_LocalPowerNet.webp)
Here the 3V3 power net has been localized for just this sheet, so it must also be manually wired on the parent sheet. The GND and 5V nets remain as global power nets.
### Power Nets and Hidden Power Pins
Older versions of Altium's design software included features and options to support the use of hidden schematic component pins. This feature was useful when a design had a single power net and a single ground net, allowing all the power pins on all devices to be automatically connected to their respective nets by hiding those power pins. It was most popular on multi-part components, freeing you from having to display the power pins for these components on the schematic.
Today, electronic designs typically have multiple power and ground nets. These nets are not simply routed to the relevant power pins; power delivery is now a critical aspect of successful board design.
As the nature of designing [power delivery networks](/documentation/altium-designer/analyzing-pcb/pi-analysis/pdn-analyzer-cst) has changed, the need to be able to hide component pins and have the software automatically connect them has dropped off to the point where most designers oppose this practice. Because of this, the software no longer supports defining a pin as hidden and pre-assigning its net name. Older projects that use this design approach will still netlist correctly when they are opened in the latest version of Altium's design software.
## Dynamic Compilation
*Related page:* [Validating Your Design Project](/documentation/altium-designer/schematic/design-validation)
When you connect two pins with a wire, you are drafting your design intentions, not creating an actual net. The net is not created until the project is compiled. As well as extracting details about the components and how they are connected, compiling also extracts detailed component and design parametric information. The compiled model of the project is referred to as the Unified Data Model.
The design data model is incrementally updated after each user operation through dynamic compilation - creating what is referred to as the Dynamic Data Model (DDM). There is no manual compilation of the project involved, it is all done automatically. The design connectivity model is incrementally updated after each user operation, courtesy of dynamic compilation. For a design project, the automatic compilation process performs three functions:
1. Instantiates the design hierarchy.
2. Establishes net connectivity between all the design sheets.
3. Builds an internal Dynamic Data Model (DDM) of the design.
This ensures that any design changes that are made are immediately reflected in the *Navigator* and *Projects* panel.
In order to check for logical, electrical, and drafting errors between the DDM and compiler settings, you must validate the project. This command is accessed by choosing the **Project » Validate Project** command from the main menus or by right-clicking over the entry for a project in the Projects panel, and choosing the **Validate Project** command from the context menu.
Any violations that are detected by the Compiler will be listed as warnings and/or errors in the *Messages* panel. The Compiler uses the options defined on the [Error Reporting](/documentation/altium-designer/accessing-defining-managing-project-options#error_reporting) and [Connection Matrix](/documentation/altium-designer/accessing-defining-managing-project-options#connection_matrix) tabs of the *Project* *Options* dialog (as applicable to the project type), when checking the source documents for violations.
### The Dynamic Data Model
A fundamental element of the software is the Unified Data Model (UDM). Through the automatic instance of dynamic compilation, a single, cohesive model is created, which sits central to the design process. Data within the model can be accessed and manipulated by the various editors and services within the software including the schematic and the PCB. Rather than using a separate data store for each of the various design domains, the UDM is structured to accommodate all information from all aspects of the design, including the components and their connectivity. This single, cohesive model that sits central to the design process is created as a result of dynamic design compilation. It means that the Unified Data Model is available from the moment a project is opened and should not require additional manual compilation – a true Dynamic Data Model (DDM). Therefore, the model is incrementally updated (compiled) after each user operation. You can freely place, wire, rearrange, rename, add, and delete content from your schematic design.
The PCB design compilation process is managed by code outside of the schematic and PCB editors. There are a number of advantages to this approach, with the biggest being that the Unified Data Model of the design sits outside of the individual schematic and PCB editors. The UDM includes detailed descriptions of every component in the design and how they connect to each other.
[![The software manages the connective data across the schematic and the PCB.](../../../reference-pics/Sch_And_Pcb.webp)](../../../reference-pics/Sch_And_Pcb.webp)
The software manages the connective data across the schematic and the PCB.
The following locations and operations do not require any additional manual actions in terms of design compilation as compilation is dynamic:
Navigator and Projects panel
ActiveBOM
Performing ECO
Cross-probing
Net color highlighting
Pin swapping
Component cross reference
To refresh the project view and *Navigator* panel after dynamic compilation, use the **Refresh** command from the right-click menu of the *Projects* and *Navigator* panels. To refresh the project view and *Navigator* panel after dynamic compilation automatically, enable the `Schematic.DynamicCompiler.Navigator.Autorefresh` option in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Place a [compile mask](/documentation/altium-designer/schematic/directives#compile_mask) to *hide* sections of the design that are not ready for error checking or transfer to the PCB editor. When you are ready, click the control to collapse the mask, exposing the circuit to be included in the compilation process and design transfer.
Compile masks belongs to a class of objects called [design directives](/documentation/altium-designer/schematic/directives) . Use these to add design-level instructions (directions) to the schematic, such as: membership of a net class, identifying a location where the compiler is to ignore a specific violation, identifying a group of nets that are differential pairs, etc. Hover over the image for a demonstration of a compile mask.
[![](../../../reference-pics/CompileMask2.webp)](../../../reference-pics/CompileMask2.webp)
So how do you interact with the Unified Data Model, for example, to trace a net through the design? You do that through the *Navigator* panel.
### Examining the Connectivity
*Panel page:* [Navigator panel](/documentation/altium-designer/sch-pcb/navigator-panel)
If the design is large and spread over many sheets, it can become difficult to follow and verify the connectivity in the design. To help with this process, you can use the [Navigator panel](/documentation/altium-designer/sch-pcb/navigator-panel) is used. The panel gives a view of the entire, compiled design.
The basic approach to using the panel is to:
Set the browsing behavior by clicking the ![Ellipsis button on the Navigator panel, click to configure the navigation preferences](../../../reference-pics/Btn_DotDotDot_Navigator_AD18_0.webp) button at the top of the panel to open the Preferences dialog and enable your preferred Highlight Methods . Alternatively, right-click on the object of interest in the panel, and use the menu options to configure the navigation behavior, as shown in the image below.
Set the scope of your browsing in the Documents for region of the panel to browse the entire design select Flattened Hierarchy .
Click on a component in the Instance section of the list to jump to that component, expand the component to locate, or jump to a pin.
Click on a net or bus in the Net /Bus section to jump to that net or bus.
Hold the Alt key as you click to jump to that object on both the schematic and the PCB.
[![Click on a component or net in the Navigator panel to locate that component or net, and trace the connectivity through the design. Right-click to access display options. Hover the cursor over the image to show navigating to a component on the schematic and the PCB simultaneously (hold Alt as you click in the Navigator panel to include the PCB object).](../../../reference-pics/NavigatorConnectivity_AD19_0.webp)](../../../reference-pics/NavigatorConnectivity_AD19_0.webp)
Click on a component or net in the *Navigator* panel to locate that component or net, and trace the connectivity through the design. Right-click to access display options. Hover the cursor over the image to show navigating to a component on the schematic and the PCB simultaneously (hold **Alt** as you click in the *Navigator* panel to include the PCB object).
### Navigating Components on the Board
As well as locating components on the schematic and the PCB (if **Alt** is held) from the *Navigator* panel, you can also navigate pins/components/nets/buses/harnesses on the PCB, directly from the schematic.
For example, as you click to locate a component on the schematic, you can also locate that same component on the PCB.
To do this:
Enable the Selecting option in the Highlight Methods , and also your preferred options in the Cross Select Mode section in the System - Navigation page of the Preferences dialog.
Enable Cross Selection ( Tools » Cross Select Mode ) in both the schematic and PCB editors.
![These options configure the navigation and cross selection behavior.](../../../reference-pics/Dlg_Prefs_HighlightOptions_AD18_0.webp)
These options configure the navigation and cross selection behavior.
Now as you select pins/components/nets/buses/harnesses on the schematic, those objects will also be selected on the PCB, as shown in the image below.
![Selecting components and nets on the schematic, those objects are also selected on the PCB. Cross selection also works from the PCB to the schematic.](../../../reference-pics/Navigate_Sch_PCB_2_AD19_0.webp)
Selecting components and nets on the schematic, those objects are also selected on the PCB. Cross selection also works from the PCB to the schematic.
### Searching for Components and Nets in the Project Structure
Navigate through the structure in the panel to find a Component or Net of interest, and then double-click on the object to show the instance(s) of that object in the project's schematic documents. Use the options on the [System - Navigation](/documentation/node/322074#navigation) page of the *Preferences* dialog to specify the object highlighting behavior (Zoom, Dim, Select, etc.).
[![](../../../reference-pics/AD_ObjectSelect1_19-0.webp)](../../../reference-pics/AD_ObjectSelect1_19-0.webp)
Right-click in the design space and select the
Clear Filter
option to remove object highlighting/selection in the schematic or PCB editor.
Project object navigation is also available in the [Navigator panel](/documentation/altium-designer/sch-pcb/navigator-panel) , which provides a detailed hierarchical structure of design objects and their associated data. The [System - Navigation](/documentation/node/322074#navigation) preference settings determine the object highlighting the behavior of both the *Project* and *Navigator* panels.
### Connection Highlighting
The connectivity navigation option shows the connection relationships of an object selected in the *Projects* panel. Double-click on an entry, such as Net, in the panel's object hierarchy list to highlight its interconnections in the schematic.
The preview feature is enabled by the **Connectivity Graph** option in the **Highlight Methods** section of the [System – Navigation](/documentation/node/322074#navigation) page of the *Preferences* dialog. Select the additional Include **Power Parts** option to also see the connectivity of power objects that are associated with the selected object.
[![](../../../reference-pics/AD_ConnectiveGraph1_19-0.webp)](../../../reference-pics/AD_ConnectiveGraph1_19-0.webp)
### Global Net Highlighting
The net connectivity throughout a design can be highlighted in all schematics by holding the Alt key when selecting a net by clicking on a wire ( **Alt+Click** ). All schematic instances of the net are highlighted, while other objects are dimmed, to visibly indicate the signal/power propagation in the design using one simple action.
Net highlighting is cleared by clicking in free space, and its behavior is determined by the **Highlight Methods** settings on the [System - Navigation page](/documentation/altium-designer/system-navigation-preferences) of the *Preferences* dialog. Note that unchecking the **Dimming** option will disable the net highlighting feature.
### Cross Probing and Cross Selecting
As well as being able to select from one editor to the other (cross selection), Altium Designer also supports Cross Probing. Cross Probing has two modes, continuous (remain in the source editor) and jump-to (jump to the target editor). You can also cross probe from various panels and dialogs, for example, the *Messages* panel and the *Engineering Change Order* dialog. To learn more, refer to the [Cross Probing and Selecting](/documentation/altium-designer/sch-pcb/cross-probing-selecting) page.
## Configuring the Color of Nets
*Main page:* [Applying Color to the Nets](/documentation/altium-designer/sch-pcb/using-net-highlight-color)
To help make the schematic more readable and make it easier to work with nets and routes in the PCB editor, color can be applied to schematic wiring, and the PCB nets and routes.
A highlight color can be applied to a net or a bus in the schematic editor using the commands in the **View » Set Net Colors** sub-menu, as shown in the image below. These colors can be transferred to the PCB editor at any time, via the **Update PCB** command.
In the PCB editor, the default color and visibility of the **Connection Lines** is configured in the **System Colors** section of the PCB [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) . Note that this default color is applied when the nets are created (during initial design transfer from schematic), the color of existing connection lines will not change if this option is changed.
In the PCB editor, the color applied to each net is displayed in the [Nets mode](/documentation/altium-designer/pcb/understanding-connectivity#browsing_nets_using_the_pcb_nets_panel) of the *PCB* panel. Look for the color behind the checkbox next to the net name, as shown in the bottom right corner of the image below.
The color is always applied to the unrouted nets (connection lines). To display the color on the routed nets, enable the checkbox next to the net name in the *PCB* panel, and configure the display options in the [Board Insight Color Overrides](/documentation/altium-designer/preferences/pcb-editor#board_insight_color_overrides) page of the *Preferences* dialog. In the image below, the override color Base Pattern is set to **Solid** , and the Zoom Out Behavior is set to **Override Color Dominates** .
[![The net colors applied in the schematic are transferred to the PCB by the Update PCB command. Configure the PCB Color Override features to control how they are displayed on the board.](../../../reference-pics/NetColorOverride3.webp)](../../../reference-pics/NetColorOverride3.webp) The net colors applied in the schematic are transferred to the PCB by the Update PCB command. Configure the PCB Color Override features to control how they are displayed on the board.
Press
F5
to toggle the Net Color Override feature on / off, in both the schematic and PCB editors. You may need to also perform a screen refresh (
End
).
### Changing the Color of the PCB Nets
It is not always possible to apply color to the schematic wiring and transfer it to the PCB. In this situation, color can still be applied to connection lines and routing in the PCB editor. To change the color of a net after the design has been transferred, double click on the net name in the **Nets** mode of the *PCB* panel. The color of an individual net can be edited in the [Edit Net dialog](/documentation/altium-designer/pcb/understanding-connectivity#Edit_Net_Dlg) .
To change the color of multiple nets, use the **Nets** mode of the *PCB* panel:
Use standard Windows multi-select techniques ( Shift+click or Ctrl+click ) to select multiple net classes or multiple individual nets.
Right-click on a selected object and choose the Change Net Color command from the context menu, to assign a new color to the selected nets.
Right-click a second time and choose Display Override » Selected On , to enable the color override feature for the selected nets.
![Improve the visibility of nets by changing the color of their connection lines, and enabling the display override feature.](../../../reference-pics/NetColour2.webp)
Improve the visibility of nets by changing the color of their connection lines, and enabling the display override feature.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.