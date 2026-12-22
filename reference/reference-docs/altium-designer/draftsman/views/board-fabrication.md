# Board Fabrication View

_Source: https://www.altium.com/documentation/altium-designer/draftsman/views/board-fabrication_

A Draftsman board fabrication view ( **Place » Board Fabrication View** ) is an automated graphic composite of the PCB project's unpopulated (bare) board, as viewed from the top or bottom. The drawing data is sourced from a specified physical board layer, and additional layers can be shown as required.
[![Two placed board fabrication views that show the top and bottom layers of the PCB](../../../../reference-pics/Draftsman_BFV.webp?s96772d1738748693864)](../../../../reference-pics/Draftsman_BFV.webp?s96772d1738748693864)
Two placed board fabrication views that show the top and bottom layers of the PCB
For even greater detail, consider creating a [board detail view](/documentation/altium-designer/draftsman/views/additional#board_detail_view) from your board fabrication view.
Drawing representation of a placed board fabrication view is configurable in the *Properties* panel when the view is selected in the design space. General view properties are configured on the **General** tab of the panel ( ![](../../../../reference-pics/Draftsman_Pnl_Properties_BFV_GeneralTab.webp?s9862d1738935616945) ).
| Scale |
|---|
| Scale , Use Custom Scale | Use these options to configure the view's scale. For more information, refer to the Working with Views page. |
| Title |
| Title , Location , Font | Use these options to configure the view's title. For more information, refer to the Working with Views page. |
| Style |
| Board Line | Use the drop-downs to select the line thickness and pattern used to render the view's border/outline. Available options are defined in the Line Styles region of the Properties panel when no object is selected in the design space. For more information, refer to the Setting Up a Draftsman Document page. Use the associated color button to specify the color of the border/outline lines. |
| Properties |
| Layer | The board layer that is used as a source for the board fabrication view. Use the drop-down menu to select from the range of layers available in the source board design. The All (for document template) option can be used to create a document template that will include all fabrication-related layers. When a document template that features a board fabrication view with this option selected is used for a new Draftsman document, a separate page will be created for each PCB layer selected in the New Document dialog. For more information, refer to the Setting Up a Draftsman Document page. |
| View Side | The direction of view used to render the board drawing. Use the drop-down menu to specify the Top or Bottom view direction. |
| Rotation | The angle of rotation used to render the view, as applied by the drop-down menu. |
| Drawing Mode | How board conductors (tracks, arcs, pads, and vias) are rendered. Use the drop-down to select either Full (solid) or Simplified (as lines) drawing mode. ( ) |
| Polygon Fill Mode | How polygons are rendered. Use the drop-down to set polygons to be drawn as Filled (solid), Hatched , or as simple Outline . ( ) |
| Override Color | Enable the checkbox to override the default color for the view's layer and use the associated color button to specify the override color. |
| Show Out of Board Copper | Enable the checkbox to enable the display of any copper that has been placed beyond the board's boundary. |
| Show Bond Wires | This option is only available when the source PCB design features wire bonding ( ). Use this option to choose to use the layer color ( With Layer Color ) or override color ( With Override Color , if specified for bond wires on the PCB side) for bond wires. Note that the relevant Wire Bonding layer needs to be enabled on the Layer tab of the view's Properties panel. This feature is in Open Beta and available when the PCB.Wirebonding.3DImprovements option is enabled in the Advanced Settings dialog . For more information about wire bonding, refer to the Wire Bonding page. |
The panel's **Layers** tab provides a tabular listing of all layers available in the source PCB. You can toggle their visibility and configure their colors in the selected view.
The visibility of the primary rendering layer, as defined by the **Layer** setting in the **Properties** region under the **General** tab, cannot be disabled.
| ❯ ❮ 1 Javascript ID: Draftsman_Pnl_Properties_BFV_LayersTab |
|---|
| The Layers tab of the Properties panel when a board fabrication view is selected. The view is set to render the Bottom layer, and no additional layer is currently visible. The Top and Top Overlay layers are now enabled for the view. |
The draw order of the layers is determined by their order in the list. Use the ![](../../../../reference-pics/Draftsman_Pnl_Properties_BFV_LayersTab_Btn_MoveUp.webp?s386d1738757239489) and ![](../../../../reference-pics/Draftsman_Pnl_Properties_BFV_LayersTab_Btn_MoveDown.webp?s434d1738757251992) buttons to specify a layer’s relative list/draw order. The topmost enabled layer in the list is rendered last, on top of the next enabled layer that is lower in the list, and so on – the list order represents the draw order.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.