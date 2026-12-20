//! Phase J2 — Assembly Variant Manager widget-tree gates.
//!
//! The variant panel is J2's judge surface ("variants render golden"):
//! it must mount, `VariantSelect` must switch the active variant, the
//! DNP list must render in deterministic (sorted) order, the
//! selection-driven DNP toggle must edit the active variant, and
//! `Export Variant BOM` must report through the panel status.

use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{PanelKind, PanelMsg};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

#[test]
fn variants_panel_mounts_and_shows_the_active_variant() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(panels_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree

    assert!(
        sim.find("Assembly Variant Manager").is_ok(),
        "the panel must mount its header"
    );
    assert!(
        sim.find("Base Configuration").is_ok(),
        "the default active variant (Base Configuration) must show in the header"
    );
    assert!(
        sim.find("All components fitted in this variant.").is_ok(),
        "the base variant fits everything — the empty-DNP message must render"
    );
    // The action buttons are live rows, not stubs.
    assert!(
        sim.find("Toggle DNP on Selection").is_ok(),
        "the DNP toggle button must render"
    );
    assert!(
        sim.find("Export Variant BOM").is_ok(),
        "the variant BOM export button must render"
    );
}

#[test]
fn variant_select_switches_active_variant_and_renders_its_dnp_list() {
    let (mut app, _) = Oxide::new();
    dispatch(&mut app, PanelMsg::VariantSelect(1));

    assert_eq!(
        app.document_state
            .panel_ctx
            .variant_state
            .active_variant()
            .name,
        "Economy / Cost Down",
        "VariantSelect(1) must switch to the cost-down variant"
    );
    assert_eq!(
        app.document_state.panel_ctx.variant_state.status,
        "Active Variant: Economy / Cost Down"
    );

    let mut sim = iced_test::simulator(panels_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    assert!(
        sim.find("Economy / Cost Down").is_ok(),
        "the header must show the newly active variant"
    );
    // J1 + U5 are DNP in the cost-down variant; the list renders sorted
    // (the view sorts — HashSet order would flake the golden).
    assert!(
        sim.find("DNP List: J1, U5").is_ok(),
        "the DNP list must render both not-fitted references in sorted order"
    );
    assert!(
        sim.find("Not Fitted (DNP): 2 components").is_ok(),
        "the DNP count must reflect the variant"
    );
}

#[test]
fn variant_toggle_dnp_edits_the_selection_driven_set() {
    let (mut app, _) = Oxide::new();
    // A PCB engine with one selected footprint named "R1" — the toggle
    // reads `item.name`, splits on ':' and toggles that reference.
    let board = oxide_types::pcb::PcbBoard {
        footprints: vec![oxide_types::pcb::Footprint {
            uuid: uuid::Uuid::new_v4(),
            reference: "R1".to_string(),
            ..oxide_types::pcb::Footprint::default()
        }],
        ..oxide_types::pcb::PcbBoard::default()
    };
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("variants.snxpcb"),
        title: "variants.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    app.active_pcb_engine_mut()
        .expect("PCB engine live")
        .set_selection(vec![oxide_engine::pcb::SelectedPcbItem {
            uuid: uuid::Uuid::new_v4(),
            kind: oxide_engine::pcb::SelectedPcbKind::Footprint,
            name: Some("R1".to_string()),
        }]);

    dispatch(&mut app, PanelMsg::VariantToggleDnpSelected);
    assert!(
        app.document_state
            .panel_ctx
            .variant_state
            .active_variant()
            .is_dnp("R1"),
        "the selection-driven toggle must mark R1 not-fitted"
    );
    assert!(
        app.document_state
            .panel_ctx
            .variant_state
            .status
            .contains("Updated: 1 components DNP"),
        "the status line must report the new DNP count"
    );
}

#[test]
fn variant_export_bom_reports_through_the_status_line() {
    let (mut app, _) = Oxide::new();
    dispatch(&mut app, PanelMsg::VariantSelect(1));
    dispatch(&mut app, PanelMsg::VariantExportBom);
    assert_eq!(
        app.document_state.panel_ctx.variant_state.status, "Exported BOM for Economy / Cost Down",
        "the export must report through the panel status"
    );
}

/// Render the Variants panel the way the dock does.
fn panels_view(app: &Oxide) -> iced::Element<'_, PanelMsg, iced::Theme, iced::Renderer> {
    oxide_app::panels::view_panel(PanelKind::Variants, &app.document_state.panel_ctx)
}
