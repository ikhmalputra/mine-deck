//! Proof F: E28 claim checks on public Malaysian figures.
//!
//! Each public claim is a set of stated numbers (`fixtures/claims/claims.csv`,
//! one row per number, with its source). The checker redoes the arithmetic
//! that ties the numbers together and gives one verdict per claim:
//!
//! - **metal balance:** ore × grade × recovery against the reported ounces;
//! - **unit conversion:** the same gold stated in ounces and in tonnes;
//! - **recovered grade:** a recovered g/t is not above the head grade;
//! - **royalty:** amount ÷ flat rate gives the implied sale value (E24);
//! - **period and scope:** every number says when and what it covers.
//!
//! The pre-registration (rules, tolerances, the verdict each claim must get)
//! was frozen and hashed before any figure was loaded. Its hash is fixed
//! here, so a later edit to it fails the build. Tolerances are read from it.
//!
//! A flag is a query, not an accusation: it says which numbers disagree.

use serde_json::Value;

use crate::royalty;

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E28 claim checks";

/// The frozen pre-registration, as committed before the data.
pub const PREREGISTRATION: &str = include_str!("../fixtures/claims/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "88a13daa7e372a81";

const CLAIMS: &str = include_str!("../fixtures/claims/claims.csv");

/// One stated number and its source.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Claim id, e.g. `bukit_ibam_tailings`.
    pub claim: String,
    /// What the number is, e.g. `contained_oz`.
    pub quantity: String,
    /// The number as stated.
    pub value: f64,
    /// Its unit.
    pub unit: String,
    /// Absolute period as stated; empty if the source gives none.
    pub period: String,
    /// What the number covers; empty if the source does not name it.
    pub scope: String,
    /// Source URL.
    pub url: String,
    /// Publication date, ISO 8601.
    pub published: String,
    /// Date the source was read, ISO 8601.
    pub read_on: String,
    /// The source's words.
    pub quote: String,
}

/// Every stated number, in file order.
pub fn rows() -> Vec<Row> {
    CLAIMS
        .lines()
        .skip(1)
        .map(|l| {
            // The quote is last and may hold commas.
            let c: Vec<&str> = l.splitn(10, ',').collect();
            Row {
                claim: c[0].into(),
                quantity: c[1].into(),
                value: c[2].parse().expect("claims.csv value is a number"),
                unit: c[3].into(),
                period: c[4].into(),
                scope: c[5].into(),
                url: c[6].into(),
                published: c[7].into(),
                read_on: c[8].into(),
                quote: c[9].into(),
            }
        })
        .collect()
}

/// A claim's verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Every rule that applies holds.
    Passes,
    /// A stated number contradicts another.
    Inconsistent,
    /// The period or scope is not stated, so the figure cannot be judged.
    NeedsYearAndScope,
}

impl Verdict {
    /// The key the pre-registration uses.
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Passes => "passes",
            Verdict::Inconsistent => "inconsistent",
            Verdict::NeedsYearAndScope => "needs_year_and_scope",
        }
    }
}

/// One claim's verdict and the arithmetic behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// Claim id.
    pub claim: String,
    /// The verdict.
    pub verdict: Verdict,
    /// Each rule applied, as a line of arithmetic.
    pub lines: Vec<String>,
}

/// The tolerances, read from the pre-registration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// Grams per troy ounce.
    pub g_per_oz: f64,
    /// Metal balance tolerance, %.
    pub balance_pct: f64,
    /// Ounce–tonne agreement tolerance, %.
    pub conversion_pct: f64,
}

impl Rules {
    /// Read from a pre-registration.
    pub fn read(preregistration: &str) -> Rules {
        let p: Value = serde_json::from_str(preregistration).expect("valid JSON");
        let n = |path: &str| {
            p.pointer(path)
                .and_then(Value::as_f64)
                .unwrap_or_else(|| panic!("pre-registration has {path}"))
        };
        Rules {
            g_per_oz: n("/rules/grams_per_troy_oz"),
            balance_pct: n("/rules/metal_balance/tolerance_pct"),
            conversion_pct: n("/rules/unit_conversion/tolerance_pct"),
        }
    }
}

