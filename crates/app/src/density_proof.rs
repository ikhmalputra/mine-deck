//! H18: density by weathering zone (J6.5) scored on the sample districts'
//! hidden true densities (`District::density`).

use maud::{html, Markup};
use serde_json::Value;

use crate::infill::of;
use crate::layout::badge;

pub const PREREGISTRATION: &str = include_str!("../fixtures/density/preregistration.json");
pub const FROZEN_HASH: &str = "183d255c18d6f671";
pub const RESULT: &str = include_str!("../fixtures/density/result.json");

pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned H18 result parses")
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let pc = |v: &Value| format!("{:+.1}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let abs = |v: &Value| format!("{:.1}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let band = |v: &Value| {
        let p = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), p("lo"), p("hi"))
    };
    html! {
        h1 { "Density by weathering zone: does the range hold the gold " (badge("synthetic")) }
        p.lede { "The deck used to size every tonne at 2.6 t/m³. It now weighs core pieces and sizes each block at its ore type's density. H18 gives each sample district true densities in the range Selinsing reports, and checks how often the range of contained gold holds the true gold, both ways. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold" }
            table.t { tbody {
                tr { td { "Districts where the P10 to P90 range holds the true gold: one density" } td.n { (band(&r["covered_one"])) } }
                tr { td { "… density by weathering zone" } td.n { b { (band(&r["covered_domain"])) } } }
                tr { td { "Median miss of the P50: one density" } td.n { (abs(&r["error_one"])) } }
                tr { td { "… density by weathering zone" } td.n { b { (abs(&r["error_domain"])) } } }
                tr { td { "Median lean of the P50 (+ is too high): one density" } td.n { (pc(&r["bias_one"])) } }
                tr { td { "… density by weathering zone" } td.n { (pc(&r["bias_domain"])) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["used", "truth_density", "truth", "pieces", "pass_mark", "seen_before_freeze"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[k])) } }
                }
                @for k in ["one", "domain"] {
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

/// H18 (`fixtures/density/preregistration.json`). It runs only from the slow
/// test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;

    use crate::exploration::{realisations, Settings};
    use crate::project::Model;
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::district::District;
    use mine_deck_engines::economics::percentile;
    use mine_deck_engines::estimate::Blocks;
    use serde_json::json;
    use std::collections::HashMap;

    const CUTOFF: f64 = 0.5;

    /// P10, P50 and P90 of contained gold, g, in each arm, and the truth.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Row {
        pub one: [f64; 3],
        pub domain: [f64; 3],
        pub truth: f64,
    }

    /// Block `n`'s true mean grade over its 4 × 4 × 2 points, and its true
    /// gold, g, each point at its own ore type's true density.
    pub(crate) fn block(d: &District, b: &Blocks, n: usize) -> (f64, f64) {
        let (cx, cy, cz) = b.centre(n);
        let (mut sum, mut gold) = (0.0, 0.0);
        for k in 0..2 {
            for j in 0..4 {
                for i in 0..4 {
                    let x = cx + b.dx * ((f64::from(i) + 0.5) / 4.0 - 0.5);
                    let y = cy + b.dy * ((f64::from(j) + 0.5) / 4.0 - 0.5);
                    let below = d.surface(x, y) - (cz + b.dz * ((f64::from(k) + 0.5) / 2.0 - 0.5));
                    let g = d.grade(x, y, below);
                    sum += g;
                    gold += g * d.density[d.ore_type(x, y, below)];
                }
            }
        }
        (sum / 32.0, gold * b.volume() / 32.0)
    }

    /// True gold at or above the cut-off in the estimated blocks.
    pub(crate) fn truth(d: &District, m: &Model) -> f64 {
        let mut metal = 0.0;
        for (n, g) in m.grades.iter().enumerate() {
            if g.is_none() {
                continue;
            }
            let (mean, gold) = block(d, &m.blocks, n);
            if mean >= CUTOFF {
                metal += gold;
            }
        }
        metal
    }

    pub(crate) fn range(m: &Model) -> [f64; 3] {
        let s = Settings::from(&HashMap::new());
        let mut v: Vec<f64> = realisations(m, CUTOFF, s.density, s.density_sd, s.volume_sd)
            .iter()
            .map(|r| r.metal)
            .collect();
        v.sort_by(f64::total_cmp);
        [0.1, 0.5, 0.9].map(|q| percentile(&v, q))
    }

    /// One district's row, or None when it is not used.
    pub fn score(seed: u64) -> Option<Row> {
        let (mut p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        if p.drilling().holes.len() < 3 {
            return None;
        }
        let m = p.model();
        let truth = truth(&d, &m);
        if truth <= 0.0 {
            return None;
        }
        let one = range(&m);
        let pieces = crate::sample::density(&d, p.table("assays").expect("assays"), 10);
        let csv = pieces.to_csv();
        crate::data::import(&mut p, "density", "replace", &csv).expect("the pieces load");
        Some(Row {
            one,
            domain: range(&p.model()),
            truth,
        })
    }

    pub(crate) fn median(mut xs: Vec<f64>) -> f64 {
        xs.sort_by(f64::total_cmp);
        if xs.is_empty() {
            0.0
        } else {
            percentile(&xs, 0.5)
        }
    }

    pub fn result_json(rows: &[Option<Row>]) -> Value {
        let used: Vec<&Row> = rows.iter().flatten().collect();
        let n = used.len();
        let covered = |f: &dyn Fn(&Row) -> [f64; 3]| {
            band(
                used.iter()
                    .filter(|r| (f(r)[0]..=f(r)[2]).contains(&r.truth))
                    .count(),
                n,
            )
        };
        let lean = |f: &dyn Fn(&Row) -> [f64; 3]| {
            used.iter()
                .map(|r| (f(r)[1] - r.truth) / r.truth)
                .collect::<Vec<f64>>()
        };
        let abs = |xs: Vec<f64>| xs.into_iter().map(f64::abs).collect::<Vec<f64>>();
        json!({
            "districts": rows.len(),
            "used": n,
            "covered_one": covered(&|r| r.one),
            "covered_domain": covered(&|r| r.domain),
            "error_one": round(median(abs(lean(&|r| r.one))), 3),
            "error_domain": round(median(abs(lean(&|r| r.domain))), 3),
            "bias_one": round(median(lean(&|r| r.one)), 3),
            "bias_domain": round(median(lean(&|r| r.domain)), 3),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_report_follows_the_preregistration() {
        let row = |one: [f64; 3], domain: [f64; 3]| {
            Some(Row {
                one,
                domain,
                truth: 100.0,
            })
        };
        let r = result_json(&[
            row([110.0, 120.0, 130.0], [90.0, 100.0, 110.0]),
            row([90.0, 110.0, 140.0], [95.0, 105.0, 115.0]),
            None,
        ]);
        assert_eq!(r["used"], 2);
        assert_eq!(r["covered_one"]["k"], 1);
        assert_eq!(r["covered_domain"]["k"], 2);
        assert_eq!(r["error_one"], 0.15);
        assert_eq!(r["bias_domain"], 0.025);
    }

    #[test]
    fn the_truth_weighs_each_point_at_its_ore_types_density() {
        let (p, _) = crate::sample::project(2);
        let d = p.district.clone().expect("a district");
        let m = p.model();
        let t = truth(&d, &m);
        // The same gold at one density lies between the lightest and heaviest type's.
        let at = |rho: f64| crate::sample::score::true_metal(&d, &m, CUTOFF, rho);
        let (lo, hi) = (d.density[0], d.density[2]);
        assert!(at(lo) < t && t < at(hi), "{} < {t} < {}", at(lo), at(hi));
        let row = score(2).expect("the sample district is used");
        assert_ne!(row.one, row.domain, "the pieces move the range");
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_density`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_density_result_is_what_the_run_gives() {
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
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/density/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
