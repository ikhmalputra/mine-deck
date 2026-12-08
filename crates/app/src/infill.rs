//! J6 resource drilling: the next five holes and when to stop. E7's
//! gold-at-stake ranking (`exploration::where_next`) picks the spots, the
//! class rules (E12) say how much gold the holes would move to Indicated, and
//! E7 values the batch against its cost.

use mine_deck_engines::classification::{classify, Class, Rule};
use mine_deck_engines::drillhole::{Collar, Hole, Interval, Xyz};

use maud::{html, Markup};
use serde_json::Value;

use crate::layout::badge;
use crate::processing::money;
use crate::project::{
    build_model_with, collar_surface, Drilling, HoleData, Method, Model, Project,
};

pub const PREREGISTRATION: &str = include_str!("../fixtures/infill/preregistration.json");
pub const FROZEN_HASH: &str = "afa16c8779d337e4";
pub const RESULT: &str = include_str!("../fixtures/infill/result.json");

pub fn result() -> serde_json::Value {
    serde_json::from_str(RESULT).expect("the pinned H13 result parses")
}

/// Holes in a batch.
pub const N: usize = 5;

/// A planned vertical hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    pub x: f64,
    pub y: f64,
    /// Collar height, m.
    pub z: f64,
    /// Down to the deepest sample so far, in whole 10 m.
    pub length: f64,
    /// Chance the column's most uncertain block beats the cut-off.
    pub p: f64,
}

/// The batch: the `N` spaced columns with the most gold at stake, drilled
/// vertically from `surface` down to the deepest sample so far, in whole 10 m.
pub fn sites(m: &Model, cutoff: f64, density: f64, surface: impl Fn(f64, f64) -> f64) -> Vec<Site> {
    crate::exploration::where_next(m, cutoff, density, N)
        .into_iter()
        .map(|s| site(m, s.x, s.y, surface(s.x, s.y), s.p))
        .collect()
}

/// A vertical hole at `(x, y)` from height `z` down to the deepest sample so
/// far, in whole 10 m, so the block grid does not grow.
fn site(m: &Model, x: f64, y: f64, z: f64, p: f64) -> Site {
    let deepest = m
        .composites
        .iter()
        .map(|c| c.z)
        .fold(f64::INFINITY, f64::min);
    Site {
        x,
        y,
        z,
        length: ((z - deepest) / 10.0).floor().max(1.0) * 10.0,
        p,
    }
}

/// The collar heights the deck knows: the nearest collars' heights.
pub fn collar_height(d: &Drilling) -> impl Fn(f64, f64) -> f64 {
    let collars: Vec<Xyz> = d.holes.iter().map(|h| h.collar).collect();
    move |x, y| collar_surface(&collars, x, y)
}

/// A vertical hole at a site, sampled every metre with `grade(x, y, z)` at
/// each midpoint. Metres where `grade` gives none are not sampled.
pub fn drill(id: &str, s: &Site, mut grade: impl FnMut(f64, f64, f64) -> Option<f64>) -> HoleData {
    let collar = Xyz {
        x: s.x,
        y: s.y,
        z: s.z,
    };
    let intervals = (0..s.length as usize)
        .filter_map(|k| {
            let from = k as f64;
            grade(s.x, s.y, s.z - from - 0.5).map(|grade| Interval {
                from,
                to: from + 1.0,
                grade,
                domain: String::new(),
            })
        })
        .collect();
    HoleData {
        id: id.into(),
        collar,
        hole: Hole::desurvey(
            Collar {
                at: collar,
                azimuth: 0.0,
                dip: -90.0,
            },
            &[],
        ),
        depth: s.length,
        intervals,
        surveyed: false,
    }
}

/// The drilling with extra holes.
pub fn with(d: &Drilling, extra: Vec<HoleData>) -> Drilling {
    Drilling {
        holes: d.holes.iter().cloned().chain(extra).collect(),
        issues: Vec::new(),
        below_detection: d.below_detection,
    }
}

