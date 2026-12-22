# Working with Annotations

_Source: https://www.altium.com/documentation/altium-designer/draftsman/drawing-annotation_

Draftsman provides a range of additional drawing and annotation tools designed to add important information to a Draftsman drawing document. These include both automated note and highlighting systems.
The type of annotation to be placed can be selected from the **Place** main menu.
![](../../../reference-pics/Draftsman_Menu_Place_Annotations.webp?VersionId=MdB89CI7KrhLbY946q9UrqydkyjIWP9J)
## Callout
A Draftsman callout is a graphic pointer that can be placed in a document to provide information about a specific drawing location or object. The information associated with a callout may be custom text or data derived from various sources, like a BOM entry or a note item. Callouts can have one or more pointers to source points.
![Several callouts of different types placed on a board assembly view](../../../reference-pics/Draftsman_Callout.webp?VersionId=rBCgDnIFNlyRDNbRVAAkdld2qP6dKRh0)
Several callouts of different types placed on a board assembly view
The steps to place a callout are:
1. Select the callout placement command ( **Place » Annotations » Callout** ).
2. The cursor will change to a crosshair indicating callout placement mode. Position the cursor in the drawing space to choose between the two callout placement types as indicated by the cursor highlighting:
  *Object callout* – when the cursor highlights a side or corner of an object outline (such as the perimeter of a drawing view or component), the placed callout will be 'attached' to that specific object.
  *General callout* – when there is no highlighting at the cursor, the placed callout simply refers to that location, rather than an object.
