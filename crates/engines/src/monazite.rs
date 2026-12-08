//! E21 monazite and xenotime front end: caustic crack, hydrochloric acid
//! dissolution, thorium removal at pH 5.5. It hands a mixed rare-earth chloride
//! solution to E19, element by element, as E18 does for clay.
//!
//! - **Chemistry:** REPO₄ + 3 NaOH → RE(OH)₃ + Na₃PO₄, and
//!   Th₃(PO₄)₄ + 12 NaOH → 3 Th(OH)₄ + 4 Na₃PO₄; the hydroxides then dissolve
//!   in HCl.
//! - **Reference:** the caustic crack of Steenkampskraal monazite recovered 89%
//!   of the TREO (A. Uwais, UCT thesis, 2017, abstract). The default stage
//!   efficiencies are set to give it, so this is a calibration and not an
//!   independent check. Reagents follow the stoichiometry exactly.
//! - **Limits:** stage efficiencies are not published stage by stage. The
//!   element shares and mineral grades are illustrative until the concentrate is
//!   assayed. All rare earths are counted as RE₂O₃. Uranium is not tracked.
//!   Handling licensed radioactive residue is a rule in the jurisdiction pack,
//!   not part of this engine.

use crate::metal::atomic_weight::O;

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E21 monazite front end";

/// Standard atomic weights in [`crate::ree::ELEMENTS`] order, g/mol (IUPAC).
const RE_WEIGHT: [f64; 15] = [
    138.905, 140.116, 140.908, 144.242, 150.36, 151.964, 157.25, 158.925, 162.5, 164.93, 167.259,
    168.934, 173.045, 174.967, 88.906,
];
const NAOH: f64 = 39.997;
const NA3PO4: f64 = 163.94;
const HCL: f64 = 36.46;
const THO2: f64 = 232.038 + 2.0 * O;

/// Illustrative monazite distribution, % of TREO, in [`crate::ree::ELEMENTS`] order.
pub const MONAZITE_DIST: [f64; 15] = [
    23.0, 46.0, 5.0, 17.0, 2.5, 0.1, 1.7, 0.2, 0.8, 0.1, 0.2, 0.0, 0.1, 0.0, 2.4,
];
/// Illustrative xenotime distribution, % of TREO.
pub const XENOTIME_DIST: [f64; 15] = [
    1.2, 3.1, 0.5, 1.6, 1.1, 0.0, 3.5, 0.9, 8.3, 2.0, 6.4, 1.1, 6.8, 1.0, 61.0,
];

/// Front-end inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crack {
    /// Concentrate treated, t.
    pub tonnes: f64,
    /// Share of the concentrate that is monazite, then xenotime (0–1).
    pub minerals: [f64; 2],
    /// TREO in monazite, then xenotime (0–1).
    pub treo: [f64; 2],
    /// ThO₂ in monazite, then xenotime (0–1).
    pub tho2: [f64; 2],
    /// Share of the minerals the caustic converts (0–1).
    pub crack: f64,
    /// Share of the hydroxides the acid dissolves (0–1).
    pub dissolve: f64,
    /// Share of the dissolved thorium that precipitates at pH 5.5 (0–1).
    pub th_removal: f64,
    /// Share of the dissolved rare earths lost with it (0–1).
    pub re_loss: f64,
    /// Caustic fed as a multiple of the stoichiometric amount.
    pub naoh_excess: f64,
}

impl Default for Crack {
    fn default() -> Self {
        Crack {
            tonnes: 500.0,
            minerals: [0.7, 0.2],
            treo: [0.60, 0.60],
            tho2: [0.06, 0.01],
            crack: 0.95,
            dissolve: 0.96,
            th_removal: 0.99,
            re_loss: 0.024,
            naoh_excess: 1.5,
        }
    }
}

