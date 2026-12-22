//! Altium shortcut-key coverage fixture (Phase 2.1 of `altium-ux-parity.md`).
//!
//! Every chord listed in the ten `reference/reference-docs/altium-designer/
//! shortcut-keys/*.md` files, extracted verbatim and bucketed:
//!
//! | bucket       | meaning                                                        |
//! |--------------|----------------------------------------------------------------|
//! | `Covered(id)`| the chord resolves to Oxide command `id` in `altium.toml`      |
//! | `Mouse`      | click / drag / hold&drag / mouse-wheel / numeric-keypad chords |
//! | `HoldState`  | a held modifier state (Alt, Shift, Ctrl+Shift, Esc-or-RClick)  |
//! | `Editor`     | chords specific to the CAM / text / SimData / Draftsman /      |
//! |              | multi-board / component / output-job editors (out of scope)    |
//! | `Missing`    | documented Altium chord with no Oxide binding — recorded gap   |
//!
//! The fixture is committed, not generated at test time: when a future
//! Altium docs sync changes a chord, this test fails and the table is
//! edited deliberately (ratchet — the Missing count must not grow).

use super::{AppCommandId, KeyStroke, KeyToken, Modifiers, ShortcutContext, ShortcutProfileSet};
use crate::app::{MenuMessage, Message, OverlayMsg, Oxide, UiMsg};
use crate::panels::PanelKind;

