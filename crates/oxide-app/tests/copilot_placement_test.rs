//! I4 generative-placement widget-tree + behaviour gates (H2H-PLAN §I).
//!
//! Gates:
//! 1. The Copilot panel mounts the "Generative Placement (local)"
//!    section with its Apply button (widget-tree).
//! 2. **The accept-flow drives a real edit**: with a PCB open whose
//!    footprints sit in bad manual positions, `ApplyPlacementProposals`
//!    pulls connected components toward their neighbours through the
//!    mutation gateway — the hard invariant (AI proposes, the
//!    accept-flow mutates) is exercised end-to-end.

use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};
use oxide_types::pcb::{Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point};
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

/// A board whose connected footprints sit in deliberately bad manual
/// positions (the I4 criterion's scattered start).
fn scattered_board() -> PcbBoard {
    let fp = |reference: &str, x: f64, y: f64, net: u32, net_name: &str| Footprint {
        uuid: Uuid::new_v4(),
        reference: reference.to_string(),
        value: String::new(),
        footprint_id: String::new(),
        position: Point::new(x, y),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: net,
                name: net_name.to_string(),
            }),
            roundrect_ratio: 0.0,
            testpoint: Default::default(),
        }],
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    };
    // U1+U2 share GND but sit in opposite corners; J1 shares VCC with U1.
    PcbBoard {
        nets: vec![
            NetDef {
                number: 1,
                name: "GND".to_string(),
            },
            NetDef {
                number: 2,
                name: "VCC".to_string(),
            },
        ],
        footprints: vec![
            fp("U1", 10.0, 10.0, 1, "GND"),
            fp("U2", 90.0, 90.0, 1, "GND"),
            fp("J1", 10.0, 90.0, 2, "VCC"),
        ],
        ..PcbBoard::default()
    }
}

#[test]
fn test_apply_via_advice_places_real_vias() {
    let (mut app, _) = Oxide::new();
    // A board whose GND net spans two copper layers — the ViaPlanner
    // must flag it, and the accept-flow must place a real via.
    let mut board = scattered_board();
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 0,
        name: "TopCopper".to_string(),
        layer_type: "signal".to_string(),
    });
    board.layers.push(oxide_types::pcb::LayerDef {
        id: 1,
        name: "BottomCopper".to_string(),
        layer_type: "signal".to_string(),
    });
    // U2's pad sits on BottomCopper; U1's on TopCopper — GND spans both.
    if let Some(u2) = board.footprints.iter_mut().find(|f| f.reference == "U2")
        && let Some(pad) = u2.pads.first_mut()
    {
        pad.layers = vec!["BottomCopper".to_string()];
    }
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("via.snxpcb"),
        title: "via.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(app.has_active_pcb(), "the board must open");

    let advice = app.document_state.panel_ctx.via_advice.clone();
    assert!(
        advice.iter().any(|a| a.net == "GND"),
        "the multi-layer GND net must be flagged: {:?}",
        advice.iter().map(|a| &a.net).collect::<Vec<_>>()
    );

    let vias_before = app.active_pcb().map(|b| b.vias.len()).unwrap_or(0);
    drop(app.update(Message::Dock(DockMessage::Panel(PanelMsg::ApplyViaAdvice))));
    let vias_after = app.active_pcb().map(|b| b.vias.len()).unwrap_or(0);
    assert!(
        vias_after > vias_before,
        "the accept-flow must place real vias: {} → {}",
        vias_before,
        vias_after
    );
}

#[test]
fn test_copilot_placement_section_mounts() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(panels::view_panel(
        PanelKind::Copilot,
        &app.document_state.panel_ctx,
    ));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    assert!(
        sim.find("Generative Placement (local)").is_ok(),
        "the placement section must mount its header"
    );
    assert!(
        sim.find("Apply Placement Proposals").is_ok(),
        "the accept-flow button must mount"
    );
}

#[test]
fn test_apply_placement_proposals_drives_a_real_edit() {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("placement.snxpcb"),
        title: "placement.snxpcb".to_string(),
        result: Ok(Box::new(scattered_board())),
    })));
    assert!(app.has_active_pcb(), "the board must open");

    // The open flow refreshes the panel context (open_pcb_tab →
    // apply_loaded_pcb_document(refresh_panel_ctx: true)), so the
    // proposals are already synced from the live board.
    let proposals = app.document_state.panel_ctx.placement_proposals.clone();
    assert_eq!(
        proposals.len(),
        3,
        "every footprint gets a proposal: {:?}",
        proposals.len()
    );

    // Record U2's manual position, apply the accept-flow, verify the
    // mutation gateway moved it.
    let u2_before = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U2"))
        .map(|f| f.position)
        .expect("U2 exists");

    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::ApplyPlacementProposals,
    ))));

    let u2_after = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U2"))
        .map(|f| f.position)
        .expect("U2 exists");
    assert!(
        u2_after.x != u2_before.x || u2_after.y != u2_before.y,
        "the accept-flow must move the connected component: ({}, {}) → ({}, {})",
        u2_before.x,
        u2_before.y,
        u2_after.x,
        u2_after.y
    );

    // The accept-flow handler refreshes the context itself; the
    // designator survives the edit.
    let u2_ref = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().position(|f| f.reference == "U2"));
    assert!(u2_ref.is_some(), "the edit kept the designator");
}
