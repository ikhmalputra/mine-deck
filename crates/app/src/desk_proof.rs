//! H17: the desk study (J2) scored on the sample districts' hidden shoots.

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::of;
use crate::layout::badge;

pub const PREREGISTRATION: &str = include_str!("../fixtures/desk/preregistration.json");
pub const FROZEN_HASH: &str = "dd83b602c36b3772";
pub const RESULT: &str = include_str!("../fixtures/desk/result.json");

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H17 result parses")
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let pc = |v: &Value| format!("{:.0}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let range = |v: &Value| format!("{} ({} to {})", pc(&v["mean"]), pc(&v["lo"]), pc(&v["hi"]));
    let band = |v: &Value| format!("{} ({}–{})", of(v), pc(&v["lo"]), pc(&v["hi"]));
    html! {
        h1 { "The desk study: does the map point at the gold " (badge("synthetic")) }
        p.lede { "Before any soil, the Discovery page ranks the licence on the shears, the rock and the magnetics, and sends the first soil lines to the top 30%. H17 checks how much of each sample district's hidden gold that area holds. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold" }
            table.t { tbody {
                tr { td { "Share of the gold ground inside the desk area (mean, 90% band)" } td.n { b { (range(&r["capture"])) } } }
                tr { td { "… by a random 30% of the licence" } td.n { "30%" } }
                tr { td { "… with the magnetics left out" } td.n { (range(&r["capture_no_mag"])) } }
                tr { td { "Districts where the area holds at least half the gold ground" } td.n { (band(&r["half"])) } }
                tr { td { "… none of it" } td.n { (band(&r["none"])) } }
                tr { td { "Soil samples: the desk area, the whole licence (mean)" } td.n { (format!("{:.0}, {:.0}", r["samples"].as_f64().unwrap_or(0.0), r["all"].as_f64().unwrap_or(0.0))) } }
                tr { td { "Districts with no gold, where the soil still has to go to find that out" } td.n { (r["barren"]) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["used", "desk", "gold", "chance", "pass_mark", "seen_before_freeze"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
        }
    }
}

/// H17 (`fixtures/desk/preregistration.json`). It runs only from the slow
/// test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use std::collections::HashMap;

    use crate::discovery::{desk, Settings, GRID};
    use crate::sample::score::{band, round, HIT_M, SEEDS};
    use mine_deck_engines::economics::percentile;
    use mine_deck_platform::SplitMix64;
    use serde_json::json;

    #[derive(Debug, Default, Clone, PartialEq)]
    pub struct Row {
        pub gold: bool,
        /// Share of footprint cells in the area: default weights, no magnetics.
        /// `None` when the district has no footprint cell on open ground.
        pub capture: Option<[f64; 2]>,
        pub samples: usize,
        pub all: usize,
    }

    pub fn score(seed: u64) -> Row {
        let (p, _) = crate::sample::project(seed);
        let d = p.district.as_ref().expect("a district");
        let gold: Vec<usize> = (0..GRID.len())
            .filter(|&c| {
                let (x, y) = GRID.centre(c);
                !d.in_reserve(x, y)
                    && d.shoots
                        .iter()
                        .any(|s| d.footprint_distance(s, x, y) <= HIT_M)
            })
            .collect();
        let s = Settings::from(&HashMap::new());
        let mut no_mag = Settings::from(&HashMap::new());
        no_mag.weights[4] = 0.0;
        let a = desk(&p, &s).expect("a map");
        let b = desk(&p, &no_mag).expect("a map");
        let share =
            |area: &[bool]| gold.iter().filter(|&&c| area[c]).count() as f64 / gold.len() as f64;
        Row {
            gold: d.holds_gold(),
            capture: (d.holds_gold() && !gold.is_empty()).then(|| [share(&a.area), share(&b.area)]),
            samples: a.samples,
            all: a.all,
        }
    }

    fn mean(xs: &[f64]) -> f64 {
        xs.iter().sum::<f64>() / xs.len().max(1) as f64
    }

    /// The mean and its 90% bootstrap band (2,000 resamples, seed 17).
    fn boot(xs: &[f64]) -> Value {
        let n = xs.len();
        if n == 0 {
            return Value::Null;
        }
        let mut r = SplitMix64::new(17);
        let mut ms: Vec<f64> = (0..2000)
            .map(|_| {
                (0..n)
                    .map(|_| xs[(r.next_u64() % n as u64) as usize])
                    .sum::<f64>()
                    / n as f64
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        json!({ "mean": round(mean(xs), 3), "lo": round(percentile(&ms, 0.05), 3), "hi": round(percentile(&ms, 0.95), 3) })
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let caps: Vec<[f64; 2]> = rows.iter().filter_map(|r| r.capture).collect();
        let n = caps.len();
        let col = |k: usize| caps.iter().map(|c| c[k]).collect::<Vec<f64>>();
        let count = |f: &dyn Fn(f64) -> bool| caps.iter().filter(|c| f(c[0])).count();
        let all =
            |f: &dyn Fn(&Row) -> usize| mean(&rows.iter().map(|r| f(r) as f64).collect::<Vec<_>>());
        json!({
            "districts": rows.len(),
            "used": n,
            "capture": boot(&col(0)),
            "capture_no_mag": boot(&col(1)),
            "half": band(count(&|c| c >= 0.5), n),
            "none": band(count(&|c| c == 0.0), n),
            "samples": all(&|r| r.samples).round(),
            "all": all(&|r| r.all).round(),
            "barren": rows.iter().filter(|r| !r.gold).count(),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_report_follows_the_preregistration() {
        let row = |c: Option<[f64; 2]>| Row {
            gold: c.is_some(),
            capture: c,
            samples: 400,
            all: 1500,
        };
        let r = result_json(&[
            row(Some([0.8, 0.6])),
            row(Some([0.0, 0.2])),
            row(Some([0.5, 0.5])),
            row(None),
        ]);
        assert_eq!(r["used"], 3);
        assert_eq!(r["capture"]["mean"], 0.433);
        assert_eq!(r["capture_no_mag"]["mean"], 0.433);
        assert_eq!(r["half"]["k"], 2);
        assert_eq!(r["none"]["k"], 1);
        assert_eq!(
            (r["samples"].as_f64(), r["all"].as_f64()),
            (Some(400.0), Some(1500.0))
        );
        assert_eq!(r["barren"], 1);
        let b = &r["capture"];
        assert!(b["lo"].as_f64() <= b["mean"].as_f64() && b["mean"].as_f64() <= b["hi"].as_f64());
    }

    #[test]
    fn a_barren_district_is_not_scored_and_a_gold_one_is() {
        let barren = SEEDS
            .clone()
            .find(|&s| !mine_deck_engines::district::District::new(s).holds_gold())
            .expect("a barren district");
        let r = score(barren);
        assert!(!r.gold && r.capture.is_none() && r.samples > 0);
        let g = score(2);
        let [c, m] = g.capture.expect("the sample district holds gold");
        assert!((0.0..=1.0).contains(&c) && (0.0..=1.0).contains(&m));
        assert!(g.samples < g.all);
    }

    #[test]
    fn the_page_shows_the_pinned_result() {
        let h = page().into_string();
        assert!(
            h.contains("90% (87% to 93%)") && h.contains("89 of 92") && h.contains("472, 1574"),
            "the pinned result"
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

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_desk`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_desk_result_is_what_the_run_gives() {
        let seeds: Vec<u64> = SEEDS.collect();
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let rows: Vec<Row> = std::thread::scope(|s| {
            let hs: Vec<_> = seeds
                .chunks(seeds.len().div_ceil(cores))
                .map(|c| s.spawn(move || c.iter().map(|&k| score(k)).collect::<Vec<_>>()))
                .collect();
            hs.into_iter()
                .flat_map(|h| h.join().expect("a district scores"))
                .collect()
        });
        let mut now = result_json(&rows);
        now["meaning"] = result().get("meaning").cloned().unwrap_or(Value::Null);
        let now = serde_json::to_string_pretty(&now).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/desk/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
