# Navigating a Document

_Source: https://www.altium.com/documentation/altium-designer/navigating-document_

When working with a graphical document, such as a schematic sheet, PCB document, or Draftsman document, you can zoom and pan the document to focus on a specific document area. The basic shortcuts that can be used to do this are:
Ctrl+Mouse Wheel to zoom in and out
Right-Click, Hold&Drag to slide the document around
The **View** main menu includes a number of commands that can be used to control the view of the current document.
[![Use commands of the View main menu to control the view of your document. In the top image, the View menu of the schematic editor is shown. In the bottom image, the View menu of the PCB editor is shown.](../../reference-pics/View_DocumentNavigation_SCH_AD22.webp)](../../reference-pics/View_DocumentNavigation_SCH_AD22.webp)
[![](../../reference-pics/View_DocumentNavigation_PCB_AD22.webp)](../../reference-pics/View_DocumentNavigation_PCB_AD22.webp)
Use commands of the **View** main menu to control the view of your document. In the top image, the **View** menu of the schematic editor is shown. In the bottom image, the **View** menu of the PCB editor is shown.
These commands include:
**Fit Document** - display the entire area of the current document.
**Fit All Objects** - display all design objects on the current document.
**Area** - zoom into a user-defined area of the current document.
**Around Point** - redefine the display area about a specified point in the current document.
**Selected Objects** - change the view in the design space, such that all selected objects are visible.
**Zoom In** - bring the design closer to you, relative to the cursor position, in the current document.
**Zoom Out** - move the design away from you, relative to the cursor position, in the current document.
**Zoom Last** - return the display to the previous view of the screen, in the current document.
You can also use the **Z** shortcut to access the pop-up menu with zoom commands.
In the PCB and PCB footprint editors, this menu allows you to access the **Select** command that opens the *Zoom Value (0.001x..4x)* dialog from where you can change the magnification of the display of the current document by a specified value. Values greater than 1 are entered in order to zoom in to a greater extent (increase magnification). Values less than 1 are used to zoom out to a greater extent (decrease magnification).
![The Zoom Value dialog](../../reference-pics/Zoom_Value_AD18.webp)
The *Zoom Value* dialog
When viewing a PCB or PCB footprint document in 3D, additional commands, shortcuts, and controls are available to fluidly navigate the view. Refer to the
Controlling the 3D View
page to learn more.
### Jumping to a Specific Point in a Document
Using the commands of the **Edit » Jump** sub-menu from the main menus of the schematic, schematic symbol, PCB or PCB footprint editor, you can jump to a specific point in the active document. The Jump pop-up menu also can be accessed by pressing the **J** key in the design space. For example, you can jump to:
the document's origin coordinate:
 
 
t
h
e
 
o
r
i
g
i
n
 
p
o
i
n
t
 
o
f
 
a
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
 
(
t
h
a
t
 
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
s
 
t
o
 
t
h
e
 
b
o
t
t
o
m
-
l
e
f
t
 
c
o
r
n
e
r
)
 
-
 
*
*
O
r
i
g
i
n
*
*
 
;
 
 
t
h
e
 
a
b
s
o
l
u
t
e
 
o
r
i
g
i
n
 
o
f
 
t
h
e
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
A
b
s
o
l
u
t
e
 
O
r
i
g
i
n
*
*
 
;
 
 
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
 
o
r
i
g
i
n
 
o
f
 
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
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
C
u
r
r
e
n
t
 
O
r
i
g
i
n
*
*
 
;
 
 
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
 
i
n
 
t
h
e
 
P
C
B
 
f
o
o
t
p
r
i
n
t
 
d
o
c
u
m
e
n
t
 
-
 
*
*
R
e
f
e
r
e
n
c
e
*
*
 
