# Elements of the Environment

_Source: https://www.altium.com/documentation/altium-designer/design-environment-elements_

Altium Designer is unique in its ability to support all aspects of electronic design, from capture to generation of manufacturing output. It does this in a single software application, through the support of the underlying X2 integration platform. The platform supports all of the standard user-interface elements, such as menus and toolbars (also called resources), with each editor plugging in its own specific set of resources and commands. See the below section for descriptions, access, etc., to Altium Designer's environment elements.
[![](../../reference-pics/AD_Environment_AD21_7.webp)](../../reference-pics/AD_Environment_AD21_7.webp)
The following sections describe some of the main elements of the design space highlighted in the image above.
## Preferences
The [Preferences dialog](/documentation/altium-designer/preferences) is a central location in which you can set up global system settings across different functional areas of the software. These preferences apply across projects and relevant documents. The various dialogs are accessed by clicking ![](../../reference-pics/Preferences_Access_Button_AD18.webp) at the top right of the design space. Use ![](../../reference-pics/OpenArrow.webp) on the left side of the dialog to open the selections for the required area then choose the desired title to open that specific preference page.
![](../../reference-pics/Env_Dlg_Preferences_System_AD26.webp)
## Active Workspace Control
The Active Workspace control located at the right of the ![](../../reference-pics/Preferences_Access_Button_AD18.webp) icon allows you to connect to a Workspace available for you. Depending on whether you are currently signed in to your Altium account and connected to a Workspace, the control might be presented as follows:
![](../../reference-pics/ActiveWS_Connected_AD22.webp) – you are currently connected to an available Workspace. The text reflects the name of the connected Workspace.
![](../../reference-pics/ActiveWS_NotConnected_AD22.webp) – you are currently not connected to a Workspace. Click the control to connect to an available Workspace or select **Custom connection** from the Current User control menu to connect to an Enterprise Server Workspace.
![](../../reference-pics/ActiveWS_NotSignedIn_AD22.webp) – you are currently not connected to a Workspace and not signed in to your Altium account. Select **Sign in** from the Current User control menu to connect to your Altium account or select **Custom connection** from the menu to connect to an Enterprise Server Workspace.
Refer to [Accessing Your Workspace](/documentation/altium-designer/workspace-access) for detailed information.
Connecting to the Altium Develop Workspace from Altium Designer Develop also provides you with an author seat.
For more information, refer to the [Authoring Access in Altium Designer Develop](/documentation/altium-designer/installation-management/authoring-access-develop) page.
## Current User Control
The Current User control is located at the top right of the design space and reflects whether you are signed in to your Altium account and provides access to a menu that allows you to configure some aspects of your Altium Designer installation.
### Sign In
When you are not signed in to your Altium account, Current User control is presented as ![](../../reference-pics/CurrentUserIcon-notsignedintoAL.webp) . To sign in to your Altium account, click on the control, then click the ![](../../reference-pics/SignIn-toAL_20_0.webp) entry on the associated menu.
Refer to [Signing in to Your Altium Account](/documentation/altium-designer/signing-in-altium-account) for detailed information.
### Licenses (Altium Designer Agile, Altium Designer)
The licensing system enables you to get up and running with your design software in a timely and efficient manner. To access the **License Management** view, click the Current User control then select **Licenses** from the drop-down menu.
![](../../reference-pics/Env_Licenses_Access_ADA.webp)
For full licensing information, refer to [License Management in Altium Designer Agile](/documentation/altium-designer/installation-management/licensing-agile) and [License Management in Altium Designer](/documentation/altium-designer/installation-management/licensing) .
### Extensions (Altium Designer Develop)
Extensions are add-ons to the software that provide extended features and functionality. You have the ability to install or remove additional functionality, which includes a new importer or exporter, a tool for schematic symbol generation, and support for mechanical CAD collaboration.
To access the **Extensions** view, click the Current User control then select **Extensions** from the drop-down menu.
![](../../reference-pics/Env_Extensions_Access_ADD.webp)
Refer to [Installing & Managing Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop) and [Extending Your Altium Designer Develop Installation](/documentation/altium-designer/installation-management/extending-develop) for detailed information.
### Extensions and Updates (Altium Designer Agile, Altium Designer)
Extensions are add-ons to the software that provide extended features and functionality. You have the ability to install, update or remove additional functionality, which includes a new importer or exporter, a tool for schematic symbol generation, and support for mechanical CAD collaboration. To access the **Extensions and Updates** view, click the Current User control then select **Extensions and Updates** from the drop-down menu.
![](../../reference-pics/Env_ExtensionsUpdates_Access_ADA.webp)
Refer to [Extending Your Altium Designer Agile Installation](/documentation/altium-designer/installation-management/extending-agile) and [Extending Your Altium Designer Installation](/documentation/altium-designer/installation-management/extending) for detailed information.
Updating your software gives you the most recent release of the core platform and any extensions you have installed. To access **Updates** , click the Current User control then select **Extensions and Updates** from the drop-down menu. On the **Extensions and Updates** view, select the **Updates** tab as shown in the image below.
![The (n) displays the total number of updates that are available. If there is no (n), there are no updates.](../../reference-pics/Env_ExtensionsUpdates_Updates_Access_ADA.webp)
The **(n)** displays the total number of updates that are available. If there is no **(n)** , there are no updates.
The **Updates** page displays any core platform updates that are available and a listing of **System Extensions** and **Software Extensions** for which there is an update available.
Refer to [Installing & Managing Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile) and [Installing and Managing Altium Designer](/documentation/altium-designer/installation-management/installing) for detailed information.
### Custom Connection (Altium Designer Agile, Altium Designer)
The **Custom connection** entry of the Current User control menu allows you to connect to your Enterprise Server Workspace from within your design software. Select the entry, and *Sign in* dialog will appear, with which to connect to the target Workspace. Enter the URL for the Workspace and your Workspace access credentials, then click the **Sign in** button.
Refer to the [Connecting to Your Enterprise Server Workspace](/documentation/altium-designer/workspace-access#connecting-to-your-enterprise-server-workspace) section of the [Accessing Your Workspace](/documentation/altium-designer/workspace-access) for detailed information.
## Panels
Panels are essential elements of the Altium Designer environment. Whether specific to a particular document editor, or used on a more global, system-wide level, they present information and controls that aid productivity and allow you to design more efficiently. For example, the *PCB* panel can be used to browse by Components or Nets. When Altium Designer is first started, the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) will already be open and pinned/docked on the left side of the design space. To open other panels, click the **Panels** button at the bottom right of the design space then select the desired panel. Each editor has panels specific to that editor.
Panels are used to work across the environment, for example, the *Projects* panel is used to open any document in the project, as well as display the project hierarchy. Document-specific panels can only be displayed when that document type is the active document.
![Left image: PCB panels; right image: Schematic panels](../../reference-pics/Panels_PCBSCH_AD24_9.webp)
Left image: PCB panels; right image: Schematic panels
For detailed information about accessing panels, panel display modes (i.e. pinned/docked, pop-up, floating), moving and closing panels, and more, refer to [Working with Panels](/documentation/altium-designer/working-with-panels) .
Two panels of interest that are widely used when working in virtually every editor in Altium Designer are the *Properties* and *Messages* panel.
### Properties Panel
The Interactive *Properties* panel provides universal editing access to the properties of documents and objects available in each design editor. The panel dynamically determines its content (or, in other words, changes its mode) based on the document or object that is currently selected and presents specific properties and settings that relate to that document/object. The *Properties* panel also supports editing the properties of multiple selected objects.
[![The Properties panel in its Components mode. This mode is active when a component is selected in a schematic sheet.](../../reference-pics/component_prop_20_1.webp)](../../reference-pics/component_prop_20_1.webp)
The *Properties* panel in its **Components** mode. This mode is active when a component is selected in a schematic sheet.
Among other standard methods of accessing a panel, the *Properties* panel can be accessed by double-clicking on an object in the design space or using the **F11** keyboard shortcut.
In many cases, the *Properties* panel is divided into collapsible regions. For example, the **General** tab of the *Properties* panel for a component selected on a schematic sheet (shown above) has the following regions: **General** , **Location** , **Parameters** , **Graphical** , and **Part Choices** . These regions can be opened/collapsed using the small triangle next to the region name. In the example shown above, the **Location** region is collapsed, while other regions are expanded.
Because the fields available in the *Properties* panel change to suit the document/object currently selected, information about each instance of the panel is distributed throughout the documentation. The best way to learn more about a specific instance of the *Properties* panel is to press **F1** when the cursor is hovering over the panel in Altium Designer. For example, pressing **F1** over the panel when a PCB component is selected for editing will open the [Component Properties collapsible section](/documentation/altium-designer/pcb/placing-components#component_properties) on the [Component Placement](/documentation/altium-designer/pcb/placing-components) page.
### Messages Panel
Whether validating a project, running a design rule check for the active PCB document, performing a mixed-signal simulation, or using any of the other message-enabled features of the software, the *Messages* panel provides an intelligent way of listing any warnings and/or errors that may be present, as well as any status information. The panel supports cross-probing from the selected message in the panel to the object responsible for the message in the associated document.
[![The Messages panel](../../reference-pics/Messages_Panel_AD19.webp)](../../reference-pics/Messages_Panel_AD19.webp)
The *Messages* panel
## Active Bar
The tools most commonly used in each editor are available on the **Active Bar** , which is displayed at the top of the design space. Hover over an icon to view a pop-up of the icon's description. To use the icon displayed, click on it.
![Top image: PCB Active Bar; Bottom image: schematic Active Bar.](../../reference-pics/ActiveBar_PCBSCH.webp)
Top image: PCB **Active Bar** ; Bottom image: schematic **Active Bar** .
The buttons on the **Active Bar** are either single-function or multi-function. Multi-function buttons are indicated by a small white triangle in their bottom-right corner. Click and hold anywhere on a multi-function button for one second or right-click it – a menu will appear listing other available commands. The last-used command will become the default for that button location.
![](../../reference-pics/Tutorial_PCB_ActiveBar_SCH_Wiring_AD24.png)
The **Active Bar** is available when the `UI.UseActiveBar` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
## Main Menus
The main menus allow access to commands and functions for the active document. The menus appear across the top left of each editor and each editor has its own set of menus.
![Main menus for PCB (top image) and SCH (bottom image)](../../reference-pics/MainMenus.webp) Main menus for PCB (top image) and SCH (bottom image)
To use commands, click the title (e.g., **Design** ) then select the desired command from the drop-down menu.
![](../../reference-pics/DesigmMenu.webp)
Some commands have sub-menus, which are indicated by a
. When you hover the cursor over such a command, the sub-menu opens.
## Quick Access Bar
The **Quick Access Bar** is located at the top left of the design space and is used to quickly perform frequently used functions.
[![](../../reference-pics/QuickAccessBar.webp)](../../reference-pics/QuickAccessBar.webp)
- use to exit and close Altium Designer.
- use to save the currently active document.
- use to save all documents in which changes have been made.
- use to access the Open Project dialog in which you can choose the project to open.
- use to undo the last action. The icon is available only if an action has occurred.
- use to redo the last action. The icon is available only if an undo action has been performed.
## Status Bar
The **Status Bar** displays summary information, such as the coordinate position of the cursor, command prompts, shortcut key information, and access to various panels (using the **Panels** button at the right of the Status Bar). You can toggle the display of the **Status Bar** by choosing **View » Status Bar** from the main menus.
![](../../reference-pics/StatusBar.webp)
## Command Status Bar
The **Command Status Bar** provides information about the command currently being used. When a command is not currently being used, this will be reflected in the bar through the status `Idle state - ready for command` . You can toggle the display of the **Command Status Bar** by choosing the **View** **»** **Command Status** command from the main menus.
![The Command Status Bar when the Interactive Routing command of the PCB editor is being used.](../../reference-pics/CommandStatusBat_AD22.webp)
The **Command Status Bar** when the Interactive Routing command of the PCB editor is being used.
## Windows System Resource Monitor
When resource consumption gets to a level considered to be high, a resource warning indicator appears at the bottom-right of Altium Designer. Hover the cursor over the indicator for information about which resource(s) are exceeding associated levels of consumption. Note that the color of the indicator changes to highlight the level of resource consumption.
[![A warning indicator appears when Altium Designer's resource consumption becomes high, and changes color to indicate when action is required.](../../reference-pics/ResourceMonitoringEx_18_0.webp)](../../reference-pics/ResourceMonitoringEx_18_0.webp) A warning indicator appears when Altium Designer's resource consumption becomes high, and changes color to indicate when action is required.
The following resources are monitored:
Memory used by Altium Designer
Count of allocated GDI handles
Percentage of allocated global and session atoms
The resource monitor triggers and displays a warning indicator when any of the above resources reach the following levels:
< 60% normal level (no resource indicator is displayed)
61% to 75% is considered a high level, indicated by a yellow indicator
76% to 90% is considered a very high level, indicated by an orange indicator. In addition, the message indicates that a restart of Altium Designer is advisable.
> 90% is considered a critical level, indicated by a red indicator. In addition, the message indicates that a restart of Altium Designer is advisable.
Only resources that have exceeded the permissible levels will be included in the hover tip message.
It is important to be aware that Windows has a default limit of 10000 GDI handles available per application, it is strongly recommended that you restart Altium Designer when advised to do so.
## Home Page
The Altium Designer **Home Page** is a standalone web page that can be opened as a tab in Altium Designer. The page gives you access to user-focused content, including new features, webinars, videos, blogs, and tutorials. The information on this page is continuously updated and videos are added to help keep you up-to-date on Altium Designer's functionality.
[![](../../reference-pics/HomePage_22.webp)](../../reference-pics/HomePage_22.webp)
The **Home Page** is opened when the application is started. You can close the **Home Page** tab by right-clicking on the tab then choosing **Close Home Page** . To access the **Home Page** after the tab has been closed, click the ![](../../reference-pics/HomeIcon.webp) icon at the top-right corner of the design space.
If you do not want the
Home Page
to open upon starting Altium Designer, disable the
Open Home page on start
option on the
System - General page
of the
Preferences
dialog.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.