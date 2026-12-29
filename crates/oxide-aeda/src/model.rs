use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Unified Oxide-EDA & AEDA v2.0 file extension classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OxideFileKind {
    /// Unified single-file AEDA v2.0 bundle (`.aeda`).
    Aeda,
    /// Project manifest (`.oxprj`, legacy `.snxprj` / `.docprj`).
    Project,
    /// Schematic sheet (`.oxsch`, legacy `.snxsch` / `.docsch`).
    Schematic,
    /// PCB layout (`.oxpcb`, legacy `.snxpcb` / `.docpcb`).
    Pcb,
    /// Reusable parameterized `@M` block (`.oxblk`, legacy `.snxblk`).
    Block,
    /// Schematic symbol (`.oxsym`, legacy `.snxsym`).
    Symbol,
    /// PCB footprint (`.oxfp`, legacy `.snxfp` / `.snxfpt`).
    Footprint,
    /// Component library (`.oxlib`, legacy `.snxlib`).
    Library,
    /// Bill of materials (`.oxbom`, legacy `.docbom` / `.snxbom`).
    Bom,
    /// Design rules (`.oxrule`, legacy `.docrule`).
    Rule,
    /// Draftsman manufacturing drawing (`.oxdraft`, legacy `.snxdraft`).
    Draft,
    /// Binary columnar waveform stream (`.oxwv`, legacy `.snxwv`).
    Waveform,
    /// Multi-layer stackup and anisotropic material tensors (`.oxmat`).
    Material,
    /// Tier-1 modular hardware interface and topology shard (`.oxmod`).
    Module,
    /// Content-addressed component/module package bundle (`.oxpkg`).
    Package,
    /// Multiphysics simulation shard (`.oxsim`).
    Simulation,
    /// Executable hardware verification test shard (`.oxtst`).
    Test,
}

impl OxideFileKind {
    /// Map a file extension (with or without leading dot) to its canonical kind.
    /// Recognizes new `.ox*` / `.aeda` as well as legacy `.snx*` and `.doc*` extensions.
    pub fn from_extension(ext: &str) -> Option<Self> {
        let ext = ext.trim_start_matches('.').to_ascii_lowercase();
        match ext.as_str() {
            "aeda" => Some(Self::Aeda),
            "oxprj" | "snxprj" | "docprj" => Some(Self::Project),
            "oxsch" | "snxsch" | "docsch" => Some(Self::Schematic),
            "oxpcb" | "snxpcb" | "docpcb" => Some(Self::Pcb),
            "oxblk" | "snxblk" => Some(Self::Block),
            "oxsym" | "snxsym" => Some(Self::Symbol),
            "oxfp" | "oxfpt" | "snxfp" | "snxfpt" => Some(Self::Footprint),
            "oxlib" | "snxlib" => Some(Self::Library),
            "oxbom" | "docbom" | "snxbom" => Some(Self::Bom),
            "oxrule" | "oxrul" | "docrule" => Some(Self::Rule),
            "oxdraft" | "snxdraft" => Some(Self::Draft),
            "oxwv" | "snxwv" => Some(Self::Waveform),
            "oxmat" => Some(Self::Material),
            "oxmod" => Some(Self::Module),
            "oxpkg" => Some(Self::Package),
            "oxsim" | "snxsim" => Some(Self::Simulation),
            "oxtst" => Some(Self::Test),
            _ => None,
        }
    }

    /// Infer kind from a filesystem path.
    pub fn from_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|e| e.to_str())
            .and_then(Self::from_extension)
    }

    /// Canonical v2.0 file extension (without leading dot).
    pub fn extension(self) -> &'static str {
        match self {
            Self::Aeda => "aeda",
            Self::Project => "oxprj",
            Self::Schematic => "oxsch",
            Self::Pcb => "oxpcb",
            Self::Block => "oxblk",
            Self::Symbol => "oxsym",
            Self::Footprint => "oxfp",
            Self::Library => "oxlib",
            Self::Bom => "oxbom",
            Self::Rule => "oxrule",
            Self::Draft => "oxdraft",
            Self::Waveform => "oxwv",
            Self::Material => "oxmat",
            Self::Module => "oxmod",
            Self::Package => "oxpkg",
            Self::Simulation => "oxsim",
            Self::Test => "oxtst",
        }
    }

    /// Returns `true` if `ext` is a legacy `.snx*` or `.doc*` extension requiring migration.
    pub fn is_legacy_extension(ext: &str) -> bool {
        let ext = ext.trim_start_matches('.').to_ascii_lowercase();
        ext.starts_with("snx") || ext.starts_with("doc")
    }
}

