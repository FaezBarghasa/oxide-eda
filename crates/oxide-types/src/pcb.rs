use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::property::PcbProperty;

pub use crate::schematic::Point;

// ---------------------------------------------------------------------------
// PCB domain constants
// ---------------------------------------------------------------------------

/// Standard PCB board thickness in mm (1.6 mm = 63 mil).
pub const PCB_DEFAULT_THICKNESS_MM: f64 = 1.6;

/// Default PCB grid size in mm (1.27 mm = 50 mil).
pub const PCB_GRID_MM: f64 = 1.27;

/// Default trace / segment width in mm (0.25 mm = ~10 mil).
pub const PCB_DEFAULT_TRACE_WIDTH_MM: f64 = 0.25;

/// Minimum trace width fallback in mm (0.1 mm = ~4 mil).
pub const PCB_TRACK_MIN_MM: f64 = 0.1;

/// Default via finished-hole diameter in mm (0.6 mm = ~24 mil).
pub const PCB_DEFAULT_VIA_DIAMETER_MM: f64 = 0.6;

/// Default via drill diameter in mm (0.3 mm = ~12 mil).
pub const PCB_DEFAULT_VIA_DRILL_MM: f64 = 0.3;

/// Minimum via diameter fallback in mm (0.4 mm = ~16 mil).
pub const PCB_VIA_MIN_DIAMETER_MM: f64 = 0.4;

/// Minimum via drill fallback in mm (0.2 mm = ~8 mil).
pub const PCB_VIA_MIN_DRILL_MM: f64 = 0.2;

/// Default design-rule clearance in mm (0.2 mm = ~8 mil).
pub const PCB_DEFAULT_CLEARANCE_MM: f64 = 0.2;

/// Default copper-zone minimum fill thickness in mm (0.254 mm = 10 mil).
pub const PCB_ZONE_MIN_THICKNESS_MM: f64 = 0.254;

/// Default copper-zone thermal relief gap in mm (0.508 mm = 20 mil).
pub const PCB_THERMAL_GAP_MM: f64 = 0.508;

/// Default copper-zone thermal bridge width in mm (0.254 mm = 10 mil).
pub const PCB_THERMAL_BRIDGE_MM: f64 = 0.254;

/// Default graphic / silkscreen line width in mm (0.1 mm = ~4 mil).
pub const PCB_DEFAULT_GRAPHIC_WIDTH_MM: f64 = 0.1;

/// Default pad size (width and height) in mm (1.0 mm = ~39 mil).
pub const PCB_DEFAULT_PAD_SIZE_MM: f64 = 1.0;

/// Default PCB text / fp_text font size in mm (1.0 mm = ~39 mil).
pub const PCB_DEFAULT_TEXT_SIZE_MM: f64 = 1.0;

/// Stroke thickness for PCB text in mm (0.15 mm = ~6 mil).
pub const PCB_TEXT_THICKNESS_MM: f64 = 0.15;

/// Vertical offset for auto-placed Reference / Value fp_text in mm (2.0 mm = ~79 mil).
pub const PCB_FP_TEXT_OFFSET_MM: f64 = 2.0;

// ---------------------------------------------------------------------------
// Pad / Via enums
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadType {
    #[default]
    Thru,
    Smd,
    Connect,
    NpThru,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadShape {
    #[default]
    Circle,
    Rect,
    Oval,
    Trapezoid,
    RoundRect,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViaType {
    #[default]
    Through,
    Blind,
    Buried,
    Micro,
}

/// Physical layer span for HDI and multi-layer vias (Phase 1.1 / 4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ViaSpan {
    pub start_layer: u8,
    pub end_layer: u8,
}

impl ViaSpan {
    pub fn new(start_layer: u8, end_layer: u8) -> Self {
        Self {
            start_layer,
            end_layer,
        }
    }
}

// ---------------------------------------------------------------------------
// Layer definition
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDef {
    pub id: u8,
    pub name: String,
    pub layer_type: String,
}

impl LayerDef {
    /// True when this layer represents physical copper (`*.Cu`, signal, power,
    /// mixed, or Altium top/bottom/mid/internal-plane copper layers).
    pub fn is_copper(&self) -> bool {
        let name = self.name.to_ascii_lowercase();
        let kind = self.layer_type.to_ascii_lowercase();
        kind == "signal"
            || kind == "power"
            || kind == "mixed"
            || name.ends_with(".cu")
            || name.contains("top layer")
            || name.contains("bottom layer")
            || name.contains("mid layer")
            || name.contains("internal plane")
    }
}

/// Rigid-flex substack (OrCAD `Manage Bends`, H2H-PLAN B3): a group
/// of layers that flex together in a flex region, with its IPC-2223
/// bend parameters. The bend solver is `oxide_physics::kinematics`;
/// the 3D folding renderer is `oxide_renderer::rigid_flex`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlexSubstack {
    pub name: String,
    /// Layer names (matching `PcbBoard::layers`) that flex together.
    pub layers: Vec<String>,
    /// Minimum bend radius in mm (IPC-2223: static R/t ≥ 10, dynamic
    /// R/t ≥ 20 — `is_dynamic` picks the rule in the solver).
    pub min_bend_radius_mm: f64,
    /// True when the region flexes in service (dynamic) rather than
    /// once at assembly (static).
    pub is_dynamic: bool,
}