fn gap_pct(got: f64, stated: f64) -> f64 {
    100.0 * (got - stated) / stated
}

/// Judge one claim's rows.
pub fn judge(claim: &str, rows: &[Row], r: &Rules) -> Finding {
    let get = |q: &str| rows.iter().find(|x| x.quantity == q).map(|x| x.value);
    let mut lines = Vec::new();
    let mut ok = true;

    let unstated: Vec<&str> = rows
        .iter()
        .filter(|x| x.period.is_empty() || x.scope.is_empty())
        .map(|x| x.quantity.as_str())
        .collect();
    if !unstated.is_empty() {
        lines.push(format!(
            "No absolute period or no named scope for: {}",
            unstated.join(", ")
        ));
        return Finding {
            claim: claim.into(),
            verdict: Verdict::NeedsYearAndScope,
            lines,
        };
    }

    if let (Some(t), Some(g), Some(rec), Some(oz)) = (
        get("ore_t"),
        get("grade_gpt"),
        get("recovery_pct"),
        get("produced_oz"),
    ) {
        let calc = t * g * rec / 100.0 / r.g_per_oz;
        let gap = gap_pct(calc, oz);
        let hold = gap.abs() <= r.balance_pct;
        ok &= hold;
        let adj = get("adjustment_oz")
            .map(|a| format!("; reported includes a {a:.0} oz adjustment"))
            .unwrap_or_default();
        lines.push(format!(
            "Metal balance: {t:.0} t × {g} g/t × {rec}% ÷ {} = {calc:.0} oz against {oz:.0} oz reported ({gap:+.2}%, tolerance ±{}%){adj}",
            r.g_per_oz, r.balance_pct
        ));
    }

    let (oz, tau) = (get("contained_oz"), get("contained_t"));
    if let (Some(oz), Some(tau)) = (oz, tau) {
        let t_from_oz = oz * r.g_per_oz / 1e6;
        let gap = gap_pct(t_from_oz, tau);
        ok &= gap.abs() <= r.conversion_pct;
        lines.push(format!(
            "Units: {oz:.0} oz × {} g = {t_from_oz:.3} t, against {tau} t stated ({gap:+.1}%, tolerance ±{}%)",
            r.g_per_oz, r.conversion_pct
        ));
    }

    if let (Some(rg), Some(t)) = (get("recovered_gpt"), get("tailings_t")) {
        // Larger of the stated contained-gold figures, so the check favours the claim.
        let grams = oz
            .map(|o| o * r.g_per_oz)
            .into_iter()
            .chain(tau.map(|x| x * 1e6))
            .fold(f64::NAN, f64::max);
        let head = grams / t;
        ok &= rg <= head;
        lines.push(format!(
            "Grade: {:.0} kg in {t:.0} t is {head:.2} g/t head grade; stated recovery {rg} g/t is {:.1}× that",
            grams / 1e3,
            rg / head
        ));
    }

    if let (Some(rm), Some(pct)) = (get("royalty_rm"), get("rate_pct")) {
        let bp = (pct * 100.0).round() as u32;
        let value = royalty::implied_value_sen((rm * 100.0).round() as i64, bp) / 100.0;
        let per_t = get("quantity_t")
            .map(|q| format!(", RM{:.0} per tonne over {q} t", value / q))
            .unwrap_or_default();
        lines.push(format!(
            "Royalty ({}): RM{rm:.0} ÷ {pct}% = RM{value:.0} implied sale value{per_t}",
            royalty::ENGINE
        ));
    }

    Finding {
        claim: claim.into(),
        verdict: if ok {
            Verdict::Passes
        } else {
            Verdict::Inconsistent
        },
        lines,
    }
}

