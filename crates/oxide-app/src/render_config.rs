//! Render-configuration *types* for oxide-app — the enums the appearance
//! preferences are expressed in, plus the two shared render helpers.
//!
//! #630 — this module used to also own a process-wide
//! `OnceLock<RwLock<CanvasTextConfig>>` that duplicated nine `UiState`
//! fields, was kept in sync by hand across 26 call sites, and leaked a
//! fresh `Box::leak`ed font name on every font change. It is gone: the
//! values live in `UiState` alone and reach the canvases as ordinary
//! fields (`CanvasSlot::grid_style`, `SymbolCanvas::grid_style` via
//! `PanelContext::symbol_grid_style`). Nothing here holds state — do not
//! reintroduce a global; a `draw` path that reads one is not a function
//! of the app state.

/// Family name of the canvas font, as registered with iced by `main.rs`.
///
/// One string, shared by the CPU replay's [`IOSEVKA`] and the GPU text
/// pipeline — the two shaping against different families is what made
/// schematic text render in the wrong typeface on the GPU path.
pub const CANVAS_FONT_FAMILY: &str = "Iosevka";

pub const IOSEVKA: iced::Font = iced::Font::with_name(CANVAS_FONT_FAMILY);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerPortStyle {
    Standard,
    #[default]
    Altium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelStyle {
    #[default]
    Standard,
    Altium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MultisheetStyle {
    #[default]
    Standard,
    Altium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridStyle {
    #[default]
    Dots,
    Lines,
    SmallCrosses,
}

impl GridStyle {
    pub const ALL: &'static [GridStyle] =
        &[GridStyle::Dots, GridStyle::Lines, GridStyle::SmallCrosses];
}

/// OrCAD X 26.1 canvas cursor style (H2H-PLAN C5 —
/// `Setup > Preferences > Display > Cursor` equivalent). The style +
/// colour + angle triple is user-customisable and persisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorStyle {
    /// The Altium/Oxide diagonal placement cross — two diagonal arms
    /// through the cursor (the pre-C5 default).
    #[default]
    Cross,
    /// Full-canvas horizontal + vertical crosshair lines through the
    /// cursor (OrCAD "Infinite cross").
    InfiniteCross,
    /// Eight-direction star at 45° steps (OrCAD "octal").
    Octal,
}

impl CursorStyle {
    pub const ALL: &'static [CursorStyle] = &[
        CursorStyle::Cross,
        CursorStyle::InfiniteCross,
        CursorStyle::Octal,
    ];
}

impl std::fmt::Display for CursorStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cross => write!(f, "Cross"),
            Self::InfiniteCross => write!(f, "Infinite cross"),
            Self::Octal => write!(f, "Octal"),
        }
    }
}

/// Named cursor-colour presets (H2H-PLAN C5). OrCAD's cursor colour is
/// freely pickable; Oxide ships six presets that read on both the dark
/// canvas and the light paper fill. The pick_list renders these via
/// `Display`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorColor {
    /// Neutral gray — the pre-C5 placement-X colour (#8C8C94).
    #[default]
    Gray,
    /// Oxide accent amber (#E8912D).
    Amber,
    /// Cool cyan (#56C2D6).
    Cyan,
    /// Near-white (#DCDCDC).
    White,
    /// Signal green (#7EC87E).
    Green,
    /// Magenta (#D67EC8).
    Magenta,
}

