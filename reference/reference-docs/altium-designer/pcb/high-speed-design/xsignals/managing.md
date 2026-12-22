# Managing xSignals

_Source: https://www.altium.com/documentation/altium-designer/pcb/high-speed-design/xsignals/managing_

In the [PCB panel’s](/documentation/altium-designer/pcb/pcb-panel) **xSignals** mode, its three main regions change to reflect the xSignal hierarchy of the current PCB design (in order from the top):
xSignal Classes
Individual xSignals within a class
Individual xSignal Primitives that constitute an xSignal (pads, tracks and vias)
## xSignal Classes Region
The **xSignal Classes** region lists any xSignal class collections that have been defined or all available classes ( `<All xSignals>` ).
Select a class to see its xSignals list in the middle region ( **xSignals** ) and to display them in the PCB design space.
To create a new xSignal class from the existing xSignal collection, right-click in the region then select **Add Class** from the context menu to open the [Edit xSignal Class dialog](/documentation/altium-designer/sch-pcb/classes#Edit_Class_Dlg) . The dialog lists the available xSignals that can be added or removed as members to the new class using the management buttons. Use the **Name** field to define a suitable name for the new xSignal class.
[![Create or add to an xSignal class by adding/removing xSignal members using the Edit xSignal Class dialog.](../../../../../reference-pics/ManagingXsignals_AD20_.webp)](../../../../../reference-pics/ManagingXsignals_AD20_.webp)
Create or add to an xSignal class by adding/removing xSignal members using the *Edit xSignal Class* dialog.
The panel region’s right-click context menu also offers the ability to remove ( **Delete** ) or change its visual representation in the PCB design space (for example, **Change xSignal Color** ).
To learn more about working with classes, refer to the
Working with Classes on a Schematic & PCB
page.
## xSignals Region
The middle region of the panel displays xSignals from the xSignal Class(es) selected in the region above.
[![](../../../../../reference-pics/XsignalsRegion_AD22_1.webp)](../../../../../reference-pics/XsignalsRegion_AD22_1.webp)
The following information is listed with each xSignal by default:
![](../../../../../reference-pics/Icon_xSignalColorInPanel1.webp) – this feature has two functions:
 
 
c
o
l
o
r
 
b
a
c
k
g
r
o
u
n
d
 
–
 
t
h
e
 
c
o
l
o
r
 
a
s
s
i
g
n
e
d
 
t
o
 
t
h
e
 
x
S
i
g
n
a
l
 
(
t
h
e
 
t
h
i
n
 
l
i
n
e
 
t
h
a
t
 
r
e
p
r
e
s
e
n
t
s
 
t
h
e
 
x
S
i
g
n
a
l
 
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
 
s
p
a
c
e
)
.
 
R
i
g
h
t
-
c
l
i
c
k
 
t
o
 
C
h
a
n
g
e
 
x
S
i
g
n
a
l
 
C
o
l
o
r
 
f
o
r
 
a
l
l
 
c
u
r
r
e
n
t
l
y
 
s
e
l
e
c
t
e
d
 
x
S
i
g
n
a
l
s
.
 
 
v
i
s
i
b
i
l
i
t
y
 
c
h
e
c
k
b
o
x
 
–
 
u
s
e
 
t
h
i
s
 
t
o
 
a
l
w
a
y
s
 
d
i
s
p
l
a
y
 
t
h
e
 
x
S
i
g
n
a
l
 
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
 
w
h
e
t
h
e
r
 
i
t
 
i
s
 
c
u
r
r
e
n
t
l
y
 
s
e
l
e
c
t
e
d
 
o
r
 
n
o
t
.
**Name** – name of the xSignal.
**Node Count** – the total number of pads in this xSignal.
**Routed Length** – the sum of the lengths of the placed track and arc segments that form the routing plus the vertical distance traversed through vias (see note below). The routed length calculator does not attempt to resolve overlapping track segments or routing wiggles inside pads.
**Signal Length** – accurate calculation of the total node-to-node distance. The following notes apply to Signal Length calculations:
 
 
R
e
s
o
l
v
e
s
 
o
v
e
r
l
a
p
s
 
a
n
d
 
w
i
g
g
l
e
s
 
i
n
s
i
d
e
 
p
a
d
s
.
 
 
H
a
n
d
l
e
s
 
r
o
u
t
i
n
g
 
p
a
t
h
s
 
c
r
e
a
t
e
d
 
w
i
t
h
 
o
b
j
e
c
t
s
 
o
t
h
e
r
 
t
h
a
n
 
t
r
a
c
k
s
 
a
n
d
 
a
r
c
s
 
(
e
.
g
.
,
 
a
 
r
e
g
i
o
n
 
o
r
 
a
 
f
i
l
l
)
.
 
 
I
n
c
l
u
d
e
s
 
v
e
r
t
i
c
a
l
 
d
i
s
t
a
n
c
e
s
 
t
h
r
o
u
g
h
 
v
i
a
s
 
(
s
e
e
 
n
o
t
e
 
b
e
l
o
w
)
.
 
 
I
n
c
l
u
d
e
s
 
t
h
e
 
*
*
T
o
t
a
l
 
P
i
n
/
P
a
c
k
a
g
e
 
L
e
n
g
t
h
*
*
 
f
o
r
 
t
h
i
s
 
x
S
i
g
n
a
l
.
 
 
I
n
c
l
u
d
e
s
 
t
h
e
 
*
*
U
n
r
o
u
t
e
d
 
(
M
a
n
h
a
t
t
a
n
)
*
*
 
l
e
n
g
t
h
 
f
o
r
 
t
h
i
s
 
x
S
i
g
n
a
l
.
 
 
F
a
i
l
u
r
e
 
t
o
 
c
o
m
p
l
y
 
w
i
t
h
 
a
p
p
l
i
c
a
b
l
e
 
L
e
n
g
t
h
/
M
a
t
c
h
e
d
 
L
e
n
g
t
h
s
 
d
e
s
i
g
n
 
r
u
l
e
s
 
i
s
 
f
l
a
g
g
e
d
 
b
y
 
t
h
e
 
s
i
g
n
a
l
 
l
e
n
g
t
h
 
b
e
i
n
g
 
d
i
s
p
l
a
y
e
d
 
o
n
 
a
 
c
o
l
o
r
e
d
 
b
a
c
k
g
r
o
u
n
d
:
 
s
i
g
n
a
l
 
l
e
n
g
t
h
s
 
t
h
a
t
 
a
r
e
 
t
o
o
 
s
h
o
r
t
 
i
n
 
y
e
l
l
o
w
,
 
s
i
g
n
a
l
 
l
e
n
g
t
h
s
 
t
h
a
t
 
a
r
e
 
t
o
o
 
l
o
n
g
 
i
n
 
r
e
d
.
 
S
e
e
 
[
L
e
n
g
t
h
 
T
u
n
i
n
g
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
h
i
g
h
-
s
p
e
e
d
-
d
e
s
i
g
n
/
l
e
n
g
t
h
-
t
u
n
i
n
g
)
 
t
o
 
l
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
h
o
w
 
t
h
e
 
L
e
n
g
t
h
 
a
n
d
 
M
a
t
c
h
e
d
 
L
e
n
g
t
h
s
 
d
e
s
i
g
n
 
r
u
l
e
s
 
a
r
e
 
a
p
p
l
i
e
d
.
**Total Pin/Package Length** – the sum of all the Pin Package Length values in all pads in that xSignal. This value is defined as a property of the PCB pad and can also be specified in the schematic pin.
**Unrouted (Manhattan)** – the vertical plus horizontal (X+Y) distance of all unrouted sections.
**Margin** – the difference between actual signal length and the target signal length defined by applicable Length/Matched Lengths design rules. The xSignal selected as a target in the applicable Matched Lengths design rule will be labeled as such in this column when the xSignal class is selected in the panel.
Right-click in the region then use the **Columns** sub-menu to add the following column:
Delay – the time it takes for a signal to propagate along that route.
Use the
Columns
sub-menu to show/hide columns.
Vertical distance through a via
– the vertical distance a signal travels through a via is the sum of all layer thicknesses (copper and dielectric) between the start and stop layers copper layers, plus half the thickness of the start layer and half the thickness of the stop layer. Layer thicknesses are defined in the
Layer Stack
.
## xSignal Primitives Region
The *PCB* panel’s third region, **xSignal Primitives** , lists all the constituent elements (primitives) of the currently selected xSignal.
Select the region’s **Show nodes only** checkbox to restrict the primitives listing to pads that are the xSignal start/end point nodes. In this mode, the selected xSignal will be shown in the PCB design space as node pads joined by a thin trace (rather than tracks) that represents the xSignal path.
![The lower xSignal Primitives region lists all elements of the selected xSignal, such as pads, vias, and tracks and their corresponding delay.](../../../../../reference-pics/XsignalsPrimitiveRegion_AD20.webp)
The lower **xSignal Primitives** region lists all elements of the selected xSignal, such as pads, vias, and tracks and their corresponding delay.
## Displaying xSignals in the Design Space
xSignals are displayed in the design space as a thin line. The line indicates the path that the xSignal follows. The overall length of the line is the X / Y contribution to the signal length of that xSignal. The Z, or vertical contribution to the overall signal length, is described above.
In the image below, the xSignals for a differential pair are shown. The xSignal for the unselected member of the pair remains visible because the checkbox for that xSignal is enabled in the panel.
[![xSignals are represented in the design space by a thin line. Both xSignals in this differential pair remain visible even though only one is selected in the panel because the visibility checkbox is enabled.](../../../../../reference-pics/DisplayingxSignalsintheWorkspace_AD20.webp)](../../../../../reference-pics/DisplayingxSignalsintheWorkspace_AD20.webp)
xSignals are represented in the design space by a thin line. Both xSignals in this differential pair remain visible even though only one is selected in the panel because the visibility checkbox is enabled.
## Deleting an xSignal
Select the xSignal in the panel then click the **Delete** button below the list of xSignals. Alternatively, right-click and select **Delete** from the context menu, or press `Delete` on the keyboard.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.