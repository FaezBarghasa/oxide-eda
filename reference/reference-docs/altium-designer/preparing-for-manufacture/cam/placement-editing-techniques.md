# CAM Placement & Editing Techniques

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/cam/placement-editing-techniques_

## Using Cut/Copy and Paste
The CAM editor supports standard cut/copy and paste techniques using the following commands:
**Edit » Cut** (shortcut: **Ctrl+X** ) – clear the selected object(s) from the current document and copy them to the CAMtastic Editor's clipboard. After launching the command, the cursor will change to a square and you will enter cut mode. You will be prompted to select objects to include in the cut. Simply position the cursor over an object you wish to include in the selection and click. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative. Continue adding objects to the selection and then right-click to effect the cut and exit cut mode. The selected objects will be cleared from the workspace and copied to the CAMtastic Editor's clipboard. The command can be canceled at any stage before the right-click by pressing **Esc** .
**Edit » Copy** (shortcut: **Ctrl+C** (or **Ctrl+Insert** )) – copy the selected object(s) from the current document to the CAMtastic Editor's clipboard. After launching the command, the cursor will change to a square and you will enter copy mode. You will be prompted to select objects to include in the copy. Simply position the cursor over an object you wish to include in the selection and click. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative. Continue adding objects to the selection and then right-click to effect the copy and exit copy mode. The selected objects will be copied to the CAMtastic Editor's clipboard. The command can be canceled at any stage before the right-click by pressing **Esc** .
**Edit » Paste** (shortcut: **Ctrl+V** (or **Shift+Insert** )) – paste the contents of the CAMtastic Editor's internal clipboard into a CAM document. First, ensure that the document you are pasting into is not the original document from which the clipboard contents were copied, or cut from. After launching the command, the contents of the clipboard will appear floating, ready for placement. Simply move the cursor until the object(s) are in the required position, and click to effect placement. The object(s) to be pasted will not be floating directly on the cursor. The reference point for the original copy, or cut, is taken as the origin point of the originating document. Therefore, the actual contents of the clipboard may appear at some distance from the cursor, and you will need to zoom out in order to see them.
Objects copied to the clipboard using the Cut or Copy command cannot be pasted into the same document from which they were cut/copied.
Altium Designer does not use the Windows clipboard for normal cut/copy and paste operations in CAM documents. Instead, a separate internal clipboard is maintained for this document type. Also, the internal CAMtastic Editor clipboard is entirely independent of the internal clipboards used by other Altium Designer editors. You can only cut/copy and paste between CAM documents.
## Multiple Copy
To copy one or more selected objects and then paste multiple instances of the selection wherever required in the current document, choose the **Edit » Copy on Field** command from the main menus.
After launching the command, the cursor will change to a square and you will enter copy mode. The procedure involves the following sequence of actions:
1. Select the objects to include in the copy. Simply position the cursor over an object you wish to include in the selection and click. Alternatively, clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. Once all required objects are selected, right-click.
3. A bounding box will appear around the selection and you will be prompted to select a reference point. This is a coordinate relative to the selected object(s) and is used to accurately position the copies of the selection in the workspace. Position the cursor where you wish the reference point to be and click.
4. A copy of the bounding box will appear floating on the cursor - held by the reference point. Move the copy to the required location in the design space and click to place.
5. Continue placing further copies of the selection (rather like using a rubber stamp), or right-click, or press Esc , to exit.
The command can be canceled at any stage before placement of the first copy of the selection, by pressing Esc .
When choosing the reference point for the copy, and also when clicking to place copies, small white crosses will appear. These are reference point markers and can be cleared by using the View » Refresh command.
## Clear Selected Objects
To delete selected objects from the current document, choose the **Edit » Clear** command from the main menus (shortcut: **Ctrl+Delete** (or **Ctrl+E** )). After launching the command, the cursor will change to a square and you will enter deletion mode. The procedure involves the following sequence of actions:
1. Select the objects to include in the deletion. Simply position the cursor over an object you wish to include in the selection and click. Alternatively, clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. Once all required objects are selected, right-click - the selected objects will be removed from the document.
3. Continue deleting further objects, or right-click, or press Esc , to exit.
The command can be canceled at any stage before the right-click, by pressing Esc .
To delete a single segment of a polyline, use the Edit » Explode » Polylines first, before launching this command.
## Mirror Selected Objects
To mirror selected objects about a defined mirror line on the current document, choose the **Edit » Mirror** command from the main menus (shortcut: **Ctrl+M** ). After launching the command, the cursor will change to a square and you will enter mirroring mode. The procedure involves the following sequence of actions:
1. Select objects to include in the mirror operation. Simply position the cursor over an existing object that you wish to include in the selection and click. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. Once all required objects have been selected, right-click.
3. You will now be prompted to select the first point for the mirror line. Position the cursor at the required location and click.
4. You will then be prompted to select the second point for the mirror line. As you move the cursor, a guide line will appear. Movement is restricted to vertical or horizontal planes only. When you have sized the mirror line as required, click again. A dialog will appear asking whether you wish to delete old objects. Clicking Yes will place the mirrored copy of the selected objects and remove the original selection. Clicking No will place the mirrored copy and leave the original objects.
5. Continue to mirror further selected objects, or right-click, or press Esc , to exit mirroring mode.
## Move Selected Objects
To move selected objects in the current document, choose the **Edit » Move** command from the main menus. After launching the command, the cursor will change to a square and you will enter movement mode. The procedure involves the following sequence of actions:
1. Click on the objects that are to be moved, making them selected. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. When all required objects have been selected, right-click. A bounding box will appear around the selection and you will be prompted to select a reference point. This is a coordinate relative to the selected object(s) and is used to accurately position the selection in the workspace.
3. Position the cursor where you wish the reference point to be, and click.
4. The bounding box will appear floating on the cursor - held by the reference point. Move the box to the required location in the workspace and click to place. The selected objects will be moved to their new position, relative to this point.
5. Continue selecting further objects to move, or right-click, or press Esc , to exit movement mode.
The command can be canceled at any stage before placement of the bounding box, by pressing Esc .
When choosing the reference point for the move and also when clicking to place the bounding box, small white crosses will appear. These are reference point markers and can be cleared by using the View » Refresh command.
## Rotate Selected Objects
To rotate selected objects about a specified rotation 'base' point, in the current document, choose the **Edit » Rotate** command from the main menus (shortcut: **Ctrl+R** ). After launching the command, the cursor will change to a square and you will enter rotation mode. The procedure involves the following sequence of actions:
1. Click on the objects that are to be rotated, making them selected. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. When all required objects have been selected, right-click.
3. You will then be prompted to select a base point. This is the point about which rotation will occur. Move the cursor to the required location and click to define this base point.
4. The Enter Value dialog will now appear, from where you can enter a value for the rotation, in degrees. Enter a positive value for anti-clockwise rotation, or a negative value for clockwise rotation. After clicking OK , the selection will be rotated about the base point, and by the rotation angle specified.
5. Continue selecting further objects to rotate, or right-click, or press Esc , to exit rotation mode.
## Object Selection Tools
When in editing mode (carrying out an editing operation), you can use a number of techniques to select objects to act upon.
Objects will only be selected if the Add selection mode is enabled ( **Edit » Selection** **»** **Add** ). Conversely, objects will only be deselected from an existing selection, if the Remove selection mode is enabled ( **Edit » Selection** **»** **Remove** ). When in respective mode, you are free to add further or remove objects to/from your current selection, simply by positioning the cursor over individual objects and clicking, or by dragging a selection box around a group of objects.
The objects that can be added will depend on the selection modes enabled - Flash/Point and/or Draws.
To toggle the Flash/Point selection mode ON or OFF, use the Edit » Selection » Flash command from the main menus (shortcut: Ctrl+F ). With this mode turned on, you can include flash/drill point objects in your selection.
To toggle the Draws selection mode ON or OFF, the Edit » Selection » Trace command from the main menus (shortcut: Ctrl+T ). With this mode turned on, you can include non-flashed objects in your selection.
You may have Draws and/or Flash/Point selection modes turned ON, but you cannot have both modes turned OFF at the same time.
Use the following command from the **Edit » Selection** menu for object selection:
Edit » Selection » All – select all objects in the current document, on all enabled layers.
Edit » Selection » Display – select all objects that are displayed within the bounds of the design space.
Edit » Selection » Window – select design objects within a user-defined area. After launching the command, the cursor will change to a crosshair and you will be prompted to select the first corner of the selection area. Position the cursor and click to anchor this corner. You will then be prompted to select the second corner. Move the cursor to size the selection area and click to anchor this corner. All objects that fall completely within this defined area will become selected.
Edit » Selection » Crossing Window (shortcut: Alt+C ) – select design objects within a user-defined area. The objects do not have to be wholly inside the defined boundaries of the area. After launching the command, the cursor will change to a crosshair and you will be prompted to select the first corner of the selection area. Position the cursor and click to anchor this corner. You will then be prompted to select the second corner. Move the cursor to size the selection area and click to anchor this corner. All objects that fall completely, or partially inside this defined area, will become selected.
Edit » Selection » Previous (shortcut: Alt+P ) – reselect the objects that were part of the previous selection, if you have previously carried out an action that involved making a selection of objects. Using this command during a current selection, where one or more objects have already been selected, will add the objects in the previous selection to the total selection.
Edit » Selection » Object (shortcut: Alt+O ) – select objects in the design space, one at a time. After launching the command, the cursor will change to a small square and you will enter single object selection mode. Simply position the cursor over an object to be selected, and click. Continue adding further objects to the selection as required.
Using the *Selection Filter* dialog accessed by choosing the **Edit » Selection** **»** **Filter** command from the main menus, you can define a filter to select particular objects associated with particular Dcodes, and located on specified layers.
The top half of the dialog is used to define Dcode(s) and Layer(s) to be used in the filter. You can specify individual Dcodes and layers, or ranges, separated by commas. For example, to apply the filter to layers 2, 6 and layers 9 through 15, you would enter:
`2,6,9-15`
You can also specify Dcodes and layers that you don't want to be included, using the exclamation mark as a prefix. Using the above example, if you did not really want to apply the filter to layers 11 and 12, you would enter:
`2,6,9-15,!11-12`
Leave a field blank if you want to apply the filter to all Dcodes or layers.
Use the bottom half of the dialog to determine the type of objects you wish the selection filter to be applied to - either flashes, traces (draws), or both.
After defining the filter as required, clicking **OK** will take you back into the main design workspace, where you will be prompted to select objects. Simply drag a selection box around the entire design. Only those objects that fall under the scope of the selection filter will become selected.
When specifying Dcodes for the filter, do not enter the `D` prefix.
## Object Placement
Objects will be drawn using the current DCode. Set the required DCode in the DCode field on the CAMtastic panel.
Objects will be drawn on the current layer. The current layer is displayed on the CAMtastic panel at the top of the layers list. Double-clicking on any layer in the layers list will cause it to become the current layer.
### Flash
A flash is a single placement of any aperture. To place flash objects on the current document, choose the **Place » Flash** command from the main menus. After launching the command, you will enter flash placement mode. Simply place the cursor at the required position in the workspace and click to effect placement.
Continue placing further flashes or right-click, or press **Esc** , to exit flash placement mode.
### Text
To place text objects on the current document, choose the **Place » Text** command from the main menus. After launching the command, you will enter text placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to determine the insertion point for the text.
2. The Draw Text dialog appears. Use this dialog to define the font to be used - either Standard or TrueType - the appearance of the text, and the actual content of the text. After clicking OK , the text will be placed on the document, in accordance with the options you have defined.
3. Continue placing further text objects or right-click, or press Esc , to exit text placement mode.
Standard fonts are single stroke fonts described by an AutoCAD Text/Shape file ( *.shx ). The Draw Text dialog enables you to browse to, and associate, a .shx file.
The content for the text can be imported from a text file ( *.txt ).
#### Explode Text to Base Objects
To convert a text object into its constituent base objects, choose the **Edit » Explode** **»** **Text** command from the main menus. After launching the command, the cursor will change to a square and you will enter text explode mode. You will be prompted to select text objects to include in the explode. Simply position the cursor over a text object you wish to include in the selection and click. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
Continue adding text objects to the selection and then right-click. The selected text objects will be converted to their constituent base objects.
The command can be canceled at any stage before the initial right-click by pressing Esc .
All exploded text objects can be restored by using the Undo command.
### Line
To place line objects on the current document, choose the **Place » Line** command from the main menus. After launching the command, you will enter line placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the starting point for the line.
2. Move the cursor and click to place a second point for the line.
3. Continue placing further vertices for the line, clicking to define each new vertex, or right-click, or press Esc , to exit line placement mode.
Placing a line using this command actually places a series of individual line segments, as opposed to a polyline object, which is considered a single object for selection and editing purposes (unless exploded into its constituent line segments).
The individual segments of a line can be joined to create a polyline object.
You can change the current DCode and/or the current layer - via the CAMtastic panel - whilst placing the line. The change will affect only the subsequent segments of line that you place.
### Polyline
Polylines are useful if you need to close the line or insert arcs as part of the line, both of which cannot be achieved using standard lines. To place polyline objects onto the current document, choose the **Place » Polyline** command from the main menus. After launching the command, you will enter polyline placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the start of the polyline.
2. Move the cursor and click again to place the next vertex point in the polyline.
3. Continue placing further vertices, clicking each time, until the desired shape for the polyline has been achieved.
4. Right-click to pop-up a menu offering a variety of commands that can be applied while in polyline placement mode. The following commands are available from the menu:
  End - ends placement of this specific polyline at the last placed vertex point, without closing it.
  **Close** - closes the line by drawing a line from the last point placed to the starting point and ends placement of this specific polyline. A polyline must have a least three defined vertices before it can be closed.
  Change to Line - changes placement mode from drawing arcs to drawing straight lines.
  **Change to Arc** - changes placement mode from drawing lines to drawing arcs. At least the first two vertices must have been placed in line mode when defining the polyline, before you can change to arc mode.
  Draw Arc Clockwise - draws arc from previous vertex in clockwise direction.
  Draw Arc C-Clockwise - draws arc from previous vertex in counter-clockwise direction.
  Undo Polyline Changes - deletes the current polyline, remaining in polyline placement mode, effectively allowing you to start placement afresh.
  Snap Change - enables/disables the snap mode during polyline placement.
  Cancel Action - deletes the current polyline and exits polyline placement mode.
