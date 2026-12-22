# Removing Unused Pads & Adding Teardrops

_Source: https://www.altium.com/documentation/altium-designer/pcb/removing-unused-pads-adding-teardrops_

[Pads and vias](/documentation/altium-designer/pcb/pads-vias) are essential ingredients of a modern PCB design. As well as providing mounting points for components, pads, along with vias, allowing a net to traverse the different layers of a PCB as it travels from one component pin to another. Pads and vias come at a cost; they consume valuable board space, create impedance mismatches for high-speed signals, and create holes in large copper areas defined by polygon pours.
To help reduce their impact on copper areas, Altium Designer includes an **Unused Pad Shapes** removal tool. The tool scans all pads or vias in the design and removes the pad shape from each layer for which the pad or via is not used (meaning it has no other objects touching it on that layer). Polygons that surround that pad or via only need to create the specified clearance to the pad or via hole instead of to the edge of the unused pad shape. In some situations, such as under a BGA, this can recover a substantial amount of copper lost in polygons.
In addition, teardrops are often added to a routed PCB design to create stronger track-to-pad, track-to-via, and track-to-track connections. This is valuable when the design objects are very small and is particularly valuable for drilled pads and vias because misalignment between the drill center and the pad/via center can result in the drill hole removing much of the copper connecting the track to the pad/via (a phenomenon known as *drill breakout* ).
## Removing Unused Pad Shapes
This tool is intended to be used once the routing is complete before the fabrication files are generated. To remove unused pad shapes, switch to 2D Layout Mode (shortcut: **2** ) and select **Tools » Remove Unused Pad Shapes** from the menus; the *Unused Pad Shapes* dialog will open, as shown below.
![](../../../reference-pics/Unused_Pad_Shape20.webp)
While the tool is used primarily for removal of unused pad shapes, it can be configured to restore them as well, so make sure you set the correct operation of the tool according to your design requirements. Also, determine the scope of the removal/restoration - to work with only pads, or only vias, and either all, or just those currently selected in the design workspace.
Configure the dialog options as follows:
Scope
 
 
V
i
a
s
 
-
 
e
x
a
m
i
n
e
 
a
l
l
 
v
i
a
s
 
i
n
 
t
h
e
 
d
e
s
i
g
n
,
 
a
n
d
 
r
e
m
o
v
e
 
u
n
u
s
e
d
 
p
a
d
 
s
h
a
p
e
s
.
 
 
P
a
d
s
 
-
 
e
x
a
m
i
n
e
 
a
l
l
 
p
a
d
s
 
i
n
 
t
h
e
 
d
e
s
i
g
n
,
 
a
n
d
 
r
e
m
o
v
e
 
u
n
u
s
e
d
 
p
a
d
 
s
h
a
p
e
s
.
 
 
B
o
t
h
 
-
 
e
x
a
m
i
n
e
 
a
l
l
 
v
i
a
s
 
a
n
d
 
p
a
d
s
 
i
n
 
t
h
e
 
d
e
s
i
g
n
,
 
t
h
e
n
 
r
e
m
o
v
e
 
u
n
u
s
e
d
 
p
a
d
 
s
h
a
p
e
s
.
Operation
 
 
R
e
m
o
v
e
 
u
n
u
s
e
d
 
-
 
u
s
e
 
t
h
e
 
t
o
o
l
 
t
o
 
r
e
m
o
v
e
 
u
n
u
s
e
d
 
p
a
d
 
s
h
a
p
e
s
.
 
 
R
e
s
t
o
r
e
 
u
n
u
s
e
d
 
-
 
u
s
e
 
t
h
e
 
t
o
o
l
 
t
o
 
r
e
s
t
o
r
e
 
r
e
m
o
v
e
d
 
p
a
d
 
s
h
a
p
e
s
 
t
o
 
a
l
l
 
v
i
a
s
.
 
 
U
p
d
a
t
e
 
u
n
u
s
e
d
 
-
 
u
s
e
 
t
h
e
 
t
o
o
l
 
t
o
 
u
p
d
a
t
e
 
u
n
u
s
e
d
 
p
a
d
 
s
h
a
p
e
s
 
b
o
t
h
 
a
t
t
a
c
h
e
d
 
a
n
d
 
n
o
t
 
a
t
t
a
c
h
e
d
 
t
o
 
a
l
l
 