3. Click to place the callout pointer at the desired location, as determined above.
4. Move the cursor to a suitable position for the callout source text and click to confirm the placement.
5. Callouts support multiple sources. After placing the callout's source text position, you can move and click again to identify as many other source locations as required.
6. Once the required number of sources has been defined, right-click to complete the placement of this callout. You remain in callout placement mode.
7. Repeat the sequence of steps 2 – 6 to place another callout, or right-click a second time to drop out of callout placement mode.
Notes on working with callouts:
The information text that is shown at the end of the callout (the callout 'tag') is determined by the **Source Text** property options in the *Properties* panel. If the **Source Text** setting in the *Properties* panel is not applicable to the type of callout you have placed, its tag text will be shown as **[N/A]** . For example, if the **Source Text** is set to **BOM Item** for a general callout (indicated by an arrow pointer), then the callout is referring to a general location, rather than to a BOM component. An object callout, which specifies a component, is required in this case.
The end position of a placed callout may be graphically modified. Select a callout to enable its end position editing handle, which can be dragged to a new location.
The starting/target point for a placed callout can be moved to a new location through a drag-and-drop action. When moved, the starting node binds to the new object and causes the callout data to update accordingly.
An existing callout can have additional sources added and removed. Click to select the callout, then right-click on it to display the context menu. This menu will include an **Add Source** command, and if it already has multiple sources defined and an individual source was selected when the right-click was performed, the menu will also include a **Delete Source** command. Note the **Spacebar** and **Delete Source** shortcuts, use these to quickly add and delete sources to/from a callout, respectively.
A video demonstrating callout placement and graphical editing techniques is shown below.
Smart callout text can be placed and configured to read the matching BOM entry for a component (or components), refer to an existing note item entry, or just display custom text.
The drawing style and information source of a placed callout are configurable in the *Properties* panel when the callout is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Callout.webp?VersionId=DJo1oCUtyxR7Mv5BV8v24ucOW.cbtOxK) ).
| Style |
|---|
| Connection Line | Use the drop-downs to select the line thickness and pattern used to render the callout pointer line and elbow. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Arrow Style | Use the provided options to configure the callout pointer. Head Style – select the drop-down to choose from a range of preset pointer styles (headers). Width – the width of the target pointer head, such as an arrow. This setting also defines the diameter of a round head style. Length – the length of the pointer head, such as an arrow. |
| Properties |
| Source Text | Use the drop-down menu to specify the data source that is used to generate the callout text string (tag). Custom Text – the callout text will be the string entered in the resulting Custom Text field. Note Item – the callout text is a reference to an item entry of a note that exists in the Draftsman document. Use the resulting Note Item drop-down menu to select the item (row) number in the note object. BOM Item – the callout text will refer to the BOM entry number reference for the targeted (attached) component. This source option applies when the callout is attached to a component. When Draftsman is sourcing BOM data from a project ActiveBOM document, the component's BOM entry reference ( Line # ) must be available in the source document – otherwise, the callout tag will be blank. For more information about the Line # column, refer to the Creating the BOM Document page. Component Parameter – the callout text will be a parameter value that is available from the attached component (such as Designator or Comment ), as selected from the resulting Parameter drop-down menu. Board Region – the callout text will be the name of the underlying board region when the callout has been placed on a board region view . Via Structure – the callout text will be the name of the underlying via feature when the callout has been placed on a via type view . |
| Border | Use the drop-down menu to choose the graphic shape style at the end of the callout line (circle, square, etc.). Use the associated color button to specify the fill color of the end shape (that surrounds the text tag). If the callout has multiple sources that are different BOM items, all of the BOM item numbers will be displayed when the callout has its Border set to Underline . |
| Auto size | Enable to automatically expand the end shape of the callout to accommodate the accompanying text tag string. When this option is disabled, use the Width and/or Height fields to specify the required size of the shape. |
| Text Above | Use the field to define a text that will be shown above the callout pointer line. |
| Text Below | Use the field to define a text that will be shown below the callout pointer line. |
| Line Style | Use the drop-downs to select the line thickness and pattern used to render the callout end shape's border line (outline). Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Elbow Style | Use the drop-down menu to specify or disable the horizontal line (elbow) attached to the end of the callout line. The callout text tag and its border are attached to the elbow. |
| Elbow Length | Set the horizontal length of the elbow. |
| Elbow Position | Set the elbow and text tag to project to the left or right of the callout line. |
| Font |
| Font | Sets the font used for the callout's text tag. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
When the **GOST 2.701-2008/2.106-1996** software extension is installed for your Altium Designer installation, additional options will be available in the panel's **Properties** region.
**Symbol** and **Processing of the contour** ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Callout_Symbol.webp?VersionId=Wp65gS5MLgRzWIgvHpQNcWz_VGwWrifB) ) – these options allow a placed callout to indicate a glued or soldered mechanical connection ( ![](../../../reference-pics/AD_Draftsman-SolderGlueSymbols.webp?VersionId=gbSYC5kTC4byPWA8Obnsfg.YUcTxMoOS) ). Select a soldering ( ![](../../../reference-pics/Draftsman_Callout_Soldering.webp?VersionId=vjg2kWdOQ6AAWtek5hpdTxqcMMVtWTB0) ) or gluing ( ![](../../../reference-pics/Draftsman_Callout_Gluing.webp?VersionId=z6qa_.JdXL9TJxYxcidpXwJKJriYNxmq) ) symbol, as defined by [GOST](https://en.wikipedia.org/wiki/GOST) 2.313-82, from the **Symbol** drop-down menu to add that mechanical attachment indicator to the callout pointer line. Enable the **Processing of the contour** option when a glue or solder joint seam is to be made in a closed area to place a circle symbol at the end or elbow of the callout line ( ![](../../../reference-pics/Draftsman_Callout_ProcessingContour.webp?VersionId=gYBslZfGTcpJK89EcuX36x1o7mMMTDd4) ).
Additional **Circle (GOST)** and **Triangle (GOST)** options will be available for the callout's **Border** ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Callout_BorderGOST.webp?VersionId=oL1m5jtkSoVKjE0nXslaY3DZ9Fvrnk89) ).
When the callout's **Source Text** is set to **Note Item** , the **Prefix** option is available ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Callout_Prefix.webp?VersionId=sIQNI1lWNRSFjYgN0OsVYvyekvrTTNkY) ). Use it to define a text string that will be displayed before the callout tag.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
## Center Mark
A Draftsman center mark is a crosshair object that automatically locks to the radius origin of a circle and arc in a Draftsman document. A placed center mark is available as a reference location for placed dimensioning objects such as [linear](/documentation/altium-designer/draftsman/dimensioning-tolerances#linear_dimension) and [ordinate](/documentation/altium-designer/draftsman/dimensioning-tolerances#ordinate_dimension) dimensions.
![Several center marks placed on a board assembly view](../../../reference-pics/Draftsman_CenterMark.webp?VersionId=vEOr3za8ZqL5MC2dJEjgC7eBe8k_sTtu)
Several center marks placed on a board assembly view
The steps to place a center mark:
1. Select the center mark placement command ( **Place » Annotations » Center Mark** ). The cursor will change to a crosshair and the editor will enter center mark placement mode.
2. Hover the cursor over a circle or arc outline, which will be highlighted (colored orange) as the center mark graphic snaps to the circle/arc radius center point.
3. Click the circle/arc outline to confirm the placement of the center mark object.
4. Continue placing further center marks or right-click or press `Esc` to exit placement mode.
Notes on working with center marks:
Placed center marks are available for dimension bindings. When placing linear or ordinate dimensions, select the highlighted dot at the intersection of the center mark cross as a dimension reference node ( ![](../../../reference-pics/AD_Draftsman-CenterMark_Dimensions.webp?VersionId=92.jWsBVI38miNyIhgp2EcTYzPmusH6t) ).
Select a placed center mark by clicking on the intersection of its cross-hairs. Once selected, an editing node is available at its center point. Click and drag the center mark's node to move it to a circle/arc in a different location. The center mark is attached to the target circle/arc in the same way as during its initial placement – hover then click on the circle/arc outline.
A video demonstrating center mark placement and graphical editing techniques is shown below.
The line style, color, and rotation of a center mark are available as settings in the *Properties* panel when the center mark is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_CenterMark.webp?VersionId=FEcYQYObY.yCXBeQXee8YDSu2Zz7G6.Z) ).
| Style |
|---|
| Connection Line | Use the drop-downs to select the line thickness and pattern used to render the center mark cross-hair lines. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Properties |
| Rotation | Specify the rotation angle of the center mark cross-hair graphic. This option can be used to document the angular placement of circles/arcs in a drawing. In this case, a placed angular dimension uses one line of a center mark cross as an angle dimension reference ( ). |
## Surface Finish Indicator
Draftsman allows the placement of surface finish graphical symbols and their associated parameters that comply with the [ISO 1302:2002](https://www.iso.org/standard/28089.html) International Standard for surface texture in technical product documentation. The standard specifies the rules for the indication of surface texture in drawings, based on special symbols and attributes that describe the permitted surface material for the product – in this case, a printed circuit board.
The addition of surface finish indicators in Draftsman avoids the need for a separate surface finish tool or application when this standardized information is required for PCB manufacture. The graphical symbols are accompanied by a range of specialized text codes, as defined by the ISO standard.
![A number of surface finish objects of different styles placed on a board fabrication view](../../../reference-pics/Draftsman_SurfaceFinish.webp?VersionId=YB6919wRJFMtW9JVqID0ayj5VLcnls5D)
A number of surface finish objects of different styles placed on a board fabrication view
In most cases, only one or two surfaces need to be defined, such as the surface of the top and bottom layers, so a minimal number of symbols/attributes are usually required. However, the indicators may be applied to the face of any engineered object, including the surfaces of rendered components.
The string-based parameters (attributes) that are associated with the symbol indicate a range of manufacturing options, as defined by the standard:
![](../../../reference-pics/Draftsman-SurfaceFinish-ISOstd_AD.webp?VersionId=..jdSZ8AKDWlMjEii6UH0ULx1FgTryTQ)
First requirement ( **a** )
Second requirement ( **b** )
Manufacturing Method ( **c** )
Surface Lay and Orientations ( **d** ) – predefined options, with matching symbol graphics, as selected from the drop-down menu in the *Properties* panel (default is **None** ).
Machining Allowance ( **e** )
For more information on the parameter codes and options, see the [Surface Finish specification standard](https://www.iso.org/standard/28089.html) . For overview information and related links, see the [Surface Finish Wikipedia](https://en.wikipedia.org/wiki/Surface_finish) entry.
To place a surface finish object in a drawing, select the surface finish placement command ( **Place » Annotations » Surface Finish** ). When the command is launched, the cursor will change to a crosshair indicating placement mode. As the cursor is hovered over objects, the object edges will be highlighted as orange-colored lines.
To attach the surface finish to a drawing object face:
1. Position the cursor on a highlighted line then click to nominate that edge position.
2. Move the cursor to specify the symbol orientation relative to the edge then click to confirm the placement.
To place a free surface finish that is not attached to an object edge:
1. Position the cursor in any position where an object edge is not highlighted.
2. Click to confirm the placement.
The attached surface finish indicator can be dragged along the line, and, optionally, away from the drawing via an automatic extension line (enabled by the **With Leader** option in the *Properties* panel).
The position and orientation of a placed surface finish may be graphically modified. Select a surface finish object to enable its editing modes:
For an attached symbol, click and drag its attachment point node to change the connection position.
For an attached symbol without an arrowed leader line, drag its mid-point node to invert the symbol orientation.
For a free (not attached) symbol, drag its node or the graphic itself to change its position.
A video demonstrating surface finish object placement and graphical editing techniques is shown below.
The symbol style and text attributes for a placed surface finish object are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_SurfaceFinish.webp?VersionId=Jxse5PBYAKdx8FD1aT_wBU81h6_eDfJb) ).
| View |
|---|
| Symbol | The standardized graphic symbol that will be shown in the surface finish indicator. Use the drop-down menu to choose a surface manufacturing process, as defined in the ISO 1302:2002 standard: Any Manufacturing Process Permitted ( ) Material Shall Be Removed ( ) Material Shall Not Be Removed ( ) |
| Line Style | Use the drop-downs to select the line used to render the surface finish symbol and its leader/pointer line, if enabled. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Extension Line Style | Use the drop-downs to select the line that automatically extends from an object edge when the surface finish indicator point is moved beyond the object's bounds. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Extension Line Gap | The spacing between the target object edge and the beginning of the extension line. |
| Extension Line Offset | The distance that the extension lines will protrude beyond the surface finish symbol. |
| Arrow Style | Use the provided options to configure the connector line (applies if the With Leader option is enabled). Head Style – select the drop-down to choose from a range of preset pointer styles (headers). Width – the width of the target pointer head, such as an arrow. This setting also defines the diameter of a round head style. Length – the length of the pointer head, such as an arrow. Full Length – the length of the arrow lines when positioned on the outside of the surface finish line. |
| With Leader | Enable to add an arrowed connector line between the surface finish indicator and the target object face. |
| Value |
| First Requirement | A coded and numerical tolerance for the surface texture. |
| Second Requirement | An additional coded and numerical tolerance for the surface texture. |
| Manufacturing Method | The permitted processes to be used to manufacture the surface. |
| Machining Allowance | A numerical constraint for the surface machining accuracy. |
| Allow Different Requirements | When checked, an additional bracketed symbol is added to the selected surface finish object (applies to a free, i.e. not attached, symbol only). This indicates that other attached surface finish objects in the drawing may override the currently selected surface finish object, which acts as a general/base setting for all surfaces. This option is not available for a surface finish object attached to an edge of an existing view. In this case, the option is effectively disabled. |
| Surface Lay and Orientation | Use the drop-down menu to specify the desired pattern style and direction for the surface. |
| Font |
| Font | Sets the font used for the surface finish indicator's characters. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The surface finish symbol will proportionally scale with the selected font size. |
## Note
A note object ( **Place » Annotations » Note** ) is an active text-based list that can be placed in a Draftsman document to provide additional and optionally targeted information that relates to drawing views.
The entries in a note list can include parameters that are available to the project document and individual list entries can be referred to by placed callout objects. A callout–note reference behaves as an active link, and therefore, changes to the note entry (such as its list number or border graphic) will be reflected in the callout label.
![Two note objects in a drawing with example callout objects that refer to note list entries.](../../../reference-pics/Draftsman_Note.webp?VersionId=pxQhNDFFXz_I7wjXbGrWVEZhm0VJp4fQ)
Two note objects in a drawing with example callout objects that refer to note list entries.
The note object's visual style and its list entries are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Note.webp?VersionId=vT0nerLIh5J6LIe_cUDGJmqQhxo_dOuA) ). To view/modify the properties of a specific note in the list, click to select that entry in the list. The **Selected Element** region of the *Properties* panel will update to reflect the properties for that entry accordingly ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Note_SelectedElement.webp?VersionId=oQbyprPAxxD.nikDUdQRcKxPoYW.Mb5n) ).
| Title |
|---|
| Title , Location , Font | Use these options to configure the object's title. These options are similar to those used to configure a view's title. For more information, refer to the Working with Views page. |
| Properties |
| Order | When multiple note objects are placed within the same sheet of a Draftsman document, this option defines the numbering of list entries based on the relative note locations: Over, then Down ( ) Down, then Over ( ) If necessary, the numbering will automatically re-order when a note list is moved. |
| Width | The boundary width of the note object. The text entries will automatically wrap to remain constrained within the object width. |
| Horizontal Spacing | The distance between the list entry numbering and their associated text entries. |
| Vertical Spacing | The distance, or line spacing, between the list entry elements. |
| Font | Sets the font used for the note text entries. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Selected Element |
| Note Item Number | Indicates the entry number of the currently selected list element. |
| Border | The graphic outline style applied to the number of the selected list element. Use the drop-down menu to select from a range of predefined geometric shapes. |
| Note Description | The text entry field for the currently selected note list element. |
|  | Click to open the Document Parameters dialog where any of the available parameters may be selected for inclusion in the note entry. The dialog can be configured to present all system, project (both local and Workspace-side parameters), and PCB parameters related to the active Draftsman document. Select a parameter and click OK to confirm the selection; the value string for that parameter will be inserted at the current cursor position within the Note Description field ( ). Draftsman document parameters are accessible under the Parameters tab in the Properties panel when no object is selected in the design space. Custom parameters can also be added on this tab. For more information about Draftsman document parameters, refer to the Setting Up a Draftsman Document page. Insertion of a parameter in this way is also supported for the text object . |
|  | Click to add a new entry (element) to the end of the note list. Any number of note entries can be added to a note item list. |
| / | Use to move the selected entry up or down one row. The list entries are automatically renumbered to accommodate the change. |
|  | Click to remove the selected entry. |
When the **GOST 2.701-2008/2.106-1996** software extension is installed for your Altium Designer installation, additional options will be available in the panel's **Selected Element** region ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Note_SelectedElement_GOSTBOM.webp?VersionId=h75Y8acx4uCAuRZIfI8A7JdjxUZAyiD6) ) :
**Number format** – use this field to enter a character (or characters) that will be shown after the entry number of the currently selected list element. Note that this option only applies when the element's **Border** is set to **None** .
**Paragraph Indent** – use this field to enter an indentation value for the currently selected list element. Note that this option only applies when the **Border** of all elements of the currently selected note object is set to **None** .
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
## Text
A text box ( **Place » Text** ) is a text container object that can be placed on a Draftsman document sheet.
![](../../../reference-pics/Draftsman_Text.webp?VersionId=K4XM7Moao9xN86tjK97U7p_GqTwRwrQh)
The text object's text string and visual style are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Text.webp?VersionId=vLEnkR3a0A2tpnSADgeTVyCtoJYYLXGZ) ).
| Location |
|---|
| (X/Y) | The X-axis and Y-axis values of the text box reference location (bottom-left corner position). |
| Rotation | The rotation angle of the text box. |
| Properties |
| Width | The width of the text box. |
| Height | The height of the text box. |
| Clip Text To Bounds | When selected, the box text string will be automatically wrapped to remain constrained within the text box perimeter. |
| Text | The target field for the text string that will appear in the displayed text box. |
|  | Click to open the Document Parameters dialog where any of the available parameters may be selected for inclusion in the note entry. The dialog can be configured to present all system, project (both local and Workspace-side parameters), and PCB parameters related to the active Draftsman document. Select a parameter and click OK to confirm the selection; the value string for that parameter will be inserted at the current cursor position within the Text field ( ). Draftsman document parameters are accessible under the Parameters tab in the Properties panel when no object is selected in the design space. Custom parameters can also be added on this tab. For more information about Draftsman document parameters, refer to the Setting Up a Draftsman Document page. Insertion of a parameter in this way is also supported for the note object . |
| Font | Sets the font used for the text box string. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Alignment | Use the buttons to set the Horizontal (left, center, or right) and Vertical (top, middle, or bottom) text alignment and positioning within the text box. |
| Fill Style | Use these options to configure the display of the text box fill pattern and color. The pattern swatch shows the preview of the pattern according to the configured settings. Use the associated color buttons to specify colors for the fill and hatch pattern. Select the associated button to access the following options ( ) : Pattern – the graphic pattern for the sectioned board. Select Solid fill or an ANSI pattern ( ANSI 31 or ANSI 37 ) from the drop-down menu. Scale – the relative line spacing of the applied ANSI hatch pattern. Rotation – the angle of the ANSI hatching lines, where a value of 0 is equivalent to 45°. Hatch Thickness – the line weight of the ANSI pattern lines. |
## Geometric Dimensioning and Tolerances
Draftsman includes the capability to place and configure industry-standard **Geometric Dimensioning** and **Geometric Tolerances** symbolic elements that define the manufacturing properties of objects included in a drawing.
Also used in most advanced MCAD applications, the specialized information provided by the placed geometric symbols stipulates the allowable imperfections in the manufacture of physical objects. The geometric definition elements that can be added to Draftsman documents are derived from standards developed by the [American Society of Mechanical Engineers](https://www.asme.org/) (ASME) – specifically, the *ASME Y14.5-2009 Dimension and Tolerancing* standard. Many other standards and guidelines exist for geometric engineering definitions, including a large number of conceptually specific documents from the [International Organization for Standardization](https://www.iso.org) (ISO).
See [Geometric dimensioning and tolerancing Wikipedia](https://en.wikipedia.org/wiki/Geometric_dimensioning_and_tolerancing) entry for overview information and reference links.
In terms of Draftsman drawing documents, the symbol-based dimensioning and tolerancing information is incorporated into a drawing by the placement of two types of objects:
Datum feature symbols – identification objects that can be attached to a line, point, or axis of a physical feature in a drawing, such as the edge of the board, component, or hole.
Feature control frames – information objects that can be attached to a drawing feature, which include multiples of symbolic data that specify the mechanical manufacturing constraints for the feature.
Both of the above drawing objects can be positioned freely in the document, or (normally) attached to a feature such as an edge. In the same way in which other drawing annotations are placed in Draftsman, such as [surface finish](/documentation/altium-designer/draftsman/drawing-annotation#surface_finish_indicators) symbols, the geometric definition symbols are attached by clicking on a highlighted line in the drawing and then clicking again to place the symbol.
**Applied Geometric Tolerances**
When added to the mechanical elements in a Draftsman drawing view, the combined information represented by feature control frames and their related datum feature references can fully describe the acceptable manufacturing constraints for that physical element.
In the example drawing view shown below, dimensions have been added, datum feature references are attached to the three visible board edges, and feature control frames are applied to the top edge and two mounting holes. The feature control frames have multiple elements added, which appear as a sequence of rows.
![](../../../reference-pics/Draftsman_GDandT.webp?VersionId=ilzbpotckaYSNYNXhOje36rLSL8ZC_Pm)
The symbols and formatting used in the various feature control frames are fully described in the ASME standard, however, an overview of the examples shown above is as follows:
*Frame attached to edge A:*
 
 
T
h
e
 
f
i
r
s
t
 
e
l
e
m
e
n
t
 
(
t
o
p
 
r
o
w
)
 
–
 
s
t
i
p
u
l
a
t
e
s
 
t
h
e
 
f
l
a
t
n
e
s
s
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
d
e
v
i
a
t
i
o
n
 
i
n
 
t
h
e
 
s
u
r
f
a
c
e
)
 
f
o
r
 
t
h
e
 
b
o
a
r
d
 
e
d
g
e
.
 
 
T
h
e
 
s
e
c
o
n
d
 
e
l
e
m
e
n
t
 
–
 
s
t
i
p
u
l
a
t
e
s
 
p
a
r
a
l
l
e
l
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
d
i
s
t
a
n
c
e
,
 
a
n
d
 
t
h
e
r
e
f
o
r
e
 
a
n
g
l
e
 
d
e
v
i
a
n
c
e
)
 
b
e
t
w
e
e
n
 
s
i
d
e
s
 
A
 
a
n
d
 
C
.
*Frame attached to Hole X:*
 
 
T
h
e
 
f
i
r
s
t
 
e
l
e
m
e
n
t
 
(
t
o
p
 
r
o
w
)
 
–
 
s
t
i
p
u
l
a
t
e
s
 
t
h
e
 
h
o
l
e
 
p
o
s
i
t
i
o
n
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
p
o
s
i
t
i
o
n
a
l
 
e
r
r
o
r
)
 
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
 
