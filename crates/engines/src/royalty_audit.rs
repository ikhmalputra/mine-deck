//! E28 royalty assessment and risk score: is the royalty right, and whom to
//! audit first?
//!
//! - **Assessment:** each return goes through the E24 rate rows, exact to the
//!   sen, and is set against what was paid.
//! - **Risk signals:** royalty short; F1 or F2 (E26) under 0.95 in each of the
//!   last three returns of a tenement; a volume mismatch (E27); the operator's assay off the
//!   check assay by more than 1%; a late return; a document chain with a gap.
//! - **Order:** most signals first, then the largest shortfall.
//! - **Reference:** the public claim checks get their pre-registered verdicts
//!   (`claims`), and the assessment is exact to the sen.
//! - **Limits:** the score is this deck's own method with no published
//!   reference. The demo rates stay "PMC to confirm". A flag is a query, not
//!   an accusation.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::royalty::{self, Date, RateRow, RateRule, Removal};

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E28 royalty audit";

/// Largest gap between the operator's assay and the check assay, % (Ecuador's
/// rule).
pub const ASSAY_TOLERANCE_PCT: f64 = 1.0;

/// An F-factor below this counts as drift.
pub const F_FLOOR: f64 = 0.95;

/// Returns in a row that make drift persistent.
pub const F_RUN: usize = 3;

/// The columns of an `operator_returns` table.
pub const COLUMNS: [&str; 17] = [
    "operator",
    "tenement",
    "month",
    "mineral",
    "quantity",
    "invoice_rm",
    "ref_price_rm",
    "paid_rm",
    "f1",
    "f2",
    "volume_mismatch",
    "assay_operator",
    "assay_check",
    "days_late",
    "plan",
    "haulage_permit",
    "export_licence",
];

/// Paid at the app's Company-rules defaults (gold 5%, rare earths 10%), not at [`rates`].
const DEMO: &str = include_str!("../fixtures/ops/returns_demo.csv");

/// One monthly return.
#[derive(Debug, Clone, PartialEq)]
pub struct Return {
    /// Operator.
    pub operator: String,
    /// Tenement.
    pub tenement: String,
    /// Month, `YYYY-MM`.
    pub month: String,
    /// What was removed.
    pub removal: Removal,
    /// Mineral.
    pub mineral: String,
    /// Royalty paid, sen.
    pub paid_sen: i64,
    /// F1 and F2, if reported.
    pub f: [Option<f64>; 2],
    /// Whether the E27 volume check disagreed; `None` if not run.
    pub volume_mismatch: Option<bool>,
    /// Operator's assay and the check assay.
    pub assays: Option<(f64, f64)>,
    /// Days the return was late.
    pub days_late: u32,
    /// Plan, haulage permit and export licence references.
    pub documents: [String; 3],
}

/// One operator's assessment.
#[derive(Debug, Clone, PartialEq)]
pub struct Operator {
    /// Operator.
    pub name: String,
    /// Royalty due, sen.
    pub due_sen: i64,
    /// Royalty paid, sen.
    pub paid_sen: i64,
    /// The sum of each return's shortfall, sen: an overpaid month does not
    /// offset it.
    pub shortfall_sen: i64,
    /// What to query.
    pub signals: Vec<String>,
    /// What could not be checked for want of data.
    pub not_checked: Vec<&'static str>,
}

impl Operator {
    /// Due less paid, sen.
    pub fn short_sen(&self) -> i64 {
        self.due_sen - self.paid_sen
    }
}

/// The demo rate rows. Neither is confirmed by PMC.
pub fn rates() -> Vec<RateRow> {
    [
        (
            "gold",
            1000,
            "Monument NI 43-101 (2019): gold royalty raised from 5% to 10%",
        ),
        (
            "ree",
            1200,
            "Perak's flat 12% (state assembly); Pahang's rate not public",
        ),
    ]
    .into_iter()
    .map(|(mineral, bp, source)| RateRow {
        mineral: mineral.into(),
        effective_from: Date {
            y: 2019,
            m: 1,
            d: 1,
        },
        rule: RateRule::Flat { bp },
        higher_of_invoice_or_reference: false,
        source: source.into(),
        confirmed: false,
    })
    .collect()
}

