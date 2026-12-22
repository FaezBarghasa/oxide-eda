# Working with Graphical Tools

_Source: https://www.altium.com/documentation/altium-designer/multi-board-design/logical-system/schematic-graphical-tools_

The Multi-board Schematic editor provides a range of graphical element tools that can be used to place basic, free-form drawing elements in a multi-board schematic sheet. The type of graphical tool to be placed can be selected from the **Place** main menu.
![](../../../../reference-pics/MBS_Menu_Place_GraphicalTools.webp?s6418d1749817710069)
Place a graphic element by clicking to position its first node/point and then again to place following nodes, therefore determining its size – such as the length for a line, the radius for a circle, the distance between opposite vertices for a rectangle or text box, or the dimensions of a placed image graphic. The nodes will snap to the nodes or guidelines of other objects, and optionally, the document snap grid if enabled.
Placed graphical elements can be moved by selecting and dragging, or when multiple elements are selected. Individual nodes can also be selected and moved. Select a placed graphical element to enable more options in the *Properties* panel.
The **Line** options available in the *Properties* panel of some graphical elements define the line thickness and pattern used to render the element's line/outline. Options available in the corresponding drop-downs are defined in the **Line Styles** region of the *Properties* panel when no object is selected in the design space. For more information, refer to the [Setting Up a Multi-board Schematic Document](/documentation/altium-designer/multi-board-design/logical-system/setting-up-schematic-document#line_styles_mbs) page.
## Arc
An arc ( **Place » Arc (By Center)** or **Place » Arc (3 Points)** ) is a graphic object that can be placed on a multi-board schematic document and set to the desired arc angle, radius and line style. An arc can be placed using a center or three-point method.
![A placed arc](../../../../reference-pics/Draftsman_Arc.webp?s2328d1744637279903)
A placed arc
When a placed arc is selected, editing handles/nodes are available at its center, perimeter and start/end points.
Click and drag the arc's center node to reposition it on the drawing document.
Click and drag a start or end point node to alter the arc angle.
Click and drag the perimeter node to change the radius of the arc.
Advanced manipulation of an arc is available by pressing the `Ctrl` key while moving an editing node:
Click and drag a start or end point node to alter its location while retaining the arc angle.
Click and drag the perimeter node to alter the size of the arc while retaining its start and end points.
The visual style of a placed arc is configurable in the *Properties* panel when the arc is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Arc.webp?s5456d1749818698330) ).
The **(X/Y)** options define the X-axis and Y-axis values of the arc's center point.
The **Start Angle** and **End Angle** define the angle of the arc start and end point, respectively, relative to the arc center in the X-axis.
## Region
A region is a closed shape object that can be placed on a multi-board schematic document to indicate a specific area in a drawing. The region object shape can include angle-based curved lines and filled with a specified solid color.
![A placed region](../../../../reference-pics/MBS_Region.webp?s2466d1749826035423)
A placed region
The steps to place a region are:
1. Select the region placement command ( **Place » Region** ). The cursor will change to a crosshair, indicating region placement mode.
2. Click to place the first vertex of the region shape.
3. Move the cursor then click to place the second vertex of the region shape.
4. Continue to place further region vertices to complete the region shape.
5. After the final vertex is placed, right-click or press `Esc` to complete the region shape back to the first-placed vertex. There is no need to manually close the region as the software will automatically complete the shape by connecting the start point to the final point placed.
Straight lines will be drawn between each vertex as they are placed, however, the `Shift+Spacebar` shortcut can be used to cycle through other line options such as a 90° corner, 45° corner, curved 90° corner, or curved 45° corner. Once an option is selected, use the `Spacebar` to toggle the direction of the corner.
The size, shape, and location of a placed region can be graphically edited. Select a region by clicking on its fill or outline. Once selected, editing handles/nodes are available at each of the shape's vertices.
`Click, Hold&Drag` any part of the region, but not a node, to reposition it on the document.
`Click, Hold&Drag` a corner vertex node to move it to a new location and alter the region shape.
`Click, Hold&Drag` the center mark of a line to move that line in the perpendicular (maintaining its angle), to a new location.
`Ctrl+Click, Hold&Drag` a node to delete it from the shape or press `Delete` while dragging a node to delete it from the shape.
`Ctrl+Click, Hold&Drag` on a line, but not its center mark, to add a new node.
The visual style of a placed region is configurable in the *Properties* panel when the region is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Region.webp?s6692d1749826124175) ).
The vertex table available in the **Geometry** region of the panel provides a tabular list of each vertex (node) in the region shape in their placed order including their (X/Y) locations and associated line arc angles. Each entry may be manually edited to update the rendered region shape.
The **Arc Angle** entry will define the curve radius of the vertex connection line – from that node to the next. When edited, the resulting curve shape corresponds to the arc segment of an equivalent circle, through the specified angle ( ![](../../../../reference-pics/MBS_Pnl_Properties_Region_OutlineVertices_ArcAngle.webp?s22042d1749827789451) ). Enter a negative angle to invert the arc curve.
Using the ![](../../../../reference-pics/Draftsman_Pnl_Properties_Region_OutlineVertices_Btn_Add.webp?s306d1744708227332) button, you can duplicate the selected vertex entry, which will insert a new vertex (in the same location) into the region shape.
## Line
A line ( **Place » Line** ) is a graphic object that can be placed on a multi-board schematic document. A line object can be used to manually create custom graphics, as well as to create templates for items such as an information table, which contains specific data about the document itself.
![A placed line](../../../../reference-pics/Draftsman_Line.webp?s706d1744631689940)
A placed line
The visual style of a placed line is configurable in the *Properties* panel when the line is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Line.webp?s4298d1749819484290) ).
## Rectangle
A rectangle ( **Place » Rectangle** ) is a graphic object that can be placed on a multi-board schematic document and filled with a specified solid color.
![A placed rectangle](../../../../reference-pics/MBS_Rectangle.webp?s194d1749820182979)
A placed rectangle
The visual style of a placed rectangle is configurable in the *Properties* panel when the rectangle is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Rectangle.webp?s4998d1749820243695) ).
The **(X/Y)** options define the X-axis and Y-axis values of the rectangle's reference location, i.e., its bottom left corner position.
## Circle
A circle ( **Place » Circle** ) is a graphic object that can be placed on a multi-board schematic document and filled with a specified solid color.
![A placed circle](../../../../reference-pics/MBS_Circle.webp?s4494d1749820869939)
A placed circle
The visual style of a placed circle is configurable in the *Properties* panel when the circle is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Circle.webp?s4440d1749820942905) ).
The **(X/Y)** options define the X-axis and Y-axis values of the circle's center point.
## Text
A text box ( **Place » Text** ) is a text container object that can be placed on a multi-board schematic document.
![](../../../../reference-pics/MBS_Text.webp?s12418d1749823186677)
The text object's text string and visual style are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Text.webp?s8392d1749823281341) ).
The **(X/Y)** options define the X-axis and Y-axis values of the text box reference location, i.e., its bottom left corner position.
The **Text** field is the target field for the text string(s) that will appear in the displayed text box. Press `Shift+Enter` to add a new line.
The **Font** options define the font used for the text box string.
 
 
W
h
e
n
 