5. If ending or closing the polyline, or if undoing changes, you will remain in placement mode. Continue placing further polyline objects, or press **Esc** to exit polyline placement mode. Alternatively, right-click and select **Cancel Action** from the pop-up menu.
A polyline must have at least two distinct vertices before it can be ended.
A polyline must have at least three distinct vertices before it can be closed.
A polyline is considered a single object for selection and editing purposes, unless exploded into its constituent line segments.
The individual segments of a standard line can be joined to create a polyline object.
You can change the current DCode and/or current layer - via the CAMtastic panel - whilst placing the polyline. The change will affect the whole polyline.
#### Explode Polylines
To convert a polyline object into its constituent single line objects, choose the **Edit » Explode** **»** **Polylines** command from the main menus. After launching the command, the cursor will change to a square and you will enter polyline explode mode. The procedure involves the following sequence of actions:
1. Select polyline objects to include in the explode. Simply position the cursor over a polyline object you wish to include in the selection and click. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. Once all polyline objects are selected, right-click. The selected polyline objects will be converted to their constituent single line objects.
3. Continue selecting further polyline objects to explode, or right-click, or press Esc , to exit polyline explode mode.
The command can be canceled at any stage before the initial right-click by pressing Esc .
All exploded custom aperture objects can be restored by using the Undo command.
### Rectangle
To place rectangle objects on the current document, choose the **Place » Rectangle** command from the main menus. After launching the command, you will enter rectangle placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the first corner of the rectangle.
2. Move the cursor - the rectangle will size accordingly - to the required location for the opposite corner of the rectangle, and click again to complete placement of the rectangle.
3. Continue placing further rectangles or right-click, or press Esc , to exit rectangle placement mode.
### Ellipse
To place elliptical-shaped objects on the current document, choose the **Place » Ellipse** command from the main menus. After launching the command, you will enter ellipse placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the first corner of the ellipse.
2. Move the cursor - the ellipse will size accordingly - to the required location for the opposite corner of the ellipse, and click again to complete placement of the ellipse.
3. Continue placing further ellipses or right-click, or press Esc , to exit ellipse placement mode.
The command can be canceled at any stage before clicking to define the opposite corner point, by right-clicking, or pressing **Esc** .
### Polygon
A polygon is a raster filled boundary that requires an outline to be made of straight lines. To place polygon objects onto the current document, choose the **Place » Polygon** command from the main menus. After launching the command, you will enter polygon placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the start point for the polygon.
2. Move the cursor and click again to place the next vertex point in the polygon boundary.
3. Continue placing further vertices, clicking each time, until the desired shape for the polygon has been achieved.
4. Right-click to complete placement and fill the polygon. There is no need to "close" the polygon as the software will automatically complete the shape by adding a line from the start point to the final point placed.
5. Continue placing further polygons, or press Esc to exit polygon placement mode.
A polygon must have at least three distinct vertices.
If you wish to place a polygon that clears all flashes and draws that fall within its boundary, place a polygon void object. A Polygon void behaves exactly the same as a polygon, but when placed, all contents within its boundary are cleared. You can put polygon voids inside a polygon.
### Polygon Void
A polygon void is a polygon that contains no flashes or draws and requires an outline to be made of straight lines. To place polygon void objects on the current document, choose the **Place » Polygon Void** command from the main menus. After launching the command, you will enter polygon placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required location in the workspace and click to anchor the start point for the polygon.
2. Move the cursor and click again to place the next vertex point in the polygon boundary.
3. Continue placing further vertices, clicking each time, until the desired shape for the polygon void has been achieved.
4. Right-click to complete placement. There is no need to "close" the polygon as the software will automatically complete the shape by adding a line from the start point to the final point placed. All flashes and draws that fall inside the boundary of the polygon will be cleared.
5. Continue placing further polygon voids, or press Esc to exit polygon placement mode.
A polygon void must have at least three distinct vertices.
A Polygon void behaves exactly the same as a polygon, but when placed, all contents within its boundary are cleared. You can put polygon voids inside a polygon.
### Arc
The CAM editor includes commands that allow placing arc objects onto the current document in different ways:
**Place » Arc** **»** **Center, Start, Sweep Angle** – the arc is drawn using two points - center and start - and a sweep angle. After launching the command, you will enter arc placement mode. Placement is made by performing the following sequence of actions: Enter a positive value for the sweep angle to draw the arc anti-clockwise from the start point. Enter a negative value to draw the arc clockwise.
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
c
e
n
t
e
r
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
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
 