;
any location within the current document, based on user-specified XY coordinates - select the **New Location** command to enter values for the X and Y coordinates within the design space, for the location you wish the cursor to jump to, in the *Jump To Location* dialog that appears. In the PCB editor, you can also use the **Delta X** and **Delta Y** fields to specify the delta X and Y coordinates for the required location to which you want to jump. ![The Jump To Location dialog - in the schematic editor (the first image) and in the PCB editor (the second image)](../../reference-pics/Dlg_JumpToLocation_SCH_AD23.webp) ![](../../reference-pics/Dlg_JumpToLocation_PCB_AD23.webp)
The *Jump To Location* dialog - in the schematic editor (the first image) and in the PCB editor (the second image)
an object within the document. Use the following commands to jump to an object of interest:
 
 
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
 
s
h
e
e
t
 
-
 
*
*
J
u
m
p
 
C
o
m
p
o
n
e
n
t
*
*
 
.
 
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
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
 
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
 
E
n
t
e
r
 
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
 
f
o
r
 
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
 
y
o
u
 
w
i
s
h
 
t
o
 
j
u
m
p
 
t
o
.
 
I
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
 
i
s
 
v
a
l
i
d
 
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
 
e
x
i
s
t
s
 
o
n
 
a
 
s
c
h
e
m
a
t
i
c
 
s
o
u
r
c
e
 
d
o
c
u
m
e
n
t
 
w
i
t
h
i
n
 
t
h
e
 
a
c
t
i
v
e
 
p
r
o
j
e
c
t
,
 
t
h
e
n
 
t
h
e
 
r
e
l
e
v
a
n
t
 
s
c
h
e
m
a
t
i
c
 
d
o
c
u
m
e
n
t
 
w
i
l
l
 
b
e
 
m
a
d
e
 
t
h
e
 
a
c
t
i
v
e
 
d
o
c
u
m
e
n
t
,
 
a
n
d
 
t
h
e
 
t
a
r
g
e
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
 
w
i
l
l
 
b
e
 
z
o
o
m
e
d
 
a
n
d
 
c
e
n
t
e
r
e
d
 
(
w
h
e
r
e
 
p
o
s
s
i
b
l
e
)
 
w
i
t
h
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
 
T
h
e
 
f
o
u
n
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
 
(
o
r
 
a
l
l
 
p
a
r
t
s
 
f
o
r
 
a
 
m
u
l
t
i
-
p
a
r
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
)
 
i
s
 
a
l
s
o
 
l
i
s
t
e
d
 
i
n
 
t
h
e
 
*
M
e
s
s
a
g
e
s
*
 
p
a
n
e
l
.
 
D
o
u
b
l
e
-
c
l
i
c
k
 
a
 
m
e
s
s
a
g
e
 
e
n
t
r
y
 
t
o
 
j
u
m
p
 
t
o
 
t
h
a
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
 
(
o
r
 
p
a
r
t
 
t
h
e
r
e
o
f
)
 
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
 
!
[
T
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
 
D
e
s
i
g
n
a
t
o
r
 
d
i
a
l
o
g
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
1
3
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
_
D
e
s
i
g
n
a
t
o
r
_
S
C
H
_
A
D
1
9
.
w
e
b
p
)

T
h
e
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
 
W
h
e
n
 
t
a
r
g
e
t
i
n
g
 
a
 
m
u
l
t
i
-
p
a
r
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
,
 
o
n
l
y
 
e
n
t
e
r
 
t
h
e
 
r
o
o
t
 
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
 
D
o
 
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
 
t
h
e
 
p
a
r
t
 
s
u
f
f
i
x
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
 
t
o
 
j
u
m
p
 
t
o
 
a
 
2
-
p
a
r
t
 
I
C
 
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
 
w
h
o
s
e
 
p
a
r
t
s
 
a
r
e
 
d
e
s
i
g
n
a
t
e
d
 
`
I
C
1
_
C
P
A
`
 
a
n
d
 
`
I
C
1
_
C
P
B
`
 
,
 
