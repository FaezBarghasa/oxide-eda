# Component Placement

_Source: https://www.altium.com/documentation/altium-designer/pcb/placing-components_

There is a saying that PCB design is 90% placement and 10% routing. While you could argue about the percentage of each, it is generally accepted that good component placement is critical for good board design. Remember that you may also need to tune the placement as you route.
The component footprint defines the space and connection points needed to mount the physical component on the printed circuit board. It is a group object made up of a collection of simple primitive objects, including pads, lines and arcs, as well as other design objects.
[![The component footprint defines the component mounting and connections on the PCB and can also include 3D body objects to define the actual component.](../../../reference-pics/Pcb_Obj-Component_Component_Example2d.webp?VersionId=_PKSU7_XpruIxqh4swJ3hCG5UaXT64ZH)](../../../reference-pics/Pcb_Obj-Component_Component_Example2d.webp?VersionId=_PKSU7_XpruIxqh4swJ3hCG5UaXT64ZH) [![](../../../reference-pics/Component_Component_Example3d.webp?VersionId=BTX6NOEe.BL3vJCJY4WoqCh3OipX4oRa)](../../../reference-pics/Component_Component_Example3d.webp?VersionId=BTX6NOEe.BL3vJCJY4WoqCh3OipX4oRa)
The component footprint defines the component mounting and connections on the PCB and can also include 3D body objects to define the actual component.
The pads provide the mounting and connection points for the component pins. Additional design primitives, such as lines and arcs, are often included to define the outline of the component shape on the component overlay (silkscreen) layer.
The component footprint can also include optional [3D body objects](/documentation/altium-designer/pcb/3d-bodies) , which define the physical space or envelope of the actual component that is mounted on the board. If the physical component has been defined using 3D body objects or imported STEP models, three-dimensional component clearance checking can be performed.
Component footprints are created in the PCB footprint editor by placing suitable design objects to create the shape required to mount and connect the component. The component reference point is the origin of the PCB footprint editor design space, which can be set in the editor to: pin 1, the geometric center, or a user-defined location on the component. To learn more about footprint creation, refer to the [Creating a PCB Footprint](/documentation/altium-designer/components-libraries/creating-pcb-footprint) page.
**Component Properties**
[![The Component mode of the Properties panel.](../../../reference-pics/component_ad_20_1.webp?VersionId=HFRdfePjy2wBJbRBLHLZ3.8tqYQNg0gl)](../../../reference-pics/component_ad_20_1.webp?VersionId=HFRdfePjy2wBJbRBLHLZ3.8tqYQNg0gl)
The **Component** mode of the *Properties* panel.
## General Tab
### Location
The
![](../../../reference-pics/PCB_Component_Locked.webp?VersionId=58hytShRPug_6J.W48ZFTHJfN3L5Nauq)
icon to the right of this region must be displayed as
![](../../../reference-pics/PCB_Component_Unlocked.webp?VersionId=chVFHv5A5RULFnq6RGz9w2eVamtmiX5D)
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
*
*
X
*
*
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
–
 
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
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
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
 
c
u
r
r
e
n
t
 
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
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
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
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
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
 
d
e
f
a
u
l
t
.
 
T
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
f
o
r
 
a
 
c
o
m
p
o
n
e
n
t
 
f
o
o
t
p
r
i
n
t
 
i
s
 
s
e
t
 
i
n
 
t
h
e
 
L
i
b
r
a
r
y
 
E
d
i
t
o
r
.
 
 
*
*
Y
*
*
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
–
 
T
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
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
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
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
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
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
 
d
e
f
a
u
l
t
.
 
T
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
f
o
r
 
a
 
c
o
m
p
o
n
e
n
t
 
f
o
o
t
p
r
i
n
t
 
i
s
 
s
e
t
 
i
n
 
t
h
e
 
L
i
b
r
a
r
y
 
E
d
i
t
o
r
.
**Rotation** – the component's angle of rotation (in degrees), measured counterclockwise from zero (the *3 o'clock* horizontal). Edit to change the rotation of the component. Minimum angular resolution is 0.001°. Use the **Tools » Optimize Component Rotation** command from the main menus to optimize component rotation from 360 to 0 degrees.
### Properties
**Layer** – sets the layer on which the component is placed. Components can be assigned to the Top layer or Bottom layer. Use the drop-down to select a different layer. Changing the layer status swaps all of the component primitives to each layer's respective opposite layer. For example, moving a Top layer component to the bottom layer means single layer pages are swapped from the top to the bottom layer, primitives on the Top Overlay are reassigned to the Bottom Overlay, and primitives on a paired mechanical layer are swapped to the other mechanical layer in that pair. The orientation of the component will be flipped along the X-axis and the component overlay text will read from the bottom.
**Reuse Block** – when the component is a part of a reuse block, this field shows the name of the parent reuse block. Click the **Reuse Block** hyperlink to see the properties of this reuse block.
**Designator** – the designator of the component is an alphanumeric string of up to 255 characters. Each component must have a unique Designator string. Toggle ![](../../../reference-pics/EyeIcon_visible.webp?VersionId=lPgXBztWwr01cjhf_Q4hIetkHTafZBB5) or ![](../../../reference-pics/EyeIcon_hidden.webp?VersionId=xBwgZeBK3q4XT4ckPvSBHlrF60jGuxvb) to show/hide the designator. Click the **Designator** hyperlink to open the properties of the component's designator.
**Comment** – the comment of the component is an alphanumeric string of up to 255 characters. Toggle ![](../../../reference-pics/EyeIcon_visible.webp?VersionId=lPgXBztWwr01cjhf_Q4hIetkHTafZBB5) or ![](../../../reference-pics/EyeIcon_hidden.webp?VersionId=xBwgZeBK3q4XT4ckPvSBHlrF60jGuxvb) to show/hide the comment. Click the **Comment** hyperlink to open the properties of the component's comment.
**Area** – the area of the placed component displayed in the current board units. The area can be user-defined, if it is not it is automatically calculated from the component's selection area:
 
 
T
o
 
d
e
f
i
n
e
 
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
 
a
r
e
a
,
 
e
d
i
t
 
t
h
e
 
*
*
A
r
e
a
*
*
 
i
n
 
t
h
e
 
[
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
f
o
r
 
t
h
e
 
f
o
o
t
p
r
i
n
t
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
-
l
i
b
r
a
r
i
e
s
/
c
r
e
a
t
i
n
g
-
p
c
b
-
f
o
o
t
p
r
i
n
t
#
f
o
o
t
p
r
i
n
t
_
p
r
o
p
e
t
i
e
s
_
p
a
n
e
l
)
 
i
n
 
t
h
e
 
P
C
B
 
F
o
o
t
p
r
i
n
t
 
e
d
i
t
o
r
.
 
T
o
 
p
u
s
h
 
a
n
 
u
p
d
a
t
e
d
 
f
o
o
t
p
r
i
n
t
 
t
o
 
a
n
 
o
p
e
n
 
P
C
B
,
 
r
i
g
h
t
-
c
l
i
c
k
 
o
n
 
t
h
e
 
f
o
o
t
p
r
i
n
t
 
n
a
m
e
 
i
n
 
t
h
e
 
*
P
C
B
 
L
i
b
r
a
r
y
*
 
p
a
n
e
l
,
 
t
h
e
n
 
s
e
l
e
c
t
 
*
*
U
p
d
a
t
e
 
P
C
B
 
W
i
t
h
 
