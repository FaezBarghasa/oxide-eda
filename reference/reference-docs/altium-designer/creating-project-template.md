# Creating a Project Template

_Source: https://www.altium.com/documentation/altium-designer/creating-project-template_

A project template includes document configurations and settings that you know you will frequently apply to various projects. They can include the common document and file types that make up a project, as well as additional reference documentation and configuration files. Project options configured in a project template will also be applied when creating design projects using this template. The advantage of using project templates is that a template can contain, if required, a full set of common project files (including Output Jobs) and ratified project/document options, design rules, parameters, units settings, document title blocks, grid settings, project release options, and much more.
Project templates can be created for PCB, multi-board and harness project types.
Some project templates are provided by default in the connected Workspace if you opted to include Sample Data upon the activation/installation of your Workspace in the `Managed Content\Templates\Project Templates` Workspace folder.
## Creating a Workspace Project Template
To create a new project template in your connected Workspace, perform the following steps.
1. Open the **Templates** tab of the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog.
2. Select the **Project** command from the menu of the **Add** button or the context menu of the template grid. [![](../../reference-pics/DMTemplates_Project_ADD.webp?s26232d1759358254662)](../../reference-pics/DMTemplates_Project_ADD.webp?s26232d1759358254662)
3. After selecting the command, click **OK** in the pop-up *Close Preferences* dialog that opens to close the *Preferences* dialog and open the temporary editable project in the *Projects* panel. A planned revision of the new project template will be created automatically in a Workspace folder of the `Project Templates` type.
4. Define project content and options as required, appropriate for its use as a template from which future design projects will be built. Note that you can use a special `[ProjectName]` syntax in the template document names to use the Automated Document Naming feature. Documents that have been saved during the template editing process are located in temporary local storage and are correctly included in the saved template revision.
5. Use the **Save to Server** control to the right of the project's entry in the *Projects* panel to save the project to the Workspace. The *Edit Revision* dialog will open in which you can define **Name** and **Description** and add release notes as required. The project structure will close after it is saved. The project and all associated source files will be stored in the revision of the Workspace project template.
The saved data stored in the Workspace consists of the project file and all associated source files. To see the template files, switch to the **Preview** aspect view tab when the template is selected in the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) .
[![Browse the saved revision of the project template in the Explorer panel. Switch to the Preview aspect view tab to see the template files.](../../reference-pics/DwaCWS_PRJTemplates_Released_AD21_9.webp)](../../reference-pics/DwaCWS_PRJTemplates_Released_AD21_9.webp)
Browse the saved revision of the project template in the *Explorer* panel. Switch to the **Preview** aspect view tab to see the template files.
To open a file that is stored in a project template, click on the file on the **Preview** aspect view tab for the revision. The file will open in Altium Designer.
### Automated Document Naming
A valuable feature that becomes available when you apply a project template to a new design is the automatic naming of the template’s constituent documents. This capability is enabled by including a special `[ProjectName]` syntax in the template document names, which will be replaced by the nominated project Name when the template is used for a new project.
As an example, if a schematic document in a project template is named `[ProjectName].SchDoc` , and that template is then used for a new Altium Designer project called `Flux_Triangulator` , then the schematic file created in the project will be named `Flux_Triangulator.SchDoc` . Note that the naming string can coexist with other characters, so a template document such as `[ProjectName]_Top-Level-Structure.SchDoc` will become a project document named `Flux_Triangulator_Top-Level-Structure.SchDoc` in a newly created project that has been named `Flux_Triangulator` .
![Example project prepared as a template, and using the [ProjectName] syntax to facilitate automated document naming when that template is reused.](../../reference-pics/DwaCWS_PRJTemplates_DefinedProjectwithAutomatedNaming_AD21_9.webp)
Example project prepared as a template, and using the `[ProjectName]` syntax to facilitate automated document naming when that template is reused.
### Saving an Existing Project as a Workspace Project Template
You also can save an existing design project directly to the Workspace to be used as a template. The process is as follows:
1. Open the existing design project within Altium Designer, ensuring that the [project is active](/documentation/altium-designer/opening-projects-documents#active_versus_focused) in the *Projects* panel.
2. Make changes as required to ready the project for use as a template. It is a good idea to create a dedicated project, with its content and configuration specifically arranged for use as a project template, but this is not essential. You can take an existing fully defined project and run with that, editing it at a later date to fine tune the template configuration and content. When preparing the project for saving to the Workspace as a project template, it is worth noting that all major files in that project will become source files in the project template. This includes all design documents and the objects or content they contain, and other files held in the project’s host folder, including any common files that are unused. As such, it is worthwhile taking the time to review and fine tune the source project so that the final project template will only contain the files, content and settings required for the desired template.
3. Choose **File » Save Project As Template to Server** from the main menus. A confirmation dialog will open letting you know where in the connected Workspace's folder structure, and with what name (that of the original project), the project template will be saved.
4. After clicking **OK** , the project will be saved to the connected Workspace. An information dialog will inform you of the successful save.
[![Example of saving an existing project to the Workspace to which you are actively connected, as a project template.](../../reference-pics/DwaCWS_PRJTemplates_SendToServerEx_AD21_9.webp)](../../reference-pics/DwaCWS_PRJTemplates_SendToServerEx_AD21_9.webp)
Example of saving an existing project to the Workspace to which you are actively connected, as a project template.
If the required project to be saved to the Workspace resides in the **Local Template folder** (defined at the bottom of the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog) and is listed under the **Local** entry of the template grid, it can be migrated to a new Workspace project template by right-clicking on it and selecting the **Migrate to Server** command. Click the **OK** button in the *Template migration* dialog to proceed with the migration process. As stated in the dialog, the original project file will be added to a Zip archive in the local template folder (and hence it will not be visible under the **Local** template list).
### Using a Workspace Project Template
A project template saved to the Workspace can be used in the creation of future design projects. When you are connected to your Workspace, available templates will be presented when [creating a new project through the Create Project dialog](/documentation/altium-designer/creating-projects-documents#Creating_a_New_Project_Using_the_Create_Project_Dialog) ( **File » New » Project** ). In the example shown below, a new PCB project is being created, using one of the available Workspace project templates – `PCB_TMPL_SIMPLE` . Notice that some of the resulting new project's document names use the supplied project **Name** , courtesy of the template documents having been named using the `[ProjectName]` syntax discussed above .
[![Choose from the latest revisions of project templates, shared with you, when creating a new project.](../../reference-pics/PrjTemplates_ReuseEx_AD23_7.webp)](../../reference-pics/PrjTemplates_ReuseEx_AD23_7.webp)
Choose from the latest revisions of project templates, shared with you, when creating a new project.
A Workspace project template can also be used as a configuration data item in one or more defined
Environment Configurations
. An environment configuration is used to constrain a designer's working environment to only use company-ratified design elements. Environment configurations are defined and stored within the Team Configuration Center – a service provided through the Workspace. Once you have connected to the Workspace, and chosen (if applicable) from the selection of environment configurations available to you, Altium Designer will be configured, with respect to use of project templates. If the chosen environment configuration has one or more defined project templates, then
only
those defined templates can be used. If the chosen environment configuration applicable to you does not have any project templates specified/added, or is set to
Do Not Control
, then these will remain manually definable. In other words, you are free to use local templates. For more information, see
Environment Configuration Management
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
Saved revisions of project templates can also be reused directly through the Workspace's browser interface. When adding a new project – from the
Projects
page of the interface – the templates available to you will be listed in the subsequent window. All project templates available to you will be listed, and across all supported project types. The newly created project structure, which can be subsequently edited in Altium Designer, is based on the selected project template. For more information, see
Creating a New Project
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
### Editing a Workspace Project Template
At any stage, you can come back to a project template in the Workspace and edit it. From the **Templates** tab of the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog, right-click on the template entry and choose the **Edit** command from the context menu. The latest revision of the project template will be opened in the *Projects* panel as a temporary editable project, ready for editing. Make changes as required, then save the project into the next revision of the project template.
To access project release options for the project template being edited, right-click the project entry in the *Projects* panel and select the **Project Release Options** command. In the *Project Release Options* dialog that opens, you can configure the relevant options, including Item Naming schemes.
[![](../../reference-pics/Dlg_ProjectTemplateOptions_EditItemNaming_AD23.webp?s18614d1739890737323)](../../reference-pics/Dlg_ProjectTemplateOptions_EditItemNaming_AD23.webp?s18614d1739890737323)
Learn more about [Design Project Release](/documentation/altium-designer/preparing-for-manufacture/design-release) .
## 
## Creating a Local Project Template
A local project template can also be created by performing the following steps.
1. Create a new project using the [Create Project dialog](/documentation/altium-designer/creating-projects-documents#Creating_a_New_Project_Using_the_Create_Project_Dialog) ( **File » New » Project** ).
2. Define project content and options as required, relevant to its use as a template from which future design projects will be created. Note that you can use special `[ProjectName]` syntax in the template document names to use the Automated Document Naming feature.
3. Copy the content of the project folder on your hard drive to the local templates folder defined in the **Local Template folder** field at the bottom of the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog. You can quickly browse to the project folder from the *Project* panel by right-clicking the project entry in the panel and selecting the **Explore** command from the context menu.
Local project templates are listed on the **Templates** tab of the [Data Management – Templates page](/documentation/altium-designer/preferences/data-management#templates) of the *Preferences* dialog in the **Local** region of the grid. A local project template can be selected for use when creating a new project using the *Create Project* dialog.
To use local templates, make sure that the
Template visibility
option is set to
Server & Local
on the
Data Management – Templates page
of the
Preferences
dialog.
[![Local project templates are listed on the Data Management – Templates page of the Preferences dialog. Set the Templates visibility option to Server &amp; Local to use local templates.](../../reference-pics/DMTemplates_TemplateVisibility.webp?s21618d1759358556246)](../../reference-pics/DMTemplates_TemplateVisibility.webp?s21618d1759358556246)
Local project templates are listed on the **Data Management – Templates** page of the *Preferences* dialog. Set the **Templates visibility** option to `Server & Local` to use local templates.
[![Select a local project template when creating a design project.](../../reference-pics/Dlg_CreateProject_LocalPCBTemplate_AD23_7.webp)](../../reference-pics/Dlg_CreateProject_LocalPCBTemplate_AD23_7.webp)
Select a local project template when creating a design project.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.