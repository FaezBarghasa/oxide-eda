# Working with Text Objects

_Source: https://www.altium.com/documentation/altium-designer/pcb/text-objects_

A Text object places a single-line string or multi-line text frame on the selected layer in a variety of display styles and formats including popular barcoding standards and QR codes. It can be user-defined text or a special type of string, referred to as a special string that can be used to display board or system information or the value of user parameters on the board. The text frame is a re-sizeable rectangular area that can contain multiple lines of text and can automatically wrap and clip text to keep it within the bounds of the frame.
[![Placed Text objects](../../../reference-pics/PCB_Text_AD24_7.webp?VersionId=TtFKOzKJ0ZgLR3v9_BOed20_aNJXggml)](../../../reference-pics/PCB_Text_AD24_7.webp?VersionId=TtFKOzKJ0ZgLR3v9_BOed20_aNJXggml)
Placed Text objects
Text objects are available for placement in both PCB and PCB footprint editors by choosing the **Place » String** or **Place » Text Frame** command from the main menus. After launching the string placement command, the cursor will change to a cross-hair and you will enter text placement mode. A text object will appear floating on the cursor:
1. Position the cursor then click or press Enter to place a text object.
2. Continue placing further text objects or right-click or press Esc to exit placement mode.
Depending on the selected placement command (
Place » String
or
Place » Text Frame
), the Text object being placed will be in
String
or
Frame
mode that can be changed in the
Properties panel
during or after placement.
Additional actions that can be performed during placement are:
Press the Spacebar to rotate the text object counterclockwise or Shift+Spacebar for clockwise rotation. Rotation is in accordance with the value for the Rotation Step defined on the PCB Editor – General page of the Preferences dialog.
Press the X or Y keys to mirror the text object along the X-axis or Y-axis.
Press the L key to flip the text object to the other side of the board.
Press the + and - keys (on the numeric keypad) to cycle forward and backward through all visible layers in the design to change placement layer quickly.
The graphical method of editing allows you to select a placed text object directly in the design space and change its location, rotation, orientation, and size.
When a text object is selected, the following editing handles are available:
![A selected Text](../../../reference-pics/Selected_String_PCB_AD21.webp?VersionId=SUYC1j64aElu9HF4WV9bDdn4WtoFgxSs)
A selected Text
Click and drag B to rotate the text object about its reference point A (denoted by the small x).
Click and drag C to resize the text object's bounding box in the vertical and horizontal directions simultaneously.
Click and drag D to resize the text object's bounding box in the vertical and horizontal directions separately.
Click anywhere on the text object away from editing handles and drag to reposition it. While dragging, the comment can be rotated or mirrored:
 
 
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
 
t
e
x
t
 
o
b
j
e
c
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
 
t
e
x
t
 