e
n
t
e
r
 
`
I
C
1
_
C
P
`
 
i
n
t
o
 
t
h
e
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
.
 
F
o
r
 
a
 
m
u
l
t
i
-
p
a
r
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
a
r
t
 
w
i
l
l
 
b
e
 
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
,
 
w
i
t
h
 
t
h
e
 
*
F
i
n
d
 
T
e
x
t
 
-
 
J
u
m
p
*
 
d
i
a
l
o
g
 
o
p
e
n
e
d
.
 
U
s
e
 
t
h
i
s
 
d
i
a
l
o
g
 
t
o
 
j
u
m
p
 
b
e
t
w
e
e
n
 
s
u
b
-
p
a
r
t
s
 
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
 
E
n
a
b
l
e
 
t
h
e
 
*
*
P
h
y
s
i
c
a
l
*
*
 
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
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
 
t
o
 
c
o
n
f
i
n
e
 
t
h
e
 
j
u
m
p
 
f
e
a
t
u
r
e
 
t
o
 
o
n
l
y
 
p
h
y
s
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
s
 
-
 
t
h
o
s
e
 
a
p
p
e
a
r
i
n
g
 
o
n
 
t
h
e
 
*
C
o
m
p
i
l
e
d
 
D
o
c
u
m
e
n
t
*
 
t
a
b
b
e
d
 
v
i
e
w
s
 
o
f
 
t
h
e
 
s
o
u
r
c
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
 
d
o
c
u
m
e
n
t
s
.
 
W
i
t
h
 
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
 
d
i
s
a
b
l
e
d
,
 
t
h
e
 
j
u
m
p
 
f
e
a
t
u
r
e
 
w
i
l
l
 
o
n
l
y
 
c
o
n
s
i
d
e
r
 
l
o
g
i
c
a
l
 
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
s
 
-
 
t
h
o
s
e
 
a
p
p
e
a
r
i
n
g
 
o
n
 
t
h
e
 
*
E
d
i
t
o
r
*
 
t
a
b
b
e
d
 
v
i
e
w
s
 
o
f
 
t
h
e
 
s
o
u
r
c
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
 
d
o
c
u
m
e
n
t
s
.
 
 
a
 
s
p
e
c
i
f
i
c
 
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
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
C
o
m
p
o
n
e
n
t
*
*
 
.
 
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
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
 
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
y
p
e
 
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
 
t
o
 
j
u
m
p
 
t
o
 
t
h
a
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
.
 
I
f
 
y
o
u
 
a
r
e
 
u
n
s
u
r
e
 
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
,
 
t
y
p
e
 
`
?
`
 
a
n
d
 
c
l
i
c
k
 
*
*
O
K
*
*
 
t
o
 
l
a
u
n
c
h
 
t
h
e
 
*
C
o
m
p
o
n
e
n
t
s
 
P
l
a
c
e
d
*
 
d
i
a
l
o
g
,
 
w
h
i
c
h
 
l
i
s
t
s
 
a
l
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
s
 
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
.
 
E
n
t
e
r
 
t
e
x
t
 
i
n
t
o
 
t
h
e
 
*
*
M
a
s
k
*
*
 
f
i
e
l
d
 
t
o
 
s
e
a
r
c
h
 
f
o
r
 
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
 
A
s
 
y
o
u
 
t
y
p
e
,
 
t
h
e
 
l
i
s
t
 
i
s
 
f
i
l
t
e
r
e
d
 
t
o
 
s
h
o
w
 
o
n
l
y
 
s
t
r
i
n
g
s
 
t
h
a
t
 
m
a
t
c
h
 
t
h
e
 
m
a
s
k
 
s
t
r
i
n
g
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
 
`
?
`
 
(
a
n
y
 
s
i
n
g
l
e
 
c
h
a
r
a
c
t
e
r
)
 
a
n
d
 
`
*
`
 
