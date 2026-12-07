//! Proof A: the Selinsing replay.
//!
//! The pre-registration (priors, thresholds, price deck, engine versions)
//! was frozen and hashed before any drill data was loaded. Its hash is
//! fixed here, so a later edit to it fails the build.

use mine_deck_platform::RevisionHash;

/// The frozen pre-registration, as committed before the data.
pub const PREREGISTRATION: &str = include_str!("../fixtures/selinsing/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "4069931224be1fcb";

/// The revision hash of the pre-registration as it stands.
pub fn preregistration_hash() -> String {
    let v: serde_json::Value =
        serde_json::from_str(PREREGISTRATION).expect("pre-registration is valid JSON");
    RevisionHash::of(&v)
        .expect("JSON value serialises")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(), FROZEN_HASH);
    }
}
