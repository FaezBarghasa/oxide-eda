# Positioning & Orienting Your Boards

_Source: https://www.altium.com/documentation/altium-designer/multi-board-design/physical-assembly/positioning-orienting-boards_

Now that you are comfortable with rotating and turning your view using the design space and the keyboard and mouse shortcuts (refer to the [Changing Your View of the Design Space](/documentation/altium-designer/multi-board-design/physical-assembly/changing-view-design-space) page to learn more), the next step is to learn how to orient and position the boards (and other objects) within the design space.
When you click on a board, it will highlight in the selection color (the default is green), and colored orientation lines and arcs will appear. These colored lines and arcs are collectively referred to as the *object gizmo* , which you use to move and reorient that board within the design space.
![The object gizmo appears when an object is selected.](../../../../reference-pics/MBA_ObjectGizmo.webp?s81264d1751896855816)
The object gizmo appears when an object is selected.
Each board in the assembly is loaded into the design space with the same orientation as it was designed in the PCB editor. The object will retain the same X, Y, and Z axes it had when it was created in the PCB editor, regardless of that board's current orientation in the Multi-board Assembly editor.
## Reorienting and Repositioning a Board
When the object gizmo is displayed, click and hold on a(n):
*Object gizmo arrow* – to move the object along that object axis.
*Object gizmo arc* – to rotate the object around that object axis. During rotation, there is a slight stickiness whenever the object rotates through a 90-degree increment. Hold the `Shift` key to disable this feature.
*Selected object* – move the object across your current view plane. Because the current view plane is defined by how you currently have the view oriented, it can be difficult to predict where the object will be in the three-dimensional space if you move it using this technique.
To give a predictable result as you drag a selected object, first use the design space gizmo to reorient the view so that the current view plane is aligned with one of the three design space planes.
Use the object gizmo to rotate or reposition a board.
## Constraining Movement to a Plane or an Axis
To constrain object movement to a design space plane (shown in the previous video):
1. Use the design space gizmo to reorient the design space, as described on the [Changing Your View of the Design Space](/documentation/altium-designer/multi-board-design/physical-assembly/changing-view-design-space#orienting_view_in_design_space) page. This orients your current view plane to be the same as the chosen design space plane.
2. Select the object, then click anywhere in the design space and drag the selected object(s). Remember that whenever you move a selected board, that movement is constrained to the plane defined by your current view.
To constrain object movement to an object axis (shown in the previous video):
1. Select the object to be moved; its object gizmo will be displayed. If there are multiple objects to be moved, use `Shift+Click` to select additional objects.
2. Click and drag on the appropriate object gizmo arrow to slide the selection along that axis.
## Aligning an Object to a Design Space Axis
To align an object with a design space axis (shown in the previous video):
1. Select the object so that the object gizmo is displayed.
2. Use the appropriate colored arc to rotate the object in the required direction. There is a slight stickiness in the motion whenever you cross a design space plane. Use this behavior to guide you as you align the object.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.