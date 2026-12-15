//! Operations: "is the mine delivering?" The operator's monthly return is
//! checked three ways: the tonnes against two surveys (E27), the grade and
//! metal against the model (E26), and the closure money against the closure
//! bill (E25).

use std::collections::{BTreeMap, HashMap};

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::drillhole::Xyz;
use mine_deck_engines::reconcile::{self, Parcel, Period};
use mine_deck_engines::{liability, volumes};

use crate::journey::{basis, Confidence};
use crate::layout::slider;
use crate::project::Project;
use crate::store::{num, Table};
use crate::svg::short;

const RETURNS: &str = "monthly_returns";
const SURVEY: &str = "pit_survey";
const GROUND: &str = "disturbance";
const PLAN: &str = "closure_plan";
/// Every table the checks read: loading any of them shows your own checks.
pub const INPUTS: [&str; 4] = [RETURNS, SURVEY, GROUND, PLAN];

/// The fixed seed of the error draws: the same returns give the same ranges.
const SEED: u64 = 20_261_207;

/// The assumptions behind the error bars. Every one is on the page.
pub struct Settings {
    pub cutoff: f64,
    pub density: f64,
    pub density_err: f64,
    pub survey: volumes::Errors,
    pub errors: reconcile::Errors,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Settings {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d).max(0.0);
        Settings {
            cutoff: g("cutoff", 0.5),
            density: g("density", 2.6).max(0.1),
            density_err: g("density_err", 3.0) / 100.0,
            survey: volumes::Errors {
                point: g("point", 0.05),
                datum: g("datum", 0.03),
            },
            errors: reconcile::Errors {
                tonnes: g("t_err", 2.0) / 100.0,
                grade: g("g_err", 5.0) / 100.0,
            },
        }
    }
}

/// One month's return and what the deck could check it against.
pub struct Month {
    pub label: String,
    /// Tonnes the return says left the pit.
    pub reported: Option<f64>,
    /// Tonnes the two surveys say left the pit.
    pub surveyed: Option<volumes::Measured>,
    /// Survey points in only one of the two surveys.
    pub unmatched: usize,
    /// Share of the mined volume the block model gives no grade to.
    pub unestimated: f64,
    pub period: Option<Period>,
    pub from_block_model: bool,
}

impl Month {
    /// Standard deviations between the return and the surveys.
    fn sigmas(&self) -> Option<f64> {
        Some(self.surveyed?.sigmas_from(self.reported?))
    }

    fn flagged(&self) -> bool {
        self.sigmas()
            .is_some_and(|z| z.abs() > volumes::FLAG_SIGMAS)
    }
}

/// Every month, and what could not be read.
pub struct Operations {
    pub months: Vec<Month>,
    pub issues: Vec<String>,
}

impl Operations {
    /// The months that reconcile.
    fn periods(&self) -> Vec<Period> {
        self.months.iter().filter_map(|m| m.period).collect()
    }
}

/// A cell of a row by column name; blank if the column or cell is missing.
fn cell<'a>(t: &Table, r: &'a [String], name: &str) -> &'a str {
    t.col(name).and_then(|c| r.get(c)).map_or("", |s| s.trim())
}

/// Tonnes and grade from two columns: `Ok(None)` when both are blank.
fn parcel(t: &Table, r: &[String], tonnes: &str, grade: &str) -> Result<Option<Parcel>, String> {
    let (a, b) = (cell(t, r, tonnes), cell(t, r, grade));
    if a.is_empty() && b.is_empty() {
        return Ok(None);
    }
    match (num(a), num(b)) {
        (Some(a), Some(b)) if a >= 0.0 && b >= 0.0 => Ok(Some(Parcel::new(a, b))),
        _ => Err(format!(
            "{tonnes} and {grade} must both be numbers, 0 or more"
        )),
    }
}

/// The surveys in `pit_survey`, by their labels.
fn surveys(p: &Project, issues: &mut Vec<String>) -> BTreeMap<String, Vec<Xyz>> {
    let mut out: BTreeMap<String, Vec<Xyz>> = BTreeMap::new();
    let Some(t) = p.table(SURVEY) else {
        return out;
    };
    let mut bad = 0;
    for r in &t.rows {
        let v = |n: &str| num(cell(t, r, n));
        match (cell(t, r, "survey"), v("x"), v("y"), v("z")) {
            (s, Some(x), Some(y), Some(z)) if !s.is_empty() => {
                out.entry(s.into()).or_default().push(Xyz { x, y, z })
            }
            _ => bad += 1,
        }
    }
    if bad > 0 {
        issues.push(format!(
            "{bad} rows of {SURVEY} could not be read and are left out"
        ));
    }
    out
}

