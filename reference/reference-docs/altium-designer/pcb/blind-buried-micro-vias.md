# Blind, Buried & Micro Via Definition

_Source: https://www.altium.com/documentation/altium-designer/pcb/blind-buried-micro-vias_

## The Role of the Via
![](../../../reference-pics/Vias_3D.webp)
Vias are used to create the vertical, or layer-to-layer connections in a printed circuit board.
In the early days of board fabrication, all of the vias passed all the way through the board, from one side to the other. These *thru-hole vias* are drilled after the layers are fabricated and the routing etched. The conductive via barrels are formed in the drilled holes using an electroless plating process, completing the layer-to-layer connections.
The development of PCB fabrication technology saw the introduction of multilayer boards, and with it, the ability to drill vias between other pairs of layers. By drilling vias at certain points during the fabrication process, it was possible to create vias that only spanned two adjacent signal layers. These are referred to as *blind vias* (from a surface layer to the next layer in) and *buried vias* (between two internal layers).
The possible layers that a via can span depends on the fabrication technology used to fabricate the board. The traditional approach to manufacture a multi-layer board is to make it a set of thin double-sided boards, which are then sandwiched together under heat and pressure to form a multi-layer board.
The image below shows a six-layer board, as shown by the layer names on the left side of the image. This board would first be fabricated as three double-sided boards (Top-Plane1, Mid1-Mid2, Plane2-Bottom) as indicated by the hatched core layers.
These double-sided boards can have via sites drilled, if required, forming what is known as *blind vias* (via number 1) when the via spans from a surface layer to an inner layer; and *buried vias* , when a via spans from one internal layer to another internal layer (via number 2). After the layers are pressed together into a single multi-layer board, thru-hole vias are drilled (via number 3).
![The three types of vias that can be created: blind (1), buried (2) and thru-hole.](../../../reference-pics/Pcb_Obj-Via_Via_LayerStackup2.webp)
The three types of vias that can be created: blind (1), buried (2) and thru-hole.
Another type of multi-layer board fabrication technology is called Build-up technology, where layers are added one after the other, often over a double-sided or traditional multi-layer board. When this technology is used, vias can be drilled with a laser after each layer is added during the build-up process, resulting in a large number of possible layer-pairs that can be spanned. The layer-pairs used for each via are defined by the **Start Layer** and **End Layer** settings for the via.
Consult your board fabricator if you are designing a multi-layer board that is going to include blind or buried vias to ensure the optimal layer stack up and layer-pairing are achieved.
Before using blind or buried vias, it is important to establish the level of support provided by the manufacturer. Most manufacturers support blind and buried vias. The possible layers that a via can span depends on the fabrication technology used to fabricate the board. Using this technology, a multi-layer board is fabricated as a set of thin double-sided boards that are then 'sandwiched' together. This allows blind and buried vias to connect between the surfaces of these boards.
Improvements in fabrication techniques and the introduction of laser drilling gave the ability to create very small (<10 mil) vias, formed from a surface layer to the next signal layer down. These are referred to as µVias. By creating µVias as the layers are built-up during the fabrication process (referred to as sequential lamination, or sequential build-up), it is now possible to form a stack of µVias that deliver seamless layer-to-layer signal transitions.
All of these Via Types are supported in Altium Designer.
[![All of the various types of vias that can be fabricated can be defined in the Via Types tab of the Layer Stack Manager.](../../../reference-pics/LSM_ViaTypesA_AD20_1.webp)](../../../reference-pics/LSM_ViaTypesA_AD20_1.webp)
All of the various types of vias that can be fabricated can be defined in the Via Types tab of the Layer Stack Manager.
## Defining a Via Type
1. To define a new Via Type, switch to the Via Types tab of the Layer Stack Manager . Here you define the Z-plane layer-spanning requirements of each of the via types that are needed for your design. When you open the Via Types tab it will include a single, thru-hole via type. For a two-layer board the default via is named Thru 1:2 , the naming reflecting the via type, and the First and Last layers that the via spans. The default thru-hole span cannot be deleted.
2. The properties of the currently selected Via Type are edited in the Layer Stack Manager mode of the Properties panel. If the panel is not visible, click the ![](../../../reference-pics/Btn_Panels.webp) button at the bottom right of the application to enable it.
3. Click the ![](../../../reference-pics/Btn_Plus.webp) button to add an additional Via Type, then select the layers that this Via Type spans in the Properties panel. The new definition will have a name of <Type> <FirstLayer>:<LastLayer> (eg, Thru 1:2 ). The software will automatically detect the type (e.g. Thru, Blind, Buried) based on the layers chosen, and name the Via Type accordingly.
4. Configure the First Layer and Last Layer settings to define the span of this Via Type.
5. If a µVia is required, enable the µVia checkbox. This option will be only available when the via spans adjacent layers, or adjacent +1 (referred to as a Skip via).
6. If the Stack Symmetry option is enabled in the Board region of the Properties panel, the Mirror option will become available. When Mirror is enabled a mirror of the current via, spanning the symmetrical layers in the layer stack, is automatically created - enable this if required.
7. Save the Stackup to make the changes available in the PCB editor.
Vias placed in the design space include a **Name** property, which lists all of the Via Types defined in the *Layer Stack Manager* . All vias used in the board must be one of the Via Types defined in the *Layer Stack Manager* .
Via types can also be created from vias used in the PCB document by choosing the
Tools
»
Create Via Types from Used Vias
command from the
Layer Stack Manager
menus. If there are vias that are currently used within the region of the PCB design associated with the active layer stack and that do not have corresponding via types in the
Layer Stack Manager
, new via types will be added based on these vias.
Note that while the
Via Types
tab of the
Layer
Stack Manager is used to define the layer-spanning (Z-plane) requirements of each via type, the size properties of the via, including the diameter and hole size, are
not
defined in the
Via Types
tab. To learn more about defining the size properties of the via, refer to the
Defining the Via Properties
section of the
Working with Pads & Vias
page.
### Properties Panel
When the **Via Types** tab of the Layer Stack document is active, the *Properties* panel allows you to define the allowed Z-plane layer-spanning requirements of the via(s) used in the design.
The **Via Types tab** is used to define the allowed Z-plane layer-spanning requirements of the via(s) used in the design.
![](../../../reference-pics/LSM_ViaTypes_tab1_Properties_AD19.webp)
Via Type
 
 
N
a
m
e
 
