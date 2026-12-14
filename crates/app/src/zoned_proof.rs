//! H19: the vein domain within each weathering zone (E42) against the plain
//! vein domain, scored on H18's districts and truth.

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::of;
use crate::layout::badge;

pub const PREREGISTRATION: &str = include_str!("../fixtures/zoned/preregistration.json");
pub const FROZEN_HASH: &str = "cc7fdd7220df672e";
pub const RESULT: &str = include_str!("../fixtures/zoned/result.json");

/// The zones in report order, with their names on the page.
const ZONES: [(&str, &str); 3] = [
    ("oxide", "Oxide"),
    ("transition", "Transition"),
    ("fresh", "Fresh"),
];

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H19 result parses")
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let x = |v: &Value| format!("{:.2}×", v.as_f64().unwrap_or(0.0));
    let pc = |v: &Value| format!("{:+.1}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let abs = |v: &Value| format!("{:.1}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let band = |v: &Value| {
        let p = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), p("lo"), p("hi"))
    };
    html! {
        h1 { "The vein domain by weathering zone: does the oxide gold come right " (badge("synthetic")) }
        p.lede { "H18 found the vein domain gives more than twice the true gold in oxide rock, mostly above the top of each ore shoot. H19 estimates each weathering zone from its own samples, and compares the model's gold with the true gold in each zone. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold" }
            table.t {
                thead { tr { th { "The model's gold ÷ the true gold" } th.n { "Vein domain" } th.n { "By zone" } } }
                tbody {
                    @for (k, name) in ZONES {
                        tr { td { (name) } td.n { (x(&r[format!("ratio_vein_{k}")])) } td.n { b { (x(&r[format!("ratio_zoned_{k}")])) } } }
                    }
                }
            }
            table.t style="margin-top:10px" { tbody {
                tr { td { "Districts where the P10 to P90 range holds the true gold" } td.n { (band(&r["covered_vein"])) } td.n { b { (band(&r["covered_zoned"])) } } }
                tr { td { "Median miss of the P50" } td.n { (abs(&r["error_vein"])) } td.n { b { (abs(&r["error_zoned"])) } } }
                tr { td { "Median lean of the P50 (+ is too high)" } td.n { (pc(&r["bias_vein"])) } td.n { (pc(&r["bias_zoned"])) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["used", "blocks", "truth", "zone_of_a_block", "pass_mark", "seen_before_freeze"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
                @for k in ["vein", "zoned"] {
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

/// H19 (`fixtures/zoned/preregistration.json`). It runs only from the slow
/// test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;

    use crate::density_proof::score::{block, median, range, truth};
    use crate::project::{Method, Model};
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::district::District;
    use serde_json::json;

    const CUTOFF: f64 = 0.5;

    /// One arm: its P10, P50 and P90 of contained gold, g, and its gold in
    /// each zone on the vein arm's blocks.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Arm {
        pub range: [f64; 3],
        pub zone: [f64; 3],
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct Row {
        pub vein: Arm,
        pub zoned: Arm,
        pub truth: f64,
        pub true_zone: [f64; 3],
    }

    /// The model's gold at or above the cut-off in each zone, on `on`'s blocks.
    fn by_zone(d: &District, m: &Model, on: &[usize]) -> [f64; 3] {
        let rho = m.density.as_ref().map(|x| x.domains.block_density(2.6));
        let mut out = [0.0; 3];
        for &n in on {
            if let Some(g) = m.grades[n].filter(|&g| g >= CUTOFF) {
                let (x, y, z) = m.blocks.centre(n);
                let t = m.blocks.volume() * rho.as_ref().map_or(2.6, |r| r[n]);
                out[d.ore_type(x, y, d.surface(x, y) - z)] += g * t;
            }
        }
        out
    }

    /// One district's row, or None when it is not used (H18's rule).
    pub fn score(seed: u64) -> Option<Row> {
        let (mut p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        if p.drilling().holes.len() < 3 || truth(&d, &p.model()) <= 0.0 {
            return None;
        }
        let pieces = crate::sample::density(&d, p.table("assays").expect("assays"), 10);
        crate::data::import(&mut p, "density", "replace", &pieces.to_csv())
            .expect("the pieces load");
        let vein = p.model_with(Method::Vein);
        let on: Vec<usize> = (0..vein.blocks.len())
            .filter(|&n| vein.grades[n].is_some())
            .collect();
        let mut true_zone = [0.0; 3];
        for &n in &on {
            let (mean, gold) = block(&d, &vein.blocks, n);
            if mean >= CUTOFF {
                let (x, y, z) = vein.blocks.centre(n);
                true_zone[d.ore_type(x, y, d.surface(x, y) - z)] += gold;
            }
        }
        let zoned = p.model_with(Method::Zoned);
        assert_eq!(zoned.blocks, vein.blocks, "both arms share one block grid");
        Some(Row {
            truth: true_zone.iter().sum(),
            true_zone,
            vein: Arm {
                range: range(&vein),
                zone: by_zone(&d, &vein, &on),
            },
            zoned: Arm {
                range: range(&zoned),
                zone: by_zone(&d, &zoned, &on),
            },
        })
    }

    pub fn result_json(rows: &[Option<Row>]) -> Value {
        let used: Vec<&Row> = rows.iter().flatten().collect();
        let n = used.len();
        let mut r =
            json!({ "districts": rows.len(), "used": n, "preregistration_hash": FROZEN_HASH });
        for (arm, f) in [
            ("vein", (|x: &Row| x.vein.clone()) as fn(&Row) -> Arm),
            ("zoned", |x: &Row| x.zoned.clone()),
        ] {
            for (k, (name, _)) in ZONES.iter().enumerate() {
                let model: f64 = used.iter().map(|x| f(x).zone[k]).sum();
                let truth: f64 = used.iter().map(|x| x.true_zone[k]).sum();
                r[format!("ratio_{arm}_{name}")] = json!(round(model / truth, 3));
            }
            let lean: Vec<f64> = used
                .iter()
                .map(|x| (f(x).range[1] - x.truth) / x.truth)
                .collect();
            r[format!("covered_{arm}")] = band(
                used.iter()
                    .filter(|x| (f(x).range[0]..=f(x).range[2]).contains(&x.truth))
                    .count(),
                n,
            );
            r[format!("error_{arm}")] =
                json!(round(median(lean.iter().map(|v| v.abs()).collect()), 3));
            r[format!("bias_{arm}")] = json!(round(median(lean), 3));
        }
        r
    }

    #[test]
    fn the_report_follows_the_preregistration() {
        let arm = |range: [f64; 3], zone: [f64; 3]| Arm { range, zone };
        let row = |v: Arm, z: Arm| {
            Some(Row {
                vein: v,
                zoned: z,
                truth: 100.0,
                true_zone: [10.0, 20.0, 70.0],
            })
        };
        let r = result_json(&[
            row(
                arm([110.0, 120.0, 130.0], [30.0, 20.0, 70.0]),
                arm([90.0, 100.0, 110.0], [10.0, 20.0, 70.0]),
            ),
            row(
                arm([90.0, 110.0, 140.0], [20.0, 30.0, 60.0]),
                arm([95.0, 105.0, 115.0], [0.0, 20.0, 80.0]),
            ),
            None,
        ]);
        assert_eq!(r["used"], 2);
        assert_eq!(r["ratio_vein_oxide"], 2.5);
        assert_eq!(r["ratio_zoned_oxide"], 0.5);
        assert_eq!(r["ratio_vein_transition"], 1.25);
        assert_eq!(r["covered_vein"]["k"], 1);
        assert_eq!(r["covered_zoned"]["k"], 2);
        assert_eq!(r["error_vein"], 0.15);
        assert_eq!(r["bias_zoned"], 0.025);
    }

    #[test]
    fn both_arms_score_the_sample_district() {
        let row = score(2).expect("the sample district is used");
        assert!(row.true_zone.iter().all(|&t| t >= 0.0) && row.truth > 0.0);
        assert_ne!(row.vein.zone, row.zoned.zone, "the zones move the gold");
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_zoned`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_zoned_result_is_what_the_run_gives() {
        let seeds: Vec<u64> = SEEDS.collect();
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        let rows: Vec<Option<Row>> = std::thread::scope(|s| {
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
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/zoned/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