/// Read the returns and surveys and check each month.
pub fn run(p: &Project, s: &Settings) -> Operations {
    let mut issues = Vec::new();
    let surveys = surveys(p, &mut issues);
    let mut months = Vec::new();
    let Some(t) = p.table(RETURNS) else {
        return Operations { months, issues };
    };
    let mut rows: Vec<&Vec<String>> = t.rows.iter().collect();
    rows.sort_by(|a, b| cell(t, a, "month").cmp(cell(t, b, "month")));
    for r in rows {
        let label = cell(t, r, "month").to_string();
        if label.is_empty() {
            issues.push("A return with no month is left out".into());
            continue;
        }
        if months.iter().any(|m: &Month| m.label == label) {
            issues.push(format!(
                "{label}: a second return for the month is left out"
            ));
            continue;
        }
        let mut m = Month {
            reported: num(cell(t, r, "moved_t")),
            surveyed: None,
            unmatched: 0,
            unestimated: 0.0,
            period: None,
            from_block_model: false,
            label,
        };
        // The month's ground is what lies between the survey before it and its own.
        let before = surveys.range(..m.label.clone()).next_back();
        let paired = match (before, surveys.get(&m.label)) {
            (Some((_, a)), Some(b)) => match volumes::pair(a, b) {
                Ok(pair) => Some(pair),
                Err(e) => {
                    issues.push(format!("{}: {e}", m.label));
                    None
                }
            },
            _ => None,
        };
        if let Some(pair) = &paired {
            m.unmatched = pair.unmatched;
            m.surveyed = Some(volumes::tonnes(
                volumes::volume(pair, s.survey),
                s.density,
                s.density_err,
            ));
        }
        let read = |a, b| parcel(t, r, a, b);
        let parts = (|| {
            Ok::<_, String>((
                read("model_t", "model_g")?,
                read("gc_t", "gc_g")?,
                read("to_stock_t", "to_stock_g")?,
                read("from_stock_t", "from_stock_g")?,
                read("mill_t", "mill_g")?,
            ))
        })();
        match parts {
            Err(e) => issues.push(format!("{}: {e}", m.label)),
            // A tonnage-only return has the volume check and nothing else.
            Ok((_, _, _, _, None)) => {}
            Ok((own, grade_control, to_stock, from_stock, Some(mill))) => {
                let model = own.or_else(|| {
                    let pair = paired.as_ref()?;
                    let bm = p.model();
                    let d = reconcile::depletion(pair, &bm.blocks, &bm.grades, s.density, s.cutoff);
                    m.unestimated = d.unestimated / d.volume.max(f64::MIN_POSITIVE);
                    m.from_block_model = true;
                    Some(d.ore)
                });
                match model {
                    Some(model) if model.tonnes > 0.0 => {
                        m.period = Some(Period {
                            model,
                            grade_control,
                            to_stock: to_stock.unwrap_or_default(),
                            from_stock: from_stock.unwrap_or_default(),
                            mill,
                        })
                    }
                    _ => issues.push(format!(
                        "{}: no model ore to compare with. Give model_t and model_g, or two surveys over the drilled ground",
                        m.label
                    )),
                }
            }
        }
        months.push(m);
    }
    Operations { months, issues }
}

/// One tenement's closure bill, US$.
pub struct Tenement {
    pub name: String,
    pub hectares: f64,
    pub liability: liability::Liability,
    /// Security held against it.
    pub held: Option<f64>,
    /// Whether any rate is the Western Australian one.
    pub foreign: bool,
}

/// Price closure for each tenement in `disturbance`.
pub fn closure(p: &Project) -> (Vec<Tenement>, Vec<String>) {
    let mut issues = Vec::new();
    let Some(t) = p.table(GROUND) else {
        return (Vec::new(), issues);
    };
    let plans = p.table(PLAN);
    let plan_of = |name: &str, key: &str| -> Option<f64> {
        let pt = plans?;
        let row = pt.rows.iter().find(|r| cell(pt, r, "tenement") == name)?;
        num(cell(pt, row, key)).filter(|v| *v >= 0.0)
    };
    let mut ground: BTreeMap<String, (Vec<liability::Disturbance>, bool)> = BTreeMap::new();
    for (i, r) in t.rows.iter().enumerate() {
        let name = cell(t, r, "tenement").to_string();
        let own = num(cell(t, r, "rate_usd_ha"));
        let rate = own.or_else(|| {
            let aud = plan_of(&name, "aud_usd").unwrap_or(AUD_USD);
            Some(liability::wa_rate(cell(t, r, "wa_category"))? * aud)
        });
        match (num(cell(t, r, "hectares")), rate) {
            (Some(hectares), Some(rate)) if hectares >= 0.0 && rate >= 0.0 => {
                let e = ground.entry(name).or_default();
                e.0.push(liability::Disturbance { hectares, rate });
                e.1 |= own.is_none();
            }
            _ => issues.push(format!(
                "{GROUND} row {}: needs hectares, and a rate_usd_ha or a WA category A to G",
                i + 1
            )),
        }
    }
    let tenements = ground
        .into_iter()
        .map(|(name, (lines, foreign))| {
            let get = |k| plan_of(&name, k);
            let (years, a_year, indirect) = (
                get("monitoring_years"),
                get("monitoring_usd_year"),
                get("indirect_pct"),
            );
            if years.is_none() || a_year.is_none() || indirect.is_none() {
                issues.push(format!(
                    "{name}: {PLAN} lacks monitoring_years, monitoring_usd_year or indirect_pct"
                ));
            }
            let plan = liability::Plan {
                monitoring_years: years.unwrap_or(0.0),
                monitoring_a_year: a_year.unwrap_or(0.0),
                indirect: indirect.unwrap_or(0.0) / 100.0,
            };
            Tenement {
                hectares: lines.iter().map(|l| l.hectares).sum(),
                liability: liability::liability(&lines, &plan),
                held: get("assurance_usd"),
                foreign,
                name,
            }
        })
        .collect();
    (tenements, issues)
}

/// US dollars to one Australian dollar, unless the closure plan gives its own.
const AUD_USD: f64 = 0.65;

/// The closure cost the DCF should carry, US$m: every tenement's liability.
/// `None` while the tables are missing or incomplete, so a part total never
/// stands in for the whole.
// shortcut: one deposit, so every tenement is added; split when the DCF knows its tenement.
pub fn closure_usd_m(p: &Project) -> Option<f64> {
    let (tenements, issues) = closure(p);
    (!tenements.is_empty() && issues.is_empty())
        .then(|| tenements.iter().map(|t| t.liability.total).sum::<f64>() / 1e6)
}

/// One step's words.
struct Said {
    answer: String,
    confidence: Confidence,
    next: String,
}

