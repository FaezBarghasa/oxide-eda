# Single Click Ordering with Altimade

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/single-click-ordering-with-altimade_

Ultimately, each PCB design should be sent to the manufacturing floor for fabrication and assembly. That can be difficult due to ineffective communication methods between the design and manufacturing teams, incompatible tools and data formats, non-transparent requirements of the manufacturing to the layer stack and design constraints and other considerations.
Altium Designer, in conjunction with the Altimade application, enables you to request an instant quote and place an order to produce your PCB directly from the design environment. Using Altimade, you can access up-to-date prices and lead times and track your orders. All data required for manufacturing is shared via [Altium 365](/documentation/altium-365) , without the need to export and transfer files manually. Altimade modernizes and accelerates the prototype manufacturing process by connecting design, manufacturing, and supply chain data and professionals on Altium 365 to provide an easy, convenient user experience.
## Your Interface to Altimade
Your direct interface to Altimade from within Altium Designer is provided courtesy of the *Manufacturing* panel. This panel is 'command central' for configuring available manufacturing options, performing necessary project checks, and viewing current orders for the PCB.
[![The Manufacturing panel](../../../reference-pics/Pnl_Manufacturing_AD22_6.webp?VersionId=H.3UnTz_GxP8cKu1MQplJZ5QfGuxzaBW)](../../../reference-pics/Pnl_Manufacturing_AD22_6.webp?VersionId=H.3UnTz_GxP8cKu1MQplJZ5QfGuxzaBW)
The *Manufacturing* panel
To access the *Manufacturing* panel in Altium Designer, the **Altimade Manufacturing** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
**Manufacturing Panel Access**
The *Manufacturing* panel can be accessed in the following ways:
Click the **Panels** button on the bottom-right of the design space then select **Manufacturing** . The Workspace icon next to a panel's name in the menu at the bottom-right of the design space indicates that a connection to a Workspace is required to view the associated panel's data. A blue icon ( ![](../../../reference-pics/PanelsMenu_ConnectedWS.webp?VersionId=CirsoFclFer20ieIeGKJh2OAIzcyzBCw) ) signifies that there is currently a connection to a Workspace. A gray icon ( ![](../../../reference-pics/PanelsMenu_UnconnectedWS.webp?VersionId=KHeWPNDIwGLteU.jj1oBzHlXrDWIad4d) ) indicates that there is currently no connection to a Workspace and you will be directed to connect to a Workspace before the panel's data can be accessed.
Select the View » Panels » Manufacturing command from the main menus.
## Prerequisites
Before ordering the manufacture and shipment of your PCB design, ensure that you are connected to your Altium 365 Workspace and have opened a project from that Workspace and one of its documents. Use the File » Open Project command to choose a Workspace project from those that have been shared with you. The Manufacturing panel will provide hints for these prerequisites.
The PCB project must contain a PCB design document and an ActiveBOM document ( *.BomDoc ).
Note that selecting a specific design variant to be manufactured is not currently supported.
## Order and PCB Fabrication Parameters
To define the number of boards to be manufactured and shipped, enter this number in the field below the preview image of the board at the top of the panel. The number must be between 1 and 100.
For defining fabrication parameters, click the **Preferences** control. Use the drop-downs that appear to select the desirable **Solder Mask Color** and **Silkscreen Color** from the lists of available options. Other fabrication parameters displayed below are read-only.
[![Specify the desirable number of boards to be produced and PCB fabrication parameters.](../../../reference-pics/Pnl_Manufacturing_Parameters_AD22_6.webp?VersionId=iMEPraEmVvAZuNnOvRojISk8zWpkfS8r)](../../../reference-pics/Pnl_Manufacturing_Parameters_AD22_6.webp?VersionId=iMEPraEmVvAZuNnOvRojISk8zWpkfS8r)
Specify the desirable number of boards to be produced and PCB fabrication parameters.
To calculate the shipment date and minimum cost, click the ![](../../../reference-pics/Pnl_Manufacturing_RefreshQuote_Icon_AD22_6.webp?VersionId=BPYSwFUv5kvxfXe.FlupB3zkyHdoGeTB) button at the top-right of the panel. The project checks will be run, and if any check violations are detected, they will be shown in the panel.
## Project Checks
To order the manufacture of your PCB design through Altimade, it should meet a range of requirements that are monitored by the project checks. Checks and all related violations are located in the **Project Checks** region of the *Manufacturing* panel:
**Manufacturer Constraints** – that includes hard-coded checks of the board size (it cannot exceed minimum and maximum limits), layer stack (limits for layer count, total board thickness, etc.), some technological limitations (e.g., for the routing width and drill size), and so on. When the PCB design meets all manufacturer constraints, the ![](../../../reference-pics/Pnl_Manufacturing_NoIssues_Icon.webp?VersionId=2oisH36Gpj2PF4kZHKHa5R32wKyPpfoY) icon will be shown next to the **Manufacturing Constraint** entry. If a violation of any manufacturing constraint check is detected, an entry for it will be shown instead, with the ![](../../../reference-pics/Pnl_Manufacturing_Issue_Icon.webp?VersionId=puktKULvRM1NXcgvelKFLeIu3XP9yYmK) icon next to it. The value in brackets in an entry displays the limit value of the manufacturing constraint in violation – e.g. `(0.127mm)` in the `Min Trace Width (0.127mm)` entry specifies that 0.127mm is the minimum value for routing width (and that the design contains routing of a smaller width). Click the **View Details** control next to it to cross-probe to the offending object or open the *Layer Stack Manager* , where applicable. The listed violations must be fixed for proceeding with the PCB manufacturing order. [![Manufacturer Constraint check issues will be listed in the Project Checks region of the panel. Use the View Details control to locate and fix the issue where applicable. Hover the cursor over the image to see the panel when there are no Manufacturer Constraint check issues.](../../../reference-pics/Pnl_Manufacturing_ManufacturerConstraints_Issues_AD23_1.webp?VersionId=Ngwj7co860oRPyf5h.d4AiqeoWZ.ZV5H)](../../../reference-pics/Pnl_Manufacturing_ManufacturerConstraints_Issues_AD23_1.webp?VersionId=Ngwj7co860oRPyf5h.d4AiqeoWZ.ZV5H)
Manufacturer Constraint check issues will be listed in the **Project Checks** region of the panel. Use the **View Details** control to locate and fix the issue where applicable. Hover the cursor over the image to see the panel when there are no Manufacturer Constraint check issues. Below is the list of current Altimade manufacturing constraints. Constraint Range/value accepted by Altimade Minimum trace width 2.955 mil (0.075mm) Minimum spacing 5 mil (0.127mm) Minimum annular ring 4 mil (0.1016mm) Clearances from edge of board 10 mil (0.254mm) Minimum drill size 3.995 mil (0.101mm) Minimum paste aperture 12 mil (0.3048mm) Minimum silkscreen size 5 mil (0.127mm) Minimum route size 39.37 mil (1.0mm) Board width 0.10 - 14.88 in (2.54 - 377.952mm) Board height 0.10 - 14.88 in (2.54 - 377.952mm) Layer count 2, 4, 6, 8 Soldermask color Blue
Red (default)
Green
Light Green
Matte Green
Yellow
Black
Matte Black
White
Dark Brown
Transparent Silkscreen color Yellow
Red
Green
Blue
Black
White (default) Board thickness 2 Layer Board - 0.2mm
4 Layer Board - 0.4mm
6 Layer Board - 0.6mm Inner copper weight 1 oz Outer copper weight 1 oz Surface Finish (the metal plating process that should be used for PCB fabrication) ENIG Logo control No Max drill ratio 10 Max number of unique components 200 Max total placements 600 For recommendations on how to resolve possible violations of these constraints, refer to the collapsible sections below. Unsupported Copper Layer Count This violation occurs when the number of the copper layers in the board stackup is not a number acceptable by Altimade. To resolve this violation, change the stackup of your PCB in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . Use the **Add** and **Delete** buttons at the top of the *Layer Stack Manager's* **Stackup** tab or select one of the layerstack presets ( **Tools » Presets** ) to get a layerstack of the copper layer count acceptable by Altimade. [![](../../../reference-pics/AltimadeViolations_AddDeleteLayer.webp?VersionId=4L13aOr9AjjSEd0utlUkoUvKJUc.Uu0n)](../../../reference-pics/AltimadeViolations_AddDeleteLayer.webp?VersionId=4L13aOr9AjjSEd0utlUkoUvKJUc.Uu0n) [![](../../../reference-pics/AltimadeViolations_SelectPreset.webp?VersionId=0QTaLa6raNbv67DY7N_F0XM3dLJDaZgM)](../../../reference-pics/AltimadeViolations_SelectPreset.webp?VersionId=0QTaLa6raNbv67DY7N_F0XM3dLJDaZgM) Max Board Thickness Exceeded This violation occurs when the board thickness is larger than the maximum value acceptable by Altimade. To resolve this violation, change the stackup of your PCB in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . If your PCB is not a [controlled impedance](/documentation/altium-designer/pcb/high-speed-design/interactively-routing-controlled-impedance) board, you can change the material of the PCB core to a material of a smaller thickness. [![](../../../reference-pics/AltimadeViolations_ChangeCoreMaterial.webp?VersionId=8noRNUIs2y1jQ40HmjvE8WF1nh8PbYCN)](../../../reference-pics/AltimadeViolations_ChangeCoreMaterial.webp?VersionId=8noRNUIs2y1jQ40HmjvE8WF1nh8PbYCN) Copper Weight Is Constrained For All Copper Layers This violation occurs when there are signal layers in the board stackup which materials have copper weight values other than acceptable by Altimade. To resolve this violation, change the stackup of your PCB in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . Ensure that all layers of the **Signal** type use materials of acceptable copper weight. [![](../../../reference-pics/AltimadeViolations_ChangeMaterialCopperWeight.webp?VersionId=jmn.jy6tyB7QdvamasZTYPX18.4jmmbq)](../../../reference-pics/AltimadeViolations_ChangeMaterialCopperWeight.webp?VersionId=jmn.jy6tyB7QdvamasZTYPX18.4jmmbq) After changing the materials in the *Layer Stack Manager* , save it, close the PCB document and then reopen it. ENIG Surface Finish Should Be Present In The Layer Stack This violation occurs when the board stackup does not contain **Surface Finish** layers of an **ENIG** processed material. To resolve this violation, change the stackup of your PCB in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . Add the **Surface Finish** layer by right-clicking the top signal layer and selecting **Insert layer above » Surface Finish** . For the added surface finish layer, select a material of the **ENIG** process. [![](../../../reference-pics/AltimadeViolations_AddSurfaceFinish.webp?VersionId=sQIIUPmT0RrS.tqei3WbRQ2Z4bj9uliR)](../../../reference-pics/AltimadeViolations_AddSurfaceFinish.webp?VersionId=sQIIUPmT0RrS.tqei3WbRQ2Z4bj9uliR) [![](../../../reference-pics/AltimadeViolations_SelectENIGSurfaceFinish.webp?VersionId=qGMyYfpIwYMW8_OAZS8z2Zo5uZ9kJL7l)](../../../reference-pics/AltimadeViolations_SelectENIGSurfaceFinish.webp?VersionId=qGMyYfpIwYMW8_OAZS8z2Zo5uZ9kJL7l) If the layerstack has its **Stack Symmetry** option disabled, perform the same for the bottom signal layer. Rigid-Flex Boards Are Not Allowed Yet This violation occurs when the PCB includes a board region that uses a flex layer stack. To resolve this violation, ensure that the board regions use only rigid stacks, i.e. stacks with the **Is Flex** option disabled in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) . [![](../../../reference-pics/AltimadeViolations_IsFlexDisabled.webp?VersionId=hsITSuGCiDm6oXBJWGGbtZbvVCqvoCsN)](../../../reference-pics/AltimadeViolations_IsFlexDisabled.webp?VersionId=hsITSuGCiDm6oXBJWGGbtZbvVCqvoCsN) Learn more about [Planning Rigid & Flex Regions - Standard Mode](/documentation/altium-designer/pcb/rigid-flex-design/standard/planning-regions) and [Planning Rigid & Flex Regions - Advanced Mode](/documentation/altium-designer/pcb/rigid-flex-design/advanced/planning-regions) . Board Width Is Too Big/Board Height Is Too Big This violation occurs when the board width/height exceeds the values acceptable by Altimade. To resolve this violation, change the size of the board. This can be done in the PCB editor's Board Planning Mode ( **View » Board Planning Mode** ; shortcut: **1** ). Use the commands of the **Design** main menu ( **Redefine Board Shape** , **Edit Board Shape** , **Modify Board Shape** ) to set the board width/height to a value acceptable by Altimade. [![](../../../reference-pics/AltimadeViolations_ChangeBoardShape.webp?VersionId=GgU97sKgvaRPvEHSF3mRcMb5yPROvFWN)](../../../reference-pics/AltimadeViolations_ChangeBoardShape.webp?VersionId=GgU97sKgvaRPvEHSF3mRcMb5yPROvFWN) Learn more about [Defining the Board Shape](/documentation/altium-designer/pcb/defining-board-shape) . Min Detected Component Pitch Is Too Low This violation occurs when the design contains a component with a distance between its pads smaller than acceptable by Altimade. When a component violates the minimum component pitch constraint, its name is displayed for convenience and to speed resolution. To resolve this violation, the offending component should be excluded from the design. This can be done by exploding the component to free primitives (right-click on the component and select **Component Actions » Explode Selected Components to Free Primitives** ). [![](../../../reference-pics/AltimadeViolations_ExplodeComponentToFreePrimitives.webp?VersionId=elARrdmFj3VQuZBZWbYN.oXqBvQKQYTb)](../../../reference-pics/AltimadeViolations_ExplodeComponentToFreePrimitives.webp?VersionId=elARrdmFj3VQuZBZWbYN.oXqBvQKQYTb) The component should also be excluded from BOM (select the **DNP** option for this component in the Bill of Materials dialog ). Max Unique Component Count Exceeded This violation occurs when the number of unique components used in the design exceeds the value acceptable by Altimade. To resolve this violation, reduce the number of unique components used in the design. Max Total Component Placement Count Exceeded This violation occurs when the total number of components used in the design exceeds the value acceptable by Altimade. To resolve this violation, reduce the number of components used in the design. The current total number of components is shown in the **Board Information** region of the *Properties* panel in its **Board** mode (active when no object is selected in the design space). [![](../../../reference-pics/AltimadeViolations_TotalComponents.webp?VersionId=wu3cqvsy26hVLTmxCoSrXvwRvCwc0vYu)](../../../reference-pics/AltimadeViolations_TotalComponents.webp?VersionId=wu3cqvsy26hVLTmxCoSrXvwRvCwc0vYu) Blind Vias Are Not Allowed/Buried Vias Are Not Allowed This violation occurs when the design contains via objects other than thru-hole vias. To resolve this violation, ensure that only thru-hole vias are used in the design. This can be done by converting blind and buried vias to thru-hole vias. To do this, select blind and buried vias using [selection techniques of multiple objects](/documentation/altium-designer/design-object-selection) (e.g., using the `IsBlindVia Or IsBuriedVia` query in the *PCB Filter* panel) and then change the **Name** value to `Thru` in the *Properties* panel. [![](../../../reference-pics/AltimadeViolations_ChangeToThruVia.webp?VersionId=pzFzEfCaPUAd9ybZHabEPo7yOnXaADyB)](../../../reference-pics/AltimadeViolations_ChangeToThruVia.webp?VersionId=pzFzEfCaPUAd9ybZHabEPo7yOnXaADyB) Min Trace Width This violation occurs when the design contains track and arc objects of width sizes smaller than values acceptable by Altimade on the copper layers. To resolve this violation, change the width of the offending tracks and arcs. This can be done by selecting these tracks and arcs using [selection techniques of multiple objects](/documentation/altium-designer/design-object-selection) (e.g., using the `OnCopper And (AsMils(Width) < 3)` query in the *PCB Filter* panel) and then editing the **Width** value in the *Properties* panel to a value that can be accepted by Altimade. [![](../../../reference-pics/AltimadeViolations_ChangeWidth_AD23_1.webp?VersionId=ayKKWN3RwB.aqurN3uS8jqferIDKTrrS)](../../../reference-pics/AltimadeViolations_ChangeWidth_AD23_1.webp?VersionId=ayKKWN3RwB.aqurN3uS8jqferIDKTrrS) Min Hole Size This violation occurs when the design contains via and thru-hole pad objects with hole sizes smaller than values acceptable by Altimade. To resolve this violation, change the hole size of the offending pads and vias. This can be done by selecting these pads and vias using [selection techniques of multiple objects](/documentation/altium-designer/design-object-selection) (e.g., using the `(IsVia Or IsThruPin) And (AsMils(HoleSize) < 4)` query in the *PCB Filter* panel) and then editing the **Hole Size** value in the *Properties* panel to a value that can be accepted by Altimade. [![](../../../reference-pics/AltimadeViolations_ChangeHoleSize_AD23_1.webp?VersionId=ex99_519NKwIV7mebwimdEE.S82YfpLl)](../../../reference-pics/AltimadeViolations_ChangeHoleSize_AD23_1.webp?VersionId=ex99_519NKwIV7mebwimdEE.S82YfpLl)
**Bill of Materials** – alongside manufacturer constraints, BOM checks are performed for the PCB to be manufactured through Altimade, including checks such as `End of Life` or `Obsolete` manufacturer lifecycle state or insufficient stock of a selected part. The following vendors are supported by Altimade: When all BOM checks are performed with no issues, the ![](../../../reference-pics/Pnl_Manufacturing_NoIssues_Icon.webp?VersionId=2oisH36Gpj2PF4kZHKHa5R32wKyPpfoY) icon will be shown next to the **Bill of Materials** entry. If a violation of any manufacturing constraint check is detected, an entry for it will be shown instead, with the ![](../../../reference-pics/Pnl_Manufacturing_Issue_Icon.webp?VersionId=puktKULvRM1NXcgvelKFLeIu3XP9yYmK) icon next to it. Possible BOM violations include **Selected part has insufficient stock** when the current stock is not enough to assemble the specified amount of boards or when the total value of parts required to assemble the specified amount of boards is less than the minimum order quantity (MOQ) for that part, and **Selected part with End of Life or Obsolete lifecycle state** when the selected part has insufficient manufacturer lifecycle. Click the **View Details** control next to it to open the *Bill of Materials* dialog and review the issues found. To fix an issue from the dialog, you can: After changing a part, click the **Apply Selection** button to save the change. [![Bill of Materials check issues will be listed in the Project Checks region of the panel. Use the View Details control to open the Bill of Materials dialog and fix the issues. Hover the cursor over the image to see the panel and the dialog when there are no Bill of Materials check issues.](../../../reference-pics/Pnl_Manufacturing_BOM_Issues_AD22_6.webp?VersionId=inSE9.HQQ9BIlzWdm61_pvlgC6EgrX6.)](../../../reference-pics/Pnl_Manufacturing_BOM_Issues_AD22_6.webp?VersionId=inSE9.HQQ9BIlzWdm61_pvlgC6EgrX6.)
Bill of Materials check issues will be listed in the **Project Checks** region of the panel. Use the **View Details** control to open the *Bill of Materials* dialog and fix the issues. Hover the cursor over the image to see the panel and the dialog when there are no Bill of Materials check issues.
 
 
P
r
e
f
e
r
r
e
d
:
 
