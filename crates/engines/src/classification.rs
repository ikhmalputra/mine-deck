//! E12 resource classification.
//!
//! A block's class comes from what supports its estimate: the slope of
//! regression, and how many holes lie within a distance of it. The thresholds are
//! data, and PMC's geologists set them. UNFC codes follow the CRIRSCO
//! Template to UNFC bridging document of 1 May 2015, which matches the codes
//! in GSEU's April 2024 training notes on the later edition. The 2025 update
//! was not read.
//!
//! The deck proposes a class. Only a Competent Person classifies for public
//! reporting. It does not use simulation spread (there is no simulation yet),
//! test the prospects for eventual economic extraction, or smooth the blocks
//! into domains.

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E12 resource classification";

/// A Mineral Resource class, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Measured.
    Measured,
    /// Indicated.
    Indicated,
    /// Inferred.
    Inferred,
}

impl Class {
    /// Every class, best first.
    pub const ALL: [Class; 3] = [Class::Measured, Class::Indicated, Class::Inferred];

    /// The CRIRSCO term.
    pub fn name(self) -> &'static str {
        match self {
            Class::Measured => "Measured",
            Class::Indicated => "Indicated",
            Class::Inferred => "Inferred",
        }
    }

    /// The UNFC E, F and G categories, as digits.
    pub fn unfc(self) -> u16 {
        match self {
            Class::Measured => 221,
            Class::Indicated => 222,
            Class::Inferred => 223,
        }
    }
}

/// An Ore Reserve category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reserve {
    /// Proved.
    Proved,
    /// Probable.
    Probable,
}

impl Reserve {
    /// The UNFC E, F and G categories, as digits.
    pub fn unfc(self) -> u16 {
        match self {
            Reserve::Proved => 111,
            Reserve::Probable => 112,
        }
    }
}

/// What a resource can convert to. `study` is `None` without at least a
/// pre-feasibility study, and otherwise says whether the Modifying Factors
/// are known as well as the geology.
pub fn reserve(class: Class, study: Option<bool>) -> Option<Reserve> {
    match (class, study?) {
        (Class::Measured, true) => Some(Reserve::Proved),
        (Class::Measured, false) | (Class::Indicated, _) => Some(Reserve::Probable),
        (Class::Inferred, _) => None,
    }
}

/// What supports one block's estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Support {
    /// Kriging slope of regression.
    pub slope: f64,
    /// Distance to the nearest sample of the nearest, second and third
    /// nearest holes, m (infinite where there is no such hole). Measured
    /// from the block, not taken from the search: an estimate's composites
    /// mostly come from one or two holes however close the others are.
    pub reach: [f64; 3],
    /// Estimated only by the wider second search.
    pub wide: bool,
}

/// What a block must meet for one class: this many holes within this
/// distance, and a slope of at least this.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    /// Least slope of regression.
    pub min_slope: f64,
    /// Holes needed, 1 to 3.
    pub holes: usize,
    /// Distance they must all be within, m.
    pub within: f64,
}

/// Starting rules for Measured, Indicated and Inferred, in that order.
/// Assumptions, until PMC's geologists set their own.
pub const DEFAULT_RULES: [Rule; 3] = [
    Rule {
        min_slope: 0.8,
        holes: 3,
        within: 35.0,
    },
    Rule {
        min_slope: 0.6,
        holes: 2,
        within: 60.0,
    },
    Rule {
        min_slope: f64::NEG_INFINITY,
        holes: 1,
        within: 100.0,
    },
];

/// The best class a block meets. A block that only the wider search reached
/// is never better than Inferred.
pub fn classify(s: &Support, rules: &[Rule; 3]) -> Option<Class> {
    Class::ALL
        .into_iter()
        .zip(rules)
        .filter(|(c, _)| !s.wide || *c == Class::Inferred)
        .find(|(_, r)| s.slope >= r.min_slope && s.reach[r.holes.clamp(1, 3) - 1] <= r.within)
        .map(|(c, _)| c)
}

/// Blocks, tonnes and mean grade at or above a cut-off.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tally {
    /// Blocks.
    pub blocks: usize,
    /// Tonnes.
    pub tonnes: f64,
    /// Grade × tonnes (grams for g/t).
    pub metal: f64,
}

impl Tally {
    /// Mean grade.
    pub fn grade(&self) -> f64 {
        if self.tonnes > 0.0 {
            self.metal / self.tonnes
        } else {
            0.0
        }
    }
}

/// Tallies for Measured, Indicated, Inferred and unclassified, in that order.
pub fn tally(
    grades: &[Option<f64>],
    support: &[Option<Support>],
    cutoff: f64,
    block_tonnes: f64,
    rules: &[Rule; 3],
) -> [Tally; 4] {
    let mut out = [Tally::default(); 4];
    for (g, s) in grades.iter().zip(support) {
        let Some(g) = g.filter(|g| *g >= cutoff) else {
            continue;
        };
        let at = s
            .and_then(|s| classify(&s, rules))
            .map_or(3, |c| c as usize);
        out[at].blocks += 1;
        out[at].tonnes += block_tonnes;
        out[at].metal += block_tonnes * g;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: Support = Support {
        slope: 0.9,
        reach: [10.0, 20.0, 30.0],
        wide: false,
    };

    fn class(s: Support) -> Option<Class> {
        classify(&s, &DEFAULT_RULES)
    }

    fn reach(reach: [f64; 3]) -> Support {
        Support { reach, ..GOOD }
    }

    #[test]
    fn each_criterion_alone_lowers_the_class() {
        assert_eq!(class(GOOD), Some(Class::Measured));
        for s in [
            Support {
                slope: 0.79,
                ..GOOD
            },
            // The third hole is too far, or missing.
            reach([10.0, 20.0, 35.1]),
            reach([10.0, 20.0, f64::INFINITY]),
        ] {
            assert_eq!(class(s), Some(Class::Indicated), "{s:?}");
        }
        for s in [
            Support {
                slope: 0.59,
                ..GOOD
            },
            reach([10.0, 60.1, 70.0]),
        ] {
            assert_eq!(class(s), Some(Class::Inferred), "{s:?}");
        }
        assert_eq!(class(reach([100.1, 120.0, 130.0])), None);
    }

    #[test]
    fn the_wider_search_never_gives_better_than_inferred() {
        assert_eq!(class(Support { wide: true, ..GOOD }), Some(Class::Inferred));
    }

    #[test]
    fn inferred_never_converts_and_nothing_converts_without_a_study() {
        for c in Class::ALL {
            assert_eq!(reserve(c, None), None);
        }
        assert_eq!(reserve(Class::Inferred, Some(true)), None);
        assert_eq!(reserve(Class::Measured, Some(true)), Some(Reserve::Proved));
        assert_eq!(
            reserve(Class::Measured, Some(false)),
            Some(Reserve::Probable)
        );
        assert_eq!(
            reserve(Class::Indicated, Some(true)),
            Some(Reserve::Probable)
        );
    }

    #[test]
    fn the_tally_counts_ore_by_class_and_leaves_waste_out() {
        let grades = [Some(2.0), Some(4.0), Some(0.1), Some(1.0), None];
        let far = reach([500.0; 3]);
        let support = [Some(GOOD), Some(GOOD), Some(GOOD), Some(far), None];
        let t = tally(&grades, &support, 0.5, 100.0, &DEFAULT_RULES);
        assert_eq!((t[0].blocks, t[0].tonnes, t[0].grade()), (2, 200.0, 3.0));
        assert_eq!(t[1], Tally::default());
        assert_eq!((t[3].blocks, t[3].grade()), (1, 1.0));
    }
}