impl CursorColor {
    pub const ALL: &'static [CursorColor] = &[
        CursorColor::Gray,
        CursorColor::Amber,
        CursorColor::Cyan,
        CursorColor::White,
        CursorColor::Green,
        CursorColor::Magenta,
    ];

    /// The iced colour for this preset.
    pub fn to_iced(self) -> iced::Color {
        match self {
            Self::Gray => iced::Color::from_rgb(0.55, 0.55, 0.58),
            Self::Amber => iced::Color::from_rgb(
                0xE8 as f32 / 255.0,
                0x91 as f32 / 255.0,
                0x2D as f32 / 255.0,
            ),
            Self::Cyan => iced::Color::from_rgb(
                0x56 as f32 / 255.0,
                0xC2 as f32 / 255.0,
                0xD6 as f32 / 255.0,
            ),
            Self::White => iced::Color::from_rgb(
                0xDC as f32 / 255.0,
                0xDC as f32 / 255.0,
                0xDC as f32 / 255.0,
            ),
            Self::Green => iced::Color::from_rgb(
                0x7E as f32 / 255.0,
                0xC8 as f32 / 255.0,
                0x7E as f32 / 255.0,
            ),
            Self::Magenta => iced::Color::from_rgb(
                0xD6 as f32 / 255.0,
                0x7E as f32 / 255.0,
                0xC8 as f32 / 255.0,
            ),
        }
    }

    /// Parse a persisted token back into a preset (unknown → Gray).
    pub fn from_token(token: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|c| c.token() == token)
            .unwrap_or(Self::Gray)
    }

    /// The prefs.json token for this preset.
    pub fn token(self) -> &'static str {
        match self {
            Self::Gray => "gray",
            Self::Amber => "amber",
            Self::Cyan => "cyan",
            Self::White => "white",
            Self::Green => "green",
            Self::Magenta => "magenta",
        }
    }
}

impl std::fmt::Display for CursorColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Gray => write!(f, "Gray"),
            Self::Amber => write!(f, "Amber"),
            Self::Cyan => write!(f, "Cyan"),
            Self::White => write!(f, "White"),
            Self::Green => write!(f, "Green"),
            Self::Magenta => write!(f, "Magenta"),
        }
    }
}

/// Common cursor-angle presets in degrees (H2H-PLAN C5). The angle
/// rotates the whole glyph; 0 is the style's native orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorAngle {
    #[default]
    Deg0,
    Deg15,
    Deg30,
    Deg45,
    Deg60,
    Deg90,
}

impl CursorAngle {
    pub const ALL: &'static [CursorAngle] = &[
        CursorAngle::Deg0,
        CursorAngle::Deg15,
        CursorAngle::Deg30,
        CursorAngle::Deg45,
        CursorAngle::Deg60,
        CursorAngle::Deg90,
    ];

    pub fn degrees(self) -> f32 {
        match self {
            Self::Deg0 => 0.0,
            Self::Deg15 => 15.0,
            Self::Deg30 => 30.0,
            Self::Deg45 => 45.0,
            Self::Deg60 => 60.0,
            Self::Deg90 => 90.0,
        }
    }

    /// Nearest preset to an arbitrary degree value (e.g. a persisted f32).
    pub fn from_degrees(deg: f32) -> Self {
        Self::ALL
            .iter()
            .copied()
            .min_by_key(|a| ((a.degrees() - deg).abs() * 100.0) as i64)
            .unwrap_or_default()
    }

    /// Parse a persisted token back into a preset (unknown → 0°).
    pub fn from_token(token: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|a| a.token() == token)
            .unwrap_or(Self::Deg0)
    }

    fn token(self) -> &'static str {
        match self {
            Self::Deg0 => "0",
            Self::Deg15 => "15",
            Self::Deg30 => "30",
            Self::Deg45 => "45",
            Self::Deg60 => "60",
            Self::Deg90 => "90",
        }
    }
}

impl std::fmt::Display for CursorAngle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}°", self.degrees())
    }
}