D
i
g
i
k
e
y
,
 
M
o
u
s
e
r
.
 
 
S
t
a
n
d
a
r
d
:
 
A
r
r
o
w
,
 
T
T
I
,
 
H
e
i
l
i
n
d
,
 
S
a
g
e
r
,
 
A
v
n
e
t
,
 
N
e
w
a
r
k
 
(
U
K
-
b
a
s
e
d
)
.
 
 
O
t
h
e
r
 
s
o
u
r
c
i
n
g
 
o
p
t
i
o
n
s
:
 
D
N
P
 
(
D
o
 
N
o
t
 
P
o
p
u
l
a
t
e
)
,
 
C
o
n
s
i
g
n
m
e
n
t
.
 
 
W
h
e
n
 
t
h
e
 
A
l
t
i
m
a
d
e
 
o
p
t
i
o
n
 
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
s
 
S
o
u
r
c
i
n
g
 
–
 
s
e
l
e
c
t
 
a
n
o
t
h
e
r
 
p
a
r
t
 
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
 
t
h
e
 
l
i
s
t
.
 
 
S
e
l
e
c
t
 
t
h
e
 
C
o
n
s
i
g
n
m
e
n
t
 
o
p
t
i
o
n
 
a
s
 
S
o
u
r
c
i
n
g
 
