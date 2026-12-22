# Design Insight

_Source: https://www.altium.com/documentation/altium-designer/design-insight_

Design projects can quickly become complicated as they evolve, and frequently contain a large number of design documents of varying complexity and amounts of data. While this can present document navigation challenges, a project and its constituent documents are normally navigated through the [Projects panel](/documentation/altium-designer/managing-project-documents#projects_panel) .
Altium Designer also provides *Design Insight* , which is a visually orientated project navigation aid that displays selectable previews of a project's contents and is available from the *Projects* panel. The primary advantage of using a preview-based navigation approach is that it avoids the need to open each document to ascertains its contents. This makes the task of finding the right document simple and fast and provides a quick, visual approach to gaining an overview of a project.
The Design insight features are enabled on the [System – Design Insight](/documentation/altium-designer/preferences/system#design_insight) page of the *Preferences* dialog. Design Insight provides a number of advanced features that assist navigation at the project, document, and even connectivity level, allowing automatic preview without having to physically open multiple sheets.
## Project Insight
Accessed in the *Projects* panel, an intuitive and visual aid to project navigation is available with **Project Insight** , which is part of Altium Designer's **Design Insight** feature. Activate the Project Insight overview by enabling the **Enable Project Insight** box on the [System – Design Insight](/documentation/altium-designer/preferences/system#design_insight) page of the *Preferences* dialog.
Project Insight allows you to preview all of the documents and navigate to a particular document in any project that is open in the *Projects* panel. Hover over the project icon ( ![](../../reference-pics/AD-Ico_ProjectManaged.webp) for a Workspace project, ![](../../reference-pics/AD-Ico_Project.webp) for a local project) in the panel to gain 'insight' into a project's constituent design documents. Navigate to and open a specific document by clicking on its preview image.
[![Visually preview the documents in a project by hovering over the project icon in the Projects panel. Click to open a document.](../../reference-pics/AD_ProjectInsight_19-0.webp)](../../reference-pics/AD_ProjectInsight_19-0.webp)
Visually preview the documents in a project by hovering over the project icon in the *Projects* panel. Click to open a document.
If there are a large number of documents in a project,
and
buttons become active in the preview. Use these to navigate through the project files.
Documents appear in the Project Insight overview in the order they were added to the project. To view the order that the files were added, enable the **Show document position in project** option on the [System – Projects Panel](/documentation/altium-designer/preferences/system#projects_panel) page of the *Preferences* dialog. A number will appear next to the document entries in the *Projects* panel. Refresh the view by closing and reopening the panel.
## Document Insight
The Design Insight preview function also applies to individual document entries in the *Projects* panel as a **Document Insight** . Activate the Document Insight preview by checking the **Enable Document Insight** box on the [System – Design Insight](/documentation/altium-designer/preferences/system#design_insight) page of the *Preferences* dialog.
As with the Project Insight feature, hover the cursor over a document icon – such as ![](../../reference-pics/AD-Ico_SchDocument.webp) for a schematic – to view a preview graphic of the document. Click on the image to open the document in its editor. Note that the document must have been open at least once for the preview to be displayed.
If the document has not been opened, the preview will state " **Open <document name> to Generate Preview.** "
![](../../reference-pics/DocumentInsightProjectsPanel.webp)
## Connectivity Insight
The **Connectivity Insight** option provides a preview of the connected net/pin relationship between objects and project schematics. Within a schematic, hover over a component object to preview its sub-parts, a sheet symbol to preview its child sheets, and a net to see its connectivity within the project structure. Enable this Design Insight feature by checking the **Enable Connectivity Insight** option on the [System – Design Insight](/documentation/altium-designer/preferences/system#design_insight) page of the *Preferences* dialog.
[![](../../reference-pics/AD_ConnectivityInsight1_19-0.webp)](../../reference-pics/AD_ConnectivityInsight1_19-0.webp)
For the Design Insight views to open when hovering over content, the **Mouse Hover** option must be enabled in the **Connectivity Insight Options** region on the [System – Design Insight](/documentation/altium-designer/preferences/system#design_insight) page of the *Preferences* dialog. The Insight preview also can be opened using the `Alt+DoubleClick` shortcut on the related icon/object if that option is enabled.
Adding to this capability is a feature that is accessed by hovering over an object that belongs to a signal net then pressing `Ctrl+Alt` . This opens a selectable tree view. Click the desired sheet in the tree to quickly jump to that document.
[![](../../reference-pics/Connectivity_AD_21_6.webp)](../../reference-pics/Connectivity_AD_21_6.webp)
This feature can be enabled/disabled on the [System – Design Insight page](/documentation/altium-designer/preferences/system#design_insight) of the *Preferences* dialog by checking/unchecking the **Mouse Hover** option for the **Document Tree** entry.
[![](../../reference-pics/DesignInsight_MouseHover_AD21.webp)](../../reference-pics/DesignInsight_MouseHover_AD21.webp)
### Net Name Identification
Both net name (logical) and physical name associated with a schematic wire are shown when the cursor is hovered over that wire. This particularly applies in hierarchical designs, where a net can have a name that is local to a schematic (a *logical* net name). The *physical* name of a net is its actual netlist assignment and that used for connectivity in the PCB.
[![](../../reference-pics/SCH_NetNames1.webp?s20210d1764243882098)](../../reference-pics/SCH_NetNames1.webp?s20210d1764243882098)
[![](../../reference-pics/SCH_NetNames2.webp?s20066d1764243896570)](../../reference-pics/SCH_NetNames2.webp?s20066d1764243896570)
This feature can be enabled/disabled on the [System – Design Insight page](/documentation/altium-designer/preferences/system#design_insight) of the *Preferences* dialog by checking/unchecking the **Mouse Hover** option for the **Object Hints** entry.
The **Net Name** and **Physical Name** associated with a wire can are also shown in the **General (Net)** region of the *Properties* panel when the wire is selected in the design space.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.