a
n
d
 
c
l
i
c
k
 
a
g
a
i
n
 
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
e
q
u
i
r
e
d
 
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
 
l
o
c
a
t
i
o
n
.
 
 
3
.
 
T
h
e
 
E
n
t
e
r
 
V
a
l
u
e
 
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
,
 
p
r
o
m
p
t
i
n
g
 
y
o
u
 
t
o
 
e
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
r
 
t
h
e
 
s
w
e
e
p
 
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
 
a
r
c
.
 
E
n
t
e
r
 
t
h
e
 
v
a
l
u
e
 
r
e
q
u
i
r
e
d
 
a
n
d
 
c
l
i
c
k
 
O
K
 
.
 
T
h
e
 
a
r
c
 
w
i
l
l
 
b
e
 
d
r
a
w
n
 
a
b
o
u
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
 
p
o
i
n
t
,
 
b
e
g
i
n
n
i
n
g
 
a
t
 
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
 
a
n
d
 
s
w
e
p
t
 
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
 
a
n
g
l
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
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
a
r
c
 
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
**Place » Arc** **» Center, Start, End** – the arc is drawn using three points - center, start and end. After launching the command, you will enter arc placement mode. Placement is made by performing the following sequence of actions: The direction in which the arc is drawn - clockwise or anti-clockwise - is defined by the **Arc Direction** option, on the **CAM Editor - Drawing Modes** page of the *Preferences* dialog. You do not need to position the cursor at the location you wish to define for the end point, simply move the cursor in a clockwise (or anti-clockwise) fashion until the arc reaches the required position. The command can be canceled at any stage before clicking to define the end point, by right-clicking, or pressing **Esc** .
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
c
e
n
t
e
r
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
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
 