–
 
t
h
e
 
n
a
m
e
 
o
f
 
t
h
e
 
v
i
a
.
 
T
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
 
a
u
t
o
m
a
t
i
c
a
l
l
y
 
d
e
t
e
c
t
s
 
t
h
e
 
t
y
p
e
 
b
a
s
e
d
 
o
n
 
t
h
e
 
l
a
y
e
r
s
 
t
h
a
t
 
h
a
v
e
 
b
e
e
n
 
c
h
o
s
e
n
 
a
n
d
 
n
a
m
e
s
 
t
h
e
 
v
i
a
 
a
c
c
o
r
d
i
n
g
l
y
.
 
 
F
i
r
s
t
 
l
a
y
e
r
 
–
 
t
h
e
 
f
i
r
s
t
 
l
a
y
e
r
 
t
h
e
 
v
i
a
 
s
p
a
n
s
.
 
 
L
a
s
t
 
l
a
y
e
r
 
–
 
t
h
e
 
l
a
s
t
 
l
a
y
e
r
 
t
h
e
 
v
i
a
 
s
p
a
n
s
.
 
 
µ
V
i
a
 
–
 
e
n
a
b
l
e
 
i
f
 
a
 
m
i
c
r
o
v
i
a
 
i
s
 
r
e
q
u
i
r
e
d
.
 
 
M
i
r
r
o
r
 
–
 
w
h
e
n
 
e
n
a
b
l
e
d
,
 
a
 
m
i
r
r
o
r
 
o
f
 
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
 
v
i
a
 
t
h
a
t
 
s
p
a
n
s
 
t
h
e
 
s
y
m
m
e
t
r
i
c
a
l
 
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
 
l
a
y
e
r
 
s
t
a
c
k
 
i
s
 
c
r
e
a
t
e
d
.
 
T
h
i
s
 
o
p
t
i
o
n
 
i
s
 
a
v
a
i
l
a
b
l
e
 
o
n
l
y
 
i
f
 
t
h
e
 
S
t
a
c
k
 
S
y
m
m
e
t
r
y
 
o
p
t
i
o
n
 
i
s
 
e
n
a
b
l
e
d
.
Board
 
 
S
t
a
c
k
 
