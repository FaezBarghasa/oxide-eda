# Pin Package Delay

_Source: https://www.altium.com/documentation/altium-designer/pcb/high-speed-design/xsignals/pin-package-delay_

In every high-speed design over 500 MHz, the connection medium, or bond wire to the die, introduces a delay to the signal. This in-device delay is referred to as the pin-package delay. Even if two devices are fully pin-compatible from a design and PCB standpoint, package flight times will be different across different devices, so they will need to be accounted for. Flight time information can be found within the IBIS 6 document for the device. The Package Pins information should be considered during the I/O planning stage, or after synthesis for an FPGA. All device manufacturers should be able to supply the package delays, which will be specified either as a picosecond delay or as a length.
The delay can be included in your design either as a **Pin Package Length** or as a **Propagation Delay** , using the respective fields for the pin in the schematic editor or the pad/via in the PCB editor. The values entered are handled as follows:
**Pin Package Length** - all pin package lengths within each net are added in the PCB editor to give the Total Pin/Package Length, which is included in the overall **Signal Length** for that net. Refer to the **Nets** mode of the *PCB* panel to [learn more about the Signal Length](/documentation/altium-designer/pcb/understanding-connectivity#browsing_nets_using_the_pcb_nets_panel) .
**Propagation Delay** - all user-defined delay values defined for pins/pads and vias in each net are added to the routing delay for that net in the PCB editor. The routing delay is automatically calculated by the Simbeor® field solver built into the Layer Stack Manager. Pad and via delays are not calculated automatically but can be user-defined.
Length and Matched Lengths design rules can be configured based on Length or Delay.
The Signal Length, Total Pin/Package Length and Delay can be displayed in various modes of the *PCB* panel, including the [Nets mode](/documentation/altium-designer/pcb/understanding-connectivity#browsing_nets_using_the_pcb_nets_panel) , [Differential Pairs Editor mode](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-differential-pairs#viewing_and_managing_differential_pairs_on_the_pcb_using_the_pcb_differential_pairs_editor_panel) , and the xSignals mode . Right-click on a column heading in the *PCB* panel to enable/disable columns.
The Simbeor SFS (quasi-static field solver) from [Simberian](https://simberian.com/) ® is used to calculate the routing delay, based on the physical properties defined in the Layer Stack Manager.
The user-defined Pin Package Length and the Propagation Delay values are independent of each other, they are added into the Signal Length and Delay values as just described. Because they do not interact with each other, both values can be specified if required.
## Including the Delay in the Schematic
Pin package lengths can be defined as an attribute of the schematic component pin in the *Properties* panel in **Pin** mode. The software will default to use the Units of the underlying document, enter the units with the value, if required.
[![Enter the pin-package length with the required units.](../../../../../reference-pics/Pin_Delay_Sch_AD20_0.webp)](../../../../../reference-pics/Pin_Delay_Sch_AD20_0.webp)
Enter the pin-package length with the required units.
Component pin properties can also be edited in the library editor or on the schematic sheet on the Pins tab of the Properties panel in Component mode. Click ![](../../../../../reference-pics/Btn_Edit_Pencil.webp) in that tab of the panel to open the Component Pin Editor , where all properties for all of the pins in that component can be edited. Values can be edited directly in the grid (select a cell and type in a new value), and the cursor keys can be used to move to the adjacent cells. Default units will automatically be added if they are not typed in.
Alternatively, use the SCHLIB List panel to copy/paste multiple Pin/Pkg Lengths or Propagation Delay values from a datasheet into a set of selected component pins in the schematic library editor – show image .
 
 
A
s
 
w
e
l
l
 
a
s
 
p
a
s
t
i
n
g
 
c
l
i
p
b
o
a
r
d
 
c
o
n
t
e
n
t
 
d
i
r
e
c
t
l
y
 
i
n
t
o
 
s
e
l
e
c
t
e
d
 
c
e
l
l
s
,
 
y
o
u
 
c
a
n
 
a
l
s
o
 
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
 
i
n
 
t
h
e
 
p
a
n
e
l
 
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
m
a
r
t
 
G
r
i
d
 
P
a
s
t
e
 
d
i
a
l
o
g
,
 
g
i
v
i
n
g
 
g
r
e
a
t
e
r
 
c
o
n
t
r
o
l
 
o
v
e
r
 
t
h
e
 
p
r
o
c
e
s
s
 
o
f
 
b
r
i
n
g
i
n
g
 
a
d
d
i
t
i
o
n
a
l
 
d
a
t
a
 
i
n
t
o
 
t
h
e
 
p
i
n
s
 
–
 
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
 
E
d
i
t
i
n
g
 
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
 
w
i
t
h
 
t
h
e
 
S
m
a
r
t
 
G
r
i
d
 
T
o
o
l
s
 
.
## Defining the Delay in the PCB Editor
The Pin Package Length and Propagation Delay values are transferred to PCB layout as seen in the **Pad** mode of the *Properties* panel.
![The Pin Package Length and Propagation Delay values are transferred from the schematic to the PCB, or they can also be defined directly in the PCB.](../../../../../reference-pics/Pin_Delay_Pcb_AD20_0.webp)
The Pin Package Length and Propagation Delay values are transferred from the schematic to the PCB, or they can also be defined directly in the PCB.
Note that if the Pin Package Length and Propagation Delay values in pad properties are different from those configured for corresponding schematic symbol pins, ECOs will be generated to overwrite the values with those from the schematic upon the next PCB update (unless the detection of changes in these values and/or the generation of ECOs for them are disabled in project options).
For more information, refer to the [Keeping the Schematics & PCB Synchronized](/documentation/altium-designer/sch-pcb/keeping-synchronized) page.
## Examining the Pin/Package Length and the Propagation Delay in the PCB Panel
The **Pin/Pkg Length** is automatically included in the **Signal Length** calculations, which are displayed in various modes of the *PCB* panel. Set the panel to **Nets** mode to examine (or edit) the value of the **Pin/Pkg Length** for the pins in the chosen net. Note how the **Routed Length** column reflects the length of the routing, and the **Signal Length** column reflects the length of the routing plus any Pin/Pkg Lengths in that net.
![The Pin/Pkg Length and its impact on the Signal Length is shown in the Nets mode of the PCB panel.](../../../../../reference-pics/Pnl_PCB_NetsPinLength_AD18_0.webp)
The **Pin/Pkg Length** and its impact on the **Signal Length** is shown in the **Nets** mode of the *PCB* panel.
In the image below the propagation **Delay** column shows that there are two pairs of xSignals that are failing a Matched Lengths design rule. Because the highlighting is in the Delay column, it indicates that the rule is configured to use Delay Units rather than Length Units.
![The Delay column shows that there are two pairs of xSignals that are failing a Matched Lengths design rule.](../../../../../reference-pics/PropagationDelay1.webp) The Delay column shows that there are two pairs of xSignals that are failing a Matched Lengths design rule.
The Signal Length, Total Pin/Package Length and Delay can be displayed in various modes of the *PCB* panel, including the [Nets mode](/documentation/altium-designer/pcb/understanding-connectivity#browsing_nets_using_the_pcb_nets_panel) , [Differential Pairs Editor mode](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-differential-pairs#viewing_and_managing_differential_pairs_on_the_pcb_using_the_pcb_differential_pairs_editor_panel) , and the xSignals mode . Right-click on a column heading in the *PCB* panel to enable/disable columns.
## How the Length is Included in xSignals
The **Pin/Pkg Length** is automatically included in the overall xSignal length when:
That signal is part of an xSignal definition
That pad is not connected in a fly-by routing pattern (there is only one trace connected to that pad)
Pads that are connected in a fly-by routing pattern (with an entry and an exit point) are excluded from the length calculation.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.