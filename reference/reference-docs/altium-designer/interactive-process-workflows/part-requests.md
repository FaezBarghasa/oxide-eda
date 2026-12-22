# Process-based Part Requests

_Source: https://www.altium.com/documentation/altium-designer/interactive-process-workflows/part-requests_

The number of design components available to an engineer when capturing their next design can vary from a few hundred scattered across individual symbol and model libraries to hundreds of thousands, stored in a dedicated company parts database. But no matter how many components are available to hand, there will always be more that aren't, and that need to be created and added for reuse.
For a small design house, an engineer will simply change 'hats' and become the Librarian – whipping up required components that are missing from their design arsenal. However, for a larger organization that employs a dedicated library department to grow and maintain the design components – accessible to all engineers and designers in that organization – it makes sense to submit requests for new (missing) components to that department. Providing an elegant solution to this, Altium Designer offers the *Part Requests* feature.
An engineer can simply put in a request for one or more parts to be created, and get notified when that request has either been completed, and the component(s) made available or rejected (and why). The requestor supplies as much key information to support their request as possible (manufacturer and part number(s), description(s), any relevant datasheet (PDF or URL)). Stub Component Items can even be created that the librarian can then run with (and finish off).
Note this document looks at the default Part Request functionality, based on Workflows. Should you wish to use the [legacy Part Request](/documentation/altium-designer/schematic/part-requests) approach when connected to an [Enterprise Server Workspace](/documentation/enterprise-server) , you can. To do so, enable the **Legacy Part Requests Active** option, on the **Admin – Settings – Vault – Legacy Part Requests** page of the Enterprise Server Workspace's [browser interface](/documentation/enterprise-server/browser-based-access-management) .
## Part Request Process Workflows
*Related page:* *Creating & Managing Processes* ( [Altium 365 Workspace](/documentation/altium-365/creating-managing-processes) , [Enterprise Server Workspace](/documentation/enterprise-server/creating-managing-processes) )
Altium Designer provides a powerful collaborative design environment. Part of that is the support for *Workflows* that guide a company's designers through typical, everyday design processes such as the creation of new parts. Each Workflow that is used to implement a particular design process is created as part of a *Process Definition* . It can therefore be referred to as that process's underlying Workflow, or simply a *Process Workflow* .
Processes and their Workflows are created and managed through the Workspace's browser interface – by an Administrator of that Workspace. A single predefined process definition for Part Requests is activated for use out-of-the-box ( `New Part Request` ). This can be found on the **Part Requests** tab of the **Admin – Processes** page of the browser interface. Use this, modify it, or create your own as required, to suit the needs of making part requests within your company. In addition, five more sample process definitions are available – `New Part Request Assign` , `New Part Request Multiple Tasks` , `Part Request with PLM Part Create` , `Part Request with lifecycle change` , and `New Part Request Notify 3rd party` . These cannot be activated and used as is. Each of these is therefore more like a 'template' – edit to suit your company's requirements, name, and save as a new process definition, which you can then activate and use, along with all other definitions in the Part Requests process theme.
`New Part Request` – active for use, and the workflow diagram for which is shown below. [![The workflow diagram of the New Part Request process definition.](../../../reference-pics/ANS_Processes-NewPartRequestDiagram_3_0.webp?VersionId=tx6ByTgeLcjnUhjRF1DuYF7HtdGh_rTg)](../../../reference-pics/ANS_Processes-NewPartRequestDiagram_3_0.webp?VersionId=tx6ByTgeLcjnUhjRF1DuYF7HtdGh_rTg)
The workflow diagram of the `New Part Request` process definition.
`New Part Request Assign` – template sample definition, from which you can make your own definition (edit, name, then save/deploy). The workflow diagram is shown below. [![The workflow diagram of the New Part Request Assign sample process definition.](../../../reference-pics/ANS_Processes-NewPartRequestAssignDiagram_3_0.webp?VersionId=L4R3NVwiNTr6osCd15Q573us9aJPvu4U)](../../../reference-pics/ANS_Processes-NewPartRequestAssignDiagram_3_0.webp?VersionId=L4R3NVwiNTr6osCd15Q573us9aJPvu4U)
The workflow diagram of the `New Part Request Assign` sample process definition.
`New Part Request Multiple Tasks` – template sample definition, from which you can make your own definition (edit, name, then save/deploy). The workflow diagram is shown below. [![The workflow diagram of the New Part Request Multiple Tasks sample process definition.](../../../reference-pics/ANS_Processes-NewPartRequestMultipleTasksDiagram_3_0.webp?VersionId=WY5SfobpWbcvH38.fEQ8LVUD4doPB2oQ)](../../../reference-pics/ANS_Processes-NewPartRequestMultipleTasksDiagram_3_0.webp?VersionId=WY5SfobpWbcvH38.fEQ8LVUD4doPB2oQ)
The workflow diagram of the `New Part Request Multiple Tasks` sample process definition.
`Part Request with PLM Part Create` – template sample definition, supporting the automatic creation of a Component in your PLM instance, and then propagation of the generated part number back to the component in the Workspace. The workflow diagram is shown below. [![The workflow diagram of the Part Request with PLM Part Create sample process definition.](../../../reference-pics/ANS_Processes-PartRequestwithPLMPartCreateDiagram_3_0.webp?VersionId=XbvuzbkV4I47oX_nCpjcNH1.jaJkyzc_)](../../../reference-pics/ANS_Processes-PartRequestwithPLMPartCreateDiagram_3_0.webp?VersionId=XbvuzbkV4I47oX_nCpjcNH1.jaJkyzc_)
The workflow diagram of the `Part Request with PLM Part Create` sample process definition. One important thing to note is that when you modify this sample definition to create your own, you must specify the PLM instance into which parts are to be created. Select the **Create Part in PLM** entity in the workflow diagram and choose the PLM instance from the drop-down menu associated with the **PLM Instance** field. This menu lists all currently defined PLM instances (as defined on the **PLM Integration** page of the interface).
`Part Request with lifecycle change` – template sample definition, providing the ability to change lifecycle state of a component. The workflow diagram is shown below. [![The workflow diagram of the Part Request with lifecycle change sample process definition.](../../../reference-pics/NEXUS_Processes_PartRequestWithLifecycleChangeDiagram.webp?VersionId=Lnu8ZtYgaWGe59CBXrC8cRxDKwis28vR)](../../../reference-pics/NEXUS_Processes_PartRequestWithLifecycleChangeDiagram.webp?VersionId=Lnu8ZtYgaWGe59CBXrC8cRxDKwis28vR)
The workflow diagram of the `Part Request with lifecycle change` sample process definition.
`New Part Request Notify 3rd party` – sample definition, providing the ability to trigger EDS notification with parameters from the workflow, and await a response from EDS. This can be used to integrate a 3rd party system into Enterprise Server processes (requires access to Enterprise Server SDK), giving you the ability to further customize your workflows, and support influencing of decisions in the workflow for a process from an external source. The workflow diagram is shown below. [![The workflow diagram of the New Part Request Notify 3rd party sample process definition.](../../../reference-pics/ANS_Processes-NewPartRequestNotify3rdPartyDiagram_3_0.webp?VersionId=NbEp6jy64WsxSeefOGar0jojcFfSeZyX)](../../../reference-pics/ANS_Processes-NewPartRequestNotify3rdPartyDiagram_3_0.webp?VersionId=NbEp6jy64WsxSeefOGar0jojcFfSeZyX)
The workflow diagram of the `New Part Request Notify 3rd party` sample process definition.
A powerful
Process Workflow Editor
provides the flexibility for you to build processes with workflows that can be as simple, or as complex as needed, and in-line with your company's requirements.
## Initiating Part Requests
Once the required set of process definitions for the Part Requests process theme are crafted as required for your company, those definitions that are activated will be available for use by all users once they are actively connected to the Workspace. The following sections take a look at where a designer can access, and start these active processes – both through the Altium Designer, as well as the Workspace's browser interface.
Administrators for the Workspace can start a new instance of any activated process definition – directly from the
Part Requests
tab within the
Processes
area of the Workspace's browser interface – by clicking the
control.
### From within the Altium Designer
From within Altium Designer, activated process definitions that are part of the Part Requests theme can be accessed in the following places:
From the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . Right-click within the main area of the panel – the active part request process definitions are available from the **Operations » Submit Request** sub-menu. Alternatively, click on the **Submit request** link under the `Need more components?` section. [![Initiating a Part Request from within the Component panel.](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_ComponentsPanel_AN4.webp?VersionId=V7DCSP9nnVWc6CRdQO12diBRLZlsyJMt)](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_ComponentsPanel_AN4.webp?VersionId=V7DCSP9nnVWc6CRdQO12diBRLZlsyJMt)
Initiating a Part Request from within the *Component* panel. If no active process definitions are available for the Part Requests process theme, the **Submit Request** sub-menu will be grayed out (not available). You may need to sign out of the Workspace and back in again, or restart Altium Designer, to refresh.
From the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) . If the currently selected search item has no ![](../../../reference-pics/MPSPanel_HasModelsIcon_3_0.webp?VersionId=BV_TZYk20ctiKNw5mxg2NoRb3RCnPJMf) icon, the **Details** pane (accessed by clicking ![](../../../reference-pics/MPSPanel_InfoPaneButton_3_0.webp?VersionId=FM2qofgHn6qJ0aAYUNDS18QEqM9tzQei) ) will present the ![](../../../reference-pics/MPSPanel_RequestButton_3_0.webp?VersionId=5dUoOyGQCONpz0lzVm_y8xrTx7s2XhD8) button. Click the drop-down part of the button to access a menu of the active part request process definitions. Clicking the main part of the button directly will launch the first process definition in the list. Requesting a part through the *Manufacturer Part Search* panel provides the added benefit that it will auto-fill key information for you, including all data sheets and parametric information. [![Initiating a Part Request from within the Manufacturer Part Search panel, from a component without models.](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_1_AN4.webp?VersionId=rlIHHZCWSl2w0wQLAe4VRy8NyF_stBeP)](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_1_AN4.webp?VersionId=rlIHHZCWSl2w0wQLAe4VRy8NyF_stBeP)
Initiating a Part Request from within the *Manufacturer Part Search* panel, from a component without models. If no active process definitions are available for the Part Requests process theme, the ![](../../../reference-pics/MPSPanel_RequestButton_3_0.webp?VersionId=5dUoOyGQCONpz0lzVm_y8xrTx7s2XhD8) button will be grayed out (not available). You may need to sign out of the Workspace and back in again, or restart Altium Designer, to refresh. If the currently selected search item has an ![](../../../reference-pics/MPSPanel_HasModelsIcon_3_0.webp?VersionId=BV_TZYk20ctiKNw5mxg2NoRb3RCnPJMf) icon, the active part request process definitions will be available from the menu associated with the ![](../../../reference-pics/MPSPanel_DownloadButton_3_0.webp?VersionId=bS8IYt1Ldq_uLlpNG0mfPVc_XF3_lX3H) button (click on the drop-down part of the button). [![Initiating a Part Request from within the Manufacturer Part Search panel, from a component with models.](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_2_AN4.webp?VersionId=gU_0rJ1tH7uxNQ8tnGUWLGujFnyHGmTf)](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_2_AN4.webp?VersionId=gU_0rJ1tH7uxNQ8tnGUWLGujFnyHGmTf)
Initiating a Part Request from within the *Manufacturer Part Search* panel, from a component with models. The active part request process definitions can also be accessed from the right-click menu for the main area of the panel, from the **Submit Request** sub-menu. [![Initiating a Part Request from within the Manufacturer Part Search panel's main area.](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_3_AN4.webp?VersionId=fYYAsvDi.kMEMG.M7eRNhWn25JoYEVk6)](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_MPSPanel_3_AN4.webp?VersionId=fYYAsvDi.kMEMG.M7eRNhWn25JoYEVk6)
Initiating a Part Request from within the *Manufacturer Part Search* panel's main area. If no active process definitions are available for the Part Requests process theme, the **Submit Request** sub-menu will be grayed out (not available). You may need to sign out of the Workspace and back in again, or restart Altium Designer, to refresh.
From the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , when the dedicated **Part requests** folder is selected or after having conducted a search. The ![](../../../reference-pics/ExplorerPanel_SubmitRequestButton-LegacyPRDisabled_3_0.webp?VersionId=H7QifCa09L6yLz6YSU9gaczMDtG_PKqu) button will be available which, when pressed, will present the active part request process definitions available to choose from. [![Initiating a Part Request from within the Explorer panel.](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_ExplorerPanel_AN4.webp?VersionId=VmGUdQz.zfj_U2MI8.AlDOhEg_g9YsWU)](../../../reference-pics/NEXUS_Processes_PartRequestsAccess_ExplorerPanel_AN4.webp?VersionId=VmGUdQz.zfj_U2MI8.AlDOhEg_g9YsWU)
Initiating a Part Request from within the *Explorer* panel. Note that if the [Legacy Part Requests feature](/documentation/altium-designer/schematic/part-requests) has been enabled for an Enterprise Server Workspace, then the button will appear as ![](../../../reference-pics/ExplorerPanel_SubmitRequestButton-LegacyPREnabled_3_0.webp?VersionId=AVqv1bfOmgLr_p5TA6mbPN1tnjSQuUvx) . An additional entry relating to new part requests using that legacy functionality will also appear on the menu. This will have the suffix `(Legacy)` . If no active process definitions are available for the Part Requests process theme, and the Legacy Part Requests feature is not enabled, the **Submit Request** button will not be shown. You may need to sign out of the Workspace and back in again, or restart Altium Designer, to refresh.
#### Starting a Request
After choosing the required part request process definition, the *Start Part Request* dialog will appear. This will present controls for defining the requested part – supply as much information as possible so that the person assigned to make the component can deliver the part exactly as needed.
The actual information contained in the dialog will depend on the content defined in the associated form for the `Start` element of the process workflow. The following image shows the form defined for the `Start` element of the `New Part Request` process definition, along with the resulting *Start Part Request* dialog when that definition is run from the *Components* panel or the *Explorer* panel.
[![Example showing the Start Part Request dialog when running the New Part Request process definition from within the Components panel or Explorer panel. The content of the dialog is determined to a great extent from the underlying form for the Start element of that definition's process workflow.](../../../reference-pics/PartRequest_StartEx1_ExplorerandComponentsPanels_AN4.webp?VersionId=w.xNvyo9h.Ch2rL.goL_I8nx.SEDV4lr)](../../../reference-pics/PartRequest_StartEx1_ExplorerandComponentsPanels_AN4.webp?VersionId=w.xNvyo9h.Ch2rL.goL_I8nx.SEDV4lr)
Example showing the *Start Part Request* dialog when running the `New Part Request` process definition from within the *Components* panel or *Explorer* panel. The content of the dialog is determined to a great extent from the underlying form for the Start element of that definition's process workflow.
The following image shows the *Start Part Request* dialog when the `New Part Request` process definition is run from the *Manufacturer Part Search* panel. Submitting a part request from this panel has the added benefit that it will auto-fill key information for you, including all data sheets and parametric information.
[![Example showing the Start Part Request dialog when running the New Part Request process definition from within the Manufacturer Part Search panel. Notice that a lot of information is pre-filled for you (highlighted in green for the part chosen here).](../../../reference-pics/PartRequest_StartEx1_ManufacturerPartSearch_AN4.webp?VersionId=NlXv6NGYMf1qwNgM7.tcbXSqb8g35bA.)](../../../reference-pics/PartRequest_StartEx1_ManufacturerPartSearch_AN4.webp?VersionId=NlXv6NGYMf1qwNgM7.tcbXSqb8g35bA.)
Example showing the *Start Part Request* dialog when running the `New Part Request` process definition from within the *Manufacturer Part Search* panel. Notice that a lot of information is pre-filled for you (highlighted in green for the part chosen here).
For the default part request process definitions, the following controls are available:
**Request title** – the identifying name used for the Part Request. Can be manually entered or remain as the `AUTO` default, which generates a title in the format `<process name> #<incrementing number>` - e.g., `Part Request Lifecycle #9` .
**Part number** – this is a mandatory field indicating to the librarian the specific part number of the part you need them to make.
**Manufacturer** – this is a mandatory field to indicate to the librarian who actually makes the part.
**Description** – this field can be used to give a rich description of the part (typically taken from the manufacturer datasheet).
**Priority** – this is a mandatory field used to indicate the priority of the request. Choose either `Low` , `Medium` , or `High` . The default setting is `Medium` .
**Needed by** – use this field to specify the date by which you need the component to be ready. Clicking within the field will pop-up a calendar window, with which to specify the required date.
**Link** – if you have a URL for the part's datasheet, enter it into this field.
**Datasheets** – if you have any datasheets available for the part, add them using this field, either through a dialog by clicking the ![](../../../reference-pics/ChooseFilesButton.webp?VersionId=ZbQb6PnfANq5Nirt7afGaBPGnLO2TWpX) ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ button, or by dragging and dropping them onto the indicated area. Files of any format can be attached. To remove a file, click on its remove control ( ![](../../../reference-pics/RemoveDatasheetControl_2_0.webp?VersionId=6VL7NoxBDrpo8tGhz9pvGtWU87UFSv3m) ![Click and drag to move](data:image/gif;base64,R0lGODlhAQABAPABAP///wAAACH5BAEKAAAALAAAAAABAAEAAAICRAEAOw==) ​ ).
**Preliminary components** – use this field to add links to any existing symbol, footprint, and component in your Workspace, and which can be used as a basis for creation of the requested part. Click in the field and start typing to access a list of available Items (by Item ID). Choosing an entry will add it to the field. Alternatively, click the ![](../../../reference-pics/PreliminaryComponents_DotDotDotButton_2_0.webp?VersionId=t2M6JPlzIVFDlBasAdWggx4aq_hGCdkm) button to access the *Choose Items* dialog (a trimmed variant of the *Explorer* panel), with which to browse for the required preliminary components. To remove an entry, click on its close control ( ![](../../../reference-pics/PreliminaryComponentsRemovalCross_2_0.webp?VersionId=UGto12VUAYdXKibDumwsUY5latcqrJaJ) ). [![Add links to existing content in the Workspace, which can be used when creating the requested part.](../../../reference-pics/PreliminaryComponentsEx_3_0.webp?VersionId=1E.14KclZHwv8Dis6v3VoKC91VvL27xy)](../../../reference-pics/PreliminaryComponentsEx_3_0.webp?VersionId=1E.14KclZHwv8Dis6v3VoKC91VvL27xy)
Add links to existing content in the Workspace, which can be used when creating the requested part.
**Properties** – this field is only available when starting the request from a chosen part in the *Manufacturer Part Search* panel and simply loads/presents the parameters for that part, along with their values.
Remember, the controls available to you will depend on how the form for the
Start
element for your part request process definition has been defined. You may have similar controls, more controls, less controls, and different controls – that's the beauty of being able to tailor-make the process flows and their elements to your company's needs.
With all data entered/specified as required, click the ![](../../../reference-pics/StartButton-Available.webp?VersionId=7tApxRD_C5zwctPHy0VWjigCaVk8ZIaN) button to initiate the request. The **Part number** , **Manufacturer** , and **Priority** fields are the bare minimum pieces of data that are required for a part request to be processed, and hence they are mandatory fields. If you try to start the request without one of these fields defined, the field will be flagged as required, presented with a red exclamation sign icon, and the ![](../../../reference-pics/StartButton-Unavailable.webp?VersionId=igFg6VHn9e3QLk64seUT1g1gS_l9zu.G) button made unavailable.
[![The Part number, Manufacturer and Priority are essential pieces of information needed to create the new part and, as such, are mandatory – you cannot proceed with the request while one of these remains undefined.](../../../reference-pics/PartRequest_StartEx3-RequiredFieldsUndefined_3_0.webp?VersionId=2bDVpEjopT_r9pHNTB8OxGJ0JN9GU_u1)](../../../reference-pics/PartRequest_StartEx3-RequiredFieldsUndefined_3_0.webp?VersionId=2bDVpEjopT_r9pHNTB8OxGJ0JN9GU_u1)
The **Part number** , **Manufacturer** and **Priority** are essential pieces of information needed to create the new part and, as such, are mandatory – you cannot proceed with the request while one of these remains undefined.
### From the Browser Interface of the Workspace
From the Workspace's browser interface, activated process definitions that are part of the Part Requests theme can be accessed from the **Part Requests** page, by clicking the ![](../../../reference-pics/ANS_Processes-BBISubmitRequestButton_3_0.webp?VersionId=OVZA0Hy6zNpYEtNztMFro03DIhIObvH5) button at the top-right of the page.
[![Accessing activated Part Requests definitions from the Part Requests page of the Workspace's browser interface. Shown here is accessing the definitions in an Altium 365 Workspace. Hover the cursor over the image to see accessing the definitions in an Enterprise Server Workspace.](../../../reference-pics/Processes_PartRequestsAccess_PartRequestsPage_A365Ent.webp?VersionId=XVRWj0KCXs4RaniLQ69Kx7zhV85Zh0wg)](../../../reference-pics/Processes_PartRequestsAccess_PartRequestsPage_A365Ent.webp?VersionId=XVRWj0KCXs4RaniLQ69Kx7zhV85Zh0wg)
Accessing activated Part Requests definitions from the **Part Requests** page of the Workspace's browser interface. Shown here is accessing the definitions in an Altium 365 Workspace. Hover the cursor over the image to see accessing the definitions in an Enterprise Server Workspace.
If no active process definitions are available for the Part Requests process theme, the
button will be unavailable. If only one process definition exists, the button will not appear with drop-down functionality, and will start that process immediately upon being clicked.
#### Starting the Request
After choosing the required part request process definition, a window will appear whose title reflects the name of the chosen process definition. This will present controls for defining the requested part – supply as much information as possible so that the person assigned to make the component can deliver the part exactly as needed.
The actual information contained in the dialog will depend on the content defined in the associated form for the `Start` element of the process workflow. The following image shows the form defined for the `Start` element of the `New Part Request` process definition, along with the resulting *New Part Request* window.
[![Example showing the New Part Request window when running the New Part Request process definition from within the Workspace's browser interface. The content of the window is determined to a great extent from the underlying form for the Start element of that definition's process workflow.](../../../reference-pics/PartRequest_StartEx_Browser_A365.webp?VersionId=eu7fu8TVypXZxJJmcuJtaDkRMmYV7TzJ)](../../../reference-pics/PartRequest_StartEx_Browser_A365.webp?VersionId=eu7fu8TVypXZxJJmcuJtaDkRMmYV7TzJ)
Example showing the *New Part Request* window when running the `New Part Request` process definition from within the Workspace's browser interface. The content of the window is determined to a great extent from the underlying form for the Start element of that definition's process workflow.
For the default part request process definitions, the following controls are available:
**Request title** – the identifying name used for the Part Request. Can be manually entered or remain as the `AUTO` default, which generates a title in the format `<process name> #<incrementing number>` - e.g., `Part Request Lifecycle #9` .
**Part number** – this is a mandatory field indicating to the librarian the specific part number of the part you need them to make.
**Manufacturer** – this is a mandatory field to indicate to the librarian who actually makes the part.
**Description** – this field can be used to give a rich description of the part (typically taken from the manufacturer datasheet).
**Priority** – this is a mandatory field used to indicate the priority of the request. Choose either `Low` , `Medium` , or `High` . The default setting is `Medium` .
**Needed by** – use this field to specify the date by which you need the component to be ready. Clicking within the field will pop-up a calendar window, with which to specify the required date.
**Link** – if you have a URL for the part's datasheet, enter it into this field.
**Datasheets** – if you have any datasheets available for the part, add them using this field, either through a dialog by clicking the ![](../../../reference-pics/ChooseFilesButton-Browser_3_0.webp?VersionId=bxmXXmxUqfc_rKdQqCFu0o9RYVRM64Yc) button, or by dragging and dropping them onto the indicated area. Files of any format can be attached. To remove a file, click on its remove control ( ![](../../../reference-pics/CloseCross-browser_3_0.webp?VersionId=Ac9U4dCFEqTeCitCpjtI0HVTww.4owd.) ).
**Preliminary components** – use this field to add links to any existing symbol, footprint, and component in your Workspace, and which can be used as a basis for creation of the requested part. Click in the field and start typing to access a list of available Items (by Item ID). Choosing an entry will add it to the field. Alternatively, click the ![](../../../reference-pics/PreliminaryComponents_DotDotDotButton-browser_3_0.webp?VersionId=s2xOpD6b62JDoDpNJXw5NY1paxHe6RS0) button to access the *Explorer* window, with which to browse for the required preliminary components. To remove an entry, click on its close control ( ![](../../../reference-pics/CloseCross2-browser_3_0.webp?VersionId=r.YiqiPM9cN42atUG.fO2nc8vj4YGBgz) ). [![Add links to existing content in the Workspace, which can be used when creating the requested part.](../../../reference-pics/PreliminaryComponentsEx-browser_3_0.webp?VersionId=Xe12TolRgwvGhlmY5Z_95i3YFp9p4iJM)](../../../reference-pics/PreliminaryComponentsEx-browser_3_0.webp?VersionId=Xe12TolRgwvGhlmY5Z_95i3YFp9p4iJM)
Add links to existing content in the Workspace, which can be used when creating the requested part.
Remember, the controls available to you will depend on how the form for the
Start
element for your part request process definition has been defined. You may have similar controls, more controls, less controls, and different controls – that's the beauty of being able to tailor-make the process flows and their elements to your company's needs.
With all data entered/specified as required, click the ![](../../../reference-pics/StartButton-BrowserAvailable_3_0.webp?VersionId=QI6U68hz_hdfZJGZ9Z2hi3kl05x0pud4) button to initiate the request. The **Part number** , **Manufacturer** , and **Priority** fields are the bare minimum pieces of data that are required for a part request to be processed, and hence they are mandatory fields. If you try to start the request without one of these fields defined, the field will be flagged as required.
[![The Part number, Manufacturer and Priority are essential pieces of information needed to create the new part and, as such, are mandatory – you cannot proceed with the request while one of these remains undefined.](../../../reference-pics/PartRequest_StartEx2-RequiredFieldsUndefined-Browser_3_0.webp?VersionId=KmrzGeJWMRqHu9vAM1V4xB0s445egIad)](../../../reference-pics/PartRequest_StartEx2-RequiredFieldsUndefined-Browser_3_0.webp?VersionId=KmrzGeJWMRqHu9vAM1V4xB0s445egIad)
The **Part number** , **Manufacturer** and **Priority** are essential pieces of information needed to create the new part and, as such, are mandatory – you cannot proceed with the request while one of these remains undefined.
## Initial Request Assignment
How a new part request initially gets assigned, depends on the settings defined for **Assignee** , **Except** , and **Task ownership** – defined for the initial User Task encountered after request submission, as part of the process definition's underlying workflow.
Assignee – could be a single user for your Workspace, multiple users, or a specific role (grouping of users).
Except – who is not allowed to work on the task, even if they are part of the assignee scope (for example the requestor should not approve their own part request!).
Task ownership – determines who can act on a task, in relation to the user(s) specified in the Assignee field. The following options are available:
 
 
O
n
e
 
o
f
 
a
s
s
i
g
n
e
d
 
u
s
e
r
s
 
–
 
i
f
 
t
h
e
r
e
 
i
s
 
o
n
l
y
 
a
 
s
i
n
g
l
e
 
u
s
e
r
 
i
n
 
t
h
e
 
A
s
s
i
g
n
e
e
 
f
i
e
l
d
,
 
t
h
e
 
i
n
i
t
i
a
l
 
t
a
s
k
 
o
f
 
w
o
r
k
i
n
g
 
o
n
 
t
h
e
 
r
e
q
u
e
s
t
 
i
s
 
a
s
s
i
g
n
e
d
 
d
i
r
e
c
t
l
y
 
t
o
 
t
h
a
t
 
u
s
e
r
.
 
I
f
 
t
h
e
r
e
 
a
r
e
 
m
u
l
t
i
p
l
e
 
a
s
s
i
g
n
e
e
s
,
 
a
l
l
 
u
s
e
r
s
 
s
e
e
 
t
h
e
 
t
a
s
k
 
i
n
 
t
h
e
i
r
 
t
a
s
k
l
i
s
t
,
 
a
n
d
 
o
n
e
 
o
f
 
t
h
o
s
e
 
u
s
e
r
s
 
a
s
s
i
g
n
s
 
t
h
e
 
t
a
s
k
 
t
o
 
t
h
e
m
s
e
l
f
.
 
 
A
l
l
 
a
s
s
i
g
n
e
d
 
u
s
e
r
s
 
–
 
a
l
l
 
a
s
s
i
g
n
e
e
s
 
r
e
c
e
i
v
e
 
t
h
e
 
t
a
s
k
.
For the default Part Request process definitions, the **Assignee** is defined to be the admins for the Workspace (members of the `Administrators` role). **Task ownership** is set to `One of assigned users` , meaning that one of those administrative users must take on the request.
[![Which user initially receives the task of working on a new part request depends on how the settings for Assignee, Except, and Task ownership have been defined, for the initial user task – in the underlying workflow for the applicable process definition. The image above shows the settings for the default New Part Request process definition.](../../../reference-pics/NEXUS_PartRequestAssignmentEx.webp?VersionId=3e4ezZVSWW8HJZg835ygQIGaSpyBNEu4)](../../../reference-pics/NEXUS_PartRequestAssignmentEx.webp?VersionId=3e4ezZVSWW8HJZg835ygQIGaSpyBNEu4)
Which user initially receives the task of working on a new part request depends on how the settings for **Assignee** , **Except** , and **Task ownership** have been defined, for the initial user task – in the underlying workflow for the applicable process definition. The image above shows the settings for the default `New Part Request` process definition.
## Working on a Part Request
*Related page:* *Working with Tasks* ( [Altium 365 Workspace](/documentation/altium-365/tasks) , [Enterprise Server Workspace](/documentation/enterprise-server/tasks) )
Once a Part Request has been initiated, interaction with that request – or rather its defined process workflow – is through the concept of *Tasks* . A Task relates to a user task defined within the workflow – a point at which action by a user is necessary for the workflow to progress. For a Part Request, the initial task in the workflow will be directed to the person assigned to, and responsible for, creation of that part.
### Accessing Tasks from within Altium Designer
When you are connected to your Workspace through Altium Designer, your current list of tasks will be available through the [Tasklist panel](/documentation/altium-designer/interactive-process-workflows#tasklist_panel) . For Part Request-related tasks, look to the **Title** of the task, which reflects the name of the associated process, along with an instance suffix (e.g., `New Part Request #1` ). The task's name is simply the name given to the user task element in the process's underlying workflow.
![Example Part Request tasks currently assigned to, or available for assignment to, the user currently connected to the Workspace.](../../../reference-pics/PartRequestsinTasklistPanel_AN4.webp?VersionId=TAyRFo0_7AR1brHUANr65J4Xh55stRk4)
Example Part Request tasks currently assigned to, or available for assignment to, the user currently connected to the Workspace.
An unassigned task is displayed in the listing of tasks with the
icon. Tasks assigned to you are distinguished by the
icon.
Clicking on a task's entry will access a dialog containing the form associated with that task. The form presents all information and fields that have been defined for that specific user task – by an administrator when crafting the process workflow – in order to obtain choices, information, or data from the user, which will facilitate the onward progress of that workflow.
If the task is currently unassigned, all users who can take on the task – *Candidates* for that task – will be able to see it in their *Tasklist* panel. To work on such a task, you will need to assign it to yourself first. When you click such a task, the subsequent form provides an ![](../../../reference-pics/AssignToMeButton.webp?VersionId=a4edaVS8Mw9VwEjYr.uy6_Ouv9xdDurc) button – click this to take on the task. After that, you will be able to work on the task, in accordance with its underlying process flow.
[![Example form for a user task associated with the default New Part Request process, when accessed from the Tasklist panel in Altium Designer.](../../../reference-pics/PartRequest_TaskForm-Panel_AN4.webp?VersionId=42XxZEzBfEXPsV3wrtk.mhlOUjKgHQmG)](../../../reference-pics/PartRequest_TaskForm-Panel_AN4.webp?VersionId=42XxZEzBfEXPsV3wrtk.mhlOUjKgHQmG)
Example form for a user task associated with the default `New Part Request` process, when accessed from the *Tasklist* panel in Altium Designer.
To view the underlying workflow for the task's parent process, make the **Diagram** tab active. The diagram shows the complete workflow for the process, and the point that has been reached in that flow – the user task which you are currently addressing, reflected by the inclusion of your name.
[![Accessing the workflow diagram for the default New Part Request process, highlighting the user task requiring action, and by whom.](../../../reference-pics/PartRequest_TaskDiagram-Panel_AN4.webp?VersionId=wwna62FbvScuxalEI0JvKHvfDbiT09xM)](../../../reference-pics/PartRequest_TaskDiagram-Panel_AN4.webp?VersionId=wwna62FbvScuxalEI0JvKHvfDbiT09xM) Accessing the workflow diagram for the default `New Part Request` process, highlighting the user task requiring action, and by whom.
Interact with the form as necessary to complete your task. This could mean choosing an option, making a comment, or attaching additional files/data. For the default `New Part Request` process for example, the task for the creator of the part has three key fields:
Components – use this field to add links to any existing symbol, footprint, and component in your Workspace, and which have been created to deliver the requested part.
Next step – use this field to determine what happens next in the life of this part request:
 
 
C
o
m
p
l
e
t
e
d
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
h
a
v
e
 
c
r
e
a
t
e
d
 
t
h
e
 
p
a
r
t
 
(
a
n
d
 
r
e
l
a
t
e
d
 
d
o
m
a
i
n
 
m
o
d
e
l
s
 
i
f
 
a
p
p
l
i
c
a
b
l
e
)
.
 
 
R
e
j
e
c
t
e
d
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
d
o
 
n
o
t
 
i
n
t
e
n
d
 
t
o
 
c
r
e
a
t
e
 
t
h
e
 
p
a
r
t
 
(
a
n
d
 
c
r
u
c
i
a
l
l
y
,
 
a
d
d
i
n
g
 
a
 
r
e
a
s
o
n
 
w
h
y
 
i
n
 
t
h
e
 
N
o
t
e
 
f
i
e
l
d
)
.
 
 
N
e
e
d
s
 
m
o
r
e
 
i
n
f
o
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
c
a
n
n
o
t
 
c
r
e
a
t
e
 
t
h
e
 
p
a
r
t
 
a
t
 
t
h
i
s
 
t
i
m
e
 
w
i
t
h
o
u
t
 
f
u
r
t
h
e
r
 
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
 
f
r
o
m
 
t
h
e
 
r
e
q
u
e
s
t
o
r
 
(
a
n
d
 
c
r
u
c
i
a
l
l
y
,
 
a
d
d
 
w
h
a
t
 
i
s
 
n
e
e
d
e
d
 
i
n
 
t
h
e
 
N
o
t
e
 
f
i
e
l
d
)
.
Note – use this field to provide a comment in relation to the task. For example, indicating that the newly-created component is 'good to go', or a concise explanation of why the requested part will not be created. And if you require more information from the requestor, this is the place to flag what was missing from the original request!
Once again, the fields available to you will depend on the form crafted for that task as part of the process definition being used. What needs to happen is typically specified within the form, and any data you require to perform your task is usually provided with the form, or as a link. Provided the form for a user task has been crafted intuitively by an administrator at the time the process (and its workflow) were defined, you will be able to efficiently complete each and every task assigned to you, with no ambiguity, and no need to query what needs to be done – unless of course a user has requested a new part for example, and has not provided enough information for you to act upon, in which case you can complete your task by choosing that more information is required!
Once you have filled in the form for your task as required click the ![](../../../reference-pics/ANS_Tasks-SubmitButtonNexus.webp?VersionId=r4BrdTdIYoopyUvLcUVSPDEuIF1ktyUt) button, so that the process can flow to the next relevant stage. The task will be deemed complete and will be removed from the panel. If the next task in the flow is also assigned to you, the associated form will be presented automatically.
If any required fields for the form have not been addressed, the software will detect this. Required fields will be highlighted for you to go back and handle as necessary, before attempting to submit again.
### Accessing Tasks from the Browser Interface of the Workspace
Sign in to your Workspace's browser interface and access the **Tasks** page, to see a list of your currently outstanding tasks, which require action. Each task is a specific stage reached within an associated process workflow.
For Part Request related tasks, look to the **Title** of the task, which reflects the name of the associated process, along with an instance suffix (e.g. `New Part Request #1` ). The task's name is simply the name given to the user task element in the process's underlying workflow.
![Example Part Request tasks currently assigned to, or available for assignment to, the user currently connected to the Workspace. Shown here are Part Request tasks in an Altium 365 Workspace. Hover the cursor over the image to see Part Request tasks in an Enterprise Server Workspace.](../../../reference-pics/PartRequestsinTasksPage_A365Ent.webp?VersionId=.ERcJG3N0V13dzgDSqWEexnz5qpwoam_)
Example Part Request tasks currently assigned to, or available for assignment to, the user currently connected to the Workspace. Shown here are Part Request tasks in an Altium 365 Workspace. Hover the cursor over the image to see Part Request tasks in an Enterprise Server Workspace.
An unassigned task is displayed in the listing of tasks with the
icon. Tasks assigned to you are distinguished by the
icon.
For a user added to
Task management
global operation in the
Edit Operation Permissions dialog
from within Altium Designer, a filter control is provided at the top of the listing of tasks. Use this to quickly switch between viewing all your tasks (
My tasks
) and all tasks across all users (
All tasks
). For other users, the list of tasks is automatically filtered so that only tasks requiring their attention are listed. An administrator can also browse all outstanding tasks – from a process workflow perspective – from the
Browser
tab of the
Processes
page.
Click on the applicable task entry – relevant to the Part Request – to have its associated form presented on the **Form** tab, on the right-hand side of the page. The form presents all information and fields that have been defined for that specific user task – by an administrator when crafting the process workflow – in order to obtain choices, information, or data from the user, which will facilitate the onward progress of that workflow.
If the task is currently unassigned, all users who can take on the task –
Candidates
for that task – will be able to see it. To work on such a task, you will need to assign it to yourself first. This can be done by clicking within the
Assignee
field and starting to type your name – select your entry in the dynamic list. After that, you will be able to work on the task, in accordance with its underlying process flow.
[![Example form for a user task associated with the default New Part Request process, when accessed from the Tasks page in the Workspace's browser interface.](../../../reference-pics/PartRequest_TaskForm_Browser_A365.webp?VersionId=I9BoZoV1mVB8QiBHOhIfTsHwy0RwZrwB)](../../../reference-pics/PartRequest_TaskForm_Browser_A365.webp?VersionId=I9BoZoV1mVB8QiBHOhIfTsHwy0RwZrwB)
Example form for a user task associated with the default New Part Request process, when accessed from the **Tasks** page in the Workspace's browser interface.
To view the underlying workflow for the task's parent process, make the **Diagram** tab active. The diagram not only shows the complete workflow for the process, but also the point that has been reached in that flow – the user task which you are currently addressing, reflected by the inclusion of your name.
![Accessing the workflow diagram for the default New Part Request process, highlighting the user task requiring action, and by whom. In this case, user Pavel.Demidov@altium.com is tasked with creating the requested part, and needs to address the task in order for the workflow to proceed to its next event.](../../../reference-pics/PartRequest_TaskDiagram_Browser_A365.webp?VersionId=rNOVvQe39kA.RqBY1bWtUG4IzO5H2WQk)
Accessing the workflow diagram for the default `New Part Request` process, highlighting the user task requiring action, and by whom. In this case, user `Pavel.Demidov@altium.com` is tasked with creating the requested part, and needs to address the task in order for the workflow to proceed to its next event.
Interact with the form as necessary to complete your task. This could mean choosing an option, making a comment, or attaching additional files/data. For the default `New Part Request` process for example, the task for the creator of the part has three key fields:
Components – use this field to add links to any existing symbol, footprint, and component in your Workspace, and which have been created to deliver the requested part.
Next step – use this field to determine what happens next in the life of this part request:
 
 
C
o
m
p
l
e
t
e
d
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
h
a
v
e
 
c
r
e
a
t
e
d
 
t
h
e
 
p
a
r
t
 
(
a
n
d
 
r
e
l
a
t
e
d
 
d
o
m
a
i
n
 
m
o
d
e
l
s
 
i
f
 
a
p
p
l
i
c
a
b
l
e
)
.
 
 
R
e
j
e
c
t
e
d
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
d
o
 
n
o
t
 
i
n
t
e
n
d
 
t
o
 
c
r
e
a
t
e
 
t
h
e
 
p
a
r
t
 
(
a
n
d
 
c
r
u
c
i
a
l
l
y
,
 
a
d
d
i
n
g
 
a
 
r
e
a
s
o
n
 
w
h
y
 
i
n
 
t
h
e
 
N
o
t
e
 
f
i
e
l
d
)
.
 
 
N
e
e
d
s
 
m
o
r
e
 
i
n
f
o
 
–
 
c
h
o
o
s
e
 
t
h
i
s
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
c
a
n
n
o
t
 
c
r
e
a
t
e
 
t
h
e
 
p
a
r
t
 
a
t
 
t
h
i
s
 
t
i
m
e
 
w
i
t
h
o
u
t
 
f
u
r
t
h
e
r
 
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
 
f
r
o
m
 
t
h
e
 
r
e
q
u
e
s
t
o
r
 
(
a
n
d
 
c
r
u
c
i
a
l
l
y
,
 
a
d
d
 
w
h
a
t
 
i
s
 
n
e
e
d
e
d
 
i
n
 
t
h
e
 
N
o
t
e
 
f
i
e
l
d
)
.
Note – use this field to provide a comment in relation to the task. For example, indicating that the newly-created component is 'good to go', or a concise explanation of why the requested part will not be created. And if you require more information from the requestor, this is the place to flag what was missing from the original request!
Once again, the fields available to you will depend on the form crafted for that task as part of the process definition being used. What needs to happen is typically specified within the form, and any data you require to perform your task is usually provided with the form, or as a link. Provided the form for a user task has been crafted intuitively by an administrator at the time the process (and its workflow) were defined, you will be able to efficiently complete each and every task assigned to you, with no ambiguity, and no need to query what needs to be done – unless of course a user has requested a new part for example, and has not provided enough information for you to act upon, in which case you can complete your task by choosing that more information is required!
Once you have filled in the form for your task as required, click the ![](../../../reference-pics/ANS_Processes-SubmitButton-Browser_3_0.webp?VersionId=0KtGuxG02wjkxce0Ak6JacNVO1lf.Jok) button. The task will be deemed complete and will be removed from your list of tasks. If the next task in the flow is also assigned to you, the associated form will be presented automatically.
If any required fields for the form have not been addressed, the software will detect this and flag that there are errors. Required fields will be highlighted for you to go back and handle as necessary, before attempting to submit again.
## Viewing Part Requests
At any time, any user can view part request activities – both active requests, and closed requests. This can be done from two places.
### Part Requests Page (Workspace Browser Interface)
From the **Part Requests** page of the Workspace's browser interface, you can centrally browse all part requests.
Part request activities will be visible to all users from the
Part Requests
page, helping to prevent multiple requests for the same parts being raised.
[![Browse all part request processes from the one convenient location. Shown here is accessing the Part Requests page in an Altium 365 Workspace. Hover the cursor over the image to see accessing the page in an Enterprise Server Workspace.](../../../reference-pics/PartRequest_Browsing-Browser_A365Ent.webp?VersionId=oIPzXFtlYVMTIu4qzBlIlZrwH8d5rjZ0)](../../../reference-pics/PartRequest_Browsing-Browser_A365Ent.webp?VersionId=oIPzXFtlYVMTIu4qzBlIlZrwH8d5rjZ0)
Browse all part request processes from the one convenient location. Shown here is accessing the **Part Requests** page in an Altium 365 Workspace. Hover the cursor over the image to see accessing the page in an Enterprise Server Workspace.
By default, the upper region of the tab presents all
Active
(running) part request processes. Switch to viewing all
Closed
processes (e.g. completed, rejected, or terminated) using the drop-down field above the list.
For each entry, the following information is presented (where applicable):
Status – the state of the part request process. This can be one of the following:
 
 
A
c
t
i
v
e
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
c
u
r
r
e
n
t
l
y
 
a
c
t
i
v
e
,
 
a
n
d
 
i
t
s
 
a
s
s
o
c
i
a
t
e
d
 
w
o
r
k
f
l
o
w
 
i
s
 
p
r
o
g
r
e
s
s
i
n
g
.
 
 
O
n
 
h
o
l
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
c
u
r
r
e
n
t
l
y
 
a
c
t
i
v
e
,
 
b
u
t
 
i
s
 
a
w
a
i
t
i
n
g
 
i
n
i
t
i
a
l
 
i
n
p
u
t
,
 
s
u
c
h
 
a
s
 
a
s
s
i
g
n
e
e
 
a
l
l
o
c
a
t
i
o
n
,
 
b
e
f
o
r
e
 
i
t
s
 
w
o
r
k
f
l
o
w
 
c
a
n
 
p
r
o
g
r
e
s
s
.
 
 
C
l
o
s
e
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
n
o
w
 
c
l
o
s
e
d
,
 
f
o
r
 
e
x
a
m
p
l
e
 
w
a
s
 
e
i
t
h
e
r
 
s
u
c
c
e
s
s
f
u
l
l
y
 
c
o
m
p
l
e
t
e
d
,
 
o
r
 
r
e
j
e
c
t
e
d
.
 
 
T
e
r
m
i
n
a
t
e
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
n
o
w
 
c
l
o
s
e
d
,
 
a
n
d
 
w
a
s
 
t
e
r
m
i
n
a
t
e
d
 
d
i
r
e
c
t
l
y
 
b
y
 
e
i
t
h
e
r
 
t
h
e
 
i
n
i
t
i
a
t
o
r
 
o
f
 
t
h
e
 
r
e
q
u
e
s
t
,
 
o
r
 
a
 
W
o
r
k
s
p
a
c
e
 
A
d
m
i
n
i
s
t
r
a
t
o
r
.
Process Name – the name of the part request process definition.
Title – this field is used to distinguish between multiple instances of the same part request process. The title is the process name, with an instance suffix ( #1 , #2 , and so on).
State – this is the state currently reached within the process's associated workflow.
Assignee (Active process only) – this is the user who now has a task to perform to move the part request process along from its current workflow state.
Started By – the user who initiated the part request process.
Started At – the date and time at which the part request process was started.
Ended At (Closed process only) – the date and time at which the part request process was ended.
For an active part request process, there is also a **Terminate** control ( ![](../../../reference-pics/NS_Processes-TerminateControl_3_0.webp?VersionId=FFBhe8qd0Y6E3UVguHRdVTFv6pnCcmF9) ). Click this to force-end a part request process. The process will move to the `Closed` listing of part request processes. Only the initiator of a part request, or a member of the `Administrators` role for the Workspace, can terminate a part request process.
Part request processes can be sorted by any column possessing the
control – click on the control, or the column name. Searching can also be conducted, using the
Search
field at the top of the list. Data in all fields except
Status
,
Started At
and
Terminate
can be used to search.
Click on an entry for a part request process to view a diagram of its underlying workflow (on the **Diagram** tab below the list), showing what needs to happen for the process to be completed, and where that process is at along its flow, in terms of who now has a task to perform to move the process along.
Click the
control at the bottom-right to highlight the current point reached in the workflow – the user(s) entry will flash momentarily.
[![Viewing the underlying workflow for a selected part request process on its Diagram tab. Each workflow is built diagrammatically allowing you to see at-a-glance where in the workflow a part request currently sits, and who now has the next task in order to continue progress of that request.](../../../reference-pics/PartRequest_Browsing-BrowserDiagram_A365.webp?VersionId=MJvla5KRMS4pD.S8rk75gyBRRc_82MWi)](../../../reference-pics/PartRequest_Browsing-BrowserDiagram_A365.webp?VersionId=MJvla5KRMS4pD.S8rk75gyBRRc_82MWi)
Viewing the underlying workflow for a selected part request process on its **Diagram** tab. Each workflow is built diagrammatically allowing you to see at-a-glance where in the workflow a part request currently sits, and who now has the next task in order to continue progress of that request.
The following additional tabs are also available:
**Data** – showing all pertinent data for the process. For a part request process, this can include attached datasheets, parametric data, and any preliminary components. Applicable entities, such as datasheets, will appear as hyperlinks for quick navigation to, or opening of.
History – showing a history of actions taken along the process's workflow.
[![Use the Data and History tabs to browse more detail for the part request process, and a trail of its workflow activity, respectively.](../../../reference-pics/PartRequest_Browsing-BrowserDataandHistoryEx_A365.webp?VersionId=ATxjArjjBWab9024rXxxn1TfMYrbC7uB)](../../../reference-pics/PartRequest_Browsing-BrowserDataandHistoryEx_A365.webp?VersionId=ATxjArjjBWab9024rXxxn1TfMYrbC7uB)
Use the **Data** and **History** tabs to browse more detail for the part request process, and a trail of its workflow activity, respectively.
### Tasklist Panel (Altium Designer)
When you are connected to your Workspace through Altium Designer, all process-based activities that you have initiated will be available to browse in the **Activities** region of the [Tasklist panel](/documentation/altium-designer/interactive-process-workflows#tasklist_panel) . To list only Part Request processes, click the ![](../../../reference-pics/PartRequest_Browsing-Panel-CogButton.webp?VersionId=IjYwGyup6IuRWKGKBhzWhX6gLV4OT9Ch) button, and disable the **Project Activity** and **Project Creation** entries (leaving only the **Part Request** entry enabled).
![Access the part requests that you have initiated, directly from within Altium Designer.](../../../reference-pics/PartRequest_Browsing-Panel_AN4.webp?VersionId=GnYYEepFCgWhPu6V3uIfVf7sJ0STYYE9)
Access the part requests that you have initiated, directly from within Altium Designer.
By default, the region presents all
Active
(running) part request processes. Switch to viewing all
Closed
processes (e.g. completed, rejected, or terminated) by clicking the
button, and enabling the
Show closed
entry.
For each entry, the following information is presented (where applicable):
State – the state of the part request process. This can be one of the following:
 
 
A
c
t
i
v
e
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
c
u
r
r
e
n
t
l
y
 
a
c
t
i
v
e
,
 
a
n
d
 
i
t
s
 
a
s
s
o
c
i
a
t
e
d
 
w
o
r
k
f
l
o
w
 
i
s
 
p
r
o
g
r
e
s
s
i
n
g
.
 
 
O
n
 
h
o
l
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
c
u
r
r
e
n
t
l
y
 
a
c
t
i
v
e
,
 
b
u
t
 
i
s
 
a
w
a
i
t
i
n
g
 
i
n
i
t
i
a
l
 
i
n
p
u
t
,
 
s
u
c
h
 
a
s
 
a
s
s
i
g
n
e
e
 
a
l
l
o
c
a
t
i
o
n
,
 
b
e
f
o
r
e
 
i
t
s
 
w
o
r
k
f
l
o
w
 
c
a
n
 
p
r
o
g
r
e
s
s
.
 
 
C
l
o
s
e
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
n
o
w
 
c
l
o
s
e
d
,
 
f
o
r
 
e
x
a
m
p
l
e
 
w
a
s
 
e
i
t
h
e
r
 
s
u
c
c
e
s
s
f
u
l
l
y
 
c
o
m
p
l
e
t
e
d
,
 
o
r
 
r
e
j
e
c
t
e
d
.
 
 
T
e
r
m
i
n
a
t
e
d
 
–
 
t
h
e
 
p
a
r
t
 
r
e
q
u
e
s
t
 
p
r
o
c
e
s
s
 
i
s
 
n
o
w
 
c
l
o
s
e
d
,
 
a
n
d
 
w
a
s
 
t
e
r
m
i
n
a
t
e
d
 
d
i
r
e
c
t
l
y
 
b
y
 
e
i
t
h
e
r
 
t
h
e
 
i
n
i
t
i
a
t
o
r
 
o
f
 
t
h
e
 
r
e
q
u
e
s
t
,
 
o
r
 
a
 
W
o
r
k
s
p
a
c
e
 
A
d
m
i
n
i
s
t
r
a
t
o
r
.
Title – this field is used to distinguish between multiple instances of the same part request process. The title is the process name, with an instance suffix ( #1 , #2 , and so on).
Type – the name of the part request process definition.
Started – the date and time at which the part request process was started.
You can only view your own part requests through Altium Designer, even if you are an administrator. Also, you cannot terminate a part request process (or any other process activity for that matter) through the
Tasklist
panel.
Clicking on an entry will access a dialog presenting the underlying workflow for the task's parent process – on that dialog's **Diagram** tab – showing what needs to happen for the process to be completed, and where that process is at along its flow, in terms of who now has a task to perform to move the process along. Switch to the dialog's **Data** tab to show all pertinent data for the process. For a part request process, this can include attached datasheets, parametric data, and any preliminary components.
[![Viewing the underlying workflow for a selected part request process on its Diagram tab. Each workflow is built diagrammatically allowing you to see at-a-glance where in the workflow a part request currently sits, and who now has the next task in order to continue progress of that request. Switch to the Data tab to see attachments for the request.](../../../reference-pics/PartRequest_Browsing-PanelDiagramandData_AN4.webp?VersionId=mZ30.X1lUtabBf5.3xV0q26wCLlAe.N7)](../../../reference-pics/PartRequest_Browsing-PanelDiagramandData_AN4.webp?VersionId=mZ30.X1lUtabBf5.3xV0q26wCLlAe.N7)
Viewing the underlying workflow for a selected part request process on its **Diagram** tab. Each workflow is built diagrammatically allowing you to see at-a-glance where in the workflow a part request currently sits, and who now has the next task in order to continue progress of that request. Switch to the **Data** tab to see attachments for the request.
Applicable entities, such as datasheets, will appear as hyperlinks for quick navigation to, or opening of.
## Email Notifications
Only the original requestor and any user required to perform a task relating to that request, will receive applicable email notifications. The requestor, who initiated the request, receives notification when that new part request has been submitted and also when it is completed (either the part has successfully been created, or the request has been rejected). A user working on the request will receive notification of any task relating to that request, and that requires their attention. This could be the original requestor, if more information is required from them.
Email notifications will be received when the Email Notifications feature is enabled. This is performed by an Administrator, on the **Email Notifications** page ( **Admin – Settings – Email Notifications** ) of the Workspace's browser interface.
[![An example email received when the part request is completed.](../../../reference-pics/PartRequest_EmailCompleted.webp?VersionId=gAjSkTa.5GXKuM3e2m5AB0ZMftKO3MUQ)](../../../reference-pics/PartRequest_EmailCompleted.webp?VersionId=gAjSkTa.5GXKuM3e2m5AB0ZMftKO3MUQ)
An example email received when the part request is completed.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.