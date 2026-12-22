# Harness Design

_Source: https://www.altium.com/documentation/altium-designer/harness-design_

The harness design functionality allows engineers of various types (involved in the product design process) to work in Altium Designer. It brings comprehensive harness design support into the same environment as PCB and system design, removing the previous heavy reliance on third-party software.
The harness design functionality allows you to create a full wiring harness design, from individual pin-to-pin connections to manufacturing documentation. A harness design can be created as a standalone project or as part of a [multi-board project](/documentation/altium-designer/multi-board-design) . In the latter case, the logical connections between PCBs in the multi-board project define the connectivity within the harness.
The harness design functionality is available when the `System.HarnessDesignAvailable` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
When you access a harness project in view-only mode, no updates to the project and its documents are allowed/accessible. When a harness project or its document is opened in view-only mode, the *Projects* panel or the document's design space, respectively, will display **View Only** ( ![](../../reference-pics/HD_ViewOnlyMode_AD25.webp?s19852d1739974068836) ). Note that while you cannot modify anything in view-only mode, you can generate outputs, such as PDFs, of source documents and defined outputs from associated OutJobs.
View-only mode for harness projects is available when the `System.ViewOnlyMode.Support` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
If you'd like to learn by watching, check out the [Harness Design video playlist](https://www.youtube.com/playlist?list=PL3aaAq2OJU5HFt6jY5DkhwET7yLs9Pc8H) in the Altium Academy.
## Structure of a Harness Design Project
A new harness design project ( `*.PrjHar` ) can be created in the same way as a PCB or multi-board design project. Select the **File » New » Project** command from the main menus to open the *Create Project* dialog. Select the **<Empty>** entry or an available project template under the **Harness** entry in the **Project Type** region of the dialog.
[![](../../reference-pics/Harness_Dlg_CreateProject_Harness_AD25.webp)](../../reference-pics/Harness_Dlg_CreateProject_Harness_AD25.webp)
To learn about creating a new project, refer to the Creating Projects and Documents page.
Both Workspace and local templates are supported when creating a new harness design project. Refer to the Creating a Project Template page to learn more.
A harness design project supports the following documents:
[Harness wiring diagram](/documentation/altium-designer/harness-design/wiring-diagram) ( `*.WirDoc` ) – individual wires and cables are placed to create the required physical connections within the harness.
[Harness layout drawing](/documentation/altium-designer/harness-design/layout-drawing) ( `*.LdrDoc` ) – the wires and cables are arranged to represent the physical construction of the harness.
ActiveBOM ( *.BomDoc ) – contains the following entities: The source for BOM data in a harness design project is the project's layout drawing. So, if the wiring diagram of your harness design has changed and this change should be reflected in the BOM, the layout drawing must be updated first.
 
 
C
o
n
n
e
c
t
o
r
s
 
a
n
d
 
t
h
e
i
r
 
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
 
p
a
r
t
s
 
 
A
s
s
o
c
i
a
t
e
d
 
p
a
r
t
s
 
o
f
 
s
p
l
i
c
e
s
 
 
A
s
s
o
c
i
a
t
e
d
 
p
a
r
t
s
 
o
f
 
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
 
 
C
a
v
i
t
i
e
s
 
 
L
a
y
o
u
t
 
l
a
b
e
l
s
 
 
H
a
r
n
e
s
s
 
c
o
v
e
r
i
n
g
s
 
 
W
i
r
e
 
a
n
d
 
c
a
b
l
e
s
,
 
a
s
 
w
e
l
l
 
a
s
 
t
h
e
i
r
 
l
e
n
g
t
h
 
v
a
l
u
e
s
 
F
o
r
 
[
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
h
a
r
n
e
s
s
-
d
e
s
i
g
n
/
w
i
r
i
n
g
-
d
i
a
g
r
a
m
#
p
l
a
c
i
n
g
_
h
a
r
n
e
s
s
_
c
o
m
p
o
n
e
n
t
)
 
,
 
t
h
e
 
*
*
L
e
n
g
t
h
*
*
 
c
o
l
u
m
n
 
i
n
 
t
h
e
 
A
c
t
i
v
e
B
O
M
 
d
o
c
u
m
e
n
t
 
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
 
t
o
t
a
l
 
l
e
n
g
t
h
 
f
o
r
 
w
i
r
e
s
/
c
a
b
l
e
s
 
o
f
 
t
h
e
 
s
a
m
e
 
B
O
M
 
i
t
e
m
 
r
a
t
h
e
r
 
t
h
a
n
 
t
h
e
i
r
 
i
n
d
i
v
i
d
u
a
l
 