(
a
n
y
 
c
h
a
r
a
c
t
e
r
s
)
 
w
i
l
d
c
a
r
d
s
 
i
n
 
t
h
e
 
s
t
r
i
n
g
.
 
T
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
 
j
u
m
p
 
t
o
 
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
 
y
o
u
 
s
e
l
e
c
t
.
 
!
[
T
y
p
e
 
?
 
i
n
 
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
 
D
e
s
i
g
n
a
t
o
r
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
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
s
 
P
l
a
c
e
d
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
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
s
 
i
n
 
t
h
e
 
P
C
B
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
2
1
3
1
/
D
l
g
_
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
D
e
s
i
g
n
a
t
o
r
_
P
C
B
_
C
o
m
p
o
n
e
n
t
s
_
P
l
a
c
e
d
_
A
D
1
8
.
w
e
b
p
)

T
y
p
e
 
`
?
`
 
i
n
 
t
h
e
 
*
C
o
m
p
o
n
e
n
t
 
D
e
s
i
g
n
a
t
o
r
*
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
*
C
o
m
p
o
n
e
n
t
s
 
P
l
a
c
e
d
*
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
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
s
 
i
n
 
t
h
e
 
P
C
B
.
 
 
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
 
i
n
 
t
h
e
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
N
e
t
*
*
 
.
 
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
 
*
N
e
t
 
N
a
m
e
*
 
d
i
a
l
o
g
 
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
y
p
e
 
i
n
 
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
 
n
e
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
 
j
u
m
p
 
t
o
,
 
o
r
 
t
y
p
e
 
*
*
?
*
*
 
a
n
d
 
p
r
e
s
s
 
*
*
O
K
*
*
 
t
o
 
o
p
e
n
 
t
h
e
 
*
N
e
t
s
 
L
o
a
d
e
d
*
 
d
i
a
l
o
g
,
 
c
o
n
t
a
i
n
i
n
g
 
a
 
l
i
s
t
 
o
f
 
a
l
l
 
l
o
a
d
e
d
 
n
e
t
s
 
f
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
.
 
E
n
t
e
r
 
t
e
x
t
 
i
n
t
o
 
t
h
e
 
*
*
M
a
s
k
*
*
 
f
i
e
l
d
 
t
o
 
s
e
a
r
c
h
 
f
o
r
 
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
 
n
e
t
.
 
A
s
 
y
o
u
 
t
y
p
e
,
 
t
h
e
 
l
i
s
t
 
i
s
 
f
i
l
t
e
r
e
d
 
t
o
 
o
n
l
y
 
s
h
o
w
 
s
t
r
i
n
g
s
 
t
h
a
t
 
m
a
t
c
h
 
t
h
e
 
m
a
s
k
 
s
t
r
i
n
g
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
 
`
?
`
 
(
a
n
y
 
s
i
n
g
l
e
 
c
h
a
r
a
c
t
e
r
)
 
a
n
d
 
`
*
`
 
(
a
n
y
 
c
h
a
r
a
c
t
e
r
s
)
 
w
i
l
d
c
a
r
d
s
 
i
n
 
t
h
e
 
M
a
s
k
 
s
t
r
i
n
g
.
 
I
f
 
t
h
e
 
t
a
r
g
e
t
 
N
e
t
 
i
s
 
a
l
r
e
a
d
y
 
d
i
s
p
l
a
y
e
d
 
w
i
t
h
i
n
 
t
h
e
 
m
a
i
n
 
d
e
s
i
g
n
 
w
i
n
d
o
w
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
 
j
u
m
p
 
t
o
 
t
h
e
 
n
e
a
r
e
s
t
 
d
e
s
i
g
n
 
o
b
j
e
c
t
 
t
h
a
t
 
i
s
 
a
 
m
e
m
b
e
r
 
o
f
 
t
h
a
t
 
N
e
t
.
 
I
f
 
t
h
e
 
N
e
t
 
