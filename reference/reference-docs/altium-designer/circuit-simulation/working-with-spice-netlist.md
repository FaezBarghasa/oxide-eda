# Working with a SPICE Netlist

_Source: https://www.altium.com/documentation/altium-designer/circuit-simulation/working-with-spice-netlist_

The SPICE netlist is a textual representation of the circuit. It must include all necessary components with parameters, component models, connections, and types of analysis. It is the SPICE netlist that is processed by the simulation engine. The graphical representation of the schematic is used to simplify the creation of the netlist from the user's work when simulating. Because the netlist is created automatically when designing the schematic, there is no need to create it manually, and that simplifies the process and reduces potential errors.
The specification of components and connections requires a special syntax to describe the circuit. Despite the complexity of the method, it has its advantages – it allows you to work directly with and simulate from a netlist, as well as from a schematic.
Components in imported designs or those placed from installed
database libraries
are included in the generated simulation netlist if they have an assigned simulation model.
## Creating a Netlist
To generate the simulation netlist from your current schematic, select **Simulate » Generate Netlist** from the menus. To create a new, empty netlist, select the **File » New » Mixed-Signal Simulation » AdvancedSim Netlist** command from the menus.
To understand the content, consider an example netlist shown below that matches the schematic shown beneath it.
![Example netlist.](../../../reference-pics/Simulation_ExampleNetlist.webp)
Example netlist.
![The schematic that the netlist was generated from.](../../../reference-pics/Simulation_ExampleNetlist_Schematic.webp)
The schematic that the netlist was generated from.
Lines with an asterisk * at the beginning are comments, used as an auxiliary text
CC11 0 NetC11_2 100nF is the component description, where:
 
 
C
C
1
1
 
c
o
m
p
o
n
e
n
t
 
d
e
s
i
g
n
a
t
i
o
n
 
 
0
 
N
e
t
C
1
1
_
2
 
–
 
n
e
t
s
 
t
h
a
t
 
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
'
s
 
p
i
n
s
 
a
r
e
 
c
o
n
n
e
c
t
e
d
 
t
o
;
 
i
n
 
t
h
i
s
 
e
x
a
m
p
l
e
,
 
t
h
e
 
f
i
r
s
t
 
p
i
n
 
o
f
 
t
h
e
 
c
a
p
a
c
i
t
o
r
 
i
s
 
c
o
n
n
e
c
t
e
d
 
t
o
 
t
h
e
 
G
N
D
 
(
0
)
 
c
i
r
c
u
i
t
,
 
t
h
e
 
s
e
c
o
n
d
 
t
o
 
N
e
t
C
1
1
_
2
 
 
1
0
0
n
F
 
–
 
c
o
m
p
o
n
e
n
t
 
v
a
l
u
e
VV6 NetC14_2 0 DC 0 PULSE(0 5 100n 10n 10n 400n 1u) AC 1mV 0 – signal source description:
 
 
V
V
6
 
–
 
c
o
m
p
o
n
e
n
t
 
d
e
s
i
g
n
a
t
i
o
n
 
 
N
e
t
C
1
4
_
2
 
0
 
–
 
c
o
m
p
o
n
e
n
t
 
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
i
n
s
 
 
D
C
 
0
 
/
 
A
C
 
1
m
V
 
/
 
0
 
–
 
s
i
g
n
a
l
 
s
o
u
r
c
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
s
:
 
D
C
,
 
A
C
,
 
p
h
a
s
e
 
 
P
U
L
S
E
(
0
 
5
 
1
0
0
n
 
1
0
n
 
1
0
n
 
4
0
0
n
 
1
u
)
 
–
 
o
u
t
p
u
t
 
s
i
g
n
a
l
 
p
a
r
a
m
e
t
e
r
s
:
 
I
n
i
t
i
a
l
 
V
a
l
u
e
,
 
P
u
l
s
e
d
 
V
a
l
u
e
,
 
T
i
m
e
 
D
e
l
a
y
,
 
R
i
s
e
 
T
i
m
e
,
 
F
a
l
l
 
T
i
m
e
,
 
P
u
l
s
e
 
W
i
d
t
h
,
 
P
e
r
i
o
d
.PRINT =1 NetC13_1 NetC14_2 – command to show signals in the form of a plot
*Selected Circuit Analyses :
 
 
.
T
R
A
N
 
1
 
1
0
u
 
0
 
1
 
–
 
s
e
l
e
c
t
e
d
 
t
y
p
e
 
o
f
 
c
a
l
c
u
l
a
t
i
o
n
 
(
t
r
a
n
s
i
e
n
t
 
c
a
l
c
u
l
a
t
i
o
n
)
 
a
n
d
 
c
a
l
c
u
l
a
t
i
o
n
 
p
a
r
a
m
e
t
e
r
s
 
(
s
t
a
r
t
 
t
i
m
e
,
 
e
n
d
 
t
i
m
e
,
 
s
t
e
p
)
*Models and Subcircuits :
 
 
.
m
o
d
e
l
 
P
M
O
S
F
E
T
_
L
e
v
e
l
1
 
p
m
o
s
 
(
L
e
v
e
l
=
1
)
 
–
 
l
i
n
k
 
t
o
 
t
h
e
 
t
r
a
n
s
i
s
t
o
r
 
m
o
d
e
l
 
u
s
e
d
.END – end of the document
To run a simulation directly from an open netlist, select the **Simulate » Run** command from the main menus (shortcut: **F9** ).
## Areas of SPICE User Code
Areas of user SPICE-code is a mechanism for transferring Mixed Sim simulator commands from the circuit to the netlist. This mechanism is used to quickly prototype sections of the circuit, which enables whole SPICE code sections to be defined directly on the circuit, such as model definitions, parameters, and simulator instructions for calculations.
Areas of user SPICE-code cannot replace SPICE components completely. This means that it is not possible to generate a task for an electrical circuit simulator using only the SPICE user code areas. Therefore, this mechanism is a helpful addition for advanced users, but it does not exclude the need to describe the circuit in the schematic’s graphical format.
To define the area of user SPICE code:
1. Add a Text Frame object on the schematic.
2. Add the .nsx text as the first line in the text frame.
3. Below the .nsx line, write SPICE code according to SPICE syntax requirements.
When generating a netlist, an area will appear containing text from the custom SPICE code section.
Within a schematic sheet, you can define as many areas of the user SPICE code as needed. All areas will be combined into a single block in the netlist.
[![An example of defining the areas of user SPICE code.](../../../reference-pics/Simulation_SPICEUserCode_AD23.webp)](../../../reference-pics/Simulation_SPICEUserCode_AD23.webp)
An example of defining the areas of user SPICE code.
Areas of user SPICE-code can be used to redefine the
global parameters
specified in the
Global Parameters
tab of the
Advanced Parameters Settings
dialog. When defining a parameter with the same name in the
Global Parameters
tab and in the user SPICE-code area, the Text Frame information will have the higher priority.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.