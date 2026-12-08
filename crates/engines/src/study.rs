//! Proof D: a published study's cash flow through E24.
//!
//! The Selinsing 2019 feasibility study (Snowden, NI 43-101, Table 22.3)
//! gives a quarterly cash flow and its NPV and IRR. E24 rebuilds the net
//! cash from the printed lines and computes both in the study's convention.
//! The pass marks were frozen and hashed before this code ran.
//!
//! What it does not do: the report does not give its tax method, so the
//! study's tax line is an input. E24's own tax is reported beside it.

use serde_json::Value;

use crate::economics::{
    after_tax_cash, after_tax_cash_ita, capital_allowances, irr, npv, Ita, Year, MY_CORPORATE_TAX,
};

/// The frozen pre-registration.
pub const PREREGISTRATION: &str =
    include_str!("../fixtures/studies/selinsing_2019_fs_preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "8f42d4d6bfc32947";

/// The tax check's pre-registration, frozen before E24's tax rules were built.
pub const TAX_PREREGISTRATION: &str =
    include_str!("../fixtures/studies/selinsing_2019_fs_tax_preregistration.json");

/// Its revision hash at freezing.
pub const TAX_FROZEN_HASH: &str = "174b29d97b9dff08";

/// Table 22.3 as printed, in US$'000: a start column and quarters 1 to 24.
const TABLE: &str = include_str!("../fixtures/studies/selinsing_2019_fs.csv");

/// One printed line of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Line name, e.g. `gold_sale`.
    pub name: String,
    /// The 25 columns.
    pub values: Vec<f64>,
    /// The printed total.
    pub total: f64,
}

/// Every printed line.
pub fn lines() -> Vec<Line> {
    TABLE
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            let mut v: Vec<f64> = c[1..].iter().map(|x| x.parse().expect("number")).collect();
            let total = v.pop().expect("total");
            Line {
                name: c[0].into(),
                values: v,
                total,
            }
        })
        .collect()
}

fn get<'a>(ls: &'a [Line], name: &str) -> &'a [f64] {
    &ls.iter().find(|l| l.name == name).expect(name).values
}

/// Each column in E24's form, and the study's tax as printed.
fn columns() -> Vec<(Year, f64)> {
    let ls = lines();
    let v = |n| get(&ls, n);
    (0..v("gold_sale").len())
        .map(|q| {
            let y = Year {
                revenue: v("gold_sale")[q] + v("plant_salvage")[q],
                royalty: v("royalty_government")[q] + v("royalty_biox")[q],
                opex: v("mining")[q] + v("processing")[q] + v("site_administration")[q],
                capex: v("capital")[q],
                ..Year::default()
            };
            (y, v("corporate_tax")[q] + v("tax_credit")[q])
        })
        .collect()
}

/// Net cash per column, with the study's tax as stated.
pub fn net_cash() -> Vec<f64> {
    columns()
        .iter()
        .map(|(y, tax)| y.revenue - y.royalty - y.opex - y.capex - y.closure - tax)
        .collect()
}

/// What E24 gives on the study.
#[derive(Debug, Clone, PartialEq)]
pub struct Reproduction {
    /// NPV, US$'000, in the study's convention.
    pub npv: f64,
    /// IRR, % a year: E24's lowest root per quarter, times 4.
    pub irr_percent: f64,
    /// NPV with E24's straight-line tax in place of the stated tax line.
    pub own_tax_npv: f64,
    /// NPV with E24's Malaysian tax (capital allowances and the investment
    /// tax allowance) in place of the stated tax line.
    pub malaysian_tax_npv: f64,
}

/// Tax per column, assessed by year under the frozen Malaysian rules.
fn malaysian_tax(cols: &[(Year, f64)]) -> Vec<f64> {
    let p: Value = serde_json::from_str(TAX_PREREGISTRATION).expect("valid JSON");
    let r = &p["rules"];
    let f = |v: &Value| v.as_f64().expect("number");
    let ca = &r["capital_allowances"];
    let ita = &r["investment_tax_allowance"];
    // Years of assessment: the start column, then each four quarters.
    let rest: Vec<usize> = (1..cols.len()).collect();
    let blocks: Vec<Vec<usize>> = std::iter::once(vec![0])
        .chain(rest.chunks(4).map(<[usize]>::to_vec))
        .collect();
    let mut years: Vec<Year> = blocks
        .iter()
        .map(|b| {
            b.iter().fold(Year::default(), |a, &q| {
                let y = &cols[q].0;
                Year {
                    revenue: a.revenue + y.revenue,
                    royalty: a.royalty + y.royalty,
                    opex: a.opex + y.opex,
                    capex: a.capex + y.capex,
                    ..a
                }
            })
        })
        .collect();
    let capex: Vec<f64> = years.iter().map(|y| y.capex).collect();
    for (y, d) in years.iter_mut().zip(capital_allowances(
        &capex,
        f(&ca["initial"]),
        f(&ca["annual"]),
    )) {
        y.depreciation = d;
    }
    let rules = Ita {
        share: f(&ita["share_of_capital"]),
        offset: f(&ita["offset_share_of_statutory_income"]),
    };
    let tax = after_tax_cash_ita(&years, f(&r["tax_rate"]["value"]), rules);
    let mut out = vec![0.0; cols.len()];
    for (b, t) in blocks.iter().zip(&tax) {
        for &q in b {
            // Each year's tax is spread evenly over its quarters.
            out[q] = t.tax / b.len() as f64;
        }
    }
    out
}

/// NPV with E24's Malaysian tax in place of the stated tax line.
fn malaysian_tax_npv(cols: &[(Year, f64)]) -> f64 {
    let tax = malaysian_tax(cols);
    let net: Vec<f64> = cols
        .iter()
        .zip(&tax)
        .map(|((y, _), t)| y.revenue - y.royalty - y.opex - y.capex - t)
        .collect();
    study_npv(&net)
}