b
o
t
h
 
D
a
t
u
m
 
A
 
a
n
d
 
D
a
t
u
m
 
B
.
 
 
T
h
e
 
s
e
c
o
n
d
 
e
l
e
m
e
n
t
 
–
 
s
t
i
p
u
l
a
t
e
s
 
t
h
e
 
r
o
u
n
d
n
e
s
s
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
d
i
a
m
e
t
e
r
 
v
a
r
i
a
n
c
e
)
 
f
o
r
 
t
h
e
 
h
o
l
e
.
*Frame attached to Hole Y (a composite feature control frame):*
 
 
S
y
m
b
o
l
 
f
o
r
 
t
h
i
s
 
f
r
a
m
e
 
(
f
i
r
s
t
 
c
o
l
u
m
n
)
 
–
 
d
e
f
i
n
e
s
 
t
h
i
s
 
f
r
a
m
e
 
a
s
 
p
o
s
i
t
i
o
n
a
l
 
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
,
 
f
o
r
 
a
l
l
 
e
l
e
m
e
n
t
s
 
(
r
o
w
s
)
.
 
 
 
 
T
h
e
 
f
i
r
s
t
 
s
u
b
-
e
l
e
m
e
n
t
 
–
 
s
t
i
p
u
l
a
t
e
s
 
