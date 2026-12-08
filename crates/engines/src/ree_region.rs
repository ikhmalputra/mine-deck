//! E36 · Rare-earth regional score: a knowledge-driven score for
//! ion-adsorption clay on a map cell, from 0 to 1.
//!
//! Clay forms in the weathered profile of granite and stays where erosion is
//! low. So the score is the product of three memberships: near granite,
//! gentle slope and subdued relief. The breakpoints are frozen in
//! `crates/app/fixtures/ree_score/preregistration.json`; no deposit list was
//! used to set them.

/// Near a mapped intrusion: `km` from it, 0 on it.
pub fn host(km: f64) -> f64 {
    (-km.max(0.0) / 3.0).exp()
}

/// Gentle slope, degrees: best from 3 to 15, nothing above 30. Flat ground
/// scores half, since it is often alluvium over the granite.
pub fn slope(deg: f64) -> f64 {
    match deg {
        d if d < 3.0 => 0.5 + 0.5 * d.max(0.0) / 3.0,
        d if d <= 15.0 => 1.0,
        d if d < 30.0 => (30.0 - d) / 15.0,
        _ => 0.0,
    }
}

/// Subdued relief, m (spread of heights in the cell): best up to 40, 0.2
/// above 150.
pub fn relief(m: f64) -> f64 {
    match m {
        r if r <= 40.0 => 1.0,
        r if r < 150.0 => 1.0 - 0.8 * (r - 40.0) / 110.0,
        _ => 0.2,
    }
}

/// The score: host × slope × relief.
pub fn score(granite_km: f64, slope_deg: f64, relief_m: f64) -> f64 {
    host(granite_km) * slope(slope_deg) * relief(relief_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gentle_granite_scores_one_and_steep_or_far_ground_scores_little() {
        assert_eq!(score(0.0, 8.0, 30.0), 1.0);
        assert_eq!(score(0.0, 35.0, 30.0), 0.0);
        assert!((score(3.0, 8.0, 30.0) - (-1.0f64).exp()).abs() < 1e-12);
        assert!(score(20.0, 8.0, 30.0) < 0.01);
    }

    #[test]
    fn each_membership_follows_its_breakpoints() {
        assert_eq!(slope(0.0), 0.5);
        assert_eq!(slope(3.0), 1.0);
        assert_eq!(slope(15.0), 1.0);
        assert!((slope(22.5) - 0.5).abs() < 1e-12);
        assert_eq!(relief(40.0), 1.0);
        assert!((relief(95.0) - 0.6).abs() < 1e-12);
        assert_eq!(relief(400.0), 0.2);
        assert_eq!(host(0.0), 1.0);
    }
}