a
n
d
 
c
l
i
c
k
 
a
g
a
i
n
 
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
e
q
u
i
r
e
d
 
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
 
l
o
c
a
t
i
o
n
.
 
A
s
 
y
o
u
 
n
o
w
 
m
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
,
 
t
h
e
 
a
r
c
 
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
,
 
d
r
a
w
n
 
f
r
o
m
 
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
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
m
o
v
i
n
g
 
t
h
e
 
c
u
r
s
o
r
 
u
n
t
i
l
 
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
 
a
r
c
 
e
n
d
 
p
o
i
n
t
 
i
s
 
r
e
a
c
h
e
d
 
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
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
a
r
c
 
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
**Place » Arc** **» 2-Points** – the arc is drawn using two points - start and end. After launching the command, you will enter arc placement mode. Placement is made by performing the following sequence of actions: The direction in which the arc is drawn - clockwise or anti-clockwise - is defined by the **Arc Direction** option, on the **CAM Editor - Drawing Modes** page of the *Preferences* dialog. The command can be canceled at any stage before clicking to define the end point, by right-clicking, or pressing **Esc** .
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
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
 
t
o
 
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
 
e
n
d
 
p
o
i
n
t
 
p
o
s
i
t
i
o
n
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
 
t
h
e
 
c
u
r
s
o
r
,
 
t
h
e
 
a
r
c
 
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
,
 
a
n
c
h
o
r
e
d
 
b
y
 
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
.
 
W
h
e
n
 
t
h
e
 
a
r
c
 
s
i
z
e
 
a
n
d
 
o
r
i
e
n
t
a
t
i
o
n
 
a
r
e
 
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
,
 
c
l
i
c
k
 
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
 
e
n
d
 
p
o
i
n
t
 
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
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
a
r
c
 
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
**Place » Arc** **» 3-Points (Start, End, Tangent)** – the arc is drawn using three points - start, end and tangent. After launching the command, you will enter arc placement mode. Placement is made by performing the following sequence of actions: The command can be canceled at any stage before clicking to define the tangent point, by right-clicking, or pressing **Esc** .
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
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
 
t
o
 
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
 
e
n
d
 
p
o
i
n
t
 
p
o
s
i
t
i
o
n
 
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
i
s
 
p
o
i
n
t
.
 
 
3
.
 
T
h
e
 
a
r
c
 
w
i
l
l
 
n
o
w
 
a
p
p
e
a
r
,
 
a
n
c
h
o
r
e
d
 
b
y
 
t
h
e
s
e
 
t
w
o
 
p
o
i
n
t
s
 
a
n
d
 
r
e
a
d
y
 
t
o
 
b
e
 
s
i
z
e
d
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
 
i
n
 
o
r
d
e
r
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
a
r
c
 
s
i
z
e
 
y
o
u
 
r
e
q
u
i
r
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
 
d
e
f
i
n
e
 
t
h
e
 
t
a
n
g
e
n
t
 
