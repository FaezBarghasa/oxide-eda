# Making an Existing Project Available in the Workspace

_Source: https://www.altium.com/documentation/altium-designer/making-existing-project-available-in-workspace_

The recommended and most powerful method to work with projects is to create a new project directly within the connected Workspace. If you have an existing project, you can bring it into your Workspace by making it available online and opting to enable formal version control. In each case, the project will be stored and managed through the Workspace’s native Version Control System (VCS). This gives you the full functionality for a project when working with it through Altium Designer. Having your project under full management of the Workspace's VCS is the only way to share that project with multiple people for editing through Altium Designer (provided they are members of the Workspace) and benefit from the platform's additional features such as History tracking and advanced project Sharing.
A local project that is not under version control or is under external version control can be registered with your Workspace using a methodology called
Simple Sync
. A mirror of your project is created in the Workspace and synchronized. Once local file changes are saved (or saved and committed to the external design repository), those changes are automatically synchronized with their mirrored project counterparts in the Workspace. Simple Sync allows you to enjoy the collaborative features available through the Altium 365 platform while keeping your original project right where it is. However, bear in mind that for a local design project (not under external VCS), that project can be edited by a single person only (the owner of that project – the one who made it available online to the Workspace).
To make an existing project (a local project or a project currently under external version control) available to the Workspace – either as a project mirrored ( *Simple Sync* ) in an Altium 365 Workspace or one under a Workspace's native Git Version Control, open the project as normal in Altium Designer, then right-click on its entry in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) and select **Make Project Available Online** from the context menu, giving access to the *Make Available Online* dialog. When using an Enterprise Server Workspace, the **Make Project Available on Server** command opens the *Make Available On Server* dialog.
When connected to a Workspace with one or more active process definitions for the Project Creations process theme, making an existing project available to the Workspace is performed by right-clicking the project entry in the
Projects
panel and selecting a command from the
Convert to Managed Project
sub-menu – learn more about
Process-based Project Converting
.
[![Make an existing local project available to the Workspace, essentially 'registering' it with the Workspace and creating a 'mirror' of it.](../../reference-pics/AD_MakeProjectAvailableOnline.webp?VersionId=WaZELE_RFeG_0a_xRkYOj4w5FW7_Nk5r)](../../reference-pics/AD_MakeProjectAvailableOnline.webp?VersionId=WaZELE_RFeG_0a_xRkYOj4w5FW7_Nk5r)
Make an existing local project available to the Workspace, essentially 'registering' it with the Workspace and creating a 'mirror' of it.
**Options and Controls of the Make Available Online Dialog**
**Project Name** – the name of the project in the Workspace. By default, the name will be that of the original project.
**Description** – enter the desired description of the project.
**Version Control** – check this option to add a local project to the Workspace's own built-in VCS (Git). If this option is unchecked, the project files will simply be stored in the Workspace for basic access and to enable sharing with others for viewing and commenting only – a less formal *Simple Sync* as it were. It is recommended to enable formal version control, as by doing so you will have access to the maximum functionality offered through, and by, the Workspace and the Altium 365 platform. This option is available only if the project is currently not under version control.
**Migrate to Altium 365 Versioned Storage** – enable this option to migrate a project that uses an external VCS to a project under full management of the Workspace's VCS. Such a project can then benefit from the Workspace's native VCS features. This option is available only if the project is currently under an external VCS.
**Advanced** – click to access an additional option.
 
 
*
*
F
o
l
d
e
r
*
*
 
–
 
t
h
i
s
 
f
i
e
l
d
 
i
s
 
u
s
e
d
 
t
o
 
s
p
e
c
i
f
y
 
w
h
e
r
e
 
t
h
e
 
f
o
l
d
e
r
 
f
o
r
 
t
h
e
 
p
r
o
j
e
c
t
 
b
e
i
n
g
 
m
i
g
r
a
t
e
d
 
–
 
w
i
t
h
i
n
 
t
h
e
 
W
o
r
k
s
p
a
c
e
'
s
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
 
–
 
i
s
 
t
o
 
b
e
 
c
r
e
a
t
e
d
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
 
p
a
t
h
 
f
o
r
 
n
e
w
 
p
r
o
j
e
c
t
s
 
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
 
o
n
 
t
h
e
 
*
*
A
d
m
i
n
 
–
 
S
e
t
t
i
n
g
s
 
–
 
P
r
o
j
e
c
t
s
*
*
 
p
a
g
e
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
e
'
s
 
b
r
o
w
s
e
r
 
i
n
t
e
r
f
a
c
e
 
(
b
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
 
w
i
l
l
 
b
e
 
`
P
r
o
j
e
c
t
s
\
<
P
r
o
j
e
c
t
N
a
m
e
>
`
 
)
.
 
C
l
i
c
k
 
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
3
9
2
9
/
S
o
u
r
c
e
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
7
s
T
P
d
V
M
W
i
5
l
S
q
o
g
P
U
V
H
o
u
8
Z
_
7
T
.
h
r
V
v
Z
)
 
!
[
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
 
t
o
 
m
o
v
e
]
(
d
a
t
a
:
i
m
a
g
e
/
g
i
f
;
b
a
s
e
6
4
,
R
0
l
G
O
D
l
h
A
Q
A
B
A
P
A
B
A
P
/
/
/
w
A
A
A
C
H
5
B
A
E
K
A
A
A
A
L
A
A
A
A
A
A
B
A
A
E
A
A
A
I
C
R
A
E
A
O
w
=
=
)
 
​
 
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
C
h
o
o
s
e
 
F
o
l
d
e
r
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
 
i
s
 
