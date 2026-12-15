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

const VEIN: &str = "#74bdff";
const ZONED: &str = "#f2b54a";

/// Model gold as a multiple of the true gold, by zone, on a log scale from
/// a quarter to four times; the true gold is the line at 1×.
fn zone_chart(r: &Value) -> String {
    let (w, lw, row) = (820.0, 130.0, 64.0);
    let x = |v: f64| lw + (v.clamp(0.25, 4.0).log2() + 2.0) / 4.0 * (w - lw - 60.0);
    let h = row * 3.0 + 40.0;
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {h}" role="img" aria-label="Model gold as a multiple of the true gold in each weathering zone, vein domain against by zone">"#
    );
    for v in [0.25, 0.5, 1.0, 2.0, 4.0] {
        let (style, label) = if v == 1.0 {
            (
                "stroke:#e8eef4;stroke-width:1.5",
                "1× = the true gold".to_string(),
            )
        } else {
            ("stroke:#1f2833", format!("{v}×"))
        };
        o += &format!(
            r#"<line x1="{0:.1}" x2="{0:.1}" y1="4" y2="{1}" style="{style}"/><text x="{0:.1}" y="{2}" text-anchor="middle" style="fill:#66737f;font-size:11px">{label}</text>"#,
            x(v),
            h - 24.0,
            h - 8.0
        );
    }
    for (i, (k, name)) in ZONES.iter().enumerate() {
        let y = 24.0 + i as f64 * row;
        let (a, b) = (
            r[format!("ratio_vein_{k}")].as_f64().unwrap_or(1.0),
            r[format!("ratio_zoned_{k}")].as_f64().unwrap_or(1.0),
        );
        o += &format!(
            r#"<text x="0" y="{:.1}" style="fill:#e8eef4;font-size:13px">{name}</text><line x1="{:.1}" x2="{:.1}" y1="{y:.1}" y2="{y:.1}" style="stroke:#3a4655;stroke-width:2"/>"#,
            y + 4.0,
            x(a),
            x(b)
        );
        // Two dots too close to label side by side: the second label goes below.
        let close = (x(a) - x(b)).abs() < 56.0;
        for (v, c, below) in [(a, VEIN, false), (b, ZONED, close)] {
            o += &format!(
                r#"<circle cx="{:.1}" cy="{y:.1}" r="7" style="fill:{c}"/><text x="{:.1}" y="{:.1}" text-anchor="middle" style="fill:{c};font:12px var(--mono)">{v:.2}×</text>"#,
                x(v),
                x(v),
                if below { y + 24.0 } else { y - 13.0 }
            );
        }
    }
    o + "</svg>"
}

