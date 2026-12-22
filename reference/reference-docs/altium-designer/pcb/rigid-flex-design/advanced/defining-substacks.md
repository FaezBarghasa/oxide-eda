# Defining the Substacks - Advanced Mode

_Source: https://www.altium.com/documentation/altium-designer/pcb/rigid-flex-design/advanced/defining-substacks_

There are two rigid-flex design modes available in Altium's PCB design software. The original, or standard mode, referred to as Rigid-Flex, supports simple rigid-flex designs. If your design has more complex rigid-flex requirements, such as overlapping flex regions, then you need the Advanced Rigid-Flex mode (also known as rigid-flex 2.0). The mode is chosen in **Tools** menu in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) .
![](../../../../../reference-pics/LSM_RF_Selection.webp)
The fundamental difference between the modes is that in the original mode, the board shape is split into separate board regions by placing a Split Line, and that Split Line remains as an object defining where one board region ends and another begins. In the Advanced mode each board region is placed separately, or if a larger region is Sliced it becomes two separate region objects. In the Advanced mode, the edges of adjacent board regions define where those two regions meet, not the presence of a Split Line. Because of this difference, there is no Split Line object when the board is in the Advanced Rigid-Flex mode.
► Learn more about [Designing a Rigid-Flex PCB](/documentation/altium-designer/pcb/rigid-flex-design)
If the Rigid-Flex (Advanced) mode is enabled, the display will change from *Stackup mode* (shown above) to *Board mode* (shown below). Board mode is used to visually edit and organize the various substacks in the rigid-flex design. An individual substack can be edited by double-clicking on it, when you do the Stackup mode is displayed for that substack.
Use the *Navigation bar* at the upper right of the Layer Stack Manager to move back and forth between the *Stackup* and *Board modes* , as highlighted in the image below.
![The Board mode of the Layer Stack Manager is used to define the Substacks in a rigid-flex design.](../../../../../reference-pics/LSM_NewBoard_RF_B2.webp)
The Board mode of the Layer Stack Manager is used to define the Substacks in a rigid-flex design.
The *Board mode* of the Layer Stack Manager is used to:
Add Substacks.
Configure the relationships between layers in adjacent Substacks - do they share layers ( Common ), or are the layers unique in that Substack ( Individual ).
Configure if adjacent layers intrude into the neighboring Substack.
Add additional Branches (Branches are used when the design has multiple flex sections radiating from a single rigid section - more on this in the Creating a Branch section).
## Configuring the Substacks
A Board can include any number of Substacks. One approach that helps with visualizing the overall board structure is to define a Substack for each Region of the board. This is not a requirement though, the minimum requirement is to create a Substack for each unique set of layers needed in the overall design. Multiple board Regions can then be assigned the same Substack, if required.
The video below shows a rigid-flex board with nine Board Regions, which use three unique Substacks.
Each Substack can be assigned to a Board Region as many times as required.
Each Substack is created within a section. Why do you need sections? Because you can also create multiple Substacks within one section, a feature you use when you are creating a bookbinder-style rigid-flex board (two rigid regions connected by multiple flex regions). The image below shows two flex substacks, named FlexUpper and FlexLower, in the center section of the layer stack.
[![A bookbinder style rigid-flex PCB, note that the center section has two Substacks.](../../../../../reference-pics/LSM_Bookbinder3.webp)](../../../../../reference-pics/LSM_Bookbinder3.webp)
A bookbinder style rigid-flex PCB, note that the center section has two Substacks.
Working in *Board mode* in the Layer Stack Manager:
Once Rigid-Flex mode has been enabled, the Layer Stack Manager opens in Board mode , where new Substacks are added and aligned with the adjacent Substacks.
To edit the layers and layer properties of the selected Substack (selection is indicated by a pale blue outline, as shown above), either double-click on the Substack or use the Layer Stack Manager navigation bar to select the required Substack and open Stackup mode , where the individual layers in that Substack can be edited. Add and configure the layers as required.
To return to the Board mode after editing a Substack, click the Home button in the Layer Stack Manager navigation bar .
## Adding and Editing a New Substack
As well as being used to add and remove Substacks, *Board mode* is also used to configure if a Stackup uses common or individual layers.
A new substack is created from the currently selected layers.
Creating a new Substack:
A new Substack is created from the currently selected layers (highlighted in pale blue) - the first step is to select the layers required in the new Substack:
 
 
L
e
f
t
 
C
l
i
c
k
 
t
o
 
s
e
l
e
c
t
 
a
n
 
e
n
t
i
r
e
 
S
u
b
s
t
a
c
k
.
 
 
S
h
i
f
t
+
C
l
i
c
k
 
t
o
 
s
e
l
e
c
t
 
a
 
s
i
n
g
l
e
 
l
a
y
e
r
 
i
n
 
a
 
S
u
b
s
t
a
c
k
.
 
C
o
n
t
i
n
u
e
 
t
o
 
S
h
i
f
t
+
C
l
i
c
k
 
o
n
 
o
t
h
e
r
 
l
a
y
e
r
s
 
t
o
 
b
u
i
l
d
 
u
p
 
t
h
e
 
s
e
t
 
o
f
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
s
.
 
A
l
t
e
r
n
a
t
i
v
e
l
y
,
 
