//! E24 DCF: annual after-tax cash flow, NPV, IRR, payback, and the spread of
//! NPV across realisations.
//!
//! - **Method:** end-of-year discounting with year 0 undiscounted. Malaysian
//!   corporate tax at 24% on revenue less royalty, operating cost and
//!   depreciation, with tax losses carried forward. IRR by bisection on a
//!   bracketed sign change.
//! - **References:** closed-form NPV and IRR cases (to 1e-9); the published
//!   study reproductions (NPV within 0.5%, IRR within 0.1 point) wait for the
//!   studies to be chosen in week 1.
//! - **Limits:** Malaysian rules only: Schedule 3 capital allowances
//!   ([`capital_allowances`]) and an investment tax allowance
//!   ([`after_tax_cash_ita`]) are available, but callers choose them; real
//!   terms only; royalty rows come from [`crate::royalty`].

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E24 DCF";

/// Malaysian corporate income tax rate.
pub const MY_CORPORATE_TAX: f64 = 0.24;

/// One year of the project, in one currency, real terms.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Year {
    /// Sales revenue.
    pub revenue: f64,
    /// Statutory royalty.
    pub royalty: f64,
    /// Operating cost.
    pub opex: f64,
    /// Capital and sustaining capital spent this year.
    pub capex: f64,
    /// Tax depreciation claimed this year.
    pub depreciation: f64,
    /// Closure cash: trust-fund payments and locked security deposits.
    pub closure: f64,
}

/// One year's computed cash lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearCash {
    /// Taxable income after losses brought forward (never negative).
    pub taxable: f64,
    /// Tax paid.
    pub tax: f64,
    /// After-tax net cash flow.
    pub cash: f64,
}

/// After-tax cash flows, with losses carried forward.
pub fn after_tax_cash(years: &[Year], tax_rate: f64) -> Vec<YearCash> {
    after_tax_cash_ita(years, tax_rate, Ita::NONE)
}

/// An investment tax allowance (such as Malaysia's ECER incentive): each
/// year's capital adds `share` × capital to the allowance, which is set off
/// against up to `offset` × statutory income; the rest carries forward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ita {
    /// Allowance as a share of capital spent.
    pub share: f64,
    /// Most of a year's statutory income the allowance may set off.
    pub offset: f64,
}

impl Ita {
    /// No allowance.
    pub const NONE: Ita = Ita {
        share: 0.0,
        offset: 0.0,
    };
}

/// After-tax cash flows with losses carried forward and an investment tax
/// allowance set off against statutory income.
pub fn after_tax_cash_ita(years: &[Year], tax_rate: f64, ita: Ita) -> Vec<YearCash> {
    let mut losses = 0.0;
    let mut allowance = 0.0;
    years
        .iter()
        .map(|y| {
            let profit = y.revenue - y.royalty - y.opex - y.depreciation;
            let after_losses = profit - losses;
            let statutory = after_losses.max(0.0);
            losses = (-after_losses).max(0.0);
            allowance += ita.share * y.capex;
            let set_off = allowance.min(ita.offset * statutory);
            allowance -= set_off;
            let taxable = statutory - set_off;
            let tax = taxable * tax_rate;
            let cash = y.revenue - y.royalty - y.opex - y.capex - y.closure - tax;
            YearCash { taxable, tax, cash }
        })
        .collect()
}

/// Malaysian general plant and machinery allowances (Income Tax Act 1967,
/// Schedule 3): initial and annual rate.
pub const MY_PLANT_ALLOWANCES: (f64, f64) = (0.20, 0.14);

/// The ECER investment tax allowance (Kelantan, Terengganu, Pahang and
/// Mersing): 100% of capital, set off against up to 100% of statutory income.
pub const ECER_ITA: Ita = Ita {
    share: 1.0,
    offset: 1.0,
};

/// After-tax cash for a project in Malaysia's ECER: plant allowances replace
/// each year's depreciation line, and the ECER allowance applies.
pub fn after_tax_cash_ecer(years: &[Year]) -> Vec<YearCash> {
    after_tax_cash_my(years, ECER_ITA)
}

/// After-tax cash for a project in Malaysia: plant allowances replace each
/// year's depreciation line, and the given investment tax allowance applies.
pub fn after_tax_cash_my(years: &[Year], ita: Ita) -> Vec<YearCash> {
    let capex: Vec<f64> = years.iter().map(|y| y.capex).collect();
    let (initial, annual) = MY_PLANT_ALLOWANCES;
    let ys: Vec<Year> = years
        .iter()
        .zip(capital_allowances(&capex, initial, annual))
        .map(|(y, depreciation)| Year { depreciation, ..*y })
        .collect();
    after_tax_cash_ita(&ys, MY_CORPORATE_TAX, ita)
}

