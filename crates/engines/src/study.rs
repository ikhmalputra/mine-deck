//! Proof D: a published study's cash flow through E24.
//!
//! The Selinsing 2019 feasibility study (Snowden, NI 43-101, Table 22.3)
//! gives a quarterly cash flow and its NPV and IRR. E24 rebuilds the net
//! cash from the printed lines and computes both in the study's convention.
//! The pass marks were frozen and hashed before this code ran.
//!
//! What it does not do: the report does not give its tax method, so the
//! study's tax line is an input. E24's own tax is reported beside it.

/// The frozen pre-registration.
pub const PREREGISTRATION: &str =
    include_str!("../fixtures/studies/selinsing_2019_fs_preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "8f42d4d6bfc32947";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
    }
}
