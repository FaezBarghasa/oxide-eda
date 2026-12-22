# Understanding Connectivity on Your PCB

_Source: https://www.altium.com/documentation/altium-designer/pcb/understanding-connectivity_

In the PCB editor, the connectivity between the nodes in a net is represented by a series of point-to-point connection lines, which are collectively referred to as the ratsnest. When the design is transferred from the schematic ( **Design » Update PCB** ), the components are placed on the PCB design space and the connection lines are displayed (as thin, solid lines).
Within an individual net, the connection lines join all of the nodes in that net. The pattern, or order they connect, is called the *Net Topology* , which is discussed below .
![The nodes in the net are connected by connection lines in accordance with the applicable Routing Topology rule (the default is Shortest).](../../../reference-pics/NetConnectionLines.webp?VersionId=0h9i6rLssQnf9KzBRX3kh2sskhhqc5jW)
The nodes in the net are connected by connection lines in accordance with the applicable Routing Topology rule (the default is Shortest).
[![In this design, the GND and 5V nets use a different color for their connection lines.](../../../reference-pics/ConnectionLines.webp?VersionId=3TCPANvTyLP90bZouGpQlIkfUZ35Nc7F)](../../../reference-pics/ConnectionLines.webp?VersionId=3TCPANvTyLP90bZouGpQlIkfUZ35Nc7F)
In this design, the GND and 5V nets use a different color for their connection lines.
As well as being a helpful guide during component placement, the connection lines are also a valuable guide during interactive routing and autorouting.
To learn more about how the connectivity is created in the schematic, refer to the
Creating Circuit Connectivity in Your Schematics
page.
The PCB editor includes a net analyzer that constantly monitors the location of all objects in the design space and updates the connection lines when any net-type object is edited (including an object being moved). For example, when a component is moved, the far end of each connection from that component can jump from one target pad to another target pad, as they are updated to maintain the topology defined by the applicable design rule. An example of this is shown for the GND net in the video below; this net has a topology of shortest.
![Note how the GND connection lines jump around as the resistor is moved, automatically being rearranged to keep the shortest overall connection length.](../../../reference-pics/ConnectionLineOptimization2_static.webp?VersionId=8wGadSIryoMp2Xff392A2E74cPlVQsVm)
Note how the GND connection lines jump around as the resistor is moved, automatically being rearranged to keep the shortest overall connection length.
## Finding a Net on the Board
An un-routed board can appear intimidating - a mass of connection lines crisscrossing all over the board. A good approach to routing is to work from the schematic, where you can easily locate important components and critical nets. You can cross-select and cross-probe directly from the schematic components and nets, highlighting the equivalent item on the PCB. Learn more about [Working Between the Schematic and the Board](/documentation/altium-designer/sch-pcb) .
A valuable feature is the PCB editor's ability to mask or dim objects in the design space. This filtering feature will fade out everything, except the object(s) that pass through the filter. The image below shows a single net has been selected, with the filtering system set to **Dim** all objects that do not pass the filter.
To explore this, set the [PCB panel](/documentation/altium-designer/pcb/pcb-panel) to **Nets** mode, this will display a list of nets on the board. Use the dropdown to set the filter mode to **Dim** or **Mask** , then enable the **Select** and **Zoom** options, as shown in the image below.
As you click on a net name in the panel the design space display will change, zooming to show the nodes in the net, and fading out everything except the pads and connection lines in the net - effectively pulling that net out from the rest of the board. Note that even when you click in the workspace the filter remains, the chosen net remains clearly visible, making it easy to examine or route.
![Use the filter feature to make it easier to find a net or net class.](../../../reference-pics/PcbPanel_Nets_AD18_0.webp?VersionId=1nSxmP3tCJ9.6VUEWa2VZOkVZ4CfWRv7)
Use the filter feature to make it easier to find a net or net class.
Click the **Clear** button at the top of the *PCB* panel to clear the filter and restore the entire design space to normal brightness (or press the **Shift+C** shortcut).
Note that as well as an individual net, you can filter out a class of nets (if any classes are defined) in the **Net Classes** section of the panel, and also interactively select multiple nets (hold **Ctrl** as you click in the *PCB* panel to select a net name).
Connection line(s) of a specific net can be selected to display their properties in the *Properties* panel by using the `IsConnection And InNet('<NetName>')` query in *PCB Filter* panel ( ![](../../../reference-pics/Pnl_Properties_ConnectionLine.webp?VersionId=CfcbcNYd.z9qdUdCI0WU_LEk4nnrZ3bV) ).
For more information about working with the query language and the *Filter* panels, refer to the [Working with the Query Language](/documentation/altium-designer/query-language) page.
### Browsing Nets
In the [PCB panel's](/documentation/altium-designer/pcb/pcb-panel) **Nets** mode, its three main regions change to reflect the net hierarchy of the current PCB design (in order from the top):
Net Classes , as defined by the board.
Individual member Nets within a class.
Individual Primitives within a Net (pads, vias, tracks, and fills).
#### Net Classes
In the top region of the panel ( **Net Classes** ), right-click on a net or net item entry then choose **Properties** from the subsequent menu (or double-click on the entry directly) to access the [Edit Net Class dialog](/documentation/altium-designer/sch-pcb/classes#Edit_Class_Dlg) in which you can view or edit the net membership of the class, rename it, or add additional classes.
[![](../../../reference-pics/Edit_Net_Class.webp?VersionId=eZEqVu8EgeaAWtuycoK2xHDN4y_vWass)](../../../reference-pics/Edit_Net_Class.webp?VersionId=eZEqVu8EgeaAWtuycoK2xHDN4y_vWass)
You can also manage net classes using the following commands of the **Design** **»** **Netlist** sub-menu of the main menus or the **Net Actions** sub-menu of the right-click menu of selected net object(s):
Create NetClass from Selected Nets - this command is used to create a new net class from two or more selected nets in the design space. After launching the command, the Object Class Name dialog will open. Use this to specify the required name for the new Net Class. After clicking OK , the net class will be created and the selected nets will be added as members.
Add Selected Net(s) to NetClass - this command is used to add one or more selected nets to an existing net class. After launching the command, the Choose Net Class dialog will open. This dialog lists all of the existing net classes. Select the target class then click OK . The net(s) will be added as members of that class.
Remove Selected Net(s) From NetClass - this command is used to remove one or more selected nets from an existing net class. After launching the command, the Choose Net Class dialog will open. This dialog lists all of the existing net classes. Select the target class then click OK . The net(s) will be removed as members from that class.
![The Choose Net Class dialog](../../../reference-pics/Choose_Net_Class.webp?VersionId=_KVgZ2VTj8ccj2bq5OUog3AMtp.0VjcH)
The *Choose Net Class* dialog
The easiest and quickest way to select nets (or rather the objects thereof) in the design space is to use the
PCB
panel configured in its
Nets
mode. Choose
<All Nets>
in the
Net Classes
region then select the required net(s) in the
Nets
region. Filtering is applied to the design workspace, leaving just those electrical objects associated with the chosen net(s) selected (make sure the
Select
option is enabled on the panel and also that the highlighting mode is either set to
Mask
or
Dim
). This makes it especially easier to distinguish the objects if using the right-click method of access.
To learn more about working with classes, refer to the
Working with Classes on a Schematic & PCB
page.
#### Nets
The middle region of the panel displays nets from the Net Class(es) selected in the region above.
[![](../../../reference-pics/Nets_MiddleRegionPCBPanel_AD20.webp?VersionId=Od.EnWkUI.339mfjo9yNokU2Y_eOuHEI)](../../../reference-pics/Nets_MiddleRegionPCBPanel_AD20.webp?VersionId=Od.EnWkUI.339mfjo9yNokU2Y_eOuHEI)
The following information is listed with each Net by default:
![](../../../reference-pics/Icon_NetColorInPanel.webp?VersionId=OjY8Ux6L6ID6IEUx9PxhmK3OghhK0wof) - this feature has two functions:
 
 
C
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
 
-
 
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
 
n
e
t
.
 
T
h
i
s
 
c
o
l
o
r
 
i
s
 
a
l
w
a
y
s
 
a
p
p
l
i
e
d
 
t
o
 
t
h
e
 
n
e
t
'
s
 
c
o
n
n
e
c
t
i
o
n
 
l
i
n
e
s
.
 
I
t
 
c
a
n
 
a
l
s
o
 
b
e
 
a
p
p
l
i
e
d
 
t
o
 
t
h
a
t
 
n
e
t
'
s
 
r
o
u
t
i
n
g
 
u
s
i
n
g
 
t
h
e
 
n
e
t
 
c
o
l
o
r
 
d
i
s
p
l
a
y
 
o
v
e
r
r
i
d
e
 
f
e
a
t
u
r
e
.
 
D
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
 
t
o
 
e
d
i
t
 
t
h
e
 
c
o
l
o
r
 
f
o
r
 
t
h
i
s
 
n
e
t
,
 
o
r
 
r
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
 
e
d
i
t
 
t
h
e
 
c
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
 
n
e
t
s
.
 
 
*
c
h
e
c
k
b
o
x
*
 
-
 
c
h
e
c
k
 
t
h
i
s
 
t
o
 
a
p
p
l
y
 
t
h
e
 
c
o
l
o
r
 
t
o
 
t
h
e
 
r
o
u
t
i
n
g
 
(
e
n
a
b
l
e
 
t
h
e
 
n
e
t
 
c
o
l
o
r
 
d
i
s
p
l
a
y
 
o
v
e
r
r
i
d
e
 
f
e
a
t
u
r
e
)
 
f
o
r
 
t
h
i
s
 
n
e
t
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
 
e
n
a
b
l
e
 
(
o
r
 
d
i
s
a
b
l
e
)
 
t
h
e
 
d
i
s
p
l
a
y
 
o
v
e
r
r
i
d
e
 
f
e
a
t
u
r
e
 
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
 
n
e
t
s
.
 
P
r
e
s
s
 
*
*
F
5
*
*
 
t
o
 
e
n
a
b
l
e
/
d
i
s
a
b
l
e
 
n
e
t
 
c
o
l
o
r
 
d
i
s
p
l
a
y
 
o
v
e
r
r
i
d
e
 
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
.
 
►
 
S
e
e
 
[
N
e
t
 
C
o
l
o
r
 
O
v
e
r
r
i
d
e
 
-
 
D
i
s
p
l
a
y
i
n
g
 
t
h
e
 
N
e
t
 
C
o
l
o
r
 
o
n
 
R
o
u
t
e
d
 
N
e
t
s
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
r
o
u
t
i
n
g
/
p
r
e
p
a
r
i
n
g
#
N
e
t
C
o
l
o
r
O
v
e
r
r
i
d
e
_
D
i
s
p
l
a
y
i
n
g
T
h
e
N
e
t
C
o
l
o
r
O
n
R
o
u
t
e
d
N
e
t
s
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
.
**Name** - name of the net.
**Node Count** - the total number of pads in this net.
**Routed Length** - the sum of the lengths of the placed track and arc segments that form the routing, plus the vertical distance traversed through vias (see note below). The routed length calculator does not attempt to resolve overlapping track segments or routing wiggles inside pads.
**Signal Length** - accurate calculation of the total node-to-node distance. Placed objects are analyzed to: resolve stacked or overlapping objects and wandering paths within pads; and via lengths are included. If the net is not completely routed the Manhattan (X + Y) length of the connection line is also included. If there are Length design rules configured, the routed state of each net targeted by the rule is also colored, highlighted in yellow if the route length < rule minimum, clear if the net passes the rule, or red if the route length > rule maximum. The following notes apply to Signal Length calculations:
 
 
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
 
n
e
t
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
 
n
e
t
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
 
►
 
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
 
 
A
 
s
i
g
n
a
l
 
i
s
 
a
 
p
o
i
n
t
-
t
o
-
p
o
i
n
t
 
e
n
t
i
t
y
;
 
f
o
r
 
t
h
i
s
 
r
e
a
s
o
n
,
 
o
n
l
y
 
n
e
t
s
 
w
i
t
h
 
t
w
o
 
n
o
d
e
s
 
w
i
l
l
 
s
h
o
w
 
a
 
S
i
g
n
a
l
 
L
e
n
g
t
h
 
i
n
 
t
h
e
 
*
*
N
e
t
s
*
*
 
m
o
d
e
 
o
f
 
t
h
e
 
p
a
n
e
l
 
(
n
e
t
s
 
w
i
t
h
 
o
t
h
e
r
 
N
o
d
e
 
c
o
u
n
t
s
 
w
i
l
l
 
d
i
s
p
l
a
y
 
`
0
`
 
)
.
 
F
o
r
 
n
e
t
s
 
w
i
t
h
 
m
o
r
e
 
t
h
a
n
 
t
w
o
 
n
o
d
e
s
,
 
d
e
f
i
n
e
 
x
S
i
g
n
a
l
s
 
t
o
 
c
a
l
c
u
l
a
t
e
 
t
h
e
i
r
 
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
.
 
►
 
S
e
e
 
[
P
C
B
 
-
 
x
S
i
g
n
a
l
s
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
c
b
-
p
a
n
e
l
#
x
s
i
g
n
a
l
s
)
 
.
 
►
 
S
e
e
 
[
D
e
f
i
n
i
n
g
 
H
i
g
h
 
S
p
e
e
d
 
S
i
g
n
a
l
 
P
a
t
h
s
 
w
i
t
h
 
x
S
i
g
n
a
l
s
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
x
s
i
g
n
a
l
s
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
 
x
S
i
g
n
a
l
s
.
**Total Pin/Package Length** - the sum of all the Pin Package Length values in all pads in that net. This value is defined as a property of the PCB pad and can also be specified in the schematic pin.
**Unrouted (Manhattan)** - the vertical plus horizontal (X+Y) distance of all unrouted sections.
Right-click in the region then use the **Columns** sub-menu to add the following columns:
**Min** / **Max** - settings from the applicable Length and Matched Length design rules. If there is no applicable rule(s) defined, the internal defaults of `Min=0mil` and `Max=99999mil` are used. ► See [Length Tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning) to learn more how the Min and Max settings are derived from the Length and Matched Length design rules.
Estimated Length - this is the Routed Length plus the length of connection lines for any section still to be routed. It does not use the Manhattan length for the unrouted portion; instead it uses the direct point to point distance.
Delay - the time it takes for a signal to propagate along that route.
Vertical distance through a via
- the vertical distance a signal travels through a via is the sum of all layer thicknesses (copper and dielectric) between the start and stop layers copper layers, plus half the thickness of the start layer and half the thickness of the stop layer.
The length and delay for a net that is part of a defined [Supply Nets design rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#supply_nets) (or part of a net class used with such a rule) are not calculated (values are shown as `n/a` in the panel).
Double-click on the entry for a specific net in the **Nets** region (or right-click on the net entry then choose the **Properties** command from the context menu) to open the *Edit Net* dialog from which you can modify the properties of the net.
[![](../../../reference-pics/Dlg_EditNet_AD18_0.webp?VersionId=Ssy5YtKGSNzICkI40q25Lq9AxauAKsEb)](../../../reference-pics/Dlg_EditNet_AD18_0.webp?VersionId=Ssy5YtKGSNzICkI40q25Lq9AxauAKsEb)
**Options and Controls of the Edit Net Dialog**
### Properties
Net Name - rename the net, if desired.
Connection Color - click to open the Choose Color dialog to choose a connection color for the specified net. This net color can also be applied to the routed net, when the Net Color Override feature is enabled (press F5 ).
Hide Connections - enable to hide connection wires.
Hide Jumpers - enable to to hide jumpers or short connections between routed segments.
Remove Loops - enable to automatically remove any redundant loops that are part of this net.
### Pins in Other Nets
This is a list of all the pins on the PCB. Pins that are currently assigned to a net include their net name in brackets. Select the pins you wish to add to the net being edited. Use the **Shift** and **Ctrl** keys to select multiple pins. Use the control buttons to move selected pins into the current net list or right-click to remove selected pins from the list using the context menu.
#### Buttons
- use to add all Pins in Other Nets to Pins in This Net .
- use to add the selected Pins in Other Nets to Pins in This Net . Use the Shift and Ctrl keys to select multiple pins.
- use to move all Pins in This Net to Pins in Other Nets .
- use to move the selected Pins in This Net to Pins in Other Nets . Use the Shift and Ctrl keys to select multiple pins.
After moving a pin from the **Pins in Other Nets** list to **Pins in This Net** list, you may right-click on the moved pin and select the **Remove One** command to move it back to the **Pins in Other Nets** list.
### Pins in This Net
Lists all pins in this net. Select the pins you wish to remove from this net. Use the **Shift** and **Ctrl** keys to select multiple pins. Use the control buttons to move selected pins out of the current net list or right-click and use the context menu to remove selected pins.
### Current Interactive Routing Settings
#### Grid
The grid region lists any current settings for interactive routing.
Track Width - lists the track width field of the current interactive routing settings, which is editable and may be changed to your preference and/or design requirements.
Name - lists the Current Routing , Layer Stack Reference , and Absolute Layer .
Index - lists the index number.
#### Diagram
Via Hole Size - this represents the current via hole size's user choice value that is stored in the net. This dialog provides a way to modify the current values for the current interactive routing settings. If the values are zero, the user choice values are not being sourced from this dialog and the last used value for this board will be used.
Via Diameter - this represents the current via size's user choice value that is stored in this net. This dialog provides a way to modify the current values for the current interactive routing settings. If the values are zero, the user choice values are not being sourced from this dialog and the last used value for this board will be used.
All Widths - this is the current routing and their layer reference values that represent the current user choice values that are stored in the net. It provides a way to modify the current values for the current interactive routing settings. If the values are zero, the user choice values are not being sourced from this dialog and the last used value for this board will be used.
Layers in Layer-Stack only - enable to apply the via parameters for layers in the layer-stack only.
The
Edit Net
dialog can also be accessed from the design space by right-clicking over a placed design object then choosing the
Net Actions
»
Properties
command from the context menu. The dialog will open for the parent net to which the object is associated.
#### Primitives
The display/inclusion of each net item type in the bottom **Primitives** region of the panel is dependent on whether the corresponding option for each has been enabled on the right-click menu, accessed from either the **Nets** or **Primitives** regions.
![Right-click on a net or net item entry to select the included items.](../../../reference-pics/Pnl_PCB_Nets_ShowPrimitives_AD25.webp?s12194d1756477883652)
Right-click on a net or net item entry to select the included items.
Note that the **Primitives** list right-click context menu also offers the option to create an xSignal between two selected items. See [PCB - xSignals](/documentation/altium-designer/pcb/pcb-panel#xsignals) for more information.
## Managing the Display of the Connection Lines
*Related page:* [Your View of the PCB](/documentation/altium-designer/pcb/your-view-of-the-board)
The connection lines are a valuable aid to help with placing and orienting the components and to guide you during routing. However, their presence can also create a lot of visual clutter. To help with this, the PCB editor includes the features described below to help the designer manage the display of connection lines.
### Changing the Connection Line Color
When the design is transferred from the schematic into the PCB workspace, default layer and color settings are applied. As part of this process, all of the connection lines are assigned the default **Connection Lines** color, as defined in the **System Colors** section of the **Layers & Colors** tab of the [View Configuration](/documentation/altium-designer/pcb/your-view-of-the-board#the-view-configuration-panel) panel ( **L** shortcut). View configurations are available for use in both 2D and 3D workspaces, and can be saved and re-applied ( **View Options** tab of the *View Configuration* panel).
![](../../../reference-pics/Connection_Lines_option.webp?VersionId=RiW1s6Bp76cDihu2LtXrbekT.JBZVEGe)
An easy way to make important nets stand out during the routing process is to change the color of their connection lines. To do this, double-click the net name in the *PCB* panel to open the *Edit Net* dialog, where you can edit the connection line color (set the panel to **Nets** mode).
![](../../../reference-pics/Change_Connection_Line_Color.webp?VersionId=ps47FZpfRJFhXIiMheNRjMRWzLYYOEj.)
Alternatively, to change the color of one *or* multiple nets, first select the required nets in the *PCB* panel, then right-click on a selected net and choose the **Change Net Color** command.
![In the PCB panel, right-click on selected nets to change the color of their connection lines.](../../../reference-pics/ChangeNetColor_AD19_0.webp?VersionId=3VGwYTWkCGN1B0DMsYh3qHu9alnAFz8E)
In the PCB panel, right-click on selected nets to change the color of their connection lines.
### Displaying Connection Lines using the Layer Colors
As well as assigning the connection line color for individual nets, you can also display the connection lines using the colors of the start and end layers that the connection line travels between. If a connection line travels from an object on one layer to an object on a different layer, the connection starts in the color of the layer of the first object, then morphs to the color of the layer it ends on, as it approaches the object on that layer (as shown in the image below).
Note that this gradient color override is only applied to nets that travel from one layer to another; if the connection starts and ends on the same layer, it retains its defined color.
This feature is helpful when you are routing a multi-layer board, as it indicates the target layer that the connection being routed, must go to. Note that color morphing is only applied to connections that travel from one layer to another, if the connection starts and ends on the same layer it retains the assigned net color.
To use the layer color feature, enable the **Use Layer Colors for Connection Drawing** option in the **View Options** tab of the *View Configurations* panel, as shown below.
[![Connection lines can be displayed using their start-and-end layer colors. In the image on the right, a number of nets have had routing segments removed to show how the connection lines display.](../../../reference-pics/UseLayerColorsForNets_AD19_0.webp?VersionId=cV1EpppPhneUrzUpHiY93hj7aYRTMYgW)](../../../reference-pics/UseLayerColorsForNets_AD19_0.webp?VersionId=cV1EpppPhneUrzUpHiY93hj7aYRTMYgW) [![Connection lines can be colored to show their starting and ending layers](../../../reference-pics/LayerColors_AD18_0.webp?VersionId=qWrf_STMm2ycVCkOixofi7EOVuyISA3K)](../../../reference-pics/LayerColors_AD18_0.webp?VersionId=qWrf_STMm2ycVCkOixofi7EOVuyISA3K)
Connection lines can be displayed using their start-and-end layer colors. In the image on the right, a number of nets have had routing segments removed to show how the connection lines display.
### Displaying Connection Lines in Single Layer Mode
A multi-layer board is visually dense, making it difficult to interpret what is going on. To help with this, you can easily switch the layer display from the enabled layers to Single Layer mode, by pressing the **Shift+S** shortcut.
Normally, when you do this, all connection lines that do not either start or end on the current layer are also hidden, as it is assumed that they are not relevant. To always display the connection lines, enable the **All Connections in Single Layer Mode** option in the **View Options** tab of the *View Configurations* panel, as shown below.
![Control the display of connection lines in Single Layer mode.](../../../reference-pics/ShowAllinSingleLayerMode_AD19_0.webp?VersionId=p26PrqUPHzqMNrDok5zkFn3sv0VJteYa)
Control the display of connection lines in Single Layer mode.
### Hiding/Displaying Connection Lines
As an alternate to filtering nets via the *PCB* panel, you can completely hide one, many, or all of the connection lines. There are a number of commands to control the display of connection lines in the **View » Connections** submenu. You can also access these commands while you are working by pressing the **N** shortcut key. Use the available commands to:
Show or hide all connection lines for the design.
Show or hide all connection lines associated with a chosen net. If you do not know the location of a pad on the net, or one of its connection lines, click in free space and a dialog will pop up, prompting for the net name. If you are unsure of the net name, type **?** and click **OK** to launch the *Nets Loaded* dialog, which lists all loaded nets for the design. The connection lines for the net you choose in the dialog will be hidden when you click **OK** . To show or hide the connection lines of the net to which an object in the design space is assigned, you can right-click over the net object and choose the **Net Actions » Show Nets** or **Hide Nets** command from the context menu.
Show or hide the connection lines for all nets associated with a chosen component. If you do not know the location of a component, click in free space and a dialog will pop up, prompting for the component's designator. If you are unsure of the designator, type **?** and click **OK** to launch the *Components Placed* dialog, which lists all components in the design. The connection lines for all nets associated to the component you choose in the dialog will be hidden when you click **OK** . To hide the connection lines with respect to all nets associated with selected components, you can right-click over a component (or select more than one component) and choose the **Component Actions » Show Nets** or **Hide Nets** command from the context menu.
All of the available commands have accelerator keys, making it an efficient method of performing such tasks as hiding all connection lines ( N , H , A ), then displaying the connection lines for a specific net ( N , S , N ).
During component moves, all connection lines are automatically hidden. You may cycle through the display of these connection lines while moving a component. To do so, press the N key while in movement mode. When pressing the N key in movement mode, the Heads Up display cycles between displaying Breaks, Hidden, or Pad To Pad, depending on which connection you'd like to display.
## Net Topology
The pattern or order that the nodes in the net are connected to each other is called the net topology. Net topology is controlled by the applicable [Routing Topology](/documentation/altium-designer/pcb/design-rule-types/routing#routing_topology) design rule, which defaults to a topology of Shortest. Shortest means the nodes in the net are connected to each other in a pattern that gives the shortest overall connection length for that net. This overall length is monitored as you move a component, and the pattern of the connection lines will change dynamically to keep the overall length shortest. This can be observed in the animation shown above, where the lines connecting downward from the bottom of the moving component jump as the component is being moved - this happens each time one of the connected pads moves closer to another pad in their net.
### Applying a Pre-defined Topology using the Routing Topology design rule
Additional [Routing Topology design rules](/documentation/altium-designer/pcb/design-rule-types/routing#routing_topology) can be created to configure a net (or net class ) to use a different topology. To demonstrate this, in the images shown below the default topology rule is shown on the left, and that same net with a new routing topology of Starburst having been applied is shown on the right. In a Starburst topology, the connections radiate from the pad with an **Electrical Type** of `Source` (the default type for all pads is Load).
![For the default topology, the connection lines are placed to give the shortest overall connection length. In the Starburst topology, the connection lines all radiate from a Source pad.](../../../reference-pics/NetTopology_Shortest.webp?VersionId=9OCjx1RxIcB047VMbuJJtM3YyYxjMRZH) ![Image showing the connection lines arranged in a Starburst net topology](../../../reference-pics/NetTopology_Starburst.webp?VersionId=u3eUJ0_BV93b91ZG3UCfl0Q5u5hVgQaR)
For the default topology, the connection lines are placed to give the shortest overall connection length. In the Starburst topology, the connection lines all radiate from a Source pad.
### Applying a Custom Topology
Within an individual net, the connection between two nodes is referred to as a From-To. To control the path of the connection lines down at the individual pin-to-pin level, you can manually define From-Tos within a net, effectively creating a custom net topology.
From-Tos are defined by setting the [PCB panel](/documentation/altium-designer/pcb/pcb-panel) to **From-To Editor** mode. The process of defining a From-To is to select two **Nodes on Net** in the panel, and click the **Add From To** button. To clearly identify From-Tos in the design space, they are shown as a dashed line instead of a solid line.
![A From-To has been defined between 2 pads, note how the From-To line is displayed as dashed rather than solid.](../../../reference-pics/DefineFrom-To-highlight_AD19_0.webp?VersionId=l5Dph49N3mNUSGPcfNPW0ptsE6_KAxoC)
A From-To has been defined between 2 pads, note how the From-To line is displayed as dashed rather than solid.
When the *PCB* panel is in **From-To Editor** mode, all of the connection lines that are not From-Tos, are hidden.
The *PCB* panel’s **From-To Editor** mode is divided into three sections:
Nets
Nodes of the selected net
From-Tos on Net
As you click on a net entry, all of the nodes on that net will be loaded into the middle region of the panel. Double-clicking on a net entry will open the Edit Net dialog in which you can edit the properties of the net, including node membership.
[![](../../../reference-pics/Edit_Net_dlg.webp?VersionId=W2Cxsmt1YFHDd7f2E.oV48H_VoO8K3KW)](../../../reference-pics/Edit_Net_dlg.webp?VersionId=W2Cxsmt1YFHDd7f2E.oV48H_VoO8K3KW)
#### Adding From-Tos
To add a user-defined From-To between two nodes in a selected net, select the two nodes in the **Nodes on Net** region of the panel then click the **Add From To** button.
![](../../../reference-pics/Add_FromTo_button.webp?VersionId=7qgSgkGB9_Lc0VqXM0DpuATON4Hbw1Y9)
You can select the two nodes (pads) for a From-To directly within the design space. As you select a node, its corresponding entry in the
Nodes on Net
region of the panel will become selected.
The newly added From-To will appear listed in the **From-To on Net** region of the panel and appears in the design space as a dotted line between the two nodes.
![A new From-To has been created on the net.](../../../reference-pics/New_FromTo.webp?VersionId=UzZo2FQ9rRrCi5o0456SVRFcmlYEAbwq)
A new From-To has been created on the net.
![A user-defined From-To in the design space.](../../../reference-pics/fromto1.webp?VersionId=aKfpskUSPGHkHIml5ndsaI6bwIR27hix)
A user-defined From-To in the design space.
To remove a From-To, select its entry in the **From-To on Net** region of the panel then click the **Remove** button.
#### Choosing a Predefined Topology
The topology of a net is the arrangement or pattern of the pin-to-pin connections. By default, pin-to-pin connections of each net are arranged to give the shortest overall connection length.
A topology is applied to a net for a variety of reasons: for high speed designs where signal reflections must be minimized, the net is arranged with a daisy chain topology; for ground nets, a star topology could be applied to ensure that all tracks come back to a common point. You can either create dedicated From-Tos for node pairs in a net or you can choose to generate From-Tos for the net based on one of the predefined routing topologies available.
The following topologies are available and can be accessed from the **From-To on Net** region of the panel by clicking the **Generate** button:
Shortest - this topology connects all nodes in the net to give the shortest overall connection length.
**Daisy Simple** - this topology chains all the nodes together, one after the other. The order they are chained is calculated to give the shortest overall length. If a source and terminator pad are specified, then all other pads are chained between them to give the shortest possible length. If multiple sources (or terminators) are specified, they are chained together at each end. ![](../../../reference-pics/Diagram_Daisy_Simple.webp?VersionId=at5Q_EdRyTKT8IkHBHweTtqUy5a3gR4u)
**Daisy Balanced** - this topology divides all the loads into equal chains, the total number of chains equal to the number of terminators. These chains then connect to the source in a star pattern. Multiple source nodes are chained together. ![](../../../reference-pics/Diagram_Daisy_Balanced.webp?VersionId=DHuacqenDy8sW65Efacd9Zck6ozkod8G)
**Daisy Mid-Driven** - this topology places the source node(s) in the center of the daisy chain, divides the loads equally and chains them off either side of the source(s). Two terminators are required, one for each end. Multiple source nodes are chained together in the center. If there are not exactly two terminators, the Daisy-Simple topology is used. ![](../../../reference-pics/Diagram_Daisy_Mid_Driven.webp?VersionId=3KDDWk5PI4TILDU4ygbuYZ6pUCM4R5SY)
Starburst - this topology connects each node directly to the source node. If terminators are present, they are connected after each load node. Multiple source nodes are chained together, as in the Daisy Balanced topology.
A pad can be defined as a Source, Terminator or Load by changing the entry for the **Electrical Type** field accordingly in the [Pad mode of the Properties panel](/documentation/altium-designer/pcb/pads-vias#pad_properties) . Access to the **Pad** mode of the *Properties* panel is made by double-clicking on the entry for the pad in the **Nodes on Net** region.
![Setting a pad's Electrical Type to Source in the Pad mode of the Properties panel.](../../../reference-pics/Pnl_Properties_Pad_AD22.webp?VersionId=KgoOouEDTd7TMOV178N94VMyiROzgv7L)
Setting a pad's **Electrical Type** to Source in the **Pad** mode of the *Properties* panel.
When you change the electrical type for a pad to Source or Terminator, an "[S]" or "[T]" will be placed in the design space to distinguish it.
![](../../../reference-pics/PCB_Pnl-PCB_Pad_Electrical_Type.webp?VersionId=BoNu.txatcUkmQlEh6dor5zFnQnZymCI)
#### Notes
A system-generated connection line does not appear in the design space as a separate entity. Only the associated pin-to-pin connection line for the From-To is displayed, which is used for interactive routing/Autorouting guidance.
A user-defined From-To appears in the design space as a dotted line, separate and distinct from the pin-to-pin connection line that is also displayed when the FromTo is added. The user-defined From-To line controls where the associated pin-to-pin connection line starts and finishes. This is best demonstrated by example. Consider a user-defined From-To added between the logically connected pins of two components. A connection line is also added and displayed ( *PCB* panel configured in **Nets** mode): ![](../../../reference-pics/image235.webp?VersionId=7SENEU6VO.BDBPxyzdAdWy.RzEx.NQz4)
The pin-to-pin connection line - used for routing purposes - conceals the presence of the distinctly separate user-defined From-To line. However, as you start to route the connection, you can see the distinct and separate nature of the two lines: ![](../../../reference-pics/image237.webp?VersionId=lhrhrDd8NLm83BCAeQQg85IKXNt6Fcn7)
If the routing is now suspended, the net analyzer adds a connection line so as to maintain the required topology, shown as a dotted line (called a Broken Net Marker), indicating that the net should be routed between these two points to maintain the topology determined by the user through the addition of the user-defined FromTo: ![](../../../reference-pics/image239.webp?VersionId=f4wDxuv75FRSksYC6XEKJCjlDIlQYwbn)
If you specify user-defined From-Tos for only part of a net, the PCB editor will set the remaining pin-to-pin connections (system-generated From-Tos) to the Shortest topology.
The type of From-To determines how the Connectivity Analyzer treats the connection line in the design space when, for example, a net object is moved or part of a net is manually routed:
 
 
S
y
s
t
e
m
-
g
e
n
e
r
a
t
e
d
 
F
r
o
m
-
T
o
 
-
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
l
i
n
e
 
c
a
n
 
b
e
 
m
o
v
e
d
 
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
 
a
s
 
p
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
 
a
n
a
l
y
z
e
r
'
s
 
r
e
-
o
p
t
i
m
i
z
a
t
i
o
n
 
t
o
 
k
e
e
p
 
t
h
e
 
d
e
f
a
u
l
t
 
t
o
p
o
l
o
g
y
 
o
f
 
t
h
e
 
n
e
t
 
(
i
.
e
.
,
 
S
h
o
r
t
e
s
t
)
.
 
 
U
s
e
r
-
d
e
f
i
n
e
d
 
F
r
o
m
-
T
o
 
-
 
i
f
 
t
h
e
 
F
r
o
m
-
T
o
 
i
s
 
n
o
t
 
t
h
e
 
r
e
s
u
l
t
 
o
f
 
s
e
l
e
c
t
i
n
g
 
a
 
p
r
e
d
e
f
i
n
e
d
 
t
o
p
o
l
o
g
y
,
 
t
h
e
 
c
o
n
n
e
c
t
i
o
n
 
l
i
n
e
 
i
s
 
n
o
t
 
c
o
n
s
i
d
e
r
e
d
 
a
s
 
p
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
 
a
n
a
l
y
z
e
r
'
s
 
r
e
-
o
p
t
i
m
i
z
a
t
i
o
n
 
p
r
o
c
e
s
s
.
 
I
f
 
t
h
e
 
F
r
o
m
-
T
o
 
i
s
 
p
a
r
t
 
o
f
 
a
 
p
r
e
d
e
f
i
n
e
d
 
n
e
t
 
t
o
p
o
l
o
g
y
 
(
o
t
h
e
r
 
t
h
a
n
 
S
h
o
r
t
e
s
t
)
,
 
t
h
e
 
n
e
t
 
a
n
a
l
y
z
e
r
 
c
a
n
 
i
n
c
l
u
d
e
 
i
t
 
i
n
 
r
e
-
o
p
t
i
m
i
z
a
t
i
o
n
,
 
a
s
 
l
o
n
g
 
a
s
 
t
h
e
 
c
h
o
s
e
n
 
t
o
p
o
l
o
g
y
 
i
s
 
k
e
p
t
.
Implementation of custom topologies defined using From-Tos can be checked during the Batch [Design Rule Check (DRC)](/documentation/altium-designer/pcb/drc) of the Routing Topology design rules applied to corresponding nets. A violation is detected if there is an electrical connection between the pads of a From-To, and the shortest path contains at least one other pad of this net. ❯ ❮ [![](../../../reference-pics/RoutingTopology_FromTos_1_AD24_5.webp?VersionId=Xd2zb.Ccry8lcWqngkNZQUGThE3BgUlY)](../../../reference-pics/RoutingTopology_FromTos_1_AD24_5.webp?VersionId=Xd2zb.Ccry8lcWqngkNZQUGThE3BgUlY) [![](../../../reference-pics/RoutingTopology_FromTos_2_AD24_5.webp?VersionId=C93xSiPsG9dVle2YAinZLxxjiTDOAZ0E)](../../../reference-pics/RoutingTopology_FromTos_2_AD24_5.webp?VersionId=C93xSiPsG9dVle2YAinZLxxjiTDOAZ0E) [![](../../../reference-pics/RoutingTopology_FromTos_3_AD24_5.webp?VersionId=ygLA3X21A1h64WOtLBTy8nH7nZZc2_It)](../../../reference-pics/RoutingTopology_FromTos_3_AD24_5.webp?VersionId=ygLA3X21A1h64WOtLBTy8nH7nZZc2_It) [![](../../../reference-pics/RoutingTopology_FromTos_4_AD24_5.webp?VersionId=m0xpo77d50ZlTYkBxTVbSMAjIkU1muo_)](../../../reference-pics/RoutingTopology_FromTos_4_AD24_5.webp?VersionId=m0xpo77d50ZlTYkBxTVbSMAjIkU1muo_) ~~Javascript~~ ID: **RoutingTopology_FromTos_AD24_5** Two From-Tos are created between three pads – from pad 1 to pad 2 and from pad 2 to pad 3 Routing is created according to the configuration of From-Tos – there is routing between pads 1 and 2 and between pads 2 and 3. No violation of the Routing Topology rule is detected. Routing is created in a T-branch manner. There are no additional pads in paths according to the From-To configuration, so no violation of the Routing Topology rule is detected. Routing is created between pad 1 and pad 3 and from pad 2 and pad 3. This routing does not match the From-To configuration because there is an additional pad 3 at the path between pad 1 and pad 2, so a violation of the Routing Topology rule for the From-To between pads 1 and 2 is detected. Violations will not be detected for nets with a large number of pads (more than 20) or primitives (more than 1024). The Routing Topology DRC support is in Open Beta and available when the `PCB.Rules.CheckRoutingTopology` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## The Netlist Manager
The *Netlist Manager* dialog accessed by choosing the **Design » Netlist » Edit Nets** command from the main menus provides controls to effectively manage the netlist for the board. Nets can be added, edited or deleted as required, and the pins (or pads) of the components in those nets also can be edited with respect to their properties. Access to other netlist management tools is also provided through this dialog, including the ability to create the netlist based on connected copper on the PCB and the ability to export the netlist from the PCB.
![The Netlist Manager dialog](../../../reference-pics/Netlist_Manager_AD18.webp?VersionId=fuFbRStcX88vZKeZ8pHfapt1ocCn6WgA) The *Netlist Manager* dialog
**Options and Controls of the Netlist Manager Dialog**
**Nets In Board** - this region of the dialog presents all of the nets defined for the board by name. Use the mask field above the list to quickly filter the content. The mask field is used to filter the list to only show strings that match the mask string. You can use the `*` (any characters) wildcard in the mask string - for example, " `*` " to display all nets, or " `D*` " to display all nets that start with the letter `D` .
Edit - click to access the Edit Net dialog in which you can view and modify the properties of the currently selected net (or focused net, when multiple nets are currently selected in the list. The focused net is presented with a dotted border).
Add - click to add a new net for the board. The Edit Net dialog opens in which you can define the properties of the net. The initial, default name for the new net is NewNet ; change as required.
**Delete** - click to delete the currently selected net(s) from the board. A confirmation dialog will appear; click **Yes** to continue with the removal. Standard multi-select techniques ( **Ctrl+click** , **Shift+click** , **Click&drag** ) are supported in the Nets listing.
**Pins In Focused Net** - this region presents all of the pins (component pads) associated/belonging to the currently selected/focused net. For each entry in the list, the identifier for the pin is shown in the format < `ComponentDesignator>-<PinDesignator>` . Use the mask field above the list to quickly filter the content. The mask field is used to filter the list to only show strings that match the mask string. You can use the `*` (any characters) wildcard in the mask string -for example, " `*` " to display all pins in the selected/focused net, or " `U*` " to display only those pins associated with components whose designator start with the letter `U` .
Edit - click to access the Pad dialog in which you can view and modify the properties of the currently selected pin (pad).
Menu - click to access a menu offering the following commands: All commands available on the menu associated to the **Menu** button are also available from the right-click context menu for either region.
 
 
A
d
d
 
N
e
t
 
-
 
u
s
e
 
t
o
 
a
d
d
 
a
 
n
e
w
 
n
e
t
 
f
o
r
 
t
h
e
 
b
o
a
r
d
.
 
T
h
e
 
E
d
i
t
 
N
e
t
 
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
 
i
n
 
w
h
i
c
h
 
y
o
u
 
c
a
n
 
d
e
f
i
n
e
 
t
h
e
 
p
r
o
p
e
r
t
i
e
s
 
o
f
 
t
h
e
 
n
e
t
 
 
D
e
l
e
t
e
 
N
e
t
 
-
 
u
s
e
 
t
o
 
d
e
l
e
t
e
 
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
 
n
e
t
(
s
)
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
.
 
A
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
 
w
i
l
l
 
a
p
p
e
a
r
;
 
c
l
i
c
k
 
Y
e
s
 
t
o
 
c
o
n
t
i
n
u
e
 
w
i
t
h
 
t
h
e
 
r
e
m
o
v
a
l
.
 
 
*
*
U
p
d
a
t
e
 
F
r
e
e
 
P
r
i
m
i
t
i
v
e
s
 
F
r
o
m
 
C
o
m
p
o
n
e
n
t
 
P
a
d
s
*
*
 
-
 
u
s
e
 
t
o
 
r
e
s
y
n
c
h
r
o
n
i
z
e
 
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
 
o
f
 
t
h
e
 
r
o
u
t
i
n
g
 
p
r
i
m
i
t
i
v
e
s
 
t
o
 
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
 
t
o
 
w
h
i
c
h
 
t
h
e
 
p
a
d
s
 
t
h
e
y
 
c
o
n
n
e
c
t
.
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
a
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
 
a
p
p
e
a
r
s
 
a
s
k
i
n
g
 
w
h
e
t
h
e
r
 
y
o
u
 
w
i
s
h
 
t
o
 
u
p
d
a
t
e
 
f
r
e
e
 
p
r
i
m
i
t
i
v
e
 
n
e
t
s
 
w
i
t
h
 
t
h
e
 
c
o
m
p
o
n
e
n
t
-
p
a
d
 
n
e
t
s
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
*
*
Y
e
s
*
*
 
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
 
e
a
c
h
 
p
a
d
,
 
t
h
e
 
c
o
n
n
e
c
t
e
d
 
c
o
p
p
e
r
 
i
s
 
s
e
l
e
c
t
e
d
 
a
n
d
 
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
 
o
f
 
e
a
c
h
 
p
r
i
m
i
t
i
v
e
 
s
e
t
 
t
o
 
m
a
t
c
h
 
t
h
a
t
 
o
f
 
t
h
e
 
p
a
d
.
 
T
h
i
s
 
o
p
e
r
a
t
i
o
n
 
d
o
e
s
 
n
o
t
 
a
f
f
e
c
t
 
t
h
e
 
i
n
t
e
r
n
a
l
 
P
C
B
 
n
e
t
l
i
s
t
.
 
 
C
l
e
a
r
 
A
l
l
 
N
e
t
s
 
-
 
u
s
e
 
t
o
 
c
l
e
a
r
 
a
l
l
 
n
e
t
s
 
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
 
d
e
s
i
g
n
 
d
o
c
u
m
e
n
t
,
 
e
s
s
e
n
t
i
a
l
l
y
 
f
l
u
s
h
i
n
g
 
t
h
e
 
i
n
t
e
r
n
a
l
 
P
C
B
 
n
e
t
l
i
s
t
.
 
T
h
i
s
 
m
a
y
 
b
e
 
d
e
s
i
r
a
b
l
e
 
i
f
 
y
o
u
 
h
a
v
e
 
c
h
a
n
g
e
d
 
n
e
t
 
i
n
f
o
r
m
a
t
i
o
n
 
i
n
 
t
h
e
 
s
o
u
r
c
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
s
 
a
n
d
 
y
o
u
 
w
a
n
t
 
t
o
 
f
u
l
l
y
 
r
e
s
y
n
c
h
r
o
n
i
z
e
 
y
o
u
r
 
P
C
B
 
w
i
t
h
 
t
h
e
 
s
o
u
r
c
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
 
n
e
t
l
i
s
t
 
i
n
f
o
r
m
a
t
i
o
n
.
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
a
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
 
w
i
l
l
 
a
p
p
e
a
r
 
a
l
e
r
t
i
n
g
 
y
o
u
 
t
o
 
t
h
e
 
f
a
c
t
 
t
h
a
t
 
t
h
i
s
 
o
p
e
r
a
t
i
o
n
 
w
i
l
l
 
c
l
e
a
r
 
a
l
l
 
n
e
t
 
i
n
f
o
r
m
a
t
i
o
n
 
f
r
o
m
 
t
h
e
 
P
C
B
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
Y
e
s
 
,
 
a
l
l
 
n
e
t
 
i
n
f
o
r
m
a
t
i
o
n
 
w
i
l
l
 
b
e
 
r
e
m
o
v
e
d
.
 
A
n
y
 
r
o
u
t
e
d
 
t
r
a
c
k
 
w
i
l
l
 
r
e
m
a
i
n
 
r
o
u
t
e
d
,
 
b
u
t
 
w
i
l
l
 
h
a
v
e
 
a
 
N
o
 
N
e
t
 
a
s
s
i
g
n
m
e
n
t
.
 
A
n
y
 
u
n
r
o
u
t
e
d
 
l
o
g
i
c
a
l
 
c
o
n
n
e
c
t
i
o
n
s
 
w
i
l
l
 
b
e
 
r
e
m
o
v
e
d
.
 
 
E
x
p
o
r
t
 
N
e
t
l
i
s
t
 
F
r
o
m
 
P
C
B
 
-
 
u
s
e
 
t
o
 
e
x
p
o
r
t
 
t
o
 
f
i
l
e
 
t
h
e
 
i
n
t
e
r
n
a
l
 
P
C
B
 
n
e
t
l
i
s
t
 
f
o
r
 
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
o
c
u
m
e
n
t
.
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
a
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
 
w
i
l
l
 
a
p
p
e
a
r
 
a
s
k
i
n
g
 
i
f
 
y
o
u
 
w
i
s
h
 
t
o
 
e
x
p
o
r
t
 
t
h
e
 
n
e
t
l
i
s
t
 
f
r
o
m
 
t
h
e
 
P
C
B
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
Y
e
s
 
,
 
a
 
n
e
t
l
i
s
t
 
(
 
E
x
p
o
r
t
e
d
 
<
P
C
B
D
o
c
u
m
e
n
t
N
a
m
e
>
.
N
e
t
 
)
 
i
s
 
c
r
e
a
t
e
d
 
i
n
 
t
h
e
 
s
a
m
e
 
f
o
l
d
e
r
 
a
s
 
t
h
e
 
P
C
B
 
d
e
s
i
g
n
 
d
o
c
u
m
e
n
t
.
 
 
*
*
C
r
e
a
t
e
 
N
e
t
l
i
s
t
 
F
r
o
m
 
C
o
n
n
e
c
t
e
d
 
C
o
p
p
e
r
*
*
 
-
 
u
s
e
 
t
o
 
c
r
e
a
t
e
 
a
 
n
e
t
l
i
s
t
 
f
i
l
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
 
c
o
n
n
e
c
t
i
v
i
t
y
 
c
r
e
a
t
e
d
 
b
y
 
t
h
e
 
r
o
u
t
i
n
g
 
i
n
 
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
.
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
a
 
c
o
n
f
i
r
m
a
t
i
o
n
 
d
i
a
l
o
g
 
w
i
l
l
 
a
p
p
e
a
r
 
a
s
k
i
n
g
 
i
f
 
y
o
u
 
w
i
s
h
 
t
o
 
g
e
n
e
r
a
t
e
 
a
 
n
e
t
l
i
s
t
 
f
r
o
m
 
t
h
e
 
c
o
p
p
e
r
 
o
n
 
t
h
e
 
P
C
B
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
*
*
Y
e
s
*
*
 
,
 
a
 
n
e
t
l
i
s
t
 
(
 
`
G
e
n
e
r
a
t
e
d
 
<
P
C
B
D
o
c
u
m
e
n
t
N
a
m
e
>
.
N
e
t
`
 
)
 
i
s
 
c
r
e
a
t
e
d
 
i
n
 
t
h
e
 
s
a
m
e
 
f
o
l
d
e
r
 
a
s
 
t
h
e
 
P
C
B
 
d
e
s
i
g
n
 
d
o
c
u
m
e
n
t
 
w
h
i
c
h
 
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
 
o
p
e
n
s
 
a
s
 
t
h
e
 
a
c
t
i
v
e
 
d
o
c
u
m
e
n
t
 
i
n
 
t
h
e
 
m
a
i
n
 
d
e
s
i
g
n
 
w
i
n
d
o
w
.
 
E
a
c
h
 
n
e
t
 
i
n
 
t
h
e
 
n
e
t
l
i
s
t
 
g
e
t
s
 
i
t
s
 
n
a
m
e
 
f
r
o
m
 
o
n
e
 
o
f
 
t
h
e
 
p
a
d
s
 
t
o
 
w
h
i
c
h
 
t
h
e
 
r
o
u
t
e
d
 
c
o
p
p
e
r
 
c
o
n
n
e
c
t
s
.
 
T
h
e
 
n
e
t
l
i
s
t
 
w
i
l
l
 
b
e
 
a
d
d
e
d
 
t
o
 
t
h
e
 
*
P
r
o
j
e
c
t
s
*
 
p
a
n
e
l
 
a
s
 
a
 
f
r
e
e
 
d
o
c
u
m
e
n
t
 
u
n
d
e
r
 
t
h
e
 
`
S
o
u
r
c
e
 
D
o
c
u
m
e
n
t
s
`
 
s
u
b
-
f
o
l
d
e
r
.
**Options and Controls of the Pad Dialog**
[![The Pad dialog](../../../reference-pics/padmm.webp?VersionId=ed6NkXKOM9Oq8fCZKD0wiYYrCfYrP0GW)](../../../reference-pics/padmm.webp?VersionId=ed6NkXKOM9Oq8fCZKD0wiYYrCfYrP0GW)
The *Pad* dialog
To toggle the units of measurement used in the open dialog between metric ( `mm` ) and imperial ( `mil` ), press the **Ctrl+Q** shortcut.
### Pad Template
Template - select a Pad template from the dropdown.
Library - displays to which library the Pad template is linked and includes the option to unlink the template from that library.
### Location
Values can be defined in either mm or mil units. When entering a value in units other than the current units, add the mm or mil suffix to the value.
X - the current X position of the center of the pad, relative to the current origin. Edit the value to change the position of the pad relative to the origin.
Y - the current Y position of the center of the pad, relative to the current origin. Edit the value to change the position of the pad relative to the origin.
Rotation - the current pad rotation in degrees. Edit to change the rotation of the pad. Minimum angular resolution is 0.001°.
### Hole Information
Hole Size - the current hole size for the pad. The value specifies the diameter of the hole (in mils or mm) to be drilled in the pad during fabrication. For a single-layer pad (such as an SMD pad or edge connector), this is automatically set to zero. The hole size can be set from 0 to 1000mil and can be set larger than the pad area to define copper free mechanical holes. Edit the value in this field to change the pad hole size. Values can be entered in either mm or mil units.
Tolerance - Setting the hole tolerance attribute can help determine the fits and limits of your board. Specify the minimum ( - ) and maximum ( + ) hole tolerance for the design.
Choose one of the following options to specify the shape of the hole:
Round - specifies a round hole shape (default) for the pad.
Square - specifies a square (punched) hole shape for the pad.
Slot - specifies a round ended slotted hole shape for the pad.
Plated - this option determines whether or not the pad has a plated hole. If both plated and non-plated pads exist in a design, the non-plated holes will be set to use different tools from the plated holes in the NC drill files.
Separate drill files (NC Drill Excellon format 2) are generated for each hole kind ( **Round** , **Square** and **Slot** ) as well as for plated and non-plated holes (as defined by the **Plated** checkbox). This means there can be up to six different drill files generated.
### Properties
Designator - the current pad designator. If the pad is part of a component, the designator is usually set to the corresponding component pin number. The designator can be up to 20 characters in length and cannot include any spaces. Free pads can include a designator or the field can be left empty. If the designator begins or ends with a number, the number will auto-increment when placing a series of pads sequentially. Edit the value in this field to change the pad designator. Note that multiple pads within the same component footprint can share the same designator, if required.
Layer - the layer the pad is currently assigned to. Pads can be assigned to any available layer, Set the Layer to Multi-Layer to define a pad shape on all signal layers.
Net - the net to which the pad is currently assigned. Change the net assignment by clicking in the field and choosing a net from the drop-down list. Select No Net to specify that the pad is not connected to any net. The Net property is used by the Design Rule Checker to determine if a PCB object is legally placed.
Electrical Type - this field displays the current electrical status of the pad. This status is only relevant for component pads, and sets the transmission line characteristics for these pads. Pads can be designated as a Load, Source or Terminator. The Source and Terminator settings are used when a net requires one of the Daisy chain routing topologies. Click the field to change the electrical type from the drop-down list.
Pin/Pkg Length - the Pin Package Length is automatically included in the Signal Length calculations that are displayed in the PCB panel. Set the PCB panel to Nets mode to examine (or edit) the value of the Pin/Pkg Length for the pins in the chosen net.
Jumper ID - set this to a non-zero value (range of 1-1000) to indicate that this pad is part of a jumper component footprint. Jumper components can be used on a single-sided PCB when there will be a wire link that physically connects the pads together rather than using tracks to create the connection. The Jumper ID value tells the software which pads to treat as 'connected'. A jumper connection can only be created between the pads within the same component footprint; they must have the same Jumper ID value and must also be assigned the same net. The component must also have its Type set to Jumper. When these conditions are met, a jumper connection is shown as a curved connection line in the PCB Editor.
Locked - enable to protect the pad from being edited graphically. Lock a pad whose position or size is critical. If you try to edit a primitive that is locked, you will be informed that the primitive is locked and asked if you wish to proceed with the action. If this option is unchecked, the primitive can be freely edited without confirmation. Note that the Locked checkbox has no effect on a pad that belongs to a component. If the component is not locked, the pads will move when the component is moved. In this situation, lock the component to prevent accidental movement.
### Testpoint Settings
Use this region to define this pad as a testpoint for **Fabrication** and/or **Assembly** testpoint file generation. A testpoint is a location where a test probe can make contact with the PCB to check for correct function of the board. Any pad or via can be nominated as a testpoint by enabling the required Testpoint Type and Layer checkbox(es). When this is done, the pad or via is automatically locked, and if the pad belongs to a component, the component is also locked. The pad/via/component can be temporarily unlocked if it needs to be moved. Note that disabling the testpoint settings does not automatically unlock the pad/via/component, this must be done manually.
Top - enable this option for this pad to be defined as a top layer testpoint.
Bottom - enable this option for this pad to be defined as a bottom layer testpoint.
### Size and Shape
The copper area (land area) of the pad is defined by the X and Y size and the Shape setting.
Simple - a simple pad is one whose size and shape is identical on all layers.
Top-Middle-Bottom - a Top-Middle-Bottom layered pad supports defining different X and Y sizes and shape for the top layer, for all mid signal layers, and for the Bottom layer, separately.
 
 
X
-
S
i
z
e
 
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
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
d
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
r
o
m
 
1
 
t
o
 
1
0
0
0
0
m
i
l
.
 
T
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
i
n
d
e
p
e
n
d
e
n
t
l
y
 
t
o
 
d
e
f
i
n
e
 
a
s
y
m
m
e
t
r
i
c
 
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
 
 
Y
-
S
i
z
e
 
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
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
d
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
r
o
m
 
1
 
t
o
 
1
0
0
0
0
m
i
l
.
 
T
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
c
a
n
 
b
e
 
s
e
t
 
i
n
d
e
p
e
n
d
e
n
t
l
y
 
t
o
 
d
e
f
i
n
e
 
a
s
y
m
m
e
t
r
i
c
 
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
 
 
S
h
a
p
e
 
-
 
t
h
e
 
b
a
s
i
c
 
p
a
d
 
s
h
a
p
e
.
 
B
a
s
i
c
 
p
a
d
 
s
h
a
p
e
s
 
i
n
c
l
u
d
e
 
R
o
u
n
d
 
,
 
R
e
c
t
a
n
g
u
l
a
r
 
,
 
O
c
t
a
g
o
n
a
l
 
,
 
o
r
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
 
.
 
T
h
e
 
b
a
s
i
c
 
s
h
a
p
e
 
c
a
n
 
b
e
 
m
a
n
i
p
u
l
a
t
e
d
 
b
y
 
c
h
a
n
g
i
n
g
 
t
h
e
 
X
 
a
n
d
 
Y
 
s
i
z
e
 
s
e
t
t
i
n
g
s
 
t
o
 
p
r
o
d
u
c
e
 
a
n
 
a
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
 
p
a
d
 
s
h
a
p
e
.
 
 
C
o
r
n
e
r
 
R
a
d
i
u
s
 
-
 
t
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
 
w
h
e
n
 
t
h
e
 
S
h
a
p
e
 
i
s
 
s
e
t
 
t
o
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
 
.
 
T
h
e
 
v
a
l
u
e
 
i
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
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
s
i
d
e
 
o
f
 
t
h
e
 
p
a
d
,
 
t
h
e
r
e
f
o
r
e
,
 
a
 
v
a
l
u
e
 
o
f
 
0
%
 
c
o
r
r
e
s
p
o
n
d
s
 
t
o
 
a
 
r
e
c
t
a
n
g
u
l
a
r
 
p
a
d
 
a
n
d
 
1
0
0
%
 
t
o
 
a
 
c
i
r
c
u
l
a
r
 
p
a
d
.
 
 
O
f
f
s
e
t
 
F
r
o
m
 
H
o
l
e
 
C
e
n
t
e
r
 
(
X
/
Y
)
 
-
 
e
n
t
e
r
 
a
 
v
a
l
u
e
 
t
o
 
o
f
f
s
e
t
 
t
h
e
 
p
a
d
 
l
a
n
d
 
a
r
e
a
 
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
e
r
 
o
f
 
t
h
e
 
p
a
d
 
h
o
l
e
 
b
y
 
t
h
i
s
 
a
m
o
u
n
t
.
Full Stack - different hole sizes and diameters can be edited at each layer (including all signal layers and planes).
 
 
*
*
E
d
i
t
 
F
u
l
l
 
P
a
d
 
L
a
y
e
r
 
D
e
f
i
n
i
t
i
o
n
s
*
*
 
-
 
c
l
i
c
k
 
t
o
 
o
p
e
n
 
t
h
e
 
*
P
a
d
 
L
a
y
e
r
 
E
d
i
t
o
r
*
 
d
i
a
l
o
g
 
t
h
a
t
 
p
r
o
v
i
d
e
s
 
c
o
n
t
r
o
l
s
 
r
e
l
a
t
e
d
 
t
o
 
p
a
d
/
v
i
a
 
s
e
t
t
i
n
g
s
 
f
o
r
 
e
a
c
h
 
l
a
y
e
r
,
 
i
n
c
l
u
d
i
n
g
 
p
a
d
 
s
h
a
p
e
,
 
s
i
z
e
,
 
a
n
d
 
X
/
Y
 
l
o
c
a
t
i
o
n
.
 
*
*
F
u
l
l
 
S
t
a
c
k
*
*
 
m
u
s
t
 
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
 
t
o
 
a
c
c
e
s
s
 
t
h
i
s
 
b
u
t
t
o
n
.
 
[
!
[
T
h
e
 
P
a
d
 
L
a
y
e
r
 
E
d
i
t
o
r
 
d
i
a
l
o
g
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
4
5
0
0
/
P
a
d
_
L
a
y
e
r
_
E
d
i
t
o
r
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
V
0
N
U
r
z
3
f
2
s
n
e
P
Y
J
6
Q
j
_
u
E
y
n
w
_
z
e
p
D
d
5
v
)
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
4
5
0
0
/
P
a
d
_
L
a
y
e
r
_
E
d
i
t
o
r
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
V
0
N
U
r
z
3
f
2
s
n
e
P
Y
J
6
Q
j
_
u
E
y
n
w
_
z
e
p
D
d
5
v
)

T
h
e
 
*
P
a
d
 
L
a
y
e
r
 
E
d
i
t
o
r
*
 
d
i
a
l
o
g
 
*
*
O
p
t
i
o
n
s
 
a
n
d
 
C
o
n
t
r
o
l
s
 
o
f
 
t
h
e
 
P
a
d
 
L
a
y
e
r
 
E
d
i
t
o
r
 
D
i
a
l
o
g
*
*
 
 
 
 
M
a
i
n
 
G
r
i
d
 
-
 
A
 
p
a
d
 
s
t
a
c
k
 
i
s
 
a
 
c
o
l
l
e
c
t
i
o
n
 
o
f
 
p
a
d
 
i
n
f
o
r
m
a
t
i
o
n
 
a
b
o
u
t
 
t
h
e
 
p
a
d
 
s
h
a
p
e
 
a
n
d
 
s
i
z
e
 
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
 
a
 
l
a
y
e
r
 
o
f
 
t
h
i
s
 
s
t
a
c
k
.
 
C
l
i
c
k
 
o
n
 
o
n
e
 
o
f
 
t
h
e
 
a
t
t
r
i
b
u
t
e
s
 
o
n
 
t
h
i
s
 
g
r
i
d
 
t
o
 
e
d
i
t
 
t
h
e
 
v
a
l
u
e
s
 
f
o
r
 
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
a
y
e
r
 
o
f
 
t
h
e
 
s
t
a
c
k
.
 
T
h
e
 
l
a
y
e
r
s
 
o
f
 
a
 
p
a
d
 
s
t
a
c
k
 
a
r
e
 
d
e
r
i
v
e
d
 
f
r
o
m
 
t
h
e
 
L
a
y
e
r
 
S
t
a
c
k
 
M
a
n
a
g
e
r
 
(
 
D
e
s
i
g
n
 
»
 
L
a
y
e
r
 
S
t
a
c
k
 
M
a
n
a
g
e
r
 
)
.
 
 
 
 
A
t
t
r
i
b
u
t
e
s
 
o
n
 
L
a
y
e
r
 
 
 
 
 
 
S
h
a
p
e
 
-
 
c
h
o
o
s
e
 
a
 
p
a
d
 
s
h
a
p
e
 
f
r
o
m
 
d
r
o
p
-
d
o
w
n
 
l
i
s
t
:
 
R
o
u
n
d
 
,
 
R
e
c
t
a
n
g
u
l
a
r
 
,
 
O
c
t
a
g
o
n
a
l
 
,
 
o
r
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
 
.
 
 
 
 
 
 
X
 
S
i
z
e
 
-
 
c
l
i
c
k
 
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
 
X
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
d
.
 
 
 
 
 
 
Y
 
S
i
z
e
 
-
 
c
l
i
c
k
 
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
 
Y
 
s
i
z
e
 
o
f
 
t
h
e
 
p
a
d
.
 
 
 
 
 
 
C
o
r
n
e
r
 
R
a
d
i
u
s
 
(
%
)
 
-
 
c
l
i
c
k
 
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
 
c
o
r
n
e
r
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
p
a
d
;
 
t
h
i
s
 
f
i
e
l
d
 
i
s
 
e
d
i
t
a
b
l
e
 
o
n
l
y
 
f
o
r
 
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
 
.
 
 
 
 
L
a
y
e
r
 
S
t
a
c
k
 
R
e
f
e
r
e
n
c
e
 
 
 
 
 
 
N
a
m
e
 
-
 
t
h
e
 
l
a
y
e
r
 
r
e
f
e
r
e
n
c
e
d
 
b
y
 
t
h
e
 
p
a
d
 
l
a
y
e
r
.
 
 
 
 
 
 
I
n
d
e
x
 
-
 
t
h
e
 
r
e
l
a
t
i
v
e
 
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
 
l
a
y
e
r
.
 
 
 
 
A
b
s
o
l
u
t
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
 
-
 
n
a
m
e
 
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
,
 
w
h
i
c
h
 
i
s
 
d
e
f
i
n
e
d
 
b
y
 
d
e
f
a
u
l
t
.
 
 
 
 
 
 
I
n
d
e
x
 
-
 
a
b
s
o
l
u
t
e
 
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
 
p
a
d
 
a
m
o
n
g
 
a
l
l
 
l
a
y
e
r
s
 
(
i
n
c
l
u
d
i
n
g
 
h
i
d
d
e
n
 
l
a
y
e
r
s
)
.
 
 
 
 
O
n
l
y
 
s
h
o
w
 
l
a
y
e
r
s
 
i
n
 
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
 
-
 
e
n
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
t
o
 
d
i
s
p
l
a
y
 
o
n
l
y
 
t
h
e
 
l
a
y
e
r
s
 
(
d
e
r
i
v
e
d
 
f
r
o
m
 
t
h
e
 
L
a
y
e
r
 
S
t
a
c
k
 
M
a
n
a
g
e
r
 
)
 
i
n
 
t
h
e
 
L
a
y
e
r
 
S
t
a
c
k
.
 
C
h
e
c
k
 
t
h
e
 
L
a
y
e
r
 
S
t
a
c
k
 
M
a
n
a
g
e
r
 
(
 
D
e
s
i
g
n
 
»
 
L
a
y
e
r
 
S
t
a
c
k
 
M
a
n
a
g
e
r
 
)
 
t
o
 
s
e
e
 
w
h
i
c
h
 
l
a
y
e
r
s
 
a
r
e
 
u
s
e
d
.
 
I
f
 
t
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
 
d
i
s
a
b
l
e
d
,
 
a
l
l
 
t
h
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
 
P
C
B
 
l
a
y
e
r
s
 
a
r
e
 
d
i
s
p
l
a
y
e
d
.
### Paste Mask Expansion
An opening in the paste mask is automatically created by the software that is the same shape as the pad. This opening can be larger (a positive expansion value) or smaller (a negative expansion value) than the pad itself as defined by this setting. Typically, paste mask openings are smaller than the pad, but there are exceptions to this.
Expansion value from rules - when this option is enabled, the paste mask expansion for this pad is defined by the applicable Paste Mask Expansion design rule.
Specify expansion value - Enable this option to override the rule and specify the paste mask expansion value for this pad.
### Solder Mask Expansions
An opening in the solder mask is automatically created by the software that is the same shape as the pad. This opening can be larger (a positive expansion value) or smaller (a negative expansion value) than the pad itself as defined by this setting. Typically, solder mask openings are larger than the pad, but there are exceptions to this.
Expansion value from rules - when this option is enabled, the solder mask expansion for this pad is defined by the applicable Solder Mask Expansion design rule.
Specify expansion value - enable this option to override the rule and specify the solder mask expansion values for this pad.
Solder Mask From The Hole Edge - if the expansion value is being specified in this dialog, you also can enable this option to define the solder mask expansion from the edge of the hole instead of the edge of the pad.
Force complete tenting on top - the term tenting means to close off . If this option is enabled, the settings in the applicable solder mask expansion design rule will be overridden, resulting in no opening in the solder mask on the top solder mask layer for this pad. When this option is enabled, the Expansion value from rules and the Specify expansion value options are ignored.
Force complete tenting on bottom - the term tenting means to close off . If this option is enabled, the settings in the applicable solder mask expansion design rule will be overridden, resulting in no opening in the solder mask on the bottom solder mask layer for this pad. When this option is enabled, the Expansion value from rules and the Specify expansion value options are ignored.
Paste and Solder masks are shown in the negative, i.e., when you see an object on one of those layers, it is actually a hole or opening in that layer.
## Reporting on Nets
To generate a Netlist Status report from the active PCB document, choose the **Reports » Netlist Status** command from the main menus. This report provides detailed information regarding the netlist for the routed board. It lists all nets and for each net, indicates the layers used for routing and the total physical routed track length. After launching the command, a report - `Net Status - <PCBDocumentName>.html` - is generated and opened as the active document. Each net is listed; click a net name to highlight that net on the PCB document. The physically-routed track length data is initially displayed in the measurement units specified for the board design itself. Use the **Units** field in the report to quickly change between imperial and metric units as required.
The report is also generated in .txt format. Both report formats are stored in the folder specified by the Output Path entry on the Options tab of the Options for Project dialog. Only the HTML-formatted report is added to the parent project in the Projects panel and can be found in the Generated\Documents sub-folder.
The report includes the Routed Length, which includes the vertical distance traversed through the vias in that net. Note that the Routed Length calculator does not attempt to resolve overlapping track segments or routing wiggles inside pads, so may not be accurate. For a more accurate length use the Signal Length , which can be displayed in the Nets mode of the PCB panel. The PCB panel also supports creating a report, right-click in the list of nets in the panel to configure the required columns, then right-click and select Reports to open the Report Preview dialog, where you can export the report in a variety of formats.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.