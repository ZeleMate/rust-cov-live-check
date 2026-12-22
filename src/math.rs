//! Basic math helpers for coverage testing.

use std::cmp::Ordering;

/// Add two integers.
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
    use super::add;

    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
    }
}