/// The report divides the yearly rate by 4.
fn quarterly_rate() -> f64 {
    let p: Value = serde_json::from_str(PREREGISTRATION).expect("valid JSON");
    p["source"]["stated"]["discount_rate_annual"]
        .as_f64()
        .expect("rate")
        / 4.0
}

/// A spreadsheet NPV discounts every column, the first by one period.
fn study_npv(flows: &[f64]) -> f64 {
    let shifted: Vec<f64> = std::iter::once(0.0).chain(flows.iter().copied()).collect();
    npv(quarterly_rate(), &shifted)
}

/// Run the study through E24.
pub fn reproduce() -> Reproduction {
    let net = net_cash();
    let cols = columns();
    let capital: f64 = cols.iter().map(|(y, _)| y.capex).sum();
    let years: Vec<Year> = cols
        .iter()
        .map(|(y, _)| Year {
            depreciation: capital / cols.len() as f64,
            ..*y
        })
        .collect();
    let own: Vec<f64> = after_tax_cash(&years, MY_CORPORATE_TAX)
        .iter()
        .map(|c| c.cash)
        .collect();
    Reproduction {
        npv: study_npv(&net),
        irr_percent: irr(&net).map_or(f64::NAN, |q| q * 4.0 * 100.0),
        own_tax_npv: study_npv(&own),
        malaysian_tax_npv: malaysian_tax_npv(&cols),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
        assert_eq!(preregistration_hash(TAX_PREREGISTRATION), TAX_FROZEN_HASH);
    }

    fn line<'a>(ls: &'a [Line], name: &str) -> &'a [f64] {
        &ls.iter().find(|l| l.name == name).expect(name).values
    }

    #[test]
    fn the_transcription_matches_the_printed_totals_and_identities() {
        let ls = lines();
        assert_eq!(ls.len(), 12);
        for l in &ls {
            assert_eq!(l.values.len(), 25, "{}", l.name);
            let sum: f64 = l.values.iter().sum();
            // 25 values each rounded to 1 can be off by 12.5 in all.
            assert!(
                (sum - l.total).abs() <= 13.0,
                "{}: {sum} vs {}",
                l.name,
                l.total
            );
        }
        let v = |n| line(&ls, n);
        for q in 0..25 {
            let after_tax = v("gold_sale")[q] + v("plant_salvage")[q]
                - v("mining")[q]
                - v("processing")[q]
                - v("site_administration")[q]
                - v("royalty_government")[q]
                - v("royalty_biox")[q]
                - v("corporate_tax")[q]
                - v("tax_credit")[q];
            assert!((after_tax - v("cash_after_tax")[q]).abs() <= 5.0, "q{q}");
            let net = v("cash_after_tax")[q] - v("capital")[q];
            assert!((net - v("net_cash")[q]).abs() <= 2.0, "q{q}");
        }
    }

    #[test]
    fn e24_rebuilds_the_net_cash_from_the_printed_lines() {
        let ls = lines();
        for (got, printed) in net_cash().iter().zip(line(&ls, "net_cash")) {
            assert!((got - printed).abs() <= 5.0, "{got} vs {printed}");
        }
    }

    #[test]
    fn e24_reproduces_the_study_npv_and_irr_within_the_frozen_marks() {
        let r = reproduce();
        assert!((r.npv - 27_557.0).abs() <= 137.785, "NPV {}", r.npv);
        // The lowest of two roots: the other is about 177% a year.
        assert!((r.irr_percent - 49.0).abs() <= 0.5, "IRR {}", r.irr_percent);
    }

    #[test]
    fn e24_malaysian_tax_reproduces_the_study_npv_within_the_frozen_mark() {
        let r = reproduce();
        assert!(
            (r.malaysian_tax_npv - 27_557.0).abs() <= 137.785,
            "{}",
            r.malaysian_tax_npv
        );
    }

    #[test]
    fn malaysian_tax_is_assessed_by_year_and_spread_over_its_quarters() {
        let tax = malaysian_tax(&columns());
        // Flat within each year of assessment (quarters 1-4, 5-8, ...),
        // as the study's printed tax line is.
        for year in tax[1..].chunks(4) {
            assert!(year.iter().all(|t| (t - year[0]).abs() < 1e-9), "{year:?}");
        }
        // Printed net tax: 11,728 less the 10,444 credit is 1,284.
        let total: f64 = tax.iter().sum();
        assert!((total - 1_284.0).abs() <= 50.0, "{total}");
    }

    #[test]
    fn the_deck_uses_the_same_malaysian_rules_the_study_check_froze() {
        use crate::economics::{ECER_ITA, MY_PLANT_ALLOWANCES};
        let p: Value = serde_json::from_str(TAX_PREREGISTRATION).unwrap();
        let r = &p["rules"];
        assert_eq!(r["tax_rate"]["value"].as_f64(), Some(MY_CORPORATE_TAX));
        let ca = &r["capital_allowances"];
        assert_eq!(
            (ca["initial"].as_f64(), ca["annual"].as_f64()),
            (Some(MY_PLANT_ALLOWANCES.0), Some(MY_PLANT_ALLOWANCES.1))
        );
        let ita = &r["investment_tax_allowance"];
        assert_eq!(ita["share_of_capital"].as_f64(), Some(ECER_ITA.share));
        assert_eq!(
            ita["offset_share_of_statutory_income"].as_f64(),
            Some(ECER_ITA.offset)
        );
    }

    #[test]
    fn own_tax_is_reported_beside_the_stated_tax() {
        let r = reproduce();
        assert!(r.own_tax_npv.is_finite());
        assert!(r.own_tax_npv != r.npv);
    }
}