// ---------------------------------------------------------------------------
// PCB setup
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcbSetup {
    #[serde(default)]
    pub grid_size: f64,
    #[serde(default)]
    pub trace_width: f64,
    #[serde(default)]
    pub via_diameter: f64,
    #[serde(default)]
    pub via_drill: f64,
    #[serde(default)]
    pub clearance: f64,
    #[serde(default)]
    pub track_min_width: f64,
    #[serde(default)]
    pub via_min_diameter: f64,
    #[serde(default)]
    pub via_min_drill: f64,
}

// ---------------------------------------------------------------------------
// Net definition
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetDef {
    pub number: u32,
    pub name: String,
}

// ---------------------------------------------------------------------------
// Drill definition
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrillDef {
    pub diameter: f64,
    #[serde(default)]
    pub shape: String,
}

// ---------------------------------------------------------------------------
// Pad net reference
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PadNet {
    pub number: u32,
    pub name: String,
}

// ---------------------------------------------------------------------------
// Testpoint attribute (AD `adding-testpoints.md`)
// ---------------------------------------------------------------------------

/// A pad's testpoint attribute. AD marks testpoint pads explicitly;
/// the Testpoint Manager panel lists every pad carrying one, falling
/// back to its thru-hole heuristic when no attribute is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestpointKind {
    /// Not a testpoint (default).
    #[default]
    None,
    /// Testpoint accessible on the component side only.
    Connect,
    /// Testpoint accessible from both sides (thru).
    Thru,
}

impl TestpointKind {
    /// Cycle None → Connect → Thru → None (Properties-panel button).
    pub fn next(self) -> Self {
        match self {
            TestpointKind::None => TestpointKind::Connect,
            TestpointKind::Connect => TestpointKind::Thru,
            TestpointKind::Thru => TestpointKind::None,
        }
    }

    /// Display label for panels / Properties.
    pub fn label(self) -> &'static str {
        match self {
            TestpointKind::None => "None",
            TestpointKind::Connect => "Connect",
            TestpointKind::Thru => "Thru",
        }
    }
}

// ---------------------------------------------------------------------------
// Pad
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pad {
    pub uuid: Uuid,
    #[serde(default)]
    pub number: String,
    pub pad_type: PadType,
    pub shape: PadShape,
    pub position: Point,
    pub size: Point,
    pub drill: Option<DrillDef>,
    #[serde(default)]
    pub layers: Vec<String>,
    pub net: Option<PadNet>,
    #[serde(default)]
    pub roundrect_ratio: f64,
    /// Testpoint attribute (P1 #9): `None` = not a testpoint. The
    /// Testpoint Manager prefers explicitly-marked pads over its
    /// thru-hole heuristic when any pad carries an attribute.
    #[serde(default)]
    pub testpoint: TestpointKind,
}

// ---------------------------------------------------------------------------
// Footprint graphic
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FpGraphic {
    #[serde(default)]
    pub graphic_type: String,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub width: f64,
    pub start: Option<Point>,
    pub end: Option<Point>,
    pub center: Option<Point>,
    pub mid: Option<Point>,
    #[serde(default)]
    pub radius: f64,
    #[serde(default)]
    pub points: Vec<Point>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub font_size: f64,
    pub position: Option<Point>,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub fill: String,
}

