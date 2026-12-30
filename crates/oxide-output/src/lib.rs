//! Output generation for Oxide — PDF, BOM, netlist.
//!
//! See `docs/internal/docs/OUTPUT_PLAN.md` for the v0.8 design.
//!
//! v0.8.0 ships: PDF, netlist, print preview, sheet templates, text substitution.
//! v0.8.1 ships: BOM (CSV / HTML / XLSX).

use std::path::PathBuf;

use oxide_types::schematic::SchematicSheet;
use thiserror::Error;

pub mod assembly;
pub mod bom;
pub mod cbr;
pub mod cdr;
pub mod draftsman;
pub mod drill;
pub mod dwg;
pub mod dxf;
pub mod erc;
mod expression;
pub mod gerber;
pub mod idx;
pub mod ipc2581;
pub mod matrix;
pub mod mcad_bundle;
pub mod netlist;
pub mod odbpp;
pub mod outjob;
pub mod panelization;
pub mod pdf;
pub mod preview;
pub mod review;
pub mod stats;
pub mod step;
pub mod substitution;
pub mod svg;
pub mod template;
pub mod vector2d;

pub use assembly::{AssemblyError, AssemblyLayer, PickAndPlaceExporter, PickAndPlaceOptions};
pub use cbr::{CbrError, CbrExporter, CbrOptions};
pub use cdr::{CdrColor, CdrError, CdrExporter, CdrLayerConfig, CdrOptions, CdrVersion};
pub use draftsman::{
    AnnotationState, AssociativeLinearDimension, DatumReference, DimensionKind, DimensionTarget,
    DraftingError, DraftsmanDocument, DraftsmanSheet, DrawingDagEngine, DrawingView, DrillTable,
    DrillTableRow, FeatureControlFrame, GeometricCharacteristic, HolePlating, MaterialCondition,
    SheetSize,
};
pub use drill::excellon::{DrillError, DrillHole, DrillHoleType, ExcellonExporter, ExcellonOutput};
pub use dwg::{DwgError, DwgExporter, DwgOptions, DwgVersion};
pub use dxf::{AciColor, DxfError, DxfExporter, DxfLayerConfig, DxfOptions, DxfOutput};
pub use gerber::{GerberError, GerberExporter, GerberLayer, GerberLayerOutput, GerberOptions};
pub use ipc2581::{Ipc2581Error, Ipc2581Options, Ipc2581Output, export_ipc2581};
pub use odbpp::{OdbError, OdbFileEntry, OdbOutputPackage, export_odbpp_package};
pub use outjob::{OutJobError, OutputJobConfig, OutputJobRunner, ReleasePackage};
pub use panelization::{BoardInstance, PanelLayout, PanelViolation, Point2D};
pub use pdf::{
    ColourMode, Margins, Orientation, PageRange, PageSize, PdfExporter, PdfOptions, PdfOutput,
    PdfScale, SafePdfError, SafePdfStreamer, SchematicPalette,
};

pub use bom::{
    BomColumn, BomError, BomExporter, BomFormat, BomGrouping, BomIssueSeverity, BomMetadata,
    BomOptions, BomOutput, BomRow, BomRule, BomRuleOptions, BomTable, BomValidationIssue,
    BomValidationReport, rollup,
};
pub use erc::{
    ErcReportError, ErcReportExporter, ErcReportFormat, ErcReportOptions, ErcReportOutput,
    ErcReportRow, ErcReportSeverity,
};
pub use netlist::{
    NetlistExporter, NetlistFormat, NetlistOptions, NetlistOutput, PSpiceNetlistError,
    PSpiceNetlistExporter, PSpiceNetlistOptions, PSpiceNetlistOutput,
};
pub use preview::{PreviewOptions, PreviewPage, PreviewRasterizer};
pub use step::{AnalyticalSolidBRepExporter, StepExportError};
pub use substitution::{SubstitutionContext, resolve};
pub use template::{Template, TemplateError, TemplateId, TitleBlockField};

/// The universal exporter trait — one impl per output format.
pub trait Exporter {
    type Options;
    type Output;
    type Error;

    fn export(
        &self,
        ctx: &ExportContext,
        opts: &Self::Options,
    ) -> Result<Self::Output, Self::Error>;
}

/// Everything an exporter needs to know about the project being exported.
///
/// The app layer builds this from `DocumentState` at export time — exporters
/// never touch the live application state directly.
#[derive(Debug, Clone)]
pub struct ExportContext {
    pub sheets: Vec<SheetSnapshot>,
    pub metadata: ProjectMetadata,
    /// The project's authoritative connectivity, derived once by the app via
    /// `oxide_net::build_project_netlist` and handed to exporters that emit
    /// connectivity (the netlist). `None` when the caller didn't derive it
    /// (e.g. a PDF-only export). Exporters read this rather than re-deriving
    /// nets from `sheets` (ADR-0002 D7).
    pub netlist: Option<oxide_types::net::Netlist>,
    /// Every sheet [`Self::netlist`] was derived from, in a stable order:
    /// the printed pages *plus* the hierarchical children reached through
    /// `child_sheets`, which are never printed pages. A terminal in the
    /// netlist can sit on any of these, so anything that joins netlist
    /// terminals back to symbols (the Protel component blocks) must walk this
    /// set, not [`Self::sheets`]. A sheet placed several times appears once.
    pub netlist_sheets: Vec<SchematicSheet>,
}

#[derive(Debug, Clone)]
pub struct SheetSnapshot {
    pub path: PathBuf,
    pub schematic: SchematicSheet,
    pub sheet_name: String,
    pub sheet_number: usize,
    pub sheet_count: usize,
}

/// Title-block / project-file metadata used to resolve `${TITLE}`, `${REV}`,
/// etc. and to stamp the exported artifact.
#[derive(Debug, Clone, Default)]
pub struct ProjectMetadata {
    pub title: String,
    pub revision: String,
    pub date: String,
    pub company: String,
    pub comments: [String; 4],
    pub custom_fields: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("bom: {0}")]
    Bom(#[from] bom::BomError),

    #[error("pdf: {0}")]
    Pdf(#[from] pdf::PdfError),

    #[error("netlist: {0}")]
    Netlist(#[from] netlist::NetlistError),

    #[error("erc report: {0}")]
    Erc(#[from] erc::ErcReportError),

    #[error("template: {0}")]
    Template(#[from] template::TemplateError),
}
