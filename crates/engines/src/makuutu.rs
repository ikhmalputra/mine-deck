//! Proof D, REE half: the Makuutu 2021 scoping study through E24.
//!
//! The study prints totals, not an annual table. E24 rebuilds the annual
//! schedule from the rules the study states and is judged against the
//! study's own NPV and IRR ranges. The rules were frozen first.

/// The frozen pre-registration.
pub const PREREGISTRATION: &str =
    include_str!("../fixtures/studies/makuutu_2021_scoping_preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "476f16741d9d09d9";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    #[test]
    fn the_preregistration_is_the_frozen_one() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
    }
}
