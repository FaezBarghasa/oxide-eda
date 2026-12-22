# Working with the Selection Filter

_Source: https://www.altium.com/documentation/altium-designer/selection-filter_

Even a small circuit can involve dozens of components spread over multiple schematic sheets, to which you can easily add hundreds of pads, vias, and tracks as you design the PCB. As you work on the design, you will be constantly adding and editing. In order to do that efficiently, you need an editing interface that allows you to easily select, examine and modify only those objects you are after.
To edit multiple objects, you first need to select them; the challenge is selecting only those objects you are after.
Altium Designer simplifies this challenge with the **Selection Filter** . The filter is available at the top of the *Properties* panel, which is displayed whenever there is nothing selected in the schematic or PCB editor's design space.
The **Selection Filter** is used to define which objects can be selected; it does not select those objects. Once a filter has been applied, all of the standard selection techniques can be used; more on these below.
## Accessing the Selection Filter
The **Selection Filter** is located at the top of the *Properties* panel. To open the panel, press **F11** , or use the ![](../../reference-pics/Btn_Panels.webp) button on the bottom right. It is displayed in the **Document Options** (schematic) and **Board** (PCB) panels when there is nothing selected in the design space and is used to configure the base properties in the current editor.
A blue button indicates that object kind can be selected.
![The schematic and PCB editor selection filters are available in the Properties panel when there is nothing selected in the design space.](../../reference-pics/Pnl_Properties_SCH_SelectionFilter_AD26.webp?s6236d1771579129003) ![](../../reference-pics/Pnl_Properties_PCB_SelectionFilter_AD26.webp?s6186d1771579140978)
The schematic and PCB editor selection filters are available in the *Properties* panel when there is nothing selected in the design space.
The Selection Filter is also available on the **Active Bar** . The defined filtering in the pop-up pane will be reflected in the *Properties* panel. Conversely, changes made to the filter in the *Properties* panel will be instantly reflected in the pop-up pane.
![](../../reference-pics/ActiveBar_SCH_SelectionFilter_AD26.webp?s4718d1771579006226)
## Working with the Selection Filter
All editing actions require the target objects to be selected first, so selecting is core to becoming proficient at editing in Altium Designer. The selection filter greatly simplifies the selection process, allowing you to quickly create a filter that only allows the object kinds of interest to be available for selection. All object kinds that are not enabled remain visible but cannot be moved or edited.
The **All - On** button is a global toggle; use it to toggle all object types on. With this button, you can turn all object types on, and still selectively enable only the one(s) you need.
The **All - Off** button is a global toggle; use it to toggle all object types off. With this button, you can turn all object types off, and still selectively enable only the one(s) you need.
The **Custom** button is used to toggle only certain object types on. With this button, you can turn certain object types on or off. If the object-type button is blue, that specific object-type is enabled.
![Use the Custom button to toggle all object types you need.](../../reference-pics/Pnl_Properties_SCH_SelectionFilter_Custom_AD26.webp?s3588d1771578831826)
Use the **Custom** button to toggle all object types you need.
Once you have applied a filter, you can select the objects of interest using the [standard selection techniques](/documentation/altium-designer/design-object-selection) .
## Post Selection Filter
A common challenge is selecting certain object types within a group of objects. Rather than attempting to carefully select only the objects of interest, another approach is to perform a broader selection and then filter down the result set.
The *post-selection filter* is available at the top of the *Properties* panel, as shown in the image below.
![](../../reference-pics/PostSelectionFilter.webp?s9112d1745003901638)
To use the post-selection filter:
Select the objects.
Click the *post-selection filter* arrow (highlighted in the image above) to display the object type button then enable only those objects required. In the image above, a section of the circuit was selected then the *post-selection* *filter* was used to filter out all objects except power ports.
Click the funnel icon to clear the *post-selection filter* .
The **Selection Filter** applies to the objects in the document or design space (defining what can be selected); the *post-selection* *filter* only applies to the objects currently selected in the *Properties* panel.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.