/// 32-role semantic pin ontology (PCBSchemaGen / AEDA `@F`) for pin-level ERC and LLM grounding.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PinRole {
    Vin,
    Vout,
    Vdd,
    Gnd,
    EpadGnd,
    En,
    RstN,
    Fb,
    Boot,
    Sw,
    Gate,
    Drain,
    Source,
    Cathode,
    Anode,
    UsbDp,
    UsbDm,
    I2cSda,
    I2cScl,
    SpiMosi,
    SpiMiso,
    SpiSck,
    SpiCs,
    UartTx,
    UartRx,
    Swdio,
    Swclk,
    Clk,
    Pwm,
    Adc,
    Gpio,
    EsdIo,
    Nc,
    Custom(String),
}

impl PinRole {
    /// Parse a short semantic pin role tag (case-insensitive).
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "vin" => Self::Vin,
            "vout" => Self::Vout,
            "vdd" | "vcc" => Self::Vdd,
            "gnd" | "vss" => Self::Gnd,
            "epad_gnd" | "epad" => Self::EpadGnd,
            "en" => Self::En,
            "rst_n" | "nrst" | "rst" => Self::RstN,
            "fb" => Self::Fb,
            "boot" => Self::Boot,
            "sw" => Self::Sw,
            "gate" | "g" => Self::Gate,
            "drain" | "d" => Self::Drain,
            "source" | "s" => Self::Source,
            "cathode" | "k" => Self::Cathode,
            "anode" | "a" => Self::Anode,
            "usb_dp" | "dp" => Self::UsbDp,
            "usb_dm" | "dm" => Self::UsbDm,
            "i2c_sda" | "sda" => Self::I2cSda,
            "i2c_scl" | "scl" => Self::I2cScl,
            "spi_mosi" | "mosi" => Self::SpiMosi,
            "spi_miso" | "miso" => Self::SpiMiso,
            "spi_sck" | "sck" => Self::SpiSck,
            "spi_cs" | "cs" | "cs_n" => Self::SpiCs,
            "uart_tx" | "tx" => Self::UartTx,
            "uart_rx" | "rx" => Self::UartRx,
            "swdio" => Self::Swdio,
            "swclk" => Self::Swclk,
            "clk" => Self::Clk,
            "pwm" => Self::Pwm,
            "adc" => Self::Adc,
            "gpio" => Self::Gpio,
            "esd_io" => Self::EsdIo,
            "nc" => Self::Nc,
            other => Self::Custom(other.to_string()),
        }
    }

    /// Canonical wire representation.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Vin => "vin",
            Self::Vout => "vout",
            Self::Vdd => "vdd",
            Self::Gnd => "gnd",
            Self::EpadGnd => "epad_gnd",
            Self::En => "en",
            Self::RstN => "rst_n",
            Self::Fb => "fb",
            Self::Boot => "boot",
            Self::Sw => "sw",
            Self::Gate => "gate",
            Self::Drain => "drain",
            Self::Source => "source",
            Self::Cathode => "cathode",
            Self::Anode => "anode",
            Self::UsbDp => "usb_dp",
            Self::UsbDm => "usb_dm",
            Self::I2cSda => "i2c_sda",
            Self::I2cScl => "i2c_scl",
            Self::SpiMosi => "spi_mosi",
            Self::SpiMiso => "spi_miso",
            Self::SpiSck => "spi_sck",
            Self::SpiCs => "spi_cs",
            Self::UartTx => "uart_tx",
            Self::UartRx => "uart_rx",
            Self::Swdio => "swdio",
            Self::Swclk => "swclk",
            Self::Clk => "clk",
            Self::Pwm => "pwm",
            Self::Adc => "adc",
            Self::Gpio => "gpio",
            Self::EsdIo => "esd_io",
            Self::Nc => "nc",
            Self::Custom(s) => s.as_str(),
        }
    }
}

/// Fixed-point scalar in AEDA text grid units (default `u = 100 µm` = `100_000 nm`).
/// Stores exact tenths of `u` (i.e., `10 µm` = `10_000 nm` resolution for `.5` fine-pitch pads)
/// so typical 0..999 coordinates format as 1-token integers and `.5` appends only 2 chars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GridScalar {
    /// Value in `u / 10` units (when `u = 100 µm`, 1 unit = `10 µm` = `10_000 nm`).
    pub tenths: i64,
}

impl GridScalar {
    pub const fn from_nm(nm: i64, unit_um: u32) -> Self {
        let step_nm = (unit_um as i64) * 100; // (unit_um * 1000) / 10
        let tenths = if step_nm > 0 { nm / step_nm } else { nm };
        Self { tenths }
    }

    pub const fn to_nm(self, unit_um: u32) -> i64 {
        let step_nm = (unit_um as i64) * 100;
        self.tenths * step_nm
    }

