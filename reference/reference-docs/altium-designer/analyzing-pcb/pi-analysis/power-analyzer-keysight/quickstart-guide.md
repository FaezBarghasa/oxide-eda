# Power Analyzer by Keysight QuickStart Guide

_Source: https://www.altium.com/documentation/altium-designer/analyzing-pcb/pi-analysis/power-analyzer-keysight/quickstart-guide_

With modern digital designs featuring high-speed circuitry, densely populated boards, and multiple low-voltage supply rails, the demands placed on the design's DC Power Delivery Network require an analytical approach to its design. The DC analysis of a Power Delivery Network, or the results of its DC Power Integrity (PI-DC), aims at ensuring that adequate copper has been provided in the path from the voltage sources to the loads – in other words, that the planes, tracks, and vias on the board are of sufficient size (and characteristics) to meet the power consumption requirements of the devices on the board.
Fortunately, the guesswork can be removed from the assessment of a PCB's power delivery network through the use of a DC Power Integrity (PI-DC) simulation tool that analyzes a board design's DC performance based on its electrical and physical properties. Such a tool is available for Altium Designer, the **Power Analyzer by Keysight** .
Provided as a downloadable [Altium Extension](/documentation/altium-designer/installation-management/extending) , the Power Analyzer integrates directly with Altium Designer to allow PI-DC simulation and analysis of the current PCB project. Since the Power Analyzer functions within Altium Designer, there are no manual data import/export requirements, data conversions, or separate applications to be run – start the Power Analyzer from the schematic or PCB editor, set the desired test parameters, then run the simulation. The results are primarily delivered through 2D/3D modeling of the circuit board copper layout, allowing a quick assessment of the results and the opportunity to perform exploratory 'what if' testing of the PCB layout design.
The Power Analyzer by Keysight simulates the copper structures present in the board, extracting physical data from the board and component and connective data from the Unified Data Model. If design changes have been made to the schematic, always resynchronize the schematic and PCB before performing a power analysis. Learn more about [Managing Design Changes between the Schematic and PCB](/documentation/altium-designer/sch-pcb) .
If you prefer to learn by watching, then why not check out the [How To Work with Power Analyzer by Keysight video Playlist](https://www.youtube.com/playlist?list=PL3aaAq2OJU5GmIpi8CsuyvpKsHa1kZBXw) .
## Accessing the Power Analyzer by Keysight Functionality
To access the Power Analyzer by Keysight functionality in Altium Designer, the **Power Analyzer by Keysight** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
When you click to download and install the extension, the *End-User License Agreement* opens ( ![](../../../../../reference-pics/KeysightPowerAnalyzer_EULA2.webp?VersionId=XFO7jd_VjKYsxW8qwX0fEGuieXmaKtmf) ). Clicking **Accept** indicates your acceptance of the EULA terms and conditions; when you do, the installation will continue. Clicking **Close** indicates that you do not accept the EULA terms and conditions, and the installation process will cease.
When the **Power Analyzer by Keysight** software extension is installed, it gives the ability to:
add a new or open an existing Power Analysis document;
![Button, Manage Power Nets](../../../../../reference-pics/Btn_ManageNets.webp?VersionId=ntH1Y2MAMujFsr2dWZMCFNaYsu9GJHqu) configure the Power Analyzer and the power nets;
![Button, Show Power Net in Tree](../../../../../reference-pics/Btn_ShowInTree.webp?VersionId=Mx2GMxdiT1UYpMx8sKOAb0IevwMyowiT) examine the tree structure of the nets;
![Button, Show the Power Net Analysis on the PCB](../../../../../reference-pics/Btn_ShowOnPcb.webp?VersionId=LQH32zRHclRfWspy6C1chQcIuoN1E6Bj) examine any existing power analysis results;
![Button, View the Power Net Analysis results as a Report](../../../../../reference-pics/Btn_ViewReport.webp?VersionId=EMi_WtDwoljPh1632AChNEqgV3IR_N7Y) view existing reports, and generate new reports from existing power analysis results.
However, in order to perform a new power analysis, you need to be validly subscribed to the Power Analyzer by Keysight. Otherwise, an attempt to start a power analysis will open the *Analyze Your Power Nets* dialog, where you can request a free trial ( ![](../../../../../reference-pics/PABK_Dlg_AnalyzeYourPowerNets_AD26.webp?s5434d1759232122954) ).
## Launching the Power Analyzer
To start working with the Power Analyzer, open the project's PCB document or one of its schematics, and select **Tools » Power Analyzer by Keysight** from the main menus.
![](../../../../../reference-pics/VPA_RunFromPcb2.webp?VersionId=UMqcMG1zhQbnPgDLrqKE4OwXJ8jxVMxF)
The Power Analyzer Keysight document ( `<ProjectName>.pdnaK)` will open and be added to the **Source Documents** area for the project (in the *Projects* panel), as shown below.
Don't have the **Power Analyzer by Keysight** command available in the menu? Check that the extension is installed and you have a subscription for it ( learn more ).
[![](../../../../../reference-pics/PABK_InitialAnalyzerDocument.webp?VersionId=3Gg2itOAEZ7BaOgDYVD_viuMcyyIQ_o.)](../../../../../reference-pics/PABK_InitialAnalyzerDocument.webp?VersionId=3Gg2itOAEZ7BaOgDYVD_viuMcyyIQ_o.)
The Power Analyzer can be launched from either the schematic editor or the PCB editor menus. However, because the Power Analyzer simulates the PCB structures, any design changes made to the schematic must be synchronized to the PCB before they can be detected from the analyzer document ( `*.pdnaK` ). If a design change has not been detected, save, close, and reopen the analyzer document.
**Example Project used on this Page**
The images on this page have been taken using a [modified version](https://files.doc.altium.com/sites/default/files/wiki_attachments/306948/SpiritLevel.zip) of the SpiritLevel-SL1 example board design, the standard version of which is included as part of the Altium Designer installation ( `\Public Documents\Altium\AD<Solution>\Examples\SpiritLevel-SL1` ). The following changes to the project have been made:
Component J1 , added parameter Component Type , value Source
Component U3 , added parameter Component Type , value VRM
Component U4 , added parameter Component Type , value VRM
Component LCD1 , added parameter Current Consumption , value 0.018
Component LED9 , added parameter Current Consumption , value 0.005
Component U1 , added parameter Current Consumption , value 1.65 , added parameter Power Consumption , value 0.75
Component U2 , added parameter Current Consumption , value 0.005
Component U5 , added parameter Current Consumption , value 0.1 , added parameter Power Consumption , value 0.1
Component U6 , added parameter Current Consumption , value 0.005
Component Y1 , added parameter Current Consumption , value 0.012
SL_Power.SchDoc , PWR_IN net, set Power Net property to value 5 V ( refer to this section for details on how to enable this property)
The net 1V8 was also named VCCINT (the net had multiple names), and the net 3V3 was also named VCCO . References to VCCINT and VCCO were removed to simplify the design, leaving the nets named as 1V8 and 3V3 .
This modified example project also includes a pre-made Power Analyzer by Keysight document ( `SL1 Xilinx Spartan-IIE PQ208 Rev1.02.pdnaK)` , shown below, which you can use to run a power analysis for this design to see the feature in action.
![](../../../../../reference-pics/PABK_ExampleAnalyzerDocumentEx2.webp?VersionId=CyU7i_UAmpvVhDCyth_319g6kAyFU642)
## Preparing for Analysis
Ready to perform an analysis, but when you click the **Analyze** button a dialog opens offering access to a Trial? Check that the extension is installed and you have a subscription for it ( learn more ).
The Power Analyzer needs to know the physical properties of your board. These include maximum current densities for the surface/internal layers, minimum and maximum via diameters, the type of copper, the working temperature and so on. These properties are defined in the **Configuration** region of the analyzer document.
### Configuration Options
The maximum current density and maximum via current values are the same for all nets because they depend on the copper geometry.
The **Max Current Density for Surface / Internal Layers** settings specify the allowable value for the corresponding layers of the PCB.
The maximum current in vias is specified for the minimum and maximum hole sizes used in the project. Hole diameter values are defined in the **Min Via Diameter** and **Max Via Diameter** fields, along with the **Max Current** allowed for that hole size.
The software divides the PCB layout into meshes during the simulation process. By default, dynamic mesh size is used. By enabling the **Simulation Mesh Size** checkbox, you can define the required mesh size.
The default setting is to exclude the Ground net from the Heatmap results. To include the Ground net, disable the **Skip Ground** checkbox, then select the GND net in the **Network / Net** dropdown at the top of the *Power Analysis by Keysight* panel to explore the Heatmap results. Note that the Heatmap supports polygon structures on signal layers, but the behavior of a power plane layer cannot be simulated.
The **Copper Type** field specifies the type of copper used, along with its associated parameters and the temperature parameters.
The **Work Temperature** is used to determine the resistivity of the conductors, and the **Temperature Compensation** is a criterion of the material itself related to its thermal conductivity. Different materials have different thermal conductivity coefficients and, accordingly, will affect the heating of the material depending on the load. This heating will affect the internal resistance of the material, which in turn will affect the Voltage Drop.
The **Via Plating Thickness** displayed in the **Global PCB Parameters** region is defined *Properties* panel of the Layer Stack Manager – [learn more](/documentation/altium-designer/pcb/defining-layer-stack#editing_the_layer_stack_properties) .
Change these from the defaults as needed to suit your design.
[![](../../../../../reference-pics/PABK_ConfigurationEx3_AD24_7.webp?VersionId=zJxz8ljkbsDxT0wPq4Cj1YwY5KTc_ba3)](../../../../../reference-pics/PABK_ConfigurationEx3_AD24_7.webp?VersionId=zJxz8ljkbsDxT0wPq4Cj1YwY5KTc_ba3)
As well as the max current density and max via current, the allowable voltage drop value must be specified for each power net that is defined. Configure the **DC Drop Limit** for each net, either selecting a predefined percentage or entering a `Custom` value.
![](../../../../../reference-pics/PABK_MaxVoltage.webp?VersionId=2jOiK_YFF9DyGFxxxH3dY3D_OT8OdqGA)
The **Auto-Define Settings** are used by the Power Analyzer when attempting to define the power nets from your design automatically. To do this, it needs to know how to identify circuit elements such as voltage regulators, connectors, and series components. As well as using clues such as component designator prefixes, you can also add parameters to certain components to enhance the automatic detection process. For more information, refer to the Auto-recognition Requirements section.
### Adding a Power Net for Simulation
To add a power net for simulation, click the ![](../../../../../reference-pics/Btn_ManageNets.webp?VersionId=ntH1Y2MAMujFsr2dWZMCFNaYsu9GJHqu) button in the upper left to open the *Manage Nets* dialog. Enable the check box for the required **Power Net Name** and configure the corresponding **Reference Net** . If a net has no power port object in the schematic design, it will not be presented in the **Power Net Name** list. Click **Show Custom Nets** to include all nets in the design. Multiple power nets can be enabled if required. Hierarchical relationships between power nets are resolved automatically once the power net is fully configured.
[![](../../../../../reference-pics/PABK_ManageNetsEx2.webp?VersionId=2YS4m3kHjsW.pUOZ1PUNrt.LILklum6H)](../../../../../reference-pics/PABK_ManageNetsEx2.webp?VersionId=2YS4m3kHjsW.pUOZ1PUNrt.LILklum6H)
Each power net requires a power source, these will be configured next.
You can also click the
button to have the software create the power nets for you, which it attempts to do by automatically recognizing the topology of the project, based on the current settings in the
Auto-Define Settings
region of the
Configuration
section in the analyzer document (
*.pdnaK
).
### Adding a Power Source
To add a power source, click the **+** (or the associated Manage control) in the **Sources** section of the desired power circuit. If the circuit includes more than one power source, click Manage and select the remaining components.
[![](../../../../../reference-pics/PABK_AddingPowerSourceEx2.webp?VersionId=uqeZkhWex6bDcTFAG1CexsFSJew9qVW5)](../../../../../reference-pics/PABK_AddingPowerSourceEx2.webp?VersionId=uqeZkhWex6bDcTFAG1CexsFSJew9qVW5)
For a component to be available as a source, it must connect to the selected **Power Net** , but can connect to the selected **Reference Net** through any component that is connected to that **Reference Net** .
#### The Component Card
Each component that is included as a Source or Load is represented in the Power Analyzer document by a *Component Card* .
![](../../../../../reference-pics/ComponentCard.webp?VersionId=AeQZxRFbAMxvrK9t25U.8MlGGx3MPXD5)
Hover over the Component Card to display the Edit and Delete buttons.
Double-click on the Component Card to open the Properties dialog for that component.
Click on the Design Item Id value to cross-probe to that component on the schematic. The cross-probe zoom level is defined in the Highlight Methods section of the System - Navigation page of the Preferences dialog.
Edit that component's main analysis value directly in the Card (or Edit the component to access all of the properties).
### Extending a Net
Power nets on the board can pass through passive elements, such as fuses or resistors, which will have a different net on the other side of that component. In this situation, it is recommended to *extend the net* by including an intermediate component and its second net as part of the main net. The **Extend Nets** function is used for this purpose.
To extend a net, click on the +Extend Nets icon next to its name to open the *<PowerNet> Extensions Manager* dialog. Click the **+** to extend the target net. The Power Analyzer only displays nets that can be connected through a single extension component. Once you **Add** the net, a related component will be added automatically in the *<PowerNet> Extensions Manager* dialog, which can be changed if desired.
![Power nets can be extended through a series component.](../../../../../reference-pics/PABK_ExtendingNetEx1.webp?VersionId=jlawYzeXjXzfWQbm6urSsaQAbFL7Yl5L) Power nets can be extended through a series component.
You can then continue to extend the net by clicking the **+** symbol, as shown in the image below. When complete, click Save in the *<PowerNet> Extensions Manager* dialog.
![Continue to add series components and nets.](../../../../../reference-pics/PABK_ExtendingNetEx2.webp?VersionId=o6NC3IRkrfWBMG__YMc4syfV1GreO9Es) Continue to add series components and nets.
#### Notes on Extending a Net
For each series component, you can set its voltage drop, resistance, and maximum allowable current, which will be taken into account during analysis ( [show image](../../../../../reference-pics/PABK_ConfigureSeriesComponent.webp) ).
If you define an incorrect net, you can delete it by hovering over its name and clicking the delete icon that appears.
Once the extended net has been saved, the components connected to the extended nets will appear in the list with loads, and you will be able to add them.
Next to the power net name, you can see the number of extensions that have been added, hover the cursor over the number to display the names of the extension nets (as shown in the image above).
Simulation support for parallel components in an extended net was added in PABK extension V1.0.6, and user-interface support was added in PABK extension V1.0.9. To define parallel components, select the net in the *Extensions Manager* dialog pop-up, then enable all of the parallel components, as shown in the image below. Hover over the image to show the dialog once net extending has been completed. ![Select all of the parallel components in the net.](../../../../../reference-pics/ExtendNet_ParallelComps_1.webp?VersionId=iZejKt72OAtxX8D8PztpM1xmaUrIPlEb) Select all of the parallel components in the net.
### Specifying a Load
To add a load component, click the **+** (or the associated Manage control) in the **Loads** section and then select the desired component. A component is listed in the dialog when it is connected to the main or an extended net.
![](../../../../../reference-pics/PABK_AddingLoadEx.webp?VersionId=pgCEor7HxkryuQS9FtNj6imBpNcNs76R)
After adding a component, you can specify its consumption either directly in its Component Card, or by clicking the ![](../../../../../reference-pics/PABK_GearButton.webp?VersionId=BvbJithM37C86y5EtQCIlfhyWIjmaQeh) button to open the *<NetName>/<LoadName> Load Properties* dialog.
[![](../../../../../reference-pics/PABK_EditingLoadPropertiesEx2_AD24_0.webp?VersionId=b5OW1uhO1qJ_q1oFz.M_9EYqWmmMj8dW)](../../../../../reference-pics/PABK_EditingLoadPropertiesEx2_AD24_0.webp?VersionId=b5OW1uhO1qJ_q1oFz.M_9EYqWmmMj8dW)
#### Notes on Configuring a Load
Define the load properties, including the Load Type , Total Load Current , and Min and Max Voltage .
Confirm that the supply net IN is configured correctly, as well as the Reference and Connected to reference through options.
The Load Current is automatically shared equally between all identified power pins; modify these values if required.
When configuring a load of the IC (Current) type, you can see all pins of the load component that connect it with the source through different serial components, with the ability to select the required pins.
When the *Manage Loads* (or *Add Sources* ) dialog is open, it includes a **Design Item Id** column. Click on an entry in this column to cross-probe to that component on the schematic, making it easier to verify that you are selecting the correct component.
[![](../../../../../reference-pics/PABK_CrossProbe.webp?VersionId=fAx9F4eyJhnnxDvWAto0k7zuhDQ1tYuD)](../../../../../reference-pics/PABK_CrossProbe.webp?VersionId=fAx9F4eyJhnnxDvWAto0k7zuhDQ1tYuD)
The cross-probe zoom level is defined in the **Highlight Methods** section of the **System - Navigation** page of the *Preferences* dialog.
### Specifying a VRM
To define a Voltage Regulator Module (VRM) component, first, add it as a load. Then open the component *Load Properties* dialog (click the ![](../../../../../reference-pics/Btn_Gear.webp?VersionId=fnGBwqLsBuZBH4bryKpIAkM90bS_nNPR) button), to configure it.
[![Once a load has been configured as a VRM, it will also appear as the source for the power net specified as its OUT net.](../../../../../reference-pics/PABK_SpecifyingVRMEx3.webp?VersionId=FSQlWM75to2R4kjcy_1y1SgqMYyoEZhR)](../../../../../reference-pics/PABK_SpecifyingVRMEx3.webp?VersionId=FSQlWM75to2R4kjcy_1y1SgqMYyoEZhR) Once a load has been configured as a VRM, it will also appear as the source for the power net specified as its **OUT** net.
#### Notes on Configuring a VRM
Specify Load Type as the VRM of the desired type.
Specify the output voltage in the Vout field, along with the other regulator properties.
Configure the IN and OUT nets in the Nets Management region of the dialog.
If the VRM does not connect directly to the reference net or uses a different reference, configure the Reference and Connected to reference through options as required.
A child power network is automatically created in the hierarchy with that VRM as the source (as shown above).
If the VRM has more than one output net, add all necessary nets using the +Add Out Net link in the Load Properties dialog, and specify their output current in the corresponding fields that appear.
## The Configured Power Net
Each configured power net presents as a separate collapsible definition in the `*.pdnaK` document, the configured `PWR_IN` net is shown below, with its two child power nets, `3V3` and `1V8` , indented slightly to indicate their child-net status.
[![](../../../../../reference-pics/PABK_PowerNet.webp?VersionId=VehgEsXcPfGlYpzOEWMzu7b3PTs0NqVA)](../../../../../reference-pics/PABK_PowerNet.webp?VersionId=VehgEsXcPfGlYpzOEWMzu7b3PTs0NqVA)
### Understanding the Power Net Definition
Each power net presents as a separate collapsible Power Net Definition .
The banner of Power Net Definition includes:
 
 
T
h
e
 
p
o
w
e
r
 
n
e
t
 
n
a
m
e
 
 
T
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
 
n
e
t
 
 
A
n
 
i
n
d
i
c
a
t
o
r
 
s
h
o
w
i
n
g
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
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
 
n
e
t
s
 
(
 
!
[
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
3
8
7
/
B
n
r
_
E
x
t
e
n
d
I
n
f
o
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
L
_
y
a
t
G
x
f
7
Y
m
a
b
g
o
K
a
V
D
6
6
Z
u
l
9
R
Z
J
H
Q
k
.
)
 
)
 
,
 
i
f
 
t
h
e
 
n
e
t
 
h
a
s
 
b
e
e
n
 
e
x
t
e
n
d
e
d
.
 
H
o
v
e
r
 
t
o
 
s
h
o
w
 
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
 
c
h
i
l
d
 
n
e
t
(
s
)
.
 
 
A
 
!
[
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
3
8
7
/
B
t
n
_
S
h
o
w
I
n
T
r
e
e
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
M
x
2
G
M
x
d
i
T
1
U
Y
p
M
x
8
s
K
O
A
b
0
I
e
v
w
M
y
o
w
i
T
)
 
b
u
t
t
o
n
,
 
c
l
i
c
k
 
t
o
 
s
h
o
w
 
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
e
 
s
t
r
u
c
t
u
r
e
 
o
f
 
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
s
 
i
n
 
t
h
i
s
 
n
e
t
,
 
w
i
t
h
i
n
 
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
 
o
f
 
t
h
e
 
e
n
t
i
r
e
 
p
o
w
e
r
 
n
e
t
 
h
i
e
r
a
r
c
h
y
.
 
 
A
 
!
[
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
3
8
7
/
B
t
n
_
D
e
l
e
t
e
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
i
3
_
F
A
k
s
O
Y
v
.
D
Z
8
3
H
1
S
5
L
T
J
j
0
k
A
J
z
k
0
0
3
)
 
b
u
t
t
o
n
,
 
c
l
i
c
k
 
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
i
s
 
n
e
t
 
f
r
o
m
 
t
h
e
 
a
n
a
l
y
s
i
s
 
p
r
o
c
e
s
s
,
 
a
l
o
n
g
 
w
i
t
h
 
a
l
l
 
c
h
i
l
d
 
n
e
t
s
.
 
 
A
n
 
!
[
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
3
8
7
/
B
t
n
_
A
n
a
l
y
z
e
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
6
.
m
K
2
9
0
h
K
O
i
b
o
_
u
j
.
W
a
2
d
R
j
s
7
M
1
G
G
Q
C
K
)
 
b
u
t
t
o
n
,
 
c
l
i
c
k
 
t
o
 
a
n
a
l
y
z
e
 
t
h
i
s
 
n
e
t
,
 
a
l
o
n
g
 
w
i
t
h
 
a
n
y
 
c
h
i
l
d
 
n
e
t
s
.
Each component in the net is represented by a Component Card .
Once the net has been analyzed, the Voltage Drop , Current Density and Max Via Current results for that net are shown in the Power Net Definition, as shown in the image above.
 
 
E
a
c
h
 
g
a
u
g
e
 
s
h
o
w
s
 
t
h
e
 
s
i
m
u
l
a
t
e
d
 
v
a
l
u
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
 
i
t
s
 
s
p
e
c
i
f
i
e
d
 
l
i
m
i
t
.
 
I
f
 
t
h
e
 
v
a
l
u
e
 
i
s
 
c
o
m
p
l
e
t
e
l
y
 
w
i
t
h
i
n
 
t
h
e
 
l
i
m
i
t
,
 
t
h
e
 
s
c
a
l
e
 
l
i
n
e
 
i
s
 
g
r
e
e
n
.
 
I
f
 
i
t
 
i
s
 
c
l
o
s
e
 
t
o
 
t
h
e
 
l
i
m
i
t
 
t
h
e
 
l
i
n
e
 
i
s
 
y
e
l
l
o
w
,
 
a
n
d
 
i
f
 
t
h
e
 
l
i
m
i
t
 
i
s
 
e
x
c
e
e
d
e
d
,
 
t
h
e
 
l
i
n
e
 
i
s
 
r
e
d
.
 
 
C
l
i
c
k
 
t
h
e
 
!
[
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
3
8
7
/
B
t
n
_
S
h
o
w
O
n
P
c
b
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
L
Q
H
3
2
z
R
H
c
l
R
f
W
s
p
y
6
C
1
c
h
Q
c
I
u
o
N
1
E
6
B
j
)
 
b
u
t
t
o
n
 
t
o
 
s
w
i
t
c
h
 
t
h
e
 
v
i
e
w
 
t
o
 
t
h
e
 
P
C
B
 
e
d
i
t
o
r
,
 
s
h
o
w
i
n
g
 
t
h
e
 
c
o
p
p
e
r
 
w
i
t
h
i
n
 
t
h
i
s
 
n
e
t
 
o
n
 
t
h
e
 
P
C
B
.
 
I
n
 
t
h
e
 
P
C
B
 
e
d
i
t
o
r
,
 
u
s
e
 
t
h
e
 
P
o
w
e
r
 
A
n
a
l
y
z
e
r
 
b
y
 
K
e
y
s
i
g
h
t
 
p
a
n
e
l
 
t
o
 
c
o
n
t
r
o
l
 
t
h
e
 
a
n
a
l
y
s
i
s
 
p
r
o
c
e
s
s
.
 
 
C
l
i
c
k
 
t
h
e
 
!
[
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
3
8
7
/
B
t
n
_
V
i
e
w
R
e
p
o
r
t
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
E
M
i
_
W
t
D
w
o
l
j
P
h
1
6
3
2
A
C
h
N
E
q
g
V
3
I
R
_
N
7
Y
)
 
b
u
t
t
o
n
 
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
d
 
o
p
e
n
 
a
 
d
e
t
a
i
l
e
d
 
r
e
p
o
r
t
 
a
b
o
u
t
 
t
h
a
t
 
p
o
w
e
r
 
n
e
t
.
 
W
i
t
h
i
n
 
t
h
e
 
r
e
p
o
r
t
,
 
u
s
e
 
t
h
e
 
!
[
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
3
8
7
/
B
t
n
_
S
a
v
e
R
e
p
o
r
t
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
d
d
W
P
K
m
U
F
Q
.
b
u
N
P
j
u
s
7
t
9
F
d
x
z
L
o
b
l
J
s
3
q
)
 
b
u
t
t
o
n
 
t
o
 
s
a
v
e
 
a
n
 
H
T
M
L
 
c
o
p
y
.
### The Tree View of Power Nets
Switch to viewing the configured power net (and any child-nets defined through VRMs) in a tree-like fashion by clicking the associated ![](../../../../../reference-pics/Btn_ShowInTree.webp?VersionId=Mx2GMxdiT1UYpMx8sKOAb0IevwMyowiT) button. The whole structure will be shown, with the specific power net and associated components highlighted accordingly.
[![](../../../../../reference-pics/PABK_ShowinTreeEx3.webp?VersionId=K1RfbUyigR7M5AYG8HGaYF_GeSvZrsvh)](../../../../../reference-pics/PABK_ShowinTreeEx3.webp?VersionId=K1RfbUyigR7M5AYG8HGaYF_GeSvZrsvh)
The Tree view lets you quickly assess whether the full power network has been defined as required and is ready to analyze. To return to the main window, click the **Power Analyzer by Keysight** link in the upper left corner of the `.pdnaK` document.
## Running an Analysis
With the configuration complete, you can proceed to run an analysis for a specific net by clicking its associated ![](../../../../../reference-pics/Btn_Analyze.webp?VersionId=6.mK290hKOibo_uj.Wa2dRjs7M1GGQCK) button. A summary of the analysis results are presented in the Power Net Definition, as shown below. To see the results within the PCB, click the associated ![](../../../../../reference-pics/Btn_ShowOnPcb.webp?VersionId=LQH32zRHclRfWspy6C1chQcIuoN1E6Bj) button.
[![](../../../../../reference-pics/PABK_RunAnalysisEx.webp?VersionId=8wYjuuEfDbYqjI12s__eiMCVmE1LaXVi)](../../../../../reference-pics/PABK_RunAnalysisEx.webp?VersionId=8wYjuuEfDbYqjI12s__eiMCVmE1LaXVi)
To analyze all of the configured nets in a single action, click the
button (at the top-right of the analyzer document). If you choose to analyze the top-level power net in the tree structure, then all sub-nets (created through VRM components) will also be analyzed. If all nets have been analyzed, you can select which net is currently highlighted using the
Network/Net
dropdown at the top of the
Power Analyzer by Keysight
panel.
### Layer Management
Switching layers of the simulation can be done in the same way as when working with PCB - via the layer tabs at the bottom of the PCB Editor window. You can also focus on the current layer with the **Shift+S** shortcut, use this shortcut to cycle through the Single Layer Mode visibility options.
[![Use the PCB layer tabs to quickly switch the display of analysis results. Shown here are the results for the Top Layer. Hover over the image to see those for the Bottom Layer.](../../../../../reference-pics/PABK_LayerEx1.webp?VersionId=6VY5FFXht_v9xWIurO2ccYp46m_orEjE)](../../../../../reference-pics/PABK_LayerEx1.webp?VersionId=6VY5FFXht_v9xWIurO2ccYp46m_orEjE) Use the PCB layer tabs to quickly switch the display of analysis results. Shown here are the results for the Top Layer. Hover over the image to see those for the Bottom Layer.
### The Power Analyzer by Keysight Panel
In the PCB editor, the analysis process and results are controlled through the *Power Analyzer by Keysight* Panel. Note that the panel is added to the list of available panels (via the **Panels** button) after a power analysis has been performed and the ![](../../../../../reference-pics/Btn_ShowOnPcb.webp?VersionId=LQH32zRHclRfWspy6C1chQcIuoN1E6Bj) button has been clicked.
#### Network / Net
![](../../../../../reference-pics/PABK_Panel_Network.webp?VersionId=DDVs.d_brR9pxWht6BuqWdDwsuaSjv1C)
Network / Net - used to select the Network ( ![](../../../../../reference-pics/Icon_Network.webp?VersionId=IyxQ.b4Fbt0Q9Aow4phZygN4oCGY1n9I) ) or Net ( ![](../../../../../reference-pics/Icon_Net.webp?VersionId=I8H3R3AYHnKuE8CeP6Rs5TaHZ47BWJYl) ) you want to be displayed as a heatmap in the graphical workspace.
Only nets with violations - when this option is on (the default), only nets that currently have a violation are available in the dropdown. Clear this option to list all power nets.
Use the standard PCB editor techniques to pan and zoom around the workspace to examine the simulation results.
Below the **Network / Net** selector, the panel has two tabs, **General** and **Heatmap** . The options in these tabs apply to the Net currently selected in the **Network / Net** dropdown.
![Select the net to display, then configure the General or Heatmap options for that net.](../../../../../reference-pics/PABK_Panel_HeatmapTab.webp?VersionId=TxllJ3ig20wyewj.fIxNX.KiFbWt5MX2) Select the net to display, then configure the General or Heatmap options for that net.
#### Heatmap
The **Heatmap** Tab on the *Power Analyzer by Keysight* panel is used to control what data is presented as a heatmap, either the Current Density or the Voltage Drop, and how color is applied to the current density or voltage drop.
![Use the Heatmap tab of the Power Analyzer by Keysight panel to change simulation results presented on the PCB. Here, the Current Density results are displayed. Hover the cursor over the image to see the Voltage Drop results.](../../../../../reference-pics/PABK_Heatmap_Current.webp?VersionId=NIqUJ2CABWcAaFzYiBDh2X4lNTZM22sC) Use the **Heatmap** tab of the *Power Analyzer by Keysight* panel to change simulation results presented on the PCB. Here, the Current Density results are displayed. Hover the cursor over the image to see the Voltage Drop results.
The options for each of these modes are described below.
##### Heatmap for Current Density
The entire net is colored to reflect the Current Density at every location along the net, where the higher the current density, the hotter (redder) the color.
Show Heatmap - use this control to quickly remove the heatmap and restore the standard display of the PCB.
Show Arrows of Current Direction - enable this option to display small arrows indicating the direction of current flow throughout the net.
Use Noise Suppression - As the calculated current approaches zero, current direction arrows give the impression that there is current flowing in that area, where there is essentially none. Enable this option to exclude these lighter-current, potentially-misleading values.
Scope Controller - how color is applied to the net to display intensity, or heat, is controlled by the Scope Controller. The Max value defaults to the maximum calculated current density in that net ( show image ), and the Min defaults to 0 A/mm 2 . This scale is displayed as a colored bar below the PCB, reflecting: the current Min and Max settings, a scale determined by the selected Scale type, and the units. The Min and Max values can be adjusted by clicking and dragging on the slider, or by entering a new value in the Min or Max fields. Calculated values below Min are displayed in blue, and values above Max are displayed in red.
Use Logarithmic Scale - enable this option to switch the scale from linear to logarithmic. A logarithmic scale has the effect of concentrating higher values towards the hot end of the color scale. For example, you might enable the Logarithmic scale to quickly locate sections of routing carrying higher currents, then switch to the Linear scale to examine the spread of current densities within that section of routing.
![Logarithmic current density heatmap shows an area of concern, hover your cursor over the image to show that area displayed using the linear scale.](../../../../../reference-pics/PABK_LogScale_On.webp?VersionId=IJp6S7ZInMi5eGwY9Kko5kH4ghNvaIzC) Logarithmic current density heatmap shows an area of concern, hover your cursor over the image to show that area displayed using the linear scale.
##### Heatmap for Voltage Drop
The entire net is colored to reflect the Voltage Drop at every location along the net, where the higher the voltage, the hotter (redder) the color. Using this approach, the colder the color, the lower the voltage (and the greater the voltage drop).
Show Heatmap - use this control to quickly remove the heatmap and restore the standard display of the PCB.
Show Arrows of Current Direction - enable to display small arrows indicating the direction of current flow throughout the net.
Use Noise Suppression - As the calculated current approaches zero, current direction arrows give the impression that there is current flowing in that area, where there is essentially none. Enable this option to exclude these lighter-current, potentially-misleading values.
Scope Controller - how color is applied to the net to display intensity, or heat, is controlled by the Scope Controller. The Max value defaults to just below the specified maximum voltage for that net, and the Min value is Max - calculated voltage drop ( show image ). This scale is displayed as a colored bar below the PCB, reflecting: either the voltage drop as an absolute value or a percentage, the current Min and Max settings, and the units. The Min and Max values can be adjusted by clicking and dragging on the slider handles, or by entering a new value in the Min or Max fields. Calculated values below Min are displayed in blue, and values above Max are displayed in red.
Scale Type - the voltage drop scale can either be expressed in volts (click the ![](../../../../../reference-pics/Btn_Volts.webp?VersionId=CdkxVjLYRi3oIxFzRRWwxCaHnvJZ4GOz) button), or as a percentage (click the ![](../../../../../reference-pics/Btn_Percent.webp?VersionId=K65pxoxhNtc851Z00gSfqt5Uh6BnOD.f) button).
Enable Visual Slider for Voltage Contour - when enabled, displays the location(s) on the heatmap where the voltage is equal to the specified Voltage Contour Points, allowing you to readily identify those locations. Contour Point values can be adjusted by dragging the sliders, or by typing values in the Voltage Contour Points fields below. Additional points can be added and existing points removed by clicking the corresponding icon.
![Contour Points can be configured to quickly identify the locations on the board where the voltage is at that value.](../../../../../reference-pics/PABK_VoltageContourPoints.webp?VersionId=TXj7nwhQW1_3zV5JO_7VLrUGbFcy1D_1) Contour Points can be configured to quickly identify the locations on the board where the voltage is at that value.
#### Violation Detection
If the simulation detects a: **Voltage Drop** , **Current Density** or **Max Via Current** violation, they are listed in the **Violations** section of the *Power Analyzer by Keysight* panel. Click on a violation in the panel to cross-probe to the specific location on the PCB where that error occurred. If you cannot read all of the violation description, hover the cursor over the Description section of the violation to display a tooltip showing all of the details.
![Violations are automatically detailed in the Violations section of the Power Analyzer by Keysight panel. Hover the cursor over the image to show a Via Current violation.](../../../../../reference-pics/PABK_ViolationHandling_CurrentDensity.webp?VersionId=CO4R5AUTlWstmhSxykzDG2gB2.rL2ZZ1) Violations are automatically detailed in the **Violations** section of the *Power Analyzer by Keysight* panel. Hover the cursor over the image to show a Via Current violation.
Note that the heatmap mode (Current Density or Voltage Drop) is automatically selected, based on the type of violation that you click on.
#### Probes
The Probes section of the *Power Analyzer by Keysight* Panel is used to place measurement probes directly on the PCB. Probes can either measure Current Density or Voltage Drop, the type of measurement is determined by the current heatmap mode of the board.
Probes can either be:
1. A Single Probe, to measure an absolute value at the probe site, or
2. A Difference Probe, to measure the difference between the two probe sites.
Both types of Probes are placed by clicking the ![](../../../../../reference-pics/Btn_Add.webp?VersionId=FoKzE9cGy.V.uXdLUWoNJkGqs4tISzfZ) button in the **Probes** region of the panel. To place a Single Probe, click at the required location then right-mouse click (or press **Esc** ). To place a Difference Probe, click once to define the first probe site, then click a second time to define the second probe site. Once a Probe has been defined, the measurement results will be displayed in the panel.
When placing a probe, the same snapping features apply as when placing other design objects in the PCB editor. For more information about the unified cursor-snap system, refer to the [Working with the Cursor-Snap System](/documentation/altium-designer/pcb/cursor-snap-system) page.
Click the ![](../../../../../reference-pics/Btn_AddToReport.webp?VersionId=TIcu4_V93jwW5nJ7nmtcD62rZp0bIfC9) button to create an image of the PCB at the last-clicked Probe location. The image will display in the **Image Captures** region of the panel, identified by a **Probe** badge. Hover the cursor over the screenshot to display the Probe details ( [show image](../../../../../reference-pics/PABK_Probe_AddToReport.webp) ).
![Probes can measure voltage or current, as either an absolute value or the difference between two locations. Hover the cursor over the image to show a current probe.](../../../../../reference-pics/PABK_Probes_Voltage.webp?VersionId=6pYIbY8Me5ElmIE9PNyHJxNflqiBIzpd) Probes can measure voltage or current, as either an absolute value or the difference between two locations. Hover the cursor over the image to show a current probe.
If the design is changed in any way, existing Probes must be cleared ( ![](../../../../../reference-pics/Btn_Delete.webp?VersionId=i3_FAksOYv.DZ83H1S5LTJj0kAJzk003) ) and new Probes placed.
#### Image Captures
The image capture functionality in the *Power Analyzer by Keysight* panel can be used to capture a design-specific screenshot of the selected net, which can then be included in a report.
To take a picture of a specific area of the board, first arrange the view of the board in the main design space so that the elements you want to be included in the capture are visible. Once ready, click the ![](../../../../../reference-pics/Btn_Add.webp?VersionId=FoKzE9cGy.V.uXdLUWoNJkGqs4tISzfZ) button in the **Image Captures** region of the panel to capture the screenshot. You can continue to change your view of the board and **Add** more images. To delete an image, hover the cursor over the image to reveal the ![](../../../../../reference-pics/Btn_Bin.webp?VersionId=f.NusPan3g4mUTgQZ99fNZxOUPVtRD3X) button, then click once to delete.
Image Captures are not retained with the project. To save images, generate an Analysis Report.
[![](../../../../../reference-pics/PABK_ImageCaptureEx.webp?VersionId=5hdlR5L8qAsr1P6X4KIamuHieXXCjL25)](../../../../../reference-pics/PABK_ImageCaptureEx.webp?VersionId=5hdlR5L8qAsr1P6X4KIamuHieXXCjL25)
## Analysis Report
To generate a full analysis report, click the ![](../../../../../reference-pics/Btn_ViewFullReport.webp?VersionId=Ti7y3zTSHrDP66qeYDGpOynAXI2TS2LL) button at the top of the analyzer document. The full report includes a section for each power net in the network, as shown in the image below.
Within the report, click on a power net to see a detailed report for it, including:
Global Configuration Settings
Layer Stackup for the board
Current Density heatmaps for each signal layer
Voltage Drop heatmaps for each signal layer
The power network tree view, highlighting the chosen net.
Details of analysis for the chosen net including: Power Consumption; details of Margins and Pass/Fail results; a detailed summary of the performance of all Vias in that net; all user-defined Screen Captures.
![](../../../../../reference-pics/PABK_ReportEx1_new.webp?VersionId=HrVungKQqQVR6s7ieTUyj7DnYuLEP3F1)
Click the ![](../../../../../reference-pics/Btn_SaveReport.webp?VersionId=ddWPKmUFQ.buNPjus7t9FdxzLoblJs3q) button to save the report in HTML format. Use the subsequent Save Report Settings dialog to configure which networks and specific data are to be included in the report.
The report is stored in a sub-folder in the project folder, named \PowerAnalyzerByKeysight_Output\HTMLReport\<ProjectName> [PDNA]_<CurrentDate>_<CurrentTime> .
All of the images in the report are stored in an \Images sub-folder.
A number of log files are also generated during analysis, these are also stored in a sub-folder in the project folder, named \PowerAnalyzerByKeysight_Output\<BoardName>\ .
## Auto-recognition Requirements
In addition to manually adding power nets, the Power Analyzer by Keysight has the ability to recognize and add power nets automatically, including sources and loads, reducing the time it takes to define a power structure.
### Auto-Define Settings
Before you start auto-recognition, you must first configure the algorithm's parameters to suit your project. These parameters are configured in the **Auto-Define Settings** section of the **Configuration** section of the Power Analyzer by Keysight document window.
![](../../../../../reference-pics/image1.webp?VersionId=LZTM2zAW85NNPVMVQlf.sa4oLcy8DNRP)
Components that do not fall under these auto-define criteria are treated as normal loads. You can also add named parameters to individual schematic components, defining the type and properties of that component in the power system. These parameters can be specified as part of the component when it is created, or added later in the schematic.
### Parameter For Components
For proper recognition, all power-related components should comply with the following criteria:
To automatically detect a Source component, the component should have a parameter named Component Type , with the value Source .
![](../../../../../reference-pics/image6.webp?VersionId=VK.MwnzYMXC7Yz1ppNqqJo_SUpcUSPen)
If the parameter is not found, the search will be based on Default Connectors Designators , which are defined in the Auto-Define Settings region of the Configuration section in the analyzer document ( *.pdnaK ). Note that only connectors with power connections will be defined, unless they are referenced as part of an extended net.
Voltage Regulator Modules (VRMs):
 
 
L
i
n
e
a
r
 
r
e
g
u
l
a
t
o
r
s
 
s
h
o
u
l
d
 
h
a
v
e
 
a
 
p
a
r
a
m
e
t
e
r
 
n
a
m
e
d
 
C
o
m
p
o
n
e
n
t
 
T
y
p
e
 
,
 
w
i
t
h
 
t
h
e
 
v
a
l
u
e
 
V
R
M
 
.
 
 
F
o
r
 
a
n
 
S
M
P
S
-
t
y
p
e
 
V
R
M
 
r
e
g
u
l
a
t
o
r
,
 
t
h
e
 
C
o
m
p
o
n
e
n
t
 
T
y
p
e
 
p
a
r
a
m
e
t
e
r
 
m
u
s
t
 
h
a
v
e
 
t
h
e
 
v
a
l
u
e
 
S
M
P
S
 
.
 
 
I
f
 
t
h
e
 
V
R
M
 
i
n
c
l
u
d
e
s
 
a
 
S
e
n
s
e
 
f
u
n
c
t
i
o
n
,
 
t
h
e
 
C
o
m
p
o
n
e
n
t
 
T
y
p
e
 
p
a
r
a
m
e
t
e
r
 
m
u
s
t
 
h
a
v
e
 
t
h
e
 
v
a
l
u
e
 
S
e
n
s
e
 
.
![](../../../../../reference-pics/image13.webp?VersionId=IKDopn4rYrsinKUZrzLDlbawbhukZLCV)
If the parameter is not defined, the search will be based on the VRM Keywords defined in the Auto-Define Settings region of the Configuration section in the analyzer document. By default, these keywords are: PWR , REG , Regulator , Voltage , Switch .
![](../../../../../reference-pics/image1.webp?VersionId=LZTM2zAW85NNPVMVQlf.sa4oLcy8DNRP)
![](../../../../../reference-pics/image14-updated.webp?VersionId=ZndGT6ue1g1EfV7L7ob2sWrFHYFSRg99)
The component (Load) consumption value should be defined with a parameter named Current Consumption . Pay attention to the decimal separator symbol used in the value, it could be . or , based on system preferences.
![](../../../../../reference-pics/image17.webp?VersionId=YcvIK1kQwZvU4xz9zPZHcNB34NWbtT1g)
If a component has the Current Consumption parameter, the specified value is divided among all pins connected to the same circuit.
### Parameter Synchronization
All parameters must be synchronized between the PCB and schematic. This can be checked by selecting a component on the PCB and confirming that the power analysis parameters are present in the **Parameters** tab of the *Properties* panel.
![](../../../../../reference-pics/PABK_DesignSynchronized.webp?VersionId=D61x8yerDQ68JwO.i.Ko1S4RKbGglFSb)
### For Design
All power nets should be defined:
 
 
u
s
i
n
g
 
a
 
P
o
w
e
r
 
P
o
r
t
 
o
b
j
e
c
t
,
 
 
h
a
v
e
 
t
h
e
 
P
o
w
e
r
 
N
e
t
 
p
r
o
p
e
r
t
y
 
c
o
n
f
i
g
u
r
e
d
 
s
o
 
t
h
a
t
 
t
h
e
 
n
e
t
 
i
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
 
S
u
p
p
l
y
 
N
e
t
 
P
a
r
a
m
e
t
e
r
 
(
a
s
 
d
e
s
c
r
i
b
e
d
 
b
e
l
o
w
)
,
 
 
o
r
 
n
a
m
e
d
 
s
u
c
h
 
t
h
a
t
 
t
h
e
i
r
 
n
a
m
e
 
i
s
 
d
e
t
e
c
t
e
d
 
b
y
 
t
h
e
 
N
a
m
e
 
M
a
s
k
 
(
d
e
f
i
n
e
d
 
i
n
 
t
h
e
 
A
u
t
o
-
D
e
f
i
n
e
 
S
e
t
t
i
n
g
s
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
C
o
n
f
i
g
u
r
a
t
i
o
n
 
s
e
c
t
i
o
n
 
i
n
 
t
h
e
 
a
n
a
l
y
z
e
r
 
d
o
c
u
m
e
n
t
)
.
To get a voltage value using the Name Mask , the power net name should comply with the format *V* or *.*V , where * is a numeric value, as shown in the image below.
![](../../../../../reference-pics/image19.webp?VersionId=Vc1oh8hmqQCgWfnozKBM1h1HeOFsq4..)
An alternative way to define the voltage value for the power net is to configure the Power Net property, defined in the Properties panel for any wire in the net. To enable the property, you first place a Parameter Set Directive ( Place » Directives » Parameter Set ) on the net (hover the cursor over the image below to display an image of this process). The Size, Color and Label are user-defined, it is the presence of the directive that enables the Power Net property of that net. Once the directive has been added, select a wire in that net, enable the Power Net property, and configure the net Voltage , as shown below.
![](../../../../../reference-pics/PowerNet_Define_2.webp?VersionId=1V2zqK4p1V9ye4HH8LMAgzEFTOrl_dM2)
Series components should comply with defined designators of resistors, inductors, and custom series components (as defined in the Auto-Define Settings region of the Configuration section in the analyzer document).
![](../../../../../reference-pics/image1.webp?VersionId=LZTM2zAW85NNPVMVQlf.sa4oLcy8DNRP)
VRMs should be connected to at least two power nets.
## Power Analyzer Commands
The following commands are available from the main menus of the Power Analyzer editor.
| Command | Summary and Use |
|---|---|
| Tools » Define Automatically | Attempts to automatically recognize the topology of the project, based on the current settings in the Auto-Define Settings region of the Configuration section in the analyzer document ( *.pdnaK ). This command can also be accessed by clicking the Define Automatically button at the top left of the editor. |
| File » Load from File | Load a saved Power Analyzer by Keysight document ( *.pdnaK ) into the Power Analyzer editor. |
| Edit » Manage Nets | Open the Manage Nets dialog, where you select the Power Nets to be analyzed. Ticking a net adds that net to the analyzer document ( *.pdnaK ). Unchecking a net removes it (along with all child power nets) from the document. This command can also be accessed by clicking the Manage Nets button at the top left of the editor. Learn more about Managing Nets . |
| File » Save | Save the current Power Analyzer configuration to a Power Analyzer by Keysight document ( *.pdnaK ) |
| File » Save As | Save the current Power Analyzer configuration to a Power Analyzer by Keysight document ( *.pdnaK ) with a new, user-defined name. |
| Tools » Measurement Units » mil | Configure the Power Analyzer to use Imperial (mils) measurement units. |
| Tools » Measurement Units » mm | Configure the Power Analyzer to use metric (mm) measurement units. |
## Power Analyzer Limitations
At this stage, the Power Analyzer by Keysight does not support:
1. Negative voltages.
2. Embedded components (components placed on an internal layer). Learn more about Designing a PCB with Embedded Components .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.