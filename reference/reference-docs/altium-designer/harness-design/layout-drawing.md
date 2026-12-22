# Creating the Layout Drawing

_Source: https://www.altium.com/documentation/altium-designer/harness-design/layout-drawing_

Once the harness design has been captured in the form of a [wiring diagram](/documentation/altium-designer/harness-design/wiring-diagram) , the physical representation of the design can be created as a harness layout drawing ( `*.LdrDoc` ). Add this document to the harness project from the *Projects* panel by right-clicking on the project entry and then selecting **Add New to Project » Harness Wiring Diagram** from the context menu (or use the **File » New » Harness Layout Drawing** command from the main menus).
## Setting Up a Harness Layout Drawing Document
Options of a layout drawing document can be configured in the *Properties* panel when no object is selected in the document's design space. The main settings are:
In the **General** region of the panel's **General** tab – select the measurement units that apply to the document and its graphic elements and set the grids to enable easier placement. Altium Designer offers three grid types: visible grid for navigation, snap grid for placement, and snap distance for aiding the creation of connections.
In the **Page Options** region of the panel's **General** tab – configure document sheet size and title block or select from available harness layout drawing templates.
![The General and Parameters tabs of the Properties panel when no object is selected in the harness layout drawing document](../../../reference-pics/Harness_LD_Pnl_Properties_DocumentOptions_General_AD25_3.webp?s14238d1735123647371) ![](../../../reference-pics/Harness_LD_Pnl_Properties_DocumentOptions_Parameters_AD25_3.webp?s8084d1735123692267)
The **General** and **Parameters** tabs of the *Properties* panel when no object is selected in the harness layout drawing document
Setting up a harness layout drawing document is similar to setting up a schematic document ( `*.SchDoc` ) of a PCB design project. Refer to the [Setting Up a Schematic Document](/documentation/altium-designer/schematic/setting-up-document) page to learn more.
Use the **Length Units** drop-down to choose length units for the document. Bundle **Length** and bundle object **Length Value** and **Offset Length** values will be displayed using the selected units. The supported units are **mm** , **cm** , **m** , **in** , and **ft** . Default length units of newly created layout drawing documents can be defined on the [Harness Design – General page](/documentation/altium-designer/preferences/harness-design#general_harness) of the *Preferences* dialog.
To learn more about creating layout drawing document templates, refer to the [Creating Harness Template Documents](/documentation/altium-designer/harness-design/creating-template-documents#creating_wiring_diagram_or_layout_drawing_template) page.
Default properties of harness layout drawing objects can be configured on the [Harness Design – Defaults page](/documentation/altium-designer/preferences/harness-design#defaults_harness) of the *Preferences* dialog. These properties will be applied when placing subsequent objects.
When creating a harness layout drawing document, you can also use text and drawing objects. Working with these objects in a harness layout drawing document is similar to working with them in a schematic document ( `*.SchDoc` ) of a PCB design project. Refer to [Working with Text Objects on a Schematic](/documentation/altium-designer/schematic/text-objects) and [Working with Drawing Objects on a Schematic](/documentation/altium-designer/schematic/drawing-objects) to learn more about these objects.
 
 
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
To check your harness layout drawing for logical, electrical, and drafting violations, a number of violation checks are supported. Refer to the [Validating the Harness Design](/documentation/altium-designer/harness-design/validating) page to learn more.
A harness layout drawing document can be saved in ASCII format, which can be beneficial when sharing. Use the **File » Save As** command and select **Harness Layout ascii (*.LdrDoc)** from the **Save as type** drop-down in the *Save As* dialog that opens. When saving an ASCII layout drawing using the **File » Save** command, the *File Format* dialog will open, alerting you that the ASCII format is used. Choose the ASCII Version in the dialog to keep using this format.
## Importing Data from the Wiring Diagram
Select the **Design » Import Wiring Diagram** command from the main menus to import the design data from the wiring diagram. The component will be placed on the layout drawing sheet in the relative positions defined in the wiring diagram. Connection points associated with components will also be placed next to each component on the layout drawing.
[![A harness layout drawing document with the imported data from the wiring diagram](../../../reference-pics/HarnessDesign_LD_ImportWiringDiagram_AD25.webp?s16904d1735125399488)](../../../reference-pics/HarnessDesign_LD_ImportWiringDiagram_AD25.webp?s16904d1735125399488)
A harness layout drawing document with the imported data from the wiring diagram
After using the command, applied changes are listed in the *Messages* panel ( ![](../../../reference-pics/HarnessDesign_LD_ImportWiringDiagram_Pnl_Messages_AD25.webp?s7800d1735125523370) ).
Any changes in the wiring diagram can be imported into the drawing using the same **Design » Import Wiring Diagram** command.
## Working with Components
Initially, each component is represented on the layout drawing with its symbol. Properties of a placed component can be configured in the *Properties* panel when the component is selected in the design space. The *Properties* panel for a component includes the following tabs:
**General** – general properties of the component, such as designator and comment, location, model representation, parameters, etc.
**Pins** – the list of component pins.
**Cavities** – a read-only view of socket cavities assigned to the component. Cavity assignments can only be modified in the wiring diagram – [learn more](/documentation/altium-designer/harness-design/wiring-diagram#assigning_socket_crimps) .
**Associated Parts** – allows additional parts, such as heatshrink, to be assigned to the component.
[![](../../../reference-pics/Harness_LD_Pnl_Properties_HarnessComponent_AD25.webp?s38000d1735130771585)](../../../reference-pics/Harness_LD_Pnl_Properties_HarnessComponent_AD25.webp?s38000d1735130771585)
When pasting cut/copied harness components on a harness layout drawing, designators of pasted components respect the **Reset Parts Designators On Paste** option from the [Schematic – Graphical Editing page](/documentation/altium-designer/preferences/schematic#graphical_editing) of the *Preferences* dialog. When components are pasted, the numerical part of their designators will reset to `?` when the option is enabled.
### Configuring Representation of a Component
Using the **Graphical Symbol** / **Physical Model** option in the **Model** region of the *Properties* panel (under the **General** tab) when a component is selected, you can toggle between the symbol representation (the component's [symbol](/documentation/altium-designer/components-libraries/creating-schematic-symbol) ) and the 3D model projection (the component's [footprint](/documentation/altium-designer/components-libraries/creating-pcb-footprint) ). Use other settings in the panel's region to configure the representation.
| ❯ ❮ 1 Javascript ID: Harness_LD_HarnessComponent_ModelType_AD25 |
|---|
| A component represented by its schematic symbol The same component represented by the projection of its 3D model |
When using the **Physical Model** representation, use the **Style** options to display the model either as a **Solid** (no lines) or as a **Wireframe** . Use the options of the **Side** drop-down to select the desired side of the model's view (orthogonal and isometric options are available). The below images demonstrate some of the settings with the corresponding results in the design space.
| ❯ ❮ 1 Javascript ID: Harness_LD_HarnessComponent_ModelType_Footprint_Config_AD25 |
|---|
A physical model view can be rotated graphically in the design space by grabbing a rotation handle located at the bottom right of the model view and using the mouse; the **Rotation** field will automatically update (rotation is in 1 degree increments). You can also hold the **`Alt`** key to constrain rotation to 45 degree increments. As a helpful guide, when the view is being rotated with the mouse, the current angle is displayed in the **Status Bar** .
If a design containing models that have been rotated using custom values is opened in a version of Altium Designer prior to 26.9, a backward compatibility warning message will be displayed. You can regenerate the physical models using the previous functionality, i.e. drop-down selections.
For both **Solid** and **Wireframe** styles, the **Zoom** value defines the size of the model view's green bounding box in the design space, and the model view always fits in the bounding box.
Facilitating integration when using [Altium MCAD CoDesigner with harness design projects](/documentation/altium-codesigner/synchronizing-harness-design-project) , 3D models used in physical views of harness components are embedded (in Parasolid format) to the layout drawing document. Any missing 3D models (existing but not embedded) will be embedded after saving the document ( **File » Save** ). This feature is in Open Beta and available when the `HarnessDesign.Embed3DModel` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
**Adding Multiple Physical Model Views**
Use the drop-down arrow to view and edit the properties of a physical view ( ![](../../../reference-pics/PhysicalView_Dropdown_26_9.webp?s12128d1783722549450) ).
Multiple physical model views for a component can be added using the **Add Component View** control in the *Properties* panel ( ![](../../../reference-pics/PhysicalViews_Multiple_26_9.webp?s9808d1783722764632) ).
Additional physical views added for a component can be moved in the design space independently using the drag-and-drop action.
Regardless which physical model view of a component is selected in the design space, the *Properties* panel displays the properties of the component itself.
## Defining Physical Arrangement on a Harness Layout Drawing
All physical connections within the harness are defined as harness bundles (even if a bundle contains just a single wire). Each bundle must start and end at a connection point. At the initial import of harness design data (as described above ), each component has a connection point automatically placed next to it, and this connection point is associated with the component and all of its pins. If required by the design's physical structure, new connection points can be placed, and assigned objects of a connection point can be configured.
To assist in understanding the connectivity of components in the harness layout drawing document, you can display the connectivity graph in the document. When the **Connective Graph** option is enabled on the [System – Navigation page](/documentation/altium-designer/preferences/system#navigation) of the *Preferences* dialog, use the `Alt+Click` shortcut on a component to display the connective graph in the design space ( ![](../../../reference-pics/Harness_LD_ConnectiveGraph_AD25.webp?s13124d1735137588174) ). Clear the graph using the **`Shift+C`** shortcut or the **Clear Filter** command from the right-click menu of the design space.
### Working with Connection Points
To place a new connection point, use the **Place » Connection Point** command from the main menus. Connection points are displayed in the design space as shown below.
![](../../../reference-pics/Harness_LD_ConnectionPoint_AD25.webp?s4988d1735138481507)
Properties of a placed connection point (its location, visual representation, etc.) can be configured in the *Properties* panel when the connection point is selected in the design space.
![The Properties panel when a connection point is selected](../../../reference-pics/Harness_LD_Pnl_Properties_ConnectionPoint_AD25.webp?s14710d1735143070361)
The *Properties* panel when a connection point is selected
Use the **Associated Parts** region of the *Properties* panel for a selected connection point to manage the list of parts associated with the connection point, i.e., physical objects you want to associate with the displayed graphical representation. The 3D model of a part associated with a connection point can be used to represent the connection point in the document. When a connection point is selected, choose **Physical Model** in the **Properties** region of the *Properties* panel, then use the **Associated Part** drop-down in the **Type** region to select the required associated part ( ![](../../../reference-pics/Harness_LD_Pnl_Properties_ConnectionPoint_PhysicalModelView_AD25.webp?s10286d1735201295048) ). The model will be generated and displayed in the document. Use the options in the **Type** region to configure the display of the model ( ![](../../../reference-pics/Harness_LD_Pnl_Properties_ConnectionPoint_PhysicalModelView_Configure_AD25.webp?s21694d1735201444502) ).
Facilitating integration when using [Altium MCAD CoDesigner with harness design projects](/documentation/altium-codesigner/synchronizing-harness-design-project) , 3D models used in physical views of connection points are embedded (in Parasolid format) to the layout drawing document. Any missing 3D models (existing but not embedded) will be embedded after saving the document ( **File » Save** ). This feature is in Open Beta and available when the `HarnessDesign.Embed3DModel` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
#### Assigning Objects to Connection Points
Objects assigned to a connection point can be configured as needed according to your design intent. One or multiple objects (components, splices/taps, 'no connect' objects, and shields with connection) can be assigned to a connection point using the *Add Assigned Objects* dialog accessed by clicking the ![](../../../reference-pics/Harness_LD_Pnl_Properties_ConnectionPoint_AssignedObjects_Btn_Add_AD25.webp?s354d1735208044487) button in the **Assigned Objects** region of the *Properties* panel.
![](../../../reference-pics/Harness_LD_Dlg_AddAssignedObjects_Access_AD25.webp?s12426d1735208134311)
By default, the **Show only unassigned objects** option is enabled in the dialog, and only those objects that are not currently assigned to other connection points are listed. Disable the option to show a list of all objects in the layout drawing.
If an object already assigned to another connection point is selected in the dialog, corresponding warnings and icons will be shown ( ![](../../../reference-pics/Harness_LD_Dlg_AddAssignedObjects_Warning_AD25.webp?s6286d1735208712754) ).
To avoid assigning a splice to more than one connection point, a splice is automatically removed from a connection point if it is already assigned to another connection point.
When a component is assigned to a connection point, a dash-dotted line is displayed in the design space between the component and the connection point, as shown below. In the *Properties* , you can select which component pins are assigned. Click the cell in the **Pins** column of the grid in the **Assigned Objects** region to access the drop-down to select the required component pins.
![](../../../reference-pics/Harness_LD_Pnl_Properties_ConnectionPoint_SelectComponentPins_AD25.webp?s12340d1735209155114)
When dragging one connection point onto another (where valid) in the layout drawing, the two are joined as a single object, with their assigned object lists merged.
### Working with Harness Bundles
To place a new harness bundle, use the **Place » Harness Bundle** command from the main menus (shortcut: `Shift+B` ).
After selecting the command, click a connection point (a red cross appears at the cursor when it is over a connection point's hotspot) to place the start point of the harness bundle. Position the cursor and click to anchor a series of vertex points that define the shape of the harness bundle. After placing the final vertex point at another connection point's hotspot, right-click to complete placement.
By default, a harness bundle is placed using **Any Angle** placement mode. When placing a harness bundle, press `Shift+Spacebar` to cycle through placement modes. The mode specifies how corners are created when placing bundles and the angles at which bundles can be placed. While in the **90 Degree** or **45 Degree** mode (true orthogonal modes), press `Spacebar` to cycle between the start and end sub-modes. The current mode and sub-mode are shown in the Status Bar.
[![An example of a harness bundle placed between connection points CP1 and CP_P2.](../../../reference-pics/Harness_LD_Bundle_AD25.webp?s3862d1735288388754)](../../../reference-pics/Harness_LD_Bundle_AD25.webp?s3862d1735288388754)
An example of a harness bundle placed between connection points CP1 and CP_P2.
When placed and selected, a harness bundle’s vertices can be dragged to change the angle between two adjacent sections.
When harness bundles are connected to a connection point, the currently unassigned splices will automatically be assigned to the connection point according to the wiring diagram.
A connection point can be placed right on an existing harness bundle. This splits the original harness bundle into two separate bundles.
When a connection point that splits a bundle on a layout drawing in two is removed, the two bundles are automatically merged into a single bundle object.
Properties of a placed harness bundle (location, visual representation, etc.) can be configured in the *Properties* panel when the harness bundle is selected in the design space.
![The Properties panel when a harness bundle is selected](../../../reference-pics/Harness_LD_Pnl_Properties_HarnessBundle_AD25.webp?s13772d1735216239190)
The *Properties* panel when a harness bundle is selected
Each harness bundle will automatically contain the objects (wires and/or cables) according to the connectivity defined in the wiring diagram. These objects are listed in the **Bundle Objects** region of the *Properties* panel when the bundle is selected. Click an object in this list to highlight all bundles the selected object passes through.
[![](../../../reference-pics/Harness_LD_Bundle_HighlightObject_AD25.webp?s21036d1735221151737)](../../../reference-pics/Harness_LD_Bundle_HighlightObject_AD25.webp?s21036d1735221151737)
In the case of a sophisticated, branched physical structure of a bundle, you might need to change the assignment of a wire to another bundle. Use the drop-down in the **Bundle Objects Assignment** region of the *Properties* panel when the required bundle is selected in the design space to update the wire assignment for this bundle as needed.
Using the **Length** field in the panel's **Properties** region, you can define the length of the selected bundle. Lengths of wires and cables that pass through bundles are calculated based on **Length** values of these bundles. Calculated values of wire/cable length are shown in the **Length Value** column of the grid in the panel's **Bundle Objects** region.
#### Adding a Wire Segment View
The wire segment view displays the wires that are inside the segment, i.e. individual wires, twisted pairs of wires, and wires that are part of cables. This allows you to see exactly how the wires physically fit together inside the harness bundle segment. Each wire is labeled and colored using the wire's defined color, as well as its thickness based on the value for its **Thickness** parameter (defined on the wiring diagram ( `*.WirDoc` )). You can place a segment view of a placed bundle segment into a layout drawing ( `*.LdrDoc` ) using the **Add Segment View** command in the **Model** region of the *Properties* panel. The **Segment View** region then displays a drop-down in which you can select the **Zoom** level for the added view. The design space zooms into the view as shown in the example slideshow below. To delete a segment view, use the **Delete** command in the **Segment View** region. Click to select the view and move it to the desired location on the design space.
[![](../../../reference-pics/Layout_AddSegmentView1_AD26_9.webp?s12798d1783711923204)](../../../reference-pics/Layout_AddSegmentView1_AD26_9.webp?s12798d1783711923204)
Click **Add Segment View** to add a new view.
[![](../../../reference-pics/Layout_SegmentView_Zoom_AD26_9.webp?s26878d1783711970236)](../../../reference-pics/Layout_SegmentView_Zoom_AD26_9.webp?s26878d1783711970236)
The **Zoom** drop-down lets you choose the zoom level required for the segment view.
[![](../../../reference-pics/Layout_SegmentView_WireProperties1_AD26_9.webp?s24806d1783712007299)](../../../reference-pics/Layout_SegmentView_WireProperties1_AD26_9.webp?s24806d1783712007299)
Wire properties from the wiring diagram are transferred to the segment view, as shown for W9.
[![](../../../reference-pics/Layout_SegmentView_Delete1_AD26_9.webp?s9332d1783712044970)](../../../reference-pics/Layout_SegmentView_Delete1_AD26_9.webp?s9332d1783712044970)
To remove the segment view, click **Delete** .
#### Adding a Break Point
A break point, which is used as an indication that the bundle is Not to Scale (NTS) can be placed on a harness bundle. The bundle will display a break symbol in the middle of its longest segment as shown in the first image below, and the properties will display the **Drawn Length** . To place a break, enable the **Add Break Symbol** option in the **Properties** region of the bundle properties. Harness coverings that cover a harness bundle with a break point will also display the break in the same location. If the harness covering ends at the harness bundle break point, the covering will be drawn slightly longer, as shown in the second image.
![](../../../reference-pics/Harness_LD_Bundle_BreakPoint_1_AD26_9.webp?s16920d1785249281489)
A placed break point on a bundle
![](../../../reference-pics/Harness_LD_Bundle_BreakPoint_2_AD26_9.webp?s16920d1785249281489)
A placed covering over a placed break point
If desired, you can override the calculated length for a wire/cable. Enter the required **Offset Length** or choose **Manual** in the drop-down in the **Length Type** column to define the required absolute length manually.
For wires whose length was defined in an MCAD tool and then pulled into Altium Designer using the MCAD CoDesigner, the **MCAD CoDesigner** entry will be shown in the **Length Type** entry. In this case, the **Offset Length** cannot be defined but you can override the length value by selecting **Manual** from the drop-down ( ![](../../../reference-pics/HD_Pnl_Properties_HarnessBundle_LengthType_MCADCoD_AD25.webp) ). Learn more about [Synchronizing a Harness Design Project](/documentation/altium-codesigner/synchronizing-harness-design-project) using MCAD CoDesigner.
The units with which a bundle's **Length** value and **Length Value** and **Offset Length** values of its objects are shown in the *Properties* panel when the bundle is selected are specified using the **Length Units** drop-down on the **General** tab of the *Properties* panel when no object is selected in the document.
**Bundles with Wires from Split Cables**
All harness bundles that include wires from a split harness cable are highlighted on the layout drawing when the cable is selected in the **Bundle Objects** region of the *Properties* panel. The length of a split cable is determined by the length of the longest wire.
| ❯ ❮ 1 Javascript ID: Harness_SplitCable_AD25 |
|---|
| Cable C1 is split between different connectors. When clicking the cable entry in the Bundle Objects region of the Properties panel for the selected bundle, all bundles that include wires from C1 are highlighted. The length of the cable is determined by the length of the longest wire (in this case, the wires that pass through bundles B1 and B3 are the longest). |
**No Connect Objects Within a Cable**
If the wiring diagram includes 'no connect' objects within a cable, there is no need to add these objects to connection points in the layout drawing. The harness bundle will correctly recognize objects of the cable. See an example in the images below.
| ❯ ❮ 1 Javascript ID: Harness_CableNoConnect_AD25 |
|---|
| A cable in the wiring diagram document contains unconnected wires (W4 and W5). The 'no connect' objects are not assigned to the connection points in the layout drawing. However, the bundle correctly recognizes all objects of the cable (including wires W4 and W5). |
**Jumper Wires**
Jumper wires can be displayed in the layout drawing. When the wiring diagram of a harness project includes a wire that connects cavities of the same harness connector, this wire is shown in the *Properties* panel as an object of the harness bundle that corresponds to the harness connector on the project's layout drawing when the harness bundle is selected in the design space.
[![](../../../reference-pics/Harness_JumperWire_WD_AD26_3.webp?s6682d1768386782115)](../../../reference-pics/Harness_JumperWire_WD_AD26_3.webp?s6682d1768386782115)
In this harness design example, wire W7 connects cavities of the same connector (P3) in the wiring diagram and, therefore, is considered a jumper wire.
[![](../../../reference-pics/Harness_JumperWire_LD_AD26_3.webp?s6682d1768386782115)](../../../reference-pics/Harness_JumperWire_LD_AD26_3.webp?s6682d1768386782115)
In the layout drawing of the design, wire W7 is listed as a bundle object of the bundle connected to P3.
#### Reassigning Bundle Objects
You can reassign bundle objects in a layout drawing, where a wire could traverse more than one path between its source and destination connectors. By default, that wire will automatically be assigned to the shortest bundle path, but you have the ability to override this. The **Assign Objects to Bundle** control appears at the bottom of the **Bundle Objects** section of the *Properties* panel (with the Bundle selected in the design space), and only when an alternative routing path exists. The *Assign Objects to Bundle* dialog opens in which you can select objects (wires/cables) to move between the applicable and valid bundles.
[![](../../../reference-pics/Layout_AssignObjectstoBundle1_AD26_9.webp?s18078d1783711316221)](../../../reference-pics/Layout_AssignObjectstoBundle1_AD26_9.webp?s18078d1783711316221)
#### Covering Harness Bundles
A harness covering object ( **Place » Harness Covering** ) can be placed over a harness bundle. The length of the covering can be graphically modified in the design space during or after placement.
After selecting a harness covering placement command, an orange dot will appear in the design space when the cursor is over a harness bundle, which signifies that the harness covering can be placed (a gray dot signifies that a harness covering cannot be placed at that specific place). Click where you want the covering to begin, then move the cursor along the bundle to the point you want the covering to end, then click again. Harness coverings can overlap one another, as demonstrated in the video below. Also, you can apply/extend a harness covering over a junction point (a connection point in the layout drawing where two or more bundles come together). This removes the need to have separate harness coverings between junction points in a section that contains several connectors.
The start of a covering is taken as the left-most, top-most point of its path, and the path includes only the bundles the covering lays on.
Properties of a placed harness covering can be configured in the *Properties* panel when the harness covering is selected in the design space.
![The Properties panel when a harness covering is selected](../../../reference-pics/Harness_LD_Pnl_Properties_HarnessCovering_AD26_9.webp?s16316d1785246126289)
The *Properties* panel when a harness covering is selected
You can define the size of a harness covering object relative to the size of the bundle it is covering (the bundle's **Line Width** ) using the **Size** drop-down in the *Properties* panel. Scroll through the images below to see examples of different sized harness coverings with various harness bundle sizes.
[![](../../../reference-pics/Harness_LD_HarnessCovering_Size1_AD26_9.webp?s16038d1785247578761)](../../../reference-pics/Harness_LD_HarnessCovering_Size1_AD26_9.webp?s16038d1785247578761)
[![](../../../reference-pics/Harness_LD_HarnessCovering_Size2_AD26_9.webp?s16038d1785247578761)](../../../reference-pics/Harness_LD_HarnessCovering_Size2_AD26_9.webp?s16038d1785247578761)
[![](../../../reference-pics/Harness_LD_HarnessCovering_Size3_AD26_9.webp?s16038d1785247578761)](../../../reference-pics/Harness_LD_HarnessCovering_Size3_AD26_9.webp?s16038d1785247578761)
Once a harness covering is placed in the layout drawing, you can assign a library component to it (or, if a component is already assigned to the harness covering, you can select another component). To do this, select the harness covering and click the ![](../../../reference-pics/Pnl_Properties_HarnessWire_DesignItemID_Btn_Replace_AD23_6.webp?s140d1785241930757) button at the right of the **Design Item ID** field in the **General** region of the *Properties* panel. In the *Replace* dialog that opens, browse to and select the required component. The placed harness covering will be updated with parameters of the chosen component.
## Adding Layout Labels
Physical labels can be placed into the layout drawing ( **Place » Layout Label** ).
![](../../../reference-pics/Harness_LD_LayoutLabel_AD25.webp?s4438d1735296995910)
Properties of a placed layout label (its designator, text, visual representation, etc.) can be configured in the *Properties* panel when the layout label is selected in the design space.
![The Properties panel when a layout label is selected](../../../reference-pics/Harness_LD_Pnl_Properties_LayoutLabel_AD25.webp?s13294d1735297436858)
The *Properties* panel when a layout label is selected
When defining the label's text in the **Text** field, use `Ctrl+Enter` or `Shift+Enter` to add a new line of text. Enable **Show only first line** to display only the first line of the **Text** field in the design space. The layout label text also can be aligned according to your needs using the **Alignment** controls.
| ❯ ❮ 1 Javascript ID: Harness_LD_LayoutLabel_TextOptions_AD25 |
|---|
### Adding Layout Labels to Bundles
Layout labels automatically observe the orientation of an attached harness bundle. The layout label 'snaps' to the bundle in order to mimic the orientation and path. During or after placement of the layout label, press the `Spacebar` to rotate the label in increments of 90 degrees at a time or update the **Rotation** value in the *Properties* panel.
If you do not want the label to follow the orientation of the bundle (i.e. not 'snapped'), press the `Alt` key during placement to place the label in the required location, as shown in the video below.
When the bundle that includes a 'snapped' label is moved, the layout label position is recalculated and follows the bundle.
To display the label text in the BOM, you can enable the **Label Text** column in the project's [ActiveBOM document](/documentation/altium-designer/activebom) ( ![](../../../reference-pics/Harness_LabelText_ActiveBOM_AD25.webp?s19800d1784285153206) ) or the BOM table in the [manufacturing drawing](/documentation/altium-designer/harness-design/manufacturing-drawing) ( ![](../../../reference-pics/Harness_LabelText_Draftsman_BOMTable_AD25.webp?s32568d1784285203269) ). Note that the layout label's **Type** property must be set to **Standard** for it to appear in the BOM ( ![](../../../reference-pics/Harness_LD_Pnl_Properties_LayoutLabel_Type_Standard_AD25.webp?s5980d1784285259025) ).
Once a layout label is placed in the layout drawing, you can assign a library component to it (or, if a component is already assigned to the layout label, you can select another component). To do this, select the layout label and click the ![](../../../reference-pics/Pnl_Properties_HarnessWire_DesignItemID_Btn_Replace_AD23_6.webp?s140d1768402902637) button at the right of the **Design Item ID** field in the **General** region of the *Properties* panel. In the *Replace* dialog that opens, browse to and select the required component. The placed layout label will be updated with parameters of the chosen component.
## Updating Layout Drawing Objects from Libraries
The following objects can be updated from their source Workspace library:
Harness components
Parts associated with harness components
Parts associated with connection points
Harness coverings
Layout labels
When an object is selected, the information about the linked Workspace component can be found in the *Properties* panel (e.g., the **Associated Parts** tab for a harness component's associated parts or the **General** region for a layout label).
If there is a later revision of the Workspace component available, the entry for the revision status will reflect this using the text **Out of date** . At the individual object level, the link can be updated to the latest revision of the Workspace component by clicking the ![](../../../reference-pics/Harness_Pnl_Properties_Component_Btn_UpdateToTheLatestRevision.webp?s214d1768393354110) button.
![An example of indicating an out-of-date harness component revision](../../../reference-pics/Harness_Pnl_Properties_Component_LD_OutOfDate.webp?s10146d1768395263126) ​
An example of indicating an out-of-date harness component revision
The *Update from Libraries* feature ( **Tools » Update from Libraries** ) can also be used to update out-of-date components linked to the objects listed above. Note that for an object be included into the update using the *Update from Libraries* feature, a component assigned to the object must include a link to a schematic symbol.
[![](../../../reference-pics/Harness_UpdateFromLibrary_LD_AD26_3.webp?s40908d1768395438194)](../../../reference-pics/Harness_UpdateFromLibrary_LD_AD26_3.webp?s40908d1768395438194)
## Annotating Harness Layout Drawing Objects
Use the commands in the **Tools » Annotation** menu to annotate the following objects in the harness layout drawing document:
Harness components
Connection points
Harness bundles
Harness coverings
Layout labels
![](../../../reference-pics/Harness_LD_AnnotationCommands_AD25.webp?s4506d1735302207265)
Annotating objects in a harness layout drawing document is similar to annotating components in a schematic document ( `*.SchDoc` ) of a PCB design project. Use the following links to learn more about annotation commands available for a harness layout drawing document:
[Annotate Harness Layout Drawings](/documentation/altium-designer/schematic/annotating-design-components#schematic_annotation)
[Reset Harness Layout Drawing Designators](/documentation/altium-designer/schematic/annotating-design-components#reset_schematic_designators)
[Reset Duplicate Harness Layout Drawing Designators](/documentation/altium-designer/schematic/annotating-design-components#reset_duplicate_schematic_designators)
[Annotate Harness Layout Drawings Quietly](/documentation/altium-designer/schematic/annotating-design-components#annotate_schematics_quietly)
[Force Annotate All Harness Layout Drawings](/documentation/altium-designer/schematic/annotating-design-components#force_annotate_all_schematics)
## Cross Probing between Wiring Diagram and Layout Drawing
Cross-probing between the wiring diagram and layout drawing of a harness project is supported. The **Cross Probe** command can be accessed on the **Tools** main menu and the right-click menu in the design space.
Cross-probing can be performed:
Between components in the wiring diagram and layout drawing.
From a wire in the wiring diagram to the bundle(s) through which this wire passes in the layout drawing.
From a bundle in the layout drawing to the wire(s) that pass through this bundle in the wiring diagram.
| ❯ ❮ 1 Javascript ID: Harness_CrossProbe_AD25 |
|---|
| Cross-probing from a component in the wiring diagram to the corresponding component in the layout drawing. Cross-probing from a component in the layout drawing to the corresponding component in the wiring diagram. Cross-probing from a wire in the wiring diagram to the corresponding bundles in the layout drawing. Cross-probing from a bundle in the layout drawing to the corresponding wires in the wiring diagram. |
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.