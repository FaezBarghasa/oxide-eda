//! OrCAD 26.1-style simulation personas (H2H-PLAN E5): predefined
//! simulator-option sets. A persona is a named [`SimulationConfig`]
//! preset plus a display description; runs may override individual
//! fields per execution (`overrides`), exactly like OrCAD's persona
//! model. Config-file driven: `load_persona_configs` reads a TOML
//! file of personas, falling back to the built-in defaults when the
//! file is absent or malformed (a broken persona file must never
//! brick the dashboard).

use std::collections::BTreeMap;
use std::path::Path;

use oxide_types::sim::SimulationConfig;
use serde::{Deserialize, Serialize};

/// One persona: a named option set + what it is for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimPersona {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub config: SimulationConfig,
}

/// The persona catalogue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PersonaSet {
    pub personas: Vec<SimPersona>,
}

impl PersonaSet {
    /// Built-in personas (OrCAD-style analysis presets).
    pub fn built_ins() -> Self {
        Self {
            personas: vec![
                SimPersona {
                    name: "Transient default".to_string(),
                    description: "1 ms transient at 1 µs steps — the F9 default.".to_string(),
                    config: SimulationConfig::default(),
                },
                SimPersona {
                    name: "Fast probe".to_string(),
                    description: "Coarse 10 µs steps for quick board-level checks.".to_string(),
                    config: SimulationConfig {
                        custom_options: BTreeMap::from([(
                            "step_time".to_string(),
                            "1e-5".to_string(),
                        )]),
                        ..SimulationConfig::default()
                    },
                },
                SimPersona {
                    name: "High-precision".to_string(),
                    description: "Tight tolerances (RELTOL 1e-6) for accuracy checks.".to_string(),
                    config: SimulationConfig {
                        reltol: 1e-6,
                        ..SimulationConfig::default()
                    },
                },
                SimPersona {
                    name: "Monte-Carlo seed".to_string(),
                    description: "Deterministic LCG seed persona for yield sweeps.".to_string(),
                    config: SimulationConfig::default(),
                },
            ],
        }
    }

    /// Look up a persona by name.
    pub fn get(&self, name: &str) -> Option<&SimPersona> {
        self.personas.iter().find(|p| p.name == name)
    }

    /// Load personas from a TOML config file. Malformed/missing file
    /// → the built-in set (never an error to the caller).
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::built_ins();
        };
        toml::from_str::<PersonaSet>(&text).unwrap_or_else(|_| Self::built_ins())
    }

    /// Apply per-run overrides on top of a persona's config. A
    /// `None` value in `overrides` keeps the persona value.
    pub fn resolve_with_overrides(
        &self,
        name: &str,
        overrides: &PersonaOverrides,
    ) -> SimulationConfig {
        let base = self.get(name).map(|p| p.config.clone()).unwrap_or_default();
        apply_overrides(base, overrides)
    }
}

/// Per-run persona overrides (E5): every field optional.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PersonaOverrides {
    #[serde(default)]
    pub reltol: Option<f64>,
    #[serde(default)]
    pub vntol: Option<f64>,
    #[serde(default)]
    pub abstol: Option<f64>,
    #[serde(default)]
    pub temp_c: Option<f64>,
}

/// Fold overrides into a config (pure).
pub fn apply_overrides(config: SimulationConfig, overrides: &PersonaOverrides) -> SimulationConfig {
    SimulationConfig {
        reltol: overrides.reltol.unwrap_or(config.reltol),
        vntol: overrides.vntol.unwrap_or(config.vntol),
        abstol: overrides.abstol.unwrap_or(config.abstol),
        temp_c: overrides.temp_c.unwrap_or(config.temp_c),
        ..config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_ins_have_four_orcad_style_personas() {
        let set = PersonaSet::built_ins();
        assert_eq!(set.personas.len(), 4);
        assert!(set.get("Transient default").is_some());
        assert!(set.get("High-precision").unwrap().config.reltol == 1e-6);
    }

    #[test]
    fn missing_or_malformed_file_falls_back_to_built_ins() {
        assert_eq!(
            PersonaSet::load(Path::new("/nonexistent/personas.toml"))
                .personas
                .len(),
            4
        );
        let dir = std::env::temp_dir().join("oxide_persona_malformed_test");
        std::fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("bad.toml");
        std::fs::write(&bad, "not = [ valid toml").unwrap();
        assert_eq!(PersonaSet::load(&bad).personas.len(), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn toml_config_file_roundtrip_and_load() {
        let dir = std::env::temp_dir().join("oxide_persona_load_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("personas.toml");
        let set = PersonaSet {
            personas: vec![SimPersona {
                name: "RF eye".to_string(),
                description: "Fast AC sweep for RF probes".to_string(),
                config: SimulationConfig::default(),
            }],
        };
        std::fs::write(&path, toml::to_string(&set).unwrap()).unwrap();
        let loaded = PersonaSet::load(&path);
        assert_eq!(loaded, set);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn per_run_overrides_win_over_persona() {
        let set = PersonaSet::built_ins();
        let cfg = set.resolve_with_overrides(
            "Transient default",
            &PersonaOverrides {
                reltol: Some(0.05),
                ..PersonaOverrides::default()
            },
        );
        assert!(
            (cfg.reltol - 0.05).abs() < 1e-12,
            "override wins: {}",
            cfg.reltol
        );
        // Unknown persona → defaults + overrides still apply.
        let cfg2 = set.resolve_with_overrides(
            "No such persona",
            &PersonaOverrides {
                temp_c: Some(85.0),
                ..PersonaOverrides::default()
            },
        );
        assert!((cfg2.temp_c - 85.0).abs() < 1e-12);
    }
}
