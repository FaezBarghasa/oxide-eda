# Using Find Similar Objects Tools

_Source: https://www.altium.com/documentation/altium-designer/find-similar-objects-tools_

The Find Similar Objects process uses the attributes of a target object as a reference for finding several other objects with similar characteristics. The use interface to this process is the *Find Similar Objects* dialog that can be accessed from the schematic, schematic symbol, PCB, PCB footprint, wiring diagram, and layout drawing editors in the following ways:
Select **Edit** **» Find Similar Objects** from the main menus, then click on an object in the design space. This object will be used as the template for finding similar objects.
Press `Shift+F` then click on an object in the design space to use as the template.
Right-click over the required object in the design space then choose **Find Similar Objects** from the context menu to open the *Find Similar Objects* dialog.
[![The Find Similar Objects dialog for a schematic object and a PCB object](../../reference-pics/Dlg_Find_Similar_Objects_SCH_AD23.webp)](../../reference-pics/Dlg_Find_Similar_Objects_SCH_AD23.webp) [![](../../reference-pics/Dlg_Find_Similar_Objects_PCB_AD23.webp)](../../reference-pics/Dlg_Find_Similar_Objects_PCB_AD23.webp)
The *Find Similar Objects* dialog for a schematic object and a PCB object
**Selection Tips**
Keep in mind that the current selection filter is applied ( ![](../../reference-pics/SelectionFilter.webp?s14594d1787117824730) ) , so the *Find Similar Objects* dialog will not present for object kinds that are disabled. Learn more about the [Selection Filter](/documentation/altium-designer/selection-filter) .
Polygons are only detected by the Find Similar Objects process if they are on the active layer.
Child objects (objects that belong to another object), for example the overlay tracks or the 3D body in a component, are not detected by the Find Similar Objects process. Pads are an exception to this. To target child objects, place a free object of that kind and then run the Find Similar Objects process. Child objects will be selected, and edits can be applied to them.
The data displayed in each region ( **Kind** , **Object Specific** , and **Graphical** ) of the grid depends on the object that was clicked on when the dialog was accessed.
The grid for the reference object is divided into three columns:
*Left column* - lists the names of all the attributes of the reference object.
*Center column* - lists the value of those attributes taken from the reference object. To search for objects with different values, enter the search pattern into the attribute value column directly. The '*' character can be used as a wildcard for finding any group of characters. For example, `C*` will find `C1` , `C2` , `C20` , `C397` , `Cap5` , etc. Edits made to the attribute value in the dialog will not alter the attributes of the reference object.
Right column - provides a drop-down list of options used for specifying how the associated attribute should be used to find similar objects. The options are: By default, the **Object Kind** parameter will be set to `Same` , with all other parameters set to `Any` . This basically means 'find all objects of the same kind, regardless of other parameteric values'. Make changes to narrow the search as required.
 
 
A
n
y
 
-
 
f
i
n
d
 
s
i
m
i
l
a
r
 
o
b
j
e
c
t
s
 
w
i
t
h
 
a
n
y
 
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
i
s
 
a
t
t
r
i
b
u
t
e
.
 
 
S
a
m
e
 
-
 
f
i
n
d
 
s
i
m
i
l
a
r
 
o
b
j
e
c
t
s
 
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
 
v
a
l
u
e
 
s
e
t
 
f
o
r
 
t
h
i
s
 
a
t
t
r
i
b
u
t
e
 
a
s
 
t
h
a
t
 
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
 
o
b
j
e
c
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
t
 
-
 
f
i
n
d
 
s
i
m
i
l
a
r
 
o
b
j
e
c
t
s
 
w
i
t
h
 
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
 
v
a
l
u
e
 
s
e
t
 
f
o
r
 
t
h
i
s
 
a
t
t
r
i
b
u
t
e
 
a
s
 
t
h
a
t
 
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
 
o
b
j
e
c
t
.
The options in the lower section of the *Find Similar Objects* dialog define the action to be taken for the identified items. The checkboxes and drop-down fields operate as follows once the **Apply** or **OK** button is clicked:
Zoom Matching - enable this option to have all objects matching the search criteria zoomed and centered (where possible) in the design space.
Select Matching / Select Matched - enable this option to have all objects matching the search criteria selected in the design space.
Scope (schematic, schematic symbol, wiring diagram and layout drawing editors only) - use the drop-down to determine the scope of the filtering. The options available depend on the editor you are in:
 
 
S
c
h
e
m
a
t
i
c
,
 
w
i
r
i
n
g
 
d
i
a
g
r
a
m
 
a
n
d
 
l
a
y
o
u
t
 
d
r
a
w
i
n
g
 
e
d
i
t
o
r
s
 
-
 
c
h
o
o
s
e
 
t
o
 
a
p
p
l
y
 
t
h
e
 
f
i
l
t
e
r
i
n
g
 
t
o
 
t
h
e
 
C
u
r
r
e
n
t
 
D
o
c
u
m
e
n
t
 
,
 
O
p
e
n
 
D
o
c
u
m
e
n
t
s
 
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
 
o
r
 
a
l
l
 
P
r
o
j
e
c
t
 
D
o
c
u
m
e
n
t
s
 
.
 
 
S
c
h
e
m
a
t
i
c
 
s
y
m
b
o
l
 
e
d
i
t
o
r
 
-
 
c
h
o
o
s
e
 
t
o
 
a
p
p
l
y
 
t
h
e
 
f
i
l
t
e
r
i
n
g
 
t
o
 