/// Read a table's rows. `Err` names the first cell that cannot be read.
pub fn parse(columns: &[String], rows: &[Vec<String>]) -> Result<Vec<Return>, String> {
    let at = crate::table::columns(columns, &COLUMNS)?;
    rows.iter()
        .enumerate()
        .map(|(n, r)| {
            let c = |i: usize| r.get(at[i]).map_or("", |s| s.trim());
            let bad = |i: usize| format!("row {}: {} cannot be read", n + 1, COLUMNS[i]);
            // A blank is no data; anything else must be a number of zero or more.
            let opt = |i: usize| -> Result<Option<f64>, String> {
                if c(i).is_empty() {
                    return Ok(None);
                }
                c(i).parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .map(Some)
                    .ok_or_else(|| bad(i))
            };
            let need = |i: usize| opt(i)?.ok_or_else(|| bad(i));
            let sen = |i: usize| need(i).map(|rm| (rm * 100.0).round() as i64);
            let (y, m) = c(2)
                .split_once('-')
                .and_then(|(y, m)| Some((y.parse().ok()?, m.parse().ok()?)))
                .filter(|(_, m)| (1..=12).contains(m))
                .ok_or_else(|| bad(2))?;
            if c(0).is_empty() {
                return Err(bad(0));
            }
            Ok(Return {
                operator: c(0).into(),
                tenement: c(1).into(),
                month: c(2).into(),
                mineral: c(3).to_lowercase(),
                removal: Removal {
                    date: Date { y, m, d: 1 },
                    quantity: need(4)?,
                    invoice_sen: sen(5)?,
                    reference_price_sen: sen(6)?,
                },
                paid_sen: sen(7)?,
                f: [opt(8)?, opt(9)?],
                volume_mismatch: match c(10).to_lowercase().as_str() {
                    "yes" => Some(true),
                    "no" => Some(false),
                    "" => None,
                    _ => return Err(bad(10)),
                },
                assays: opt(11)?.zip(opt(12)?),
                days_late: opt(13)?.unwrap_or(0.0) as u32,
                documents: [c(14).into(), c(15).into(), c(16).into()],
            })
        })
        .collect()
}

/// The synthetic operators.
pub fn demo() -> Vec<Return> {
    let (columns, rows) = crate::table::split(DEMO);
    parse(&columns, &rows).expect("the demo returns parse")
}