/// One horizontal bar per arm: a value from 0 to `top`, with an optional range.
fn bars(
    rows: &[(&str, &str, f64, Option<(f64, f64)>, String)],
    top: f64,
    mark: Option<(f64, &str)>,
) -> String {
    let (w, lw) = (388.0, 96.0);
    let x = |v: f64| lw + v / top * (w - lw - 70.0);
    let h = rows.len() as f64 * 30.0 + if mark.is_some() { 22.0 } else { 4.0 };
    let mut o = format!(r#"<svg viewBox="0 0 {w} {h}" role="img">"#);
    for (i, (name, c, v, range, label)) in rows.iter().enumerate() {
        let y = 14.0 + i as f64 * 30.0;
        o += &format!(
            r#"<text x="0" y="{:.1}" style="fill:#e8eef4;font-size:12px">{name}</text><line x1="{lw}" x2="{:.1}" y1="{y}" y2="{y}" style="stroke:#1f2833;stroke-width:8"/>"#,
            y + 4.0,
            x(top)
        );
        if let Some((lo, hi)) = range {
            o += &format!(
                r#"<line x1="{:.1}" x2="{:.1}" y1="{y}" y2="{y}" style="stroke:{c};stroke-width:8;opacity:.35"/>"#,
                x(*lo),
                x(*hi)
            );
            o += &format!(
                r#"<circle cx="{:.1}" cy="{y}" r="6" style="fill:{c}"/>"#,
                x(*v)
            );
        } else {
            o += &format!(
                r#"<line x1="{lw}" x2="{:.1}" y1="{y}" y2="{y}" style="stroke:{c};stroke-width:8"/>"#,
                x(*v)
            );
        }
        o += &format!(
            r#"<text x="{:.1}" y="{:.1}" style="fill:#e8eef4;font:12px var(--mono)">{label}</text>"#,
            x(top) + 8.0,
            y + 4.0
        );
    }
    if let Some((m, words)) = mark {
        o += &format!(
            r#"<line x1="{0:.1}" x2="{0:.1}" y1="2" y2="{1:.1}" style="stroke:#f2b54a;stroke-dasharray:3 4"/><text x="{0:.1}" y="{2:.1}" text-anchor="middle" style="fill:#f2b54a;font-size:11px">{words}</text>"#,
            x(m),
            h - 16.0,
            h - 3.0
        );
    }
    o + "</svg>"
}

pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let f = |k: &str| r[k].as_f64().unwrap_or(0.0);
    let cover = |k: &str| {
        let v = &r[k];
        let p = |q: &str| v[q].as_f64().unwrap_or(0.0) * 100.0;
        let (n, total) = (
            v["k"].as_f64().unwrap_or(0.0),
            v["n"].as_f64().unwrap_or(1.0),
        );
        (
            n / total * 100.0,
            (p("lo"), p("hi")),
            format!("{} ({:.0}–{:.0}%)", of(v), p("lo"), p("hi")),
        )
    };
    let (cv, cz) = (cover("covered_vein"), cover("covered_zoned"));
    let worse = f("error_zoned") > f("error_vein") && cz.0 <= cv.0;
    let legend = html! {
        span.small { span style={"color:" (VEIN)} { "● vein domain" } "  " span style={"color:" (ZONED)} { "● by zone" } }
    };
    let headline = html! {
        "Grade by weathering zone: "
        @if worse { span.bad { "worse." } " Keep the vein domain." } @else { span.ok { "better." } " Use it." }
        " " (badge("synthetic"))
    };
    let main = html! {
        (crate::layout::panel(&format!("Model gold as a multiple of the true gold · {} districts", r["used"]), legend, html! {
            (maud::PreEscaped(zone_chart(&r)))
            p style="max-width:780px" { (text(&r["meaning"])) }
            (crate::layout::foot("H19 · fixtures/zoned/result.json · replay test the_saved_zoned · log scale"))
        }))
        (crate::layout::panel("The rules, frozen before the run", html! { span.hash { "hash " (FROZEN_HASH) } }, html! {
            @for k in ["used", "blocks", "truth", "zone_of_a_block", "pass_mark", "seen_before_freeze"] {
                div.kv.long { span { (k) } span { (text(&pre[k])) } }
            }
            @for k in ["vein", "zoned"] {
                div.kv.long { span { "arm: " (k) } span { (text(&pre["arms"][k])) } }
            }
        }))
    };
    let side = html! {
        (crate::layout::panel("Range holds the truth (P10 to P90)", html! {}, html! {
            (maud::PreEscaped(bars(&[("Vein domain", VEIN, cv.0, Some(cv.1), cv.2.clone()), ("By zone", ZONED, cz.0, Some(cz.1), cz.2.clone())], 100.0, Some((80.0, "a fair range holds 80%")))))
            p.small.muted { "Bands: 95% Wilson interval on the count." }
        }))
        (crate::layout::panel("Median miss of the P50", html! {}, html! {
            (maud::PreEscaped(bars(&[("Vein domain", VEIN, f("error_vein") * 100.0, None, format!("{:.1}%", f("error_vein") * 100.0)), ("By zone", ZONED, f("error_zoned") * 100.0, None, format!("{:.1}%", f("error_zoned") * 100.0))], 15.0, None)))
            p.small.muted { "Lean (+ is too high): " (format!("{:+.1}%", f("bias_vein") * 100.0)) " vein, " (format!("{:+.1}%", f("bias_zoned") * 100.0)) " by zone." }
        }))
        (crate::layout::panel("What the districts share with the deck", html! {}, html! {
            @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { div.kv { span { (text(s)) } span {} } }
            p.small.muted { "Each is a way the test is easier than real ground." }
        }))
    };
    crate::layout::split(
        &format!(
            "Engines / H19 · The vein domain by weathering zone: does the oxide gold come right? · pre-registered · {} simulated districts",
            r["districts"]
        ),
        headline,
        main,
        side,
    )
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
