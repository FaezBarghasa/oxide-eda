# Object Type Checks

_Source: https://www.altium.com/documentation/altium-designer/pcb/query-functions/object-type-checks_

![The Object Type Checks PCB query functions are shown in the Query Helper dialog](../../../../reference-pics/QueryLanguageKeywords_PCBFuntions_ObjectTypeChecks_AD23.webp?VersionId=9DgtVsyOYv0RyUHya8a86AkMyra0xk9b)
The **Object Type Checks** PCB query functions are shown in the *Query Helper* dialog
This reference page details the query language keywords from the **Object Type Checks** category available in PCB and PCB Library documents in Altium Designer. For help on a specific query keyword, use the following collapsible sections or highlight (or click inside) any given keyword in the *Query Helper* or a *Filter* panel then press **F1** to access its section right away.
**All**
## Summary
Returns all objects on the PCB document.
## Syntax
`All : Boolean`
## Example Usage
`All`
`All = True`
Returns all objects.
`Not All`
`All = False`
Returns no objects.
**BackDrillBottom**
## Summary
Returns bottom side of board back drill sites.
## Syntax
`BackDrillBottom : Boolean`
## Example Usage
`BackDrillBottom BackDrillBottom = True`
Returns all bottom side back drill sites.
`Not BackDrillBottom`
`BackDrillBottom = False`
Returns all objects *except* bottom side back drill sites.
**BackDrillTop**
## Summary
Returns top side of board back drill sites.
## Syntax
`BackDrillTop : Boolean`
## Example Usage
`BackDrillTop`
`BackDrillTop = True`
Returns all top side back drill sites.
`Not BackDrillTop`
`BackDrillTop = False`
Returns all objects *except* top side back drill sites.
**HasCylinderModel**
## Summary
Returns all 3D body objects whose **Model Type** property is set to `Cylinder` .
## Syntax
`HasCylinderModel : Boolean/Boolean_String`
## Example Usage
`HasCylinderModel HasCylinderModel = True HasCylinderModel = 'True'`
Returns all 3D body objects whose **Model Type** property is set to `Cylinder` .
`Not HasCylinderModel HasCylinderModel = False HasCylinderModel = 'False'`
Returns all objects *except* 3D body objects whose **Model Type** property is set to `Cylinder` .
**HasExtrudedModel**
## Summary
Returns all 3D body objects whose **Model Type** property is set to `Extruded` .
## Syntax
`HasExtrudedModel : Boolean/Boolean_String`
## Example Usage
`HasExtrudedModel HasExtrudedModel = True HasExtrudedModel = 'True'`
Returns all 3D body objects whose **Model Type** property is set to `Extruded` .
`Not HasExtrudedModel HasExtrudedModel = False HasExtrudedModel = 'False'`
Returns all objects *except* 3D body objects whose **Model Type** property is set to `Extruded` .
**HasGenericStepModel**
## Summary
Returns all 3D body objects whose **Model Type** property is set to `Generic Model` .
## Syntax
`HasGenericStepModel : Boolean/Boolean_String`
## Example Usage
`HasGenericStepModel HasGenericStepModel = True HasGenericStepModel = 'True'`
Returns all 3D body objects whose **Model Type** property is set to `Generic Model` .
`Not HasGenericStepModel HasGenericStepModel = False HasGenericStepModel = 'False'`
Returns all objects *except* 3D body objects whose **Model Type** property is set to `Generic Model` .
**HasMask**
## Summary
Returns all arc, fill, pad, region, track, and via objects with a defined solder mask or paste mask.
## Syntax
`HasMask : Boolean/Boolean_String`
## Example Usage
`HasMask HasMask = True HasMask = 'True'`
Returns all arc, fill, pad, region, track, and via objects with a defined solder mask or paste mask.
`Not HasMask HasMask = False HasMask = 'False'`
Returns all objects *except* arc, fill, pad, region, track, and via objects with a defined solder mask or paste mask.
**HasPasteMask**
## Summary
Returns all arc, fill, pad, region, track, and via objects with a defined paste mask.
## Syntax
`HasPasteMask : Boolean/Boolean_String`
## Example Usage
`HasPasteMask HasPasteMask = True HasPasteMask = 'True'`
Returns all arc, fill, pad, region, track, and via objects with a defined paste mask.
`Not HasPasteMask HasPasteMask = False HasPasteMask = 'False'`
Returns all objects *except* arc, fill, pad, region, track, and via objects with a defined paste mask.
**HasRectangularHole**
## Summary
Returns all pad objects with rectangular holes.
## Syntax
`HasRectangularHole : Boolean/Boolean_String`
## Example Usage
`HasRectangularHole HasRectangularHole = True HasRectangularHole = 'True'`
Returns all pad objects with rectangular holes.
`Not HasRectangularHole HasRectangularHole = False HasRectangularHole = 'False'`
Returns all objects *except* pad objects with rectangular holes.
**HasRoundHole**
## Summary
Returns all pad objects with round holes.
## Syntax
`HasRoundHole : Boolean/Boolean_String`
## Example Usage
`HasRoundHole HasRoundHole = True HasRoundHole = 'True'`
Returns all pad objects with round holes.
`Not HasRoundHole HasRoundHole = False HasRoundHole = 'False'`
Returns all objects *except* pad objects with round holes.
**HasSlotHole**
## Summary
Returns all pad objects with slotted holes.
## Syntax
`HasSlotHole : Boolean/Boolean_String`
## Example Usage
`HasSlotHole HasSlotHole = True HasSlotHole = 'True'`
Returns all pad objects with slotted holes.
`Not HasSlotHole HasSlotHole = False HasSlotHole = 'False'`
Returns all objects *except* pad objects with slotted holes.
**HasSolderMask**
## Summary
Returns all arc, fill, pad, region, track, and via objects with a defined solder mask.
## Syntax
`HasSolderMask : Boolean/Boolean_String`
## Example Usage
`HasSolderMask HasSolderMask = True HasSolderMask = 'True'`
Returns all arc, fill, pad, region, track, and via objects with a defined solder mask.
`Not HasSolderMask HasSolderMask = False HasSolderMask = 'False'`
Returns all objects *except* arc, fill, pad, region, track, and via objects with a defined solder mask.
**HasSphereModel**
## Summary
Returns all 3D body objects whose **Model Type** property is set to `Sphere` .
## Syntax
`Has` `Sphere` `Model : Boolean/Boolean_String`
## Example Usage
`Has` `Sphere` `Model Has` `Sphere` `Model = True Has` `Sphere` `Model = 'True'`
Returns all 3D body objects whose **Model Type** property is set to `Sphere` .
`Not Has` `Sphere` `Model Has` `Sphere` `Model = False Has` `Sphere` `Model = 'False'`
Returns all objects *except* 3D body objects whose **Model Type** property is set to `Sphere` .
**HasSquareHole**
## Summary
Returns all pad objects with square holes.
## Syntax
`HasSquareHole : Boolean/Boolean_String`
## Example Usage
`HasSquareHole HasSquareHole = True HasSquareHole = 'True'`
Returns all pad objects with square holes.
`Not HasSquareHole HasSquareHole = False HasSquareHole = 'False'`
Returns all objects *except* pad objects with square holes.
**HasStepModel**
## Summary
Returns all 3D body objects.
## Syntax
`HasStepModel : Boolean/Boolean_String`
## Example Usage
`HasStepModel HasStepModel = True HasStepModel = 'True'`
Returns all 3D body objects.
`Not HasStepModel HasStepModel = False HasStepModel = 'False'`
Returns all objects *except* 3D body objects.
**InViaShielding**
## Summary
Returns all via and polygon (shielding copper) objects that are members of a via shielding group.
## Syntax
`InViaShielding : Boolean/Boolean_String`
## Example Usage
`InViaShielding InViaShielding = True InViaShielding = 'True'`
Returns all via and polygon (shielding copper) objects that are members of a via shielding group.
`Not InViaShielding InViaShielding = False InViaShielding = 'False'`
Returns all objects *except* via and polygon (shielding copper) objects that are members of a via shielding group.
**IsAngularDimension**
## Summary
Returns angular dimension objects.
## Syntax
`IsAngularDimension : Boolean`
## Example Usage
`Is Angular Dimension`
`Is Angular Dimension = True`
Returns all angular dimension objects.
`Not Is Angular Dimension`
`Is Angular Dimension = False`
Returns all objects *except* angular dimension objects.
**IsArc**
## Summary
Returns arc objects.
## Syntax
`IsArc : Boolean`
## Example Usage
`IsArc`
`IsArc = True`
Returns all arc objects.
`Not IsArc`
`IsArc = False`
Returns all objects *except* arc objects.
**IsBarCodeText**
## Summary
Returns text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to either `Code 39` ​​​ or `Code 128` .
## Syntax
`IsBarCodeText : Boolean`
## Example Usage
`IsBarCodeText`
`IsBarCodeText = True`
Returns all text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to either `Code 39` ​​​ or `Code 128` .
`Not IsBarCodeText`
`IsBarCodeText = False`
Returns all objects *except* text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to either `Code 39` ​​​ or `Code 128` .
**IsBaselineDimension**
## Summary
Returns baseline dimension objects.
## Syntax
`IsBaselineDimension : Boolean`
## Example Usage
`IsBaselineDimension`
`IsBaselineDimension = True`
Returns all baseline dimension objects.
`Not IsBaselineDimension`
`IsBaselineDimension = False`
Returns all objects *except* baseline dimension objects.
**IsBlindVia**
## Summary
Returns blind via objects.
## Syntax
`IsBlindVia : Boolean`
## Example Usage
`IsBlindVia`
`IsBlindVia = True`
Returns all blind via objects.
`Not IsBlindVia`
`IsBlindVia = False`
Returns all objects *except* blind via objects.
**IsBoard**
## Summary
Returns no objects - simply presents the region occupied by the PCB.
## Syntax
`IsBoard : Boolean/Boolean_String`
## Example Usage
`IsBoard IsBoard = True IsBoard = 'True'`
Returns no objects - simply presents the region occupied by the PCB.
`Not IsBoard IsBoard = False IsBoard = 'False'`
Returns all objects, while still presenting the region occupied by the PCB.
**IsBoardCutoutRegion**
## Summary
Returns region objects whose **Kind** property is set to `Board cutout` .
## Syntax
`IsBoardCutoutRegion : Boolean`
## Example Usage
`IsBoardCutoutRegion`
`IsBoardCutoutRegion = True`
Returns all region objects whose **Kind** property is set to `Board cutout` .
`Not IsBoardCutoutRegion`
`IsBoardCutoutRegion = False`
Returns all objects *except* region objects whose **Kind** property is set to `Board cutout` .
**IsBoardOutline**
## Summary
Returns no objects - simply presents the region occupied by the PCB.
## Syntax
`IsBoardOutline : Boolean/Boolean_String`
## Example Usage
`IsBoardOutline IsBoardOutline = True IsBoardOutline = 'True'`
Returns no objects - simply presents the region occupied by the PCB.
`Not IsBoardOutline IsBoardOutline = False IsBoardOutline = 'False'`
Returns all objects, while still presenting the region occupied by the PCB.
**IsBondFinger**
## Summary
Returns SMD pad objects on a copper layer that have bond wires connected to them.
## Syntax
`IsBondFinger : Boolean`
## Example Usage
`IsBondFinger`
`IsBondFinger = True`
Returns all SMD pad objects on a copper layer that have bond wires connected to them.
`Not IsBondFinger`
`IsBondFinger = False`
Returns all objects *except* SMD pad objects on a copper layer that have bond wires connected to them.
**IsBondWire**
## Summary
Returns bond wire objects.
## Syntax
`IsBondWire : Boolean`
## Example Usage
`IsBondWire`
`IsBondWire = True`
Returns all bond wire objects.
`Not IsBondWire`
`IsBondWire = False`
Returns all objects *except* bond wire objects.
**IsBondWireConnected**
## Summary
Returns objects that have bond wires connected to them.
## Syntax
`IsBondWireConnected : Boolean`
## Example Usage
`IsBondWireConnected`
`IsBondWireConnected = True`
Returns all objects that have bond wires connected to them.
`Not IsBondWireConnected`
`IsBondWireConnected = False`
Returns all objects *except* objects that have bond wires connected to them.
**IsBuriedVia**
## Summary
Returns buried via objects.
## Syntax
`IsBuriedVia : Boolean`
## Example Usage
`IsBuriedVia`
`IsBuriedVia = True`
Returns all buried via objects.
`Not IsBuriedVia`
`IsBuriedVia = False`
Returns all objects *except* buried via objects.
**IsCenterDimension**
## Summary
Returns center dimension objects.
## Syntax
`IsCenterDimension : Boolean`
## Example Usage
`IsCenterDimension`
`IsCenterDimension = True`
Returns all center dimension objects.
`Not IsCenterDimension`
`IsCenterDimension = False`
Returns all objects *except* center dimension objects.
**IsClass**
## Summary
Returns class objects.
## Syntax
`IsClass : Boolean`
## Example Usage
`IsClass`
`IsClass = True`
Returns all class objects.
`Not IsClass`
`IsClass = False`
Returns all objects *except* class objects.
**IsComment**
## Summary
Returns text objects whose **String Type** property is `Comment` . These are children of component objects.
## Syntax
`IsComment : Boolean`
## Example Usage
`IsComment`
`IsComment = True`
Returns all text objects whose **String Type** property is `Comment` .
`Not IsComment`
`IsComment = False`
Returns all objects *except* text objects whose **String Type** property is `Comment` .
**IsComponent**
## Summary
Returns component objects.
## Syntax
`IsComponent : Boolean`
## Example Usage
`IsComponent`
`IsComponent = True`
Returns all component objects.
`Not IsComponent`
`IsComponent = False`
Returns all objects *except* component objects.
**IsComponentArc**
## Summary
Returns arc objects which are children of component objects.
## Syntax
`IsComponentArc : Boolean`
## Example Usage
`IsComponentArc`
`IsComponentArc = True`
Returns all arc objects that are children of component objects.
`Not IsComponentArc`
`IsComponentArc = False`
Returns all objects *except* arc objects that are children of component objects.
**IsComponentBody**
## Summary
Returns 3D body objects.
## Syntax
`IsComponentBody : Boolean`
## Example Usage
`IsComponentBody`
`IsComponentBody = True`
Returns all 3D body objects.
`Not IsComponentBody`
`IsComponentBody = False`
Returns all objects *except* 3D body objects.
**IsComponentFill**
## Summary
Returns fill objects that are children of component objects.
## Syntax
`IsComponentFill : Boolean`
## Example Usage
`IsComponentFill`
`IsComponentFill = True`
Returns all fill objects that are children of component objects.
`Not IsComponentFill`
`IsComponentFill = False`
Returns all objects *except* fill objects that are children of component objects.
**IsComponentPad**
## Summary
Returns pad objects that are children of component objects.
## Syntax
`IsComponentPad : Boolean`
## Example Usage
`Is` `ComponentPad`
`Is ComponentPad = True`
Returns all pad objects that are children of component objects.
`Not Is ComponentPad`
`Is ComponentPad = False`
Returns all objects *except* pad objects that are children of component objects.
**IsComponentText**
## Summary
Returns text objects that are children of component objects.
## Syntax
`IsComponentText : Boolean`
## Example Usage
`IsComponent Text`
`IsComponent Text = True`
Returns all text objects that are children of component objects.
`Not IsComponent` `Text`
`IsComponent Text = False`
Returns all objects *except* text objects that are children of component objects.
**IsComponentTrack**
## Summary
Returns track objects that are children of component objects.
## Syntax
`IsComponentTrack : Boolean`
## Example Usage
`IsComponent Track`
`IsComponent Track = True`
Returns all track objects that are children of component objects.
`Not IsComponent Track`
`IsComponent Track = False`
Returns all objects *except* track objects that are children of component objects.
**IsComponentVia**
## Summary
Returns via objects that are children of component objects.
## Syntax
`IsComponentVia : Boolean`
## Example Usage
`IsComponent Via`
`IsComponent Via = True`
Returns all via objects that are children of component objects.
`Not IsComponent Via`
`IsComponent Via = False`
Returns all objects *except* via objects that are children of component objects.
**IsConnection**
## Summary
Returns all connection lines.
Note that the returned connections are displayed in the design space, but no objects of this type are presented in the
PCB List panel
.
## Syntax
`IsConnection : Boolean/Boolean_String`
## Example Usage
`IsConnection IsConnection = True IsConnection = 'True'`
Returns all connection lines.
`Not IsConnection IsConnection = False IsConnection = 'False'`
Returns all objects *AND* connection lines. The "connection" details are also displayed because they are (unlisted) child objects of net objects that are returned by this query.
`Not IsConnection And Not IsNet`
`(IsConnection = False) And (IsNet = False)`
Returns all objects *except* for net objects; the "connection" details are not displayed because they are (unlisted) child objects of net objects, and no net objects are returned by this query.
**IsCoordinate**
## Summary
Returns coordinate objects.
## Syntax
`IsCoordinate : Boolean`
## Example Usage
`Is Coordinate`
`Is Coordinate = True`
Returns all coordinate objects.
`Not Is Coordinate`
`Is Coordinate = False`
Returns all objects *except* coordinate objects.
**IsCopperRegion**
## Summary
Returns solid region objects, i.e. regions that do not have their **Kind** property set to `Polygon cutout` or `Board cutout` (which would make them *Polygon Cutout* or *Board Cutout* regions respectively).
Polygon pours that have their
Fill Mode
set to
Solid (Copper Regions)
will also be returned.
## Syntax
`IsCopperRegion : Boolean`
## Example Usage
`Is CopperRegion`
`Is CopperRegion = True`
Returns all solid region objects.
`Not Is` `CopperRegion`
`Is CopperRegion = False`
Returns all objects *except* solid region objects.
**IsCutoutRegion**
## Summary
Returns polygon cutout region objects, i.e. regions that have their **Cutout** property enabled.
When viewing the properties of a region object through the
Properties panel
, such an object has its
Kind
property set to
Polygon Cutout
.
## Syntax
`IsCutoutRegion : Boolean`
## Example Usage
`Is Cutout Region`
`Is Cutout Region = True`
Returns all polygon cutout region objects.
`Not Is` `Cutout Region`
`Is Cutout Region = False`
Returns all objects *except* polygon cutout region objects.
**IsDatumDimension**
## Summary
Returns datum dimension objects.
## Syntax
`IsDatumDimension : Boolean`
## Example Usage
`Is Datum Dimension`
`Is Datum Dimension = True`
Returns all datum dimension objects.
`Not Is Datum Dimension`
`Is Datum Dimension = False`
Returns all objects *except* datum dimension objects.
**IsDesignator**
## Summary
Returns text objects whose **String Type** property is `Designator` – these are children of component objects.
## Syntax
`IsDesignator : Boolean`
## Example Usage
`Is Designator`
`Is Designator = True`
Returns all text objects whose **String Type** property is `Designator` .
`Not Is Designator`
`Is Designator = False`
Returns all objects *except* text objects whose **String Type** property is `Designator` .
**IsDifferentialPair**
## Summary
Returns all differential pair objects.
## Syntax
`IsDifferentialPair : Boolean/Boolean_String`
## Example Usage
`IsDifferentialPair IsDifferentialPair = True IsDifferentialPair = 'True'`
Returns all differential pair objects.
`Not IsDifferentialPair IsDifferentialPair = False IsDifferentialPair = 'False'`
Returns all objects *except* differential pair objects.
**IsDimension**
## Summary
Returns all dimension objects (regardless of type).
## Syntax
`IsDimension : Boolean`
## Example Usage
`IsDimension`
`IsDimension = True`
Returns all dimension objects.
`Not IsDimension`
`IsDimension = False`
Returns all objects *except* dimension objects.
**IsEmbeddedBoard**
## Summary
Returns all embedded board array objects.
## Syntax
`IsEmbeddedBoard : Boolean/Boolean_String`
## Example Usage
`IsEmbeddedBoard IsEmbeddedBoard = True IsEmbeddedBoard = 'True'`
Returns all embedded board array objects.
`Not IsEmbeddedBoard IsEmbeddedBoard = False IsEmbeddedBoard = 'False'`
Returns all objects *except* embedded board array objects.
**IsFill**
## Summary
Returns fill objects.
## Syntax
`IsFill : Boolean`
## Example Usage
`Is` `Fill`
`Is Fill = True`
Returns all fill objects.
`Not Is` `Fill`
`Is Fill = False`
Returns all objects *except* fill objects.
**IsFromTo**
## Summary
Returns all from-to objects.
While from-to objects will be returned in the *PCB List* panel, in order to see them in the design space, you will need to apply the filter query after placing the *PCB* panel into **From-To Editor** mode.
## Syntax
`IsFromTo : Boolean/Boolean_String`
## Example Usage
`IsFromTo IsFromTo = True IsFromTo = 'True'`
Returns all from-to objects.
`Not IsFromTo IsFromTo = False IsFromTo = 'False'`
Returns all objects *except* from-to objects.
**IsLeaderDimension**
## Summary
Returns leader dimension objects.
## Syntax
`IsLeaderDimension : Boolean`
## Example Usage
`Is Leader Dimension`
`Is Leader Dimension = True`
Returns all leader dimension objects.
`Not Is Leader Dimension`
`Is Leader Dimension = False`
Returns all objects *except* leader dimension objects.
**IsLinearDiameterDimension**
## Summary
Returns linear diameter dimension objects.
## Syntax
`IsLinearDiameterDimension : Boolean`
## Example Usage
`Is LinearDiameter Dimension`
`Is LinearDiameter Dimension = True`
Returns all linear diameter dimension objects.
`Not Is LinearDiameter Dimension`
`Is LinearDiameter Dimension = False`
Returns all objects *except* linear diameter dimension objects.
**IsLinearDimension**
## Summary
Returns linear dimension objects.
## Syntax
`IsLinearDimension : Boolean`
## Example Usage
`Is Linear Dimension`
`Is Linear Dimension = True`
Returns all linear dimension objects.
`Not Is Linear Dimension`
`Is Linear Dimension = False`
Returns all objects *except* linear dimension objects.
**IsMicroVia**
## Summary
Returns µvia objects.
## Syntax
`IsMicroVia : Boolean`
## Example Usage
`IsMicroVia`
`IsMicroVia = True`
Returns all µvia objects.
`Not IsMicroVia`
`IsMicroVia = False`
Returns all objects *except* µvia objects.
**IsNet**
## Summary
Returns net objects. Any object that includes the **Net** property can belong to a net, for example, track, arc, fill, region, polygon, pad and via.
## Syntax
`IsNet : Boolean`
## Example Usage
`Is Net`
`Is Net = True`
Returns all net objects.
`Not Is` `Net`
`Is Net = False`
Returns all objects *except* net objects.
**IsObjectKind**
## Summary
Returns all objects whose **Object Kind** property matches the specified type of object.
## Syntax
`IsObjectKind(ObjectType : String) : Boolean/Boolean_String`
`ObjectType` specifies the object kind and must be one of the following strings:
*Design Objects* – `'3D Body'` , `'Arc'` , `'Angular Dimension'` , `'Baseline Dimension'` , `'Center Dimension'` , `'Component'` , `'Coordinate'` , `'Datum Dimension'` , `'Design View'` , `'Drill Table'` , `'Embedded Board'` , `'Fill'` , `'Layer Stack Table'` , `'Leader Dimension'` , `'Linear Diameter Dimension'` , `'Linear Dimension'` , `'OLE Object'` , `'Original Dimension'` , `'Pad'` , `'Poly'` , `'Radial Diameter Dimension'` , `'Radial Dimension'` , `'Region'` , `'Split Plane'` , `'Text'` , `'Track'` , `'Via'` .
*Design Rules* – the following strings are used to target the various rule types. The rule type, as it appears in the *PCB Rules and Constraints Editor* dialog is shown in brackets after the string:
 
 
'
A
c
u
t
e
 