o
b
j
e
c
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
The default text for a newly-placed string object is String . Once placed (unless changed before or during placement), change this text as required using the text entry window when viewing the properties for the string through the Properties panel.
The software provides the ability to place Text objects as barcode symbols directly onto a PCB on any layer, allowing barcodes to be easily imprinted on a PCB as part of the manufacturing process. To learn more about using a Text object as a barcode, see the Adding a Barcode section of the Including Barcodes & Logos page.
The software provides the ability to place Text objects as QR codes directly onto a PCB on any layer, allowing QR codes to be easily printed on a PCB as part of the manufacturing process. To learn more about using a Text object as a QR code, see the Adding a QR Code section of the Including Barcodes & Logos page.
## Special Strings
While text objects can be used to place user-defined text on the current PCB layer, it is not *only* user-defined text that can be placed. To assist in producing documentation, the concept of *special strings* is used. These act as placeholders for design, system or project information that is to be displayed on the PCB at the time of output generation.
[![Examples of design, system, and design parameter special strings shown as source strings (the first image) and converted (the second image).](../../../reference-pics/SpecialStrings.webp?VersionId=pjaufa8jgkZQiz8CHmR.eitRjeSrbs0w)](../../../reference-pics/SpecialStrings.webp?VersionId=pjaufa8jgkZQiz8CHmR.eitRjeSrbs0w) [![](../../../reference-pics/SpecialStrings_Converted.webp?VersionId=qVuTcMgR4IHd3TNudSxOFsxw_uvekqyv)](../../../reference-pics/SpecialStrings_Converted.webp?VersionId=qVuTcMgR4IHd3TNudSxOFsxw_uvekqyv)
Examples of design, system, and design parameter special strings shown as source strings (the first image) and converted (the second image).
The special strings that are available in a PCB document come from a number of sources:
A default set of predefined special strings are provided for use with new PCB documents.
Custom special strings can be added by defining additional parameters at the project-level (these parameters are defined on the Parameters tab of the Project Options dialog) and at the variant-level (these parameters are defined in the Edit Project Variant dialog or in the Properties panel in its Variant mode in the Variant Manager ).
User Parameters added to components in the schematic domain are transferred via an ECO to become available to PCB components. If a special string that refers to a component parameter is added to a PCB footprint at the source library level, that string will be interpreted on the target mechanical layer or overlay when the PCB component is placed.
### Notes about Using Special Strings
A special string is denoted by the string starting with a . (dot) character (e.g. .Layer_Name , .Net_Count , etc). If a string starts with ".", the entire string is treated as a 'special' string. This syntax is also used when referencing a user-parameter, the parameter name is preceeded by the "." (dot) character.
To include more than one special string within a PCB text, enclose each special string within apostrophe ( ' ) characters; for example: '.Pcb_File_Name_No_Path' '.Print_Date' .
You can also use text, spaces and special characters between concatenated special strings, for example: FileName= '.Pcb_File_Name_No_Path' : PrintDate = '.Print_Date' .
Spaces and special characters can also be used within Project and Variant parameter names.
The values of some special strings can only be viewed when the relevant output is generated, including the `.Legend` , `.Plot_File_Name` , and `.Printout_Name` . Most special strings can be viewed on screen. When generating documentation for a PCB project and releasing into a Workspace, there needs to be some way of indicating which Item and Revision the documentation relates to, as well as the configuration of the design project used in the release and any applicable driving variant. A set of special strings are available to manage this, including `.PCBConfigurationName` , . `ItemAndRevision` , and `.VariantName` . These special strings are not interpreted until the time the output is generated (unless viewing the PCB in 3D, which itself is considered an output). The information supplied by using these strings can be seen on generated output including Gerber/ODB++ files, Final Artwork prints, PCB prints, PCB 3D prints, PCB 3D Video, and Assembly drawings.
Special strings are automatically converted for on-screen display. If the string cannot be converted either the value of the typed string, or a message will be displayed. For example, if the project is not under version control and the special string .VersionControl_RevNumber is placed on the PCB, the message Not in Version Control will be displayed.
To assist in identifying special strings, the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) includes a **Special Strings** option. When the option is enabled, any placed text objects that are formed from converted special strings will be superimposed (labeled) with the unconverted special string name. [![](../../../reference-pics/SpecialStringLabels_AD22.webp?VersionId=Ft7fWE.iq9Z4i5Vd3ZQhYr8Zmc0mJlJy)](../../../reference-pics/SpecialStringLabels_AD22.webp?VersionId=Ft7fWE.iq9Z4i5Vd3ZQhYr8Zmc0mJlJy)
### Placing a Special String
To use a special string on a PCB, place a text object then select one of the special string names from the Text field's drop-down ( **String** mode) or the ![](../../../reference-pics/Special_String_Dropdown.webp?VersionId=fMjSavsuq2pO_ydY7OjjFfyBpobBeCUj) drop-down ( **Frame** mode) in the *Properties* panel.
![Accessing special strings for a placed string object.](../../../reference-pics/PlaceSpecialStrings_23_8.webp?VersionId=nCdQg5kA4114N884MUuReoMjHP.Ew63u)
Accessing special strings for a placed string object.
The following are the predefined, system-based special strings available for use on a PCB document:
.Application_BuildNumber – the version of the software in which the PCB is currently loaded. When generating Gerber output, use this string to record the software build on which the design was created.
.Arc_Count – the number of arcs on the PCB.
.BlindVia_Count – the number of blind vias on the PCB.
.Board_Height – the vertical size of the PCB board.
.Board_Width – the horizontal size of the PCB board.
.BuriedVia_Count – the number of buried vias on the PCB.
.Comment – the comment string for a component (placed on any layer in the library editor as part of the component footprint).
.Component_Count – the number of components on the PCB.
.ComponentMixed_Count – the number of components with mixed pads on the PCB.
.ComponentSMD_Count – the number of components with SMD pads on the PCB.
.ComponentThru_Count – the number of components with thru-hole pads on the PCB.
.ComputerName – the name of the computer on which the software is installed and running.
.CopperInner_Weight_Max – the maximum weight of copper on inner layers.
.CopperOuter_Weight_Max – the maximum weight of copper on outer layers.
.Designator – the designator string for a component (placed on any layer in the library editor as part of the component footprint).
.Fill_Count – the number of fills on the PCB.
.Hole_Count – the number of drill holes on the PCB.
.Hole_Size_Min – the minimum hole diameter on the PCB.
.Hole_Size_Num – the number of unique hole diameters on the PCB.
.Item – the Item that the generated data relates to (e.g., D-810-2000 ). The data will be used to build that item.
.ItemAndRevision – the item and specific revision of that Item that the generated data relates to in the format <Item ID>-<Revision ID> (e.g., D-810-2000-01.A.1 ). The data will be used to build that specific revision of that particular item.
.ItemRevision – the specific revision of the Item that the generated data relates to (e.g., 01.A.1 ). The data is stored in that Item Revision within the target server.
.ItemRevisionBase – the Base Level portion of an Item Revision's naming scheme (e.g., 1 ).
.ItemRevisionLevel1 – the Level 1 portion of an Item Revision's naming scheme (e.g., A ).
.ItemRevisionLevel1AndBase – the Level 1 and Base Level portions of an Item Revision's naming scheme (e.g., A.1 ).
.ItemRevisionLevel2 – the Level 2 portion of an Item Revision's naming scheme (e.g., 01 ).
.ItemRevisionLevel2AndLevel1 – the Level 2 and Level 1 portions of an Item Revision's naming scheme (e.g., 01.A ).
.Layer_Count – the number of copper layers on the PCB.
.Layer_Name – the name of the layer on which the string is placed.
.Legend – a symbol legend for mechanical drill plots. This string is only valid when placed on the Drill Drawing layer. Note: this is a legacy feature; place a Drill Table object for more detailed drill information.
.MicroVia_Count – the number of microvias on the PCB.
.ModifiedDate – the modified date stamp of the PCB; it is automatically populated. Example: 23/09/2015 .
.ModifiedTime – the modified time stamp of the PCB; it is automatically populated.
.Net_Count – the total number of different nets on the PCB.
.Net_Names_On_Layer – the names of all nets on the specific layer. This string is only valid when placed on an internal plane layer.
.Pad_Count – the number of pads on the PCB.
.PadSMD_Count – the number of SMD pads on the PCB.
.PadThru_Count – the number of thru-hole pads on the PCB.
.Pattern – the names of the component footprints used on the PCB.
.Pcb_File_Name – the path and file name of the PCB document.
.Pcb_File_Name_No_Path – the file name of the PCB document.
.PCBConfigurationName – displays the name of the data set from which the output has been generated, as defined in the Project Releaser . Note that the names of the default Source , Fabrication and Assembly configurations cannot be edited (for example the Fabrication output will display Fabrication for the .PCBConfigurationName ). User-defined Custom configurations will display the user-defined name when this special string is used ( show image ).
.Plot_File_Name – for generated Gerber output, this string identifies the file name of the Gerber plot file. For printed output, it identifies the layer depicted within the output. For ODB++ output, it identifies the name of the parent folder in which the files are stored.
.Poly_Count – the number of polygons on the PCB (consisting of polygon pours, internal planes and split planes).
.Print_Date – the date of printing/plotting.
.Print_Scale – the printing/plot scale factor.
.Print_Time – the time of printing/plotting.
.Printout_Name – the name of the printout.
.SlotHole_Count – the number of slotted holes on the PCB.
.SolderMask_Bottom – availability of bottom solder mask. If there is no bottom solder mask layer, the parameter will have the No mask value. If there is a bottom solder mask layer but its color is not defined, the parameter will have the No color value. If there is a bottom solder mask layer with its color defined, the parameter will show the color, either its name ( Green , Black , Blue , Red , etc.) or its RGBA code (e.g., #FF0065FF ).
.SolderMask_Top – availability of top solder mask. If there is no top solder mask layer, the parameter will have the No mask value. If there is a top solder mask layer but its color is not defined, the parameter will have the No color value. If there is a top solder mask layer with its color defined, the parameter will show the color, either its name ( Green , Black , Blue , Red , etc.) or its RGBA code (e.g., #FF0065FF ).
.SquareHole_Count – the number of square holes on the PCB.
.StackedVia_Count – the number of stacked vias on the PCB.
.String_Count – the number of strings on the PCB.
.Thru_Via_Count – the number of thru-hole vias on the PCB.
.Total_Thickness – the thickness of the board.
.Total_Thickness(Board Layer Stack) – the thickness of the board layer stack.
.Track_Count – the number of tracks on the PCB.
.VariantName – the variant of the design from which the output has been created.
.VersionControl_PrjFolderRevNumber – the current revision number of the project, which is incremented whenever a full commit of the project (i.e., including the project file) is performed. Version control must be used for this string to contain any information.
.VersionControl_ProjFolderRevNumber – the current revision number of the project, which is incremented whenever a full commit of the project (i.e., including the project file) is performed. Version control must be used for this string to contain any information.
.VersionControl_ProjFolderRevNumberShort – a short Git hash format (the first eight characters) of the Project. Version control must be used for this string to contain any information.
.VersionControl_RevNumber – the current revision number of the document. Version control must be used for this string to contain any information.
.VersionControl_RevNumberShort – a short Git hash format (the first eight characters) of the current revision number of the document. Version control must be used for this string to contain any information.
.Via_Count – the number of vias on the PCB.
The full list of special strings available will also include any derived from user-defined project-level parameters.
**Text (String, Text Frame) Properties**
![The Text mode of the Properties](../../../reference-pics/Pnl_Properties_PCB_Text_AD24_9.webp?VersionId=BwRTn75RjZ6j9rai2HaeNzYlK6jDMty0)
The **Text** mode of the *Properties*
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
X
 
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
 
t
e
x
t
 
o
b
j
e
c
t
,
 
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
 
t
e
x
t
 
o
b
j
e
c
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
 
 
Y
 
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
 
t
e
x
t
 
o
b
j
e
c
t
,
 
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
 
t
e
x
t
 
o
b
j
e
c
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
Rotation - specify the rotation of the text object. The minimum angular resolution is 0.001 degrees.
## Properties
Use the **String** and **Frame** buttons to switch between single- and multi-line text editing modes:
 
 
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
 
 
 
 
*
*
T
e
x
t
*
*
 
-
 
e
n
t
e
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
 
t
e
x
t
.
 
U
s
e
 
t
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
 
l
i
s
t
 
o
f
 
a
v
a
i
l
a
b
l
e
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
s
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
 
l
i
s
t
 
o
f
 
p
r
e
d
e
f
i
n
e
d
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
s
 
a
b
o
v
e
 
f
o
r
 
a
 
l
i
s
t
 
o
f
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
s
 
a
n
d
 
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
s
 
o
f
 
e
a
c
h
.
 
 
*
*
F
r
a
m
e
*
*
 
 
 
 
*
*
T
e
x
t
*
*
 
-
 
e
n
t
e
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
 
t
e
x
t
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
1
5
/
S
p
e
c
i
a
l
_
S
t
r
i
n
g
_
D
r
o
p
d
o
w
n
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
f
M
j
S
a
v
s
u
q
2
p
O
_
y
d
Y
7
O
j
j
F
f
y
B
p
o
b
B
e
C
U
j
)
 
t
o
 
a
c
c
e
s
s
 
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
 
f
r
o
m
 
w
h
i
c
h
 
y
o
u
 
c
a
n
 
s
e
l
e
c
t
 
t
h
e
 
t
y
p
e
 
o
f
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
(
s
)
 
t
o
 
a
d
d
 
i
f
 
d
e
s
i
r
e
d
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
 
l
i
s
t
 
o
f
 
p
r
e
d
e
f
i
n
e
d
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
s
 
a
b
o
v
e
 
f
o
r
 
a
 
l
i
s
t
 
o
f
 
s
p
e
c
i
a
l
 
s
t
r
i
n
g
s
 
a
n
d
 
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
s
 
o
f
 
e
a
c
h
.
 
U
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
E
n
t
e
r
*
*
 
t
o
 
a
d
d
 
a
 
n
e
w
 
l
i
n
e
.
Layer - use the drop-down to select the desired layer. Enable Mirror if desired.
Text Height - specify the height of the string.
## Font Type
**TrueType** - select to use fonts available on your PC (in the `\Windows\Fonts` folder). TrueType fonts offer full Unicode support. By default, the software links to a used TrueType font (they are not stored in the PCB file), which means the same font must be present on each PC to which the design is moved. Alternatively, embed used TrueType fonts in the PCB file using the options in the [PCB Editor - True Type Fonts](/documentation/altium-designer/preferences/pcb-editor#true_type_fonts) page of the *Preferences* dialog, where you can also select a **Substitution Font** to be used if a non-embedded Font is not available.
 
 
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
h
e
s
e
 
c
o
n
t
r
o
l
s
 
t
o
 
s
e
t
 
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
 
a
n
d
 
v
e
r
t
i
c
a
l
 
a
l
i
g
n
m
e
n
t
 
o
f
 
t
h
e
 
t
e
x
t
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
b
o
l
d
)
 
a
n
d
/
o
r
 
*
*
*
I
*
*
*
 
(
i
t
a
l
i
c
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
 
n
e
e
d
e
d
.
 
 
*
*
I
n
v
e
r
t
e
d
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
i
s
p
l
a
y
 
t
h
e
 
t
e
x
t
 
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
;
 
y
o
u
 
c
a
n
 
c
o
n
t
r
o
l
 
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
 
u
s
i
n
g
 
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
 
*
*
W
i
d
t
h
*
*
 
a
n
d
 
*
*
H
e
i
g
h
t
*
*
 
f
i
e
l
d
s
 
t
h
a
t
 
b
e
c
o
m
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
.
**Stroke**
 
 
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
h
e
s
e
 
c
o
n
t
r
o
l
s
 
t
o
 
s
e
t
 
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
 
a
n
d
 
v
e
r
t
i
c
a
l
 
a
l
i
g
n
m
e
n
t
 
o
f
 
t
h
e
 
t
e
x
t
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
 
 
 
 
`
D
e
f
a
u
l
t
`
 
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
 
 
 
 
`
S
a
n
s
 
S
e
r
i
f
`
 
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
 
 
 
 
`
S
e
r
i
f
`
 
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
 
 
*
*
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
*
*
 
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
 
 
*
*
B
o
r
d
e
r
 
M
o
d
e
*
*
 
 
 
 
*
*
M
a
r
g
i
n
*
*
 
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
 
 
 
 
 
 
*
*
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
*
*
 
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
 
*
*
C
e
n
t
e
r
*
*
 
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
 
*
*
M
a
r
g
i
n
*
*
 
.
 
 
 
 
*
*
O
f
f
s
e
t
*
*
 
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
 
 
 
 
 
 
*
*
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
*
*
 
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
 
*
*
O
f
f
s
e
t
*
*
 
.
**BarCode** - select one of the following bar code types:
 
 
*
*
L
i
n
e
a
r
*
*
 
–
 
u
s
e
d
 
t
o
 
t
a
g
 
a
n
d
 
i
d
e
n
t
i
f
y
 
P
C
B
s
,
 
s
t
r
e
a
m
l
i
n
i
n
g
 
i
n
v
e
n
t
o
r
y
 
t
r
a
c
k
i
n
g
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
 
u
s
e
 
o
f
 
a
u
t
o
m
a
t
e
d
 
s
c
a
n
 
m
a
c
h
i
n
e
s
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
 
[
C
o
n
f
i
g
u
r
i
n
g
 
a
 
L
i
n
e
a
r
 
B
a
r
c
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
i
n
c
l
u
d
i
n
g
-
b
a
r
c
o
d
e
s
-
l
o
g
o
s
#
l
i
n
e
a
r
_
b
a
r
c
o
d
e
)
 
.
 
 
 
 
*
*
S
y
m
b
o
l
o
g
y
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
h
e
 
b
a
r
 
c
o
d
e
 
s
y
m
b
o
l
o
g
y
.
 
T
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
 
a
r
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
:
 
 
 
 
 
 
*
*
C
o
d
e
 
3
9
*
*
 
-
 
t
h
e
 
U
S
 
D
e
p
a
r
t
m
e
n
t
 
o
f
 
D
e
f
e
n
s
e
 
s
t
a
n
d
a
r
d
,
 
o
f
t
e
n
 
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
 
C
o
d
e
 
3
 
o
f
 
9
.
 
I
t
 
i
s
 
a
l
s
o
 
u
s
e
d
 
i
n
 
t
h
e
 
a
u
t
o
m
o
t
i
v
e
 
i
n
d
u
s
t
r
y
.
 
 
 
 
 
 
*
*
C
o
d
e
 
1
2
8
*
*
 
-
 
t
h
e
 
g
l
o
b
a
l
 
t
r
a
d
e
 
i
d
e
n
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
 
s
t
a
n
d
a
r
d
;
 
s
u
p
p
o
r
t
s
 
a
n
y
 
o
f
 
t
h
e
 
A
S
C
I
I
 
1
2
8
 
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
e
t
 
(
a
l
l
 
d
i
g
i
t
s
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
,
 
a
n
d
 
p
u
n
c
t
u
a
t
i
o
n
 
m
a
r
k
s
)
.
 
 
 
 
*
*
R
e
n
d
e
r
 
M
o
d
e
*
*
 
-
 
c
h
o
o
s
e
 
a
 
r
e
n
d
e
r
 
m
o
d
e
 
f
o
r
 
b
a
r
c
o
d
e
 
d
i
s
p
l
a
y
:
 
*
*
M
i
n
 
S
i
n
g
l
e
 
B
a
r
 
W
i
d
t
h
*
*
 
o
r
 
*
*
F
u
l
l
 
B
a
r
C
o
d
e
 
W
i
d
t
h
*
*
 
.
 
 
 
 
 
 
*
*
F
u
l
l
 
W
i
d
t
h
*
*
 
-
 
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
 
o
v
e
r
a
l
l
 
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
a
r
 
c
o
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
 
*
*
M
i
n
 
S
i
n
g
l
e
 
B
a
r
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
F
u
l
l
 
H
e
i
g
h
t
*
*
 
-
 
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
 
o
v
e
r
a
l
l
 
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
a
r
 
c
o
d
e
.
 
 
 
 
 
 
*
*
M
i
n
 
W
i
d
t
h
*
*
 
-
 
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
 
m
i
n
i
m
u
m
 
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
a
r
 
c
o
d
e
.
 
T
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
 
*
*
F
u
l
l
 
B
a
r
C
o
d
e
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
H
o
r
i
z
o
n
t
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
l
e
f
t
 
a
n
d
 
r
i
g
h
t
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
V
e
r
t
i
c
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
t
o
p
 
a
n
d
 
b
o
t
t
o
m
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
F
o
n
t
 
N
a
m
e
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
 
f
o
n
t
.
 
 
 
 
 
 
 
 
*
*
S
h
o
w
 
T
e
x
t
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
c
t
u
a
l
 
t
e
x
t
 
s
t
r
i
n
g
 
f
r
o
m
 
w
h
i
c
h
 
t
h
e
 
b
a
r
c
o
d
e
 
i
s
 
d
e
r
i
v
e
d
 
(
i
.
e
.
,
 
t
h
e
 
s
t
r
i
n
g
 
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
 
*
*
T
e
x
t
*
*
 
f
i
e
l
d
)
.
 
 
 
 
 
 
 
 
*
*
I
n
v
e
r
t
e
d
*
*
 
-
 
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
 
t
h
e
 
b
a
r
s
 
a
r
e
 
i
n
v
e
r
t
e
d
 
a
n
d
 
a
 
b
o
r
d
e
r
 
i
s
 
a
d
d
e
d
 
o
n
 
a
l
l
 
f
o
u
r
 
s
i
d
e
s
.
 
 
*
*
Q
R
 
C
o
d
e
*
*
 
-
 
u
s
e
d
 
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
 
a
n
d
 
p
l
a
c
e
 
a
 
2
D
 
b
a
r
c
o
d
e
 
t
h
a
t
 
c
a
n
 
b
e
 
d
i
g
i
t
a
l
l
y
 
r
e
a
d
 
b
y
 
s
m
a
r
t
p
h
o
n
e
s
 
a
n
d
 
c
o
n
t
a
i
n
s
 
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
 
j
u
s
t
 
l
i
k
e
 
b
a
r
c
o
d
e
s
.
 
Q
R
 
c
o
d
e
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
 
m
a
k
e
 
a
 
c
a
l
l
,
 
s
e
n
d
 
a
 
m
e
s
s
a
g
e
 
o
r
 
e
m
a
i
l
,
 
o
r
 
e
v
e
n
 
o
p
e
n
 
a
 
w
e
b
s
i
t
e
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
 
[
C
o
n
f
i
g
u
r
i
n
g
 
a
 
Q
R
 
C
o
d
e
 
o
r
 
D
a
t
a
 
M
a
t
r
i
x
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
i
n
c
l
u
d
i
n
g
-
b
a
r
c
o
d
e
s
-
l
o
g
o
s
#
q
r
_
c
o
d
e
_
d
a
t
a
_
m
a
t
r
i
x
)
 
.
 
 
 
 
*
*
S
i
z
e
 
M
o
d
e
*
*
 
-
 
c
h
o
o
s
e
 
a
 
m
o
d
e
 
f
o
r
 
Q
R
 
c
o
d
e
 
s
i
z
e
:
 
*
*
B
y
 
P
i
x
e
l
 
W
i
d
t
h
*
*
 
o
r
 
*
*
B
y
 
F
u
l
l
 
W
i
d
t
h
*
*
 
.
 
 
 
 
 
 
*
*
F
u
l
l
 
W
i
d
t
h
*
*
 
-
 
t
h
e
 
e
n
t
i
r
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
 
Q
R
 
c
o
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
 
*
*
B
y
 
P
i
x
e
l
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
H
o
r
i
z
o
n
t
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
l
e
f
t
 
a
n
d
 
r
i
g
h
t
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
V
e
r
t
i
c
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
t
o
p
 
a
n
d
 
b
o
t
t
o
m
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
P
i
x
e
l
 
W
i
d
t
h
*
*
 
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
 
a
 
s
i
n
g
l
e
 
p
i
x
e
l
 
o
f
 
t
h
e
 
Q
R
 
c
o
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
 
*
*
B
y
 
F
u
l
l
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
F
o
n
t
 
N
a
m
e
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
 
f
o
n
t
.
 
 
 
 
 
 
 
 
*
*
S
h
o
w
 
T
e
x
t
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
c
t
u
a
l
 
t
e
x
t
 
s
t
r
i
n
g
 
f
r
o
m
 
w
h
i
c
h
 
t
h
e
 
Q
R
 
c
o
d
e
 
i
s
 
d
e
r
i
v
e
d
 
(
i
.
e
.
,
 
t
h
e
 
s
t
r
i
n
g
 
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
 
*
*
T
e
x
t
*
*
 
f
i
e
l
d
)
.
 
 
 
 
 
 
 
 
*
*
I
n
v
e
r
t
e
d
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
v
e
r
t
 
t
h
e
 
Q
R
 
c
o
d
e
 
w
i
t
h
 
a
 
b
o
r
d
e
r
 
o
n
 
a
l
l
 
f
o
u
r
 
s
i
d
e
s
.
 
 
*
*
D
a
t
a
 
M
a
t
r
i
x
*
*
 
-
 
u
s
e
d
 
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
 
a
n
d
 
p
l
a
c
e
 
a
 
2
D
 
d
a
t
a
 
m
a
t
r
i
x
 
c
o
d
e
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
 
[
C
o
n
f
i
g
u
r
i
n
g
 
a
 
Q
R
 
C
o
d
e
 
o
r
 
D
a
t
a
 
M
a
t
r
i
x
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
i
n
c
l
u
d
i
n
g
-
b
a
r
c
o
d
e
s
-
l
o
g
o
s
#
q
r
_
c
o
d
e
_
d
a
t
a
_
m
a
t
r
i
x
)
 
.
 
 
 
 
*
*
S
i
z
e
 
M
o
d
e
*
*
 
-
 
c
h
o
o
s
e
 
a
 
m
o
d
e
 
f
o
r
 
d
a
t
a
 
m
a
t
r
i
x
 
s
i
z
e
:
 
*
*
B
y
 
P
i
x
e
l
 
W
i
d
t
h
*
*
 
o
r
 
*
*
B
y
 
F
u
l
l
 
W
i
d
t
h
*
*
 
.
 
 
 
 
 
 
*
*
F
u
l
l
 
W
i
d
t
h
*
*
 
-
 
t
h
e
 
e
n
t
i
r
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
 
d
a
t
a
 
m
a
t
r
i
x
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
 
i
f
 
*
*
B
y
 
P
i
x
e
l
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
H
o
r
i
z
o
n
t
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
l
e
f
t
 
a
n
d
 
r
i
g
h
t
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
V
e
r
t
i
c
a
l
 
M
a
r
g
i
n
*
*
 
-
 
t
h
i
s
 
f
i
e
l
d
 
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
 
o
n
 
t
h
e
 
t
o
p
 
a
n
d
 
b
o
t
t
o
m
 
e
d
g
e
s
.
 
 
 
 
 
 
*
*
P
i
x
e
l
 
W
i
d
t
h
*
*
 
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
 
a
 
s
i
n
g
l
e
 
p
i
x
e
l
 
o
f
 
t
h
e
 
d
a
t
a
 
m
a
t
r
i
x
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
 
i
f
 
*
*
B
y
 
F
u
l
l
 
W
i
d
t
h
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
.
 
 
 
 
 
 
*
*
F
o
n
t
 
N
a
m
e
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
 
f
o
n
t
.
 
 
 
 
 
 
 
 
*
*
S
h
o
w
 
T
e
x
t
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
c
t
u
a
l
 
t
e
x
t
 
s
t
r
i
n
g
 
f
r
o
m
 
w
h
i
c
h
 
t
h
e
 
d
a
t
a
 
m
a
t
r
i
x
 
i
s
 
d
e
r
i
v
e
d
 
(
i
.
e
.
,
 
t
h
e
 
s
t
r
i
n
g
 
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
 
*
*
T
e
x
t
*
*
 
f
i
e
l
d
)
.
 
 
 
 
 
 
 
 
*
*
I
n
v
e
r
t
e
d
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
v
e
r
t
 
t
h
e
 
D
a
t
a
 
M
a
t
r
i
x
 
c
o
d
e
 
w
i
t
h
 
a
 
b
o
r
d
e
r
 
o
n
 
a
l
l
 
f
o
u
r
 
s
i
d
e
s
.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.