/// (chord, bucket, source docs, description) — extracted from the 10
/// Altium shortcut-keys docs, chords whitespace-normalised.
const DOC_CHORDS: &[(&str, &str, &str, &str)] = &[
    (
        "*(onnumerickeypad)",
        "Mouse",
        "cam-editor,pcb-editors",
        "Change the current layer for the design to the next signal layer in th",
    ),
    (
        "+(onnumerickeypad)",
        "Mouse",
        "cam-editor,pcb-editors,simdata-editor",
        "Change the current layer for the design to the next layer in the Layer",
    ),
    (
        "+(onthenumerickeypad)",
        "Mouse",
        "schematic-editors",
        "Enlarges the size of the IEEE Symbol currently being placed/moved.",
    ),
    (
        "+or*(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Switch to the next enabled (and rule-permitted) signal layer, dropping",
    ),
    (
        ",",
        "Missing",
        "pcb-editors",
        "Reduce the radius of the arc (by 1mil/0.025mm increments) when in arc ",
    ),
    (
        ",Click",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Cross-probe from a chosen object on the current PCB document to its co",
    ),
    (
        ",Ctrl+Click",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Cross-probe from a chosen object on the current PCB document to its co",
    ),
    (
        "-(onnumerickeypad)",
        "Mouse",
        "cam-editor,pcb-editors,simdata-editor",
        "Change the current layer for the design to the previous layer in the L",
    ),
    (
        "-(onthenumerickeypad)",
        "Mouse",
        "schematic-editors",
        "Reduces the size of the IEEE Symbol currently being placed/moved.",
    ),
    (
        ".",
        "Missing",
        "pcb-editors",
        "Increase the radius of the arc (by 1mil/0.025mm increments) when in ar",
    ),
    (
        "/",
        "Missing",
        "pcb-editors",
        "Add fanout via; tool immediately waits for next fanout to route and vi",
    ),
    (
        "0(or1onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking st",
    ),
    (
        "1",
        "Covered(footprint_mode_sketch)",
        "pcb-editors",
        "Switch the display of the PCB design space to Board Planning Mode .",
    ),
    (
        "1-9(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Switch to routing on the corresponding routing (signal) layer (droppin",
    ),
    (
        "2",
        "Covered(footprint_mode_pads)",
        "pcb-editors",
        "Switch the display of the PCB design space to 2D Layout Mode .",
    ),
    (
        "2(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Rotate the 3D body object being placed/moved clockwise around the mode",
    ),
    (
        "3",
        "Covered(footprint_mode_view_3d)",
        "pcb-editors",
        "Switch the display of the PCB design space to 3D Layout Mode .",
    ),
    (
        "3(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Decrease the Standoff Height for the 3D body object being placed/moved",
    ),
    (
        "4",
        "Missing",
        "pcb-editors",
        "Cycle through via size sources ( User Choice --> Rule Minimum --> Rule",
    ),
    (
        "4(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Rotate the 3D body object being placed/moved counterclockwise around t",
    ),
    (
        "5",
        "Missing",
        "pcb-editors",
        "When interactively routing a differential pair or multiple traces, use",
    ),
    (
        "5(or5onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Toggle a board that has flexible areas between its flattened state (no",
    ),
    (
        "6",
        "Missing",
        "pcb-editors",
        "Cycle through the possible Via Type options when performing a layer ch",
    ),
    (
        "6(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Rotate the 3D body object being placed/moved clockwise around the mode",
    ),
    (
        "7",
        "Missing",
        "pcb-editors",
        "Cycles through the connections available for routing if the current pa",
    ),
    (
        "7(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking at",
    ),
    (
        "8",
        "Missing",
        "pcb-editors",
        "Display a pop-up listing of possible Via Type options when performing ",
    ),
    (
        "8(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Rotate the 3D body object being placed/moved counterclockwise around t",
    ),
    (
        "8(or0onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) in so that you are looking",
    ),
    (
        "9",
        "Missing",
        "pcb-editors",
        "Switches the cursor position from the currently selected pad or track ",
    ),
    (
        "9(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Increase the Standoff Height for the 3D body object being placed/moved",
    ),
    (
        "9(or9onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking st",
    ),
    (
        "A",
        "Missing",
        "pcb-editors,schematic-editors",
        "The Align sub-menu (from the main Edit menu).",
    ),
    (
        "Alt",
        "HoldState",
        "pcb-editors,schematic-editors",
        "Constrain the direction of movement to the horizontal or vertical axis",
    ),
    (
        "Alt+C",
        "Editor",
        "cam-editor",
        "Select design objects within a user-defined area. The objects do not h",
    ),
    (
        "Alt+Click",
        "Covered(highlight_related_net_objects)",
        "pcb-editors,schematic-editors",
        "On a connection to select that connection.",
    ),
    (
        "Alt+Click&Drag",
        "Mouse",
        "text-based-document-editors",
        "Full control of column selection.",
    ),
    (
        "Alt+Click&Drag(fromright-to-left)",
        "Mouse",
        "pcb-editors",
        "To select all connections touched by the dragged rectangle.",
    ),
    (
        "Alt+Ctrl",
        "Missing",
        "pcb-editors",
        "While hovering the cursor over a layer tab to highlight the content of",
    ),
    (
        "Alt+Ctrl+B",
        "Editor",
        "text-based-document-editors",
        "Open the Breakpoints panel.",
    ),
    (
        "Alt+Ctrl+C",
        "Missing",
        "pcb-editors,schematic-editors",
        "Add a new comment thread to a point, object, or area on the active PCB",
    ),
    (
        "Alt+Ctrl+E",
        "Editor",
        "text-based-document-editors",
        "Open the Code Explorer panel.",
    ),
    (
        "Alt+Ctrl+I",
        "Editor",
        "text-based-document-editors",
        "Open the Object Inspector panel.",
    ),
    (
        "Alt+Ctrl+P",
        "Editor",
        "text-based-document-editors",
        "Open the Tool Palette panel.",
    ),
    (
        "Alt+Ctrl+S",
        "Editor",
        "text-based-document-editors",
        "Open the Call Stack panel.",
    ),
    (
        "Alt+Ctrl+W",
        "Editor",
        "text-based-document-editors",
        "Open the Watch List panel.",
    ),
    (
        "Alt+End",
        "Missing",
        "pcb-editors,schematic-editors",
        "Redraw the current layer of the current document, to remove any undesi",
    ),
    (
        "Alt+Enter",
        "Editor",
        "output-job-editor",
        "Launch the associated configuration dialog (where available) for the s",
    ),
    (
        "Alt+F5",
        "Missing",
        "pcb-editors,schematic-editors",
        "Toggle the display of the current document's editor between maximized ",
    ),
    (
        "Alt+Home",
        "Editor",
        "cam-editor",
        "View and highlight all objects drawn with the current Dcode.",
    ),
    (
        "Alt+Insert",
        "Missing",
        "pcb-editors",
        "Paste objects onto the current layer regardless of their original laye",
    ),
    (
        "Alt+K",
        "Editor",
        "cam-editor",
        "Access the Set Layers ON dialog in which you can specify which layers ",
    ),
    (
        "Alt+LeftArrow",
        "Missing",
        "pcb-editors",
        "Jump to, and make active, the previous component in the current librar",
    ),
    (
        "Alt+O",
        "Editor",
        "cam-editor",
        "Select objects in the workspace one at a time.",
    ),
    (
        "Alt+P",
        "Editor",
        "cam-editor",
        "Reselect the objects that were part of the previous selection.",
    ),
    (
        "Alt+RightArrow",
        "Missing",
        "pcb-editors",
        "Jump to, and make active, the next component in the current library do",
    ),
    (
        "Alt+Shift+Click",
        "Mouse",
        "pcb-editors",
        "On a connection to select that connection in addition to the connectio",
    ),
    (
        "Alt+Shift+Ctrl+End",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the end of the current document from the ",
    ),
    (
        "Alt+Shift+Ctrl+Home",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the beginning of the current document fro",
    ),
    (
        "Alt+Shift+Ctrl+LeftArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one word to the left of the current curso",
    ),
    (
        "Alt+Shift+Ctrl+PageDown",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the bottom of the current document window",
    ),
    (
        "Alt+Shift+Ctrl+PageUp",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the top of the current document window fr",
    ),
    (
        "Alt+Shift+Ctrl+RightArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one word to the right of the current curs",
    ),
    (
        "Alt+Shift+DownArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one line down from the current cursor pos",
    ),
    (
        "Alt+Shift+End",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the end of the current line from the curr",
    ),
    (
        "Alt+Shift+Home",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection to the beginning of the current line from th",
    ),
    (
        "Alt+Shift+L",
        "Missing",
        "pcb-editors",
        "Align selected design objects by their left edges while maintaining ad",
    ),
    (
        "Alt+Shift+LeftArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a selection column by one column to the left of the current cur",
    ),
    (
        "Alt+Shift+PageDown",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one page down from the current cursor pos",
    ),
    (
        "Alt+Shift+PageUp",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one page up from the current cursor posit",
    ),
    (
        "Alt+Shift+R",
        "Missing",
        "pcb-editors",
        "Align selected design objects by their right edges while maintaining a",
    ),
    (
        "Alt+Shift+RightArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a selection column by one column to the right of the current cu",
    ),
    (
        "Alt+Shift+UpArrow",
        "Editor",
        "text-based-document-editors",
        "Extend a column selection by one line up from the current cursor posit",
    ),
    (
        "Alt+Shift+n(n=1to8)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Recall selection from memory location n and add it to the current sele",
    ),
    (
        "Alt+n(n=1to8)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Recall the selection from memory location n .",
    ),
    (
        "B",
        "Missing",
        "cam-editor,draftsman-editor,pcb-editors,schematic-editors,simdata-editor",
        "The Toolbars sub-menu (from the main View menu).",
    ),
    (
        "Backspace",
        "Covered(remove_last_vertex)",
        "draftsman-editor,multi-board-schematic-editor,pcb-editors,text-based-document-editors",
        "Remove the last placed segment, while placing a region.",
    ),
    (
        "BackspaceorDelete",
        "Missing",
        "schematic-editors",
        "Remove the last placed vertex, while placing a Wire , Line , Bus , Sig",
    ),
    (
        "C",
        "Missing",
        "cam-editor,pcb-editors",
        "The Circle sub-menu (from the main Edit menu).",
    ),
    (
        "Click",
        "Mouse",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,simdata-editor",
        "Select the object currently under the cursor.",
    ),
    (
        "Click&Drag",
        "Mouse",
        "pcb-editors,text-based-document-editors",
        "On a selected pattern's perpendicular or parallel edging to lengthen o",
    ),
    (
        "Click&Hold+Delete",
        "Mouse",
        "pcb-editors,schematic-editors",
        "On an end vertex of a selected polygonal-based object, to remove that ",
    ),
    (
        "Click&Hold+Insert",
        "Mouse",
        "schematic-editors",
        "On a selected segment of a placed Wire , Line , Bus , or Signal Harnes",
    ),
    (
        "Click(awayfromobjects),Hold&Drag(left-to-right)",
        "Mouse",
        "draftsman-editor,pcb-editors,schematic-editors",
        "Select all objects that fall completely within the bounds of the selec",
    ),
    (
        "Click(awayfromobjects),Hold&Drag(right-to-left)",
        "Mouse",
        "draftsman-editor,pcb-editors,schematic-editors",
        "Select all objects that fall completely inside the selection area or a",
    ),
    (
        "Click(onanobject),Hold&Drag",
        "Mouse",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Move the single object currently under the cursor (or group of selecte",
    ),
    (
        "Click+Hold&Drag",
        "Mouse",
        "pcb-editors",
        "On a track segment, to slide it.",
    ),
    (
        "Click,Hold&Drag",
        "Mouse",
        "simdata-editor",
        "On a chart tab, to move its position within the presented charts.",
    ),
    (
        "ClickorEnter",
        "Mouse",
        "pcb-editors",
        "Place a vertex point.",
    ),
    (
        "Ctrl++(onnumerickeypad)",
        "Mouse",
        "output-job-editor",
        "Enable all selected outputs for generation, connecting them to the cur",
    ),
    (
        "Ctrl+-(onnumerickeypad)",
        "Mouse",
        "output-job-editor",
        "Disable all selected outputs from generation, disconnecting them from ",
    ),
    (
        "Ctrl+1(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking at",
    ),
    (
        "Ctrl+2(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Move the view of the board (or component) down.",
    ),
    (
        "Ctrl+3(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking at",
    ),
    (
        "Ctrl+4(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Move the view of the board (or component) left.",
    ),
    (
        "Ctrl+6(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Move the view of the board (or component) right.",
    ),
    (
        "Ctrl+7(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Change the view of the board (or component) so that you are looking at",
    ),
    (
        "Ctrl+8(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Move the view of the board (or component) up.",
    ),
    (
        "Ctrl+A",
        "Covered(select_all)",
        "cam-editor,draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Copy selected objects and place them in a defined array within the doc",
    ),
    (
        "Ctrl+Alt+2",
        "Covered(view_layout_2d)",
        "pcb-editors",
        "Switch the display of the PCB design space to 2D Layout Mode and see t",
    ),
    (
        "Ctrl+Alt+3",
        "Covered(view_layout_3d)",
        "pcb-editors",
        "Switch the display of the PCB design space to 3D Layout Mode and see t",
    ),
    (
        "Ctrl+Alt+G",
        "Missing",
        "pcb-editors",
        "Use Glossing to improve the quality of the selected routes by reducing",
    ),
    (
        "Ctrl+B",
        "Missing",
        "pcb-editors",
        "Select all objects that reside within the boundary of the defined boar",
    ),
    (
        "Ctrl+Backspace",
        "Editor",
        "text-based-document-editors",
        "Delete all characters back to the beginning of the first word immediat",
    ),
    (
        "Ctrl+C",
        "Covered(copy)",
        "cam-editor,component-editor,draftsman-editor,multi-board-schematic-editor,output-job-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Copy the selected object(s) from the current document to the CAMtastic",
    ),
    (
        "Ctrl+Click",
        "Mouse",
        "pcb-editors",
        "On a net object to highlight the entire routed net. On a layer tab to ",
    ),
    (
        "Ctrl+Click&Drag",
        "Mouse",
        "pcb-editors",
        "On a perpendicular edge of a selected Accordion pattern to pivot aroun",
    ),
    (
        "Ctrl+Click&Hold",
        "Mouse",
        "pcb-editors",
        "Anywhere along an edge of a selected polygonal-based object away from ",
    ),
    (
        "Ctrl+Click,Hold&Drag",
        "Mouse",
        "pcb-editors,schematic-editors",
        "On a via in a stack of vias, use to move just that via to a new locati",
    ),
    (
        "Ctrl+Clickonvariable/method",
        "Mouse",
        "text-based-document-editors",
        "Jump the cursor to the respective variable/method declaration point.",
    ),
    (
        "Ctrl+D",
        "Covered(duplicate)",
        "cam-editor,component-editor,multi-board-assembly-editor,output-job-editor,pcb-editors",
        "Change the shape and/or layer for selected objects in the document.",
    ),
    (
        "Ctrl+Delete",
        "Missing",
        "component-editor,pcb-editors",
        "Remove the currently selected component definition(s) from the documen",
    ),
    (
        "Ctrl+Double-Click",
        "Mouse",
        "schematic-editors",
        "On a Sheet Entry to jump to the corresponding port on the sub-sheet re",
    ),
    (
        "Ctrl+DownArrow",
        "Missing",
        "multi-board-assembly-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Decrease the offset of the Source part in the Y direction of the targe",
    ),
    (
        "Ctrl+DownArrow(orCtrl+End)",
        "Editor",
        "simdata-editor",
        "Jump to the bottom of the current chart. Note that this functionality ",
    ),
    (
        "Ctrl+E",
        "Covered(delete_selection)",
        "cam-editor,multi-board-assembly-editor,pcb-editors",
        "Delete selected objects from the document.",
    ),
    (
        "Ctrl+End",
        "Missing",
        "pcb-editors,text-based-document-editors",
        "Move the cursor to the relative origin of the current document (PCB do",
    ),
    (
        "Ctrl+Enter",
        "Editor",
        "text-based-document-editors",
        "Automatically open a document that the cursor is currently over. Note ",
    ),
    (
        "Ctrl+F",
        "Covered(find_text)",
        "cam-editor,draftsman-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Toggle the Flash/Point selection mode On or OFF.",
    ),
    (
        "Ctrl+F3",
        "Editor",
        "text-based-document-editors",
        "Halt (stop) a currently running script procedure.",
    ),
    (
        "Ctrl+F5",
        "Editor",
        "text-based-document-editors",
        "Access the Add New Watch dialog in which you can define a new watch ex",
    ),
    (
        "Ctrl+F7",
        "Editor",
        "text-based-document-editors",
        "Open the script Evaluate dialog to see the current value (result) of t",
    ),
    (
        "Ctrl+F9",
        "Editor",
        "text-based-document-editors",
        "Run the current script up to the line where the text cursor is current",
    ),
    (
        "Ctrl+G",
        "Missing",
        "cam-editor,pcb-editors",
        "Set the X (horizontal) and Y (vertical) step values - for the Snap Gri",
    ),
    (
        "Ctrl+H",
        "Covered(find_and_replace)",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Select all electrical objects that are connected to the same piece of ",
    ),
    (
        "Ctrl+Hold&Drag(left-to-right)",
        "Mouse",
        "pcb-editors",
        "Select all component pads that fall completely within the bounds of th",
    ),
    (
        "Ctrl+Hold&Drag(right-to-left)",
        "Mouse",
        "pcb-editors",
        "Select all component pads that fall completely inside the selection ar",
    ),
    (
        "Ctrl+Home",
        "Covered(zoom_to_all_objects)",
        "cam-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Change the display of the main design window to show the current film ",
    ),
    (
        "Ctrl+I",
        "Editor",
        "cam-editor",
        "Set a new origin point for the document.",
    ),
    (
        "Ctrl+J",
        "Editor",
        "text-based-document-editors",
        "Access the Statement Templates pop-up window.",
    ),
    (
        "Ctrl+K",
        "Covered(open_command_palette)",
        "multi-board-assembly-editor",
        "Check for collisions between the various constituent entities of the m",
    ),
    (
        "Ctrl+L",
        "Missing",
        "cam-editor,pcb-editors,schematic-editors",
        "Align layers based on chosen layer objects (ensure that only the layer",
    ),
    (
        "Ctrl+LeftArrow",
        "Missing",
        "multi-board-assembly-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Decrease the offset of the Source part in the X direction of the targe",
    ),
    (
        "Ctrl+M",
        "Covered(measure_distance)",
        "cam-editor,multi-board-assembly-editor,pcb-editors,schematic-editors",
        "Mirror selected objects about a defined mirror line on the document.",
    ),
    (
        "Ctrl+MouseWheelClick",
        "Mouse",
        "pcb-editors",
        "Access the Board Insight pop-up, listing all violations (of defined De",
    ),
    (
        "Ctrl+MouseWheelDown",
        "Mouse",
        "cam-editor,multi-board-assembly-editor",
        "Zoom out by center of the main display window. Use of the Ctrl key is ",
    ),
    (
        "Ctrl+MouseWheelUp",
        "Mouse",
        "cam-editor,multi-board-assembly-editor",
        "Zoom in by center of the main display window. Use of the Ctrl key is a",
    ),
    (
        "Ctrl+N",
        "Editor",
        "text-based-document-editors",
        "Insert a new line at the current cursor position.",
    ),
    (
        "Ctrl+PageDown",
        "Covered(show_all_design_objects)",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Change the view in the design space so that the active Draftsman docum",
    ),
    (
        "Ctrl+PageUp",
        "Missing",
        "pcb-editors,text-based-document-editors",
        "Set the magnification of the current document to 400%.",
    ),
    (
        "Ctrl+Q",
        "Covered(cycle_unit)",
        "pcb-editors,schematic-editors",
        "In the main design space to access the Selection Memory dialog , from ",
    ),
    (
        "Ctrl+Q+Y",
        "Editor",
        "text-based-document-editors",
        "Delete all characters from the current cursor position to the end of t",
    ),
    (
        "Ctrl+R",
        "Covered(rubber_stamp_copy)",
        "cam-editor,pcb-editors,schematic-editors",
        "Rotate selected objects about a specified rotation 'base' point in the",
    ),
    (
        "Ctrl+RightArrow",
        "Missing",
        "multi-board-assembly-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Increase the offset of the Source part in the X direction of the targe",
    ),
    (
        "Ctrl+Shift",
        "HoldState",
        "draftsman-editor,pcb-editors,schematic-editors",
        "Temporarily disables the grid when placing/moving an object.",
    ),
    (
        "Ctrl+Space",
        "Covered(cycle_wiring_mode)",
        "text-based-document-editors",
        "Access the Method Parameters pop-up window.",
    ),
    (
        "Ctrl+Spacebar",
        "Covered(cycle_wiring_mode)",
        "schematic-editors",
        "Changes the wiring mode for any connected wires, buses, or signal harn",
    ),
    (
        "Ctrl+T",
        "Editor",
        "cam-editor,multi-board-assembly-editor,text-based-document-editors",
        "Toggle the Draws selection mode On or OFF.",
    ),
    (
        "Ctrl+U",
        "Editor",
        "cam-editor,multi-board-assembly-editor",
        "Scale selected objects in the document based on a specified base point",
    ),
    (
        "Ctrl+UpArrow",
        "Missing",
        "multi-board-assembly-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Increase the offset of the Source part in the Y direction of the targe",
    ),
    (
        "Ctrl+UpArrow(orCtrl+Home)",
        "Editor",
        "simdata-editor",
        "Jump to the top of the current chart. Note that this functionality is ",
    ),
    (
        "Ctrl+V",
        "Covered(paste)",
        "cam-editor,component-editor,draftsman-editor,multi-board-schematic-editor,output-job-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Paste the contents of the CAMtastic Editor's internal clipboard into t",
    ),
    (
        "Ctrl+W",
        "Covered(place_wire)",
        "pcb-editors,schematic-editors",
        "Start routing using the Interactive Router.",
    ),
    (
        "Ctrl+X",
        "Covered(cut)",
        "cam-editor,component-editor,draftsman-editor,multi-board-schematic-editor,output-job-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Clear the selected object(s) from the current document and copy them t",
    ),
    (
        "Ctrl+Y",
        "Covered(redo)",
        "cam-editor,component-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Redo.",
    ),
    (
        "Ctrl+Z",
        "Covered(undo)",
        "cam-editor,component-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Undo.",
    ),
    (
        "Ctrl+n(n=1-9)",
        "Mouse",
        "text-based-document-editors",
        "Move the text cursor to a predefined location on the current document,",
    ),
    (
        "Ctrl+n(n=1to8)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Store the current selection in memory location n .",
    ),
    (
        "D",
        "Editor",
        "cam-editor",
        "Enter Dynamic Panning mode, in which you can pan the document by click",
    ),
    (
        "Delete",
        "Covered(delete_selection)",
        "component-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,output-job-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Clear the content of the currently selected (and editable) cell(s) in ",
    ),
    (
        "Double-Click",
        "Mouse",
        "draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Modify the properties of the object currently under the cursor.",
    ),
    (
        "DownArrow",
        "Missing",
        "draftsman-editor,multi-board-assembly-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) downw",
    ),
    (
        "DragandDrop",
        "Mouse",
        "output-job-editor",
        "One or more selected applicable (printable) outputs into the Hard Copy",
    ),
    (
        "End",
        "Covered(refresh_view)",
        "cam-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Refresh the design space, in effect performing a redraw of the current",
    ),
    (
        "Enter",
        "Covered(placement_accept)",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Acts like a Click of the mouse when placing/moving an object.",
    ),
    (
        "Esc",
        "Covered(cancel_current_tool)",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,simdata-editor",
        "Escape from the current command. If the current command uses a dialog ",
    ),
    (
        "Esc(orRight-Click)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Escape from the current process - either a stage of the currently runn",
    ),
    (
        "F1",
        "Covered(show_current_command_hotkeys)",
        "pcb-editors,schematic-editors",
        "Access the Graphical Editing Hot key List dialog that provides a listi",
    ),
    (
        "F11",
        "Covered(toggle_properties_panel)",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Toggle the display of the Properties panel.",
    ),
    (
        "F12",
        "Covered(toggle_schematic_filter_panel)",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Toggle the display of the PCB Filter panel or the PCBLIB Filter panel ",
    ),
    (
        "F2",
        "Covered(edit_text_in_place)",
        "schematic-editors",
        "Edit selected text object in-place (direct editing).",
    ),
    (
        "F3",
        "Covered(find_next)",
        "draftsman-editor,schematic-editors,text-based-document-editors",
        "Find next occurrence of searched text.",
    ),
    (
        "F5",
        "Covered(open_net_color_palette)",
        "component-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Refresh the Component Editor. This is useful if, for any reason, you h",
    ),
    (
        "F7",
        "Editor",
        "text-based-document-editors",
        "Step into and execute the next line of code. Use to execute the curren",
    ),
    (
        "F8",
        "Covered(run_erc)",
        "text-based-document-editors",
        "Step over (execute without stopping) a called procedure. If the line s",
    ),
    (
        "F9",
        "Covered(run_drc)",
        "output-job-editor,schematic-editors,text-based-document-editors",
        "Generate the outputs that are enabled and linked to the selected outpu",
    ),
    (
        "G",
        "Covered(cycle_snap_grid_forward)",
        "cam-editor,draftsman-editor,pcb-editors,schematic-editors",
        "A pop-up menu with snap grid commands",
    ),
    (
        "HoldCtrlkeydown",
        "Mouse",
        "pcb-editors",
        "When moving a component to view dynamic alignment guides (green indica",
    ),
    (
        "HoldShift",
        "Mouse",
        "pcb-editors",
        "When length tuning using the Trombone or Sawtooth patterns, use to sli",
    ),
    (
        "HoldShiftkeydown",
        "Mouse",
        "pcb-editors",
        "When moving a component to view dynamic alignment guides (green indica",
    ),
    (
        "Home",
        "Covered(center_view_at_cursor)",
        "cam-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Display all objects on all enabled layers in the current document.",
    ),
    (
        "I",
        "Missing",
        "cam-editor,pcb-editors",
        "The Import sub-menu (from the main File menu).",
    ),
    (
        "Insert",
        "Covered(copy_attributes_or_add_vertex)",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Resets the Delta Origin point for the Heads Up Display feature to 0,0 ",
    ),
    (
        "J",
        "Missing",
        "pcb-editors,schematic-editors",
        "The Jump sub-menu (from the main Edit menu).",
    ),
    (
        "K",
        "Missing",
        "cam-editor,draftsman-editor,pcb-editors,schematic-editors",
        "Access the Set Layers OFF dialog in which you can specify which layers",
    ),
    (
        "L",
        "Missing",
        "cam-editor,multi-board-assembly-editor,pcb-editors",
        "Create a new layer by merging existing layers. The Select Layer for Me",
    ),
    (
        "LeftArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "M",
        "Covered(move_object)",
        "draftsman-editor,pcb-editors,schematic-editors",
        "A pop-up menu of move commands.",
    ),
    (
        "MouseWheel",
        "Mouse",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Scroll vertically within the design space. This is a default setting t",
    ),
    (
        "N",
        "Missing",
        "cam-editor,pcb-editors",
        "Toggle the display of the document between Negative and Standard views",
    ),
    (
        "O",
        "Missing",
        "cam-editor,pcb-editors,schematic-editors",
        "The Objects sub-menu (from the main Edit menu).",
    ),
    (
        "P",
        "Editor",
        "multi-board-assembly-editor",
        "Toggle projection type between orthographic and perspective.",
    ),
    (
        "PageDown",
        "Covered(zoom_out_at_cursor)",
        "cam-editor,draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Zoom-out, relative to the current cursor location.",
    ),
    (
        "PageDown(orCtrl+MouseWheelDown)",
        "Mouse",
        "simdata-editor",
        "Zoom out from the waveform(s), relative to the cursor position, for th",
    ),
    (
        "PageUp",
        "Covered(zoom_in_at_cursor)",
        "cam-editor,draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,text-based-document-editors",
        "Zoom-in, relative to the current cursor location.",
    ),
    (
        "PageUp(orCtrl+MouseWheelUp)",
        "Mouse",
        "simdata-editor",
        "Zoom in to the waveform(s), relative to the cursor position, for the w",
    ),
    (
        "Q",
        "Covered(cycle_unit)",
        "cam-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors",
        "Obtain information with respect to a single selected object in the doc",
    ),
    (
        "R",
        "Missing",
        "pcb-editors",
        "Toggle the Merge Parallel option On or Off.",
    ),
    (
        "Right-Click",
        "Mouse",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Access context menu for the design space. If currently within an inter",
    ),
    (
        "Right-Click,Hold&Drag",
        "Mouse",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Pan the view within the main design window.",
    ),
    (
        "RightArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "S",
        "Missing",
        "cam-editor,draftsman-editor,pcb-editors,schematic-editors",
        "The Selection sub-menu (from the main Edit menu).",
    ),
    (
        "Shift",
        "HoldState",
        "pcb-editors,schematic-editors",
        "When auto-panning while placing/moving an object, use to pan at higher",
    ),
    (
        "Shift+*(onnumerickeypad)",
        "Mouse",
        "pcb-editors",
        "Switch to the previous enabled signal layer.",
    ),
    (
        "Shift+,",
        "Missing",
        "pcb-editors",
        "Reduce the radius of the arc (by 10mil/0.254mm increments) when in arc",
    ),
    (
        "Shift+.",
        "Missing",
        "pcb-editors",
        "Increase the radius of the arc (by 10mil/0.254mm increments) when in a",
    ),
    (
        "Shift+6",
        "Missing",
        "pcb-editors",
        "When interactively routing a differential pair, use to cycle through t",
    ),
    (
        "Shift+A",
        "Missing",
        "cam-editor,pcb-editors",
        "Access the Edit Apertures dialog in which you can create new aperture ",
    ),
    (
        "Shift+Alt+I",
        "Missing",
        "pcb-editors",
        "Align selected design objects by their top edges while maintaining ade",
    ),
    (
        "Shift+Alt+N",
        "Missing",
        "pcb-editors",
        "Align selected design objects by their bottom edges while maintaining ",
    ),
    (
        "Shift+B",
        "Missing",
        "cam-editor,pcb-editors",
        "Toggle the display of the current film box.",
    ),
    (
        "Shift+C",
        "Missing",
        "pcb-editors,schematic-editors",
        "Clear the filter that is currently being applied to the active documen",
    ),
    (
        "Shift+Click",
        "Covered(toggle_selection)",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "On an object to add it to the current selection (cumulative selection)",
    ),
    (
        "Shift+Click&Drag",
        "Mouse",
        "pcb-editors",
        "On an edge of the 'sleeve' of a selected Trombone or Sawtooth pattern,",
    ),
    (
        "Shift+Ctrl+A",
        "Editor",
        "multi-board-assembly-editor",
        "Switch to mating mode. The cursor will highlight potential mate sites ",
    ),
    (
        "Shift+Ctrl+B",
        "Missing",
        "pcb-editors,schematic-editors",
        "Align selected objects by their bottom edges.",
    ),
    (
        "Shift+Ctrl+C",
        "Editor",
        "component-editor,draftsman-editor,text-based-document-editors",
        "Copy the selected component definition(s) to the clipboard.",
    ),
    (
        "Shift+Ctrl+Click",
        "Mouse",
        "pcb-editors",
        "On a net object to highlight the entire routed net in addition to the ",
    ),
    (
        "Shift+Ctrl+Click&Hold",
        "Mouse",
        "pcb-editors",
        "Create a vertex (or break) in a track segment at the current cursor po",
    ),
    (
        "Shift+Ctrl+D",
        "Missing",
        "pcb-editors,schematic-editors",
        "Move selected components to the nearest point on the required componen",
    ),
    (
        "Shift+Ctrl+DownArrow",
        "Missing",
        "pcb-editors,schematic-editors",
        "Move the current selection (one or more selected design objects) downw",
    ),
    (
        "Shift+Ctrl+End",
        "Editor",
        "text-based-document-editors",
        "Extend a selection to the end of the current document from the current",
    ),
    (
        "Shift+Ctrl+F",
        "Editor",
        "text-based-document-editors",
        "Find the next occurrence of the currently selected text in the active ",
    ),
    (
        "Shift+Ctrl+G",
        "Covered(toggle_visible_grid)",
        "draftsman-editor,pcb-editors,schematic-editors",
        "Turn the visible grid on or off in the current document.",
    ),
    (
        "Shift+Ctrl+H",
        "Missing",
        "pcb-editors,schematic-editors",
        "Make the horizontal spacing of selected objects equal.",
    ),
    (
        "Shift+Ctrl+Home",
        "Editor",
        "text-based-document-editors",
        "Extend a selection to the beginning of the current document from the c",
    ),
    (
        "Shift+Ctrl+L",
        "Missing",
        "pcb-editors,schematic-editors",
        "Align selected objects by their left edges.",
    ),
    (
        "Shift+Ctrl+LeftArrow",
        "Missing",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "Shift+Ctrl+M",
        "Editor",
        "component-editor",
        "Access the Manufacturer Part Search dialog in which you can browse for",
    ),
    (
        "Shift+Ctrl+MouseWheel",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Cycle through the enabled layers. As you roll the mouse wheel upward/d",
    ),
    (
        "Shift+Ctrl+O",
        "Editor",
        "output-job-editor",
        "Configure the properties of the currently selected output container/pr",
    ),
    (
        "Shift+Ctrl+PageDown",
        "Editor",
        "multi-board-assembly-editor,text-based-document-editors",
        "Change the view in the design space so that only selected objects are ",
    ),
    (
        "Shift+Ctrl+PageUp",
        "Covered(recall_last_layer_visibility)",
        "text-based-document-editors",
        "Extend a selection to the top of the current document window from the ",
    ),
    (
        "Shift+Ctrl+R",
        "Missing",
        "cam-editor,pcb-editors,schematic-editors",
        "Repeat the previous placement/editing command.",
    ),
    (
        "Shift+Ctrl+RightArrow",
        "Missing",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "Shift+Ctrl+T",
        "Missing",
        "pcb-editors,schematic-editors",
        "Align selected objects by their top edges.",
    ),
    (
        "Shift+Ctrl+U",
        "Editor",
        "multi-board-assembly-editor",
        "Update all parts with any changes made to their source PCB documents.",
    ),
    (
        "Shift+Ctrl+UpArrow",
        "Missing",
        "pcb-editors,schematic-editors",
        "Move the current selection (one or more selected design objects) upwar",
    ),
    (
        "Shift+Ctrl+V",
        "Covered(smart_paste)",
        "component-editor,draftsman-editor,multi-board-assembly-editor,pcb-editors,schematic-editors",
        "Paste component definition(s) from the clipboard into the component de",
    ),
    (
        "Shift+Ctrl+X",
        "Covered(toggle_cross_select_mode)",
        "component-editor,pcb-editors,schematic-editors",
        "Cut the selected component definition(s) from the document and add the",
    ),
    (
        "Shift+Ctrl+Y",
        "Missing",
        "pcb-editors,schematic-editors",
        "Toggle the Cross Select Mode's Reposition selected component in PCB op",
    ),
    (
        "Shift+Ctrl+n(n=1-9)",
        "Mouse",
        "text-based-document-editors",
        "Store the current location of the text cursor into location marker n .",
    ),
    (
        "Shift+Ctrl+n(n=1to8)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Apply filtering based on the selection set in memory location n .",
    ),
    (
        "Shift+D",
        "Missing",
        "pcb-editors",
        "Toggle the display of the Delta coordinates within the Heads Up Displa",
    ),
    (
        "Shift+DownArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) downw",
    ),
    (
        "Shift+E",
        "Covered(toggle_electrical_grid)",
        "cam-editor,draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Toggle the display of the Extents Box. This box is used to display the",
    ),
    (
        "Shift+End",
        "Editor",
        "text-based-document-editors",
        "Extend a selection to the end of the current line from the current cur",
    ),
    (
        "Shift+F",
        "Covered(find_similar_objects)",
        "cam-editor,pcb-editors,schematic-editors",
        "Toggle the view of the document between active fill and outline sketch",
    ),
    (
        "Shift+F1",
        "Covered(show_current_command_shortcuts)",
        "pcb-editors,schematic-editors",
        "Access a menu that lists all valid shortcuts for the present stage of ",
    ),
    (
        "Shift+F12",
        "Covered(toggle_schematic_list_panel)",
        "pcb-editors,schematic-editors",
        "Toggle the display of the List panel ( PCB List or PCBLIB List panel) ",
    ),
    (
        "Shift+G",
        "Covered(cycle_snap_grid_backward)",
        "cam-editor,pcb-editors,schematic-editors",
        "Access the CAM Editor - Drawing Modes page of the Preferences dialog.",
    ),
    (
        "Shift+H",
        "Missing",
        "cam-editor,pcb-editors",
        "Toggle the highlighting of objects based on the current Dcode. In this",
    ),
    (
        "Shift+Home",
        "Editor",
        "text-based-document-editors",
        "Extend a selection to the beginning of the current line from the curre",
    ),
    (
        "Shift+LeftArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "Shift+M",
        "Editor",
        "cam-editor",
        "Measure and display the distance between any two points in the documen",
    ),
    (
        "Shift+MouseWheel",
        "Mouse",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors,simdata-editor",
        "Scroll horizontally within the design space. This is a default setting",
    ),
    (
        "Shift+N",
        "Editor",
        "cam-editor",
        "Obtain information with respect to a single selected net in the docume",
    ),
    (
        "Shift+P",
        "Editor",
        "cam-editor",
        "Redefine the display area about a specified point in the current docum",
    ),
    (
        "Shift+PageDown",
        "Covered(cycle_layer_backward)",
        "pcb-editors,text-based-document-editors",
        "Zoom-out, relative to the current cursor location and in progressively",
    ),
    (
        "Shift+PageUp",
        "Covered(cycle_layer_forward)",
        "pcb-editors,text-based-document-editors",
        "Zoom-in, relative to the current cursor location and in progressively ",
    ),
    (
        "Shift+R",
        "Missing",
        "pcb-editors",
        "Cycle through the currently enabled routing conflict resolution modes.",
    ),
    (
        "Shift+Right-Click,Hold&Drag",
        "Mouse",
        "multi-board-assembly-editor",
        "Pivot the design space view around the click location.",
    ),
    (
        "Shift+RightArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) to th",
    ),
    (
        "Shift+S",
        "Missing",
        "cam-editor,pcb-editors",
        "Toggle between the Off snap mode and the previously selected snap mode",
    ),
    (
        "Shift+Space",
        "Covered(rotate_clockwise)",
        "multi-board-assembly-editor",
        "Rotate source part of the mate clockwise.",
    ),
    (
        "Shift+Spacebar",
        "Covered(rotate_clockwise)",
        "draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Rotates the object being moved clockwise. Rotation is in increments of",
    ),
    (
        "Shift+T",
        "Missing",
        "cam-editor,pcb-editors",
        "Toggle translucent display mode ON or OFF. This mode displays objects ",
    ),
    (
        "Shift+Tab",
        "Covered(select_overlapped)",
        "draftsman-editor,pcb-editors,text-based-document-editors",
        "Switch between selection of a component and its overlapping designator",
    ),
    (
        "Shift+UpArrow",
        "Missing",
        "draftsman-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) upwar",
    ),
    (
        "Shift+V",
        "Missing",
        "cam-editor,pcb-editors",
        "Return the display to the previous view of the screen from having used",
    ),
    (
        "Shift+W",
        "Missing",
        "pcb-editors",
        "Choose the required track width from available predefined favorite rou",
    ),
    (
        "Shift+X",
        "Missing",
        "cam-editor,multi-board-assembly-editor,pcb-editors",
        "Convert a closed polyline to a solid polygon region.",
    ),
    (
        "Shift+Y",
        "Editor",
        "cam-editor,multi-board-assembly-editor",
        "Convert a closed polyline to a solid polygon.",
    ),
    (
        "Shift+Z",
        "Missing",
        "cam-editor,multi-board-assembly-editor,pcb-editors",
        "Convert a closed polyline to a CutOut polygon.",
    ),
    (
        "Shift+n(n=1to8)",
        "Mouse",
        "pcb-editors,schematic-editors",
        "Add the current selection to the selection already stored in memory lo",
    ),
    (
        "Space",
        "Covered(rotate_counterclockwise)",
        "multi-board-assembly-editor",
        "Rotate source part of the mate counterclockwise.",
    ),
    (
        "Spacebar",
        "Covered(rotate_counterclockwise)",
        "draftsman-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Rotates the object being moved counterclockwise. Rotation is in increm",
    ),
    (
        "T",
        "Missing",
        "schematic-editors",
        "Toggle IO Type while moving one or more selected Sheet Entries . Toggl",
    ),
    (
        "Tab",
        "Covered(placement_properties)",
        "pcb-editors,schematic-editors,text-based-document-editors",
        "With an initial object selected in the design, extend the selection to",
    ),
    (
        "UpArrow",
        "Missing",
        "draftsman-editor,multi-board-assembly-editor,pcb-editors,schematic-editors,simdata-editor,text-based-document-editors",
        "Move the current selection (one or more selected design objects) upwar",
    ),
    (
        "V",
        "Missing",
        "schematic-editors",
        "Reverse order while moving two or more selected Sheet Entries .",
    ),
    (
        "X",
        "Covered(mirror_x)",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "The Export sub-menu (from the main File menu).",
    ),
    (
        "Y",
        "Covered(mirror_y)",
        "draftsman-editor,multi-board-assembly-editor,multi-board-schematic-editor,pcb-editors,schematic-editors",
        "Mirror the object being moved along the Y-axis.",
    ),
    (
        "Z",
        "Missing",
        "cam-editor,draftsman-editor,multi-board-assembly-editor,pcb-editors,schematic-editors,simdata-editor",
        "A pop-up menu with zoom commands.",
    ),
    (
        "[",
        "Missing",
        "pcb-editors",
        "Decrease the masking level, which increases the extent of dimming in t",
    ),
    (
        "]",
        "Missing",
        "pcb-editors",
        "Increase the masking level, which decreases the extent of dimming in t",
    ),
];

/// Canonicalise a chord for comparison: strip whitespace, map Altium's
/// spellings (PgUp/PgDn/Spacebar/Esc) onto Oxide's KeyToken names, and
/// sort modifiers into Ctrl+Shift+Alt order.
fn norm_chord(chord: &str) -> String {
    let mut s = chord.to_string();
    for (from, to) in [
        ("PgUp", "PageUp"),
        ("PgDn", "PageDown"),
        ("Double-Click", "DoubleClick"),
        ("Right-Click", "RightClick"),
    ] {
        s = s.replace(from, to);
    }
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    // Token-exact spelling normalisation (substring replace would corrupt
    // "Escape" via "Esc" -> "Escape").
    let compact: Vec<String> = compact
        .split('+')
        .map(|tok| match tok {
            "Esc" => "Escape".to_string(),
            "Spacebar" => "Space".to_string(),
            other => other.to_string(),
        })
        .collect();
    let compact = compact.join("+");
    let mut parts: Vec<&str> = compact.split('+').collect();
    if parts.len() > 1 {
        let order = |m: &str| match m {
            "Ctrl" => 0,
            "Shift" => 1,
            "Alt" => 2,
            _ => 9,
        };
        parts.sort_by_key(|p| order(p));
    }
    parts.join("+")
}

/// Parse `"chord" = "command_id"` pairs out of the bundled altium.toml.
fn altium_toml_bindings() -> Vec<(String, String)> {
    let src = include_str!("../../assets/keyboard-shortcuts/altium.toml");
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix('"')
            && let Some(q) = rest.find('"')
        {
            let chord = &rest[..q];
            let after = &rest[q + 1..];
            if let Some(open) = after.find('"')
                && let Some(close) = after[open + 1..].find('"')
            {
                let id = &after[open + 1..open + 1 + close];
                out.push((norm_chord(chord), id.to_string()));
            }
        }
    }
    out
}

