# Preparing PostProcess Outputs

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/output-jobs/postprocess-outputs_

The PostProcess output type allows non-native Altium Designer file types to be included as part of the output. It copies the targeted files from within the project directory structure, to the folder specified in the configured Folder Structure output container.
PostProcess outputs can be added to the active Output Job file from the menu of the `[Add New PostProcess Output]` control in the **PostProcess Outputs** region of the file or from the **Edit » Add Post Process Outputs** sub-menus of the main menus.
[![Adding a PostProcess output to an Output Job file](../../../../reference-pics/OutJob_PostProcessOutput_AD23_5.webp)](../../../../reference-pics/OutJob_PostProcessOutput_AD23_5.webp)
Adding a PostProcess output to an Output Job file
Once a new PostProcess Output has been added, right-click its entry in the main job configuration window, then click **Configure** to access the *Copy Files List Setup* dialog. Use this dialog to add multiple files or groups of files to an OutJob.
![The Copy Files List Setup dialog](../../../../reference-pics/Copy_Files_List_Setup_AD19.webp)
The *Copy Files List Setup* dialog
**Options and Controls of the Copy Files List Setup Dialog**
Files and folders - displays the files and folders to be copied.
Any number of
Files and folders
entries can be added. They all will be located under the
PostProcess Outputs
entry in the OutJob.
Include subfolders - enable to include subfolders of the listed file or folder. This option is available only after a file or folder has been added using the Add button.
Preserve folder structure - enable to ensure that the file source folder structure is retained when the Output generator is run. This option is available only after a file or folder has been added using the Add button.
Add - click to open the Build Macro Path dialog to search for and add the path for the desired file(s)/folder(s) using an assembled macro string.
Note that any files to be added must be located within the project or its host directory.
Edit - click to open the Build Macro Path dialog in which you can edit the path of the selected file(s)/folder(s) using an assembled macro string.
Remove - click to remove the selected file(s).
![The Build Macro Path dialog](../../../../reference-pics/Build_Macro_Path_AD19.webp)
The *Build Macro Path* dialog
**Options and Controls of the Build Macro Path Dialog**
`[Project]` (first field) - click to access a sub-menu to create the desired path:
 
 
[
P
r
o
j
e
c
t
]
 
-
 
s
e
l
e
c
t
 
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
 
P
r
o
j
e
c
t
 
i
t
s
e
l
f
;
 
t
h
i
s
 
w
i
l
l
 
i
n
c
l
u
d
e
 
o
n
l
y
 
d
o
c
u
m
e
n
t
s
 
t
h
a
t
 
h
a
v
e
 
b
e
e
n
 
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
 
A
l
t
i
u
m
 
D
e
s
i
g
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
 
 
[
P
r
o
j
e
c
t
 
D
i
r
]
 
-
 
s
e
l
e
c
t
 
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
 
l
o
c
a
l
 
d
i
r
e
c
t
o
r
y
 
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
 
 
[
R
e
l
e
a
s
e
 
M
a
n
a
g
e
d
]
 
-
 
s
e
l
e
c
t
 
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
a
t
 
t
h
e
 
f
i
l
e
 
s
o
u
r
c
e
 
w
i
l
l
 
b
e
 
d
y
n
a
m
i
c
a
l
l
y
 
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
 
b
y
 
t
h
e
 
l
a
t
e
r
 
p
r
o
j
e
c
t
 
r
e
l
e
a
s
e
 
p
r
o
c
e
s
s
.
Subfolder (center field) - click to access a sub-menu to create the desired path:
 
 
U
s
e
 
b
a
s
e
 
p
a
t
h
 
–
 
t
h
e
 
f
i
l
e
 
p
a
t
h
 
i
s
 
t
h
e
 
s
o
u
r
c
e
 
l
o
c
a
t
i
o
n
,
 
a
s
 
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
 
i
n
i
t
i
a
l
 
o
p
t
i
o
n
 
a
b
o
v
e
.
 
 
C
h
o
o
s
e
 
s
u
b
f
o
l
d
e
r
 
–
 
t
h
e
 
f
i
l
e
 
p
a
t
h
 
i
s
 
a
 
n
o
m
i
n
a
t
e
d
 
s
u
b
d
i
r
e
c
t
o
r
y
 
w
i
t
h
i
n
 
t
h
e
 
S
o
u
r
c
e
 
p
a
t
h
.
 
D
i
r
e
c
t
l
y
 
e
n
t
e
r
 
a
 
s
u
b
f
o
l
d
e
r
 
p
a
t
h
 
o
r
 
b
r
o
w
s
e
 
t
o
 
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
 
s
u
b
f
o
l
d
e
r
 
u
s
i
n
g
 
t
h
e
 
b
u
t
t
o
n
.
Filter (right field) - click to access a drop-down from where you can choose the desired file type extension or manually enter the desired extension.
Include Subfolders (doesn't matter for [Project] macro) – enable for the mask filter to apply (and therefore include) files in any subfolders.
Preserve Folder Structure – enable to ensure that the file source folder structure is retained when the Output generator is run.
Note that any files to be included must be located within the project or its host directory.
After creating the path, clicking
OK
will add the path and filter as an entry in the
Copy Files List Setup
dialog.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.