p
o
i
n
t
 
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
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
a
r
c
 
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
**Place » Arc** **» Tangent, Tangent, Radius** – the arc is drawn using two points - tangent points that lie on two distinct reference lines - and a radius. After launching the command, you will enter arc placement mode. Placement is made by performing the following sequence of actions: An arc can only be drawn between two reference lines if those lines, when extrapolated, would intersect at a common point in the workspace (i.e. possess a common vertex). The radius entered will use the current units for the workspace - either inches or millimeters. Units can be changed either from the *CAMtastic* panel, or from the **CAM Editor - Drawing Modes** page of the *Preferences* dialog. Care should be taken when specifying the value for the radius. Remember that the arc will be drawn to satisfy the radius, whilst maintaining tangent points in both reference lines. If the radius specified is too small, the arc may not be visible as the common vertex for the lines might be located at some distance away. If the radius is too large, the arc may appear floating, unconnected to the reference lines, because the tangent points lie at an extrapolated distance along the path of the lines. If polylines are to be used for drawing an arc, only adjacent straight lines from the same polyline are eligible tangents, otherwise you must explode the polyline before using this command.
 
 
1
.
 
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
 
o
v
e
r
 
t
h
e
 
f
i
r
s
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
 
l
i
n
e
 
a
n
d
 
c
l
i
c
k
.
 
 
2
.
 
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
 
o
v
e
r
 
t
h
e
 
s
e
c
o
n
d
 
r
e
f
e
r
e
n
c
e
 
l
i
n
e
 
a
n
d
 
c
l
i
c
k
 
a
g
a
i
n
.
 
 
3
.
 
T
h
e
 
E
n
t
e
r
 
V
a
l
u
e
 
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
 
n
o
w
 
a
p
p
e
a
r
,
 
p
r
o
m
p
t
i
n
g
 
y
o
u
 
t
o
 
e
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
r
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
a
r
c
.
 
A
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
 
t
h
e
 
r
a
d
i
u
s
 
r
e
q
u
i
r
e
d
 
a
n
d
 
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
 
,
 
t
h
e
 
a
r
c
 
w
i
l
l
 
b
e
 
d
r
a
w
n
 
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
 
t
w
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
 
l
i
n
e
s
 
a
t
 
a
 
p
o
s
i
t
i
o
n
 
t
h
a
t
 
o
b
e
y
s
 
t
h
e
 
r
a
d
i
u
s
 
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
 
a
n
d
 
r
e
s
u
l
t
s
 
i
n
 
t
h
e
 
l
i
n
e
s
 
b
o
t
h
 
r
e
m
a
i
n
i
n
g
 
t
a
n
g
e
n
t
i
a
l
 
t
o
 
t
h
e
 
a
r
c
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
a
r
c
 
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
### Circle
The CAM editor includes commands that allow placing circle objects onto the current document in different ways:
**Place » Circle** **»** **Center, Tangent Point** – the circle is drawn using a center point and a graphically defined radius. After launching the command, you will enter circle placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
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
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
c
i
r
c
l
e
.
 
 
2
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
 
o
f
 
t
h
e
 
c
i
r
c
l
e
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
 
t
h
e
 
c
u
r
s
o
r
,
 
a
 
l
i
n
e
 
a
p
p
e
a
r
s
 
t
o
 
v
i
s
u
a
l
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
 
r
a
d
i
u
s
.
 
W
h
e
n
 
t
h
e
 
r
a
d
i
u
s
 
i
s
 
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
 
s
i
z
e
,
 
c
l
i
c
k
 
a
g
a
i
n
 
t
o
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
c
i
r
c
l
e
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
c
i
r
c
l
e
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
c
i
r
c
l
e
 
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
**Place » Circle** **» Center, Radius** – the circle is drawn using a center point and a numerically defined radius. After launching the command, you will enter circle placement mode. Placement is made by performing the following sequence of actions: The radius entered will use the current units for the workspace - either inches or millimeters. Units can be changed either from the *CAMtastic* panel, or from the **CAM Editor - Drawing Modes** page of the *Preferences* dialog.
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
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
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
c
i
r
c
l
e
.
 
 
2
.
 
T
h
e
 
E
n
t
e
r
 
V
a
l
u
e
 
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
,
 
p
r
o
m
p
t
i
n
g
 
y
o
u
 
t
o
 
e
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
r
 
t
h
e
 
r
a
d
i
u
s
.
 
A
f
t
e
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
 
t
h
e
 
r
a
d
i
u
s
 
r
e
q
u
i
r
e
d
,
 
c
l
i
c
k
 
O
K
 
t
o
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
c
i
r
c
l
e
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
c
i
r
c
l
e
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
c
i
r
c
l
e
 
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
**Place » Circle** **» Tangent, Tangent, Radius** – the circle is drawn using two points - tangent points that lie on two distinct reference lines - and a radius. After launching the command, you will enter circle placement mode. Placement is made by performing the following sequence of actions: A circle can only be drawn between two reference lines if those lines, when extrapolated, would intersect at a common point in the workspace (i.e. possess a common vertex). The radius entered will use the current units for the workspace - either inches or millimeters. Units can be changed either from the *CAMtastic* panel, or from the **CAM Editor - Drawing Modes** page of the *Preferences* dialog. Care should be taken when specifying the value for the radius. Remember that the circle will be drawn to satisfy the radius, whilst maintaining tangent points in both reference lines. If the radius specified is too small, the circle may not be visible, as the common vertex for the lines might be located at some distance away. If the radius is too large, the circle may appear floating, unconnected to the reference lines, because the tangent points lie at an extrapolated distance along the path of the lines. If polylines are to be used for drawing an circle, only adjacent straight lines from the same polyline are eligible tangents, otherwise you must explode the polyline before using this command.
 
 
1
.
 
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
 
o
v
e
r
 
t
h
e
 
f
i
r
s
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
 
l
i
n
e
 
a
n
d
 
c
l
i
c
k
.
 
 
2
.
 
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
 
o
v
e
r
 
t
h
e
 
s
e
c
o
n
d
 
r
e
f
e
r
e
n
c
e
 
l
i
n
e
 
a
n
d
 
c
l
i
c
k
 
a
g
a
i
n
.
 
 
3
.
 
T
h
e
 
E
n
t
e
r
 
V
a
l
u
e
 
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
 
n
o
w
 
a
p
p
e
a
r
,
 
p
r
o
m
p
t
i
n
g
 
y
o
u
 
t
o
 
e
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
r
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
c
i
r
c
l
e
.
 
