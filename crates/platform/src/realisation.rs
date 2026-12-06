//! One Monte Carlo path from rock to cash.
//!
//! Realisation *r* of the deposit gives schedule *r*, plant result *r* and
//! NPV *r*. Every stage takes the same [`Realisation`], and derives its own
//! stream from it, so stages never draw independent uncertainty by accident
//! and the same seed always gives the same result.

use serde::{Deserialize, Serialize};

use crate::revision::fnv1a_64;

/// One path through the chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Realisation {
    /// Index of the realisation within its set.
    pub index: u32,
    /// Seed of the whole set.
    pub seed: u64,
}

impl Realisation {
    /// A random stream for one stage of this realisation.
    ///
    /// The stream depends only on the set seed, the index and the stage name.
    pub fn stream(&self, stage: &str) -> SplitMix64 {
        let mut key = Vec::with_capacity(12 + stage.len());
        key.extend_from_slice(&self.seed.to_le_bytes());
        key.extend_from_slice(&self.index.to_le_bytes());
        key.extend_from_slice(stage.as_bytes());
        SplitMix64::new(fnv1a_64(&key))
    }
}

/// SplitMix64 (Steele, Lea and Flood, 2014): small, fast and reproducible on
/// every platform.
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator from a seed.
    pub fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A uniform draw in [0, 1), with 53 bits of precision.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// A standard normal draw (Box–Muller, one value per call).
    pub fn next_normal(&mut self) -> f64 {
        // 1 − u is in (0, 1], so the log is finite.
        let u1 = 1.0 - self.next_f64();
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_draws_have_unit_spread() {
        let mut g = SplitMix64::new(7);
        let n = 200_000;
        let xs: Vec<f64> = (0..n).map(|_| g.next_normal()).collect();
        let mean = xs.iter().sum::<f64>() / n as f64;
        let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n as f64;
        assert!(mean.abs() < 0.01, "mean {mean}");
        assert!((var - 1.0).abs() < 0.01, "var {var}");
    }

    #[test]
    fn splitmix64_matches_reference_output() {
        // First outputs for seed 1234567, from the reference C implementation.
        let mut g = SplitMix64::new(1_234_567);
        assert_eq!(g.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(g.next_u64(), 3_203_168_211_198_807_973);
    }

    #[test]
    fn same_seed_same_stream_and_stages_differ() {
        let r = Realisation { index: 7, seed: 42 };
        let a: Vec<u64> = (0..4)
            .map({
                let mut s = r.stream("plant");
                move |_| s.next_u64()
            })
            .collect();
        let b: Vec<u64> = (0..4)
            .map({
                let mut s = r.stream("plant");
                move |_| s.next_u64()
            })
            .collect();
        let c: Vec<u64> = (0..4)
            .map({
                let mut s = r.stream("geology");
                move |_| s.next_u64()
            })
            .collect();
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn uniform_draws_stay_in_range() {
        let mut g = SplitMix64::new(9);
        for _ in 0..10_000 {
            let u = g.next_f64();
            assert!((0.0..1.0).contains(&u));
        }
    }
}