l
e
n
g
t
h
s
.
[Draftsman document](/documentation/altium-designer/harness-design/manufacturing-drawing) ( `*.HarDwf` ) – read-only views of the wiring diagram, layout drawing, and BOM are imported, and any additional information required for the manufacturing of the harness is added.
[Output Job file](/documentation/altium-designer/preparing-for-manufacture/output-jobs) ( `*.OutJob` ) – a set of required outputs for your harness design can be pre-configured using an Output Job file. Each output is configured with its own settings and its own output format, for example, output to a file or to a printer. The same Output Job file configured for a harness design project can then be reused between designs, saving time and effort in preparing outputs for each new design. While Output Job files facilitate streamlined preparation and generation of outputs, your harness design outputs can also be generated directly from the project documents (e.g., using the **File » Print** command for a wiring diagram or layout drawing document or **Reports » Bill of Materials** command for an ActiveBOM document). Outputs configured in Output Job files can also be generated using the Project Releaser. The harness design release process is automated and repeatable. One-touch releasing enables you to release your design projects without the risks associated with manual release procedures. From taking a snapshot of the design files through validation and output generation, there is no interaction. If a part of the process fails, the release fails. Additionally, you can review all generated data before final release to a nominated folder/Zip. Learn more about [Design Project Release](/documentation/altium-designer/preparing-for-manufacture/design-release) . The ability to release a harness design is available when the `HarnessDesign.ProjectReleaser` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . Outputs Supported for a Harness Design **Documentation Outputs** Harness Wiring Diagram Prints Harness Layout Drawing Prints Draftsman Learn more about [Preparing Printed Data](/documentation/altium-designer/preparing-for-manufacture/output-jobs/printed-data) **Report Outputs** Bill of Materials BOM Compare Manufacturing Data Export Comments Learn more about [Preparing Reports](/documentation/altium-designer/preparing-for-manufacture/output-jobs/reports) **Validation Outputs** BOM Checks Components states Configuration compliance Learn more about [Preparing Validation Reports](/documentation/altium-designer/preparing-for-manufacture/output-jobs/validation-reports) **PostProcess Outputs** Copy files Learn more about [Preparing PostProcess Outputs](/documentation/altium-designer/preparing-for-manufacture/output-jobs/postprocess-outputs)
The set of Altium Designer's example projects includes a sample harness design project ( `Harness_Demo_Prj.PrjHar` in the `C:\Users\Public\Documents\Altium\AD<Solution/Version>\Examples\Harness Demo MB\Harness_Demo_Prj` folder by default), which is associated with a multi-board demo project ( `\Examples\Harness Demo MB\Harness_Demo_MB\Harness_Demo_MB.PrjMbd` ), so you can take harnesses for a test drive straight out of the box.
### Adding a Harness Design Project to a Multi-board Project
A harness design project can (but does not need to be) be included as part of a multi-board project. To do this, open a multi-board project with a schematic document that contains at least one harness connection object. Ensure that the harness definition has been completed: harness connector parts assigned, harness connector ↔ PCB pin connections specified, and harness connector ↔ harness connector connections specified.
To learn more, refer to the [Working with Connections](/documentation/altium-designer/multi-board-design/logical-system/schematic-connections) page.
Refer to the [Defining the Wiring Diagram](/documentation/altium-designer/harness-design/wiring-diagram) page for information about how to start to work with a harness project without including it in a multi-board project.
Add the harness project to the multi-board project by right-clicking on the multi-board project entry in the *Projects* panel, selecting **Add Existing to Project** , and then browsing to and selecting the local `*.PrjHar` file. The harness project will appear in the *Projects* panel within the multi-board project structure.
[![Add a created harness project to the related multi-board project.](../../reference-pics/Harness_AddExistingHarnessProject_AD25.webp)](../../reference-pics/Harness_AddExistingHarnessProject_AD25.webp)
Add a created harness project to the related multi-board project.
If a harness design project is already open, it can be added to the multi-board project using the drag-and-drop action. Drag the entry of the harness project to the multi-board project structure in the *Project* panel to include the harness design in this multi-board project. ![](../../reference-pics/Harness_ProjectDragNDrop_AD25.webp)
To add an existing harness project saved in a Workspace to a multi-board project, open the harness project from the Workspace first ( **File » Open Project** ) to create its local working copy and then add it to the multi-board project as described above.
## Creating a Harness Design – Example Guide
The collapsible sections below provide step-by-step instructions for creating a simple three-component harness design from scratch.
[![](../../reference-pics/Harness_ExGuide_AD25_3.webp?s87704d1737724567350)](../../reference-pics/Harness_ExGuide_AD25_3.webp?s87704d1737724567350)
**Creating a Harness Design Project**
1. Select the **File » New » Project** command from the main menus. ![](../../reference-pics/Harness_ExGuide_Dlg_CreateProject_Access_AD25.webp)
2. The *Create Project* dialog will open. In this dialog: ![](../../reference-pics/Harness_ExGuide_Dlg_CreateProject_AD25.webp)
  1. In the **Locations** list, select the entry for your Workspace (or the **Local Projects** entry if you are not using a Workspace).
  2. In the **Project Type** list, choose the **<Empty>** entry under the **Harness** type.
  3. Enter a suitable name in the **Project Name** field, e.g., `Harness_Project` .
  4. Set other options on the right-hand side of the dialog as required (e.g., the storage folder).
