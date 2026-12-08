//! H14: the vein domain (E42, `project::Method::Vein`) scored against
//! kriging on the sample districts, before and after the deck's five holes.

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::{of, pct};
use crate::layout::badge;

pub const PREREGISTRATION: &str = include_str!("../fixtures/vein/preregistration.json");
pub const FROZEN_HASH: &str = "dfd9f72a977d7c43";
pub const RESULT: &str = include_str!("../fixtures/vein/result.json");

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H14 result parses")
}

/// The estimators, in the order the result lists them.
const ARMS: [(&str, &str); 3] = [
    ("kriging", "Kriging"),
    ("vein", "Vein domain"),
    ("vein_cap", "Vein domain with top-cut"),
];

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let band = |v: &Value| {
        let pc = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), pc("lo"), pc("hi"))
    };
    let yes = |v: &Value| {
        if v.as_bool() == Some(true) {
            "yes"
        } else {
            "no"
        }
    };
    html! {
        h1 { "The vein domain: does it make the ounces more accurate " (badge("synthetic")) }
        p.lede { "The deck can estimate the vein and the rock around it apart (E42). H14 compares that with plain kriging on each sample district, with no new holes and after the deck's five infill holes, with and without a top-cut. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold in the model" }
            table.t {
                thead { tr { th { "" } th.n { "Error, no new holes" } th.n { "Error after the deck's holes" } th.n { "P50 ÷ true gold" } } }
                tbody {
                    @for (k, label) in ARMS {
                        tr { td { (label) } td.n { (pct(&r[k]["error_none"])) } td.n { b { (pct(&r[k]["error_deck"])) } } td.n { (format!("{:.2}", r[k]["bias_none"].as_f64().unwrap_or(0.0))) } }
                    }
                }
            }
            table.t style="margin-top:8px" { tbody {
                tr { td { "Districts where the vein domain beats kriging: no new holes" } td.n { (band(&r["vein_beats_kriging_none"])) } }
                tr { td { "… after the deck's holes" } td.n { (band(&r["vein_beats_kriging_deck"])) } }
                tr { td { "Districts where the top-cut applied" } td.n { (r["capped"]) } }
                tr { td { "Passes the pre-registered mark" } td.n { b { (yes(&r["passes"])) } } }
                tr { td { "Top-cut kept by its rule" } td.n { (yes(&r["cap_kept"])) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
            p.small.muted { "After this result the owner made the vein domain the deck's default estimator; kriging stays as a choice. " a href="/engines/district" { "H8" } " records the change as its fourth run." }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for (k, _) in ARMS {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre["estimators"][k])) } }
                }
                @for k in ["pass_mark", "top_cut_rule", "truth"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
                tr { td { "deck" } td style="white-space:normal" { (text(&pre["arms"]["deck"])) } }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
        }
    }
}

/// H14 (`fixtures/vein/preregistration.json`). It runs only from the slow
/// test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::infill::score::vertical_sites;
    use crate::infill::score::{assayed, err, p50, CUTOFF, DENSITY};
    use crate::infill::{collar_height, with};
    use crate::project::{build, Method};
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::economics::percentile;
    use serde_json::json;

    pub struct Row {
        pub used: bool,
        /// By estimator (`ARMS`): error with no new holes, then after the deck's.
        pub err: [[f64; 2]; 3],
        /// By estimator: P50 / true gold with no new holes.
        pub bias: [f64; 3],
        /// The top-cut applied to the base model.
        pub capped: bool,
    }

    pub fn score(seed: u64) -> Row {
        let (p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        let dr = p.drilling();
        let mut row = Row {
            used: false,
            err: [[0.0; 2]; 3],
            bias: [0.0; 3],
            capped: false,
        };
        let base = build(&dr, Method::Kriging, None, false);
        if dr.holes.len() < 3 || crate::sample::score::true_metal(&d, &base, CUTOFF, DENSITY) <= 0.0
        {
            return row;
        }
        row.used = true;
        let arms = [
            (Method::Kriging, false),
            (Method::Vein, false),
            (Method::Vein, true),
        ];
        for (k, (method, cap)) in arms.into_iter().enumerate() {
            let m = build(&dr, method, None, cap);
            row.capped |= m.cap.is_some();
            // H14 froze H13's vertical holes.
            let deck = vertical_sites(&m, collar_height(&dr));
            let mut r = crate::sample::stream(&d, 9);
            let after = build(&with(&dr, assayed(&d, &deck, &mut r)), method, None, cap);
            let truth = crate::sample::score::true_metal(&d, &m, CUTOFF, DENSITY);
            row.err[k] = [err(&d, &m), err(&d, &after)];
            row.bias[k] = p50(&m) / truth;
        }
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
        let mut out = json!({
            "districts": rows.len(),
            "used": n,
            "capped": used.iter().filter(|r| r.capped).count(),
            "vein_beats_kriging_none": band(used.iter().filter(|r| r.err[1][0] < r.err[0][0]).count(), n),
            "vein_beats_kriging_deck": band(used.iter().filter(|r| r.err[1][1] < r.err[0][1]).count(), n),
            "preregistration_hash": FROZEN_HASH,
        });
        for (k, (name, _)) in ARMS.iter().enumerate() {
            out[*name] = json!({
                "error_none": col(&|r| r.err[k][0]),
                "error_deck": col(&|r| r.err[k][1]),
                "bias_none": col(&|r| r.bias[k]),
                "bias_gap": col(&|r| (r.bias[k] - 1.0).abs()),
            });
        }
        let e = |k: &str, f: &str| out[k][f].as_f64().unwrap_or(f64::NAN);
        let passes = e("vein", "error_deck") <= e("vein", "error_none")
            && e("vein", "error_none") <= e("kriging", "error_none");
        let cap_kept = e("vein_cap", "bias_gap") <= e("vein", "bias_gap")
            && e("vein_cap", "error_none") <= e("vein", "error_none");
        out["passes"] = json!(passes);
        out["cap_kept"] = json!(cap_kept);
        out
    }

    #[test]
    fn the_pass_mark_and_the_cap_rule_follow_the_preregistration() {
        let row = |none: f64, deck: f64| Row {
            used: true,
            err: [[0.12, 0.18], [none, deck], [none, deck]],
            bias: [1.1, 1.05, 1.05],
            capped: false,
        };
        let r = result_json(&[row(0.10, 0.09)]);
        assert_eq!(
            (r["passes"].as_bool(), r["cap_kept"].as_bool()),
            (Some(true), Some(true))
        );
        assert_eq!(r["vein"]["bias_gap"], 0.05);
        assert_eq!(
            result_json(&[row(0.10, 0.11)])["passes"],
            false,
            "the holes hurt"
        );
        assert_eq!(
            result_json(&[row(0.13, 0.12)])["passes"],
            false,
            "worse than kriging"
        );
        let mut worse = row(0.10, 0.09);
        worse.err[2][0] = 0.11;
        assert_eq!(result_json(&[worse])["cap_kept"], false);
        assert_eq!(
            result_json(&[Row {
                used: false,
                ..row(0.1, 0.1)
            }])["used"],
            0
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

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_vein`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept. Districts
    /// run on all cores; each is scored alone, so the order does not matter.
    #[test]
    #[ignore]
    fn the_saved_vein_result_is_what_the_run_gives() {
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
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/vein/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