/// Capital allowances per year (Malaysia, Income Tax Act 1967, Schedule 3):
/// each year's capital earns `initial` + `annual` in the year it is spent,
/// then `annual` each later year, until all of it is claimed.
pub fn capital_allowances(capex: &[f64], initial: f64, annual: f64) -> Vec<f64> {
    let mut out = vec![0.0; capex.len()];
    for (spent_in, &c) in capex.iter().enumerate() {
        let mut left = c;
        for (k, a) in out.iter_mut().enumerate().skip(spent_in) {
            let rate = if k == spent_in {
                initial + annual
            } else {
                annual
            };
            let claim = (rate * c).min(left);
            *a += claim;
            left -= claim;
        }
    }
    out
}

/// Net present value of `flows` (index = year, year 0 undiscounted).
pub fn npv(rate: f64, flows: &[f64]) -> f64 {
    flows
        .iter()
        .enumerate()
        .map(|(t, cf)| cf / (1.0 + rate).powi(t as i32))
        .sum()
}

/// Internal rate of return, if NPV changes sign between −99% and 1,000%.
///
/// Returns the lowest root found by scanning, refined by bisection to 1e-12.
pub fn irr(flows: &[f64]) -> Option<f64> {
    let mut lo = -0.99;
    let mut f_lo = npv(lo, flows);
    let step = 0.01;
    while lo < 10.0 {
        let hi = lo + step;
        let f_hi = npv(hi, flows);
        if f_lo == 0.0 {
            return Some(lo);
        }
        if f_lo.signum() != f_hi.signum() {
            let (mut a, mut b, mut fa) = (lo, hi, f_lo);
            for _ in 0..200 {
                let m = 0.5 * (a + b);
                let fm = npv(m, flows);
                if fm == 0.0 || (b - a) < 1e-12 {
                    return Some(m);
                }
                if fa.signum() == fm.signum() {
                    a = m;
                    fa = fm;
                } else {
                    b = m;
                }
            }
            return Some(0.5 * (a + b));
        }
        lo = hi;
        f_lo = f_hi;
    }
    None
}

/// Payback in years, interpolated within the year cumulative cash turns
/// non-negative. `None` if it never does.
pub fn payback_years(flows: &[f64]) -> Option<f64> {
    let mut cum = 0.0;
    for (t, &cf) in flows.iter().enumerate() {
        let next = cum + cf;
        if next >= 0.0 && t > 0 && cum < 0.0 {
            return Some((t - 1) as f64 + (-cum) / cf);
        }
        if next >= 0.0 && t == 0 {
            return Some(0.0);
        }
        cum = next;
    }
    None
}

/// The spread of NPV across realisations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NpvSummary {
    /// NPV exceeded in 90% of realisations (the 10th percentile).
    pub p90: f64,
    /// Median NPV.
    pub p50: f64,
    /// NPV exceeded in 10% of realisations (the 90th percentile).
    pub p10: f64,
    /// Share of realisations with NPV above zero.
    pub p_positive: f64,
    /// Mean NPV of the worst 10% of realisations (CVaR).
    pub cvar10: f64,
}

/// Percentile by linear interpolation between order statistics (`q` in 0–1).
pub fn percentile(sorted: &[f64], q: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * q;
    let i = h.floor() as usize;
    let j = (i + 1).min(sorted.len() - 1);
    sorted[i] + (h - i as f64) * (sorted[j] - sorted[i])
}

