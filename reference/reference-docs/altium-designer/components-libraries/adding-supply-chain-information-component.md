# Adding Supply Chain Information to a Component

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/adding-supply-chain-information-component_

When connected to an Altium 365 Workspace, various supply chain data sources are used: [Octopart](https://octopart.com/) , [IHS Markit®](https://accuristech.com/solutions/parts-intelligence/) , and [your own internal company parts database](/documentation/altium-designer/components-libraries/supply-chain-database-workspace-data-synchronization) .
As a board designer, the components you use will have defined symbols (and other domain models) and some key parametric data, but at the end of the day, they are just 'symbols of design intent' – having meaning in the context of the project design but holding no physical meaning outside of that design. Each of these design entities needs to be 'embodied in the real world' either by purchasing an off-the-shelf (OTS) pre-manufactured item or by having it made to spec (MTS).
In the Supply Chain Area, a procurement specialist often does not know what a particular component in the design represents. What is required is an indication of what needs to be procured – which physically manufactured components can be used to implement that design component. The designer is the best person to indicate which real-world components can be validly used to implement the design-level components. As part of the *Unified Component* modeling paradigm, Altium provides for exactly that by providing a *Part Catalog* and the concept of making *Part Choices* .
Part Choices essentially create the mapping from a component in your connected Workspace to nominated Manufacturer Parts in that Workspace's local Part Catalog. In other words, Part Choices specify the 'allowed' manufacturer parts that can be used to implement that component on the assembled board. The actual supply chain intelligence – comprising Manufacturer (and part number), Supplier (and part number), Description, Pricing, and Availability – is sourced from the Workspace's local *Part Catalog* and the relevant Part Source.
Part Choices can be made while defining the component, prior to its saving to your [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , and can be modified at any time thereafter by editing that component. This document looks at the concepts of Part Catalogs and Part Choices, how supply chain information can be added to a component after its saving (without directly editing it) to your Workspace and how that information can then be used as part of a Bill of Materials.
For information on making Part Choices while defining/editing a component, refer to the relevant documentation when using the Component Editor in either its
Single Component Editing mode
or its
Batch Component Editing mode
.
## The Part Catalog
![](../../../reference-pics/LocalvsGlobal_fromss.webp?VersionId=1SFzTUg9z5bTGN_KWz_cCvyVi_6co41V)
There are two types of part catalog – *Global* and *Local* . The type of catalog employed depends on your design environment. The following sections summarize these two catalog types.
### Global Part Catalog
This is Altium's cloud-based part catalog database. The *Global Part Catalog* stores items representative of actual Manufacturer Parts, along with one or more items representative of Supplier Parts – the incarnations of those Manufacturer Parts, as sold by the Suppliers/Vendors. Each Supplier Part is a reference to an item in a parts database – the aggregate parts database of the **Altium Parts Provider** (which itself interfaces to, and gathers the parts from, enabled Suppliers).
This catalog is used when:
A connected Workspace is not being used. That is, using older component management methodologies that utilize SchLib, DbLib, or SVNDbLib as their 'backbone' for component storage.
A legacy Altium Personal Vault is being used (and you are not actively connected to a Workspace).
Which Suppliers will be available when searching for parts data is defined on the
Data Management – Parts Providers page
of the
Preferences
dialog. For more information on linking to supplier data for non-Workspace components, see
Linking to Supplier Data
.
### Local Part Catalog
This is a local part catalog database, dedicated to the management and tracking of manufacturer parts and their associated supplier parts. The catalog is installed as a service ( *Part Catalog Service* ), provided through your Workspace's platform, and works only with that Workspace.
The *Local Part Catalog* stores items representative of actual Manufacturer Parts, along with one or more items representative of Supplier Parts – the incarnations of those Manufacturer Parts, as sold by the Suppliers/Vendors. Each Supplier Part is a reference to an item in a parts database – either the aggregate parts database of the **Altium Parts Provider** (which itself interfaces to, and gathers the parts from, enabled Suppliers) or a linked local parts database (where supported).
Which Suppliers are actually used – a list of
Approved Suppliers
as it were – is managed by the Workspace. This list is configured through the Workspace's browser interface. This facilitates centralized supply chain management, with designers across the entire organization using the same approved list of Suppliers, with which to source supply chain intelligence for parts used in their designs. For more information, see
Part Source Configuration
(
Altium 365 Workspace
,
Enterprise Server Workspace
).
The Workspace dictates centrally which Suppliers are to be used in an organization. While signed in to it, the list of Suppliers – in the
Altium Parts Options
region, on the
Data Management – Parts Providers page
of the
Preferences
dialog – will be disabled. It will simply be a read-only reflection of this centrally-defined list.
## Part Choices
![](../../../reference-pics/RealWorldParts_fromss.webp?VersionId=Za3zcUKL26JMWmUJEaWGtftNTgCZgEZi)
Mapping itself – from a component in a Workspace to nominated Manufacturer Parts in that Workspace's local Part Catalog – is performed using *Part Choices* . Each component references its own list of part choices. The revisions of that component will utilize that same list of part choices.
The designer can feel truly empowered by being able to specify Manufacturer Parts that are truly interchangeable at manufacturing time in the context of any usage of that component in their design – the very essence of true part equivalency. And it is this intelligent mapping of a component that turns the humble Workspace component into a truly *Unified Component* . The unified nature of a component, through the chosen part choices made for it, ultimately creates a link from that component, all the way through chosen Manufacturer Part(s), and on to the Vendor (Supplier) Parts that each itself references. From the designer's perspective, the component is hooked directly into the supply chain.
Each defined part choice uses the manufacturer part, and not a specific vendor/supplier, meaning you get a single part choice that will bring with it all solutions based on the suppliers vending that part (and who are defined for use through your Workspace).
Real-time data is made available – fed back from the relevant parts database – to let the designer know the current costing and availability of the chosen parts, and from all enabled Vendors that sell those chosen parts (as defined in the local Part Catalog). And not just the designer gets to see this information. The procurement specialist can also keep abreast of supply-chain information, as it is made available in the Workspace for each component therein.
A part is no longer available or has suddenly become cost-ineffective? No matter, provision is made for real-time updates to be sent back to the Design Area as soon as a change occurs. With this vital 'heads-up', the designer can take that choice of part out of the associated list of part choices for that component and essentially 'off the radar'. And at any time additional new, truly equivalent parts can be added to the list, should something more appropriate, available, and cost-effective come along.
### Accessing the Part Choices List
Since a component references its list of part choices, you are able to manage that list without having to formally edit that component, which would otherwise mean re-saving it into a new revision. And remember that when the part choices list is modified, all revisions of that component will 'see' that revised list.
You can use part choice revision control for more formal control of your components when editing their part choice lists.
Learn more
.
There are four key places to access the part choices list for a component from within the design space.
The [Components panel](/documentation/altium-designer/schematic/searching-placing-components) – browse to and select the required Workspace component. The current list of part choices made for that component can be seen in the **Part Choices** region of the **Details** pane (displayed by clicking the ![](../../../reference-pics/Placing_ComponentsPanel_InfoPaneButton.webp?VersionId=XUvKKhAbNNnHZsydDL31oSKG8qSwjwal) control at the top-right of the panel). [![From the Components panel, the part choices list for a component can be seen in the Part Choices region of the Details pane.](../../../reference-pics/Pnl_Components_PartChoices_AD23_8.webp?VersionId=57EyJ60Lx44Rbg_q_VqjhvaDqbjtYqh3)](../../../reference-pics/Pnl_Components_PartChoices_AD23_8.webp?VersionId=57EyJ60Lx44Rbg_q_VqjhvaDqbjtYqh3)
From the *Components* panel, the part choices list for a component can be seen in the **Part Choices** region of the **Details** pane.
The *Properties* panel – part choices of a component placed on a schematic sheet can be browsed in the *Properties* panel when the component is selected in the schematic editor design space. [![From the Properties panel, the part choices for a component can be seen in the Part Choices region when the component is selected on the schematic sheet.](../../../reference-pics/Pnl_Properties_Component_SCH_PartChoices_AD23_8.webp?VersionId=0f13aI8.lNcClhJCYvTGz6v_GBkY5vK9)](../../../reference-pics/Pnl_Properties_Component_SCH_PartChoices_AD23_8.webp?VersionId=0f13aI8.lNcClhJCYvTGz6v_GBkY5vK9)
From the *Properties* panel, the part choices for a component can be seen in the **Part Choices** region when the component is selected on the schematic sheet.
The [ActiveBOM document](/documentation/altium-designer/activebom) ( `*.BomDoc` ) – select the component entry in the top region of the document. The current list of part choices made for that component will be presented as Solutions in the lower region of the document. [![From the ActiveBOM, the part choices list for a component is presented as solutions for that component in the lower region of the document.](../../../reference-pics/ActiveBOM_Solutions_AD23_8.webp?VersionId=.BQx2ESnxDSsAnQCFeGwxwcjq6IEzJIV)](../../../reference-pics/ActiveBOM_Solutions_AD23_8.webp?VersionId=.BQx2ESnxDSsAnQCFeGwxwcjq6IEzJIV)
From the *ActiveBOM* , the part choices list for a component is presented as solutions for that component in the lower region of the document.
The [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) – browse to and select the required component. The current list of part choices made for that component can be seen on the **Part Choices** aspect view tab (click on this tab to make it active). [![From the Explorer panel, the part choices list for a component can be seen on its Part Choices aspect view tab.](../../../reference-pics/Pnl_Explorer_AspectView_PartChoices_AD23_8.webp?VersionId=zHQ6hLUk1tZWbmagOtu7.cpbD.CKaqar)](../../../reference-pics/Pnl_Explorer_AspectView_PartChoices_AD23_8.webp?VersionId=zHQ6hLUk1tZWbmagOtu7.cpbD.CKaqar)
From the *Explorer* panel, the part choices list for a component can be seen on its **Part Choices** aspect view tab.
**Supplier Data Merging**
This feature is available when the `EDMS.CustomOffersMerge` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . Note that it is only available when connected to a Workspace on the Altium Platform (Altium 365 Workspace, Altium Develop Workspace, Altium Agile Workspace) that has [BOM Portal](/documentation/altium-365/bom-portal) enabled. It is not available when connected to an on-premises Enterprise Server Workspace.
Supplier data from your configured Custom Parts Provider is merged with the Altium Parts Provider to present all supplier information combined in all places where part choices are presented ( ![](../../../reference-pics/CustomSupplierMerge3_AD26_2.webp?s69108d1766078056116) ).
### Managing the Part Choices
A user must have **Part Choice Management** permission to manage part choices. To learn more about managing permissions, refer to the [Setting Global Operation Permissions for a Workspace](/documentation/altium-designer/connected-workspace/setting-global-operation-permissions) page.
To manually add a part choice to the list:
From the *Components* panel, right-click on the entry for the Workspace component then choose the **Operations » Create/Edit Part Choices** command from the context menu. This will give you access to the *Edit Part Choices* dialog. From there, click the ![](../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg) button at the bottom-right of the dialog. The *Add Part Choices* dialog will open, which is used in the same way as the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) (refer to this page for detail on the full UI elements). Search for the required manufacturer part, select a part, then click the **OK** button. Click **OK** again, back in the *Edit Part Choices* dialog, to effect the change. The new part choice will be added to the **Part Choices** region of the **Details** pane. [![From the Components panel, the part choices list for a component can be managed with the Operations » Create/Edit Part Choices command.](../../../reference-pics/Pnl_Components_ManagePartChoices_AD23_8.webp?VersionId=mPcl.zD7akyFKy9SHTi1gBfFV5uLtUNj)](../../../reference-pics/Pnl_Components_ManagePartChoices_AD23_8.webp?VersionId=mPcl.zD7akyFKy9SHTi1gBfFV5uLtUNj)
From the *Components* panel, the part choices list for a component can be managed with the **Operations » Create/Edit Part Choices** command.
From the *BomDoc* , select the entry for the component in the upper region, then click the ![](../../../reference-pics/ActiveBOM-AddSolutionButton_19_0.webp?VersionId=FnI0tjVOYKP6_8cVE7PyUVxh4Bfd5q.c) button in the lower region and choose the **Edit Part Choices in Library** command from the associated menu. This will give you access to the *Edit Part Choices* dialog. From there, click the ![](../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg) button at the bottom-right of the dialog. The *Add Part Choices* dialog will appear – search for the required manufacturer part, select a part, then click the **OK** button. Click **OK** again in the *Edit Part Choices* dialog to effect the change – the new part choice will be presented as an additional solution in the lower region of the BomDoc. Added part choices and rankings in the BomDoc are automatically saved back for the component in the Workspace. [![From the ActiveBOM, the part choices list for a component can be managed with the Add Solution » Edit Part Choices in Library command.](../../../reference-pics/ActiveBom_ManagePartChoices_AD23_8.webp?VersionId=qPb7IGHnltN1TswIjV7RtPE5KKyUnYAx)](../../../reference-pics/ActiveBom_ManagePartChoices_AD23_8.webp?VersionId=qPb7IGHnltN1TswIjV7RtPE5KKyUnYAx)
From the *ActiveBOM* , the part choices list for a component can be managed with the **Add Solution » Edit Part Choices in Library** command.
From the *Explorer* panel, click the ![](../../../reference-pics/Pnl_Explorer_PartChoices_Btn_Edit_AD22_10.webp?VersionId=s6F0AikU7233uK_15Nc70DX0af07LDCW) button at the bottom-right of the **Part Choices** aspect view tab. This will give you access to the *Edit Part Choices* dialog. From there, click the ![](../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg) button at the bottom-right of the dialog. The *Add Part Choices* dialog will open; search for the required manufacturer part, select a part, then click the **OK** button. Click **OK** again in the *Edit Part Choices* dialog,to effect the change. The new part choice will be added to the **Part Choices** aspect view tab. [![From the Explorer panel, the part choices list for a component can be managed from its Part Choices aspect view tab.](../../../reference-pics/Pnl_Explorer_ManagePartChoices_AD23_8.webp?VersionId=EefOUji49pcN7AqZsqULd1FcXU1G2Hc2)](../../../reference-pics/Pnl_Explorer_ManagePartChoices_AD23_8.webp?VersionId=EefOUji49pcN7AqZsqULd1FcXU1G2Hc2)
From the *Explorer* panel, the part choices list for a component can be managed from its **Part Choices** aspect view tab.
1. Search results in the *Add Part Choices* dialog are by Manufacturer Part, with the associated SPN entries ( *Supplier Part Numbers* ) reflective of the enabled vendors supplying that part. When you select a part, it is the manufacturer part that is added to the part choices list. By using the manufacturer part and not a specific vendor/supplier, you get a single part choice that will bring with it all solutions based on the suppliers vending that part (and who are available for use through your Workspace). Click the `SPNs` entry for a manufacturer part to see the available suppliers of that part and assess whether you are making the right part choice based on availability, pricing, etc.
2. The **Search** field in the *Add Part Choices* dialog is automatically populated with data from the selected component. The field that supplies the search data is determined by the **Suggested Keywords** setting in the [Data Management – Part Providers](/documentation/altium-designer/preferences/data-management#parts_providers) page of the *Preferences* dialog. The default is to search using the **Comment** field; this can be changed if required.
3. To remove a part choice, select it in the list – in the *Edit Part Choices* dialog ( *Components* panel and BomDoc) or **Part Choices** aspect view tab ( *Explorer* panel) – then click the ![](../../../reference-pics/SCE_ParametersRegion-DeleteButton_19_0.webp?VersionId=s8C59NPUPy9NMoQtuf4bF7O5AEB3p9kZ) button.
### Anatomy of a Part Choice
A part choice contains various pieces of information, as summarized in the following image and detailed thereafter.
![The 'anatomy' of a Part Choice – the entry can be broken down into 10 key pieces of information.](../../../reference-pics/PartChoice_Anatomy_AD23_8.webp?VersionId=OrD6jHG9l_.UstQ.sC3rVLKXBr9E_TTY)
The 'anatomy' of a Part Choice – the entry can be broken down into 10 key pieces of information.
1. Part Image.
2. Manufacturer Name and Manufacturer Part Number. This is a clickable link to the [Octopart website](https://octopart.com/) , providing detailed information on that manufacturer part. Hover the cursor over the entry to copy the Manufacturer Part Number and Manufacturer Name using the control that appears at the right of the entry: ![](../../../reference-pics/PartChoice_Anatomy_CopyManufacturerInfo_AD23_8.webp?VersionId=UDbXycO7DlsmutXbwouBnaO0.vo.CilS)
3. A drop-down menu that provides access to the following commands: ![](../../../reference-pics/PartChoice_Anatomy_CopyManufacturerInfo_AD24.webp?VersionId=7yye2y8M1F1g.uxqyQ_vEHjFDFiwnzhl)
  Open in Manufacturer Part Search – opens the Manufacturer Part Search panel with the Manufacturer Part Number and Manufacturer Name of the part entered as the search request.
  Open in Octopart – opens the Octopart website, providing detailed information on that manufacturer part.
4. Description.
5. Stock. This entry displays the total sum of the stock available from the suppliers enabled as part of the **Altium Parts Provider** source for your Workspace.
6. Median unit price. This entry will be displayed in red text if there are no prices or the price = 0.
7. Manufacturer Lifecycle Bar. Hover over the bar for an informative tooltip. This can appear in one of four states: The manufacturer lifecycle status is designed to be used as an *indicator* for a number of reasons: Altium maintains a database of many millions of components produced by thousands of component manufacturers. Since there is no single, consistent method used by those manufacturers to reflect a component's lifecycle state, the status is based on information aggregated from manufacturers, global distributors and global sales analysis. A part is only reported as *EOL* or *Obsolete* when there is at least one authorized distributor or manufacturer that has confirmed this status. Determining the *Not Recommended for New Design* status is more complex. Manufacturers sometimes only report if a part is active or not and may not give advance warning that a part is to be discontinued or replaced. Therefore this lifecycle status does not always concur with the status provided by the manufacturer. The status algorithm uses various information, including real-time and historical stock availability from all distributors, to try to determine the availability of the part. Parts that have consistently poor availability (when they have been generally available in the past), or cannot be sourced over a period of time after having previously had good availability will eventually be flagged as Not Recommended for New Design (if they are not already EOL or Obsolete). The idea of the lifecycle status indicator is to provide simple-to-understand information that helps you to make more informed decisions about a part by highlighting those parts which may be problematic. However, due to the sheer volume of data and the number of components that are managed, there is always a chance that the Altium status lags behind the instantaneous manufacturer status and is therefore not up-to-date. It is not possible for Altium to guarantee the accuracy of the lifecycle status; it is recommended that if there is any doubt you should double-check with the manufacturer for authorized lifecycle information.
  White/Gray = Default, unknown or no information
  Green = New or Volume Production states
  Orange = Not Recommended for New Design
  Red = Obsolete or EOL
8. Datasheet. Click the ![](../../../reference-pics/DatasheetButton.webp?VersionId=S4d6a83d3whHIaBihHoT.DUpgGZt6CjG) button to open the manufacturer's datasheet for the part.
9. SPNs (Supplier Part Numbers). Indicates the number of suppliers (for those enabled as part of your Workspace's **Altium Parts Provider** source) who can deliver this part. Click the link to display detailed supply chain information about the suppliers that carry that part, ordered by availability and price. Each Supplier's details about that part are presented on a tile with a colored banner. Details about the icons and information in each tile are given below.
10. User Rank (not available from the *Components* panel). If multiple manufacturer parts are available – multiple part choices made for the component and therefore multiple solutions when using ActiveBOM (and a BomDoc) – the solutions are automatically ranked from highest to lowest, based on the part's availability, price and manufacturer lifecycle state. If you prefer to use a lower-ranked solution, for example, to use a specific manufacturer, you can override the automatic ranking by defining a User Rank using the star feature. Click on the number of stars required to increase or decrease the ranking level of that particular part choice. To remove ranking, click the ![](../../../reference-pics/SCE_ParametersRegion-DeleteButton_19_0.webp?VersionId=s8C59NPUPy9NMoQtuf4bF7O5AEB3p9kZ) control to the right of the stars.
If you use the SiliconExpert or Z2Data integration functionality, additional data and controls may be available for a part choice. Refer to the
Pulling Part Data from SiliconExpert
and
Pulling Part Data from Z2Data
pages to learn more.
**Understanding the Supplier Tile**
There is a large amount of information presented in each SPN tile. Hover the cursor over an icon or detail to display a tooltip with more information.
![The SPN tile includes detailed information about the part's availability from that specific supplier.](../../../reference-pics/SCE_ExampleSupplierTile_20_1.webp?VersionId=vv0ifxWlbl0h3AxCYSF2MHHCmW4QpnYe)
The SPN tile includes detailed information about the part's availability from that specific supplier.
1. Tile banner showing the supplier name where the banner color reflects the risk associated with choosing that supplier. The risk can change anytime based on the availability and price data received from the Altium Parts Provider .
  Green = Best choice
  Orange = Acceptable
  Red = Risky
2. Supplier part number (links to that part on the supplier's website).
3. Country code for the supplier location (ISO alpha 2).
4. Part Source (typically the Altium Parts Provider) and Last update; the color indicates:
  Light Gray = Default, updated less than one week ago
  Orange = 1 week < last update < month ago
  Red = last update > 1 month ago
5. Stock quantity; red if no stock available.
6. Unit price, red if no price available. Unit price includes currency icon; currency is determined by the location of the supplier.
7. Packaging of supplied parts (e.g., Tr = Tray).
8. Available price breaks, with Minimum Order Quantities.
When you have a configured connection to a specific supplier account through the browser interface of your Altium 365 Workspace (
learn more
), custom pricing will be shown in SPN tiles where applicable.
### Part Choice Revision Control
If you need more formal control of your components when editing their part choice lists, you can enable part choice revision control for your Workspace. This can be done by enabling the **Part Choices Revision Control** option on the **Admin – Settings – Vault – Components** page of the Workspace's browser interface ( [Altium 365 Workspace](/documentation/altium-365/exploring-browser-based-interface#settings_components) , [Enterprise Server Workspace](/documentation/enterprise-server/browser-based-access-management#settings_components) ).
When part choice revision control is enabled, accessing a command to change the Part Choice List for a component ( as described above ) will open the [Component Editor in its Single Component mode](/documentation/altium-designer/components-libraries/single-component-editing) instead of the *Edit Part Choices* dialog. Apply any required changes to the component's part choice list using controls in the [Part Choices region of the editor](/documentation/altium-designer/components-libraries/single-component-editing#PC) and save the component back to the Workspace into the next revision of this component.
When multiple components are selected in the list in the
Components
panel, the
Create/Edit Part Choices
command from right-click
Operations
sub-menu will open the
Component Editor in the Batch Component Editing mode
.
If you have the part choice revision control enabled, note that a component placed in a design will not update its part choice list if it has been changed. Update the component to the latest revision from the *Properties* panel when the component is selected on a schematic, the ActiveBOM document or the *Item Manager* dialog to see the part choice list updated for this revision.
The part choice revision control feature requires Altium Designer 23 or a later version. Therefore, if the feature is enabled, those who use an earlier version of Altium Designer will not be able to see and edit part choice lists.
## Including Supply Chain Information in a BOM
*Related pages:* [BOM Management with ActiveBOM](/documentation/altium-designer/activebom) , [BOM Configuration in the Report Manager](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager)
Once supply chain data has been defined for your components, you can then include that information in your Bill of Materials. The following combo image shows this for a BOM generated from the project's BomDoc, and also when generated from the source project (no BomDoc).
[![Including supply chain data for components in a Bill of Materials, generated for the project with (top) and without (bottom) a BomDoc (ActiveBOM).](../../../reference-pics/BOM_AD21_9.webp?VersionId=FMJf515zcgFVWPUtSd2TApmJyF5PARdv)](../../../reference-pics/BOM_AD21_9.webp?VersionId=FMJf515zcgFVWPUtSd2TApmJyF5PARdv)
Including supply chain data for components in a Bill of Materials, generated for the project with (top) and without (bottom) a BomDoc (ActiveBOM).
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.