// ---------------------------------------------------------------------------
// Footprint
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Footprint {
    pub uuid: Uuid,
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub footprint_id: String,
    pub position: Point,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub pads: Vec<Pad>,
    #[serde(default)]
    pub graphics: Vec<FpGraphic>,
    #[serde(default)]
    pub properties: Vec<PcbProperty>,
    /// 3D body objects (H2H-PLAN B3) — the library's `Body3D` carried
    /// onto the board footprint so the 3D viewport and `oxide-cli
    /// render` extrude what the library says. Empty = pad-derived
    /// fallback body (the pre-B3 behaviour).
    #[serde(default)]
    pub bodies: Vec<crate::bodies::Body3D>,
    /// Embedded-component cavity (P1 #5, AD `embedded-components.md`):
    /// a routed pocket in the core laminate the component sits in.
    /// `None` = surface-mount on copper. Geometry is footprint-local
    /// millimetres; `orientation_deg` rotates the pocket with the part.
    #[serde(default)]
    pub cavity: Option<EmbeddedCavity>,
}

/// Embedded-component cavity shape on a footprint (P1 #5).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedCavity {
    /// Pocket centre, footprint-local mm.
    pub center: Point,
    /// Pocket size, mm.
    pub size: Point,
    /// Pocket depth into the core laminate, mm.
    #[serde(default)]
    pub depth_mm: f64,
    /// Pocket rotation with the component, degrees.
    #[serde(default)]
    pub orientation_deg: f64,
}

// ---------------------------------------------------------------------------
// Traces / routing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[repr(align(64))]
pub struct Segment {
    pub uuid: Uuid,
    pub start: Point,
    pub end: Point,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub net: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Via {
    pub uuid: Uuid,
    pub position: Point,
    #[serde(default)]
    pub diameter: f64,
    #[serde(default)]
    pub drill: f64,
    #[serde(default)]
    pub layers: Vec<String>,
    #[serde(default)]
    pub net: u32,
    #[serde(default = "default_via_type")]
    pub via_type: ViaType,
    #[serde(default)]
    pub via_span: Option<ViaSpan>,
    /// Committed back-drill depth in µm (P1 #1): `Some(depth)` means
    /// the via stub above the deepest high-speed layer is removed to
    /// this depth by an oversize drill. Written by Route ▸ Back-drill
    /// (geometry commit) and surfaced read-only in the Properties
    /// panel's via branch.
    #[serde(default)]
    pub back_drill_depth_um: Option<f64>,
}

fn default_via_type() -> ViaType {
    ViaType::Through
}

// ---------------------------------------------------------------------------
// Zone
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    pub uuid: Uuid,
    #[serde(default)]
    pub net: u32,
    #[serde(default)]
    pub net_name: String,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub outline: Vec<Point>,
    #[serde(default)]
    pub priority: u32,
    #[serde(default)]
    pub fill_type: String,
    #[serde(default)]
    pub thermal_relief: bool,
    #[serde(default)]
    pub thermal_gap: f64,
    #[serde(default)]
    pub thermal_width: f64,
    #[serde(default)]
    pub clearance: f64,
    #[serde(default)]
    pub min_thickness: f64,
}