v
i
a
s
.
Selected only - examine only selected vias or pads, and remove unused pad shapes.
**Preserve pads on start and end layers** - a pad or via might not use the pad shape on the outermost layers on which its structure exists; these outer-layer pad shapes can be retained if required. Confirm that pad-less-outer-layer pads or vias are supported by your fabricator before disabling this option.
### Notes About Using the Unused Pad Shapes Removal Tool
To ensure that existing polygons recover all available copper area that was lost to unused pad shapes in pads and vias, run the Tools » Polygon Pours » Repour All command after removing unused pad shapes.
If a pad or via has its unused shapes removed on some layers using the Remove Unused Pad Shapes tool, this pad/via will not be reported as a violation of an applicable Minimum Annular Ring design rule . If tracks are then connected to this pad/via on these layers, this situation will be detected as a violation of an applicable Minimum Annular Ring design rule.
## Using Teardrops
Teardrops are especially valuable in flex designs to help prevent a crack from forming where the track meets the pad/via or when the drill hole is not in the center of the pad/via. Teardrops are created out of region objects, requiring only one region per teardrop, which can have either straight or curved edges. Teardrops can also be added to the junction of two tracks at both a T-junction and a neck-down junction.
### Adding Teardrops to a Design
Teardrops are added (or removed) by selecting **Tools » Teardrops** from the main menu. When the command is selected the *Teardrops* dialog will open. Use this dialog to define the mode (adding or removing), and the scope of teardropping as required. Any or all of Vias (and round Thru-Hole Pads), SMD Pads (and non-round Thru-Hole Pads), Tracks, and T-Junctions (and neck-down junctions) can be scoped. Teardropping is created from Region objects instead of Track or Arc objects. This allows each teardrop shape to be created from a single region object, which can have straight or curved edges. If you are working with selected objects only, ensure the **Selected only** option is enabled.
By using the
Force teardrops
option, you can force teardropping to be applied to pads/vias/tracks that could result in a DRC violation.
After clicking **OK** in the dialog, teardrops will be either applied to, or removed from, the applicable objects in accordance with defined settings.
If you opted to do so, a report ( `<PCBDocumentName>.REP` ) will be created and added to the *Projects* panel as a free document under the `Documentation\Text Documents` sub-folder. The report will be stored in the same folder as the PCB document and will automatically be opened as the active document. The report shows how many pads and/or vias were visited and how many instances of failed teardrops along with their designator, location and layer information.
[![](../../../reference-pics/Teardrops_AD18.webp)](../../../reference-pics/Teardrops_AD18.webp)
Teardrops can be added and their properties are defined as follows:
Working Mode - Add or Remove teardrops in accordance with the other dialog settings.
Objects - define the coarse-level scope of teardrop addition/removal. Either consider all objects ( All ), or only those objects currently selected in the design space ( Selected only ). This setting is used in conjunction with those object types enabled in the Scope region of the dialog.
Teardrop style - the edge of the region object used to create the teardrop can be straight ( Line ) or Curved . This option is available only when adding teardrops.
Force teardrops - if this option is enabled, teardrops will be applied to all vias and/or SMD pads, even if this results in a DRC violation. This option is available only when adding teardrops.
Adjust teardrop size - if this option is enabled, the teardrop size is automatically reduced to meet applicable design rules.
Generate report - create a text report listing both successful and unsuccessful teardrop sites. This option is available only when adding teardrops.
Scope - enable which objects to consider for teardrop addition/removal - Vias , SMD Pads , Tracks , T-Junctions - in conjunction with the coarse-level scoping defined in the Objects region of the dialog. When adding teardrops, you can configure teardrop sizing as follows:
 
 
V
i
a
/
T
H
 
P
a
d
 
-
 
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
 
l
e
n
g
t
h
 
a
n
d
 
w
i
d
t
h
 
o
f
 
t
h
e
 
t
e
a
r
d
r
o
p
 
a
s
 
p
e
r
c
e
n
t
a
g
e
s
 
o
f
 
t
h
e
 
v
i
a
/
t
h
r
u
-
h
o
l
e
 
p
a
d
 
d
i
a
m
e
t
e
r
 
(
 
d
 
)
.
 
T
h
e
 
d
e
f
a
u
l
t
s
 
a
r
e
 
3
0
%
 
a
n
d
 
7
0
%
 
.
 
C
l
i
c
k
 
t
h
e
 
b
l
u
e
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
s
 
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
s
e
 
a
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
 
 
S
M
D
 
P
a
d
 
-
 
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
 
l
e
n
g
t
h
 
a
n
d
 
w
i
d
t
h
 
o
f
 
t
h
e
 
t
e
a
r
d
r
o
p
 
a
s
 
p
e
r
c
e
n
t
a
g
e
s
 
o
f
 
t
h
e
 
a
t
t
a
c
h
e
d
 
t
r
a
c
k
 
w
i
d
t
h
 
(
 
w
 
)
.
 
T
h
e
 
d
e
f
a
u
l
t
s
 
a
r
e
 
1
0
0
%
 
a
n
d
 
2
0
0
%
 
.
 
C
l
i
c
k
 
t
h
e
 
b
l
u
e
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
s
 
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
s
e
 
a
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
 
 
T
r
a
c
k
s
 
-
 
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
 
l
e
n
g
t
h
 
o
f
 
t
h
e
 
t
e
a
r
d
r
o
p
 
a
s
 
a
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
t
h
e
 
a
t
t
a
c
h
e
d
 
t
r
a
c
k
 
w
i
d
t
h
 
(
 
w
 
)
.
 
T
h
e
 
d
e
f
a
u
l
t
 
i
s
 
1
0
0
%
 
.
 
C
l
i
c
k
 
t
h
e
 
b
l
u
e
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
 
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
i
s
 
a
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
 
 
T
-
J
u
n
c
t
i
o
n
 
-
 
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
 
l
e
n
g
t
h
 
a
n
d
 
w
i
d
t
h
 
o
f
 
t
h
e
 
t
e
a
r
d
r
o
p
 
a
s
 
p
e
r
c
e
n
t
a
g
e
s
 
o
f
 
t
h
e
 
p
r
i
m
a
r
y
 
t
r
a
c
k
 
w
i
d
t
h
 
(
w
)
 
(
t
h
e
 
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
 
t
r
a
c
k
 
i
n
 
t
h
e
 
i
m
a
g
e
)
.
 
T
h
e
 
d
e
f
a
u
l
t
s
 
a
r
e
 
3
0
0
%
 
a
n
d
 
1
0
0
%
 
.
 
C
l
i
c
k
 
t
h
e
 
b
l
u
e
 
p
e
r
c
e
n
t
a
g
e
 
v
a
l
u
e
s
 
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
s
e
 
a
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
### Notes About Using Teardrops
Teardrops are automatically removed whenever an edit action is performed on either the pads/vias or the track. Click and hold on a tear-dropped pad to observe this behavior.
Teardrops can be re-added by re-running the Tools » Teardrops command. There is no need to remove existing teardrops before re-running the command.
Current teardrop settings are stored in the PCB file.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.