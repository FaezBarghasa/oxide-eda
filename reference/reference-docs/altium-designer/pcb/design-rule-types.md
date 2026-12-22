# PCB Design Rule Types

_Source: https://www.altium.com/documentation/altium-designer/pcb/design-rule-types_

[![](../../../reference-pics/Rules_fromss.webp)](../../../reference-pics/Rules_fromss.webp) Underlying the PCB editor is the design rules system, which uses the concept of rules, or constraints, to define the requirements of a design. Collectively known as the design rules or design constraints, they collectively form an *instruction set* for the PCB editor to follow. The design constraints cover every aspect of the design – from routing widths, to clearances, to power plane connection styles, to routing via styles, and so on.
There is a total of 65 different types of design rules or constraints, divided into 10 categories. Note that design rules have different purposes, some are used to define the properties of the object during placement as well as during design rule checking, such as the [routing via style](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style) , while others are simply instructions for the autorouter ( [routing layers](/documentation/altium-designer/pcb/design-rule-types/routing#routing_layers) ). Each rule description includes a **Rule Application** section that details when that rule is applied.
Each time you place or edit an object in the graphical design space, the PCB editor checks with the rules system to find out what constraints apply to that object – how wide it should be, how far it must be placed from adjacent objects, and so on. At the lowest level these requirements are defined as design rules (or constraints), not as attributes of the objects.
Altium Designer supports two approaches to defining the design constraints, either by working directly with the individual design rules in the *PCB Rule and Constraints Editor* dialog, or by configuring the constraints in the object-centric *Constraint Manager* .
| How the Constraints (Rules) are Defined |
|---|
| Using the PCB Rule and Constraints Editor | The advantage of the PCB Rule and Constraints Editor approach is that it is rule-centric – focus first on the requirement, then what objects you want those requirements to apply to. Note that the design rules must be defined in the PCB editor, with limited support for defining them during schematic capture. Another advantage of the PCB Rule and Constraints Editor approach is that it supports reusable Rule Sets. Rule sets can be created, duplicated, enabled or disabled, renamed, deleted, imported, and exported, making it easier to manage rules for specific interfaces, manufacturing requirements, or unique design constraints. |
| Using the Constraint Manager | The advantage of the Constraint Manager approach is two-fold. Firstly, it supports an object-centric approach in a spreadsheet-like editor – for this set of nets, I want to apply these requirements. Secondly, because the design constraints are stored outside of the PCB file, the Constraint Manager supports defining the design requirements as soon as you start drawing the schematic. |
| Choosing the approach | The approach used to define the design requirements – either the Constraint Manager or the PCB Rule and Constraints Editor – is chosen when the project is first created, when you select (or not select) the option to use the Constraint Manager in the Create Project dialog. Learn more about Defining Design Requirements Using the Constraint Manager . |
| How are the rules defined? | Need to check which approach is being used for a PCB? Open the Design menu where you will see either the Rules command ( ) , or the Constraint Manager command ( ). |
| Do I need to understand the rules? | Even if you plan to use the Constraint Manager to define and manage the design requirements, it is still important that you understand how the underlying rules system works because ultimately, the constraints you configure in the Constraint Manager are translated into design rules before they are interpreted by the underlying PCB editor rules system. |
[![](../../../reference-pics/Rules-Example.webp?s210960d1791350359321)](../../../reference-pics/Rules-Example.webp?s210960d1791350359321)
The Design Rules are divided into logical categories to make it easier to locate and configure the required rule(s). The individual rules are described on the following pages:
**Electrical Rules**
[Clearance](/documentation/altium-designer/pcb/design-rule-types/electrical#clearance)
[Creepage Distance](/documentation/altium-designer/pcb/design-rule-types/electrical#creepage_distance)
[Modified Polygon](/documentation/altium-designer/pcb/design-rule-types/electrical#modified_polygon)
[Short-Circuit](/documentation/altium-designer/pcb/design-rule-types/electrical#short_circuit)
[Un-Connected Pin](/documentation/altium-designer/pcb/design-rule-types/electrical#un_connected_pin)
[Un-Routed Net](/documentation/altium-designer/pcb/design-rule-types/electrical#un_routed_net)
[Z-Axis Clearance](/documentation/altium-designer/pcb/design-rule-types/electrical#z_axis_clearance)
**High Speed Rules**
[Daisy Chain Stub Length](/documentation/altium-designer/pcb/design-rule-types/high-speed#daisy_chain_stub_length)
[Length](/documentation/altium-designer/pcb/design-rule-types/high-speed#length)
[Matched Lengths](/documentation/altium-designer/pcb/design-rule-types/high-speed#matched_lengths)
[Max Via Stub Length (Back Drilling)](/documentation/altium-designer/pcb/design-rule-types/high-speed#max_via_stub_length_back_drilling)
[Maximum Via Count](/documentation/altium-designer/pcb/design-rule-types/high-speed#maximum_via_count)
[Parallel Segment](/documentation/altium-designer/pcb/design-rule-types/high-speed#parallel_segment)
[Return Path](/documentation/altium-designer/pcb/design-rule-types/high-speed#return_path)
[Vias Under SMD](/documentation/altium-designer/pcb/design-rule-types/high-speed#vias_under_smd)
**Manufacturing Rules**
[Acute Angle](/documentation/altium-designer/pcb/design-rule-types/manufacturing#acute_angle)
[Board Outline Clearance](/documentation/altium-designer/pcb/design-rule-types/manufacturing#board_outline_clearance)
[Hole Size](/documentation/altium-designer/pcb/design-rule-types/manufacturing#hole_size)
[Hole To Hole Clearance](/documentation/altium-designer/pcb/design-rule-types/manufacturing#hole_to_hole_clearance)
[Layer Pairs](/documentation/altium-designer/pcb/design-rule-types/manufacturing#layer_pairs)
[Minimum Solder Mask Sliver](/documentation/altium-designer/pcb/design-rule-types/manufacturing#minimum_solder_mask_sliver)
[Minimum Annular Ring](/documentation/altium-designer/pcb/design-rule-types/manufacturing#minimum_annular_ring)
[Net Antennae](/documentation/altium-designer/pcb/design-rule-types/manufacturing#net_antennae)
[Silk To Silk Clearance](/documentation/altium-designer/pcb/design-rule-types/manufacturing#silk_to_silk_clearance)
[Silk To Solder Mask Clearance](/documentation/altium-designer/pcb/design-rule-types/manufacturing#silk_to_solder_mask_clearance)
**Mask Rules**
[Paste Mask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#paste_mask_expansion)
[Soldermask Expansion](/documentation/altium-designer/pcb/design-rule-types/mask#solder_mask_expansion)
**Placement Rules**
[Component Clearance](/documentation/altium-designer/pcb/design-rule-types/placement#component_clearance)
[Component Orientations](/documentation/altium-designer/pcb/design-rule-types/placement#component_orientations)
[Height](/documentation/altium-designer/pcb/design-rule-types/placement#height)
[Nets to Ignore](/documentation/altium-designer/pcb/design-rule-types/placement#nets_to_ignore)
[Permitted Layers](/documentation/altium-designer/pcb/design-rule-types/placement#permitted_layers)
[Room Definition](/documentation/altium-designer/pcb/design-rule-types/placement#room_definition)
**Routing Rules**
[Differential Pairs Routing](/documentation/altium-designer/pcb/design-rule-types/routing#differential_pairs_routing)
[Fanout Control](/documentation/altium-designer/pcb/design-rule-types/routing#fanout_control)
[Routing Corners](/documentation/altium-designer/pcb/design-rule-types/routing#routing_corners)
[Routing Layers](/documentation/altium-designer/pcb/design-rule-types/routing#routing_layers)
[Routing Neck-Down](/documentation/altium-designer/pcb/design-rule-types/routing#routing_neckdown)
[Routing Priority](/documentation/altium-designer/pcb/design-rule-types/routing#routing_priority)
[Routing Topology](/documentation/altium-designer/pcb/design-rule-types/routing#routing_topology)
[Routing Via Style](/documentation/altium-designer/pcb/design-rule-types/routing#routing_via_style)
[Width](/documentation/altium-designer/pcb/design-rule-types/routing#width)
[Wire Bonding](/documentation/altium-designer/pcb/design-rule-types/routing#wire_bonding)
**Plane Rules**
[Polygon Connect Style](/documentation/altium-designer/pcb/design-rule-types/plane#polygon_connect_style)
[Power Plane Clearance](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_clearance)
[Power Plane Connect](/documentation/altium-designer/pcb/design-rule-types/plane#power_plane_connect_style)
**Signal Integrity Rules**
[Flight Time - Falling Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#flight_time_falling_edge)
[Flight Time - Rising Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#flight_time_rising_edge)
[Impedance](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#impedance)
[Overshoot - Falling Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#overshoot_falling_edge)
[Overshoot - Rising Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#overshoot_rising_edge)
[Signal Base Value](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_base_value)
[Signal Stimulus](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_stimulus)
[Signal Top Value](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#signal_top_value)
[Slope - Falling Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#slope_falling_edge)
[Slope - Rising Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#slope_rising_edge)
[Supply Nets](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#supply_nets)
[Undershoot - Falling Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#undershoot_falling_edge)
[Undershoot - Rising Edge](/documentation/altium-designer/pcb/design-rule-types/signal-integrity#undershoot_rising_edge)
**SMT Rules**
[SMD Entry](/documentation/altium-designer/pcb/design-rule-types/smt#smd_entry)
[SMD Neck-Down](/documentation/altium-designer/pcb/design-rule-types/smt#smd_neck_down)
[SMD To Corner](/documentation/altium-designer/pcb/design-rule-types/smt#smd_to_corner)
[SMD To Plane](/documentation/altium-designer/pcb/design-rule-types/smt#smd_to_plane)
**Testpoint Rules**
[Testpoint Style](/documentation/altium-designer/pcb/design-rule-types/testpoint#fabrication_and_assembly_testpoint_style)
[Testpoint Usage](/documentation/altium-designer/pcb/design-rule-types/testpoint#fabrication_and_assembly_testpoint_usage)
For a high-level view of working with the design rules system, see [Defining, Scoping & Managing PCB Design Rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules) . For an overview of the system used to verify adherence to defined rules, see [Design Rule Checking](/documentation/altium-designer/pcb/drc) .
For a new PCB document, many of the rule types have default rules (which are required); for some types, no default rules are created. The actual set of rules might depend on whether you are using a default PCB document or a PCB document provided by the [project template](/documentation/altium-designer/creating-project-template) you selected when creating the PCB project. Learn more about [default rules](/documentation/altium-designer/pcb/defining-scoping-managing-design-rules#default-design-rules) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.