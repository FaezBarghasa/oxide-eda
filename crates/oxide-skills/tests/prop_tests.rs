use oxide_skills::is_power_of_two;
use proptest::prelude::*;

proptest! {
    #[test]
    fn is_power_of_two_matches_reference(n in 0u64..=1_000_000) {
        let expected = n > 0 && (n.is_power_of_two());
        prop_assert_eq!(is_power_of_two(n), expected);
    }

    #[test]
    fn powers_of_two_are_detected(k in 0u32..64) {
        prop_assert!(is_power_of_two(1u64 << k));
    }
}
