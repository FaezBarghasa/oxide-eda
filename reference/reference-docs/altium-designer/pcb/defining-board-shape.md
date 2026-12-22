# Defining the Board Shape

_Source: https://www.altium.com/documentation/altium-designer/pcb/defining-board-shape_

There are two rigid-flex design modes available in Altium's PCB design software. The original, or standard mode, referred to as Rigid-Flex, supports simple rigid-flex designs. If your design has more complex rigid-flex requirements, such as overlapping flex regions, then you need the Advanced Rigid-Flex mode (also known as rigid-flex 2.0). The mode is chosen in **Tools** menu in the [Layer Stack Manager](/documentation/altium-designer/pcb/defining-layer-stack) .
► Learn more about [Rigid-Flex Design](/documentation/altium-designer/pcb/rigid-flex-design)
[![](../../../reference-pics/BoardShape_AD21_0_0.webp)](../../../reference-pics/BoardShape_AD21_0_0.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
[![](../../../reference-pics/BoardShape_AD21_0_1.webp)](../../../reference-pics/BoardShape_AD21_0_1.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
[![](../../../reference-pics/BoardShape_AD21_0_2.webp)](../../../reference-pics/BoardShape_AD21_0_2.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
[![](../../../reference-pics/BoardShape_AD21_0_3.webp)](../../../reference-pics/BoardShape_AD21_0_3.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
[![](../../../reference-pics/BoardShape_AD21_0_4.webp)](../../../reference-pics/BoardShape_AD21_0_4.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
[![](../../../reference-pics/BoardShape_AD21_0_5.webp)](../../../reference-pics/BoardShape_AD21_0_5.webp)
The Board Shape defines the overall shape of the finished board. Click through the slides to see the three Board Regions that make up the rigid-flex shape, and the finished board in 3D.
## Summary
The Board Sh cke_bookmark_661S cke_bookmark_661E ape, also referred to as the board outline, is a closed polygonal shape that defines the overall extents of the board. The Board Shape can be made up of a single Board Region (for a traditional rigid PCB) or multiple board regions (for a rigid-flex PCB). The Board Shape is used by the software for:
Providing a visual guide of the extents of the space available for the placement and routing of the design.
Power plane edge pullback, and edge references for splitting a power plane into separate voltage zones. Learn more about Defining and Managing Copper Areas .
Calculating the board edge when outputting design data to other tools.
For a blank PCB project, or additional PCB documents added to an existing project, the default board shape is a rectangular shape (6Inch x 4Inch, or 6000mil x 4000mil, or 152.4mm x 101.6mm). For specific project templates that can be used when creating a new PCB project, the associated PCB document in each case has a specific board shape, according to the form factor of the board.
## Availability
The Board Shape is only available in the PCB editor. When a new PCB file is created, it opens with a rectangular Board Shape created from a single [Board Region](/documentation/altium-designer/pcb/rigid-flex-design#working_with_board_regions) .
The overall Board Shape can be created by:
Interactively defining the Board Shape in Board Planning Mode.
Creating the Board Shape from selected track/arc objects that form a closed boundary. If you are working in Advanced Rigid-Flex mode, then multiple Board Regions can be created from objects selected in the design space.
For a Rigid-Flex design (Standard or Advanced Mode), the Board Shape can be sliced into the various Board Regions needed in the design.
Placing one or more Board Regions to build up the overall Board Shape (Advanced Rigid-Flex mode).
The default Board Shape in a new PCB document is a rectangular shape (6 inch x 4 inch, or 6000mil x 4000mil, or 152.4mm x 101.6mm). For specific project templates that can be used when creating a new PCB project, the associated PCB document in each case has a specific Board Shape according to the form factor of the board.
The current viewing mode for the PCB document can be changed using the corresponding commands from the main
View
menu. Alternatively, change views quickly using the
1
(Board Planning Mode),
2
(2D) and
3
(3D) keyboard shortcuts.
## Interactively Defining and Editing the Board Shape
The Board Shape is created from one or more Board Regions. For designers working on a single-region board design, the following commands can be used to define the Board Shape:
Board Planning Mode (standard Rigid-Flex mode - the Active Bar at the top of the graphical editing space has two buttons):
 
 
*
*
D
e
s
i
g
n
 
»
 
R
e
d
e
f
i
n
e
 
B
o
a
r
d
 
S
h
a
p
e
*
*
 
-
 
u
s
e
 
t
h
i
s
 
c
o
m
m
a
n
d
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
r
e
d
r
a
w
 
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
 
B
o
a
r
d
 
S
h
a
p
e
.
 
N
o
t
e
 
t
h
a
t
 
t
h
i
s
 
c
o
m
m
a
n
d
 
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
 
i
f
 
t
h
e
 
A
d
v
a
n
c
e
d
 
R
i
g
i
d
-
F
l
e
x
 
m
o
d
e
 
h
a
s
 
b
e
e
n
 
e
n
a
b
l
e
d
 
i
n
 
t
h
e
 
*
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
 
M
a
n
a
g
e
r
*
 
.
 
I
f
 
t
h
e
 
b
o
a
r
d
 
i
s
 
i
n
 
t
h
e
 
A
d
v
a
n
c
e
d
 
R
i
g
i
d
-
F
l
e
x
 
m
o
d
e
,
 
s
i
m
p
l
y
 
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
 
s
h
a
p
e
 
a
n
d
 
m
o
d
i
f
y
 
i
t
 
u
s
i
n
g
 
t
h
e
 
s
t
a
n
d
a
r
d
 
p
o
l
y
g
o
n
a
l
 
o
b
j
e
c
t
 
e
d
i
t
i
n
g
 
t
e
c
h
n
i
q
u
e
s
.
 
U
s
i
n
g
 
t
h
e
 
R
e
d
e
f
i
n
e
 
B
o
a
r
d
 
S
h
a
p
e
 
C
o
m
m
a
n
d
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
t
h
e
 
c
u
r
s
o
r
 
w
i
l
l
 
c
h
a
n
g
e
 
t
o
 
a
 
c
r
o
s
s
-
h
a
i
r
 
a
n
d
 
y
o
u
 
w
i
l
l
 
e
n
t
e
r
 
t
h
e
 
s
t
a
n
d
a
r
d
 
p
o
l
y
g
o
n
a
l
 
o
b
j
e
c
t
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
.
 
B
o
a
r
d
 
s
h
a
p
e
 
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
s
 
m
a
d
e
 
b
y
 
p
e
r
f
o
r
m
i
n
g
 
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
 
s
e
q
u
e
n
c
e
 
o
f
 
a
c
t
i
o
n
s
:
 
P
o
s
i
t
i
o
n
 
t
h
e
 
c
u
r
s
o
r
 
a
n
d
 
c
l
i
c
k
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
s
t
a
r
t
i
n
g
 
v
e
r
t
e
x
 
f
o
r
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
r
e
a
d
y
 
t
o
 
p
l
a
c
e
 
t
h
e
 
s
e
c
o
n
d
 
v
e
r
t
e
x
.
 
T
h
e
 
d
e
f
a
u
l
t
 
b
e
h
a
v
i
o
r
 
i
s
 
t
o
 
p
l
a
c
e
 
t
w
o
 
e
d
g
e
s
 
w
i
t
h
 
e
a
c
h
 
c
l
i
c
k
,
 
w
i
t
h
 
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
 
c
o
r
n
e
r
 
s
h
a
p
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
.
 
R
e
f
e
r
 
t
o
 
t
h
e
 
[
E
d
i
t
i
n
g
 
P
o
l
y
g
o
n
a
l
 
S
h
a
p
e
d
 
P
C
B
 
D
e
s
i
g
n
 
O
b
j
e
c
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
p
c
b
/
e
d
i
t
i
n
g
-
p
o
l
y
g
o
n
a
l
-
s
h
a
p
e
d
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
p
l
a
c
e
m
e
n
t
_
m
o
d
e
s
)
 
p
a
g
e
 
f
o
r
 
m
o
r
e
 
d
e
t
a
i
l
s
 
o
n
 
c
h
a
n
g
i
n
g
 
c
o
r
n
e
r
 
m
o
d
e
s
.
 
C
o
n
t
i
n
u
e
 
t
o
 
m
o
v
e
 
t
h
e
 
m
o
u
s
e
 
a
n
d
 
c
l
i
c
k
 
t
o
 
p
l
a
c
e
 
f
u
r
t
h
e
r
 
v
e
r
t
i
c
e
s
.
 
A
f
t
e
r
 
p
l
a
c
i
n
g
 
t
h
e
 
f
i
n
a
l
 
v
e
r
t
e
x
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
r
 
p
r
e
s
s
 
*
*
E
s
c
*
*
 
t
o
 
c
l
o
s
e
 
a
n
d
 
c
o
m
p
l
e
t
e
 
t
h
e
 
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
 
o
f
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
.
 
T
h
e
r
e
 
i
s
 
n
o
 
n
e
e
d
 
t
o
 
m
a
n
u
a
l
l
y
 
c
l
o
s
e
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
 
a
s
 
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
 
c
o
m
p
l
e
t
e
 
t
h
e
 
s
h
a
p
e
 
b
y
 
c
o
n
n
e
c
t
i
n
g
 
t
h
e
 
s
t
a
r
t
 
p
o
i
n
t
 
t
o
 
t
h
e
 
f
i
n
a
l
 
p
o
i
n
t
 
p
l
a
c
e
d
.
 
 
*
*
D
e
s
i
g
n
 
»
 
E
d
i
t
 
B
o
a
r
d
 
S
h
a
p
e
*
*
 
-
 
u
s
e
 
t
h
i
s
 
c
o
m
m
a
n
d
 
t
o
 
m
o
v
e
 
a
n
d
 
r
e
s
h
a
p
e
 
t
h
e
 
e
d
g
e
s
 
o
f
 
t
h
e
 
B
o
a
r
d
 
S
h
a
p
e
,
 
u
s
i
n
g
 
s
t
a
n
d
a
r
d
 
[
p
o
l
y
g
o
n
a
l
 
o
b
j
e
c
t
 
e
d
i
t
i
n
g
 
t
e
c
h
n
i
q
u
e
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
e
d
i
t
i
n
g
-
p
o
l
y
g
o
n
a
l
-
s
h
a
p
e
d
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
)
 
.
 
N
o
t
e
 
t
h
a
t
 
t
h
i
s
 
c
o
m
m
a
n
d
 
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
 
i
f
 
t
h
e
 
A
d
v
a
n
c
e
d
 
R
i
g
i
d
-
F
l
e
x
 
m
o
d
e
 
h
a
s
 
b
e
e
n
 
e
n
a
b
l
e
d
 
i
n
 
t
h
e
 
*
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
 
M
a
n
a
g
e
r
*
 
.
 
I
f
 
t
h
e
 
b
o
a
r
d
 
i
s
 
i
n
 
t
h
e
 
A
d
v
a
n
c
e
d
 
R
i
g
i
d
-
F
l
e
x
 
m
o
d
e
,
 
s
i
m
p
l
y
 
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
 
s
h
a
p
e
 
a
n
d
 
m
o
d
i
f
y
 
i
t
 
u
s
i
n
g
 
t
h
e
 
s
t
a
n
d
a
r
d
 
p
o
l
y
g
o
n
a
l
 
o
b
j
e
c
t
 
e
d
i
t
i
n
g
 
t
e
c
h
n
i
q
u
e
s
.
 
P
r
i
o
r
 
t
o
 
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
m
a
n
d
,
 
m
a
k
e
 
s
u
r
e
 
t
h
a
t
 
t
h
e
 
*
*
O
t
h
e
r
*
*
 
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
 
i
n
 
t
h
e
 
[
S
e
l
e
c
t
i
o
n
 
F
i
l
t
e
r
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
e
l
e
c
t
i
o
n
-
f
i
l
t
e
r
)
 
s
o
 
t
h
a
t
 
y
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
 
c
o
m
m
a
n
d
 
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
0
5
9
6
/
P
C
B
_
P
n
l
_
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
_
B
o
a
r
d
_
S
e
l
e
c
t
i
o
n
F
i
l
t
e
r
_
O
t
h
e
r
.
w
e
b
p
?
s
6
7
2
2
d
1
7
3
8
7
6
2
1
1
2
8
8
8
)
 
)
.
 
U
s
i
n
g
 
t
h
e
 
E
d
i
t
 
B
o
a
r
d
 
S
h
a
p
e
 
C
o
m
m
a
n
d
 
A
f
t
e
r
 
l
a
u
n
c
h
i
n
g
 
t
h
e
 
c
o
m
m
a
n
d
,
 
t
h
e
 
e
x
i
s
t
i
n
g
 
b
o
a
r
d
 
s
h
a
p
e
 
w
i
l
l
 
t
u
r
n
 
g
r
e
e
n
.
 
T
h
e
 
o
u
t
e
r
 
s
h
a
p
e
 
i
s
 
d
e
f
i
n
e
d
 
b
y
 
a
 
s
e
r
i
e
s
 
o
f
 
e
d
g
e
s
,
 
w
h
e
r
e
 
e
a
c
h
 
e
d
g
e
 
i
s
 
r
e
p
r
e
s
e
n
t
e
d
 
b
y
 
a
n
 
e
n
d
 
v
e
r
t
e
x
 
s
h
o
w
n
 
a
s
 
a
 
s
o
l
i
d
 
w
h
i
t
e
 
s
q
u
a
r
e
,
 
a
n
d
 
a
 
c
e
n
t
e
r
 
v
e
r
t
e
x
 
s
h
o
w
n
 
a
s
 
a
 
h
o
l
l
o
w
 
w
h
i
t
e
 
s
q
u
a
r
e
.
 
E
a
c
h
 
e
n
d
 
v
e
r
t
e
x
 
r
e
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
 
l
o
c
a
t
i
o
n
 
w
h
e
r
e
 
t
w
o
 
e
d
g
e
s
 
m
e
e
t
.
 
[
!
[
E
d
i
t
i
n
g
 
h
a
n
d
l
e
s
 
f
o
r
 
a
n
 
e
x
a
m
p
l
e
 
b
o
a
r
d
 
s
h
a
p
e
 
a
f
t
e
r
 
e
n
t
e
r
i
n
g
 
e
d
i
t
 
m
o
d
e
.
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
5
9
6
/
P
C
B
_
O
b
j
-
B
o
a
r
d
S
h
a
p
e
_
E
d
i
t
S
h
a
p
e
_
1
8
_
0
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
5
9
6
/
P
C
B
_
O
b
j
-
B
o
a
r
d
S
h
a
p
e
_
E
d
i
t
S
h
a
p
e
_
1
8
_
0
.
w
e
b
p
)
 
E
d
i
t
i
n
g
 
h
a
n
d
l
e
s
 
f
o
r
 
a
n
 
e
x
a
m
p
l
e
 
b
o
a
r
d
 
s
h
a
p
e
 
a
f
t
e
r
 
e
n
t
e
r
i
n
g
 
e
d
i
t
 
m
o
d
e
.
 
C
l
i
c
k
 
a
n
d
 
d
r
a
g
 
*
*
A
*
*
 
t
o
 
p
e
r
f
o
r
m
 
o
n
e
 
o
f
 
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
 
d
e
p
e
n
d
i
n
g
 
o
n
 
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
 
m
o
d
e
 
(
u
s
e
 
*
*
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
*
*
 
t
o
 
c
h
a
n
g
e
 
m
o
d
e
s
)
:
 
*
M
o
v
i
n
g
 
V
e
r
t
e
x
 
m
o
d
e
*
 
-
 
f
r
e
e
l
y
 
m
o
v
e
 
t
h
e
 
e
n
d
 
v
e
r
t
e
x
,
 
m
a
i
n
t
a
i
n
i
n
g
 
i
t
 
a
s
 
a
n
 
e
n
d
 
v
e
r
t
e
x
.
 
*
M
i
t
e
r
 
t
o
 
S
e
g
m
e
n
t
 
m
o
d
e
*
 
-
 
c
r
e
a
t
e
s
 
a
 
n
e
w
 
s
t
r
a
i
g
h
t
 
e
d
g
e
 
w
i
t
h
 
t
h
e
 
m
o
v
i
n
g
 
e
n
d
 
v
e
r
t
e
x
 
b
e
c
o
m
i
n
g
 
t
h
e
 
c
e
n
t
e
r
 
v
e
r
t
e
x
 
f
o
r
 
t
h
a
t
 
e
d
g
e
.
 
*
M
i
t
e
r
 
t
o
 
A
r
c
 
m
o
d
e
*
 
-
 
c
r
e
a
t
e
s
 
a
 
n
e
w
 
c
u
r
v
e
d
 
e
d
g
e
 
w
i
t
h
 
t
h
e
 
m
o
v
i
n
g
 
e
n
d
 
v
e
r
t
e
x
 
b
e
c
o
m
i
n
g
 
t
h
e
 
c
e
n
t
e
r
 
v
e
r
t
e
x
 
f
o
r
 
t
h
a
t
 
e
d
g
e
.
 
C
l
i
c
k
 
a
n
d
 
d
r
a
g
 
*
*
B
*
*
 
t
o
 
p
e
r
f
o
r
m
 
o
n
e
 
o
f
 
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
 
d
e
p
e
n
d
i
n
g
 
o
n
 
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
 
m
o
d
e
 
(
u
s
e
 
*
*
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
*
*
 
t
o
 
c
h
a
n
g
e
 
m
o
d
e
s
)
:
 
*
M
o
v
e
 
m
o
d
e
*
 
-
 
f
r
e
e
l
y
 
m
o
v
e
 
t
h
e
 
e
n
t
i
r
e
 
e
d
g
e
,
 
i
n
c
l
u
d
i
n
g
 
i
t
s
 
e
n
d
 
v
e
r
t
i
c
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
d
 
c
e
n
t
e
r
 
v
e
r
t
e
x
 
r
e
m
a
i
n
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
 
v
e
r
t
e
x
 
f
o
r
 
t
h
a
t
 
e
d
g
e
.
 
*
B
r
e
a
k
 
m
o
d
e
*
 
-
 
m
o
v
e
 
t
h
e
 
c
e
n
t
e
r
 
v
e
r
t
e
x
,
 
t
u
r
n
i
n
g
 
i
t
 
i
n
t
o
 
a
 
n
e
w
 
e
n
d
 
v
e
r
t
e
x
 
a
n
d
 
s
p
l
i
t
t
i
n
g
 
t
h
e
 
o
r
i
g
i
n
a
l
 
e
d
g
e
 
i
n
t
o
 
t
w
o
.
 
T
h
e
 
e
n
d
 
v
e
r
t
i
c
e
s
 
r
e
m
a
i
n
 
f
i
x
e
d
 
a
t
 
t
h
e
i
r
 
o
r
i
g
i
n
a
l
 
l
o
c
a
t
i
o
n
s
.
 
*
I
n
c
u
r
v
a
t
e
 
m
o
d
e
*
 
-
 
a
d
d
 
c
u
r
v
a
t
u
r
e
 
t
o
 
t
h
e
 
e
d
g
e
,
 
w
i
t
h
 
t
h
e
 
e
n
d
 
v
e
r
t
i
c
e
s
 
f
i
x
e
d
 
a
t
 
t
h
e
i
r
 
o
r
i
g
i
n
a
l
 
l
o
c
a
t
i
o
n
s
.
 
T
h
e
 
m
o
v
e
d
 
c
e
n
t
e
r
 
v
e
r
t
e
x
 
r
e
m
a
i
n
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
 
v
e
r
t
e
x
 
f
o
r
 
t
h
a
t
 
e
d
g
e
.
 
C
l
i
c
k
 
a
n
y
w
h
e
r
e
 
a
l
o
n
g
 
a
n
 
e
d
g
e
 
a
w
a
y
 
f
r
o
m
 
e
d
i
t
i
n
g
 
h
a
n
d
l
e
s
 
a
n
d
 
d
r
a
g
 
t
o
 
s
l
i
d
e
 
t
h
a
t
 
e
d
g
e
 
-
 
s
h
r
i
n
k
i
n
g
 
o
r
 
g
r
o
w
i
n
g
 
t
h
e
 
m
o
v
i
n
g
 
e
d
g
e
 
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
 
a
d
j
o
i
n
i
n
g
 
e
d
g
e
s
.
 
*
*
C
t
r
l
*
*
 
+
c
l
i
c
k
 
a
n
y
w
h
e
r
e
 
a
l
o
n
g
 
a
n
 
e
d
g
e
 
a
w
a
y
 
f
r
o
m
 
e
d
i
t
i
n
g
 
h
a
n
d
l
e
s
 
t
o
 
i
n
s
e
r
t
 
a
 
n
e
w
 
e
n
d
 
v
e
r
t
e
x
.
 
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
o
n
 
a
n
 
e
n
d
 
v
e
r
t
e
x
 
(
 
*
*
A
*
*
 
)
 
t
h
e
n
 
p
r
e
s
s
 
*
*
D
e
l
e
t
e
*
*
 
t
o
 
r
e
m
o
v
e
 
t
h
a
t
 
v
e
r
t
e
x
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
 
h
o
l
d
 
*
*
C
t
r
l
*
*
 
a
n
d
 
h
o
v
e
r
 
t
h
e
 
m
o
u
s
e
 
o
v
e
r
 
a
n
 
e
n
d
 
v
e
r
t
e
x
 
(
 
*
*
A
*
*
 
)
 
t
o
 
b
e
 
r
e
m
o
v
e
d
.
 
A
 
w
h
i
t
e
 
c
r
o
s
s
 
w
i
l
l
 
a
p
p
e
a
r
.
 
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
m
o
m
e
n
t
a
r
i
l
y
 
t
o
 
r
e
m
o
v
e
 
t
h
e
 
v
e
r
t
e
x
.
 
E
x
i
t
 
e
d
i
t
i
n
g
 
m
o
d
e
 
b
y
 
c
l
i
c
k
i
n
g
 
a
n
y
w
h
e
r
e
 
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
 
(
o
n
 
o
r
 
a
w
a
y
 
f
r
o
m
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
)
.
 
A
s
 
y
o
u
 
m
o
v
e
 
a
 
v
e
r
t
e
x
 
a
r
o
u
n
d
,
 
g
r
e
e
n
 
a
l
i
g
n
m
e
n
t
 
g
u
i
d
e
s
 
w
i
l
l
 
a
p
p
e
a
r
.
 
T
h
e
s
e
 
a
p
p
e
a
r
 
a
t
 
u
s
e
f
u
l
 
l
o
c
a
t
i
o
n
s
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
 
w
h
e
n
 
t
h
e
 
v
e
r
t
e
x
 
l
o
c
a
t
i
o
n
 
w
i
l
l
 
r
e
s
u
l
t
 
i
n
 
t
h
e
 
n
e
w
 
e
d
g
e
 
a
l
i
g
n
i
n
g
 
w
i
t
h
 
a
n
 
e
x
i
s
t
i
n
g
 
e
d
g
e
 
o
r
 
w
h
e
n
 
a
n
 
a
r
c
 
c
h
o
r
d
 
a
l
i
g
n
s
 
w
i
t
h
 
t
h
e
 
a
d
j
a
c
e
n
t
 
e
d
g
e
.
 
T
h
e
r
e
 
i
s
 
a
 
s
l
i
g
h
t
 
s
t
i
c
k
i
n
e
s
s
 
w
h
e
n
 
t
h
e
 
g
u
i
d
e
l
i
n
e
s
 
a
p
p
e
a
r
,
 
m
a
k
i
n
g
 
i
t
 
e
a
s
y
 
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
a
t
 
v
e
r
t
e
x
 
p
o
s
i
t
i
o
n
.
 
I
f
 
r
e
q
u
i
r
e
d
 
d
u
r
i
n
g
 
v
e
r
t
e
x
 
m
o
v
e
m
e
n
t
,
 
g
u
i
d
e
l
i
n
e
s
 
c
a
n
 
b
e
 
d
i
s
a
b
l
e
d
 
b
y
 
h
o
l
d
i
n
g
 
*
*
S
h
i
f
t
*
*
 
.
 
T
h
e
 
d
e
f
a
u
l
t
 
s
n
a
p
 
g
r
i
d
 
w
i
l
l
 
b
e
 
e
x
t
e
n
d
e
d
/
c
o
n
t
r
a
c
t
e
d
 
i
n
 
o
r
d
e
r
 
t
o
 
f
i
l
l
 
t
h
e
 
a
r
e
a
 
d
e
f
i
n
e
d
 
b
y
 
t
h
e
 
b
o
u
n
d
i
n
g
 
r
e
c
t
a
n
g
l
e
 
o
f
 
t
h
e
 
b
o
a
r
d
 
s
h
a
p
e
.
Board Planning Mode (Advanced Rigid-Flex mode - the Active Bar at the top of the graphical editing space has six buttons):
 
 
P
l
a
c
e
 
»
 
B
o
a
r
d
 
R
e
g
i
o
n
 
-
 
u
s
e
 
t
h
i
s
 
c
o
m
m
a
n
d
 
t
o
 
i
n
t
e
r
a
c
t
i
v
e
l
y
 
d
e
f
i
n
e
 
t
h
e
 
B
o
a
r
d
 
R
e
g
i
o
n
 
(
f
o
r
 
a
 
s
i
n
g
l
e
-
r
e
g
i
o
n
 
b
o
a
r
d
,
 
t
h
e
 
B
o
a
r
d
 
R
e
g
i
o
n
 
d
e
f
i
n
e
s
 
t
h
e
 
B
o
a
r
d
 
S
h
a
p
e
)
.
 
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
 
t
h
e
 
P
l
a
c
i
n
g
 
a
 
B
o
a
r
d
 
R
e
g
i
o
n
 
.
2D Layout Mode:
 
 
*
*
D
e
s
i
g
n
 
»
 
B
o
a
r
d
 
S
h
a
p
e
 
»
 
D
e
f
i
n
e
 
B
o
a
r
d
 
S
h
a
p
e
 
f
r
o
m
 
S
e
l
e
c
t
e
d
 
O
b
j
e
c
t
s
*
*
 
-
 
s
e
l
e
c
t
 
a
 
s
e
t
 
o
f
 
l
i
n
e
 
a
n
d
/
o
r
 
a
r
c
 
p
r
i
m
i
t
i
v
e
s
 
t
h
a
t
 
d
e
f
i
n
e
 
a
 
c
l
o
s
e
d
 
s
h
a
p
e
 
t
h
e
n
 
u
s
e
 
t
h
i
s
 
c
o
m
m
a
n
d
 
t
o
 
r
e
d
e
f
i
n
e
 
t
h
e
 
B
o
a
r
d
 
S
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
.
 
 
*
*
D
e
s
i
g
n
 
»
 
B
o
a
r
d
 
S
h
a
p
e
 
»
 
C
r
e
a
t
e
 
P
r
i
m
i
t
i
v
e
s
 
f
r
o
m
 
B
o
a
r
d
 
S
h
a
p
e
*
*
 
-
 
c
r
e
a
t
e
 
a
 
s
e
t
 
o
f
 
p
r
i
m
i
t
i
v
e
s
 
a
l
o
n
g
 
t
h
e
 
B
o
a
r
d
 
S
h
a
p
e
 
b
o
u
n
d
a
r
y
,
 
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
 
s
e
t
t
i
n
g
s
 
c
o
n
f
i
g
u
r
e
d
 
i
n
 
t
h
e
 
L
i
n
e
/
A
r
c
 
P
r
i
m
i
t
i
v
e
s
 
f
r
o
m
 
B
o
a
r
d
 
S
h
a
p
e
 
d
i
a
l
o
g
 
.
3D Layout Mode:
 
 
D
e
s
i
g
n
 
»
 
B
o
a
r
d
 
S
h
a
p
e
 
»
 
D
e
f
i
n
e
 
B
o
a
r
d
 
S
h
a
p
e
 
f
r
o
m
 
3
D
 
b
o
d
y
 
-
 
u
s
e
 
t
h
i
s
 
c
o
m
m
a
n
d
 
t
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
 
B
o
a
r
d
 
S
h
a
p
e
 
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
 
d
e
s
i
r
e
d
 
s
u
r
f
a
c
e
 
o
f
 
a
 
3
D
 
m
o
d
e
l
.
Additionally, you can use the following commands when in Board Planning Mode:
**Design » Modify Board Shape** - use this command to modify the existing board shape by placing additional vertex points, and so define additional shaping for the border. Using the Modify Board Shape Command After launching the command, the cursor will change to a crosshair and you will enter board shape modification mode. A new end vertex point will appear on the existing border. As you move the cursor, this vertex will move also, around the border. To modify the border: Position the new vertex point at the required location around the existing border and click to place. Position the cursor and click to place additional vertex points, and so define additional shaping for the border. You can extend the original border outside of the existing shape and/or come back inside the original border to essentially 'remove' existing area. When the shape is as required, ensure to bring the cursor back to a point on the original border - and click at this point to finish the modification and effect the change. To exit without modification, simply right-click, or press **Esc** . As with placing a polygonal-shaped object, use the **Shift+Spacebar** keyboard shortcut to change placement modes, and the **Spacebar** keyboard shortcut to switch end cornering modes, as required to achieve the desired border shaping.
**Design » Move Board Shape** - use this command to move the board shape to another position in the current document. Only the board shape is moved using this command. The actual design and constituent objects remain unmoved. After launching the command, an outline copy of the shape will be attached to the cursor by its bottom-left corner. Move the shape to the desired new location within the workspace then click or press **Enter** to effect placement. While moving, press the **Spacebar** to rotate the board shape counterclockwise or **Shift+Spacebar** for clockwise rotation (the **Rotation Step** size is defined on the [PCB Editor – General page](/documentation/altium-designer/preferences#general_pcb) of the [Preferences dialog](/documentation/altium-designer/client-dlg-alloptionsformpreferences-ad) ) or press the **X** or **Y** keys to mirror the board shape along the X-axis or Y-axis respectively. To cancel without moving, right-click or press **Esc** .
**Design » Move Board** - use this command to move the entire board - the board shape, plus all design objects within that shape - to another position in the current document. After launching the command, an outline copy of the board shape will be attached to the cursor, held by its bottom-left corner. Move the shape to the desired new location within the design space then click or press **Enter** to effect placement. All constituent design objects will be moved also to maintain position within the board shape. To cancel without moving, right-click or press **Esc** .
To interactively define (and edit) the Board Shape, switch to Board Planning Mode where you can place a Board Region. Learn more about Planning Rigid & Flex Regions - Standard Mode and Planning Rigid & Flex Regions - Advanced Mode .
When in Advanced Rigid-Flex design mode , there are also a number of commands for working with Board Regions, learn more about the commands for converting between drawing primitives and board definition objects .
The difference between the **Define Board Shape from Selected Objects** command and the **Create Board Region from Selected Objects** command is that the first command replaces all existing Board Regions with the new region that is created when the command is run, whereas the second command creates an additional Board Region, without removing any existing Board Region(s).
## Defining the Board Shape from Selected Objects
The Board Shape can also be defined from selected objects (in 2D Layout Mode). Typically this will be a set of lines and/or arcs placed on the Keepout layer or a mechanical layer.
Use the following sequence of steps:
1. Set the View mode to 2D Layout Mode ( View menu).
2. Open the View Configuration panel and double-click to edit the mechanical layer that holds the board shape. The Edit Layer dialog will open, where you can set the Layer Type to Board Shape , as shown in the video below.
3. Make the mechanical layer that holds the shape the active layer, and select the objects. The Edit » Select » All on Layer command is ideal for this; the selection set must only include the tracks and arcs that form the shape of the board outline.
4. Once all the objects are selected, run the Design » Board Shape » Define Board Shape from Selected Objects command. The Board Shape will update to follow the path defined by the selected lines. A warning dialog will appear if the software is unable to follow the centerline of the selected objects. The View mode will change to Board Planning Mode .
### Board Shape Demonstration when using Standard Rigid-Flex Mode
The video demonstrates creating the Board Shape from selected objects and then placing Split Lines to create the three regions needed.
### Board Shape Demonstration when using Advanced Rigid-Flex Mode
The video first demonstrates creating the Board Shape from selected objects and then slicing the shape to create the three regions needed. Then it shows an alternate approach, where
the three Board Regions are defined from selected objects. Note that these demonstrations are using Rigid-Flex 2.0 features, as described at the start of this page.
The software will attempt to find the shape based on the centerline of the selected objects. If the coordinates for the end of one track/arc segment do not exactly match the coordinates of the next track/arc segment, the boundary identification algorithm will fail and a message will be displayed showing the failure location. It will offer to use a tracing algorithm instead. Note that the tracing algorithm follows the outer edge of the track/arc objects, so the Board Shape will be slightly different than the one created from the centerlines. Only choose this option if your design can accept the impact of this difference.
### Importing an Outline to Use for the Board Shape
The Board Shape can be defined from a closed outline imported as DXF/DWG data.
By combining the ability to import DXF / DWG data into a mechanical layer and then defining the board shape from selected objects, a shape defined in a mechanical CAD package can be transferred into the PCB editor.
To prepare the new board for import:
1. Select File » New » PCB . A new blank PCB will open; the black region represents the current Board Shape.
2. Before importing a new shape, set the following as required to suit the requirements of your design and the shape being imported:
The Units - set the units as required in the Other section of the Properties panel in Board mode ( show image ).
The Grid - double-click on the Global Board Snap Grid and set it as required in the Grid Manager section of the Properties panel in Board mode ( show image ).
The Origin - For a new PCB the default location for the user-definable origin is at the absolute origin, the bottom left of the design space. Select Edit » Origin » Set from the main menus then click to define the location of the user-definable origin, for example, the bottom left corner of the current board shape. It helps to set this to suit the location of the origin in the incoming outline.
The next step is to import the board's shape as a `.DXF` or `.DWG` file. Note that the shape to be imported must be a closed shape and internal cutouts are not automatically created (but can be defined later from imported objects).
1. Select File » Import » DXF/DWG to open the Import File dialog then ensure the File Type on the bottom right of the dialog is AutoCAD Files (*.DXF, *.DWG) then browse to find the required file.
2. When the Open button is clicked the Import from AutoCAD dialog will open ( show image ).
3. Set the Scale , Default Line Width and Layer Mappings as required then click OK .
4. Each DXF/DWG object will be mapped to an object and will be displayed in the design space.
5. Make the mechanical layer that holds the board shape objects the active layer, then select all objects on that layer ( Edit » Select » All on Layer ).
6. To update the Board Shape to match the selected outline, run the Design » Board Shape » Define from Selected Objects command.
7. If the board includes board cutouts, these can be created by selecting the outline of the cutout and running the Tools » Convert » Create Board Cutout from Selected Primitives command.
The software will attempt to find the shape based on the centerline of the selected objects. If the coordinates for the end of one track/arc segment do not exactly match the coordinates of the next track/arc segment then the boundary identification algorithm will fail and a message will be displayed showing the failure location. It will offer to use a tracing algorithm instead. Note that the tracing algorithm follows the outer edge of the track/arc objects so the board shape will be slightly different than the one created from the centerlines. Only choose this option if your design can accept the impact of this difference.
## Defining the Board Shape from a 3D Body
This feature redefines the board shape based on a surface (face) of an imported 3D model. Supported model formats includes: STEP (*.Stp or *.STEP), Parasolid (*.x_t or *x_b), or a SOLIDWORKS Part File (*.SldPrt). It can be used to quickly create a complex board shape and helps integration between electronic and mechanical design areas. This is a two-stage process: first the STEP model is imported, then the required shape is selected from the STEP model.
Only a flat (planar) surface can be used to define the board shape.
To do this:
1. Switch to View » 3D Layout Mode (shortcut: 3 ).
2. To import the 3D model, place a 3D body ( Place » 3D Body ).
3. In the Choose Model dialog, locate and select the model file. The 3D model will be imported into the PCB editor and stored inside a 3D Body object. Note that this model can be deleted from the PCB once the board shape has been redefined if required.
4. Select Design » Board Shape » Define Board Shape from 3D body .
5. The Status bar will prompt you to Pick a 3D body . Click the imported 3D body to select it. The model will become transparent.
6. The cursor will change to a crosshair and the Status bar will prompt you to Choose Face . As you hover the cursor over each face, it will be outlined. Where a flat surface is found under the cursor, it will become opaque with a thin blue border. Click to select the correct face.
7. The Board Outline Creation Successful dialog will appear, displaying options for which PCB surface should align with the selected surface (typically the top layer), and if the 3D model should be hidden from view and design rule checking. The hide and disable behavior can be changed later if required, in the 3D Models mode of the PCB panel.
![](../../../reference-pics/Board_Outline_Creation_Successful_AD18.webp)
Note that if you keep the STEP model embedded in or linked to the PCB file, you will be notified whenever the STEP file changes. You will also be prompted to update the shape, which helps if the shape is still under development and updates are expected.
Only surfaces aligned with the X-Y plane can be used to create the board shape. If you select a model surface that requires alignment in the X-Y plane, you will be asked in a [Confirm dialog](../../../reference-pics/Confirm_20.webp) to align the surface before you can continue. This dialog also allows you to place the model using the selected face in relation to either the top or bottom surface of the board. This means that the vertical position of the model can also be set at the same time. After alignment, you will need to select **Design » Board Shape » Define from 3D Body** again. After the board shape has been redefined, you will be given the option to hide the 3D body.
## Creating Primitives from the Board Shape
As well as defining the Board Shape from selected primitives, it also is possible to create primitives from the Board Shape using the **Design » Board Shape » Create Primitives from Board Shape** command. This command will open the *Line/Arc Primitives from Board* dialog.
![The Line/Arc Primitives From Board Shape dialog](../../../reference-pics/Line_Arc_Primitives_From_Board_Shape_181.webp)
The *Line/Arc Primitives From Board Shape* dialog
**Options and Controls of the Line/Arc Primitives From Board Shape Dialog**
Width - specify the width of the generated Line/Arc primitives.
Layer - choose a layer from drop-down list for the generated Line/Arc primitives.
 
 
*
*
I
n
c
l
u
d
e
 
C
u
t
o
u
t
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
 
i
n
c
l
u
d
e
 
c
u
t
o
u
t
s
 
w
h
e
n
 
g
e
n
e
r
a
t
i
n
g
 
o
u
t
l
i
n
e
 
p
r
i
m
i
t
i
v
e
s
.
 
 
*
*
I
n
c
l
u
d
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
 
r
e
g
i
o
n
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
 
i
n
c
l
u
d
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
 
r
e
g
i
o
n
s
 
w
h
e
n
 
g
e
n
e
r
a
t
i
n
g
 
o
u
t
l
i
n
e
 
p
r
i
m
i
t
i
v
e
s
.
 
A
 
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
 
r
e
g
i
o
n
 
i
s
 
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
 
o
f
 
a
 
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
 
h
a
v
e
 
a
 
u
n
i
q
u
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
 
a
s
s
i
g
n
e
d
 
t
o
 
i
t
.
 
A
 
b
o
a
r
d
 
c
a
n
 
b
e
 
s
p
l
i
t
 
i
n
t
o
 
m
u
l
t
i
p
l
e
 
r
e
g
i
o
n
s
 
w
i
t
h
 
e
a
c
h
 
r
e
g
i
o
n
 
a
s
s
i
g
n
e
d
 
a
n
 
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
a
y
e
r
 
s
t
a
c
k
 
a
r
r
a
n
g
e
m
e
n
t
.
 
T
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
u
p
s
 
(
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
 
[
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
 
M
a
n
a
g
e
r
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
d
e
f
i
n
i
n
g
-
l
a
y
e
r
-
s
t
a
c
k
)
 
)
 
c
a
n
 
b
e
 
c
o
n
f
i
g
u
r
e
d
 
t
o
 
c
a
t
e
r
 
f
o
r
 
b
o
t
h
 
r
i
g
i
d
 
a
n
d
 
f
l
e
x
i
b
l
e
 
r
e
g
i
o
n
s
 
o
f
 
t
h
e
 
b
o
a
r
d
,
 
f
a
c
i
l
i
t
a
t
i
n
g
 
[
r
i
g
i
d
-
f
l
e
x
 
P
C
B
 
d
e
s
i
g
n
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
r
i
g
i
d
-
f
l
e
x
-
d
e
s
i
g
n
)
 
.
 
L
a
y
e
r
 
s
t
a
c
k
 
r
e
g
i
o
n
s
 
c
a
n
 
b
e
 
b
r
o
w
s
e
d
 
t
h
r
o
u
g
h
 
t
h
e
 
*
P
C
B
*
 
p
a
n
e
l
 
c
o
n
f
i
g
u
r
e
d
 
i
n
 
[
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
 
R
e
g
i
o
n
s
 
m
o
d
e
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
r
i
g
i
d
-
f
l
e
x
-
d
e
s
i
g
n
#
b
r
o
w
s
i
n
g
_
l
a
y
e
r
_
s
t
a
c
k
_
r
e
g
i
o
n
s
_
a
n
d
_
b
e
n
d
i
n
g
_
l
i
n
e
s
)
 
.
 
 
*
*
R
o
u
t
e
 
T
o
o
l
 
O
u
t
l
i
n
e
*
*
 
-
 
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
 
b
e
h
a
v
i
o
r
 
i
s
 
t
o
 
p
l
a
c
e
 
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
 
p
r
i
m
i
t
i
v
e
s
 
s
o
 
t
h
a
t
 
t
h
e
i
r
 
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
 
i
s
 
o
n
 
t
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
 
b
o
a
r
d
 
s
h
a
p
e
.
 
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
 
t
h
e
 
l
i
n
e
/
a
r
c
 
o
b
j
e
c
t
s
 
a
r
e
 
i
n
s
t
e
a
d
 
p
l
a
c
e
d
 
s
o
 
t
h
e
i
r
 
e
d
g
e
 
t
o
u
c
h
e
s
 
t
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
 
b
o
a
r
d
 
s
h
a
p
e
 
a
n
d
 
t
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
 
c
u
t
o
u
t
,
 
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
 
f
o
r
 
a
 
r
o
u
t
e
 
(
r
o
u
t
)
 
t
o
o
l
 
o
u
t
l
i
n
e
.
 
 
*
*
D
e
l
e
t
e
 
E
x
i
s
t
i
n
g
 
N
o
n
-
N
e
t
 
L
i
n
e
s
/
A
r
c
s
 
O
n
 
L
a
y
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
 
d
e
l
e
t
e
 
e
x
i
s
t
i
n
g
 
L
i
n
e
s
/
A
r
c
s
 
t
h
a
t
 
a
r
e
 
n
o
t
 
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
 
w
i
t
h
 
a
 
s
p
e
c
i
f
i
c
 
n
e
t
 
o
n
 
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
 
l
a
y
e
r
.
Use this command when the Board Shape exists but there are currently no objects along the boundary. Situations where this command can be useful include:
When you want to modify the Board Shape (or board cutouts) by modifying track and arc primitives first.
When you need a keepout boundary for the board or keepout boundaries for board cutouts on the Keep-Out layer. This is discussed in more detail below in the Important Design Considerations When Using Board Cutouts section. If the target layer is specified to be the Keep-Out layer, object specific keepout objects will be placed directly on the layer (keepout track and keepout arcs).
## Cutting a Hole in the Board Shape
A board cutout can be placed anywhere in the Board Shape. To place a cutout, switch to view the board in 2D Layout Mode then use the **Design** **» Board Shape » Define Board Cutout** command from the main menus (alternatively, you can also use the **Place » Define Board Cutout** command in Board Planning Mode). Note that the cutout is actually a [Region object](/documentation/altium-designer/pcb/defining-polygons-copper-regions#region) configured to be a negative object.
![A Board Cutout has been placed on the Board Shape.](../../../reference-pics/PCB_Obj-BoardShape_WithBoardCutout.webp) A Board Cutout has been placed on the Board Shape.
If the board cutout is an unusual shape, such as a circle, it can be easier to create an outline of the cutout shape using tracks and arcs (for example, **Place » Arc » Full Circle** ), select the shape, and then convert it to a Board Cutout ( **Tools » Convert » Create Board Cutout from Selected Primitives** ).
### Important Design Considerations When Using Board Cutouts
#### Keeping a Polygon Back from the Edge of a Board Cutout
Polygons that overlay a solid region board cutout will pour as close to the edge of the cutout as allowed by the applicable [Clearance design rule](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) . A specific Clearance design rule can be created if required, which could, for example, be scoped to apply between `IsBoardCutoutRegion` and `InPolygon` .
#### Defining a Route Tool Path Around the Edge of the Board and Cutouts
A common approach used to cut the finished board from the fabrication panel is to mill or route the board out of the panel. Board cutouts can also be routed out. A Route Tool path is defined by placing Line and/or Arc objects on a mechanical layer. This can be done manually or automatically by the software.
To define a Route Tool path for the board and any board cutouts:
1. With the board in 2D Layout Mode, run the **Design » Board Shape » Create Primitives From Board Shape** command. The Line/Arc Primitives From Board Shape dialog will open.
2. Define a suitable **Width** for the objects that will define the Rout Tool path. Consult with your fabricator if you are unsure of this.
3. Select an available mechanical layer. This layer should be reserved for just the Rout Tool path definition.
4. Enable the **Include Cutouts** option if the board has cutouts in it.
5. Enable the **Route Tool Outline** option. When this option is enabled the line/arc objects are placed so their edge touches the edge of the Board Shape and the edge of the cutout.
6. Click **OK** to create the Route Tool objects on the chosen mechanical layer.
7. The mechanical layer used must be set as the Route Tool layer. To do this, access the **Layers & Colors** tab of the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) . Right-click within a layers grid and choose the **Add Mechanical Layer** command. In the *Edit Layer* dialog that opens, set the **Layer Type** to `Route Tool Path` . This layer type is used to indicate the layer that contains the mechanical routing information. Note that a user-defined name is not permitted when the **Layer Type** is set to `Route Tool Path` . The reason for this is that older versions of the software use the name of the Route Tool Path layer to identify the layer that contains the route information (also referred to as rout information). Fixing the naming of this layer ensures that the design will continue to function correctly in an older version.
The images below show the Route Tool path defined on a mechanical layer.
[![A Board Cutout in the first image, with a Route Tool path defined in the second image.](../../../reference-pics/Pcb_Obj-Region_Region_Example_Cutout_Only.webp)](../../../reference-pics/Pcb_Obj-Region_Region_Example_Cutout_Only.webp) [![](../../../reference-pics/Pcb_Obj-Region_Region_Example_Cutout_RoutToolPath.webp)](../../../reference-pics/Pcb_Obj-Region_Region_Example_Cutout_RoutToolPath.webp) A Board Cutout in the first image, with a Route Tool path defined in the second image.
## Keepouts and the Board Shape
As well as the Board Shape, you also should define a placement and routing boundary around the edge of the board. This can be created automatically from the Board Shape itself using the **Design » Board Shape** **»** **Create Primitives From Board Shape** command (in 2D Layout Mode), and setting the **Layer** in the *Line/Arc Primitives from Board* dialog to the `Keep-Out Layer` .
Alternatively, this can be done manually by placing objects on the keepout layer. Objects placed on this layer define a *no-crossing-allowed* boundary for components and routing. Typically you want objects such as components and routing to be a certain distance from the edge of the board; this distance can be controlled by setting the applicable routing and component placement design rules. You can also define other routing and component keepout areas for mechanical objects, such as screw heads or other mounting requirements.
![A keepout boundary defined by placing standard line objects on the keepout (purple) layer.](../../../reference-pics/PCB_Obj-BoardShape_withkeepout.webp) A keepout boundary defined by placing standard line objects on the keepout (purple) layer.
Keepout boundaries can be defined by placing any standard design objects, such as lines, arcs, fills, and regions on the Keepout layer. Objects placed on the Keepout layer create a keepout on all signal layers.
You also can define layer-specific keepouts on any copper layer. To do this:
1. Click on the layer tab of the required layer.
2. Define the boundary or area of the keepout area by placing layer-specific keepout objects ( Place » Keepout submenu). Layer specific keepouts are standard objects with the Keepout attribute enabled. They are displayed in the same color as the layer with a keepout colored edge. Note that layer-specific keepout objects are not included in Gerber or ODB++ output files.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.