#[test]
fn altium_profile_covers_every_agreed_chord() {
    let bindings = altium_toml_bindings();
    let map: std::collections::HashMap<&str, &str> = bindings
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let mut failures = Vec::new();
    let mut covered = 0usize;
    for (chord, bucket, _docs, _desc) in DOC_CHORDS {
        if let Some(id) = bucket
            .strip_prefix("Covered(")
            .and_then(|s| s.strip_suffix(')'))
        {
            covered += 1;
            match map.get(norm_chord(chord).as_str()) {
                Some(mapped) if *mapped == id => {}
                Some(other) => failures.push(format!(
                    "{chord}: profile maps to `{other}`, fixture expects `{id}`"
                )),
                None => failures.push(format!("{chord}: missing from altium.toml")),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {covered} covered chords drifted from the fixture:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn missing_chord_ratchet_does_not_grow() {
    let missing: Vec<&str> = DOC_CHORDS
        .iter()
        .filter(|(_, b, _, _)| *b == "Missing")
        .map(|(c, _, _, _)| *c)
        .collect();
    // Baseline at Phase 2.1: 82 documented chords with no Oxide binding
    // (single-key menu accessors A/B/C/I/J/K/L/N/O/R/S/T/V/Z, in-command
    // modifiers like Shift+W track width, routing-context digits, etc.).
    // Wire a gap and LOWER this number; add a chord and raise it
    // deliberately in the same commit that updates the docs sync.
    assert!(
        missing.len() <= 82,
        "missing-chord count grew to {}: {:?}",
        missing.len(),
        missing
    );
}

#[test]
fn phase23_bindings_resolve_in_compiled_keymap() {
    let set = ShortcutProfileSet::built_ins().unwrap();
    assert_eq!(
        set.active_profile().id,
        "altium",
        "fresh install defaults to the Altium profile"
    );
    let keymap = set.compile_active();
    let stroke = |mods: Modifiers, key: KeyToken| KeyStroke {
        modifiers: mods,
        key,
    };
    type Case = (&'static str, Vec<KeyStroke>, &'static str);
    let cases: &[Case] = &[
        (
            "P V",
            vec![
                stroke(Modifiers::default(), KeyToken::Character("p".into())),
                stroke(Modifiers::default(), KeyToken::Character("v".into())),
            ],
            "place_via",
        ),
        (
            "D R",
            vec![
                stroke(Modifiers::default(), KeyToken::Character("d".into())),
                stroke(Modifiers::default(), KeyToken::Character("r".into())),
            ],
            "open_rules_wizard",
        ),
        (
            "M",
            vec![stroke(
                Modifiers::default(),
                KeyToken::Character("m".into()),
            )],
            "move_object",
        ),
        (
            "Ctrl+E",
            vec![stroke(
                Modifiers {
                    ctrl: true,
                    ..Default::default()
                },
                KeyToken::Character("e".into()),
            )],
            "delete_selection",
        ),
        (
            "Ctrl+Home",
            vec![stroke(
                Modifiers {
                    ctrl: true,
                    ..Default::default()
                },
                KeyToken::Home,
            )],
            "zoom_to_all_objects",
        ),
        (
            "Ctrl+Alt+2",
            vec![stroke(
                Modifiers {
                    ctrl: true,
                    alt: true,
                    ..Default::default()
                },
                KeyToken::Character("2".into()),
            )],
            "view_layout_2d",
        ),
        (
            "Ctrl+Alt+3",
            vec![stroke(
                Modifiers {
                    ctrl: true,
                    alt: true,
                    ..Default::default()
                },
                KeyToken::Character("3".into()),
            )],
            "view_layout_3d",
        ),
        (
            "Shift+Ctrl+G",
            vec![stroke(
                Modifiers {
                    shift: true,
                    ctrl: true,
                    ..Default::default()
                },
                KeyToken::Character("g".into()),
            )],
            "toggle_visible_grid",
        ),
        (
            "P W",
            vec![
                stroke(Modifiers::default(), KeyToken::Character("p".into())),
                stroke(Modifiers::default(), KeyToken::Character("w".into())),
            ],
            "place_wire",
        ),
    ];
    for case in cases {
        let (chord, strokes, expected) = (case.0, case.1.clone(), case.2);
        let lookup = keymap.lookup(&strokes, &[ShortcutContext::Global]);
        let got = lookup.command.map(|c| c.as_str().to_string());
        assert_eq!(
            got.as_deref(),
            Some(expected),
            "chord `{chord}` must resolve to `{expected}`"
        );
    }
}

#[test]
fn bridge_resolves_phase23_command_ids() {
    type Case = (&'static str, fn(&Message) -> bool);
    let cases: &[Case] = &[
        ("place_via", |m| {
            matches!(m, Message::Menu(MenuMessage::PlacePcbVia))
        }),
        ("view_layout_2d", |m| {
            matches!(m, Message::Ui(UiMsg::SetFlythrough(false)))
        }),
        ("view_layout_3d", |m| {
            matches!(m, Message::Ui(UiMsg::SetFlythrough(true)))
        }),
        ("open_rules_wizard", |m| {
            matches!(
                m,
                Message::Overlay(OverlayMsg::OpenPanel(PanelKind::NetClasses))
            )
        }),
    ];
    for case in cases {
        let (id, predicate) = (case.0, case.1);
        let command =
            AppCommandId::new(id).unwrap_or_else(|e| panic!("{id} must be a catalog id: {e}"));
        let msg = crate::app::command::bridge::resolve(&command)
            .unwrap_or_else(|| panic!("bridge must resolve `{id}`"));
        assert!(
            predicate(&msg),
            "`{id}` must resolve to the expected message, got {msg:?}"
        );
    }
}

#[test]
fn bridge_resolves_p19_p20_command_ids() {
    // P19 — interactive length tuning + diff-pair routing;
    // P20 — teardrops + via-type picker. Every id must exist in the
    // catalog and resolve through the bridge to its menu handler.
    type Case = (&'static str, fn(&Message) -> bool);
    let cases: &[Case] = &[
        ("start_length_tuning", |m| {
            matches!(m, Message::Menu(MenuMessage::RouteLengthTuning))
        }),
        ("route_diff_pair", |m| {
            matches!(m, Message::Menu(MenuMessage::RouteDiffPair))
        }),
        ("route_teardrops", |m| {
            matches!(m, Message::Menu(MenuMessage::RouteTeardrops))
        }),
        ("cycle_via_type", |m| {
            matches!(m, Message::Menu(MenuMessage::CycleViaType))
        }),
    ];
    for case in cases {
        let (id, predicate) = (case.0, case.1);
        let command =
            AppCommandId::new(id).unwrap_or_else(|e| panic!("{id} must be a catalog id: {e}"));
        let msg = crate::app::command::bridge::resolve(&command)
            .unwrap_or_else(|| panic!("bridge must resolve `{id}`"));
        assert!(
            predicate(&msg),
            "`{id}` must resolve to the expected message, got {msg:?}"
        );
    }
}

#[test]
fn via_type_picker_cycles_and_placement_follows_it() {
    // P20 — the via-type picker cycles Through → Blind → Buried →
    // Micro → Through, and the canvas placement path reads the
    // selection (interaction_state.via_type).
    let (mut app, _) = Oxide::new();
    use oxide_types::pcb::ViaType;
    assert_eq!(
        app.interaction_state.via_type,
        ViaType::Through,
        "default via type is Through"
    );
    let mut cycle = || {
        drop(app.update(Message::Menu(MenuMessage::CycleViaType)));
        app.interaction_state.via_type
    };
    assert_eq!(cycle(), ViaType::Blind);
    assert_eq!(cycle(), ViaType::Buried);
    assert_eq!(cycle(), ViaType::Micro);
    assert_eq!(cycle(), ViaType::Through, "the cycle wraps");
}

#[test]
fn e2e_five_chords_drive_the_app() {
    // Route the five Phase 2.3 chords through the real key dispatch and
    // assert the resulting app state — the same `route_key` path the
    // window's keyboard subscription uses.
    use iced::keyboard;
    let (mut app, _boot) = Oxide::new();
    app.ui_state.first_run_tour_open = false;
    let w = app.ui_state.main_window_id.expect("main window");
    let press = |key: keyboard::Key, modifiers: keyboard::Modifiers| keyboard::Event::KeyPressed {
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        key: key.clone(),
        modified_key: key,
        location: keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    };
    // 1. Ctrl+W → interactive routing tool.
    let msg = app.route_key(
        w,
        &press(
            keyboard::Key::Character("w".into()),
            keyboard::Modifiers::CTRL,
        ),
    );
    let _ = app.update(msg.unwrap());
    assert!(
        matches!(app.interaction_state.current_tool, crate::app::Tool::Wire),
        "Ctrl+W arms the Wire tool"
    );
    // 2. Escape → cancels back to Select.
    let msg = app.route_key(
        w,
        &press(
            keyboard::Key::Named(keyboard::key::Named::Escape),
            keyboard::Modifiers::default(),
        ),
    );
    let _ = app.update(msg.unwrap());
    assert!(
        matches!(app.interaction_state.current_tool, crate::app::Tool::Select),
        "Escape returns to Select"
    );
    // 3. F9 → DRC runs.
    let msg = app.route_key(
        w,
        &press(
            keyboard::Key::Named(keyboard::key::Named::F9),
            keyboard::Modifiers::default(),
        ),
    );
    let _ = app.update(msg.unwrap());
    // 4. Ctrl+Alt+3 → 3D layout mode.
    let msg = app.route_key(
        w,
        &press(
            keyboard::Key::Character("3".into()),
            keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT,
        ),
    );
    let _ = app.update(msg.unwrap());
    assert!(
        app.ui_state.flythrough,
        "Ctrl+Alt+3 must enter 3D layout mode"
    );
    // 5. Ctrl+Alt+2 → back to 2D.
    let msg = app.route_key(
        w,
        &press(
            keyboard::Key::Character("2".into()),
            keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT,
        ),
    );
    let _ = app.update(msg.unwrap());
    assert!(
        !app.ui_state.flythrough,
        "Ctrl+Alt+2 must return to 2D layout mode"
    );
}
