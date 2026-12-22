# Preparing the Silkscreen

_Source: https://www.altium.com/documentation/altium-designer/pcb/preparing-silkscreen_

.Container {position:relative; user-select:none; display:inline-block; margin:0 30px 0 30px;}
 .Next,.Previous {font-size:25px; cursor:pointer; position:absolute; top:35%; color:blue; padding:2px 8px 5px 8px;}
 .Next {right:-30px;}
 .Previous {left:-30px;}
 a.Next, a.Previous {opacity:0.6; transition:0.3s;}
 a:hover.Next, a:hover.Previous {opacity:1; background-color:lightgray; text-decoration:none;}
 .Overlay {z-index:-1; position:absolute; top:0; transition:0.5s ease; opacity:0; padding:10px; border:solid 1px; border-color:lightgray;}
 .First {transition:1s ease-in; padding:10px; border:solid 1px; border-color:lightgray;}
 .blob {height:15px; width:15px; margin:0 5px; background-color:#bbb; border-radius:50%; display:inline-block; cursor:pointer;}
 .blobs {text-align:center; color:blue;}
To assist in resolving common Design for Manufacture (DFM) issues faced by having silkscreen overlapping exposed copper, holes and board shape, the PCB editor includes a dedicated feature for preparing the silkscreen for your boards. These issues can be effectively addressed by:
automated clipping of silkscreen lines and arcs;
automated clipping or movement of fills and regions;
automated movement of silkscreen text and component designators.
The silkscreen preparation tool can also be accessed from the PCB footprint editor when creating a PCB footprint. Refer to
Creating a PCB Footprint
.
To access the silkscreen preparation tool from the PCB editor, use the **Tools » Silkscreen Preparation** command from the main menus. After launching the command, the *Silkscreen Preparation* dialog will open.
[![](../../../reference-pics/SilkscreenPrepDialogAccess_23_6.webp)](../../../reference-pics/SilkscreenPrepDialogAccess_23_6.webp)
Use the dialog to configure the settings of the silkscreen object clipping/movement. The available options are:
All / Selected – choose to which objects the silkscreen preparation will be applied: all objects or only those selected in the design space.
Overlay layers – choose to which overlay layers the silkscreen preparation will be applied. This option is only available when All is selected.
Use Design Rules – enable to use constraint values of the applicable Silk to Solder Mask Clearance and Board Outline Clearance design rules as the Silkscreen Clearance . When the option is disabled, define the value of the Silkscreen Clearance in the field below in the dialog. When the Use Design Rules option is disabled, the following options are available:
 
 
*
*
C
l
i
p
 
t
o
 
E
x
p
o
s
e
d
 
C
o
p
p
e
r
*
*
 
-
 
e
n
a
b
l
e
 
t
o
 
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
l
i
p
 
o
b
j
e
c
t
s
 
t
o
 
e
x
p
o
s
e
d
 
c
o
p
p
e
r
.
 
[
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
0
4
8
7
/
S
i
l
k
P
r
e
p
a
r
a
t
i
o
n
_
C
l
i
p
T
o
E
x
p
o
s
e
d
C
o
p
p
e
r
_
A
D
2
3
_
6
.
w
e
b
p
)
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
0
4
8
7
/
S
i
l
k
P
r
e
p
a
r
a
t
i
o
n
_
C
l
i
p
T
o
E
x
p
o
s
e
d
C
o
p
p
e
r
_
A
D
2
3
_
6
.
w
e
b
p
)
 
 
*
*
C
l
i
p
 
t
o
 
S
o
l
d
e
r
 
M
a
s
k
 
O
p
e
n
i
n
g
s
*
*
 
-
 
e
n
a
b
l
e
 
t
o
 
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
l
i
p
 
o
b
j
e
c
t
s
 
t
o
 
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
 
o
p
e
n
i
n
g
s
.
 
[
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
0
4
8
7
/
S
i
l
k
P
r
e
p
a
r
a
t
i
o
n
_
C
l
i
p
T
o
S
o
l
d
e
r
M
a
s
k
O
p
e
n
i
n
g
s
_
A
D
2
3
_
6
.
w
e
b
p
)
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
0
4
8
7
/
S
i
l
k
P
r
e
p
a
r
a
t
i
o
n
_
C
l
i
p
T
o
S
o
l
d
e
r
M
a
s
k
O
p
e
n
i
n
g
s
_
A
D
2
3
_
6
.
w
e
b
p
)
Silkscreen Clearance – define the minimum acceptable value between silkscreen objects and exposed copper, holes and board edge. This field is not available when the Use Design Rules option is enabled; relevant values are taken from the applicable Silk to Solder Mask Clearance and Board Outline Clearance design rules.
Min Remaining Length – if the line/arc length is less than the defined value after clipping, the objects will be removed from the PCB (including existing objects that were not clipped). Note that this length is the vertex-to-vertex length, not the edge-to-edge length ( show image ).
Move Text – enable to move silkscreen text strings and component designators away from exposed copper, holes and board edges if the distance between them is less than the defined Silkscreen Clearance . The movement is limited by the Max Distance value.
Fill & Region – select an action from the drop-down to be performed for fills and regions when the distance between them and exposed copper, holes and board edges is less than the defined Silkscreen Clearance :
 
 
N
o
n
e
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
r
e
m
a
i
n
 
u
n
t
o
u
c
h
e
d
.
 
 
C
l
i
p
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
w
i
l
l
 
b
e
 
c
l
i
p
p
e
d
 
t
o
 
m
a
i
n
t
a
i
n
 
t
h
e
 
d
e
f
i
n
e
d
 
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
 
C
l
e
a
r
a
n
c
e
 
.
 
F
i
l
l
s
 
a
r
e
 
c
o
n
v
e
r
t
e
d
 
t
o
 
r
e
g
i
o
n
s
 
i
f
 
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
.
 
 
M
o
v
e
 
–
 
f
i
l
l
s
 
a
n
d
 
r
e
g
i
o
n
s
 
w
i
l
l
 
b
e
 
m
o
v
e
d
 
a
w
a
y
 
f
r
o
m
 
e
x
p
o
s
e
d
 
c
o
p
p
e
r
,
 
h
o
l
e
s
 
a
n
d
 
b
o
a
r
d
 
e
d
g
e
s
.
 
T
h
e
 
m
o
v
e
m
e
n
t
 
i
s
 
l
i
m
i
t
e
d
 
b
y
 
t
h
e
 
M
a
x
 
D
i
s
t
a
n
c
e
 
v
a
l
u
e
.
Max Distance – define a maximum distance to which text strings, component designators, fills, and regions can be moved to maintain the defined Silkscreen Clearance .
Delete Silkscreen Outside Board Shape – enable to remove silkscreen objects that are outside of the board shape.
Clip Locked Components and Primitives – enable to clip primitives that are locked or which parent components are locked.
If an action cannot be performed for an object (e.g., a text string cannot be moved due to the limitation of Max Distance ), a message for this object will appear in the Messages panel.
Use the Edit » Undo command to revert the last set of changes performed by the Silkscreen Preparation feature.
Below is an example of the silkscreen preparation tool.
| ❯ ❮ 1 Javascript |
|---|
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.