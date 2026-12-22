# Accessing, Defining & Managing Project Options

_Source: https://www.altium.com/documentation/altium-designer/accessing-defining-managing-project-options_

[![The General, Error Reporting and Options tabs of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_AD24_10.webp?VersionId=8fG0DN2RUTtaOfwvhxBLsL5ylhycVeZB)](../../reference-pics/Dlg_ProjectOptions_AD24_10.webp?VersionId=8fG0DN2RUTtaOfwvhxBLsL5ylhycVeZB)
The **General** , **Error Reporting** and **Options** tabs of the *Project Options* dialog
## Summary
An existing or newly created project is associated with a range of option settings that are specific to that project. These are stored in the project file ( `*.PrjPcb` , for example) and will vary depending on the type of project. The option settings are configured in the *Project Options* dialog.
## Access
The *Project Options* dialog is accessed in one of the following ways:
Right-click on the project entry in the Projects panel then click Project Options from the context menu.
Click the icon in the Projects panel when the desired project is focused in the panel.
From any editor, select Project » Project Options from the main menus.
## Dialog Tabs
**General**
[![The General tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_General_AD24_10.webp?VersionId=T9I9dMIcA7h0jeu6eq2qc0mxtU.E51jM)](../../reference-pics/Dlg_ProjectOptions_General_AD24_10.webp?VersionId=T9I9dMIcA7h0jeu6eq2qc0mxtU.E51jM)
The **General** tab of the *Project Options* dialog
The **General** tab of the *Project Options* dialog enables you to control the online availability and synchronization of a Workspace project.
This tab of the
Project Options
dialog is available when connected to an Altium 365 Workspace and when working with a project and you are disconnected from its Workspace.
## Options/Controls
When accessed for a project and you are disconnected from its Workspace, the only option that is available is the **Turn Off Synchronization** button.
When accessed for a non-Workspace project, the **General** tab of the *Project Options* dialog will only display the **Make Project Available Online** button. Click the button to open the [Make Available Online dialog](/documentation/altium-designer/making-existing-project-available-in-workspace) , which will add your project to the Workspace after going through the necessary steps. Once completed, all options within the dialog tab will be available.
### General
Description - use this field to provide an optional description of the project, which will be reflected in the description field when browsing your project within the Workspace browser interface.
### Online Availability and Synchronization
**Version Control** - checking this box will reflect the current style of online availability. Enable this option to store this project under VCS within the Workspace's `Versioned Storage` Git design repository, or disable it to partake in simple synchronization. Enabling formal version control allows multiple users to work on the project, meaning it will be shared with all other contributors connected to your Workspace.
**Migrate to Altium 365 Versioned Storage** - enable this option to migrate a project that uses an external VCS system to Altium 365 Workspace Native VCS. The converted design project, which will retain the previous history of VCS commits, can then benefit from the Workspace's native VCS-enabled features, such as the event-based history timeline. This option is available only for a [mirrored project](/documentation/altium-designer/simple-sync) .
**Server Folder** - the Workspace folder in which the project resides.
**Enable Conflict Prevention Notifications** - enable this option to manage file editing access by receiving an alert when a team member is editing the same document from a Workspace project to avoid the possibility of data conflicts.
**Turn Off Synchronization** - click this button to turn off synchronization, which ensures that the local project copy will no longer be linked to the one that resides on the Workspace. The project located on the Workspace will remain untouched. Note that if you are making a local project available online again after having turned off synchronization, you may need to change the project name. Since turning off synchronization does not remove the project in the Workspace, this project, with the same name and folder location, may still exist. If you need to have the same project name, then the previous project instance in the Workspace can always be removed.
### Requirements
**Link Requirements** – if Requirements Portal's Block is not linked to the design project, click this button to open the *Link Requirements* dialog from where you can select the block to be linked to the project.
**Linked Requirements** – if the Requirements Portal's Block is linked to the design project, this entry will show the linked block ( ![](../../reference-pics/Dlg_ProjectOptions_General_LinkedRequirements_AD24_10.webp?VersionId=woqo_QqEwfnmmf32_Kz6PMubJvR9k9nI) ). Click the link to change the current Project-Block mapping. Click the **Unlink** button to remove the link.
Refer to the [Requirements in a Design](/documentation/altium-designer/requirements) page to learn more.
**Error Reporting**
[![](../../reference-pics/Dlg_ProjectOptions_ErrorReporting_AD22_5.webp?VersionId=gT1sWLcrU2T3CJBS6lVLYiO7xgvZuhWb)](../../reference-pics/Dlg_ProjectOptions_ErrorReporting_AD22_5.webp?VersionId=gT1sWLcrU2T3CJBS6lVLYiO7xgvZuhWb)
The **Error Reporting** tab of the *Project Options* dialog (for a PCB project)
The **Error Reporting** tab of the *Project Options* dialog enables you to define the reporting levels for each of the possible electrical and drafting violations that can exist on source schematic documents when validating the project. When the project is validated, these violation settings will be used in conjunction with the settings on the Connection Matrix tab to test the source documents for connectivity violations.
For information about PCB design validation and a reference describing possible design violations, refer to [Validating Your Design Project](/documentation/altium-designer/schematic/design-validation) .
For information about Multi-board design validation and a reference describing possible design violations, refer to [Validating the Logical Design](/documentation/altium-designer/multi-board-design/logical-system/validating) .
For information about harness design validation and a reference describing possible design violations, refer to [Validating the Harness Design](/documentation/altium-designer/harness-design/validating) .
When working with an Integrated Library project (
*.LibPkg
), the
Error Reporting
tab is part of the
Options for Integrated Library
dialog - a variation of the dialog described here. Only those violation types pertinent to validation of this project type will be listed.
## Options/Controls
### Violations List
This list presents all possible electrical and drafting violations that can exist on the source documents of the project. Violations themselves are gathered into the following categories:
**PCB Design:**
[Violations Associated with Buses](/documentation/altium-designer/schematic/design-validation#violations_associated_with_buses)
[Violations Associated with Components](/documentation/altium-designer/schematic/design-validation#violations_associated_with_components)
[Violations Associated with Documents](/documentation/altium-designer/schematic/design-validation#violations_associated_with_documents)
[Violations Associated with Harnesses](/documentation/altium-designer/schematic/design-validation#violations_associated_with_harnesses)
[Violations Associated with Nets](/documentation/altium-designer/schematic/design-validation#violations_associated_with_nets)
[Violations Associated with Others](/documentation/altium-designer/schematic/design-validation#violations_associated_with_others)
[Violations Associated with Parameters](/documentation/altium-designer/schematic/design-validation#violations_associated_with_parameters)
**Multi-board Design:**
[Violations Associated with Connections](/documentation/altium-designer/multi-board-design/logical-system/validating#violations_associated_with_connections)
[Violations Associated with Mated Parts](/documentation/altium-designer/multi-board-design/logical-system/validating#violations_associated_with_mated_parts)
**Harness Design:**
[Violations Associated with Layout Drawing](/documentation/altium-designer/harness-design/validating#violations_associated_with_layout_drawing)
[Violations Associated with Wiring Diagram](/documentation/altium-designer/harness-design/validating#violations_associated_with_wiring_diagram)
Each specific violation type is presented with the following fields:
Violation Type Description - a short description of the type of violation.
Report Mode - use this field to specify the severity level associated with violating the check. Use the drop-down to choose from the following reporting levels:
### Right-Click Menu
The following commands are available from the right-click menu:
All Off - set the Report Mode for all violation types to No Report .
All Warning - set the Report Mode for all violation types to Warning .
All Error - set the Report Mode for all violation types to Error .
All Fatal - set the Report Mode for all violation types to Fatal Error .
Selected Off - set the Report Mode for all selected violation types to No Report .
Selected To Warning - set the Report Mode for all selected violation types to Warning .
Selected To Error - set the Report Mode for all selected violation types to Error .
Selected To Fatal - set the Report Mode for all selected violation types to Fatal Error .
Default - set the Report Mode for all violation types back to their default settings.
Multiple violation types can be selected using standard multi-select techniques (
Ctrl+Click
,
Shift+Click
).
Report Suppressed Violations in Messages Panel - enable this option to display violations in the Messages panel even if they have been suppressed through this tab.
### Additional Option
Set To Installation Defaults - click to set the options of the tab to installation defaults.
**Connection Matrix**
[![The Connection Matrix tab of the Project Options dialog](../../reference-pics/ProjectOptions_ConnectionMatrix_AD21_8.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA)](../../reference-pics/ProjectOptions_ConnectionMatrix_AD21_8.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA)
The **Connection Matrix** tab of the *Project Options* dialog
The **Connection Matrix** tab of the *Project Options* dialog delivers a matrix providing a mechanism to establish connectivity rules between component pins and net identifiers, such as Ports and Sheet Entries. It defines the logical or electrical conditions that are to be reported as warnings or errors. For example, an output pin connected to another output pin would normally be regarded as an error condition, but two connected passive pins would not. When the project is validated, these violation settings will be used (in conjunction with the defined settings on the Error Reporting tab ) to test the source documents for violations.
## Options/Controls
### Connection Matrix
The matrix presents all possible wiring connection checks between combinations of pins, ports, and sheet entries, as well as testing for unconnected entities. The matrix is read in an across/down fashion and the color of the matrix element at the row-column intersection specifies how the Compiler will respond when testing for that particular condition.
To change the reporting mode for a violation check in the matrix, click on the colored square where the row and column of two entities intersect. Each time you click, the mode will move to the next report level. The following levels are supported:
No Report
Warning
Error
Fatal Error
As you hover over a square, text is displayed below the matrix to describe the connectivity violation and the reporting mode in force.
### Right-Click Menu
The following commands are available from the right-click context menu:
All Off - set all entries in the matrix to No Report .
All Warning - set all entries in the matrix to Warning .
All Error - set all entries in the matrix to Error .
All Fatal - set all entries in the matrix to Fatal Error .
Default - set all entries to their defaults.
### Additional Option
Set To Installation Defaults - click to set the options of the tab to installation defaults.
**Class Generation**
[![The Class Generation tab of the Project Options dialog](../../reference-pics/ClassGeneration_Rooms.webp?VersionId=1mncYwkKEAq8QqgabUnr132iBJh0tfA6)](../../reference-pics/ClassGeneration_Rooms.webp?VersionId=1mncYwkKEAq8QqgabUnr132iBJh0tfA6)
The **Class Generation** tab of the *Project Options* dialog
The **Class Generation** tab of the *Project Options* dialog enables you to configure and control class generation. Classes are a logical collection of a particular type of design object. For example, a group of related components could be grouped into their own Component Class, which could then be used as the basis for creating a targeted rule. This tab provides controls to determine which classes are automatically generated and which user-defined classes are generated when the source schematic documents are synchronized with the PCB design document.
Learn more about
Working with Classes on a Schematic & PCB
.
When using the [Constraint Manager](/documentation/altium-designer/sch-pcb/constraint-manager) functionality, note that net classes generated automatically and defined using the Parameter Set directives will not be detected and transferred when updating the PCB from the schematic. Only the net classes defined in the Constraint Manager will be transferred (irrespective of settings on the **Class Generation** tab of the *Project Options* dialog).
You can import rules, net classes, differential pairs, and differential pair classes from directives placed in schematics to the Constraint Manager – [learn more](/documentation/altium-designer/sch-pcb/constraint-manager#importing_directives) .
## Options/Controls
### Automatically Generated Classes
**Generate Net Classes for Buses** - check this option to automatically generate a net class for each bus in the design. The members of a class will be the individual constituent nets of the bus (from which that class was generated). A generated net class will be named using the name of the bus.
**Generate Net Classes for Components** - check this option to automatically generate a net class for each component in the design. The members of a class will be the associated nets to which the pins of the component (from which that class was generated) are connected. A generated net class will be named using the designator of the component in the format `<ComponentDesignator>_Nets` .
Generate Separate Net Classes for Bus Sections - check this option to automatically generate a separate net class for each bus section. A bus section is created by specifying a bus which is actually a section of a larger bus, for example, D[15..8] , from the bus D[15..0] .
**Generate Net Classes for Named Signal Harnesses** - enable this option to automatically generate a net class for each named signal harness in the design. The members of a class will be the nets associated with the signals gathered by the named signal harness (from which the class was generated). A named signal harness is one that has a net label attached to it. A generated net class will be named using the name of the net label attached to the signal harness.
Sheet-Level Class Generation Grid - this region allows you to control the automatic generation of component and/or net classes at the individual schematic sheet level. All source schematic sheets for the project are listed with the following information presented for each:
 
 
S
h
e
e
t
 
N
a
m
e
 
-
 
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
.
 
 
F
u
l
l
 
P
a
t
h
 
-
 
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
 
p
a
t
h
 
t
o
 
t
h
e
 
f
o
l
d
e
r
 
i
n
 
w
h
i
c
h
 
t
h
e
 
d
o
c
u
m
e
n
t
 
r
e
s
i
d
e
s
.
 
 
C
o
m
p
o
n
e
n
t
 
C
l
a
s
s
e
s
 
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
 
o
p
t
i
o
n
 
t
o
 
h
a
v
e
 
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
 
c
l
a
s
s
 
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
o
r
 
t
h
e
 
s
h
e
e
t
.
 
 
 
 
G
e
n
e
r
a
t
e
 
R
o
o
m
s
 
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
 
o
p
t
i
o
n
 
t
o
 
h
a
v
e
 
a
 
r
o
o
m
 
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
 
c
l
a
s
s
.
 
 
N
e
t
 
C
l
a
s
s
e
s
 
S
c
o
p
e
 
-
 
u
s
e
 
t
h
i
s
 
f
i
e
l
d
 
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
 
w
h
e
t
h
e
r
 
t
o
 
h
a
v
e
 
a
 
n
e
t
 
c
l
a
s
s
 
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
o
r
 
t
h
e
 
s
h
e
e
t
 
a
n
d
,
 
i
f
 
s
o
,
 
t
h
e
 
s
c
o
p
e
 
o
f
 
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
.
 
T
h
e
 
f
i
e
l
d
'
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
 
p
r
o
v
i
d
e
s
 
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
 
c
h
o
i
c
e
s
:
 
 
 
 
N
o
n
e
 
-
 
d
o
 
n
o
t
 
g
e
n
e
r
a
t
e
 
a
 
n
e
t
 
c
l
a
s
s
 
f
o
r
 
t
h
i
s
 
s
h
e
e
t
.
 
 
 
 
L
o
c
a
l
 
N
e
t
s
 
O
n
l
y
 
-
 
g
e
n
e
r
a
t
e
 
a
 
n
e
t
 
c
l
a
s
s
 
f
o
r
 
t
h
i
s
 
s
h
e
e
t
 
b
u
t
 
o
n
l
y
 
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
 
m
e
m
b
e
r
 
n
e
t
s
 
t
h
a
t
 
a
r
e
 
l
o
c
a
l
 
t
o
 
t
h
e
 
s
h
e
e
t
.
 
 
 
 
A
l
l
 
N
e
t
s
 
-
 
g
e
n
e
r
a
t
e
 
a
 
n
e
t
 
c
l
a
s
s
 
f
o
r
 
t
h
i
s
 
s
h
e
e
t
 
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
 
a
l
l
 
m
e
m
b
e
r
 
n
e
t
s
 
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
 
t
h
e
 
s
h
e
e
t
 
(
l
o
c
a
l
 
a
n
d
 
t
h
o
s
e
 
t
h
a
t
 
g
o
 
e
l
s
e
w
h
e
r
e
)
.
 
 
*
*
S
t
r
u
c
t
u
r
e
 
C
l
a
s
s
e
s
 
G
e
n
e
r
a
t
e
 
S
t
r
u
c
t
u
r
e
*
*
 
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
 
o
p
t
i
o
n
 
t
o
 
h
a
v
e
 
a
 
s
t
r
u
c
t
u
r
e
 
c
l
a
s
s
 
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
o
r
 
t
h
e
 
s
h
e
e
t
.
 
A
 
S
t
r
u
c
t
u
r
e
 
C
l
a
s
s
 
i
s
 
a
 
s
p
e
c
i
a
l
 
t
y
p
e
 
o
f
 
c
l
a
s
s
 
t
h
a
t
 
c
a
n
 
h
o
l
d
,
 
a
s
 
i
t
s
 
m
e
m
b
e
r
s
,
 
a
n
y
 
t
y
p
e
 
o
f
 
c
l
a
s
s
 
(
n
e
t
 
c
l
a
s
s
,
 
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
l
a
s
s
,
 
e
t
c
.
)
.
 
B
y
 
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
 
a
 
S
t
r
u
c
t
u
r
e
 
C
l
a
s
s
 
f
r
o
m
 
e
a
c
h
 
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
 
–
 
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
n
d
/
o
r
 
n
e
t
s
 
–
 
w
h
e
n
 
t
r
a
n
s
f
e
r
r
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
 
t
o
 
t
h
e
 
P
C
B
,
 
t
h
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
 
o
f
 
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
 
c
a
n
 
b
e
 
f
a
i
t
h
f
u
l
l
y
 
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
 
o
n
 
t
h
e
 
P
C
B
 
s
i
d
e
.
 
S
t
r
u
c
t
u
r
e
 
C
l
a
s
s
e
s
 
n
o
t
 
o
n
l
y
 
a
l
l
o
w
 
f
o
r
 
t
h
e
 
r
e
p
r
o
d
u
c
t
i
o
n
 
o
f
 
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
 
P
C
B
 
d
o
m
a
i
n
,
 
f
o
r
 
a
d
v
a
n
c
e
d
 
n
a
v
i
g
a
t
i
o
n
,
 
b
u
t
 
c
a
n
 
a
l
s
o
 
b
e
 
u
s
e
d
 
i
n
 
l
o
g
i
c
a
l
 
q
u
e
r
i
e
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
 
w
h
e
n
 
s
c
o
p
i
n
g
 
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
s
,
 
o
r
 
f
i
l
t
e
r
i
n
g
.
Enable/disable component class generation or set the scope for net class generation as a whole using commands available from the right-click context menu for a column. Multiple sheet entries can be selected using standard multi-select techniques (
Ctrl+Click, Shift+Click, Click&Drag
).
For components and/or nets on the top sheet, the respective component and/or net class will be named using the schematic document name. For components and/or nets on child sheets, the respective component and/or net classes will be named using the sheet symbol designators.
The text at the bottom of this region dynamically changes based on the choices made and provides a summary of which classes will be automatically generated.
### User-Defined Classes
Generate Component Classes - check this option to generate user-defined component classes when the design is transferred to the PCB. Component classes are manually defined on the schematic by adding a ClassName parameter to targeted components and setting its value to the desired class name.
Generate Rooms for Component Class - check this option to generate rooms based on the user-defined component classes. These components need to have the component parameter with 'ClassName' as its parameter name.
Generate Net Classes - check this option to generate user-defined net classes when the design is transferred to the PCB. Net classes are manually defined on the schematic through the use of the Net Class directive. To make a net a member of a Net Class, attach a Net Class directive to the relevant wire or bus (or a blanket) and set the value of its ClassName parameter to the desired class name.
► Learn how to create a [user-defined Net Class](/documentation/altium-designer/schematic/directives#placing-net-classdirectives)
► Learn how to create a [user-defined Component Class](/documentation/altium-designer/schematic/directives#specifying-component-classes)
### Additional Option
Set To Installation Defaults - click to set the options of the tab to installation defaults.
## Notes
To generate classes (automatic and/or user-defined) when transferring the design to the PCB, you must ensure that the respective Comparator settings have been set to Find Differences on the Comparator tab of the Project Options dialog, as follows:
 
 
N
e
t
 
C
l
a
s
s
e
s
 
-
 
s
e
t
 
t
h
e
 
E
x
t
r
a
 
N
e
t
 
C
l
a
s
s
e
s
 
c
o
m
p
a
r
i
s
o
n
 
t
y
p
e
 
(
i
n
 
t
h
e
 
D
i
f
f
e
r
e
n
c
e
s
 
A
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
 
N
e
t
s
 
c
a
t
e
g
o
r
y
)
 
t
o
 
F
i
n
d
 
D
i
f
f
e
r
e
n
c
e
s
 
.
 
 
C
o
m
p
o
n
e
n
t
 
C
l
a
s
s
e
s
 
-
 
s
e
t
 
t
h
e
 
E
x
t
r
a
 
C
o
m
p
o
n
e
n
t
 
C
l
a
s
s
e
s
 
c
o
m
p
a
r
i
s
o
n
 
t
y
p
e
 
(
i
n
 
t
h
e
 
D
i
f
f
e
r
e
n
c
e
s
 
A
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
 
c
a
t
e
g
o
r
y
)
 
t
o
 
F
i
n
d
 
D
i
f
f
e
r
e
n
c
e
s
 
.
In addition, on the ECO Generation tab of the Project Options dialog, you must ensure that the respective ECO settings have been set to Generate Change Orders .
 
 
N
e
t
 
C
l
a
s
s
e
s
 
-
 
s
e
t
 
t
h
e
 
A
d
d
 
N
e
t
 
C
l
a
s
s
e
s
 
m
o
d
i
f
i
c
a
t
i
o
n
 
t
y
p
e
 
(
i
n
 
t
h
e
 
M
o
d
i
f
i
c
a
t
i
o
n
s
 
A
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
 
N
e
t
s
 
c
a
t
e
g
o
r
y
)
 
t
o
 
G
e
n
e
r
a
t
e
 
C
h
a
n
g
e
 
O
r
d
e
r
s
 
.
 
 
C
o
m
p
o
n
e
n
t
 
C
l
a
s
s
e
s
 
-
 
s
e
t
 
t
h
e
 
A
d
d
 
C
o
m
p
o
n
e
n
t
 
C
l
a
s
s
e
s
 
m
o
d
i
f
i
c
a
t
i
o
n
 
t
y
p
e
 
(
i
n
 
t
h
e
 
M
o
d
i
f
i
c
a
t
i
o
n
s
 
A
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
 
c
a
t
e
g
o
r
y
)
 
t
o
 
G
e
n
e
r
a
t
e
 
C
h
a
n
g
e
 
O
r
d
e
r
s
 
.
**Comparator**
[![The Comparator tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_Comparator_AD22_5.webp?VersionId=At2NsvE7osUN.V98MCGKlkgZMCh6aI3A)](../../reference-pics/Dlg_ProjectOptions_Comparator_AD22_5.webp?VersionId=At2NsvE7osUN.V98MCGKlkgZMCh6aI3A)
The **Comparator** tab of the *Project Options* dialog
The **Comparator** tab of the *Project Options* dialog enables you to define which types of differences to find and which to ignore when comparing documents. For each possible comparison, you can choose to either find or ignore differences using the associated drop-down in the **Mode** column. You can set up to find differences with components, nets, parameters, and physical objects as required.
## Options/Controls
This dialog is divided into two main regions:
The upper region, titled Comparison Type Description/Mode , lists the description and comparison mode of each available comparison type.
The lower region, titled Object Matching Criteria , is used to define the matching criteria for Net , Net Class , Component Class , Differential Pair , and Structure Class .
### Comparison Type Description/Mode
Comparison Type Description - this region lists the descriptions of each available comparison type within the project. Use the scroll bar on the far right to scroll to Differences Associated with Components , Differences Associated with Nets , Differences Associated with Parameters , Differences Associated with Physical , and Differences Associated with Structure Classes in order to view/change comparison modes within each area.
Mode - click on an entry to change the comparison mode using the drop-down:
 
 
F
i
n
d
 
D
i
f
f
e
r
e
n
c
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
 
f
i
n
d
 
d
i
f
f
e
r
e
n
c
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
a
t
 
c
o
m
p
a
r
i
s
o
n
 
t
y
p
e
.
 
 
`
I
g
n
o
r
e
 
D
i
f
f
e
r
e
n
c
e
s
`
 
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
 
i
g
n
o
r
e
 
a
n
y
 
d
i
f
f
e
r
e
n
c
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
a
t
 
c
o
m
p
a
r
i
s
o
n
 
t
y
p
e
 
(
n
o
 
c
o
m
p
a
r
i
s
o
n
 
w
i
l
l
 
b
e
 
d
o
n
e
 
f
o
r
 
t
h
a
t
 
c
o
m
p
a
r
i
s
o
n
 
t
y
p
e
)
.
 
I
f
 
*
*
M
o
d
e
*
*
 
i
s
 
s
e
t
 
t
o
 
*
*
I
g
n
o
r
e
 
D
i
f
f
e
r
e
n
c
e
s
*
*
 
,
 
a
n
y
 
d
i
f
f
e
r
e
n
c
e
s
 
t
h
a
t
 
e
x
i
s
t
 
o
f
 
t
h
a
t
 
t
y
p
e
 
w
i
l
l
 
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
 
i
n
 
t
h
e
 
[
D
i
f
f
e
r
e
n
c
e
s
 
b
e
t
w
e
e
n
 
d
i
a
l
o
g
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
c
h
-
p
c
b
/
k
e
e
p
i
n
g
-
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
#
D
i
f
f
e
r
e
n
c
e
s
_
b
e
t
w
e
e
n
_
D
l
g
)
 
w
h
e
n
 
a
 
c
o
m
p
a
r
i
s
o
n
 
i
s
 
p
e
r
f
o
r
m
e
d
.
### Object Matching Criteria
Object Type - list of types of objects such as Net , Net Class , Component Class , Differential Pair , and Structure Class.
Min Match % - enter desired minimum match percentage value or click in the right side of the column then use the up and down arrow keys to increase or decrease value.
Min Matched Members - enter the desired minimum matched members or click in the right side of the column then use the up and down arrow keys to increase or decrease value.
Use Name Matching - click entry or use the drop-down to select After member matching or Never .
Show Manual Matching Dialog - click entry or use the drop-down to select For unmatched objects or Never .
### Additional Options
Ignore Rules Defined in PCB Only - check this option to ignore rules defined in the PCB only within the design project. For instance, when you do an engineering order change, changes can be applied from schematic to PCB and if this option is enabled, the rules in PCB only are ignored. If there are no corresponding rules in schematic sheets of the same project, then the comparator will not try to add new rules.
Set To Installation Defaults - click to set the options of the tab to installation defaults.
**ECO Generation**
[![The ECO Generation tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_ECOGeneration_AD22_5.webp?VersionId=CGR5DHSk3Z_hVexHd8R7lopoBYdWizic)](../../reference-pics/Dlg_ProjectOptions_ECOGeneration_AD22_5.webp?VersionId=CGR5DHSk3Z_hVexHd8R7lopoBYdWizic)
The **ECO Generation** tab of the *Project Options* dialog
The **ECO Generation** tab of the *Project Options* dialog enables you to configure which modification types can be included when generating an Engineering Change Order (ECO) based on differences found by the Comparator.
Configuration of modification types on this tab should be performed in conjunction with configuration of the comparison types on the
Comparator tab
of the
Project Options
dialog.
## Options/Controls
### Modification Type list
This list presents all possible modifications that can be made through an Engineering Change Order when synchronizing the source schematic documents with the PCB design document. The list entries include categories for modification types associated with **Components** , **Nets** , **Parameters** , **Structure Classes** , etc.
Each specific modification type includes the following fields:
Modification Type Description – this is a short description of the type of modification (the action to be taken by the Synchronizer).
Mode – use this field to control whether the modification type is included in any generated ECO or not. Use the drop-down to choose from the following:
 
 
G
e
n
e
r
a
t
e
 
C
h
a
n
g
e
 
O
r
d
e
r
s
 
-
 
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
 
m
o
d
i
f
i
c
a
t
i
o
n
 
t
y
p
e
 
i
n
 
a
 
g
e
n
e
r
a
t
e
d
 
E
C
O
.
 
 
I
g
n
o
r
e
 
D
i
f
f
e
r
e
n
c
e
s
 
-
 
e
x
c
l
u
d
e
 
t
h
e
 
m
o
d
i
f
i
c
a
t
i
o
n
 
t
y
p
e
 
f
r
o
m
 
a
 
g
e
n
e
r
a
t
e
d
 
E
C
O
.
If a modification type has its
Mode
set to
Ignore Differences
, any design update that results in an action of that modification type will not be transferred to the
Engineering Change Order
dialog when the ECO is created. The modification action will also be excluded from the ECO if the modification type has its
Mode
set to
Generate Change Orders
and the relevant source comparison type is set to
Ignore Differences
.
### Right-Click Menu
The following command is available from the right-click context menu:
Report – use this command to generate a report of the currently configured modification modes. The Report Preview dialog will appear with the report already loaded. Use this dialog to inspect the report using various page/zoom controls before ultimately exporting it to file or printing it.
### Additional Options
Push Component Designator Changes to Annotation File (if any) – check to include component designator changes in the annotation file.
Set To Installation Defaults – click to set the options of the tab to installation defaults.
**Options**
[![The Options tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_Options_AD23_10.webp?VersionId=bJbjyM5DFs5SXmutQ6LeO7JyEDpk9ST7)](../../reference-pics/Dlg_ProjectOptions_Options_AD23_10.webp?VersionId=bJbjyM5DFs5SXmutQ6LeO7JyEDpk9ST7)
The **Options** tab of the *Project Options* dialog
The **Options** tab of the *Project Options* dialog enables you to specify the output path and related options for generated outputs for the project. You can also specify various netlisting options and the Net Identifier Scope.
## Options/Controls
Output Path – the default output path for the generation of output files from the current design project ( *.PrjPcb ).
ECO Log Path – the default output path for ECO log files.
Schematic Template Location – use this field to specify a directory in which to source schematic template files ( *.SchDot , *.SchDoc ) for the project.
Use the browse icon to the right of each of the above fields to search for and select a different path/location.
### Output Options
Open outputs after compile – enable to open files that were generated after compiling the design project. For an integrated library package project, enable the option to install the integrated library after compiling the package project.
Timestamp folder – enable to create a timestamped folder for the generated output, such as a BOM report ( Reports » Bill of Materials ). The folder name is in the format < *FolderName* > Date Time where the < *FolderName* > is specified in the Output Path field and Date and Time are in the same format as your system settings.
Archive project document – enable to archive the project document. For example, when generating manufacturing outputs from a PCB design ( File » Fabrication Outputs and File » Assembly Outputs ) the target Output folder will include a copy of the related PCB document.
Use separate folder for each output type – enable to create separate folders for each output type generated for the design project. This folder structure also will be represented in the Projects panel.
### Netlist Options
Allow Ports to Name Nets – enable to name a net using the Name property of a wired port rather than using a default, system-generated net name.
Allow Sheet Entries to Name Nets – enable to name a net using the sheet entry name rather than using a default, system-generated net name.
Allow Single Pin Nets – enable to allow the existence of nets containing only a single pin.
**Append Sheet Numbers to Local Net** – enable to append the value for a schematic document's Sheet Number parameter (a document-level parameter) to nets that are local to that sheet. A local net is a net that does not leave the sheet. For a net that does leave the sheet (and is therefore not local), this option does not apply. If the **Net Identifier Scope** option is set to **Global** , then all nets with the same net label will be connected together on all sheets. Since these nets are not local, the **Append Sheet Numbers to Local Net** option is not applied. The **Append Sheet Numbers to Local Nets** option will work only if each schematic sheet has been assigned a unique SheetNumber. The SheetNumber parameter is assigned on the **Parameters** tab of the *Properties* panel in **Document Options** mode for each schematic sheet. As an alternative to manually assigning a unique number to each schematic sheet, run the **Number Schematic Sheets** command, which opens the [Sheet Numbering for Project](/documentation/altium-designer/schematic/numbering-sheets) dialog. This can be used to assign unique SheetNumbers (a simple numeric value for each sheet) and DocumentNumbers (typically used for a company-assigned document numbering) to all sheets.
Higher Level Names Take Priority – enable to have the net labels used on higher sheets in the hierarchy name the nets on the lower sheets.
**Power Port Names Take Priority** – the software has the ability to localize a global power net by wiring a power port to a normal port. This would force all pins on that sheet connected to that power port to be in a separate net. Enabling this option would force net naming using the name of the net assigned to the power port. If only **Higher Level Names Take Priority** is enabled, the naming order of precedence is as follows: *Net labels* , *power ports* , *ports* , *pins* . However, if the **Power Port Names Take Priority** option is also enabled, then the naming order of precedence is *Power ports* , *net labels* , *ports* , *pins* .
### Net Identifier Scope
Multi-sheet designs are defined at the electrical (or connective) level by Net Identifiers. Net identifiers (net labels, ports, sheet entries, power ports, and hidden pins) create logical connections between points in the same net. This can be within a sheet or across multiple sheets. Physical connections exist when one object is attached directly to another electrical object by a wire. Logical connections are created when two net identifiers of the same type (e.g., two net labels) have the same Net property.
When the connectivity model of the design is created, you must define how you want net identifiers to connect to each other – this is known as setting the **Net Identifier Scope** . There are essentially two ways of connecting sheets in a multi-sheet design: either horizontally, directly from one sheet to another sheet to another sheet, etc., or vertically, from a sub-sheet to the sheet symbol that represents it on the parent sheet. In horizontal connectivity, the connections are from port to port (net label to net label is also available). In vertical connectivity, the connections are from sheet entry to port.
The scope of net identifiers should be determined at the beginning of the design process.
Use the drop-down list to choose from the following scopes:
**Automatic (Based on project contents)** – this mode automatically selects which of the net identifier modes to use based on the following criteria: if there are sheet entries on the top sheet, then **Hierarchical** is used; if there are no sheet entries, but there are ports present, then **Flat** is used; if there are no sheet entries and no ports, then **Global** is used. The **Automatic** mode defaults to use the standard **Hierarchical** mode if need be, with power ports connecting globally. To use **Strict Hierarchical** , manually set the **Net Identifier Scope** accordingly. Hidden pins are always deemed to be global.
Flat (Only ports global) – ports connect globally across all sheets throughout the design. With this option, net labels are local to each sheet, i.e. they will not connect across sheets. All ports with the same name will be connected on all sheets. This option can be used for flat multi-sheet designs. It is not recommended for large designs as it can be difficult to trace a net through the sheets.
Hierarchical (Sheet entry <-> port connections, power ports global) – connect vertically between a port and the matching sheet entry. This option makes inter-sheet connections only through sheet symbol entries and matching sub-sheet ports. It uses ports on sheets to take nets or buses up to sheet entries in corresponding sheet symbols on the parent sheet. Ports without a matching sheet entry will not be connected even if a port with the same name exists on another sheet. Net labels are local to each sheet, i.e. they will not connect across sheets. However, power ports are global – all power ports with the same name are connected throughout the entire design. This option can be used to create designs of any depth or hierarchy and allows a net to be traced throughout a design on the printed schematic.
Strict Hierarchical (Sheet entry <-> port connections, power ports local) – this mode of connectivity behaves in the same way as the Hierarchical mode, with the difference being that power ports are kept local to each sheet, i.e. they will not connect across sheets to power ports of the same name.
Global (Netlabels and ports global) – ports and net labels connect across all sheets throughout the design. With this option, all nets with the same net label will be connected together on all sheets. Also, all ports with the same name will be connected on all sheets. If a net connected to a port also has a net label, its net name will be the name of the net label. This option can also be used for flat multi-sheet designs, however, it is difficult to trace from one sheet to another since visually locating net names on the schematic is not always easy.
If the design uses sheet symbols with sheet entries, the
Net Identifier Scope
should be set to
Hierarchical
or
Strict Hierarchical
. In either of these modes, the top sheet must be wired. If not using sheet symbols with sheet entries, connectivity can be established via Ports and/or Net labels, therefore, one of the other two net identifier scopes (
Flat
or
Global
) should be used accordingly.
Remember that net labels do not connect to ports of the same name.
### Allow Pin-Swapping Using These Methods
In the PCB editor, Pin, Differential Pair and Part swaps are performed by exchanging nets on component pads and their corresponding copper. When the changes are merged into the schematics, there are two ways that a pin swap can be handled:
**Adding / Removing Net-Labels** – enable to allow swapping of pins on a component symbol. Performing the swap on the schematic by swapping net labels can only be done if the connectivity is established through the net labels, i.e. if the pins are not hardwired together. The advantage of this approach is that the component symbol does not change and can be updated from the library at a later date. This approach is the best choice for a complex component, such as an FPGA, where physically moving two pins on the symbol could result in an I/O bank-based symbol presenting incorrectly.
**Changing Schematic Pins** – enable to allow swapping of net labels on the wires attached to the pins of a component. Swapping Pins will be the only option available when nets have been physically hardwired to a component. This method can be used on simple components (such as a resistor array) or where there is no alternative because of the structure of the schematic design. Swapping the pins will always work on the schematic, but it may mean that the instance of the component symbol is no longer the same as it was defined in the library. In this situation, it means the symbol can no longer be updated from the library without destroying swapping information. It also means that other instances of the same component in this design will have a different pin arrangement, which could be a source of confusion to someone reading the schematic.
### General
Automatic Sheet Numbering – enable this option to automatically number the schematic sheets in this project. This allows control over the sheet designation and stores them as parameters within the respective schematic documents.
**Automatic Cross References** – enable this option to automatically add port, off sheet connectors and sheet entries cross-referencing information to all source schematic documents in the active project. This feature helps trace net connectivity in a non-hierarchical design. Cross Reference values are displayed in the *Properties* panel for [Ports](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs#port) , [Off Sheet Connectors](/documentation/altium-designer/schematic/creating-circuit-connectivity#off_sheet_connector) , and [Sheet Entries](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs#sheet_entry) , simplifying the task of identifying the Cross Reference(s) being applied to the selected Port or Off Sheet Connector.
New Indexing of Sheet Symbols – enable to use any digit or number as the first or last index of a repeated Sheet Symbol, including 0. Negative numbers are not allowed. The last index must always be larger than the first index.
### Cross References
Sheet Style – choose one of the following sheet styles for the cross referencing of ports on a schematic sheet or schematic sheets within a project.
 
 
N
o
n
e
 
–
 
n
o
 
s
h
e
e
t
 
s
t
y
l
e
 
i
s
 
a
d
d
e
d
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
 
o
f
 
a
l
l
 
p
o
r
t
s
.
 
 
N
a
m
e
 
–
 
n
a
m
e
s
 
o
f
 
t
h
e
 
s
h
e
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
 
p
o
r
t
s
 
a
r
e
 
l
i
n
k
e
d
 
t
o
 
a
r
e
 
a
d
d
e
d
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
s
.
 
 
N
u
m
b
e
r
 
–
 
t
h
e
 
s
h
e
e
t
 
n
u
m
b
e
r
s
 
o
f
 
t
h
e
 
s
h
e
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
 
p
o
r
t
s
 
a
r
e
 
l
i
n
k
e
d
 
t
o
 
a
r
e
 
a
d
d
e
d
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
s
.
Location Style – choose one of the following location styles for the cross referencing of ports on a schematic sheet or schematic sheets within a project.
 
 
N
o
n
e
 
–
 
n
o
 
l
o
c
a
t
i
o
n
 
s
t
y
l
e
 
i
s
 
a
d
d
e
d
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
 
o
f
 
a
l
l
 
p
o
r
t
s
.
 
 
Z
o
n
e
 
–
 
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
 
z
o
n
e
 
n
u
m
b
e
r
i
n
g
 
(
t
h
e
 
s
h
e
e
t
 
b
o
r
d
e
r
s
 
h
a
v
e
 
t
h
e
 
z
o
n
e
s
)
 
i
s
 
a
d
d
e
d
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
s
 
o
f
 
a
l
l
 
p
o
r
t
s
 
t
h
a
t
 
a
r
e
 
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
 
t
h
e
 
p
a
r
e
n
t
 
o
b
j
e
c
t
s
 
s
u
c
h
 
a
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
 
o
f
 
s
h
e
e
t
 
s
y
m
b
o
l
s
.
 
 
L
o
c
a
t
i
o
n
 
X
,
Y
 
–
 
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
s
 
o
f
 
t
h
e
 
p
o
r
t
s
 
a
r
e
 
p
u
b
l
i
s
h
e
d
 
i
n
 
b
r
a
c
k
e
t
s
 
i
n
 
t
h
e
 
c
r
o
s
s
 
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
t
r
i
n
g
s
 
f
o
r
 
a
l
l
 
p
o
r
t
s
 
t
h
a
t
 
a
r
e
 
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
 
t
h
e
 
p
a
r
e
n
t
 
o
b
j
e
c
t
s
 
s
u
c
h
 
a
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
 
o
f
 
s
h
e
e
t
 
s
y
m
b
o
l
s
.
Follow Cross References settings in Preferences – when this option is enabled, the values of the Sheet Style and Location Style options will be inherited from the options in the Port Cross References region of the Schematic – General page of the Preferences dialog.
Display Cross References for:
 
 
P
o
r
t
s
 
–
 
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
 
m
o
d
e
 
o
f
 
d
i
s
p
l
a
y
i
n
g
 
c
r
o
s
s
 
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
 
f
o
r
 
p
o
r
t
s
.
 
 
 
 
D
i
s
a
b
l
e
d
 
–
 
n
o
 
c
r
o
s
s
 
r
e
f
e
r
e
n
c
e
 
i
s
 
a
d
d
e
d
 
t
o
 
p
o
r
t
s
.
 
 
 
 
O
n
l
y
 
R
e
l
a
t
e
d
 
S
h
e
e
t
 
E
n
t
r
y
 
–
 
d
i
s
p
l
a
y
 
c
r
o
s
s
 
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
o
 
t
h
e
 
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
 
s
h
e
e
t
 
e
n
t
r
y
 
o
n
 
t
h
e
 
p
a
r
e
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
 
s
h
e
e
t
.
 
 
 
 
O
n
l
y
 
R
e
l
a
t
e
d
 
P
o
r
t
s
 
–
 
d
i
s
p
l
a
y
 
c
r
o
s
s
 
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
 
t
o
 
t
h
e
 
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
 
p
o
r
t
s
.
 
 
 
 
S
h
e
e
t
 
E
n
t
r
y
 
&
 
P
o
r
t
s
 
–
 
d
i
s
p
l
a
y
 
c
r
o
s
s
 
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
 
t
o
 
b
o
t
h
 
s
h
e
e
t
 
e
n
t
r
y
 
a
n
d
 
p
o
r
t
s
.
 
 
O
f
f
-
s
h
e
e
t
 
C
o
n
n
e
c
t
o
r
s
 
–
 
e
n
a
b
l
e
 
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
 
d
i
s
p
l
a
y
 
c
r
o
s
s
 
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
 
f
o
r
 
o
f
f
-
s
h
e
e
t
 
c
o
n
n
e
c
t
o
r
 
o
b
j
e
c
t
s
.
 
 
S
h
e
e
t
 
E
n
t
r
i
e
s
 
–
 
e
n
a
b
l
e
 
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
 
d
i
s
p
l
a
y
 
c
r
o
s
s
 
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
 
f
o
r
 
s
h
e
e
t
 
e
n
t
r
y
 
o
b
j
e
c
t
s
.
### Diff Pairs
Custom Diff Pair Suffix Grid – lists the default differential pair suffixes ( _P / _N ) and all defined custom differential pair suffixes, in terms of: To modify a custom suffix, click it in the grid and type in the desired suffix. The first character of a custom suffix must be the underscore character (' `_` '); it will be added automatically if not typed in. A custom suffix cannot contain spaces and other underscore characters. A custom suffix cannot be empty and must be unique (i.e. it cannot be added if already used as another suffix).
 
 
P
o
s
i
t
i
v
e
 
S
u
f
f
i
x
 
–
 
t
h
e
 
s
u
f
f
i
x
 
f
o
r
 
t
h
e
 
p
o
s
i
t
i
v
e
 
n
e
t
 
o
f
 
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
i
a
l
 
p
a
i
r
.
 
 
N
e
g
a
t
i
v
e
 
S
u
f
f
i
x
 
–
 
t
h
e
 
s
u
f
f
i
x
 
f
o
r
 
t
h
e
 
n
e
g
a
t
i
v
e
 
n
e
t
 
o
f
 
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
i
a
l
 
p
a
i
r
.
Add – click to add a new suffix pair to the list.
Remove – click to delete the selected suffix pair(s) from the list.
The default differential pair suffixes (
_P
/
_N
) cannot be modified or deleted.
Be aware that custom differential pair suffixes are not backward compatible. If this feature is used in your projects, the differential pairs using custom suffixes will not be maintained in a version of the software earlier than Altium Designer 22.3.
### xNets Creation
Sources/Destinations – define a comma-separated list of prefixes for designators of components that can be used as source or destination components in xNets.
Discretes – define a comma-separated list of prefixes for designators of components that can be used as serial components in xNets.
xNets are defined in the
Constraint Manager
when accessed from the Schematic editor:
learn more
.
**Multi-Channel**
[![The Multi-Channel tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_MultiChannel_AD22_5.webp?VersionId=tz4mjW2U4oE6xeYAn993J3A_r3DdDO6t)](../../reference-pics/Dlg_ProjectOptions_MultiChannel_AD22_5.webp?VersionId=tz4mjW2U4oE6xeYAn993J3A_r3DdDO6t)
The **Multi-Channel** tab of the *Project Options* dialog
The **Multi-Channel** tab of the *Project Options* dialog enables you to define the room naming scheme and component designator format for use with multi-channel designs. Multi-channel design is the ability to reference the same sub-sheet in the project multiple times. This can be done by placing multiple sheet symbols that reference the same sub-sheet, or by including the Repeat keyword in the designator of a Sheet Symbol to instantiate it multiple times.
Altium Designer offers true multi-channel design, meaning that you can reference single sheets repeatedly in a project. Any changes that might need to be made can be applied in one place and recompiling the project then propagates those changes through each instantiation. Altium Designer not only supports multiple channels, it also allows them to be nested.
The mapping from the single logical component on the schematic to the multiple physical instances on the PCB is controlled by the multi-channel designator scheme defined on this tab.
## Options/Controls
### Room Naming
Room Naming Style - use this field to specify the style that is to be used to name the rooms. As you select a style from the list, the image below is updated to reflect the naming convention that will appear in the design. When the design is compiled, a room is created for each sheet in the design, including each bank and each lower-level channel. There are five styles available — two flat and three hierarchical (those including path): Hierarchical channel names are formed by concatenating all channelized sheet symbol designators ( `ChannelPrefix` + `ChannelIndex` ) in the relevant channel path hierarchy.
 
 
F
l
a
t
 
N
u
m
e
r
i
c
 
W
i
t
h
 
N
a
m
e
s
 
 
F
l
a
t
 
A
l
p
h
a
 
W
i
t
h
 
N
a
m
e
s
 
 
N
u
m
e
r
i
c
 
N
a
m
e
 
P
a
t
h
 
 
A
l
p
h
a
 
N
a
m
e
 
P
a
t
h
 
 
M
i
x
e
d
 
N
a
m
e
 
P
a
t
h
**Level Separator for Paths** - use this field to specify the required character/symbol for separating the path information when using the hierarchical naming styles (those styles that include the path). By default, the underscore character ( `_` ) will be used. There is no restriction on the entry used for the level separator, although to retain visual clarity, it is advisable to keep it to a single non-alphanumeric character.
Preview - as you make changes to the Room Naming Style and/or Designator Format , the image in this region dynamically updates to reflect the naming convention that will appear in the design. The image gives an example of a 2 x 2 nested channel design. The larger cross-hatch regions represent the two upper-level channels (or banks) and the shaded regions within represent the lower-level channels (with two sample components shown in each).
### Component Naming
Designator Format - use this field to specify the format used when assigning designators to the design components. The following eight predefined formats are available from the field's drop-down list: five flat and three that can be used in a hierarchical context (containing the channel naming): The flat designator formats name each component designator in a linear progression, starting from the first channel. The hierarchical formats include the Room name ( `$RoomName` ) in the designator for a component. If the **Room Naming Style** chosen is one of the two possible flat styles, then the style for the component designator will also be flat. However, if a hierarchical style has been chosen for room naming, the component designator will also be hierarchical because the path information will be included in the format.
 
 
$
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
$
R
o
o
m
N
a
m
e
 
 
$
R
o
o
m
N
a
m
e
_
$
C
o
m
p
o
n
e
n
t
 
 
$
C
o
m
p
o
n
e
n
t
$
C
h
a
n
n
e
l
A
l
p
h
a
 
 
$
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
$
C
h
a
n
n
e
l
P
r
e
f
i
x
$
C
h
a
n
n
e
l
A
l
p
h
a
 
 
$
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
$
C
h
a
n
n
e
l
I
n
d
e
x
 
 
$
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
$
C
h
a
n
n
e
l
P
r
e
f
i
x
$
C
h
a
n
n
e
l
I
n
d
e
x
 
 
$
C
o
m
p
o
n
e
n
t
P
r
e
f
i
x
_
$
C
h
a
n
n
e
l
I
n
d
e
x
_
$
C
o
m
p
o
n
e
n
t
I
n
d
e
x
 
 
$
C
o
m
p
o
n
e
n
t
P
r
e
f
i
x
_
$
R
o
o
m
N
a
m
e
_
$
C
o
m
p
o
n
e
n
t
I
n
d
e
x
The
Room Naming Style
is only relevant for component naming if the
$RoomName
string is included in the
Designator Format
.
#### Defining Your Own Designator Format
You also can define your own component designator format by typing directly into the **Designator Format** field. The following keywords can be used when constructing the format string:
$RoomName - this is the name of the associated channel as determined by the style chosen in the Room Naming Style field.
$Component - this is the component logical designator.
$ComponentPrefix - this is the component logical designator prefix (e.g., U for U1 ).
$ComponentIndex - this is the component logical designator index (e.g., 1 for U1 ).
$ChannelPrefix - this is the logical sheet symbol designator.
$ChannelIndex - this is the channel index.
$ChannelAlpha - this is the channel index expressed as a character.
## Notes
The alpha indexing for a channel is only really useful if your design contains less than 26 channels in total or if you are using a designator format that is hierarchical in nature.
For a multi-channel design, tabs are displayed along the bottom of the schematic sheet in the design window, one for each channel (or bank). The tab names are the sheet symbol names plus the channel number, e.g., BANKA . These are the compiled views (physical views) of the design, while the logical design remains as before on the Editor tab.
**Default Prints**
[![The Default Prints tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_DefaultPrints_AD22_5.webp?VersionId=SH3ICAGfpow4QaXvF8rJvQmwLMpI9DyF)](../../reference-pics/Dlg_ProjectOptions_DefaultPrints_AD22_5.webp?VersionId=SH3ICAGfpow4QaXvF8rJvQmwLMpI9DyF)
The **Default Prints** tab of the *Project Options* dialog
The **Default Prints** tab is available when the `UI.ProjectOptions.DefaultPrints` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
The **Default Prints** tab of the *Project Options* dialog enables you to set up the default print outputs for various editors of Altium Designer. It is these nominated defaults that are used when running the following print commands from the editors' main menus:
File » Print
File » Print Preview » Print
These defaults are also applied from the *Projects* panel when using the right-click **Print** and **Print Preview** commands for a document.
The **Default Prints** tab of the *Project Options* dialog can also be accessed from the schematic editor, and PCB editor, by choosing the **File » Default Prints** command, from the main menus.
## Options/Controls
The main area of the tab presents a listing of all supported print-based outputs that can be generated from the schematic and PCB editors. Output types are grouped into the following categories:
Assembly Outputs
Documentation Outputs
Fabrication Outputs
Other Outputs
Report Outputs
Validation Outputs
For each entry, the following information is displayed:
Output Description – what is output by using this print output type.
Supports – the editor for which this print output type is supported.
**Default Print** – indicates whether this print output type is to be used as the default print type (enabled) or not (disabled). Only one print output type can be set as the default print type for each editor.
### Additional Options
Configure – click this button to access an associated dialog with which to configure the currently selected print output. The dialogs involved include:
 
 
P
r
i
n
t
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
A
s
s
e
m
b
l
y
 
D
r
a
w
i
n
g
s
,
 
C
o
m
p
o
s
i
t
e
 
D
r
a
w
i
n
g
,
 
P
C
B
 
P
r
i
n
t
s
,
 
P
C
B
L
I
B
 
P
r
i
n
t
s
,
 
S
c
h
e
m
a
t
i
c
 
P
r
i
n
t
s
,
 
C
o
m
p
o
s
i
t
e
 
D
r
i
l
l
 
D
r
a
w
i
n
g
,
 
D
r
i
l
l
 
D
r
a
w
i
n
g
/
G
u
i
d
e
s
,
 
F
i
n
a
l
 
A
r
t
w
o
r
k
 
P
r
i
n
t
s
,
 
P
o
w
e
r
-
P
l
a
n
e
 
P
r
i
n
t
s
,
 
a
n
d
 
S
o
l
d
e
r
/
P
a
s
t
e
 
M
a
s
k
 
P
r
i
n
t
s
.
 
 
P
C
B
 
3
D
 
P
r
i
n
t
 
S
e
t
t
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
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
P
C
B
 
3
D
 
P
r
i
n
t
s
.
 
 
P
C
B
 
3
D
 
V
i
d
e
o
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
P
C
B
 
3
D
 
V
i
d
e
o
 
o
u
t
p
u
t
s
.
 
 
P
D
F
3
D
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
P
D
F
3
D
 
a
n
d
 
P
D
F
3
D
 
M
B
A
 
o
u
t
p
u
t
s
.
 
 
A
d
v
a
n
c
e
d
 
T
e
x
t
 
P
r
i
n
t
 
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
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
R
e
p
o
r
t
 
P
r
i
n
t
s
,
 
a
n
d
 
T
e
x
t
 
P
r
i
n
t
s
.
 
D
e
f
i
n
e
 
o
p
t
i
o
n
s
 
f
o
r
 
t
h
e
 
p
r
i
n
t
e
d
 
o
u
t
p
u
t
 
(
e
.
g
.
,
 
h
e
a
d
e
r
 
a
n
d
 
p
a
g
e
/
l
i
n
e
 
n
u
m
b
e
r
i
n
g
)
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
 
a
 
p
a
r
t
i
c
u
l
a
r
 
f
o
n
t
 
b
e
 
u
s
e
d
.
 
 
W
a
v
e
 
P
r
i
n
t
 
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
 
F
o
r
m
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
S
i
m
V
i
e
w
 
P
r
i
n
t
s
.
 
 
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
p
o
r
t
 
S
e
t
u
p
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
R
e
p
o
r
t
 
B
o
a
r
d
 
S
t
a
c
k
 
o
u
t
p
u
t
s
.
 
 
R
e
p
o
r
t
 
M
a
n
a
g
e
r
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
B
i
l
l
 
o
f
 
M
a
t
e
r
i
a
l
s
 
a
n
d
 
B
O
M
 
C
o
m
p
a
r
e
 
r
e
p
o
r
t
s
.
 
 
C
o
m
m
e
n
t
 
E
x
p
o
r
t
 
C
o
n
f
i
g
u
r
a
t
i
o
n
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
a
n
 
E
x
p
o
r
t
 
C
o
m
m
e
n
t
s
 
r
e
p
o
r
t
.
 
 
D
i
f
f
e
r
e
n
c
e
s
 
S
e
t
u
p
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
a
 
D
i
f
f
e
r
e
n
c
e
s
 
R
e
p
o
r
t
.
 
 
E
l
e
c
t
r
i
c
a
l
 
R
u
l
e
s
 
C
h
e
c
k
 
S
e
t
u
p
 
d
i
a
l
o
g
 
–
 
t
o
 
c
o
n
f
i
g
u
r
e
 
a
n
 
E
l
e
c
t
r
i
c
a
l
 
R
u
l
e
s
 
C
h
e
c
k
 
v
a
l
i
d
a
t
i
o
n
 
r
e
p
o
r
t
.
Page Setup – click to access a page setup dialog for the currently selected print output. In the dialog, you can configure the printout with the chosen printer in terms of paper, scaling, and color settings. You can also access the relevant configuration dialog, the printer setup dialog, preview the printout, and ultimately print the output from the selected printer.
**Search Paths**
[![The Search Paths tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_SearchPaths_AD22_5.webp?VersionId=d7uuGgqjXXnbT5f2wkG9HLyMAJIsThEV)](../../reference-pics/Dlg_ProjectOptions_SearchPaths_AD22_5.webp?VersionId=d7uuGgqjXXnbT5f2wkG9HLyMAJIsThEV)
The **Search Paths** tab of the *Project Options* dialog
The **Search Paths** tab is available when the `UI.ProjectOptions.SearchPaths` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
The **Search Paths** tab of the *Project Options* dialog enables you to specify the search paths to library and model files for the project.
## Options/Controls
### Ordered List of Search Paths
This grid shows the ordered list of search paths for library and model files (e.g., PCB footprint libraries, Simulation and Signal Integrity models). For each path, you can specify the filter and the recursive settings.
Path - location of the search path.
Filter - the filter for the search. By default, the filter searches for all files.
Recursive - check to search all the sub-directories of the search path directory. Double-click on a search path to edit this path.
The above areas are defined using the
Edit Search Path
dialog, accessed by selecting an entry then clicking
Properties
.
Add - use to open the Edit Search Path dialog to add a new search path.
[![](../../reference-pics/EditSearchPathDlg_23_0.webp?VersionId=7aWE_85Au.1hRSdc1V8Zz99L7NAWgKqL)](../../reference-pics/EditSearchPathDlg_23_0.webp?VersionId=7aWE_85Au.1hRSdc1V8Zz99L7NAWgKqL)
The following types of files are supported: Footprint libraries ( `*.PcbLib` ), Sim model files ( `*.mdl` ), Sim subcircuit files ( `*.ckt` ) Ibis model files ( `*.ibs` ).
Enable the
Store Path as Relative
option to store the path to the nominated target folder in relation to the folder in which the design project itself resides.
Note that retrieving models can be slow if there are a large number of files in the search path folder. Also, when a large number of files are accessed over a network, system performance may be slowed.
Delete - use to remove a selected search path.
Properties - use to access the Edit Search Path dialog to edit the properties of the selected search path.
Move Up - use to move the selected search path up one line.
Move Down - use to move the selected search path down one line.
### Files Found on All Search Paths
This grid shows the library and model files that are found from the **Ordered List of Search Paths** list. Use the **Refresh List** button to view an updated list.
Setting up a path does not mean that the libraries on that path are installed in the project. You are only setting up 'pointers' to where those libraries reside on the hard disk.
The paths you define are local to the current project. If you want to make libraries available to each project within the application, you will need to add the libraries to the Installed Libraries list. This is a list of pointers to library files that exist on the hard disk. Adding libraries to the Installed Libraries list is a separate and distinct operation.
The search paths specified in this tab will be used in the order that they are listed. A default search path exists, which is the path to the actual project document. This default path will be searched first before searching the paths defined in the tab.
**Parameters**
[![The Parameters tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_Parameters_AD22_5.webp?VersionId=RaSG3m64Q41qOGxrOEBqyX9ZmMKOowun)](../../reference-pics/Dlg_ProjectOptions_Parameters_AD22_5.webp?VersionId=RaSG3m64Q41qOGxrOEBqyX9ZmMKOowun)
The **Parameters** tab of the *Project Options* dialog
The **Parameters** tab of the *Project Options* dialog enables you to manage parameters defined for the project, often referred to as *project-level parameters* . Parameters defined at the project level are available for use across all schematic sheets and PCB documents in the project through the use of special strings: `=<ProjectParameterName>` on a schematic (e.g., `=Project` ) and `.<ProjectParameterName>` on a PCB (e.g., `.Project` ). Parameters can be used to provide additional design information. Project-level parameters, for example, can be used in global fashion as the source for special string parametric data to be added to schematic sheets and/or the PCB document – the latter of which does not support localized parameters.
Workspace-side project parameters are saved in the Workspace with the project and can only be edited from within the Workspace's browser interface (learn more about *Editing a Project* in the [Altium 356 Workspace](/documentation/altium-365/workspace-projects#EAMP) or [On-Prem Enterprise Workspace](/documentation/enterprise-server/workspace-projects#EAMP) ). By contrast, design-side project parameters are saved in the project file ( `*.PrjPcb` ), and can be edited in Altium Designer. Workspace-side project parameters appear in the **Parameter** tab of the *Project Options* dialog with a blue icon ( ![](../../reference-pics/AD_Ico-ServerParameter.webp?VersionId=7z4JYcz2bf6Tl0wKGHrv4QCl1AiBJh.8) ) , while design-side project parameters appear with an orange icon ( ![](../../reference-pics/AD_Ico-LocalParameter.webp?VersionId=dFlYWbsxgQCSD7ScXf46Hb3BzhLFb1Cc) ).
When using the project parameter with a schematic template ( `*.SchDot` ), place the parameter as a `=<ProjectParameterName>` special string in the title block of the template.
Altium Designer supports parameters at various levels of the project – project-level parameters, document-level parameters (defined for a schematic sheet), and variant-level parameters. They also have a hierarchy, which means you can create a parameter with the same name at different levels of the project, each having different values. Altium Designer resolves this with the following order of precedence: *Variant* (highest priority) ---> *Schematic Document* ---> *Project* (lowest priority). That means the parameter value defined in the schematic document overrides the value defined in the project options, and the value defined in the variant overrides the value defined in the schematic document.
Note that schematic-level parameters are not available on the PCB or in the BOM; for these types of documents, you should use project or variant parameters.
For information about linking components to your company database, refer to the [Linking Existing Components to a Company Database using a Database Link File](/documentation/altium-designer/components-libraries/database-libraries/linking-existing-components-database-link-file) page.
## Options/Controls
Parameters Grid – the main region lists all of the parameters currently defined for the project, in terms of: A parameter can be modified with respect to either of these attributes directly in the grid.
 
 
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
 
p
a
r
a
m
e
t
e
r
.
 
 
V
a
l
u
e
 
–
 
t
h
e
 
v
a
l
u
e
 
o
f
 
t
h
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
.
**Add** – click to open the *Parameter Properties* dialog, where you may add a parameter. Use the **Name** and **Value** fields to give the parameter a meaningful name reflective of its purpose and its value, respectively. Both fields allow a maximum of 255 characters. [![The Parameter Properties dialog](../../reference-pics/Parameter_Properties3_AD18.webp?VersionId=osWQSWdkIXiAx4Q5_GqWIgb298vE66H9)](../../reference-pics/Parameter_Properties3_AD18.webp?VersionId=osWQSWdkIXiAx4Q5_GqWIgb298vE66H9)
The *Parameter Properties* dialog
Remove – click to delete the selected parameter(s) from the list of parameters. This option is unavailable for Workspace-side project parameters due to the fact that they may only be removed or edited in the Workspace.
Edit – click to open the Parameter Properties dialog, where you may modify the contents of the currently selected parameter. This option is unavailable for Workspace-side project parameters due to the fact that they may only be removed or edited in the Workspace.
Refresh – click to revert the last changes made to the design-side project parameter. For Workspace-side project parameters, click to ensure you contain the latest version of the parameter. Changes made to Workspace-side project parameters within the Workspace will not be reflected in this dialog until this option is used.
### Right-Click Menu
The following commands are available on the right-click menu:
**Edit** – use to modify the currently selected parameter in the *Parameter Properties* dialog. This command is unavailable for Workspace-side project parameters due to the fact that they may only be removed or edited in the Workspace.
**Add** – use to add a new design-side parameter to the list in the *Parameter Properties* dialog.
**Remove** – use to delete the selected parameter(s) from the list. This command is unavailable for Workspace-side project parameters as they may only be removed or edited in the Workspace.
**Copy** – use to copy the selected parameter(s) to the Windows clipboard.
**Paste** – use to paste parameter(s) on the Windows clipboard into the parameters list. This command is unavailable for Workspace-side project parameters due to the fact that they may only be removed or edited in the Workspace.
The
Copy
and
Paste
commands support the ability to define a set of parameters in an external spreadsheet (such as Microsoft Excel) and paste them into the tab. If a parameter being pasted has the same name as an existing parameter in the list, the value for the existing parameter will be overwritten with the one being pasted.
**Device Sheets**
[![The Device Sheets tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_DeviceSheets_AD22_5.webp?VersionId=VuyGV9xCbrcmOb_jQbkxg6TKtc6PPb8f)](../../reference-pics/Dlg_ProjectOptions_DeviceSheets_AD22_5.webp?VersionId=VuyGV9xCbrcmOb_jQbkxg6TKtc6PPb8f)
The **Device Sheets** tab of the *Project Options* dialog
The **Device Sheets** tab of the *Project Options* dialog enables you to specify the folders in which the device sheets can be found and their order.
## Options/Controls
Main region - lists the Device Sheet Folders paths for the current project. Check Include Sub-folders to include the sub-folders of the listed parent folders.
Move Up - use to move the selected device sheet folder up one level at a time.
Move Down - use to move the selected device sheet folder down one level at a time.
Add - use to open a dialog to search for a new folder to add.
Remove - use to remove the selected device sheet folder.
**Managed OutputJobs**
[![The Managed OutputJobs tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_ManagedOutputJobs_AD22_5.webp?VersionId=A1eVGO7WcgcPPEeFchRP88zlpZf.5D2Y)](../../reference-pics/Dlg_ProjectOptions_ManagedOutputJobs_AD22_5.webp?VersionId=A1eVGO7WcgcPPEeFchRP88zlpZf.5D2Y)
The **Managed OutputJobs** tab of the *Project Options* dialog
The **Managed OutputJobs** tab of the *Project Options* dialog allows you to configure a list of output job templates that are available through your connected Workspace to be used with the project.
## Options/Controls
Outputjob List - lists all the Workspace outputjobs in terms of Item Revision , Revision State , Description , and Name .
Add - click to open the Select configuration item (Output Jobs) dialog to select the desired outputjob(s).
Remove - click to remove the selected output job(s).
**Library Options**
[![The Library Options tab of the Project Options dialog](../../reference-pics/Dlg_ProjectOptions_LibraryOptions_AD22_5.webp?VersionId=rzopWp04FT_sxXxXETBJwzuQufEII8tv)](../../reference-pics/Dlg_ProjectOptions_LibraryOptions_AD22_5.webp?VersionId=rzopWp04FT_sxXxXETBJwzuQufEII8tv)
The **Library Options** tab of the *Project Options* dialog
The **Library Options** tab of the *Project Options* dialog allows you to select the format for an integrated library project.
## Options/Controls
Integrated Library Format
 
 
O
r
i
g
i
n
a
l
 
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
 
i
n
t
e
g
r
a
t
e
d
 
l
i
b
r
a
r
y
 
f
o
r
m
a
t
.
 
T
h
i
s
 
i
s
 
u
s
e
d
 
f
o
r
 
c
o
m
p
a
t
i
b
i
l
i
t
y
 
w
i
t
h
 
P
r
o
t
e
l
 
D
X
P
 
(
D
X
P
 
2
0
0
2
)
 
s
o
f
t
w
a
r
e
,
 
p
r
i
o
r
 
t
o
 
t
h
e
 
a
d
v
e
n
t
 
o
f
 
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
.
 
 
*
*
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
*
*
 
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
 
a
s
 
t
h
e
 
i
n
t
e
g
r
a
t
e
d
 
l
i
b
r
a
r
y
 
f
o
r
m
a
t
 
(
u
s
e
d
 
i
n
 
a
l
l
 
v
e
r
s
i
o
n
s
 
o
f
 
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
 
s
i
n
c
e
 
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
 
2
0
0
4
)
.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.