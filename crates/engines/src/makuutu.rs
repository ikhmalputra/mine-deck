//! Proof D, REE half: the Makuutu 2021 scoping study through E24.
//!
//! The study prints totals, not an annual table. E24 rebuilds the annual
//! schedule from the rules the study states and is judged against the
//! study's own NPV and IRR ranges. The rules were frozen first.

use serde_json::Value;

use crate::economics::{after_tax_cash, irr, npv, Year};

/// The frozen pre-registration.
pub const PREREGISTRATION: &str =
    include_str!("../fixtures/studies/makuutu_2021_scoping_preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "476f16741d9d09d9";

/// One rebuilt year, US$ M.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rebuilt {
    /// Plant feed, Mt.
    pub feed_mt: f64,
    /// REO produced, t.
    pub reo_t: f64,
    /// Sc2O3 revenue, included in `year.revenue`.
    pub sc_revenue: f64,
    /// The year in E24's form.
    pub year: Year,
}

fn pre() -> Value {
    serde_json::from_str(PREREGISTRATION).expect("valid JSON")
}

fn num(v: &Value) -> f64 {
    v.as_f64().expect("number")
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().expect("array").iter().map(num).collect()
}

/// Years 0 to 11, rebuilt by the frozen rules.
pub fn schedule() -> Vec<Rebuilt> {
    let p = pre();
    let st = &p["source"]["stated"];
    let a = &p["source"]["assumptions"];
    let years = a["production_years"].as_u64().expect("years") as usize;
    let module = num(&a["module_mtpa"]);
    let starts = nums(&a["module_start_years"]);
    let prices = nums(&a["reo_price_usd_per_kg_by_year"]);
    let dep = nums(&a["depreciation"]);
    let (pay, royalty) = (num(&a["payability"]), num(&a["royalty"]));

    let throughput: Vec<f64> = (0..=years)
        .map(|t| {
            let on = starts.iter().filter(|&&s| t >= 1 && s <= t as f64).count();
            module * on as f64
        })
        .collect();
    let total: f64 = throughput.iter().sum();
    let mut capex = vec![0.0; years + 1];
    capex[0] = num(&st["capex_pre_production_usd_m"]);
    capex[2] = num(&st["capex_module_2_usd_m"]);
    for k in [4, 6, 9] {
        capex[k] = num(&st["capex_modules_3_to_5_usd_m"]) / 3.0;
    }
    let mut depreciation = vec![0.0; years + 1];
    for (spent, &c) in capex.iter().enumerate() {
        for (k, d) in dep.iter().enumerate() {
            depreciation[(spent + k).min(years)] += d * c;
        }
    }
    (0..=years)
        .map(|t| {
            let share = throughput[t] / total;
            let reo_t = num(&st["reo_t"]) * share;
            let price = if t == 0 {
                0.0
            } else {
                prices[(t - 1).min(prices.len() - 1)]
            };
            // t × 1,000 kg × US$/kg is US$; / 1e6 is US$ M.
            let reo_revenue = reo_t * 1_000.0 * pay * price / 1e6;
            let sc_revenue = num(&st["sc2o3_revenue_usd_m"]) * share;
            let revenue = reo_revenue + sc_revenue;
            Rebuilt {
                feed_mt: num(&st["feed_mt"]) * share,
                reo_t,
                sc_revenue,
                year: Year {
                    revenue,
                    royalty: royalty * revenue,
                    opex: num(&st["opex_usd_m"]) * share,
                    capex: capex[t],
                    depreciation: depreciation[t],
                    closure: 0.0,
                },
            }
        })
        .collect()
}

/// What E24 gives on the rebuilt schedule, US$ M.
#[derive(Debug, Clone, PartialEq)]
pub struct Result {
    /// NPV at 8% real, year 0 undiscounted.
    pub npv: f64,
    /// IRR, % a year.
    pub irr_percent: f64,
    /// NPV inside the study's range.
    pub npv_passes: bool,
    /// IRR inside the study's range.
    pub irr_passes: bool,
    /// Both pass.
    pub passes: bool,
    /// REO revenue, against 2,151 stated.
    pub reo_revenue: f64,
    /// Revenue less royalty and opex, against 1,281 stated.
    pub ebitda: f64,
    /// Post-tax free cash flow, against 766 stated.
    pub fcf: f64,
    /// Tax paid.
    pub tax: f64,
    /// Tax plus royalty, against 399 stated.
    pub tax_and_royalty: f64,
}

/// Inside a stated `[low, high]` range, both ends included.
fn within(x: f64, range: &[f64]) -> bool {
    x >= range[0] && x <= range[1]
}

