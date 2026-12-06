//! The reference checks: each engine against its published reference.
//!
//! The same list runs in `cargo test` (`tests/reference.rs`) and from the
//! command line (`mine-deck check`), so what CI proves is what the deck prints.

use crate::{comminution, drillhole, economics, metal, royalty};

/// How a result is compared with its reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tolerance {
    /// Equal when both are rounded to this many significant figures.
    SigFigs(u32),
    /// Absolute difference at most this.
    Abs(f64),
    /// Exactly equal.
    Exact,
}

/// One check.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// Engine ID and name.
    pub engine: &'static str,
    /// What is reproduced, and where it comes from.
    pub reference: &'static str,
    /// The published value.
    pub expected: f64,
    /// What the engine gives.
    pub got: f64,
    /// The tolerance, stated before the check runs.
    pub tolerance: Tolerance,
}

fn round_sig(v: f64, sig: u32) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    let mag = v.abs().log10().floor() as i32;
    let scale = 10f64.powi(sig as i32 - 1 - mag);
    (v * scale).round() / scale
}

impl Check {
    /// Whether the engine meets its reference.
    pub fn passes(&self) -> bool {
        match self.tolerance {
            Tolerance::SigFigs(s) => round_sig(self.got, s) == round_sig(self.expected, s),
            Tolerance::Abs(t) => (self.got - self.expected).abs() <= t,
            Tolerance::Exact => self.got == self.expected,
        }
    }
}

/// Every reference check in milestone 1.
pub fn checks() -> Vec<Check> {
    let bond = comminution::bond_specific_energy(16.5, 2000.0, 75.0, 1.0).unwrap_or(f64::NAN);

    let r = 100.0;
    let md = std::f64::consts::PI * r / 2.0;
    let hole = drillhole::Hole::desurvey(
        drillhole::Collar {
            at: drillhole::Xyz {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            azimuth: 90.0,
            dip: -90.0,
        },
        &[
            drillhole::Station {
                depth: 0.0,
                azimuth: 90.0,
                dip: -90.0,
            },
            drillhole::Station {
                depth: md,
                azimuth: 90.0,
                dip: 0.0,
            },
        ],
    );
    let end = hole.at(md);

    let flows = [-100.0, 60.0, 60.0];
    let x = (-60.0 + 27_600f64.sqrt()) / 120.0;

    vec![
        Check {
            engine: comminution::ENGINE,
            reference: "Bond worked example: Wi 16.5, F80 2,000 µm, P80 75 µm → 15.4 kWh/t",
            expected: 15.4,
            got: bond,
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "Faraday: 3F/M for Nd → 557 Ah/kg",
            expected: 557.0,
            got: metal::nd_charge_ah_per_kg(),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "Nd2O3 is 85.7% Nd by mass",
            expected: 85.7,
            got: 100.0 * metal::metal_fraction_in_sesquioxide(metal::atomic_weight::ND),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "SO2 : CN- = 2.46 g/g for cyanide destruction",
            expected: 2.46,
            got: metal::so2_per_cn_g_per_g(),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: drillhole::ENGINE,
            reference:
                "Quarter-circle build, R 100 m: end 100 m east, 100 m down; largest error, m",
            expected: 0.0,
            got: (end.x - r).abs().max((end.z + r).abs()).max(end.y.abs()),
            tolerance: Tolerance::Abs(1e-9),
        },
        Check {
            engine: economics::ENGINE,
            reference: "IRR of −100, 60, 60 against its closed-form root",
            expected: 1.0 / x - 1.0,
            got: economics::irr(&flows).unwrap_or(f64::NAN),
            tolerance: Tolerance::Abs(1e-9),
        },
        Check {
            engine: royalty::ENGINE,
            reference: "Perak: RM111 m REE royalty at 12% implies RM925 m value",
            expected: 925_000_000.0,
            got: royalty::implied_value_sen(111_000_000_00, 1200) / 100.0,
            tolerance: Tolerance::Exact,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn significant_figures() {
        assert_eq!(round_sig(15.363, 3), 15.4);
        assert_eq!(round_sig(557.43, 3), 557.0);
        assert_eq!(round_sig(0.0012345, 2), 0.0012);
    }
}