fn not_yet(answer: &str, next: &str) -> Said {
    Said {
        answer: answer.into(),
        confidence: Confidence {
            level: "none",
            reason: "Nothing to check yet.".into(),
        },
        next: next.into(),
    }
}

fn graded(relative: f64, good: f64, fair: f64) -> &'static str {
    if relative <= good {
        "good"
    } else if relative <= fair {
        "fair"
    } else {
        "poor"
    }
}

fn kt(t: f64) -> String {
    format!("{:.0} kt", t / 1e3)
}

fn tonnes_said(ops: &Operations) -> Said {
    let checked: Vec<&Month> = ops.months.iter().filter(|m| m.sigmas().is_some()).collect();
    if checked.is_empty() {
        return not_yet(
            "Not checked yet: no month has both a reported tonnage and two surveys.",
            "Load the monthly return with moved_t, and a pit survey at each month end plus one before the first month.",
        );
    }
    let flagged: Vec<String> = checked
        .iter()
        .filter(|m| m.flagged())
        .map(|m| {
            let (r, v) = (m.reported.unwrap_or(0.0), m.surveyed.unwrap_or_default());
            format!(
                "In {} the surveys show {} left the pit and the return says {}, {:.0}% {}.",
                m.label,
                kt(v.value),
                kt(r),
                (r / v.value - 1.0).abs() * 100.0,
                if r < v.value { "less" } else { "more" }
            )
        })
        .collect();
    let spread = checked
        .iter()
        .filter_map(|m| m.surveyed)
        .map(|v| v.sigma / v.value.abs())
        .fold(0.0, f64::max);
    let answer = if flagged.is_empty() {
        format!(
            "Yes. All {} months agree with the surveys within the surveys' own error.",
            checked.len()
        )
    } else {
        format!(
            "Not all of them. {} The other {} agree.",
            flagged.join(" "),
            checked.len() - flagged.len()
        )
    };
    let unmatched: usize = checked.iter().map(|m| m.unmatched).sum();
    let mut reason = format!(
        "The surveys fix each month's tonnage to ±{:.0}% (two standard deviations). A month is flagged only beyond that.",
        spread * 200.0
    );
    if unmatched > 0 {
        reason += &format!(" {unmatched} survey points have no partner and are left out.");
    }
    Said {
        answer,
        confidence: Confidence {
            level: graded(spread, 0.05, 0.10),
            reason,
        },
        next: if flagged.is_empty() {
            "Keep surveying the pit at each month end.".into()
        } else {
            "Ask the operator to explain the flagged month. It is a query, not an accusation."
                .into()
        },
    }
}

fn delivering_said(ops: &Operations, s: &Settings) -> Said {
    let periods = ops.periods();
    let months = periods.len();
    if periods.is_empty() {
        return not_yet(
            "Not known yet: no month has both a mill figure and a model to set it against.",
            "Load the monthly return with mill_t and mill_g, plus pit surveys or the operator's model_t and model_g.",
        );
    }
    let f = reconcile::factors(&reconcile::total(&periods));
    let b = reconcile::bands(&periods, s.errors, SEED);
    let (Some(f3), Some(lo), Some(hi)) = (f.f3, b.lo.f3, b.hi.f3) else {
        return not_yet(
            "Not known: the return leaves nothing to divide by (no ore delivered or received).",
            "Check the tonnages in the monthly return.",
        );
    };
    let range = format!(
        "F3 metal {:.2}, 90% range {:.2} to {:.2}",
        f3.metal, lo.metal, hi.metal
    );
    // -1 below 1, 1 above, 0 cannot tell.
    let side = |lo: Option<reconcile::Factor>, hi: Option<reconcile::Factor>| match (lo, hi) {
        (_, Some(hi)) if hi.metal < 1.0 => -1,
        (Some(lo), _) if lo.metal > 1.0 => 1,
        _ => 0,
    };
    let (s1, s2, s3) = (
        side(b.lo.f1, b.hi.f1),
        side(b.lo.f2, b.hi.f2),
        side(b.lo.f3, b.hi.f3),
    );
    let mut answer = match s3 {
        -1 => format!(
            "No. The mill got {:.0}% less metal than the model held in the ground mined ({range}).",
            (1.0 - f3.metal) * 100.0
        ),
        1 => format!(
            "It gave more than promised: {:.0}% more metal than the model held ({range}).",
            (f3.metal - 1.0) * 100.0
        ),
        _ => format!("As far as these returns can tell, yes ({range}, which includes 1)."),
    };
    if let (-1 | 1, Some(f2)) = (s2, f.f2) {
        answer += &format!(
            " Between grade control and the mill, metal is {} (F2 {:.2}).",
            if s2 < 0 { "lost" } else { "gained" },
            f2.metal
        );
    }
    if let (-1 | 1, Some(f1)) = (s1, f.f1) {
        answer += &format!(
            " Grade control finds {} metal than the model (F1 {:.2}).",
            if s1 < 0 { "less" } else { "more" },
            f1.metal
        );
    }
    if let Some(f1) = f.f1.filter(|f| (f.tonnes - 1.0).abs() > 0.15) {
        let (tonnes, grade) = if f1.tonnes < 1.0 {
            ("fewer", "higher")
        } else {
            ("more", "lower")
        };
        answer += &format!(
            " Grade control also finds {:.0}% {tonnes} ore tonnes at a {grade} grade than the model.",
            (f1.tonnes - 1.0).abs() * 100.0
        );
    }
    let next = if s2 < 0 {
        "Audit the road from pit to mill: dilution at the dig face, where each truck tips, and the mill head sampler."
    } else if s1 != 0 {
        "Set the resource model against grade control in the mined ground, then re-estimate."
    } else if s3 != 0 && f.f1.is_none() {
        "Ask the operator for grade-control figures: without them the gap cannot be placed."
    } else {
        "Keep the monthly returns and surveys coming; the ranges are what these figures can resolve."
    };
    let unmodelled = ops.months.iter().map(|m| m.unestimated).fold(0.0, f64::max);
    let half = (hi.metal - lo.metal) / 2.0 / f3.metal;
    let mut reason = format!(
        "Over {months} months, with tonnes measured to ±{:.0}% and grades to ±{:.0}% (one standard deviation, assumed).",
        s.errors.tonnes * 100.0,
        s.errors.grade * 100.0
    );
    let mut level = graded(half, 0.07, 0.12);
    if unmodelled > 0.1 {
        level = "poor";
        reason += &format!(
            " The block model gives no grade to {:.0}% of one month's ground, counted as waste.",
            unmodelled * 100.0
        );
    }
    Said {
        answer,
        confidence: Confidence { level, reason },
        next: next.into(),
    }
}