/// The class of block `n`, if it is at or above the cut-off.
fn class(m: &Model, n: usize, cutoff: f64, rules: &[Rule; 3]) -> Option<Class> {
    m.grades[n].filter(|g| *g >= cutoff)?;
    classify(&m.support[n]?, rules)
}

/// The block of `m` holding a point.
fn block_of(m: &Model, (x, y, z): (f64, f64, f64)) -> Option<usize> {
    let b = &m.blocks;
    let (i, j, k) = ((x - b.x0) / b.dx, (y - b.y0) / b.dy, (z - b.z0) / b.dz);
    let inside = |v: f64, n: usize| v >= 0.0 && v < n as f64;
    (inside(i, b.nx) && inside(j, b.ny) && inside(k, b.nz))
        .then(|| (k as usize * b.ny + j as usize) * b.nx + i as usize)
}

/// The share of today's Inferred gold, at or above the cut-off, that `after`
/// classes Measured or Indicated. Blocks are matched by their centres.
pub fn upgraded(before: &Model, after: &Model, cutoff: f64, rules: &[Rule; 3]) -> f64 {
    let (mut inferred, mut up) = (0.0, 0.0);
    for n in 0..before.grades.len() {
        if class(before, n, cutoff, rules) != Some(Class::Inferred) {
            continue;
        }
        let g = before.grades[n].unwrap_or(0.0);
        inferred += g;
        let now =
            block_of(after, before.blocks.centre(n)).and_then(|k| class(after, k, cutoff, rules));
        if matches!(now, Some(Class::Measured | Class::Indicated)) {
            up += g;
        }
    }
    if inferred > 0.0 {
        up / inferred
    } else {
        0.0
    }
}

/// "k of n" from a pinned band.
pub(crate) fn of(v: &Value) -> String {
    format!("{} of {}", v["k"], v["n"])
}

/// A pinned median share as a whole percent.
pub(crate) fn pct(v: &Value) -> String {
    format!("{:.0}%", v.as_f64().unwrap_or(0.0) * 100.0)
}

/// E7's value of the batch to the build-or-walk-away call, and its cost:
/// journey step 5's programme with `N` holes of the batch's mean length.
fn value(p: &Project, sites: &[Site]) -> Option<(f64, f64)> {
    let (_, mut gs) = crate::journey::valued_route(p);
    gs.holes = N as f64;
    gs.hole_m = sites.iter().map(|s| s.length).sum::<f64>() / sites.len().max(1) as f64;
    let o = crate::processing::run(p, &gs).ok()?;
    let d = crate::journey::drilling(p, &gs, &o.npvs)?;
    Some((d.evsi.value, d.cost))
}

