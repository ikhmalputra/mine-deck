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

use crate::economics::{after_tax_cash, irr, npv, Year, MY_CORPORATE_TAX};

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
    /// NPV with E24's own tax in place of the stated tax line.
    pub own_tax_npv: f64,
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
    fn own_tax_is_reported_beside_the_stated_tax() {
        let r = reproduce();
        assert!(r.own_tax_npv.is_finite());
        assert!(r.own_tax_npv != r.npv);
    }
}
