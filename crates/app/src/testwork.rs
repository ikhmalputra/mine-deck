//! E43 test-work planner (gold): which scoping lab test, on how many
//! drill-core composites, is worth its cost.
//!
//! - **Method:** step 5's futures (tonnes, grade, price) each also draw the
//!   ore's true sulphide share, gravity-recoverable gold (GRG) and
//!   preg-robbing index (PRI). Every route that some future allows is valued
//!   in every future on the base pit, and walking away is worth 0. A test on
//!   n samples shows the true value plus the spread between samples ÷ √n.
//!   Its worth is the EVSI of that signal (E7, by regression).
//! - **Reference:** one unknown with a linear value matches the closed form
//!   (Raiffa and Schlaifer 1961) to within 5%.
//! - **Proof:** H16 (`testwork_proof`): on 87 sample districts its leaches
//!   took the plant choice from 36 to 73 right. It forecast their worth 125
//!   times too low until the untested sulphide spread took the Pahang
//!   mines'; now 3 times too low.
//! - **Limits:** screening only. Test costs are assumed. One plant treats
//!   the blend of ore types.

use mine_deck_engines::{route, voi};
use mine_deck_platform::Realisation;

use crate::journey::{self, MeanTests};
use crate::processing::{self, money, Outcome};
use crate::project::Project;
use crate::route_page;

/// Engine name in reports.
pub const ENGINE: &str = "E43 test-work planner";

/// The sample counts the planner weighs for each test.
pub const SAMPLES: [usize; 4] = [2, 5, 10, 20];

/// The spread of an untested share, and of one lab composite about its
/// ore's: the route back-test's ±15 points, uniform
/// (`route::PROFILE_SPREAD`), as a standard deviation.
const SHARE_SD: f64 = 0.15 / 1.732_050_8;

/// How unsure an untested sulphide share is: the spread of the four Pahang
/// mines' shares (15% to 85%). H16 found ±15 points far too narrow.
fn sulphide_sd() -> f64 {
    let s = route::PAHANG_CASES.map(|c| c.profile.sulphide_hosted);
    let m = s.iter().sum::<f64>() / 4.0;
    (s.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 3.0).sqrt()
}
/// The spread of an untested PRI: ±30%, uniform, as a standard deviation.
const PRI_SD: f64 = 0.30 / 1.732_050_8;

/// A scoping lab test the planner values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    Diagnostic,
    Grg,
    Pri,
}

impl Test {
    pub const ALL: [Test; 3] = [Test::Diagnostic, Test::Grg, Test::Pri];

    pub fn name(self) -> &'static str {
        match self {
            Test::Diagnostic => "Diagnostic leach",
            Test::Grg => "Gravity (GRG) test",
            Test::Pri => "Preg-robbing (PRI) test",
        }
    }

    fn plural(self) -> &'static str {
        match self {
            Test::Diagnostic => "diagnostic leaches",
            Test::Grg => "gravity (GRG) tests",
            Test::Pri => "preg-robbing (PRI) tests",
        }
    }

    pub fn measures(self) -> &'static str {
        match self {
            Test::Diagnostic => "the gold in sulphides and carbonates",
            Test::Grg => "the gold a gravity circuit can take",
            Test::Pri => "how much gold carbon in the ore steals",
        }
    }

    /// The query key of its cost slider.
    pub fn key(self) -> &'static str {
        match self {
            Test::Diagnostic => "tw_diag",
            Test::Grg => "tw_grg",
            Test::Pri => "tw_pri",
        }
    }

    /// Assumed cost a sample, US$: no public lab price list was found
    /// (search of 14 December 2026).
    pub fn default_cost(self) -> f64 {
        match self {
            Test::Diagnostic => 1500.0,
            // A 50 kg, three-stage Laplante test.
            Test::Grg => 6000.0,
            Test::Pri => 500.0,
        }
    }
}

/// One test at its best sample count.
#[derive(Debug, Clone)]
pub struct Row {
    pub test: Test,
    pub samples: usize,
    /// Samples for each ore type: (type, count).
    pub split: Vec<(&'static str, usize)>,
    pub cost: f64,
    pub value: f64,
    /// The value at each sample count weighed: (samples, value).
    pub curve: Vec<(usize, f64)>,
}

impl Row {
    pub fn net(&self) -> f64 {
        self.value - self.cost
    }

