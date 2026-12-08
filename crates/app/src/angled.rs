//! H15: the deck's infill holes angled across the vein (`infill::aimed`)
//! against the same columns drilled vertical, on the sample districts.

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::{of, pct};
use crate::layout::badge;

pub const PREREGISTRATION: &str = include_str!("../fixtures/angled/preregistration.json");
pub const FROZEN_HASH: &str = "42d5a60c8edd628c";
pub const RESULT: &str = include_str!("../fixtures/angled/result.json");

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H15 result parses")
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let band = |v: &Value| {
        let pc = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), pc("lo"), pc("hi"))
    };
    let num = |v: &Value, d: usize| format!("{:.*}", d, v.as_f64().unwrap_or(0.0));
    html! {
        h1 { "Infill holes across the vein: do they stop the harm " (badge("synthetic")) }
        p.lede { "H13 found the deck's five infill holes made the gold estimate worse. They were vertical, and a vertical hole slides down a dipping vein. H15 drills the same five spots angled across the vein, against the same spots drilled vertical, five angled holes at random spots, and no new holes. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold in the model" }
            table.t { tbody {
                tr { td { "Median error of the gold estimate (P50 against the truth): no new holes" } td.n { (pct(&r["error_none"])) } }
                tr { td { "… after the deck's five holes, angled across the vein" } td.n { b { (pct(&r["error_deck"])) } } }
                tr { td { "… after the same five spots drilled vertical" } td.n { (pct(&r["error_vertical"])) } }
                tr { td { "… after five angled holes at random spots" } td.n { (pct(&r["error_random"])) } }
                tr { td { "Districts where the angled holes beat no new holes" } td.n { (band(&r["deck_beats_none"])) } }
                tr { td { "… beat the vertical holes" } td.n { b { (band(&r["deck_beats_vertical"])) } } }
                tr { td { "… beat random angled holes" } td.n { (band(&r["deck_beats_random"])) } }
                tr { td { "Median P50 ÷ true gold after the holes: angled, vertical" } td.n { (num(&r["bias_deck"], 2)) ", " (num(&r["bias_vertical"], 2)) } }
                tr { td { "Median hole length: angled, vertical" } td.n { (num(&r["hole_m_deck"], 0)) " m, " (num(&r["hole_m_vertical"], 0)) " m" } }
                tr { td { "Inferred gold turned Indicated or Measured: forecast, after drilling" } td.n { (pct(&r["upgrade_predicted"])) ", " (pct(&r["upgrade_drilled"])) } }
                tr { td { "Passes the pre-registered mark" } td.n { b { (if r["passes"].as_bool() == Some(true) { "yes" } else { "no" }) } } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["aim", "pass_mark", "holes", "estimator", "seen_before_freeze"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
                @for k in ["deck", "vertical", "random"] {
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

/// H15 (`fixtures/angled/preregistration.json`). It runs only from the slow
/// test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::exploration::{block_at, where_next};
    use crate::infill::score::{assayed, err, p50, random_columns, CUTOFF, DENSITY};
    use crate::infill::{aimed, collar_height, drill, upgraded, vertical, with, Site, N};
    use crate::project::{build_model, build_model_with, HoleData, Method};
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::economics::percentile;
    use serde_json::json;

    pub struct Row {
        pub used: bool,
        /// |P50 - truth| / truth: none, deck (angled), vertical, random (angled).
        pub err: [f64; 4],
        /// P50 / truth after the deck's holes: angled, vertical.
        pub bias: [f64; 2],
        /// Mean hole length, m: angled, vertical.
        pub hole_m: [f64; 2],
        /// Upgrade: forecast, drilled.
        pub up: [f64; 2],
    }

    pub fn score(seed: u64) -> Row {
        let (p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        let dr = p.drilling();
        let mut row = Row {
            used: false,
            err: [0.0; 4],
            bias: [0.0; 2],
            hole_m: [0.0; 2],
            up: [0.0; 2],
        };
        let kriged = build_model(&dr, Method::Kriging);
        if dr.holes.len() < 3
            || crate::sample::score::true_metal(&d, &kriged, CUTOFF, DENSITY) <= 0.0
        {
            return row;
        }
        row.used = true;
        let m = p.model();
        let surface = collar_height(&dr);
        let spots = where_next(&m, CUTOFF, DENSITY, N);
        let deck: Vec<Site> = spots
            .iter()
            .map(|s| aimed(&m, s.x, s.y, &surface, s.p))
            .collect();
        let upright: Vec<Site> = spots
            .iter()
            .map(|s| vertical(&m, s.x, s.y, surface(s.x, s.y), s.p))
            .collect();
        let mut q = crate::sample::stream(&d, 10);
        let random: Vec<Site> = random_columns(&m, &mut q)
            .into_iter()
            .map(|(x, y)| aimed(&m, x, y, &surface, 0.0))
            .collect();
        let after = |sites: &[Site]| {
            let mut r = crate::sample::stream(&d, 9);
            build_model(&with(&dr, assayed(&d, sites, &mut r)), Method::Vein)
        };
        let (a, v, r) = (after(&deck), after(&upright), after(&random));
        let truth = |m| crate::sample::score::true_metal(&d, m, CUTOFF, DENSITY);
        row.err = [err(&d, &m), err(&d, &a), err(&d, &v), err(&d, &r)];
        row.bias = [p50(&a) / truth(&a), p50(&v) / truth(&v)];
        let mean = |s: &[Site]| s.iter().map(|s| s.length).sum::<f64>() / s.len().max(1) as f64;
        row.hole_m = [mean(&deck), mean(&upright)];
        let rules = crate::choose_page::rules(&Default::default());
        let predicted: Vec<HoleData> = deck
            .iter()
            .enumerate()
            .map(|(k, s)| drill(&format!("N{}", k + 1), s, |x, y, z| block_at(&m, x, y, z)))
            .collect();
        let guess = build_model_with(&with(&dr, predicted), Method::Kriging, Some(m.variogram));
        row.up = [
            upgraded(&m, &guess, CUTOFF, &rules),
            upgraded(&m, &a, CUTOFF, &rules),
        ];
        row
    }

    fn median(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            0.0
        } else {
            round(percentile(&v, 0.5), 3)
        }
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let used: Vec<&Row> = rows.iter().filter(|r| r.used).collect();
        let n = used.len();
        let col = |f: &dyn Fn(&Row) -> f64| median(used.iter().map(|r| f(r)).collect());
        let beats = |k: usize| band(used.iter().filter(|r| r.err[1] < r.err[k]).count(), n);
        let (none, deck, upright) = (col(&|r| r.err[0]), col(&|r| r.err[1]), col(&|r| r.err[2]));
        json!({
            "districts": rows.len(),
            "used": n,
            "error_none": none,
            "error_deck": deck,
            "error_vertical": upright,
            "error_random": col(&|r| r.err[3]),
            "deck_beats_none": beats(0),
            "deck_beats_vertical": beats(2),
            "deck_beats_random": beats(3),
            "bias_deck": col(&|r| r.bias[0]),
            "bias_vertical": col(&|r| r.bias[1]),
            "hole_m_deck": col(&|r| r.hole_m[0]),
            "hole_m_vertical": col(&|r| r.hole_m[1]),
            "upgrade_predicted": col(&|r| r.up[0]),
            "upgrade_drilled": col(&|r| r.up[1]),
            "upgrade_gap": col(&|r| (r.up[0] - r.up[1]).abs()),
            "passes": deck <= none && deck < upright,
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_pass_mark_follows_the_preregistration() {
        let row = |none: f64, deck: f64, upright: f64| Row {
            used: true,
            err: [none, deck, upright, 0.2],
            bias: [1.0, 1.2],
            hole_m: [150.0, 120.0],
            up: [0.2, 0.25],
        };
        let r = result_json(&[row(0.10, 0.09, 0.15)]);
        assert_eq!(r["passes"], true);
        assert_eq!(r["upgrade_gap"], 0.05);
        assert_eq!(r["deck_beats_vertical"]["k"], 1);
        assert_eq!(
            result_json(&[row(0.10, 0.11, 0.15)])["passes"],
            false,
            "worse than none"
        );
        assert_eq!(
            result_json(&[row(0.10, 0.09, 0.09)])["passes"],
            false,
            "no better than vertical"
        );
        let tie = result_json(&[row(0.10, 0.10, 0.15)]);
        assert_eq!(tie["passes"], true, "no larger is enough");
        assert_eq!(tie["deck_beats_none"]["k"], 0, "a tie is not a win");
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_angled`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept. Districts
    /// run on all cores; each is scored alone, so the order does not matter.
    #[test]
    #[ignore]
    fn the_saved_angled_result_is_what_the_run_gives() {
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
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/angled/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