A
n
g
l
e
 
R
u
l
e
'
 
(
A
c
u
t
e
 
A
n
g
l
e
)
 
 
'
B
a
r
e
-
b
o
a
r
d
 
F
a
b
r
i
c
a
t
i
o
n
 
T
e
s
t
 
P
o
i
n
t
 
S
t
y
l
e
 
R
u
l
e
'
 
(
F
a
b
r
i
c
a
t
i
o
n
 
T
e
s
t
p
o
i
n
t
 
S
t
y
l
e
)
 
 
'
B
a
r
e
-
b
o
a
r
d
 
F
a
b
r
i
c
a
t
i
o
n
 
T
e
s
t
 
P
o
i
n
t
 
U
s
a
g
e
 
R
u
l
e
'
 
(
F
a
b
r
i
c
a
t
i
o
n
 
T
e
s
t
p
o
i
n
t
 
U
s
a
g
e
)
 
 
'
B
o
a
r
d
 
O
u
t
l
i
n
e
 
C
l
e
a
r
a
n
c
e
'
 
(
B
o
a
r
d
 
O
u
t
l
i
n
e
 
C
l
e
a
r
a
n
c
e
)
 
 
'
B
r
o
k
e
n
 
N
e
t
s
 
R
u
l
e
'
 
(
U
n
-
R
o
u
t
e
d
 
N
e
t
)
 
 
'
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
C
l
e
a
r
a
n
c
e
)
 
 
'
C
o
m
p
o
n
e
n
t
 
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
C
o
m
p
o
n
e
n
t
 
