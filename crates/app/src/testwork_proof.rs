//! H16: the test-work planner (E43) scored on the sample districts' hidden
//! true ore (`District::metallurgy`).

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::of;
use crate::layout::badge;
use crate::processing::money;

pub const PREREGISTRATION: &str = include_str!("../fixtures/testwork/preregistration.json");
pub const FROZEN_HASH: &str = "a782c72b54dbfc50";
pub const RESULT: &str = include_str!("../fixtures/testwork/result.json");

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H16 result parses")
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let usd = |v: &Value| money(v.as_f64().unwrap_or(0.0));
    let range = |v: &Value| {
        format!(
            "{} ({} to {})",
            usd(&v["mean"]),
            usd(&v["lo"]),
            usd(&v["hi"])
        )
    };
    let band = |v: &Value| {
        let pc = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), pc("lo"), pc("hi"))
    };
    html! {
        h1 { "Lab tests: does the planner pick the right ones " (badge("synthetic")) }
        p.lede { "Step 4's planner says how many diagnostic leaches to run before choosing a plant, and what they are worth. H16 gives each sample district a hidden true ore, runs the leaches the planner asks for, and scores the plant choice against no tests and a fixed 3 leaches for each ore type. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold in the model" }
            table.t { tbody {
                tr { td { "Gain from the planner's leaches, after their cost (mean, 90% band)" } td.n { b { (range(&r["gain_deck"])) } } }
                tr { td { "… from 3 leaches for each ore type" } td.n { (range(&r["gain_rule"])) } }
                tr { td { "The planner's forecast of its leaches' worth, and what they gave (before cost)" } td.n { (usd(&r["forecast_deck"])) ", " (usd(&r["realised_deck"])) } }
                tr { td { "Districts where the plant choice is the true best: no tests" } td.n { (band(&r["right_none"])) } }
                tr { td { "… after the planner's leaches" } td.n { b { (band(&r["right_deck"])) } } }
                tr { td { "… after 3 leaches for each ore type" } td.n { (band(&r["right_rule"])) } }
                tr { td { "Districts where the planner says no leach pays; the fixed rule's gain there" } td.n { (r["no_pay"]) ", " (usd(&r["gain_rule_no_pay"])) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
            p.small.muted { "Run history: the first run forecast US$0.43m against the same US$53.8m, 125 times too low. The planner took an untested sulphide share to be within 15 points of its assumed 30%, but the four Pahang mines span 15% to 85%. It now takes their spread (a standard deviation of 33 points). The choices did not change: it already asked for the most leaches it weighs, 20, in most districts. This page shows the second run." }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["used", "lab", "choice", "pass_mark", "not_scored", "seen_before_freeze"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
                @for k in ["ore_types", "pri", "locked", "grg", "blend", "value", "best"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre["truth"][k])) } }
                }
                @for k in ["none", "deck", "rule"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre["arms"][k])) } }
                }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
        }
    }
}