fn money(v: f64) -> String {
    format!("US${:.1}m", v / 1e6)
}

fn closure_said(tenements: &[Tenement], complete: bool) -> Said {
    if tenements.is_empty() {
        return not_yet(
            "Not priced yet: no disturbed ground is loaded.",
            "Load the disturbance and closure_plan tables for each tenement.",
        );
    }
    let total: f64 = tenements.iter().map(|t| t.liability.total).sum();
    let held: f64 = tenements.iter().filter_map(|t| t.held).sum();
    // A surplus on one tenement does not cover another.
    let gap: f64 = tenements
        .iter()
        .map(|t| (t.liability.total - t.held.unwrap_or(0.0)).max(0.0))
        .sum();
    let answer = if gap > 0.0 {
        format!(
            "No. Closing would cost about {} and {} is held, so {} is not covered.",
            money(total),
            money(held),
            money(gap)
        )
    } else {
        format!(
            "Yes. Closing would cost about {} and {} is held.",
            money(total),
            money(held)
        )
    };
    let foreign = tenements.iter().any(|t| t.foreign);
    let mut reason: String = if foreign {
        "Some rates are Western Australian, converted at an assumed exchange rate; Malaysia publishes none. Money is not discounted.".into()
    } else {
        "Priced at your own unit rates. Money is not discounted.".into()
    };
    if !complete {
        reason += " The tables are incomplete, so this is a part total and the DCF keeps its flat figure.";
    }
    Said {
        answer,
        confidence: Confidence {
            level: if foreign || !complete { "poor" } else { "fair" },
            reason,
        },
        next: if gap > 0.0 {
            format!("Ask for the security to be raised by {}, or for a local quote on the largest items first.", money(gap))
        } else {
            "Re-price when the disturbed hectares change.".into()
        },
    }
}

/// One question as a column: its answer, a chart, the working, how far to
/// trust it, and what to do next.
#[allow(clippy::too_many_arguments)]
fn column(
    p: &Project,
    n: usize,
    name: &str,
    question: &str,
    inputs: &[&str],
    said: Said,
    flag: Option<(&str, &str)>,
    chart: String,
    working: Markup,
) -> Markup {
    let Said {
        answer,
        confidence,
        next,
    } = said;
    let aside = html! {
        span.small.muted { (basis(p, inputs)) }
        @if let Some((word, class)) = flag { " " span class={"vd " (class)} { (word) } }
    };
    crate::layout::panel(
        &format!("{n} · {name}"),
        aside,
        html! {
            h2.q { (question) }
            p.answer { (answer) }
            (PreEscaped(chart))
            (working)
            p.small {
                @if confidence.level != "none" {
                    span class={ "pill " (match confidence.level { "good" => "pass", "fair" => "warn", _ => "fail" }) } { "Confidence: " (confidence.level) }
                    " "
                }
                (confidence.reason)
            }
            p.small { b.acc2 { "Next" } " · " (next) }
            p.small.muted {
                "Your data: "
                @for (i, t) in inputs.iter().enumerate() {
                    @if i > 0 { " · " }
                    a href={ "/data?tab=import&name=" (t) } { "load " (t) }
                }
            }
        },
    )
}