i
s
 
o
u
t
 
o
f
 
v
i
e
w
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
 
a
t
 
t
h
e
 
n
e
a
r
e
s
t
 
d
e
s
i
g
n
 
o
b
j
e
c
t
 
t
h
a
t
 
i
s
 
a
 
m
e
m
b
e
r
 
o
f
 
t
h
a
t
 
N
e
t
,
 
c
e
n
t
e
r
e
d
 
w
i
t
h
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
w
h
e
r
e
 
p
o
s
s
i
b
l
e
)
.
 
!
[
T
y
p
e
 
?
 
i
n
 
t
h
e
 
N
e
t
 
N
a
m
e
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
N
e
t
s
 
L
o
a
d
e
d
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
l
 
n
e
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
2
1
3
1
/
D
l
g
_
N
e
t
N
a
m
e
_
N
e
t
s
L
o
a
d
e
d
.
w
e
b
p
)
 
T
y
p
e
 
`
?
`
 
i
n
 
t
h
e
 
*
N
e
t
 
N
a
m
e
*
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
*
N
e
t
s
 
L
o
a
d
e
d
*
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
l
 
n
e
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
.
 
 
a
 
s
p
e
c
i
f
i
c
 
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
a
d
 
i
n
 
t
h
e
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
P
a
d
*
*
 
.
 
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
 
*
J
u
m
p
 
T
o
 
P
a
d
 
N
u
m
b
e
r
*
 
d
i
a
l
o
g
 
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
 
E
n
t
e
r
 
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
 
p
a
d
 
o
f
 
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
 
f
o
r
m
 
`
C
o
m
p
o
n
e
n
t
D
e
s
i
g
n
a
t
o
r
-
P
a
d
D
e
s
i
g
n
a
t
o
r
`
 
(
e
.
g
.
,
 
`
U
1
-
6
`
 
)
 
a
n
d
 
c
l
i
c
k
 
*
*
O
K
*
*
 
.
 
I
f
 
t
h
e
 
t
a
r
g
e
t
 
p
a
d
 
i
s
 
a
l
r
e
a
d
y
 
d
i
s
p
l
a
y
e
d
 
w
i
t
h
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
 
s
i
m
p
l
y
 
j
u
m
p
 
t
o
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
a
t
 
p
a
d
.
 
I
f
 
t
h
e
 
p
a
d
 
i
s
 
o
u
t
 
o
f
 
v
i
e
w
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
 
a
t
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
p
a
d
,
 
c
e
n
t
e
r
e
d
 
w
i
t
h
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
w
h
e
r
e
 
p
o
s
s
i
b
l
e
)
.
 
!
[
T
h
e
 
J
u
m
p
 
T
o
 
P
a
d
 
N
u
m
b
e
r
 
d
i
a
l
o
g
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
1
3
1
/
J
u
m
p
_
t
o
_
P
a
d
_
N
u
m
b
e
r
_
A
D
1
8
.
w
e
b
p
)

T
h
e
 
*
J
u
m
p
 
T
o
 
P
a
d
 
N
u
m
b
e
r
*
 
d
i
a
l
o
g
 
 
a
 
s
p
e
c
i
f
i
c
 
s
t
r
i
n
g
 
i
n
 
t
h
e
 
P
C
B
 
d
o
c
u
m
e
n
t
 
-
 
*
*
S
t
r
i
n
g
*
*
 
.
 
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
 
*
J
u
m
p
 
T
o
 
S
t
r
i
n
g
*
 
d
i
a
l
o
g
 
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
y
p
e
 
i
n
 
t
h
e
 
s
t
r
i
n
g
 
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
 
j
u
m
p
 
t
o
,
 
o
r
 
t
y
p
e
 
*
*
?
*
*
 
a
n
d
 
c
l
i
c
k
 
*
*
O
K
*
*
 
t
o
 
o
p
e
n
 
t
h
e
 