/// Run the rebuilt schedule through E24 and judge it.
pub fn run() -> Result {
    let p = pre();
    let st = &p["source"]["stated"];
    let a = &p["source"]["assumptions"];
    let s = schedule();
    let years: Vec<Year> = s.iter().map(|r| r.year).collect();
    let cash = after_tax_cash(&years, num(&a["tax_rate"]));
    let net: Vec<f64> = cash.iter().map(|c| c.cash).collect();
    let npv = npv(num(&a["discount_rate_real"]), &net);
    let irr_percent = irr(&net).map_or(f64::NAN, |r| r * 100.0);
    let npv_passes = within(npv, &nums(&st["npv8_range_usd_m"]));
    let irr_passes = within(irr_percent, &nums(&st["irr_range_percent"]));
    let sum = |f: fn(&Year) -> f64| years.iter().map(f).sum::<f64>();
    let ebitda = sum(|y| y.revenue - y.royalty - y.opex);
    let tax: f64 = cash.iter().map(|c| c.tax).sum();
    Result {
        npv,
        irr_percent,
        npv_passes,
        irr_passes,
        passes: npv_passes && irr_passes,
        reo_revenue: s.iter().map(|r| r.year.revenue - r.sc_revenue).sum(),
        ebitda,
        fcf: ebitda - sum(|y| y.capex) - tax,
        tax,
        tax_and_royalty: tax + sum(|y| y.royalty),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    #[test]
    fn the_preregistration_is_the_frozen_one() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn feed_and_reo_follow_the_modules_and_hit_the_stated_totals() {
        let s = schedule();
        assert_eq!(s.len(), 12);
        assert_eq!(s[0].feed_mt, 0.0);
        let feed: f64 = s.iter().map(|y| y.feed_mt).sum();
        let reo: f64 = s.iter().map(|y| y.reo_t).sum();
        assert!(close(feed, 84.5), "{feed}");
        assert!(close(reo, 29_400.0), "{reo}");
        // Modules start in years 1, 2, 4, 6, 9: 2.5, 5, 5, 7.5, ... of 95 Mt.
        assert!(close(s[1].reo_t, 29_400.0 * 2.5 / 95.0));
        assert!(close(s[3].reo_t, s[2].reo_t));
        assert!(close(s[11].reo_t, 29_400.0 * 12.5 / 95.0));
    }

    #[test]
    fn revenue_uses_the_price_deck_and_payability() {
        let s = schedule();
        assert!(close(
            s[1].year.revenue - s[1].sc_revenue,
            s[1].reo_t * 0.7 * 60.50 / 1000.0
        ));
        // Year 7 onward is 118.88.
        assert!(close(
            s[11].year.revenue - s[11].sc_revenue,
            s[11].reo_t * 0.7 * 118.88 / 1000.0
        ));
        let sc: f64 = s.iter().map(|y| y.sc_revenue).sum();
        assert!(close(sc, 371.0));
        for y in &s {
            assert!(close(y.year.royalty, 0.05 * y.year.revenue));
        }
        let opex: f64 = s.iter().map(|y| y.year.opex).sum();
        assert!(close(opex, 1_069.0));
    }

    #[test]
    fn capex_lands_in_the_stated_years_and_is_fully_depreciated() {
        let s = schedule();
        let capex: Vec<f64> = s.iter().map(|y| y.year.capex).collect();
        assert!(close(capex[0], 89.0));
        assert!(close(capex[2], 40.0));
        for k in [4, 6, 9] {
            assert!(close(capex[k], 172.0 / 3.0));
        }
        assert!(close(capex.iter().sum(), 301.0));
        assert!(close(s[0].year.depreciation, 44.5));
        assert!(close(s[1].year.depreciation, 0.3 * 89.0));
        // Year 2: the last 20% of year 0's capex and the first 50% of year 2's.
        assert!(close(s[2].year.depreciation, 0.2 * 89.0 + 0.5 * 40.0));
        let dep: f64 = s.iter().map(|y| y.year.depreciation).sum();
        assert!(close(dep, 301.0));
    }

    #[test]
    fn within_includes_both_ends_only() {
        assert!(within(248.0, &[248.0, 421.0]) && within(421.0, &[248.0, 421.0]));
        assert!(!within(247.9, &[248.0, 421.0]) && !within(421.1, &[248.0, 421.0]));
        assert!(!within(f64::NAN, &[34.0, 48.0]));
    }

    #[test]
    fn the_verdict_is_both_ranges() {
        let r = run();
        let npv_in = (248.0..=421.0).contains(&r.npv);
        let irr_in = (34.0..=48.0).contains(&r.irr_percent);
        assert_eq!(r.npv_passes, npv_in);
        assert_eq!(r.irr_passes, irr_in);
        assert_eq!(r.passes, npv_in && irr_in);
    }

    #[test]
    fn the_reported_totals_are_the_schedule_sums() {
        let r = run();
        let s = schedule();
        let rev: f64 = s.iter().map(|y| y.year.revenue).sum();
        let roy: f64 = s.iter().map(|y| y.year.royalty).sum();
        let opex: f64 = s.iter().map(|y| y.year.opex).sum();
        assert!(close(r.ebitda, rev - roy - opex));
        assert!(close(r.fcf, r.ebitda - 301.0 - r.tax));
        assert!(close(r.tax_and_royalty, r.tax + roy));
    }

    #[test]
    fn the_first_result_is_pinned() {
        let r = run();
        assert!((r.npv - 292.0).abs() < 0.5, "{}", r.npv);
        assert!((r.irr_percent - 30.1).abs() < 0.05, "{}", r.irr_percent);
        assert!(r.npv_passes && !r.irr_passes && !r.passes);
        assert!((r.reo_revenue - 2_037.0).abs() < 0.5, "{}", r.reo_revenue);
        assert!((r.ebitda - 1_219.0).abs() < 0.5, "{}", r.ebitda);
        assert!((r.fcf - 642.0).abs() < 0.5, "{}", r.fcf);
        assert!(
            (r.tax_and_royalty - 396.0).abs() < 0.5,
            "{}",
            r.tax_and_royalty
        );
    }
}