A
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
 
t
h
e
 
r
a
d
i
u
s
 
r
e
q
u
i
r
e
d
 
a
n
d
 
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
 
,
 
t
h
e
 
c
i
r
c
l
e
 
w
i
l
l
 
b
e
 
d
r
a
w
n
 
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
 
t
w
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
 
l
i
n
e
s
 
a
t
 
a
 
p
o
s
i
t
i
o
n
 
t
h
a
t
 
o
b
e
y
s
 
t
h
e
 
r
a
d
i
u
s
 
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
 
a
n
d
 
r
e
s
u
l
t
s
 
i
n
 
t
h
e
 
l
i
n
e
s
 
b
o
t
h
 
r
e
m
a
i
n
i
n
g
 
t
a
n
g
e
n
t
i
a
l
 
t
o
 
t
h
e
 
c
i
r
c
l
e
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
c
i
r
c
l
e
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
c
i
r
c
l
e
 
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
**Place » Circle** **» 2-Points** – the circle is drawn using two opposite points on the circumference, whose distance defines the diameter of the circle. After launching the command, you will enter circle placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
e
 
t
h
e
 
f
i
r
s
t
 
p
o
i
n
t
 
o
n
 
t
h
e
 
c
i
r
c
u
m
f
e
r
e
n
c
e
.
 
 
2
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
 
s
e
c
o
n
d
 
p
o
i
n
t
 
o
n
 
t
h
e
 
c
i
r
c
u
m
f
e
r
e
n
c
e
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
 
t
h
e
 
c
u
r
s
o
r
,
 
a
 
l
i
n
e
 
a
p
p
e
a
r
s
 
t
o
 
v
i
s
u
a
l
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
 
c
i
r
c
l
e
,
 
t
h
e
 
m
i
d
p
o
i
n
t
 
o
f
 
w
h
i
c
h
 
w
i
l
l
 
b
e
 
t
h
e
 
c
i
r
c
l
e
'
s
 
c
e
n
t
e
r
.
 
W
h
e
n
 
t
h
e
 
d
i
a
m
e
t
e
r
 
i
s
 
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
,
 
c
l
i
c
k
 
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
 
s
e
c
o
n
d
 
c
i
r
c
u
m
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
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
c
i
r
c
l
e
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
c
i
r
c
l
e
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
c
i
r
c
l
e
 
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
**Place » Circle** **» 3-Points** – the circle is drawn using three points on the circumference. After launching the command, you will enter circle placement mode. Placement is made by performing the following sequence of actions: In order for a circle to be drawn, the three points must not be placed in a line.
 
 
1
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
e
 
t
h
e
 
f
i
r
s
t
 
p
o
i
n
t
 
o
n
 
t
h
e
 
c
i
r
c
u
m
f
e
r
e
n
c
e
.
 
 
2
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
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
 
p
o
i
n
t
 
o
n
 
t
h
e
 
c
i
r
c
u
m
f
e
r
e
n
c
e
.
 
 
3
.
 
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
t
 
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
o
s
i
t
i
o
n
 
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
 
d
e
f
i
n
e
 
t
h
e
 
t
h
i
r
d
 
p
o
i
n
t
 
o
n
 
t
h
e
 
c
i
r
c
u
m
f
e
r
e
n
c
e
.
 
T
h
e
 
c
i
r
c
l
e
 
w
i
l
l
 
b
e
 
d
r
a
w
n
 
a
f
t
e
r
 
d
e
f
i
n
i
n
g
 
t
h
i
s
 
t
h
i
r
d
 
p
o
i
n
t
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
c
i
r
c
l
e
s
 
o
r
 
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
,
 
o
r
 
p
r
e
s
s
 
E
s
c
 
,
 
t
o
 
e
x
i
t
 
c
i
r
c
l
e
 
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
### Placing a Dimension
Dimension properties including text style, height, and accuracy, can be defined on the CAM Editor - Draw Dimension page of the Preferences dialog. Changing these settings will only apply to dimensions that you are going to place, and not those that have already been placed.
All dimension values will be displayed in the current measurement units, as displayed in the CAMtastic panel (default is inches). If the current measurement units are changed (inches/mm), only subsequently placed dimension objects will be displayed in the new current units, and not those already placed.
#### Ordinate Dimension
An ordinate dimension reflects the X or Y coordinate of a position in the workspace, depending on whether the dimension is drawn vertically or horizontally. To place ordinate dimension objects on the current document, choose the **Place » Dimension** **»** **Ordinate** command from the main menus. After launching the command, you will enter dimension placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required point on, or near to, the object you wish to apply the dimension to, and click.
2. Move the cursor - the dimension extension line will size accordingly - to the position at which you wish to place the dimension text, and click to complete dimension placement.
3. Continue placing further ordinate dimensions or right-click, or press Esc , to exit dimension placement mode.
Placing a vertical ordinate dimension object will display the X-axis value. Placing a horizontal ordinate dimension object will display the Y-axis value.
#### Horizontal Dimension
A horizontal dimension reflects the horizontal distance between two specified points. To place horizontal dimension objects on the current document, choose the **Place » Dimension** **»** **Horizontal** command from the main menus. After launching the command, you will enter dimension placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required point that you wish the first extension line to extend from, and click.
2. Position the cursor at the required point that you wish the second extension line to extend from, and click.
3. Move the cursor to the position at which you wish to place the dimension text - preferably somewhere between the two defined extension lines - and click to complete dimension placement.
4. Continue placing further horizontal dimensions or right-click, or press Esc , to exit dimension placement mode.
#### Vertical Dimension
A vertical dimension reflects the vertical distance between two specified points. To place vertical dimension objects on the current document, choose the **Place » Dimension** **»** **Vertical** command from the main menus. After launching the command, you will enter dimension placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor at the required point that you wish the first extension line to extend from, and click.
2. Position the cursor at the required point that you wish the second extension line to extend from, and click.
3. Move the cursor to the position at which you wish to place the dimension text - preferably somewhere between the two defined extension lines - and click to complete dimension placement.
4. Continue placing further vertical dimensions or right-click, or press Esc , to exit dimension placement mode.
#### Radial Dimension
A radial dimension reflects the radius of an arc or circle object. To place radial dimension objects on the current document, choose the **Place » Dimension** **»** **Radius** command from the main menus. After launching the command, you will enter dimension placement mode. Placement is made by performing the following sequence of actions:
1. Position the cursor over the edge of the required arc or circle and click.
2. Move the cursor and click to position vertices that define the dimension's leader shape.
3. When the leader shape is as required, right-click to place the dimension text.
4. Continue placing further radial dimensions or right-click, or press Esc , to exit dimension placement mode.
## Object Editing Tools
### Place Array
To copy selected objects and place them in a defined array within the current document, choose the **Edit » Objects » Array** command from the main menus (shortcut: **Ctrl+A** ). After launching the command, the cursor will change to a square and you will enter array placement mode. An array is placed by performing the following sequence of actions:
1. Click on the objects that are to be included in the array, making them selected. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. When all required objects have been selected, right-click. The Edit Array dialog appears. The dialog allows you to define the number of rows and columns in the array and also to precisely define the spacing for the array, using one of two methods: Click the **Show Preview** button to expand the dialog to display the array preview window, where you can view how the array will look when placed. The preview will update as you make changes to the array settings.
  Distance - this method allows you to specify the spacing between rows and columns, in relation to the size of the image (i.e. the selection of objects). When you specify a value in a Distance field, you need to add the required spacing to the value in the Image Size field and enter this combined value as the distance. For example, if the image size is 0.5inches and you require a 200mil spacing, you would need to enter 0.7 in the corresponding Distance field.
  Gap - this method allows you to specify the direct spacing between rows and columns and therefore not dependent on the image size. For example, if you require a 200mil spacing, you would need to enter 0.2 in the corresponding Gap field.
