# Working with the Project Packager

_Source: https://www.altium.com/documentation/altium-designer/project-packager_

An Altium Designer project can include many and varied files - source files, libraries, reports, data sheets, manufacturing files, etc. The *Project Packager* simplifies the task of managing this large fileset. Guided by the settings you define over its pages, the wizard gathers and packages the project into a portable ZIP file.
The interface to the Project Packager - the *Project Packager Wizard* dialog - wizard-based packager archives a complete Altium Designer project, tree of projects, or a project group (and its constituent projects) to a nominated location as a single time-stamped zip file. The *Project Packager Wizard* is useful when your project must be moved from one site to another, backing up your project for secure storage, packaging a complete project tree (ideal for Multi-board projects), or packaging a complete project group.
[![Use the Project Packager to transfer an entire project (or tree of projects) and its linked documents to a timestamped zip file.](../../reference-pics/AD-Wiz_ProjectPackager.webp)](../../reference-pics/AD-Wiz_ProjectPackager.webp)
Use the Project Packager to transfer an entire project (or tree of projects) and its linked documents to a timestamped zip file.
The *Project Packager* supports:
Any situation where your project must be moved, for example, moving it from one site to another, or backing up your project for secure storage.
Packaging a complete Altium Designer project group - ideal for designers that include all the board designs destined for a company product in a single workspace.
Managing where the archive is to be stored.
Managing how directory paths are handled during packaging.
Managing whether any generated, system or external files are included.
Managing which of a project's linked documents are included in the final archive.
Managing how files outside the project folder are handled during packaging.
Including/excluding Generated files, such as reports, in the project package.
Including/excluding History files (created by Altium Designer's built-in file history/restore system).
While using the *Project Packager Wizard* , the settings allow you to manage how directory paths are handled during packaging, manage how files outside the project folder are handled during packaging, include/exclude generated files such as reports in the project package, and include/exclude history files (created by the built-in file history/restore system).
## Accessing the Project Packager Wizard
The Wizard is launched using one of the following methods:
Select Project » Project Packager from the main menus.
Right-click on a project in the Projects panel then select Project Packager .
### Wizard Navigation
Click Cancel to cancel the project packaging and close the Project Packager Wizard .
Click Back to navigate to the previous screen.
Click Next to navigate to the next screen.
Clicking
Next
on the
Select Files to Include
page will start the package process and create the output file.
Click Finish to close the Project Packager Wizard after packaging is complete.
## Select Projects to Include
[![](../../reference-pics/Project_Packager1.webp)](../../reference-pics/Project_Packager1.webp)
Use the **Select Projects to Include** page to select the projects to be included in the package. Options include:
Package focused project (<Project name>) - use the currently focused project.
Package focused project tree, starting from the focused project (<Project name>) - use the currently focused project tree.
Package project group - use the current project group.
This option can only be used when all projects in the current project group are located on the same drive.
## Zip File Options
[![](../../reference-pics/ZipFileOptions_AD191.webp)](../../reference-pics/ZipFileOptions_AD191.webp)
[![](../../reference-pics/Zip_File_Options_Nexus2.webp)](../../reference-pics/Zip_File_Options_Nexus2.webp)
The **Zip File Options** page is used to name the packaged zip file and specify the path. The settings also allow you to indicate if you want to include generated files in the package, as well as history and EDIF files.
**Zip File Name** - use the ![](../../reference-pics/Browse_Button_AD19.webp) button to open a standard dialog in which you can select and name the desired Zip file. The **Zip File Name** must be defined with an absolute path.
Managed Projects
 
 
U
n
l
i
n
k
 
p
r
o
j
e
c
t
 
f
r
o
m
 
t
h
e
 
s
e
r
v
e
r
 
d
u
r
i
n
g
 
p
a
c
k
a
g
i
n
g
 
-
 
c
h
e
c
k
 
t
h
i
s
 
b
o
x
 
i
f
 
y
o
u
 
w
i
s
h
 
t
o
 
s
t
o
p
 
t
h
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
a
t
i
o
n
 
b
e
t
w
e
e
n
 
y
o
u
r
 
l
o
c
a
l
 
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
 
t
h
e
 
m
a
n
a
g
e
d
 
i
n
c
a
r
n
a
t
i
o
n
 
o
f
 
i
t
 
t
h
a
t
 
w
a
s
 
m
a
d
e
 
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
n
 
t
h
e
 
w
o
r
k
s
p
a
c
e
.
 
D
o
i
n
g
 
s
o
 
w
i
l
l
 
e
n
s
u
r
e
 
t
h
e
 
l
i
n
k
 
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
 
t
o
 
t
h
e
 
m
i
r
r
o
r
e
d
 
p
r
o
j
e
c
t
 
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
 
-
 
w
h
i
c
h
 
r
e
s
i
d
e
s
 
w
i
t
h
i
n
 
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
 
-
 
i
s
 
r
e
m
o
v
e
d
 
a
s
 
p
a
r
t
 
o
f
 
t
h
e
 
p
a
c
k
a
g
i
n
g
 
p
r
o
c
e
s
s
.
Directories in Zip File
 
 
U
s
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
a
t
h
 
t
o
 
f
i
l
e
 
d
r
i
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
h
i
s
 
o
p
t
i
o
n
 
t
o
 
g
a
t
h
e
r
 
a
l
l
 
f
i
l
e
s
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
p
a
c
k
a
g
e
-
t
y
p
e
 
i
n
t
o
 
a
 
s
i
n
g
l
e
 
f
o
l
d
e
r
 
i
n
 
t
h
e
 
Z
i
p
 
f
i
l
e
.
 
W
h
i
l
e
 
a
l
l
 
f
i
l
e
s
 
a
r
e
 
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
e
 
p
a
c
k
a
g
e
d
 
Z
i
p
,
 
t
h
e
 
Z
i
p
 
s
t
o
r
a
g
e
 
s
t
r
u
c
t
u
r
e
 
d
o
e
s
 
n
o
t
 
m
i
r
r
o
r
 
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
 
s
t
o
r
a
g
e
 
s
t
r
u
c
t
u
r
e
.
 
I
f
 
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
 
p
r
o
j
e
c
t
(
s
)
 
i
n
c
l
u
d
e
d
 
f
i
l
e
s
 
s
t
o
r
e
d
 
i
n
 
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
 
f
o
l
d
e
r
 
f
r
o
m
 
t
h
e
i
r
 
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
,
 
t
h
e
s
e
 
f
i
l
e
s
 
w
i
l
l
 
n
o
t
 
b
e
 
f
o
u
n
d
 
w
h
e
n
 
t
h
e
 
e
x
t
r
a
c
t
e
d
 
p
r
o
j
e
c
t
 
i
s
 
o
p
e
n
e
d
 
(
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
i
l
e
 
u
s
e
s
 
r
e
l
a
t
i
v
e
 
r
e
f
e
r
e
n
c
i
n
g
 
t
o
 
l
o
c
a
t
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
s
 
s
t
o
r
e
d
 
o
n
 
t
h
e
 
s
a
m
e
 
d
r
i
v
e
,
 
b
u
t
 
i
n
 
a
n
o
t
h
e
r
 
f
o
l
d
e
r
)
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
,
 
m
i
s
s
i
n
g
 
f
i
l
e
s
 
c
a
n
 
b
e
 
r
e
-
a
d
d
e
d
 
t
o
 
t
h
e
 
e
x
t
r
a
c
t
e
d
 
p
r
o
j
e
c
t
 
v
i
a
 
t
h
e
 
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
 
c
p
 
A
d
d
 
E
x
i
s
t
i
n
g
 
t
o
 
P
r
o
j
e
c
t
 
c
o
m
m
a
n
d
.
 
 
U
s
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
a
t
h
s
 
t
o
 
c
o
m
m
o
n
 
p
a
r
e
n
t
 
d
i
r
e
c
t
o
r
y
 
o
f
 
a
l
l
 
f
i
l
e
s
 
p
a
c
k
a
g
e
d
 
-
 
s
e
l
e
c
t
 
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
 
t
o
 
g
a
t
h
e
r
 
a
l
l
 
f
i
l
e
s
 
i
n
 
t
h
e
 
c
h
o
s
e
n
 
p
a
c
k
a
g
e
-
t
y
p
e
,
 
i
n
t
o
 
a
 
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
 
Z
i
p
 
f
i
l
e
 
t
h
a
t
 
r
e
f
l
e
c
t
s
 
t
h
e
 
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
 
p
r
o
j
e
c
t
(
s
)
.
 
T
h
i
s
 
e
n
s
u
r
e
s
 
t
h
a
t
 
t
h
e
 
e
x
t
r
a
c
t
e
d
 
p
r
o
j
e
c
t
(
s
)
 
c
a
n
 
b
e
 
o
p
e
n
e
d
 
w
i
t
h
o
u
t
 
r
e
q
u
i
r
i
n
g
 
a
n
y
 
f
i
l
e
s
 
t
o
 
b
e
 
r
e
-
a
d
d
e
d
 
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
(
s
)
.
Generated Files
 
 
I
n
c
l
u
d
e
 
(
o
n
l
y
 
i
f
 
o
n
 
t
h
e
 
s
a
m
e
 
d
r
i
v
e
 
a
s
 
t
h
e
 
o
w
n
e
r
 
p
r
o
j
e
c
t
)
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
a
l
l
 
g
e
n
e
r
a
t
e
d
 
f
i
l
e
s
 
t
h
a
t
 
a
r
e
 
o
n
 
t
h
e
 
s
a
m
e
 
d
r
i
v
e
 
a
s
 
t
h
e
 
o
w
n
e
r
 
p
r
o
j
e
c
t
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
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
n
o
 
g
e
n
e
r
a
t
e
d
 
f
i
l
e
s
.
Files on Different Drive
 
 
I
n
c
l
u
d
e
 
a
 
p
l
a
i
n
 
c
o
p
y
 
o
f
 
t
h
e
 
f
i
l
e
 
i
n
 
a
 
p
r
o
j
e
c
t
 
s
u
b
-
d
i
r
e
c
t
o
r
y
 
(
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
 
i
s
 
N
O
T
 
m
o
d
i
f
i
e
d
 
t
o
 
r
e
f
e
r
e
n
c
e
 
t
h
e
 
c
o
p
i
e
d
 
f
i
l
e
s
)
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
a
 
p
l
a
i
n
 
c
o
p
y
 
o
f
 
t
h
e
 
f
i
l
e
 
i
n
 
a
 
p
r
o
j
e
c
t
 
s
u
b
-
d
i
r
e
c
t
o
r
y
 
f
o
r
 
f
i
l
e
s
 
o
n
 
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
 
d
r
i
v
e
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
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
n
o
 
f
i
l
e
s
 
t
h
a
t
 
r
e
s
i
d
e
 
o
n
 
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
 
d
r
i
v
e
.
Additional Items to Include
 
 
O
u
t
p
u
t
 
f
o
l
d
e
r
 
a
n
d
 
a
l
l
 
s
u
b
-
f
o
l
d
e
r
s
 
(
s
a
m
e
 
d
r
i
v
e
 
a
s
 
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
)
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
o
u
t
p
u
t
 
f
o
l
d
e
r
s
 
a
s
 
w
e
l
l
 
a
s
 
a
n
y
 
o
f
 
t
h
e
i
r
 
s
u
b
-
f
o
l
d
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
 
o
n
 
t
h
e
 
s
a
m
e
 
d
r
i
v
e
 
a
s
 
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
.
 
 
H
i
s
t
o
r
y
 
f
i
l
e
s
 
(
o
n
l
y
 
i
f
 
n
o
t
 
u
s
i
n
g
 
g
l
o
b
a
l
 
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
)
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
h
i
s
t
o
r
y
 
f
i
l
e
s
 
p
r
o
v
i
d
i
n
g
 
t
h
e
y
 
d
o
 
n
o
t
 
r
e
s
i
d
e
 
i
n
 
a
 
g
l
o
b
a
l
 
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
 
 
E
D
I
F
 
F
i
l
e
s
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
E
l
e
c
t
r
o
n
i
c
 
D
e
s
i
g
n
 
I
n
t
e
r
c
h
a
n
g
e
 
F
o
r
m
a
t
 
(
E
D
I
F
)
 
f
i
l
e
s
.
 
 
A
l
l
 
f
i
l
e
s
 
i
n
 
p
r
o
j
e
c
t
 
d
i
r
e
c
t
o
r
i
e
s
 
(
e
x
c
l
u
d
i
n
g
 
o
u
t
p
u
t
 
a
n
d
 
h
i
s
t
o
r
y
 
f
o
l
d
e
r
s
)
 
-
 
s
e
l
e
c
t
 
t
o
 
i
n
c
l
u
d
e
 
a
l
l
 
t
h
e
 
f
i
l
e
s
 
i
n
 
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
 
d
i
r
e
c
t
o
r
i
e
s
,
 
e
x
c
l
u
d
i
n
g
 
o
u
t
p
u
t
 
a
n
d
 
h
i
s
t
o
r
y
 
f
i
l
e
s
.
 
O
u
t
p
u
t
 
a
n
d
 
h
i
s
t
o
r
y
 
f
i
l
e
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
 
u
s
i
n
g
 
t
h
e
 
a
b
o
v
e
 
o
p
t
i
o
n
s
.
## Select Files to Include
[![](../../reference-pics/Project_Packager3.webp)](../../reference-pics/Project_Packager3.webp)
Use the **Select Files to Include** page to select the files to be included in the package. The path that files appear in the package depend on the options set on the previous page ( **Zip File Options** ).
Package - enable/check the Package box to include the listed file in the package. Disable/uncheck the box to exclude the listed file from the package.
File Name - the name of the listed file.
Path in Zip File - the path of the file in the created Zip file. The path depends upon the options that were set on the previous page ( Zip File Options ).
Clicking
Next
on this
page will start the package process and create the output file.
## Packaging Complete
[![](../../reference-pics/Packaging_Complete_AD191.webp)](../../reference-pics/Packaging_Complete_AD191.webp)
[![](../../reference-pics/Project_Packager4_NEXUS.webp)](../../reference-pics/Project_Packager4_NEXUS.webp)
The **Packaging Complete** page appears once the project(s) has been packaged (by clicking **Next** on the previous page ( **Select Files to Include** ).
Packaging Complete - states the path where the packaged file is located.
Packaged Files - a list of all the files included in the package.
Finish - click to close the Project Packager Wizard after packaging is complete.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.