# Exporting a Design to Ansys EDB Format

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/ansys-edb-export_

## ANSYS ® Engineering Simulation Software
[ANSYS](https://www.ansys.com/) develops engineering simulation software for use in a range of engineering disciplines, including electronic design. ANSYS brings together a broad range of analysis and simulation tools into a single interface, called ANSYS ® Electronics Desktop™. Using ANSYS Electronics Desktop, engineers can integrate rigorous 2D and 3D physics analyses with system and circuit simulations, all inside a single framework.
ANSYS SIwave is a design platform for power integrity, signal integrity and EMI analysis, that can be used for both printed circuit boards and IC design.
ECAD software, such as Altium Designer, can interface to ANSYS Electronics Desktop by exporting the PCB layout as an EDB file.
Learn more about [ANSYS ® SIwave™](https://www.ansys.com/products/electronics/ansys-siwave)
## Interfacing to ANSYS ® Electronics Desktop™
The PCB layout is transferred to ANSYS Electronics Desktop by exporting it as an EDB file.
To access the ANSYS EDB file export capabilities in Altium Designer, the **Ansys EDB Exporter** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
For seamless collaboration between ECAD and simulation engineers that includes bi-directional push/pull of design changes between the Altium Designer and Ansys Electronics Desktop (AEDT), bi-directional communication using the commenting system and pushing simulation results from Ansys, consider using the **Ansys CoDesigner** functionality – [learn more](/documentation/altium-designer/analyzing-pcb/ansys-codesigner) .
## Exporting the Design from Altium Designer
To export the PCB layout, along with the components and connectivity, select **File » Export » Ansys EDB** from the PCB editor main menus.
After launching the command, a dialog open in which you can select the desired folder for export (by default, this is the parent folder for the project). Once chosen, the *Ansys EDB Export Options* dialog will open. Use the dialog to configure what is to be included in the export.
![](../../../reference-pics/Dlg_AnsysEDBExportOptions_AD22.webp)
**Options and Controls of the Ansys EDB Export Options Dialog**
Some of this dialog's options/controls are straightforward and require no further explanation. Those that do are described below.
| Component Types |
|---|
| Resistors | Enter the resistor component value that is mapped to the property for RLC components in the Ansys component model that you want to be included in the export process. |
| Capacitors | Enter the capacitor component value that is mapped to the property for RLC components in the Ansys component model that you want to be included in the export process. |
|  |
| Inductors | Enter the inductor component value that is mapped to the property for RLC components in the Ansys component model that you want to be included in the export process. |
| Integrated Circuits | Enter the integrated circuit component value that is mapped to the property for RLC components in the Ansys component model that you want to be included in the export process. |
| Input/Output | Enter the input/output component value that is mapped to the property for RLC components in the Ansys component model that you want to be included in the export process. |
The component type (resistor, capacitor, inductor) is deduced from the component's designator prefix: R – resistor, L – inductor, C- capacitor. Components with any other designator prefix are assigned the Part Type property value of Other in ANSYS. The component value is mapped to the **R** , **L** or **C** property for RLC components in the ANSYS component model. This can be accessed through the **Model Info** button in ANSYS.
| Others |
|---|
| Merge Net Tie Nets | When enabled, if a design contains nets that are connected by Net-Tie components, the nets will be reported as distinguished single nets in the netlist. |
| Override Part Number With | Enable to use the drop-down to specify the parameter that should be used as a local part name rather than using Comment by default. You can also enter the parameter by typing directly in the field. This option is available only if the Ansys EDB Exporter extension you have installed is version 1.0.12.180 or later. |
With options defined, click **OK** to proceed with the export. The PCB document will be saved as an `*.edb` file and a dialog will open confirming that the save was successful. The exported data is written into a file in an automatically-created EDB folder, named `\[Project folder]\[Project name].edb\edb.def` .
Once the PCB design has been exported as an `EDB.def` file, it can be imported into any ANSYS tool that supports EDB Import.
### Exported Data
The following PCB objects are exported:
Copper objects (tracks, arcs, fills, regions, polygons, pads)
Vias
Components
Board layers, including the following supported layer material properties (defined in the *Layer Stack Manager* ):
 
 
`
P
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
`
 
(
n
o
t
e
 
t
h
a
t
 
t
h
e
 
P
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
 
(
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
 
c
o
n
s
t
a
n
t
)
 
i
s
 
s
e
t
 
o
n
l
y
 
f
o
r
 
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
)
.
 
 
`
P
e
r
m
e
a
b
i
l
i
t
y
`
 
 
`
C
o
n
d
u
c
t
i
v
i
t
y
`
 
(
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
 
v
a
l
u
e
 
o
f
 
`
5
.
8
e
7
`
 
i
s
 
s
e
t
 
f
o
r
 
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
)
.
 
 
`
D
i
e
l
e
c
t
r
i
c
L
o
s
s
T
a
n
g
e
n
t
`
 
 
`
M
a
g
n
e
t
i
c
L
o
s
s
T
a
n
g
e
n
t
`
Board outline, from the Altium Designer board shape (irregular board shapes are supported, board cutouts are not supported).
Net classes and differential pairs.
Copper resistance and via plating thickness values defined in the Layer Stack Manager – [learn more](/documentation/altium-designer/pcb/defining-layer-stack#editing_the_layer_stack_properties) .
No custom properties are currently supported. Also note that the following predefined software material names (as defined in ANSYS software) are used:
solder
,
solderMask
,
FR4_epoxy
(for dielectrics),
copper
(for electrical layers). ANSYS software recognizes material by its name.
### Exported Component Data
For each component, the following component data is exported:
**ComponentType** - mapped to the **Part Type** property in ANSYS. The component type (resistor, capacitor, inductor) is deduced from the component's designator prefix, R - resistor, L - inductor, C- capacitor. Components with any other designator prefix are assigned the **Part Type** property value of **Other** in ANSYS.
**Component Value** - mapped to the **R** , **L** or **C** property for RLC components in the ANSYS component model (accessed through the **Model Info** button in ANSYS). The EDB exporter checks for the component value in:
 
 
a
 
n
a
m
e
d
 
p
a
r
a
m
e
t
e
r
 
-
 
R
e
s
i
s
t
a
n
c
e
,
 
C
a
p
a
c
i
t
a
n
c
e
 
o
r
 
I
n
d
u
c
t
a
n
c
e
,
 
o
r
 
 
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
 
c
a
l
l
e
d
 
V
a
l
u
e
,
 
o
r
 
 
t
h
e
 
C
o
m
m
e
n
t
 
p
a
r
a
m
e
t
e
r
 
 
i
f
 
n
o
t
 
d
e
t
e
c
t
e
d
,
 
a
 
d
e
f
a
u
l
t
 
v
a
l
u
e
 
i
s
 
u
s
e
d
 
(
r
e
s
i
s
t
a
n
c
e
 
-
 
`
5
0
O
h
m
`
 
,
 
c
a
p
a
c
i
t
a
n
c
e
 
-
 
`
1
n
F
`
 
,
 
i
n
d
u
c
t
a
n
c
e
 
-
 
`
1
p
H
`
 
)
.
 
T
h
e
s
e
 
d
e
f
a
u
l
t
s
 
a
r
e
 
r
e
c
o
m
m
e
n
d
e
d
 
b
y
 
A
N
S
Y
S
.
**Footprint** - the footprint name is mapped to the **Part** property in ANSYS.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.