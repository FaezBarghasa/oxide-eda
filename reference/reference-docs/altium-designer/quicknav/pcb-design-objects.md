# QuickNav - PCB Design Objects

_Source: https://www.altium.com/documentation/altium-designer/quicknav/pcb-design-objects_

This page provides quick reference information about the design objects that can be used in a PCB document and PCB Library document (where applicable), giving you a means to quickly navigate to more detailed information about each.
## Graphical Overview
The following slides provide a collated visual of commonly used PCB design objects.
| ❯ ❮ 1 Javascript |
|---|
| Design objects that are commonly used in a PCB document and PCB Library document (where applicable). |
### Notes
1. You can also place a reuse block or a snippet, where available, into a PCB document. For more information, see [Working with Reuse Blocks & Snippets](/documentation/altium-designer/schematic/design-reuse/reuse-blocks-snippets) .
2. Some objects are not placed in the traditional sense (i.e. from a **Place** menu or the **Active Bar** ). For example, Cartesian and Polar grids are defined from the *Properties* panel for the board (with no object selected). Tuning objects (accordion, sawtooth and trombone patterns) are 'placed' as part of [interactive length tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning) .
3. The board shape, split lines and bending lines (not shown above) are also defined, rather than placed, when in *Board Planning Mode* (shortcut key: **1** ).
4. There is a single text object that can be defined in two modes - `String` or `Text Frame` . Also, a barcode is not a separate design object; rather it is a representation/mode of a placed text object.
## Key Objects Slideshow
The slides below display a variety of design objects highlighted 'in action' within a real board. A high-level intro to each object is given, along with a link to more detailed information. Note that focus is primarily on the objects that you will use more regularly when laying out your physical boards.
| ❯ ❮ 1 Javascript |
|---|
| Component The component footprint defines the space and connection points needed to mount the physical component on the printed circuit board. It is a group object made up of a collection of simple primitive objects, which could include pads, lines and arcs, as well as other design objects. The pads provide the mounting and connection points for the component pins. Additional design primitives, such as lines and arcs, are often included to define the outline of the component shape on the component overlay (silkscreen) layer. Learn more... Component Designator & Comment The Designator and Comment fields are child parameter objects of a PCB component. The designator is used to uniquely identify each placed component to distinguish it from all other components placed in the PCB document. The comment is used to add additional information to a placed component. Both comment and designator are configured after the parent component object is placed. They are not design objects that you can directly place. Learn more... 3D Body A 3D body object is used as a container into which a standard-format generic 3D model, including STEP, SOLIDWORKS and Parasolid format models, can be imported to represent the three-dimensional shape of the physical component that is mounted on the assembled PCB. The actual 3D shape is displayed when the editor is switched to 3D display mode. If the physical component has been defined using a 3D body object, three-dimensional component clearance checking can be performed. Learn more... Track A track segment is a straight line of a defined width. Tracks are placed on a signal layer to form the electrical interconnections, or routing, between component pads. Tracks also are used in group design objects, such as dimensions. Learn more... Pad Pads are used for affixing the component to the board and for creating the interconnection points from the component pins to the routing on the board. A pad can exist on a single layer as a surface mount device pad, or it can be a three-dimensional thru-hole pad, having a barrel-shaped body in the Z-plane (vertical) with a flat area on each (horizontal) copper layer. The barrel-shaped body of the pad is formed when the board is drilled and thru-plated during fabrication. In the X and Y planes, a pad can have one of the predefined shapes (e.g., Round, Rectangle, Octagonal, Rounded Rectangle, Donut, Chamfered Rectangle) or you can make your own custom pad shape . Pads can be used individually as free pads in a design or, more typically, they are used in the PCB Library editor, where they are incorporated with other primitives into component footprints. Learn more... Via Vias are used to form a vertical electrical connection between two or more electrical layers of a PCB. Vias are three-dimensional objects and have a barrel-shaped body in the Z-plane (vertical) with a flat ring on each (horizontal) copper layer. The barrel-shaped body of the via is formed when the board is drilled and through-plated during fabrication. In the X and Y planes, vias are circular, like round pads. The key difference between a via and a pad is that as well as being able to span all layers of the board (top to bottom), a via can also span from a surface layer to an internal layer or between two internal layers. Learn more... Polygon Pour A polygon pour is used to create a solid or hatched (lattice) area on a PCB layer, using either region objects or a combination of track and arc objects. Also referred to as a copper pour, a polygon pour is similar to a region except that it can fill irregularly shaped areas of a board as it automatically pours around existing objects, connecting only to objects on the same net as the polygon pour. On a signal layer, you can place a solid polygon pour to define an area for carrying large power supply currents, or as a ground-connected area for providing electromagnetic shielding. Hatched polygon pours are commonly used for ground purposes in analog designs. Learn more... Region A region, also known as a solid region, is a polygonal-shaped object. It can be placed on a signal layer to define an area of solid copper to be used to provide shielding or to carry large currents. Positive regions can be combined with tracks or arc segments and be connected to a net. In the PCB Library editor, regions can be used to create custom pad shapes on copper layers or special mask shapes on the solder and paste masks. On non-electrical layers, regions can be used to define custom shapes for tasks such as logos. When placed as a negative, a region can create a cutout (a void) in a polygon pour. In this mode, the region will not be filled with copper when the polygon is poured. When used as a negative region for a board cutout (by placing it on the multi-layer), it defines an area that becomes a hole through the finished board. Learn more... Keepout A keepout in PCB design is a user-defined area or perimeter placed (using keepout arc, fill, region and track objects) in the layout that copper objects cannot intersect. Typically included to control the area used by automated copper placement actions, such as polygon pours and interactive routing, a keepout also represents an invalid location when manually placing copper objects. Keepouts are ideal for defining non-routable board regions (such as electrically sensitive or high voltage areas), specifically exposed copper locations such as in fiducials and testpoints, or mechanically incompatible areas (such as mounting holes or the corners of a PCB). Learn more... Text A text object places a single-line string or multi-line text frame on the selected layer in a variety of display styles and formats including popular barcoding standards. It can be user-defined text or a special type of string, referred to as a special string that can be used to display board or system information or the value of user parameters on the board. The text frame is a resizeable rectangular area that can contain multiple lines of text and can automatically wrap and clip text to keep it within the bounds of the frame. Learn more... Barcode The software provides the ability to place barcode symbols directly onto a PCB on any layer, allowing barcodes to be easily imprinted on a PCB as part of the manufacturing process. Barcodes are commonly used to tag and identify PCBs, streamlining inventory tracking for example through the use of automated scan-machines. A barcode is placed within a PCB document as a text object whose Font Type is set to BarCode . Different types of barcodes are supported: linear barcodes, QR codes, and data matrix codes. Learn more... Room A room is a region that assists in the placement of components. Rectangular or polygonal type rooms can be placed on either the top or bottom layer of the board and can either be placed empty (associating components at a later stage) or placed around components in the design (automatically associating them with the room). Alternatively, orthogonal, non-orthogonal and rectangular-shaped rooms may be created automatically, based on selected components in the design space. Learn more... Tuning Object (Pattern) The Interactive Length Tuning and Interactive Diff Pair Length Tuning features provide a dynamic means of optimizing and controlling net or differential pair lengths by allowing variable amplitude tuning patterns to be inserted, according to the available space, rules and obstacles in your design. Once placed, a tuning pattern (accordion, sawtooth, trombone) becomes a selectable object that can be modified. Learn more... Dimension A dimension object is comprised of one or more string and track segments. A variety of dimension objects are supported to provide for different design requirements, with each offering a high-level of customization of the arrows and text. When dimensioning an object, anchor points become available that highlight where the dimension can be attached. A dimension's value (where applicable) automatically updates as its start or end points are moved. Likewise, if the position of an object that a reference point of the dimension is anchored to is changed, the dimension will update and expand/contract to reflect this. Learn more... Embedded Board Array An Embedded board array is a design object that you place into the PCB design space and link to an existing board file. It stamps out the linked board from 1 to n times at the specified spacing. By placing multiple embedded board arrays you can also create a fabrication panel of different boards, or the same board can be laid out in a step and turn pattern. Layer stack, dimensioning, V-groove, and route information can also be added to this 'manufacturing panel' PCB. The embedded board array(s) used to create a representation of the manufacturing panel should be placed on a separate PCB document within the existing or alternate PCB project. This document should be considered the manufacturing 'hub' for other PCB documents that contain the actual designs. Learn more... Bond Wire Bond wires are used in designs of hybrid boards with chip-on-board (CoB) technology. This feature allows you to create a component with defined die pads and, once placed on a schematic and synchronized (through ECO) to the PCB, can be wired to regular pads (or any copper) on the main board using bond wires. Multiple bond wires can emanate from the same die pad and, conversely, multiple bond wires can finish on the same copper on the main board. Learn more... |
## PCB Document Commenting
A comment can be applied to an object, a specific point, or an area in a PCB document. A comment is a user-added note that may be replied to by other users. Comments promote collaboration between users without altering the shared data itself, because comments are stored by the connected Workspace independently of that data. Comments are posted, replied to, and managed directly within the design space using a contextual commenting window in conjunction with the *Comments and Tasks* panel.
For more information, refer to the [Document Commenting](/documentation/altium-designer/document-commenting) page.
## A-Z Listing
The following is a convenient alphabetical listing - no frills, no fuss - to be able to get at more detail for a particular design object in true QuickNav fashion.
[3D Body](/documentation/altium-designer/pcb/3d-bodies)
[Angular Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Arc](/documentation/altium-designer/pcb/tracks-arcs#arc)
[Baseline Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Bending Line](/documentation/altium-designer/pcb/rigid-flex-design#working_with_bending_lines)
[Board Region](/documentation/altium-designer/pcb/rigid-flex-design#working_with_board_regions)
[Board Shape](/documentation/altium-designer/pcb/defining-board-shape)
[Bond Wire](/documentation/altium-designer/pcb/wire-bonding#bond_wire)
[Cartesian Grid](/documentation/altium-designer/pcb/grids-guides#Cartesian_Grid_Editor_Dlg)
[Center Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Component](/documentation/altium-designer/pcb/placing-components)
 
 
[
C
o
m
p
o
n
e
n
t
 
C
o
m
m
e
n
t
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
c
b
/
p
l
a
c
i
n
g
-
c
o
m
p
o
n
e
n
t
s
#
c
o
m
p
o
n
e
n
t
_
d
e
s
i
g
n
a
t
o
r
s
_
a
n
d
_
c
o
m
m
e
n
t
s
)
 
 
[
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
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
c
b
/
p
l
a
c
i
n
g
-
c
o
m
p
o
n
e
n
t
s
#
c
o
m
p
o
n
e
n
t
_
d
e
s
i
g
n
a
t
o
r
s
_
a
n
d
_
c
o
m
m
e
n
t
s
)
[Coverlay Cutout](/documentation/altium-designer/pcb/rigid-flex-design/including-coverlay-flex-region#editing_placing_additional_coverlay)
[Coverlay Polygon](/documentation/altium-designer/pcb/rigid-flex-design/including-coverlay-flex-region#editing_placing_additional_coverlay)
[Design View](/documentation/altium-designer/pcb/including-design-details#design_view)
[Drill Table](/documentation/altium-designer/pcb/including-design-details#drill_table)
[Embedded Board Array](/documentation/altium-designer/pcb/board-panelization)
[Fill](/documentation/altium-designer/pcb/defining-polygons-copper-regions#fill)
[Graphic](/documentation/altium-designer/pcb/including-barcodes-logos#AddingAGraphic)
[Keepout - Arc](/documentation/altium-designer/pcb/object-specific-keepouts)
[Keepout - Fill](/documentation/altium-designer/pcb/object-specific-keepouts)
[Keepout - Region](/documentation/altium-designer/pcb/object-specific-keepouts)
[Keepout - Track](/documentation/altium-designer/pcb/object-specific-keepouts)
[Layer Stack Table](/documentation/altium-designer/pcb/including-design-details#layer_stack_table)
[Leader Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Line](/documentation/altium-designer/pcb/tracks-arcs#track)
[Linear Diameter Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Linear Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[OLE Object](/documentation/altium-designer/pcb/including-design-details#ole_object)
[Ordinate Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Pad](/documentation/altium-designer/pcb/pads-vias)
[Polar Grid](/documentation/altium-designer/pcb/grids-guides#Polar_Grid_Editor_Dlg)
[Polygon Pour](/documentation/altium-designer/pcb/signal-layer-polygons)
[Radial Diameter Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Radial Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Rectangle](/documentation/altium-designer/pcb/tracks-arcs#rectangle)
[Region](/documentation/altium-designer/pcb/defining-polygons-copper-regions)
 
 
[
R
e
g
i
o
n
 
-
 
B
o
a
r
d
 
C
u
t
o
u
t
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
c
b
/
d
e
f
i
n
i
n
g
-
b
o
a
r
d
-
s
h
a
p
e
#
c
u
t
t
i
n
g
-
a
-
h
o
l
e
-
i
n
-
t
h
e
-
b
o
a
r
d
-
s
h
a
p
e
)
 
 
[
R
e
g
i
o
n
 
-
 
P
o
l
y
g
o
n
 
C
u
t
o
u
t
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
c
b
/
s
i
g
n
a
l
-
l
a
y
e
r
-
p
o
l
y
g
o
n
s
#
p
o
l
y
g
o
n
_
p
o
u
r
_
c
u
t
o
u
t
s
)
[Reuse Block](/documentation/altium-designer/schematic/design-reuse/reuse-blocks)
[Room](/documentation/altium-designer/pcb/rooms)
[Split Line](/documentation/altium-designer/pcb/rigid-flex-design/standard/planning-regions#placing_split_line)
[Split Plane](/documentation/altium-designer/pcb/internal-power-split-planes#split-planes)
[Standard Dimension](/documentation/altium-designer/pcb/including-design-details#dimensions)
[Text - String/Frame](/documentation/altium-designer/pcb/text-objects)
 
 
[
T
e
x
t
 
-
 
B
a
r
c
o
d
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
c
b
/
i
n
c
l
u
d
i
n
g
-
b
a
r
c
o
d
e
s
-
l
o
g
o
s
#
A
d
d
i
n
g
A
B
a
r
c
o
d
e
)
[Track](/documentation/altium-designer/pcb/tracks-arcs#track)
[Tuning Object (Pattern)](/documentation/altium-designer/pcb/high-speed-design/length-tuning#working_with_placed_tuning_patterns)
[Via](/documentation/altium-designer/pcb/pads-vias)
[Via Shielding](/documentation/altium-designer/pcb/via-stitching-via-shielding#adding_shielding_vias_to_a_net)
[Via Stitching](/documentation/altium-designer/pcb/via-stitching-via-shielding#adding_stitching_vias)
[Work Guide (Snap Guide)](/documentation/altium-designer/pcb/grids-guides#snap_guides)
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.