S
y
m
m
e
t
r
y
 
–
 
e
n
a
b
l
e
 
t
o
 
a
d
d
 
l
a
y
e
r
s
 
i
n
 
m
a
t
c
h
i
n
g
 
p
a
i
r
s
,
 
c
e
n
t
e
r
e
d
 
a
r
o
u
n
d
 
t
h
e
 
m
i
d
-
d
i
e
l
e
c
t
r
i
c
 
l
a
y
e
r
.
 
W
h
e
n
 
e
n
a
b
l
e
d
,
 
t
h
e
 
l
a
y
e
r
 
s
t
a
c
k
 
i
s
 
i
m
m
e
d
i
a
t
e
l
y
 
c
h
e
c
k
e
d
 
f
o
r
 
s
y
m
m
e
t
r
y
 
a
r
o
u
n
d
 
t
h
e
 
c
e
n
t
r
a
l
 
d
i
e
l
e
c
t
r
i
c
 
l
a
y
e
r
.
 
I
f
 
a
n
y
 
p
a
i
r
 
o
f
 
l
a
y
e
r
s
 
t
h
a
t
 
a
r
e
 
e
q
u
i
d
i
s
t
a
n
t
 
f
r
o
m
 
t
h
e
 
c
e
n
t
r
a
l
 
d
i
e
l
e
c
t
r
i
c
 
r
e
f
e
r
e
n
c
e
 
l
a
y
e
r
 
a
r
e
 
n
o
t
 
i
d
e
n
t
i
c
a
l
,
 
t
h
e
 
S
t
a
c
k
 
i
s
 
n
o
t
 
s
y
m
m
e
t
r
i
c
 
d
i
a
l
o
g
 
o
p
e
n
s
.
When
Stack Symmetry
is enabled:
– An edit action applied to a layer property is automatically applied to the symmetrical partner layer.
– Adding layers will automatically add matching symmetrical partner layers.
Library Compliance – when enabled, for each layer that has been selected from the Material Library, the current layer properties are checked against the values of that material definition in the library.
Substack – this information is for the currently selected substack (layers, dielectric, thicknesses, etc.,). As you switch from one substack to another, this information will update accordingly (for the currently selected substack).
The
Substack
region will only be available if the
Rigid/Flex
option is enabled in the
Features
drop-down.
Stack Name – enter a meaningful substack name. This field is useful when the X/Y stackup region is being assigned a layer substack.
Is Flex – enable if the substack is flex.
Layers – the total number of layers in the substack.
Dielectrics – the total number of dielectrics in the substack.
Conductive Thickness – the thickness of conductive layer(s) in the substack. Copper signal layers are referred to as conductive layers.
Dielectric Thickness – the thickness of dielectric layer(s) in the substack.
Total Thickness – the total thickness of the substack.
## µVias (MicroVias)
µVias are used as the interconnects between layers in high density interconnect (HDI) designs, to accommodate the high input/output (I/O) density of advanced component packages and board designs. Sequential build-up (SBU) technology is used to fabricate HDI boards. The HDI layers are usually built up onto a traditionally manufactured double-sided core board or a multilayer PCB. As each HDI layer is built on to each side of the traditional PCB, µVias can be formed using: laser drilling, via formation, via metalization, and via filling. Because the hole is laser drilled, it has a cone shape.
If a connection required a path through multiple layers, the original approach was to stagger a series of µVias using a step-like pattern. Improvements in technology and processes now allow µVias to be stacked directly on top of each other.
Buried µVias are required to be filled, while blind µVias on the external layers do not require filling. Stacked µVias are usually filled with electroplated copper to make electrical interconnections between the multiple HDI layers and provide structural support for the outer level(s) of the µVia.
### Definition of a µVia
**IPC-2226A** - Microvia: (build-up via) defined as a blind structure with a maximum aspect ratio of 1:1 when measured in accordance with the image below, terminating on or penetrating a *Target Land* , with a total depth (X) of no more than 0.25 mm [9.84 mil], measured from the structure's *Capture Land* foil to the *Target Land* .
![](../../../reference-pics/uViaDef.webp)
### Support for µVias
The software supports two types of µVias:
 
 
A
 
µ
V
i
a
 
t
h
a
t
 
t
r
a
v
e
r
s
e
s
 
f
r
o
m
 
o
n
e
 
l
a
y
e
r
 
