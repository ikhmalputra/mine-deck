//! E41: did the scout holes hit something that matters?
//!
//! - **Cut-off:** the break-even grade, where a tonne's payable gold after
//!   royalty pays the tonne's operating cost.
//! - **Bar:** an intercept at that cut-off (E9 rules: up to 2 m of internal
//!   waste, at least 2 m long) that reaches a gram-metre bar, grade × downhole
//!   length, is a discovery.
//! - **Disclosure:** the JORC Code 2012 Table 1 criteria for sections 1
//!   (sampling techniques and data) and 2 (reporting of exploration results).
//!   A checklist, not a sign-off by a Competent Person.
//! - **Limits:** one bar for every deposit style; the bar is a convention the
//!   company sets, not a standard.

use crate::drillhole::Interval;
use crate::estimate::{intercepts, Intercept};
use crate::gold_plant::GRAMS_PER_TROY_OZ;

/// Engine name in reports and checks.
pub const ENGINE: &str = "E41 discovery test";

/// Internal waste allowed in an intercept, m.
pub const MAX_WASTE: f64 = 2.0;
/// Shortest intercept, m.
pub const MIN_LEN: f64 = 2.0;

/// JORC Code 2012 Table 1: (section, criterion).
pub const TABLE1: [(u8, &str); 22] = [
    (1, "Sampling techniques"),
    (1, "Drilling techniques"),
    (1, "Drill sample recovery"),
    (1, "Logging"),
    (1, "Sub-sampling techniques and sample preparation"),
    (1, "Quality of assay data and laboratory tests"),
    (1, "Verification of sampling and assaying"),
    (1, "Location of data points"),
    (1, "Data spacing and distribution"),
    (1, "Orientation of data in relation to geological structure"),
    (1, "Sample security"),
    (1, "Audits or reviews"),
    (2, "Mineral tenement and land tenure status"),
    (2, "Exploration done by other parties"),
    (2, "Geology"),
    (2, "Drill hole Information"),
    (2, "Data aggregation methods"),
    (
        2,
        "Relationship between mineralisation widths and intercept lengths",
    ),
    (2, "Diagrams"),
    (2, "Balanced reporting"),
    (2, "Other substantive exploration data"),
    (2, "Further work"),
];

/// Break-even cut-off, g/t: operating cost per tonne over the payable value
/// of a gram. `royalty` is a share of revenue.
pub fn break_even(cost_t: f64, price_oz: f64, payable: f64, recovery: f64, royalty: f64) -> f64 {
    cost_t / (price_oz / GRAMS_PER_TROY_OZ * payable * recovery * (1.0 - royalty))
}

/// Grade × downhole length, g·m.
pub fn gram_metres(i: &Intercept) -> f64 {
    i.grade * i.length()
}

/// The test on a set of holes.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Cut-off used, g/t.
    pub cutoff: f64,
    /// Gram-metre bar.
    pub bar: f64,
    /// Every intercept at the cut-off with its hole, most gram-metres first.
    pub ranked: Vec<(String, Intercept)>,
}

impl Verdict {
    /// Intercepts that reach the bar.
    pub fn passing(&self) -> usize {
        self.ranked
            .iter()
            .filter(|(_, i)| gram_metres(i) >= self.bar)
            .count()
    }

    /// Whether any intercept reaches the bar.
    pub fn discovery(&self) -> bool {
        self.passing() > 0
    }
}

/// Run the test on holes given as (id, intervals sorted by depth).
pub fn test<'a>(
    holes: impl IntoIterator<Item = (&'a str, &'a [Interval])>,
    cutoff: f64,
    bar: f64,
) -> Verdict {
    let mut ranked: Vec<(String, Intercept)> = holes
        .into_iter()
        .flat_map(|(id, iv)| {
            intercepts(iv, cutoff, MAX_WASTE, MIN_LEN)
                .into_iter()
                .map(move |i| (id.to_string(), i))
        })
        .collect();
    ranked.sort_by(|a, b| gram_metres(&b.1).total_cmp(&gram_metres(&a.1)));
    Verdict {
        cutoff,
        bar,
        ranked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(grades: &[f64]) -> Vec<Interval> {
        grades
            .iter()
            .enumerate()
            .map(|(k, g)| Interval {
                from: k as f64,
                to: k as f64 + 1.0,
                grade: *g,
                domain: "FR".into(),
            })
            .collect()
    }

    #[test]
    fn at_the_break_even_grade_a_tonne_pays_its_cost() {
        let c = break_even(32.0, 2500.0, 0.995, 0.9, 0.05);
        assert!((c - 0.468).abs() < 5e-4, "{c}");
        let revenue = c / GRAMS_PER_TROY_OZ * 2500.0 * 0.995 * 0.9 * 0.95;
        assert!((revenue - 32.0).abs() < 1e-9);
    }

    #[test]
    fn an_intercept_at_the_bar_is_a_discovery() {
        let a = run(&[0.1, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.1]);
        let b = run(&[0.1, 3.0, 3.0, 0.1]);
        let holes = [("B", b.as_slice()), ("A", a.as_slice())];
        let v = test(holes, 0.5, 10.0);
        // A: 10 m at 1.2 is 12 g·m; B: 2 m at 3.0 is 6 g·m.
        assert_eq!(v.ranked.len(), 2);
        assert_eq!(v.ranked[0].0, "A");
        assert!((gram_metres(&v.ranked[0].1) - 12.0).abs() < 1e-9);
        assert_eq!(v.passing(), 1);
        assert!(v.discovery());
        assert!(!test(holes, 0.5, 12.5).discovery());
        // Above A's grade only B is an intercept.
        let v = test(holes, 1.5, 5.0);
        assert_eq!(v.ranked.len(), 1);
        assert_eq!(v.ranked[0].0, "B");
    }

    #[test]
    fn the_checklist_holds_both_sections() {
        assert_eq!(TABLE1.iter().filter(|r| r.0 == 1).count(), 12);
        assert_eq!(TABLE1.iter().filter(|r| r.0 == 2).count(), 10);
    }
}
