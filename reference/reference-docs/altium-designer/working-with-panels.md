# Working with Panels

_Source: https://www.altium.com/documentation/altium-designer/working-with-panels_

Panels are essential elements of the Altium Designer environment. Whether specific to a particular document editor or used on a more global, system-wide level, they present information and controls that aid productivity and allow you to design more efficiently.
## Accessing Panels
When the software is first started, a number of panels will already be open. Some panels, including the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) and [Navigator panel](/documentation/altium-designer/sch-pcb/navigator-panel) , will appear grouped and docked to the left side of the application window. Others, including the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) , will be in pop-out mode and appear as buttons on the right-hand border of the application window.
At the bottom-right of the application window, click ![](../../reference-pics/Panels_button.webp?s340d1796851793835) for quick access to the available panels in context with the document editor you are currently using.
The **Panels** button is located on the **Status Bar** . If the bar is not currently displayed, it can be made visible by choosing the **View » Status Bar** command from the main menus.
![Use the Panels button at the lower right of the design space to quickly access available panels in context with the document editor you are currently using.](../../reference-pics/Panels_AD24_9.webp)
Use the **Panels** button at the lower right of the design space to quickly access available panels in context with the document editor you are currently using.
Click on an entry in the menu to open the corresponding panel. If a panel is open but not visible, for example, it is an inactive panel in a group of docked panels, or it is currently in pop-out mode, click its entry in the menu to make it visible and it will become the active panel.
A check ( ![](../../reference-pics/Panels_TickIcon.webp) ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ ) next to a panel's name in the menu indicates that the panel is open and visible in the design space. Note that the panel may be displayed on another monitor in a multi-monitor design environment.
The cloud icon denotes that a Workspace connection is required to access the associated panel's data. A blue icon ( ![](../../reference-pics/BlueCloud.webp) / ![](../../reference-pics/VaultIconPanels.webp) ) indicates that you are connected to a Workspace and the associated panel's data is available to you. If the cloud icon is grayed out ( ![](../../reference-pics/GrayCloud.webp) ) when the associated panel is selected, you will be directed to connect to a Workspace.
All currently available panels can also be accessed using **View » Panels** from the main menus then clicking the desired panel from the sub-menu.
## Panel Display Modes
Depending on the particular document editor that is currently active, a large number of panels may be accessible or open at any given time. To facilitate the layout and use of multiple panels in the design space, various panel display modes and management features are provided.
Three different display modes are supported for panels:
Docked Mode - panels are permanently displayed within the design space.
Popup Mode - panels are hidden and appear when their button is hovered over or clicked.
Floating Mode - panels float over the design space and become transparent when the cursor is near.
### Docked Mode
In this mode, a panel can be docked horizontally or vertically within the main application window. Right-click on a panel's title bar (or tab) and choose **Allow Dock** from the context menu to configure its docking capability - **Horizontally** and/or **Vertically** . When docking vertically, a panel will dock to the right or left of the main design space. When docking horizontally, a panel will dock either above the main design space (and below the main menus) or below the main design space (and above the **Status Bar** ).
When a panel is already docked, the corresponding docking control will be grayed out.
[![For ease of access, frequently used panels can be docked within the main environment.](../../reference-pics/Verticallydocked_Horizontallydocked_panels1.webp?s361658d1796859004649)](../../reference-pics/Verticallydocked_Horizontallydocked_panels1.webp?s361658d1796859004649)
For ease of access, frequently used panels can be docked within the main environment.
### Popup Mode
This mode is essentially an extension of the standard docked mode. A docked panel can be put into this mode by clicking on the pin symbol next to the panel's close cross. The pin symbol will change to indicate the mode.
![](../../reference-pics/projects19.0.webp) - the pin symbol appears as ![](../../reference-pics/Panels_PinDockedIcon_18_0.webp) indicating that the panel is in docked mode.
![](../../reference-pics/Panels_PinPopup_19_0.webp) - the pin symbol appears as ![](../../reference-pics/Panels_PinPopupIcon_18_0.webp) indicating that the panel is in popup mode.
In this mode, a panel will appear as a button on the application border, giving you more design space. Moving the cursor over the panel button will result in the panel sliding out from the border. Moving the cursor away from the panel will cause it to slide back again.
![Example panel in popup mode, which is accessed by hovering the cursor over the panel button on the application border.](../../reference-pics/PopUp_Mode_static.webp) Example panel in popup mode, which is accessed by hovering the cursor over the panel button on the application border.
Clicking on the panel button will expand the panel without sliding. In this case, click away from the panel to slide it back again.
The speed at which the panel slides in and out is configured on the [System - View page](/documentation/altium-designer/preferences/system#view) of the *Preferences* dialog.
![Configure popup panel display attributes as part of your software preferences.](../../reference-pics/SystemView_PopupPanels.webp?s21238d1796858753089) Configure popup panel display attributes as part of your software preferences.
### Floating Mode
In this mode, a panel can be placed anywhere within or outside of the design environment. This is the standard opening mode for panels that have not been previously placed in docked or popup mode.
![An example floating panel, which can be placed over or outside of the main application window.](../../reference-pics/Floating_static.webp) An example floating panel, which can be placed over or outside of the main application window.
Use the `F4` shortcut to toggle the display of all panels that are currently in floating mode. When `F4` is pressed, all currently floating panels will either disappear or reappear, depending on whether they are currently visible or not.
A floating panel positioned over the editing area can also be made transparent when carrying out an interactive operation in the design space in accordance with options defined on the [System - Transparency page](/documentation/altium-designer/preferences/system#transparency) of the *Preferences* dialog.
![Configure floating panel transparency attributes as part of your software preferences.](../../reference-pics/SystemTransparency_Options.webp?s14276d1796858778659) Configure floating panel transparency attributes as part of your software preferences.
These options allow for making such panels (and toolbars, for that matter) transparent immediately when launching an interactive editing process. You can also make the transparency dynamic so that floating entities become more transparent as the cursor approaches as illustrated below.
![Floating panels can be configured to become transparent whenever performing an editing action in the design space and also dynamically as the cursor approaches so as not to impede your activity.](../../reference-pics/Panels_FloatingTransparencyEx_18_0_static.webp) Floating panels can be configured to become transparent whenever performing an editing action in the design space and also dynamically as the cursor approaches so as not to impede your activity.
## Grouping Panels
Panels may be grouped by dragging and dropping one panel on top of another. Two modes of grouping panels are supported:
*Tabbed Grouping* - this mode displays a set of panels as a tabbed group, with only one panel in the group visible at any time.
*Fractal Grouping* - this mode displays a set of panels as a fractal grouping, with multiple panels in the group visible at the same time.
The resulting display of the group depends on where you drop the panel being added. If you drop it in the center of the target panel, it will become a tabbed group. If you drop the moving panel onto one of the small arrows that appear on each edge of the target panel, it will become a fractal group.
### Tabbed Panel Grouping
To group a panel with other panels in tabbed fashion:
1. Click on the source panel's name then drag it over the center of the target panel (or existing group). The entire target panel will become shaded blue, indicating that the panels will become a single tabbed group.
2. A small positional arrow will appear to the right of the target panels' tabs, indicating that the source panel will be added to the group as another tab. You can control where the source panel will appear in the tabbed set by moving the mouse near the existing tabs.
3. Drop the source panel (release the mouse button) to group the panels together.
![An example of dragging a source panel onto an existing tabbed grouping of panels.](../../reference-pics/Panels_TabbedGroupingEx_18_0_static.webp) An example of dragging a source panel onto an existing tabbed grouping of panels.
Once grouped, use the small down arrow at the top-right of the panel grouping to change the visible panel. Alternatively, make another panel in the group the visible panel by clicking directly on its tab. The order of the panels in a tabbed group of panels can be changed at any time by clicking on a panel's tab and then dragging to the left or right as required. A positional arrow will appear marking the position in the group order at which the panel will be placed when the mouse button is released.
![Illustrating how to change the visible panel and panel tab order within a tabbed grouping of panels.](../../reference-pics/Panels_ChangingActivePanelinTabbedGroupingEx_18_0_static.webp) Illustrating how to change the visible panel and panel tab order within a tabbed grouping of panels.
### Fractal Panel Grouping
This mode displays a set of panels as a fractal grouping with multiple panels in the group visible at the same time. Fractal grouping is similar to horizontal/vertical tiling of open windows. You can drag a panel to dock it within another panel, essentially tiling them. A fractal grouping can consist of individual panels and/or standard tabbed panels.
Fractal grouping is available when the `UI.DisableFractalMode` option is disabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
To group a panel with other panels in fractal fashion:
1. Click on the source panel's name then drag it over the target panel. The entire target panel will become shaded blue with icons presented at the top ( ![](../../reference-pics/Panels_FractalTopIcon.webp) ) , bottom ( ![](../../reference-pics/Panels_FractalBottomIcon.webp) ) , left ( ![](../../reference-pics/Panels_FractalLeftIcon.webp) ) , and right ( ![](../../reference-pics/Panels_FractalRightIcon.webp) ).
2. Move the cursor over the required icon. Only that side of the target panel will become shaded, indicating where in relation to the target panel the source panel will appear. Ensure that only the shading for the required side is displayed and not full shading, otherwise, the source panel will be added into a tabbed grouping rather than a fractal one. This can also be verified by looking at the tab of the target panel (or tabs if already grouped). If there is a positional arrow, the source panel will be added as a member of the tabbed grouping. For fractal grouping, ensure this positional arrow is not present.
3. Drop the source panel (release the mouse button) to group the panels together. ![An example of dragging a source panel onto an existing fractal grouping of panels to further split the region occupied by a target panel.](../../reference-pics/Panels_FractalGroupingEx_18_0_static.webp)
An example of dragging a source panel onto an existing fractal grouping of panels to further split the region occupied by a target panel.
To make a panel active in a fractal grouping, click on it. If the required panel is part of a tabbed grouping within the overall fractal structure, make it visible/active either by clicking on its corresponding tab or by choosing the required panel from the menu associated with the small down arrow at the top-right of the panel grouping.
![Illustrating how to change the active/visible panel within a fractal grouping of panels.](../../reference-pics/Panels_ChangingActivePanelinFractalGroupingEx18_0_static.webp) Illustrating how to change the active/visible panel within a fractal grouping of panels.
## Moving Panels
The following points relate to moving panels within the Altium Designer environment.
A single floating or docked panel is moved by clicking within the panel's title bar and dragging it to a new position. If a single panel is in popup mode, it can also be moved by clicking on its corresponding button in the application border and dragging the panel to the required position.
When multiple panels have been grouped, clicking within a panel's caption bar and dragging will move all panels in that group. To move a single panel out of a group, click and drag the panel name in the caption bar (or its tab if available).
Moving a panel to an application border that already contains one or more panels will result in the panel being added in the same mode (docked or popup) as those already present.
To take a panel out of fractal grouping mode (where it has been tiled) and back into a standard tabbed grouping, drag the tiled panel by its caption bar into free space, or to a target panel, or existing tabbed group until a positional arrow appears (target becomes fully shaded) and then release. The panel will be added to the tabbed grouping.
As you move a panel close to another floating panel, the edges will snap together. Similarly, moving a panel toward the extremities of the desktop will snap the panel to the desktop's edge. This 'snap attraction' feature allows for the easier arrangement of floating panel sets within the environment.
To prevent a moving panel from automatically docking, grouping, or snapping, hold the **`Ctrl`** key.
## Closing Panels
A panel can be closed by:
Right-clicking in its caption bar and then choosing the **Close** command from the context menu.
Right-clicking on its tab (where available) and choosing the **Close** command from the context menu.
Clicking the close "x" at the far right of the panel's caption bar.
If the panel is part of a group (tabbed or fractal), doing this will close all panels in the group.
If a panel is closed and then accessed again, it will be displayed (restored) in the same location as that prior to its closure. If you have closed a grouping of panels, the group can be restored exactly as it was by opening the independent panels in the group.
## Maximizing/Restoring Panels
When in floating mode, a panel (or grouping of panels) can be maximized by right-clicking in the caption bar (or on its tab, where available) and choosing the **Maximize** entry from the context menu. To restore a maximized panel (or grouping of panels) back to its original size, right-click in the caption bar (or tab) and choose the **Restore** command from the context menu. Alternatively, double-click in the caption bar to toggle between maximized and restored state.
Maximizing/restoring any visible panel in a fractal grouping of panels will cause the entire fractal grouping to be maximized/restored.
## Resetting, Saving, and Loading Panel Arrangements
You can save and reload panel arrangements and also reset them to the installation defaults using the buttons available for layouts in the **Desktop** region on the [System - View page](/documentation/altium-designer/preferences/system#view) of the *Preferences* dialog.
![Access controls for managing desktop layouts as part of your software preferences.](../../reference-pics/SystemView_Layouts.webp?s21194d1796858810056) Access controls for managing desktop layouts as part of your software preferences.
For example, to reset all panels back to their default locations and visibility, click the ![](../../reference-pics/reset19.0.webp) button.
Environment layout information, including the application window, which toolbars and panels are open, where they are open, and how they are sized is stored in a Desktop Layout file ( `*.TLT` ). When you close Altium Designer, the layout information (i.e. how you have configured your environment) is stored in the `UserTools.TLT` file. The file can be found in the following location for a default installation:
*Altium Designer Develop / Altium Designer Agile:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <Solution> <GUID>`
*Altium Designer:* `\Users\<ProfileName>\AppData\Roaming\Altium\Altium Designer <GUID>`
This file will be used when Altium Designer is next opened. Since this file is overwritten with any changes to the environment each time you shut down, you may want to create and save specific layouts (using the ![](../../reference-pics/save19.0.webp) button on the **System - View** page of the *Preferences* dialog), which can then be reloaded at any time (using the ![](../../reference-pics/load19.0.webp) button on the **System - View** page of the *Preferences* dialog).
Default layout files are found in the `\Program Files\Altium\AD<Solution/Version>\System\Desktop Layouts` folder for a default installation.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.