/// Summarise NPVs across realisations, using mining's convention that P90 is
/// the value exceeded with 90% probability. `None` for an empty set.
pub fn summarise(npvs: &[f64]) -> Option<NpvSummary> {
    if npvs.is_empty() {
        return None;
    }
    let mut s = npvs.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    let tail = ((n as f64) * 0.1).ceil().max(1.0) as usize;
    Some(NpvSummary {
        p90: percentile(&s, 0.10),
        p50: percentile(&s, 0.50),
        p10: percentile(&s, 0.90),
        p_positive: s.iter().filter(|&&v| v > 0.0).count() as f64 / n as f64,
        cvar10: s[..tail].iter().sum::<f64>() / tail as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npv_matches_the_annuity_formula() {
        let (r, a, n): (f64, f64, usize) = (0.08, 25.0, 10);
        let mut flows = vec![-120.0];
        flows.extend(std::iter::repeat_n(a, n));
        let closed = -120.0 + a * (1.0 - (1.0 + r).powi(-(n as i32))) / r;
        assert!((npv(r, &flows) - closed).abs() < 1e-9);
    }

    #[test]
    fn irr_matches_the_quadratic_root() {
        // -100 + 60x + 60x² = 0 with x = 1/(1+r).
        let x = (-60.0 + (3600.0_f64 + 24_000.0).sqrt()) / 120.0;
        let closed = 1.0 / x - 1.0;
        let got = irr(&[-100.0, 60.0, 60.0]).unwrap();
        assert!((got - closed).abs() < 1e-9, "{got} vs {closed}");
        assert!(npv(got, &[-100.0, 60.0, 60.0]).abs() < 1e-8);
    }

    #[test]
    fn irr_is_none_without_a_sign_change() {
        assert_eq!(irr(&[100.0, 10.0]), None);
    }

    #[test]
    fn payback_interpolates() {
        assert_eq!(payback_years(&[-100.0, 40.0, 40.0, 40.0]), Some(2.5));
        assert_eq!(payback_years(&[-100.0, 10.0]), None);
    }

    #[test]
    fn tax_with_losses_carried_forward() {
        let years = [
            Year {
                capex: 100.0,
                ..Default::default()
            },
            Year {
                revenue: 50.0,
                opex: 80.0,
                ..Default::default()
            }, // loss 30
            Year {
                revenue: 100.0,
                opex: 40.0,
                depreciation: 10.0,
                ..Default::default()
            }, // 50 - 30 = 20
        ];
        let c = after_tax_cash(&years, MY_CORPORATE_TAX);
        assert_eq!(c[1].tax, 0.0);
        assert!((c[2].taxable - 20.0).abs() < 1e-12);
        assert!((c[2].tax - 4.8).abs() < 1e-12);
        assert!((c[2].cash - (100.0 - 40.0 - 4.8)).abs() < 1e-12);
        assert_eq!(c[0].cash, -100.0);
    }

    #[test]
    fn capital_allowances_write_off_each_spend_at_20_then_14() {
        let got = capital_allowances(&[100.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.20, 0.14);
        let want = [34.0, 14.0, 14.0, 14.0, 14.0, 10.0, 0.0];
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-9, "{got:?}");
        }
        // Two spends each get their own schedule.
        let got = capital_allowances(&[100.0, 50.0], 0.20, 0.14);
        assert!((got[0] - 34.0).abs() < 1e-9 && (got[1] - (14.0 + 17.0)).abs() < 1e-9);
    }

    #[test]
    fn an_investment_tax_allowance_sets_off_statutory_income() {
        let y = |capex, depreciation| Year {
            revenue: 200.0,
            opex: 50.0,
            capex,
            depreciation,
            ..Year::default()
        };
        let years = [y(100.0, 34.0), y(0.0, 14.0)];
        // Statutory income 116 then 136; the allowance of 100 sets off
        // 100 of the first, so 16 is taxed, then all 136.
        let full = after_tax_cash_ita(
            &years,
            0.24,
            Ita {
                share: 1.0,
                offset: 1.0,
            },
        );
        assert!((full[0].tax - 0.24 * 16.0).abs() < 1e-9);
        assert!((full[1].tax - 0.24 * 136.0).abs() < 1e-9);
        // At a 70% cap, 81.2 is set off first, and the 18.8 left next year.
        let capped = after_tax_cash_ita(
            &years,
            0.24,
            Ita {
                share: 1.0,
                offset: 0.7,
            },
        );
        assert!((capped[0].tax - 0.24 * (116.0 - 81.2)).abs() < 1e-9);
        assert!((capped[1].tax - 0.24 * (136.0 - 18.8)).abs() < 1e-9);
        // A half-share allowance sets off 50 of the first year's 116.
        let half = after_tax_cash_ita(
            &years,
            0.24,
            Ita {
                share: 0.5,
                offset: 1.0,
            },
        );
        assert!((half[0].tax - 0.24 * 66.0).abs() < 1e-9);
        // No allowance is the existing tax.
        assert_eq!(
            after_tax_cash_ita(&years, 0.24, Ita::NONE),
            after_tax_cash(&years, 0.24)
        );
    }

    #[test]
    fn ecer_cash_uses_plant_allowances_and_the_full_ecer_allowance() {
        let y = |revenue, capex| Year {
            revenue,
            opex: if revenue > 0.0 { 50.0 } else { 0.0 },
            capex,
            depreciation: 999.0, // replaced by the allowances
            ..Year::default()
        };
        let c = after_tax_cash_ecer(&[y(0.0, 100.0), y(200.0, 0.0), y(200.0, 0.0)]);
        // Year 0: allowance 34, a loss of 34. Year 1: 150 - 14 - 34 = 102
        // statutory, 100 set off by the ECER allowance. Year 2: 136.
        assert_eq!(c[0].tax, 0.0);
        assert!((c[1].tax - 0.24 * 2.0).abs() < 1e-9);
        assert!((c[2].tax - 0.24 * 136.0).abs() < 1e-9);
    }

    #[test]
    fn summary_follows_the_mining_convention() {
        let npvs: Vec<f64> = (0..=100).map(|i| i as f64 - 20.0).collect(); // -20..80
        let s = summarise(&npvs).unwrap();
        assert!((s.p90 - -10.0).abs() < 1e-12);
        assert!((s.p50 - 30.0).abs() < 1e-12);
        assert!((s.p10 - 70.0).abs() < 1e-12);
        assert!((s.p_positive - 80.0 / 101.0).abs() < 1e-12);
        assert!(s.p90 < s.p50 && s.p50 < s.p10);
        assert!(s.cvar10 < s.p90);
    }
}