t
h
e
 
C
u
r
r
e
n
t
 
C
o
m
p
o
n
e
n
t
 
o
r
 
A
l
l
 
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
 
l
i
b
r
a
r
y
.
Clear Existing - enable this option to clear any existing selection or editing mask before performing the search. Disable this option if doing successive Find Similar Objects searches and it is desirable for the results to accumulate.
Whole Library (the PCB footprint editor only) - enable this option to determine the scope of the filtering, either within the active component only (disabled) or across all components in the library (enabled).
Mask Matching (schematic, schematic symbol, wiring diagram and layout drawing editors only) - enable this option to have those objects matching the search criteria appear fully visible in the design space with all non-matching objects becoming dimmed. With this option applied, non-matching objects will be unavailable for selection and editing.
**Create Expression** - enable this option to create a query expression that matches the criteria specified by the dialog, and enter it into an associated *Filter* panel. The *Filter* panel will be opened if it is not already. This option makes it possible to use the *Find Similar Objects* dialog as a quick way of constructing complicated filtering operations. Learn more about [Working with the Query Language](/documentation/altium-designer/query-language) .
Filtering drop-down (the PCB and PCB footprint editors only) - use this field to set the style of filtering applied in the design space. Choose from the following options:
 
 
`
N
o
r
m
a
l
`
 
-
 
c
h
o
o
s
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
 
h
a
v
e
 
t
h
o
s
e
 
o
b
j
e
c
t
s
 
m
a
t
c
h
i
n
g
 
t
h
e
 
s
e
a
r
c
h
 
c
r
i
t
e
r
i
a
 
a
p
p
e
a
r
 
f
u
l
l
y
 
v
i
s
i
b
l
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
.
 
T
h
e
 
a
p
p
e
a
r
a
n
c
e
 
o
f
 
n
o
n
-
m
a
t
c
h
i
n
g
 
o
b
j
e
c
t
s
 
r
e
m
a
i
n
s
 
u
n
c
h
a
n
g
e
d
.
 
 
`
M
a
s
k
`
 
-
 
c
h
o
o
s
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
 
h
a
v
e
 
t
h
o
s
e
 
o
b
j
e
c
t
s
 
m
a
t
c
h
i
n
g
 
t
h
e
 
s
e
a
r
c
h
 
c
r
i
t
e
r
i
a
 
a
p
p
e
a
r
 
f
u
l
l
y
 
v
i
s
i
b
l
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
 
w
i
t
h
 
a
l
l
 
n
o
n
-
m
a
t
c
h
i
n
g
 
o
b
j
e
c
t
s
 
b
e
i
n
g
 
m
a
d
e
 
m
o
n
o
c
h
r
o
m
e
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
 
a
p
p
l
i
e
d
,
 
n
o
n
-
m
a
t
c
h
i
n
g
 
o
b
j
e
c
t
s
 
w
i
l
l
 
b
e
 
u
n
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
e
l
e
c
t
i
o
n
 
a
n
d
 
e
d
i
t
i
n
g
.
 
 
`
D
i
m
`
 
-
 
c
h
o
o
s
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
 
h
a
v
e
 
t
h
o
s
e
 
o
b
j
e
c
t
s
 
m
a
t
c
h
i
n
g
 
t
h
e
 
s
e
a
r
c
h
 
c
r
i
t
e
r
i
a
 
a
p
p
e
a
r
 
f
u
l
l
y
 
v
i
s
i
b
l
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
 
w
i
t
h
 
a
l
l
 
n
o
n
-
m
a
t
c
h
i
n
g
 
o
b
j
e
c
t
s
 
r
e
t
a
i
n
i
n
g
 
t
h
e
i
r
 
c
o
l
o
r
s
,
 
b
u
t
 
b
e
i
n
g
 
s
h
a
d
e
d
 
(
d
i
m
m
e
d
)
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
 
a
p
p
l
i
e
d
,
 
n
o
n
-
m
a
t
c
h
i
n
g
 
o
b
j
e
c
t
s
 
w
i
l
l
 
s
t
i
l
l
 
b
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
 
f
o
r
 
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
n
d
 
e
d
i
t
i
n
g
.
Open Properties - enable to automatically open the Properties panel.
Use the **Apply** button to test and fine tune search criteria to yield the desired results, without closing the dialog.
For the schematic and schematic library editors, adjust the level of masking applied to objects not falling under the scope of the active filter, by using the slider bar - accessed from the applicable filter panel. This is only possible provided the **Create Expression** option was enabled in the *Find Similar Objects* dialog. This is needed to load the filter panel with the correct filter expression, since changing the slider position is only effected upon applying the currently defined filter (so needs to be the filter expression that was applied from the *Find Similar Objects* dialog).
For the PCB and PCB footprint editors, if the highlighting method in the dialog has been set to `Mask` , adjust the level of masking applied to objects not falling under the scope of the active filter by using the **Masked** **Objects** slider bar in the **Mask and Dim Settings** section on the **View Options** tab of the [View Configuration panel](/documentation/altium-designer/pcb/your-view-of-the-board#view_configuration_panel) . If the highlighting method in the dialog has been set to `Dim` , adjust the level of dimming applied to objects not falling under the scope of the active filter by using the **Dimmed** **Objects** slider bar in the **Mask and Dim Settings** section of the same panel.
To clear filtering currently applied to the design space through use of the Find Similar Objects feature, use the `Shift+C` shortcut. Alternatively, right-click within the design space and choose the **Clear Filter** command.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.