/// The front-end balance.
#[derive(Debug, Clone, PartialEq)]
pub struct CrackResult {
    /// TREO in the concentrate, t.
    pub feed_treo: f64,
    /// TREO in the chloride solution by element, t, in [`crate::ree::ELEMENTS`] order.
    pub solution: [f64; 15],
    /// Their sum, t.
    pub solution_treo: f64,
    /// Overall recovery (0–1).
    pub overall: f64,
    /// Each rare-earth loss, t TREO.
    pub losses: Vec<(&'static str, f64)>,
    /// ThO₂ in the feed, the residues and the solution, t.
    pub th: [f64; 3],
    /// Caustic fed, t.
    pub naoh: f64,
    /// Trisodium phosphate made, t (anhydrous).
    pub na3po4: f64,
    /// Hydrochloric acid consumed, t (as HCl).
    pub hcl: f64,
}

impl CrackResult {
    /// TREO in minus TREO out (solution plus losses), t. Zero to rounding.
    pub fn closure(&self) -> f64 {
        self.feed_treo - self.solution_treo - self.losses.iter().map(|l| l.1).sum::<f64>()
    }
}

/// Moles (t-mol) of rare earth in oxides by element.
fn re_moles(treo: &[f64; 15]) -> f64 {
    treo.iter()
        .zip(RE_WEIGHT)
        .map(|(m, a)| 2.0 * m / (2.0 * a + 3.0 * O))
        .sum()
}

/// Stoichiometric caustic needed, and trisodium phosphate made, to crack the
/// phosphates holding these rare-earth oxides and this ThO₂, t.
pub fn reagents(treo: &[f64; 15], tho2: f64) -> (f64, f64) {
    let (re, th) = (re_moles(treo), tho2 / THO2);
    ((3.0 * re + 4.0 * th) * NAOH, (re + 4.0 / 3.0 * th) * NA3PO4)
}

/// Run the front end.
pub fn crack(p: &Crack) -> CrackResult {
    let mass: [f64; 2] = p.minerals.map(|m| m * p.tonnes);
    let feed: [f64; 15] = std::array::from_fn(|k| {
        [MONAZITE_DIST, XENOTIME_DIST]
            .iter()
            .enumerate()
            .map(|(m, d)| mass[m] * p.treo[m] * d[k] / d.iter().sum::<f64>())
            .sum()
    });
    let feed_treo: f64 = feed.iter().sum();
    let th_feed = mass[0] * p.tho2[0] + mass[1] * p.tho2[1];
    let dissolved = p.crack * p.dissolve;
    let solution = feed.map(|f| f * dissolved * (1.0 - p.re_loss));
    let solution_treo: f64 = solution.iter().sum();
    let th_solution = th_feed * dissolved * (1.0 - p.th_removal);
    let (naoh, na3po4) = reagents(&feed, th_feed);
    CrackResult {
        feed_treo,
        solution,
        solution_treo,
        overall: if feed_treo > 0.0 {
            solution_treo / feed_treo
        } else {
            0.0
        },
        losses: vec![
            ("Not cracked", feed_treo * (1.0 - p.crack)),
            (
                "Cracked but not dissolved",
                feed_treo * p.crack * (1.0 - p.dissolve),
            ),
            ("Lost with the thorium", feed_treo * dissolved * p.re_loss),
        ],
        th: [th_feed, th_feed - th_solution, th_solution],
        naoh: naoh * p.naoh_excess,
        na3po4: na3po4 * p.crack,
        hcl: (3.0 * re_moles(&feed) + 4.0 * th_feed / THO2) * dissolved * HCL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steenkampskraal_recovery_and_the_balance_closes() {
        let r = crack(&Crack::default());
        assert!((r.overall * 100.0 - 89.0).abs() < 0.5, "{}", r.overall);
        assert!(r.closure().abs() < 1e-9);
        assert!((r.th[0] - r.th[1] - r.th[2]).abs() < 1e-9);
        assert!((r.solution.iter().sum::<f64>() - r.solution_treo).abs() < 1e-9);
    }

    #[test]
    fn caustic_follows_the_stoichiometry() {
        // 1 t of pure CePO4 needs 3 × 39.997 / 235.086 t of NaOH.
        let cepo4 = RE_WEIGHT[1] + 30.974 + 4.0 * O;
        let (naoh, na3po4) = reagents(
            &std::array::from_fn(|k| {
                if k == 1 {
                    (2.0 * RE_WEIGHT[1] + 3.0 * O) / (2.0 * cepo4)
                } else {
                    0.0
                }
            }),
            0.0,
        );
        assert!((naoh - 3.0 * NAOH / cepo4).abs() < 1e-9, "{naoh}");
        assert!((na3po4 - NA3PO4 / cepo4).abs() < 1e-9);
    }

    #[test]
    fn xenotime_brings_the_yttrium() {
        let y = |minerals| {
            let r = crack(&Crack {
                minerals,
                ..Crack::default()
            });
            r.solution[14] / r.solution_treo
        };
        assert!(y([0.0, 0.9]) > 0.5 && y([0.9, 0.0]) < 0.05);
    }

    #[test]
    fn thorium_that_is_not_removed_goes_to_sx() {
        let none = crack(&Crack {
            th_removal: 0.0,
            ..Crack::default()
        });
        let most = crack(&Crack::default());
        assert!(none.th[2] > 50.0 * most.th[2]);
        assert!((none.th[0] - most.th[0]).abs() < 1e-12);
    }

    #[test]
    fn nothing_in_gives_nothing_out() {
        let r = crack(&Crack {
            minerals: [0.0, 0.0],
            ..Crack::default()
        });
        assert_eq!((r.feed_treo, r.overall, r.naoh), (0.0, 0.0, 0.0));
    }
}