/// Judge every claim in the fixture, in file order, under a pre-registration.
pub fn check(preregistration: &str) -> Vec<Finding> {
    let rules = Rules::read(preregistration);
    let all = rows();
    let mut ids: Vec<&str> = all.iter().map(|r| r.claim.as_str()).collect();
    ids.dedup();
    ids.iter()
        .map(|id| {
            let mine: Vec<Row> = all.iter().filter(|r| r.claim == *id).cloned().collect();
            judge(id, &mine, &rules)
        })
        .collect()
}

/// Whether every claim got the verdict the pre-registration froze, and every
/// frozen claim was judged.
pub fn meets_pass_mark(preregistration: &str, findings: &[Finding]) -> bool {
    let p: Value = serde_json::from_str(preregistration).expect("valid JSON");
    let Some(mark) = p["pass_mark"].as_object() else {
        return false;
    };
    mark.len() == findings.len()
        && findings
            .iter()
            .all(|f| mark.get(&f.claim).and_then(Value::as_str) == Some(f.verdict.key()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::preregistration_hash;

    fn rules() -> Rules {
        Rules::read(PREREGISTRATION)
    }

    fn row(q: &str, v: f64) -> Row {
        Row {
            claim: "t".into(),
            quantity: q.into(),
            value: v,
            unit: String::new(),
            period: "2026".into(),
            scope: "mine".into(),
            url: String::new(),
            published: String::new(),
            read_on: String::new(),
            quote: String::new(),
        }
    }

    fn verdict(rows: &[Row]) -> Verdict {
        judge("t", rows, &rules()).verdict
    }

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
    }

    #[test]
    fn rules_are_read_from_the_preregistration() {
        let r = rules();
        assert_eq!(
            (r.g_per_oz, r.balance_pct, r.conversion_pct),
            (31.1035, 0.5, 1.0)
        );
    }

    #[test]
    fn metal_balance_flags_a_gap_beyond_its_tolerance() {
        // 1,000,000 t × 1 g/t × 100% = 32,150.7 oz.
        let at = |oz| {
            verdict(&[
                row("ore_t", 1e6),
                row("grade_gpt", 1.0),
                row("recovery_pct", 100.0),
                row("produced_oz", oz),
            ])
        };
        assert_eq!(at(32_150.7), Verdict::Passes);
        assert_eq!(at(32_150.7 * 1.004), Verdict::Passes);
        assert_eq!(at(32_150.7 * 1.006), Verdict::Inconsistent);
    }

    #[test]
    fn ounces_and_tonnes_of_the_same_gold_must_agree() {
        let at = |t| verdict(&[row("contained_oz", 32_150.7), row("contained_t", t)]);
        assert_eq!(at(1.0), Verdict::Passes);
        assert_eq!(at(1.02), Verdict::Inconsistent);
    }

    #[test]
    fn recovered_grade_may_not_exceed_head_grade() {
        // 1 t of gold in 1 Mt is 1 g/t.
        let at = |g| {
            verdict(&[
                row("tailings_t", 1e6),
                row("contained_t", 1.0),
                row("recovered_gpt", g),
            ])
        };
        assert_eq!(at(1.0), Verdict::Passes);
        assert_eq!(at(1.01), Verdict::Inconsistent);
    }

    #[test]
    fn royalty_implies_the_sale_value_through_e24() {
        let f = judge(
            "t",
            &[
                row("royalty_rm", 12.0),
                row("rate_pct", 12.0),
                row("quantity_t", 2.0),
            ],
            &rules(),
        );
        assert_eq!(f.verdict, Verdict::Passes);
        assert!(f.lines[0].contains("RM100 implied sale value, RM50 per tonne"));
    }

    #[test]
    fn a_figure_without_period_or_scope_needs_both_before_judging() {
        let mut r = row("produced_oz", 1.0);
        r.period.clear();
        assert_eq!(verdict(&[r.clone()]), Verdict::NeedsYearAndScope);
        r.period = "2026".into();
        r.scope.clear();
        assert_eq!(verdict(&[r]), Verdict::NeedsYearAndScope);
    }

    #[test]
    fn the_pass_mark_needs_every_frozen_claim() {
        let f = check(PREREGISTRATION);
        assert!(!meets_pass_mark(PREREGISTRATION, &f[1..]));
    }
}
