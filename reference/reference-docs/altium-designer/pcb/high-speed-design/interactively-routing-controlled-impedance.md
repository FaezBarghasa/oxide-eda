# Controlled Impedance Routing

_Source: https://www.altium.com/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance_

With increasing device switching speeds, controlled impedance routing has become a hot topic for the digital designer. This page introduces how you can use the Signal Integrity analysis engine to match component impedances and the controlled impedance routing capabilities in the PCB editor.
There is a saying in engineering circles - there are only two kinds of electronics engineers working in digital design: those who have had signal integrity problems and those who will. Not so many years ago, the term signal integrity was one for the specialist, and you only had to deal with it on high-speed designs. However, the device switching speeds in those high-speed designs are no longer special; they are rapidly becoming the norm. As improving integrated circuit technology drives the size of the transistor down, the speeds at which they can switch go up. It is this switching speed that affects the integrity of digital signals.
Thankfully, many potential signal integrity issues can be avoided by following good design principles and implementing the design as a controlled impedance board. Achieving this requires specific design tool capabilities - you need analysis tools that detect nets with potential ringing and reflection issues and board design tools that allow you to achieve the correct routing impedances. The PCB editor in Altium Designer has these capabilities.
This page will help you understand what causes signal integrity issues and if your board will likely suffer from them. It will also discuss the two design approaches you must employ to minimize potential SI issues ­- matching component impedances, and controlled impedance routing.
*Controlled Impedance Routing:* configuring the routing widths and clearances, as well as the material properties and dimensions, to deliver the required routing impedance(s).
## When the Routing Becomes Part of the Circuit
As device switching speeds increase, so too do the demands on the printed circuit board designer and the fabricator. As the length of the signal-switching edge becomes shorter than the length of the PCB trace that carries it, the trace has to be treated as part of the circuit. That trace has an impedance, which is referred to as the *characteristic impedance (Zo)* .
The best way to manage the impact of these additional circuit elements is to design the trace routing so that the characteristic impedance is consistent over the length - a technique called *controlled impedance routing* .
The impedance of the trace routing is defined by the:
Cross-sectional area of the trace - determined from the width, the height (copper thickness), and the slope of the trace edges created during the etching process.
Distance from the trace to the reference plane(s) - the return path of the signal energy is as important as the signal's path. This return path follows the signal path in the adjacent reference plane(s).
Properties of the surrounding materials - the energy in the signal is not contained within the copper of the trace; due to the skin effect, it also travels down the dielectric material surrounding the trace. The permittivity of the dielectric material measures how much the dielectric impacts the flow of that energy.
![The Simbeor impedance calculator calculates the width(s) required to achieve the specified impedance.](../../../../reference-pics/ImpedanceProfile_Single_24_2.webp?VersionId=kqZA2hpbqiVCbS1uFU16WE8OjbgDlmEe) ![](../../../../reference-pics/ImpedanceProfile_Diff_24_2.webp?VersionId=v5I7vTc.lkR2sPPN9R_UGpsb3sdTVjoz)
The Simbeor impedance calculator calculates the width(s) required to achieve the specified impedance.
## Do I Need Controlled Impedance Routing?
Do I need to bother with controlled impedance routing, you ask?
In an ideal situation, all of the energy that comes out of a component output pin would be coupled into the connected track on the PCB, flow through the PCB routing to the load input pin at the other end, and be absorbed by that load. If all the energy is not absorbed by the load, then the leftover energy can be reflected back into the PCB routing, flowing to the source output pin. This reflected energy can interact with the original signal, adding to and subtracting from it (depending on the polarity of the energy), resulting in ringing. If the ringing is large enough, it will affect the integrity of the signal, resulting in unpredictable, erroneous circuit behavior.
So, how do you know if this might occur? If the source pin is able to complete its edge transition before the signal reaches the load pin, the conditions exist for your design to be impacted by reflected energy. A common rule of thumb that is used to determine if SI issues are likely is the "1/3 rise time" rule. This rule states that if the trace is more than 1/3 of a rise time long, reflections (ringing) can occur. If the source pin has a 1 nSec rise time, a route longer than .33 nSec (approximately 2 inches in FR4) must be considered a transmission line, a candidate for signal integrity issues. If your devices have this sort of rise time and you know you will have routing of this sort of length, then you might end up with signal integrity issues on the PCB.
The speed at which the electrical energy can travel along the route is known as the propagation velocity, where:
`Vp` = speed of light / √ dielectric constant
Using:
`Time` = 1/3 * rise time
`eR` = 4 (approximation for FR4)
`C` = 11.811 in/nSec (speed of light, in inches per nanosecond)
√ is the square root symbol
To find the length of route above which the integrity of the signal could become a problem:
`LR = Time * Vp`
`LR = Time * C /` √ `eR`
`LR = .33 * 11.811 / 2`
`LR = 1.95 in`
## How Do I Control the Impedances?
How do you avoid the situation where energy is reflected back and forth between the source and the load? You avoid it by matching the impedances. Impedance matching ensures that all the energy is coupled from the source into the routing and then from the routing into the load. Routing the board with regard to the impedance is referred to as controlled impedance routing or another way of saying it is that a board where impedances have been managed is called a controlled impedance PCB.
There are two distinct elements to achieving impedance matching: the first is matching the components; the second is routing the board to give the required impedance.
## Impedance Matching the Components
You cannot achieve a controlled impedance PCB with routing alone. First, you must check and if necessary, match the impedances of the components.
Ideally, you want to detect nets that could have potential signal integrity issues during the design capture phase so that any additional termination components can be included before the board design process starts. Since output pins are low impedance and input pins are high impedance, it is likely that you will need to add termination components to the design to achieve impedance matching.
You can perform a signal integrity analysis on your design at the schematic capture stage. When you run the **Tools » Signal Integrity** command the *Errors or Warnings* dialog will often appear, indicating that not all components have signal integrity models assigned. The Signal Integrity analysis engine will automatically select default models based on the component designators, click **Continue** to use the defaults or **Model Assignments** to examine and change the models. You can access the *Signal Integrity Model Assignments* dialog anytime, via the **Model Assignments** button in the *Signal Integrity* panel.
The Signal Integrity analysis engine will use defaults for the required impedance and average track length. It will also use default values for the signal stimulus (the properties of the theoretical signal that is injected). These defaults can be configured once the *Signal Integrity* panel has opened using the panel's **Menu button » Setup Options** command. This command opens the *SI Setup Options* dialog ( [show image](../../../../reference-pics/Dlg_Si_SetupOptions.webp) ), where the Supply Nets can also be configured. If the project includes a PCB, it will be checked for layer stack settings, as well as Supply Nets and Signal Stimulus design rules. Note that the Signal Integrity analysis engine requires power planes for the reference planes. It is not able to use a signal layer covered by a polygon.
To access the Signal Integrity analysis engine in Altium Designer, the **Signal Integrity Analysis** system extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
### Analyzing the Design
When the **Tools » Signal Integrity** command is run, the design is analyzed, and any potential problem nets are identified in the *Signal Integrity* panel, as shown below.
![Testing the design for potential signal integrity issues during design capture.](../../../../reference-pics/Pnl_SignalIntegrity_AD18_0.webp?VersionId=Pdw2vTUxYnv6zXgGFcegYzkQE8SInh8x) Testing the design for potential signal integrity issues during design capture.
From the panel, you can perform a reflection analysis on a selected net (or nets). On the left are the analysis results for all nets in the design. Select a net and click the [![Button to add the selected net(s) to the analysis region of the Signal Integrity panel](../../../../reference-pics/Si_AddNet.webp?VersionId=RCkoeGo4Ix7Do9TqFYqms5lM_n01CBGf)](../../../../reference-pics/Si_AddNet.webp?VersionId=RCkoeGo4Ix7Do9TqFYqms5lM_n01CBGf) button (or double-click a net name) to transfer that net to the **Net** field on the right of the panel, where you can perform a detailed analysis of that net, including:
Examining the pins in that net, where you can single-click to cross-probe to that pin on the schematic or double-click to check and configure the model assigned to that pin.
Enable one or more theoretical termination options for that net.
Perform a Reflection Analysis on the net, producing a set of waveforms showing the behavior at each pin in the net.
The panel allows you to experiment with possible termination configurations and values. Note that the **Termination** region of the *Signal Integrity* panel shown in the image above has the **Serial Res** option enabled. The section of the panel below shows a series termination resistor. This is where you define the minimum and maximum theoretical series termination resistance values that will be used for the reflection analysis (disable the **Suggest** checkbox to enter your own values).
### Exploring the Results
When the **Reflection Waveforms** button clicks, an accurate reflection analysis is performed on that net, with the results presented in a new waveform window ( `*.SDF` ).
The waveform window will include:
A Chart for each net being analyzed, click the tabs at the bottom of the window to switch between Charts.
Each Chart will include a Plot for each pin in that net, showing signal behavior at that pin.
The images below show two graphs of the results at the input pin of the net selected in the previous panel image. The first graph is the input pin in the net without termination; the second graph shows six sweeps, one for the original unterminated net, and then five sweeps with the theoretical series termination resistance included at the source pin.
Five passes of the reflection analysis were performed ( **Sweep Steps** option value = `5` ), with the theoretical termination resistor stepping from **Min** = `20` ohms to **Max** = `60` ohms. The five passes (first pass at 20 ohms, last pass at 60 ohms) are listed on the right-hand side of the graph. Clicking on each label highlights that result and displays the theoretical termination resistance value at the bottom right. For this net, a series termination resistance of 40 ohms would produce the graph selected in the image on the right.
[![The graph on the left shows the reflection analysis of a net with potential signal integrity issues; the graph on the right is the same net with a theoretical series termination resistor of approximately 40 ohms added.](../../../../reference-pics/Wfm_Reflection-unterminated_AD18_0.webp?VersionId=JYnK4zTJHUU0Si905YLiFitk6ROfyB5I)](../../../../reference-pics/Wfm_Reflection-unterminated_AD18_0.webp?VersionId=JYnK4zTJHUU0Si905YLiFitk6ROfyB5I) [![Reflection analysis results when the net includes a theoretical series termination resistor, with its value being swept](../../../../reference-pics/Wfm_Reflection-terminated_AD18_0.webp?VersionId=ke1qhF4PHRItOqT2D5E.CLfFU0LLKmDp)](../../../../reference-pics/Wfm_Reflection-terminated_AD18_0.webp?VersionId=ke1qhF4PHRItOqT2D5E.CLfFU0LLKmDp) The graph on the left shows the reflection analysis of a net with potential signal integrity issues; the graph on the right is the same net with a theoretical series termination resistor of approximately 40 ohms added.
To hide a floating panel, press **F4** when the panel is active (the caption bar is colored). Press **F4** to restore the display of the panel.
## What Determines the Routing Impedance?
The second part of achieving a controlled impedance PCB is to route the board so that the tracks have a defined impedance. There are a number of factors that influence the impedance of your signal routing, including the dimensions of the routes and the properties of the materials used to fabricate the PCB.
The PCB editor includes the Simbeor® electromagnetic Signal Integrity engine from [Simberian](https://www.simberian.com/) . Simbeor's model accuracy is validated using advanced algorithms for 3D full wave analysis, benchmarking, and experimental validation. The Simbeor engine supports all modern board structures and materials.
### Simbeor Version
This feature is available when the `PCB.SimbeorVersion` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
The version of Simbeor used in the calculation of delay and impedance can be controlled using the settings included with the `PCB.SimbeorVersion` advanced settings option. Select option '0' to use Simbeor 2020.3 and option '1' for Simbeor 2023.1.
The Simberian site also includes an [extensive library of application notes and papers](https://www.simberian.com/AppNotes.php) published by Simberian's principal developer, Yuriy Shlepnev, as well as papers written in collaboration with other leading industry and academic researchers.
### The Simbeor SFS
Impedances are calculated by the Simbeor SFS, a quasi-Static Field Solver. Simbeor SFS is an advanced quasi-static 2D field solver based on Method of Moments, which has been validated by convergence, comparisons, and measurements. The solver meshes dielectric and conductor boundaries and solves corresponding equations to build frequency-dependent RLGC matrices for the Telegraph equations.
Simbeor SFS is not a full-wave solver as this is not needed to evaluate the impedance, delay, or attenuation in PCB interconnects because of the quasi-TEM nature of the waves propagating there. Such waves can be accurately simulated with RLGC parameters extracted with a quasi-static 2D field solver.
A unique property of the Simbeor SFS solver is that it supports conductor roughness models. Note that it does not support a multi-layered conductor model (plating), and the roughness is common for all conductors. The solver is quasi-static because the solution does not include the high-frequency dispersion that takes place in microstrip lines (higher concentration of fields in a dielectric with higher dielectric constant at high frequencies).
► Learn more about [Simberian electromagnetic signal integrity technology](https://www.simberian.com/)
### Supported PCB Structures
Impedances can be calculated for the following PCB structures:
Microstrip
Symmetrical Stripline
Asymmetrical Stripline
Single and differential coplanar structures
Multiple adjacent dielectric layers with different dielectric properties.
## Configuring the PCB for Controlled Impedance Routing
Controlled Impedance routing is all about configuring the dimensions of the routes and the properties of the board materials to deliver a specific impedance. This is done in the PCB editor's *Layer Stack Manager* . To open the *Layer Stack Manager,* select **Design » Layer Stack Manager** from the main menus. The *Layer Stack Manager* opens in a document editor in the same way as a schematic sheet, the PCB, and other document types do.
The trace width required to deliver a specific impedance is calculated as part of the impedance profile, configured in the **Impedance** tab of the *Layer Stack Manager* .
Based on:
The values of the Target Impedance , Target Tolerance and Roughness that you configure in the Impedance tab, and
the materials settings defined in the Stackup tab, including:
 
 
t
h
e
 
t
h
i
c
k
n
e
s
s
 
o
f
 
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
a
y
e
r
,
 
 
t
h
e
 
t
h
i
c
k
n
e
s
s
 
o
f
 
t
h
e
 
s
u
r
r
o
u
n
d
i
n
g
 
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
s
 
(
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
s
 
f
r
o
m
 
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
l
a
n
e
(
s
)
)
,
 
a
n
d
 
 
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
 
m
a
t
e
r
i
a
l
 
(
p
e
r
m
i
t
t
i
v
i
t
y
 
D
k
 
a
n
d
 
d
i
s
s
i
p
a
t
i
o
n
 
f
a
c
t
o
r
 
D
f
)
.
When these are correctly configured, the impedance calculator has sufficient information to calculate the following:
Trace Width
Calculated Impedance (Z)
Common Mode Impedance (Zcomm)
Impedance Deviation (Z Deviation)
Propagation Delay (Tp)
Inductance per unit length (p.u.l.)
Capacitance per unit length (p.u.l.)
Impedance profiles are calculated in separate threads (when available) to improve calculation speeds.
The calculated values are displayed in the **Transmission Line** section of the *Properties* panel when the **Impedance** tab is selected in the *Layer Stack Manager* , as shown below.
[![A 50Ω](../../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp?VersionId=73ZRSDY6LdPWxqqKGO2ldbAIZeuVl2X_)](../../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp?VersionId=73ZRSDY6LdPWxqqKGO2ldbAIZeuVl2X_) A 50 Ω impedance profile defined for single nets routed on the top layer. Hover the cursor over the image to display the settings for the same profile for layer L3 (image courtesy FEDEVEL Open Source, [www.fedevel.com](https://www.fedevel.com) ).
### Configuring the Layer Stackup
*Main page:* [Defining the Layer Stack](/documentation/altium-designer/pcb/defining-layer-stack)
The copper and dielectric fabrication layers are configured on the **Stackup** tab of the *Layer Stack Manager* .
Layers are added, removed, and configured in this tab. For a rigid-flex design, layers are also enabled and disabled in this tab.
The properties of the currently selected layer can be edited directly in the grid or in the Properties panel. Click the ![Panels button, click to show or hide a workspace panel](../../../../reference-pics/Btn_Panels.webp?VersionId=5AFegbOb3H8hi9D54OsLyEI.8XSmeE2J) button at the bottom of the design space to enable the panel.
Right-click in the layer grid or use the Edit » Add Layer commands to add a layer. Adding a copper layer will also add a dielectric layer when an existing adjacent layer is also a copper layer.
If the Stack Symmetry option is enabled in the Board section of the Properties panel, layers are added in matching pairs centered around the mid-dielectric layer.
The layer Material can either be typed into the selected Material cell or selected in the Select Material dialog; click the ellipsis button ( ![Ellipsis button, click to select a suitable material from the Select Material dialog](../../../../reference-pics/Ellipsis_LSM.webp?VersionId=bGQN5.lxx5atQl64q1d7ed7GkPXtHePC) ) to open it.
A surface finish can be added to a copper layer. Use the Add Layer sub-menu to add a Surface Finish layer to the currently selected copper layer, then click the ellipsis button for the new surface finish layer to select the finish type.
The selected layer can be moved up or down within the layers of the same type using either the right-click or Edit menus.
The Board region of the Properties panel includes options to enforce Stack Symmetry and Library Compliance . More on these below.
The Board region of the Properties panel displays a summary of the currently selected stack (or substack for a multi-stack rigid/flex design).
#### Layer Stack Considerations
A fundamental requirement for controlling the impedance is to include a signal return path below each signal path. The Simbeor SI engine supports both plane layers and signal layers covered by a polygon. These return-path layers should be distributed through the board stackup. Ideally, they are arranged so that at least one return-path layer is adjacent to each signal layer carrying controlled impedance routing. The adjacent return-path layer provides the signal return path and for reasons that will not be covered here, does so regardless of the DC voltage distributed by that plane.
The return path current flowing through the plane will attempt to follow the same physical path as the route on the signal layer, so it is important to avoid introducing discontinuities, such as a split or cutout in the return-path layer underneath any critical signal routing.
As well as selecting a suitable order for signal and plane layers, you also need to define the material properties of each layer, including:
Copper thickness
Dielectric thickness
Dielectric constant
These values and the routing width all contribute to the final impedance. Achieving the required impedance then becomes a process of tuning all these values. Remember that possible copper and dielectric thickness values may also be limited, determined by the materials available from your PCB fabricator.
► Learn more about [possible layer stackups](/documentation/altium-designer/pcb/high-speed-design#possible-layer-stackups)
### Defining the Impedance Profiles
The Simbeor engine is built into the PCB editor's *Layer Stack Manager* ( **Design » Layer Stack Manager** ). To configure the layer stack for controlled impedance routing, switch to the *Layer Stack Manager's* **Impedance** tab where you can add and configure an impedance profile.
[![A 50Ω impedance profile defined for individual nets routed on the top layer. Hover the cursor over the image to display the settings for the same profile for layer L3.](../../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp?VersionId=73ZRSDY6LdPWxqqKGO2ldbAIZeuVl2X_)](../../../../reference-pics/ImpedanceProfile_Single_Top_AD20_1.webp?VersionId=73ZRSDY6LdPWxqqKGO2ldbAIZeuVl2X_) A 50Ω impedance profile defined for individual nets routed on the top layer. Hover the cursor over the image to display the settings for the same profile for layer L3.
Notes on creating and configuring an Impedance Profile:
1. In the Layer Stack Manager switch to the Impedance tab, as shown above.
2. Click the ![Add Impedance Profile button, appears when there are no impedance profiles defined](../../../../reference-pics/Btn_AddImpedanceProfile.webp?VersionId=BrppXPLGheq9r1bD2aN8lsSKwqhFGSPJ) button (or the ![Plus button, click to add an additional impedance profile](../../../../reference-pics/Btn_Plus.webp?VersionId=3Dhog0qPlDQWmxbDLvUqCITTBjXKfmbe) button if a profile is already defined) to add a new profile.
3. Define the required impedance Type , Target Impedance , and Target Tolerance in the Properties panel. The Description is optional, it will be displayed wherever the Impedance Profile name is displayed.
4. The grid of layers is divided into 2 regions; the layers in the stackup are displayed on the left, then for each signal layer in the stackup, there is a layer displayed in the Impedance Profile region on the right. Use the layer checkbox in the Profile region to enable impedance calculation for that layer. Using the image above as an example and referring to the layer number shown in the left-most column, layers L1 , L3 , L10 and L12 have their layer checkbox ticked, enabling them for impedance calculations.
5. When you click on an enabled layer in the Profile region, all layers in the layer stack will fade except those being used to calculate the impedance for that selected signal layer (as shown in the image above). Edit that layer's reference layer(s) in the Impedance Profile region's Top Ref and Bottom Ref columns. Note that reference layer(s) can have a layer Type of either Plane or Signal . For example, in the image above, layer L10 in the stackup is enabled for impedance calculations, with the Top Ref set to 9-L9 , which is a Plane layer, and the Bottom Re f set to 11-L11 , which is a Signal layer. The software assumes that if a signal layer is being used as a reference plane, it contains a continuous plane of copper connected to a power or ground net.
6. Enable the Impedance Profile checkbox for each other layer that will carry routing at this impedance and configure the reference plane(s). Hover the cursor over the image above to display the S50 Impedance Profile for layer L3.
7. If the calculated routing trace width is a value that cannot be ordered, you can tune the width and gap settings .
### Tuning the Width and Gap Settings
The software calculates the Trace Width from the target impedance and tolerance. It is not uncommon that the calculated trace width will be a value that cannot be ordered, for example, 0.0683mm. The fabricator will advise what material thicknesses are available and what precision they can achieve for trace widths. Then, it becomes a process of starting at the desired values and then testing the impact on the calculated impedance values when the dimensions are adjusted to what is available.
To support this process of testing and tuning the settings, the impedance calculators support forward and reverse impedance calculations. The default mode is forward (enter the impedance, the software calculates the width). The ![](../../../../reference-pics/Btn_FixedFunction.webp?VersionId=_cx7mNDpX1kBAMdtLfUgFuFQIXvzq6fM) icon indicates the calculated variable.
![A Target Impedance of 50Ω](../../../../reference-pics/ImpedanceProfile_Single_Mid_Forward_AD20_1.webp?VersionId=g6CkGS.lG1cE471aJVFdDORimaIovWI0) ![](../../../../reference-pics/ImpedanceProfile_Single_Mid_Reverse_AD20_1.webp?VersionId=EDY_FXCAim__6ktz3e5PJgGlFbvB7Jfe) A Target Impedance of 50 Ω gives a forward calculated width (W1) of 94.6µm. The image on the right shows the reverse calculation when the width (W1) is set to 95µm.
To reverse the calculation and explore different trace widths for the selected layer, type in the new **Width (W1)** value and press Enter on the keyboard. The calculated values will update to reflect the impact of changing to that width. Click the ![](../../../../reference-pics/Btn_FixedFunction.webp?VersionId=_cx7mNDpX1kBAMdtLfUgFuFQIXvzq6fM) button to return the calculator to forward calculation mode. Entering a new value into **Width (W2)** will change the **Etch** value.
To explore the differential pair transmission line results, nominate the calculated variable - either the **Trace Width** or **Trace Gap** - by clicking the appropriate ![](../../../../reference-pics/Btn_FixedFunction.webp?VersionId=_cx7mNDpX1kBAMdtLfUgFuFQIXvzq6fM) button. Edit the other variable to change the **Target Impedance** , or alternatively change the **Target Impedance** to explore the impact on the other variable.
Press **Enter** on the keyboard to apply a value typed into a field in the panel.
### Etch Factor
The signal traces on a PCB are fabricated by etching away unwanted copper. Because the etchant starts etching away the copper at the surface, this copper spends more time in contact with the etchant. The result is the finished edges of the trace will have a slope, reducing the cross-sectional area of the finished trace, as shown in the image below.
The area of trace-edge copper lost (on both edges) during etching = `X * Y`
The amount of slope is referred to as the Etch Factor, where:
`Etch Factor = Y/X`
If `Y = X` , then the `Etch Factor = 1`
[![](../../../../reference-pics/EtchFactor_96dpi.webp?VersionId=P5EWVkAD7A.UMZCfZz_x7sNqW24sjqZM)](../../../../reference-pics/EtchFactor_96dpi.webp?VersionId=P5EWVkAD7A.UMZCfZz_x7sNqW24sjqZM)
Referring to the image shown in the *Properties* panel:
![Hover the cursor over the ? to show the formula.](../../../../reference-pics/EtchFactor_Calculation_AD20_1.webp?VersionId=VemYM3NMZPUrieFFExGP384N_0zqxvKF) Hover the cursor over the ? to show the formula.
The standard definition for Etch Factor is to specify it as the ratio of `trace thickness / amount of over-etching` . This gives the following formula:
**Etch Factor** `= T/[0.5(W1-W2)]`
The downside of this approach is that to specify no over-etching (meaning the trace edges are vertical), you would have to enter a value of `inf` (infinite) for the etch factor. To simplify specifying the amount of etch, the formula has been inverted so a value of `0` (zero) can be entered to indicate there is no over-etching.
**Etch** = `[0.5(W1-W2)]/T`
To exclude the Etch Factor from the calculations (specify there is no slope created along the trace edge), set the value to 0 (zero) . The inverse value is used for the Etch Factor to simplify configuring for no etch.
Consult the board fabricator for information about the Etch Factor created by their processes.
#### Copper orientation
Another fabrication detail that contributes to the etch factor is the orientation of the copper. PCB traces are formed by etching away unwanted copper from a continuous sheet of copper laminated onto a dielectric substrate. The copper orientation defines the direction the copper projects away from that substrate. You can also think of it as the direction the copper is etched from, either above or below.
![Click the Trace Inverted checkbox to toggle the Copper Orientation from Above to Below.](../../../../reference-pics/CopperOrientation_AD20_1.webp?VersionId=j9m66WcmqryM5_S8O0FWe5Lh0.oRAvq6) ![](../../../../reference-pics/CopperOrientation_Inv_AD20_1.webp?VersionId=NBntoMtXofkm3NEXwHoHxU7Cdb70LZrR) Click the Trace Inverted checkbox to toggle the Copper Orientation from Above to Below.
The Copper Orientation can be edited in the *Properties* panel: in the **Transmission line** section (Impedance tab active), or in the **Layer** section (Stackup tab active). It can also be edited in the Layer Stack Manager grid if the **Copper Orientation** column is currently being displayed in the Grid.
Copper layers also include an **Orientation** option. This field defines on which side of that copper layer the components are mounted. Configure this when a rigid-flex design has an internal/flex layer with components mounted on it or when the design uses embedded components to indicate the direction the component is oriented relative to that copper layer.
► Learn more about [Defining and Configuring the Rigid-Flex Substacks](/documentation/altium-designer/pcb/defining-layer-stack#defining-and-configuring-the-rigid-flex-substacks)
► Learn more about [Embedded Components](/documentation/altium-designer/pcb/embedded-components)
### Conductor Surface Roughness
The surface of each copper layer in a printed circuit board has a degree of roughness. During PCB fabrication, the surface of copper layers is treated to increase the roughness to improve the adhesion between the copper and dielectric layers. This surface roughness becomes a significant contributor to conductor impedance at switching speeds above 10 GB/s. Through extensive research and analysis, industry experts have concluded that the surface roughness can be modeled by a roughness correction coefficient derived from **Surface Roughness** and **Roughness Factor** values.
**Roughness** settings are available in the **Layer Stack Manager** mode of the *Properties* panel. These parameters are used only for conductive layers.
[![Surface roughness is included in the calculation of the characteristic impedance.](../../../../reference-pics/LSM_Roughness_AD20_1.webp?VersionId=AwNj842rBGKTlSXo_dHGdNRFJmorOIF5)](../../../../reference-pics/LSM_Roughness_AD20_1.webp?VersionId=AwNj842rBGKTlSXo_dHGdNRFJmorOIF5) Surface roughness is included in the calculation of the characteristic impedance.
Roughness:
**Model Type** - preferred model for calculating the impact of surface roughness (refer to the articles below for more information on the various models). Applies to all copper layers in the substack.
**Surface Roughness** - value of the surface roughness (available from your fabricator). Enter a value ​between 0 to 10µm, default is 0.1µm
**Roughness Factor** - characterizes the expected maximal increase in conductor losses due to the roughness effect. Enter a value between 1 and 100; the default is 2.
#### Further reading
Practical methodology for analyzing the effect of conductor roughness on signal losses and dispersion in interconnects : Y. Shlepnev, C. Nwachukwu, DesignCon2012 .
Unified approach to interconnect conductor surface roughness modeling : Y. Shlepnev, 2017 IEEE 26th Conference on Electrical Performance of Electronic Packaging and Systems (EPEPS2017)
### Support for Coplanar Transmission Line Structures
The impedance calculator in the *Layer Stack Manager* supports single and differential coplanar structures. Create a new impedance profile, then select `Single-Coplanar` or `Differential-Coplanar` from the Impedance Profile **Type** drop-down list.
[![](../../../../reference-pics/LSM_DiffCoplanar_24_2.webp?VersionId=1eKtoJcP.Tv6iDi.Z408IxckrvVWcI4t)](../../../../reference-pics/LSM_DiffCoplanar_24_2.webp?VersionId=1eKtoJcP.Tv6iDi.Z408IxckrvVWcI4t)
Working with coplanar structures:
As with the standard single and differential impedances, values for each variable are automatically calculated based on the user-defined Target Impedance and Target Tolerance and the physical properties of the board layers. These automatically calculated values can be adjusted by entering new values into the edit boxes of the Layer Stack Manager mode of the Properties panel.
To target the signal nets you want to be routed with a coplanar structure, configure a Routing Width (or Differential Pairs Routing ) design rule with the Use Impedance Profile option enabled and the required Coplanar Impedance Profile selected.
Coplanar structures require a reference plane on both sides of the signal route; this can be created by a polygon you place or if stitching vias are added, by the Add Shielding to Net command (more info below). If you place a polygon, the separation between this polygon and the signal route is defined by the Clearance (S) value determined by the Simbeor impedance calculator (displayed in the Properties panel, shown in the images above and below). Configure a Clearance design rule to control the clearance between the reference polygon and the signal route ( show image ).
It is common practice to include a via fence along each side of the signal trace when the coplanar structure is grounded. Use the Tools » Via Stitching/Shielding » Add Shielding to Net command in the PCB editor to do this. As well as placing vias, by enabling the Add shielding copper option this command can also place a polygon around the signal routing to cover the via fence, as shown in the image on the right below. ► Learn more about Via Shielding
[![The impedance calculator determines the signal properties and clearances (first image), use that clearance in the via shielding Distance setting.](../../../../reference-pics/LSM_CoplanarSettings_AD20_1.webp?VersionId=DLbK3urYl953P8YmMLHVsZc5Ccw1eO5Z)](../../../../reference-pics/LSM_CoplanarSettings_AD20_1.webp?VersionId=DLbK3urYl953P8YmMLHVsZc5Ccw1eO5Z) [![](../../../../reference-pics/CoplanarViaShield.webp?VersionId=nfM6R1tHKfpJpBUY8glrTJbpIwM7shUe)](../../../../reference-pics/CoplanarViaShield.webp?VersionId=nfM6R1tHKfpJpBUY8glrTJbpIwM7shUe) The impedance calculator determines the signal properties and clearances (first image), use that clearance in the via shielding Distance setting.
### Selecting the Layer Material
In a controlled impedance design, selecting the materials used in the layer stackup is very important.
For example, the most common material for fabricating PCBs is glass fiber (fiberglass) reinforced epoxy resin, with copper foil bonded onto each side. The tightness of the weave of the glass fiber fabric affects the value and consistency of the dielectric constant Dk (permittivity) and Loss Tangent Df. Surrounding the woven glass fabric is resin - the percentage of resin used is also important in the performance of the material.
There is a large range of glass fiber weaves available. To help ensure the predictability and performance of the glass fiber-based materials used in PCB fabrication, the [IPC](https://www.ipc.org/) has a standard for weaves:
`IPC standard IPC-4412B : Specification for Finished Fabric Woven from "E" Glass for Printed Boards`
The weave numbers detailed in the standard are the Constructions values displayed in the Altium Material Library dialog.
If the layer structure is symmetrical enable the Stack Symmetry option in the Board section of the Properties panel. Each time you add a layer, a partner layer is automatically added in the other half of the stackup.
#### The Material Library
As the designer, you can either edit the material properties directly in the *Layer Stack Manager* or select materials from the *Altium Material Library* .
The entire library can be viewed (and added to) in the [Altium Material Library dialog](/documentation/altium-designer/pcb/defining-layer-stack#materials_library_and_library_compliance) ( **Tools » Material Library** ).
![](../../../../reference-pics/Dlg_AltiumMaterialLibrary_AD20_0.webp?VersionId=AL2PmOreBOaXJnthtJWroy0xoDajZv.A)
The materials are organized into usage categories, accessed through a tree structure on the left of the dialog. Below this level, each usage category is broken into functional categories, such as *Conductive layer material* , *Dielectric layer material,* and *Surface Layer Material i* n the *PCB layer material* category.
#### Adding, Saving and Loading Material
New material can be added to the library when a specific material category is selected in the tree. Materials defined in an external material library can be loaded ( **Load** button), and user-defined material that has been added in the *Altium Material Library* dialog can also be saved to a user library ( **Save** button). Only user-defined material is saved.
#### Adding Custom Properties to Material
Custom properties can be added to material detailed in the library (default and user-defined material). To add a custom property, first select the correct node in the tree on the left to define the material(s) it is to be added to, then click the ![](../../../../reference-pics/Icon_Gear.webp?VersionId=0gcJT3Eb.cuwGxtPqxwGBMvGS66qUNG_) button to open the *Material Library Settings* dialog.
[![](../../../../reference-pics/Dlg_MaterialLibrarySettings_AD20_0.webp?VersionId=FnwQGLzikHVF11IHwRUto7GQcDCCDDwN)](../../../../reference-pics/Dlg_MaterialLibrarySettings_AD20_0.webp?VersionId=FnwQGLzikHVF11IHwRUto7GQcDCCDDwN)
The required value can then be added to the selected material in the *Altium Material Library* dialog; select the row and click the **Edit** button.
#### Dielectric Material Behavior
The Dk/Df of PCB dielectrics are frequency dependent - for composite dielectrics Dk decreases with frequency while Df increases slightly (due to the relaxation-type of atomic polarization in such dielectrics).
The dispersion over frequency can be described with a multi-pole Debye model - which requires multiple frequency points to build. For PCB dielectrics, a simpler pole-continuous model called Djordjevic-Sarkar or the Wideband Debye model has been developed. The model is analytical and causal and can be built with measurement of Dk/Df at just one frequency point - a much simpler but still accurate approach (for more information refer to the *Material World tutorial #2016_01* in the [Simberian Technical Presentations Library](https://www.simberian.com/TechnicalPresentations.php) ).
The *Layer Stack Manager's* impedance calculator uses the Wideband Debye model, with a default frequency value of 1 GHz. If a different frequency is required, pick the Dk/Df values from one frequency point from 1 to 10 GHz from the laminate specs and then use the characteristic impedance value computed at 1 GHz.
All calculations use a default frequency of 1 GHz.
If Df is undefined, the default value of zero is used.
### Properties Panel
When the **Impedance** tab of the Layer Stack document is active, the *Properties* panel allows you to configure the Impedance Profile requirements. The required Impedance Profile can then be selected in the Routing Width or Differential Pairs Routing design rules.
[![](../../../../reference-pics/LSM_ImpedanceProfile_AD20_1.webp?VersionId=z886X0fNtc_47Jlk6BABRNyneWkd93fO)](../../../../reference-pics/LSM_ImpedanceProfile_AD20_1.webp?VersionId=z886X0fNtc_47Jlk6BABRNyneWkd93fO)
Impedance Profile
 
 
D
e
s
c
r
i
p
t
i
o
n
 
–
 
e
n
t
e
r
 
a
 
m
e
a
n
i
n
g
f
u
l
 
d
e
s
c
r
i
p
t
i
o
n
.
 
T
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
 
o
p
t
i
o
n
a
l
 
a
n
d
 
w
i
l
l
 
b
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
 
w
h
e
r
e
v
e
r
 
t
h
e
 
I
m
p
e
d
a
n
c
e
 
P
r
o
f
i
l
e
 
n
a
m
e
 
i
s
 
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
 
 
T
y
p
e
 
–
 
u
s
e
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
t
o
 
c
h
o
o
s
e
 
t
h
e
 
i
m
p
e
d
a
n
c
e
 
t
y
p
e
.
 
C
h
o
i
c
e
s
 
a
r
e
 
S
i
n
g
l
e
 
,
 
D
i
f
f
e
r
e
n
t
i
a
l
 
,
 
S
i
n
g
l
e
-
C
o
p
l
a
n
a
r
 
,
 
a
n
d
 
D
i
f
f
e
r
e
n
t
i
a
l
-
C
o
p
l
a
n
a
r
 
.
When working with coplanar structured impedances and the standard single/differential impedances, values for each variable are automatically calculated based on the user-defined
Target Impedance
and
Target Tolerance
and the physical properties of the board layers. These automatically calculated values can be adjusted by entering new values into the edit boxes of the
Layer Stack Manager
mode of the
Properties
panel.
Target Impedance – enter the impedance you want to achieve.
Target Tolerance – enter the tolerance you want to achieve. You should consult with the fabricator to find a realistic value for tolerance that the fabricator can deliver.
Transmission Line
 
 
T
r
a
c
e
 
i
n
v
e
r
t
e
d
 
–
 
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
 
i
n
v
e
r
t
 
t
h
e
 
t
r
a
c
e
,
 
a
s
 
d
e
m
o
n
s
t
r
a
t
e
d
 
i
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
 
t
h
e
 
s
a
m
e
 
a
s
 
t
h
e
 
C
o
p
p
e
r
 
O
r
i
e
n
t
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
 
d
i
s
p
l
a
y
e
d
 
w
h
e
n
 
t
h
e
 
S
t
a
c
k
u
p
 
t
a
b
 
i
s
 
a
c
t
i
v
e
 
a
n
d
 
d
e
f
i
n
e
s
 
t
h
e
 
d
i
r
e
c
t
i
o
n
 
i
n
 
w
h
i
c
h
 
t
h
e
 
c
o
p
p
e
r
 
i
s
 
l
a
m
i
n
a
t
e
d
 
o
n
t
o
 
t
h
e
 
c
o
r
e
.
 
T
h
e
 
c
o
p
p
e
r
 
o
r
i
e
n
t
a
t
i
o
n
 
d
e
f
i
n
e
s
 
t
h
e
 
d
i
r
e
c
t
i
o
n
 
t
h
e
 
c
o
p
p
e
r
 
p
r
o
j
e
c
t
s
 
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
a
t
 
s
u
b
s
t
r
a
t
e
.
 
Y
o
u
 
c
a
n
 
a
l
s
o
 
t
h
i
n
k
 
o
f
 
i
t
 
a
s
 
t
h
e
 
d
i
r
e
c
t
i
o
n
 
t
h
e
 
c
o
p
p
e
r
 
i
s
 
e
t
c
h
e
d
 
f
r
o
m
,
 
e
i
t
h
e
r
 
a
b
o
v
e
 
o
r
 
b
e
l
o
w
.
 
 
E
t
c
h
 
–
 
t
h
e
 
E
t
c
h
 
F
a
c
t
o
r
 
i
s
 
=
 
T
/
[
(
W
1
-
W
2
)
/
2
]
 
,
 
w
h
i
c
h
 
r
e
d
u
c
e
s
 
t
h
e
 
t
o
t
a
l
 
c
r
o
s
s
-
s
e
c
t
i
o
n
 
a
r
e
a
 
o
f
 
t
h
e
 
t
r
a
c
e
 
b
y
 
t
h
e
 
t
h
i
c
k
n
e
s
s
 
o
f
 
t
h
e
 
c
o
p
p
e
r
 
s
q
u
a
r
e
d
.
 
C
o
n
s
u
l
t
 
t
h
e
 
b
o
a
r
d
 
f
a
b
r
i
c
a
t
o
r
 
f
o
r
 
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
 
E
t
c
h
 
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
i
r
 
p
r
o
c
e
s
s
e
s
.
To exclude the
Etch
from the calculations (i.e., assume there is no slope created along the trace edge), set the value to 0.
Width (W1) / (W2) – W1 is the width of the trace you route, W2 is the width of the upper surface of that trace once it has been etched, with the Etch factor applied. There is a forward/reverse calculation feature available for trace width. The default is for the width to be calculated based on the Target Impedance you entered (forward calculation). That width may be a value that the fabricator may not be able to deliver, such as 5.978, and they will want a more sensible value, such as 6.0. You can enter 6.0 into the Width field and press Enter on the keyboard to recalculate the calculated values ( Impedance , Deviation , etc.). The button turns gray (becomes inactive) and you are now in reverse calculation mode. If you click the button to make it active, you are again in forward mode, and the Width (W1) will revert to the calculated value. This feature lets you explore realistic fabricate-able width options. Manually entering a value for W2 will update the etch factor to suit.
Impedance – the software calculates the impedance based on the properties of the materials used to make the board (copper, core and prepreg) and the cross-sectional area of the trace (determined by the width, thickness and etch factor of the trace).
Deviation – this is a measure of the difference between what you wanted (target impedance) and what you got (calculated impedance). The software calculates the impedance deviation (what you will actually get based on the material and dimensions entered) based on the properties of the materials used to make the board (copper, core and prepreg) and the cross-sectional area of the trace (determined by the width, thickness and etch factor of the trace).
Delay – this is the amount of time it takes for the signal to travel from the sender to the receiver.
Inductance – the impedance calculator uses the Impedance value to calculate the inductance per unit length.
Capacitance – the impedance calculator uses the Impedance value to calculate the capacitance per unit length.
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
 
 
L
i
b
r
a
r
y
 
C
o
m
p
l
i
a
n
c
e
 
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
 
t
h
a
t
 
h
a
s
 
b
e
e
n
 
s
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
 
M
a
t
e
r
i
a
l
 
L
i
b
r
a
r
y
,
 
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
 
a
r
e
 
c
h
e
c
k
e
d
 
a
g
a
i
n
s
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
 
o
f
 
t
h
a
t
 
m
a
t
e
r
i
a
l
 
d
e
f
i
n
i
t
i
o
n
 
i
n
 
t
h
e
 
l
i
b
r
a
r
y
.
When
Stack Symmetry
is enabled:
– An edit action applied to a layer property is automatically applied to the symmetrical partner layer.
– Adding layers will automatically add matching symmetrical partner layers.
Substack – this information is for the currently selected substack (layers, dielectric, thicknesses, etc.). As you switch from one substack to another, this information will update accordingly (for the currently selected substack).
The
Substack
region will only be available if the
Rigid/Flex
option is enabled in the
Features
drop-down.
> Stack Name – enter a meaningful substack name. This field is useful when the X/Y stackup region is being assigned a layer substack.
> Is Flex – enable if the substack is flex.
> Layers – the total number of layers.
> Dielectrics – the total number of dielectrics.
> Conductive Thickness – the thickness of conductive layer(s). Copper signal layers are referred to as conductive layers.
> Dielectric Thickness – the thickness of dielectric layer(s).
> Total Thickness – the total thickness of the board.
Other
Roughness – shows the roughness of conductive layers.
 
 
M
o
d
e
l
 
T
y
p
e
 
–
 
p
r
e
f
e
r
r
e
d
 
m
o
d
e
l
 
f
o
r
 
c
a
l
c
u
l
a
t
i
n
g
 
t
h
e
 
i
m
p
a
c
t
 
o
f
 
s
u
r
f
a
c
e
 
r
o
u
g
h
n
e
s
s
 
(
r
e
f
e
r
 
t
o
 
t
h
e
 
a
r
t
i
c
l
e
s
 
b
e
l
o
w
 
f
o
r
 
m
o
r
e
 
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
 
o
n
 
t
h
e
 
v
a
r
i
o
u
s
 
m
o
d
e
l
s
)
.
 
A
p
p
l
i
e
s
 
t
o
 
a
l
l
 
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
s
 
i
n
 
t
h
e
 
s
t
a
c
k
 
(
s
h
o
u
l
d
 
i
t
 
b
e
 
t
h
e
 
s
u
b
s
t
a
c
k
?
)
.
 
 
S
u
r
f
a
c
e
 
R
o
u
g
h
n
e
s
s
 
–
 
v
a
l
u
e
 
o
f
 
t
h
e
 
s
u
r
f
a
c
e
 
r
o
u
g
h
n
e
s
s
 
(
a
v
a
i
l
a
b
l
e
 
f
r
o
m
 
y
o
u
r
 
f
a
b
r
i
c
a
t
o
r
)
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
 
​
b
e
t
w
e
e
n
 
0
 
t
o
 
1
0
µ
m
,
 
d
e
f
a
u
l
t
 
i
s
 
0
.
1
µ
m
 
 
R
o
u
g
h
n
e
s
s
 
F
a
c
t
o
r
 
–
 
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
z
e
s
 
t
h
e
 
e
x
p
e
c
t
e
d
 
m
a
x
i
m
a
l
 
i
n
c
r
e
a
s
e
 
i
n
 
c
o
n
d
u
c
t
o
r
 
l
o
s
s
e
s
 
d
u
e
 
t
o
 
t
h
e
 
r
o
u
g
h
n
e
s
s
 
e
f
f
e
c
t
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
 
b
e
t
w
e
e
n
 
1
 
a
n
d
 
1
0
0
;
 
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
 
i
s
 
2
.
## Configuring the Design Rules
The routing impedance is determined by the width and height of the route and the properties of the surrounding dielectric materials. Based on the material properties defined in the *Layer Stack Manager* , the required routing widths are calculated when each impedance profile is created. Depending on the material properties, the width may change as the routing layer changes. This requirement changes widths as you change routing layers is automatically managed by the applicable routing design rule configured in the [PCB Rules and Constraints Editor](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) ( **Design » Rules** ).
For most board designs, a specific set of nets will be routed with a controlled impedance. A common approach is to create a net class or differential pair class that includes these nets and then create a routing rule that targets this class, as shown in the images below.
Normally, you manually define the **Min** , **Max** , and **Preferred Widths** , either in the upper constraint settings to apply them to all layers or individually for each layer in the layer grid. For controlled impedance routing, you enable the **Use Impedance Profile** option instead, then select the required Impedance Profile from the drop-down. When this is done, the **Constraints** region of the rule will change. The first thing you will notice is that the available layers region will no longer show all signal layers on the board. It will now only show the layers enabled in the selected Impedance Profile. The **Preferred Width** values (and diff pair gap) will update to reflect the widths (and gaps) calculated for each layer. These Preferred values cannot be edited but the **Min** and **Max** values can. Set these to suitable smaller/larger values. The nets can then be interactively routed in the usual way.
When an Impedance Profile is applied, all other signal layers are removed from the design rule constraint, as it is assumed that the targeted nets will only be routed on those layers.
The Preferred Width is locked to the values calculated in the Impedance Profile, the Min Width and Max Width values can still be user-defined.
If the dimensions are set to metric, the Min Width and Max Width settings may need to be made slightly smaller/larger to avoid false design rule violations caused by rounding errors.
### Routing Width Design Rule
For single-sided nets, the routing width is defined by the [Routing Width](/documentation/altium-designer/pcb/design-rule-types/routing#width) design rule.
![When you choose to Use an Impedance Profile, the available layers and Preferred Widths are controlled by the selected profile.](../../../../reference-pics/Rule_RoutingWidthImpProfile_AD20_0.webp?VersionId=4LT1_3gbQRjm52HmuAWXV7XtWFgIVaLp) When you choose to Use an Impedance Profile, the available layers and Preferred Widths are controlled by the selected profile.
### Differential Pairs Routing Design Rule
The routing of differential pairs is controlled by the [Differential Pair Routing](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing) design rule.
![For a differential pair, the available layers, the Preferred Width and the Preferred Gap are controlled by the selected profile.](../../../../reference-pics/Rule_DifferentialPairRouting_ImpProfile_AD20_0.webp?VersionId=Stn4Q7OYq0Zajfn96JUlrUWyhcXvAGph) For a differential pair, the available layers, the Preferred Width and the Preferred Gap are controlled by the selected profile.
► Learn more about [Differential Pair Routing](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing)
### Return Path Design Rule
Breaks or necks in the return path can be detected by the [Return Path design rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#return_path) . The Return Path design rule checks for a continuous signal return path on the designated reference layer(s) above or below the signal(s) targeted by the rule. The return path can be created from fills, regions, and polygon pours placed on the reference signal layer or a plane layer.
The return path layers are the reference layers defined in the **Impedance Profile** selected in the **Return Path** design rule. These layers are checked to ensure the specified **Minimum Gap** (width beyond the signal edge) exists along the signal's path. Add a new **Return Path** design rule in the **High Speed** rule category.
![The return path layers are defined in the selected Impedance Profile, and the path width (beyond the signal edge) is defined by the Minimum Gap.](../../../../reference-pics/DesignRule_ReturnPath.webp?VersionId=HHOUf4c3G.02aU0DJLmoBkGsa0xDyOQq) The return path layers are defined in the selected **Impedance Profile** , and the path width (beyond the signal edge) is defined by the **Minimum Gap** .
The image below shows return path errors detected for the signal, `NetX` with a **Minimum Gap** setting of `0.1mm` . It can be easier to locate Return Path errors by configuring the **DRC Violation Display Style** to show Violation Details but not the Violation Overlay ( [show image](../../../../reference-pics/Prefs_ViolationDisplay_Details.webp) ) in the [*Preferences* dialog](/documentation/altium-designer/preferences/pcb-editor#drc_violations_display) . Doing this highlights the exact locations where the rule has failed rather than the entire object(s) in violation.
![](../../../../reference-pics/ReturnPath_Example.webp?VersionId=Cpk1T.a33X.pfaCD3YOnnHH4S5imXruZ)
To avoid detecting small errors, such as the section highlighted in the diagonal track segment in the image above, configure the **PCB.Rules.ReturnPathIgnoreArea** setting in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . The default is to ignore areas `< 10 sq mils` .
► Learn more about [High Speed Design in Altium Designer](/documentation/altium-designer/pcb/high-speed-design)
## Routing Nets at the Required Impedance
As you route the board and change layers, the software will automatically adjust the track width to the size needed to achieve the specified impedance. This interactive controlled impedance routing greatly simplifies the task of designing a controlled impedance PCB.
Neither the Simbeor impedance calculator integrated into the *Layer Stack Manager* nor the Signal Integrity Analysis engine include vias in their calculations. Learn more about [Defining the Via Types](/documentation/altium-designer/pcb/blind-buried-micro-vias) .
## Length Tuning the Routes
Two of the core challenges with routing a high-speed design are controlling the impedance of the routes and matching the lengths of critical nets. Impedance-controlled routing ensures that the signal that leaves an output pin is correctly received by the target input pins. Matching the route lengths ensures that timing-critical signals arrive at their target pins at the same time. Tuning and matching route lengths is also an essential ingredient of differential pair routing.
[![Accordion patterns have been added to the routing to ensure that the differential pairs have matched lengths.](../../../../reference-pics/LengthTuning_AD20_0.webp?VersionId=XQVmahf0b3O21PU4hTVZCJSXQgnZmDAk)](../../../../reference-pics/LengthTuning_AD20_0.webp?VersionId=XQVmahf0b3O21PU4hTVZCJSXQgnZmDAk) Accordion patterns have been added to the routing to ensure that the differential pairs have matched lengths.
The **Interactive Length Tuning** and **Interactive Diff Pair Length Tuning** commands ( **Route** menu) provide a dynamic means of optimizing and controlling net or differential pair lengths by allowing variable amplitude wave patterns (accordions) to be inserted according to the available space, rules and obstacles in your design.
► Learn more about [Length Tuning](/documentation/altium-designer/pcb/high-speed-design/length-tuning)
## Testing the Signal Integrity of the Routed Board
In the same way that you tested the nets during design capture using an assumed routing length and routing impedance, once the routing is complete, you should repeat this process on the board to check for potential impedance mismatches and reflection issues. Launch the **Signal Integrity** command from the PCB editor **Tools** menu. Since the PCB is part of the project, the material properties and dimensions defined in the *Layer Stack Manager* and the actual widths of the routes on the board will be used to calculate the impedances used for the signal integrity tests.
## Achieving the Specified Impedances
Beyond the iterative dimension tuning process that you go through to achieve the correct impedances, there are other factors that influence the final impedance that will be achieved on your fabricated PCB. These include the consistency and stability of the dielectric material used in the PCB and also the consistency and quality of the etching process. If you require a controlled impedance PCB, you should discuss this with your PCB fabricator. Some fabricators can advise on track geometries if you supply them with your preferred stackup. Many will also be able to include an impedance test coupon on each panel that they fabricate - this can be used to measure the real impedances achieved on the board.
## Additional Reading and Resources
This article gives an introduction to the topic of signal integrity and controlled impedance PCB design. Use the following links to learn more and access resources developed by recognized industry experts.
http://www.speedingedge.com/
http://www.sigcon.com/
http://www.bethesignal.com
http://www.epanorama.net/links/basics.html#highspeed
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.