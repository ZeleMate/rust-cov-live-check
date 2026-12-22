//! Rust Cov Live Check.

pub mod math;

/// Return a greeting. Replace with real code.
#[must_use]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Return a farewell.
#[must_use]
pub fn farewell(name: &str) -> String {
    format!("Goodbye, {name}!")
}

#[cfg(test)]
mod tests {
    use super::{farewell, greet};
    use proptest::prelude::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("world"), "Hello, world!");
    }

    #[test]
    fn bids_farewell() {
        assert_eq!(farewell("world"), "Goodbye, world!");
    }

    proptest! {
        #[test]
        fn always_contains_name(name in ".*") {
            prop_assert!(greet(&name).contains(&name));
        }
    }
}
