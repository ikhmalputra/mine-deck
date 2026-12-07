//! Proof F: E28 claim checks on public Malaysian figures.
//!
//! The pre-registration (rules, tolerances, the verdict each claim must get)
//! was frozen and hashed before any figure was loaded. Its hash is fixed
//! here, so a later edit to it fails the build.

/// The frozen pre-registration, as committed before the data.
pub const PREREGISTRATION: &str = include_str!("../fixtures/claims/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "88a13daa7e372a81";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
    }
}
