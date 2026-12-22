# Layer Checks

_Source: https://www.altium.com/documentation/altium-designer/pcb/query-functions/layer-checks_

![The Layer Checks PCB query functions shown in the Query Helper dialog](../../../../reference-pics/QueryLanguageKeywords_PCBFuntions_LayerChecks_AD23.webp)
The **Layer Checks** PCB query functions shown in the *Query Helper* dialog
This reference page details the query language keywords from the **Layer Checks** category available in PCB and PCB library documents. For help on a specific query keyword, use the following collapsible sections or highlight (or click inside) any given keyword in the *Query Helper* or a *Filter* panel then press **F1** to access its section right away.
**OnBottom**
## Summary
Returns all objects on the layers: Bottom Layer, Bottom Overlay, Bottom Paste, and Bottom Solder.
## Syntax
`OnBottom : Boolean`
## Example Usage
`OnBottom`
`OnBottom = True`
Returns all objects on the layers: Bottom Layer, Bottom Overlay, Bottom Paste, and Bottom Solder.
`Not OnBottom`
`OnBottom = False`
Returns all objects *except* objects on the layers: Bottom Layer, Bottom Overlay, Bottom Paste, and Bottom Solder.
**OnBottomLayer**
## Summary
Returns all objects on the Bottom Layer.
## Syntax
`OnBottomLayer : Boolean`
## Example Usage
`OnBottom` `Layer`
`OnBottom Layer = True`
Returns all objects on the Bottom Layer.
`Not OnBottom Layer`
`OnBottom Layer = False`
Returns all objects *except* objects on the Bottom Layer.
**OnBottomPaste**
## Summary
Returns all objects on the Bottom Paste layer, and all pads on the Bottom Layer – the latter objects are returned because they also render to the Bottom Paste layer.
## Syntax
`OnBottomPaste : Boolean`
## Example Usage
`OnBottom` `Paste`
`OnBottom Paste = True`
Returns all objects on the Bottom Paste layer, and all pads on the Bottom Layer.
`Not OnBottom` `Paste`
`OnBottom Paste = False`
Returns all objects *except* objects on the Bottom Paste layer, and all pads on the Bottom Layer.
**OnBottomSilkscreen**
## Summary
Returns all objects on the Bottom Overlay layer.
## Syntax
`OnBottomSilkscreen : Boolean`
## Example Usage
`OnBottom` `Silkscreen`
`OnBottom Silkscreen = True`
Returns all objects on the Bottom Overlay layer.
`Not OnBottom` `Silkscreen`
`OnBottom Silkscreen = False`
Returns all objects *except* objects on the Bottom Overlay layer.
**OnBottomSolderMask**
## Summary
Returns all objects on the Bottom Solder layer, all pads on the Bottom Layer and Multi-Layer, and all vias ending on the Bottom Layer. The pad and via objects are returned because they also render to the Bottom Solder layer.
## Syntax
`OnBottomSolderMask : Boolean`
## Example Usage
`OnBottom` `SolderMask`
`OnBottom SolderMask = True`
Returns all objects on the Bottom Solder layer, all pads on the Bottom Layer and Multi-Layer, and all vias ending on the Bottom Layer.
`Not OnBottom` `SolderMask`
`OnBottom SolderMask = False`
Returns all objects *except* objects on the Bottom Solder layer, all pads on the Bottom Layer and Multi-Layer, and all vias ending on the Bottom Layer.
**OnCopper**
## Summary
Returns all objects on signal layers, the Multi-Layer, and internal plane layers.
## Syntax
`OnCopper : Boolean`
## Example Usage
`On` `Copper`
`On Copper = True`
Returns all objects on signal layers, the Multi-Layer, and internal plane layers.
`Not On` `Copper`
`On Copper = False`
Returns all objects *except* objects on signal layers, the Multi-Layer, and internal plane layers.
**OnInverted**
## Summary
Returns all objects on the following layers: Top Paste, Bottom Paste, Top Solder, Bottom Solder, and Internal Plane layers (Internal Plane 1-16). These layers are all of an "Inverted" or "Reverse" nature, because the presence of any object on these layers results in a corresponding opening in a solder paste stencil, or in the solder mask film, or a corresponding absence of copper (in the cases of Paste Mask, Solder Mask, and Internal Plane layers respectively).
## Syntax
`OnInverted : Boolean`
## Example Usage
`On` `Inverted`
`On Inverted = True`
Returns all objects on the following layers: Top Paste, Bottom Paste, Top Solder, Bottom Solder, and Internal Plane layers (Internal Plane 1-16).
`Not On` `Inverted`
`On Inverted = False`
Returns all objects *except* objects on the following layers: Top Paste, Bottom Paste, Top Solder, Bottom Solder, and Internal Plane layers (Internal Plane 1-16).
**OnMechanical**
## Summary
Returns all objects on any enabled Mechanical layers.
## Syntax
`OnMechanical : Boolean`
## Example Usage
`On` `Mechanical`
`On Mechanical = True`
Returns all objects on any enabled Mechanical layers.
`Not On` `Mechanical`
`On Mechanical = False`
Returns all objects *except* objects on any enabled Mechanical layers.
**OnMid**
## Summary
Returns all objects on any internal signal layers.
## Syntax
`OnMid : Boolean`
## Example Usage
`On` `Mid`
`On Mid = True`
Returns all objects on any internal signal layers.
`Not On` `Mid`
`On Mid = False`
Returns all objects *except* objects on any internal signal layers.
**OnMultiLayer**
## Summary
Returns all objects on the Multi-Layer layer.
## Syntax
`OnMultiLayer : Boolean`
## Example Usage
`On` `MultiLayer`
`On MultiLayer = True`
Returns all objects on the Multi-Layer layer.
`Not On` `MultiLayer`
`OnMultiLayer = False`
Returns all objects *except* objects on the Multi-Layer layer.
**OnOutside**
## Summary
Returns all objects on the 'outside' signal layers – Top Layer and Bottom Layer.
## Syntax
`OnOutside : Boolean`
## Example Usage
`OnOutside`
`OnOutside = True`
Returns all objects on the 'outside' signal layers – Top Layer and Bottom Layer.
`Not OnOutside`
`OnOutside = False`
Returns all objects *except* objects on the 'outside' signal layers – Top Layer and Bottom Layer.
## Note
Note that objects placed on the `Multi-Layer` layer will not be returned by the `OnOutside` query keyword. Use the `OnMultiLayer` query keyword to target objects on the `Multi-Layer` layer or the `ExistsOnLayer('Top Layer') Or ExistsOnLayer('Bottom Layer')` query to target objects (including objects on the `Multi-Layer` layer) that have shapes on the `Top Layer` or `Bottom Layer` .
**OnPaste**
## Summary
Returns all objects on the Top Paste and Bottom Paste layers, and all pads on the Top Layer and Bottom Layer – the pad objects on these layers are returned because they also render to the Top Paste and Bottom Paste layers respectively.
## Syntax
`OnPaste : Boolean`
## Example Usage
`On` `Paste`
`On Paste = True`
Returns all objects on the Top Paste and Bottom Paste layers, and all pads on the Top Layer and Bottom Layer.
`Not On` `Paste`
`On Paste = False`
Returns all objects *except* objects on the Top Paste and Bottom Paste layers, and all pads on the Top Layer and Bottom Layer.
**OnPlane**
## Summary
Returns all objects on internal plane layers (Internal Plane 1-16).
## Syntax
`OnPlane : Boolean`
## Example Usage
`On` `Plane`
`On Plane = True`
Returns all objects on internal plane layers (Internal Plane 1-16).
`Not On` `Plane`
`On Plane = False`
Returns all objects *except* objects on internal plane layers (Internal Plane 1-16).
**OnSignal**
## Summary
Returns all objects on signal layers and the Multi-Layer.
## Syntax
`OnSignal : Boolean`
## Example Usage
`On` `Signal`
`On Signal = True`
Returns all objects on signal layers and the Multi-Layer.
`Not On` `Signal`
`On Signal = False`
Returns all objects *except* objects on signal layers and the Multi-Layer.
**OnSilkscreen**
## Summary
Returns all objects on the Top Overlay and Bottom Overlay layers.
## Syntax
`OnSilkscreen : Boolean`
## Example Usage
`On` `Silkscreen`
`On Silkscreen = True`
Returns all objects on the Top Overlay and Bottom Overlay layers.
`Not On` `Silkscreen`
`On Silkscreen = False`
Returns all objects *except* objects on the Top Overlay and Bottom Overlay layers.
**OnSolderMask**
## Summary
Returns all objects on the Top Solder and Bottom Solder layers, all pads on the Top Layer, Bottom Layer and Multi-Layer, and all vias starting on the Top Layer, or ending on the Bottom Layer. The pad and via objects are returned because they also render to the Top Solder or Bottom Solder layer respectively.
## Syntax
`OnSolderMask : Boolean`
## Example Usage
`On` `SolderMask`
`On SolderMask = True`
Returns all objects on the Top Solder and Bottom Solder layers, all pads on the Top Layer, Bottom Layer and Multi-Layer, and all vias starting on the Top Layer, or ending on the Bottom Layer.
`Not On` `SolderMask`
`On SolderMask = False`
Returns all objects *except* objects on the Top Solder and Bottom Solder layers, all pads on the Top Layer, Bottom Layer and Multi-Layer, and all vias starting on the Top Layer, or ending on the Bottom Layer.
**OnTop**
## Summary
Returns all objects on the layers: Top Layer, Top Overlay, Top Paste, and Top Solder.
## Syntax
`OnTop : Boolean`
## Example Usage
`On` `Top`
`On Top = True`
Returns all objects on the layers: Top Layer, Top Overlay, Top Paste, and Top Solder.
`Not On Top`
`On Top = False`
Returns all objects *except* objects on the layers: Top Layer, Top Overlay, Top Paste, and Top Solder.
**OnTopLayer**
## Summary
Returns all objects on the Top Layer.
## Syntax
`OnTopLayer : Boolean`
## Example Usage
`On` `Top Layer`
`On Top Layer = True`
Returns all objects on the Top Layer.
`Not On Top Layer`
`On Top Layer = False`
Returns all objects *except* objects on the Top Layer.
**OnTopPaste**
## Summary
Returns all objects on the Top Paste layer, and all pads on the Top Layer – the latter objects are returned because they also render to the Top Paste layer.
## Syntax
`OnTopPaste : Boolean`
## Example Usage
`On` `Top Paste`
`On Top Paste = True`
Returns all objects on the Top Paste layer, and all pads on the Top Layer.
`Not On Top` `Paste`
`On Top Paste = False`
Returns all objects *except* objects on the Top Paste layer, and all pads on the Top Layer.
**OnTopSilkscreen**
## Summary
Returns all objects on the Top Overlay layer.
## Syntax
`OnTopSilkscreen : Boolean`
## Example Usage
`On Top` `Silkscreen`
`On Top Silkscreen = True`
Returns all objects on the Top Overlay layer.
`Not On Top` `Silkscreen`
`On Top Silkscreen = False`
Returns all objects *except* objects on the Top Overlay layer.
**OnTopSolderMask**
## Summary
Returns all objects on the Top Solder layer, all pads on the Top Layer and Multi-Layer, and all vias starting on the Top Layer. The pad and via objects are returned because they also render to the Top Solder layer.
## Syntax
`OnTopSolderMask : Boolean`
## Example Usage
`On` `Top SolderMask`
`On Top SolderMask = True`
Returns all objects on the Top Solder layer, all pads on the Top Layer and Multi-Layer, and all vias starting on the Top Layer.
`Not On` `Top SolderMask`
`On Top SolderMask = False`
Returns all objects *except* objects on the Top Solder layer, all pads on the Top Layer and Multi-Layer, and all vias starting on the Top Layer.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.