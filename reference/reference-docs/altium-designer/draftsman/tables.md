# Working with Tables

_Source: https://www.altium.com/documentation/altium-designer/draftsman/tables_

A Draftsman document allows a range of data tables to be placed on the drawing and configured as required. The tabular data is directly derived from the project PCB document and provides a simple, visual way to convey crucial information for the PCB fabrication and assembly processes.
The type of table to be placed can be selected from the **Place** main menu.
![](../../../reference-pics/Draftsman_Menu_Place_Tables.webp?s9804d1743087406884)
## Bill Of Materials
A Draftsman bill of materials ( **Place » Bill Of Materials** ) is an automatically generated table object that lists the physical assembly items in a PCB design. The BOM table data is derived directly from the project [ActiveBOM](/documentation/altium-designer/activebom) document or, if the ActiveBOM document is not present in the current project, directly from the project source documents. A BOM table can also represent the constituent items from a specified [design variant](/documentation/altium-designer/design-variants) or a placed [board assembly view](/documentation/altium-designer/draftsman/views/board-assembly) .
[![A bill of materials table split over two BOM objects. In the above example, the BOM content is filtered to include the items from the top side board assembly view.](../../../reference-pics/Draftsman_BOM.webp?s38310d1743092284516)](../../../reference-pics/Draftsman_BOM.webp?s38310d1743092284516)
A bill of materials table split over two BOM objects. In the above example, the BOM content is filtered to include the items from the top side board assembly view.
The visual style and included data content of a placed bill of materials table are configurable in the *Properties* panel when the table is selected in the design space. General table properties are configured on the **General** tab of the panel ( ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_General.webp?s13418d1743091379516) ).
| Title |
|---|
| Title | The title name string that will be displayed (if enabled) with the table. Use the associated button to toggle the title's visibility in the drawing. The field can include static text and any desired parameters in the form of special strings. Use the =<ParameterName> syntax to include a parameter to the title. Values of included parameters will be shown in the title on the drawing sheet. For a list of available system and PCB parameters, refer to the Setting Up a Draftsman Document page. |
| Location | Select the drop-down to choose from a range of relative locations for the title. The Manual option is automatically selected if the title is manually moved (dragged and dropped to a new location). |
| Font | Sets the font used for the title. When the Use Document Font option is enabled, the title font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Properties |
| Table Line Style | Use the drop-downs to select the line used to render the table. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Justification | Select the point relative to which the position of the table is changed if its size is updated. |
| Even Row Color | Select the contrasting color for even rows in the table. |
| Non-Even Row Color | Select the contrasting color for odd rows in the table. |
| Font | Sets the font used for the table data content. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The table will automatically scale to accommodate the selected font size. |
| Data Source | This option and the potential presence of an ActiveBOM document in the project determine the data included in the table: Project – when this option is selected and the ActiveBOM document is included in the current project, its configuration and content become the data source for a Draftsman BOM table. Use Draftsman's Tools » Import Changes From <PCBDocumentName>.PcbDoc command to pick up live changes in an ActiveBOM document. If the ActiveBOM document is not included in the current project, the data in a Draftsman BOM table is drawn directly from the source project documents. Board – when this option is selected, entries in the Draftsman BOM table are constrained to components that are present on the physical project PCB. |
| Assembly View | Use the drop-down menu options to filter the listed BOM entries to the items shown in a specified board assembly view. |
| View Mode | Base – a table row is assigned to each unique component type and lists all included items in the Designator column. Flat – a table row is assigned to each component item. Consolidated – if the source project includes variants, the table will include component entries from all design variations. Selecting this option will automatically set the Variant option to [No Variations] . |
| Variant | Use the drop-down menu to select a design variant , if available, as a data source for the BOM table. The table will reflect entries that are not included or have varied parameters, according to the Show Components option. When the Document : <VariantName> option is selected as the Variation , a variant specified for the document is applied to the table. The document-level variant is selected using the Variants drop-down in the Source region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Show Components | When a variant is selected, use the drop-down to select which component entries to be included in the list: Fitted – show only components that are fitted for the currently selected design variant. All – show all components. Not Fitted – show only components that are not fitted for the currently selected design variant. Replaced – show only components for which alternate parts have been selected or fitted components with varied parameter values in the currently selected design variant. A BOM table with the Fitted , Not Fitted , or Replaced options selected for Show Components works with Base and Flat options selected for View Mode (not Consolidated ). |
| Pages i |
| BOM Table ID | A numeric identifier for a BOM table instance. The complete table may be split over several BOM table objects (pages) and the ID remains in common. |
| Limit Page Height | When checked, the BOM table is divided into a sequence of virtual pages each with the height specified in the Max Page Height property. |
| Max Page Height | Sets the height, and therefore, the included number of rows, in each page of the table. Only one page is included in a placed BOM table object (see Page below), and additional BOM table objects are placed to cover all pages. |
| Page | Indicates the table page number ( 1 from 2 , 3 from 5 , etc.) that is shown in the selected BOM table object. Use the associated drop-down menu to specify the desired page for the currently selected BOM table object. |
| Show Empty Lines | When checked, blank rows in the BOM table are shown. These are typically on the last page of a BOM table where the specified page height has exceeded the number of available BOM data rows. |
Use the *Properties* panel's **Columns** tab to manage the BOM table's data columns.
![Manipulate the columns of a placed BOM table in the Columns tab of the Properties panel.](../../../reference-pics/Draftsman_BOM_Columns.webp?s37874d1743175487461)
Manipulate the columns of a placed BOM table in the **Columns** tab of the *Properties* panel.
The entries may be edited to specify the BOM table's included (visible) columns and their text alignment ( **Align** ).
Use **Width** entry to define the width of the column in relation to the text it contains. Enter `Auto` to have the width dynamically vary to suit the widest column cell text.
Click within the **Order** column to cycle between table column data sort order options (off, ascending, and descending). Sorting can be applied to multiple columns on a priority basis, where ordered columns to the left in the table have the higher priority.
BOM table headings may be changed by entering an **Alias** for a table column parameter name – applies if an ActiveBOM document is not determining the table content (see **Data Source** above).
Use column type filter checkboxes to populate the available columns list with matching parameter data types: BOM ( ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_BOM.webp?s110d1743412750714) ) , schematic ( ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_Schematic.webp?s66d1743412813255) ) , server ( ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_Server.webp?s154d1743412795834) ) , PCB ( ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_PCB.webp?s68d1743412779008) ). Deselect all types to list only those columns that are visible in the BOM table.
Use ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_Btn_MoveLeft.webp?s382d1743412871116) and ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_Btn_MoveRight.webp?s450d1743412855586) buttons to move the selected entry up or down by one count and, therefore, to the left or right in the BOM table column order. Available for columns set to visible.
Click the ![](../../../reference-pics/Draftsman_Pnl_Properties_BillOfMaterials_Columns_Btn_Default.webp?s336d1743412921386) button to restore the table columns to the default entries (as defined by the BOM table object's defaults on the [Draftsman – Defaults page](/documentation/altium-designer/preferences/draftsman#defaults_draftsman) of the *Preferences* dialog).
### Split BOM Tables
The bill of materials for most advanced PCB projects tends to have a large number of entries, which can be difficult to recreate as a table that will fit into a drawing document. Rather than resorting to font and table scaling, multiple custom table entries or an external document, the split BOM capability allows a BOM table to be presented over a number of 'pages.'
To create a multi-page BOM table, select a placed BOM (which is likely to exceed the document sheet height) and check the **Limit Page Height** box in the *Properties* panel’s **Pages** region. This will restrict the height of the table to the nominated height entry ( **Max Page Height, mm** ) and, therefore, the number of lines shown in the BOM table.
| ❯ ❮ 1 Javascript ID: Draftsman_BOM_LimitPageHeight |
|---|
Draftsman detects that the entire BOM is not shown, as indicated by the panel's **Page** entry (for example, **Page 1 from 2** ), and the associated drop-down menu allows you to nominate which page is shown. To add further pages of the BOM (here, **BOM Table ID** = `0` ), place another BOM and specify the next **Page** in the **Pages** region of the *Properties* panel.
![](../../../reference-pics/Draftsman_BOM_LimitPageHeight_SelectPage.webp?s55026d1743412486470)
Since each page of the BOM is placed by adding another BOM table and then configuring it accordingly, the individual BOM pages (sections) can be placed on any sheet in a Draftsman document. To place another, *different* set of split BOM pages, specify an alternative **BOM Table ID** on a placed BOM – say, `1` rather than `0` .
Note that the **Max Page Height** property specifies the height of the *first* page in the BOM table. When the second page is selected (Page **2** ), the **Max Page Height** property defines the height of the first excluded page (Page **1** ). Page **2** , therefore, shows the remaining BOM entries. Start by making the **Max Page Height** property identical for each page.
## Drill Table
A Draftsman drill table ( **Place » Drill Table** ) is an automatically generated table object that contains board drill symbols and data. The drill table, combined with Draftsman's [drill drawing view](/documentation/altium-designer/draftsman/views/additional#drill_drawing_view) , provides both tabular and graphic information for the board fabrication process. A symbol row, representing a specified type of drill hole, can include a range of hole information such as its size, plated construction, and population count. Holes types are grouped under symbols as specified in the *Drill Symbol Configurations* dialog.
![A placed drill table with hole entries grouped by size](../../../reference-pics/Draftsman_DrillTable.webp?s5208d1743415112130)
A placed drill table with hole entries grouped by size
When the **GOST 2.701-2008/2.106-1996** software extension is installed for your Altium Designer installation, values in the **Plated** column of the drill table are shown as **Есть** (for plated holes) and **Нет** (for non-plated holes). ![](../../../reference-pics/Draftsman_DrillTable_GOSTBOM.webp?s4898d1743415847752)
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
The visual style and data content of a placed drill table, including the symbol used, are configurable in the *Properties* panel when the table is selected in the design space. General table properties are configured on the **General** tab of the panel ( ![](../../../reference-pics/Draftsman_Pnl_Properties_DrillTable_General.webp?s12408d1743416287961) ).
| Title |
|---|
| Title | The title name string that will be displayed (if enabled) with the table. Use the associated button to toggle the title's visibility in the drawing. The field can include static text and any desired parameters in the form of special strings. Use the =<ParameterName> syntax to include a parameter to the title. Values of included parameters will be shown in the title on the drawing sheet. For a list of available system and PCB parameters, refer to the Setting Up a Draftsman Document page. |
| Location | Select the drop-down to choose from a range of relative locations for the title. The Manual option is automatically selected if the title is manually moved (dragged and dropped to a new location). |
| Font | Sets the font used for the title. When the Use Document Font option is enabled, the title font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Properties |
| Layer Pairs | Select which PCB drill layer pair holes will be displayed in the drawing view. Use the drop-down menu to choose from the layer pairs available in the source board design, as can be viewed and edited in the PCB editor, which can be accessed from the Layer Stack Manager . All board designs will have a Top - Bottom layer pair, while other pairs will represent via holes passing between or to other layers, such as internal/plane layers. The Counterhole Bottom and Counterhole Top options are available only when the PCB document includes pads with counterhole features enabled on corresponding sides of the PCB ( learn more ). Note that counterholes are excluded from layer pairs other than Counterhole Bottom and Counterhole Top . Counterholes are excluded from the All Layers layer pair as well. |
| Pads / Vias | Use the drop-down to select which type of drill hole ( Pads , Vias , or All ) will be shown in the table. |
| Plated / Non-Plated | Use the drop-down to select the hole plating type ( Plated , Non-Plated , or All ) that will be shown in the table. |
| Border Line Style | Use the drop-downs to select the line used to render the table's border/outline. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Justification | Select the point relative to which the position of the table is changed if its size is updated. |
| Even Row Color | Select the contrasting color for even rows in the table. |
| Non-Even Row Color | Select the contrasting color for odd rows in the table. |
| Font | Sets the font used for the table data content. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The table will automatically scale to accommodate the selected font size. |
| Show Footer | Check to enable the table footer, which shows the total number of drill holes. |
|  | Select to open the Drill Symbol Configurations dialog, which provides a tabular view of all drill hole data and allows the setting of the style and size for each hole symbol ( learn more ). |
| Units |
| Primary Units | Select the primary measurement unit type that will be shown in the table. Use the associated button to toggle the visibility of the units of measurement. When the Document : <Units> option is selected as the Primary Units , the primary units specified for the document are applied to the table. The document-level primary units are selected using the Primary Units drop-down in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Dual Units | Select the secondary (dual) measurement unit type that will be shown in the table. Use the associated button to toggle the visibility of secondary units' values. When the Document : <Units> option is selected as the Dual Units , the dual units specified for the document are applied to the table. The document-level dual units are selected using the Dual Units drop-down in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Precision |
| Primary Units | Use the Value Precision drop-down menu to set the precision accuracy definition (up to five digits to the right of the decimal point, with the last digit rounded) for the primary (main) hole size table entries. When the Document : <Precision> option is selected, the primary unit value/tolerance precision specified for the document is applied to the table. The document-level primary unit value and tolerance precision are selected using the Value Precision and Tolerance Precision options for Primary Units in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Dual Units | Use the Value Precision drop-down menu to set the precision accuracy definition (up to five digits to the right of the decimal point, with the last digit rounded) for the dual (secondary) hole size entries, if enabled. When the Document : <Precision> option is selected, the dual unit value/tolerance precision specified for the document is applied to the dimension. The document-level dual unit value and tolerance precision are selected using the Value Precision and Tolerance Precision options for Dual Units in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
Use the *Properties* panel's **Columns** tab to manage the drill table's data columns ( ![](../../../reference-pics/Draftsman_Pnl_Properties_DrillTable_Columns.webp?s6738d1743428046514) ).
The entries may be edited to specify the drill table's included (visible) columns and their **Horizontal** and **Vertical** alignment.
Use **Width** entry to define the width of the column in relation to the text it contains. Enter `Auto` to have the width dynamically vary to suit the widest column cell text.
Click within the **Order** column to cycle between table column data sort order options (off, ascending, and descending). Sorting can be applied to multiple columns on a priority basis, where ordered columns to the left in the table have the higher priority.
Drill table headings may be changed by entering a **Caption** for a table column parameter name.
Use ![](../../../reference-pics/Draftsman_Pnl_Properties_DrillTable_Columns_Btn_MoveLeft.webp?s384d1743427358797) and ![](../../../reference-pics/Draftsman_Pnl_Properties_DrillTable_Columns_Btn_MoveRight.webp?s450d1743427371171) buttons to move the selected entry up or down by one count and, therefore, to the left or right in the drill table column order. Available for columns set to visible.
The drill table's symbol styles and the grouping of drill hole types under those symbols are determined by the settings in the *Drill Symbol Configurations* dialog opened by clicking the ![](../../../reference-pics/Draftsman_Pnl_Properties_DrillTable_General_Btn_DrillSymbols.webp?s428d1743423925777) button in the *Properties* panel (in the **Properties** region of the **General** tab) when the table is selected in the design space.
This is the same dialog that is activated from the *Properties* panel for a [drill drawing view](/documentation/altium-designer/draftsman/views/additional#drill_drawing_view) , but in this case, only those columns activated (made visible) for the drill table will be shown. Note that the two versions of the *Drill Symbol Configuration* dialog are from the same source and, therefore, interact.
[![](../../../reference-pics/Draftsman_DrillTable_Dlg_DrillSymbolConfigurations.webp?s18234d1743430588119)](../../../reference-pics/Draftsman_DrillTable_Dlg_DrillSymbolConfigurations.webp?s18234d1743430588119)
| Symbol Graphics | Use the drop-down to select the desired hole representation graphic from a range of pre-determined shapes and letters. |
|---|---|
| Sync Symbols with PCB | When enabled, the symbols in the drill table are synchronized with those in the PCB. |
| Symbol Size Table | Enter the desired size of the symbol table. Note that the symbol size will change for the drill symbol(s) currently selected in the grid at the top of the dialog. To select multiple drill symbols in the grid, using the Ctrl+Click or Shift+Click technique. Note also that the size is linked between the drill drawing view and drill table if the link icon is displayed as linked ( ). To set the drill symbol size independently, click the link icon to unlink the two sizes and set the sizes as desired for each. |
| Symbol Size View | Enter the desired size of the symbol view. To access and edit this field, the link icon must display as unlinked ( ). Click the link icon to toggle the link status. |
| Symbol Line Style | Use the drop-downs to select the line used to render the symbol graphics' border/outline. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Grouping | The chosen criteria will group the selections under one symbol. For example, if only HoleSize is selected, an individual symbol will be assigned to each hole size used in the PCB. As further grouping options are selected, the symbol assignment will differentiate the additional criteria by creating a finer grouping scheme. |
You can define default settings for **Symbol Size Table** , **Symbol Size View** , **Symbol Line Style** , and **Grouping** using the [Draftsman – Defaults page](/documentation/altium-designer/preferences/draftsman#defaults_draftsman) of the *Preferences* dialog. On this page, select **Drill Table** in the **Primitive List** and open the **Drill Symbol** tab in the properties region at the right ( ![](../../../reference-pics/Dlg_Preferences_Draftsman_Defaults_DrillTable_DrillSymbol.webp?s19576d1743433930272) ).
## Transmission Line Table
The calculations applied in impedance-controlled routing result in trace structures that aim to satisfy a target transmission line impedance and, therefore, the board design’s high-speed and/or EMF requirements. Board layers and their specified or calculated properties are accessed through the Layer Stack Manager, where impedance-controlled routing layers are associated with definable impedance profiles. The board materials and dimensions in each profile are applied to its transmission line impedance calculations, which results in a given trace structure. The structure accommodates both single traces and differential pairs, and stripline (internal) or microstrip (surface) board layer formats .
For more information about configuring impedance profiles, refer to the [Defining the Layer Stack](/documentation/altium-designer/pcb/defining-layer-stack) page.
Since the structure and associated data for each transmission line definition in the board layer stack is important information for the PCB manufacturing process, Draftsman includes a dedicated transmission line table object ( **Place » Transmission Line Table** ) to document this information. The table is populated by data drawn from the Layer Stack Manager and its transmission line impedance calculations.
[![A placed transmission line table](../../../reference-pics/Draftsman_TrnsmissionLineTable.webp?s15368d1743586684300)](../../../reference-pics/Draftsman_TrnsmissionLineTable.webp?s15368d1743586684300)
A placed transmission line table
The visual style and data content of a placed transmission line table are configurable in the *Properties* panel when the table is selected in the design space. General table properties are configured on the **General** tab of the panel ( ![](../../../reference-pics/Draftsman_Pnl_Properties_TransmissionLineTable_General.webp?s12022d1743586897572) ).
| Title |
|---|
| Title | The title name string that will be displayed (if enabled) with the table. Use the associated button to toggle the title's visibility in the drawing. The field can include static text and any desired parameters in the form of special strings. Use the =<ParameterName> syntax to include a parameter to the title. Values of included parameters will be shown in the title on the drawing sheet. For a list of available system and PCB parameters, refer to the Setting Up a Draftsman Document page. |
| Location | Select the drop-down to choose from a range of relative locations for the title. The Manual option is automatically selected if the title is manually moved (dragged and dropped to a new location). |
| Font | Sets the font used for the title. When the Use Document Font option is enabled, the title font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Properties |
| Table Line Style | Use the drop-downs to select the line used to render the table's lines. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Justification | Select the point relative to which the position of the table is changed if its size is updated. |
| Even Row Color | Select the contrasting color for even rows in the table. |
| Non-Even Row Color | Select the contrasting color for odd rows in the table. |
| Caption Font | Sets the font used for the table data content. When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The table will automatically scale to accommodate the selected font size. |
| Rows Font | Sets the font used for the body of the table (the text in the table rows). When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The table will automatically scale to accommodate the selected font size. |
| Units |
| Primary Units | Select the primary measurement unit type that will be shown in the table. Use the associated button to toggle the visibility of the units of measurement. When the Document : <Units> option is selected, the primary units specified for the document are applied to the table. The document-level primary units are selected using the Units drop-down in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Primary Precision | Select the precision accuracy definition (up to five digits to the right of the decimal point, with the last digit rounded) for the primary units' values. When the Document : <Precision> option is selected, the primary unit value/tolerance precision specified for the document is applied to the table. The document-level primary unit value and tolerance precision are selected using the Value Precision and Tolerance Precision options for Primary Units in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Dual Units | Select the secondary (dual) measurement unit type that will be shown in the table. Use the associated button to toggle the visibility of secondary units' values. When the Document : <Units> option is selected, the dual units specified for the document are applied to the table. The document-level dual units are selected using the Dual_Units drop-down in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
| Dual Precision | Select the precision accuracy definition (up to five digits to the right of the decimal point, with the last digit rounded) for the secondary units' values, if enabled. When the Document : <Precision> option is selected, the dual unit value/tolerance precision specified for the document is applied to the dimension. The document-level dual unit value and tolerance precision are selected using the Value Precision and Tolerance Precision options for Dual Units in the Units region of the General tab of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. |
Use the *Properties* panel's **Columns** tab to manage the transmission line's data columns and rows ( ![](../../../reference-pics/Draftsman_Pnl_Properties_TransmissionLineTable_Columns.webp?s7380d1743594309391) ).
The **Columns** region provides a list of columns included in the table. Each column entry may be edited by toggling its visibility, renaming its heading ( **Caption** ), stepping through its text justification options ( **Align** ), or setting a specific or automatic column width measurement ( **Width** ). The order of the list entries, and therefore, the column order in the placed table, may be edited by moving the position of a selected column entry using the associated ![](../../../reference-pics/Draftsman_Pnl_Properties_TransmissionLineTable_Columns_Btn_MoveLeft.webp?s382d1743594702354) and ![](../../../reference-pics/Draftsman_Pnl_Properties_TransmissionLineTable_Columns_Btn_MoveRight.webp?s450d1743594733833) buttons.
The **Rows** region provides a list of row data in the table ordered by the **Impedance Id** column, which relates to the named board layers in the source layer stack. Use the visibility control associated with each row entry to toggle its visibility in the table.
## Table
A Draftsman document allows a generic table to be placed on the drawing and subsequently configured in the *Properties* panel and in the table cells themselves. The layout and content of the custom table are free to be defined as required by its intended purpose and offer a flexible way to include additional information in any Draftsman document.
![A placed table with a range of cell formatting](../../../reference-pics/Draftsman_Table.webp?s10950d1744293465745)
A placed table with a range of cell formatting
By using both the options available in the table's properties and the table commands , a custom table can be created to suit a wide range of information needs in a Draftsman document. The table shown below, for example, has been constructed to show the information taken from a board stack report. ![A custom table can be constructed to host a wide range of different PCB assembly and fabrication information.](../../../reference-pics/Draftsman_Table_BoardStackReport.webp?s44490d1744301577955)
A custom table can be constructed to host a wide range of different PCB assembly and fabrication information.
Tables can be included in both [Sheet Templates](/documentation/altium-designer/draftsman/creating-templates#sheet_template) and [Document Templates](/documentation/altium-designer/draftsman/creating-templates#document_template) .
Launching the table placement command ( **Place » Table** ) will open the *Insert table* dialog, where the number of rows and columns for the new table can be specified. After clicking **OK** in the *Insert table* dialog, the new table is attached to the cursor and can be placed in the desired location with an additional click.
![Nominate the number of cells in the table's rows and columns – these can be modified later via a cell's right-click Table commands.](../../../reference-pics/Draftsman_Table_Placement.webp?s3696d1744294018212)
Nominate the number of cells in the table's rows and columns – these can be modified later via a cell's right-click **Table** commands.
The position of a placed table may be graphically changed by selecting the table object in the design space and then dragging it to a new location using its move handle, i.e., the ![](../../../reference-pics/Draftsman_Table_Icn_Move.webp?s274d1744294270076) icon at the top left corner.
![Drag a selected table's move icon to reposition it in the design space.](../../../reference-pics/Draftsman_Table_Move.webp?s2100d1744294883928)
Drag a selected table's move icon to reposition it in the design space.
A table object is selected when a cell or its title is clicked. However, the **Delete** command will apply to the specific element that is clicked.
The content is added to a table is entered by typing (or pasting) it directly into the cells. Use `Ctrl+Enter` to add a new line within a cell.
The table's graphics and text attributes are defined in the *Properties* panel when the table is selected in the design space ( ![](../../../reference-pics/Draftsman_Pnl_Properties_Table.webp?s9086d1744286653698) ). The table object offers a wide range of text and structure editing features, which can be implemented on a cell row or column basis using the standard `Shift+Click` or `Click, Hold&Drag` technique.
| Title |
|---|
| Title | The title name string that will be displayed (if enabled) with the table. Use the associated button to toggle the title's visibility in the drawing. The field can include static text and any desired parameters in the form of special strings. Use the =<ParameterName> syntax to include a parameter to the title. Values of included parameters will be shown in the title on the drawing sheet. For a list of available system and PCB parameters, refer to the Setting Up a Draftsman Document page. |
| Location | Select the drop-down to choose from a range of relative locations for the title. The Manual option is automatically selected if the title is manually moved (dragged and dropped to a new location). |
| Font | Sets the font used for the title. When the Use Document Font option is enabled, the title font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. |
| Properties |
| Outer Line | Use the drop-downs to select the line used to render the table's border/outline. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Inner Line | Use the drop-downs to select the line used to render the table's inner lines that divide the cells. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the line. |
| Column Width | Sets the width of the selected cell(s) and, therefore the width of the containing column. If the entire table is selected (by clicking on its outline or title), the width setting will be applied to all cells. Use the associated color button to specify the color of the currently selected cells. |
| Row Height | Use this field to adjust the height of a row selected in the design space. Enter the desired height, followed by the imperial or metric unit. |
| Cell Padding Vertical | Sets the spacing below and above the text in the selected cell(s). |
| Cell Padding Horizontal | Sets the spacing to the left and right of the text in the selected cell(s). |
| Font | Sets the font used for the text in the selected cell(s). When the Use Document Font option is enabled, the font used is that defined by the document options (the Document Font entry in the General region of the General tab of the Properties panel when no object is selected in the design space). When the Use Document Font option is disabled, use the provided options to choose the desired font type, size, color, and text attributes. The table will automatically scale to accommodate the selected font size. |
| Alignment | Use the buttons to set the Horizontal (left, center, or right) and Vertical (top, middle, or bottom) text alignment and positioning in the selected cell(s). |
| Justification | Select the point relative to which the position of the table is changed if its size is updated. |
### Special Strings in Table Cells
A table supports the inclusion of Draftsman document parameters as special strings. Project (both local and Workspace-side parameters), system, PCB, and user parameters will be converted to their values when entered as a special string in the table cells. Draftsman document parameters are accessible under the **Parameters** tab in the *Properties* panel when no object is selected in the design space. Refer to the [Setting Up a Draftsman Document](/documentation/altium-designer/draftsman/setting-up#parameters) page to learn more.
The table's handling of parameter strings also includes the ability to correctly transfer special string data to and from a spreadsheet by using standard copy/paste techniques.
When pasting special strings into a spreadsheet from Draftsman, the target spreadsheet cells will be populated with the string’s interpreted value.
When pasting special string data from a spreadsheet into Draftsman, the pasted text will be interpreted as a special string value – providing the special string is matched to an available system, project, or user parameter. When preparing special string entries in a spreadsheet, you will need to prefix each value entry with an apostrophe ( `'` ), so the cell content will be treated as text data. For example, the special string for the Units parameter would be entered as `'=DocumentUnits` . Alternatively, all spreadsheet cells could be set to Text format.
### Table Structure
Right-click in a cell and select the **Table** menu from the context menu to access the cell configuration commands. These provide a full set of table manipulation functions for adding and removing columns/rows and merging cells.
![The right-click Table commands offer a range of standard table manipulation functions.](../../../reference-pics/Draftsman_Table_RCTableCommands.webp?s7850d1744300844540)
The right-click **Table** commands offer a range of standard table manipulation functions.
The **Merge Cells** command will only become available for use provided two or more consecutive cells are currently selected within the table.
 
 
W
h
e
n
 
m
e
r
g
i
n
g
 
c
e
l
l
s
 
a
n
d
 
t
h
e
 
c
e
l
l
s
 
i
n
 
t
h
e
 
s
e
l
e
c
t
i
o
n
 
h
a
v
e
 
t
e
x
t
 
w
i
t
h
i
n
 
t
h
e
m
,
 
a
f
t
e
r
 
t
h
e
 
m
e
r
g
e
,
 
o
n
l
y
 
t
h
e
 
t
e
x
t
 
i
n
 
t
h
e
 
l
e
f
t
-
m
o
s
t
/
t
o
p
-
m
o
s
t
 
c
e
l
l
 
(
a
s
 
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
 
w
i
l
l
 
r
e
m
a
i
n
 
i
n
 
t
h
e
 
m
e
r
g
e
d
 
c
e
l
l
.
The **Unmerge Cells** command will only become available for use provided the cursor is within a merged cell within the table or a selected expanse of cells includes at least one merged cell.
 
 
N
o
t
e
 
t
h
a
t
 
i
f
 
t
h
e
 
c
e
l
l
 
h
a
s
 
t
e
x
t
 
w
i
t
h
i
n
 
i
t
,
 
a
f
t
e
r
 
t
h
e
 
u
n
m
e
r
g
e
 
t
h
a
t
 
t
e
x
t
 
w
i
l
l
 
a
p
p
e
a
r
 
i
n
 
t
h
e
 
l
e
f
t
-
m
o
s
t
/
t
o
p
-
m
o
s
t
 
c
e
l
l
 
(
a
s
 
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
 
 
W
h
e
n
 
u
n
m
e
r
g
i
n
g
 
c
e
l
l
s
 
a
n
d
 
m
u
l
t
i
p
l
e
 
m
e
r
g
e
d
 
c
e
l
l
s
 
a
r
e
 
i
n
c
l
u
d
e
d
 
i
n
 
a
 
s
e
l
e
c
t
i
o
n
 
o
f
 
c
e
l
l
s
,
 
n
o
t
e
 
t
h
a
t
 
u
s
i
n
g
 
t
h
i
s
 
c
o
m
m
a
n
d
 
w
i
l
l
 
a
p
p
l
y
 
(
u
n
m
e
r
g
e
)
 
o
n
l
y
 
t
h
e
 
l
e
f
t
-
m
o
s
t
/
t
o
p
-
m
o
s
t
 
m
e
r
g
e
d
 
c
e
l
l
.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.