/// H16 (`fixtures/testwork/preregistration.json`). It runs only from the
/// slow test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use std::collections::HashMap;

    use crate::infill::score::{CUTOFF, DENSITY};
    use crate::project::{build_model, Method, Project};
    use crate::route_page;
    use crate::sample::score::{band, round, SEEDS};
    use crate::store::Table;
    use crate::testwork::{ore_types, plan, Test};
    use mine_deck_engines::district::District;
    use mine_deck_engines::economics::percentile;
    use mine_deck_engines::route::{self, Diagnostic, OreProfile, RouteKey};
    use mine_deck_platform::SplitMix64;
    use serde_json::json;

    /// Leaches for each ore type in the rule arm.
    const RULE: usize = 3;

    #[derive(Debug, Default)]
    pub struct Row {
        pub used: bool,
        /// Gain over no tests, after test cost, US$: deck, rule.
        pub gain: [f64; 2],
        /// The planner's forecast of its leaches, US$ (0 when none pay).
        pub forecast: f64,
        /// The deck arm's gain before cost, US$.
        pub realised: f64,
        /// The action is the true best: none, deck, rule.
        pub right: [bool; 3],
        /// The planner's leach pays.
        pub pays: bool,
    }

    fn kind(ore_type: &str) -> usize {
        match ore_type {
            "oxide" => 0,
            "transition" => 1,
            _ => 2,
        }
    }

    /// `counts[k]` lab leaches of ore type k, as an `ore_tests` table.
    pub(crate) fn leaches(d: &District, counts: [usize; 3]) -> Table {
        let mut t = Table::new(
            "ore_tests",
            "H16 lab leaches",
            &[
                "sample_id",
                "direct",
                "preg_robbed",
                "carbonate",
                "sulphide",
                "locked",
            ],
        );
        for (k, &n) in counts.iter().enumerate() {
            let mut r = crate::sample::stream(d, 11 + k as u64);
            for j in 0..n {
                let l = d.leach(k, &mut r);
                let row = [l.direct, l.preg_robbed, l.carbonate, l.sulphide, l.locked];
                t.push(
                    std::iter::once(format!("DL{k}{j:02}"))
                        .chain(row.iter().map(|x| format!("{x:.3}")))
                        .collect(),
                );
            }
        }
        t
    }

    /// The plant's true ore: the ore types blended by their assay share.
    pub(crate) fn truth(d: &District, p: &Project, o: &OreProfile) -> (OreProfile, Diagnostic) {
        let types = ore_types(p, CUTOFF);
        let mut w = [0.0, 0.0, if types.is_empty() { 1.0 } else { 0.0 }];
        for (t, s) in &types {
            w[kind(t)] = *s;
        }
        let mut b = [0.0; 5];
        for (k, wk) in w.iter().enumerate() {
            let t = d.deportment(k);
            for (x, y) in
                b.iter_mut()
                    .zip([t.direct, t.preg_robbed, t.carbonate, t.sulphide, t.locked])
            {
                *x += wk * y;
            }
        }
        let diag = Diagnostic {
            direct: b[0],
            preg_robbed: b[1],
            carbonate: b[2],
            sulphide: b[3],
            locked: b[4],
        };
        let m = d.metallurgy;
        let ore = OreProfile {
            sulphide_hosted: diag.sulphide + diag.carbonate,
            pri: m.pri,
            grg: m.grg,
            ..*o
        };
        (ore, diag)
    }

    /// Each route's true value (mean NPV over the deck's futures, US$) and
    /// whether the true ore lets it through.
    fn values(
        p: &Project,
        rs: &route_page::Settings,
        ore: &OreProfile,
        diag: &Diagnostic,
    ) -> Vec<(RouteKey, f64, bool)> {
        let (chosen, gs) = crate::journey::valued_route_with(p, rs.clone());
        let (Some(chosen), Ok(o)) = (chosen, crate::processing::run(p, &gs)) else {
            return Vec::new();
        };
        let n = o.futures.len().max(1) as f64;
        route::select_measured(ore, Some(diag), rs.price, rs.social)
            .iter()
            .map(|v| {
                let mut s = gs.clone();
                crate::journey::reprice(&mut s, &chosen.route, &v.route);
                let opex = o.opex_t + s.opex_t - gs.opex_t;
                let mean = o
                    .futures
                    .iter()
                    .map(|f| crate::processing::future_npv(&s, *f, v.recovery, opex))
                    .sum::<f64>()
                    / n;
                (v.route.key, mean, v.excluded.is_none())
            })
            .collect()
    }

    pub fn score(seed: u64) -> Row {
        let mut row = Row::default();
        let (p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        let dr = p.drilling();
        if dr.holes.len() < 3
            || crate::sample::score::true_metal(
                &d,
                &build_model(&dr, Method::Kriging),
                CUTOFF,
                DENSITY,
            ) <= 0.0
        {
            return row;
        }
        let rs = route_page::Settings::for_project(&p, &HashMap::new());
        let Some(base) = plan(&p, &rs) else {
            return row;
        };
        row.used = true;
        let (ore, diag) = truth(&d, &p, &rs.ore);
        let vals = values(&p, &rs, &ore, &diag);
        let v = |a: Option<RouteKey>| {
            a.map_or(0.0, |k| vals.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1))
        };
        let best = vals
            .iter()
            .filter(|x| x.2)
            .map(|x| (Some(x.0), x.1))
            .chain([(None, 0.0)])
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .and_then(|x| x.0);
        let leach = base
            .rows
            .iter()
            .find(|r| r.test == Test::Diagnostic)
            .expect("a leach row");
        row.pays = leach.net() > 0.0;
        let mut deck = [0; 3];
        if row.pays {
            if leach.split.is_empty() {
                deck[2] = leach.samples;
            }
            for (t, n) in &leach.split {
                deck[kind(t)] += n;
            }
        }
        let types = ore_types(&p, CUTOFF);
        let mut rule = [0, 0, if types.is_empty() { RULE } else { 0 }];
        for (t, _) in &types {
            rule[kind(t)] = RULE;
        }
        let after = |counts: [usize; 3]| {
            if counts == [0; 3] {
                return base.choice;
            }
            let (mut q, _) = crate::sample::project(seed);
            q.tables.push(leaches(&d, counts));
            let rs = route_page::Settings::for_project(&q, &HashMap::new());
            plan(&q, &rs).and_then(|pl| pl.choice)
        };
        let cost = |c: [usize; 3]| c.iter().sum::<usize>() as f64 * rs.test_cost[0];
        let (a_deck, a_rule) = (after(deck), after(rule));
        let v0 = v(base.choice);
        row.realised = v(a_deck) - v0;
        row.gain = [row.realised - cost(deck), v(a_rule) - v0 - cost(rule)];
        row.forecast = if row.pays { leach.value } else { 0.0 };
        row.right = [base.choice == best, a_deck == best, a_rule == best];
        row
    }

    fn mean(xs: &[f64]) -> f64 {
        xs.iter().sum::<f64>() / xs.len().max(1) as f64
    }

    /// The mean and its 90% bootstrap band (2,000 resamples, seed 16), US$.
    fn boot(xs: &[f64]) -> Value {
        let n = xs.len();
        if n == 0 {
            return Value::Null;
        }
        let mut r = SplitMix64::new(16);
        let mut ms: Vec<f64> = (0..2000)
            .map(|_| {
                (0..n)
                    .map(|_| xs[(r.next_u64() % n as u64) as usize])
                    .sum::<f64>()
                    / n as f64
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        json!({ "mean": round(mean(xs), 0), "lo": round(percentile(&ms, 0.05), 0), "hi": round(percentile(&ms, 0.95), 0) })
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let used: Vec<&Row> = rows.iter().filter(|r| r.used).collect();
        let n = used.len();
        let col = |f: &dyn Fn(&Row) -> f64| used.iter().map(|r| f(r)).collect::<Vec<f64>>();
        let right = |k: usize| band(used.iter().filter(|r| r.right[k]).count(), n);
        let (forecast, realised) = (mean(&col(&|r| r.forecast)), mean(&col(&|r| r.realised)));
        let no_pay: Vec<f64> = used.iter().filter(|r| !r.pays).map(|r| r.gain[1]).collect();
        json!({
            "districts": rows.len(),
            "used": n,
            "gain_deck": boot(&col(&|r| r.gain[0])),
            "gain_rule": boot(&col(&|r| r.gain[1])),
            "forecast_deck": round(forecast, 0),
            "realised_deck": round(realised, 0),
            "forecast_ratio": if forecast > 0.0 { json!(round(realised / forecast, 2)) } else { Value::Null },
            "right_none": right(0),
            "right_deck": right(1),
            "right_rule": right(2),
            "no_pay": no_pay.len(),
            "gain_rule_no_pay": round(mean(&no_pay), 0),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_report_follows_the_preregistration() {
        let row = |gain: [f64; 2], pays: bool, right: [bool; 3]| Row {
            used: true,
            gain,
            forecast: if pays { 100.0 } else { 0.0 },
            realised: gain[0] + 10.0,
            right,
            pays,
        };
        let r = result_json(&[
            row([50.0, -30.0], true, [false, true, false]),
            row([0.0, -10.0], false, [true, true, true]),
            Row::default(),
        ]);
        assert_eq!(r["used"], 2);
        assert_eq!(r["gain_deck"]["mean"], 25.0);
        assert_eq!(r["forecast_deck"], 50.0);
        assert_eq!(r["realised_deck"], 35.0);
        assert_eq!(r["forecast_ratio"], 0.7);
        assert_eq!(r["right_none"]["k"], 1);
        assert_eq!(r["right_deck"]["k"], 2);
        assert_eq!(r["no_pay"], 1);
        assert_eq!(r["gain_rule_no_pay"], -10.0);
        let b = &r["gain_rule"];
        assert!(b["lo"].as_f64() <= b["mean"].as_f64() && b["mean"].as_f64() <= b["hi"].as_f64());
    }

    #[test]
    fn the_leaches_and_the_truth_come_from_the_district() {
        let (p, _) = crate::sample::project(2);
        let d = p.district.clone().expect("a district");
        let t = leaches(&d, [0, 2, 3]);
        assert_eq!(t.rows.len(), 5);
        // The n-th composite of a type is the same whatever else is run.
        assert_eq!(leaches(&d, [4, 2, 1]).rows[4], t.rows[0]);
        // Each type has its own lab noise: the first transition and fresh composites
        // miss their truths by different amounts.
        let miss = |k: usize, row: &Vec<String>| {
            let x = |c: usize| row[c].parse::<f64>().expect("a number") / 100.0;
            let t = d.deportment(k);
            x(3) + x(4) - t.carbonate - t.sulphide
        };
        let both = leaches(&d, [0, 1, 1]);
        assert!((miss(1, &both.rows[0]) - miss(2, &both.rows[1])).abs() > 1e-3);
        let rs = route_page::Settings::for_project(&p, &HashMap::new());
        let (ore, diag) = truth(&d, &p, &rs.ore);
        let r = |k| d.deportment(k).sulphide + d.deportment(k).carbonate;
        assert!(
            r(0) <= ore.sulphide_hosted && ore.sulphide_hosted <= r(2),
            "{ore:?}"
        );
        assert!(
            (diag.normalised().sulphide - diag.sulphide).abs() < 1e-9,
            "the blend sums to 1"
        );
        assert_eq!(
            (ore.grg, ore.pri, ore.grade),
            (d.metallurgy.grg, d.metallurgy.pri, rs.ore.grade)
        );
    }

    #[test]
    fn the_page_shows_each_sum_once() {
        let h = page().into_string();
        assert!(
            h.contains("73 of 87") && h.contains("US$17.2m"),
            "the pinned result"
        );
        assert!(
            !h.contains("US$US$") && !h.contains("US$−"),
            "one currency sign"
        );
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_testwork`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept. Districts
    /// run on all cores; each is scored alone, so the order does not matter.
    #[test]
    #[ignore]
    fn the_saved_testwork_result_is_what_the_run_gives() {
        let seeds: Vec<u64> = SEEDS.collect();
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let chunks: Vec<Vec<Row>> = std::thread::scope(|s| {
            let hs: Vec<_> = seeds
                .chunks(seeds.len().div_ceil(cores))
                .map(|c| s.spawn(move || c.iter().map(|&k| score(k)).collect::<Vec<_>>()))
                .collect();
            hs.into_iter()
                .map(|h| h.join().expect("a district scores"))
                .collect()
        });
        let rows: Vec<Row> = chunks.into_iter().flatten().collect();
        let mut now = result_json(&rows);
        now["meaning"] = result().get("meaning").cloned().unwrap_or(Value::Null);
        let now = serde_json::to_string_pretty(&now).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/testwork/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