/// The resource classes page's card: the next five holes and when to stop.
pub fn card(p: &Project, cutoff: f64, density: f64, rules: &[Rule; 3]) -> Markup {
    let d = p.drilling();
    if d.holes.len() < 3 {
        return html! {};
    }
    let m = p.model();
    let batch = sites(&m, cutoff, density, collar_height(&d));
    if batch.is_empty() {
        return html! {};
    }
    let predicted: Vec<HoleData> = batch
        .iter()
        .enumerate()
        .map(|(k, s)| {
            drill(&format!("N{}", k + 1), s, |x, y, z| {
                crate::exploration::block_at(&m, x, y, z)
            })
        })
        .collect();
    let after = build_model_with(&with(&d, predicted), Method::Kriging, Some(m.variogram));
    let up = upgraded(&m, &after, cutoff, rules);
    let r = result();
    html! {
        div.card style="margin-top:14px" {
            h2 { "The next five holes " (badge("screen")) }
            p.ans {
                (batch.len()) " vertical holes here would turn about " (format!("{:.0}%", up * 100.0)) " of today's Inferred gold into Indicated or Measured. "
                @match value(p, &batch) {
                    Some((v, c)) if v > c => { "They are worth about " (money(v)) " to the build-or-walk-away call and cost " (money(c)) " to drill: drill them." }
                    Some((v, c)) => { "They are worth about " (money(v)) " to the build-or-walk-away call and cost " (money(c)) " to drill: stop drilling here, the next batch is worth less than it costs." }
                    None => { "Their value needs a gold route and a deposit worth valuing (journey steps 4 and 5)." }
                }
            }
            p.small { "The value counts only what the holes could change in the build-or-walk-away call. It does not count what Indicated gold is worth to a lender or a study." }
            table.t {
                thead { tr { th { "Hole" } th.n { "East" } th.n { "North" } th.n { "Collar" } th.n { "Length" } th.n { "Chance above cut-off" } } }
                tbody { @for (k, s) in batch.iter().enumerate() {
                    tr { td { "N" (k + 1) } td.n { (format!("{:.0}", s.x)) } td.n { (format!("{:.0}", s.y)) } td.n { (format!("{:.0} m", s.z)) } td.n { (format!("{:.0} m", s.length)) } td.n { (format!("{:.0}%", s.p * 100.0)) } }
                } }
            }
            p.small { b { "Read the ounces after these holes with care. " } "On " (r["used"]) " simulated licences (H13) the forecast held (" (pct(&r["upgrade_predicted"])) " forecast, " (pct(&r["upgrade_drilled"])) " after drilling), but the holes made the gold estimate less accurate: median error " (pct(&r["error_deck"])) " against " (pct(&r["error_none"])) " with no new holes. They beat five random holes in " (of(&r["deck_beats_random"])) ". The block model has no vein domain yet. " a href="/engines/infill" { "How we know →" } }
            p.small.muted { "Spots: the plan columns with the most gold at stake (the chance a block beats the cut-off times the chance it does not, times its gold), at least three blocks apart. Forecast: the holes sampled with the model's own grades and the model rebuilt on today's variogram. Value: E7 on the deposit's mean grade at the Processing page's costs; it does not know where the holes go." }
        }
    }
}