C
l
e
a
r
a
n
c
e
)
 
 
'
C
o
m
p
o
n
e
n
t
 
R
o
t
a
t
i
o
n
s
 
R
u
l
e
'
 
(
C
o
m
p
o
n
e
n
t
 
O
r
i
e
n
t
a
t
i
o
n
s
)
 
 
'
C
o
n
f
i
n
e
m
e
n
t
 
C
o
n
s
t
r
a
i
n
t
 
R
u
l
e
'
 
(
R
o
o
m
 
D
e
f
i
n
i
t
i
o
n
)
 
 
'
D
a
i
s
y
 
C
h
a
i
n
 
S
t
u
b
 
L
e
n
g
t
h
 
R
u
l
e
'
 
(
D
a
i
s
y
 
C
h
a
i
n
 
S
t
u
b
 
L
e
n
g
t
h
)
 
 
'
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
s
 
R
u
l
e
'
 
(
D
i
f
f
e
r
e
n
t
i
a
l
 
P
a
i
r
s
 
R
o
u
t
i
n
g
)
 
 
'
F
a
n
o
u
t
 
C
o
n
t
r
o
l
 
R
u
l
e
'
 
(
F
a
n
o
u
t
 
C
o
n
t
r
o
l
)
 
 
'
F
l
i
g
h
t
 
T
i
m
e
 
F
a
l
l
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
F
l
i
g
h
t
 
T
i
m
e
 
-
 
F
a
l
l
i
n
g
 
E
d
g
e
)
 
 
'
F
l
i
g
h
t
 
T
i
m
e
 
R
i
s
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
F
l
i
g
h
t
 
T
i
m
e
 
-
 
R
i
s
i
n
g
 
E
d
g
e
)
 
 
'
H
o
l
e
 
T
o
 
H
o
l
e
 
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
H
o
l
e
 
T
o
 
H
o
l
e
 
C
l
e
a
r
a
n
c
e
)
 
 
'
I
n
-
c
i
r
c
u
i
t
 
A
s
s
e
m
b
l
y
 
T
e
s
t
 
P
o
i
n
t
 
S
t
y
l
e
 
R
u
l
e
'
 
(
A
s
s
e
m
b
l
y
 
T
e
s
t
p
o
i
n
t
 
S
t
y
l
e
)
 
 
'
I
n
-
c
i
r
c
u
i
t
 
A
s
s
e
m
b
l
y
 
T
e
s
t
 
P
o
i
n
t
 
U
s
a
g
e
 
R
u
l
e
'
 
(
A
s
s
e
m
b
l
y
 
T
e
s
t
p
o
i
n
t
 
U
s
a
g
e
)
 
 
'
L
a
y
e
r
 
P
a
i
r
 
R
u
l
e
'
 
(
L
a
y
e
r
 
P
a
i
r
s
)
 
 
'
M
a
t
c
h
e
d
 
L
e
n
g
t
h
s
 
R
u
l
e
'
 
(
M
a
t
c
h
e
d
 
L
e
n
g
t
h
s
)
 
 
'
M
a
x
 
M
i
n
 
H
e
i
g
h
t
 
R
u
l
e
'
 
(
H
e
i
g
h
t
)
 
 
'
M
a
x
 
M
i
n
 
H
o
l
e
 
S
i
z
e
 
R
u
l
e
'
 
(
H
o
l
e
 
S
i
z
e
)
 
 
'
M
a
x
 
M
i
n
 
I
m
p
e
d
a
n
c
e
 
R
u
l
e
'
 
(
I
m
p
e
d
a
n
c
e
)
 
 
'
M
a
x
 
M
i
n
 
L
e
n
g
t
h
 
R
u
l
e
'
 
(
L
e
n
g
t
h
)
 
 
'
M
a
x
 
M
i
n
 
W
i
d
t
h
 
R
u
l
e
'
 
(
W
i
d
t
h
)
 
 
'
M
a
x
 
S
l
o
p
e
 
F
a
l
l
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
S
l
o
p
e
 
-
 
F
a
l
l
i
n
g
 
E
d
g
e
)
 
 
'
M
a
x
 
S
l
o
p
e
 
R
i
s
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
S
l
o
p
e
 
-
 
R
i
s
i
n
g
 
E
d
g
e
)
 
 
'
M
a
x
 
V
i
a
 
S
t
u
b
 
L
e
n
g
t
h
 
(
B
a
c
k
D
r
i
l
l
i
n
g
 
r
u
l
e
)
'
 
