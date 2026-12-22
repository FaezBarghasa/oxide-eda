# Working with the FPGA Pin Mapper

_Source: https://www.altium.com/documentation/altium-designer/sch-pcb/fpga-pin-mapper_

The FPGA Pin Mapper is currently a beta version.
The Altium Designer *Pin Mapper* dialog allows you to create a link between an external pin file (such as one exported from FPGA or Microcontroller (MC) tools) with a schematic component, and then compare the pin signals between those two domains (FPGA and PCB).
As a result of this pin comparison, any changes or updates in the external pin file can be transferred to the schematic, or the pin data from the schematic can be passed back to the pin file. The main purpose for using the Pin Mapper is to obtain additional information about component pins from external tools (particularly FPGA and MC), so this data can used for Pin Swapping in the [Configure Pin Swapping](/documentation/altium-designer/sch-pcb/swapping-pins-pairs-parts#Configure_Pin_Swapping_Dlg) dialog. It replaces the need to manually transfer pin data between the two domains.
Currently, the Altium Designer Pin Mapping feature directly supports two FPGA vendors – Altera and Xilinx. The intention is to expand this vendor list in the future. Also supported is Altium's own **Pin Info** file format, which can be used as a FPGA/MC pin description for any third party FPGA tools, or for other types of components.
## Process Flow
1. Source Pin data file from FPGA tools
  1. For Altera Quartus ® II v13.1:
  2. For Xilinx Vivado ® 2017.4:
2. Access FPGA/MC data from the external pin file in Altium Designer:
  1. Right click on a schematic component part and select **Pin Mapping** from the context menu, which opens the *Pin Mapper* dialog. [![](../../../reference-pics/PinMappingCmd.webp)](../../../reference-pics/PinMappingCmd.webp)
3. The *Pin Mapper* dialog contains the following parts (see image labels):
  1. Shows the file name and path of the source FPGA/MC pin file. The link is established through the file browser ( ![](../../../reference-pics/Ico_FileBrowse.webp) ).
  2. The Pin Table where source pin assignment changes can be found and applied to the Schematic component, or back. Use the arrow next to the right of each column header name to sort the column in ascending/descending order. Click the filter icon in the column header to access a drop-down to filter the column contents.
  3. The Footprint preview, where the selected pins are highlighted and pins can be displayed by groups using the **Preview mode** drop-down. Choices include `None` , `Bank Number` , `IO Pins` , and `Diff Pair Pins` .
  4. The Component **Part Selection** , which filters the table by part. This also indicates if a part is placed on the schematic, and if each part is synchronized to match the external file data (see details below).
[![](../../../reference-pics/PinMapperDialog_V18.1.webp)](../../../reference-pics/PinMapperDialog_V18.1.webp)
4. Choose an external pin file in the *Pin Mapper* dialog. Click the ![](../../../reference-pics/Ico_FileBrowse.webp) button to browse to and select a pin file from a local drive. Only temporary Xilinx or Altera Pin files ( `*.csv` ) can be selected.
5. Depending on the previous action, the Pin Mapper dialog will offer solution options for each pin:
  1. ![](../../../reference-pics/Ico_Synced.webp) (Synced) – pins net names are synchronized, no changes are required.
  2. ![](../../../reference-pics/Ico_ToRight.webp) (Update Pin File) – transfer net name from the schematic to the external FPGA pin file (which is updated). Net names from the Schematic will be copied to the Signal names in the FPGA pin file; the source `csv` pin file is rewritten.
  3. ![](../../../reference-pics/Ico_ToLeft.webp) (Update Schematic) – change the schematic net name to match the Signal name in the external FPGA pin file (schematic is updated). Net labels in Schematic will change to match the source FPGA Signal names.
  4. ![](../../../reference-pics/Ico_NoAction.webp) (Ignore) – reject changes, no updates will be performed.
  5. ![](../../../reference-pics/PinMapper_warningsymbol_AD18.1.webp) (Warning) – there is a non-critical difference in pin name matching between the schematic and external (FPGA) file. If desired, select an update option (or Ignore) from the drop-down menu.
  6. ![](../../../reference-pics/Ico_Error.webp) (Fatal Error) – there is a critical difference in pin name matching between the schematic and external (FPGA) file. Note that this Fatal Error must be resolved before making any updates.
6. Choose the appropriate action from the icon drop-down menu for each entry (row) in the table and select **Apply** .
  1. When the ![](../../../reference-pics/Ico_ToRight.webp) action is selected, net names from the Schematic will be copied to the Signal names in the FPGA pin file – the source `csv` pin file is rewritten.
  2. When the ![](../../../reference-pics/Ico_ToLeft.webp) action is selected, net labels in Schematic will change to match the source FPGA Signal names.
Note that the right-click menu for a table entry offers a range of bulk selection options for pin name updates.
## Additional Abilities
The dialog's Part Selection allows the pins that are listed in the mapping table to be filtered by the selected Part. You can also check for Parts that are not placed in the schematic, and Parts that are not synced with the external FPGA file (red indicator). ![](../../../reference-pics/PinMapper-PartSelection.webp)
If there are multiple component parts linked with the external file, the Pin Mapper dialog allows you to switch between options for this kind of component. ![](../../../reference-pics/PinMapper-SwitchComponent.webp)
The grid tables include the following right-click menu commands:
 
 
U
p
d
a
t
e
 
A
l
l
 
p
i
n
s
 
i
n
 
S
c
h
e
m
a
t
i
c
 
-
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
a
l
l
 
p
i
n
 
n
a
m
e
s
 
i
n
 
t
h
e
 
s
c
h
e
m
a
t
i
c
.
 
 
U
p
d
a
t
e
 
A
l
l
 
p
i
n
s
 
i
n
 
P
i
n
 
F
i
l
e
 
-
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
a
l
l
 
p
i
n
 
n
a
m
e
s
 
i
n
 
t
h
e
 
p
i
n
 
f
i
l
e
.
 
 
I
g
n
o
r
e
 
f
o
r
 
A
l
l
 
p
i
n
s
 
-
 
c
h
o
o
s
e
 
t
o
 
i
g
n
o
r
e
 
f
o
r
 
a
l
l
 
p
i
n
s
.
 
 
U
p
d
a
t
e
 
S
e
l
e
c
t
e
d
 
p
i
n
s
 
i
n
 
S
c
h
e
m
a
t
i
c
 
-
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
s
e
l
e
c
t
e
d
 
p
i
n
 
n
a
m
e
s
 
i
n
 
t
h
e
 
s
c
h
e
m
a
t
i
c
.
 
 
U
p
d
a
t
e
 
S
e
l
e
c
t
e
d
 
p
i
n
s
 
i
n
 
P
i
n
 
F
i
l
e
 
-
 
c
h
o
o
s
e
 
t
o
 
u
p
d
a
t
e
 
s
e
l
e
c
t
e
d
 
p
i
n
 
n
a
m
e
s
 
i
n
 
t
h
e
 
p
i
n
 
f
i
l
e
.
 
 
I
g
n
o
r
e
 
f
o
r
 
S
e
l
e
c
t
e
d
 
p
i
n
s
 
-
 
c
h
o
o
s
e
 
t
o
 
i
g
n
o
r
e
 
f
o
r
 
s
e
l
e
c
t
e
d
 
p
i
n
s
.
 
 
D
e
f
a
u
l
t
 
f
o
r
 
A
l
l
 
p
i
n
s
 
-
 
c
h
o
o
s
e
 
t
o
 
u
s
e
 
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
 
f
o
r
 
a
l
l
 
p
i
n
s
.
 
 
D
e
f
a
u
l
t
 
f
o
r
 
S
e
l
e
c
t
e
d
 
p
i
n
s
 
-
 
c
h
o
o
s
e
 
t
o
 
u
s
e
 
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
 
f
o
r
 
s
e
l
e
c
t
e
d
 
p
i
n
s
.
If there are pins where different net names are assigned in the Schematic and FPGA sides, then this can be checked in an ERC where they are displayed as violation in the Messages panel (not yet implemented).
If you would like to start the workflow with a FPGA pin file from the schematic side, then an Altium Pin Report file can be generated – select the Export button in the Pin Mapper dialog.
Currently, only general pin parameters can be copied, however support for more advanced data such as Swap group etc is planned. Swapping must be defined manually at the moment by importing changes from the FPGA pin file data.
Since the external pin file is linked to a component, a new component model (Pin Info) is created and shown in the Models list in the Component Properties panel. In the future, this will provide an easy way to add FPGA pin data to a Library component. The panel's Models section also allows the Pin Info to removed or modified.
When a component has model Pin Info, additional pin parameters and options will be available for that component in the [Configure Pin Swapping](/documentation/altium-designer/sch-pcb/swapping-pins-pairs-parts#Configure_Pin_Swapping_Dlg) dialog. [![](../../../reference-pics/Pnl_Properties-Component.webp)](../../../reference-pics/Pnl_Properties-Component.webp) Note that when a component has a Pin Info model assigned, the **Pin Group** column (under **Swap Data** ) in the *Configure Pin Swapping* dialog becomes read-only for preventing data from being unsynced with Pin Mapping. To avoid this, remove the Pin Info model from part properties or the link to the external pin info file ( `*.csv` ) from the *Pin Mapper* dialog.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.