# Defining the Wiring Diagram

_Source: https://www.altium.com/documentation/altium-designer/harness-design/wiring-diagram_

The individual wired connections within the harness are specified in the harness wiring diagram ( `*.WirDoc` ). Add this document to the harness project from the *Projects* panel by right-clicking on the project entry and then selecting **Add New to Project » Harness Wiring Diagram** from the context menu (or use the **File » New » Harness Wiring Diagram** command from the main menus).
## Setting Up a Harness Wiring Diagram Document
Options of a harness wiring diagram document can be configured in the *Properties* panel when no object is selected in the document's design space. The main settings are:
In the **General** region of the panel's **General** tab – select the measurement units that apply to the document and its graphic elements and set the grids to enable easier placement. Altium Designer offers three grid types: visible grid for navigation, snap grid for placement, and snap distance for aiding the creation of connections.
In the **Page Options** region of the panel's **General** tab – configure document sheet size and title block or select from available harness wiring diagram templates.
![The General and Parameters tabs of the Properties panel when no object is selected in the harness wiring diagram document](../../../reference-pics/Harness_WD_Pnl_Properties_DocumentOptions_General_AD25_3.webp?s15266d1737647682115) ![](../../../reference-pics/Harness_WD_Pnl_Properties_DocumentOptions_Parameters_AD25_3.webp?s8146d1737647716399)
The **General** and **Parameters** tabs of the *Properties* panel when no object is selected in the harness wiring diagram document
Setting up a harness wiring diagram document is similar to setting up a schematic document ( `*.SchDoc` ) of a PCB design project. Refer to the [Setting Up a Schematic Document](/documentation/altium-designer/schematic/setting-up-document) page to learn more.
Use the **Length Units** drop-down to choose length units for the document. The **Strip Length** and **Pull Off Length** values of socket cavities will be displayed using the selected units. The supported units are **mm** , **cm** , **m** , **in** , and **ft** . Default length units of newly created wiring diagram documents can be defined on the [Harness Design – General page](/documentation/altium-designer/preferences/harness-design#general_harness) of the *Preferences* dialog.
To learn more about creating harness wiring document templates, refer to the [Creating Harness Template Documents](/documentation/altium-designer/harness-design/creating-template-documents#creating_wiring_diagram_or_layout_drawing_template) page.
Default properties of harness wiring diagram objects can be configured on the [Harness Design – Defaults page](/documentation/altium-designer/preferences/harness-design#defaults_harness) of the *Preferences* dialog. These properties will be applied when placing subsequent objects.
When creating a harness wiring diagram document, you can also use text and drawing objects. Working with these objects in a harness wiring diagram document is similar to working with them in a schematic document ( `*.SchDoc` ) of a PCB design project. Refer to [Working with Text Objects on a Schematic](/documentation/altium-designer/schematic/text-objects) and [Working with Drawing Objects on a Schematic](/documentation/altium-designer/schematic/drawing-objects) to learn more about these objects.
 
 
N
o
t
e
 
t
h
a
t
 
[
a
c
t
i
v
e
 
l
i
n
k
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
s
c
h
e
m
a
t
i
c
/
t
e
x
t
-
o
b
j
e
c
t
s
#
a
c
t
i
v
e
_
l
i
n
k
s
_
f
r
o
m
_
d
e
s
i
g
n
a
t
o
r
s
_
a
n
d
_
n
e
t
_
n
a
m
e
s
)
 
t
o
 
h
a
r
n
e
s
s
 
w
i
r
i
n
g
 
d
i
a
g
r
a
m
 
o
b
j
e
c
t
s
 
(
e
.
g
.
,
 
w
i
r
e
s
 
a
n
d
 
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
)
 
a
n
d
 
h
a
r
n
e
s
s
 
l
a
y
o
u
t
 
d
r
a
w
i
n
g
 
o
b
j
e
c
t
s
 
(
e
.
g
.
,
 
b
u
n
d
l
e
s
 
a
n
d
 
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
 
p
o
i
n
t
s
)
 
a
r
e
 
a
l
s
o
 
s
u
p
p
o
r
t
e
d
 
i
n
 
t
e
x
t
 
f
r
a
m
e
s
 
a
n
d
 
n
o
t
e
s
.
 
C
l
i
c
k
 
a
 
l
i
n
k
 
i
n
 
t
h
e
 
p
l
a
c
e
d
 
t
e
x
t
 
f
r
a
m
e
 
o
r
 
n
o
t
e
 
t
o
 
c
r
o
s
s
-
p
r
o
b
e
 
t
o
 
t
h
a
t
 
o
b
j
e
c
t
 
i
n
 
t
h
e
 
a
s
s
o
c
i
a
t
e
d
 
d
o
c
u
m
e
n
t
.
To check your harness wiring diagram for logical, electrical, and drafting violations, a number of violation checks are supported. Refer to the [Validating the Harness Design](/documentation/altium-designer/harness-design/validating) page to learn more.
A harness wiring diagram document can be saved in ASCII format, which can be beneficial when sharing. Use the **File » Save As** command and select **Harness Wiring ascii (*.WirDoc)** from the **Save as type** drop-down in the *Save As* dialog that opens. When saving an ASCII wiring diagram using the **File » Save** command, the *File Format* dialog will open, alerting you that the ASCII format is used. Choose the ASCII Version in the dialog to keep using this format.
## Synchronizing Multi-board and Harness Projects
When the harness project is part of a multi-board design project, the harness wiring diagram can be synchronized from the multi-board schematic document ( `*.MbsDoc` ) data. To do so, select the **Design » Import Changes From <Multi-board Project>** command from the main menus.
To learn more about adding a harness design project to a multi-board project, refer to the [Harness Design](/documentation/altium-designer/harness-design#adding_harness_design_project_to_multi_board_project) page.
If the multi-board schematic document contains more than one harness connection definition, the *Select Harness Definition* dialog will open. Specify the definition that relates to the current harness project.
![The Select Harness Definition dialog](../../../reference-pics/Harness_WD_Dlg_SelectHarnessDefinition_AD25.webp?s2512d1732897106553)
The *Select Harness Definition* dialog
The *Engineering Change Order* dialog will then open showing the harness connector components and harness nets that were defined in the multi-board schematic, which will form the basis for the harness wiring diagram.
[![Use the Engineering Change Order dialog to import data from the multi-board project.](../../../reference-pics/Harness_WD_Dlg_ECO_Import_AD25.webp?s7134d1732897980495)](../../../reference-pics/Harness_WD_Dlg_ECO_Import_AD25.webp?s7134d1732897980495)
Use the *Engineering Change Order* dialog to import data from the multi-board project.
After executing the changes ( ![](../../../reference-pics/Dlg_ECO_Btn_ExecuteChanges.webp?s482d1733134809259) ) , the data from the multi-board schematic document is imported into the harness wiring diagram. The connector components, each represented by its schematic symbol, will appear in the harness wiring diagram document, initially in arbitrary positions.
[![An example of a harness wiring diagram right after import.](../../../reference-pics/Harness_WD_ImportEx_AD25.webp?s26410d1732897835310)](../../../reference-pics/Harness_WD_ImportEx_AD25.webp?s26410d1732897835310)
An example of a harness wiring diagram right after import.
Netlines will be shown between the pins to represent the logical connections defined in the multi-board schematic. Note that at this stage, there are no physical wires in the design.
Note that the connectivity data imported from the multi-board project to the harness project relies on the connector components' pin names, so make sure that unique and correct names are assigned to the component pins in the source library prior to data import.
## Working with Components
As well as synchronizing from the multi-board schematic document , components can also be placed manually into the harness wiring diagram. This allows components to be placed in a standalone harness project (that is not part of a multi-board project), but also allows additional components to be placed in a harness wiring diagram that is part of a multi-board project.
Use the *Components* panel to place the symbols of the required components. The component placement process is similar to that in the Schematic editor – refer to the [Searching for & Placing Components](/documentation/altium-designer/schematic/searching-placing-components) page to learn more. Note that there will be no net lines for manually added components, as there is no higher-level logical design to drive them.
Components are placed from available libraries and represented by their schematic symbol models on a harness wiring diagram. Refer to the [Building & Maintaining Your Components and Libraries](/documentation/altium-designer/components-libraries) to learn more about component creation.
[Multi-part components](/documentation/altium-designer/components-libraries/creating-schematic-symbol#support_for_multiple_parts) can also be placed in a harness wiring diagram. When the design data are [imported into the harness layout drawing](/documentation/altium-designer/harness-design/layout-drawing#import_wiring_diagram) , designators are correctly assigned to the components in the harness layout drawing. If multiple parts of the same component are placed on the harness wiring diagram, only one instance of the component is placed on the [harness layout drawing](/documentation/altium-designer/harness-design/layout-drawing) ( ![](../../../reference-pics/Harness_MultipartComponents_AD25.webp?s14528d1733245036526) ).
Harness connectors can be used to make connections between multiple multi-board projects that are in a nested configuration.
When pasting cut/copied harness components on a harness wiring diagram, designators of pasted components respect the **Reset Parts Designators On Paste** option from the [Schematic – Graphical Editing page](/documentation/altium-designer/preferences/schematic#graphical_editing) of the *Preferences* dialog. When components are pasted, the numerical part of their designators will reset to `?` when the option is enabled.
To move a placed component (or a component being placed from the *Components* panel) to the desired position, click and hold the left mouse button on it and move the mouse. During dragging, use the `Spacebar` to rotate the components by 90 degrees and the `X` and `Y` keys to flip them horizontally and vertically, respectively.
[![The harness wiring diagram after moving the components](../../../reference-pics/Harness_WD_ComponentsMoved_AD25.webp?s24256d1733129399663)](../../../reference-pics/Harness_WD_ComponentsMoved_AD25.webp?s24256d1733129399663)
The harness wiring diagram after moving the components
Properties of a placed component can be configured in the *Properties* panel when the component is selected in the design space. The *Properties* panel for a component includes the following tabs:
**General** – general properties of the component, such as designator and comment, location, parameters, etc.
**Pins** – the list of component pins.
**Cavities** – allows socket cavities to be assigned to the component ( learn more ).
**Associated Parts** – allows additional parts, such as heatshrink, to be assigned to the component.
[![Tabs of the Properties panel when a component is selected](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_AD25.webp?s34954d1733236140388)](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_AD25.webp?s34954d1733236140388)
Tabs of the *Properties* panel when a component is selected
### Assigning Socket Cavities
Socket cavities and their type can be assigned to a harness component. Select a component in the design space to add a cavity and type. Select a pin on the *Properties* panel's **Cavities** tab, then click the ![](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_Cavities_Btn_Add_AD25.webp?s404d1733135086298) button. Select the desired type from the drop-down. The following cavity types are supported:
**Crimp** – used to provide an electrical connection by compressing a contact barrel around a conductor.
**Seal** – used to provide environmental protection by sealing the wire entry point.
**Plug** – used to fill an open (unused) connector cavity to maintain the integrity of the environmental seal.
**Other** – used to specify other/additional parts or materials, e.g., solder.
For the **Crimp** cavity type or rows with no cavity type added, you can specify the following values:
**Strip Length** – the length at which the insulation is cut off from the conductor.
**Pull Off Length** – the length at which the cut-off insulation is pulled from the conductor. This can be used in cases when the wire end is not completely stripped and the removed piece of insulation is retained on the wire in order to prevent damage to the strand.
The units with which these values are shown in the *Properties* panel when a component is selected are specified using the **Length Units** drop-down on the **General** tab of the *Properties* panel when no object is selected in the document.
In the *Select Connector* dialog that opens, browse to and select the desired component. The specific type and pertinent information will be added to the pin on the tab, as shown in the images below, for adding a crimp to pin 1.
[![](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_Cavities_AddCrimp_AD25_4.webp?s32424d1739897639412)](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_Cavities_AddCrimp_AD25_4.webp?s32424d1739897639412)
Note that pins are presented in the table of the **Cavities** tab by their names (the **Pins** column) and cavity assignment relies on pin names, so make sure that unique and correct names are assigned to the component pins.
For a crimp, seal, or plug, only one cavity of a particular type can be added to a pin. Once a cavity of a particular type has been added, the entry is unavailable (grayed out) in the drop-down. Any number of cavities of the **Other** type can be added to a pin.
Pins with assigned crimps are denoted by the ![](../../../reference-pics/Harness_WD_CavitySymbol_AD25.webp?s96d1733136898942) symbol in the design space, as shown in the image below.
![](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_Cavities_Added_AD25.webp?s10624d1733136304456)
The grid region of the **Cavities** tab supports multi-selection and copy/paste/delete operations for selected entries.
Multiple pin entries can be selected using `Click, Hold&Drag` , `Ctrl+Click` , `Shift+Click` , and `Ctrl+A` shortcuts.
When multiple pin entries are selected, click ![](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessComponent_Cavities_Btn_Add_AD25.webp?s404d1733137072252) to add a cavity to all selected pins or click ![](../../../reference-pics/Pnl_Properties_HarnessComponent_Crimps_Btn_Remove_AD23_3.webp?VersionId=NWbNcNsH8.AQA9zB1GJ735lZNcbJOAH9) or press `Delete` to remove added cavities from selected pins.
To change a pin's cavity, select its entry, then click ![](../../../reference-pics/Pnl_Properties_HarnessComponent_Crimps_Btn_Edit_AD23_3.webp?VersionId=wgtDMkrhJUUyviG6jToBpcULWYwaO.hQ) to open the *Select Connector* dialog to select the new cavity.
Select one or more pin entries and use `Ctrl+X` / `Ctrl+C` shortcuts to cut/copy selected entries, then use the `Ctrl+V` shortcut to paste cut/copied content at the currently selected entry.
## Creating Connectivity in the Harness Wiring Diagram
Physical wires are placed in the harness wiring diagram document by selecting the **Place » Harness Wire** command from the main menus (shortcut: `Shift+W` ).
After selecting the command, click a pin of a connector (a red cross appears at the cursor when it is over a pin's hotspot) to place the start point of the harness wire. Position the cursor and click to anchor a series of vertex points that define the shape of the harness wire. After placing the final vertex point at another pin's hotspot, right-click to complete placement.
When placing a harness wire, press `Shift+Spacebar` to cycle through placement modes. The mode specifies how corners are created when placing wires and the angles at which wires can be placed. While in **90 Degree** or **45 Degree** mode (true orthogonal modes), press `Spacebar` to cycle between the start and end sub-modes. The current mode and sub-mode are shown in the Status Bar.
When placing a harness wire, the netlines track/refresh 'live,' showing you where to wire in real-time, as demonstrated in the video below. Once a connection is completed, its netline disappears from the document.
Demonstration of the live trace feature
When placed and selected, a harness wire’s vertices can be dragged to change the angle between two adjacent sections ( ![Show example](../../../reference-pics/Harness_WD_DragWireVertex_AD25.gif) ).
Select a harness wire in the design space to change it in the *Properties* panel. From the panel, you can rename the selected harness wire, change its width and color, and add parameters that can be shown or hidden in the design space.
![The Properties panel when a harness wire is selected](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessWire_AD25.webp?s12812d1733236484796)
The *Properties* panel when a harness wire is selected
A placed harness wire can be replaced with a harness wiring component that includes a single wire. To do this, select the harness wire to be replaced and click the ![](../../../reference-pics/Pnl_Properties_HarnessWire_DesignItemID_Btn_Replace_AD23_6.webp?VersionId=DTHDbp_NcfVq0Kncoouhqni33hkvb0cX) button at the right of the **Design Item ID** field in the *Properties* panel. In the *Replace Component* dialog that opens, browse to and select the required component. The placed wire will be updated with the properties and parameters of the chosen component while keeping its geometry unchanged. Refer to the Placing a Harness Wiring Component section to learn more.
The primary color of a wire is defined by the **Color** parameter that is presented in a placed harness wire by default. To edit the color, enter its name (e.g., `Red` ) or hexadecimal code (by typing in the `#` character followed by the hexadecimal number, e.g., `#9900FF` ) as the parameter value. Alternatively, click the color button at the left of the parameter value and use the color selector that opens where the wire color can be specified by RGB or HEX value, by freeform selection, or from a range of presets.
Multicolored harness wires are supported in the harness wiring diagram by choosing a wire's secondary and tertiary colors. In the *Properties* panel, click the ![](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessWire_Parameters_Btn_Add_AD25.webp?s376d1733218781595) drop-down at the bottom of the **Parameters** region then choose **Secondary** and **Tertiary** to define the desired colors; the parameter for the chosen color will appear in the **Parameters** region. You can also define the border color for the harness wire using the same drop-down then selecting **Border** . Note that the **Color** parameter controls the visibility of the combined value of defined wire **Color** , **Secondary Color** , and **Tertiary Color** parameters. Click through the slideshow below for examples. ❯ ❮ [![](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_PrimaryColor_AD25.webp)](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_PrimaryColor_AD25.webp) [![](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_SecondaryColor_AD25.webp)](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_SecondaryColor_AD25.webp) [![](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_TertiaryColor_AD25.webp)](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_TertiaryColor_AD25.webp) [![](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_Border_AD25.webp)](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_Border_AD25.webp) [![](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_AllColors_AD25.webp)](../../../reference-pics/Harness_WD_Pnl_Properties_Wire_AllColors_AD25.webp) ~~Javascript~~ ID: **Harness_WD_Pnl_Properties_Wire_Colors_AD25** A wire with only the primary color defined A wire with the secondary color defined A wire with the tertiary color defined A wire with the border color defined A wire with all color options defined Multicolored wires are supported by tables in harness design manufacturing drawing documents ( `*.HarDwf` ) – [learn more](/documentation/altium-designer/harness-design/manufacturing-drawing#working_with_tables) .
If a harness wire has the `No` value for its **Include Cut** parameter, this wire will not be presented in a [wiring list](/documentation/altium-designer/harness-design/manufacturing-drawing#wiring_list) and [connection table](/documentation/altium-designer/harness-design/manufacturing-drawing#connection_table) in the manufacturing drawing.
The **Color** , **Min. Bending Radius** , **Thickness** , and **Units** parameters of a harness wire are used when synchronizing a harness design project with an MCAD tool using MCAD CoDesigner. Refer to the [Synchronizing a Harness Design Project](/documentation/altium-codesigner/synchronizing-harness-design-project) page to learn more.
### Adding Splices and Taps
In design situations where a new wire needs to be connected to an already placed wire, a splice ( **Place » Splice** ) or tap ( **Place » Tap** ) object must be placed first.
**Splice** – the original wire is split into two separate wires by the splice. ❯ ❮ [![](../../../reference-pics/Harness_WD_PlacingSpliceTap_AD25.webp)](../../../reference-pics/Harness_WD_PlacingSpliceTap_AD25.webp) [![](../../../reference-pics/Harness_WD_PlacingSplice1_AD25.webp)](../../../reference-pics/Harness_WD_PlacingSplice1_AD25.webp) [![](../../../reference-pics/Harness_WD_PlacingSplice2_AD25.webp)](../../../reference-pics/Harness_WD_PlacingSplice2_AD25.webp) ~~Javascript~~ ID: **Harness_WD_PlacingSplice_AD25** Another wire needs to be connected to the selected wire (W4). A splice placed on the wire. Note that the splice splits the original wire into two in the splice location. Another wire has been connected to the splice. When two wires are connected in a T-type fashion, a splice is placed automatically at the location of the T-junction ( ![Show example](../../../reference-pics/Harness_WD_Splice_TJunction_AD25.gif) ).
**Tap** – the original wire remains unbroken. ❯ ❮ [![](../../../reference-pics/Harness_WD_PlacingSpliceTap_AD25.webp)](../../../reference-pics/Harness_WD_PlacingSpliceTap_AD25.webp) [![](../../../reference-pics/Harness_WD_PlacingTap1_AD25.webp)](../../../reference-pics/Harness_WD_PlacingTap1_AD25.webp) [![](../../../reference-pics/Harness_WD_PlacingTap2_AD25.webp)](../../../reference-pics/Harness_WD_PlacingTap2_AD25.webp) ~~Javascript~~ ID: **Harness_WD_PlacingTap_AD25** Another wire needs to be connected to the selected wire (W4). A tap placed on the wire. Note that the tap does not split the original wire. Another wire has been connected to the tap.
Properties of a placed splice or tap (its location and visual representation) can be configured in the *Properties* panel when the object is selected in the design space.
![The Properties panel when a splice/tap is selected](../../../reference-pics/Harness_WD_Pnl_Properties_HarnessSplice_AD25.webp?s9120d1733236595776)
The *Properties* panel when a splice/tap is selected
The **Associated Parts** region of the *Properties* panel allows components to be assigned to the selected splice/tap, and this component will be reflected in the project's BOM.
### Adding Cables
To define one or more wires as added to a cable, you can place a cable object on the harness wiring diagram ( **Place »** **Harness Cable** ).
![Place a cable to define one or more wires as added to a cable.](../../../reference-pics/Harness_WD_Cable_AD25.webp?s7836d1733157653103)
Place a cable to define one or more wires as added to a cable.
When a cable object is selected, the wires covered by this cable are highlighted in the design space in neon green ( ![](../../../reference-pics/Harness_WD_Cable_Selected_AD25.webp?s8190d1733157784144) ).
Properties of a placed cable object (its location, visual representation, and parameters) can be configured in the *Properties* panel when the object is selected in the design space.
[![The Properties panel when a cable is selected](../../../reference-pics/Cable_Properties_26_10.webp?s12594d1786741879846)](../../../reference-pics/Cable_Properties_26_10.webp?s12594d1786741879846)
The *Properties* panel when a cable is selected
Use the lock/unlock control in the **Width/Height** fields of the panel to switch between locked or unlocked dimensions. When the object is dragged by its editing handles, the aspect ratio is followed according to the setting. The default is locked, which gives a height:width aspect ratio of 2:1. When unlocked, you can independently change the dimensions as required.
If a cable is associated with wires in multiple places on the harness wiring diagram (i.e., when multiple cable objects with the same designator are placed across different wires), selecting one object will highlight all associated wires in the group, and all these wires will be listed in the **Cable Objects** region of the *Properties* panel ( ![](../../../reference-pics/Harness_WD_Cable_Selected_SameDesignator_AD25.webp?s15292d1736418991345) ).
The **Color** , **Min. Bending Radius** , **Thickness** , and **Units** parameters of a cable are used when synchronizing a harness design project with an MCAD tool using MCAD CoDesigner. Refer to the [Synchronizing a Harness Design Project](/documentation/altium-codesigner/synchronizing-harness-design-project) page to learn more.
### Wire Shielding and Twisting
A shield (with or without a connection, such as a drain wire connection) can be attached to a group of wires by placing either a shield ( **Place » Shield** ) or a shield with connection ( **Place » Shield with Connection** ) object.
In the example shown below, wires W1, W2, and W3 are shielded by a shield without a connection (SH1), and wires W4, W8, and W9 are shielded by a shield with connection (SH2). Wire W10 is placed to connect SH2 to a component pin.
![Placed a shield or shield with connection object to denote wires as shielded.](../../../reference-pics/Harness_WD_Shields_AD25.webp?s7052d1733227470469)
Placed a shield or shield with connection object to denote wires as shielded.
When a shield or shield with connection object is selected, the covered wires are highlighted in neon green in the design space ( ![](../../../reference-pics/Harness_WD_Shield_Selected_AD25.webp?s4628d1733228576051) ).
Properties of a placed shield or shield with connection object (location and visual representation) can be configured in the *Properties* panel when the object is selected in the design space. The **Shield Objects** region of the panel lists wires covered by the selected object.
[![The Properties panel when a shield is selected](../../../reference-pics/Harness_Shield_Properties_26_10.webp?s11568d1787165352051)](../../../reference-pics/Harness_Shield_Properties_26_10.webp?s11568d1787165352051)
The *Properties* panel when a shield is selected
Use the lock/unlock control in the **Width/Height** fields of the panel to switch between locked or unlocked dimensions. When the object is dragged by its editing handles, the aspect ratio is followed according to the setting. The default is locked, which gives a height:width aspect ratio of 2:1. When unlocked, you can independently change the dimensions as required.
If a shield is associated with wires in multiple places on the harness wiring diagram (i.e. when multiple shield objects with the same designator are placed across different wires), selecting one object will highlight all associated wires in the group, and all these wires will be listed in the **Shield Objects** region of the *Properties* panel ( ![](../../../reference-pics/Harness_WD_Shield_Selected_SameDesignator_AD25.webp?s10716d1733230807529) ).
Wires can be denoted as twisted together by placing a twist ( **Place » Twist** ). A twist can be placed across two or more wires.
In the example below, wires W1 and W2 are denoted as twisted together with twist Tw1.
![Place a twist object to denote wires as twisted together.](../../../reference-pics/Harness_WD_Twist_AD25.webp?s4274d1733230023661)
Place a twist object to denote wires as twisted together.
When a twist is selected, the covered wires are highlighted in neon green in the design space ( ![](../../../reference-pics/Harness_WD_Twist_Selected_AD25.webp?s4506d1733230161454) ).
The properties of a placed twist (its location and visual representation) can be configured in the *Properties* panel when the object is selected in the design space. The **Twist Objects** region of the panel lists wires covered by the selected twist.
[![The Properties panel when a twist is selected](../../../reference-pics/Harness_Twist_Properties_26_10.webp?s11584d1787165901877)](../../../reference-pics/Harness_Twist_Properties_26_10.webp?s11584d1787165901877)
The *Properties* panel when a twist is selected
Use the lock/unlock control in the **Width/Height** fields of the panel to switch between locked or unlocked dimensions. When the object is dragged by its editing handles, the aspect ratio is followed according to the setting. The default is locked, which gives a height:width aspect ratio of 1:1. When unlocked, you can independently change the dimensions as required.
If a twist is associated with wires in multiple places on the harness wiring diagram (i.e. when multiple twist objects with the same designator are placed across different wires), selecting one object will highlight all associated wires in the group, and all these wires will be listed in the **Twist Objects** region of the *Properties* panel ( ![](../../../reference-pics/Harness_WD_Twist_Selected_SameDesignator_AD25.webp?s11050d1733231334627) ).
The **Twists per Unit Length** and **Thickness** parameters of a twist are used when synchronizing a harness design project with an MCAD tool using MCAD CoDesigner. Refer to the [Synchronizing a Harness Design Project](/documentation/altium-codesigner/synchronizing-harness-design-project) page to learn more.
### Unconnected Wires
Unconnected wire ends are indicated with a solid square.
![An indicated unconnected wire](../../../reference-pics/Harness_WD_UnconnectedWire_AD25.webp?s2902d1733238936034)
An indicated unconnected wire
A wire end should not be left unconnected. If the design requires an unconnected wire end, a 'no connect' object should be placed at the end ( **Place » No Connect** ).
![Place a 'no connect' object at the end of a wire that should remain unconnected.](../../../reference-pics/Harness_WD_NoConnect_AD25.webp?s3046d1733239001775)
Place a 'no connect' object at the end of a wire that should remain unconnected.
Properties of a placed 'no connect' object (its location and visual representation) can be configured in the *Properties* panel when the object is selected in the design space.
![The Properties panel when a 'no connect' object is selected](../../../reference-pics/NoConnect_Properties_25_5.webp?s6836d1741038247955)
The *Properties* panel when a 'no connect' object is selected
### Working with Multiple Sheets
A full harness wiring diagram can be defined over multiple sheets (in a 'flat' design fashion, where all sheets exist on the same level), each represented by its own `*.WirDoc` document. The connectivity is created directly from any sheet to any other sheet using wire break objects ( **Place » Wire Break** ) with the same wire designator.
[![](../../../reference-pics/Harness_WD_MultiSheetEx_AD25.webp?s29862d1733314748222)](../../../reference-pics/Harness_WD_MultiSheetEx_AD25.webp?s29862d1733314748222)
After selecting the wire break placement command, position the object so that its electrical hotspot (the end held by the cursor) touches the wire to which you want to connect, then click or press `Enter` to effect placement. A placed wire break inherits properties (designator and color) of the wire to which it is connected.
[![](../../../reference-pics/Harness_WD_WireBreak_Placement_AD25.webp?s3606d1733315314584)](../../../reference-pics/Harness_WD_WireBreak_Placement_AD25.webp?s3606d1733315314584)
Select a wire break in the design space to change it in the *Properties* panel. From the panel, you can define the designator of the wire to which it is connected and its style: direction ( **Left** or **Right** ) and color.
![](../../../reference-pics/Harness_WD_Pnl_Properties_WireBreak_AD25.webp?s4792d1733315433226)
#### Synchronization of Wires
Harness wires connected with a wire break are recognized even if they have different Design Item IDs. In addition, all wire segments with the same designator connected by the same wire break are compared (for part number, comment, color, and all parameters). If any differences are found, the `Mismatched parameters in connected wire segments` violation is reported. A warning also appears in the *Properties* panel of the wire and wire break signifying that a conflict has been detected between the parameters. Click **Synchronize** within the warning to open the *Conflict Wire Parameters* dialog, which gives you the choice of which parameters to use for the wire segment.
[![](../../../reference-pics/WireBreak_Synch1_26_1.webp)](../../../reference-pics/WireBreak_Synch1_26_1.webp)
Properties and parameters of wire before synchronization
[![](../../../reference-pics/WireBreak_Synch3_26_1.webp)](../../../reference-pics/WireBreak_Synch3_26_1.webp)
A warning appears in the *Properties* panel that signifies there is a conflict between parameters. After clicking **Synchronize** in the warning, the *Confirm Wire Parameters* dialog opens. Select the desired option then click **OK** to perform the synchronization.
[![](../../../reference-pics/WireBreak_Synch_Violation_26_1.webp)](../../../reference-pics/WireBreak_Synch_Violation_26_1.webp)
The `Mismatched parameters in connected wire segments` violation in the *Project Options* dialog
[![](../../../reference-pics/WireBreak_Synch4_26_1.webp)](../../../reference-pics/WireBreak_Synch4_26_1.webp)
After synchronization, the properties of the wire segments have been synched.
Note that when changing the color and designator of a wire break, the color and designator of the wire to which the wire break is connected are changed correspondingly, and vice-versa, when changing the color and designator of a wire, the color and designator of the wire break connected to the wire are changed correspondingly.
You can also change the properties of a wire break being placed by pressing `Tab` after selecting the placement command. Note that if a designator is defined for the wire break before its placement, the wire to which it is connected will inherit the designator and color of the wire break.
If a border color is defined for a wire to which a wire break is connected, this wire break will also be shown with a border of this color. Also, the wire break designator will be shown in the connected wire's border color.
Wire breaks do not have independent font properties; they use the **Document Font** properties of the harness wiring diagram document on which they are placed.
Wire breaks can also be used to create connectivity within the same harness wiring diagram sheet – for example, instead of placing a wire from one connector pin to another, you can place a short harness wire and wire break on each of these pins ( ![](../../../reference-pics/Harness_WD_WireBreak_LogicalConnection_AD25.webp?s12546d1733316309803) ).
### Placing a Harness Wiring Component
When connected to your Workspace, you can create components with predefined structure and properties as required in the connected Workspace and then reuse those components in your harness designs, placing them directly in harness wiring diagram documents.
Refer to the [Creating a Harness Wiring Component](/documentation/altium-designer/harness-design/workspace-component) page to learn more.
These components (each with a defined harness wiring model assigned) are accessed from the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . When the required harness wiring diagram document is the active document in the design space, place a component by right-clicking its entry in the panel and selecting the **Place <ComponentName>** command from the context menu. The behavior of placing a component differs depending on whether the component includes a single wire object or a cable structure (multiple wires and/or additional objects: cables, shields, etc.).
*Single wire* – when placing a component that includes a single wire object, you will enter harness wire placement mode. The wire being placed will inherit the properties defined during component creation. Refer to the Creating Connectivity in the Harness Wiring Diagram section above to learn more about harness wire placement.
*Cable structure* – when selecting the placement command for a component that includes a cable structure, that cable structure will appear attached to the cursor exactly as it was defined during component creation. Click in the desired place of the harness wiring diagram document to place the component. You can then individually edit objects of the component, for example, to attach wires composing the cable to the pins of harness connectors.
## Updating Wiring Diagram from Libraries
The following objects can be updated from their source Workspace library:
Harness components
Cavities of harness components
Parts associated with harness components
Wires
When an object is selected, the information about the linked Workspace component can be found in the *Properties* panel (e.g., the **Associated Parts** tab for a harness component's associated parts).
If there is a later revision of the Workspace component available, the entry for the revision status will reflect this using the text **Out of date** . At the individual object level, the link can be updated to the latest revision of the Workspace component by clicking the ![](../../../reference-pics/Harness_Pnl_Properties_Component_Btn_UpdateToTheLatestRevision.webp?s214d1768393354110) button.
![An example of indicating an out-of-date harness component revision](../../../reference-pics/Harness_Pnl_Properties_Component_WD_OutOfDate.webp?s10906d1768396905205) ​
An example of indicating an out-of-date harness component revision
The *Update from Libraries* feature ( **Tools » Update from Libraries** ) can also be used to update out-of-date components linked to the objects listed above. Note that for an object be included into the update using the *Update from Libraries* feature, a component assigned to the object must include a link to a schematic symbol.
[![](../../../reference-pics/Harness_UpdateFromLibrary_WD_AD26_3.webp?s41778d1768396864582)](../../../reference-pics/Harness_UpdateFromLibrary_WD_AD26_3.webp?s41778d1768396864582)
## Annotating Harness Wiring Diagram Objects
Use the commands in the **Tools » Annotation** menu to annotate the following objects in the harness wiring diagram document:
Harness components
Wires
Splices and taps
Cables
Shields and shields with connection
Twists
'No connect' objects
![](../../../reference-pics/Harness_AnnotationCommands_AD25.webp?s4522d1732878868578)
Annotating objects in a harness wiring diagram document is similar to annotating components in a schematic document ( `*.SchDoc` ) of a PCB design project. Use the following links to learn more about annotation commands available for a harness wiring diagram document:
[Annotate Harness Wiring Diagrams](/documentation/altium-designer/schematic/annotating-design-components#schematic_annotation)
[Reset Harness Wiring Diagram Designators](/documentation/altium-designer/schematic/annotating-design-components#reset_schematic_designators)
[Reset Duplicate Harness Wiring Diagram Designators](/documentation/altium-designer/schematic/annotating-design-components#reset_duplicate_schematic_designators)
[Annotate Harness Wiring Diagrams Quietly](/documentation/altium-designer/schematic/annotating-design-components#annotate_schematics_quietly)
[Force Annotate All Harness Wiring Diagrams](/documentation/altium-designer/schematic/annotating-design-components#force_annotate_all_schematics)
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.