a
 
t
r
i
m
m
e
d
-
d
o
w
n
 
v
e
r
s
i
o
n
 
o
f
 
t
h
e
 
[
E
x
p
l
o
r
e
r
 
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
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
#
e
x
p
l
o
r
e
r
_
p
a
n
e
l
)
 
,
 
f
r
o
m
 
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
 
b
r
o
w
s
e
 
a
n
d
 
s
e
l
e
c
t
 
a
 
d
i
f
f
e
r
e
n
t
 
s
e
r
v
e
r
 
f
o
l
d
e
r
 
i
f
 
r
e
q
u
i
r
e
d
.
**Options and Controls of the Make Available On Server Dialog**
Project Name – the name of the project in the Workspace. By default, the name will be that of the original project.
Description – enter the desired description of the project.
Migrate to Altium Versioned Storage – enable this option to migrate a project that uses an external VCS to a project under full management of the Workspace's VCS. Such a project can then benefit from the Workspace's native VCS features. This option is available only if the project is currently under an external VCS.
Advanced – click to access additional options.
 
 
*
*
R
e
p
o
s
i
t
o
r
y
*
*
 
–
 
t
h
i
s
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
(
i
f
 
p
r
e
s
e
n
t
)
 
w
i
l
l
 
l
i
s
t
 
a
l
l
 
d
e
s
i
g
n
 
r
e
p
o
s
i
t
o
r
i
e
s
 
m
a
n
a
g
e
d
 
t
h
r
o
u
g
h
 
W
o
r
k
s
p
a
c
e
'
s
 
V
e
r
s
i
o
n
 
C
o
n
t
r
o
l
 
S
e
r
v
i
c
e
,
 
a
n
d
 
w
h
i
c
h
 
h
a
v
e
 
b
e
e
n
 
s
h
a
r
e
d
 
w
i
t
h
 
y
o
u
 
t
o
 
u
s
e
.
 
C
h
o
o
s
e
 
t
h
e
 
r
e
p
o
s
i
t
o
r
y
 
i
n
 
w
h
i
c
h
 
t
o
 
s
t
o
r
e
 
t
h
e
 
n
e
w
 
p
r
o
j
e
c
t
 
a
n
d
 
i
t
s
 
f
i
l
e
s
 
–
 
t
h
e
r
e
 
i
s
 
a
 
s
i
n
g
l
e
 
G
i
t
-
b
a
s
e
d
 
r
e
p
o
s
i
t
o
r
y
 
(
 
`
V
e
r
s
i
o
n
e
d
 
S
t
o
r
a
g
e
`
 
)
 
a
v
a
i
l
a
b
l
e
 
b
y
 
d
e
f
a
u
l
t
.
 
A
n
 
a
d
d
i
t
i
o
n
a
l
 
*
*
R
e
p
o
s
i
t
o
r
y
 
F
o
l
d
e
r
*
*
 
f
i
e
l
d
 
i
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
 
f
o
r
 
s
p
e
c
i
f
y
i
n
g
 
o
r
 
b
r
o
w
s
i
n
g
 
t
o
 
a
n
 
a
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
 
t
a
r
g
e
t
 
f
o
l
d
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
 
r
e
p
o
s
i
t
o
r
y
 
i
t
s
e
l
f
.
 
C
l
i
c
k
 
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
3
9
2
9
/
S
o
u
r
c
e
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
7
s
T
P
d
V
M
W
i
5
l
S
q
o
g
P
U
V
H
o
u
8
Z
_
7
T
.
h
r
V
v
Z
)
 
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
A
d
d
 
t
o
 
V
e
r
s
i
o
n
 
C
o
n
t
r
o
l
*
 
d
i
a
l
o
g
 
f
r
o
m
 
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
 
n
a
v
i
g
a
t
e
 
t
o
 
a
n
d
 
c
r
e
a
t
e
 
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
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
 
w
i
t
h
i
n
 
t
h
e
 
r
e
p
o
s
i
t
o
r
y
.
 
T
h
e
 
*
*
R
e
p
o
s
i
t
o
r
y
*
*
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
a
n
d
 
*
*
R
e
p
o
s
i
t
o
r
y
 
F
o
l
d
e
r
*
*
 
f
i
e
l
d
 
a
r
e
 
o
n
l
y
 
p
r
e
s
e
n
t
 
i
f
 
y
o
u
 
h
a
v
e
 
u
p
g
r
a
d
e
d
 
y
o
u
r
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
f
r
o
m
 
a
 
v
e
r
s
i
o
n
 
o
r
 
s
e
r
v
e
r
 
p
r
o
d
u
c
t
 
w
h
e
r
e
 
u
s
e
 
o
f
 
S
V
N
 
r
e
p
o
s
i
t
o
r
i
e
s
 
w
a
s
 
e
n
a
b
l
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
 
t
h
e
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
p
r
o
v
i
d
e
s
 
a
 
s
i
n
g
l
e
 
G
i
t
-
b
a
s
e
d
 
d
e
s
i
g
n
 
r
e
p
o
s
i
t
o
r
y
 
f
o
r
 
a
c
c
o
m
m
o
d
a
t
i
n
g
 
a
l
l
 
o
f
 
y
o
u
r
 
W
o
r
k
s
p
a
c
e
 
d
e
s
i
g
n
 
p
r
o
j
e
c
t
s
,
 
a
n
d
 
t
h
e
 
*
*
R
e
p
o
s
i
t
o
r
y
*
*
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
 
w
i
l
l
 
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
 
i
n
 
t
h
i
s
 
c
a
s
e
.
 
S
V
N
 