/// Each month: the surveyed tonnes with ±2σ against the tonnes reported.
fn tonnes_chart(ops: &Operations) -> String {
    let rows: Vec<(&str, f64, f64, Option<f64>, bool)> = ops
        .months
        .iter()
        .filter_map(|m| {
            let v = m.surveyed?;
            Some((
                m.label.as_str(),
                v.value,
                2.0 * v.sigma,
                m.reported,
                m.flagged(),
            ))
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let lo = rows
        .iter()
        .map(|r| (r.1 - r.2).min(r.3.unwrap_or(f64::MAX)))
        .fold(f64::MAX, f64::min)
        * 0.9;
    let hi = rows
        .iter()
        .map(|r| (r.1 + r.2).max(r.3.unwrap_or(0.0)))
        .fold(0.0, f64::max)
        * 1.05;
    let (w, lw) = (420.0, 70.0);
    let x = |t: f64| lw + (t - lo) / (hi - lo) * (w - lw - 10.0);
    let h = rows.len() as f64 * 34.0 + 36.0;
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {h:.0}" role="img" aria-label="Tonnes reported against the surveys, by month">"#
    );
    for (i, (label, v, e, rep, flag)) in rows.iter().enumerate() {
        let y = 16.0 + i as f64 * 34.0;
        let label = maud::html! { (label) }.into_string();
        let (a, z, mid, t, u) = (x(v - e), x(v + e), x(*v), y - 6.0, y + 6.0);
        o += &format!(
            r#"<text x="0" y="{:.0}" style="fill:#e8eef4;font:12px var(--mono)">{label}</text><line x1="{a:.1}" x2="{z:.1}" y1="{y}" y2="{y}" style="stroke:#4f5b69;stroke-width:9"/><line x1="{mid:.1}" x2="{mid:.1}" y1="{t:.0}" y2="{u:.0}" style="stroke:#e8eef4;stroke-width:2"/>"#,
            y + 4.0
        );
        if let Some(r) = rep {
            let c = if *flag { "#ff6b57" } else { "#4fa59f" };
            o += &format!(
                r#"<rect x="{:.1}" y="{:.1}" width="9" height="9" transform="rotate(45 {:.1} {y})" style="fill:{c}"/>"#,
                x(*r) - 4.5,
                y - 4.5,
                x(*r)
            );
        }
    }
    for t in [lo / 0.9, (lo / 0.9 + hi / 1.05) / 2.0, hi / 1.05] {
        o += &format!(
            r#"<text x="{:.1}" y="{:.0}" text-anchor="middle" style="fill:#66737f;font-size:11px">{}</text>"#,
            x(t),
            h - 18.0,
            kt(t)
        );
    }
    o += &format!(
        r#"<text x="{lw}" y="{:.0}" style="fill:#97a4b2;font-size:11px">◆ the return   ▬ the surveys ± 2σ</text>"#,
        h - 2.0
    );
    o + "</svg>"
}

/// F1, F2 and F3 metal over the months with their 90% range, against 1.
fn factors_chart(ops: &Operations, s: &Settings) -> String {
    let periods = ops.periods();
    if periods.is_empty() {
        return String::new();
    }
    let f = reconcile::factors(&reconcile::total(&periods));
    let b = reconcile::bands(&periods, s.errors, SEED);
    let rows: Vec<(&str, f64, f64, f64)> = [
        ("F1 grade control / model", f.f1, b.lo.f1, b.hi.f1),
        ("F2 mill / delivered", f.f2, b.lo.f2, b.hi.f2),
        ("F3 = F1 × F2", f.f3, b.lo.f3, b.hi.f3),
    ]
    .into_iter()
    .filter_map(|(n, v, l, h)| Some((n, v?.metal, l?.metal, h?.metal)))
    .collect();
    let lo = rows.iter().map(|r| r.2).fold(0.85, f64::min) - 0.03;
    let hi = rows.iter().map(|r| r.3).fold(1.15, f64::max) + 0.03;
    let (w, lw) = (420.0, 160.0);
    let x = |v: f64| lw + (v - lo) / (hi - lo) * (w - lw - 44.0);
    let h = rows.len() as f64 * 34.0 + 22.0;
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {h:.0}" role="img" aria-label="Metal factors with their 90% range, against 1"><line x1="{0:.1}" x2="{0:.1}" y1="0" y2="{1:.0}" style="stroke:#e8eef4"/><text x="{0:.1}" y="{2:.0}" text-anchor="middle" style="fill:#97a4b2;font-size:11px">1.00 = as the model said</text>"#,
        x(1.0),
        h - 18.0,
        h - 4.0
    );
    for (i, (name, v, l, hh)) in rows.iter().enumerate() {
        let y = 14.0 + i as f64 * 34.0;
        let c = if *hh < 1.0 || *l > 1.0 {
            "#ff6b57"
        } else {
            "#4fa59f"
        };
        o += &format!(
            r#"<text x="0" y="{:.0}" style="fill:#e8eef4;font-size:12px">{name}</text><line x1="{:.1}" x2="{:.1}" y1="{y}" y2="{y}" style="stroke:{c};stroke-width:9;opacity:.4"/><circle cx="{:.1}" cy="{y}" r="6" style="fill:{c}"/><text x="{:.1}" y="{:.0}" style="fill:#e8eef4;font:12px var(--mono)">{v:.2}</text>"#,
            y + 4.0,
            x(*l),
            x(*hh),
            x(*v),
            x(*hh) + 8.0,
            y + 4.0
        );
    }
    o + "</svg>"
}

/// What closing costs, by item, against the money held.
fn closure_chart(tenements: &[Tenement]) -> String {
    if tenements.is_empty() {
        return String::new();
    }
    let sum = |f: fn(&Tenement) -> f64| tenements.iter().map(f).sum::<f64>();
    let (d, m, i, total) = (
        sum(|t| t.liability.direct),
        sum(|t| t.liability.monitoring),
        sum(|t| t.liability.indirect),
        sum(|t| t.liability.total),
    );
    let held = sum(|t| t.held.unwrap_or(0.0));
    let gap: f64 = tenements
        .iter()
        .map(|t| (t.liability.total - t.held.unwrap_or(0.0)).max(0.0))
        .sum();
    let top = total.max(held).max(1.0);
    let w = 420.0;
    let x = |v: f64| v / top * (w - 50.0);
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} 76" role="img" aria-label="Closure cost by item against the money held">"#
    );
    let mut at = 0.0;
    for (name, v, c) in [
        ("Earthworks", d, "#d9a13b"),
        ("Monitoring", m, "#b98a32"),
        ("Indirect", i, "#8a6a2c"),
    ] {
        o += &format!(
            r#"<rect x="{:.1}" y="4" width="{:.1}" height="24" style="fill:{c}"/><text x="{:.1}" y="20" style="fill:#0a0e14;font-size:11px">{name} {:.1}</text>"#,
            x(at),
            (x(v) - 1.0).max(0.0),
            x(at) + 4.0,
            v / 1e6
        );
        at += v;
    }
    o += &format!(
        r#"<text x="{:.1}" y="20" style="fill:#e8eef4;font:12px var(--mono)">{:.1}</text>"#,
        x(total) + 6.0,
        total / 1e6
    );
    o += &format!(
        r#"<rect x="0" y="40" width="{:.1}" height="24" style="fill:#4fa59f"/><text x="4" y="56" style="fill:#0a0e14;font-size:11px">Held {:.1}</text>"#,
        x(held),
        held / 1e6
    );
    if gap > 0.0 {
        o += &format!(
            r#"<rect x="{:.1}" y="40" width="{:.1}" height="24" style="fill:none;stroke:#ff6b57;stroke-dasharray:4 3"/><text x="{:.1}" y="56" text-anchor="middle" style="fill:#ff6b57;font-size:11px">not covered {:.1}</text>"#,
            x(held),
            x(gap),
            x(held + gap / 2.0),
            gap / 1e6
        );
    }
    o + "</svg><p class=\"small muted\">US$ millions, not discounted.</p>"
}