(
M
a
x
 
V
i
a
 
S
t
u
b
 
L
e
n
g
t
h
 
(
B
a
c
k
 
D
r
i
l
l
i
n
g
)
)
 
 
'
M
a
x
i
m
u
m
 
V
i
a
 
C
o
u
n
t
 
R
u
l
e
'
 
(
M
a
x
i
m
u
m
 
V
i
a
 
C
o
u
n
t
)
 
 
'
M
i
n
i
m
u
m
 
A
n
n
u
l
a
r
 
R
i
n
g
 
R
u
l
e
'
 
(
M
i
n
i
m
u
m
 
A
n
n
u
l
a
r
 
R
i
n
g
)
 
 
'
M
i
n
i
m
u
m
 
S
o
l
d
e
r
 
M
a
s
k
 
S
l
i
v
e
r
 
R
u
l
e
'
 
(
M
i
n
i
m
u
m
 
S
o
l
d
e
r
 
M
a
s
k
 
S
l
i
v
e
r
)
 
 
'
M
o
d
i
f
i
e
d
 
P
o
l
y
g
o
n
'
 
(
M
o
d
i
f
i
e
d
 
P
o
l
y
g
o
n
)
 
 
'
N
e
t
 
A
n
t
e
n
n
a
e
 
R
u
l
e
'
 
(
N
e
t
 
A
n
t
e
n
n
a
e
)
 
 
'
N
e
t
s
 
T
o
 
I
g
n
o
r
e
 
R
u
l
e
'
 
(
N
e
t
s
 
t
o
 
I
g
n
o
r
e
)
 
 
'
O
v
e
r
s
h
o
o
t
 
F
a
l
l
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
O
v
e
r
s
h
o
o
t
 
-
 
F
a
l
l
i
n
g
 
E
d
g
e
)
 
 
'
O
v
e
r
s
h
o
o
t
 
R
i
s
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
O
v
e
r
s
h
o
o
t
 
-
 
R
i
s
i
n
g
 
E
d
g
e
)
 
 
'
P
a
r
a
l
l
e
l
 
S
e
g
m
e
n
t
 
R
u
l
e
'
 
(
P
a
r
a
l
l
e
l
 
S
e
g
m
e
n
t
)
 
 
'
P
a
s
t
e
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
 
R
u
l
e
'
 
(
P
a
s
t
e
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
)
 
 
'
P
e
r
m
i
t
t
e
d
 
L
a
y
e
r
s
 
R
u
l
e
'
 
(
P
e
r
m
i
t
t
e
d
 
L
a
y
e
r
s
)
 
 
'
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
R
u
l
e
'
 
(
P
o
l
y
g
o
n
 
C
o
n
n
e
c
t
 
S
t
y
l
e
)
 
 
'
P
o
w
e
r
 
P
l
a
n
e
 
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
P
o
w
e
r
 
P
l
a
n
e
 
C
l
e
a
r
a
n
c
e
)
 
 
'
P
o
w
e
r
 
P
l
a
n
e
 
C
o
n
n
e
c
t
 
S
t
y
l
e
 
R
u
l
e
'
 
(
P
o
w
e
r
 
P
l
a
n
e
 
C
o
n
n
e
c
t
 
S
t
y
l
e
)
 
 
'
R
o
u
t
i
n
g
 
C
o
r
n
e
r
 
S
t
y
l
e
 
R
u
l
e
'
 
(
R
o
u
t
i
n
g
 
C
o
r
n
e
r
s
)
 
 
'
R
o
u
t
i
n
g
 
L
a
y
e
r
s
 
R
u
l
e
'
 
(
R
o
u
t
i
n
g
 
L
a
y
e
r
s
)
 
 
'
R
o
u
t
i
n
g
 
P
r
i
o
r
i
t
y
 
R
u
l
e
'
 
(
R
o
u
t
i
n
g
 
P
r
i
o
r
i
t
y
)
 
 
'
R
o
u
t
i
n
g
 
T
o
p
o
l
o
g
y
 
R
u
l
e
'
 
(
R
o
u
t
i
n
g
 
T
o
p
o
l
o
g
y
)
 
 
'
R
o
u
t
i
n
g
 
V
i
a
 
S
t
y
l
e
 
R
u
l
e
'
 
(
R
o
u
t
i
n
g
 
V
i
a
 
S
t
y
l
e
)
 
 
'
S
h
o
r
t
 
C
i
r
c
u
i
t
 
R
u
l
e
'
 
(
S
h
o
r
t
-
C
i
r
c
u
i
t
)
 
 
'
S
i
g
n
a
l
 
B
a
s
e
 
V
a
l
u
e
 
R
u
l
e
'
 
(
S
i
g
n
a
l
 
B
a
s
e
 
V
a
l
u
e
)
 
 
'
S
i
g
n
a
l
 
S
t
i
m
u
l
u
s
 
R
u
l
e
'
 
(
S
i
g
n
a
l
 
S
t
i
m
u
l
u
s
)
 
 
'
S
i
g
n
a
l
 
T
o
p
 
V
a
l
u
e
 
R
u
l
e
'
 
(
S
i
g
n
a
l
 
T
o
p
 
V
a
l
u
e
)
 
 
'
S
i
l
k
 
T
o
 
S
i
l
k
 
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
S
i
l
k
 
T
o
 
S
i
l
k
 
C
l
e
a
r
a
n
c
e
)
 
 
'
S
i
l
k
 
T
o
 
S
o
l
d
e
r
 
M
a
s
k
 
C
l
e
a
r
a
n
c
e
 
R
u
l
e
'
 
(
S
i
l
k
 
T
o
 
S
o
l
d
e
r
 
M
a
s
k
 
C
l
e
a
r
a
n
c
e
)
 
 
'
S
M
D
 
E
n
t
r
y
'
 
(
S
M
D
 
E
n
t
r
y
)
 
 
'
S
M
D
 
N
e
c
k
 
D
o
w
n
 
R
u
l
e
'
 
(
S
M
D
 
N
e
c
k
-
D
o
w
n
)
 
 
'
S
M
D
 
T
o
 
C
o
r
n
e
r
 
R
u
l
e
'
 
(
S
M
D
 
T
o
 
C
o
r
n
e
r
)
 
 
'
S
M
D
 
T
o
 
P
l
a
n
e
 
R
u
l
e
'
 
(
S
M
D
 
T
o
 
P
l
a
n
e
)
 
 
'
S
o
l
d
e
r
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
 
R
u
l
e
'
 
(
S
o
l
d
e
r
 
M
a
s
k
 
E
x
p
a
n
s
i
o
n
)
 
 
'
S
u
p
p
l
y
 
N
e
t
s
 
R
u
l
e
'
 
(
S
u
p
p
l
y
 
N
e
t
s
)
 
 
'
U
n
c
o
n
n
e
c
t
e
d
 
P
i
n
 
R
u
l
e
'
 
(
U
n
-
C
o
n
n
e
c
t
e
d
 
P
i
n
)
 
 
'
U
n
d
e
r
s
h
o
o
t
 
F
a
l
l
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
U
n
d
e
r
s
h
o
o
t
 
-
 
F
a
l
l
i
n
g
 
E
d
g
e
)
 
 
'
U
n
d
e
r
s
h
o
o
t
 
R
i
s
i
n
g
 
E
d
g
e
 
R
u
l
e
'
 
(
U
n
d
e
r
s
h
o
o
t
 
-
 
R
i
s
i
n
g
 
E
d
g
e
)
 
 
'
V
i
a
s
 
U
n
d
e
r
 
S
M
D
 
R
u
l
e
'
 