3. After defining the array as required, click OK to effect its placement. The array starts with the original selected objects and is placed upwards and to the left.
4. Continue selecting further objects to include in further arrays, or right-click, or press Esc , to exit.
Step & Repeat codes can be used with arrays. They basically enable the use of looped code instead of rewriting identical sequences, therefore reducing the size of generated files.
Images in the array can overlap by entering a negative value for the corresponding Gap , or a value for the Distance that is less than the corresponding image size.
### Break Trace
To break a straight trace into two segments, choose the **Edit » Objects** **»** **Break** command from the main menus. After launching the command, you will enter break mode and will be prompted to select the location for the break. Simply position the cursor over the point along a straight trace - in which you wish to create the break - and click. The trace will be segmented at this point.
Continue breaking traces into further segments, or right-click, or press **Esc** , to exit break mode.
When breaking traces that are identical on multiple layers, it is advisable to temporarily enable only the layer on which you wish to make the break, and turn all other layers off. This can be quickly done from the *CAMtastic* panel, by selecting the layer to keep, and using the **Left Arrow** keyboard shortcut.
### Chamfer Trace Edges
To bevel two adjoining trace edges in the current document, choose the **Edit » Objects** **»** **Chamfer** command from the main menus. After launching the command, the *Enter Value* dialog will appear. Use the dialog to enter the X and Y distances from the intersection of the two lines, at which the new connecting line should be drawn. After clicking **OK** , the cursor will change to a square and you will be prompted to select the first line. Simply position the cursor over the line and click. You will then be prompted to select the second line. Move the cursor over the line and click again. The new connecting line will be inserted, providing the bevelled edge that connects the two original lines.
Continue to chamfer further adjacent lines, or right-click, or press **Esc** , to exit.
Separate the X and Y values in the dialog with a colon.
The chamfer distance may not exceed the extents of the selected lines.
### Extend Line
To extend one line in order to meet another, in the current document, choose the **Edit » Objects** **»** **Extend** command from the main menus. After launching the command, the cursor will change to a square and you will enter line extend mode. The procedure involves the following sequence of actions:
1. Select a target line. This is the line to which the chosen line will be extended to meet. Simply position the cursor over the required line and click.
2. Select the line that is to be extended. Again, position the cursor over the required line and click. If the line to be extended, when extrapolated, would intersect with the target line, it will be extended to connect with the target line at this intersection point. If no intersection would occur, a warning dialog appears, alerting you to this fact, and the line will not be extended.
3. Continue extending further lines, or right-click, or press Esc , to exit.
Multi-edged polylines can be specified as the target, but not as the line you wish to extend. You must explode the polyline into its constituent line segments if you need to extend one of its edges.
Arcs cannot be extended.
### Fillet
To fillet the connecting edge of adjacent lines, choose the **Edit » Objects** **»** **Fillet** command from the main menus. After launching the command, the *Enter Value* dialog will appear. Enter a value for the fillet radius and click **OK** . The cursor will change to a square and you will be prompted to select the first line. Simply position the cursor over the required line and click. You will then be prompted to select the second line. Again, position the cursor over the required line and click. The connecting edge of the lines will be rounded according to the fillet radius specified.
Continue filleting other pairs of lines, or right-click, or press **Esc** , to exit.
The adjacent lines do not necessarily need to be connected already, prior to launching this command. In the case where they are not connected, one or both lines may be extended in order for the fillet arc to fit.
The radius entered will use the current units for the workspace - either inches or millimeters. Units can be changed either from the CAMtastic panel, or the CAM Editor - Drawing Modes page of the Preferences dialog.
### Join Objects
To join together individual line, arc and polyline objects, choose the **Edit » Objects** **»** **Join** command from the main menus. After launching the command, the cursor will change to a small square and you will be prompted to select a single trace (draw) object. Simply position the cursor over a line, arc, or polyline that is part of the chain of segmented objects that you wish to join, and click. The entire chain will become highlighted, indicating that the previous individual line/arc/polyline objects have now been joined, and will be considered as a single object for editing purposes.
Continue joining together further individual trace segments, or right-click, or press **Esc** , to exit.
The two ends of individual line/arc/polyline segments must be touching precisely, otherwise the join will not be successful. A simple method for ensuring the ends are meeting is to set the
Object Snap Mode
to
End
(via the
CAMtastic
panel or the
CAM Editor - Drawing Modes
page of the
Preferences
dialog) and placing a connecting trace between the two ends.
### Modify Objects
To change the shape and/or layer for selected objects in the current document, choose the **Edit » Objects** **»** **Modify/Change** command from the main menus (shortcut: **Ctrl+D** ). After launching the command, the cursor will change to a square and you will enter modification mode. The procedure involves the following sequence of actions:
1. Click on the objects that are to be modified, making them selected. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. When all required objects have been selected, right-click. The Modify/Change dialog appears. Use the dialog to change the shape (aperture) used for the objects, and/or the layer that they are drawn on. Leave a field blank in order for no change to take place.
3. After setting the options for the change as required click OK - the selected objects will be updated according to the defined modifications.
4. Continue selecting further objects to modify, or right-click, or press Esc , to exit modification mode.
With respect to modifying the shape of the selected objects, you can either select an aperture associated to an existing DCode, or create your own, new shape. In the case of the latter, you must select an available shape from the associated drop-down list, and specify a size.
With respect to modifying the layer for the selected objects, you can either select an existing, defined layer from the associated drop-down list, or choose New Layer , whereby a new layer with a default name will be created. The name of this new layer can be changed by right-clicking on the layer entry, in the layers list of the CAMtastic panel, and choosing the Rename command from the context menu.
### Add Offset to Objects
An offset is a 'shadow' of the selected line or arc, drawn at a specified distance from the original. To place offset lines/arcs on the current document, choose the **Edit » Objects** **»** **Offset** command from the main menus. After launching the command, the *Enter Value* dialog will appear. Use this dialog to specify a value for the offset distance. After clicking **OK** , the cursor will change to a square and you will be prompted to select a single line or arc object. Simply position the cursor over the required object and click. You will then be prompted to select the side to offset. Position the cursor to one side of the line or arc and click - the offset line/arc will be drawn at the specified offset distance from the original.
Continue selecting further lines/arcs to offset (using the same distance), or right-click, or press **Esc** , to exit.
The offset distance will use the current units for the workspace - either inches or millimeters. Units can be changed either from the *CAMtastic* panel, or the **CAM Editor - Drawing Modes** page of the *Preferences* dialog.
### Scale Selected Objects
To scale selected objects in the current document, based on a specified base point and scale factor, choose the **Edit » Objects** **»** **Scale** command from the main menus (shortcut: **Ctrl+U** ). After launching the command, the cursor will change to a square and you will enter scaling mode. The procedure involves the following sequence of actions:
1. Click on the objects that are to be scaled, making them selected. Clicking away from an object allows you to drag a selection area, for including multiple objects in the selection. Selection is cumulative.
2. When all required objects have been selected, right-click.
3. You will then be prompted to select a base point. This is the point of origin for the scaling. Move the cursor to the required location and click to define this base point.
4. The Enter Value dialog will now appear, from where you can enter a value for the scale factor, in terms of a percentage. After clicking OK , a dialog will appear asking whether you wish to scale apertures. Make your decision as required - the selected objects will be scaled from the base point and in accordance with the scale factor.
5. Continue selecting further objects to scale, or right-click, or press Esc , to exit scaling mode.
The default scale factor is 100% (appearing in the dialog as 0.0). This causes no change to the size of the selected objects. Enter a number below 100 for reduction in size. Enter a number above 100 for enlargement.
### Edit Text
To edit text objects in the current document, choose the **Edit » Objects** **»** **Text** command from the main menus. After launching the command, the cursor will change to a square and you will be prompted to select the text you wish to modify. Simply position the cursor over the text string and click. The *Edit Text* dialog appears.
Use this dialog to modify text attributes such as font type (either Standard or TrueType), appearance of the text, and the actual content of the text. After clicking **OK** , the text will be changed on the document, in accordance with the options you have defined.
Continue selecting and modifying further text objects, or right-click, or press **Esc** , to exit.
If a text string has been exploded into polyline objects, or if the text was created using placed lines, this command will not be available.
If this command is used on selected drill text, the Drill Text dialog will appear, from where you can modify the height, orientation, and content of the text.
### Add, Delete, or Move a Vertex
Use the following commands to add additional vertices or to remove or move an existing vertex to line and polyline objects, in the current document:
**Edit » Vertex** **»** **Add** – after launching the command, the cursor will change to a square and you will be prompted to select the line, or polyline, that you wish to add a vertex to. Simply position the cursor over the line segment, or polyline edge, that you wish to add the vertex to, and click. You will now be prompted to select the location for the new vertex. Move the cursor - a guiding line will appear as you do so - to the required location and click to anchor the new vertex. The ends of the original line will remain anchored, but the two segments either side of the new vertex will be redrawn to join at the new vertex position. Continue adding vertices, or right-click, or press **Esc** , to exit. A single line segment will become a polyline object after adding a vertex to it. Any polyline objects that contain more than two vertices may have a vertex deleted, or removed.
**Edit » Vertex » Delete** – after launching the command, you will be prompted to select the vertex you wish to delete. Simply position the cursor over the vertex you wish to remove, and click. The vertex will be removed and the polyline will be redrawn accordingly. Continue deleting further vertices, or right-click, or press **Esc** , to exit. A line, by definition, must have at least two vertices (i.e. its end points) and therefore you cannot delete a vertex from a line that has *only* two vertices. If you click on a segment of the polyline, the oldest-placed vertex for that segment will be the one deleted.
**Edit » Vertex » Move** – after launching the command, you will be prompted to select a vertex to move. Simply position the cursor over the required vertex and click. You will now be prompted to select a new location for the vertex. Move the cursor - a guiding line will appear as you do so - to the required location and click. The polyline shape will be modified accordingly. Continue moving further vertices, or right-click, or press **Esc** , to exit. If you click on a segment of the polyline, the nearest vertex along that segment will be selected for moving and, although the whole polyline appears selected, the vertex to be moved will have a guideline attached to it. The vertices of arcs may not be moved.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.