/// Pure cursor-glyph geometry (H2H-PLAN C5): the unit half-arm
/// directions of the cursor glyph, before the draw path scales them
/// and centres them on the cursor position.
///
/// Headless on purpose — the widget test and the canvas draw path
/// share this one function, so the geometry is provable without a
/// renderer. `angle_deg` rotates the whole glyph clockwise.
///
/// * [`CursorStyle::Cross`] — 4 half-arms on the diagonals (the
///   classic placement X).
/// * [`CursorStyle::InfiniteCross`] — 4 half-arms on the axes
///   (N/E/S/W); the draw path scales these to the canvas extent.
/// * [`CursorStyle::Octal`] — 8 half-arms at 45° steps.
pub fn cursor_half_arms(style: CursorStyle, angle_deg: f32) -> Vec<[f32; 2]> {
    let base: &[[f32; 2]] = match style {
        CursorStyle::Cross => {
            let d = std::f32::consts::FRAC_1_SQRT_2;
            &[[d, d], [-d, d], [d, -d], [-d, -d]]
        }
        CursorStyle::InfiniteCross => &[
            [0.0, -1.0], // N
            [1.0, 0.0],  // E
            [0.0, 1.0],  // S
            [-1.0, 0.0], // W
        ],
        CursorStyle::Octal => {
            let d = std::f32::consts::FRAC_1_SQRT_2;
            &[
                [1.0, 0.0],
                [d, d],
                [0.0, 1.0],
                [-d, d],
                [-1.0, 0.0],
                [-d, -d],
                [0.0, -1.0],
                [d, -d],
            ]
        }
    };
    let a = angle_deg.to_radians();
    let (cos_a, sin_a) = (a.cos(), a.sin());
    base.iter()
        .map(|[x, y]| {
            // Rotate clockwise by `angle_deg` (screen-y down).
            [x * cos_a - y * sin_a, x * sin_a + y * cos_a]
        })
        .collect()
}

impl std::fmt::Display for PowerPortStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PowerPortStyle::Standard => write!(f, "Standard"),
            PowerPortStyle::Altium => write!(f, "Altium"),
        }
    }
}

impl std::fmt::Display for LabelStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LabelStyle::Standard => write!(f, "Standard"),
            LabelStyle::Altium => write!(f, "Altium"),
        }
    }
}

impl std::fmt::Display for MultisheetStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MultisheetStyle::Standard => write!(f, "Standard"),
            MultisheetStyle::Altium => write!(f, "Altium"),
        }
    }
}

impl std::fmt::Display for GridStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GridStyle::Dots => write!(f, "Dots"),
            GridStyle::Lines => write!(f, "Lines"),
            GridStyle::SmallCrosses => write!(f, "Small crosses"),
        }
    }
}

/// How a click selects/drags a pin in the symbol editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PinSelectionMode {
    /// Altium parity — only the pin body/tip is grabbable.
    #[default]
    PinOnly,
    /// The pin is also grabbable by its name or number label, and a
    /// selected pin's labels glow with it.
    TextAndPin,
}

impl PinSelectionMode {
    pub const ALL: [PinSelectionMode; 2] =
        [PinSelectionMode::PinOnly, PinSelectionMode::TextAndPin];
    /// True when name/number labels are grabbable + glow.
    pub fn allows_label_grab(self) -> bool {
        matches!(self, PinSelectionMode::TextAndPin)
    }

    /// Stable token used to persist this mode to `prefs.json`.
    pub fn pref_token(self) -> &'static str {
        match self {
            PinSelectionMode::PinOnly => "pin_only",
            PinSelectionMode::TextAndPin => "text_and_pin",
        }
    }

    /// Parse a persisted token back into a mode — unknown/legacy values
    /// fall back to the `PinOnly` default.
    pub fn from_pref_token(s: &str) -> Self {
        match s {
            "text_and_pin" => PinSelectionMode::TextAndPin,
            _ => PinSelectionMode::PinOnly,
        }
    }
}

impl std::fmt::Display for PinSelectionMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PinSelectionMode::PinOnly => "Pin only",
            PinSelectionMode::TextAndPin => "Text and pin",
        })
    }
}

pub fn to_iced(c: &oxide_types::theme::Color) -> iced::Color {
    iced::Color::from_rgba8(c.r, c.g, c.b, c.a as f32 / 255.0)
}