(
V
i
a
s
 
U
n
d
e
r
 
S
M
D
)
*Others* – `'Board Region'` , `'Class'` , `'Differential Pair'` , `'Net'` , `'Violation'` .
## Example Usage
`IsObjectKind('Via') IsObjectKind('Via') = True IsObjectKind('Via') = 'True'`
Returns all via objects.
`Not IsObjectKind('Track') IsObjectKind('Track') = False IsObjectKind('Track') = 'False'`
Returns all objects *except* track objects.
## Notes
The single quote characters (') at the start and end of the `ObjectType` string are mandatory.
**IsOriginalDimension**
## Summary
Returns all original dimension objects.
## Syntax
`IsOriginalDimension : Boolean/Boolean_String`
## Example Usage
`IsOriginalDimension IsOriginalDimension = True IsOriginalDimension = 'True'`
Returns all original dimension objects.
`Not IsOriginalDimension IsOriginalDimension = False IsOriginalDimension = 'False'`
Returns all objects *except* original dimension objects.
**IsPad**
## Summary
Returns pad objects.
## Syntax
`IsPad : Boolean`
## Example Usage
`Is Pad`
`Is Pad = True`
Returns all pad objects.
`Not Is Pad`
`Is Pad = False`
Returns all objects *except* pad objects.
**IsPadHoleValid**
## Summary
Returns all pad objects that have a valid hole. To be a valid hole, the pad's **Hole Size** property must be a non-zero value. Additionally, if the hole is slotted, it must have a non-zero length.
## Syntax
`IsPadHoleValid : Boolean/Boolean_String`
## Example Usage
`IsPadHoleValid IsPadHoleValid = True IsPadHoleValid = 'True'`
Returns all pad objects that have a valid hole.
`Not IsPadHoleValid IsPadHoleValid = False IsPadHoleValid = 'False'`
Returns all objects *except* pad objects that have a valid hole.
**IsPoly**
## Summary
Returns polygon pour objects.
## Syntax
`IsPoly : Boolean`
## Example Usage
`Is Poly`
`Is Poly = True`
Returns all polygon pour objects.
`Not Is Poly`
`Is Poly = False`
Returns all objects *except* polygon pour objects.
## Notes
This function is an alias for the **IsPolygon** function.
When defining an **Electrical Clearance** rule for polygon pours, you must use the **InPolygon** (or **InPoly** ) attribute check rather than the **IsPolygon** (or **IsPoly** ) object type check. This is because the clearance rules operate on the primitives (regions, tracks and arcs) that make up, or are *in* the polygon pour, rather than the polygon pour as a whole object. A valid clearance rule for polygon pours would be between **InPolygon** objects and **All** other objects.
**IsPolygon**
## Summary
Returns polygon pour objects.
## Syntax
`IsPolygon : Boolean`
## Example Usage
`IsPolygon`
`Is Polygon = True`
Returns all polygon pour objects.
`Not IsPolygon`
`Is Polygon = False`
Returns all objects *except* polygon pour objects.
## Notes
This function is an alias for the **IsPoly** function.
When defining an **Electrical Clearance** rule for polygon pours, you must use the **InPolygon** (or **InPoly** ) attribute check rather than the **IsPolygon** (or **IsPoly** ) object type check. This is because the clearance rules operate on the primitives (regions, tracks and arcs) that make up, or are *in* the polygon pour, rather than the polygon pour as a whole object. A valid clearance rule for polygon pours would be between **InPolygon** objects and **All** other objects.
**IsQrCodeText**
## Summary
Returns text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to `QR Code` .
## Syntax
`IsQrCodeText : Boolean`
## Example Usage
`IsQrCodeText`
`IsQrCodeText = True`
Returns all text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to `QR Code` .
`Not IsQrCodeText`
`IsQrCodeText = False`
Returns all objects *except* text string objects whose **Text Kind** property is set to `BarCode Text` and **BarCode Type** property is set to `QR Code` .
**IsRadialDiameterDimension**
## Summary
Returns radial diameter dimension objects.
## Syntax
`IsRadialDiameterDimension : Boolean`
## Example Usage
`Is Radial Diameter Dimension`
`Is Radial Diameter Dimension = True`
Returns all radial diameter dimension objects.
`Not Is Radial Diameter Dimension`
`Is Radial Diameter Dimension = False`
Returns all objects *except* radial diameter dimension objects.
**IsRadialDimension**
## Summary
Returns radial dimension objects.
## Syntax
`IsRadialDimension : Boolean`
## Example Usage
`Is Radial Dimension`
`Is Radial Dimension = True`
Returns all radial dimension objects.
`Not Is Radial Dimension`
`Is Radial Dimension = False`
Returns all objects *except* radial dimension objects.
**IsRegion**
## Summary
Returns all region objects, i.e. solid regions, polygon cutout regions and board cutout regions.
Polygon pours that have their
Fill Mode
set to
Solid (Copper Regions)
will also be returned.
## Syntax
`IsRegion : Boolean`
## Example Usage
`Is Region`
`Is Region = True`
Returns all region objects.
`Not Is` `Region`
`Is Region = False`
Returns all objects *except* region objects.
**IsRoom**
## Summary
Returns [Room Definition rule](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition) (Confinement Constraint Rule) objects.
## Syntax
`IsRoom : Boolean/Boolean_String`
## Example Usage
`IsRoom`
`IsRoom= True`
`IsRoom= 'True'`
Returns all Room Definition rule objects.
`Not IsRoom`
`IsRoom= False IsRoom= 'False'`
Returns all objects *except* Room Definition rule objects.
## Notes
This function is an alias for the **IsRule_ConfinementConstraint** function.
**IsRule**
## Summary
Returns all [design rule](/documentation/altium-designer/pcb/design-rule-types) objects (regardless of type).
## Syntax
`IsRule : Boolean`
## Example Usage
`IsRule`
`IsRule = True`
Returns all design rule objects.
`Not IsRule`
`IsRule = False`
Returns all objects *except* design rule objects.
**IsRule_AcuteAngle**
## Summary
Returns [Acute Angle rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#acute_angle) objects.
## Syntax
`IsRule_AcuteAngle : Boolean`
## Example Usage
`Is Rule_ AcuteAngle`
`Is Rule_ AcuteAngle = True`
Returns all Acute Angle rule objects.
`Not Is Rule_ AcuteAngle`
`Is Rule_ AcuteAngle = False`
Returns all objects *except* Acute Angle rule objects.
**IsRule_BoardOutlineClearance**
## Summary
Returns [Board Outline Clearance rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#board_outline_clearance) objects.
## Syntax
`IsRule_BoardOutlineClearance` `: Boolean`
## Example Usage
`IsRule_BoardOutlineClearance`
`IsRule_BoardOutlineClearance` `= True`
Returns all Board Outline Clearance rule objects.
`Not` `IsRule_BoardOutlineClearance`
`IsRule_BoardOutlineClearance` `= False`
Returns all objects *except* Board Outline Clearance rule objects.
**IsRule_BrokenNets**
## Summary
Returns [Un-Routed Net rule](/documentation/altium-designer/pcb/design-rule-types/electrical#un_routed_net) objects.
## Syntax
`IsRule_BrokenNets : Boolean`
## Example Usage
`Is Rule_BrokenNets`
`Is Rule_BrokenNets = True`
Returns all Un-Routed Net rule objects.
`Not Is Rule_BrokenNets`
`Is Rule_BrokenNets = False`
Returns all objects *except* Un-Routed Net rule objects.
**IsRule_Clearance**
## Summary
Returns [Clearance rule](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) objects.
## Syntax
`IsRule_Clearance : Boolean`
## Example Usage
`Is Rule_` `Clearance`
`Is Rule_ Clearance = True`
Returns all Clearance rule objects.
`Not Is Rule_` `Clearance`
`Is Rule_ Clearance = False`
Returns all objects *except* Clearance rule objects.
**IsRule_ComponentClearance**
## Summary
Returns [Component Clearance rule](/documentation/altium-designer/pcb/design-rule-types/placement#component_clearance) objects.
## Syntax
`IsRule_ComponentClearance : Boolean`
## Example Usage
`Is Rule_ ComponentClearance`
`Is Rule_ ComponentClearance = True`
Returns all Component Clearance rule objects.
`Not Is Rule_ ComponentClearance`
`Is Rule_ ComponentClearance = False`
Returns all objects *except* Component Clearance rule objects.
**IsRule_ComponentRotations**
## Summary
Returns [Component Orientations rule](/documentation/altium-designer/pcb/design-rule-types/placement#component_orientations) objects.
## Syntax
`IsRule_ComponentRotations : Boolean`
## Example Usage
`Is Rule_ ComponentRotations`
`Is Rule_ ComponentRotations = True`
Returns all Component Orientations rule objects.
`Not Is Rule_ ComponentRotations`
`Is Rule_ ComponentRotations = False`
Returns all objects *except* Component Orientations rule objects.
**IsRule_ConfinementConstraint**
## Summary
Returns [Room Definition rule](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition) (Confinement Constraint Rule) objects.
## Syntax
`IsRule_ConfinementConstraint : Boolean/Boolean_String`
## Example Usage
`Is Rule_ ConfinementConstraint`
`Is Rule_ ConfinementConstraint= True`
`Is Rule_ ConfinementConstraint= 'True'`
Returns all Room Definition rule objects.
`Not Is Rule_ ConfinementConstraint`
`Is Rule_ ConfinementConstraint= False Is Rule_ ConfinementConstraint= 'False'`
Returns all objects *except* Room Definition rule objects.
## Notes
This function is an alias for the **IsRoom** function.
**IsRule_Creepage**
## Summary
Returns [Creepage rule](/documentation/altium-designer/pcb/design-rule-types/electrical#creepage_distance) objects.
## Syntax
`IsRule_Creepage : Boolean`
## Example Usage
`IsRule_Creepage`
`IsRule_Creepage = True`
Returns all Creepage rule objects.
`Not IsRule_Creepage`
`IsRule_Creepage = False`
Returns all objects *except* Creepage rule objects.
**IsRule_DaisyChainStubLength**
## Summary
Returns [Daisy Chain Stub Length rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#daisy_chain_stub_length) objects.
## Syntax
`IsRule_DaisyChainStubLength : Boolean`
## Example Usage
`Is Rule_ DaisyChainStubLength`
`Is Rule_ DaisyChainStubLength = True`
Returns all Daisy Chain Stub Length rule objects.
`Not Is Rule_ DaisyChainStubLength`
`Is Rule_ DaisyChainStubLength = False`
Returns all objects *except* Daisy Chain Stub Length rule objects.
**IsRule_DifferentialPairsRouting**
## Summary
Returns [Differential Pairs Routing rule](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing) objects.
## Syntax
`IsRule_DifferentialPairsRouting : Boolean`
## Example Usage
`Is Rule_ DifferentialPairsRouting`
`Is Rule_ DifferentialPairsRouting = True`
Returns all Differential Pairs Routing rule objects.
`Not Is Rule_ DifferentialPairsRouting`
`Is Rule_ DifferentialPairsRouting = False`
Returns all objects *except* Differential Pairs Routing rule objects.
**IsRule_FanoutControl**
## Summary
Returns [Fanout Control rule](/documentation/altium-designer/pcb/design-rule-types/routing#fanout_control) objects.
## Syntax
`IsRule_FanoutControl : Boolean`
## Example Usage
`Is Rule_ FanoutControl`
`Is Rule_ FanoutControl = True`
Returns all Fanout Control rule objects.
`Not Is Rule_ FanoutControl`
`Is Rule_ FanoutControl = False`
Returns all objects *except* Fanout Control rule objects.
**IsRule_FlightTime_FallingEdge**
## Summary
Returns [Flight Time - Falling Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#flight_time_falling_edge) objects.
## Syntax
`IsRule_FlightTime_FallingEdge : Boolean`
## Example Usage
`Is Rule_ FlightTime_FallingEdge`
`Is Rule_ FlightTime_FallingEdge = True`
Returns all Flight Time - Falling Edge rule objects.
`Not Is Rule_ FlightTime_FallingEdge`
`Is Rule_ FlightTime_FallingEdge = False`
Returns all objects *except* Flight Time - Falling Edge rule objects.
**IsRule_FlightTime_RisingEdge**
## Summary
Returns [Flight Time - Rising Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#flight_time_rising_edge) objects.
## Syntax
`IsRule_FlightTime_RisingEdge : Boolean`
## Example Usage
`Is Rule_ FlightTime_RisingEdge`
`Is Rule_ FlightTime_RisingEdge = True`
Returns all Flight Time - Rising Edge rule objects.
`Not Is Rule_ FlightTime_RisingEdge`
`Is Rule_ FlightTime_RisingEdge = False`
Returns all objects *except* Flight Time - Rising Edge rule objects.
**IsRule_HoleToHoleClearance**
## Summary
Returns [Hole To Hole Clearance rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#hole_to_hole_clearance) objects.
## Syntax
`IsRule_HoleToHoleClearance : Boolean`
## Example Usage
`Is Rule_ HoleToHoleClearance`
`Is Rule_ HoleToHoleClearance = True`
Returns all Hole To Hole Clearance rule objects.
`Not Is Rule_ HoleToHoleClearance`
`Is Rule_ HoleToHoleClearance = False`
Returns all objects *except* Hole To Hole Clearance rule objects.
**IsRule_LayerPair**
## Summary
Returns [Layer Pairs rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#layer_pairs) objects.
## Syntax
`IsRule_LayerPair : Boolean`
## Example Usage
`Is Rule_ LayerPair`
`Is Rule_ LayerPair = True`
Returns all Layer Pairs rule objects.
`Not Is Rule_ LayerPair`
`Is Rule_ LayerPair = False`
Returns all objects *except* Layer Pairs rule objects.
**IsRule_MatchedLengths**
## Summary
Returns [Matched Lengths rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#matched_lengths) objects.
## Syntax
`IsRule_MatchedLengths : Boolean`
## Example Usage
`Is Rule_ MatchedLengths`
`Is Rule_ MatchedLengths = True`
Returns all Matched Lengths rule objects.
`Not Is Rule_ MatchedLengths`
`Is Rule_ MatchedLengths = False`
Returns all objects *except* Matched Lengths rule objects.
**IsRule_MaximumViaCount**
## Summary
Returns [Maximum Via Count rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#maximum_via_count) objects.
## Syntax
`IsRule_MaximumViaCount : Boolean`
## Example Usage
`Is Rule_ MaximumViaCount`
`Is Rule_ MaximumViaCount = True`
Returns all Maximum Via Count rule objects.
`Not Is Rule_ MaximumViaCount`
`Is Rule_ MaximumViaCount = False`
Returns all objects *except* Maximum Via Count rule objects.
**IsRule_MaxMinHeightConstraint**
## Summary
Returns [Height rule](/documentation/altium-designer/pcb/design-rule-types/placement#height) objects.
## Syntax
`IsRule_MaxMinHeightConstraint : Boolean`
## Example Usage
`Is Rule_ MaxMinHeightConstraint`
`Is Rule_ MaxMinHeightConstraint = True`
Returns all Height rule objects.
`Not Is Rule_ MaxMinHeightConstraint`
`Is Rule_ MaxMinHeightConstraint = False`
Returns all objects *except* Height rule objects.
**IsRule_MaxMinHoleSize**
## Summary
Returns [Hole Size rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#hole_size) objects.
## Syntax
`IsRule_MaxMinHoleSize : Boolean`
## Example Usage
`Is Rule_ MaxMinHoleSize`
`Is Rule_ MaxMinHoleSize = True`
Returns all Hole Size rule objects.
`Not Is Rule_ MaxMinHoleSize`
`Is Rule_ MaxMinHoleSize = False`
Returns all objects *except* Hole Size rule objects.
**IsRule_MaxMinImpedance**
## Summary
Returns [Impedance rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#impedance) objects.
## Syntax
`IsRule_MaxMinImpedance : Boolean`
## Example Usage
`Is Rule_ MaxMinImpedance`
`Is Rule_ MaxMinImpedance = True`
Returns all Impedance rule objects.
`Not Is Rule_ MaxMinImpedance`
`Is Rule_ MaxMinImpedance = False`
Returns all objects *except* Impedance rule objects.
**IsRule_MaxMinLength**
## Summary
Returns [Length rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#length) objects.
## Syntax
`IsRule_MaxMinLength : Boolean`
## Example Usage
`Is Rule_ MaxMinLength`
`Is Rule_ MaxMinLength = True`
Returns all Length rule objects.
`Not Is Rule_ MaxMinLength`
`Is Rule_ MaxMinLength = False`
Returns all objects *except* Length rule objects.
**IsRule_MaxMinWidth**
## Summary
Returns [Width rule](/documentation/altium-designer/pcb/design-rule-types/routing#width) objects.
## Syntax
`IsRule_MaxMinWidth : Boolean`
## Example Usage
`Is Rule_ MaxMinWidth`
`Is Rule_ MaxMinWidth = True`
Returns all Width rule objects.
`Not Is Rule_ MaxMinWidth`
`Is Rule_ MaxMinWidth = False`
Returns all objects *except* Width rule objects.
**IsRule_MaxSlope_FallingEdge**
## Summary
Returns [Slope - Falling Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#slope_falling_edge) objects.
## Syntax
`IsRule_MaxSlope_FallingEdge : Boolean`
## Example Usage
`Is Rule_ MaxSlope_FallingEdge`
`Is Rule_ MaxSlope_FallingEdge = True`
Returns all Slope - Falling Edge rule objects.
`Not Is Rule_ MaxSlope_FallingEdge`
`Is Rule_ MaxSlope_FallingEdge = False`
Returns all objects *except* Slope - Falling Edge rule objects.
**IsRule_MaxSlope_RisingEdge**
## Summary
Returns [Slope - Rising Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#slope_rising_edge) objects.
## Syntax
`IsRule_MaxSlope_RisingEdge : Boolean`
## Example Usage
`Is Rule_ MaxSlope_RisingEdge`
`Is Rule_ MaxSlope_RisingEdge = True`
Returns all Slope - Rising Edge rule objects.
`Not Is Rule_ MaxSlope_RisingEdge`
`Is Rule_ MaxSlope_RisingEdge = False`
Returns all objects *except* Slope - Rising Edge rule objects.
**IsRule_MinimumAnnularRing**
## Summary
Returns [Minimum Annular Ring rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#minimum_annular_ring) objects.
## Syntax
`IsRule_MinimumAnnularRing : Boolean`
## Example Usage
`Is Rule_ MinimumAnnularRing`
`Is Rule_ MinimumAnnularRing = True`
Returns all Minimum Annular Ring rule objects.
`Not Is Rule_ MinimumAnnularRing`
`Is Rule_ MinimumAnnularRing = False`
Returns all objects *except* Minimum Annular Ring rule objects.
**IsRule_MinimumSolderMaskSliver**
## Summary
Returns [Minimum Solder Mask Sliver rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#minimum_solder_mask_sliver) objects.
## Syntax
`IsRule_MinimumSolderMaskSliver : Boolean`
## Example Usage
`Is Rule_ MinimumSolderMaskSliver`
`Is Rule_ MinimumSolderMaskSliver = True`
Returns all Minimum Solder Mask Sliver rule objects.
`Not Is Rule_ MinimumSolderMaskSliver`
`Is Rule_ MinimumSolderMaskSliver = False`
Returns all objects *except* Minimum Solder Mask Sliver rule objects.
**IsRule_NetAntennae**
## Summary
Returns [Net Antennae rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#net_antennae) objects.
## Syntax
`IsRule_NetAntennae : Boolean`
## Example Usage
`Is Rule_ NetAntennae`
`Is Rule_ NetAntennae = True`
Returns all Net Antennae rule objects.
`Not Is Rule_ NetAntennae`
`Is Rule_ NetAntennae = False`
Returns all objects *except* Net Antennae rule objects.
**IsRule_NetsToIgnore**
## Summary
Returns [Nets To Ignore rule](/documentation/altium-designer/pcb/design-rule-types/placement#nets_to_ignore) objects.
## Syntax
`IsRule_NetsToIgnore : Boolean`
## Example Usage
`Is Rule_ NetsToIgnore`
`Is Rule_ NetsToIgnore = True`
Returns all Nets to Ignore rule objects.
`Not Is Rule_ NetsToIgnore`
`Is Rule_ NetsToIgnore = False`
Returns all objects *except* Nets to Ignore rule objects.
**IsRule_Overshoot_FallingEdge**
## Summary
Returns [Overshoot - Falling Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#overshoot_falling_edge) objects.
## Syntax
`IsRule_Overshoot_FallingEdge : Boolean`
## Example Usage
`Is Rule_ Overshoot_FallingEdge`
`Is Rule_ Overshoot_FallingEdge = True`
Returns all Overshoot - Falling Edge rule objects.
`Not Is Rule_ Overshoot_FallingEdge`
`Is Rule_ Overshoot_FallingEdge = False`
Returns all objects *except* Overshoot - Falling Edge rule objects.
**IsRule_Overshoot_RisingEdge**
## Summary
Returns [Overshoot - Rising Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#overshoot_rising_edge) objects.
## Syntax
`IsRule_Overshoot_RisingEdge : Boolean`
## Example Usage
`Is Rule_ Overshoot_RisingEdge`
`Is Rule_ Overshoot_RisingEdge = True`
Returns all Overshoot - Rising Edge rule objects.
`Not Is Rule_ Overshoot_RisingEdge`
`Is Rule_ Overshoot_RisingEdge = False`
Returns all objects *except* Overshoot - Rising Edge rule objects.
**IsRule_ParallelSegment**
## Summary
Returns [Parallel Segment rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#parallel_segment) objects.
## Syntax
`IsRule_ParallelSegment : Boolean`
## Example Usage
`Is Rule_ ParallelSegment`
`Is Rule_ ParallelSegment = True`
Returns all Parallel Segment rule objects.
`Not Is Rule_ ParallelSegment`
`Is Rule_ ParallelSegment = False`
Returns all objects *except* Parallel Segment rule objects.
**IsRule_PasteMaskExpansion**
## Summary
Returns [Paste Mask Expansion rule](/documentation/altium-designer/pcb/design-rule-types/mask#paste_mask_expansion) objects.
## Syntax
`IsRule_PasteMaskExpansion : Boolean`
## Example Usage
`Is Rule_ PasteMaskExpansion`
`Is Rule_ PasteMaskExpansion = True`
Returns all Paste Mask Expansion rule objects.
`Not Is Rule_ PasteMaskExpansion`
`Is Rule_ PasteMaskExpansion = False`
Returns all objects *except* Paste Mask Expansion rule objects.
**IsRule_PermittedLayers**
## Summary
Returns [Permitted Layers rule](/documentation/altium-designer/pcb/design-rule-types/placement#permitted_layers) objects.
## Syntax
`IsRule_PermittedLayers : Boolean`
## Example Usage
`Is Rule_ PermittedLayers`
`Is Rule_ PermittedLayers = True`
Returns all Permitted Layers rule objects.
`Not Is Rule_ PermittedLayers`
`Is Rule_ PermittedLayers = False`
Returns all objects *except* Permitted Layers rule objects.
**IsRule_PolygonConnectStyle**
## Summary
Returns [Polygon Connect Style rule](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style) objects.
## Syntax
`IsRule_PolygonConnectStyle : Boolean`
## Example Usage
`Is Rule_ PolygonConnectStyle`
`Is Rule_ PolygonConnectStyle = True`
Returns all Polygon Connect Style rule objects.
`Not Is Rule_` `PolygonConnectStyle`
`Is Rule_ PolygonConnectStyle = False`
Returns all objects *except* Polygon Connect Style rule objects.
**IsRule_PowerPlaneClearance**
## Summary
Returns [Power Plane Clearance rule](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_clearance) objects.
## Syntax
`IsRule_PowerPlaneClearance : Boolean`
## Example Usage
`Is Rule_ PowerPlaneClearance`
`Is Rule_ PowerPlaneClearance = True`
Returns all Power Plane Clearance rule objects.
`Not Is Rule_ PowerPlaneClearance`
`Is Rule_ PowerPlaneClearance = False`
Returns all objects *except* Power Plane Clearance rule objects.
**IsRule_PowerPlaneConnectStyle**
## Summary
Returns [Power Plane Connect Style rule](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_connect_style) objects.
## Syntax
`IsRule_PowerPlaneConnectStyle : Boolean`
## Example Usage
`Is Rule_ PowerPlaneConnectStyle`
`Is Rule_ PowerPlaneConnectStyle = True`
Returns all Power Plane Connect Style rule objects.
`Not Is Rule_ PowerPlaneConnectStyle`
`Is Rule_ PowerPlaneConnectStyle = False`
Returns all objects *except* Power Plane Connect Style rule objects.
**IsRule_ReturnPath**
## Summary
Returns [Return Path rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#return_path) objects.
## Syntax
`IsRule_ReturnPath : Boolean`
## Example Usage
`IsRule_ReturnPath`
`IsRule_ReturnPath = True`
Returns all Return Path rule objects.
`Not ReturnPath`
`IsRule_ReturnPath = False`
Returns all objects *except* Return Path rule objects.
**IsRule_RoutingCornerStyle**
## Summary
Returns [Routing Corners rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_corners) objects.
## Syntax
`IsRule_RoutingCornerStyle : Boolean`
## Example Usage
`Is Rule_ RoutingCornerStyle`
`Is Rule_ RoutingCornerStyle = True`
Returns all Routing Corners rule objects.
`Not Is Rule_ RoutingCornerStyle`
`Is Rule_ RoutingCornerStyle = False`
Returns all objects *except* Routing Corners rule objects.
**IsRule_RoutingLayers**
## Summary
Returns [Routing Layers rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_layers) objects.
## Syntax
`IsRule_RoutingLayers : Boolean`
## Example Usage
`Is Rule_` `RoutingLayers`
`Is Rule_ RoutingLayers = True`
Returns all Routing Layers rule objects.
`Not Is Rule_` `RoutingLayers`
`Is Rule_ RoutingLayers = False`
Returns all objects *except* Routing Layers rule objects.
**IsRule_RoutingPriority**
## Summary
Returns [Routing Priority rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_priority) objects.
## Syntax
`IsRule_RoutingPriority : Boolean`
## Example Usage
`Is Rule_` `RoutingPriority`
`Is Rule_ RoutingPriority = True`
Returns all Routing Priority rule objects.
`Not Is Rule_ RoutingPriority`
`Is Rule_ RoutingPriority = False`
Returns all objects *except* Routing Priority rule objects.
**IsRule_RoutingTopology**
## Summary
Returns [Routing Topology rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_topology) objects.
## Syntax
`IsRule_RoutingTopology : Boolean`
## Example Usage
`Is Rule_ RoutingTopology`
`Is Rule_ RoutingTopology = True`
Returns all Routing Topology rule objects.
`Not Is Rule_` `RoutingTopology`
`Is Rule_ RoutingTopology = False`
Returns all objects *except* Routing Topology rule objects.
**IsRule_RoutingViaStyle**
## Summary
Returns [Routing Via Style rule](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style) objects.
## Syntax
`IsRule_RoutingViaStyle : Boolean`
## Example Usage
`Is Rule_ RoutingViaStyle`
`Is Rule_ RoutingViaStyle = True`
Returns all Routing Via Style rule objects.
`Not Is Rule_ RoutingViaStyle`
`Is Rule_ RoutingViaStyle = False`
Returns all objects *except* Routing Via Style rule objects.
**IsRule_ShortCircuit**
## Summary
Returns [Short-Circuit rule](/documentation/altium-designer/pcb/design-rule-types/electrical#short_circuit) objects.
## Syntax
`IsRule_ShortCircuit : Boolean`
## Example Usage
`Is Rule_` `ShortCircuit`
`Is Rule_ ShortCircuit = True`
Returns all Short-Circuit rule objects.
`Not Is Rule_ ShortCircuit`
`Is Rule_ ShortCircuit = False`
Returns all objects *except* Short-Circuit rule objects.
**IsRule_SignalBaseValue**
## Summary
Returns [Signal Base Value rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_base_value) objects.
## Syntax
`IsRule_SignalBaseValue : Boolean`
## Example Usage
`Is Rule_ SignalBaseValue`
`Is Rule_ SignalBaseValue = True`
Returns all Signal Base Value rule objects.
`Not Is Rule_ SignalBaseValue`
`Is Rule_ SignalBaseValue = False`
Returns all objects *except* Signal Base Value rule objects.
**IsRule_SignalStimulus**
## Summary
Returns [Signal Stimulus rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_stimulus) objects.
## Syntax
`IsRule_SignalStimulus : Boolean`
## Example Usage
`Is Rule_ SignalStimulus`
`Is Rule_ SignalStimulus = True`
Returns all Signal Stimulus rule objects.
`Not Is Rule_ SignalStimulus`
`Is Rule_ SignalStimulus = False`
Returns all objects *except* Signal Stimulus rule objects.
**IsRule_SignalTopValue**
## Summary
Returns [Signal Top Value rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_top_value) objects.
## Syntax
`IsRule_SignalTopValue : Boolean`
## Example Usage
`Is Rule_ SignalTopValue`
`Is Rule_ SignalTopValue = True`
Returns all Signal Top Value rule objects.
`Not Is Rule_ SignalTopValue`
`Is Rule_ SignalTopValue = False`
Returns all objects *except* Signal Top Value rule objects.
**IsRule_SilkToSilkClearance**
## Summary
Returns [Silk To Silk Clearance rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#silk_to_silk_clearance) objects.
## Syntax
`IsRule_SilkToSilkClearance : Boolean`
## Example Usage
`Is Rule_ SilkToSilkClearance`
`Is Rule_ SilkToSilkClearance = True`
Returns all Silk To Silk Clearance rule objects.
`Not Is Rule_ SilkToSilkClearance`
`Is Rule_ SilkToSilkClearance = False`
Returns all objects *except* Silk To Silk Clearance rule objects.
**IsRule_SilkToSolderMaskClearance**
## Summary
Returns [Silk To Solder Mask Clearance rule](/documentation/altium-designer/pcb/design-rule-types/manufacturing#silk_to_solder_mask_clearance) objects.
## Syntax
`IsRule_SilkToSolderMaskClearance : Boolean`
## Example Usage
`Is Rule_ SilkToSolderMaskClearance`
`Is Rule_ SilkToSolderMaskClearance = True`
Returns all Silk To Solder Mask Clearance rule objects.
`Not Is Rule_ SilkToSolderMaskClearance`
`Is Rule_ SilkToSolderMaskClearance = False`
Returns all objects *except* Silk To Solder Mask Clearance rule objects.
**IsRule_SMDNeckDown**
## Summary
Returns [SMD Neck-Down rule](/documentation/altium-designer/pcb/design-rule-types/smt#smd_neck_down) objects.
## Syntax
`IsRule_SMDNeckDown : Boolean`
## Example Usage
`Is Rule_` `SMDNeckDown`
`Is Rule_ SMDNeckDown = True`
Returns all SMD Neck-Down rule objects.
`Not Is Rule_ SMDNeckDown`
`Is Rule_ SMDNeckDown = False`
Returns all objects *except* SMD Neck-Down rule objects.
**IsRule_SMDToCorner**
## Summary
Returns [SMD To Corner rule](/documentation/altium-designer/pcb/design-rule-types/smt#smd_to_corner) objects.
## Syntax
`IsRule_SMDToCorner : Boolean`
## Example Usage
`Is Rule_ SMDToCorner`
`Is Rule_ SMDToCorner = True`
Returns all SMD To Corner rule objects.
`Not Is Rule_` `SMDToCorner`
`Is Rule_ SMDToCorner = False`
Returns all objects *except* SMD To Corner rule objects.
**IsRule_SMDToPlane**
## Summary
Returns [SMD To Plane rule](/documentation/altium-designer/pcb/design-rule-types/smt#smd_to_plane) objects.
## Syntax
`IsRule_SMDToPlane : Boolean`
## Example Usage
`Is Rule_ SMDToPlane`
`Is Rule_ SMDToPlane = True`
Returns all SMD To Plane rule objects.
`Not Is Rule_ SMDToPlane`
`Is Rule_ SMDToPlane = False`
Returns all objects *except* SMD To Plane rule objects.
**IsRule_SolderMaskExpansion**
## Summary
Returns [Solder Mask Expansion rule](/documentation/altium-designer/pcb/design-rule-types/mask#solder_mask_expansion) objects.
## Syntax
`IsRule_SolderMaskExpansion : Boolean`
## Example Usage
`Is Rule_ Solder MaskExpansion`
`Is Rule_ Solder MaskExpansion = True`
Returns all Solder Mask Expansion rule objects.
`Not Is Rule_ Solder MaskExpansion`
`Is Rule_ Solder MaskExpansion = False`
Returns all objects *except* Solder Mask Expansion rule objects.
**IsRule_SupplyNets**
## Summary
Returns [Supply Nets rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#supply_nets) objects.
## Syntax
`IsRule_SupplyNets : Boolean`
## Example Usage
`Is Rule_ SupplyNets`
`Is Rule_ SupplyNets = True`
Returns all Supply Nets rule objects.
`Not Is Rule_ SupplyNets`
`Is Rule_ SupplyNets = False`
Returns all objects *except* Supply Nets rule objects.
**IsRule_TestPointStyle**
## Summary
Returns [Fabrication Testpoint Style rule](/documentation/altium-designer/pcb/design-rule-types/testpoint#fabrication_and_assembly_testpoint_style) objects.
## Syntax
`IsRule_TestPointStyle : Boolean`
## Example Usage
`Is Rule_ TestPointStyle`
`Is Rule_ TestPointStyle = True`
Returns all Fabrication Testpoint Style rule objects.
`Not Is Rule_ TestPointStyle`
`Is Rule_ TestPointStyle = False`
Returns all objects *except* Fabrication Testpoint Style rule objects.
**IsRule_TestPointUsage**
## Summary
Returns [Fabrication Testpoint Usage rule](/documentation/altium-designer/pcb/design-rule-types/testpoint#fabrication_and_assembly_testpoint_usage) objects.
## Syntax
`IsRule_TestPointUsage : Boolean`
## Example Usage
`Is Rule_ TestPointUsage`
`Is Rule_ TestPointUsage = True`
Returns all Fabrication Testpoint Usage rule objects.
`Not Is Rule_ TestPointUsage`
`Is Rule_ TestPointUsage = False`
Returns all objects *except* Fabrication Testpoint Usage rule objects.
**IsRule_UnconnectedPin**
## Summary
Returns [Un-Connected Pin rule](/documentation/altium-designer/pcb/design-rule-types/electrical#un_connected_pin) objects.
## Syntax
`IsRule_UnconnectedPin : Boolean`
## Example Usage
`Is Rule_` `UnconnectedPin`
`Is Rule_ UnconnectedPin = True`
Returns all Un-Connected Pin rule objects.
`Not Is Rule_` `UnconnectedPin`
`Is Rule_ UnconnectedPin = False`
Returns all objects *except* Un-Connected Pin rule objects.
**IsRule_Undershoot_FallingEdge**
## Summary
Returns [Undershoot - Falling Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#undershoot_falling_edge) objects.
## Syntax
`IsRule_Undershoot_FallingEdge : Boolean`
## Example Usage
`Is Rule_ Undershoot_FallingEdge`
`Is Rule_ Undershoot_FallingEdge = True`
Returns all Undershoot - Falling Edge rule objects.
`Not Is Rule_ Undershoot_FallingEdge`
`Is Rule_ Undershoot_FallingEdge = False`
Returns all objects *except* Undershoot - Falling Edge rule objects.
**IsRule_Undershoot_RisingEdge**
## Summary
Returns [Undershoot - Rising Edge rule](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#undershoot_rising_edge) objects.
## Syntax
`IsRule_Undershoot_RisingEdge : Boolean`
## Example Usage
`Is Rule_ Undershoot_RisingEdge`
`Is Rule_ Undershoot_RisingEdge = True`
Returns all Undershoot - Rising Edge rule objects.
`Not Is Rule_ Undershoot_RisingEdge`
`Is Rule_ Undershoot_RisingEdge = False`
Returns all objects *except* Undershoot - Rising Edge rule objects.
**IsRule_ViasUnderSMD**
## Summary
Returns [Vias Under SMD rule](/documentation/altium-designer/pcb/design-rule-types/high-speed#vias_under_smd) objects.
## Syntax
`IsRule_ViasUnderSMD : Boolean`
## Example Usage
`Is Rule_ ViasUnderSMD`
`Is Rule_ ViasUnderSMD = True`
Returns all Vias Under SMD rule objects.
`Not Is Rule_ ViasUnderSMD`
`Is Rule_ ViasUnderSMD = False`
Returns all objects *except* Vias Under SMD rule objects.
**IsRule_Wirebonding**
## Summary
Returns [Wire Bonding rule](/documentation/altium-designer/pcb/design-rule-types/routing#wire_bonding) objects.
## Syntax
`IsRule_Wirebonding : Boolean`
## Example Usage
`IsRule_Wirebonding`
`IsRule_Wirebonding = True`
Returns all Wire Bonding rule objects.
`Not IsRule_Wirebonding`
`IsRule_Wirebonding = False`
Returns all objects *except* Wire Bonding rule objects.
**IsShieldingVia**
## Summary
Returns all via objects that are members of a via shielding group.
## Syntax
`IsShieldingVia : Boolean/Boolean_String`
## Example Usage
`IsShieldingVia IsShieldingVia = True IsShieldingVia = 'True'`
Returns all via objects that are members of a via shielding group. Polygon (shielding copper) objects are also returned.
`Not IsShieldingVia IsShieldingVia = False IsShieldingVia = 'False'`
Returns all objects *except* via objects that are members of a via shielding group. Polygon (shielding copper) objects are also returned.
**IsSkipVia**
## Summary
Returns skip via objects.
## Syntax
`IsSkipVia : Boolean`
## Example Usage
`IsSkipVia`
`IsSkipVia = True`
Returns all skip via objects.
`Not IsSkipVia`
`IsSkipVia = False`
Returns all objects *except* skip via objects.
**IsSplitPlane**
## Summary
Returns split plane objects.
## Syntax
`IsSplitPlane : Boolean`
## Example Usage
`Is` `SplitPlane`
`Is SplitPlane = True`
Returns all split plane objects.
`Not Is SplitPlane`
`Is SplitPlane = False`
Returns all objects *except* split plane objects.
**IsStackedVia**
## Summary
Returns stacked via objects.
## Syntax
`IsStackedVia : Boolean`
## Example Usage
`IsStackedVia`
`IsStackedVia = True`
Returns all stacked via objects.
`Not IsStackedVia`
`IsStackedVia = False`
Returns all objects *except* stacked via objects.
**IsStitchingVia**
## Summary
Returns all via objects that are members of a via stitching group.
## Syntax
`IsStitchingVia : Boolean/Boolean_String`
## Example Usage
`IsStitchingVia IsStitchingVia = True IsStitchingVia = 'True'`
Returns all via objects that are members of a via stitching group.
`Not IsStitchingVia IsStitchingVia = False IsStitchingVia = 'False'`
Returns all objects *except* via objects that are members of a via stitching group.
**IsStrokeText**
## Summary
Returns all text-based objects that are using a Stroke font to display their text.
## Syntax
`IsStrokeText : Boolean`
## Example Usage
`Is StrokeText`
`Is StrokeText = True`
Returns all text-based objects that are using a Stroke font.
`Not Is StrokeText`
`Is StrokeText = False`
Returns all objects *except* text-based objects that are using a Stroke font.
**IsTeardrop**
## Summary
Returns all teardrop objects. Teardrops are often added to a routed PCB design to create stronger track-to-pad, track-to-via and track-to-track connections. This is valuable when the the design objects are very small, and is particularly valuable for drilled pads and vias, because misalignment between the drill center and the pad/via center can result in the drill hole removing much of the copper connecting the track to the pad/via - known as *drill breakout* . Each teardrop shape is created from a single region object, which can have straight or curved edges.
## Syntax
`IsTeardrop : Boolean/Boolean_String`
## Example Usage
`IsTeardrop IsTeardrop = True IsTeardrop = 'True'`
Returns all teardrop region objects.
`Not IsTeardrop IsTeardrop = False IsTeardrop = 'False'`
Returns all objects *except* teardrop region objects.
**IsText**
## Summary
Returns all text-based objects irrespective of the type of font (Stroke, TrueType, BarCode) being used to display the text.
## Syntax
`IsText : Boolean`
## Example Usage
`Is Text`
`Is Text = True`
Returns all text-based objects.
`Not Is Text`
`Is Text = False`
Returns all objects *except* text-based objects.
**IsThruVia**
## Summary
Returns thru via objects.
## Syntax
`IsThruVia : Boolean`
## Example Usage
`IsThruVia`
`IsThruVia = True`
Returns all thru via objects.
`Not IsThruVia`
`IsThruVia = False`
Returns all objects *except* thru via objects.
**IsTrack**
## Summary
Returns track objects.
## Syntax
`IsTrack : Boolean`
## Example Usage
`Is` `Track`
`Is Track = True`
Returns all track objects.
`Not Is` `Track`
`Is Track = False`
Returns all objects *except* track objects.
**IsTrueTypeText**
## Summary
Returns all text-based objects that are using a TrueType font to display their text.
## Syntax
`IsTrueTypeText : Boolean`
## Example Usage
`Is` `TrueTypeText`
`Is TrueTypeText = True`
Returns all text-based objects that are using a TrueType font.
`Not Is TrueTypeText`
`Is TrueTypeText = False`
Returns all objects *except* text-based objects that are using a TrueType font.
**IsVia**
## Summary
Returns via objects.
## Syntax
`IsVia : Boolean`
## Example Usage
`Is` `Via`
`Is Via = True`
Returns all via objects.
`Not Is` `Via`
`Is Via = False`
Returns all objects *except* via objects.
**IsViolation**
## Summary
Returns all violation objects.
## Syntax
`IsViolation : Boolean`
## Example Usage
`Is Violation`
`Is Violation = True`
Returns all violation objects.
`Not Is` `Violation`
`Is Violation = False`
Returns all objects *except* violation objects.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.