t
h
e
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
e
r
r
o
r
)
 
f
o
r
 
H
o
l
e
 
Y
 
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
 
D
a
t
u
m
 
B
.
 
 
 
 
T
h
e
 
s
e
c
o
n
d
 
s
u
b
-
e
l
e
m
e
n
t
 
–
 
s
t
i
p
u
l
a
t
e
s
 
t
h
e
 
t
o
l
e
r
a
n
c
e
 
(
a
c
c
e
p
t
a
b
l
e
 
e
r
r
o
r
)
 
f
o
r
 
H
o
l
e
 
Y
 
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
 
D
a
t
u
m
 
C
.
### Datum Feature
A Draftsman datum feature is a graphic identification object that can be attached to a line, point, or axis of a physical feature in a drawing, such as the edge of a board, component, or hole. It acts as a reference on that drawing object so that relative dimension tolerances included in feature control frames can refer to this and other placed datum features.
![A number of datum feature objects attached to the surface edges of objects in a board assembly view](../../../reference-pics/Draftsman_DatumFeature.webp?VersionId=_j9F6vIzo0AFEDLR6_uzbiQI00HWnQ6W)
A number of datum feature objects attached to the surface edges of objects in a board assembly view
The steps to place a datum feature:
1. Select the datum feature placement command ( **Place » Annotations » Datum Feature** ). The cursor will change to a cross-hair and the editor will enter datum feature placement mode. As the cursor is hovered over objects, the object edges will be highlighted as orange-colored lines.
2. Position the cursor over a highlighted object edge then click to attach the datum feature to that object face.
3. Move the cursor to set the position of the datum feature label then click to complete placement.
The edge attachment point or label location of a placed datum feature can be graphically modified. When a datum feature is selected, editing handles/nodes become available at its attachment and header label points.
Click and drag the label node to reposition it on the drawing document.
Click and drag the edge attachment node to reposition it along the selected object face. An extension line is added when the attachment point is moved beyond the boundary of the object face.
A video demonstrating datum feature placement and graphical editing techniques is shown below.
The style and text attributes for a placed datum feature object are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_DatumFeature.webp?VersionId=D0OrCWuYFOzgTAuyBdNPXAsV.gatmyg8) ).
| View |
|---|
| Label | The text characters that identify the datum feature object and appear within its graphic symbol. The datum feature is identified by its Label so that relative dimension tolerances included in feature control frames can refer to this and other placed datum features. |
| With Leader | Enable to include an arrowed leader line between the datum feature graphic and its object attachment point. |
| Styles |
| Line Style | Use the drop-downs to select the line used to render the datum feature symbol and its leader line, if enabled. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Extension Line Style | Use the drop-downs to select the line that automatically extends from an object edge when the datum feature attachment point is moved beyond the object's bounds. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Arrow Style | Use the provided options to configure the leader line (applies if the With Leader option is enabled). Head Style – select the drop-down to choose from a range of preset pointer styles (headers). Width – the width of the target pointer head, such as an arrow. This setting also defines the diameter of a round head style. Length – the length of the pointer head, such as an arrow. |
| Font | Sets the font used for the datum feature label's characters. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The datum feature symbol will proportionally scale with the selected font size. |
### Feature Control Frame
A Draftsman feature control frame is a graphic information object that can be placed on a Draftsman document sheet to define the manufacturing constraints of the physical feature to which it is attached, such as an object face or machined cutout/hole.
The tabular frame object applies a specialized range of symbols, tolerance values, and location references to specify acceptable manufacturing imperfections as defined by the [ASME](https://www.asme.org/) **Y14.5-2009 Dimension and Tolerancing** standard. Draftsman datum feature objects are used as reference locations in placed feature control frames. Attached machining tolerances, such as the 'straightness' of a feature for example, apply to the specified drawing object face. Attached dimension tolerances by comparison (such as 'position') are generally specified as *relative* to one or more placed datum features. When added to the mechanical elements in a Draftsman drawing view, the combined information represented by feature control frames and their related datum references can fully describe the acceptable manufacturing constraints for those physical elements. See Applied Geometric Tolerances for information on a number of basic examples.
[![Feature control frame objects attached to a hole and an edge in a board assembly view. The three datum feature objects are used as reference locations.](../../../reference-pics/Draftsman_FeatureControlFrame.webp?VersionId=7aKGvuUKnVjGcD4Jd_0QwZ12aiU5CAg0)](../../../reference-pics/Draftsman_FeatureControlFrame.webp?VersionId=7aKGvuUKnVjGcD4Jd_0QwZ12aiU5CAg0)
Feature control frame objects attached to a hole and an edge in a board assembly view. The three datum feature objects are used as reference locations.
The steps to place a feature control frame:
1. Select the feature control frame placement command ( **Place » Annotations » Feature Control Frame** ). The cursor will change to a cross-hair and the editor will enter feature control frame placement mode. As the cursor is hovered over objects, the object edges will be highlighted as orange-colored lines.
2. Position the cursor at the required point within the drawing. Typically this will be a feature such as an edge. In this case, position at a point where the drawing element is highlighted (an edge or a point).
3. With the cursor in position, click to attach the feature control frame to that feature.
4. Move the cursor to set the position of the datum feature label then click to complete placement.
The object attachment point or frame location of a placed feature control frame can be graphically modified. When a feature control frame is selected, editing handles/nodes become available at its attachment and frame points.
Click and drag the tabular frame node to reposition it on the drawing document.
Click and drag the edge attachment node to reposition it on the selected object face. An extension line is added when the attachment point is moved beyond the boundary of the object face.
A video demonstrating datum feature placement and graphical editing techniques is shown below.
The feature control frame object's visual style and the information it conveys, presented in symbols, modifiers, and numeric values, are configurable in the *Properties* panel when the object is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_FeatureControlFrame.webp?VersionId=LTGhK0Z8H1.C4xFRcX6UiEcee0tYoXPR) ). Multiple definition rows (elements) may be added to the frame. To view/modify the properties of a specific row, click within its bounds to select that row. The **Selected Element** region of the *Properties* panel will update to reflect the properties for that row accordingly ( ![](../../../reference-pics/Draftsman_Pnl_Properties_FeatureControlFrame_SelectedElement.webp?VersionId=wZkvIeczFWvVuJdTvimJeTciOkjMtoXC) ).
| View |
|---|
| Additional Symbol | Use the drop-down menu to select optional header graphic attributes that specify if the dimension/tolerance applies to the local area or to the complete physical item. |
| Display Mode | Sets the style of connection line between the frame and the object surface reference point. |
| Elbow Length | Sets the length of the horizontal part of the connection line when the Display Mode option is set to Bent . |
| Composite Feature Control Frame | When checked, a single definition symbol applies to all row data in the Feature Control Frame. |
| Styles |
| Line Style | Use the drop-downs to select the line used to render tabular frame and its leader line, if enabled. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Extension Line Style | Use the drop-downs to select the line that automatically extends from an object edge when a feature control frame attachment point is moved beyond the object's bounds. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Arrow Style | Use the provided options to configure the leader line (applies if the With Leader option is enabled). Head Style – select the drop-down to choose from a range of preset pointer styles (headers). Width – the width of the target pointer head, such as an arrow. This setting also defines the diameter of a round head style. Length – the length of the pointer head, such as an arrow. Full Length – the length of the arrow lines when positioned on the outside of the feature control frame. |
| Font | Sets the font used for the feature control frame's data characters. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The datum feature control frame graphic will proportionally scale with the selected font size. |
| Selected Element |
| Frame Number | The number of the currently selected element row in the feature control frame. |
| Symbol | The graphic symbol, as defined in the ASME Y14.5-2009 Dimension and Tolerancing standard, that indicates type of dimension or tolerance information in the selected frame row. |
| Dimension Symbol | The type of relative dimensioning that is defined by the row data (such as machined Square or Diameter based cutouts). |
| Tolerance | The acceptable variation (tolerance) in the row's specified numerical dimension. Use the associated drop-down menu to select from a range of coded symbol modifiers, as defined by the ASME Y14.5-2009 Dimension and Tolerancing standard. |
| Datum 1 | Reference location for the selected dimension/tolerance, as specified by the entered datum feature label. Use the associated drop-down menu to select from a range of coded symbol modifiers. |
| Datum 2 | A relative reference location for the selected dimension/tolerance, as specified by the entered datum feature label – for example, a parallel surfaces specification might apply to the faces at Datum 1 relative to Datum 2. Use the associated drop-down menu to select from a range of coded symbol modifiers. |
| Datum 3 | An additional relative reference location for the selected dimension/tolerance, as specified by the entered datum feature label. Use the associated drop-down menu to select from a range of coded symbol modifiers. |
|  | Click to add a new data row (element) to the feature control frame. |
| / | Click to move the selected element up or down by one count in the frame's row order. |
|  | Use the button to remove the currently selected element. |
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.