# Working with Views

_Source: https://www.altium.com/documentation/altium-designer/draftsman/views_

Draftsman allows a range of automated production drawings to be placed directly onto a Draftsman drawing document.
The type of drawing to be placed can be selected from the **Place** main menu.
![Draftsman's Place main menu provides access to placement commands for views.](../../../reference-pics/Draftsman_Menu_Place_Views_AD23.webp?s14576d1738320842767)
Draftsman's **Place** main menu provides access to placement commands for views.
Alternatively, use the Active Bar or the **Place** submenu of the design space right-click menu.
For more information about object placement and editing, refer to the [Draftsman Placement & Editing Techniques](/documentation/altium-designer/draftsman/placement-editing-techniques#object_placement_editing_commonality) page.
## Controlling the Scale of a Placed View
The size of a view placed in a Draftsman document is defined by its scale value. Where supported, the scale of a placed view can be changed in the *Properties* panel using options available in the panel's **Scale** region when the view is selected in the design space.
![](../../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Scale.webp?s4264d1738325078388)
You can either use the **Scale** drop-down to choose from a range of preset scale ratios or, when the **Use Custom Scale** option is enabled, enter a specific scale in its associated field. In the latter case, the scaling of the view is relative to 1, so the value of `0.9` represents a scale of 90%.
Where supported, the scale of a placed view can also be changed graphically. To do this, select the view and `Click, Hold&Drag` the handle in the top right corner of the selected view. The **Use Custom Scale** option will be enabled for this view if not already, and the scale value will change accordingly. ( ![](../../../reference-pics/Draftsman_Views_ChangeScaleGraphically.gif?s1670524d1738325868141) )
For a newly placed [board assembly view](/documentation/altium-designer/draftsman/views/board-assembly) , [board fabrication view](/documentation/altium-designer/draftsman/views/board-fabrication) , [board section view](/documentation/altium-designer/draftsman/views/additional#board_section_view) , [drill drawing view](/documentation/altium-designer/draftsman/views/additional#drill_drawing_view) , [board isometric view](/documentation/altium-designer/draftsman/views/additional#board_isometric_view) , or [board region view](/documentation/altium-designer/draftsman/views/additional#board_region_view) , the default scale is defined by the value selected in the **Scale** drop-down of the **Source** region of the *Properties* panel when the object is selected in the design space ( [learn more](/documentation/altium-designer/draftsman/setting-up#document_options) ).
For a newly placed [component view](/documentation/altium-designer/draftsman/views/additional#component_view) , [counter hole view](/documentation/altium-designer/draftsman/views/additional#counter_hole_view) , or [via type view](/documentation/altium-designer/draftsman/views/additional#via_type_view) , the default scale is defined by the **Scale** value set for the corresponding object in the [Draftsman – Defaults page](/documentation/altium-designer/preferences/draftsman#defaults_draftsman) of the *Preferences* dialog.
The size of a [board realistic view](/documentation/altium-designer/draftsman/views/additional#board_realistic_view) is defined by its absolute size ( **Width** and **Height** ) rather than its scale.
A [layer stack legend](/documentation/altium-designer/draftsman/views/additional#layer_stack_legend) automatically scales to accommodate the font style/size and stack graphic dimensions as specified in the *Properties* panel when the object is selected in the design space.
## Defining the Title of a Placed View
To improve the readability of your drawings, you can configure and display title strings of placed views. The title and its properties of a placed view can be changed in the *Properties* panel using options available in the panel's **Title** region when the view is selected in the design space.
![](../../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Title.webp?s22980d1738334495999)
Use the **Title** field to define the view's title. The field can include static text and any desired parameters in the form of special strings. Use the `=<ParameterName>` syntax to include a parameter to the title. Values of included parameters will be shown in the title on the drawing sheet (as shown in the example above, the view's title includes `ViewSide` and `ViewScale` parameters).
For a list of available system and PCB parameters, refer to the [Setting Up a Draftsman Document](/documentation/altium-designer/draftsman/setting-up#parameters) page.
To toggle the title's visibility in the drawing, use the ![](../../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Title_Btn_Visibility.webp?s200d1738333459217) button associated with the **Title** field.
To change the title's location relative to the view, select the required option from the **Location** drop-down. Alternatively, `Click, Hold&Drag` the title in the design space and drop it to a new location. In this case, the **Manual** option is automatically selected for the title's **Location** .
To configure the title's font, use options in the **Font** region.
When the **Use Document Font** option is enabled, the title font used is that defined by the [document options](/documentation/altium-designer/draftsman/setting-up#document_options) (the **Document Font** entry in the **General** region of the **General** tab of the *Properties* panel when no object is selected in the design space).
When the **Use Document Font** option is disabled, use the provided options to choose the desired font type, size, color, and text attributes.
## Support for Embedded Board Arrays
The Draftsman editor supports the PCB editor's embedded board arrays, allowing Draftsman documents to provide drawing details of multiple boards placed as a panel array.
For more information about embedded board arrays in the PCB editor, refer to the [Board Panelization](/documentation/altium-designer/pcb/board-panelization) page.
When a panelized (embedded array) version of a board design is selected as the source for a Draftsman document (during [document creation](/documentation/altium-designer/draftsman/setting-up#create_a_new_document) or, for an existing Draftsman document, in the [Properties panel](/documentation/altium-designer/draftsman/setting-up#source) ), the board design data is correctly interpreted by Draftsman as a board array. Placed drawing views such as a board assembly view, board fabrication view, or drill drawing view will extract design data from the source board array PCB file.
[![](../../../reference-pics/Draftsman_BAV_BFV_DDV_BoardArrays.webp?s48492d1738572506364)](../../../reference-pics/Draftsman_BAV_BFV_DDV_BoardArrays.webp?s48492d1738572506364)
Note that when a component is selected in a board assembly view, the **Component Display Properties** settings in the *Properties* panel ( [learn more](/documentation/altium-designer/draftsman/views/board-assembly#configuring_display_component_data) ) will apply to that component on all board representations within the array.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.