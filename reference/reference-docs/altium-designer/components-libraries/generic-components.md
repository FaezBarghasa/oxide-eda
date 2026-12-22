# Creating Generic Components

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/generic-components_

To expedite the process of laying out the early stages of a PCB design, the concept of standard, basic **Generic Components** is available. Generic components can quickly be placed in a design without the need to find and choose a specific manufacturer part from the available component sources. Generic components are intended as placeholders that are easily replaced by a suitable component later in the design process – they also can be considered as virtual or parametric components.
When Altium Designer is [connected to a Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , generic components are automatically created through the addition of a [schematic symbol](/documentation/altium-designer/components-libraries/creating-schematic-symbol) reference to a [Component Template](/documentation/altium-designer/components-libraries/workspace-component-templates) , as is the default case for the templates that apply to basic passive components such as Resistors and Capacitors.
To create the availability of a generic Battery component, for example, perform the following steps:
1. In the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , browse to the component template folder where the required `Batteries` template resides ( **Managed Content » Templates » Component Templates** for the default Workspace activation/installation, as shown in the image below).
2. Open the `Batteries` Component Template for editing.
3. Add a suitable default symbol model parameter reference. The specified symbol model could be an existing symbol, one that has been cloned and edited from another symbol, or a custom symbol that has been created from scratch.
4. Save the edited template back to the Workspace ( **File » Save to Server** ).
[![Create a new Generic Component by adding a symbol model reference to the related Component Template.](../../../reference-pics/GenericComponents_CreateNewGComponent_AD21.webp)](../../../reference-pics/GenericComponents_CreateNewGComponent_AD21.webp)
Create a new Generic Component by adding a symbol model reference to the related Component Template.
The presence of a symbol model in the updated template causes a Batteries Generic Component tile to be added to those available in the *Components* panel when the **All** category is selected.
![Generic components are available for use from the Components panel](../../../reference-pics/Pnl_Components_GenericComponent_NewTile_AD23.webp)
Generic components are available for use from the *Components* panel
Refer to the [Searching for & Placing Components](/documentation/altium-designer/schematic/searching-placing-components#generic_components) page to learn more about using a generic component in your PCB design.
Note that the tile icon for a generic component in the *Components* panel depends on the default value of the **ComponentType** parameter defined in the template and the template name (the **Name** property of the Component Template Item). Based on a combination of these two, the software automatically selects the icon whose image key is closest to this combination. Possible icon graphics, along with their image keys, are listed in the collapsible section below.
**Generic Component Icon Graphics**
**Bridge Rectifiers**
![](../../../reference-pics/GC_BridgeRectifiers.webp)
**Buzzer**
![](../../../reference-pics/GC_Buzzer.webp)
**Capacitor**
![](../../../reference-pics/GC_Capacitor.webp)
**Capacitor Polarized**
![](../../../reference-pics/GC_CapacitorPolarized.webp)
**Crystal**
![](../../../reference-pics/GC_Crystal.webp)
**Diac**
![](../../../reference-pics/GC_Diac.webp)
**Diode**
![](../../../reference-pics/GC_Diode.webp)
**Diode LED**
![](../../../reference-pics/GC_DiodeLED.webp)
**Diode Schottky**
![](../../../reference-pics/GC_DiodeSchottky.webp)
**Diode Tunnel**
![](../../../reference-pics/GC_DiodeTunnel.webp)
**Diode Zener**
![](../../../reference-pics/GC_DiodeZener.webp)
**Fuse**
![](../../../reference-pics/GC_Fus.webp)
**Inductor**
![](../../../reference-pics/GC_Inductor.webp)
**Inductor Core**
![](../../../reference-pics/GC_InductorCore.webp)
**JFET n-channel**
![](../../../reference-pics/GC_JFET_n_channel.webp)
**JFET p-channel**
![](../../../reference-pics/GC_JFET_p_channel.webp)
**Microphone**
![](../../../reference-pics/GC_Microphone.webp)
**MOSFET**
![](../../../reference-pics/GC_MOSFET.webp)
**Operational amplifier**
![](../../../reference-pics/GC_OperationalAmplifier.webp)
**Resistor**
![](../../../reference-pics/GC_Resistor.webp)
**Resistor Variable**
![](../../../reference-pics/GC_ResistorVariable.webp)
**Speaker**
![](../../../reference-pics/GC_Speaker.webp)
**Thyristor**
![](../../../reference-pics/GC_Thyristor.webp)
**Transformer**
![](../../../reference-pics/GC_Transformer.webp)
**Transistor NPN**
![](../../../reference-pics/GC_TransistorNPN.webp)
**Transistor PNP**
![](../../../reference-pics/GC_TransistorPNP.webp)
If no suitable icon is found, a generic graphic shown below is used.
![](../../../reference-pics/GC_Generic.webp)
To delete a generic component, either remove the symbol reference from the component template, or delete the component template itself. To delete the symbol reference from the template, select the SCHLIB **Default Value** cell and press the `Delete` key on the keyboard ( ![](../../../reference-pics/GTD-12249.webp?s37484d1790344244538) ). The tile of this generic component will no longer be presented in the *Components* panel.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.