    pub fn parse_grid(s: &str) -> Result<Self, AedaError> {
        let s = s.trim();
        if let Some((whole, frac)) = s.split_once('.') {
            let w: i64 = whole
                .parse()
                .map_err(|_| AedaError::InvalidNumber(s.to_string()))?;
            let f_char = frac.chars().next().unwrap_or('0');
            let f: i64 = f_char
                .to_digit(10)
                .ok_or_else(|| AedaError::InvalidNumber(s.to_string()))?
                as i64;
            let sign = if whole.starts_with('-') { -1 } else { 1 };
            Ok(Self {
                tenths: w * 10 + sign * f,
            })
        } else {
            let w: i64 = s
                .parse()
                .map_err(|_| AedaError::InvalidNumber(s.to_string()))?;
            Ok(Self { tenths: w * 10 })
        }
    }

    pub fn format_grid(self) -> String {
        let whole = self.tenths / 10;
        let rem = (self.tenths % 10).abs();
        if rem == 0 {
            format!("{whole}")
        } else if self.tenths < 0 && whole == 0 {
            format!("-0.{rem}")
        } else {
            format!("{whole}.{rem}")
        }
    }
}

/// `@B` board header and stackup summary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardHeader {
    pub name: String,
    pub revision: String,
    pub layers: u8,
    pub size_u: String,
    pub corner_radius: String,
    pub thickness: String,
    pub stackup: String,
}

/// `@D` board-level DRC defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrcDefaults {
    pub fields: BTreeMap<String, String>,
}

/// `@F` footprint pin-role ontology entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FootprintOntology {
    pub id: String,
    pub pins: BTreeMap<String, PinRole>,
}

/// `@M` parameterized module template (e.g., `led_ch(IN,GND)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleDef {
    pub name: String,
    pub ports: Vec<String>,
    pub body_lines: Vec<String>,
}

/// `@P` component/part row (`id|fp|val|mpn|spec|grp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartEntry {
    pub id: String,
    pub fp: String,
    pub val: String,
    pub mpn: String,
    pub spec: String,
    pub grp: String,
}

/// `@N` net connectivity row (`net|class|pins`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetEntry {
    pub net: String,
    pub class: String,
    pub pins: Vec<String>,
}

/// `@C` electrical/spatial constraint row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstraintEntry {
    pub kind: String,
    pub expr: String,
}

/// `@S` inline behavioral SPICE model or `.meas` testbench row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimEntry {
    pub kind: String,
    pub target: String,
    pub expr: String,
}

/// `@L` placement row (`id|x|y|rot|s|lk`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlacementEntry {
    pub id: String,
    pub x: String,
    pub y: String,
    pub rot: i32,
    pub side: String,
    pub locked: bool,
}

/// `@T` routing guide or physical trace path (`net|w|path`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteEntry {
    pub net: String,
    pub width: String,
    pub path: String,
}

/// `@Z` copper pour zone (`net|layer|bounds|priority`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneEntry {
    pub net: String,
    pub layer: String,
    pub bounds: String,
    pub priority: u32,
}

/// `@H` per-functional-group and root 8-hex Merkle digests.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerkleDigests {
    pub root: String,
    pub groups: BTreeMap<String, String>,
}

/// Stable Semantic ID (SID) binding 2D orthogonal `.ox*` aspect shards together
/// (e.g., `module.buck_5v.net.sw_node.seg_1`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Sid(pub String);

impl Sid {
    pub fn is_valid(&self) -> bool {
        !self.0.is_empty()
            && self.0.split('.').all(|seg| {
                !seg.is_empty()
                    && seg
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'[' | b']' | b'-'))
            })
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.rsplit_once('.').map(|(p, _)| Self(p.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Sid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Orthogonal aspect role inside a modular multiphysics `.ox*` shard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AspectKind {
    Stackup,
    Interface,
    Topology,
    Schematic,
    PcbGeometry,
    Footprint,
    Symbol,
    Spice,
    Thermal,
    EmFea,
    Contracts,
    Test,
}

impl AspectKind {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "stackup" | "material" | "mat" => Some(Self::Stackup),
            "iface" | "interface" => Some(Self::Interface),
            "topo" | "topology" | "net" => Some(Self::Topology),
            "sch" | "schematic" => Some(Self::Schematic),
            "pcb" | "pcb_geometry" | "layout" => Some(Self::PcbGeometry),
            "fpt" | "footprint" => Some(Self::Footprint),
            "sym" | "symbol" => Some(Self::Symbol),
            "spice" => Some(Self::Spice),
            "thermal" | "therm" => Some(Self::Thermal),
            "em" | "em_fea" | "emfea" | "si" => Some(Self::EmFea),
            "contracts" | "rules" | "rul" => Some(Self::Contracts),
            "test" | "tst" => Some(Self::Test),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stackup => "stackup",
            Self::Interface => "iface",
            Self::Topology => "topo",
            Self::Schematic => "schematic",
            Self::PcbGeometry => "pcb",
            Self::Footprint => "footprint",
            Self::Symbol => "symbol",
            Self::Spice => "spice",
            Self::Thermal => "thermal",
            Self::EmFea => "em",
            Self::Contracts => "contracts",
            Self::Test => "test",
        }
    }
}

