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

/// Infill holes plunge this much across the vein, degrees (as E40's first holes).
pub const PLUNGE: f64 = 55.0;
/// Drilled past the target, m.
pub const TAIL: f64 = 40.0;

/// A planned hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// Collar, m.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Clockwise from north, degrees.
    pub azimuth: f64,
    /// Negative downwards, degrees.
    pub dip: f64,
    /// In whole 10 m.
    pub length: f64,
    /// Chance the column's most uncertain block beats the cut-off.
    pub p: f64,
}

/// The batch: the `N` spaced columns with the most gold at stake, each
/// drilled across the vein (`aimed`).
pub fn sites(m: &Model, cutoff: f64, density: f64, surface: impl Fn(f64, f64) -> f64) -> Vec<Site> {
    crate::exploration::where_next(m, cutoff, density, N)
        .into_iter()
        .map(|s| aimed(m, s.x, s.y, &surface, s.p))
        .collect()
}

/// A hole across the model's vein plane through the richest block of the
/// column at `(x, y)`: plunging `PLUNGE` toward the plane's strike + 270,
/// collared up the dip on `surface`, `TAIL` m past the block, in whole 10 m.
/// Vertical (`vertical`) without a plane or an estimated block. H15: a
/// vertical hole slides down a dipping vein and spreads its long run of
/// rich samples into blocks below the cut-off.
pub(crate) fn aimed(m: &Model, x: f64, y: f64, surface: &impl Fn(f64, f64) -> f64, p: f64) -> Site {
    let b = &m.blocks;
    let (i, j) = ((x - b.x0) / b.dx, (y - b.y0) / b.dy);
    let richest = (i >= 0.0 && j >= 0.0 && (i as usize) < b.nx && (j as usize) < b.ny)
        .then(|| {
            let col = j as usize * b.nx + i as usize;
            (0..b.nz)
                .filter_map(|k| m.grades[k * b.nx * b.ny + col].map(|g| (g, k * b.nx * b.ny + col)))
                .max_by(|a, c| a.0.total_cmp(&c.0))
        })
        .flatten();
    let (Some((_, n)), true) = (richest, m.aniso.plane_points >= 10) else {
        return vertical(m, x, y, surface(x, y), p);
    };
    let zt = b.centre(n).2;
    let azimuth = (m.variogram.azimuth + 270.0).rem_euclid(360.0);
    let (sa, ca) = azimuth.to_radians().sin_cos();
    let (sp, cp) = PLUNGE.to_radians().sin_cos();
    // The collar height depends on where the collar is: three passes settle it.
    let (mut cx, mut cy, mut h) = (x, y, surface(x, y));
    for _ in 0..3 {
        let l = (h - zt).max(0.0) / sp;
        (cx, cy) = (x - l * cp * sa, y - l * cp * ca);
        h = surface(cx, cy);
    }
    Site {
        x: cx,
        y: cy,
        z: h,
        azimuth,
        dip: -PLUNGE,
        length: (((h - zt).max(0.0) / sp + TAIL) / 10.0).ceil() * 10.0,
        p,
    }
}

/// A vertical hole at `(x, y)` from height `z` down to the deepest sample so
/// far, in whole 10 m, so the block grid does not grow (H13's holes).
pub(crate) fn vertical(m: &Model, x: f64, y: f64, z: f64, p: f64) -> Site {
    let deepest = m
        .composites
        .iter()
        .map(|c| c.z)
        .fold(f64::INFINITY, f64::min);
    Site {
        x,
        y,
        z,
        azimuth: 0.0,
        dip: -90.0,
        length: ((z - deepest) / 10.0).floor().max(1.0) * 10.0,
        p,
    }
}

/// The collar heights the deck knows: the nearest collars' heights.
pub fn collar_height(d: &Drilling) -> impl Fn(f64, f64) -> f64 {
    let collars: Vec<Xyz> = d.holes.iter().map(|h| h.collar).collect();
    move |x, y| collar_surface(&collars, x, y)
}

