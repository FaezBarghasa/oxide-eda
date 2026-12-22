# PCB Layout Replication

_Source: https://www.altium.com/documentation/altium-designer/pcb/layout-replication_

The PCB Layout Replication tool gives you the ability to replicate the layout for repetitive blocks of circuitry in a flat PCB design. As an informal reuse feature, this tool is a perfect fit when you need to quickly replicate placement of a group of components to another group of the same, not-yet-placed components with the same connections.
This feature is available when the `PCB.LayoutReplication` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
On the PCB document, a fragment of the captured design to be replicated (the Source Block) can be selected, and then that layout can be applied to each fragment of the design that is detected to be a match (Target Blocks). You have full control over which target block(s) to apply replication to and can specify what that replication should include besides component placement (e.g., routing objects).
| ❯ ❮ 1 Javascript ID: PCBLayoutReplication_Example |
|---|
| An example of applying the PCB Layout Replication tool. The source block with components placed and routed as required and the components of the potential target block are shown here. The blocks after applying the PCB Layout Replication tool. |
For a [multi-channel design](/documentation/altium-designer/schematic/creating-multi-channel-design) , you can use the Copy Room Formats tool to propagate the placement and routing made in one channel to all other channels – [learn more](/documentation/altium-designer/pcb/rooms#Confirm_Channel_Format_Copy_Dlg) .
The process of replicating blocks using the tool is the following:
1. In the PCB document, select the source block of objects to be replicated: components and, optionally, other objects: tracks, arcs, pads, vias, polygons, regions, and/or fills. For the PCB Layout Replication tool to detect target blocks on the PCB, they must have the same components (placed from the same library) and connectivity as the selected source block. Note that objects not included in the selection will not be replicated in target blocks. Repeated components in a [multi-channel design](/documentation/altium-designer/schematic/creating-multi-channel-design) are also matched by their schematic reference designators, which means that, for example, a component with the physical designator `C5-1` will only match components `C5-2` , `C5-3` , etc., i.e. components that have the same schematic reference designator `C5` . In some cases, it might be easier to select components and routing on the PCB by selecting corresponding components and nets on schematics when the [Cross Selecting](/documentation/altium-designer/sch-pcb/cross-probing-selecting#cross_selecting) feature is active.
2. Choose the **Tools » PCB Layout Replication** command from the main menus (or right-click the selection and choose the **PCB Layout Replication** command from the context menu). The *PCB Layout Replication* dialog will open if at least one target block is detected. [![](../../../reference-pics/PCBLayoutReplication_DlgAccess_AD24_2.webp)](../../../reference-pics/PCBLayoutReplication_DlgAccess_AD24_2.webp) The **PCB Layout Replication** command will be inactive (grayed out) if the selection includes no components or nothing is selected. A warning dialog will open if no target block is detected with the current selection – [show image](../../../reference-pics/PCBLayoutReplication_NoTargetBlocksDetected_AD24_3.webp) . Check that the design and selection meet the requirements for the components and their connectivity. If a missing pin connection in the selected source block is detected when running the Layout Replication tool, a warning dialog will notify you about the missing connection – [show image](../../../reference-pics/PCBLayoutReplication_MissingPinConnection_AD24_3.webp) . Click the link in the dialog to cross-probe to the offending object.
3. Components of the source block will be listed in the left-hand **Source Block** region of the *PCB Layout Replication* dialog, and the detected target block(s) will be listed in the right-hand **Target Blocks** region of the dialog. Expand/collapse target block entries to show/hide the list of components of the target blocks. Use the checkboxes next to target block entries to select the target blocks to which replication should be applied. Use checkboxes at the left of the **NO ROUTING** and **ROUTING DETECTED** categories to select/deselect all target blocks in the corresponding category. Use the **Expand All** / **Collapse All** control to expand/collapse all target block entries in the corresponding category. When multiple components have been detected by the PCB Layout Replication tool as having similar connections, you can manually map components in target blocks. In this case, corresponding target blocks in the *PCB Layout Replication* dialog will have the ![](../../../reference-pics/Dlg_PCBLayoutReplication_Icn_Alternate_AD24_2.webp) icon (when the block is collapsed), and each component with available replacements will have the ![](../../../reference-pics/Dlg_PCBLayoutReplication_Icn_Alternate_AD24_2.webp) icon (when the block is expanded). Use the drop-down in the **Designator** field of the component with detected replacements to choose the required component. ❯ ❮ [![](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Block_AD24_2.webp)](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Block_AD24_2.webp) [![](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Component_AD24_2.webp)](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Component_AD24_2.webp) [![](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Component_DropDown_AD24_2.webp)](../../../reference-pics/Dlg_PCBLayoutReplication_Alternate_Component_DropDown_AD24_2.webp) ~~Javascript~~ ID: **Dlg_PCBLayoutReplication_Alternate_AD24_2**
  If no routing is detected in a target block, it will be listed in the NO ROUTING category of the dialog's Target Blocks region. Such target blocks are included in replication by default (their checkboxes are enabled).
  If an existing routing is detected in a target block, this target block will be listed in the ROUTING DETECTED category of the dialog's Target Blocks region. By default, such target blocks are not included in replication (their checkboxes are disabled). If you choose to enable such a target block in replication, note that the existing routing between components will be removed, and if the Copy routed nets option is enabled in the dialog, routing from the source block will be placed. Unrouted objects of the target block will remain as they are.
4. Use checkboxes in the Options region to configure what replication should include: The **Preview** region dynamically updates to reflect the target block as you enable and disable the options.
  Copy routed nets – enable this option to replicate copper objects (tracks, arcs, pads, vias, fills, regions, and polygons) connecting components in the source block.
  Copy Designator & Comment formatting – enable this option to apply the formatting of designator and comment strings of components in the source block to those in the target blocks.
  **Copy unrouted objects** – enable this option to replicate objects other than routing between components, i.e. copper objects (tracks, arcs, pads, vias, fills, and regions) that do not connect source block components – either routing objects that are connected to only one pad of a component in the source block or routing objects that are not connected to any component pad in the source block. [![](../../../reference-pics/PCBLayoutReplication_RoutedUnrouted_AD23_9.webp)](../../../reference-pics/PCBLayoutReplication_RoutedUnrouted_AD23_9.webp)
  Use interactive placement – the state of this option defines how the target blocks will be placed once the Replicate button is clicked in the dialog:
 
 
 
 
W
h
e
n
 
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
 
(
d
e
f
a
u
l
t
)
,
 
e
a
c
h
 
t
a
r
g
e
t
 
b
l
o
c
k
 
w
i
l
l
 
b
e
 
p
o
s
i
t
i
o
n
e
d
 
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
 
t
h
e
 
m
a
i
n
 
c
o
m
p
o
n
e
n
t
 
i
n
 
t
h
e
 
b
l
o
c
k
.
 
B
y
 
d
e
f
a
u
l
t
,
 
t
h
i
s
 
i
s
 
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
 
w
i
t
h
 
t
h
e
 
l
a
r
g
e
s
t
 
n
u
m
b
e
r
 
o
f
 
p
i
n
s
 
i
n
 
t
h
e
 
b
l
o
c
k
 
o
r
,
 
i
f
 
t
h
e
r
e
 
i
s
 
m
o
r
e
 
t
h
a
n
 
o
n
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
 
w
i
t
h
 
t
h
e
 
s
a
m
e
 
l
a
r
g
e
s
t
 
n
u
m
b
e
r
 
o
f
 
p
i
n
s
,
 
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
 
o
f
 
t
h
e
 
l
a
r
g
e
s
t
 
a
r
e
a
.
 
T
h
e
 
m
a
i
n
 
c
o
m
p
o
n
e
n
t
 
i
s
 
d
i
s
t
i
n
g
u
i
s
h
e
d
 
i
n
 
t
h
e
 
*
*
S
o
u
r
c
e
 
B
l
o
c
k
*
*
 
l
i
s
t
 
w
i
t
h
 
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
2
4
8
9
/
D
l
g
_
P
C
B
L
a
y
o
u
t
R
e
p
l
i
c
a
t
i
o
n
_
I
c
n
_
M
a
i
n
C
o
m
p
o
n
e
n
t
_
A
D
2
3
_
1
1
.
w
e
b
p
)
 
i
c
o
n
.
 
C
l
i
c
k
 
t
h
e
 
c
e
l
l
 
o
f
 
a
n
o
t
h
e
r
 
c
o
m
p
o
n
e
n
t
 
t
o
 
s
e
l
e
c
t
 
i
t
 
a
s
 
t
h
e
 
m
a
i
n
 
c
o
m
p
o
n
e
n
t
.
 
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
2
4
8
9
/
D
l
g
_
P
C
B
L
a
y
o
u
t
R
e
p
l
i
c
a
t
i
o
n
_
M
a
i
n
C
o
m
p
o
n
e
n
t
_
A
D
2
3
_
1
1
.
w
e
b
p
)
 
 
 
 
W
h
e
n
 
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
 
e
n
a
b
l
e
d
,
 
y
o
u
 
w
i
l
l
 
m
a
n
u
a
l
l
y
 
p
o
s
i
t
i
o
n
 
e
a
c
h
 
s
e
l
e
c
t
e
d
 
t
a
r
g
e
t
 
b
l
o
c
k
 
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
5. When the required target blocks are selected to be replicated (at least one target block must be selected) and options are configured, click the Replicate button at the bottom-right of the PCB Layout Replication dialog.
6. Depending on whether the Use interactive placement option was enabled in the PCB Layout Replication dialog or not, you will either enter interactive placement mode to position each target block sequentially, or the target blocks will be positioned automatically. When placing a target block interactively, use the following shortcuts to control placement:
  Spacebar / Shift+Spacebar – rotate the target block counterclockwise/clockwise.
  L – flip the target block to the other side of the board.
  Click – place the target block attached to the cursor in the current location. The next target block will be attached to the cursor, or if the last target block in the sequence is placed, the interactive placement will finish.
  Right-click or Esc – escape from placing the target block currently attached to the cursor.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.