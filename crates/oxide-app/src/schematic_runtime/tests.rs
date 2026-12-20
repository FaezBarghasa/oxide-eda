use super::*;

fn empty_snapshot() -> SchematicRenderSnapshot {
    SchematicRenderSnapshot {
        uuid: uuid::Uuid::nil(),
        version: 1,
        generator: "oxide-test".into(),
        generator_version: "0.0.0".into(),
        paper_size: "A4".into(),
        root_sheet_page: "1".into(),
        symbols: Vec::new(),
        wires: Vec::new(),
        junctions: Vec::new(),
        labels: Vec::new(),
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    }
}

#[test]
fn hit_test_wire_uses_segment_tolerance() {
    let mut snapshot = empty_snapshot();
    let wire_uuid = uuid::Uuid::new_v4();
    snapshot.wires.push(oxide_types::schematic::Wire {
        uuid: wire_uuid,
        start: Point::new(0.0, 0.0),
        end: Point::new(10.0, 0.0),
        stroke_width: 0.15,
    });

    let hit = hit_test::hit_test(&snapshot, 5.0, 0.08);
    assert_eq!(hit, Some(SelectedItem::new(wire_uuid, SelectedKind::Wire)));
}

#[test]
fn hit_test_rect_mode_distinguishes_inside_and_touching() {
    let mut snapshot = empty_snapshot();
    let wire_uuid = uuid::Uuid::new_v4();
    snapshot.wires.push(oxide_types::schematic::Wire {
        uuid: wire_uuid,
        start: Point::new(-4.0, 0.0),
        end: Point::new(4.0, 0.0),
        stroke_width: 0.15,
    });

    let rect = Aabb::new(0.0, -0.2, 2.0, 0.2);
    let inside = hit_test::hit_test_rect_mode(&snapshot, &rect, hit_test::SelectionMode::Inside);
    let touching =
        hit_test::hit_test_rect_mode(&snapshot, &rect, hit_test::SelectionMode::Touching);

    assert!(!inside.contains(&SelectedItem::new(wire_uuid, SelectedKind::Wire)));
    assert!(touching.contains(&SelectedItem::new(wire_uuid, SelectedKind::Wire)));
}

#[test]
fn hit_test_polygon_selects_wire_and_label_by_anchor() {
    let mut snapshot = empty_snapshot();
    let wire_uuid = uuid::Uuid::new_v4();
    let label_uuid = uuid::Uuid::new_v4();

    snapshot.wires.push(oxide_types::schematic::Wire {
        uuid: wire_uuid,
        start: Point::new(1.0, 1.0),
        end: Point::new(9.0, 1.0),
        stroke_width: 0.15,
    });
    snapshot.labels.push(Label {
        uuid: label_uuid,
        text: "NET_MAIN".into(),
        position: Point::new(4.0, 4.0),
        rotation: 0.0,
        label_type: LabelType::Net,
        shape: String::new(),
        font_size: oxide_types::schematic::SCHEMATIC_TEXT_MM,
        justify: HAlign::Left,
        justify_v: VAlign::Bottom,
    });

    let polygon = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 8.0), (0.0, 8.0)];
    let hits = hit_test::hit_test_polygon(&snapshot, &polygon);

    assert!(hits.contains(&SelectedItem::new(wire_uuid, SelectedKind::Wire)));
    assert!(hits.contains(&SelectedItem::new(label_uuid, SelectedKind::Label)));
}

/// J5 render precedence: a uuid in `net_highlight` paints `colors.selection`
/// for BOTH wires and junctions, beating the per-wire colour overrides and
/// the theme defaults; a uuid outside the highlight keeps its override (or
/// the theme colour). This is the contract `UiState.net_highlight` relies on
/// — the handler only sets the set, the renderer decides the pixels.
#[test]
fn net_highlight_paints_selection_color_over_overrides_and_theme() {
    let mut snapshot = empty_snapshot();
    let w_hi = uuid::Uuid::new_v4();
    let w_lo = uuid::Uuid::new_v4();
    let j_hi = uuid::Uuid::new_v4();
    let j_lo = uuid::Uuid::new_v4();

    snapshot.wires.push(oxide_types::schematic::Wire {
        uuid: w_hi,
        start: Point::new(0.0, 0.0),
        end: Point::new(10.0, 0.0),
        stroke_width: 0.15,
    });
    snapshot.wires.push(oxide_types::schematic::Wire {
        uuid: w_lo,
        start: Point::new(0.0, 5.0),
        end: Point::new(10.0, 5.0),
        stroke_width: 0.15,
    });
    snapshot.junctions.push(oxide_types::schematic::Junction {
        uuid: j_hi,
        position: Point::new(10.0, 0.0),
        diameter: 0.0,
        minted: false,
    });
    snapshot.junctions.push(oxide_types::schematic::Junction {
        uuid: j_lo,
        position: Point::new(10.0, 5.0),
        diameter: 0.0,
        minted: false,
    });

    let highlight: HashSet<uuid::Uuid> = [w_hi, j_hi].into_iter().collect();
    let overrides: HashMap<uuid::Uuid, ThemeColor> = [(
        w_lo,
        ThemeColor {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
    )]
    .into_iter()
    .collect();
    let colors = oxide_types::theme::canvas_colors(oxide_types::theme::ThemeId::Oxide);
    let transform = ScreenTransform {
        offset_x: 0.0,
        offset_y: 0.0,
        scale: 1.0,
    };
    let bounds = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(1000.0, 1000.0));

    let rendered = build_renderer_snapshot(
        &snapshot,
        &transform,
        &colors,
        bounds,
        None,
        Some(&overrides),
        Some(&highlight),
    );

    let wire_color = |id: uuid::Uuid| {
        rendered
            .wires
            .iter()
            .find(|w| w.id == renderer_id(id))
            .and_then(|w| w.explicit_color)
    };
    assert_eq!(
        wire_color(w_hi),
        Some(to_rgba(to_iced(&colors.selection))),
        "a highlighted wire paints the selection colour"
    );
    assert_eq!(
        wire_color(w_lo),
        Some(to_rgba(to_iced(&ThemeColor {
            r: 255,
            g: 0,
            b: 0,
            a: 255
        }))),
        "a non-highlighted wire keeps its per-wire override colour"
    );

    let junction_color = |cx: f32, cy: f32| {
        rendered
            .junctions
            .iter()
            .find(|j| j.center[0] == cx && j.center[1] == cy)
            .map(|j| j.color)
    };
    assert_eq!(
        junction_color(10.0, 0.0),
        Some(to_rgba(to_iced(&colors.selection))),
        "a highlighted junction paints the selection colour"
    );
    assert_eq!(
        junction_color(10.0, 5.0),
        Some(to_rgba(to_iced(&colors.junction))),
        "a non-highlighted junction keeps the theme junction colour"
    );
}