/// Every operator, the first to audit first.
pub fn queue(returns: &[Return], rates: &[RateRow]) -> Result<Vec<Operator>, String> {
    let mut by: BTreeMap<&str, Vec<&Return>> = BTreeMap::new();
    for r in returns {
        by.entry(&r.operator).or_default().push(r);
    }
    let mut out = Vec::new();
    for (name, mut rs) in by {
        rs.sort_by_key(|r| r.removal.date);
        let mut o = Operator {
            name: name.into(),
            due_sen: 0,
            paid_sen: 0,
            shortfall_sen: 0,
            signals: Vec::new(),
            not_checked: Vec::new(),
        };
        // Each return on its own: an overpaid month must not hide a short one.
        let mut short_returns = 0;
        for r in &rs {
            let a = royalty::assess(rates, &r.mineral, &r.removal)
                .ok_or_else(|| format!("no royalty rate for {} in {}", r.mineral, r.month))?;
            o.due_sen += a.amount_sen;
            o.paid_sen += r.paid_sen;
            if r.paid_sen < a.amount_sen {
                short_returns += 1;
                o.shortfall_sen += a.amount_sen - r.paid_sen;
            }
        }
        if short_returns > 0 {
            o.signals.push(format!(
                "royalty paid short of the amount due in {short_returns} of {} returns",
                rs.len()
            ));
        }
        let mut tenements: BTreeMap<&str, Vec<&Return>> = BTreeMap::new();
        for r in &rs {
            tenements.entry(&r.tenement).or_default().push(r);
        }
        let mut drift_checked = false;
        for (tenement, returns) in &tenements {
            for (i, label) in ["F1", "F2"].iter().enumerate() {
                let run: Vec<f64> = returns
                    .iter()
                    .rev()
                    .take(F_RUN)
                    .filter_map(|r| r.f[i])
                    .collect();
                if run.len() < F_RUN {
                    continue;
                }
                drift_checked = true;
                if run.iter().all(|f| *f < F_FLOOR) {
                    o.signals.push(format!(
                        "{label} under {F_FLOOR} in each of the last {F_RUN} returns for {tenement}"
                    ));
                }
            }
        }
        if !drift_checked {
            o.not_checked.push("F-factor drift");
        }
        let months = |hit: &dyn Fn(&Return) -> bool| -> Vec<&str> {
            rs.iter()
                .filter(|r| hit(r))
                .map(|r| r.month.as_str())
                .collect()
        };
        if rs.iter().all(|r| r.volume_mismatch.is_none()) {
            o.not_checked.push("volume check");
        }
        let volume = months(&|r| r.volume_mismatch == Some(true));
        if !volume.is_empty() {
            o.signals
                .push(format!("volume check disagrees in {}", volume.join(", ")));
        }
        if rs.iter().all(|r| r.assays.is_none()) {
            o.not_checked.push("check assay");
        }
        let assay = months(&|r| {
            r.assays.is_some_and(|(op, check)| {
                (op - check).abs() > check * ASSAY_TOLERANCE_PCT / 100.0 + 1e-12
            })
        });
        if !assay.is_empty() {
            o.signals.push(format!(
                "assay off the check by over {ASSAY_TOLERANCE_PCT}% in {}",
                assay.join(", ")
            ));
        }
        let late = months(&|r| r.days_late > 0);
        if !late.is_empty() {
            o.signals
                .push(format!("return late for {}", late.join(", ")));
        }
        // The chain runs plan, return, haulage permit, export licence, royalty.
        for (i, doc) in ["mine plan", "haulage permit", "export licence"]
            .iter()
            .enumerate()
        {
            let missing = months(&|r| r.documents[i].is_empty());
            if !missing.is_empty() {
                o.signals
                    .push(format!("no {doc} on file for {}", missing.join(", ")));
            }
        }
        out.push(o);
    }
    out.sort_by_key(|o| (Reverse(o.signals.len()), Reverse(o.short_sen())));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A clean return: RM1,000,000 of gold, 10% paid, everything on file.
    fn clean(operator: &str, month: u8) -> Return {
        Return {
            operator: operator.into(),
            tenement: "ML-1".into(),
            month: format!("2026-{month:02}"),
            removal: Removal {
                date: Date {
                    y: 2026,
                    m: month,
                    d: 1,
                },
                quantity: 100.0,
                invoice_sen: 1_000_000_00,
                reference_price_sen: 10_000_00,
            },
            mineral: "gold".into(),
            paid_sen: 100_000_00,
            f: [Some(1.0), Some(1.0)],
            volume_mismatch: Some(false),
            assays: Some((2.0, 2.0)),
            days_late: 0,
            documents: ["p".into(), "h".into(), "e".into()],
        }
    }

    /// Three clean months with one change applied to each.
    fn signals(change: impl Fn(&mut Return)) -> Vec<String> {
        let rs: Vec<Return> = (1..=3)
            .map(|m| {
                let mut r = clean("X", m);
                change(&mut r);
                r
            })
            .collect();
        queue(&rs, &rates()).unwrap().remove(0).signals
    }

    #[test]
    fn a_clean_operator_has_nothing_to_query() {
        assert!(signals(|_| {}).is_empty());
    }

    #[test]
    fn the_assessment_is_exact_to_the_sen() {
        let mut r = clean("X", 1);
        r.removal.invoice_sen = 1_234_567_89;
        r.paid_sen = 123_456_78;
        let o = &queue(&[r], &rates()).unwrap()[0];
        assert_eq!((o.due_sen, o.short_sen()), (123_456_79, 1));
        assert_eq!(o.signals.len(), 1);
    }

    #[test]
    fn an_overpaid_month_does_not_hide_a_short_one() {
        let mut short = clean("X", 1);
        short.paid_sen -= 10_000_00;
        let mut over = clean("X", 2);
        over.paid_sen += 10_000_00;
        let o = &queue(&[short, over], &rates()).unwrap()[0];
        assert_eq!(o.short_sen(), 0, "the totals net to zero");
        assert_eq!(o.shortfall_sen, 10_000_00);
        assert!(
            o.signals.iter().any(|s| s.contains("short")),
            "{:?}",
            o.signals
        );
    }

    #[test]
    fn each_signal_fires_on_its_own() {
        let one = |s: Vec<String>, word: &str| {
            assert!(s.len() == 1 && s[0].contains(word), "{word}: {s:?}")
        };
        one(signals(|r| r.paid_sen -= 1), "short");
        one(signals(|r| r.f[0] = Some(0.94)), "F1");
        one(signals(|r| r.f[1] = Some(0.94)), "F2");
        one(signals(|r| r.volume_mismatch = Some(true)), "volume");
        one(signals(|r| r.assays = Some((2.021, 2.0))), "assay");
        one(signals(|r| r.assays = Some((1.979, 2.0))), "assay");
        one(signals(|r| r.days_late = 1), "late");
        for (i, name) in ["mine plan", "haulage permit", "export licence"]
            .iter()
            .enumerate()
        {
            one(signals(|r| r.documents[i].clear()), name);
        }
    }

    #[test]
    fn small_differences_and_one_bad_month_are_not_flagged() {
        assert!(signals(|r| r.assays = Some((2.02, 2.0))).is_empty());
        assert!(signals(|r| r.f = [Some(0.95), Some(0.95)]).is_empty());
        // Drift must hold in each of the last three.
        assert!(signals(|r| {
            if r.removal.date.m != 2 {
                r.f[0] = Some(0.9);
            }
        })
        .is_empty());
    }

    #[test]
    fn drift_reads_the_latest_months_whatever_the_row_order() {
        let mut rs: Vec<Return> = (1..=4).map(|m| clean("X", m)).collect();
        for r in rs.iter_mut().skip(1) {
            r.f[0] = Some(0.9);
        }
        rs.reverse();
        assert_eq!(queue(&rs, &rates()).unwrap()[0].signals.len(), 1);
    }

    #[test]
    fn two_returns_are_too_few_to_call_drift() {
        let mut rs: Vec<Return> = (1..=2).map(|m| clean("X", m)).collect();
        for r in &mut rs {
            r.f = [Some(0.5), Some(0.5)];
        }
        let o = &queue(&rs, &rates()).unwrap()[0];
        assert!(o.signals.is_empty());
        assert_eq!(o.not_checked, ["F-factor drift"]);
    }

    #[test]
    fn drift_is_judged_tenement_by_tenement() {
        // A healthy second tenement must not hide three low months on the first.
        let mut rs = Vec::new();
        for m in 1..=3 {
            let mut low = clean("X", m);
            low.f[0] = Some(0.9);
            let mut fine = clean("X", m);
            fine.tenement = "ML-2".into();
            rs.extend([low, fine]);
        }
        let s = &queue(&rs, &rates()).unwrap()[0].signals;
        assert!(s.len() == 1 && s[0].contains("ML-1"), "{s:?}");
    }

    #[test]
    fn missing_data_is_reported_as_not_checked() {
        let mut r = clean("X", 1);
        r.f = [None, None];
        r.assays = None;
        r.volume_mismatch = None;
        let o = &queue(&[r], &rates()).unwrap()[0];
        assert_eq!(
            o.not_checked,
            ["F-factor drift", "volume check", "check assay"]
        );
    }

    #[test]
    fn most_signals_come_first_then_the_largest_shortfall() {
        let mut rs = vec![clean("clean", 1)];
        let mut small = clean("a-small", 1);
        small.paid_sen -= 100;
        let mut large = clean("b-large", 1);
        large.paid_sen -= 10_000;
        let mut two = clean("two", 1);
        two.days_late = 3;
        two.volume_mismatch = Some(true);
        rs.extend([small, large, two]);
        let names: Vec<String> = queue(&rs, &rates())
            .unwrap()
            .into_iter()
            .map(|o| o.name)
            .collect();
        assert_eq!(names, ["two", "b-large", "a-small", "clean"]);
    }

    #[test]
    fn a_mineral_without_a_rate_is_not_assessed_as_zero() {
        let mut r = clean("X", 1);
        r.mineral = "sand".into();
        assert!(queue(&[r], &rates()).unwrap_err().contains("sand"));
    }

    #[test]
    fn unreadable_cells_are_refused() {
        let (columns, rows) = crate::table::split(DEMO);
        for (col, bad) in [(2, "Aug"), (5, "x"), (7, "-1"), (10, "maybe")] {
            let mut r = rows.clone();
            r[0][col] = bad.into();
            assert!(parse(&columns, &r).unwrap_err().contains(COLUMNS[col]));
        }
    }
}