t
o
 
a
n
 
a
d
j
a
c
e
n
t
 
l
a
y
e
r
.
 
 
A
 
S
k
i
p
 
µ
V
i
a
 
,
 
t
h
i
s
 
t
y
p
e
 
o
f
 
µ
V
i
a
 
s
k
i
p
s
 
t
h
e
 
a
d
j
a
c
e
n
t
 
l
a
y
e
r
,
 
l
a
n
d
i
n
g
 
o
n
 
t
h
e
 
n
e
x
t
 
c
o
p
p
e
r
 
l
a
y
e
r
 
a
f
t
e
r
 
t
h
a
t
.
The Via Type is detected automatically based on the defined layer span, as shown in the image below.
The order that the **First layer** and **Last layer** are chosen defines the drill direction for a µVia, as indicated by the direction of the conical µVia shape in the image.
µVias are automatically stacked when traversing multiple layers during interactive routing (using available Via Types). Learn more about [Changing the Via Type While Routing](/documentation/altium-designer/pcb/routing/interactive#changing-the-via-type-while-routing) .
[![](../../../reference-pics/LayerStackManager4A._AD20_1png.webp)](../../../reference-pics/LayerStackManager4A._AD20_1png.webp)
### µVia Output Considerations
The PCB drill table and drill-type output files support µVias.
#### Drill Table
The PCB Drill Table includes µVia drill pairs.
![The drill table identifies each hole by size, if the same size is used on multiple drill pair layers it is flagged as mixed.](../../../reference-pics/DrillTable_scaled.webp) The drill table identifies each hole by size, if the same size is used on multiple drill pair layers it is flagged as mixed.
#### Drill Fabrication Files
Because µVias use a different hole-creation technique (laser drilled), the hole-detail for µVias is output to a separate drill file for each layer pair being drilled.
**NC Drill** - a separate file is created for each µVia drill pair.
**Gerber X2** - specific setup entries for each µVia plot.
**ODB++** - a separate drill fabrication file created for each µVia drill pair.
## Back Drilling of Thru-hole Vias
*Main page:* [Controlled Depth Drilling, or Back Drilling](/documentation/altium-designer/pcb/high-speed-design/configuring-stackup-controlled-depth-drilling-back-drilling)
Back drilling, which is also known as Controlled Depth Drilling (CDD), is a technique used to remove the unused portion, or stub, of copper barrel from a thru-hole in a printed circuit board. When a high-speed signal travels between PCB layers through a copper barrel, it can be distorted. If the signal layer usage results in a stub being present, and the stub is long, then that distortion can become significant.
These stubs can be removed by re-drilling those holes after the fabrication is complete, with a slightly larger drill. The holes are back drilled to a controlled depth, close to, but not touching, the last layer used by the via. Allowing for fabrication and material variations, a good fabricator can back drill holes to leave a 7 mil stub, and ideally, the remaining stub will be less than 10 mil.
[![By re-drilling the hole with an oversized drill bit to a specific depth the unused portion of the via barrel is removed, improving the integrity of this signal path.](../../../reference-pics/BackDrilling_Before.webp)](../../../reference-pics/BackDrilling_Before.webp) [![](../../../reference-pics/BackDrilling_During.webp)](../../../reference-pics/BackDrilling_During.webp) [![](../../../reference-pics/BackDrilling_After.webp)](../../../reference-pics/BackDrilling_After.webp)
By re-drilling the hole with an oversized drill bit to a specific depth the unused portion of the via barrel is removed, improving the integrity of this signal path.
Back Drilling is enabled in the *Layer Stack Manager's* **Tools** menu and then configured in the **Back Drills** tab of the *Layer Stack Manager* .
[![](../../../reference-pics/LSM_BackDrills2A_AD20_1.webp)](../../../reference-pics/LSM_BackDrills2A_AD20_1.webp)
In printed circuit board design, a via stub is a length of copper barrel that projects beyond the signal layers used to route that signal. This unused portion of copper barrel acts as a stub (a short, unterminated signal pathway), creating reflections if the signal switches at high speeds. These stubs can be removed by performing a second drill pass, where the barrel is drilled out to an exact depth, as shown above.
► Learn more about [back drilling](/documentation/altium-designer/pcb/high-speed-design/configuring-stackup-controlled-depth-drilling-back-drilling)
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.