<
C
o
m
p
o
n
e
n
t
N
a
m
e
>
*
*
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
 
 
Y
o
u
 
c
a
n
 
a
l
s
o
 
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
 
t
h
e
 
a
r
e
a
 
o
f
 
a
 
c
o
m
p
o
n
e
n
t
 
a
l
r
e
a
d
y
 
p
l
a
c
e
d
 
o
n
 
a
 
P
C
B
 
b
y
 
s
e
l
e
c
t
i
n
g
 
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
 
a
n
d
 
t
h
e
n
 
e
n
t
e
r
i
n
g
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
i
s
 
f
i
e
l
d
.
 
 
T
o
 
s
w
i
t
c
h
 
f
r
o
m
 
a
 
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
 
a
r
e
a
 
t
o
 
a
 
c
a
l
c
u
l
a
t
e
d
 
a
r
e
a
 
f
o
r
 
a
 
c
o
m
p
o
n
e
n
t
 
p
l
a
c
e
d
 
o
n
 
a
 
P
C
B
,
 
d
e
l
e
t
e
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
i
s
 
f
i
e
l
d
;
 
t
h
e
 
f
i
e
l
d
 
w
i
l
l
 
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
 
b
e
 
r
e
-
p
o
p
u
l
a
t
e
d
 
w
i
t
h
 
t
h
e
 
a
u
t
o
-
c
a
l
c
u
l
a
t
e
d
 
v
a
l
u
e
.
 
 
T
h
e
 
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
 
c
a
l
c
u
l
a
t
e
d
 
a
r
e
a
 
i
s
 
t
h
e
 
a
r
e
a
 
t
h
a
t
 
i
s
 
h
i
g
h
l
i
g
h
t
e
d
 
w
h
e
n
 
y
o
u
 
c
l
i
c
k
 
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
 
T
h
e
 
s
e
l
e
c
t
i
o
n
 
a
r
e
a
 
i
s
 
d
e
t
e
r
m
i
n
e
d
 
f
r
o
m
 
t
h
e
 
g
e
o
m
e
t
r
i
e
s
 
o
n
 
t
h
e
 
C
o
u
r
t
y
a
r
d
 
l
a
y
e
r
,
 
i
.
e
.
 
w
h
e
n
 
t
h
a
t
 
l
a
y
e
r
 
i
s
 
n
o
t
 
p
r
e
s
e
n
t
,
 
t
h
e
 
c
o
m
b
i
n
a
t
i
o
n
 
o
f
 
t
h
e
 
g
e
o
m
e
t
r
i
e
s
 
o
n
 
t
h
e
 
S
i
l
k
s
c
r
e
e
n
,
 
3
D
 
B
o
d
y
 
o
b
j
e
c
t
s
,
 
a
n
d
 
C
o
p
p
e
r
 
l
a
y
e
r
s
 
(
s
t
r
i
n
g
s
 
a
r
e
 
e
x
c
l
u
d
e
d
)
.
 
T
h
e
 
u
p
p
e
r
 
i
m
a
g
e
s
 
d
i
s
p
l
a
y
e
d
 
b
e
l
o
w
 
s
h
o
w
 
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
 
a
r
e
a
 
w
h
e
n
 
t
h
e
r
e
 
i
s
 
a
n
 
o
u
t
l
i
n
e
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
c
o
u
r
t
y
a
r
d
 
l
a
y
e
r
;
 
t
h
e
 
l
o
w
e
r
 
i
m
a
g
e
 
s
h
o
w
s
 
t
h
e
 
a
r
e
a
 
w
h
e
n
 
i
t
 
i
s
 
c
a
l
c
u
l
a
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
 
g
e
o
m
e
t
r
i
e
s
 
o
n
 
t
h
e
 
S
i
l
k
s
c
r
e
e
n
,
 
3
D
 
B
o
d
y
 
o
b
j
e
c
t
s
,
 
a
n
d
 
C
o
p
p
e
r
 
l
a
y
e
r
s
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
4
5
0
1
/
C
o
m
p
o
n
e
n
t
A
r
e
a
_
C
o
u
r
t
y
a
r
d
_
A
D
2
0
_
1
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
u
p
U
k
H
T
x
b
D
h
f
r
g
x
E
Z
r
N
W
.
f
p
6
D
.
h
_
B
y
p
3
8
)
 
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
4
5
0
1
/
C
o
m
p
o
n
e
n
t
A
r
e
a
_
3
d
B
o
d
y
-
S
i
l
k
-
C
o
p
p
e
r
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
3
t
B
T
t
T
E
b
M
4
9
d
W
Q
Q
E
i
M
Y
V
2
N
j
d
9
L
_
r
Z
K
I
g
)
 
T
h
e
 
e
d
g
e
 
o
f
 
t
h
e
 
C
o
u
r
t
y
a
r
d
 
i
s
 
t
h
e
 
c
e
n
t
e
r
l
i
n
e
 
o
f
 
t
h
e
 
o
u
t
l
i
n
e
 
t
r
a
c
k
s
 
a
n
d
 
a
r
c
s
 
t
h
a
t
 
f
o
r
m
 
t
h
e
 
C
o
u
r
t
y
a
r
d
 
b
o
u
n
d
a
r
y
.
 
A
r
c
s
 
c
a
n
 
b
e
 
u
s
e
d
 
t
o
 
c
r
e
a
t
e
 
a
 
c
u
r
v
e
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
 
C
o
u
r
t
y
a
r
d
 
s
h
a
p
e
,
 
a
s
 
s
h
o
w
n
 
i
n
 
t
h
e
 
u
p
p
e
r
 
i
m
a
g
e
 
a
b
o
v
e
,
 
w
h
e
r
e
 
t
h
e
 
C
o
u
r
t
y
a
r
d
 
c
u
r
v
e
s
 
a
r
o
u
n
d
 
p
a
d
 
3
.
 
T
h
e
 
A
r
e
a
 
f
i
e
l
d
 
d
i
s
p
l
a
y
s
 
t
h
e
 
a
r
e
a
 
o
f
 
t
h
e
 
s
e
l
e
c
t
e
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
.
 
I
f
 
m
u
l
t
i
p
l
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
s
 
a
r
e
 
s
e
l
e
c
t
e
d
,
 
i
t
 
w
i
l
l
 
d
i
s
p
l
a
y
 
t
h
e
 
a
r
e
a
 
o
f
 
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
 
i
f
 
a
l
l
 
s
e
l
e
c
t
e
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
 
h
a
v
e
 
t
h
e
 
s
a
m
e
 
a
r
e
a
,
 
o
r
 
i
t
 
w
i
l
l
 
d
i
s
p
l
a
y
 
*
*
*
*
*
 
i
f
 
t
h
e
y
 
h
a
v
e
 
d
i
f
f
e
r
e
n
t
 
a
r
e
a
 
v
a
l
u
e
s
.
 
T
o
 
c
a
l
c
u
l
a
t
e
 
t
h
e
 
a
r
e
a
 
o
f
 
m
u
l
t
i
p
l
e
 
s
e
l
e
c
t
e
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
,
 
u
s
e
 
t
h
e
 
[
L
i
s
t
 
p
a
n
e
l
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
e
d
i
t
i
n
g
-
m
u
l
t
i
p
l
e
-
d
e
s
i
g
n
-
o
b
j
e
c
t
s
#
l
i
s
t
-
p
a
n
e
l
s
)
 
t
o
 
d
i
s
p
l
a
y
 