i
s
 
n
o
t
 
s
u
p
p
o
r
t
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
 
O
n
-
P
r
e
m
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
s
t
a
r
t
i
n
g
 
f
r
o
m
 
v
e
r
s
i
o
n
 
7
.
2
.
 
T
o
 
a
v
o
i
d
 
l
i
m
i
t
a
t
i
o
n
s
 
o
f
 
m
a
n
a
g
i
n
g
 
a
n
 
S
V
N
 
p
r
o
j
e
c
t
,
 
i
t
 
i
s
 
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
 
t
h
a
t
 
S
V
N
 
p
r
o
j
e
c
t
s
 
b
e
 
m
i
g
r
a
t
e
d
 
t
o
 
t
h
e
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
W
o
r
k
s
p
a
c
e
'
s
 
b
u
i
l
t
-
i
n
 
G
i
t
 
r
e
p
o
s
i
t
o
r
y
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
 
d
o
n
e
 
p
r
i
o
r
 
t
o
 
u
p
g
r
a
d
i
n
g
 
t
h
e
 
s
e
r
v
e
r
 
a
s
 
d
e
s
c
r
i
b
e
d
 
h
e
r
e
 
.
 
F
o
r
 
m
o
r
e
 
i
n
f
o
r
m
a
t
i
o
n
 
a
b
o
u
t
 
S
V
N
 
r
e
t
i
r
e
m
e
n
t
 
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
 
O
n
-
P
r
e
m
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
,
 
r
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
S
V
N
 
D
i
s
c
o
n
t
i
n
u
a
t
i
o
n
 
w
i
t
h
 
A
l
t
i
u
m
 
O
n
-
P
r
e
m
 
E
n
t
e
r
p
r
i
s
e
 
S
e
r
v
e
r
 
7
.
2
.
1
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
w
w
w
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
k
n
o
w
l
e
d
g
e
-
b
a
s
e
/
a
l
t
i
u
m
-
e
n
t
e
r
p
r
i
s
e
-
s
e
r
v
e
r
/
s
v
n
-
d
i
s
c
o
n
t
i
n
u
a
t
i
o
n
-
w
i
t
h
-
a
e
s
-
7
2
1
)
 
K
n
o
w
l
e
d
g
e
 
B
a
s
e
 
a
r
t
i
c
l
e
.
 
 
*
*
F
o
l
d
e
r
*
*
 
–
 
t
h
i
s
 
f
i
e
l
d
 
i
s
 
u
s
e
d
 
t
o
 
s
p
e
c
i
f
y
 
w
h
e
r
e
 
t
h
e
 
f
o
l
d
e
r
 
f
o
r
 
t
h
e
 
p
r
o
j
e
c
t
 
b
e
i
n
g
 
m
i
g
r
a
t
e
d
 
–
 
w
i
t
h
i
n
 
t
h
e
 
W
o
r
k
s
p
a
c
e
'
s
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
 
–
 
i
s
 
t
o
 
b
e
 
c
r
e
a
t
e
d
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
 
p
a
t
h
 
f
o
r
 
n
e
w
 
p
r
o
j
e
c
t
s
 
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
 
o
n
 
t
h
e
 
*
*
A
d
m
i
n
 
–
 
S
e
t
t
i
n
g
s
 
–
 
P
r
o
j
e
c
t
s
*
*
 
p
a
g
e
 
o
f
 
t
h
e
 
W
o
r
k
s
p
a
c
e
'
s
 
b
r
o
w
s
e
r
 
i
n
t
e
r
f
a
c
e
 
(
b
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
 
w
i
l
l
 
b
e
 
`
P
r
o
j
e
c
t
s
\
<
P
r
o
j
e
c
t
N
a
m
e
>
`
 
)
.
 
C
l
i
c
k
 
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
3
9
2
9
/
S
o
u
r
c
e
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
7
s
T
P
d
V
M
W
i
5
l
S
q
o
g
P
U
V
H
o
u
8
Z
_
7
T
.
h
r
V
v
Z
)
 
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
C
h
o
o
s
e
 
F
o
l
d
e
r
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
 
i
s
 
a
 
t
r
i
m
m
e
d
-
d
o
w
n
 
v
e
r
s
i
o
n
 
o
f
 
t
h
e
 
[
E
x
p
l
o
r
e
r
 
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
c
o
n
n
e
c
t
e
d
-
w
o
r
k
s
p
a
c
e
#
e
x
p
l
o
r
e
r
_
p
a
n
e
l
)
 
,
 
f
r
o
m
 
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
 
b
r
o
w
s
e
 
a
n
d
 
s
e
l
e
c
t
 
a
 
d
i
f
f
e
r
e
n
t
 
W
o
r
k
s
p
a
c
e
 
f
o
l
d
e
r
 
i
f
 