/// The page's answer in one line, from the three questions.
fn verdict(ops: &Operations, s: &Settings, tenements: &[Tenement]) -> Option<String> {
    let mut faults = Vec::new();
    let short = ops.months.iter().filter(|m| m.flagged()).count();
    if short > 0 {
        faults.push(format!(
            "{short} month{} short",
            if short == 1 { "" } else { "s" }
        ));
    }
    let periods = ops.periods();
    if !periods.is_empty() {
        let f = reconcile::factors(&reconcile::total(&periods)).f3;
        let hi = reconcile::bands(&periods, s.errors, SEED).hi.f3;
        if let (Some(f), Some(hi)) = (f, hi) {
            if hi.metal < 1.0 {
                faults.push(format!("{:.0}% of the metal lost", (1.0 - f.metal) * 100.0));
            }
        }
    }
    if tenements
        .iter()
        .any(|t| t.liability.total > t.held.unwrap_or(0.0))
    {
        faults.push("closure underfunded".into());
    }
    let checked = ops.months.iter().any(|m| m.sigmas().is_some())
        || !periods.is_empty()
        || !tenements.is_empty();
    if !checked {
        return None;
    }
    Some(if faults.is_empty() {
        "Yes, on all three checks.".into()
    } else {
        format!("Not quite: {}.", faults.join(", "))
    })
}

fn tonnes_working(ops: &Operations) -> Markup {
    html! {
        @if ops.months.iter().any(|m| m.surveyed.is_some()) {
            div style="overflow-x:auto" {
                table.t {
                    thead { tr { th { "Month" } th.n { "Return" } th.n { "Surveys (±2σ)" } th.n { "Gap in σ" } th {} } }
                    tbody {
                        @for m in &ops.months {
                            tr {
                                td { (m.label) }
                                td.n { (m.reported.map_or("none".into(), kt)) }
                                td.n { @if let Some(v) = m.surveyed { (kt(v.value)) " ± " (kt(2.0 * v.sigma)) } @else { "no survey pair" } }
                                td.n { @if let Some(z) = m.sigmas() { @if z.abs() < 0.05 { "0.0" } @else { (format!("{z:+.1}")) } } }
                                td { @if m.sigmas().is_some() { @if m.flagged() { span.pill.fail { "query" } } @else { span.pill.pass { "agrees" } } } }
                            }
                        }
                    }
                }
            }
        }
        p.small.muted { "Source: " (volumes::ENGINE) ". Volume between two surveys × in-place density, with point and datum error carried through." }
    }
}

fn delivering_working(ops: &Operations) -> Markup {
    let periods = ops.periods();
    if periods.is_empty() {
        return html! {};
    }
    let f = reconcile::factors(&reconcile::total(&periods));
    let rows = [
        ("F1 grade control ÷ model", f.f1),
        ("F2 mill ÷ delivered to mill", f.f2),
        ("F3 = F1 × F2", f.f3),
    ];
    let model = if ops.months.iter().any(|m| m.from_block_model) {
        "The model is the deck's own kriged block model, cut by the pit surveys, unless the return gives model_t and model_g."
    } else {
        "The model figures are the operator's own."
    };
    html! {
        div style="overflow-x:auto" {
            table.t {
                thead { tr { th { "Factor" } th.n { "Tonnes" } th.n { "Grade" } th.n { "Metal" } } }
                tbody {
                    @for (name, v) in rows {
                        tr {
                            td { (name) }
                            @if let Some(v) = v {
                                td.n { (format!("{:.2}", v.tonnes)) }
                                td.n { (format!("{:.2}", v.grade)) }
                                td.n { b { (format!("{:.2}", v.metal)) } }
                            } @else {
                                td.muted colspan="3" { "needs grade control in every month" }
                            }
                        }
                    }
                }
            }
        }
        p.small.muted { "Source: " (reconcile::ENGINE) ", Parker's definitions. " (model) }
    }
}