// ---------------------------------------------------------------------------
// Board-level graphics and text
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardGraphic {
    #[serde(default)]
    pub graphic_type: String,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub width: f64,
    pub start: Option<Point>,
    pub end: Option<Point>,
    pub center: Option<Point>,
    #[serde(default)]
    pub radius: f64,
    #[serde(default)]
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardText {
    pub uuid: Uuid,
    #[serde(default)]
    pub text: String,
    pub position: Point,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub font_size: f64,
    #[serde(default)]
    pub rotation: f64,
}

// ---------------------------------------------------------------------------
// Top-level board
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcbBoard {
    pub uuid: Uuid,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub generator: String,
    #[serde(default)]
    pub thickness: f64,
    #[serde(default)]
    pub outline: Vec<Point>,
    #[serde(default)]
    pub layers: Vec<LayerDef>,
    pub setup: Option<PcbSetup>,
    #[serde(default)]
    pub nets: Vec<NetDef>,
    #[serde(default)]
    pub footprints: Vec<Footprint>,
    #[serde(default)]
    pub segments: Vec<Segment>,
    #[serde(default)]
    pub vias: Vec<Via>,
    #[serde(default)]
    pub zones: Vec<Zone>,
    #[serde(default)]
    pub graphics: Vec<BoardGraphic>,
    #[serde(default)]
    pub texts: Vec<BoardText>,
    /// Rigid-flex substacks (H2H-PLAN B3) — layer groups that flex
    /// together, with their IPC-2223 bend parameters.
    #[serde(default)]
    pub flex_substacks: Vec<FlexSubstack>,
    /// Flex fabrication notes (H2H-PLAN B3) — fab-facing strings
    /// (bend radius, adhesive tail, coverlay) carried onto the
    /// manufacturing outputs.
    #[serde(default)]
    pub flex_notes: Vec<String>,
    /// PCB rooms (P2, AD `rooms.md`): named rectangles scoping rules
    /// (`Net > NetClass > Room > Global`) and grouping footprints.
    /// `channel_id` links a room to a multi-channel design sheet.
    #[serde(default)]
    pub rooms: Vec<BoardRoom>,
    /// xSignal groups (P1 #7, AD `xsignals.md`): named bundles of
    /// nets routed/length-matched as one high-speed channel.
    #[serde(default)]
    pub xsignals: Vec<XSignalDef>,
    /// Pad & via templates (P2, AD `pad-via-templates.md`): named
    /// reusable pad/via stacks the placement tools instantiate.
    #[serde(default)]
    pub pad_via_templates: Vec<PadViaTemplate>,
    /// Object unions (P2): named groups of board objects moved /
    /// ruled together (PCB panel "Unions" mode).
    #[serde(default)]
    pub unions: Vec<BoardUnion>,
    /// Board Insight display settings (P1 #10): clearance/density
    /// overlay thresholds driven from Preferences.
    #[serde(default)]
    pub board_insight: BoardInsightSettings,
}

/// A PCB room: a named outline region with rule scoping (P2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardRoom {
    pub uuid: Uuid,
    #[serde(default)]
    pub name: String,
    /// Multi-channel sheet this room belongs to (AD multi-channel
    /// designs); `None` for a plain room.
    #[serde(default)]
    pub channel_id: Option<String>,
    #[serde(default)]
    pub outline: Vec<Point>,
    #[serde(default)]
    pub locked: bool,
}

/// An xSignal: a named bundle of nets (P1 #7).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XSignalDef {
    pub uuid: Uuid,
    #[serde(default)]
    pub name: String,
    /// Net numbers in the bundle, in routing order.
    #[serde(default)]
    pub nets: Vec<u32>,
    #[serde(default)]
    pub description: String,
}

/// A reusable pad/via template stack (P2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PadViaTemplate {
    pub uuid: Uuid,
    #[serde(default)]
    pub name: String,
    /// "pad" or "via".
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub diameter_mm: f64,
    #[serde(default)]
    pub drill_mm: f64,
    #[serde(default)]
    pub shape: String,
    #[serde(default)]
    pub layers: Vec<String>,
}

/// A named union of board objects (P2, PCB panel "Unions" mode).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardUnion {
    pub uuid: Uuid,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub members: Vec<Uuid>,
}

/// Board Insight overlay settings (P1 #10).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardInsightSettings {
    #[serde(default)]
    pub enabled: bool,
    /// Clearance warning threshold, mm.
    #[serde(default = "default_insight_clearance")]
    pub min_clearance_mm: f64,
    /// Density warning threshold, percent of board area covered.
    #[serde(default = "default_insight_density")]
    pub density_threshold_pct: f64,
}

fn default_insight_clearance() -> f64 {
    0.15
}

fn default_insight_density() -> f64 {
    60.0
}

impl Default for BoardInsightSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            min_clearance_mm: default_insight_clearance(),
            density_threshold_pct: default_insight_density(),
        }
    }
}

impl Default for PcbBoard {
    fn default() -> Self {
        Self {
            uuid: Uuid::new_v4(),
            version: 1,
            generator: "Oxide EDA".to_string(),
            thickness: PCB_DEFAULT_THICKNESS_MM,
            outline: Vec::new(),
            layers: Vec::new(),
            setup: None,
            nets: Vec::new(),
            footprints: Vec::new(),
            segments: Vec::new(),
            vias: Vec::new(),
            zones: Vec::new(),
            graphics: Vec::new(),
            texts: Vec::new(),
            flex_substacks: Vec::new(),
            flex_notes: Vec::new(),
            rooms: Vec::new(),
            xsignals: Vec::new(),
            pad_via_templates: Vec::new(),
            unions: Vec::new(),
            board_insight: BoardInsightSettings::default(),
        }
    }
}

