# Creating Pad & Via Templates and Libraries

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/pad-via-templates-libraries_

Along with Track objects, Pads and Vias are fundamental elements of all circuit board designs. To raise the design reuse and management capabilities for Pads and Vias in PCB designs, Altium Designer supports Pad and Via template Libraries.
The concept of Pad and Via templates that can be collected in a Library is not unlike that of PCB footprint libraries, although somewhat more basic. The Pad Via Template library does not store actual Pads and Vias, rather it stores pre-configured definitions that are applied to an instance of a Pad or Via as it is placed. Saved Pad Via Template libraries can be loaded and used to place instances of predefined Pads and Vias in any PCB design or PCB footprint.
Pad Via Template libraries are another design document that can be created in Altium Designer and have the file extension `*.PvLib` . Pad Via Template libraries can be included as a project document, and if so, those templates are always available to that project through the *PCB Pad Via Templates* panel. Template libraries can also be installed in the panel, making them available to all open projects. Learn more about making templates available on the [Working with Pad Via Templates](/documentation/altium-designer/pcb/pad-via-templates) page.
Pad and Via Templates are created and edited by opening a PvLib file. The Pad and Via Templates in the PvLib are listed in the *Pad Via Library* panel, with the selected Pad or Via Template displayed in the Pad/Via Template Editor, as shown below.
| ❯ ❮ 1 Javascript ID: PvLib_Editor |
|---|
| Both Pad and Via Templates are edited by opening the PvLib file. The editor options will change to suit the type of object being edited. The Pad Template Editor is shown here. Both Pad and Via Templates are edited by opening the PvLib file. The editor options will change to suit the type of object being edited. The Via Template Editor is shown here. |
## Creating a Pad Via Template Library
A new pad/via template library can be created by the following ways:
Select File » New » Library command from the main menus and select the Pad Via Library option from the File region of the New Library dialog that opens, then click Create . The new Pad Via Template library is given a default name of PvLib1.PvLib . At this stage, the file has not been saved to the hard drive; it only exists in the computer memory. Because it is unsaved, the first time you save it, the Save As dialog will open, offering to save it to the Default Location defined on the System – Default Locations page of the Preferences dialog.
A new Pad Via Template library can also be added to the current project by right-clicking on the project in the Projects panel and selecting Add New to Project » Pad Via Library from the context menu. The file will appear in the Libraries/Pad Via Library Documents folder of the project structure. When the file is saved, the location will default to the project folder.
A Pad Via Template library can be created from the Pads and Vias in an open PCB in the [Pad & Via Templates mode of the PCB panel](/documentation/altium-designer/pcb/pad-via-templates#locating_a_pad_or_via_in_the_pcb_design_space_using_the_pcb_pad_via_templates_panel) . Using the standard Windows selection techniques, select the Pad/Via templates to be saved into the library then click the **Save as Library** button. The new PvLib will open ready for editing, but will not have been saved to the hard drive. Save the file to a suitable location, naming it as required. When the Pad Via Template library first opens in the Template editor it may show only one pad template in the *Pad Via Library* panel (the default template). If this occurs, save, close, and reopen the file to refresh the list of templates in the *Pad Via Library* panel. [![A Pad Via Template library can be created from the selected pads/vias in the current PCB.](../../../reference-pics/SaveAsLibrary_AD19.webp)](../../../reference-pics/SaveAsLibrary_AD19.webp)
A Pad Via Template library can be created from the selected pads/vias in the current PCB.
## Pad Via Library Panel
The *Pad Via Library* panel provides access to Templates contained in the active Pad Via Library. The *Pad Via Library* panel available in the pad/via template editor lists the Pad and Via templates contained in the current Pad Via Template library. The preferred units for this editing session are selected from the **Display Units** drop-down menu at the top of the panel.
[![The Pad Via Library panel](../../../reference-pics/Pad_Via_Library_Panel.webp)](../../../reference-pics/Pad_Via_Library_Panel.webp)
The *Pad Via Library* panel
### Panel Access
The panel is accessed from the Pad/Via Template Editor (having a `*.PvLib` document open as the active document in the design space) in the following ways:
Click the Panels button in the bottom-right corner of the design space then select Pad Via Library .
Click View » Panels » Pad Via Library from the main menus.
Panels can be configured to be floating in the editor space or docked to sides of the screen. If the panel is currently in a group of docked panels, use the
Pad Via Library
tab located at the bottom of the panels to bring it to the front.
### Creating a Pad or Via Template
To create a new Pad or Via template, right-click within the panel then select **Add Pad template** or **Add Via template** from the context menu. Use **Delete** to remove a template from the Library.
[![The panel provides access to Templates contained in the current Pad Via Library. Right-click to add a new Template.](../../../reference-pics/Creating_Template.webp)](../../../reference-pics/Creating_Template.webp)
The panel provides access to Templates contained in the current Pad Via Library. Right-click to add a new Template.
## Pad/Via Template Editor
The **Pad Template Editor** is used to configure the base configuration options for a Pad or Via template that can then be applied to a Pad or Via in a PCB or PCB footprint document. These include the main properties of a Pad/Via configuration, while document-specific properties are (such its position, orientation, layer, etc.,) are defined when the Pad or Via is placed in a design document.
[![The Template editor is used to configure the Pad or Via template currently selected in the Pad Via Library panel.](../../../reference-pics/PvLib_PadTemplateEditor_Properties_AD24_0.webp)](../../../reference-pics/PvLib_PadTemplateEditor_Properties_AD24_0.webp)
The Template editor is used to configure the Pad or Via template currently selected in the *Pad Via Library* panel.
The majority of Pad/Via configuration options are standard and familiar Altium Designer [Pad and Via](/documentation/altium-designer/pcb/pads-vias) settings (Size, Hole and Mask, etc.). The Pad Template editor shares a common interface design and many of the options with the Via Template editor. Each region of the template editor is described below, with the options that are specific to Pads or Vias marked as such.
### General
Name – defaults to an automatic name based on the pad/via attributes, in accordance with the IPC-7251/7351 Padstack naming conventions ( described here ). A manual name can be defined if required, and removed again by clicking the button. If a manually named template has been used in a board design and that template is then unlinked from the Template library (so its properties become editable), the manual name is replaced by the automatic name.
Description – optional description.
Pad Type (pad only) – Surface mount or Through hole.
### Hole Information
Hole Size – denoted by h<Value> in the name, diameter of the hole.
Tolerance – denoted by Tol in the name, enter the + and - hole tolerances, if required. Enter N/A if not applicable.
Hole Type (pad only) – Round, Square or Slot.
Length (pad only) – denoted by _<Value> being appended to the Hole Size in the name, length of the Square hole or Slot.
Rotation (pad only) – angle of rotation of the Square hole or Slot.
Plated (pad only) – plated, or not plated (not plated denoted by n in the name).
### Paste Mask (pad only)
Manual Expansion – check the box to define a manual expansion value that will override a design rule value when the pad is placed in a PCB design. This value is denoted by p<Value> in the pad template name.
Expansion – amount to expand (a positive value) or contract (a negative value) the opening in the Paste Mask. Could be defined as either an absolute value (mil/mm) or percentage of the pad area. When an absolute value is defined, percentage will be shown at the right of the field, and vice-versa. Uncheck the Use Paste box at the left of the field to disable use of the paste mask for the pad template.
### Solder Mask
Manual Expansion – denoted by m<Value> in the name, where m<Value> is the overall size of opening in the Solder Mask. The naming element becomes m<Value>mx<Value> if Top and Bottom expansion values are not linked.
Top/Bottom – amount of expansion, measured from the edge of the pad/via unless the Solder mask from the hole edge option is enabled.
![](../../../reference-pics/LinkTopBottomFields_AD19.webp) – Top and Bottom values are linked (same), click to define different Top and Bottom values.
Tented – enable to close the opening in the Solder Mask (size of opening is set to zero).
Solder mask from the hole edge – enable to reference the expansion value from the edge of the hole, instead of the edge of the pad/via.
### Via Types & Features (via only)
IPC 4761 Via Type – use the drop-down to select a via type according to the IPC 4761 standard, Design Guide for Protection of Printed Board Via Structures .
Grid – appears when a via type other then None is selected in the IPC 4761 Via Type drop-down. Select board Side and type in a Material for the features available according to the selected via type.
### Size and Shape
Offset From Hole Center (X/Y) (pad only) – denoted by o<Xvalue>_<Yvalue> in the name, amount that the pad hole is offset from the pad center.
Mode – type of pad/via-stack, options include Simple , Top-Middle-Bottom , or Full Stack (for pads this option is available only when the Pad Type is Through hole). Allows pads/vias to have different Size and Shape properties on the layers made available for that mode. Naming element x<Xvalue_Yvalue> added when a different size/shape is defined for the Bottom layer. Naming element z<Xvalue_Yvalue> added when a different size/shape is defined for mid layers.
Attributes on Layer – standard pad/via attributes.
 
 
*
*
S
h
a
p
e
*
*
 
(
p
a
d
 
o
n
l
y
)
 
–
 
d
e
n
o
t
e
d
 
b
y
 
*
c
<
S
i
z
e
V
a
l
u
e
>
*
 
(
c
i
r
c
u
l
a
r
)
;
 
*
s
<
S
i
z
e
V
a
l
u
e
>
*
 
(
s
q
u
a
r
e
)
 
o
r
 
*
r
<
x
S
i
z
e
V
a
l
u
e
_
y
S
i
z
e
V
a
l
u
e
>
*
 
(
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
)
 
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
 
i
f
 
X
/
Y
 
d
i
m
e
n
s
i
o
n
s
 
a
r
e
 
t
h
e
 
s
a
m
e
 
o
r
 
d
i
f
f
e
r
e
n
t
;
 
*
s
<
S
i
z
e
V
a
l
u
e
>
c
<
V
a
l
u
e
>
*
 
(
o
c
t
a
g
o
n
a
l
)
;
 
*
s
<
S
i
z
e
v
a
l
u
e
>
r
<
R
a
d
i
u
s
%
V
a
l
u
e
>
*
 
o
r
 
*
r
<
x
S
i
z
e
V
a
l
u
e
_
y
S
i
z
e
V
a
l
u
e
>
r
<
R
a
d
i
u
s
%
V
a
l
u
e
>
*
 
(
r
o
u
n
d
e
d
 
r
e
c
t
a
n
g
l
e
)
.
 
 
*
*
X
 
&
 
Y
 
S
i
z
e
*
*
 
(
p
a
d
 
o
n
l
y
)
 
–
 
d
i
m
e
n
s
i
o
n
 
o
f
 
p
a
d
 
i
n
 
t
h
e
 
X
 
&
 
Y
 
p
l
a
n
e
.
 
 
*
*
C
o
r
n
e
r
 
R
a
d
i
u
s
*
*
 
(
p
a
d
 
o
n
l
y
)
 
–
 
a
b
s
o
l
u
t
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
d
 
c
o
r
n
e
r
 
r
a
d
i
u
s
.
 
T
h
e
 
v
a
l
u
e
 
m
u
s
t
 
b
e
 
l
e
s
s
 
t
h
a
n
 
o
r
 
e
q
u
a
l
 
t
o
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
.
 
E
n
t
e
r
 
a
 
v
a
l
u
e
 
f
o
l
l
o
w
e
d
 
b
y
 
t
h
e
 
`
%
`
 
s
y
m
b
o
l
 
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
 
r
a
d
i
u
s
 
a
s
 
t
h
e
 
p
e
r
c
e
n
t
a
g
e
 
o
f
 
h
a
l
f
 
o
f
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
,
 
w
h
e
r
e
 
`
1
0
0
%
`
 
c
o
m
p
l
e
t
e
l
y
 
r
o
u
n
d
s
 
t
h
e
 
s
h
o
r
t
e
s
t
 
p
a
d
 
s
i
d
e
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
 
a
c
c
e
s
s
i
b
l
e
 
o
n
l
y
 
i
f
 
*
*
R
o
u
n
d
e
d
 
R
e
c
t
a
n
g
l
e
*
*
 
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
 
f
o
r
 
t
h
e
 
p
a
d
 
*
*
S
h
a
p
e
*
*
 
.
 
 
*
*
D
i
a
m
e
t
e
r
*
*
 
(
v
i
a
 
o
n
l
y
)
 
–
 
d
i
a
m
e
t
e
r
 
o
f
 
t
h
e
 
v
i
a
 
(
v
i
a
s
 
c
a
n
 
o
n
l
y
 
b
e
 
c
i
r
c
u
l
a
r
)
.
Thermal Relief – thermal relief settings from this pad to a surrounding polygon of the same net, clear the From Rule checkbox to edit and use these local settings.
 
 
F
r
o
m
 
R
u
l
e
 
–
 
l
o
c
a
l
 
s
e
t
t
i
n
g
s
 
a
r
e
 
n
o
t
 
a
p
p
l
i
e
d
 
w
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
,
 
c
l
e
a
r
 
t
o
 
s
e
t
 
a
n
d
 
u
s
e
 
l
o
c
a
l
 
s
e
t
t
i
n
g
s
.
 
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
–
 
s
t
y
l
e
 
o
f
 
t
h
e
r
m
a
l
 
r
e
l
i
e
f
.
 
 
A
i
r
 
G
a
p
 
–
 
d
i
s
t
a
n
c
e
 
f
r
o
m
 
t
h
e
 
p
a
d
 
e
d
g
e
 
t
o
 
t
h
e
 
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
 
p
o
l
y
g
o
n
.
 
 
C
o
n
d
u
c
t
o
r
s
 
–
 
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
o
r
s
 
f
r
o
m
 
t
h
e
 
p
a
d
 
t
o
 
t
h
e
 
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
 
p
o
l
y
g
o
n
.
 
 
W
i
d
t
h
 
–
 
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
 
c
o
n
d
u
c
t
o
r
s
 
f
r
o
m
 
t
h
e
 
p
a
d
 
t
o
 
t
h
e
 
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
 
p
o
l
y
g
o
n
.
 
 
A
n
g
l
e
 
–
 
a
n
g
u
l
a
r
 
p
a
t
t
e
r
n
 
o
f
 
t
h
e
 
r
e
l
i
e
f
 
c
o
n
d
u
c
t
o
r
s
.
Layer – layers in this padstack/viastack, available layers depend on the current Mode setting; right-click to Add, Remove or Reset the layers when Mode is Full Stack.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.