fn closure_working(tenements: &[Tenement]) -> Markup {
    html! {
        @if !tenements.is_empty() {
            div style="overflow-x:auto" {
                table.t {
                    thead { tr { th { "Tenement" } th.n { "Disturbed ha" } th.n { "Liability" } th.n { "Held" } } }
                    tbody {
                        @for t in tenements {
                            tr {
                                td { (t.name) }
                                td.n { (short(t.hectares)) }
                                td.n { b { (money(t.liability.total)) } }
                                td.n { (t.held.map_or("not given".into(), money)) }
                            }
                        }
                    }
                }
            }
            p.small { "This total is the closure cost the " a href="/processing?tab=gold" { "DCF" } " starts from." }
        }
        p.small.muted { "Source: " (liability::ENGINE) ". Hectares × unit rate, plus monitoring, plus indirects. A blank rate_usd_ha takes Western Australia's rate for the category." }
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let ops = run(p, &s);
    let (tenements, mut issues) = closure(p);
    let complete = issues.is_empty();
    issues.splice(0..0, ops.issues.iter().cloned());
    let periods = ops.periods();
    let metal = (!periods.is_empty())
        .then(|| reconcile::bands(&periods, s.errors, SEED).hi.f3)
        .flatten();
    let tonnes_flag = ops.months.iter().any(|m| m.sigmas().is_some()).then(|| {
        if ops.months.iter().any(|m| m.flagged()) {
            ("query", "bad")
        } else {
            ("agrees", "ok")
        }
    });
    let metal_flag = metal.map(|hi| {
        if hi.metal < 1.0 {
            ("query", "bad")
        } else {
            ("balances", "ok")
        }
    });
    let closure_flag = (!tenements.is_empty()).then(|| {
        if tenements
            .iter()
            .any(|t| t.liability.total > t.held.unwrap_or(0.0))
        {
            ("short", "warn")
        } else {
            ("covered", "ok")
        }
    });
    html! {
        div.crumb { "Operations · the monthly return, checked against what the deck can see for itself" }
        h1.big { "Is the mine delivering?" @if let Some(v) = verdict(&ops, &s, &tenements) { " " (v) } }
        @if p.demo && !p.is_yours("monthly_returns") {
            p.note { b { "Demo, invented. " } "The pit sits on the sample district's drilled ground, but the operator's returns are invented." }
        }
        details.deep {
            summary { "What the error bars assume" }
            form.live action="/operations" {
                div.card {
                    (slider("density", "In-place density", s.density, 1.5, 4.0, 0.05, "t/m³"))
                    (slider("density_err", "Density error (1σ)", s.density_err * 100.0, 0.0, 15.0, 0.5, "%"))
                    (slider("point", "Survey point error (1σ)", s.survey.point, 0.01, 1.0, 0.01, "m"))
                    (slider("datum", "Offset between surveys (1σ): small with ground control", s.survey.datum, 0.0, 1.0, 0.01, "m"))
                    (slider("t_err", "Tonnage measurement error (1σ)", s.errors.tonnes * 100.0, 0.0, 15.0, 0.5, "%"))
                    (slider("g_err", "Grade measurement error (1σ)", s.errors.grade * 100.0, 0.0, 20.0, 0.5, "%"))
                    (slider("cutoff", "Ore cut-off in the block model", s.cutoff, 0.0, 3.0, 0.1, "g/t"))
                }
            }
        }
        div.out #ops {
            @if !issues.is_empty() {
                div.flash.err { "Some of your data could not be used:" ul { @for i in &issues { li { (i) } } } }
            }
            div.ops3 {
                (column(p, 1, "Tonnes", "Did the tonnes reported really leave the pit?", &[RETURNS, SURVEY], tonnes_said(&ops), tonnes_flag, tonnes_chart(&ops), tonnes_working(&ops)))
                (column(p, 2, "Metal", "Did the ground give what the model promised?", &[RETURNS, SURVEY], delivering_said(&ops, &s), metal_flag, factors_chart(&ops, &s), delivering_working(&ops)))
                (column(p, 3, "Closure money", "Is the closure money enough?", &[GROUND, PLAN], closure_said(&tenements, complete), closure_flag, closure_chart(&tenements), closure_working(&tenements)))
            }
        }
        div.links4 {
            a href="/operations/royalty" { b { "Is the royalty right? →" } span { "Royalty assessment against the returns" } }
            a href="/operations/lots" { b { "Where did this lot come from? →" } span { "Custody from pit to buyer" } }
            a href="/operations/closure" { b { "Is the land coming back? →" } span { "Green cover on the mined ground" } }
            a href="/operations/watch" { b { "Is anyone mining illegally? →" } span { "Cleared ground near the licences" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Settings {
        Settings::from(&HashMap::new())
    }

    #[test]
    fn the_demo_catches_the_under_reported_month_and_the_mill_shortfall() {
        let ops = run(&Project::demo(), &defaults());
        assert!(ops.issues.is_empty(), "{:?}", ops.issues);
        let flagged: Vec<&str> = ops
            .months
            .iter()
            .filter(|m| m.flagged())
            .map(|m| m.label.as_str())
            .collect();
        assert_eq!(flagged, ["2026-10"]);
        let periods = ops.periods();
        assert_eq!(periods.len(), 3);
        let bands = reconcile::bands(&periods, defaults().errors, SEED);
        assert!(bands.hi.f2.unwrap().metal < 1.0, "{bands:?}");
        // Metal can balance while tonnes and grade do not; the answer says so.
        let said = delivering_said(&ops, &defaults()).answer;
        assert!(
            said.contains("fewer ore tonnes at a higher grade"),
            "{said}"
        );
    }

    #[test]
    fn a_return_with_its_own_model_figures_uses_them() {
        let mut p = Project::demo();
        let t = p.table_mut(RETURNS).unwrap();
        let (mt, mg) = (t.col("model_t").unwrap(), t.col("model_g").unwrap());
        t.rows[0][mt] = "1000".into();
        t.rows[0][mg] = "2".into();
        p.touch();
        let ops = run(&p, &defaults());
        assert_eq!(
            ops.months[0].period.unwrap().model,
            Parcel::new(1000.0, 2.0)
        );
        assert!(!ops.months[0].from_block_model);
        assert!(ops.months[1].from_block_model);
    }

    #[test]
    fn bad_rows_are_named_and_missing_tables_do_not_panic() {
        let mut p = Project::demo();
        let t = p.table_mut(RETURNS).unwrap();
        let mill = t.col("mill_t").unwrap();
        t.rows[1][mill] = "lots".into();
        p.touch();
        let ops = run(&p, &defaults());
        assert!(
            ops.issues.iter().any(|i| i.contains("2026-10")),
            "{:?}",
            ops.issues
        );
        assert_eq!(ops.periods().len(), 2);

        p.tables
            .retain(|t| ![RETURNS, SURVEY, GROUND, PLAN].contains(&t.name.as_str()));
        p.touch();
        assert!(run(&p, &defaults()).months.is_empty());
        let html = page(&p, &HashMap::new()).into_string();
        assert!(
            html.contains("/data?tab=import&amp;name=monthly_returns"),
            "{html}"
        );
    }

    #[test]
    fn closure_prices_each_tenement_and_feeds_the_dcf() {
        let p = Project::demo();
        let (rows, issues) = closure(&p);
        assert!(issues.is_empty(), "{issues:?}");
        assert_eq!(rows.len(), 1);
        // WA rates in A$: pit 18 ha C, dump 40 ha A, tailings 35 ha A, plant
        // 8 ha B, roads and camp 16 ha C; at 0.65, with 30% indirects and ten
        // years of US$120,000 monitoring.
        let direct = (18.0 * 18e3 + 75.0 * 50e3 + 8.0 * 30e3 + 16.0 * 18e3) * 0.65;
        let want = direct * 1.3 + 1.2e6;
        assert!((rows[0].liability.total - want).abs() < 1e-6);
        let m = closure_usd_m(&p).unwrap();
        assert!((m - want / 1e6).abs() < 1e-12);

        let s = crate::processing::Settings::for_project(&p, &HashMap::new());
        assert_eq!(s.closure_m, m);
        // The user's own slider wins.
        let q = HashMap::from([("closure".to_string(), "20".to_string())]);
        assert_eq!(
            crate::processing::Settings::for_project(&p, &q).closure_m,
            20.0
        );
        let mut bare = Project::demo();
        bare.tables.retain(|t| t.name != GROUND);
        assert_eq!(
            crate::processing::Settings::for_project(&bare, &HashMap::new()).closure_m,
            12.0
        );
    }

    #[test]
    fn own_rates_replace_the_foreign_ones_and_bad_ground_is_named() {
        let mut p = Project::demo();
        let t = p.table_mut(GROUND).unwrap();
        let (rate, cat) = (t.col("rate_usd_ha").unwrap(), t.col("wa_category").unwrap());
        for r in &mut t.rows {
            r[rate] = "1000".into();
        }
        p.touch();
        let (rows, _) = closure(&p);
        assert!(!rows[0].foreign);
        assert_eq!(rows[0].liability.direct, rows[0].hectares * 1000.0);

        let t = p.table_mut(GROUND).unwrap();
        t.rows[0][rate].clear();
        t.rows[0][cat] = "Z".into();
        let (_, issues) = closure(&p);
        assert!(issues.iter().any(|i| i.contains("row 1")), "{issues:?}");
    }

    #[test]
    fn the_page_asks_the_three_questions() {
        let html = page(&Project::demo(), &HashMap::new()).into_string();
        for q in [
            "Is the mine delivering?",
            "Did the tonnes reported really leave the pit?",
            "Is the closure money enough?",
            "demo data",
            "2026-10",
        ] {
            assert!(html.contains(q), "missing {q}");
        }
        assert!(!html.contains("-0.0<"), "a signed zero");
    }
    #[test]
    fn incomplete_tables_leave_the_dcf_alone_and_surpluses_do_not_cross_tenements() {
        let mut p = Project::demo();
        p.tables.retain(|t| t.name != PLAN);
        p.touch();
        assert!(!closure(&p).0.is_empty());
        assert_eq!(closure_usd_m(&p), None);

        let tenement = |total, held| Tenement {
            name: "T".into(),
            hectares: 1.0,
            liability: liability::Liability {
                total,
                ..Default::default()
            },
            held: Some(held),
            foreign: false,
        };
        let said = closure_said(&[tenement(5e6, 9e6), tenement(4e6, 1e6)], true);
        assert!(said.answer.starts_with("No."), "{}", said.answer);
        assert!(
            said.answer.contains("US$3.0m is not covered"),
            "{}",
            said.answer
        );
        assert_eq!(said.confidence.level, "fair");
    }

    #[test]
    fn the_verdict_follows_the_range_and_unmodelled_ground_lowers_trust() {
        let p = Project::demo();
        let mut ops = run(&p, &defaults());
        // The verdict is under test, not the demo's model: set F3 to 0.85.
        let f3 = reconcile::factors(&reconcile::total(&ops.periods()))
            .f3
            .unwrap()
            .metal;
        for m in &mut ops.months {
            if let Some(pd) = &mut m.period {
                pd.mill.metal *= 0.85 / f3;
            }
        }
        let said = delivering_said(&ops, &defaults());
        assert!(said.answer.starts_with("No."), "{}", said.answer);
        assert_eq!(said.confidence.level, "good");
        // A grade error wide enough that the range takes in 1.
        let wide = Settings::from(&HashMap::from([("g_err".to_string(), "40".to_string())]));
        let said = delivering_said(&ops, &wide);
        assert!(said.answer.starts_with("As far as"), "{}", said.answer);
        assert_eq!(said.confidence.level, "poor");
        ops.months[0].unestimated = 0.2;
        assert_eq!(delivering_said(&ops, &defaults()).confidence.level, "poor");
    }

    #[test]
    fn a_month_returned_twice_counts_once() {
        let mut p = Project::demo();
        let t = p.table_mut(RETURNS).unwrap();
        let again = t.rows[0].clone();
        t.rows.push(again);
        p.touch();
        let ops = run(&p, &defaults());
        assert_eq!(ops.months.len(), 3);
        assert!(ops.issues.iter().any(|i| i.contains("second return")));
    }
}