/// The H13 proof page.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let band = |v: &Value| {
        let pc = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), pc("lo"), pc("hi"))
    };
    html! {
        h1 { "The next five holes: do they teach the most " (badge("synthetic")) }
        p.lede { "The deck picks the five plan columns with the most gold at stake and forecasts how much of the Inferred gold they turn Indicated. H13 drills them on each sample district, against five holes at random spots and against no new holes. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div.card {
            h2 { "On " (r["used"]) " districts with gold in the model" }
            table.t { tbody {
                tr { td { "Median error of the gold estimate (P50 against the truth): no new holes" } td.n { (pct(&r["error_none"])) } }
                tr { td { "… after the deck's five holes" } td.n { b { (pct(&r["error_deck"])) } } }
                tr { td { "… after five random holes" } td.n { (pct(&r["error_random"])) } }
                tr { td { "Districts where the deck's holes beat random ones" } td.n { b { (band(&r["deck_beats_random"])) } } }
                tr { td { "Districts where the deck's holes beat no new holes" } td.n { (band(&r["deck_beats_none"])) } }
                tr { td { "Inferred gold turned Indicated or Measured: forecast" } td.n { (pct(&r["upgrade_predicted"])) } }
                tr { td { "… after drilling" } td.n { b { (pct(&r["upgrade_drilled"])) } } }
                tr { td { "Median gap between forecast and drilled" } td.n { (format!("{:.0} points", r["upgrade_gap"].as_f64().unwrap_or(0.0) * 100.0)) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
            p.small.muted { "Run history: after the result, a check on 18 districts found the kriged estimate itself rises with the deck's holes (district 4: 1.14 to 1.57 times the truth), so the cause is the model, not the range's bootstrap. This page shows the first run." }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                tr { td { "deck" } td style="white-space:normal" { (text(&pre["arms"]["deck"])) } }
                tr { td { "random" } td style="white-space:normal" { (text(&pre["arms"]["random"])) } }
                @for k in ["holes", "forecast", "base"] {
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

/// H13: the deck's five holes against five spaced at random, drilled on each
/// sample district (`fixtures/infill/preregistration.json`). It runs only
/// from the slow test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::exploration::{block_at, realisations};
    use crate::project::{build_model, build_model_with, Method};
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::district::District;
    use mine_deck_engines::economics::percentile;
    use mine_deck_platform::SplitMix64;
    use serde_json::{json, Value};

    pub(crate) const CUTOFF: f64 = 0.5;
    pub(crate) const DENSITY: f64 = 2.6;

    pub struct Row {
        /// The district has holes and true gold in the base model's blocks.
        pub used: bool,
        /// |P50 - truth| / truth: no new holes, the deck's five, five at random.
        pub err: [f64; 3],
        /// Today's Inferred gold turned Measured or Indicated: predicted, then drilled.
        pub up: [f64; 2],
    }

    pub(crate) fn p50(m: &Model) -> f64 {
        let mut v: Vec<f64> = realisations(m, CUTOFF, DENSITY, 0.08, 0.15)
            .iter()
            .map(|r| r.metal)
            .collect();
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            0.0
        } else {
            percentile(&v, 0.5)
        }
    }

    pub(crate) fn err(d: &District, m: &Model) -> f64 {
        let truth = crate::sample::score::true_metal(d, m, CUTOFF, DENSITY);
        (p50(m) - truth).abs() / truth
    }

    /// Drill the sites from the true ground, as H8's holes are assayed.
    pub(crate) fn assayed(d: &District, sites: &[Site], r: &mut SplitMix64) -> Vec<HoleData> {
        sites
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let s = Site {
                    z: d.surface(s.x, s.y),
                    ..*s
                };
                drill(&format!("N{}", k + 1), &s, |x, y, z| {
                    let below = d.surface(x, y) - z;
                    let au = (d.assay(x, y, below, r) * 1000.0).round() / 1000.0;
                    Some(if au < 0.005 { 0.0025 } else { au })
                })
            })
            .collect()
    }

    /// Five columns of the model with an estimated block, drawn at random,
    /// at least as far apart as the deck's.
    fn random_sites(m: &Model, surface: impl Fn(f64, f64) -> f64, r: &mut SplitMix64) -> Vec<Site> {
        let b = &m.blocks;
        let cols = b.nx * b.ny;
        let mut open: Vec<usize> = (0..cols)
            .filter(|c| (0..b.nz).any(|k| m.grades[k * cols + c].is_some()))
            .collect();
        let gap = 3.0 * b.dx.max(b.dy);
        let mut out: Vec<Site> = Vec::new();
        while out.len() < N && !open.is_empty() {
            let c = open.swap_remove((r.next_u64() % open.len() as u64) as usize);
            let (x, y) = (
                b.x0 + (c % b.nx) as f64 * b.dx + b.dx / 2.0,
                b.y0 + (c / b.nx) as f64 * b.dy + b.dy / 2.0,
            );
            if out.iter().all(|s| (s.x - x).hypot(s.y - y) >= gap) {
                out.push(site(m, x, y, surface(x, y), 0.0));
            }
        }
        out
    }

    pub fn score(seed: u64) -> Row {
        let (p, _) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        let dr = p.drilling();
        // H13 was frozen on kriging, the default then.
        let m = build_model(&dr, Method::Kriging);
        let rules = crate::choose_page::rules(&Default::default());
        let none = Row {
            used: false,
            err: [0.0; 3],
            up: [0.0; 2],
        };
        if dr.holes.len() < 3 || crate::sample::score::true_metal(&d, &m, CUTOFF, DENSITY) <= 0.0 {
            return none;
        }
        let deck = sites(&m, CUTOFF, DENSITY, collar_height(&dr));
        let predicted: Vec<HoleData> = deck
            .iter()
            .enumerate()
            .map(|(k, s)| drill(&format!("N{}", k + 1), s, |x, y, z| block_at(&m, x, y, z)))
            .collect();
        let guess = build_model_with(&with(&dr, predicted), Method::Kriging, Some(m.variogram));
        let mut r = crate::sample::stream(&d, 9);
        let voi = build_model(&with(&dr, assayed(&d, &deck, &mut r)), Method::Kriging);
        let mut q = crate::sample::stream(&d, 10);
        let control = random_sites(&m, collar_height(&dr), &mut q);
        let random = build_model(&with(&dr, assayed(&d, &control, &mut r)), Method::Kriging);
        Row {
            used: true,
            err: [err(&d, &m), err(&d, &voi), err(&d, &random)],
            up: [
                upgraded(&m, &guess, CUTOFF, &rules),
                upgraded(&m, &voi, CUTOFF, &rules),
            ],
        }
    }

    fn median(mut v: Vec<f64>) -> Value {
        if v.is_empty() {
            return Value::Null;
        }
        v.sort_by(f64::total_cmp);
        json!(round(percentile(&v, 0.5), 3))
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let used: Vec<&Row> = rows.iter().filter(|r| r.used).collect();
        let n = used.len();
        let col = |f: &dyn Fn(&Row) -> f64| median(used.iter().map(|r| f(r)).collect());
        json!({
            "districts": rows.len(),
            "used": n,
            "error_none": col(&|r| r.err[0]),
            "error_deck": col(&|r| r.err[1]),
            "error_random": col(&|r| r.err[2]),
            "deck_beats_random": band(used.iter().filter(|r| r.err[1] < r.err[2]).count(), n),
            "deck_beats_none": band(used.iter().filter(|r| r.err[1] < r.err[0]).count(), n),
            "upgrade_predicted": col(&|r| r.up[0]),
            "upgrade_drilled": col(&|r| r.up[1]),
            "upgrade_gap": col(&|r| (r.up[0] - r.up[1]).abs()),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_infill`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_infill_result_is_what_the_run_gives() {
        let rows: Vec<Row> = SEEDS.map(score).collect();
        let mut now = result_json(&rows);
        now["meaning"] = result().get("meaning").cloned().unwrap_or(Value::Null);
        let now = serde_json::to_string_pretty(&now).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/infill/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exploration::block_at;
    use crate::project::{build_model_with, Method, Project};

    #[test]
    fn the_card_gives_the_forecast_the_call_and_the_warning() {
        let p = Project::demo();
        let rules = crate::choose_page::rules(&Default::default());
        let (d, m) = (p.drilling(), p.model());
        let batch = sites(&m, 0.5, 2.6, collar_height(&d));
        let holes: Vec<HoleData> = batch
            .iter()
            .enumerate()
            .map(|(k, s)| drill(&format!("N{}", k + 1), s, |x, y, z| block_at(&m, x, y, z)))
            .collect();
        let after = build_model_with(&with(&d, holes), Method::Kriging, Some(m.variogram));
        let up = upgraded(&m, &after, 0.5, &rules);
        let h = card(&p, 0.5, 2.6, &rules).into_string();
        let want = format!(
            "5 vertical holes here would turn about {:.0}% of today's Inferred gold",
            up * 100.0
        );
        assert!(h.contains(&want), "{want}");
        let (v, c) = value(&p, &batch).expect("the sample is valued");
        let metres: f64 = batch.iter().map(|s| s.length).sum();
        let rate = crate::processing::Settings::from(&Default::default()).drill_usd_m;
        assert!((c - metres * rate).abs() < 1e-6, "{c}");
        let call = if v > c {
            "drill them."
        } else {
            "stop drilling here"
        };
        assert!(
            h.contains(&format!("cost {} to drill: {call}", money(c))),
            "{call}"
        );
        assert!(
            h.contains("<td>N5</td>") && h.contains("Read the ounces after these holes with care.")
        );
        assert!(h.contains("It does not count what Indicated gold is worth to a lender"));
        assert!(card(&Project::company(), 0.5, 2.6, &rules)
            .into_string()
            .is_empty());
    }

    #[test]
    fn the_sites_are_spaced_vertical_holes_to_the_model_base() {
        let p = Project::demo();
        let (d, m) = (p.drilling(), p.model());
        let s = sites(&m, 0.5, 2.6, collar_height(&d));
        assert_eq!(s.len(), N);
        let want = crate::exploration::where_next(&m, 0.5, 2.6, N);
        for (a, w) in s.iter().zip(&want) {
            assert_eq!((a.x, a.y, a.p), (w.x, w.y, w.p));
            assert_eq!(a.z, collar_height(&d)(a.x, a.y));
            let deepest = m
                .composites
                .iter()
                .map(|c| c.z)
                .fold(f64::INFINITY, f64::min);
            let bottom = a.z - a.length;
            assert!(
                bottom >= deepest && bottom < deepest + 10.0,
                "{bottom} {deepest}"
            );
            assert_eq!(a.length % 10.0, 0.0);
        }
    }

    #[test]
    fn a_predicted_hole_carries_the_model_grade() {
        let p = Project::demo();
        let (d, m) = (p.drilling(), p.model());
        let s = sites(&m, 0.5, 2.6, collar_height(&d))[0];
        let h = drill("N1", &s, |x, y, z| block_at(&m, x, y, z));
        assert_eq!(h.depth, s.length);
        assert!(!h.intervals.is_empty() && h.intervals.len() <= s.length as usize);
        for i in &h.intervals {
            let z = s.z - (i.from + i.to) / 2.0;
            assert_eq!(Some(i.grade), block_at(&m, s.x, s.y, z));
            assert_eq!(i.to - i.from, 1.0);
        }
        // Each metre is sampled at its middle.
        let at = drill("N1", &s, |_, _, z| Some(z));
        assert_eq!(at.intervals.len(), s.length as usize);
        for i in &at.intervals {
            assert_eq!(i.grade, s.z - (i.from + i.to) / 2.0);
        }
        let bottom = h.hole.at(s.length);
        assert!((bottom.x - s.x).abs() < 1e-9 && (bottom.z - (s.z - s.length)).abs() < 1e-9);
    }

    #[test]
    fn five_predicted_holes_turn_some_inferred_gold_indicated() {
        let p = Project::demo();
        let (d, m) = (p.drilling(), p.model());
        let rules = crate::choose_page::rules(&Default::default());
        let holes: Vec<HoleData> = sites(&m, 0.5, 2.6, collar_height(&d))
            .iter()
            .enumerate()
            .map(|(k, s)| drill(&format!("N{}", k + 1), s, |x, y, z| block_at(&m, x, y, z)))
            .collect();
        let after = build_model_with(&with(&d, holes), Method::Kriging, Some(m.variogram));
        let up = upgraded(&m, &after, 0.5, &rules);
        assert!(up > 0.0 && up <= 1.0, "{up}");
        assert_eq!(upgraded(&m, &m, 0.5, &rules), 0.0);
        // Only gold at or above the cut-off counts.
        assert_eq!(upgraded(&m, &after, 100.0, &rules), 0.0);
        // Same block size, same variogram: only the new holes' support moved them.
        // (A hole at the grid's edge may add a column of blocks.)
        let size = |b: &mine_deck_engines::estimate::Blocks| (b.dx, b.dy, b.dz);
        assert_eq!(size(&after.blocks), size(&m.blocks));
        assert_eq!(after.variogram, m.variogram);
    }
}