t
o
 
s
e
n
d
 
y
o
u
r
 
o
w
n
 
s
e
l
e
c
t
e
d
 
p
a
r
t
s
 
t
o
 
t
h
e
 
m
a
n
u
f
a
c
t
u
r
e
r
.
 
 
S
e
l
e
c
t
 
t
h
e
 
D
N
P
 
o
p
t
i
o
n
 
a
s
 
S
o
u
r
c
i
n
g
 
.
**Design Rule Check** – to run a Design Rule Check directly from the *Manufacturing* panel, use the **Run** control next to the **Design Rule Check** entry. A batch-mode DRC will be initiated, and all detected violations will be listed in the *Messages* panel. [![Batch DRC can be run directly from the Manufacturing panel.](../../../reference-pics/Pnl_Manufacturing_DRC_AD22_6.webp?VersionId=lcGDmRV1wxilzvCn8Zygo4tMnNN8v1ES)](../../../reference-pics/Pnl_Manufacturing_DRC_AD22_6.webp?VersionId=lcGDmRV1wxilzvCn8Zygo4tMnNN8v1ES)
Batch DRC can be run directly from the *Manufacturing* panel. While DRC is not mandatory for ordering manufacture a PCB through Altimade, it is always recommended to perform DRC before producing the PCB to make sure that the design meet all requirements defined by the design rules. For more information about the design rule system of Altium Designer's PCB editor, see [Defining, Scoping & Managing PCB Design Rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) .
When any change is applied to the project (e.g. for fixing existing check violations), click the
button at the top-right of the panel to recheck the project and update the quote.
## Ordering
When the project is checked and there are no issues related to manufacturing constraints and BOM, the shipment date and minimum cost (in USD) will be shown in the panel. Expand the **Cost Breakdown** region to see the info on cost breakdown in detail.
[![To see the details of what you are paying for, expand the Cost Breakdown region of the Manufacturing panel.](../../../reference-pics/Pnl_Manufacturing_CostBreakdown_AD22_6.webp?VersionId=bQVpJy23_rnKHGQwwkm6JJJR.u4Lo5d0)](../../../reference-pics/Pnl_Manufacturing_CostBreakdown_AD22_6.webp?VersionId=bQVpJy23_rnKHGQwwkm6JJJR.u4Lo5d0)
To see the details of what you are paying for, expand the **Cost Breakdown** region of the *Manufacturing* panel.
To proceed with ordering, select the **I agree to the Terms of Service** checkbox. Click the **Terms of Service** link to open the [Altimade Order Agreement](https://www.altium.com/altimade-order-agreement) page. Note that this checkbox is shown only for the first checkout. After initial selecting, it will not be shown again.
Click the **Review and Checkout** button at the bottom of the **Project Checks** region of the panel to open the **Altimade** view of the [detailed management page for the project](/documentation/altium-365/management-specific-project) (in the Altium 365 Workspace browser interface) in your default web browser for completing the order.
[![Select the I agree to the Terms of Service checkbox and click the Review and Checkout button to complete the ordering process in the Altium 365 Workspace browser interface.](../../../reference-pics/Pnl_Manufacturing_ReviewAndCheckout_AD22_6.webp?VersionId=dm3ctmrhMbbltu0jBWPzXTHkaylw9eyD)](../../../reference-pics/Pnl_Manufacturing_ReviewAndCheckout_AD22_6.webp?VersionId=dm3ctmrhMbbltu0jBWPzXTHkaylw9eyD)
Select the **I agree to the Terms of Service** checkbox and click the **Review and Checkout** button to complete the ordering process in the Altium 365 Workspace browser interface.
To learn more about working with the
Altimade
view of the detailed project management page, visit the
Altimade Order Management
page.
Back in Altium Designer, the order entries will be displayed in the **Orders** region of the *Manufacturing* panel. Click an order entry in the panel to access the order's current information and its details on the **Altimade** page.
[![Orders created for a PCB will be listed under the Orders region of the Manufacturing panel.](../../../reference-pics/Pnl_Manufacturing_OrderCreated_AD22_6.webp?VersionId=rQbPYS8.oQ5Kw8jpg3q9hcORBKLycBk7)](../../../reference-pics/Pnl_Manufacturing_OrderCreated_AD22_6.webp?VersionId=rQbPYS8.oQ5Kw8jpg3q9hcORBKLycBk7)
Orders created for a PCB will be listed under the **Orders** region of the *Manufacturing* panel.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.