S
h
i
f
t
+
C
l
i
c
k
 
o
n
 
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
 
y
o
u
 
r
e
q
u
i
r
e
,
 
t
h
e
n
 
m
o
v
e
 
s
t
r
a
i
g
h
t
 
t
o
 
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
 
a
n
d
 
S
h
i
f
t
+
C
l
i
c
k
 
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
;
 
a
l
l
 
l
a
y
e
r
s
 
b
e
t
w
e
e
n
 
w
i
l
l
 
a
l
s
o
 
b
e
 
s
e
l
e
c
t
e
d
.
To add a new Substack using the selected layers, click the button and select the appropriate command:
 
 
I
n
s
e
r
t
 
S
e
l
e
c
t
e
d
 
b
e
f
o
r
e
 
-
 
c
r
e
a
t
e
 
t
h
e
 
n
e
w
 
S
u
b
s
t
a
c
k
 
t
o
 
t
h
e
 
l
e
f
t
 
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
 
S
u
b
s
t
a
c
k
 
 
I
n
s
e
r
t
 
S
e
l
e
c
t
e
d
 
a
f
t
e
r
 
-
 
c
r
e
a
t
e
 
t
h
e
 
n
e
w
 
S
u
b
s
t
a
c
k
 
t
o
 
t
h
e
 
r
i
g
h
t
 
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
 
S
u
b
s
t
a
c
k
 
 
I
n
s
e
r
t
 
S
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
o
 
-
 
c
r
e
a
t
e
 
t
h
e
 
n
e
w
 
S
u
b
s
t
a
c
k
 
i
n
 
t
h
e
 
s
a
m
e
 
s
e
c
t
i
o
n
 
a
s
 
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
 
S
u
b
s
t
a
c
k
.
 
 
B
r
a
n
c
h
 
-
 
c
r
e
a
t
e
 
a
 
n
e
w
 
b
r
a
n
c
h
,
 
s
t
a
r
t
i
n
g
 
f
r
o
m
 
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
 
S
u
b
s
t
a
c
k
.
 
M
o
r
e
 
a
b
o
u
t
 
b
r
a
n
c
h
e
s
 
b
e
l
o
w
.
Alternatively, you can drag and drop the selected set of layers horizontally in the Board view to create a new substack of those layers (as shown in the video above).
The new Substack will be created, double-click on the Substack to open it for editing in the Stackup mode of the Layer Stack Manager.
If you are planning on adding Coverlays to a flex region, enable the Is Flex option in the Properties panel when the flex Substack is open in Stackup mode .
Configure the Substack layers as required, then click the Home button in the Layer Stack Manager navigation bar to return to the Board mode .
Edit the Substack Name in the Properties panel to reflect its function in the overall design.
Continue to add a Substack for each Region in the rigid-flex design.
When layers are copied from an existing Substack to create a new Substack, those layers are then common to both Substacks - editing a layer's properties in one Substack will apply to that layer in both Substacks. If a Substack requires layers with unique properties, add those layers directly into that Substack (as shown in the video above).
### Material Usage
[![Enable the Individual Material Usage option to allow different adjacent layers.](../../../../../reference-pics/RF2_MaterialUsage1.webp)](../../../../../reference-pics/RF2_MaterialUsage1.webp)
Enable the Individual Material Usage option to allow different adjacent layers.
A rigid-flex design often has copper and dielectric layers that are common through the rigid and flex regions, but different outer dielectric layers, such as the coverlays. To help the designer manage this, the *Properties* for the selected Substack includes a **Material Usage** option.
Common - material usage means: all layers in the Substack with the least layer count must have identical layers (and properties) as the layers in adjacent Substacks. This includes both the common copper/dielectric layers as well as any special purpose outer dielectric layers, such as coverlays.
Individual - enable the Individual mode to allow different combinations of adjacent materials in this Substack.
## Creating a Branch
If the design has a structure of stackups that cannot be modeled in the *Board view* , then it requires the Branch feature. In the example shown in the image below, there are four flexible regions radiating from different layers on the main board, with each flex region having a small rigid region at the end. Although it is possible to connect the four flex regions to the MainBoard without using Branches, it is not possible to create the small rigid region at the end of each flex region.
![The selected Region, ConnectorRegion4, is getting the Substack ConnectorRigid4 assigned.](../../../../../reference-pics/BPM_Branches3.webp)
The selected Region, ConnectorRegion4, is getting the Substack ConnectorRigid4 assigned.
This board requires the use of the Branch feature. A Branch grows from a Substack, one Substack can have multiple branches radiating from it. In this example the MainBoard Substack has four branches; `FirstFlexBranch` , `SecondFlexBranch` , `ThirdFlexBranch` and `ForthFlexBranch` .
![Use the controls in the Navigation Bar to switch from one Branch to another.](../../../../../reference-pics/Branches_static.webp)
Use the controls in the Navigation Bar to switch from one Branch to another.
Working with branches:
A Branch is created with the currently selected Substack as its base, select the required Substack before adding a Branch.
Click the button and select Branch from the menu. The new Branch will appear, containing just the common Substack being branched from. Enter a suitable Branch Name in the Properties panel.
Add new Substacks to the Branch, as required.
Use the Layer Stack Manager's Navigation Bar to switch from one Branch to another .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.