*
S
t
r
i
n
g
s
*
 
d
i
a
l
o
g
,
 
c
o
n
t
a
i
n
i
n
g
 
a
 
l
i
s
t
 
o
f
 
a
l
l
 
s
t
r
i
n
g
s
 
f
o
u
n
d
 
w
i
t
h
i
n
 
t
h
e
 
a
c
t
i
v
e
 
b
o
a
r
d
 
d
o
c
u
m
e
n
t
 
(
f
r
e
e
 
a
n
d
 
c
h
i
l
d
r
e
n
 
o
f
 
o
t
h
e
r
 
g
r
o
u
p
 
o
b
j
e
c
t
s
)
.
 
U
s
e
 
t
h
i
s
 
d
i
a
l
o
g
 
t
o
 
q
u
i
c
k
l
y
 
l
o
c
a
t
e
 
t
h
e
 
s
t
r
i
n
g
 
t
o
 
w
h
i
c
h
 
y
o
u
 
w
a
n
t
 
t
o
 
j
u
m
p
.
 
I
f
 
t
h
e
 
t
a
r
g
e
t
 
s
t
r
i
n
g
 
i
s
 
a
l
r
e
a
d
y
 
d
i
s
p
l
a
y
e
d
 
w
i
t
h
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
 
s
i
m
p
l
y
 
j
u
m
p
 
t
o
 
a
n
c
h
o
r
 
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
 
s
t
r
i
n
g
 
-
 
t
h
e
 
p
o
i
n
t
 
b
y
 
w
h
i
c
h
 
i
t
 
i
s
 
h
e
l
d
 
d
u
r
i
n
g
 
a
 
m
o
v
e
 
o
p
e
r
a
t
i
o
n
,
 
o
r
 
r
o
t
a
t
e
d
 
a
r
o
u
n
d
.
 
I
f
 
t
h
e
 
s
t
r
i
n
g
 
i
s
 
o
u
t
 
o
f
 
v
i
e
w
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
 
a
t
 
t
h
e
 
a
n
c
h
o
r
 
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
 
s
t
r
i
n
g
,
 
c
e
n
t
e
r
e
d
 
w
i
t
h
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
w
h
e
r
e
 
p
o
s
s
i
b
l
e
)
.
 
!
[
T
y
p
e
 
?
 
i
n
 
t
h
e
 
J
u
m
p
 
T
o
 
S
t
r
i
n
g
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
S
t
r
i
n
g
s
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
l
 
n
e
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
2
1
3
1
/
D
l
g
_
J
u
m
p
T
o
S
t
r
i
n
g
_
S
t
r
i
n
g
s
.
w
e
b
p
)

T
y
p
e
 
`
?
`
 
i
n
 
t
h
e
 
*
J
u
m
p
 
T
o
 
S
t
r
i
n
g
*
 
d
i
a
l
o
g
 
t
o
 
a
c
c
e
s
s
 
t
h
e
 
*
S
t
r
i
n
g
s
*
 
d
i
a
l
o
g
 
l
i
s
t
i
n
g
 
a
l
l
 
n
e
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
.
 
T
h
e
 
s
y
s
t
e
m
 
w
i
l
l
 
p
e
r
f
o
r
m
 
t
h
r
e
e
 
s
e
a
r
c
h
e
s
:
 
f
i
r
s
t
 
f
o
r
 
a
 
s
t
r
i
n
g
 
t
h
a
t
 
m
a
t
c
h
e
s
 
t
h
e
 
s
p
e
c
i
f
i
e
d
 
s
t
r
i
n
g
 
i
n
 
b
o
t
h
 
c
a
s
e
,
 
c
h
a
r
a
c
t
e
r
s
 
a
n
d
 
l
e
n
g
t
h
;
 
t
h
e
n
 
f
o
r
 
a
 
s
t
r
i
n
g
 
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
 
c
h
a
r
a
c
t
e
r
s
 