t
h
e
 
a
r
e
a
s
 
o
f
 
t
h
o
s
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
s
.
 
F
r
o
m
 
t
h
e
r
e
,
 
y
o
u
 
c
a
n
 
r
i
g
h
t
-
c
l
i
c
k
 
a
n
d
 
c
o
p
y
 
t
h
e
 
v
a
l
u
e
s
,
 
t
h
e
n
 
p
a
s
t
e
 
t
h
e
m
 
i
n
t
o
 
a
 
s
p
r
e
a
d
s
h
e
e
t
 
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
e
 
t
h
e
i
r
 
s
u
m
 
(
 
[
s
h
o
w
 
i
m
a
g
e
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
4
5
0
1
/
G
T
D
-
1
3
0
5
6
_
2
.
w
e
b
p
)
 
)
.
 
►
 
L
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
h
o
w
 
t
h
e
 
s
e
l
e
c
t
i
o
n
 
a
r
e
a
 
i
s
 
c
a
l
c
u
l
a
t
e
d
 
a
n
d
 
t
h
e
 
o
t
h
e
r
 
m
o
d
e
s
 
a
v
a
i
l
a
b
l
e
 
t
o
 
d
e
t
e
r
m
i
n
e
 
t
h
e
 
s
e
l
e
c
t
i
o
n
 
a
r
e
a
.
 
►
 
L
e
a
r
n
 
m
o
r
e
 
a
b
o
u
t
 
[
W
o
r
k
i
n
g
 
w
i
t
h
 
M
e
c
h
a
n
i
c
a
l
 
L
a
y
e
r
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
p
c
b
/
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
-
l
a
y
e
r
s
)
 
.
**Description** – component-level description of this component. Typically, the description is defined during component creation, but it can also be edited/added to the component on the schematic. This is the description shown in the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) .
**Type** – select one of the following component types for the component footprint here. The available types are:
 
 
S
t
a
n
d
a
r
d
 
–
 
t
h
e
s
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
s
 
p
o
s
s
e
s
s
 
s
t
a
n
d
a
r
d
 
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
,
 