3. Click the ![](../../reference-pics/creating-project-schematic-document__Tutorial_Dlg_CreateProject_Btn_Create_AD24.webp) button at the bottom right of the dialog to close it and create the project.
An entry for the new project, `Harness_Project.PrjPCB` , will appear in the *Projects* panel.
![](../../reference-pics/Harness_ExGuide_Pnl_Projects_ProjectCreated_AD25.webp)
**Defining the Wiring Diagram**
*Main page:* [Defining the Wiring Diagram](/documentation/altium-designer/harness-design/wiring-diagram)
1. Right-click on the project entry in the *Projects* panel then select the **Add New to Project » Harness Wiring Diagram** command from the context menu. A blank wiring diagram sheet named `Harness Wiring Diagram1.WirDoc` will open in the design space and an entry for this document will appear linked to the project in the *Projects* panel under the **Source Documents** entry. [![](../../reference-pics/Harness_ExGuide_AddNewWD_1_AD25.webp)](../../reference-pics/Harness_ExGuide_AddNewWD_1_AD25.webp) [![](../../reference-pics/Harness_ExGuide_AddNewWD_2_AD25.webp)](../../reference-pics/Harness_ExGuide_AddNewWD_2_AD25.webp)
2. To save the new wiring diagram document locally, select the **Save As** command from the right-click menu of the document entry in the *Projects* panel. The *Save As* dialog will open, ready to save the document in the same location as the project file. Type the name `Harness Wiring Diagram` in the **File name** field and click the **Save** button. There is no need to type in the file extension as it will be added automatically. [![](../../reference-pics/Harness_ExGuide_WD_SaveAs_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_SaveAs_AD25.webp)
3. Because a new document was added to the project, the project file has changed. Right-click on the project entry in the *Projects* panel then select **Save** from the context menu to save the project locally. ![](../../reference-pics/Harness_ExGuide_SaveProjectLocally_AD25.webp) To navigate in a wiring diagram, use `Ctrl+Mouse Wheel` to zoom in and out and `Right-Click, Hold&Drag` to pan. There are also a number of useful commands in the **View** main menu, such as **Fit All Objects** ( `Ctrl+PgDn` ).
4. Place connector components on the wiring diagram. Normally, you would use components from your own libraries accessed from the *Components* panel. In this example, models supplied with manufacturer parts will be used directly.
  1. Open the *Manufacturer Part Search* panel. To do this, click the ![](../../reference-pics/Btn_Panels_AD24.webp) button at the bottom right of the design space and select **Manufacturer Part Search** from the menu.
  2. In the **Search** field at the top of the panel, type `SLW-107-0-1-G-S` and press `Enter` . Search results will be presented in the panel. For this example, a part with a schematic symbol model is needed. Parts with models are indicated with the ![](../../reference-pics/searching-acquiring-components__Pnl_MPS_Icn_ModelGeneric_AD24_10.webp) icon in the list. [![](../../reference-pics/Harness_ExGuide_Pnl_MPS_Search_AD25.webp)](../../reference-pics/Harness_ExGuide_Pnl_MPS_Search_AD25.webp)
  3. Select the found part, right-click it, and select the **Place** command from the context menu. The cursor will automatically move to be within the bounds of the wiring diagram and change to a crosshair, with a symbol of the connector floating on it. You are now in component placement mode. If you move the cursor around, the connector will move with it. ***Do not place the connector yet!*** [![](../../reference-pics/Harness_ExGuide_Pnl_MPS_Place_AD25.webp)](../../reference-pics/Harness_ExGuide_Pnl_MPS_Place_AD25.webp)
  4. While the connector is still floating on the cursor, press the `Tab` key to open the *Properties* panel. As the most-used field, the **Designator** field will be automatically highlighted in the panel, ready for editing. The *Manufacturer Part Search* panel can be closed at this stage.
  5. Type `P1` in the **Designator** field and confirm that the visibility control for the **Comment** field is set to visible (shown as ![](../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Title_Btn_Visibility.webp) ). Note that each region of the *Properties* panel can be individually expanded or collapsed, which means your panel might look different. ![](../../reference-pics/Harness_ExGuide_Component_Pnl_Properties_Designator_Comment_AD25.webp)
  6. Leave all other fields at their default values, then click the pause button in the design space ( ![](../../reference-pics/capturing-schematic__PauseProcess.webp) ) to return to component placement.
  7. Use the `Spacebar` to rotate the component by 90 degrees and the `X` and `Y` keys to flip it horizontally and vertically, respectively.
  8. Move the cursor, with the connector symbol attached, to position the connector in the top right part of the sheet. Once you are happy with the component's location, click to place it in the document. If you need to change the location or orientation of a placed component, use `Click, Hold&Drag` on the component to move it to the required location. During the drag, you can use the `Spacebar` , `X` , and `Y` keys. [![](../../reference-pics/Harness_ExGuide_WD_ComponentPlacement_P1_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_ComponentPlacement_P1_AD25.webp)
  9. Move the cursor and you will find that a copy of the connector has been placed in the document, and you are still in component placement mode with the connector symbol floating on the cursor. This feature allows you to place multiple instances of the same component.
  10. You are ready to place the second connector. This connector is the same as the previous one so there is no need to edit its attributes before you place it. Altium Designer will automatically increment the component designator when you place multiple instances of the same component. In this case, the next connector will automatically be designated P2.
  11. Place the second and third connectors according to the image below. [![](../../reference-pics/Harness_ExGuide_WD_ComponentPlacement_P2P3_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_ComponentPlacement_P2P3_AD25.webp)
  12. Since all connectors have been placed, exit component placement by right-clicking or pressing the `Esc` key. The cursor will revert back to a standard arrow.
5. Component pins are connected using physical wires. ❯ ❮ [![](../../reference-pics/Harness_ExGuide_WD_PlaceWires1_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_PlaceWires1_AD25.webp) [![](../../reference-pics/Harness_ExGuide_WD_PlaceWires2_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_PlaceWires2_AD25.webp) [![](../../reference-pics/Harness_ExGuide_WD_PlaceWires3_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_PlaceWires3_AD25.webp) [![](../../reference-pics/Harness_ExGuide_WD_PlaceWires4_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_PlaceWires4_AD25.webp) ~~Javascript~~ ID: **Harness_ExGuide_WD_PlaceWires_AD25**
  1. Select the **Place » Harness Wire** command from the main menus.
  2. Click the connection point of pin P1-1 (a red cross appears at the cursor when it’s over a pin connection point) to place the start point of the wire, and then click the connection point of pin P2-1 to place the endpoint of the wire.
  3. Similarly, connect other pins of P1 and P2 (P1-2 ↔ P2-2, P1-3 ↔ P2-3, etc.).
  4. Once the wires are placed, right-click to exit the command.
6. Additional wires should be connected to the placed wires. In such cases, a splice or tap should be placed first. Splices will be used in this example. [![](../../reference-pics/Harness_ExGuide_WD_Splices_Placed_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_Splices_Placed_AD25.webp)
  1. Select the **Place » Splice** command from the main menus.
  2. Press the `Tab` key to open the *Properties* panel to edit splice properties.
  3. Type in `SPL1` in the **Designator** field of the *Properties* panel.
  4. Click the pause button in the design space ( ![](../../reference-pics/capturing-schematic__PauseProcess.webp) ) to return to splice placement.
  5. Place five splices on previously placed wires, as shown in the image below. Each wire will be split in two by the splice.
  6. Once the splices are placed, right-click to exit the command.
7. Place additional wires ( **Place » Harness Wire** ) between the placed splices and pins of P3, as shown in the image below. By default, a wire is placed in 90-degree placement mode. In this mode, press the `Spacebar` to change the direction of the wire being placed if required. [![](../../reference-pics/Harness_ExGuide_WD_PlaceAddWires_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_PlaceAddWires_AD25.webp)
8. Place additional unconnected wires to pins P3-6 and P3-7 and mark them as unconnected. ❯ ❮ [![](../../reference-pics/Harness_ExGuide_WD_UnconnectedWires1_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_UnconnectedWires1_AD25.webp) [![](../../reference-pics/Harness_ExGuide_WD_UnconnectedWires2_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_UnconnectedWires2_AD25.webp) ~~Javascript~~ ID: **Harness_ExGuide_WD_UnconnectedWires_AD25**
  1. Select the **Place » Harness Wire** command from the main menus.
  2. Click the connection point of pin P3-6 to place the start point of the wire and then click a point in the design space away from other objects at the left of the pin to place the endpoint of the wire, as shown below.
  3. Right-click to finish placement of the wire. Note that the unconnected wire end is indicated with a solid square.
  4. Click the connection point of pin P3-7 to place the start point of the wire, and then click a point in the design space away from other objects at the left of the pin to place the endpoint of the wire, as shown below.
  5. Right-click to finish placement of the wire.
  6. Since a wire should not be left unconnected, no connect objects should be placed at the unconnected ends of wires. Select the **Place » No Connect** command from the main menus.
  7. During placement, press the `Spacebar` to set the location of the no connect object's name.
  8. Place a no connect object ( `Nc1` and `Nc2` ) at each unconnected wire end.
9. Configure the display of the wire between pin P1-1 and splice SPL1. Double-click the wire in the design space to open the *Properties* panel. ![](../../reference-pics/Harness_ExGuide_WD_Wire_Pnl_Properties_Designator_Comment_Color_AD25_3.webp?s10186d1737651785934)
  1. Set the wire's **Designator** to `W1-A` .
  2. Disable visibility of the wire's comment by clicking the visibility icon at the right of the **Comment** field (the icon should be shown as ![](../../reference-pics/Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp) ).
  3. Set the red wire color by clicking the color swatch in the **Value** column for the **Color** parameter in the **Parameters** region and selecting the color in the pop-up that appears.
10. Configure the display of other placed wires, as shown in the image below. To change the location of a wire designator in the document, use `Click, Hold&Drag` on it in the design space. [![](../../reference-pics/Harness_ExGuide_WD_Complete_AD25.webp)](../../reference-pics/Harness_ExGuide_WD_Complete_AD25.webp)
11. Save the wiring diagram document locally by right-clicking its entry in the *Projects* panel and selecting **Save** from the context menu. ![](../../reference-pics/Harness_ExGuide_WD_Pnl_Projects_Save_AD25.webp)
12. Close the wiring diagram document by right-clicking its entry in the *Projects* panel and selecting **Close** from the context menu.
**Creating the Layout Drawing**
*Main page:* [Creating the Layout Drawing](/documentation/altium-designer/harness-design/layout-drawing)
1. Right-click on the project entry in the *Projects* panel then select the **Add New to Project » Harness Layout Drawing** command from the context menu. ![](../../reference-pics/Harness_ExGuide_AddNewLD_AD25.webp) A blank layout drawing sheet named `Harness Layout Drawing1.LdrDoc` will open in the design space and an entry for this document will appear linked to the project in the *Projects* panel under the **Source Documents** entry.
2. To save the new layout drawing document locally, select the **Save As** command from the right-click menu of the document entry in the *Projects* panel. The *Save As* dialog will open, ready to save the document in the same location as the project file. Type the name `Harness Layout Drawing` in the **File name** field and click the **Save** button.
3. Because a new document was added to the project, the project file has changed. Right-click on the project entry in the *Projects* panel then select **Save** from the context menu to save the project locally.
4. Select the **Design » Import Wiring Diagram** command from the main menus to import the design data from the wiring diagram. The connectors will be inserted into the layout drawing sheet in the relative positions defined in the wiring diagram. Connection points associated with connectors will also be placed next to each connector on the layout drawing. [![](../../reference-pics/Harness_ExGuide_LD_ImportWD_AD25.webp)](../../reference-pics/Harness_ExGuide_LD_ImportWD_AD25.webp) The *Messages* panel with a list of applied changes will also open. You can close the panel.
5. For the connection point associated with connector P3, only pins 1-5 should be selected. Select connection point CP_P3 and deselect pins **6** and **7** in the **Pins** drop-down of the **P3** entry in the **Assigned Objects** region of the *Properties* panel. [![](../../reference-pics/Harness_ExGuide_LD_CP_Pnl_Properties_DisablePins_AD25.webp)](../../reference-pics/Harness_ExGuide_LD_CP_Pnl_Properties_DisablePins_AD25.webp)
6. Physical connections are defined as harness bundles. Each harness bundle must start and end at a connection point. First, place a harness bundle that starts at CP_P1 and ends at CP_P2. ❯ ❮ [![](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_1_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_1_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_2_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_2_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_3_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_PlaceBundle_3_AD25_3.webp) ~~Javascript~~ ID: **Harness_ExGuide_LD_PlaceBundle_AD25_3**
  1. Select the **Place » Harness Bundle** command from the main menus.
  2. Click a connection point (a red cross appears at the cursor when it is over a pin connection point) to place the start point of the harness bundle, and then click another connection point to place the endpoint of the harness bundle.
  3. Right-click to exit the command and confirm the placement of the harness bundle.
7. Select the placed bundle in the design space to see its properties in the *Properties* panel. The contents of the bundle can be seen in the **Bundle Objects** list. Note that the bundle includes wires W6 and W7 because these are the only two wires that directly connect P1 and P2. [![](../../reference-pics/Harness_ExGuide_LD_Bundle_Pnl_Properties_BundleObjects_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_Bundle_Pnl_Properties_BundleObjects_AD25_3.webp)
8. For the wires between pins 1-5 of P1 and P2 to be included in the bundle, the splices (that were placed in the wiring diagram) must be included in the layout drawing. Place a connection point (CP1) onto the bundle using the **Place » Connection Point** command from the main menus. This splits the original harness bundle into two separate bundles. [![](../../reference-pics/Harness_ExGuide_LD_PlaceCP_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_PlaceCP_AD25_3.webp)
9. Place a harness bundle between connection points CP1 and CP_P3. [![](../../reference-pics/Harness_ExGuide_LD_AddBundle_Placed_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_AddBundle_Placed_AD25_3.webp)
10. Select CP1 and confirm that each splice (SPL1, SPL2, SPL3, SPL4, and SPL5) is assigned to it. [![](../../reference-pics/Harness_ExGuide_LD_CP1_Pnl_Properties_AssignedObjects_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_CP1_Pnl_Properties_AssignedObjects_AD25_3.webp)
11. Each harness bundle will now automatically contain the correct wires. For example, select the harness bundle between connection points CP_P1 and CP1 to see that it now contains wires W1-A, W2-A, W3-A, W4-A, W5-A, W6, and W7. [![](../../reference-pics/Harness_ExGuide_LD_Bundle_Pnl_Properties_BundleObjects_Updated_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_Bundle_Pnl_Properties_BundleObjects_Updated_AD25_3.webp)
12. When the bundle between connection points CP_P1 and CP1 is selected in the design space, configure its properties in the *Properties* panel as follows: ![](../../reference-pics/Harness_ExGuide_LD_Bundle_Pnl_Properties_Designator_Comment_Length_AD25_3.webp)
  1. Set the bundle's **Designator** to `B1` .
  2. Disable visibility of the bundle's comment by clicking the visibility icon at the right of the **Comment** field (the icon should be shown as ![](../../reference-pics/Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp) ).
  3. Set the bundle's **Length** to `50mm` .
13. Similarly, configure properties of the other two bundles. You can use `Click, Hold&Drag` to change the location of a bundle designator, bundle length parameter, or connection point designator in the design space. After applying the changes, the layout drawing will look as shown below. [![](../../reference-pics/Harness_ExGuide_LD_Bundles_Configured_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_Bundles_Configured_AD25_3.webp)
  1. For the bundle between connection points CP1 and CP_P2, set the bundle's **Designator** to `B2` , disable visibility of the bundle's **Comment** , and set its **Length** to `65mm` .
  2. For the bundle between connection points CP1 and CP_P3, set the bundle's **Designator** to `B3` , disable visibility of the bundle's **Comment** , and set its **Length** to `50mm` .
14. The symbol for a connection point can be changed to improve its appearance. When the connection point CP1 selected, change its **Style** to **Insulator** in the **Properties** region of the *Properties* panel. [![](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_Style_Insulator_AD25_3.webp)](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_Style_Insulator_AD25_3.webp)
15. Individual wires can be represented in the layout drawing as bundles containing a single wire. ❯ ❮ [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_1_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_1_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_2_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_2_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_3_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_3_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_4_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_4_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_5_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_5_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_6_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_6_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_7_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_7_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_8_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_8_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_9_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_9_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_10_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_10_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_11_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_11_AD25_3.webp) [![](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_12_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_SingleWireBundles_12_AD25_3.webp) ~~Javascript~~ ID: **Harness_ExGuide_LD_SingleWireBundles_AD25_3**
  1. Place two connection points (CP2 and CP3) next to the connector P3.
  2. Select CP2 and click the ![](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_AssignedObjects_Btn_Add_AD25.webp) button in the **Assigned Objects** region of the *Properties* panel.
  3. In the *Add Assigned Objects* dialog that opens, disable the **Show only unassigned objects** , select the entry for connector P3, and click ![](../../reference-pics/Harness_ExGuide_Dlg_AddAssignedObjects_Btn_Add_AD25.webp) .
  4. In the *Properties* panel, select pin 6 of P3.
  5. Select CP3 and click the ![](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_AssignedObjects_Btn_Add_AD25.webp) button in the **Assigned Objects** region of the *Properties* panel.
  6. In the *Add Assigned Objects* dialog that opens, disable the **Show only unassigned objects** , select the entry for connector P3, and click ![](../../reference-pics/Harness_ExGuide_Dlg_AddAssignedObjects_Btn_Add_AD25.webp) .
  7. In the *Properties* panel, select pin 7 of P3.
  8. Place two additional connection points (CP4 and CP5).
  9. Select CP4 and click the ![](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_AssignedObjects_Btn_Add_AD25.webp) button in the **Assigned Objects** region of the *Properties* panel.
  10. In the *Add Assigned Objects* dialog that opens, select the entry for the no connect object Nc1 and click ![](../../reference-pics/Harness_ExGuide_Dlg_AddAssignedObjects_Btn_Add_AD25.webp) .
  11. Select CP5 and click the ![](../../reference-pics/Harness_ExGuide_CP_Pnl_Properties_AssignedObjects_Btn_Add_AD25.webp) button in the **Assigned Objects** region of the *Properties* panel.
  12. In the *Add Assigned Objects* dialog that opens, select the entry for the no connect object Nc2 and click ![](../../reference-pics/Harness_ExGuide_Dlg_AddAssignedObjects_Btn_Add_AD25.webp) .
  13. Place a bundle between CP2 and CP4 and another bundle between CP3 and CP5. The first bundle will automatically contain wire W13 and the second will contain wire W14.
  14. Configure properties of placed bundles – set their **Designator** values to `B4` and `B5` , disable visibility of their **Comment** , and set their **Length** to `30mm` .
  15. The appearance of the bundles and connection points can be changed to better represent their real appearance.
16. Place physical labels using the **Place » Layout Label** command from the main menus. The properties of a label can be configured using the *Properties* panel when the label is selected in the design space. Place labels on harness bundles, set their **Designator** values to `L1` , `L2` , and `L3` , and set their **Text** values to `Label A` , `Label B` , and `Label C` , and disable visibility of their **Comment** values. [![](../../reference-pics/Harness_ExGuide_LD_Labels_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_Labels_AD25_3.webp)
17. Change connector representation on the layout drawing from the graphical symbol to the physical model. [![](../../reference-pics/Harness_ExGuide_LD_P1_Pnl_Properties_PhysicalView_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_P1_Pnl_Properties_PhysicalView_AD25_3.webp)
  1. Double-click connector P1 in the design space to open the *Properties* panel.
  2. In the **Model** region of the panel, set the **Type** option to **Physical Model** and expand the region added to the **Views** list below.
  3. Set the view's **Side** to **Front** and **Rotation** to **180 Degrees** .
  4. In the design space, use `Click, Hold&Drag` on the component view, designator, and comment to change their location as required.
18. Similarly, configure the representation of connectors P2 and P3. [![](../../reference-pics/Harness_ExGuide_LD_P2_P3_PhysicalView_AD25_3.webp)](../../reference-pics/Harness_ExGuide_LD_P2_P3_PhysicalView_AD25_3.webp)
19. Save the layout drawing document locally by right-clicking its entry in the *Projects* panel and selecting **Save** from the context menu.
**Validating the Harness Design**
*Main page:* [Validating the Harness Design](/documentation/altium-designer/harness-design/validating)
Before proceeding, validate the harness design to ensure that the wiring diagram and layout drawing documents do not contain design violations.
1. Right-click the harness project entry in the *Projects* panel and select the **Project Options** command from the context menu. The *Project Options* dialog will open. [![](../../reference-pics/Harness_ExGuide_Dlg_ProjectOptions_Access_AD25.webp)](../../reference-pics/Harness_ExGuide_Dlg_ProjectOptions_Access_AD25.webp)
2. Select the **Error Reporting** tab of the *Project Options* dialog. This tab lists available checks. The **Report Mode** settings show severity levels of corresponding violations.
3. For this example design, disable the **Unspecified connector cavities - no part choice for active pins** check (in the **Violations Associated with Wiring Diagram** category). To do this, click in the **Report Mode** column for this check and select **No Report** . [![](../../reference-pics/Harness_ExGuide_ErrorReporting_DisableCheck_AD25.webp)](../../reference-pics/Harness_ExGuide_ErrorReporting_DisableCheck_AD25.webp)
4. Click **OK** in the *Project Options* dialog to save the change and close the dialog.
5. Right-click on the project entry in the *Projects* panel, then select the **Validate Harness Project <ProjectName>** command from the context menu. ![](../../reference-pics/Harness_ExGuide_Validate_AD25.webp)
6. Open the *Messages* panel by clicking the ![](../../reference-pics/Btn_Panels_AD24.webp) button at the bottom right of the design space and selecting **Messages** from the menu that appears. Make sure that the panel includes a single message: `Compile successful, no errors found.` [![](../../reference-pics/Harness_ExGuide_Validation_Pnl_Messages_NoErrors_AD25.webp)](../../reference-pics/Harness_ExGuide_Validation_Pnl_Messages_NoErrors_AD25.webp)
7. If there are warnings or errors listed in the *Messages* panel, resolve the violation conditions and perform validation again to ensure that the project contains no unresolved violations. Double-click a violation message in the *Messages* panel to cross-probe to the offending object.
8. Right-click on the project entry in the *Projects* panel, then select the **Save** command from the context menu to save the changes of project options.
9. Close the layout drawing document by right-clicking its entry in the *Projects* panel and selecting **Close** from the context menu.
**Creating the Manufacturing Drawing**
*Main page:* [Creating a Manufacturing Drawing](/documentation/altium-designer/harness-design/manufacturing-drawing)
1. Before a drawing view can be placed in the project's manufacturing drawing, an ActiveBOM document must be added to the project. Right-click on the project entry in the *Projects* panel, then select **Add New to Project » ActiveBOM** command from the context menu. ![](../../reference-pics/Harness_ExGuide_AddNewActiveBOM_AD25.webp)
2. In the ActiveBOM document that opens, click the ![](../../reference-pics/Harness_ExGuide_ActiveBOM_Btn_SetLineNumbers_AD25.webp) button at the top to set line numbers. [![](../../reference-pics/Harness_ExGuide_ActiveBOM_LineNumbers_AD25.webp)](../../reference-pics/Harness_ExGuide_ActiveBOM_LineNumbers_AD25.webp)
3. Save the ActiveBOM document locally by selecting the **Save As** command from the right-click menu of the document entry in the *Projects* panel. The **Save As** dialog will open, ready to save the document in the same location as the project file. Leave the default name and location and click **Save** .
4. Close the ActiveBOM document by right-clicking its entry in the *Projects* panel and selecting **Close** from the context menu.
5. Right-click the project entry in the *Projects* panel and select the **Add New to Project » Draftsman Document** command from the context menu. ![](../../reference-pics/Harness_ExGuide_AddNewDraftsmanDoc_AD25.webp)
6. In the *New Document* dialog that opens, select the **[Default]** template in the **Templates** list and make sure that the correct project and layout drawing document ( `Harness_Project.PrjHar` and `Harness Layout Drawing.LdrDoc` ) are selected in the **Project** and **Document** drop-downs. ![](../../reference-pics/Harness_ExGuide_Draftsman_Dlg_NewDocument_AD25.webp)
7. Click **OK** in the dialog. A new blank Draftsman document will open and an entry for it will appear linked to the project in the *Projects* panel under the **Source Documents** entry.
8. Save the Draftsman document locally by selecting the **Save As** command from the right-click menu of the document entry in the *Projects* panel. The **Save As** dialog will open, ready to save the document in the same location as the project file. Type `Harness Manufacturing Drawing` in the **File name** field and click **Save** .
9. Right-click on the project entry in the *Projects* panel, then select the **Save** command from the context menu to save the project structure changes.
10. If the *Properties* panel is not visible, click the ![](../../reference-pics/Btn_Panels_AD24.webp) button at the bottom right of the design space and select **Properties** from the menu that opens. The panel displays the properties of the selected object, or if no object is selected, it displays the properties of the Draftsman document.
11. On the **Page Options** tab of the panel, select **A3** from the **Sheet_Size** drop-down when **Standard** mode is active for **Formatting and Size** . ![](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_DocumentOptions_AD25.webp)
12. Select the **Place » Wiring Diagram View** command from the main menus.
13. The cursor will change to a crosshair, and the view will be floating on your cursor. Move the cursor to position the view at the top left of the drawing. Once you are happy with the view's location, click to place it on the drawing. The location can be changed later if required by using `Click, Hold&Drag` on the view.
14. Double-click the placed wiring diagram view to open its properties in the *Properties* panel. In the panel: [![](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_WiringDiagramView_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_WiringDiagramView_AD25_3.webp)
  1. Disable visibility of the view's title by clicking the visibility icon at the right of the **Title** field in the **Title** region (the icon should be shown as ![](../../reference-pics/Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp) ).
  2. Disable the **Show Border** option in the **Properties** region.
15. Select the **Place » Layout Drawing View** command from the main menus.
16. Move the cursor to position the view at the top right of the drawing and click to place it.
17. Double-click the placed layout drawing view to open its properties in the *Properties* panel. In the panel: [![](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_LayoutDrawingView_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_LayoutDrawingView_AD25_3.webp)
  1. Disable visibility of the view's title by clicking the visibility icon at the right of the **Title** field in the **Title** region (the icon should be shown as ![](../../reference-pics/Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp) ).
  2. Disable the **Show Border** option in the **Properties** region.
18. Select the **Place » Bill of Materials** command from the main menus and place the BOM table in a free space on the sheet. [![](../../reference-pics/Harness_ExGuide_Draftsman_BOMTable_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_BOMTable_AD25_3.webp)
19. Select the **Place » Wiring List** command from the main menus and place the wiring list table in a free space on the sheet. Double-click the wiring list to open its properties in the *Properties* panel and make sure that the **Length Units** option in the panel's **Units** region is set to **Document: mm** . [![](../../reference-pics/Harness_ExGuide_Draftsman_WiringList_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_WiringList_AD25_3.webp)
20. Callouts that reflect BOM item numbers can be placed in the manufacturing drawing. To do this: [![](../../reference-pics/Harness_ExGuide_Draftsman_Callouts_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_Callouts_AD25_3.webp)
  1. Select the **Place » Annotations » Callout** command from the main menus.
  2. Hover the cursor over a connector on the layout drawing view so an edge or a point of this connector is highlighted.
  3. Click to define the location of the callout pointer.
  4. Move the cursor away from the connector and click to place the callout source text (BOM item number by default).
  5. Right-click to finish placement of the callout. You will remain in callout placement mode.
  6. Place callouts for the two remaining connectors on the view as shown below.
  7. Right-click to exit callout placement mode.
21. Place a connection table for each connector: [![](../../reference-pics/Harness_ExGuide_Draftsman_ConnectionTables_AD25_3.webp?s41150d1737723729870)](../../reference-pics/Harness_ExGuide_Draftsman_ConnectionTables_AD25_3.webp?s41150d1737723729870)
  1. Select the **Place » Connection Table** command from the main menus.
  2. Place the table next to a connector on the layout drawing view.
  3. Double-click the connection table to open its properties in the *Properties* panel.
  4. In the **Component** drop-down on the **General** tab of the panel, select the connector next to which the table is placed and make sure that the **Length Units** option is set to **Document: mm** . [![](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_ConnectionTable_AD25_3.webp)](../../reference-pics/Harness_ExGuide_Draftsman_Pnl_Properties_ConnectionTable_AD25_3.webp)
  5. Repeat the above steps to place connection tables for the two remaining connectors.
22. Place dimensions on the layout drawing view according to the image below. [![](../../reference-pics/Harness_ExGuide_Draftsman_Dimensions_AD25_3.webp?s50398d1737727244968)](../../reference-pics/Harness_ExGuide_Draftsman_Dimensions_AD25_3.webp?s50398d1737727244968)
  To place a linear dimension, select the **Place » Linear Dimension** command from the main menus. Click once to define the first reference point, again to define the second reference point, and a third time to place the dimension text and its associated extension lines. Place another linear dimension or right-click to exit dimension placement mode.
  To place an angular dimension, select the **Place » Angular Dimension** command from the main menus. Click once to define the first reference line, again to define the second reference line, and a third time to set the position of the dimension text and the style of the angular dimension lines. Place another angular dimension or right-click to exit dimension placement mode.
  Various properties of a placed dimension can be modified in the *Properties* panel when the dimension is selected in the design space, including font, text/arrow configuration, value (manual override), and tolerances.
23. Save the manufacturing drawing document locally by right-clicking its entry in the *Projects* panel and selecting **Save** from the context menu.
24. If you created the harness design project in a connected Workspace, right-click the project entry in the *Projects* panel, select the **Save to Server** command from the context menu, and click **OK** in the *Save to Server* dialog that opens.
[![](../../reference-pics/Harness_ExGuide_ManufacturingDrawing_AD25_3.webp)](../../reference-pics/Harness_ExGuide_ManufacturingDrawing_AD25_3.webp)
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.