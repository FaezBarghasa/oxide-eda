# High Speed Design

_Source: https://www.altium.com/documentation/altium-designer/pcb/high-speed-design_

## High-Speed Design in Altium Designer
High-speed printed circuit board design is a process of balancing the circuit design requirements, device technologies, and fabrication materials and methodologies, to deliver a PCB that can transfer signals between the components, with integrity.
This page describes the various options and settings that you configure in Altium Designer to successfully design your high-speed board. If you're interested in learning more about high-speed design, why not check out the [Key Elements of High-Speed PCB Design](https://resources.altium.com/p/key-elements-high-speed-pcb-design) .
### Elements to Consider
The process of routing a board with high-speed signals requires you to manage:
Termination components that may be required
The definition of the signals that need high-speed design rules applied to them
The mechanical dimensions of the routes - for controlled impedance routing
The properties and dimensions of the board materials
The quantity and arrangement of the layers in the layer stack
The return path of each high-speed signal
The impact and configuration of vias
The configuration and routing of differential pairs
Configuring and controlling the route lengths
### Pre- and Post-layout Signal Integrity Analysis
Early in the design process, it is important to identify signals that might require impedance matching so that additional termination components can be included before the component placement process is complete. Since output pins are typically low impedance and input pins are typically high impedance, termination components may need to be added to the design to achieve impedance matching.
Altium Designer includes a signal integrity simulator that can be accessed during both the design capture and board layout phases of the design process, allowing both pre- and post-layout signal integrity analysis to be performed ( **Tools » Signal Integrity** ). The signal integrity simulator models the behavior of the routed board by using the calculated characteristic impedance of the traces combined with I/O buffer macro-model information as input for the simulations. The simulator is based on a Fast Reflection and Crosstalk Simulator, which produces very accurate simulations using industry-proven algorithms.
Because both design capture and board design use an integrated component system that links schematic symbols to relevant PCB footprints, SPICE simulation models and signal integrity macro-models, signal integrity analysis can be run at the schematic capture stage prior to the creation of the board design. When no board design is present, the tool allows you to set up the physical characteristics of the design, such as the desired characteristic trace impedance, from within the signal integrity simulator. At this pre-layout stage of the design process, the signal integrity simulator cannot determine the actual length of particular connections so it uses a user-definable average connection length to make its transmission line calculations. By carefully choosing this default length to reflect the dimensions of the intended board, you can gain a fairly accurate picture of the likely signal integrity performance of the design.
Nets with potential reflection problems can be identified and any additional termination components can be added to the schematic before proceeding to board layout. The values of these components can then be further tuned once the post-layout signal integrity analysis has been performed.
![The Signal Integrity analysis engine helps identify nets with potential reflection issues. Note that measurements can be taken directly from the waveforms.](../../../reference-pics/SI_WaveformMeasurements_AD18_0.webp)
The Signal Integrity analysis engine helps identify nets with potential reflection issues. Note that measurements can be taken directly from the waveforms.
► Learn more about [Impedance Matching the Components](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance#impedance-matching-the-components)
To access the Signal Integrity analysis engine in Altium Designer, the **Signal Integrity Analysis** system extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
### Defining the High-Speed Signals
*Main page:* [Defining High-Speed Signal Paths with xSignals](/documentation/altium-designer/pcb/high-speed-design/xsignals)
High-speed design is the art of managing the flow of energy from one point on a circuit board to another point. As the designer, you need to be able to focus your attention and apply the design constraints onto a signal that travels from this point on the board to that point on the board. This signal you are focusing on is not necessarily a single PCB net though. The signal might be one branch of A0 in a design that you intend to route in a T-branch topology, with the other branch of A0 being another signal you need to focus your attention on as well, and be able to compare the route lengths of these two signals. Or the signal might include a series termination component in its path (which the PCB editor sees as one component and two PCB nets), and if that signal is in a differential pair, its length needs to be compared to the length of the other signal in that pair.
You can manage these requirements using a feature known as [xSignals](/documentation/altium-designer/pcb/high-speed-design/xsignals) , where an xSignal is essentially a user-defined signal path. You select the source pad and the target pad (in the workspace or in the *PCB* panel) then right-click on either to define that signal path as an xSignal. As well as interactively defining an xSignal by its start and end pads, you also can run the intelligent [xSignals Wizard](/documentation/altium-designer/pcb/high-speed-design/xsignals/creating#xsignals_multi_chip_wizard) , whose heuristics will help you to quickly set up a large number of xSignals between the chosen components. These xSignals can then be used to target design rules to your high-speed signals. The software understands the structure of these xSignals; for example, calculating the overall length of multiple nets connected through a termination component, as well as the distance through that termination component.
The *PCB* panel includes an [xSignal mode](/documentation/altium-designer/pcb/high-speed-design/xsignals/managing) that is used to examine and manage the xSignals. The panel also provides feedback on the signal length, highlighting xSignals that are close to meeting (yellow) or failing to meet (red) the applicable design constraints. In the image below the xSignal lengths of the CLK1 differential pair are different in length by more than allowed by the applicable Matched Length design rule. The panel includes the **Signal Length** , which is an accurate point-to-point length. Traditional length inconsistencies, such as tracks within pads and stacked track segments, are resolved, and accurate via span distances are used to calculate the Signal Length.
![Use the xSignals mode of the PCB panel to manage and investigate your xSignals. Note the thin line; this indicates the signal path through a series component. (Image courtesy FEDEVEL Open Source, www.fedevel.com)](../../../reference-pics/xSignal_DiffPairs_AD20_0.webp)
Use the xSignals mode of the *PCB* panel to manage and investigate your xSignals. Note the thin line; this indicates the signal path through a series component. (Image courtesy FEDEVEL Open Source, [www.fedevel.com](https://www.fedevel.com) )
The delay caused by the length of the pin within the device package is also supported, by defining the [Pin Package Delay](/documentation/altium-designer/pcb/high-speed-design/xsignals/pin-package-delay) .
► Learn more about [xSignals](/documentation/altium-designer/pcb/high-speed-design/xsignals) .
### Defining the Properties of the Routing
*Main page:* [Controlled Impedance Routing](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance)
Traditionally, board designers would define the widths and thickness of the routing by entering a dimension for the width and selecting a thickness of copper for that layer. This was generally sufficient since you only needed to ensure that the current could be carried and the required voltage clearances were maintained. This approach is not sufficient for the high-speed signals in your design, for these you need to control the impedance of their routes.
Controlled Impedance routing is all about configuring the dimensions of the routes and the properties of the board materials to deliver a specific impedance. This is done by defining a suitable impedance profile, and then assigning that profile to the critical high-speed nets in the routing design rules.
#### Defining the Impedance Profile
*Main page:* [Configuring the Layer Stack for Controlled Impedance Routing](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance)
Impedance profiles are defined in the PCB editor's *Layer Stack Manager* ( **Design » Layer Stack Manager** ). The *Layer Stack Manager* opens in a document editor, in the same way as a schematic sheet, the PCB, and other document types do.
Once the layer properties have been configured, switch to the *Layer Stack Manager's* **Impedance** tab to add or edit single or differential impedance profiles.
[![A 50Ω impedance profile defined for individual nets routed on the top layer, hover the cursor over the image to display the settings for the same profile for layer L3.](../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp)](../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp) A 50Ω impedance profile defined for individual nets routed on the top layer, hover the cursor over the image to display the settings for the same profile for layer L3.
Impedance calculations are performed by the Simbeor® SFS electromagnetic Signal Integrity engine from [Simberian](https://www.simberian.com/) . Simbeor SFS is an advanced quasi-static 2D field solver based on Method of Moments, which has been validated by convergence, comparisons, and measurements. The Simbeor SFS engine supports all modern board structures and materials, including the use of polygons on signal layers as reference layers.
► Learn more about [Configuring the Layer Stack for Controlled Impedance Routing](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance)
#### Configuring the Design Rules
The routing impedance is determined by the width and height of the route, and the properties of the surrounding dielectric materials. Based on the material properties defined in the *Layer Stack Manager* , the required routing widths are calculated when each impedance profile is created. Depending on the material properties, the width may change as the routing layer is changed. This requirement to changes widths as you change routing layers is automatically managed by the applicable routing design rule configured in the [PCB Rules and Constraints Editor](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) ( **Design » Rules** ).
For most board designs, there will be a specific set of nets to be routed with a controlled impedance. A common approach is to create a net class or differential pair class that includes these nets, then create a routing rule that targets this class, as shown in the images below.
Normally you manually define the Min, Max and Preferred Widths, either in the upper constraint settings to apply them to all layers; or individually for each layer in the layer grid. For controlled impedance routing you enable the **Use Impedance Profile** option instead, then select the required Impedance Profile from the dropdown. When this is done, the **Constraints** region of the rule will change. The first thing you will notice is that the available layers region of the design rule will no longer show all signal layers in the board, it will now only show the layers enabled in the selected Impedance Profile. The Preferred Width values (and diff pair gap) will update to reflect the widths (and gaps) calculated for each layer. These Preferred values cannot be edited but the Min and Max values can, set these to suitable smaller/larger values.
##### Routing Width Design Rule
For single-sided nets, the routing width is defined by the [Routing Width](/documentation/altium-designer/pcb/design-rule-types/routing#width) design rule.
![When you choose to Use an Impedance Profile, the available layers and Preferred Widths are controlled by the selected profile.](../../../reference-pics/Rule_RoutingWidthImpProfile_AD20_0.webp) When you choose to Use an Impedance Profile, the available layers and Preferred Widths are controlled by the selected profile.
##### Differential Pairs Routing Design Rule
The routing of differential pairs is controlled by the [Differential Pair Routing](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing) design rule.
![For a differential pair, the available layers, the Preferred Width and the Preferred Gap are controlled by the selected profile.](../../../reference-pics/Rule_DifferentialPairRouting_ImpProfile_AD20_0.webp) For a differential pair, the available layers, the Preferred Width and the Preferred Gap are controlled by the selected profile.
► Learn more about [Differential Pair Routing](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing)
There is a great deal of debate about corners in high-speed signal routes. While it is agreed that the electrons will not fly off when they hit a 90-degree corner, a traditional 90-degree corner is wider across the corner diagonal, which does change the impedance of the route. Rounded or 45-degree corners are preferred - both are standard features of the PCB editor's [interactive router](/documentation/altium-designer/pcb/routing/interactive) - and if needed 90-degree corners can be mitered using the **Convert Selected Tracks to Chamfered Path** command. Note that this command converts the selected track segments into a single region object.
#### Choosing the Impedance
So how do you know what target impedance to select? This is normally driven by the characteristic source impedance of the logic family or technology being used. For example, ECL logic has a 50 Ω characteristic impedance, and TTL has a source impedance range of 70 Ω to 100 Ω . 50 Ω to 60 Ω is a common target impedance used in many designs, and for differential pairs, 90 Ω or 100 Ω differential impedance is common. Remember, the lower the impedance the greater the current drain, the higher the impedance the more chance there will be EMI emitted, and the more susceptible that signal will be to crosstalk.
A 100 Ω differential pair can also be viewed as two, 50 Ω single-ended routes that have the same length. This is not exactly correct due to the coupling that occurs between the pair, which becomes stronger as they become closer, reducing the differential impedance of the pair. To maintain 100 Ω differential impedance the width of each route can be reduced, which slightly increases the characteristic impedance of each route in the pair by a few ohms .
### Defining the Properties of the Board
*Main page:* [Layer Stack Management](/documentation/altium-designer/pcb/defining-layer-stack)
The materials used for the layers in your board, their dimensions, and the number of and order that the layers are arranged, are all defined in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . Here you configure the various layers that are needed to fabricate the final board including the copper signal and plane layers, the dielectric layers that separate the copper, the cover layers, and the component overlay.
[![All fabricated layers are defined in the Layer Stack Manager Stackup tab.](../../../reference-pics/LayerStackManager_View_AD20_1.webp)](../../../reference-pics/LayerStackManager_View_AD20_1.webp)
All fabricated layers are defined in the Layer Stack Manager Stackup tab.
Detailed information about the material properties that are entered in the *Layer Stack Manager* are included in the [Layer Stack Table](/documentation/altium-designer/pcb-dlg-layerstacktablepropertydialoglayer-stack-table-ad) and also in the [Layer Stack Legend](/documentation/altium-designer/draftsman#layer-stack-legend) placed in a [Draftsman](/documentation/altium-designer/draftsman) document.
You can also **Save** a layer stackup as a template in the *Layer Stack Manager* ( **File** menu), and **Load** that template into future designs.
### Configuring the Vias
*Main page:* [Defining the Via Types](/documentation/altium-designer/pcb/blind-buried-micro-vias)
As mentioned in the overview section of this page, vias affect the impedance of the signal routing and are a key consideration in high-speed design. As well as the length, hole diameter, and via land area affecting the impedance that the signal sees, any unused portion of a via barrel can act as a stub, contributing to signal reflections. To manage this, various layer-to-layer via styles can be fabricated, including Blind, Buried, µVia, and Skip Vias. These via types are all supported in Altium Designer.
Vias are defined as part of the layer stack, in the *Layer Stack Manager's* **Via Types** tab. Back drilling of unused via barrels is also supported, these are defined in the *Layer Stack Manager's* **Back Drills** tab (Learn more about [configuring the board for back drilling](/documentation/altium-designer/pcb/high-speed-design/configuring-stackup-controlled-depth-drilling-back-drilling) ).
[![All of the various types of vias that can be fabricated can be defined in the Via Types tab of the Layer Stack Manager.](../../../reference-pics/LSM_ViaTypes_AD20_1.webp)](../../../reference-pics/LSM_ViaTypes_AD20_1.webp) All of the various types of vias that can be fabricated can be defined in the Via Types tab of the Layer Stack Manager.
Quantitative studies have been performed to understand the impact of vias, such as the Altera Application Note AN529 [Via Optimization Techniques for High-Speed Channel Designs](https://www.altera.com/literature/an/an529.pdf) .
Summarizing this study and other references, the following guidelines are given to help minimize the impact of vias:
Reduce the size of the via annular ring where the signal route connects to the via, the App Note suggests a via diameter/hole size of 20/10 mil (0.5/0.25 mm) for mechanically drilled vias.
Remove unused annular rings (also known as NFPs, or Non-Functioning Pads) on layers that the via is not connected to. Use the Tools » Remove Unused Pad Shapes command to do this.
Increase the clearance from the via barrel to adjacent plane layers. This is controlled by the Power Plane Clearance design rule , the App Note suggests 40 to 50 mil (1.0 to 1.25 mm). Note that this increases the size of blowouts in those plane layers.
Place stitching vias adjacent to signal vias whenever the signal route has a layer change that results in the return path switching to another layer. If the new reference plane layer is the same voltage as the original reference plane then those planes should be tied together with a via, within 35 mil (0.9 mm) of the signal via (center to center).
When the signal route has a layer change and the new reference plane layer is a different voltage, place decoupling capacitors adjacent to the signal via. This capacitor decouples directly between the 2 planes, regardless of the voltages they carry. Note that this solution can result in noise being coupled from one plane to the other, so this should only be done as a last resort to reduce the return path loop area.
Remove via stubs (extra via length beyond the layer that the signal route accesses the via). This is done by using suitable blind and buried vias, or by via back drilling during fabrication.
The design of the vias is a key ingredient in the high-speed board design process. The possible layer-to-layer via connection options are dictated by the fabrication process chosen to achieve the layer stackup, which means you must choose the fabrication and drilling process as the via style and the layer stackup is being defined.
The PCB editor supports back drilling (also referred to as Controlled Depth Drilling). The feature supports back drilling from both sides of the board, and back drilled sites can be easily examined in the PCB panel, with the board displayed in 3D mode.
Read more about [Controlled Depth Drilling](/documentation/altium-designer/pcb/high-speed-design/configuring-stackup-controlled-depth-drilling-back-drilling) .
### Managing the Return Path for High-Speed Signals
A good quality return path is essential for each high-speed signal in the design. Whenever the return path deviates and does not flow under the signal route, a loop is created and this loop results in EMI being generated, with the amount being directly related to the area of the loop.
#### Creating Power Planes
A power plane can be created from either a plane layer, or a signal layer covered by a polygon(s).
Creating a power plane with a plane layer:
 
 
P
l
a
n
e
 
l
a
y
e
r
s
 
a
r
e
 
a
d
d
e
d
 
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
 
M
a
n
a
g
e
r
 
,
 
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
 
o
n
 
a
n
 
e
x
i
s
t
i
n
g
 
l
a
y
e
r
 
t
o
 
I
n
s
e
r
t
 
l
a
y
e
r
 
a
b
o
v
e
 
o
r
 
I
n
s
e
r
t
 
l
a
y
e
r
 
b
e
l
o
w
 
t
o
 
a
d
d
 
a
 
n
e
w
 
p
l
a
n
e
 
l
a
y
e
r
.
 
 
W
i
t
h
 
t
h
e
 
p
l
a
n
e
 
l
a
y
e
r
 
s
e
l
e
c
t
e
d
 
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
 
l
a
y
e
r
,
 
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
 
a
n
y
w
h
e
r
e
 
w
i
t
h
i
n
 
t
h
e
 
p
l
a
n
e
 
t
o
 
o
p
e
n
 
t
h
e
 
S
p
l
i
t
 
P
l
a
n
e
 
d
i
a
l
o
g
 
,
 
w
h
e
r
e
 
t
h
e
 
n
e
t
 
c
a
n
 
b
e
 
a
s
s
i
g
n
e
d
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
 
p
u
l
l
s
 
t
h
e
 
p
l
a
n
e
 
e
d
g
e
 
b
a
c
k
 
f
r
o
m
 
t
h
e
 
e
d
g
e
 
o
f
 
t
h
e
 
b
o
a
r
d
 
b
y
 
t
h
e
 
a
m
o
u
n
t
 
s
p
e
c
i
f
i
e
d
 
i
n
 
t
h
e
 
P
u
l
l
b
a
c
k
 
D
i
s
t
a
n
c
e
 
c
o
l
u
m
n
 
f
o
r
 
t
h
a
t
 
l
a
y
e
r
 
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
 
M
a
n
a
g
e
r
 
.
 
I
f
 
t
h
a
t
 
c
o
l
u
m
n
 
i
s
 
n
o
t
 
v
i
s
i
b
l
e
,
 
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
 
o
n
 
a
n
 
e
x
i
s
t
i
n
g
 
c
o
l
u
m
n
 
h
e
a
d
i
n
g
 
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
e
 
S
e
l
e
c
t
 
C
o
l
u
m
n
s
 
c
o
m
m
a
n
d
.
 
 
A
 
p
l
a
n
e
 
l
a
y
e
r
 
c
a
n
 
b
e
 
s
p
l
i
t
 
i
n
t
o
 
s
e
p
a
r
a
t
e
 
r
e
g
i
o
n
s
 
b
y
 
p
l
a
c
i
n
g
 
l
i
n
e
s
 
(
 
P
l
a
c
e
 
»
 
L
i
n
e
 
)
.
 
P
r
e
s
s
 
T
a
b
 
a
f
t
e
r
 
s
t
a
r
t
i
n
g
 
t
o
 
p
l
a
c
e
 
t
h
e
 
f
i
r
s
t
 
l
i
n
e
 
s
e
g
m
e
n
t
 
t
o
 
s
e
t
 
t
h
e
 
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
 
s
p
l
i
t
 
l
i
n
e
.
 
P
l
a
c
e
 
t
h
e
 
l
i
n
e
 
s
e
g
m
e
n
t
s
 
f
r
o
m
 
b
o
a
r
d
 
e
d
g
e
 
t
o
 
b
o
a
r
d
 
e
d
g
e
,
 
o
r
 
c
r
e
a
t
e
 
a
 
c
l
o
s
e
d
 
s
h
a
p
e
 
f
o
r
 
a
n
 
i
s
l
a
n
d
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
 
w
i
l
l
 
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
 
t
h
e
 
s
e
p
a
r
a
t
e
 
s
h
a
p
e
s
 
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
 
s
p
l
i
t
 
l
i
n
e
s
,
 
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
 
o
n
 
e
a
c
h
 
s
h
a
p
e
 
t
o
 
a
s
s
i
g
n
 
i
t
 
t
o
 
a
 
n
e
t
.
Creating a power plane with polygons on a signal layer:
 
 
S
i
g
n
a
l
 
l
a
y
e
r
s
 
a
r
e
 
a
d
d
e
d
 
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
 
M
a
n
a
g
e
r
 
,
 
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
 
o
n
 
a
n
 
e
x
i
s
t
i
n
g
 
l
a
y
e
r
 
t
o
 
I
n
s
e
r
t
 
l
a
y
e
r
 
a
b
o
v
e
 
o
r
 
I
n
s
e
r
t
 
l
a
y
e
r
 
b
e
l
o
w
 
t
o
 
a
d
d
 
a
 
n
e
w
 
s
i
g
n
a
l
 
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
p
a
r
a
t
e
 
p
o
w
e
r
 
z
o
n
e
s
 
a
r
e
 
r
e
q
u
i
r
e
d
 
i
t
 
c
a
n
 
b
e
 
e
a
s
i
e
r
 
t
o
 
c
o
v
e
r
 
t
h
e
 
e
n
t
i
r
e
 
l
a
y
e
r
 
w
i
t
h
 
a
 
p
o
l
y
g
o
n
 
a
n
d
 
t
h
e
n
 
s
l
i
c
e
 
i
t
 
(
 
P
l
a
c
e
 
»
 
S
l
i
c
e
 
P
o
l
y
g
o
n
 
P
o
u
r
 
)
.
 
P
r
e
s
s
 
T
a
b
 
a
f
t
e
r
 
s
t
a
r
t
i
n
g
 
t
o
 
p
l
a
c
e
 
t
h
e
 
s
l
i
c
e
 
l
i
n
e
 
t
o
 
o
p
e
n
 
t
h
e
 
L
i
n
e
 
C
o
n
s
t
r
a
i
n
t
s
 
d
i
a
l
o
g
 
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
s
e
t
 
t
h
e
 
s
l
i
c
e
 
w
i
d
t
h
 
-
 
t
h
i
s
 
w
i
d
t
h
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
d
i
s
t
a
n
c
e
 
b
e
t
w
e
e
n
 
t
h
e
 
t
w
o
 
p
o
l
y
g
o
n
s
 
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
 
s
l
i
c
i
n
g
 
a
c
t
i
o
n
.
 
T
h
e
 
s
l
i
c
e
 
l
i
n
e
 
m
u
s
t
 
s
t
a
r
t
 
o
u
t
s
i
d
e
 
t
h
e
 
p
o
l
y
g
o
n
 
a
n
d
 
f
i
n
i
s
h
 
o
u
t
s
i
d
e
 
t
h
e
 
p
o
l
y
g
o
n
.
 
 
T
o
 
r
e
p
o
u
r
 
a
 
p
o
l
y
g
o
n
,
 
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
 
a
n
d
 
s
e
l
e
c
t
 
P
o
l
y
g
o
n
 
A
c
t
i
o
n
s
 
»
 
R
e
p
o
u
r
 
S
e
l
e
c
t
e
d
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
 
 
P
o
l
y
g
o
n
s
 
c
a
n
 
a
l
s
o
 
b
e
 
s
h
e
l
v
e
d
 
(
t
e
m
p
o
r
a
r
i
l
y
 
h
i
d
d
e
n
)
,
 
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
 
a
n
d
 
s
e
l
e
c
t
 
t
h
e
 
r
e
l
e
v
a
n
t
 
c
o
m
m
a
n
d
 
f
r
o
m
 
t
h
e
 
P
o
l
y
g
o
n
 
A
c
t
i
o
n
s
 
s
u
b
-
m
e
n
u
.
 
U
s
e
 
t
h
i
s
 
f
e
a
t
u
r
e
 
w
h
e
n
 
y
o
u
 
n
e
e
d
 
t
o
 
m
o
v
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
s
 
a
n
d
 
r
o
u
t
i
n
g
.
It can help to display the different nets in a different color, as shown in the images below. This can be done in the schematic or the PCB, learn more about Applying Color to the Nets .
[![The first image is a plane layer split into 3v3 and 5v0 zones; the second image is a signal layer with a 3v3 polygon and a 5v0 polygon. Net colors have been assigned and highlighting enabled.](../../../reference-pics/PowerPlanes_SplitPlaneLayer.webp)](../../../reference-pics/PowerPlanes_SplitPlaneLayer.webp) [![Two power zones created by polygons on a signal layer](../../../reference-pics/PowerPlanes_Polygons.webp)](../../../reference-pics/PowerPlanes_Polygons.webp) The first image is a plane layer split into 3v3 and 5v0 zones; the second image is a signal layer with a 3v3 polygon and a 5v0 polygon. Net colors have been assigned and highlighting enabled.
#### The Plane as a Signal Return Path
A good quality return path is one where:
There are no breaks, splits, or blowouts (holes in the plane created by a via or thruhole pin) under the signal route in the plane providing the return path (the plane closest to the signal of interest).
The width of the return path is ideally 3x the width of the signal routing, or 3x the distance from the route to the plane, whichever is smaller. While the greatest current density is directly below the signal route, it also spreads out into the plane on either side of the route with approximately 95% flowing within 3x the route width. Breaks in the plane within this region have the effect of increasing the impedance of the return path, and any deviation in the return path will create a loop. In terms of signal integrity, this increased return path impedance impacts the quality of the signal as much as increasing the impedance of the signal path.
The area of the loop has been minimized. Generally, it is more important to reduce the loop area than minimize the routed signal length. If the return path encounters a blowout, consider re-routing the signal to suit an available return path.
When a power plane is providing the return path, the return energy will ultimately get to ground through a decoupling capacitor. Carefully consider the location of the decoupling capacitors near the source pin of the signal to minimize the size of any loop created.
#### Managing Split and Multiple Power and Ground Planes
There is general agreement that a ground plane should not be split unless there is a specific requirement for it and you understand how to define and manage it. Instead, the components should be arranged to keep noisy components separate from quiet components, and to also cluster components by the supply rail that they use.
Other points to keep in mind about power and ground planes include:
If the design requires a ground plane to be partially split then signals that traverse those areas should be routed across the bridge (the zone without a split below it).
If you are attempting to minimize circuit noise, it is better to use additional ground planes than to split a plane, and where possible, include plane layers for both the supply and ground rails of each regulated power supply.
If the design includes multiple rails with each distributed on its own plane, ensure that each power plane only references its own ground plane. Do not let allow a power plane overlap (reference) a different rail's ground plane. This creates capacitive coupling, allowing noise to travel from one supply to another.
If the adjacent plane is a power plane that must be split into different voltage areas, then you might need to decouple directly across the two voltages areas to provide a suitable return path.
#### Visualizing Split Planes
To help with the task of visually checking the return paths, you can configure the display so you can more easily examine the return path under the critical route paths.
![Checking if signals travel over a split line as they traverse different voltage areas on the plane. The four highlighted nets cross a split in the VCC power plane, creating a split in the return path of those signals.](../../../reference-pics/SignalsOverSplit_AD20_0.webp)
Checking if signals travel over a split line as they traverse different voltage areas on the plane. The four highlighted nets cross a split in the VCC power plane, creating a split in the return path of those signals.
To do this:
Assign a color to each power net, learn more about Applying Color to the Nets .
Reduce the display of layers to only show the relevant signal and plane layers. This set of layers can be saved as a Layer Set, learn more about creating a layer set .
Switch to the signal layer and Ctrl+Click on the net of interest to highlight it (include Shift as you click to highlight multiple nets). The advantage of highlighting over selecting is that highlighting is persistent so they will remain highlighted if you click somewhere else, press Shift+C to clear the current highlight set.
Highlighting is achieved by dimming the rest of the objects in the design space, the Dimmed Objects level is set in the Mask and Dim Settings section of the View Configuration panel.
Make the plane layer the active layer.
Your net(s) will stand out, and any splits or discontinuities that lie in the return path, such as split lines or blowouts created by through-hole pads and vias, will be easier to see.
Both plane layers and signal layers covered by polygons can be used as supply rail planes.
You can ensure that signals are not inadvertently routed across a split in a plane by placing a keepout along the split, on the keepout layer.
#### Detecting Breaks in the Return Path
Breaks or necks in the return path can be detected by the [Return Path design rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#return_path) . The Return Path design rule checks for a continuous signal return path on the designated reference layer(s) above or below the signal(s) targeted by the rule. The return path can be created from fills, regions, and polygon pours placed on the reference signal layer, or it can be a plane layer.
The return path layers are the reference layers defined in the **Impedance Profile** selected in the Return Path design rule. These layers are checked to ensure the specified **Minimum Gap** (width beyond the signal edge) exists along the signal's path. Add a new Return Path design rule in the **High Speed** rule category.
![The return path layers are defined in the selected Impedance Profile, the path width (beyond the signal edge) is defined by the Minimum Gap.](../../../reference-pics/DesignRule_RetPath_AD24_6.webp)
The return path layers are defined in the selected **Impedance Profile** , the path width (beyond the signal edge) is defined by the **Minimum Gap** .
The image below shows return path errors detected for the signal, `NetX` , with a **Minimum Gap** setting of `0.1mm` . It can be easier to locate Return Path errors by configuring the **DRC Violation Display Style** to show Violation Details but not the Violation Overlay, in the [Preferences dialog](/documentation/altium-designer/preferences/pcb-editor#drc_violations_display) – [show image](../../../reference-pics/Prefs_ViolationDisplay_Details.webp) . Doing this highlights the exact locations where the rule has failed, rather than the entire object(s) in violation.
![](../../../reference-pics/ReturnPath_Example.webp)
To avoid detecting small errors, such as the section highlighted in the diagonal track segment in the image above, configure the `PCB.Rules.ReturnPathIgnoreArea` setting in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . The default is to ignore areas `< 10 sq mils` .
#### Return Path Via Check
This feature is available when the `PCB.Rules.CheckReturnPathVia` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When a high-speed signal passes from one reference plane to another, there should also be return vias to pass the return signals between the planes. In order to check if such a via exists within a specific distance from a signal via, define if a return path via should be present within a given distance from a via of the scoped signal using the **Max Stitch Via Distance** option in the applicable [Return Path design rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#return_path) . The return path via should provide connection to the reference layer defined in *Layer Stack Manager* for the corresponding impedance profile.
With the **Max Stitch Via Distance** defined in the rule, the presence of a return path via within the specified distance is checked as part of the Batch DRC.
![An example of the max stitch via distance constraint violation. Here, a via of net DQS4R_N has no return path via at the specified distance.](../../../reference-pics/PCB_MaxStitchViaDistance_Violation_AD24_5.webp)
An example of the max stitch via distance constraint violation. Here, a via of net `DQS4R_N` has no return path via at the specified distance.
### Configuring and Routing Differential Pairs
*Main pages:* [Differential Pair Routing](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-differential-pairs) , [Controlled Impedance Routing](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance)
The definition of differential pairs can be done during schematic capture, or they can be defined once the design has been transferred to board layout. A core requirement of defining a pair on the schematic is to include an `_P` or `_N` at the end of the Net name for each of the relevant nets. Differential pairs are identified on the schematic by placing a **Differential Pair directive** on each net, or by placing one on a **Blanket directive** , where the Blanket directive overlays a set of enclosed differential-style Net Labels, as shown in the image below.
![Example of how a Blanket directive can be used with a Differential Pair directive to target multiple nets](../../../reference-pics/ClassNRulesViaBlanket_WithPanel_AD20_0.webp)
A Blanket can be used to configure multiple nets as differential pair members.
Working with Differential Pairs:
In the PCB editor, differential pairs can be defined in the Differential Pair Editor mode of the PCB panel. To simplify the process of defining design rules that apply to the differential pairs, they can either be assigned to Net Classes or to Differential Pair Classes, both of which are defined in the Object Class Explorer .
To route a differential pair with a controlled impedance, create an impedance profile in the Layer Stack Manager . Learn more about Controlled Impedance Routing .
The properties of the differential pair routing is defined by the Differential Pair Routing design rule.
To route a differential pair, you use the Interactive Differential Pair routing command. Click on either the _P or _N pad to commence routing, then use the Spacebar to cycle through the available exit routing shapes. The routing behavior is the same as single net routing, press Shift+F1 for a list of interactive routing shortcuts. As you approach the target pads, press Ctrl+Click to complete the routing up to the pads.
Differential Pair rules of thumb:
Length matching is critical for differential pairs to be effective, keep the lengths matched to within a tolerance that is suitable for the signaling technology. For example, match USB 3.x pairs to 5 to 10 mil. Another rule of thumb that is used is to match the lengths to be within 20% of the signal rise time. Differential signaling works because the return energy flows back through the other member of the pair, the more that the lengths do not match, the greater the amount of energy that returns through the nearest plane layer instead.
Discontinuities in the coupling, such as when the pair members route around either side of an obstacle, increases the impedance. It can be better to route the entire pair with looser coupling (for example 2 x signal route width) to reduce the amount that the impedance changes due to coupling discontinuities.
Keep aggressor routes away, especially on surface layers, aim for a clearance of 3 x the signal route width for potential aggressor nets.
As a general rule, aim for a pair-to-other signal clearance of 2 x signal route width.
Keep same-layer ground polygons away by at least 3 x signal route width.
Reflections introduced by vias and coupling discontinuities are managed through controlled impedance routing, doing this requires a continuous reference plane below the signal path.
Reduce the signal layer-to-plane separation to improve immunity to crosstalk.
### Controlling and Tuning the Route Lengths
*Main pages:* [Length Tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning) , [Length design rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#length) , [Matched Length design rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#matched_lengths)
A key requirement of managing high-speed signals on a board is to control and tune their route lengths.
The absolute lengths can be monitored by the Length design rule , and the and relative route lengths monitored by the Matched Length design rule .
The current lengths of a set of nets, and their compliance with applicable design rules, can be checked in the PCB panel in Nets mode (as shown below).
If there is a Length rule and/or a Matched Length rule defined, then you can monitor the length during interactive routing or length tuning by displaying the Length Tuning Gauge ( Shift+G ).
The delay caused by the length of the pin within the device package is supported, to learn more read about Pin Package Delay .
Nets that include serial components in their path are managed by defining xSignals .
#### Design Rules
Managing the Overall Route Lengths - the overall route length of a net or set of nets can be monitored by a Length design rule . The Length design rule has a minimum and maximum allowed length, if the Signal Length is less than the allowed minimum it is highlighted in yellow in the PCB panel (in Nets mode), a Signal Length greater than the allowed maximum is highlighted in red.
Managing the Relative Route Lengths - the relative route lengths of a set of nets can be monitored by a Matched Length design rule . The Matched Length design rule has a tolerance and uses the longest route in the set of targeted nets as reference length. Yellow highlighting of the Signal Length in the panel indicates that the length of this signal is less than the longest route length minus the tolerance. Red highlighting indicates that this signal's length is greater than the longest route length.
To understand how the settings of these two rules are resolved when both are present in a design, refer to the [Length Tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning) page.
#### Monitoring the Route Length
Current route lengths are displayed in the [Nets](/documentation/altium-designer/pcb/understanding-connectivity#browsing_nets_using_the_pcb_nets_panel) mode of the *PCB* panel, and are updated as you route. The **Routed** length value will go yellow as you approach the target length, and turn red if you exceed it.
If there is a Length rule and/or a Matched Length rule defined, you can monitor the length during interactive routing or length tuning by displaying the Length Tuning Gauge. While you are routing, use the **Shift+G** shortcut to toggle the Gauge on and off.
The Gauge shows the current Routed Length as a number over the top of the slider, while the slider shows the Estimated Length. During length tuning the `Estimated Length = Current Routed Length` ; if you are using the Gauge during interactive routing then the `Estimated Length = Routed Length + distance to target (length of connection line)` .
![The Gauge settings are calculated from the constraints defined by the applicable rules.](../../../reference-pics/GaugeExample_AD20_0.webp) The Gauge settings are calculated from the constraints defined by the applicable rules.
Gauge minimum (left edge of gauge) is 45 (lowest MinLimit )
Gauge maximum (right edge of gauge) is 48 (highest MaxLimit )
Left yellow bar (highest MinLimit ) is 46.58
Right yellow bar (lowest MaxLimit ) is 47.58 (obscured by the green bar in the image above)
Green bar ( TargetLength ) is 47.58 (route length of the longest net in the set, equal to MaxLimit )
Green slider and the overlaid numerical value (Current route length) is 47.197.
#### Tuning the Route Lengths
Route lengths can be tuned after the routing is complete, using the **Interactive Length Tuning** command, or the **Interactive Diff Pair Length Tuning** command ( **Route** menu). These commands add accordion sections to the routing, in a choice of three shapes.
If there is an applicable Length rule and Matched Length rule, the length tuning tool considers both of these rules and works out the tightest set of constraints. So if the maximum length specified by the Length rule is shorter than the longest length targeted by the Match Length rule, then the Length rule wins and its length is used during tuning.
To see which rules are being applied or to change the accordion properties during length tuning, press **Tab** to open the **Interactive Length Tuning** mode of the *Properties* panel, as shown below. Note the **Target Length** , this is the **Max Limit** of the strictest applicable rule settings.
![Press Tab during length tuning to open the panel in Interactive Length Tuning mode, where you can select the target length mode and adjust the accordion parameters.](../../../reference-pics/Pnl_PropertiesInteractiveLengthTuning_BothRules_AD20_0.webp)
Press **Tab** during length tuning to open the panel in **Interactive Length Tuning** mode, where you can select the target length mode and adjust the accordion parameters.
To tune the length of a net, run the command and then click anywhere along the net's length. Move the cursor so that it follows the path of the route, tuning accordion sections will be added as you do. Tuning sections will continue to be added until the length requirements defined by the applicable design rule(s) have been satisfied. If the cursor moves outside the bounds of the tuning accordions, the accordion shapes will disappear - when the cursor is moved so that it is back within the bounds of the accordion shape, they will re-appear.
Learn more about [Length Tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning) .
Length and Length matching rules can be applied to nets, differential pairs or xSignals. xSignals are ideal if the lengths being monitored or matched include series components or branched routing. The **xSignals** mode of the *PCB* panel displays the current routed length of each xSignal.
Learn more about [xSignals](/documentation/altium-designer/pcb/high-speed-design/xsignals) .
## In Conclusion
While it is not possible to derive a universal set of rules that apply to every high-speed design, it is possible to follow good design practices that will help you succeed with your high-speed design. There are a number of industry experts that deliver practical and popular training courses on high-speed design. Use the links below to learn more, and to research specialized training options.
## References
The author gratefully acknowledges the work of the following industry experts, this page is an attempt to summarize their collective knowledge.
[Douglas Brooks articles](https://www.ultracad.com/article_outline.htm)
Microstrip Propagation Times
Splitting Planes For Speed and Power
Skin Effect
Differential Trace Design Rules - Truth vs Fiction
[Dr. Howard Johnson articles](https://www.sigcon.com/index.html)
Via Inductance
10 Layer Stack
[Lee W. Ritchey books and articles](https://speedingedge.com/related-articles/)
Right the First Time
A Treatment of Differential Signaling and its Design Requirements
PCB laminates influence high-speed data rates, Part 1 , Part 2
[In-Circuit Design articles - Barry Olney](https://www.icd.com.au/)
Differential Pair Routing
The Plain Truth About Plane Jumpers
Critical Placement
Stackup Planning (Parts 1, 2 & 3)
The Perfect Stackup
[Best Practice in Circuit Board Design](https://www.radiocad.co.uk/index.php/download_file/view/105/127/) - Tim Jarvis [RadioCAD Limited](https://www.radiocad.co.uk/)
[PCB Layout](https://learnemc.com/pcb-layout) - Learn EMC website
[Keith Armstrong articles, EMC Information Centre](https://www.compliance-club.com/KeithArmstrong.aspx) (free registration required)
[The Electronic Packaging Handbook](https://books.google.com.au/books/about/The_Electronic_Packaging_Handbook.html?id=D0PBG53PQlUC&redir_esc=y) - Glenn R. Blackwell
[The Printed Circuits Handbook](https://books.google.com.au/books?id=0DYFrgEACAAJ&dq=Printed+Circuits+Handbook,+Seventh+Edition&hl=en&sa=X&redir_esc=y) - Clyde Coombs and Happy Holden
[The HDI Handbook](https://www.hdihandbook.com/) - Happy Holden and others
[Via Optimization Techniques for High-Speed Channel Designs](https://www.altera.com/literature/an/an529.pdf) - Altera Application Note AN529
[High-Speed PCB Design Considerations](https://www.latticesemi.com/view_document?document_id=5289) - Lattice Semiconductor Application Note TN 1033
[Measuring a Signal's Flight Time](https://www.edn.com/electronics-blogs/all-things-measured/4429805/Measuring-a-signal-s-flight-time) - Chris Grachanen, EDN
[The Future of HDI Via Structures, Power Delivery, and Thermal Management in Next Generation Printed Circuits](https://www.smta.org/chapters/files/Carolinas_Viasystems_SMTA_1-23-2014.pdf) - Tom Buck [TTM Technologies](https://www.viasystems.com/)
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.