a
r
e
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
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
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
(
t
h
e
 
f
o
o
t
p
r
i
n
t
,
 
p
i
n
s
/
p
a
d
s
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
s
t
a
n
d
a
r
d
 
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
 
c
o
m
p
o
n
e
n
t
,
 
s
u
c
h
 
a
s
 
a
 
r
e
s
i
s
t
o
r
.
 
 
M
e
c
h
a
n
i
c
a
l
 
–
 
t
h
e
s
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
s
 
d
o
 
n
o
t
 
h
a
v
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
,
 
a
r
e
 
n
o
t
 
s
y
n
c
h
r
o
n
i
z
e
d
 
(
y
o
u
 
m
u
s
t
 
m
a
n
u
a
l
l
y
 
p
l
a
c
e
 
t
h
e
m
 
i
n
 
b
o
t
h
 
e
d
i
t
o
r
s
)
,
 
a
n
d
 
a
r
e
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
h
e
a
t
s
i
n
k
.
 
 
G
r
a
p
h
i
c
a
l
 
–
 
t
h
e
s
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
s
 
d
o
 
n
o
t
 
h
a
v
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
,
 
a
r
e
 
n
o
t
 
s
y
n
c
h
r
o
n
i
z
e
d
 
(
y
o
u
 
m
u
s
t
 
m
a
n
u
a
l
l
y
 
p
l
a
c
e
 
t
h
e
m
 
i
n
 
b
o
t
h
 
e
d
i
t
o
r
s
)
,
 
a
n
d
 
a
r
e
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
c
o
m
p
a
n
y
 
l
o
g
o
.
 
 
N
e
t
 
T
i
e
 
(
i
n
 
B
O
M
)
 
–
 
t
h
e
s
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
s
 
a
r
e
 
u
s
e
d
 
t
o
 
s
h
o
r
t
 
t
w
o
 
o
r
 
m
o
r
e
 
d
i
f
f
e
r
e
n
t
 
n
e
t
s
 
t
o
g
e
t
h
e
r
.
 
T
h
e
y
 
a
r
e
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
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
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
(
t
h
e
 
f
o
o
t
p
r
i
n
t
,
 
p
i
n
s
/
p
a
d
s
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
T
h
e
y
 
d
i
f
f
e
r
 
f
r
o
m
 
a
 
S
t
a
n
d
a
r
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
 
i
n
 
t
h
a
t
 
c
o
n
n
e
c
t
i
v
i
t
y
 
c
r
e
a
t
e
d
 
b
y
 
c
o
p
p
e
r
 
w
i
t
h
i
n
 
t
h
e
 
f
o
o
t
p
r
i
n
t
 
i
s
 
n
o
t
 
c
h
e
c
k
e
d
 
–
 
i
t
 
i
s
 
t
h
i
s
 
c
o
p
p
e
r
 
t
h
a
t
 
a
l
l
o
w
s
 
t
h
e
 
n
e
t
s
 
t
o
 
b
e
 
s
h
o
r
t
e
d
.
 
N
o
t
e
:
 
e
n
a
b
l
e
 
t
h
e
 
V
e
r
i
f
y
 
S
h
o
r
t
i
n
g
 
C
o
p
p
e
r
 
o
p
t
i
o
n
 
i
n
 
t
h
e
 
D
e
s
i
g
n
 
R
u
l
e
 
C
h
e
c
k
e
r
 
d
i
a
l
o
g
 
t
o
 
v
e
r
i
f
y
 
t
h
a
t
 
t
h
e
r
e
 
i
s
 
n
o
 
u
n
c
o
n
n
e
c
t
e
d
 
c
o
p
p
e
r
 
w
i
t
h
i
n
 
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
.
 
 
N
e
t
 
T
i
e
 
–
 
t
h
e
s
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
s
 
a
r
e
 
u
s
e
d
 
t
o
 
s
h
o
r
t
 
t
w
o
 
o
r
 
m
o
r
e
 
d
i
f
f
e
r
e
n
t
 
n
e
t
s
 
t
o
g
e
t
h
e
r
.
 
T
h
e
y
 
a
r
e
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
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
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
(
t
h
e
 
f
o
o
t
p
r
i
n
t
,
 
p
i
n
s
/
p
a
d
s
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
T
h
e
y
 
d
i
f
f
e
r
 
f
r
o
m
 
a
 
S
t
a
n
d
a
r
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
 
i
n
 
t
h
a
t
 
c
o
n
n
e
c
t
i
v
i
t
y
 
c
r
e
a
t
e
d
 
b
y
 
c
o
p
p
e
r
 
w
i
t
h
i
n
 
t
h
e
 
f
o
o
t
p
r
i
n
t
 
i
s
 
n
o
t
 
c
h
e
c
k
e
d
 
–
 
i
t
 
i
s
 
t
h
i
s
 
c
o
p
p
e
r
 
t
h
a
t
 
a
l
l
o
w
s
 
t
h
e
 
n
e
t
s
 
t
o
 
b
e
 
s
h
o
r
t
e
d
.
 
N
o
t
e
:
 
e
n
a
b
l
e
 
t
h
e
 
V
e
r
i
f
y
 
S
h
o
r
t
i
n
g
 
C
o
p
p
e
r
 
o
p
t
i
o
n
 
i
n
 
t
h
e
 
D
e
s
i
g
n
 
R
u
l
e
 
C
h
e
c
k
e
r
 
d
i
a
l
o
g
 
t
o
 
v
e
r
i
f
y
 
t
h
a
t
 
t
h
e
r
e
 
i
s
 
n
o
 
u
n
c
o
n
n
e
c
t
e
d
 
c
o
p
p
e
r
 
i
n
 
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
.
 
 
S
t
a
n
d
a
r
d
 
(
N
o
 
B
O
M
)
 
–
 
t
h
e
s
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
s
 
p
o
s
s
e
s
s
 
s
t
a
n
d
a
r
d
 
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
,
 
a
r
e
 
a
l
w
a
y
s
 
s
y
n
c
h
r
o
n
i
z
e
d
 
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
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
(
t
h
e
 
f
o
o
t
p
r
i
n
t
,
 
p
i
n
s
/
p
a
d
s
 
a
n
d
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
m
u
s
t
 
a
l
l
 
m
a
t
c
h
)
,
 
a
n
d
 
a
r
e
 
n
o
t
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
A
n
 
e
x
a
m
p
l
e
 
i
s
 
a
 
t
e
s
t
p
o
i
n
t
 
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
h
a
t
 
y
o
u
 
w
i
s
h
 
t
o
 
e
x
c
l
u
d
e
 
f
r
o
m
 
t
h
e
 
B
O
M
.
 
 
J
u
m
p
e
r
 
–
 
t
h
e
s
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
s
 
a
r
e
 
u
s
e
d
 
t
o
 
i
n
c
l
u
d
e
 
w
i
r
e
 
l
i
n
k
s
 
i
n
 
a
 
P
C
B
 
d
e
s
i
g
n
,
 
f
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
 
o
n
 
a
 
s
i
n
g
l
e
-
s
i
d
e
d
 
P
C
B
 
t
h
a
t
 
c
a
n
n
o
t
 
b
e
 
f
u
l
l
y
 
r
o
u
t
e
d
 
o
n
 
o
n
e
 
l
a
y
e
r
.
 
F
o
r
 
t
h
i
s
 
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
y
p
e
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
 
f
o
o
t
p
r
i
n
t
 
a
n
d
 
p
i
n
s
 
a
r
e
 
s
y
n
c
h
r
o
n
i
z
e
d
 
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
 
s
c
h
e
m
a
t
i
c
 
a
n
d
 
P
C
B
 
b
u
t
 
t
h
e
 
n
e
t
 
a
s
s
i
g
n
m
e
n
t
s
 
a
r
e
 
n
o
t
,
 
a
n
d
 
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
 
i
s
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
A
s
 
w
e
l
l
 
a
s
 
s
e
l
e
c
t
i
n
g
 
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
 
l
e
v
e
l
,
 
b
o
t
h
 
o
f
 
t
h
e
 
p
a
d
s
 
i
n
 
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
 
m
u
s
t
 
h
a
v
e
 
t
h
e
i
r
 
J
u
m
p
e
r
I
D
 
s
e
t
 
t
o
 
t
h
e
 
s
a
m
e
 
n
o
n
-
z
e
r
o
 
v
a
l
u
e
.
 
J
u
m
p
e
r
-
t
y
p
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
s
 
d
o
 
n
o
t
 
n
e
e
d
 
t
o
 
b
e
 
w
i
r
e
d
 
o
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
;
 
t
h
e
y
 
o
n
l
y
 
n
e
e
d
 
t
o
 
b
e
 
i
n
c
l
u
d
e
d
 
o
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
 
i
f
 
t
h
e
y
 
a
r
e
 
r
e
q
u
i
r
e
d
 
i
n
 
t
h
e
 
B
O
M
.
 
I
f
 
t
h
e
y
 
a
r
e
 
n
o
t
 
r
e
q
u
i
r
e
d
 
i
n
 
t
h
e
 
B
O
M
,
 
t
h
e
y
 
c
a
n
 
b
e
 
p
l
a
c
e
d
 
d
i
r
e
c
t
l
y
 
i
n
 
t
h
e
 
P
C
B
 
w
h
e
r
e
 
t
h
e
 
C
o
m
p
o
n
e
n
t
 
T
y
p
e
 
i
s
 
s
e
t
,
 
t
h
e
 
J
u
m
p
e
r
I
D
s
 
a
r
e
 
s
e
t
,
 
a
n
d
 
t
h
e
 
N
e
t
s
 
m
a
n
u
a
l
l
y
 
a
s
s
i
g
n
e
d
 
f
o
r
 
t
h
e
 
p
a
d
s
.
**Design Item ID** – displays the Design Item ID for the selected component. This field is not editable.
**Source** – displays the source document of the component. Click **![](../../../reference-pics/Dots_AD18.webp)** to open a dialog to browse and select a different source document.
**Revision State** – shows the state of the revision of the Workspace library component in terms of its lifecycle state and also its revision status, i.e. whether it is the latest released revision of that component ( `Up to date` ) or is an earlier revision ( `Out of date` ). For information on how to update Workspace library components, see [Working with Placed Components](/documentation/altium-designer/schematic/placed-components#updating_replacing_components_from_library) .
**Height** – a height field for the component. This field defined the height of the PCB component before the introduction of the 3D Body object, however the 3D model provides a superior method of defining the component height for tasks such as 3D collision detection. Note that the value defined in this Height field is used by Altium MCAD CoDesigner, not the height of the 3D model ( [learn more](/documentation/altium-codesigner/direct-ecad-mcad-design#controlling-the-number-of-components-pulled-to-mcad) ).
**3D Body Opacity** – enter the desired opacity percentage or use the slider bar.
**Primitives** – click the associated lock icon to lock/unlock. ![](../../../reference-pics/Btn_PCBComponent_Primitives_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp) – lock all the primitives of the component so that it can be treated as a single object. ![](../../../reference-pics/PCB_Component_Primitives_Strings_Unlocked.webp?VersionId=WG1q5Q79PtVz28s5.ohDIYMnCkM1US8r) – unlock to modify the individual primitives that make up the component. After editing, the component primitives should be re-locked. Note that when component primitives are locked, most of their properties cannot be modified by graphical (e.g., using drag-and-drop) or non-graphical (e.g., using the *Properties* or a *List* panel) editing methods. Note that component pad properties can be accessed and modified if required without unlocking the primitives by double-clicking directly on the pad.
**Strings** – click the associated lock icon to lock/unlock. ![](../../../reference-pics/Btn_PCBComponent_Primitives_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp) – lock all the strings of the component. ![](../../../reference-pics/PCB_Component_Primitives_Strings_Unlocked.webp?VersionId=WG1q5Q79PtVz28s5.ohDIYMnCkM1US8r) – unlock to modify the strings of the component.
Select the clickable links of the **Designator** and **Comment** from the **Component** mode of the *Properties* panel to be redirected to those objects' respective *Properties* panels, where you can edit their options.
### Footprint
Footprint Name – displays the name of the footprint corresponding to the chosen component.
Design Item ID – the identification of the chosen component.
Source – name of the Workspace in which the chosen component has been placed.
Description – description of the component footprint, defined in the PCB footprint editor.
### Swapping Options
Enable Pin Swapping – check to allow the pin swapping function.
Enable Part Swapping – check to allow the part swapping function (e.g., four parts of a 74 series IC).
### Schematic Reference Information
When the design is initially transferred, schematic reference information is transferred from the schematic to the PCB editor. To refresh this data at a later stage, click the **Perform Update** button in the [Edit Component Links dialog](/documentation/altium-designer/sch-pcb/keeping-synchronized#Manually_Linking_Components) .
Designator – the designator of the schematic component to which this PCB component has been matched.
Hierarchical Path – displays where, in the hierarchical structure of the schematic, this component can be found.
Channel Offset – when a design is first transferred from schematic to PCB, each component on each schematic sheet is given a unique channel offset.
## Parameters Tab
Table – displays the Name , Value , and Source of each listed parameter.
**Component Designators and Comments**
The designator and comment fields are a child parameter object of a PCB component (part). The designator is used to uniquely identify each placed part to distinguish it from all other parts placed in all the PCB documents in the project. The comment is used to add additional information to a placed object. Both comment and designator are configured after the parent component part object is placed. It is not a design object that you can directly place.
![A placed Designator object](../../../reference-pics/Designator_PCB.webp?VersionId=.TNpFmay_MJ.mq3ziFQt8L._oZNsP.5B)
A placed Designator object
[![A placed Comment object](../../../reference-pics/Comment_PCB.webp?VersionId=JrIAAG1XmxYvgI306wWQpx0HzExBw_X7)](../../../reference-pics/Comment_PCB.webp?VersionId=JrIAAG1XmxYvgI306wWQpx0HzExBw_X7)
A placed Comment object
PCB 2D/3D component designators will auto-increment by one during placement if the initial component has a designator ending with a numeric character. Change the designator of the first component prior to placement from the *Properties* panel.
To achieve alpha or numeric designator increments other than 1, use the **Paste Array** feature. Controls for this feature are provided in the Setup Paste Array dialog , accessed by pressing the **Paste Array** button in the *Paste Special* dialog ( **Edit » Paste Special** ).
The graphical method of editing allows you to select a placed designator or comment object directly in the design space and change its location, rotation, orientation, and size.
When a designator or comment object is selected, the following editing handles are available:
![A selected Designator](../../../reference-pics/Selected_Designator_PCB_AD21.webp?VersionId=G3ycO20mQW400ELQHAxOUoloqMCGYc4V)
A selected Designator
Click and drag B to rotate the designator/comment about its reference point A (denoted by the small x).
Click and drag C to resize the designator's/comment's bounding box in the vertical and horizontal directions simultaneously.
Click and drag D to resize the designator's/comment's bounding box in the vertical and horizontal directions separately.
Click anywhere on the designator/comment away from editing handles and drag to reposition it. While dragging, the comment can be rotated or mirrored:
 
 
P
r
e
s
s
 
t
h
e
 
S
p
a
c
e
b
a
r
 
t
o
 
r
o
t
a
t
e
 
t
h
e
 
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
/
c
o
m
m
e
n
t
 
c
o
u
n
t
e
r
c
l
o
c
k
w
i
s
e
 
o
r
 
S
h
i
f
t
+
S
p
a
c
e
b
a
r
 
f
o
r
 
c
l
o
c
k
w
i
s
e
 
r
o
t
a
t
i
o
n
.
 
R
o
t
a
t
i
o
n
 
i
s
 
i
n
 
a
c
c
o
r
d
a
n
c
e
 
w
i
t
h
 
t
h
e
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
R
o
t
a
t
i
o
n
 
S
t
e
p
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
P
C
B
 
E
d
i
t
o
r
 
–
 
G
e
n
e
r
a
l
 
p
a
g
e
 
o
f
 
t
h
e
 
P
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
 
d
i
a
l
o
g
.
 
 
P
r
e
s
s
 
t
h
e
 
X
 
o
r
 
Y
 
k
e
y
s
 
t
o
 
m
i
r
r
o
r
 
t
h
e
 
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
/
c
o
m
m
e
n
t
 
a
l
o
n
g
 
t
h
e
 
X
-
a
x
i
s
 
o
r
 
Y
-
a
x
i
s
.
The properties of a Designator or Comment object can be modified in the **Parameter** mode of the *Properties* panel.
The
Tools » Add Designators for Assembly Drawing
command from the main menus can be used to automatically add and update assembly component designators on the
Designator
Component Layer Pair within the PCB document. After launching the command, a dialog will appear displaying the total number of assembly component designators that were added/updated. If the PCB document does not include the
Designator
Component Layer Pair, a dialog will open suggesting adding the Component Layer Pair.
**Parameter Properties**
![The Parameter mode of the Properties panel.](../../../reference-pics/Parameter_Properties_AD20_.webp?VersionId=mFVkvUu6GpJE_dk0wyvaQH6griI129eh)
The **Parameter** mode of the *Properties* panel.
## Location
(X/Y)
 
 
*
*
X
*
*
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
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
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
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
 
c
u
r
r
e
n
t
 
w
o
r
k
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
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
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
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
 
d
e
f
a
u
l
t
.
 
 
*
*
Y
*
*
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
T
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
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
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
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
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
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
 
d
e
f
a
u
l
t
.
Rotation - the designator's angle of rotation (in degrees) measured counterclockwise from zero (the 3 o'clock horizontal). Edit to change the rotation of the designator. Minimum angular resolution is 0.001°.
## Properties
*Parameter type* - displays the type of parameter (Component, Sheet Symbol, etc.) and parameter name.
**Name** - the name of the designator.
**Value** - use this field to enter the desired value of the designator. Click the eye icon to toggle the value between being visible and not visible in the design space. The display of the designator or comment can be toggled between not hidden and hidden for a placed component by right-clicking the component in the design space and choosing the **Component Actions » Hide Designator** / **Component Actions » Show Designator** or **Component Actions » Hide Comment** / **Component Actions » Show Comment** command, respectively, from the context menu.
**Layer** - use the drop-down to select the desired layer. Enable **Mirror** if desired.
**Autoposition** - use the drop-down to select the desired automatic position in relation to the associated object.
**Text Height** - use this field to enter the desired text height.
**Font Type**
 
 
T
r
u
e
T
y
p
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
 
u
s
e
 
f
o
n
t
s
 
a
v
a
i
l
a
b
l
e
 
o
n
 
y
o
u
r
 
P
C
 
(
i
n
 
t
h
e
 
\
W
i
n
d
o
w
s
\
F
o
n
t
s
 
f
o
l
d
e
r
)
.
 
T
r
u
e
T
y
p
e
 
f
o
n
t
s
 
o
f
f
e
r
 
f
u
l
l
 
U
n
i
c
o
d
e
 
s
u
p
p
o
r
t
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
e
 
s
o
f
t
w
a
r
e
 
l
i
n
k
s
 
t
o
 
a
 
u
s
e
d
 
T
r
u
e
T
y
p
e
 
f
o
n
t
 
(
t
h
e
y
 
a
r
e
 
n
o
t
 
s
t
o
r
e
d
 
i
n
 
t
h
e
 
P
C
B
 
f
i
l
e
)
,
 
w
h
i
c
h
 
m
e
a
n
s
 
t
h
e
 
s
a
m
e
 
f
o
n
t
 
m
u
s
t
 
b
e
 
p
r
e
s
e
n
t
 
o
n
 
e
a
c
h
 
P
C
 
t
o
 
w
h
i
c
h
 
t
h
e
 
d
e
s
i
g
n
 
i
s
 
m
o
v
e
d
.
 
A
l
t
e
r
n
a
t
i
v
e
l
y
,
 
e
m
b
e
d
 
u
s
e
d
 
T
r
u
e
T
y
p
e
 
f
o
n
t
s
 
i
n
 
t
h
e
 
P
C
B
 
f
i
l
e
 
u
s
i
n
g
 
t
h
e
 
o
p
t
i
o
n
s
 
i
n
 
t
h
e
 
P
C
B
 
E
d
i
t
o
r
 
-
 
T
r
u
e
 
T
y
p
e
 
F
o
n
t
s
 
p
a
g
e
 
o
f
 
t
h
e
 
P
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
 
d
i
a
l
o
g
,
 
w
h
e
r
e
 
y
o
u
 
c
a
n
 
a
l
s
o
 
s
e
l
e
c
t
 
a
 
S
u
b
s
t
i
t
u
t
i
o
n
 
F
o
n
t
 
t
o
 
b
e
 
u
s
e
d
 
i
f
 
a
 
n
o
n
-
e
m
b
e
d
d
e
d
 
F
o
n
t
 
i
s
 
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
.
 
 
 
 
*
*
J
u
s
t
i
f
i
c
a
t
i
o
n
*
*
 
-
 
u
s
e
 
t
o
 
s
e
t
 
t
h
e
 
l
o
c
a
t
i
o
n
 
o
f
 
t
h
e
 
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
 
w
i
t
h
i
n
 
t
h
e
 
b
o
r
d
e
r
 
r
e
c
t
a
n
g
l
e
.
 
 
 
 
 
 
L
e
f
t
 
(
 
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
4
5
0
1
/
H
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
P
l
E
r
6
V
Y
v
l
r
X
a
D
j
j
0
D
E
c
L
h
y
U
o
9
j
g
1
6
W
R
q
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
l
e
f
t
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
o
n
 
t
h
e
 
l
e
f
t
.
 
 
 
 
 
 
C
e
n
t
e
r
 
(
 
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
4
5
0
1
/
C
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
Q
N
9
3
n
w
w
B
E
Q
F
g
s
x
o
w
y
c
a
k
w
5
i
d
b
V
n
M
F
r
g
D
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
c
e
n
t
e
r
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
i
n
 
t
h
e
 
c
e
n
t
e
r
.
 
 
 
 
 
 
R
i
g
h
t
 
(
 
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
4
5
0
1
/
V
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
L
i
N
n
T
e
Z
x
U
4
C
4
q
1
N
2
9
j
_
Y
3
o
R
V
2
P
g
U
8
9
O
I
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
l
e
f
t
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
o
n
 
t
h
e
 
r
i
g
h
t
.
 
 
 
 
 
 
A
b
o
v
e
 
(
 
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
4
5
0
1
/
A
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
M
k
V
6
a
b
Q
k
O
O
i
A
2
P
t
E
f
1
t
7
C
1
z
6
t
q
U
.
c
Y
5
g
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
a
b
o
v
e
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
a
b
o
v
e
.
 
 
 
 
 
 
M
i
d
d
l
e
 
(
 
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
4
5
0
1
/
M
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
t
7
a
V
A
C
1
S
9
N
u
i
N
D
a
e
9
_
g
u
_
C
9
w
D
g
i
j
2
9
Y
h
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
m
i
d
d
l
e
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
i
n
 
t
h
e
 
m
i
d
d
l
e
.
 
 
 
 
 
 
B
e
l
o
w
 
(
 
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
4
5
0
1
/
B
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
8
t
K
W
B
j
j
y
S
q
k
s
_
b
h
m
e
z
A
0
_
w
U
O
k
z
O
l
O
o
T
D
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
b
e
l
o
w
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
b
e
l
o
w
.
 
 
 
 
*
*
F
o
n
t
*
*
 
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
e
s
i
r
e
d
 
T
r
u
e
T
y
p
e
 
f
o
n
t
.
 
U
s
e
 
t
h
e
 
*
*
B
*
*
 
(
 
*
*
b
o
l
d
*
*
 
)
 
a
n
d
/
o
r
 
*
*
I
*
*
 
(
 
*
i
t
a
l
i
c
*
 
)
 
o
p
t
i
o
n
s
 
t
o
 
e
m
p
h
a
s
i
z
e
 
t
h
e
 
t
e
x
t
 
a
s
 
r
e
q
u
i
r
e
d
.
 
 
 
 
 
 
I
n
v
e
r
t
e
d
 
-
 
u
s
e
 
t
o
 
h
a
v
e
 
t
h
e
 
t
e
x
t
 
d
i
s
p
l
a
y
e
d
 
a
s
 
i
n
v
e
r
t
e
d
 
w
i
t
h
 
c
o
n
t
r
o
l
 
o
v
e
r
 
t
h
e
 
s
i
z
e
 
o
f
 
t
h
e
 
b
o
r
d
e
r
 
a
r
o
u
n
d
 
t
h
e
 
t
e
x
t
.
 
Y
o
u
 
c
a
n
 
u
s
e
 
t
h
e
 
f
o
l
l
o
w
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
 
t
o
 
f
u
r
t
h
e
r
 
c
o
n
f
i
g
u
r
e
 
t
h
e
 
t
e
x
t
:
 
 
 
 
 
 
 
 
S
i
z
e
 
(
W
i
d
t
h
/
H
e
i
g
h
t
)
 
-
 
 
 
 
 
 
 
 
 
 
W
i
d
t
h
 
-
 
t
h
e
 
w
i
d
t
h
 
o
f
 
t
h
e
 
b
o
r
d
e
r
 
r
e
c
t
a
n
g
l
e
.
 
 
 
 
 
 
 
 
 
 
H
e
i
g
h
t
 
-
 
t
h
e
 
h
e
i
g
h
t
 
o
f
 
t
h
e
 
b
o
r
d
e
r
 
r
e
c
t
a
n
g
l
e
.
 
 
S
t
r
o
k
e
 
 
 
 
J
u
s
t
i
f
i
c
a
t
i
o
n
 
-
 
u
s
e
 
t
o
 
s
e
t
 
t
h
e
 
l
o
c
a
t
i
o
n
 
o
f
 
t
h
e
 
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
 
w
i
t
h
i
n
 
t
h
e
 
b
o
r
d
e
r
 
r
e
c
t
a
n
g
l
e
.
 
 
 
 
 
 
L
e
f
t
 
(
 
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
4
5
0
1
/
H
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
P
l
E
r
6
V
Y
v
l
r
X
a
D
j
j
0
D
E
c
L
h
y
U
o
9
j
g
1
6
W
R
q
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
l
e
f
t
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
o
n
 
t
h
e
 
l
e
f
t
.
 
 
 
 
 
 
C
e
n
t
e
r
 
(
 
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
4
5
0
1
/
C
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
Q
N
9
3
n
w
w
B
E
Q
F
g
s
x
o
w
y
c
a
k
w
5
i
d
b
V
n
M
F
r
g
D
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
c
e
n
t
e
r
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
i
n
 
t
h
e
 
c
e
n
t
e
r
.
 
 
 
 
 
 
R
i
g
h
t
 
(
 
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
4
5
0
1
/
V
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
L
i
N
n
T
e
Z
x
U
4
C
4
q
1
N
2
9
j
_
Y
3
o
R
V
2
P
g
U
8
9
O
I
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
l
e
f
t
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
h
o
r
i
z
o
n
t
a
l
 
t
e
x
t
 
o
n
 
t
h
e
 
r
i
g
h
t
.
 
 
 
 
 
 
A
b
o
v
e
 
(
 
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
4
5
0
1
/
A
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
M
k
V
6
a
b
Q
k
O
O
i
A
2
P
t
E
f
1
t
7
C
1
z
6
t
q
U
.
c
Y
5
g
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
a
b
o
v
e
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
a
b
o
v
e
.
 
 
 
 
 
 
M
i
d
d
l
e
 
(
 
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
4
5
0
1
/
M
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
t
7
a
V
A
C
1
S
9
N
u
i
N
D
a
e
9
_
g
u
_
C
9
w
D
g
i
j
2
9
Y
h
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
m
i
d
d
l
e
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
i
n
 
t
h
e
 
m
i
d
d
l
e
.
 
 
 
 
 
 
B
e
l
o
w
 
(
 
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
4
5
0
1
/
B
1
_
A
D
_
2
0
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
8
t
K
W
B
j
j
y
S
q
k
s
_
b
h
m
e
z
A
0
_
w
U
O
k
z
O
l
O
o
T
D
)
 
)
 
-
 
c
l
i
c
k
 
t
h
e
 
b
e
l
o
w
 
b
u
t
t
o
n
 
t
o
 
a
l
i
g
n
 
t
h
e
 
v
e
r
t
i
c
a
l
 
t
e
x
t
 
b
e
l
o
w
.
 
 
 
 
F
o
n
t
 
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
e
s
i
r
e
d
 
S
t
r
o
k
e
 
f
o
n
t
.
 
C
h
o
i
c
e
s
 
a
r
e
:
 
 
 
 
 
 
D
e
f
a
u
l
t
 
-
 
a
 
s
i
m
p
l
e
 
v
e
c
t
o
r
 
f
o
n
t
 
d
e
s
i
g
n
e
d
 
f
o
r
 
p
e
n
 
p
l
o
t
t
i
n
g
 
a
n
d
 
v
e
c
t
o
r
 
p
h
o
t
o
 
p
l
o
t
t
i
n
g
.
 
 
 
 
 
 
S
a
n
s
 
S
e
r
i
f
 
-
 
a
 
c
o
m
p
l
e
x
 
f
o
n
t
 
t
h
a
t
 
w
i
l
l
 
s
l
o
w
 
d
o
w
n
 
v
e
c
t
o
r
 
o
u
t
p
u
t
 
g
e
n
e
r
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
 
G
e
r
b
e
r
.
 
 
 
 
 
 
S
e
r
i
f
 
-
 
c
o
m
p
l
e
x
 
f
o
n
t
 
t
h
a
t
 
w
i
l
l
 
s
l
o
w
 
d
o
w
n
 
v
e
c
t
o
r
 
o
u
t
p
u
t
 
g
e
n
e
r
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
 
G
e
r
b
e
r
.
 
 
 
 
S
t
r
o
k
e
 
W
i
d
t
h
 
-
 
d
i
s
p
l
a
y
s
 
t
h
e
 
w
i
d
t
h
 
o
f
 
t
h
e
 
s
t
r
o
k
e
.
**Border Mode**
 
 
M
a
r
g
i
n
 
-
 
c
l
i
c
k
 
t
h
i
s
 
b
u
t
t
o
n
 
t
o
 
e
n
a
b
l
e
 
t
h
e
 
e
d
i
t
i
n
g
 
o
f
 
t
h
e
 
M
a
r
g
i
n
 
B
o
r
d
e
r
 
o
p
t
i
o
n
.
 
 
 
 
T
e
x
t
 
O
f
f
s
e
t
 
-
 
t
h
e
 
a
m
o
u
n
t
 
t
h
e
 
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
 
i
s
 
o
f
f
s
e
t
 
b
a
c
k
 
f
r
o
m
 
t
h
e
 
e
d
g
e
/
c
o
r
n
e
r
 
t
h
a
t
 
i
t
 
i
s
 
j
u
s
t
i
f
i
e
d
 
a
g
a
i
n
s
t
.
 
T
h
i
s
 
o
p
t
i
o
n
 
h
a
s
 
n
o
 
e
f
f
e
c
t
 
w
h
e
n
 
t
h
e
 
C
e
n
t
e
r
 
j
u
s
t
i
f
i
c
a
t
i
o
n
 
m
o
d
e
 
i
s
 
c
h
o
s
e
n
.
 
T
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
 
f
o
r
 
M
a
r
g
i
n
 
.
 
 
O
f
f
s
e
t
 
-
 
c
l
i
c
k
 
t
h
i
s
 
b
u
t
t
o
n
 
t
o
 
e
n
a
b
l
e
 
t
h
e
 
e
d
i
t
i
n
g
 
o
f
 
t
h
e
 
T
e
x
t
 
O
f
f
s
e
t
 
o
p
t
i
o
n
.
 
 
 
 
M
a
r
g
i
n
 
B
o
r
d
e
r
 
-
 
u
s
e
 
t
o
 
s
p
e
c
i
f
y
 
t
h
e
 
s
i
z
e
 
o
f
 
t
h
e
 
m
a
r
g
i
n
 
b
o
r
d
e
r
 
s
u
r
r
o
u
n
d
i
n
g
 
t
h
e
 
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
.
 
T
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
 
f
o
r
 
O
f
f
s
e
t
 
.
## Component Availability on the PCB
When the design is transferred from the schematic editor to the PCB editor, PCB component footprints are automatically placed from the available libraries. This is called [Design Synchronization](/documentation/altium-designer/sch-pcb/keeping-synchronized) , which is a process to detect and resolve the differences between the schematic and the PCB.
Altium Designer supports a set of tools facilitating the placement of the required component footprint in the PCB design space. See the following pages to learn about these tools:
Simple Placement
Advanced Placement Tools
## Browsing Placed Components
In the [PCB panel’s](/documentation/altium-designer/pcb/pcb-panel) **Components** mode, its three main regions change to reflect the component hierarchy of the current PCB design (in order from the top):
Component Classes
Components within a class
Component Primitives
![The PCB panel regions allow a cumulative filter selection through component classes to individual components to component primitives.](../../../reference-pics/Browsing_Components.webp?VersionId=L.JqGrVhZjYWf0ttVdpsG29fTfVzxrnQ)
The *PCB* panel regions allow a cumulative filter selection through component classes to individual components to component primitives.
Right-click on a component or component primitive entry then choose the **Properties** command (or double-click on the entry directly) to access the *Properties* panel, in which you can view/modify the properties of the component/primitive as required.
Right-click on a component class entry, then choose **Properties** (or double-click on the entry directly) to open the [Edit Component Class dialog](/documentation/altium-designer/sch-pcb/classes#Edit_Class_Dlg) for that class. From the dialog, you can view/modify the component membership of the class, rename it, or add additional classes.
[![Editing a selected component class.](../../../reference-pics/Edit_Component_Class.webp?VersionId=4eaBXnNlSEKFsL8RMrnbPOfpfcfZo3Pl)](../../../reference-pics/Edit_Component_Class.webp?VersionId=4eaBXnNlSEKFsL8RMrnbPOfpfcfZo3Pl)
Editing a selected component class.
Please refer to the [Working with Classes on a Schematic & PCB](/documentation/altium-designer/sch-pcb/classes) page to learn more about working with classes .
The display/inclusion of each component primitive type in the **Component Primitives** region of the panel depends on whether the corresponding option for each has been enabled on the right-click menu accessed from either the **Components** or **Component Primitives** regions.
![Right-click on a component or component primitive entry to select the items to include.](../../../reference-pics/Pnl_PCB_Components_ShowPrimitives_AD25.webp?s8604d1756477423728)
Right-click on a component or component primitive entry to select the items to include.
While browsing, components can be easily locked or unlocked by double-clicking in the box to the right of the **Footprint** column in the **Components** region.
![Locking/Unlocking from the PCB panel saves you from having to navigate through the Properties panel.](../../../reference-pics/Locking_Components.webp?VersionId=oNc3rYOH4L0m2KYMZS6jVq1hgRTG8RrI)
Locking/Unlocking from the *PCB* panel saves you from having to navigate through the *Properties* panel.
## Component Selection Bounding Box
When you click and select a component, the selection bounding box appears. To control which layers are used to define the bounding box, the `PCB.ComponentSelection` option in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) can be used. The option supports three modes (enter the value `0` , `1` or `2` ; the default mode is `2` ):
`0 - legacy mode` - this mode combines geometries from all layers except the Silkscreen Designator and Comment strings.
`1 - by layer mode` - use the geometries from the first of the layers listed below that contains objects, with the following priority:
 
 
1
.
 
C
o
u
r
t
y
a
r
d
 
L
a
y
e
r
 
T
y
p
e
 
 
2
.
 
3
D
 
B
o
d
y
 
L
a
y
e
r
 
(
S
T
E
P
 
m
o
d
e
l
s
 
a
r
e
 
s
t
o
r
e
d
 
i
n
 
a
 
3
D
 
B
o
d
y
 
o
b
j
e
c
t
 
s
i
z
e
d
 
t
o
 
t
h
e
 
s
m
a
l
l
e
s
t
 
r
e
c
t
a
n
g
u
l
a
r
 
p
r
i
s
m
 
t
h
a
t
 
h
o
l
d
s
 
t
h
e
 
m
o
d
e
l
.
 
F
o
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
 
s
e
l
e
c
t
i
o
n
,
 
t
h
i
s
 
3
D
 
B
o
d
y
 
i
s
 
u
s
e
d
,
 
n
o
t
 
t
h
e
 
s
h
a
p
e
 
o
f
 
t
h
e
 
S
T
E
P
 
m
o
d
e
l
)
 
 
3
.
 
S
i
l
k
s
c
r
e
e
n
 
L
a
y
e
r
 
p
l
u
s
 
C
o
p
p
e
r
 
L
a
y
e
r
s
 
 
4
.
 
C
o
p
p
e
r
 
L
a
y
e
r
s
`2 - by graphic mode` - this mode combines the geometries detected on the Courtyard Layer Type, the Silkscreen, 3D Body objects, and Copper layers. Strings are excluded.
[![](../../../reference-pics/PCB_ComponentSelectionModes_AD24.webp?VersionId=zPF.F9naWopR7246F8Kq4CSWqGSQ5w1z)](../../../reference-pics/PCB_ComponentSelectionModes_AD24.webp?VersionId=zPF.F9naWopR7246F8Kq4CSWqGSQ5w1z)
References to the Courtyard layer are for a Component Layer Pair with the **Layer Type** = `Courtyard` , the name of the layer pair is not considered. ![](../../../reference-pics/Dlg_EditLayerPair.webp?VersionId=Y53B2IR9d904Sg5.SyameH_yUeAqNFTf)
If the component includes a 3D model, the actual 3D model shape is used for [component collision checking](/documentation/altium-designer/pcb/design-rule-types/placement#component_clearance) , while the shape of the component selection box is determined as described above.
Mechanical layer objects are excluded from the selection bounding box but are included in the collision checking bounding box when there are no 3D Bodies or Courtyard layer objects defined. The exceptions to this are the `.Designator` and `.Comment` text strings, which are always excluded. Learn more about [Working with Mechanical Layers](/documentation/altium-designer/pcb/mechanical-layers) .
When the selection bounding box of a component is defined by the courtyard layer tracks, the centerline of these tracks is used to define the bounding box (as selecting the component shows – ![](../../../reference-pics/PCB_ComponentPlacement_Courtyard_Centerline_AD24_9.webp?VersionId=14oTolsKgVqVwl4fdA5OqO_0WIuU0Y_O) ). Note that this is only the case when the shape defined on the courtyard layer is a closed shape, with the track end vertices being coincident (exactly touching). Otherwise, the bounding box is defined by the smallest rectangle that encloses all of the objects on the courtyard layer.
The component selection bounding box is used to calculate the component area and during component placement in **Push** and **Avoid** Obstacles [placement modes](/documentation/altium-designer/pcb/placing-components/advanced-tools#placement_modes) .
## Adding Primitives to a Component
Selected primitives can be added to a component by choosing the **Tools » Convert » Add Selected Primitives to Component** command from the main menus. After selecting a command, choose the component to which you want to add the selected primitives. When confirmed, the new primitives will be recognized as part of the single component object and may be used in conjunction with the component's original primitives.
The target component must have its primitives unlocked to carry out this operation. Use the **Primitives** lock icon in the component's properties to unlock component primitives.
## Exploding a Component to Primitives
A component can be converted to its constituent primitive objects using the **Tools » Convert » Explode Component to Free Primitives** command from the main menus or by right-clicking over a placed component (selected or not) and then choosing the **Component Actions » Explode Component To Free Primitives** (or **Explode Selected Components To Free Primitives** ) command from the context menu. An exploded component is no longer a component, so the designator and comment will be removed, and the component will revert to the various primitives from which it was made.
Explode has no effect on the footprint model stored in the applicable source library, only on the converted instance(s) of the component(s) placed on the PCB document.
Explode is a one-way process; there is no command to regroup an exploded component. However, you can use the **Undo** command to achieve this.
The Explode command should not be used to modify a component's properties. A component's primitives can be edited by unlocking them (using the **Primitives** lock icon in the component's properties), editing them as required, and then re-locking them .
## Accessing Clickable Links to Reference Information
When named document links have been added to the component, the indicated document/page URL - specified through a defined underlying URL link parameter - for the selected component or the component under the cursor can be opened. This feature allows named document links that have been transferred from schematic components to be presented as named PCB component links to PDFs, text files, or HTML pages. That occurs when the named document links for the component have been updated from the Schematic to the PCB ( **Design » Update PCB Document** ). During that update process (via an ECO), the schematic-named document links are converted to ComponentLink parameter pairs ( `ComponentLinknDescription/ComponentLinknURL)` for the matching PCB component. For example:
| Schematic Component Parameter |  | PCB Component Parameters |
|---|---|---|
| Name | Url | ⇒ | Name | Value |
| STM32 Family Web Page | http://www.st.com/stm32 | ComponentLink1Description | STM32 Family Web Page |
| ComponentLink1URL | http://www.st.com/stm32 |  |
The link index number ( **`n`** ) used in the component parameters will define the ordered position of the matching PCB Component Link in the **References** submenu. With a component on the PCB selected, the defined ComponentLink parameter pairs are presented in the **Parameters** section of the [Properties panel](/documentation/altium-designer/pcb/placing-components#component_properties) .
After launching the command, the web-based URL target page or indicated document will open directly (if available).
A web-based URL will be open either in an external browser, or as a tabbed document within Altium Designer, as determined by the **Open internet links in external Web browser** option, on the [System - View page](/documentation/altium-designer/preferences/system#view) of the *Preferences* dialog. Keep in mind that to open in an external browser, the value (URL) of the link parameter must include the `http://` prefix.
For more information about establishing document link parameters in the schematic space, refer to the [Schematic Libraries](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#defining_clickable_links_to_reference_information) page.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.