/// Source byte/line span inside a shard file for comment-preserving delta patching.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpan {
    pub line_start: usize,
    pub line_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

/// Formal contract statement operator inside an `aspect contracts` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ContractOp {
    Require,
    Ensure,
    Couple,
}

impl ContractOp {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "require" => Some(Self::Require),
            "ensure" => Some(Self::Ensure),
            "couple" => Some(Self::Couple),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Require => "require",
            Self::Ensure => "ensure",
            Self::Couple => "couple",
        }
    }
}

/// Formal multiphysics contract rule (`require`, `ensure`, `couple`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantRule {
    pub op: ContractOp,
    pub expr: String,
}

/// Anisotropic thermal conductivity tensor (`k_xy` in-plane, `k_z` through-plane).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnisotropicTensor {
    pub k_xy: String,
    pub k_z: String,
}

/// Frequency-dependent dielectric table entry (`freq`, `er`, `tan_d`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreqTable {
    pub freq: String,
    pub er: String,
    pub tan_d: String,
}

/// Parametric geometry AST nodes lowered by `expand::expand_parametric_primitives`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParametricGeom {
    RoundRect {
        id: String,
        w_mm: String,
        h_mm: String,
        radius_mm: String,
    },
    ChamferRect {
        id: String,
        w_mm: String,
        h_mm: String,
        chamfer_mm: String,
    },
    Polyline {
        id: String,
        width_mm: String,
        points: Vec<(String, String)>,
    },
    ViaArray {
        id: String,
        rows: u32,
        cols: u32,
        pitch_mm: String,
        drill_mm: String,
        pad_mm: String,
    },
    Extrude {
        id: String,
        w_mm: String,
        h_mm: String,
        height_mm: String,
        offset_z_mm: String,
        material: String,
    },
    CsgOp {
        op: String,
        lhs: String,
        rhs: String,
    },
    DieRegion {
        id: String,
        w_mm: String,
        h_mm: String,
        thickness_mm: String,
        power_expr: String,
    },
}

/// Declarative `aspect <kind> for <SID> { ... }` block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AspectBlock {
    pub kind: AspectKind,
    pub target: Sid,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub geometry: Vec<ParametricGeom>,
    #[serde(default)]
    pub rules: Vec<InvariantRule>,
    #[serde(default)]
    pub body_lines: Vec<String>,
    #[serde(default, skip_serializing)]
    pub span: SourceSpan,
}

/// Complete AEDA v2.0 (`#!aeda/2`) canonical document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AedaDocument {
    pub version: u8,
    pub unit_um: u32,
    pub board: BoardHeader,
    pub defaults: DrcDefaults,
    pub footprints: Vec<FootprintOntology>,
    pub modules: Vec<ModuleDef>,
    pub parts: Vec<PartEntry>,
    pub nets: Vec<NetEntry>,
    pub constraints: Vec<ConstraintEntry>,
    pub sim: Vec<SimEntry>,
    pub placement: Vec<PlacementEntry>,
    pub routes: Vec<RouteEntry>,
    pub zones: Vec<ZoneEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aspects: Vec<AspectBlock>,
    pub hashes: MerkleDigests,
}

impl Default for AedaDocument {
    fn default() -> Self {
        Self {
            version: 2,
            unit_um: 100,
            board: BoardHeader::default(),
            defaults: DrcDefaults::default(),
            footprints: Vec::new(),
            modules: Vec::new(),
            parts: Vec::new(),
            nets: Vec::new(),
            constraints: Vec::new(),
            sim: Vec::new(),
            placement: Vec::new(),
            routes: Vec::new(),
            zones: Vec::new(),
            aspects: Vec::new(),
            hashes: MerkleDigests::default(),
        }
    }
}

/// Errors produced by `oxide-aeda`.
#[derive(Debug, Error)]
pub enum AedaError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("utf-8 error: {0}")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("invalid header: {0}")]
    InvalidHeader(String),
    #[error("line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("invalid numeric literal: {0}")]
    InvalidNumber(String),
    #[error("merkle root mismatch: expected `{expected}`, actual `{actual}`")]
    MerkleMismatch { expected: String, actual: String },
    #[error("delta target not found: {0}")]
    DeltaTargetNotFound(String),
    #[error("legacy TOML-formatted .ox* file detected (route through TOML loader): {0}")]
    LegacyTomlFormat(String),
}
