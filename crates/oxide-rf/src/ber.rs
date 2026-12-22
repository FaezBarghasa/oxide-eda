//! Bit Error Rate (BER) Analysis and Waterfall Curves.

use serde::{Deserialize, Serialize};

/// BER Point vs SNR / Eb/N0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BerPoint {
    pub eb_n0_db: f64,
    pub transmitted_bits: u64,
    pub bit_errors: u64,
    pub ber: f64,
}

/// Bit Error Rate Curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BerCurve {
    pub modulation_name: String,
    pub points: Vec<BerPoint>,
}

impl BerCurve {
    pub fn new(modulation_name: impl Into<String>) -> Self {
        Self {
            modulation_name: modulation_name.into(),
            points: Vec::new(),
        }
    }

    /// Theoretical BPSK/QPSK BER in AWGN: $P_b = \frac{1}{2} \text{erfc}\left(\sqrt{\frac{E_b}{N_0}}\right) = Q\left(\sqrt{\frac{2E_b}{N_0}}\right)$
    pub fn theoretical_bpsk_awgn(eb_n0_db_range: &[f64]) -> Self {
        let mut curve = Self::new("Theoretical BPSK (AWGN)");
        for &eb_n0_db in eb_n0_db_range {
            let eb_n0_lin = 10.0f64.powf(eb_n0_db / 10.0);
            let ber = 0.5 * erfc((eb_n0_lin).sqrt());
            curve.points.push(BerPoint {
                eb_n0_db,
                transmitted_bits: 1_000_000,
                bit_errors: (ber * 1_000_000.0).round() as u64,
                ber,
            });
        }
        curve
    }
}

/// Complementary error function approximation.
fn erfc(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.5 * x.abs());
    let tau = t
        * (-x * x - 1.26551223
            + t * (1.00002368
                + t * (0.37409196
                    + t * (0.09678418
                        + t * (-0.18628806
                            + t * (0.27886807
                                + t * (-1.13520398
                                    + t * (1.48851587 + t * (-0.82215223 + t * 0.17087277)))))))))
            .exp();
    if x >= 0.0 { tau } else { 2.0 - tau }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S4 judge — the theoretical BPSK/AWGN waterfall must land on the
    /// closed-form anchors: P_b(0 dB) = ½·erfc(1) ≈ 0.0787,
    /// P_b(4.5 dB) ≈ 8.9e-3, and the curve must fall monotonically.
    #[test]
    fn theoretical_bpsk_waterfall_matches_closed_form() {
        let curve = BerCurve::theoretical_bpsk_awgn(&[0.0, 2.0, 4.5, 7.0, 10.0]);
        assert_eq!(curve.points.len(), 5);
        assert_eq!(curve.modulation_name, "Theoretical BPSK (AWGN)");

        // 0 dB: ½·erfc(1) = ½·0.15730 = 0.07865.
        assert!(
            (curve.points[0].ber - 0.078_65).abs() < 5e-4,
            "P_b(0 dB) = {} (expected ≈ 0.0787)",
            curve.points[0].ber
        );
        // 4.5 dB: Q(√(2·10^0.45)) = Q(2.372) ≈ 8.86e-3.
        assert!(
            (curve.points[2].ber - 8.86e-3).abs() < 5e-4,
            "P_b(4.5 dB) = {} (expected ≈ 0.0089)",
            curve.points[2].ber
        );
        // 10 dB: ½·erfc(√10) = ½·erfc(3.162) ≈ 2.9e-5 — deep in the tail.
        assert!(
            curve.points[4].ber < 1e-4 && curve.points[4].ber > 1e-6,
            "P_b(10 dB) = {} (expected ~1e-5)",
            curve.points[4].ber
        );
        // Monotonicity: more signal → fewer errors, strictly.
        for pair in curve.points.windows(2) {
            assert!(
                pair[1].ber < pair[0].ber,
                "BER must fall with Eb/N0: {} → {}",
                pair[0].ber,
                pair[1].ber
            );
        }
        // Error counts stay consistent with the rate.
        for p in &curve.points {
            let implied = (p.ber * p.transmitted_bits as f64).round() as u64;
            assert!(
                (implied as i64 - p.bit_errors as i64).abs() <= 1,
                "bit_errors {} inconsistent with ber {} over {} bits",
                p.bit_errors,
                p.ber,
                p.transmitted_bits
            );
        }
    }
}