impl PcbBoard {
    /// Count physical copper layers (excluding silk, mask, paste, courtyard, fab, etc.).
    pub fn copper_layer_count(&self) -> usize {
        self.layers.iter().filter(|l| l.is_copper()).count()
    }
}

impl Footprint {
    /// Transform a pad's local position into board-world mm coordinates using
    /// the single canonical positive-angle rotation convention shared across
    /// DRC, 2D rendering, and 3D geometry.
    pub fn pad_world_position(&self, pad: &Pad) -> Point {
        let (sin_a, cos_a) = self.rotation.to_radians().sin_cos();
        Point::new(
            self.position.x + pad.position.x * cos_a - pad.position.y * sin_a,
            self.position.y + pad.position.x * sin_a + pad.position.y * cos_a,
        )
    }

    /// True when this footprint is placed on the bottom side of the board.
    pub fn is_bottom_layer(&self) -> bool {
        let layer = self.layer.to_ascii_lowercase();
        layer == "b.cu" || layer.contains("bottom")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copper_layer_count_excludes_technical_layers() {
        let mut board = PcbBoard::default();
        board.layers = vec![
            LayerDef { id: 0, name: "F.Cu".into(), layer_type: "signal".into() },
            LayerDef { id: 31, name: "B.Cu".into(), layer_type: "signal".into() },
            LayerDef { id: 32, name: "B.Adhes".into(), layer_type: "user".into() },
            LayerDef { id: 36, name: "B.SilkS".into(), layer_type: "user".into() },
            LayerDef { id: 37, name: "F.SilkS".into(), layer_type: "user".into() },
            LayerDef { id: 44, name: "Edge.Cuts".into(), layer_type: "user".into() },
        ];
        assert_eq!(board.copper_layer_count(), 2);
    }

    #[test]
    fn pad_world_position_rotates_ccw_by_footprint_angle() {
        let fp = Footprint {
            uuid: Uuid::nil(),
            footprint_id: "R".into(),
            reference: "R1".into(),
            value: "10k".into(),
            position: Point::new(10.0, 20.0),
            rotation: 90.0,
            layer: "F.Cu".into(),
            pads: vec![],
            graphics: vec![],
            properties: vec![],
            locked: false,
            bodies: vec![],
            cavity: None,
        };
        let pad = Pad {
            uuid: Uuid::nil(),
            number: "1".into(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(1.0, 0.0),
            size: Point::new(0.5, 0.5),
            drill: None,
            layers: vec!["F.Cu".into()],
            net: None,
            roundrect_ratio: 0.0,
            testpoint: TestpointKind::None,
        };
        let w = fp.pad_world_position(&pad);
        assert!((w.x - 10.0).abs() < 1e-6);
        assert!((w.y - 21.0).abs() < 1e-6);
    }

    /// K6 (H2H-PLAN §K, HFT injection): the segment store is
    /// cache-line aligned. Every `Segment` starts on a 64-byte
    /// boundary, so a sequential DRC/render scan never splits one
    /// entity across two cache lines at the stride level.
    #[test]
    fn segment_store_is_cache_line_aligned() {
        assert!(
            align_of::<Segment>() >= 64,
            "Segment alignment {} < 64 — the HFT cache-line injection regressed",
            align_of::<Segment>()
        );
        assert_eq!(
            size_of::<Segment>() % 64,
            0,
            "Segment size {} is not a multiple of the cache line",
            size_of::<Segment>()
        );
        // The Vec allocation honours the element alignment: the base
        // pointer is 64-byte aligned, and every element stride keeps
        // subsequent elements line-aligned.
        let store: Vec<Segment> = (0..4)
            .map(|_| Segment {
                uuid: Uuid::new_v4(),
                start: Point::new(0.0, 0.0),
                end: Point::new(1.0, 1.0),
                width: 0.2,
                layer: "TopLayer".to_string(),
                net: 1,
            })
            .collect();
        let base = store.as_ptr() as usize;
        assert_eq!(base % 64, 0, "store base {base} is not cache-line aligned");
        for (i, seg) in store.iter().enumerate() {
            let ptr = seg as *const Segment as usize;
            assert_eq!(
                ptr % 64,
                0,
                "element {i} at {ptr} breaks the cache-line stride"
            );
        }
    }
}
