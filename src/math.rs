//! Basic math helpers for coverage testing.

use std::cmp::Ordering;

/// Add two integers.
///
/// # Examples
///
/// ```
/// assert_eq!(rust_cov_live_check::math::add(2, 3), 5);
/// ```
#[must_use]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Classify an integer by sign.
#[must_use]
pub fn classify(n: i32) -> &'static str {
    match n.cmp(&0) {
        Ordering::Less => "negative",
        Ordering::Equal => "zero",
        Ordering::Greater => "positive",
    }
}

#[cfg(test)]
mod tests {
    use super::{add, classify};
    use proptest::prelude::*;

    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn classifies_signs() {
        assert_eq!(classify(-1), "negative");
        assert_eq!(classify(0), "zero");
        assert_eq!(classify(1), "positive");
    }

    proptest! {
        #[test]
        fn add_is_commutative(a in -10_000..10_000_i32, b in -10_000..10_000_i32) {
            prop_assert_eq!(add(a, b), add(b, a));
        }
    }
}