t
h
e
 
*
*
U
s
e
 
d
o
c
u
m
e
n
t
 
f
o
n
t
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
,
 
t
h
e
 
f
o
n
t
 
u
s
e
d
 
i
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
d
 
b
y
 
t
h
e
 
[
d
o
c
u
m
e
n
t
 
o
p
t
i
o
n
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
m
u
l
t
i
-
b
o
a
r
d
-
d
e
s
i
g
n
/
l
o
g
i
c
a
l
-
s
y
s
t
e
m
/
s
e
t
t
i
n
g
-
u
p
-
s
c
h
e
m
a
t
i
c
-
d
o
c
u
m
e
n
t
#
g
e
n
e
r
a
l
_
d
o
c
u
m
e
n
t
_
o
p
t
i
o
n
s
)
 
(
t
h
e
 
*
*
D
o
c
u
m
e
n
t
 
F
o
n
t
*
*
 
e
n
t
r
y
 
i
n
 
t
h
e
 
*
*
G
e
n
e
r
a
l
*
*
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
*
*
G
e
n
e
r
a
l
*
*
 
t
a
b
 
o
f
 
t
h
e
 
*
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
*
 
p
a
n
e
l
 
w
h
e
n
 
n
o
 
o
b
j
e
c
t
 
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
)
.
 
 
W
h
e
n
 
t
h
e
 
*
*
U
s
e
 
d
o
c
u
m
e
n
t
 
f
o
n
t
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
 
d
i
s
a
b
l
e
d
,
 
u
s
e
 
t
h
e
 
p
r
o
v
i
d
e
d
 
o
p
t
i
o
n
s
 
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
 
d
e
s
i
r
e
d
 
f
o
n
t
 
t
y
p
e
,
 
s
i
z
e
,
 
c
o
l
o
r
,
 
a
n
d
 
t
e
x
t
 
a
t
t
r
i
b
u
t
e
s
.
When the **Clip to bounds** option is enabled, the box text string will be automatically wrapped to remain constrained within the text box perimeter.
## Picture
A picture object ( **Place » Graphic** ) is an image container that can be placed on a multi-board schematic document and populated with a standard image file ( `*.png` , `*.jpeg` , `*.jpg` , `*.jpe` , `*.jfif` , `*.gif` , `*.bmp` ).
![A placed graphic container object with its loaded image](../../../../reference-pics/Draftsman_Graphics.webp?s2894d1744636063758)
A placed graphic container object with its loaded image
The visual style of a placed picture is configurable in the *Properties* panel when the picture is selected in the design space ( ![](../../../../reference-pics/MBS_Pnl_Properties_Graphic.webp?s4822d1749822056308) ).
The **(X/Y)** options define the X-axis and Y-axis values of the picture container's reference location, i.e., its bottom left corner position.
When the **Maintain Aspect Ratio** option is enabled, the X/Y dimensions of the picture container will scale in proportion to the aspect ratio of the source image. The source image will always fill the picture container. When disabled, the image is stretched to fit exactly into the drawn frame size.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.