    /// "Run 10 diagnostic leaches first, 4 oxide and 6 fresh. They could …"
    pub fn sentence(&self) -> String {
        let split = match self.split.as_slice() {
            [] | [_] => String::new(),
            [rest @ .., last] => format!(
                ", {} and {} {}",
                rest.iter()
                    .map(|(t, n)| format!("{n} {t}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                last.1,
                last.0
            ),
        };
        format!(
            "Run {} {} first{split}. They could add about {} to the decision, against their cost of {}.",
            self.samples,
            self.test.plural(),
            money(self.value),
            money(self.cost)
        )
    }
}

/// The plan: each test at its best sample count, and what perfect knowledge
/// of the ore would be worth.
#[derive(Debug, Clone)]
pub struct Plan {
    pub rows: Vec<Row>,
    pub evpi: f64,
    /// Step 4's route in each future, on that future's own ore: step 5's NPVs.
    pub route_npvs: Vec<f64>,
    /// The action with the highest mean value over the futures: a route, or
    /// None to walk away. Only H16's scorer reads it.
    #[cfg_attr(not(test), expect(dead_code))]
    pub choice: Option<route::RouteKey>,
}

impl Plan {
    /// The test with the highest net value, if any pays for itself.
    pub fn best(&self) -> Option<&Row> {
        self.rows
            .iter()
            .filter(|r| r.net() > 0.0)
            .max_by(|a, b| a.net().total_cmp(&b.net()))
    }
}

/// What is known of one ore unknown.
#[derive(Debug, Clone, Copy)]
struct Unknown {
    mean: f64,
    /// Spread of the mean.
    se: f64,
    /// Spread between samples.
    between: f64,
}

/// An unknown from its measured rows, or from its assumed value, its
/// spread `sd` and the spread `between` samples.
fn unknown(xs: &[f64], assumed: f64, sd: f64, between: f64) -> Unknown {
    let n = xs.len() as f64;
    if xs.is_empty() {
        return Unknown {
            mean: assumed,
            se: sd,
            between,
        };
    }
    let mean = xs.iter().sum::<f64>() / n;
    let between = if xs.len() >= 2 {
        (xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
    } else {
        between
    };
    Unknown {
        mean,
        se: between / n.sqrt(),
        between,
    }
}

/// What `n` samples would show in each run: the truth plus sampling noise.
fn signal(truth: &[f64], between: f64, n: usize, stage: &str) -> Vec<f64> {
    truth
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let mut rng = Realisation {
                index: i as u32,
                seed: crate::exploration::SEED,
            }
            .stream(stage);
            x + between / (n as f64).sqrt() * rng.next_normal()
        })
        .collect()
}

/// The worth of seeing `signal` before choosing an action of `values`.
fn worth(values: &[Vec<f64>], signal: &[f64]) -> f64 {
    voi::evsi(values, signal).map_or(0.0, |e| e.value.max(0.0))
}

/// Each ore type's share of the assay metres at or above `cutoff`, from the
/// `domain` column of `assays` (OX, TR, FR). Empty without that column.
pub(crate) fn ore_types(p: &Project, cutoff: f64) -> Vec<(&'static str, f64)> {
    let Some(t) = p.table("assays") else {
        return Vec::new();
    };
    let (Some(f), Some(to), Some(au), Some(d)) =
        (t.col("from"), t.col("to"), t.col("au_ppm"), t.col("domain"))
    else {
        return Vec::new();
    };
    let num = |r: &[String], c: usize| r.get(c).and_then(|x| crate::store::num(x));
    let mut m = [0.0; 3];
    for r in &t.rows {
        let (Some(a), Some(b), Some(g)) = (num(r, f), num(r, to), num(r, au)) else {
            continue;
        };
        let k = match r.get(d).map(|x| x.trim().to_ascii_uppercase()) {
            Some(x) if x == "OX" => 0,
            Some(x) if x == "TR" => 1,
            Some(x) if x == "FR" => 2,
            _ => continue,
        };
        if g >= cutoff {
            m[k] += (b - a).max(0.0);
        }
    }
    let total: f64 = m.iter().sum();
    ["oxide", "transition", "fresh"]
        .into_iter()
        .zip(m)
        .filter(|(_, x)| *x > 0.0)
        .map(|(n, x)| (n, x / total))
        .collect()
}

/// `n` samples split by ore share, at least 2 in each type
/// (representative sampling, *Minerals* 8(5):193).
fn split(n: usize, types: &[(&'static str, f64)]) -> Vec<(&'static str, usize)> {
    types
        .iter()
        .map(|(t, s)| (*t, ((s * n as f64).round() as usize).max(2)))
        .collect()
}

/// The plan for the route step 4 picks on these route settings, or None
/// when there is no route or nothing to value yet.
pub fn plan(p: &Project, rs: &route_page::Settings) -> Option<Plan> {
    if p.drilling().holes.len() < journey::MIN_HOLES {
        return None;
    }
    let (chosen, gs) = journey::valued_route_with(p, rs.clone());
    let chosen = chosen?;
    let o = processing::run(p, &gs).ok()?;
    plan_on(p, rs, &gs, &chosen.route, &o)
}

/// [`plan`] on an outcome already run for `chosen` with settings `gs`.
pub(crate) fn plan_on(
    p: &Project,
    rs: &route_page::Settings,
    gs: &processing::Settings,
    chosen: &route::Route,
    o: &Outcome,
) -> Option<Plan> {
    let rows = journey::ore_test_rows(p);
    let means = journey::routes_with(p, rs.clone()).1;
    let ore = journey::measured_ore(&rs.ore, means.as_ref());
    let base_sulph = means.as_ref().map_or(ore.sulphide_hosted, |m: &MeanTests| {
        m.diag.apply(&ore).sulphide_hosted
    });
    let shares: Vec<f64> = rows
        .iter()
        .map(|r| {
            let d = r.diag.normalised();
            d.sulphide + d.carbonate
        })
        .collect();
    let grgs: Vec<f64> = rows
        .iter()
        .filter_map(|r| r.grg)
        .map(|g| g / 100.0)
        .collect();
    let pris: Vec<f64> = rows.iter().filter_map(|r| r.pri).collect();
    let unknowns = [
        unknown(&shares, base_sulph, sulphide_sd(), SHARE_SD),
        unknown(&grgs, ore.grg, SHARE_SD, SHARE_SD),
        unknown(
            &pris,
            ore.pri,
            PRI_SD * ore.pri.max(0.05),
            PRI_SD * ore.pri.max(0.05),
        ),
    ];
    let n = o.futures.len();
    // Each future's true ore: sulphide share, GRG, PRI.
    let truth: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            let mut rng = Realisation {
                index: i as u32,
                seed: crate::exploration::SEED,
            }
            .stream("E43 ore");
            let mut x = unknowns.map(|u| u.mean + u.se * rng.next_normal());
            x[0] = x[0].clamp(0.0, 1.0);
            x[1] = x[1].clamp(0.0, 1.0);
            x[2] = x[2].max(0.0);
            x
        })
        .collect();
    // Each future's route verdicts on its own ore.
    let verdicts: Vec<Vec<route::Verdict>> = truth
        .iter()
        .map(|x| {
            let o2 = route::OreProfile {
                sulphide_hosted: x[0],
                grg: x[1],
                pri: x[2],
                ..ore
            };
            // The measured deportment, scaled so its refractory share is this future's.
            let diag = means.as_ref().map(|m| {
                let d = m.diag.normalised();
                let (r, f) = (
                    d.sulphide + d.carbonate,
                    d.direct + d.preg_robbed + d.locked,
                );
                let (kr, kf) = (x[0] / r.max(1e-9), (1.0 - x[0]) / f.max(1e-9));
                route::Diagnostic {
                    direct: d.direct * kf,
                    preg_robbed: d.preg_robbed * kf,
                    locked: d.locked * kf,
                    sulphide: d.sulphide * kr,
                    carbonate: d.carbonate * kr,
                }
            });
            route::select_measured(&o2, diag.as_ref(), rs.price, rs.social)
        })
        .collect();
    // Routes some future allows: the static screens (no cyanide, heap on
    // fresh ore) shut a route out of every future.
    let live: Vec<route::Route> = route::ROUTES
        .iter()
        .filter(|r| {
            verdicts.iter().any(|vs| {
                vs.iter()
                    .any(|v| v.route.key == r.key && v.excluded.is_none())
            })
        })
        .copied()
        .collect();
    if live.is_empty() {
        return None;
    }
    let priced: Vec<processing::Settings> = live
        .iter()
        .map(|r| {
            let mut s = gs.clone();
            journey::reprice(&mut s, chosen, r);
            s
        })
        .collect();
    let values: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row: Vec<f64> = live
                .iter()
                .zip(&priced)
                .map(|(r, s)| {
                    let rec = verdicts[i]
                        .iter()
                        .find(|v| v.route.key == r.key)
                        .map_or(0.0, |v| v.recovery);
                    processing::future_npv(s, o.futures[i], rec, o.opex_t + s.opex_t - gs.opex_t)
                })
                .collect();
            row.push(0.0);
            row
        })
        .collect();
    let types = ore_types(p, gs.cutoff);
    let rows = Test::ALL
        .iter()
        .enumerate()
        .map(|(k, &test)| {
            let truth_k: Vec<f64> = truth.iter().map(|x| x[k]).collect();
            let cost_each = rs.test_cost[k];
            let curve: Vec<(usize, Vec<(&'static str, usize)>, f64)> = SAMPLES
                .iter()
                .map(|&s| {
                    let sp = split(s, &types);
                    let total = if sp.is_empty() {
                        s
                    } else {
                        sp.iter().map(|x| x.1).sum()
                    };
                    let v = worth(
                        &values,
                        &signal(&truth_k, unknowns[k].between, total, test.key()),
                    );
                    (total, sp, v)
                })
                .collect();
            let (samples, sp, value) = curve
                .iter()
                .max_by(|a, b| {
                    (a.2 - a.0 as f64 * cost_each).total_cmp(&(b.2 - b.0 as f64 * cost_each))
                })
                .cloned()
                .expect("SAMPLES is not empty");
            Row {
                test,
                samples,
                split: sp,
                cost: samples as f64 * cost_each,
                value,
                curve: curve.iter().map(|c| (c.0, c.2)).collect(),
            }
        })
        .collect();
    let mean = |a: usize| values.iter().map(|v| v[a]).sum::<f64>() / n.max(1) as f64;
    let choice = (0..=live.len())
        .max_by(|&a, &b| mean(a).total_cmp(&mean(b)))
        .and_then(|a| live.get(a).map(|r| r.key));
    Some(Plan {
        rows,
        choice,
        evpi: voi::evpi(&values),
        route_npvs: (0..n)
            .map(|i| {
                let rec = verdicts[i]
                    .iter()
                    .find(|v| v.route.key == chosen.key)
                    .map_or(0.0, |v| v.recovery);
                processing::future_npv(gs, o.futures[i], rec, o.opex_t)
            })
            .collect(),
    })
}

/// The plan as a table: one row for each test, the best one marked.
pub fn table(plan: &Plan) -> maud::Markup {
    let best = plan.best().map(|r| r.test);
    maud::html! {
        table.t {
            thead { tr { th { "Test" } th { "Measures" } th.n { "Samples" } th.n { "Cost" } th.n { "Value" } th.n { "Net" } } }
            tbody {
                @for r in &plan.rows {
                    tr {
                        td { b { (r.test.name()) } @if best == Some(r.test) { " " span.pill.pass { "first" } } }
                        td.small.wrap { (r.test.measures()) }
                        td.n { (r.samples) @if r.split.len() > 1 { div.small.muted { (r.split.iter().map(|(t, n)| format!("{n} {t}")).collect::<Vec<_>>().join(", ")) } } }
                        td.n { (money(r.cost)) }
                        td.n { (money(r.value)) div.small.muted title="Value at each sample count weighed" { (r.curve.iter().map(|(n, v)| format!("{n}: {}", money(*v))).collect::<Vec<_>>().join(" · ")) } }
                        td.n { span class={"pill " (if r.net() > 0.0 { "pass" } else { "fail" })} { (money(r.net())) } }
                    }
                }
                tr { td { b { "Bond work index" } } td.small.wrap { "grinding energy, for the plant design" } td.n { "2 a type" } td.n { "—" } td.n.small.muted { "not valued" } td {} }
            }
        }
        p.small.muted {
            "Value: what the test's result is worth to the build, route or walk-away choice (" (ENGINE) ", E7 regression on step 5's futures). Knowing the ore exactly would be worth at most " (money(plan.evpi)) ". "
            "Samples split by each ore type's share of the assay metres above the cut-off, with at least 2 in each. "
            "The Bond work index is not valued: the operating cost is one figure a tonne, so grinding energy does not move it. "
            "Screening only. On the sample districts the leaches it asks for made the plant choice right in 73 of 87, against 36 untested, but on average they were worth 3 times its forecast, so its values run low ("
            a href="/engines/test-work" { "proof H16" } ")."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn settings(p: &Project, kv: &[(&str, &str)]) -> route_page::Settings {
        let q: HashMap<String, String> = kv
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        route_page::Settings::for_project(p, &q)
    }

    #[test]
    fn one_linear_unknown_matches_the_closed_form() {
        let (mu0, sd0, noise) = (2.0, 5.0, 4.0);
        let n = 20_000;
        let theta: Vec<f64> = (0..n)
            .map(|i| {
                let mut r = Realisation { index: i, seed: 1 }.stream("theta");
                mu0 + sd0 * r.next_normal()
            })
            .collect();
        let values: Vec<Vec<f64>> = theta.iter().map(|t| vec![*t, 0.0]).collect();
        let got = worth(&values, &signal(&theta, noise, 1, "noise"));
        let want = voi::normal_two_action(mu0, sd0, noise).1;
        assert!((got - want).abs() < 0.05 * want, "{got} vs {want}");
    }

    #[test]
    fn the_planner_reprices_step_5_exactly_on_its_own_route() {
        let p = Project::demo();
        let rs = settings(&p, &[]);
        let (v, gs) = journey::valued_route_with(&p, rs);
        let v = v.expect("a route");
        let o = processing::run(&p, &gs).expect("runs");
        for i in [0, 7, 99] {
            let got = processing::future_npv(&gs, o.futures[i], v.recovery, o.opex_t);
            assert!(
                (got - o.npvs[i]).abs() < 1e-6 * o.npvs[i].abs().max(1.0),
                "{got} vs {}",
                o.npvs[i]
            );
        }
    }

    #[test]
    fn an_untested_sulphide_share_is_as_uncertain_as_the_four_pahang_mines() {
        // H16: ±15 points made the leaches look 125 times less worth than they were.
        let u = unknown(&[], 0.3, sulphide_sd(), SHARE_SD);
        assert!((u.se - 0.33).abs() < 0.01, "{u:?}");
        // One lab composite still scatters as before.
        assert_eq!(u.between, SHARE_SD);
        // One row sets the mean, but not how much composites scatter.
        let one = unknown(&[0.6], 0.3, sulphide_sd(), SHARE_SD);
        assert_eq!((one.mean, one.between, one.se), (0.6, SHARE_SD, SHARE_SD));
        // Once tested, the rows set both.
        let t = unknown(&[0.2, 0.4], 0.3, sulphide_sd(), SHARE_SD);
        assert!(
            (t.mean - 0.3).abs() < 1e-12 && (t.se - 0.1).abs() < 1e-12,
            "{t:?}"
        );
    }

    #[test]
    fn the_choice_is_the_route_or_walk_away_with_the_best_mean() {
        let p = Project::demo();
        let rs = settings(&p, &[]);
        let chosen = plan(&p, &rs).expect("a plan").choice;
        // The sample makes money on average, so the deck builds step 4's route.
        let (v, _) = journey::valued_route_with(&p, rs);
        assert_eq!(chosen, Some(v.expect("a route").route.key));
        // At a price where nothing pays, it walks away.
        let mut q = Project::demo();
        q.save_settings("gold", &[("price".to_string(), "1500".to_string())].into());
        let poor = settings(&q, &[("price", "1500")]);
        assert_eq!(plan(&q, &poor).expect("a plan").choice, None);
    }

    #[test]
    fn another_route_is_priced_as_if_step_4_had_picked_it() {
        // The planner moves the chosen plant's costs to each other route; that
        // must land where pricing that route from the start lands.
        let p = Project::demo();
        let (g, gs) = journey::valued_route_with(&p, settings(&p, &[]));
        let (f, fs) =
            journey::valued_route_with(&p, settings(&p, &[("nocn", "on"), ("sulph", "80")]));
        let (g, f) = (g.expect("a route").route, f.expect("a route").route);
        assert_ne!(g.key, f.key);
        let mut moved = gs.clone();
        journey::reprice(&mut moved, &g, &f);
        for (a, b) in [
            (moved.payable, fs.payable),
            (moved.opex_t, fs.opex_t),
            (moved.capex_m, fs.capex_m),
        ] {
            assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} vs {b}");
        }
    }

    #[test]
    fn more_samples_are_never_worth_less_nor_more_than_knowing() {
        let p = Project::demo();
        let plan = plan(&p, &settings(&p, &[])).expect("a plan");
        for r in &plan.rows {
            for w in r.curve.windows(2) {
                assert!(
                    w[1].1 >= w[0].1 - 0.02 * plan.evpi,
                    "{:?}: {:?}",
                    r.test,
                    r.curve
                );
            }
            assert!(
                r.value <= plan.evpi * 1.02,
                "{:?} {} > {}",
                r.test,
                r.value,
                plan.evpi
            );
        }
        // Gravity gold varies a lot between samples, so 20 samples beat 4 by far.
        let g = &plan.rows[1].curve;
        assert!(g[3].1 > 1.4 * g[0].1, "{g:?}");
    }

    #[test]
    fn with_no_cyanide_gravity_gold_is_not_worth_testing() {
        // Only flotation is left on sulphide ore, and its recovery does not read GRG.
        let p = Project::demo();
        let plan = plan(&p, &settings(&p, &[("nocn", "on"), ("sulph", "80")])).expect("a plan");
        let grg = &plan.rows[1];
        assert_eq!(grg.test, Test::Grg);
        let diag = &plan.rows[0];
        assert!(
            grg.value < 0.05 * diag.value.max(1.0),
            "GRG {} against diagnostic {}",
            grg.value,
            diag.value
        );
    }

    #[test]
    fn many_tight_ore_tests_make_the_leach_worth_less() {
        let mut p = Project::demo();
        let rs = settings(&p, &[]);
        let before = plan(&p, &rs).expect("a plan").rows[0].value;
        let mut csv = String::from("sample_id,direct,preg_robbed,carbonate,sulphide,locked,grg\n");
        for i in 0..30 {
            csv.push_str(&format!("T{i},{},4,3,{},3,25\n", 70 + i % 3, 20 - i % 3));
        }
        crate::data::import(&mut p, "ore_tests", "replace", &csv).unwrap();
        let after = plan(&p, &rs).expect("a plan").rows[0].value;
        assert!(after < 0.5 * before, "{after} against {before}");
    }

    #[test]
    fn samples_split_by_ore_share_with_two_in_each() {
        let t = [("oxide", 0.3), ("transition", 0.05), ("fresh", 0.65)];
        assert_eq!(
            split(10, &t),
            vec![("oxide", 3), ("transition", 2), ("fresh", 7)]
        );
        assert!(split(10, &[]).is_empty());
    }

    #[test]
    fn the_sentence_names_the_count_the_split_and_the_money() {
        let r = Row {
            test: Test::Diagnostic,
            samples: 10,
            split: vec![("oxide", 4), ("fresh", 6)],
            cost: 15_000.0,
            value: 3.1e6,
            curve: Vec::new(),
        };
        assert_eq!(
            r.sentence(),
            "Run 10 diagnostic leaches first, 4 oxide and 6 fresh. They could add about US$3.1m to the decision, against their cost of US$15k."
        );
    }
}