r
e
q
u
i
r
e
d
.
Use the *Make Available Online* dialog to change the project **Name** and add a **Description** . By default, the name will be that of the original project.
Check the **Version Control** option to add the project under the Workspace's own built-in VCS (Git). When this option is unchecked (an Altium 365 Workspace option only), the project files will simply be stored in the Workspace for basic access and to enable sharing with others for viewing and commenting only – the [Simple Sync arrangement](/documentation/altium-designer/simple-sync) . It is recommended to enable version control, as by doing so you will have access to the maximum functionality offered through, and by, the Workspace and the Altium 365 platform. Note that ability to mirror a project in a Workspace (Simple Sync) is available only when connected to an Altium 365 Workspace.
If the local project is already under version control (an external design repository), the **Migrate to Altium 365 Versioned Storage** option will be available in the *Make Available Online* dialog. Learn more about Moving from External VCS to Workspace Native VCS .
**Project Sharing in an Altium 365 Workspace:**
If the **Version Control** option is disabled – thereby using the informal *Simple Sync* feature for a local project (that is not under external VCS) – the design project can be edited by a single person only (the owner of that project, who is the one that made it available in the Workspace). The strength of Simple Sync comes when you do not want anyone else editing your design, but where you do want to take advantage of Altium 365's Global Sharing paradigm and be able to share that design with multiple other people for viewing and commenting.
When the **Version Control** option is enabled – through the use of the Workspace's `Versioned Storage` Git-based design repository – then multiple people can be shared the project for editing, or for viewing and commenting.
Click the dialog's **Advanced** link to expose the **Folder** field. This field is used to specify where the folder for the mirrored project – within the Workspace's folder structure – is to be created. The default path for new projects is specified on the **Admin – Settings – Projects** page of the Workspace's browser interface (by default, this will be `Projects\<ProjectName>` ). Click the ![](../../reference-pics/ADWMP_dotdotdotbutton.webp?VersionId=Yun7suBE2wEvWDOcNrHmZ7RYrPWdJEN7) button to browse and select a different Workspace folder, if required.
With the properties for the project transition defined as required in the *Make Available Online* dialog, click **OK** . For a project that is not under external version control and when made available online (in an Altium 365 Workspace, the **Version Control** option was checked), the project and files will be committed and pushed to the Workspace's `Versioned Storage` design repository. The [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) will then reflect the fully synchronized state that exists between the Workspace design repository and the local (working copy) repository, as indicated by the associated ![](../../reference-pics/vcs_normal.webp?VersionId=yS9PvYeCSQb.4J18iB1zIazaOZOYEuLx) icons. The project becomes a true Workspace project – not just 'registered' in the Workspace, but actually committed and under the Workspace's version control. Any changes made to the design must be saved (committed/pushed) back to the repository in the Workspace.
[![](../../reference-pics/ADWMP_MakeAvailableOnline_Result_FormalVCS_AD21.webp?VersionId=FR7H7pZu7G_OpZE9_f856KwHIAMe6DWg)](../../reference-pics/ADWMP_MakeAvailableOnline_Result_FormalVCS_AD21.webp?VersionId=FR7H7pZu7G_OpZE9_f856KwHIAMe6DWg)
The project made available in the Workspace will initially be shared for Read/Write access with the designer who created it (Owner), and all Administrators for the Workspace. For more information on configuring project access permissions, see [Sharing a Design](/documentation/altium-designer/sharing-design) .
The project made available in the Workspace will subsequently be available from the **Projects** page of the Workspace's browser interface.
When making a project under external VCS available to a connected Workspace, automatically created links to external VCS repositories are hidden on the [Data Management – Design Repositories page](/documentation/altium-designer/preferences/data-management#design_repositories) of the *Preferences* dialog.
This feature is in Open Beta and available when the `VCS.HideProjectExternalRepositoriesLinks` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Limitations when using an Existing External Version Control Repository
As mentioned previously, your local designs may already be tracked under an existing, external version control system (Git, SVN, EPDM, etc.). When using an Altium 365 Workspace, you can continue using this setup as before and simply make the designs available to your Workspace by registering them with that Workspace – using the **Make Project Available Online** feature.
In this mode, every time you make changes to a design and commit those changes to your external VCS repository, that design data will be mirrored to the Workspace in the background, and all needed processing will be performed as usual – preview, where used, etc. There are some limitations to be aware of, however:
Creation of a new design project still has to follow the previous flow, i.e. it is manually created in the external VCS system. The project is then registered and mirrored to the Workspace using the Make Project Available Online feature.
If design changes are made but the commit/push is performed by external tools rather than through Altium Designer, then those changes will not appear for the mirrored project in the Workspace. This is corrected when the project is next reopened in Altium Designer, which automatically synchronizes the local project with the mirrored Workspace version. If the changes were made by another user, then the reopened project file(s) will show as Out Of Date ( ![](../../reference-pics/vcs_outofdate.webp?VersionId=OcQkKUePNsC2w10dZO26SGX7x7NDRqoi) ) and can be corrected using the version control Update command.
Opening of the project by a second person will require access to that external VCS repository.
Rights management will have to be set up/maintained in two places – in the Workspace and in the master source (the external Git/SVN/etc VCS repository).
Some features delivered through the Altium 365 platform work only by having a project under the Workspace's native version control system. By keeping your project under an external version control system such features, as they become available to the platform, will not be available to you. You can move from using your external VCS to the Workspace's native VCS – see the following section for the procedure to achieve this.
## Working with GitHub
Using the [GitHub platform](https://github.com) as an external version control system (VCS) is a popular way to host and share design projects, and Git repositories are supported by Altium Designer. As described above for an Altium 365 Workspace, the existing external VCS arrangement can be synchronized with (mirrored to) the Workspace, which allows you to benefit from its advanced data management and collaboration features.
How you normally work with GitHub itself will vary depending on company practices or simply the Git tools you have at hand. In general, however, a design project is created in a local Git repository and then Pushed to a GitHub (remote) repository, or an existing project is Cloned to a local repository from GitHub. Once in the local Git repository, the project can be opened in Altium Designer for editing – the software will recognize and use the local/remote GitHub repositories.
If the Git-based project is mirrored to an Altium 365 Workspace ( **Make Project Available Online** ), the project can be managed and worked within Altium Designer like any other project stored in the Workspace. In this arrangement, the Workspace still provides all the advantages of its project management system and also transparently communicates with GitHub to perform the major VCS actions – commit, push, pull, etc. Altium Designer will request your GitHub login credentials and retain these for subsequent GitHub interaction.
Note that Altium Designer is not able to connect with GitHub automatically if the GitHub account has been configured for
two-factor authentication
.
### GitHub Protocols
While there is a range of data transfer [protocols](https://git-scm.com/book/en/v2/Git-on-the-Server-The-Protocols) offered by the Git VCS, Altium Designer currently supports the **HTTP/HTTPS** protocol only for connections between a local Git repository and its remote master repository. In practice, the applied protocol is set by the URL prefix specified for the remote repository connection – `https://<remote repository>` , `ssh://<remote repository>` , `git://<remote repository>` , and so on.
GitHub supports both the SSH and HTTPS protocols and recommends using HTTPS URLs for connections.
► See [Which remote URL should I use?](https://help.github.com/en/github/using-git/which-remote-url-should-i-use) on GitHub for more information.
The HTTPS protocol offers the advantage of a secure connection that is simple to use and implement, whereas SSH is more complex to deal with – due to the need for public keys, and firewall/proxy port requirements – is arguably less secure, and does not provide the convenience of SSO (single sign-on) authentication.
Similarly, the GIT connection protocol is not recommended (or supported here) due to its lack of authentication and setup complexity.
If your external VCS system is bound to a protocol other than HTTPS, such as a GitHub SSH connection, this will be preset in a repository that has been cloned from the remote. As this protocol is incompatible with Altium Designer, an error will be thrown when attempting to integrate the project with an Altium Workspace. For the SSH connection, you will be offered to try to have that repository updated to use the supported HTTPS connection protocol instead (provided the repository itself supports this protocol). If you are unsure of the remote URL protocol that is used for a local Git repository, this can be checked using the `git remote – v` command.
[![Use the Git Bash command line interface to check a repository's remote URL setting.](../../reference-pics/Git_RemoteCheck.webp?VersionId=6dc8WQaxh8Ye7ynT4_Lrn9idYYKB3ejA)](../../reference-pics/Git_RemoteCheck.webp?VersionId=6dc8WQaxh8Ye7ynT4_Lrn9idYYKB3ejA) Use the Git Bash command line interface to check a repository's remote URL setting.
The repository can be reconfigured for a different URL, such as the HTTPS protocol to enable compatibility with Altium Designer, by using the `git remote set-url <name> <URL>` command, where the URL's prefix specifies the protocol type.
[![Changing the remote repository connection URL protocol and then confirming with the remote command.](../../reference-pics/Git_SetURL.webp?VersionId=F645auNTKfBRMgP4RFd3qq084Mk0mgmD)](../../reference-pics/Git_SetURL.webp?VersionId=F645auNTKfBRMgP4RFd3qq084Mk0mgmD) Changing the remote repository connection URL protocol and then confirming with the remote command.
## Moving from External VCS to Workspace Native VCS
When connected to an Altium 365 Workspace, Altium Designer also offers the ability to faithfully *migrate* projects that use an external VCS system to a fully-managed Workspace project that hosts the design files in its own Git repository. The converted design project, which will retain the previous history of VCS commits, can then benefit from the Workspace's native VCS-enabled features, such [advanced project sharing](/documentation/altium-designer/sharing-design) , single authentication, and the [event-based History timeline](/documentation/altium-designer/project-history) .
The project VCS migration feature supports both Git and SVN external version control systems and is available when making a local file-based project available online, or when promoting a mirrored (synchronized only) project to one under the Workspace's own Git VCS.
To simply migrate a project that is stored under external version control, right-click on the project name in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) and choose the **Make Project Available Online** option from the context menu, or select **Project » Make Available Online** from the main menu. In the following *Make Available Online* dialog, check the **Migrate to Altium 365 Versioned Storage** option and confirm the operation ( **OK** ).
The enabled **Migrate to Altium 365 Versioned Storage** option effectively causes the external VCS repository to be replaced with the Workspace Git repository, converts the project to one stored and managed in the Altium 365 Workspace, and where possible, brings across the version commit history from the external VCS. Note that If the migrate option is left unchecked, the project is mirrored to the Workspace (the [Simple Sync](/documentation/altium-designer/simple-sync) arrangement) while maintaining the external repository as its VCS storage.
VCS migration is also available when Altium Designer is connected to an Enterprise Server Workspace. In this case, the
Migrate to Altium Versioned Storage
option is available in the
Make Available On Server
dialog. Note that If the migrate option is left unchecked, the project's external repository is maintained as its VCS storage (the
Simple Sync
arrangement is not supported for an Enterprise Server Workspace).
[![To port a local VCS project to a fully managed VCS project in your Altium 365 Workspace check the VCS migrate option when making it available online.](../../reference-pics/AD_MigrateExtVCSProject.webp?VersionId=OmX1YHvTDSj9Qjz64nwfzouQuvlVfOGe)](../../reference-pics/AD_MigrateExtVCSProject.webp?VersionId=OmX1YHvTDSj9Qjz64nwfzouQuvlVfOGe) To port a local VCS project to a fully managed VCS project in your Altium 365 Workspace check the VCS migrate option when making it available online.
The *Migrate Project* dialog will open and warn you that the project is going to be migrated under full management of the Workspace's VCS. Click the **Browse** button to select a folder on your hard drive where a new (git-based) local project repository will be created. Click the **Migrate** button to proceed with the migration.
![The Migrate Project dialog](../../reference-pics/MigrateProjectDlg_AD21_7.webp?VersionId=A.aSk1QsZE0yBFgb9UY4dPHmNwkV606q)
The *Migrate Project* dialog
After following the prompts, which includes making a final VCS commit, the project is now under version control in the Workspace Git repository. The external VCS commit history and its comment/messages are ported to the new Workspace VCS project, which can be accessed in the Altium Designer [History view](/documentation/altium-designer/project-history) – right-click on the project name in the *Projects* panel and select the **History & Version Control » Show Project History** command.
[![When migrated, the project's external VCS commit history (shown on the left) is transferred to the Altium Designer History view (right).](../../reference-pics/AD_MigrateExtVCSProjectHistory.webp?VersionId=L9wmydBO31uBcAa6EuOVaYy.nAmTK0vP)](../../reference-pics/AD_MigrateExtVCSProjectHistory.webp?VersionId=L9wmydBO31uBcAa6EuOVaYy.nAmTK0vP) When migrated, the project's external VCS commit history (shown on the left) is transferred to the Altium Designer History view (right).
Note that the first time you open Project History after the migration process you may see that data is being calculated for all included commits. The Workspace needs some time to process these commits and also the differences between them.
If the external VCS project is already managed in the Altium 365 Workspace as a [mirrored project](/documentation/altium-designer/simple-sync) (synchronized local-server files), its VCS files can be migrated to the server's native Git repository using the **Migrate to Altium Versioned Storage** command, which is available from the [Project History view](/documentation/altium-designer/project-history) , the [Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#general) or the [Projects panel's](/documentation/altium-designer/managing-project-documents#projects_panel) **History & Version Control** right-click context menu.
[![A VCS project that has been synchronized with (mirrored to) your Workspace is migrated using the Migrate Project to Altium Version Control option.](../../reference-pics/AD_MigrateExtVCSMirroredProject.webp?VersionId=.6V5uw33FPB7cUE5a.cIY30Jsg7WWX8i)](../../reference-pics/AD_MigrateExtVCSMirroredProject.webp?VersionId=.6V5uw33FPB7cUE5a.cIY30Jsg7WWX8i) A VCS project that has been synchronized with (mirrored to) your Workspace is migrated using the **Migrate Project to Altium Version Control** option.
The migration performance is fastest when the source external VCS is Git-based – the process is simpler because the Altium 365 Workspace VCS is also Git-based. For SVN however, the migration can take some time depending on the size of the repository and the number of commits it contains.
**VCS Migration limitations**
Git
 
 
G
i
t
 
r
e
p
o
s
i
t
o
r
i
e
s
 
t
h
a
t
 
c
o
n
t
a
i
n
 
m
u
l
t
i
p
l
e
 
P
C
B
 
p
r
o
j
e
c
t
s
 
a
r
e
 
s
u
p
p
o
r
t
e
d
 
w
h
e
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
 
t
o
 
a
n
 
A
l
t
i
u
m
 
3
6
5
 
W
o
r
k
s
p
a
c
e
.
 
A
f
t
e
r
 
c
l
i
c
k
i
n
g
 
O
K
 
i
n
 
t
h
e
 
M
a
k
e
 
A
v
a
i
l
a
b
l
e
 
O
n
l
i
n
e
 
d
i
a
l
o
g
,
 
y
o
u
 
w
i
l
l
 
b
e
 
p
r
o
m
p
t
e
d
 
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
 
f
i
l
e
s
 
t
o
 
m
i
g
r
a
t
e
.
 
 
T
h
e
 
p
r
o
j
e
c
t
 
f
i
l
e
 
(
 
*
.
P
r
j
P
c
b
 
)
 
s
h
o
u
l
d
 
b
e
 
l
o
c
a
t
e
d
 
i
n
 
t
h
e
 
G
i
t
 
r
e
p
o
s
i
t
o
r
y
'
s
 
r
o
o
t
 
f
o
l
d
e
r
.
SVN
 
 
T
h
e
 
b
a
s
i
c
 
S
V
N
 
F
i
l
e
 
p
r
o
t
o
c
o
l
 
i
s
 
n
o
t
 
s
u
p
p
o
r
t
e
d
.
 
 
I
f
 
y
o
u
r
 
S
V
N
 
r
e
p
o
s
i
t
o
r
y
 
c
o
n
t
a
i
n
s
 
m
u
l
t
i
p
l
e
 
p
r
o
j
e
c
t
s
,
 
t
h
e
 
m
i
g
r
a
t
i
o
n
 
p
r
o
c
e
s
s
 
w
i
l
l
 
c
r
e
a
t
e
 
n
e
w
 
l
o
c
a
l
 
f
o
l
d
e
r
s
 
i
n
 
a
d
d
i
t
i
o
n
 
t
o
 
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
 
S
V
N
 
w
o
r
k
i
n
g
 
c
o
p
y
.
 
T
h
i
s
 
i
s
 
b
e
c
a
u
s
e
 
t
h
e
 
A
l
t
i
u
m
 
3
6
5
 
W
o
r
k
s
p
a
c
e
 
s
t
o
r
a
g
e
 
i
s
 
G
i
t
-
b
a
s
e
d
,
 
a
n
d
 
a
 
G
i
t
 
r
e
p
o
s
i
t
o
r
y
 
c
a
n
n
o
t
 
b
e
 
s
t
o
r
e
d
 
i
n
s
i
d
e
 
t
h
e
 
S
V
N
 
w
o
r
k
i
n
g
 
c
o
p
y
.
 
 
C
o
m
m
i
t
s
 
t
h
a
t
 
i
n
c
l
u
d
e
 
a
n
 
e
x
t
e
r
n
a
l
 
f
i
l
e
 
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
 
p
r
o
j
e
c
t
 
f
o
l
d
e
r
 
m
a
y
 
n
o
t
 
b
e
 
s
h
o
w
n
,
 
s
i
n
c
e
 
t
h
e
 
m
i
g
r
a
t
i
o
n
 
p
r
o
c
e
s
s
 
r
e
c
o
g
n
i
z
e
s
 
c
o
m
m
i
t
s
 
t
o
 
t
h
e
 
p
r
o
j
e
c
t
 
f
o
l
d
e
r
 
o
n
l
y
.
After successful migration of an external VCS project to the Altium 365 Workspace, the link to the external repository is removed automatically. This feature has been implemented in Altium Designer 23.0. If the project has been made available in the Altium 365 Workspace using a previous version of Altium Designer, an entry for the repository can appear on the
Data Management - Design Repositories page
of the
Preferences
dialog. If you are an administrator of the Workspace, and the repository has no reference to a Workspace project, the repository can be removed from the Workspace by selecting its entry and clicking the
Remove
button. Note that if a project has been soft deleted (moved to Trash), it must be deleted permanently so the repository referencing it can be removed. The Workspace's
Versioned Storage
repository cannot be removed.
### Collaboration after Migration
When a Workspace team member has migrated a project to Altium Versioned Storage, they need to ensure that other project collaborators connect to the team Workspace and then update their local (working) project copies. The latter is indicated in the Projects panel by the icon (Out of Date) associated with the project file and actioned by the Project » History & Version Control » Update Whole Project command.
Once the migrated project has been updated, Altium Designer will offer to update the links to the new repository by rebuilding the project's local working folder. Choose the recommended option in the Fix version control link dialog to finish the local project update.
[![](../../reference-pics/AD_MigrateExtVCSFixVCSLinks.webp?VersionId=2Q_MQDpB0wnyHy1z7GHUhJtd99iX2FbL)](../../reference-pics/AD_MigrateExtVCSFixVCSLinks.webp?VersionId=2Q_MQDpB0wnyHy1z7GHUhJtd99iX2FbL)
Note that if a project collaborator does not connect to the team Workspace and then commits VCS design changes, these will continue to be registered with the external repository and therefore out of sync with the migrated Workspace VCS project.
During migration, Altium Designer executes a commit to the original repository to set a notification mark so it can be recognized as having been migrated by other team members' instances of Altium Designer.
[![](../../reference-pics/AD_MigrateExtVCSProjectNotification.webp?VersionId=sG6nMeStdHOdjiDEfwWa6m60GA_3Q6VI)](../../reference-pics/AD_MigrateExtVCSProjectNotification.webp?VersionId=sG6nMeStdHOdjiDEfwWa6m60GA_3Q6VI)
**Manually migrating a project from External VCS to Workspace VCS**
In some cases, it may be desirable to manually migrate a project that uses an external VCS repository to one that is fully managed on an Altium Workspace and its native Git VCS repository. This can be done by creating a snapshot of your project, which disconnects it from external VCS and from the Workspace (if already made available there), and then making it available to the Workspace again, but under the Workspace's VCS – starting afresh as it were. To do so, follow the procedure below:
1. Disconnect (remove) your project from the external version control system. This can be performed from your external interface tool to your current VCS, or through Altium Designer. In the case of the latter, while there are commands to remove the project from version control in both the Projects panel and the Storage Manager panel , the cleanest way is to use the Project Packager . Using the Project Packager will create a snapshot of your project, without the baggage of version control and, if you have previously made the project available to the Workspace, it will strip the links to the project in the Workspace. If you have already made the project available to the Workspace, you'll want to unlink it as part of the packaging process. To do so, in the **Managed Projects** region on the **Zip File Options** page of the *Project Packager* wizard, make sure to enable the option to **Unlink project from the server during packaging** . This will ensure the link information to the mirrored project in the Workspace – which resides within the project file ( `*.PrjPcb` ) – is removed as part of the packaging process.
1. Unpack your 'cleaned' project from the Zip archive created by the Project Packager .
2. Open the project in Altium Designer – notice that it is neither managed (if it was previously) nor under version control. It is therefore a clean, unmanaged project.
3. This next step is only if you had previously made the project available to the Workspace. The packaging process unlinked the project, but the mirrored project in the Workspace still remains untouched. You should delete the server-side project first. Access the Workspace's browser interface (through the Altium 365 Platform Interface). From the Projects page, click to select the project to be deleted, then click the control and choose the Delete command from the context menu. Should you wish to keep the older version of the project in the Workspace, you should either rename it, or rename the fresh instance of the project when making it available online – whichever best suits your requirements.
1. Now make the project available online again to the Workspace. To do this, right-click on its entry in the Projects panel and select Make Project Available Online from the context menu, giving access to the Make Available Online dialog. Make sure you enable the Enable Formal Version Control option, as this is what adds the project under the Workspace's own built-in VCS (Git). As an alternative to the above step, the unpacked project snapshot (see step 2, above) can be directly uploaded to the Workspace using the [New – Upload Project option](/documentation/altium-365/workspace-projects#uploading-an-existing-unmanaged-project) available in the **Projects** view of the [Workspace browser interface](/documentation/altium-365/exploring-browser-based-interface) . The resulting created project, available for opening in Altium Designer, is fully managed by the Workspace and its native VCS repository.
Note that the project essentially starts its history afresh – no previous version history is kept. By using the
Project Packager
, and taking a snapshot of your design at that point rather than removing the project from version control, you will retain the history of the previous VCS-linked project up to that point in time.
## Moving from the Workspace's SVN to the Workspace's Git
SVN is not supported in the Altium On-Prem Enterprise Server starting from version 7.2. To avoid limitations of managing an SVN project, it is recommended that SVN projects be migrated to the Enterprise Server Workspace's built-in Git repository. This can be done prior to upgrading the server as described below.
For more information about SVN retirement in the Altium On-Prem Enterprise Server, refer to the [SVN Discontinuation with Altium On-Prem Enterprise Server 7.2.1](https://www.altium.com/documentation/knowledge-base/altium-enterprise-server/svn-discontinuation-with-aes-721) Knowledge Base article.
When Altium Designer is connected to an Enterprise Server Workspace and a design project is stored in an SVN repository managed through the Workspace's [Version Control Service](/documentation/enterprise-server/local-version-control-service) , you can migrate this project from the SVN repository to the Workspace's built-in Git repository ( `Versioned Storage` ). To do this, right-click its entry in the *Projects* panel and select the **History & Version Control » Migrate Project to Altium Versioned Storage** command from the context menu. Alternatively, click the **Migrate to Server Versioned Storage** button in the *Project Options* dialog.
[![](../../reference-pics/Pnl_Projects_Dlg_ProjectOptions_MigrateFromSVNtoGit_AD23_9.webp?VersionId=HUkgHx.n1C7nt2OyG7CK22xUypmVtItq)](../../reference-pics/Pnl_Projects_Dlg_ProjectOptions_MigrateFromSVNtoGit_AD23_9.webp?VersionId=HUkgHx.n1C7nt2OyG7CK22xUypmVtItq)
After following the prompts, which include making a final VCS commit, the project will be migrated to the version control of the Workspace Git repository.
## Controlling Project Synchronization
Once a local project has been made available to a Workspace, controls over its online availability and synchronization are provided through the [General tab](/documentation/altium-designer/accessing-defining-managing-project-options#general) of the *Project Options* dialog.
[![Options and controls relating to having made the project available online are presented on the General tab of the Project Options dialog.](../../reference-pics/AD-Dlg_ProjectOptionsGeneral.webp?VersionId=odz4yaeg6Z7fJAQ9kagYyAyQDKStOWYy)](../../reference-pics/AD-Dlg_ProjectOptionsGeneral.webp?VersionId=odz4yaeg6Z7fJAQ9kagYyAyQDKStOWYy)
Options and controls relating to having made the project available online are presented on the **General** tab of the *Project Options* dialog.
Use the option available in the **General** region of the tab to make changes to the project description. This affects the project within the Workspace only.
In the **Online Availability and Synchronization** region of the tab, the **Version Control** option reflects the current style of online availability:
*Option Enabled* – the project (and its source files) are stored under the Workspace's own native VCS (Git). This is the recommended approach, as by doing so you will have access to the maximum functionality offered through, and by, the Workspace and the Altium 365 platform.
*Option Disabled* – the project files are stored in the Workspace for basic access and to enable sharing with others for viewing and commenting only – the *Simple Sync* arrangement (for an Altium 365 Workspace only).
Use the option to change between these two as desired.
This option is not available if the project is stored under an external VCS repository.
Should you wish to stop the synchronization between your local project and the incarnation of it that was made available in the Workspace, click the ![](../../reference-pics/ADWMP_GeneralTabProjectOptionsDialog-turnoffsynchronizationbutton.webp?VersionId=3iKOi0.BP97zV7jTSYuiE_JxD3V_pJpQ) button. The *Turn off project synchronization* window will appear. Click on the **Unlink** option, then click **OK** back in the *Project Options* dialog. The local project will no longer be associated with the project in the Workspace.
This is reflected in the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) after saving the local project, by the project being presented under the active Project Group ( `*.DsnWrk` ), rather than as an entry under the active Workspace. A save is required since the links to the project in the Workspace are removed from the project file.
The project in the Workspace remains untouched – it is not removed by this action.
[![You can sever the connection between your local project and the incarnation of it made available in the Workspace.](../../reference-pics/Ad-Dlg_ProjectOptions-UnSync.webp?VersionId=dQADQr8aYTao57hVVLNM7SzQNv1oHfYW)](../../reference-pics/Ad-Dlg_ProjectOptions-UnSync.webp?VersionId=dQADQr8aYTao57hVVLNM7SzQNv1oHfYW) You can sever the connection between your local project and the incarnation of it made available in the Workspace.
You can always make the local project available online again, as a mirrored or full VCS project ( **Version Control** ). When connected to an Altium 365 Workspace, the **General** tab of the *Project Options* dialog will present the ![](../../reference-pics/ADWMP_GeneralTabProjectOptionsDialog-makeprojectavailableonlinebutton.webp?VersionId=gi2OGT0PxL4dscDspfwqQsNs_i.sjLcN) button, with which to access the *Make Available Online* dialog.
If you are making a local project available online again after having turned off synchronization, you may need to change the project name. Since turning off synchronization does not remove the project in the Workspace, this project, with the same name and folder location, may still exist. If you need to have the same project name, then the previous project instance in the Workspace can always be removed.
[![A local project can also be made available online – in the Workspace – from the General tab of the Project Options dialog.](../../reference-pics/AD-Dlg_ProjectOptionsMakeAvailableOnline.webp?VersionId=Oi4PjI7u98T3t9uv2SR7qOkhvY_tLnqk)](../../reference-pics/AD-Dlg_ProjectOptionsMakeAvailableOnline.webp?VersionId=Oi4PjI7u98T3t9uv2SR7qOkhvY_tLnqk) A local project can also be made available online – in the Workspace – from the **General** tab of the *Project Options* dialog.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.