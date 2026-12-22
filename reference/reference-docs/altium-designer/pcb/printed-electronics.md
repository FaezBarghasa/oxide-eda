# Designing for Printed Electronics

_Source: https://www.altium.com/documentation/altium-designer/pcb/printed-electronics_

## Printed Electronic Design
An exciting evolution in the design and development of electronic products is the ability to print the electronic circuit directly onto a substrate, such as a plastic molding that becomes a part of the product.
| ❯ ❮ 1 Javascript |
|---|
| These slides show the 2D and 3D views of an example printed electronics layout. (Image courtesy of "csi entwicklungstechnik" from their design utilizing TactoTek® In-Mold Structural Electronics). |
This surface-oriented implementation technique is referred to as *Printed Electronics* . While the term *Printed Electronics* is not a precise description of the technology, as printing is not the only technique used to create it, the term has broad industry acceptance and will be used on this page.
There are a number of approaches being developed to create printed electronics, including: 3D printing with conductive inks; stamping techniques that can create conductors as well as simple circuit elements, such as transistors; and laser deposition techniques that can build up conduction paths at very small scales, with ultra-high precision.
Printed electronics will become a pivotal technology, allowing the integration of electronics into new markets. Printed electronics allow an intimate connection between the circuit and the product. From a flexible sensor that attaches directly to the body, through to a multi-sensor, finger tip-shaped molding that allows a robotic hand to hold a soft plastic cup as liquid is poured into it, printed electronics will allow innovative new solutions to be developed across many market segments.
## The Technology
In terms of *what* the technology delivers, the game remains the same - electronic components are connected together via conductive pathways, forming an electronic circuit that performs a useful function. What differs is the approach used to build up the circuit.
The layer-oriented fabrication technology used to make a traditional PCB is a *reductive process* . Each conductive layer starts as a continuous sheet of conductive material, such as copper, which is then etched away, leaving only the copper that forms the required conductive pathways. It is also a multi-staged process, as the individual conductive layers are sandwiched together with alternating layers of insulation, and various drilling and post-plating processes applied.
Printed electronics is an *additive process* , the signal pathways are printed directly onto a substrate. If a subsequent signal pathway needs to cross an existing pathway, a small patch of insulation is printed directly in the required location. Acting as a tiny bridge, it allows the new signal pathway to be printed across the existing pathway, without connecting to it. As an example, if the design is using the [DuPont InMold](http://www.dupont.com/products-and-services/electronic-electrical-materials/printed-electronics/products/in-mold-electronic-technology.html) technology, the circuit is first printed onto a flat plastic substrate, which is then thermoformed and injection molded into the final product shape.
Using printed electronics, the humble rigid fiberglass printed circuit board substrate is no longer required. Instead, the circuit is formed directly as a part of the product, the conductors ultimately following the shape and contours of the product's surface. As there is less material used and less waste, printed electronics will ultimately become a more cost-effective approach than a traditional PCB, in many situations.
**NOTE** - at this stage, only flat substrate surfaces are supported by the printed electronics design functionality in Altium Designer. For fully 3D circuit design, Altium Designer's dedicated 3D-MID design tool is available now.
Refer to the [True 3D-MID Design](https://www.altium.com/altium-designer/features/true-3d-circuit-design) feature page for an overview of the functionality.
Refer to the [3D-MID Design](/documentation/altium-designer/pcb/3d-mid-design) documentation page to learn more.
## Designing Printed Electronics in Altium Designer
Apart from the substrate that the design is printed on, there are no physical layers in a printed electronics product - conductive pathways are printed directly onto the substrate. Where the design requires pathways to cross over each other a small patch of dielectric material is printed in that location, sufficiently expanded beyond the crossover to achieve the required level of isolation between the different signals.
[![](../../../reference-pics/TrackCrossOver.webp?VersionId=HyVN76CQzJKeU_NEmVja.UF6WYWIVBOm)](../../../reference-pics/TrackCrossOver.webp?VersionId=HyVN76CQzJKeU_NEmVja.UF6WYWIVBOm)
The outputs required to drive the printing process are generated using a standard output format, such as Gerber.
The outputs will include a file for:
Each conductive printing pass - essentially the same as a copper routing layer in a traditional PCB
Each dielectric printing pass - since dielectric patches are printed, their shapes are also specified in an output file, such as a Gerber file.
### Defining the Layer Stack
So how are these multiple printing passes defined in the PCB editor? In printed electronics, each printing pass requires an output file, so rather than thinking of it as a series of copper layers separated by dielectric layers, think of it as a set of printing passes, with each pass either being a conductive layer of ink, or a non-conductive layer of ink.
To create a printed electronics design, first create a new PCB using **File » New » PCB** from the main menus.
![](../../../reference-pics/FileNewPCB_AD19.webp?VersionId=AeYXmLufbfOwtS4VwZSrmlGvYma7duu8)
Configuring a new board as a printed electronics design is done in the [Layer Stack Manager](/documentation/altium-designer/nfs-19-0layer-stack-management-enhancements-ad) . Choose **Design » Layer Stack Manager** from the main menus to access the *Layer Stack Manager* . Use the ![](../../../reference-pics/Btn_Features.webp?VersionId=hw.5OhrrFh_SD01_iiYoe0maPmMmryQE) drop-down then select **Printed Electronics** or select **Tools » Features » Printed Electronics** from the main menus.
![A new PCB defaults to two copper layers, separated by a dielectric layer.](../../../reference-pics/PrintedElectronics_Lsm1.webp?VersionId=7qAbCHqr3AxvKnuzoTnwC0ZvbQpYLL9c) A new PCB defaults to two copper layers, separated by a dielectric layer.
When the **Printed Electronics** feature is enabled, the dielectric layer between the two copper layers disappears. Why? Because printed electronics require an output file for every layer, so dielectric layers are not used as they are not used to generate output files.
![When the Printed Electronics feature is enabled, the dielectric layer is removed.](../../../reference-pics/PrintedElectronics_Lsm2.webp?VersionId=PKbxg7YYTHkLRN9LpI5IZDVb3EnPVOFw) When the **Printed Electronics** feature is enabled, the dielectric layer is removed.
Instead, non-conductive layers are added. Dielectric shapes, referred to as patches, can be manually or automatically defined on these layers where ever signal paths need to cross each other on the conductive layers.
![Non-Conductive layers can be inserted between the Conductive layers, and dielectric patches defined on them.](../../../reference-pics/Conductive_Nonconductive_AD19.webp?VersionId=DdbjSvqAbRqiMXmWom24CLhSLlkGBgqh)
**Non-Conductive** layers can be inserted between the **Conductive** layers, and dielectric patches defined on them.
Right-click on a layer to insert a layer above or below, move a layer up or down, or delete a layer. Printed electronics do not use the Bottom Solder or Bottom Overlay; these have been removed.
Once the layers have been added, set the properties of the material for each layer.
![Use the ellipsis button to select the material to use for each printed layer.](../../../reference-pics/PrintedElectronics_Lsm4.webp?VersionId=SjPWiq6944VXtGMPJtWfarCMiGXFeQ.2) Use the ellipsis button to select the material to use for each printed layer.
### Material Selection
The material used in both traditional PCB design and printed electronic design are selected in the Layer Stack Manager's Material Library.
When the Layer Stack Manager is open, use the **Tools » Material Library** command to open the *Altium Material Library* dialog.
![](../../../reference-pics/MaterialLibrary_PE.webp?VersionId=HI4qS6dPl83UJAmTTbV5IGtHYrqjVMHx)
The Altium Material Library dialog includes materials for both conductive and non-conductive layers.
New materials can be defined in the library, click the New button at the bottom of the dialog. If user-defined materials are created, they can be saved to and loaded from a user-defined materials library.
To select a material for a specific layer, click the ellipsis control ( ![](../../../reference-pics/Icon_Elipsis.webp?VersionId=h9XES06NH6RUUkCOZhoiRIW8BiqKzqaj) ) in the Material cell for that layer in the Layer Stack Manager. The Select Material dialog will open, displaying only the materials that are suitable for that layer Type. Select the required material and click OK .
### Properties Panel
When the **Printed Electronics Stackup** tab of the Layer Stack document is active, the *Properties* panel allows you to edit and configure the layer properties of the Layer Stack for a printed design.
[![](../../../reference-pics/LSM_ElectronicsStackup_AD20_.webp?VersionId=_WtQs52DL4Bw6ULrpddKM0wBVN0SHsrF)](../../../reference-pics/LSM_ElectronicsStackup_AD20_.webp?VersionId=_WtQs52DL4Bw6ULrpddKM0wBVN0SHsrF)
Layer
 
 
N
a
m
e
 
–
 
t
h
e
 
n
a
m
e
 
o
f
 
t
h
e
 
l
a
y
e
r
.
 
 
M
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
 
–
 
t
h
e
 
l
a
y
e
r
 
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
 
 
M
a
t
e
r
i
a
l
 
–
 
t
h
e
 
l
a
y
e
r
 
m
a
t
e
r
i
a
l
.
 
T
h
i
s
 
c
a
n
 
b
e
 
p
r
e
-
d
e
f
i
n
e
d
 
i
n
 
t
h
e
 
A
l
t
i
u
m
 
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
 
d
i
a
l
o
g
 
(
 
T
o
o
l
s
 
»
 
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
 
)
 
i
n
 
t
h
e
 
C
o
n
s
t
r
u
c
t
i
o
n
s
 
f
i
e
l
d
,
 
o
r
 
u
s
e
r
-
d
e
f
i
n
e
d
 
i
n
 
t
h
e
 
L
a
y
e
r
 
S
t
a
c
k
.
 
C
l
i
c
k
 
t
o
 
o
p
e
n
 
t
h
e
 
S
e
l
e
c
t
 
M
a
t
e
r
i
a
l
 
d
i
a
l
o
g
 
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
 
d
e
s
i
r
e
d
 
m
a
t
e
r
i
a
l
 
f
o
r
 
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
y
 
s
e
l
e
c
t
e
d
 
l
a
y
e
r
 
i
n
 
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
.
 
 
T
h
i
c
k
n
e
s
s
 
–
 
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
.
 
 
D
k
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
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
 
C
o
n
s
t
a
n
t
 
(
a
l
s
o
 
r
e
f
e
r
r
e
d
 
t
o
 
a
s
 
ε
r
 
i
n
 
e
l
e
c
t
r
o
m
a
g
n
e
t
i
c
s
)
.
 
T
h
i
s
 
i
n
d
i
c
a
t
e
s
 
t
h
e
 
r
e
l
a
t
i
v
e
 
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
 
o
f
 
a
n
 
i
n
s
u
l
a
t
o
r
 
m
a
t
e
r
i
a
l
,
 
w
h
i
c
h
 
r
e
f
e
r
s
 
t
o
 
i
t
s
 
a
b
i
l
i
t
y
 
t
o
 
s
t
o
r
e
 
e
l
e
c
t
r
i
c
a
l
 
e
n
e
r
g
y
 
i
n
 
a
n
 
e
l
e
c
t
r
i
c
 
f
i
e
l
d
.
 
F
o
r
 
i
n
s
u
l
a
t
i
n
g
 
p
u
r
p
o
s
e
s
,
 
a
 
m
a
t
e
r
i
a
l
 
w
i
t
h
 
l
o
w
e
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
 
c
o
n
s
t
a
n
t
 
i
s
 
b
e
t
t
e
r
 
a
n
d
 
i
n
 
R
F
 
a
p
p
l
i
c
a
t
i
o
n
s
,
 
a
 
h
i
g
h
e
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
 
c
o
n
s
t
a
n
t
 
m
a
y
 
b
e
 
d
e
s
i
r
a
b
l
e
.
 
I
n
 
a
d
d
i
t
i
o
n
,
 
t
h
e
 
l
o
w
e
r
 
t
h
e
 
r
e
l
a
t
i
v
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
 
c
o
n
s
t
a
n
t
,
 
t
h
e
 
c
l
o
s
e
r
 
t
h
e
 
p
e
r
f
o
r
m
a
n
c
e
 
o
f
 
t
h
e
 
m
a
t
e
r
i
a
l
 
t
o
 
t
h
a
t
 
o
f
 
a
i
r
.
 
T
h
i
s
 
p
r
o
p
e
r
t
y
 
i
s
 
c
r
i
t
i
c
a
l
 
t
o
 
m
a
t
c
h
i
n
g
 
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
 
r
e
q
u
i
r
e
m
e
n
t
s
 
o
f
 
c
e
r
t
a
i
n
 
t
r
a
n
s
m
i
s
s
i
o
n
 
l
i
n
e
s
.
 
 
D
f
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
D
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
 
F
a
c
t
o
r
.
 
T
h
i
s
 
i
n
d
i
c
a
t
e
s
 
t
h
e
 
e
f
f
i
c
i
e
n
c
y
 
o
f
 
i
n
s
u
l
a
t
i
n
g
 
m
a
t
e
r
i
a
l
 
b
y
 
s
h
o
w
i
n
g
 
t
h
e
 
r
a
t
e
 
o
f
 
e
n
e
r
g
y
 
l
o
s
s
 
f
o
r
 
a
 
c
e
r
t
a
i
n
 
m
o
d
e
 
o
f
 
o
s
c
i
l
l
a
t
i
o
n
,
 
s
u
c
h
 
a
s
 
m
e
c
h
a
n
i
c
a
l
,
 
e
l
e
c
t
r
i
c
a
l
,
 
o
r
 
e
l
e
c
t
r
o
m
e
c
h
a
n
i
c
a
l
 
o
s
c
i
l
l
a
t
i
o
n
.
 
I
n
 
o
t
h
e
r
 
w
o
r
d
s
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
 
p
r
o
p
e
r
t
y
 
o
f
 
a
 
m
a
t
e
r
i
a
l
 
t
h
a
t
 
d
e
s
c
r
i
b
e
s
 
h
o
w
 
m
u
c
h
 
o
f
 
t
h
e
 
e
n
e
r
g
y
 
t
r
a
n
s
m
i
t
t
e
d
 
i
s
 
a
b
s
o
r
b
e
d
 
b
y
 
t
h
e
 
m
a
t
e
r
i
a
l
.
 
T
h
e
 
g
r
e
a
t
e
r
 
t
h
e
 
l
o
s
s
 
t
a
n
g
e
n
t
,
 
t
h
e
 
l
a
r
g
e
r
 
t
h
e
 
e
n
e
r
g
y
 
a
b
s
o
r
p
t
i
o
n
 
i
n
t
o
 
t
h
e
 
m
a
t
e
r
i
a
l
.
 
T
h
i
s
 
p
r
o
p
e
r
t
y
 
d
i
r
e
c
t
l
y
 
i
m
p
a
c
t
s
 
t
h
e
 
s
i
g
n
a
l
 
a
t
t
e
n
u
a
t
i
o
n
 
a
t
 
h
i
g
h
 
s
p
e
e
d
s
.
 
 
F
r
e
q
u
e
n
c
y
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
f
r
e
q
u
e
n
c
y
 
a
t
 
w
h
i
c
h
 
t
h
e
 
m
a
t
e
r
i
a
l
 
i
s
 
t
e
s
t
e
d
 
a
n
d
 
t
h
e
 
v
a
l
u
e
 
t
h
a
t
 
D
k
 
/
 
D
f
 
c
o
r
r
e
s
p
o
n
d
 
t
o
 
a
 
c
e
r
t
a
i
n
 
f
r
e
q
u
e
n
c
y
.
 
F
r
e
q
u
e
n
c
y
 
i
s
 
a
l
s
o
 
t
a
k
e
n
 
f
r
o
m
 
m
a
t
e
r
i
a
l
 
r
e
f
e
r
e
n
c
e
s
.
 
 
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
 
 
C
o
l
o
r
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
r
e
q
u
i
r
e
d
 
c
o
l
o
r
 
o
f
 
t
h
e
 
s
o
l
d
e
r
 
m
a
s
k
.
 
C
l
i
c
k
 
t
o
 
o
p
e
n
 
a
 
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
 
s
e
t
/
c
h
a
n
g
e
 
t
h
e
 
c
o
l
o
r
.
 
 
S
o
l
i
d
 
–
 
N
/
A
 
 
M
a
t
e
r
i
a
l
 
F
r
e
q
u
e
n
c
y
 
–
 
N
/
A
 
 
G
l
a
s
s
T
r
a
n
s
T
e
m
p
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
G
l
a
s
s
 
T
r
a
n
s
i
t
i
o
n
 
T
e
m
p
e
r
a
t
u
r
e
 
(
a
l
s
o
 
k
n
o
w
n
 
a
s
 
T
 
G
 
)
 
a
n
d
 
i
s
 
t
h
e
 
t
e
m
p
e
r
a
t
u
r
e
 
a
t
 
w
h
i
c
h
 
t
h
e
 
r
e
s
i
n
 
c
h
a
n
g
e
s
 
f
r
o
m
 
a
 
g
l
a
s
s
-
l
i
k
e
 
s
t
a
t
e
 
t
o
 
a
n
 
a
m
o
r
p
h
o
u
s
 
s
t
a
t
e
 
c
h
a
n
g
i
n
g
 
i
t
s
 
m
e
c
h
a
n
i
c
a
l
 
b
e
h
a
v
i
o
r
,
 
i
.
e
.
 
e
x
p
a
n
s
i
o
n
 
r
a
t
e
.
 
 
N
o
t
e
 
–
 
e
n
t
e
r
 
a
n
y
 
p
e
r
t
i
n
e
n
t
 
n
o
t
e
s
 
f
o
r
 
t
h
e
 
l
a
y
e
r
.
 
 
C
o
m
m
e
n
t
 
–
 
e
n
t
e
r
 
a
n
y
 
n
e
c
e
s
s
a
r
y
 
c
o
m
m
e
n
t
s
 
f
o
r
 
t
h
e
 
l
a
y
e
r
.
Board
 
 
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
 
 
L
a
y
e
r
s
 
–
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
c
o
n
d
u
c
t
i
v
e
 
l
a
y
e
r
s
.
 
 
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
s
 
–
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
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
s
.
 
 
C
o
n
d
u
c
t
i
v
e
 
T
h
i
c
k
n
e
s
s
 
–
 
t
h
i
s
 
i
s
 
t
h
e
 
s
u
m
 
o
f
 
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
e
s
 
o
f
 
a
l
l
 
s
i
g
n
a
l
 
a
n
d
 
p
l
a
n
e
 
l
a
y
e
r
s
 
(
a
l
l
 
c
o
p
p
e
r
 
o
r
 
c
o
n
d
u
c
t
i
v
e
 
l
a
y
e
r
s
)
.
 
 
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
 
T
h
i
c
k
n
e
s
s
 
–
 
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
(
s
)
.
 
 
T
o
t
a
l
 
T
h
i
c
k
n
e
s
s
 
–
 
t
h
e
 
t
o
t
a
l
 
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
 
f
i
n
i
s
h
e
d
 
b
o
a
r
d
.
Other
**Roughness** – shows roughness of conductive layers.
Model Type – preferred model for calculating the impact of surface roughness (refer to the articles below for more information on the various models). Applies to all copper layers in the stack.
Surface Roughness – value of the surface roughness (available from your fabricator). Enter a value ​between 0 to 10µm, default is 0.1µm
Roughness Factor – characterizes the expected maximal increase in conductor losses due to the roughness effect. Enter a value between 1 to 100, default is 2.
### Routing the Nets
The nets in a printed electronics design are routed in the same way as a traditional PCB, using the Interactive Routing command.
Conductive layer transitions are performed using the + and - keys on the numeric keypad, or the Ctrl+Shift+Wheelroll shortcut.
When you change layers during routing a via is added, the via properties are determined by the applicable Routing Via Style design rule.
#### Are Vias Needed?
The software needs to place a via to maintain the connectivity of the net during routing, and also to manage the connectivity when the routing is modified by pushing or dragging. Vias are not needed for layer-to-layer connectivity, the software assumes that overlapping tracks on different layers are connected.
The vias can have their diameter set to the same size as the routing width.
#### Increasing the Route Thickness
The route thickness can be built up if required, for example, to implement a structure such as a printed antenna. This is achieved by placing multiple routes on top of one another, on different conductive layers.
![](../../../reference-pics/Antenna.webp?VersionId=PXqnkAx4TQYHp0IW8dVmQVg5q5Bx3rGF)
### Adding Dielectric Shapes
Once the nets have been routed, the next step is to create the dielectric patches needed to separate any different-net crossovers. Dielectric shapes are defined on non-conductive layers. They can be defined manually, or automatically created using the *Dielectric Shapes Generator* .
Manual shapes can be created from Arcs, Lines, Fills, or Solid Regions. Solid Region objects offer the greatest flexibility, as their edges can be adjusted to create virtually any shape.
#### Dielectric Shapes Generator
The software also includes an automatic *Dielectric Shapes Generator* . The concept here is to first complete the routing as required on conductive layers, placing vias to switch between layers.
To access the Dielectric Shapes Generator in Altium Designer, the **Printed Electronics Crossover Generator** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
When the routing is complete, run the **Tools » Printed Electronics » Generate Dielectric Patterns** command to open the *Dielectric Shapes Generator* dialog. When the Dielectric Shapes Generator is run, it will remove all shapes on the target layer(s), then recreate them. If shapes have been defined manually, lock them before running the *Dielectric Shapes Generator* .
![](../../../reference-pics/Dlg_DielectricShapesGenerator.webp?VersionId=4cYp_PwGM7I_AtwWCJYpIyJuD5xRAxhL)
**Options and Controls of the Dielectric Shapes Generator Dialog**
Mode - select the desired mode:
 
 
G
e
n
e
r
a
t
e
 
-
 
s
e
l
e
c
t
 
t
o
 
g
e
n
e
r
a
t
e
 
n
e
w
 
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
 
p
a
t
c
h
e
s
 
f
o
r
 
a
l
l
 
e
n
a
b
l
e
d
 
l
a
y
e
r
s
 
s
p
e
c
i
f
i
e
d
 
i
n
 
t
h
e
 
L
a
y
e
r
s
 
r
e
g
i
o
n
.
 
 
R
e
m
o
v
e
 
-
 
s
e
l
e
c
t
 
t
o
 
r
e
m
o
v
e
 
a
n
y
 
e
x
i
s
t
i
n
g
 
s
h
a
p
e
s
 
t
h
e
 
g
e
n
e
r
a
t
o
r
 
d
e
t
e
c
t
s
 
o
n
 
t
h
e
 
l
a
y
e
r
s
 
s
p
e
c
i
f
i
e
d
 
i
n
 
t
h
e
 
L
a
y
e
r
s
 
r
e
g
i
o
n
 
b
e
f
o
r
e
 
i
t
 
a
d
d
s
 
i
t
s
 
o
w
n
.
Layers - the generator will identify all crossovers and add dielectric patches in accordance with the settings in this region of the dialog.
 
 
S
e
l
e
c
t
 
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
a
y
e
r
 
-
 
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
 
s
e
l
e
c
t
 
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
 
l
a
y
e
r
.
 
I
f
 
A
l
l
 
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
,
 
t
h
e
 
g
e
n
e
r
a
t
o
r
 
l
o
o
k
s
 
f
o
r
 
c
r
o
s
s
-
o
v
e
r
s
 
o
n
 
a
n
y
 
p
a
i
r
 
o
f
 
c
o
n
d
u
c
t
i
v
e
 
l
a
y
e
r
s
 
a
n
d
 
p
u
t
s
 
a
 
p
a
t
c
h
 
o
n
 
a
 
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
 
t
h
a
t
 
i
s
 
b
e
t
w
e
e
n
 
t
h
o
s
e
 
t
w
o
 
c
o
n
d
u
c
t
i
v
e
 
l
a
y
e
r
s
.
 
I
f
 
n
o
 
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
,
 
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
 
s
h
a
p
e
s
 
w
i
l
l
 
b
e
 
c
r
e
a
t
e
d
 
f
o
r
 
a
l
l
 
c
r
o
s
s
o
v
e
r
s
 
b
e
t
w
e
e
n
 
a
l
l
 
l
a
y
e
r
s
 
o
n
 
a
p
p
r
o
p
r
i
a
t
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
 
l
a
y
e
r
s
.
 
U
s
e
 
t
h
e
 
L
a
y
e
r
(
s
)
 
A
b
o
v
e
 
a
n
d
 
L
a
y
e
r
(
s
)
 
B
e
l
o
w
 
t
o
 
c
h
o
o
s
e
 
w
h
i
c
h
 
t
w
o
 
c
o
n
d
u
c
t
i
v
e
 
l
a
y
e
r
s
 
y
o
u
 
w
a
n
t
 
t
h
e
 
g
e
n
e
r
a
t
o
r
 
t
o
 
l
o
o
k
 
b
e
t
w
e
e
n
 
w
h
e
n
 
i
t
 
i
s
 
s
e
a
r
c
h
i
n
g
 
f
o
r
 
c
r
o
s
s
-
o
v
e
r
s
.
 
I
f
 
i
t
 
f
i
n
d
s
 
a
n
 
o
b
j
e
c
t
 
o
n
 
L
a
y
e
r
(
s
)
 
A
b
o
v
e
 
t
h
a
t
 
c
r
o
s
s
e
s
 
o
v
e
r
 
a
n
 
o
b
j
e
c
t
 
o
n
 
L
a
y
e
r
(
s
)
 
B
e
l
o
w
 
,
 
i
t
 
g
e
n
e
r
a
t
e
s
 
a
 
p
a
t
c
h
 
t
o
 
p
l
a
c
e
 
b
e
t
w
e
e
n
 
t
h
e
m
 
a
n
d
 
p
l
a
c
e
s
 
i
t
 
o
n
 
t
h
e
 
l
a
y
e
r
 
t
h
a
t
 
i
s
 
s
p
e
c
i
f
i
e
d
 
i
n
 
t
h
e
 
S
e
l
e
c
t
 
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
a
y
e
r
 
r
e
g
i
o
n
.
 
T
h
e
 
L
a
y
e
r
(
s
)
 
A
b
o
v
e
 
a
n
d
 
L
a
y
e
r
(
s
)
 
B
e
l
o
w
 
o
p
t
i
o
n
s
 
a
r
e
 
n
o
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
 
i
f
 
R
e
m
o
v
e
 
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
 
i
n
 
t
h
e
 
M
o
d
e
 
r
e
g
i
o
n
.
Dielectric Shape Expansion
 
 
A
u
t
o
 
-
 
i
n
 
t
h
i
s
 
m
o
d
e
,
 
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
 
s
h
a
p
e
 
i
s
 
a
u
t
o
m
a
t
i
c
a
l
l
y
 
e
x
p
a
n
d
e
d
 
t
o
 
s
a
t
i
s
f
y
 
t
h
e
 
r
e
q
u
i
r
e
m
e
n
t
 
o
f
 
t
h
e
 
a
p
p
l
i
c
a
b
l
e
 
C
l
e
a
r
a
n
c
e
 
C
o
n
s
t
r
a
i
n
t
 
d
e
s
i
g
n
 
r
u
l
e
.
 
 
M
a
n
u
a
l
 
-
 
i
n
 
t
h
i
s
 
m
o
d
e
,
 
t
h
e
 
g
e
n
e
r
a
t
o
r
 
b
u
i
l
d
s
 
a
 
s
h
a
p
e
 
t
o
 
m
a
t
c
h
 
t
h
e
 
s
h
a
p
e
 
f
o
r
m
e
d
 
b
y
 
t
h
e
 
c
r
o
s
s
e
d
-
o
v
e
r
 
o
b
j
e
c
t
s
,
 
t
h
e
n
 
e
x
p
a
n
d
s
 
t
h
a
t
 
s
h
a
p
e
 
o
u
t
 
b
y
 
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
 
e
n
t
e
r
e
d
.
 
F
o
r
 
e
x
a
m
p
l
e
,
 
u
s
i
n
g
 
t
h
i
s
 
m
o
d
e
,
 
i
f
 
t
h
e
r
e
 
a
r
e
 
t
w
o
 
t
r
a
c
k
s
 
o
n
 
d
i
f
f
e
r
e
n
t
 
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
 
t
o
o
 
c
l
o
s
e
 
f
o
r
 
t
h
e
 
c
l
e
a
r
a
n
c
e
 
v
i
o
l
a
t
i
o
n
,
 
a
 
p
a
t
c
h
 
w
i
l
l
 
n
o
t
 
b
e
 
p
l
a
c
e
d
.
Fill Gaps between dielectrics less than <xx> - specify a measurement if you want gaps filled between dielectrics that are less than a number you specify. This can be used to merge adjacent dielectric patches into larger patches.
### Net Connectivity and Design Rule Checks
Online DRC is not supported when the layer stack is configured as Printed Electronics because of the different logic used to define violation conditions; such as nets crossing on different layers being flagged as a short circuit. Once the routing is complete and the isolation patches have been defined, click the **Run Design Rule Check** button in the *Design Rule Checker* dialog ( **Tools » Design Rule Check** ) to perform a batch DRC.
Notes about net connectivity and Design Rule Checks:
When a net needs to switch to another conductive layer, insert a via. This ensures that the track segments are correctly handled if the routing is dragged or pushed.
Touching/crossing tracks that are on different layers are considered connected. If they are in the same net this is not flagged as a broken net, if they are in different nets this is flagged as a short circuit.
A dielectric shape is required to isolate touching/crossing tracks, this shape is placed on a non-conductive layer. The dielectric shape can be placed manually, or by the Dielectric Shape Generator . The dielectric shape must extend beyond the edges of the crossing tracks sufficiently to satisfy the applicable clearance constraint design rule.
For a printed electronic design, design rule checks for short-circuits, clearance violations, and unrouted nets behave as described below.
#### Short Circuit Design Rule
[![](../../../reference-pics/Drc_ShortCircuit2.webp?VersionId=wMHPWsxIgAkG.oPr1IBtQJXQVM6AmfvP)](../../../reference-pics/Drc_ShortCircuit2.webp?VersionId=wMHPWsxIgAkG.oPr1IBtQJXQVM6AmfvP)
In a Printed Electronics design, when different nets cross over on different layers, they are flagged as a short circuit. These cross-overs are isolated by placing a dielectric patch on a non-conductive layer.
#### Clearance Design Rule
[![](../../../reference-pics/Drc_ClearanceConstraint2.webp?VersionId=t6dIEbHf8b7oRes5voKH5UMCx5Clq9NP)](../../../reference-pics/Drc_ClearanceConstraint2.webp?VersionId=t6dIEbHf8b7oRes5voKH5UMCx5Clq9NP)
Net to net clearances are tested on all layers, not just the same layer.
#### Unrouted Net
![](../../../reference-pics/Drc_BrokenNet3.webp?VersionId=XnL23VkCQyyFI2tFZpdJ_Qdok8NUtCqJ)
Layer transitions do not require a via, the net analyzer will recognize that the net is not broken.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.