i
n
 
i
t
 
b
u
t
 
p
e
r
h
a
p
s
 
h
a
v
i
n
g
 
m
o
r
e
 
c
h
a
r
a
c
t
e
r
s
;
 
a
n
d
 
f
i
n
a
l
l
y
 
f
o
r
 
a
 
s
t
r
i
n
g
 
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
 
c
h
a
r
a
c
t
e
r
s
,
 
i
g
n
o
r
i
n
g
 
c
a
s
e
.
 
 
j
u
m
p
 
t
o
,
 
a
n
d
 
c
y
c
l
e
 
t
h
r
o
u
g
h
,
 
a
l
l
 
e
r
r
o
r
 
m
a
r
k
e
r
s
 
i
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
 
d
e
s
i
g
n
 
d
o
c
u
m
e
n
t
 
-
 
*
*
E
r
r
o
r
 
M
a
r
k
e
r
*
*
 
.
 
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
 
j
u
m
p
 
t
o
 
t
h
e
 
f
i
r
s
t
 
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
 
(
D
R
C
)
 
e
r
r
o
r
 
m
a
r
k
e
r
,
 
c
e
n
t
e
r
e
d
 
i
n
 
t
h
e
 
m
a
i
n
 
d
e
s
i
g
n
 
w
i
n
d
o
w
.
 
R
e
p
e
a
t
e
d
l
y
 
u
s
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
 
w
i
l
l
 
c
a
u
s
e
 
a
 
j
u
m
p
 
t
o
 
a
 
s
e
c
o
n
d
 
e
r
r
o
r
 
m
a
r
k
e
r
 
a
n
d
 
s
o
 
o
n
.
 
T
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
 
w
i
l
l
 
j
u
m
p
 
t
o
 
a
n
 
e
r
r
o
r
 
m
a
r
k
e
r
,
 
i
r
r
e
s
p
e
c
t
i
v
e
 
o
f
 
w
h
e
t
h
e
r
 
o
r
 
n
o
t
 
t
h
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
 
i
s
 
[
w
a
i
v
e
d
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
r
c
/
i
n
t
e
r
r
o
g
a
t
i
n
g
-
r
e
s
o
l
v
i
n
g
-
d
e
s
i
g
n
-
v
i
o
l
a
t
i
o
n
s
#
s
e
l
e
c
t
i
v
e
l
y
_
w
a
i
v
i
n
g
_
d
r
c
_
v
i
o
l
a
t
i
o
n
s
)
 
.
 
I
n
t
e
r
r
o
g
a
t
e
 
t
h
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
(
s
)
 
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
 
t
o
 
t
h
e
 
o
b
j
e
c
t
 
u
n
d
e
r
 
t
h
e
 
c
u
r
s
o
r
 
b
y
 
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
i
n
g
 
a
n
d
 
c
h
o
o
s
i
n
g
 
t
h
e
 
r
e
l
e
v
a
n
t
 
c
o
m
m
a
n
d
 
f
r
o
m
 
t
h
e
 
*
*
V
i
o
l
a
t
i
o
n
s
*
*
 
s
u
b
-
m
e
n
u
.
jump to, and cycle through, all selected design objects in the current document - **Selection** . After launching the command, the cursor will jump to the first selected object, zoomed and centered in the main design window. Repeatedly using the command will jump to a second selected object and so on, cycling through all selected objects in the current document. The command cycles through the selected objects in the order in which they were originally added to the selection.
a position in the current schematic or PCB document, whose coordinates have been previously stored in the indicated location marker - select the **Location Marks » n** command to jump to the position that has been stored in the indicated location marker using the **Set Location Marks » n** command. For a schematic document, a stored location is only available while the document remains open (active or not). If the document is closed and opened again, the location marker will be empty. For a PCB document, location markers are saved with the design, so that the user-defined positions contained within can still be accessed between design sessions.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.