//! Deterministic 256-bit Canonical Content Hasher (zero external deps, zero `DefaultHasher`).
//!
//! Guarantees:
//! - Process-independent, seed-fixed output across platforms and runs (`H(d)`).
//! - Canonical IEEE-754 float encoding: `-0.0` normalizes to `+0.0`, all `NaN` bit patterns
//!   collapse to a single canonical quiet-NaN tag (`0x7FF8_0000_0000_0000`).
//! - Length-prefixed sequences and sorted-key unordered collections (`hash_unordered`).

use std::fmt;

/// 256-bit deterministic canonical digest.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalDigest(pub [u8; 32]);

impl CanonicalDigest {
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(64);
        for b in &self.0 {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }
}

impl fmt::Debug for CanonicalDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CanonicalDigest({})", self.to_hex())
    }
}

impl fmt::Display for CanonicalDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

/// Pure-Rust 256-bit fixed-IV sponge hasher (deterministic, zero external deps).
#[derive(Clone)]
pub struct CanonicalHasher {
    state: [u64; 4],
    count: u64,
}

impl Default for CanonicalHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl CanonicalHasher {
    const IV: [u64; 4] = [
        0x243F_6A88_85A3_08D3,
        0x1319_8A2E_0370_7344,
        0xA409_3822_299F_31D0,
        0x082E_FA98_EC4E_6C89,
    ];

    #[inline]
    pub fn new() -> Self {
        Self {
            state: Self::IV,
            count: 0,
        }
    }

    #[inline]
    fn mix_u64(mut x: u64) -> u64 {
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }

    #[inline]
    pub fn write_u64(&mut self, v: u64) {
        let i = (self.count & 3) as usize;
        let j = ((self.count + 1) & 3) as usize;
        let mixed = Self::mix_u64(v ^ self.count.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        self.state[i] = self.state[i].wrapping_add(mixed).rotate_left(17);
        self.state[j] ^= self.state[i].wrapping_mul(0x517C_C1B7_2722_0A95);
        self.count = self.count.wrapping_add(1);
    }

    #[inline]
    pub fn write_i64(&mut self, v: i64) {
        self.write_u64(v as u64);
    }

    #[inline]
    pub fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }

    /// Canonical IEEE-754 encoding (`-0.0 -> +0.0`, all `NaN` -> single quiet NaN).
    #[inline]
    pub fn write_f64(&mut self, v: f64) {
        let bits = if v == 0.0 {
            0.0_f64.to_bits()
        } else if v.is_nan() {
            0x7FF8_0000_0000_0000_u64
        } else {
            v.to_bits()
        };
        self.write_u64(bits);
    }

    #[inline]
    pub fn write_point2(&mut self, p: [f64; 2]) {
        self.write_f64(p[0]);
        self.write_f64(p[1]);
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.write_usize(bytes.len());
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            self.write_u64(u64::from_le_bytes([
                c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7],
            ]));
        }
        let rem = chunks.remainder();
        if !rem.is_empty() {
            let mut buf = [0u8; 8];
            buf[..rem.len()].copy_from_slice(rem);
            self.write_u64(u64::from_le_bytes(buf));
        }
    }

    pub fn write_str(&mut self, s: &str) {
        self.write_bytes(s.as_bytes());
    }

    pub fn write_ring(&mut self, ring: &[[f64; 2]]) {
        self.write_usize(ring.len());
        for &p in ring {
            self.write_point2(p);
        }
    }

    /// Hash an unordered sequence canonically by sorting item digests first.
    pub fn write_unordered_digests(&mut self, mut digests: Vec<CanonicalDigest>) {
        digests.sort_unstable();
        self.write_usize(digests.len());
        for d in digests {
            self.write_bytes(&d.0);
        }
    }

    pub fn finalize(mut self) -> CanonicalDigest {
        // Finalization avalanche across all 4 lanes.
        self.write_u64(self.count);
        for round in 0..4 {
            let k = self.state[round];
            self.state[(round + 1) & 3] = Self::mix_u64(self.state[(round + 1) & 3] ^ k);
            self.state[(round + 2) & 3] =
                self.state[(round + 2) & 3].wrapping_add(k.rotate_left(23));
            self.state[(round + 3) & 3] ^= Self::mix_u64(k.wrapping_add(round as u64));
        }
        let mut out = [0u8; 32];
        for (i, lane) in self.state.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&lane.to_le_bytes());
        }
        CanonicalDigest(out)
    }
}

/// Convenience helper: hash a slice of strings independent of order.
pub fn digest_sorted_strings(items: &[&str]) -> CanonicalDigest {
    let mut sorted: Vec<&str> = items.to_vec();
    sorted.sort_unstable();
    let mut h = CanonicalHasher::new();
    h.write_usize(sorted.len());
    for s in sorted {
        h.write_str(s);
    }
    h.finalize()
}

/// Convenience helper: hash a slice of 2D rings independent of order.
pub fn digest_rings(rings: &[Vec<[f64; 2]>]) -> CanonicalDigest {
    let digests: Vec<CanonicalDigest> = rings
        .iter()
        .map(|r| {
            let mut h = CanonicalHasher::new();
            h.write_ring(r);
            h.finalize()
        })
        .collect();
    let mut h = CanonicalHasher::new();
    h.write_unordered_digests(digests);
    h.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_hash_normalizes_neg_zero_and_nan() {
        let mut h1 = CanonicalHasher::new();
        h1.write_f64(-0.0);
        h1.write_f64(f64::NAN);
        let mut h2 = CanonicalHasher::new();
        h2.write_f64(0.0);
        h2.write_f64(f64::from_bits(0x7FF8_0000_0000_0042));
        assert_eq!(h1.finalize(), h2.finalize());
    }

    #[test]
    fn canonical_hash_is_order_independent_for_sets() {
        let a = digest_sorted_strings(&["U1", "R2", "C10"]);
        let b = digest_sorted_strings(&["C10", "U1", "R2"]);
        assert_eq!(a, b);
    }
}
