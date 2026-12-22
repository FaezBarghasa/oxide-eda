//! S-Parameter Network Analysis and Smith Chart projection for RF circuits.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Complex number representation for RF impedance and scattering parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Complex64 {
    pub re: f64,
    pub im: f64,
}

impl Complex64 {
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn zero() -> Self {
        Self { re: 0.0, im: 0.0 }
    }

    pub fn one() -> Self {
        Self { re: 1.0, im: 0.0 }
    }

    pub fn norm_sq(&self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn norm(&self) -> f64 {
        self.norm_sq().sqrt()
    }

    pub fn arg(&self) -> f64 {
        self.im.atan2(self.re)
    }

    pub fn to_db(&self) -> f64 {
        let mag = self.norm();
        if mag <= 1e-15 {
            -300.0
        } else {
            20.0 * mag.log10()
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        Self {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        Self {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }

    pub fn mul(&self, other: &Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }

    pub fn div(&self, other: &Self) -> Option<Self> {
        let denom = other.norm_sq();
        if denom == 0.0 {
            None
        } else {
            Some(Self {
                re: (self.re * other.re + self.im * other.im) / denom,
                im: (self.im * other.re - self.re * other.im) / denom,
            })
        }
    }
}

/// 2-Port Scattering Parameters Matrix ($S_{11}, S_{21}, S_{12}, S_{22}$).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SParameters2Port {
    pub freq_hz: f64,
    pub s11: Complex64,
    pub s21: Complex64,
    pub s12: Complex64,
    pub s22: Complex64,
    pub z0: f64,
}

impl SParameters2Port {
    /// Return Loss (dB) at Port 1: $RL_1 = -20 \log_{10} |S_{11}|$
    pub fn return_loss_port1_db(&self) -> f64 {
        -self.s11.to_db()
    }

    /// Insertion Loss (dB) from Port 1 to Port 2: $IL = -20 \log_{10} |S_{21}|$
    pub fn insertion_loss_db(&self) -> f64 {
        -self.s21.to_db()
    }

    /// Voltage Standing Wave Ratio (VSWR) at Port 1: $VSWR = \frac{1 + |S_{11}|}{1 - |S_{11}|}$
    pub fn vswr_port1(&self) -> f64 {
        let mag = self.s11.norm();
        if mag >= 0.99999 {
            100.0
        } else {
            (1.0 + mag) / (1.0 - mag)
        }
    }

    /// Converts $S_{11}$ reflection coefficient $\Gamma$ into normalized input impedance:
    /// $z_{in} = \frac{1 + \Gamma}{1 - \Gamma}$
    pub fn normalized_z_in(&self) -> Option<Complex64> {
        let num = Complex64::one().add(&self.s11);
        let den = Complex64::one().sub(&self.s11);
        num.div(&den)
    }

    /// Projected coordinate on a normalized Smith Chart (reflection coefficient $\Gamma = u + jv$).
    pub fn smith_chart_point(&self) -> (f64, f64) {
        (self.s11.re, self.s11.im)
    }
}

/// Complete S-parameter frequency dataset over a sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SParameterDataset {
    pub z0: f64,
    pub points: Vec<SParameters2Port>,
}

impl SParameterDataset {
    pub fn new(z0: f64) -> Self {
        Self {
            z0,
            points: Vec::new(),
        }
    }

    pub fn add_point(&mut self, point: SParameters2Port) {
        self.points.push(point);
    }

    /// Generates standard Touchstone v1.1 `.s2p` file string.
    pub fn to_touchstone_s2p(&self) -> String {
        let mut out = String::new();
        out.push_str("! Touchstone 2-Port S-Parameters exported from Oxide EDA\n");
        out.push_str(&format!("# HZ S DB R {}\n", self.z0));
        out.push_str("! freq  |S11| ang(S11)  |S21| ang(S21)  |S12| ang(S12)  |S22| ang(S22)\n");

        for p in &self.points {
            let s11_db = p.s11.to_db();
            let s11_deg = p.s11.arg() * 180.0 / PI;
            let s21_db = p.s21.to_db();
            let s21_deg = p.s21.arg() * 180.0 / PI;
            let s12_db = p.s12.to_db();
            let s12_deg = p.s12.arg() * 180.0 / PI;
            let s22_db = p.s22.to_db();
            let s22_deg = p.s22.arg() * 180.0 / PI;

            out.push_str(&format!(
                "{:e} {:.3} {:.2} {:.3} {:.2} {:.3} {:.2} {:.3} {:.2}\n",
                p.freq_hz, s11_db, s11_deg, s21_db, s21_deg, s12_db, s12_deg, s22_db, s22_deg
            ));
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matched_line_dataset() -> SParameterDataset {
        // Perfect 50 Ω line: S11 = S22 = 0, S21 = S12 = 1 ∠ −30°.
        let phase = (-30.0f64).to_radians();
        let s21 = Complex64::new(phase.cos(), phase.sin());
        let mut ds = SParameterDataset::new(50.0);
        ds.add_point(SParameters2Port {
            freq_hz: 2.4e9,
            s11: Complex64::zero(),
            s21,
            s12: s21,
            s22: Complex64::zero(),
            z0: 50.0,
        });
        ds
    }

    /// S6 judge — return loss, insertion loss and VSWR land on their
    /// closed-form anchors.
    #[test]
    fn rl_il_vswr_match_closed_form() {
        let p = SParameters2Port {
            freq_hz: 1e9,
            s11: Complex64::new(0.5, 0.0), // |S11| = 0.5 → RL = 6.02 dB
            s21: Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0), // −3 dB → IL = 3.01 dB
            s12: Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0),
            s22: Complex64::new(0.5, 0.0),
            z0: 50.0,
        };
        assert!(
            (p.return_loss_port1_db() - 6.020_6).abs() < 1e-3,
            "RL = {}",
            p.return_loss_port1_db()
        );
        assert!(
            (p.insertion_loss_db() - 3.010_3).abs() < 1e-3,
            "IL = {}",
            p.insertion_loss_db()
        );
        // VSWR(|Γ| = 1/3) = (1 + 1/3)/(1 − 1/3) = 2.
        let third = SParameters2Port {
            s11: Complex64::new(1.0 / 3.0, 0.0),
            ..p
        };
        assert!(
            (third.vswr_port1() - 2.0).abs() < 1e-9,
            "VSWR = {}",
            third.vswr_port1()
        );
        // Γ = 0.5 → z_in = (1 + 0.5)/(1 − 0.5) = 3 (normalized).
        let z = p.normalized_z_in().expect("div by non-zero");
        assert!(
            (z.re - 3.0).abs() < 1e-9 && z.im.abs() < 1e-9,
            "z_in = {:?}",
            z
        );
    }

    /// S6 judge — Touchstone v1.1 `.s2p` export: correct header,
    /// format, and a lossless line's rows round-trip through the file
    /// text (dB/degree precision preserved).
    #[test]
    fn touchstone_s2p_export_round_trips() {
        let ds = matched_line_dataset();
        let text = ds.to_touchstone_s2p();
        let lines: Vec<&str> = text.lines().collect();

        // Header: comment, option line, data-column comment.
        assert!(lines[0].starts_with('!'), "first line must be a comment");
        assert_eq!(
            lines[1],
            "# HZ S DB R 50\n".trim_end(),
            "option line: {}",
            lines[1]
        );

        // Exactly one data row.
        let data: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| !l.starts_with('!') && !l.starts_with('#'))
            .collect();
        assert_eq!(data.len(), 1, "one frequency point → one data row");

        // Row: freq + 4 × (mag_dB, phase_deg).
        let fields: Vec<&str> = data[0].split_whitespace().collect();
        assert_eq!(fields.len(), 9, "s2p row must carry 9 fields: {:?}", fields);
        let freq: f64 = fields[0].parse().expect("freq in exponent form");
        assert!((freq - 2.4e9).abs() / 2.4e9 < 1e-6, "freq = {}", fields[0]);

        // |S11| = 0 → −300 dB floor; phase 0.00.
        assert!((fields[1].parse::<f64>().unwrap() - (-300.0)).abs() < 1e-6);
        assert!((fields[2].parse::<f64>().unwrap()).abs() < 1e-9);
        // |S21| = 1 → 0 dB… (1 ∠ −30° → 0 dB, −30°).
        assert!(fields[3].parse::<f64>().unwrap().abs() < 1e-3);
        let s21_deg: f64 = fields[4].parse().expect("phase");
        assert!((s21_deg + 30.0).abs() < 0.01, "S21 phase = {s21_deg}°");
    }
}
