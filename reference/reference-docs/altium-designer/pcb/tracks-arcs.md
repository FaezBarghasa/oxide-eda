# Working with Tracks & Arcs

_Source: https://www.altium.com/documentation/altium-designer/pcb/tracks-arcs_

## Working with Tracks
A Track segment is a straight line of a defined width. Use tracks to define a straight line in the PCB design space. Tracks are placed on a signal layer to form the electrical interconnections, or routing, between component pads. Tracks placed on a non-electrical layer are called Lines, where they are used as general-purpose drawing elements to create component outlines, instructional information, keepout boundaries, etc. Tracks also are used in group design objects, such as dimensions and coordinates.
[![Track objects are used for routing and for general-purpose drawing lines. There are four placed track segments in the image above, and another in the process of being placed.](../../../reference-pics/Pcb_Obj-Track_Track_Example.webp)](../../../reference-pics/Pcb_Obj-Track_Track_Example.webp)
Track objects are used for routing and for general-purpose drawing lines. There are four placed track segments in the image above, and another in the process of being placed.
Although tracks and lines are actually the same object, the difference is how the software behaves during their placement, which is why there are different commands. When a track placement command is run, such as **Interactive Routing** , the software monitors the click location and automatically adopts the net name of an existing object (such as a pad) under the click location. It also monitors and obeys any applicable design rules. When a line placement command is run ( **Place » Line** ), these monitoring behaviors do not occur.
Tracks are available for placement in both PCB editor and the PCB Library editor. Regardless of which command is used (routing/track or line placement), the basic placement behavior is the same. After launching the command, the cursor will change to a crosshair and you will enter track placement mode. Placement is made by performing the following sequence of actions:
1. Click or press Enter to anchor the starting point for the first track segment. If a routing-type placement command is being run and you click to start placement on an existing object, the track will adopt the net name of that object. For routing, the width will be determined by the applicable Routing Width design rule; this can be overridden by certain interactive routing options, which are described in more detail below .
2. Move the cursor to define the track segment then click or press Enter to anchor the end point for this first segment, which is also the starting point for the next connected segment.
3. Continue to position the cursor then click or press Enter to anchor a series of vertex points that define the series of connected track segments.
4. Right-click or press Esc to end the current series of connected track segments.
Additional actions that can be performed during placement include:
Press the * key on the numeric keypad to cycle through the available signal layers. Alternatively, use the Shift+Ctrl+Wheel Roll combination to move through the routing layers; each notch of the mouse wheel will move to the next (or previous) available signal layer.
Press the + and - keys on the numeric keypad to cycle forward and backward through all layers currently visible in the design.
While placing track segments there are five available corner modes, four of which also have corner direction sub-modes. During placement:
Press Shift+Spacebar to cycle through the available corner modes.
Press Spacebar to toggle between the two corner direction sub-modes.
When in either of the arc corner modes, hold the , or . key to shrink or grow the arc. Hold the Shift key as you press to accelerate arc resizing.
Press the 1 shortcut key to toggle between placing one segment per click (shown in the first five images below), or two segments per click (shown in the last image below). In the first mode, the hollow track segment is referred to as the look-ahead segment.
Press the Backspace key to remove the last vertex.
![Press Shift+Spacebar to cycle through the five available corner modes, press Spacebar to toggle the corner direction, press the 1 shortcut to toggle placement between one segment or two segments.](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_45.webp) ![](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_45Arc.webp)
![](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_90.webp) ![](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_90Arc.webp)
![](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_AnyAngle.webp) ![](../../../reference-pics/Pcb_Obj-Track_TrackCornerMode_NoLookAhead.webp)
Press **Shift+Spacebar** to cycle through the five available corner modes, press **Spacebar** to toggle the corner direction, press the **1** shortcut to toggle placement between one segment or two segments.
The graphical method of editing allows you to select a placed track object directly in the design space and change its size, shape or location graphically.
When a track object is selected, the following editing handles are available:
[![A selected Track](../../../reference-pics/Pcb_Obj-Track_TrackSelected_CS.webp)](../../../reference-pics/Pcb_Obj-Track_TrackSelected_CS.webp)
A selected Track
Click and drag A to reposition the end points of the track.
Click and drag B to change the shape of the track.
The PCB editor includes sophisticated algorithms for moving track segments on the board so that the arrangement of the routing can be maintained. This sliding of track segments can be invoked interactively either by clicking to first select the track segment and then clicking and holding when the special cursor appears to slide the segment or by clicking and holding on a track segment and sliding it. Sliding behavior can be configured using the **Dragging** options on the [PCB Editor - Interactive Routing page](/documentation/altium-designer/preferences/pcb-editor#interactive_routing) of the *Preferences* dialog. These options allow you to assign the Move action to a track, which is useful if you want to be able to freely move an individual track segment.
[![Control track sliding behavior with dragging options set at the Preferences level.](../../../reference-pics/PCBEditor_InteractiveRouting_DraggingOptions_AD21.webp)](../../../reference-pics/PCBEditor_InteractiveRouting_DraggingOptions_AD21.webp)
Control track sliding behavior with dragging options set at the Preferences level.
If the `Move` action is assigned through these options, the track segment can be rotated or mirrored during the move.
### Interactive Routing and the Applicable Design Rules
During Interactive Routing, the default behavior is for the software to ensure the track segments are placed in accordance with the applicable Electrical and Routing design rules. That means the software will not allow a new track segment to be placed that violates an existing track segment that belongs to a different net; instead, it will clip the track segment to meet the design rules. This interactive routing behavior is known as the **Routing Conflict Resolution** mode. The default mode is **Stop at First Obstacle** (the current mode is displayed on the Status bar). Press **Shift+R** to cycle through the available modes.
The term *applicable design rules* means all the rules that apply to the object being placed. The design rules engine works on a system where you scope exactly to which objects you want each rule to apply. During placement, the design rules engine is queried to determine the highest priority rule that applies in the current placement situation. Rules that apply during Interactive Routing include:
Electrical Clearance
Routing Width
Routing Via Style
The animation below demonstrates routing in action. The net GND is being routed in accordance with a defined and applicable Routing Width design rule. Note that when the cursor is moved over the via associated to the +12V net, the route is automatically being clipped to ensure the applicable [Electrical Clearance Constraint](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance) design rule is being met.
![The applicable routing width and clearance design rules are automatically obeyed during interactive routing.](../../../reference-pics/RoutingExample_CS_static.webp)
The applicable routing width and clearance design rules are automatically obeyed during interactive routing.
### How the Routing Width is Determined
Unless the rules engine is disabled, the overriding behavior of the software is to always ensure that the routing width is within the range allowed by the applicable Routing Width design rule. A common approach is to allow a range of widths to be used for a net to give you flexibility in fitting in the route while satisfying the current carrying requirements of that net. Supporting this, the Routing Width design rule has **Min** , **Preferred** and **Max** settings in the [PCB Rules and Constraints Editor](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#defining_and_managing_design_rules) that can be configured to allow a range of widths or can be set the same to require a specific width. The width can also be configured as an Impedance and can also have a different range specified for each signal layer.
[![The default Routing Width design rule is applied to all nets for a new PCB.](../../../reference-pics/PCBRulesandConstraintsEditor_Width_AD21.webp)](../../../reference-pics/PCBRulesandConstraintsEditor_Width_AD21.webp)
The default Routing Width design rule is applied to all nets for a new PCB.
As the designer, you have a number of options that can help select the most appropriate routing width when you begin routing. These are configured on the [PCB Editor — Interactive Routing](/documentation/altium-designer/preferences/pcb-editor#interactive_routing) page of the *Preferences* dialog, as shown below.
[![The Interactive Routing Width Sources options determine what size is used when you start a route.](../../../reference-pics/PCBEditor_InteractiveRouting_WidthSources_AD21.webp)](../../../reference-pics/PCBEditor_InteractiveRouting_WidthSources_AD21.webp)
The **Interactive Routing Width Sources** options determine what size is used when you start a route.
Note the **Track Width Mode** is set to `Rule Preferred` in the image. This denotes that when the route commences on an existing net object, such as a pad, this is the width that will be used. However, if the route commences on an existing track, then the **Pickup Track Width From Existing Routes** option will override the **Track Width Mode** and set the new width to match the existing width.
As the designer, you can also press the **Shift+W** shortcut while routing to access a dialog where a different width can be selected, or you can press **Tab** to open the *Properties panel* and type in a new **Width** value. The value chosen or entered must lie between the **Min** and **Max** settings defined in the applicable rule. If not, it is automatically clipped back to the nearest of these.
### Interactive Routing Shortcuts
While you are routing, there are a number of shortcuts that are available. For example, you can press **Shift+R** to cycle through the available conflict resolution modes, or press **Backspace** to delete the last placed vertex (corner). To display a list of shortcuts while you are routing, press **Shift+F1** . A menu of available interactive shortcuts is displayed; select the required shortcut or press **Esc** to close the menu and use the shortcut key sequence.
![During interactive routing, press Shift+F1 to display a menu of available interactive shortcuts](../../../reference-pics/IR_Shortcut_Menu_AD21.webp)
During interactive routing, press **Shift+F1** to display a menu of available interactive shortcuts
### Moving a Track
The **Edit » Move** sub-menu and the movement command menu in the **Active Bar** includes a number of commands that can be used to change the position or the shape of a track.
![](../../../reference-pics/PCB_MoveCommands_Tracks_AD23_0.webp)
#### Re-Route
This command enables you to manually reroute existing track on the board. After launching the command, the cursor will change to a cross-hair and you will be prompted to choose a track. Position the cursor over the required track then click or press **Enter** . The functionality of this feature depends on whether or not the **Preserve Angle When Dragging** option is enabled on the [PCB Editor - Interactive Routing page](/documentation/altium-designer/preferences/pcb-editor#interactive_routing) of the *Preferences* dialog:
Preserve Angle Dragging enabled - the track will be broken with a new segment added to maintain the orthogonal/diagonal connections. Move the cursor to slide this segment as required then click to effect placement. Right-click or press Esc at this point otherwise that new segment will be broken with a further segment. Use the Shift+R keyboard shortcut to cycle through options that control how obstacles should be handled during dragging ( Ignore Obstacles , Avoid Obstacles , or Avoid Obstacles (Snap Grid) ). If one of the Avoid Obstacles modes is enabled, the rules will be obeyed during dragging preventing you from dragging a segment into violation.
Preserve Angle Dragging disabled - both ends of the track segment will be anchored and you can now lay new segments of track between the two. Click or press Enter to place a new segment of track. Continue placing new track segments for the reroute or right-click or press Esc to stop.
Continue rerouting further tracks or right-click or press **Esc** to exit.
If Preserve Angle Dragging is enabled, you can effectively disable it temporarily by holding the Alt key before clicking on the target track segment. Continue to hold the Alt key while progressively clicking to reroute.
When rerouting track using this command and with Preserve Angle Dragging disabled, it is advisable to start the reroute from the left end of the chosen track segment and work towards the right end.
Similar re-routing functionality can be achieved by selecting a track segment then clicking-and-dragging its center vertex. Then subsequent clicking-and-dragging on resulting segment's center vertices along the original track from one end to the other.
#### Break Track
This command enables you to create a vertex (or break) in a track segment. After launching the command, the cursor will change to a crosshair and you will be prompted to select a track. Position the cursor over the required track segment at the specific point along the segment where you want to insert a break then click or press **Enter** . A vertex is inserted, effectively breaking the original segment into two.
Move the vertex to the required position then click or press **Enter** to place. The attached track segments behave according to the setting of the **Preserve Angle When Dragging** option on the [PCB Editor - Interactive Routing page](/documentation/altium-designer/preferences/pcb-editor#interactive_routing) of the *Preferences* dialog:
Preserve Angle When Dragging enabled - the angles to adjacent track segments are preserved, maintaining the routing style.
Preserve Angle When Dragging disabled - the two individual track segments will rubber band to accommodate the move without maintaining the existing routing style.
Continue breaking more track segment or right-click or press **Esc** to exit.
You also can break a track segment at the current cursor position by using the
Shift+Ctrl+Click&Hold
keyboard shortcut.
#### Drag Track End
This command enables you to manually reposition or drag the end of a routed track segment. After launching the command, the cursor will change to a cross-hair and you will be prompted to select an object. Position the cursor over a track then click or press **Enter** . The cursor will jump to the end of the track segment that it is nearest to and the track end will be attached to the cursor. Move the end of the track to the desired position then click or press **Enter** to effect placement.
If the end of the chosen track segment is a vertex point to which no other track segments are connected, move the vertex to the required position.
If the end of the chosen track segment is a vertex point to which two track segments are connected, the attached track segments will rubber-band as the vertex is moved.
If the end of the track segment is connected to a component pad, moving the end will disassociate it from the pad. After the end is repositioned, a logical connection line will be shown from the track end to the pad provided the Smart Track Ends option is enabled on the PCB Editor – General page of the Preferences dialog.
If the end of the track segment is connected to a free pad, the pad will become attached to the cursor ready for repositioning. All track connected to the pad will rubber-band accordingly.
If the end of the track segment is connected to a via, the via will become attached to the cursor ready for repositioning. All track connected to the via will rubber-band accordingly.
Continue dragging further track ends or right-click or press **Esc** to exit.
This command is overridden if the Preserve Angle When Dragging option is enabled on the PCB Editor - Interactive Routing page of the Preferences dialog.
This feature also can be invoked by selecting the required track first then clicking and dragging the required end vertex.
#### Move / Resize Tracks
This command is used to move the end-points of multiple selected track segments, effectively resizing the segments. After launching the command, the cursor will change to a cross-hair and you will be prompted to choose a track end-point. To move/resize the tracks:
1. Position the cursor on the end-point of one of the segments in the selection then click or press Enter .
2. Move the cursor; all of the track segments in the selection will resize dynamically while maintaining original distances and angles between each other. The other end of each segment will rubber-band to maintain its existing connection/location.
3. Once the segments are in the desired location, click or press Enter to effect placement and exit movement mode.
4. To cancel out of the operation, right-click or press Esc .
While moving the segments around, the following additional controls are available:
Press the Tab key to cycle the cursor between the end-point of each track segment in the selection.
Hold the Alt key while moving to constrain movement in a particular direction dependent on initial direction moved. Horizontal, vertical and 45 degree angle directions are possible.
Press the Spacebar twice to quickly make all end-points of the track segments in-line with each other in either the horizontal or vertical planes. Press the Spacebar twice quickly again to return to the previous sizing.
This command also can be used to move the end-point of a single, un-selected track segment. Note that only the
Alt
key additional control can be used in this case.
### Slicing Tracks
The Track Slicer tool provides an easy mechanism for cutting one or more track segments into two and can slice tracks on the current signal layer or all visible signal layers. To access the tool, choose the **Edit » Slice Tracks** command from the main menus.
After launching the command, the cursor will change to a cross-hair and you will be prompted to choose a starting location for the slice. In addition, filtering is applied to only show track objects within the workspace. This will either be all track across all visible signals layers or only track on the current signal layer, depending on the active setup of the Track Slicer. To slice one or more tracks:
1. Position the cursor then click or press Enter to anchor the starting point for the slice.
2. Move the cursor across the point of the track, or tracks, where you want to slice - the path of the slicer is shown by a line with the prospective cut(s) visually depicted.
3. Click or press Enter to anchor the end point of the slicer's track.
4. Continue slicing further track segments, or right-click or press Esc to exit slice mode.
Additional actions that can be performed - after the initial anchor point for the slice has been chosen, and while moving the 'slicing line' - are:
Press the B key to cycle between cutting track on the current signal layer only, or track on all visible signal layers.
Press the Spacebar to switch the cutting angle between 45 Degree increments or Any Angle.
Press the N key to cycle the slicer blade side between Left, Right and Middle.
Press the / key to select all sliced tracks.
Press the " , " key to select sliced tracks to the left of the slicer.
Press the " . " key to select sliced tracks to the right of the slicer.
Press the M key to not have any sliced tracks selected.
Press the **Tab** key to access the *Slicer Properties* dialog, from where properties for the Track Slicer can be changed on-the-fly. ![The Slicer Properties dialog](../../../reference-pics/Slicer_Properties_AD18.webp)
The *Slicer Properties* dialog
A track segment is sliced such that the extents of the blade pass through what will become the centers of the hotspots of the resulting two segment ends.
You can freely define the width of the slicing blade through the Slicer Properties dialog. Alternatively, you can constrain the width of the blade based on the current Snap grid. If the value for the Blade Width is not a multiple of the Snap grid, it will be clipped so that it is on-grid. The resulting width is known as the Gridded Width . If this option is disabled AND the Blade Width is not a multiple of the current Snap grid, one or both of the resulting track segment ends may reside off-grid. If the Blade Side is set to Left or Right , the track end at the extent of the blade will be located off-grid (the track end along the starting location axis will remain on-grid). If the Blade Side is set to Both , then both track ends will reside off-grid.
The Blade Side option controls how the slice is made, in relation to the axis determined from the chosen starting location for the slice. In the design space, the axis determined by the chosen starting location appears as a solid line, while the extent of the blade appears as a dashed line. The following options are available:
 
 
L
e
f
t
 
-
 
t
h
e
 
s
l
i
c
e
 
w
i
l
l
 
b
e
 
m
a
d
e
 
t
o
 
t
h
e
 
l
e
f
t
 
o
f
 
t
h
e
 
s
t
a
r
t
i
n
g
 
l
o
c
a
t
i
o
n
 
a
x
i
s
.
 
T
h
e
 
s
l
i
c
e
 
d
i
s
t
a
n
c
e
 
w
i
l
l
 
b
e
 
e
q
u
a
l
 
t
o
 
t
h
e
 
f
u
l
l
 
B
l
a
d
e
 
W
i
d
t
h
 
,
 
o
r
 
G
r
i
d
d
e
d
 
W
i
d
t
h
 
,
 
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
.
 
 
R
i
g
h
t
 
-
 
t
h
e
 
s
l
i
c
e
 
w
i
l
l
 
b
e
 
m
a
d
e
 
t
o
 
t
h
e
 
r
i
g
h
t
 
o
f
 
t
h
e
 
s
t
a
r
t
i
n
g
 
l
o
c
a
t
i
o
n
 
a
x
i
s
.
 
T
h
e
 
s
l
i
c
e
 
d
i
s
t
a
n
c
e
 
w
i
l
l
 
b
e
 
e
q
u
a
l
 
t
o
 
t
h
e
 
f
u
l
l
 
B
l
a
d
e
 
W
i
d
t
h
 
,
 
o
r
 
G
r
i
d
d
e
d
 
W
i
d
t
h
 
,
 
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
.
 
 
B
o
t
h
 
-
 
t
h
e
 
s
l
i
c
e
 
w
i
l
l
 
b
e
 
m
a
d
e
 
e
q
u
a
l
l
y
 
t
o
 
t
h
e
 
l
e
f
t
 
a
n
d
 
r
i
g
h
t
 
o
f
 
t
h
e
 
s
t
a
r
t
i
n
g
 
l
o
c
a
t
i
o
n
 
a
x
i
s
.
 
T
h
e
 
s
l
i
c
e
 
d
i
s
t
a
n
c
e
 
o
n
 
e
a
c
h
 
s
i
d
e
 
w
i
l
l
 
b
e
 
e
q
u
a
l
 
t
o
 
h
a
l
f
 
t
h
e
 
f
u
l
l
 
B
l
a
d
e
 
W
i
d
t
h
 
,
 
o
r
 
h
a
l
f
 
t
h
e
 
G
r
i
d
d
e
d
 
W
i
d
t
h
 
,
 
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
.
Enable the Cut Current Layer Only option to only slice through track segments on the current layer only. Disable this option to slice through track segments on all visible layers, where those segments fall within the 'path' of the Track Slicer.
The extent of masking when filtering is applied to the workspace can be manually adjusted using the Dimmed Objects slider bar located in the Mask and Dim Settings section on the View Options tab of the View Configuration panel . Clear filtering by using the Shift+C keyboard shortcut.
### Converting Tracks to Chamfered Path
The chamfering of 90 degree routing corners is a technique used to reduce reflections caused by the corner in a microwave frequency route. Arcs can be used but should have a radius of at least 3x the route width. Chamfering (also called mitering) is an alternative where the outer point of the corner is sliced off. Because Altium Designer's track objects have rounded ends, they cannot be used to create a chamfered corner. To create the chamfered corner, the selected track segments are replaced with region objects.
Select all the track segments to be chamfered and then select the **Tools » Convert » Convert Selected Tracks to Chamfered Path** command from the main menus. The *Convert Tracks to Chamfered Path* dialog will open. Use this dialog to configure the chamfer then click **OK** . Each selected track segment pair (with offending 90 degree angles) will be replaced with chamfered cornering and the original track segments in each pairing will be converted to a single solid (copper) region object.
![Selected tracks will be chamfered by the specified amount at each right-angle corner.](../../../reference-pics/Convert_Tracks_to_Chamfered_Path_AD181.webp)
Selected tracks will be chamfered by the specified amount at each right-angle corner.
Use the following options in the dialog to configure the chamfer:
Chamfer - amount of the outside corner that is to be sliced off, or chamfered, as a percentage of the existing diagonal corner distance.
Inside Chamfer - amount of material to be added to the inside corner as a percentage of the existing diagonal corner distance.
**How big should the Chamfer be?**
The percentage mitre is the cut-away fraction of the diagonal between the inner and outer corners of the un-mitred bend.
![](../../../reference-pics/Microstrip-bend.webp)
The optimum mitre for a wide range of microstrip geometries has been determined experimentally by Douville and James. They find that a good fit for the optimum percentage mitre is given by
![](../../../reference-pics/Formula1.webp)
Subject to ![](../../../reference-pics/Formula2.webp) and with the substrate dielectric constant ![](../../../reference-pics/Formula3.webp) .
This formula is entirely independent of ![](../../../reference-pics/Formula4.webp) . The actual range of parameters for which Douville and James present evidence is ![](../../../reference-pics/Formula5.webp) and ![](../../../reference-pics/Formula6.webp) . They report a VSWR of better than 1.1 (i.e. a return better than −26 dB) for any percentage mitre within 4% (of the original ![](../../../reference-pics/Formula7.webp) ) of that given by the formula. At the minimum ![](../../../reference-pics/Formula8.webp) of 0.25, the percentage mitre is 98.4%, so that the strip is very nearly cut through.
The process of chamfering converts multiple track segments into a single region object. This is a one-way process; once the tracks have been converted to a region, they cannot be converted back. For this reason chamfering should only be performed once all routing is complete. If you are unsure, save off a copy of the board before chamfering.
**Track Properties**
[![The Track mode of the Properties panel.](../../../reference-pics/Pnl_Properties_PCB_Track_AD22_8.webp)](../../../reference-pics/Pnl_Properties_PCB_Track_AD22_8.webp)
The **Track** mode of the *Properties* panel.
## Net Information
This region provides information about the net that the track belongs to, as well as the differential pair and/or xSignal if that net is a member. Class information is shown where appropriate. **Delay** , **Length** , **Max Current** , and **Resistance** values are also provided.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Location
The
icon to the right of this region must be displayed as
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
–
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
t
r
a
c
k
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
s
i
g
n
 
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
t
r
a
c
k
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
–
 
t
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
t
r
a
c
k
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
t
r
a
c
k
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
## Properties
Component – this field is shown in the PCB editor only when the selected Track is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable Component link to open the Component mode of the Properties panel for the parent component.
Net – use to choose a net for the track. All nets for the active board design will be listed in the drop-down list. Note that if object placement commences at the same location as an existing object that is already connected to a net, then the Net property of the new object is automatically assigned to that net. Select No Net to specify that the track is not connected to any net. The Net property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the Assign Net icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space - the net of that object will be assigned to selected track(s).
Layer – use the drop-down to select the layer on which the track is located.
Width – displays the current width of the track. Edit this field to change the track width within the range 0.001mil to 10000mil.
Start (X/Y) – displays the current X/Y coordinate of the track start point relative to the current origin.
End (X/Y) – displays the current X/Y coordinate of the track end point relative to the current origin.
**Length** – displays the current length of the track. Edit this field to change the track length within the range 0.001mil to 10000mil. Values can be defined in either mm or mil units. When entering a value in units other than the current units, add the mm or mil suffix to the value.
## Paste Mask Expansion
Rule/Manual – select the desired paste mask expansion configuration. Select Rule to have the paste mask expansion for the track follow the defined value in the applicable Paste Mask Expansion design rule. Select Manual to override the applicable design rule and specify the paste mask expansion value for the track. You can then enable and enter the desired measurement.
To define or alter the value in the applicable Paste Mask Expansion design rule, visit the
PCB Rules and Constraints Editor page
.
## Solder Mask Expansion
Rule/Manual – select the desired solder mask expansion configuration. Select Rule to have the solder mask expansion for the track follow the defined value in the applicable Solder Mask Expansion design rule. Select Manual to override the applicable design rule and specify the solder mask expansion value for the track. You can then enable and enter the desired measurement.
To define or alter the value in the applicable Solder Mask Expansion design rule, visit the
PCB Rules and Constraints Editor page
.
## Working with Arcs
An arc is a primitive design object. It is essentially a circular track segment that can be placed on any layer. Arcs can have a variety of uses in PCB layout. For example, they can be used when defining component outlines on the overlay layers, or on a mechanical layer to indicate the board outline, edges of cutouts, and so on. They also can be used to produce curved paths while interactively routing. Arcs can be open or closed to create a circle (often referred to as a full circle arc).
![Two placed Arcs; on the left is a Full Circle Arc, on the right is an Arc selected for editing.](../../../reference-pics/Pcb_Obj_Arc.webp)
Two placed Arcs; on the left is a Full Circle Arc, on the right is an Arc selected for editing.
Arcs are available for placement in both PCB and PCB Library Editors. There are four arc placement modes available (Center, Edge, Any Angle, and Full Circle). The way in which an arc is placed depends on the particular method of placement that you have chosen to invoke:
*Place arc by center* – this method enables you to place an arc object using the arc center as the starting point. After launching the command, the cursor will change to a cross-hair and you will enter arc placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
C
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
c
e
n
t
e
r
 
p
o
i
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
2
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
a
d
j
u
s
t
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
a
r
c
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
s
e
t
 
i
t
.
 
 
3
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
a
d
j
u
s
t
 
t
h
e
 
s
t
a
r
t
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
i
t
.
 
 
4
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
a
r
c
'
s
 
e
n
d
 
p
o
i
n
t
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
i
t
 
a
n
d
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
5
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
r
i
g
h
t
-
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
s
c
 
t
o
 
e
x
i
t
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
.
*Place arc by edge* – this method enables you to place an arc object using the edge of the arc as the starting point. The arc angle is fixed at 90°. After launching the command, the cursor will change to a cross-hair and you will enter arc placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
C
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
s
t
a
r
t
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
a
r
c
'
s
 
e
n
d
 
p
o
i
n
t
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
i
t
 
a
n
d
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
r
i
g
h
t
-
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
s
c
 
t
o
 
e
x
i
t
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
.
*Place arc by edge (any angle)* – this method enables you to place an arc object using the edge of the arc as the starting point. The angle of the arc can be any value. After launching the command, the cursor will change to a cross-hair and you will enter arc placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
C
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
s
t
a
r
t
 
p
o
i
n
t
 
f
o
r
 
t
h
e
 
a
r
c
.
 
 
2
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
a
d
j
u
s
t
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
a
r
c
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
c
e
n
t
e
r
 
p
o
i
n
t
.
 
 
3
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
a
r
c
'
s
 
e
n
d
 
p
o
i
n
t
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
i
t
 
a
n
d
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
4
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
r
i
g
h
t
-
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
s
c
 
t
o
 
e
x
i
t
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
.
*Place full circle arc* – this method enables you to place a 360° (full circle) arc. After launching the command, the cursor will change to a crosshair and you will enter arc placement mode. Placement is made by performing the following sequence of actions:
 
 
1
.
 
C
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
a
n
c
h
o
r
 
t
h
e
 
c
e
n
t
e
r
 
p
o
i
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
2
.
 
M
o
v
e
 
t
h
e
 
c
u
r
s
o
r
 
t
o
 
a
d
j
u
s
t
 
t
h
e
 
r
a
d
i
u
s
 
o
f
 
t
h
e
 
a
r
c
 
t
h
e
n
 
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
n
t
e
r
 
t
o
 
s
e
t
 
i
t
 
a
n
d
 
c
o
m
p
l
e
t
e
 
p
l
a
c
e
m
e
n
t
 
o
f
 
t
h
e
 
a
r
c
.
 
 
3
.
 
C
o
n
t
i
n
u
e
 
p
l
a
c
i
n
g
 
f
u
r
t
h
e
r
 
a
r
c
s
 
o
r
 
r
i
g
h
t
-
c
l
i
c
k
 
o
r
 
p
r
e
s
s
 
E
s
c
 
t
o
 
e
x
i
t
 
p
l
a
c
e
m
e
n
t
 
m
o
d
e
.
Additional actions that can be performed during placement are:
For all methods (excluding full circle arcs), press the Spacebar before defining the arc's end point to render the arc in the opposite direction.
Press the L key to flip the arc to the other side of the board – note that this is only possible prior to anchoring the arc's start/center point.
Press the + and - keys (on the numeric keypad) or use the Shift+Ctrl+Wheelroll shortcuts to cycle forward and backward through all visible layers in the design to change placement layer quickly.
The graphical method of editing allows you to select a placed arc object directly in the design space and graphically change its size, shape or location.
When an arc object is selected, the following editing handles are available:
![A selected Arc](../../../reference-pics/PCB_Obj_Arc_Edit.webp)
A selected Arc
Click and drag A to adjust the radius.
Click and drag B to adjust the end points (start and end angles).
Click anywhere on the arc away from editing handles then drag to reposition it. Alternatively, click and drag on the arc center-point. While dragging, the arc can be rotated or mirrored:
 
 
P
r
e
s
s
 
t
h
e
 
S
p
a
c
e
b
a
r
 
t
o
 
r
o
t
a
t
e
 
t
h
e
 
a
r
c
 
c
o
u
n
t
e
r
c
l
o
c
k
w
i
s
e
 
o
r
 
S
h
i
f
t
+
S
p
a
c
e
b
a
r
 
f
o
r
 
c
l
o
c
k
w
i
s
e
 
r
o
t
a
t
i
o
n
.
 
R
o
t
a
t
i
o
n
 
i
s
 
i
n
 
a
c
c
o
r
d
a
n
c
e
 
w
i
t
h
 
t
h
e
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
R
o
t
a
t
i
o
n
 
S
t
e
p
 
,
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
P
C
B
 
E
d
i
t
o
r
 
–
 
G
e
n
e
r
a
l
 
p
a
g
e
 
o
f
 
t
h
e
 
P
r
e
f
e
r
e
n
c
e
s
 
d
i
a
l
o
g
.
 
 
P
r
e
s
s
 
t
h
e
 
X
 
o
r
 
Y
 
k
e
y
s
 
t
o
 
m
i
r
r
o
r
 
t
h
e
 
a
r
c
 
a
l
o
n
g
 
t
h
e
 
X
-
a
x
i
s
 
o
r
 
Y
-
a
x
i
s
.
**Arc Properties**
[![The Arc mode of the Properties.](../../../reference-pics/Pnl_Properties_PCB_Arc_AD22_8.webp)](../../../reference-pics/Pnl_Properties_PCB_Arc_AD22_8.webp)
The **Arc** mode of the *Properties* .
## Net Information
This region provides information about the net that the arc belongs to, as well as the differential pair and/or xSignal if that net is a member. Class information is shown where appropriate. **Delay** , **Length** , **Max Current** , and **Resistance** values are also provided.
Refer to the [PCB Placement & Editing Techniques](/documentation/altium-designer/pcb/placement-editing-techniques#net_information) page to learn more about net information.
## Location
The
![](../../../reference-pics/Lockbutton_AD20.webp)
icon to the right of this region must be displayed as
![](../../../reference-pics/Unlockbutton_AD20.webp)
(unlocked) in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
a
r
c
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
a
r
c
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
o
b
j
e
c
t
s
 
a
r
e
 
s
e
l
e
c
t
e
d
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
t
h
i
s
 
f
i
e
l
d
 
s
h
o
w
s
 
t
h
e
 
c
u
r
r
e
n
t
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
c
e
n
t
e
r
 
o
f
 
t
h
e
 
a
r
c
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
h
e
 
v
a
l
u
e
 
i
n
 
t
h
e
 
f
i
e
l
d
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
a
r
c
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
;
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
D
e
f
a
u
l
t
 
u
n
i
t
s
 
(
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
)
 
a
r
e
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
t
h
e
 
U
n
i
t
s
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
O
t
h
e
r
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
P
r
o
p
e
r
t
i
e
s
 
p
a
n
e
l
 
i
n
 
B
o
a
r
d
 
m
o
d
e
 
(
a
c
c
e
s
s
e
d
 
w
h
e
n
 
n
o
 
o
b
j
e
c
t
s
 
a
r
e
 
s
e
l
e
c
t
e
d
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
)
 
a
n
d
 
a
r
e
 
u
s
e
d
 
i
f
 
t
h
e
 
u
n
i
t
 
i
s
 
n
o
t
 
s
p
e
c
i
f
i
e
d
.
## Properties
Component – this field is shown in the PCB editor only when the selected Arc is a constituent part of a PCB Component and displays the designator of the parent PCB component. Select the clickable Component link to open the Component mode of the Properties panel for the parent component.
Net – use to choose a net for the arc. All nets for the active board design will be listed in the drop-down list. Note that if object placement commences at the same location as an existing object that is already connected to a net, then the Net property of the new object is automatically assigned to that net. Select No Net to specify that the arc is not connected to any net. The Net property of a primitive is used by the Design Rule Checker to determine if a PCB object is legally placed. Alternatively, you can click on the Assign Net icon ( ![](../../../reference-pics/Icon_Assign_Net_AD21.webp) ) to choose an object in the design space - the net of that object will be assigned to selected arc(s).
Layer - this field displays the layer to which the arc is currently assigned. Arcs can be assigned to any available layer. To change the assigned layer, click the field and select a layer from the drop-down list.
Width - this field displays the width of the arc line. Enter a different value for the width if required.
Radius - this field displays the radius of the arc measured from the center point to the center of the arc line. Enter a different value for the radius if required.
Start Angle - this field displays the start angle of the arc measured from the X-axis in the first quadrant (plane geometry). Enter a different value for the start angle if required.
End Angle - this field displays the end angle of the arc. Enter a different value for the end angle if required.
Propagation Delay - this field displays the time it takes for a signal to propagate along that route.
## Paste Mask Expansion
Rule - select to have the paste mask expansion for the arc follow the defined value in the applicable Paste Mask Expansion design rule. The associated expansion value will be disabled if this option is chosen.
Manual - select to override the applicable design rule and specify the paste mask expansion value for the arc in the field below.
## Solder Mask Expansion
Rule - select the checkbox to have the solder mask expansion for the arc follow the defined value in the applicable Solder Mask Expansion design rule. The associated expansion value will be disabled if this option is chosen.
Manual - select the checkbox to override the applicable design rule and specify the solder mask expansion value for the arc in the field below.
## Outlining Selected Objects with Tracks and Arcs
The **Tools » Outline Selected Objects** command from the main menus can be used to place an outline of tracks and arcs around selected free primitives in the design. This feature can be particularly useful if you want to electrically isolate critical nets by tying the outline to a ground source. After launching the command, the objects will be outlined with tracks and/or arcs. The outline tracks/arcs are placed with a width of 8mil and the **Net** property set to `No Net` .
Clearance, Width and Short-Circuit design rules for the design are observed, so clearance violations will be flagged by the Design Rule Checker.
## Working with Rectangles
A rectangle can be placed on any layer. Rectangles of varying sizes can be combined to cover irregularly shaped areas and can also be combined with track or arc segments.
Rectangles also can be placed on non-electrical layers. For example, place a rectangle on the Keep-Out layer to designate a 'no-go' area for auto-routing. Place a rectangle on a Power Plane, Solder Mask, or Paste Mask layer to create a void on that layer.
![A placed Rectangle](../../../reference-pics/PlacedRectangle_PCB_AD23.webp)
A placed Rectangle
Rectangles are available for placement in both the PCB and PCB library editors in the following ways:
PCB Editor - the following methods of access are available:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
R
e
c
t
a
n
g
l
e
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
R
e
c
t
a
n
g
l
e
 
b
u
t
t
o
n
 
(
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
2
2
9
5
/
R
e
c
t
a
n
g
l
e
_
A
c
t
i
v
e
B
a
r
_
P
C
B
.
w
e
b
p
)
 
)
 
i
n
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
f
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
 
 
R
i
g
h
t
-
c
l
i
c
k
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
 
t
h
e
n
 
c
l
i
c
k
 
P
l
a
c
e
 
»
 
R
e
c
t
a
n
g
l
e
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
PCB Library Editor - the following methods of access are available:
 
 
C
h
o
o
s
e
 
P
l
a
c
e
 
»
 
R
e
c
t
a
n
g
l
e
 
f
r
o
m
 
t
h
e
 
m
a
i
n
 
m
e
n
u
s
.
 
 
C
l
i
c
k
 
t
h
e
 
R
e
c
t
a
n
g
l
e
 
b
u
t
t
o
n
 
(
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
2
2
9
5
/
R
e
c
t
a
n
g
l
e
_
A
c
t
i
v
e
B
a
r
_
P
C
B
.
w
e
b
p
)
 
)
 
i
n
 
t
h
e
 
d
r
o
p
-
d
o
w
n
 
o
n
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
l
o
c
a
t
e
d
 
a
t
 
t
h
e
 
t
o
p
 
o
f
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
.
 
(
C
l
i
c
k
 
a
n
d
 
h
o
l
d
 
a
n
 
A
c
t
i
v
e
 
B
a
r
 
b
u
t
t
o
n
 
t
o
 
a
c
c
e
s
s
 
o
t
h
e
r
 
r
e
l
a
t
e
d
 
c
o
m
m
a
n
d
s
.
 
O
n
c
e
 
a
 
c
o
m
m
a
n
d
 
h
a
s
 
b
e
e
n
 
u
s
e
d
,
 
i
t
 
w
i
l
l
 
b
e
c
o
m
e
 
t
h
e
 
t
o
p
m
o
s
t
 
i
t
e
m
 
o
n
 
t
h
a
t
 
s
e
c
t
i
o
n
 
o
f
 
t
h
e
 
A
c
t
i
v
e
 
B
a
r
 
.
)
 
 
R
i
g
h
t
-
c
l
i
c
k
 
i
n
 
t
h
e
 
d
e
s
i
g
n
 
s
p
a
c
e
 
t
h
e
n
 
s
e
l
e
c
t
 
P
l
a
c
e
 
»
 
R
e
c
t
a
n
g
l
e
 
f
r
o
m
 
t
h
e
 
c
o
n
t
e
x
t
 
m
e
n
u
.
After launching the command, the cursor will change to a cross-hair and you will enter rectangle placement mode. Placement is made by performing the following sequence of actions:
1. Click or press Enter to anchor the first corner of the rectangle.
2. Move the cursor to adjust the size of the rectangle then click or press Enter to anchor the diagonally-opposite corner and complete placement of the rectangle.
3. Continue placing further rectangles or right-click or press Esc to exit placement mode.
Additional actions that can be performed during placement are:
Press the Tab key to pause the placement and access the Rectangle mode of the Properties panel in which its properties can be changed on the fly. Click the design space pause button overlay ( ![](../../../reference-pics/Pause_While_Placing_Button_AD18.webp) ) to resume placement.
Press the Spacebar to cycle through the various corner modes. Select Rectangle for straight corners, Fillet for rounded corners, or Chamfer for sloped/angled corners.
Press the + and - keys (on the numeric keypad) to cycle forward and backward through all visible layers in the design to change the placement layer quickly.
Press and hold the Alt key to constrain the direction of movement to the horizontal or vertical axis depending on the initial direction of movement.
While attributes can be modified during placement (
Tab
to open the
Properties
panel), keep in mind that these will become the default settings for further placement unless the
Permanent
option on the
PCB Editor – Defaults
page of the
Preferences
dialog is enabled. When this option is enabled, changes made will affect only the object being placed and subsequent objects placed during the same placement session.
The graphical method of editing allows you to select a placed rectangle object directly in the design space and change its size, shape, or location graphically.
When a rectangle object is selected, the following editing handles are available.
![A selected rectangle](../../../reference-pics/Rectangle_PCB_Selected_AD23.webp) A selected rectangle
Click and drag the corners ( A ) to resize the rectangle in the vertical and horizontal directions simultaneously.
Click and drag the centers of the sides ( B ) to resize the rectangle in the vertical and horizontal directions separately.
Click anywhere on the rectangle away from editing handles and drag to reposition it. While dragging, the rectangle can be rotated or mirrored:
 
 
P
r
e
s
s
 
t
h
e
 
S
p
a
c
e
b
a
r
 
t
o
 
r
o
t
a
t
e
 
t
h
e
 
r
e
c
t
a
n
g
l
e
 
c
o
u
n
t
e
r
c
l
o
c
k
w
i
s
e
 
o
r
 
S
h
i
f
t
+
S
p
a
c
e
b
a
r
 
f
o
r
 
c
l
o
c
k
w
i
s
e
 
r
o
t
a
t
i
o
n
.
 
R
o
t
a
t
i
o
n
 
i
s
 
i
n
 
a
c
c
o
r
d
a
n
c
e
 
w
i
t
h
 
t
h
e
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
R
o
t
a
t
i
o
n
 
S
t
e
p
 
d
e
f
i
n
e
d
 
o
n
 
t
h
e
 
P
C
B
 
E
d
i
t
o
r
 
–
 
G
e
n
e
r
a
l
 
p
a
g
e
 
o
f
 
t
h
e
 
P
r
e
f
e
r
e
n
c
e
s
 
d
i
a
l
o
g
.
 
 
P
r
e
s
s
 
t
h
e
 
X
 
o
r
 
Y
 
k
e
y
s
 
t
o
 
m
i
r
r
o
r
 
t
h
e
 
r
e
c
t
a
n
g
l
e
 
a
l
o
n
g
 
t
h
e
 
X
-
a
x
i
s
 
o
r
 
Y
-
a
x
i
s
.
To convert a Rectangle object to its original set of primitive parts, choose the
Tools » Convert » Explode Rectangle to Free Primitives
command from the main menus. Although there is no actual command to regroup an exploded rectangle, you can use the
Undo
command to achieve this.
**Rectangle Properties**
![The Rectangle mode of the Properties panel.](../../../reference-pics/Rectangle_PCB_Properties_AD21_2.webp)
The **Rectangle** mode of the *Properties* panel.
## Location
The lock icon to the right of this region must be displayed as unlocked in order to access the below fields. Toggle the lock/unlock icon to change its lock status.
(X/Y)
 
 
X
 
(
f
i
r
s
t
 
f
i
e
l
d
)
 
-
 
t
h
e
 
c
u
r
r
e
n
t
 
X
 
(
h
o
r
i
z
o
n
t
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
r
e
c
t
a
n
g
l
e
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
s
i
g
n
 
s
p
a
c
e
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
X
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
r
e
c
t
a
n
g
l
e
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
,
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
 
 
Y
 
(
s
e
c
o
n
d
 
f
i
e
l
d
)
 
-
 
T
h
e
 
c
u
r
r
e
n
t
 
Y
 
(
v
e
r
t
i
c
a
l
)
 
c
o
o
r
d
i
n
a
t
e
 
o
f
 
t
h
e
 
r
e
f
e
r
e
n
c
e
 
p
o
i
n
t
 
o
f
 
t
h
e
 
r
e
c
t
a
n
g
l
e
,
 
r
e
l
a
t
i
v
e
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
 
o
r
i
g
i
n
.
 
E
d
i
t
 
t
o
 
c
h
a
n
g
e
 
t
h
e
 
Y
 
p
o
s
i
t
i
o
n
 
o
f
 
t
h
e
 
f
i
l
l
.
 
T
h
e
 
v
a
l
u
e
 
c
a
n
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
i
t
h
e
r
 
m
e
t
r
i
c
 
o
r
 
i
m
p
e
r
i
a
l
,
 
i
n
c
l
u
d
e
 
t
h
e
 
u
n
i
t
s
 
w
h
e
n
 
e
n
t
e
r
i
n
g
 
a
 
v
a
l
u
e
 
w
h
o
s
e
 
u
n
i
t
s
 
a
r
e
 
n
o
t
 
t
h
e
 
c
u
r
r
e
n
t
 
d
e
f
a
u
l
t
.
Rotation - the rectangle's angle of rotation (in degrees), measured counterclockwise from zero (the 3 o'clock horizontal). Edit to change the rotation of the rectangle. The minimum angular resolution is 0.001°.
## Properties
Corner Mode - use the drop-down to select the desired corner mode of the rectangle from the following options:
 
 
R
e
c
t
a
n
g
l
e
 
-
 
s
p
e
c
i
f
i
e
s
 
t
h
a
t
 
t
h
e
 
p
l
a
c
e
d
 
r
e
c
t
a
n
g
l
e
 
w
i
l
l
 
h
a
v
e
 
s
q
u
a
r
e
 
c
o
r
n
e
r
s
.
 
 
F
i
l
l
e
t
 
-
 
s
p
e
c
i
f
i
e
s
 
t
h
a
t
 
t
h
e
 
p
l
a
c
e
d
 
r
e
c
t
a
n
g
l
e
 
w
i
l
l
 
h
a
v
e
 
r
o
u
n
d
e
d
 
c
o
r
n
e
r
s
.
 
 
C
h
a
m
f
e
r
 
-
 
s
p
e
c
i
f
i
e
s
 
t
h
a
t
 
t
h
e
 
p
l
a
c
e
d
 
r
e
c
t
a
n
g
l
e
 
w
i
l
l
 
h
a
v
e
 
s
l
o
p
e
d
 
o
r
 
a
n
g
l
e
d
 
c
o
r
n
e
r
s
.
The corner mode can also be chosen during placement by pressing the
Spacebar
.
Track Width - displays the current width of the track. Edit this field to change the track width within the range 0.001mil to 10000mil.
Fillet/Chamfer Size - this is available only when Fillet or Chamfer is selected from the Corner Mode drop-down or if fillet or chamfer mode was chosen during placement.
Layer - the layer to which the rectangle is currently assigned. Rectangles can be assigned to any available layer. Use the drop-down to select a different layer.
Width - displays the (X-axis) width of the selected Rectangle.
Height - displays the (Y-axis) height of the selected Rectangle.
![](../../../reference-pics/XYratioicon_AD21.webp) - click this icon to retain the existing X to Y ratio of the rectangle.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.