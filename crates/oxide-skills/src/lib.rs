//! `oxide-skills` — skill-catalogue primitives for Oxide-EDA.
//!
//! This crate exists to make the project's skill/ambition claims
//! machine-checkable instead of documentation-only. It implements the
//! small, zero-dependency primitives referenced by
//! `docs/SKILLS_IMPLEMENTATION.md`:
//!
//! - `FixedBuffer<const N: usize>` — const-generics, compile-time
//!   capacity (rust-pro / radical-first-principles / ambition).
//! - `parse_u32_strict` — `let-else` early return (rust-pro).
//! - `is_power_of_two` — branchless bit trick (ambition / demoscene
//!   pattern), verified by property tests.
//!
//! No `unsafe`, no heap allocation in the library code paths above.
//! The crate intentionally has **no** runtime dependencies so it can
//! be used from both `std` and future `no_std` targets.

/// Fixed-capacity buffer whose size is a compile-time generic.
///
/// Constructing a buffer larger than `N` is impossible by type:
/// `push` returns `false` instead of overflowing, and the array
/// itself is never reallocated.
pub struct FixedBuffer<const N: usize> {
    data: [u8; N],
    len: usize,
}

impl<const N: usize> FixedBuffer<N> {
    pub const fn new() -> Self {
        Self { data: [0; N], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub const fn capacity(&self) -> usize {
        N
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Append `byte` if capacity remains. Returns `false` on overflow
    /// (never panics, never allocates).
    pub fn push(&mut self, byte: u8) -> bool {
        if self.len >= N {
            return false;
        }
        self.data[self.len] = byte;
        self.len += 1;
        true
    }
}

impl<const N: usize> Default for FixedBuffer<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse a `u32` with a `let-else` early return.
///
/// Returns `None` for empty input, non-digit input, or values that
/// overflow `u32`. Demonstrates the Rust 2024 `let-else` idiom
/// without introducing a separate error type for this helper.
pub fn parse_u32_strict(s: &str) -> Option<u32> {
    let digits = s.strip_prefix('+').unwrap_or(s);
    let Some(first) = digits.as_bytes().first() else {
        return None;
    };
    if !first.is_ascii_digit() {
        return None;
    }
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok()
}

/// Branchless power-of-two check: `n > 0 && (n & (n - 1)) == 0`.
pub fn is_power_of_two(n: u64) -> bool {
    n != 0 && (n & (n - 1)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_buffer_rejects_overflow() {
        let mut buf = FixedBuffer::<2>::new();
        assert!(buf.push(1));
        assert!(buf.push(2));
        assert!(!buf.push(3));
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.capacity(), 2);
    }

    #[test]
    fn parse_u32_strict_rejects_garbage() {
        assert_eq!(parse_u32_strict("42"), Some(42));
        assert_eq!(parse_u32_strict(""), None);
        assert_eq!(parse_u32_strict("12x"), None);
        assert_eq!(parse_u32_strict("4294967296"), None);
    }

    #[test]
    fn power_of_two_table() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(1000));
    }
}
