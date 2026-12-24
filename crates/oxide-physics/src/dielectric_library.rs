//! Open dielectric material library presets for Layer Stack Manager and BEM SI.

/// Dielectric laminate / prepreg entry with nominal RF/high-speed properties.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DielectricMaterial {
    pub name: &'static str,
    pub vendor: &'static str,
    /// Relative permittivity (Dk) at `ref_freq_ghz`.
    pub er: f64,
    /// Loss tangent (Df) at `ref_freq_ghz`.
    pub loss_tangent: f64,
    pub ref_freq_ghz: f64,
    pub tg_celsius: f64,
}

/// Built-in open dielectric material presets.
pub const DEFAULT_DIELECTRICS: &[DielectricMaterial] = &[
    DielectricMaterial {
        name: "FR-4 Standard",
        vendor: "Generic",
        er: 4.3,
        loss_tangent: 0.020,
        ref_freq_ghz: 1.0,
        tg_celsius: 135.0,
    },
    DielectricMaterial {
        name: "Isola 370HR",
        vendor: "Isola",
        er: 4.04,
        loss_tangent: 0.021,
        ref_freq_ghz: 2.0,
        tg_celsius: 180.0,
    },
    DielectricMaterial {
        name: "Megtron 6",
        vendor: "Panasonic",
        er: 3.71,
        loss_tangent: 0.002,
        ref_freq_ghz: 10.0,
        tg_celsius: 185.0,
    },
    DielectricMaterial {
        name: "RO4350B",
        vendor: "Rogers",
        er: 3.48,
        loss_tangent: 0.0037,
        ref_freq_ghz: 10.0,
        tg_celsius: 280.0,
    },
    DielectricMaterial {
        name: "Polyimide Flex",
        vendor: "Generic",
        er: 3.4,
        loss_tangent: 0.004,
        ref_freq_ghz: 1.0,
        tg_celsius: 300.0,
    },
];

/// Case-insensitive lookup in [`DEFAULT_DIELECTRICS`].
pub fn find_dielectric(name: &str) -> Option<&'static DielectricMaterial> {
    DEFAULT_DIELECTRICS
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_builtin_dielectric_case_insensitively() {
        let m = find_dielectric("ro4350b").expect("Rogers RO4350B preset");
        assert!((m.er - 3.48).abs() < 1e-6);
        assert!(find_dielectric("nonexistent-material").is_none());
    }
}
