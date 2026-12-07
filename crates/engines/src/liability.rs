//! E25 closure liability, priced bottom-up: disturbed hectares × a unit rate,
//! plus monitoring years × annual cost, plus indirect costs as a share of the
//! direct cost.
//!
//! - **Reference:** the Western Australian Auditor General's worked example
//!   (Report 20 of 2014, Table 2): liability A$2,078,000, exact.
//! - **Rates:** Mining Rehabilitation Fund Regulations 2013 (WA), Schedule 1,
//!   version 00-h0-00. They are Western Australian; Malaysia publishes none.
//! - **Limits:** money is not discounted or escalated. A per-hectare rate
//!   knows nothing of earthworks haul distance or water treatment.

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E25 closure liability";

/// Western Australian unit rates, A$ per hectare, by liability category.
pub const WA_MRF_RATES: [(&str, f64); 7] = [
    ("A", 50_000.0),
    ("B", 30_000.0),
    ("C", 18_000.0),
    ("D", 2_000.0),
    ("E", 2_000.0),
    ("F", 20_000.0),
    ("G", 10_000.0),
];

/// The Western Australian rate for a category letter.
pub fn wa_rate(category: &str) -> Option<f64> {
    WA_MRF_RATES
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(category.trim()))
        .map(|&(_, rate)| rate)
}

/// One piece of disturbed ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disturbance {
    /// Hectares.
    pub hectares: f64,
    /// Cost to rehabilitate one hectare.
    pub rate: f64,
}

/// What closure costs beyond the earthworks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Plan {
    /// Years of monitoring after closure.
    pub monitoring_years: f64,
    /// Monitoring cost a year.
    pub monitoring_a_year: f64,
    /// Engineering, overhead and contingency, as a share of the direct cost.
    pub indirect: f64,
}

/// The liability and its parts, in the currency of the rates.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Liability {
    /// Hectares × rate.
    pub direct: f64,
    /// Monitoring.
    pub monitoring: f64,
    /// Indirect costs.
    pub indirect: f64,
    /// The sum.
    pub total: f64,
}

/// Price closure.
pub fn liability(ground: &[Disturbance], plan: &Plan) -> Liability {
    let direct: f64 = ground.iter().map(|g| g.hectares * g.rate).sum();
    let monitoring = plan.monitoring_years * plan.monitoring_a_year;
    let indirect = plan.indirect * direct;
    Liability {
        direct,
        monitoring,
        indirect,
        total: direct + monitoring + indirect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(category: &str, hectares: f64) -> Disturbance {
        Disturbance {
            hectares,
            rate: wa_rate(category).unwrap(),
        }
    }

    #[test]
    fn reproduces_the_auditor_generals_worked_example() {
        // Tenement X-123: waste dump, plant, landfill, sewage pond.
        let ground = [at("A", 10.0), at("B", 17.0), at("B", 23.0), at("C", 21.0)];
        assert_eq!(liability(&ground, &Plan::default()).total, 2_078_000.0);
    }

    #[test]
    fn category_letters_are_read_loosely_and_unknown_ones_refused() {
        assert_eq!(wa_rate(" b "), Some(30_000.0));
        assert_eq!(wa_rate("H"), None);
        assert_eq!(wa_rate(""), None);
    }

    #[test]
    fn monitoring_and_indirects_add_to_the_direct_cost() {
        let plan = Plan {
            monitoring_years: 10.0,
            monitoring_a_year: 50_000.0,
            indirect: 0.3,
        };
        let l = liability(&[at("A", 10.0)], &plan);
        assert_eq!(l.direct, 500_000.0);
        assert_eq!(l.monitoring, 500_000.0);
        assert_eq!(l.indirect, 150_000.0);
        assert_eq!(l.total, 1_150_000.0);
    }

    #[test]
    fn more_ground_never_costs_less() {
        let mut rng = mine_deck_platform::SplitMix64::new(25);
        for _ in 0..200 {
            let rate = rng.next_f64() * 60_000.0;
            let hectares = rng.next_f64() * 100.0;
            let plan = Plan {
                monitoring_years: rng.next_f64() * 30.0,
                monitoring_a_year: rng.next_f64() * 1e5,
                indirect: rng.next_f64(),
            };
            let less = liability(&[Disturbance { hectares, rate }], &plan);
            let more = Disturbance {
                hectares: hectares + 1.0,
                rate,
            };
            assert!(liability(&[more], &plan).total >= less.total);
        }
    }
}
