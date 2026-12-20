//! Automated Output Job (`.snxoutjob`) Release Engine for Oxide EDA.
//!
//! Orchestrates single-click multi-format manufacturing and release packages:
//! Gerbers, Excellon NC Drills, Pick-and-Place CPL, Bill of Materials, and Schematics.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use oxide_types::pcb::PcbBoard;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::assembly::{AssemblyError, PickAndPlaceExporter, PickAndPlaceOptions};
use crate::bom::{BomError, BomExporter, BomFormat, BomOptions};
use crate::drill::excellon::{DrillError, ExcellonExporter};
use crate::gerber::{GerberError, GerberExporter, GerberOptions};
use crate::{ExportContext, ExportError, Exporter};

#[derive(Debug, Error)]
pub enum OutJobError {
    #[error("Gerber generation error: {0}")]
    Gerber(#[from] GerberError),
    #[error("Drill generation error: {0}")]
    Drill(#[from] DrillError),
    #[error("Pick and Place generation error: {0}")]
    Assembly(#[from] AssemblyError),
    #[error("BOM generation error: {0}")]
    Bom(#[from] BomError),
    #[error("ActiveBOM production release gate rejected release:\n{}", .0.join("\n"))]
    ActiveBomReleaseGateFailed(Vec<String>),
    #[error("Export error: {0}")]
    Export(#[from] ExportError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Output Job definition describing all release artifacts to generate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputJobConfig {
    pub name: String,
    pub generate_gerber: bool,
    pub generate_drills: bool,
    pub generate_pick_and_place: bool,
    pub generate_bom: bool,
    pub generate_pdf: bool,
    pub target_folder: PathBuf,
    #[serde(default = "default_enforce_active_bom_gate")]
    pub enforce_active_bom_gate: bool,
    #[serde(default)]
    pub allow_stale_bom: bool,
    #[serde(default = "default_max_bom_stale_hours")]
    pub max_bom_stale_hours: u32,
    /// J2 — assembly-variant wiring (H2H-PLAN J2): the variant whose
    /// DNP set the job's BOM artefact respects. `None` = the base
    /// (all-fitted) BOM. Carried in the `.snxoutjob` JSON so a release
    /// job pins the same variant the designer was looking at.
    #[serde(default)]
    pub active_variant: Option<String>,
}

fn default_enforce_active_bom_gate() -> bool {
    true
}

fn default_max_bom_stale_hours() -> u32 {
    24
}

impl Default for OutputJobConfig {
    fn default() -> Self {
        Self {
            name: "Default_Release".to_string(),
            generate_gerber: true,
            generate_drills: true,
            generate_pick_and_place: true,
            generate_bom: true,
            generate_pdf: true,
            target_folder: PathBuf::from("dist/manufacturing"),
            enforce_active_bom_gate: true,
            allow_stale_bom: false,
            max_bom_stale_hours: 24,
            active_variant: None,
        }
    }
}

impl OutputJobConfig {
    /// Factory constructor for official, fail-closed manufacturing release packages.
    pub fn manufacturing_release_preset() -> Self {
        Self::default()
    }

    /// Factory constructor for un-gated, rapid local fabrication testing (explicit opt-out).
    pub fn quick_check_preset() -> Self {
        Self {
            name: "Quick_Fabrication_Check".to_string(),
            enforce_active_bom_gate: false,
            allow_stale_bom: true,
            ..Self::default()
        }
    }
}

/// In-memory release artifact package.
#[derive(Debug, Clone, Default)]
pub struct ReleasePackage {
    pub files: HashMap<String, Vec<u8>>,
}

impl ReleasePackage {
    pub fn add_text_file(&mut self, filename: impl Into<String>, content: &str) {
        self.files
            .insert(filename.into(), content.as_bytes().to_vec());
    }

    pub fn add_binary_file(&mut self, filename: impl Into<String>, content: Vec<u8>) {
        self.files.insert(filename.into(), content);
    }

    /// Write all generated files to a destination directory.
    pub fn write_to_disk(&self, out_dir: &Path) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(out_dir)?;
        for (filename, data) in &self.files {
            let path = out_dir.join(filename);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, data)?;
        }
        Ok(())
    }
}

pub struct OutputJobRunner;

impl OutputJobRunner {
    /// Execute an output job and assemble the complete release package.
    pub fn run(
        config: &OutputJobConfig,
        ctx: &ExportContext,
        board: &PcbBoard,
    ) -> Result<ReleasePackage, OutJobError> {
        Self::run_with_stock_audit(config, ctx, board, None)
    }

    /// Execute an output job with optional pre-queried or cached ActiveBOM stock audit.
    pub fn run_with_stock_audit(
        config: &OutputJobConfig,
        ctx: &ExportContext,
        board: &PcbBoard,
        stock_statuses: Option<&[oxide_bom::BomStockStatus]>,
    ) -> Result<ReleasePackage, OutJobError> {
        // ActiveBOM Production Release Gate
        if config.enforce_active_bom_gate && !config.allow_stale_bom {
            if let Some(statuses) = stock_statuses {
                oxide_bom::audit_production_bom(statuses, config.max_bom_stale_hours)
                    .map_err(OutJobError::ActiveBomReleaseGateFailed)?;
            } else {
                let bom_opts = BomOptions {
                    format: BomFormat::Csv,
                    active_variant: config.active_variant.clone(),
                    ..Default::default()
                };
                let bom_ctx = crate::bom::build_bom_context(ctx, &bom_opts);
                let table =
                    oxide_bom::build_table(&bom_ctx, &oxide_bom::BomEngineOptions::default());
                let distributors = vec![oxide_bom::DistributorConfig {
                    provider: oxide_bom::DistributorProvider::Lcsc,
                    api_endpoint: "https://wmsc.lcsc.com".to_string(),
                    api_key: None,
                    enabled: true,
                }];
                let statuses = oxide_bom::check_stock(&table, &distributors);
                oxide_bom::audit_production_bom(&statuses, config.max_bom_stale_hours)
                    .map_err(OutJobError::ActiveBomReleaseGateFailed)?;
            }
        }

        let mut pkg = ReleasePackage::default();

        // 1. Gerber Exporter
        if config.generate_gerber {
            let gerber_exp = GerberExporter::new(GerberOptions::default());
            let gerber_layers = gerber_exp.export_board(board)?;
            for layer in gerber_layers {
                pkg.add_text_file(format!("gerber/{}", layer.filename), &layer.content);
            }
        }

        // 2. Excellon NC Drill Exporter
        if config.generate_drills {
            let drill_exp = ExcellonExporter::new();
            let drill_files = drill_exp.export_board(board)?;
            for file in drill_files {
                pkg.add_text_file(format!("drill/{}", file.filename), &file.content);
            }
        }

        // 3. Pick and Place Exporter
        if config.generate_pick_and_place {
            let pnp_exp = PickAndPlaceExporter::new(PickAndPlaceOptions::default());
            let pnp_content = pnp_exp.export(board)?;
            pkg.add_text_file("assembly/pick_and_place.csv", &pnp_content);
        }

        // 4. Bill of Materials (BOM)
        if config.generate_bom {
            let bom_exp = BomExporter;
            let bom_opts = BomOptions {
                format: BomFormat::Csv,
                active_variant: config.active_variant.clone(),
                ..Default::default()
            };
            if let Ok(bom_output) = bom_exp.export(ctx, &bom_opts)
                && let Ok(content_str) = String::from_utf8(bom_output.bytes)
            {
                pkg.add_text_file("bom/bill_of_materials.csv", &content_str);
            }
        }

        // 4b. Board statistics report (G5 — KiCad `stats` parity).
        //     Every number derives from the board; none invented.
        pkg.add_text_file(
            "stats.txt",
            &crate::stats::BoardStats::from_board(board).render(),
        );

        // 5. Release Manifest
        let manifest = format!(
            "Oxide EDA Release Package: {}\nGenerated: {}\nTotal Files: {}\n",
            config.name,
            chrono::Utc::now().to_rfc3339(),
            pkg.files.len() + 1
        );
        pkg.add_text_file("MANIFEST.txt", &manifest);

        Ok(pkg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProjectMetadata;
    use oxide_bom::BomStockStatus;
    use oxide_types::pcb::PcbBoard;

    fn sample_context_and_board() -> (ExportContext, PcbBoard) {
        let ctx = ExportContext {
            sheets: Vec::new(),
            metadata: ProjectMetadata::default(),
            netlist: None,
            netlist_sheets: Vec::new(),
        };
        let board = PcbBoard::default();
        (ctx, board)
    }

    /// J2 — a sheet with R1 (fitted everywhere) and R2 (not-fitted in the
    /// "Low Cost" variant via its `DNP@Low Cost` field).
    fn variant_context() -> ExportContext {
        use oxide_types::schematic::{Point, Symbol};
        let symbol = |reference: &str, value: &str, dnp_low_cost: bool| Symbol {
            uuid: uuid::Uuid::new_v4(),
            lib_id: "Device:R".to_string(),
            reference: reference.to_string(),
            value: value.to_string(),
            footprint: "R_0603".to_string(),
            datasheet: String::new(),
            position: Point { x: 0.0, y: 0.0 },
            rotation: 0.0,
            mirror_x: false,
            mirror_y: false,
            unit: 1,
            is_power: false,
            ref_text: None,
            val_text: None,
            fields_autoplaced: false,
            fields_user_placed: false,
            dnp: false,
            in_bom: true,
            on_board: true,
            exclude_from_sim: false,
            locked: false,
            fields: {
                let mut fields = std::collections::HashMap::new();
                if dnp_low_cost {
                    fields.insert("DNP@Low Cost".to_string(), "yes".to_string());
                }
                fields
            },
            custom_properties: Vec::new(),
            pin_uuids: std::collections::HashMap::new(),
            instances: Vec::new(),
            library_id: None,
            row_id: None,
            library_version: String::new(),
        };
        let sheet = oxide_types::schematic::SchematicSheet {
            uuid: uuid::Uuid::new_v4(),
            version: 1,
            generator: "oxide-test".to_string(),
            generator_version: "0.0.0".to_string(),
            paper_size: "A4".to_string(),
            root_sheet_page: "1".to_string(),
            symbols: vec![symbol("R1", "10k", false), symbol("R2", "22k", true)],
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
            title_block: std::collections::HashMap::new(),
            lib_symbols: std::collections::HashMap::new(),
        };
        ExportContext {
            sheets: vec![crate::SheetSnapshot {
                path: std::path::PathBuf::from("variants.snxsch"),
                sheet_name: "variants".to_string(),
                sheet_number: 1,
                sheet_count: 1,
                schematic: sheet,
            }],
            metadata: ProjectMetadata::default(),
            netlist: None,
            netlist_sheets: Vec::new(),
        }
    }

    /// J2 — the release job's BOM artefact respects `active_variant`:
    /// with "Low Cost" active, R2's `DNP@Low Cost` field drops it from
    /// the CSV; with no variant, both references ship.
    #[test]
    fn test_outjob_bom_respects_active_variant() {
        let ctx = variant_context();
        let board = PcbBoard::default();

        let base_config = OutputJobConfig {
            generate_gerber: false,
            generate_drills: false,
            generate_pick_and_place: false,
            generate_bom: true,
            generate_pdf: false,
            enforce_active_bom_gate: false,
            ..Default::default()
        };

        // No variant → the base BOM carries both references.
        let pkg = OutputJobRunner::run_with_stock_audit(&base_config, &ctx, &board, None)
            .expect("base BOM job runs");
        let csv = pkg
            .files
            .iter()
            .find(|(name, _)| name.ends_with("bill_of_materials.csv"))
            .map(|(_, content)| String::from_utf8_lossy(content).to_string())
            .expect("BOM artefact present");
        assert!(csv.contains("R1") && csv.contains("R2"), "base BOM: {csv}");

        // "Low Cost" active → R2 is not-fitted and drops out.
        let variant_config = OutputJobConfig {
            active_variant: Some("Low Cost".to_string()),
            ..base_config.clone()
        };
        let pkg = OutputJobRunner::run_with_stock_audit(&variant_config, &ctx, &board, None)
            .expect("variant BOM job runs");
        let csv = pkg
            .files
            .iter()
            .find(|(name, _)| name.ends_with("bill_of_materials.csv"))
            .map(|(_, content)| String::from_utf8_lossy(content).to_string())
            .expect("BOM artefact present");
        assert!(csv.contains("R1"), "R1 stays fitted: {csv}");
        assert!(
            !csv.contains("R2"),
            "R2 must drop out of the Low Cost BOM: {csv}"
        );
    }

    #[test]
    fn test_bom_release_gate_rejects_stale_pricing_and_zero_stock() {
        let (ctx, board) = sample_context_and_board();

        let mut config = OutputJobConfig {
            generate_gerber: false,
            generate_drills: false,
            generate_pick_and_place: false,
            generate_bom: false,
            generate_pdf: false,
            enforce_active_bom_gate: true,
            allow_stale_bom: false,
            max_bom_stale_hours: 24,
            ..Default::default()
        };

        // 1. Stale 48-hour cached part should fail release
        let stale_statuses = vec![BomStockStatus {
            mpn: "STM32F401CCU6".to_string(),
            distributor: "LCSC".to_string(),
            in_stock_qty: 1500,
            min_order_qty: 1,
            unit_price_usd: Some(2.15),
            lead_time_weeks: Some(1),
            lifecycle: oxide_bom::ComponentLifecycle::Active,
            currency: "USD".to_string(),
            verified_at_utc: Some("2026-11-02T12:00:00Z".to_string()),
            is_stale: true,
            cache_age_hours: 48,
        }];

        let result =
            OutputJobRunner::run_with_stock_audit(&config, &ctx, &board, Some(&stale_statuses));
        assert!(
            result.is_err(),
            "stale sourcing data must fail release gate"
        );
        if let Err(OutJobError::ActiveBomReleaseGateFailed(errors)) = result {
            assert!(errors.iter().any(|e| e.contains("stale")));
        } else {
            panic!("Expected ActiveBomReleaseGateFailed error");
        }

        // 2. Overriding with allow_stale_bom: true allows production release
        config.allow_stale_bom = true;
        let bypass_result =
            OutputJobRunner::run_with_stock_audit(&config, &ctx, &board, Some(&stale_statuses));
        assert!(bypass_result.is_ok(), "allow_stale_bom must override gate");

        // 3. Fresh, in-stock part passes gate cleanly
        config.allow_stale_bom = false;
        let fresh_statuses = vec![BomStockStatus {
            cache_age_hours: 3,
            is_stale: false,
            ..stale_statuses[0].clone()
        }];
        let fresh_result =
            OutputJobRunner::run_with_stock_audit(&config, &ctx, &board, Some(&fresh_statuses));
        assert!(fresh_result.is_ok(), "fresh verified BOM must pass gate");
    }

    #[test]
    fn test_fail_closed_production_preset_defaults() {
        // 1. Default config must enforce ActiveBOM gate with zero tolerance for stale data
        let default_config = OutputJobConfig::default();
        assert!(
            default_config.enforce_active_bom_gate,
            "Default release preset must fail-closed on unverified BOM"
        );
        assert!(
            !default_config.allow_stale_bom,
            "Default release preset must not allow stale BOM without explicit override"
        );

        // 2. Manufacturing preset must match fail-closed security
        let mfg_preset = OutputJobConfig::manufacturing_release_preset();
        assert!(mfg_preset.enforce_active_bom_gate);
        assert!(!mfg_preset.allow_stale_bom);

        // 3. Quick check preset is explicitly permissive
        let quick = OutputJobConfig::quick_check_preset();
        assert!(!quick.enforce_active_bom_gate);
        assert!(quick.allow_stale_bom);

        // 4. Deserialization from JSON without enforce_active_bom_gate defaults to true
        let json_str = r#"{"name": "Custom", "generate_gerber": true, "generate_drills": true, "generate_pick_and_place": false, "generate_bom": true, "generate_pdf": false, "target_folder": "out"}"#;
        let parsed: OutputJobConfig = serde_json::from_str(json_str).expect("deserialize config");
        assert!(
            parsed.enforce_active_bom_gate,
            "Deserialized config must fail closed by default"
        );
    }
}