/// A straight hole at a site, sampled every metre with `grade(x, y, z)` at
/// each midpoint. Metres where `grade` gives none are not sampled.
pub fn drill(id: &str, s: &Site, mut grade: impl FnMut(f64, f64, f64) -> Option<f64>) -> HoleData {
    let collar = Xyz {
        x: s.x,
        y: s.y,
        z: s.z,
    };
    let hole = Hole::desurvey(
        Collar {
            at: collar,
            azimuth: s.azimuth,
            dip: s.dip,
        },
        &[],
    );
    let intervals = (0..s.length as usize)
        .filter_map(|k| {
            let from = k as f64;
            let c = hole.at(from + 0.5);
            grade(c.x, c.y, c.z).map(|grade| Interval {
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
        hole,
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
    let (chosen, mut gs) = crate::journey::valued_route(p);
    gs.holes = N as f64;
    gs.hole_m = sites.iter().map(|s| s.length).sum::<f64>() / sites.len().max(1) as f64;
    let o = crate::processing::run(p, &gs).ok()?;
    let npvs = match chosen {
        Some(v) => crate::journey::ore_npvs(p, &gs, &v.route, &o),
        None => o.npvs.clone(),
    };
    let d = crate::journey::drilling(p, &gs, &npvs)?;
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
    let r = crate::angled::result();
    html! {
        div.card style="margin-top:14px" {
            h2 { "The next five holes " (badge("screen")) }
            p.ans {
                (batch.len()) " holes here would turn about " (format!("{:.0}%", up * 100.0)) " of today's Inferred gold into Indicated or Measured. "
                @match value(p, &batch) {
                    Some((v, c)) if v > c => { "They are worth about " (money(v)) " to the build-or-walk-away call and cost " (money(c)) " to drill: drill them." }
                    Some((v, c)) => { "They are worth about " (money(v)) " to the build-or-walk-away call and cost " (money(c)) " to drill: stop drilling here, the next batch is worth less than it costs." }
                    None => { "Their value needs a gold route and a deposit worth valuing (journey steps 4 and 5)." }
                }
            }
            p.small { "The value counts only what the holes could change in the build-or-walk-away call. It does not count what Indicated gold is worth to a lender or a study." }
            table.t {
                thead { tr { th { "Hole" } th.n { "East" } th.n { "North" } th.n { "Collar" } th.n { "Azimuth/dip" } th.n { "Length" } th.n { "Chance above cut-off" } } }
                tbody { @for (k, s) in batch.iter().enumerate() {
                    tr { td { "N" (k + 1) } td.n { (format!("{:.0}", s.x)) } td.n { (format!("{:.0}", s.y)) } td.n { (format!("{:.0} m", s.z)) } td.n { (format!("{:03.0}/{:.0}", s.azimuth, s.dip)) } td.n { (format!("{:.0} m", s.length)) } td.n { (format!("{:.0}%", s.p * 100.0)) } }
                } }
            }
            p.small { b { "The holes cross the vein, so they do not spoil the estimate. " } "On " (r["used"]) " simulated licences (H15) the median error after them is " (pct(&r["error_deck"])) " against " (pct(&r["error_none"])) " with no new holes; the same spots drilled vertical gave " (pct(&r["error_vertical"])) ". But the spots are no better than random yet: they beat five random holes in " (of(&r["deck_beats_random"])) ", and the forecast ran low (" (pct(&r["upgrade_predicted"])) " forecast, " (pct(&r["upgrade_drilled"])) " after drilling). " a href="/engines/angled-holes" { "How we know →" } }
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
            p.small.muted { "Run history: after the result, a check on 18 districts found the kriged estimate itself rises with the deck's holes (district 4: 1.14 to 1.57 times the truth), so the cause is the model, not the range's bootstrap. This page shows the first run, with the vertical holes it froze. The cause was the vertical holes: since " a href="/engines/angled-holes" { "H15" } " the deck aims them across the vein." }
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

    /// H13's batch: the deck's columns, drilled vertical.
    pub(crate) fn vertical_sites(m: &Model, surface: impl Fn(f64, f64) -> f64) -> Vec<Site> {
        crate::exploration::where_next(m, CUTOFF, DENSITY, N)
            .into_iter()
            .map(|s| vertical(m, s.x, s.y, surface(s.x, s.y), s.p))
            .collect()
    }

    /// Five columns of the model with an estimated block, drawn at random,
    /// at least as far apart as the deck's.
    pub(crate) fn random_columns(m: &Model, r: &mut SplitMix64) -> Vec<(f64, f64)> {
        let b = &m.blocks;
        let cols = b.nx * b.ny;
        let mut open: Vec<usize> = (0..cols)
            .filter(|c| (0..b.nz).any(|k| m.grades[k * cols + c].is_some()))
            .collect();
        let gap = 3.0 * b.dx.max(b.dy);
        let mut out: Vec<(f64, f64)> = Vec::new();
        while out.len() < N && !open.is_empty() {
            let c = open.swap_remove((r.next_u64() % open.len() as u64) as usize);
            let (x, y) = (
                b.x0 + (c % b.nx) as f64 * b.dx + b.dx / 2.0,
                b.y0 + (c / b.nx) as f64 * b.dy + b.dy / 2.0,
            );
            if out.iter().all(|s| (s.0 - x).hypot(s.1 - y) >= gap) {
                out.push((x, y));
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
        let deck = vertical_sites(&m, collar_height(&dr));
        let predicted: Vec<HoleData> = deck
            .iter()
            .enumerate()
            .map(|(k, s)| drill(&format!("N{}", k + 1), s, |x, y, z| block_at(&m, x, y, z)))
            .collect();
        let guess = build_model_with(&with(&dr, predicted), Method::Kriging, Some(m.variogram));
        let mut r = crate::sample::stream(&d, 9);
        let voi = build_model(&with(&dr, assayed(&d, &deck, &mut r)), Method::Kriging);
        let mut q = crate::sample::stream(&d, 10);
        let surface = collar_height(&dr);
        let control: Vec<Site> = random_columns(&m, &mut q)
            .into_iter()
            .map(|(x, y)| vertical(&m, x, y, surface(x, y), 0.0))
            .collect();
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
            "5 holes here would turn about {:.0}% of today's Inferred gold",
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
        assert!(h.contains("<td>N5</td>") && h.contains("the spots are no better than random yet"));
        assert!(h.contains("It does not count what Indicated gold is worth to a lender"));
        assert!(card(&Project::company(), 0.5, 2.6, &rules)
            .into_string()
            .is_empty());
    }

    #[test]
    fn the_holes_cross_the_vein_at_their_column_s_richest_block() {
        let p = Project::demo();
        let (d, m) = (p.drilling(), p.model());
        let surface = collar_height(&d);
        let s = sites(&m, 0.5, 2.6, collar_height(&d));
        assert_eq!(s.len(), N);
        let want = crate::exploration::where_next(&m, 0.5, 2.6, N);
        let b = &m.blocks;
        let (strike, dip) = (m.variogram.azimuth, m.variogram.dip);
        for (a, w) in s.iter().zip(&want) {
            assert_eq!(a.p, w.p);
            assert_eq!(
                (a.azimuth, a.dip),
                ((strike + 270.0).rem_euclid(360.0), -PLUNGE)
            );
            assert!(
                (a.z - surface(a.x, a.y)).abs() < 0.5,
                "collar on the ground"
            );
            let col = ((w.y - b.y0) / b.dy) as usize * b.nx + ((w.x - b.x0) / b.dx) as usize;
            let zt = (0..b.nz)
                .filter_map(|k| m.grades[k * b.nx * b.ny + col].map(|g| (g, k)))
                .max_by(|x, y| x.0.total_cmp(&y.0))
                .map(|(_, k)| b.centre(k * b.nx * b.ny + col).2)
                .expect("an estimated block");
            let to = (a.z - zt) / PLUNGE.to_radians().sin();
            let h = drill("N", a, |_, _, _| None).hole;
            let at = h.at(to);
            assert!((at.z - zt).abs() < 1e-6);
            assert!(
                (at.x - w.x).hypot(at.y - w.y) < 2.0,
                "{at:?} {} {}",
                w.x,
                w.y
            );
            assert_eq!(a.length, ((to + TAIL) / 10.0).ceil() * 10.0);
            // Across the vein, not down it.
            let r = mine_deck_engines::drill_plan::true_width(1.0, a.azimuth, a.dip, strike, dip);
            assert!(r > 0.8, "{r}");
        }
    }

    #[test]
    fn without_a_vein_plane_the_holes_are_vertical() {
        let barren = |x: f64, y: f64| {
            let s = Site {
                x,
                y,
                z: 100.0,
                azimuth: 0.0,
                dip: -90.0,
                length: 6.0,
                p: 0.0,
            };
            drill("B", &s, |_, _, _| Some(0.01))
        };
        let d = Drilling {
            holes: vec![barren(0.0, 0.0), barren(60.0, 0.0), barren(0.0, 60.0)],
            issues: Vec::new(),
            below_detection: 0,
        };
        let m = crate::project::build_model(&d, Method::Kriging);
        assert!(m.aniso.plane_points < 10);
        let flat = |_: f64, _: f64| 100.0;
        assert_eq!(
            aimed(&m, 30.0, 30.0, &flat, 0.5),
            vertical(&m, 30.0, 30.0, 100.0, 0.5)
        );
        let v = vertical(&m, 30.0, 30.0, 100.0, 0.5);
        assert_eq!((v.azimuth, v.dip, v.length), (0.0, -90.0, 10.0));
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
            let c = h.hole.at((i.from + i.to) / 2.0);
            assert_eq!(Some(i.grade), block_at(&m, c.x, c.y, c.z));
            assert_eq!(i.to - i.from, 1.0);
        }
        // Each metre is sampled at its middle, along the hole.
        let at = drill("N1", &s, |_, _, z| Some(z));
        assert_eq!(at.intervals.len(), s.length as usize);
        let sin = PLUNGE.to_radians().sin();
        for i in &at.intervals {
            assert!((i.grade - (s.z - (i.from + i.to) / 2.0 * sin)).abs() < 1e-9);
        }
        let bottom = h.hole.at(s.length);
        assert!((bottom.z - (s.z - s.length * sin)).abs() < 1e-9);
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
