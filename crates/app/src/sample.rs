//! The sample district on screen: the gold data a company would collect on an
//! E45 district, collected by the deck's own rules. The soil, magnetics and
//! passive-seismic surveys cover the licence; the holes go where the Discovery
//! page puts its first target. Every rule is frozen in
//! `fixtures/district/preregistration.json`, and the score over 200 districts
//! is in `fixtures/district/result.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use maud::{html, Markup};
use mine_deck_engines::district::{District, Shear};
use mine_deck_engines::drillhole::{Collar, Hole, Station, Xyz};
use mine_deck_platform::SplitMix64;
use serde_json::Value;

use crate::layout::badge;
use crate::project::Project;
use crate::store::{fmt_cell, Table};

pub const PREREGISTRATION: &str = include_str!("../fixtures/district/preregistration.json");
pub const FROZEN_HASH: &str = "79e93eb3b843c582";
pub const RESULT: &str = include_str!("../fixtures/district/result.json");

/// The district the sample button opens: the lowest seed that holds gold and
/// whose first target is a hit (the pre-registration's `sample_on_screen`).
pub const SEED: u64 = 1;

/// The tables the district answers; the sample's other tables are invented.
pub const TABLES: [&str; 7] = [
    "soil",
    "geophysics",
    "hvsr",
    "collars",
    "surveys",
    "assays",
    "qaqc",
];

/// A measurement stream for one kind of request, so one survey's noise does
/// not move with another's.
fn stream(d: &District, kind: u64) -> SplitMix64 {
    SplitMix64::new(d.seed.wrapping_mul(1_000_003) ^ kind)
}

/// Soil lines every 150 m, stations every 50 m, none in the reserve.
fn soil(d: &District) -> Table {
    let mut r = stream(d, 1);
    let mut t = Table::new(
        "soil",
        "Soil samples on east–west lines (ppb gold, ppm arsenic)",
        &["sample_id", "x", "y", "au_ppb", "as_ppm", "line"],
    );
    let (mut n, mut line) = (0, 0);
    let mut y = 75.0;
    while y < mine_deck_engines::district::HEIGHT {
        line += 1;
        let mut x = 25.0;
        while x < mine_deck_engines::district::WIDTH {
            if !d.in_reserve(x, y) {
                n += 1;
                let (au, ars) = d.soil(x, y, &mut r);
                t.push(vec![
                    format!("SL{n:05}"),
                    fmt_cell(x),
                    fmt_cell(y),
                    format!("{au:.1}"),
                    format!("{ars:.1}"),
                    format!("L{line:02}"),
                ]);
            }
            x += 50.0;
        }
        y += 150.0;
    }
    t
}

/// Ground magnetics on a 100 m grid, outside the reserve.
fn magnetics(d: &District) -> Table {
    let mut r = stream(d, 2);
    let mut t = Table::new(
        "geophysics",
        "Ground magnetic survey on a 100 m grid (total magnetic intensity, nT)",
        &["x", "y", "kind", "value"],
    );
    for j in 0..30 {
        for i in 0..40 {
            let (x, y) = (50.0 + 100.0 * f64::from(i), 50.0 + 100.0 * f64::from(j));
            if !d.in_reserve(x, y) {
                t.push(vec![
                    fmt_cell(x),
                    fmt_cell(y),
                    "mag".into(),
                    format!("{:.1}", d.mag_reading(x, y, &mut r)),
                ]);
            }
        }
    }
    t
}

/// Passive-seismic stations every 250 m; every 32nd has an auger depth.
fn hvsr(d: &District) -> Table {
    let mut r = stream(d, 3);
    let mut t = Table::new(
        "hvsr",
        "Passive seismic (HVSR) stations: resonance frequency, and depth where a hole proved it",
        &["station", "x", "y", "f0_hz", "depth_m"],
    );
    let mut n = 0;
    for j in 0..12 {
        for i in 0..16 {
            let (x, y) = (125.0 + 250.0 * f64::from(i), 125.0 + 250.0 * f64::from(j));
            let (f0, depth) = d.hvsr(x, y, &mut r);
            let hole = n % 32 == 5;
            n += 1;
            t.push(vec![
                format!("HV{n:03}"),
                fmt_cell(x),
                fmt_cell(y),
                format!("{f0:.3}"),
                if hole {
                    format!("{depth:.1}")
                } else {
                    String::new()
                },
            ]);
        }
    }
    t
}

/// The surveys a company runs before it drills.
fn surveys(d: &District) -> Vec<Table> {
    vec![soil(d), magnetics(d), hvsr(d)]
}

/// The Discovery page's first target at its default settings: the target
/// with the highest mean score.
pub fn first_target(p: &Project) -> Option<(f64, f64)> {
    let s = crate::discovery::Settings::from(&HashMap::new());
    let r = crate::discovery::run(p, &s)?;
    crate::discovery::strongest(&r.targets).map(|t| (t.x, t.y))
}

/// The mapped shear nearest to a point.
pub fn nearest_shear(d: &District, x: f64, y: f64) -> Shear {
    *d.shears
        .iter()
        .min_by(|a, b| a.trace_distance(x, y).total_cmp(&b.trace_distance(x, y)))
        .expect("every district has shears")
}

/// The pre-registered pattern on a target: nine sections 40 m apart across
/// the nearest shear, collars 45, 110 and 175 m to the dip side (175 on even
/// sections), at −55° towards the trace.
fn drill(d: &District, target: (f64, f64)) -> Vec<Table> {
    let mut rng = stream(d, 4);
    let mut collars = Table::new(
        "collars",
        "Drillhole collars: position, planned direction and depth",
        &[
            "hole_id", "x", "y", "z", "azimuth", "dip", "depth", "type", "status",
        ],
    );
    let mut surveys = Table::new(
        "surveys",
        "Downhole surveys: azimuth and dip at depth",
        &["hole_id", "depth", "azimuth", "dip"],
    );
    let mut assays = Table::new(
        "assays",
        "Sample intervals and gold assays (g/t = ppm)",
        &[
            "hole_id",
            "sample_id",
            "from",
            "to",
            "au_ppm",
            "domain",
            "batch",
        ],
    );
    let mut qaqc = Table::new(
        "qaqc",
        "Control samples inserted in each lab batch",
        &[
            "control_id",
            "batch",
            "type",
            "standard",
            "value",
            "certified",
            "sd",
            "detection_limit",
            "original_id",
            "original_value",
        ],
    );
    let s = nearest_shear(d, target.0, target.1);
    let (along0, _) = s.frame(target.0, target.1);
    let drill_az = (s.strike() + 270.0).rem_euclid(360.0);
    let dip0: f64 = -55.0;
    let crms = [
        ("GLD-LOW", 0.52, 0.03),
        ("GLD-MED", 1.85, 0.08),
        ("GLD-HIGH", 5.21, 0.20),
    ];
    let (mut hole_n, mut sample_n, mut batch_n, mut in_batch, mut control_n) = (0, 0, 0, 0, 0);
    let mut since_dup = 0;
    for sec in 0..9 {
        let along = along0 + f64::from(sec - 4) * 40.0;
        for (k, h0) in [45.0, 110.0, 175.0].into_iter().enumerate() {
            if sec % 2 == 1 && k == 2 {
                continue;
            }
            hole_n += 1;
            let hole_id = format!("SD{hole_n:03}");
            let (x, y) = s.at(along, h0);
            let z = d.surface(x, y);
            let to_plane = h0
                / (dip0.abs().to_radians().cos()
                    + dip0.abs().to_radians().sin() / s.dip_deg.to_radians().tan());
            let depth = (to_plane + 45.0 + 10.0 * rng.next_f64()).round();
            collars.push(vec![
                hole_id.clone(),
                format!("{x:.1}"),
                format!("{y:.1}"),
                format!("{z:.1}"),
                format!("{drill_az:.1}"),
                format!("{dip0:.1}"),
                fmt_cell(depth),
                "DD".into(),
                "drilled".into(),
            ]);
            let stations: Vec<Station> = (0..=(depth as i64 / 30))
                .map(|i| Station {
                    depth: i as f64 * 30.0,
                    azimuth: drill_az,
                    dip: dip0,
                })
                .collect();
            for st in &stations {
                surveys.push(vec![
                    hole_id.clone(),
                    fmt_cell(st.depth),
                    format!("{drill_az:.1}"),
                    format!("{dip0:.1}"),
                ]);
            }
            let hole = Hole::desurvey(
                Collar {
                    at: Xyz { x, y, z },
                    azimuth: drill_az,
                    dip: dip0,
                },
                &stations,
            );
            let mut from = 0.0;
            while from < depth {
                let to = (from + 1.0f64).min(depth);
                let p = hole.at((from + to) / 2.0);
                let below = d.surface(p.x, p.y) - p.z;
                let au = (d.assay(p.x, p.y, below, &mut rng) * 1000.0).round() / 1000.0;
                sample_n += 1;
                in_batch += 1;
                if in_batch > 60 || batch_n == 0 {
                    batch_n += 1;
                    in_batch = 1;
                }
                let batch = format!("B{batch_n:03}");
                let sample_id = format!("S{sample_n:05}");
                let weathered = d.regolith_depth(p.x, p.y);
                let domain = if below < weathered {
                    "OX"
                } else if below < weathered + 20.0 {
                    "TR"
                } else {
                    "FR"
                };
                assays.push(vec![
                    hole_id.clone(),
                    sample_id.clone(),
                    fmt_cell(from),
                    fmt_cell(to),
                    if au < 0.005 {
                        "<0.005".into()
                    } else {
                        fmt_cell(au)
                    },
                    domain.into(),
                    batch.clone(),
                ]);
                // Controls: a standard every 25, a blank every 40, a duplicate every 30.
                let mut control = |row: [String; 9]| {
                    control_n += 1;
                    let mut r = vec![format!("C{control_n:04}")];
                    r.extend(row);
                    qaqc.push(r);
                };
                if sample_n % 25 == 0 {
                    let (name, cert, sd) = crms[(sample_n / 25) % 3];
                    // Batches 38–41 read high: a lab drift to find.
                    let drift = if (38..=41).contains(&batch_n) {
                        1.6 * sd
                    } else {
                        0.0
                    };
                    let mut v = cert + drift + sd * 0.9 * rng.next_normal();
                    if batch_n == 17 && name == "GLD-HIGH" {
                        v = cert - 4.2 * sd; // a failed standard
                    }
                    control([
                        batch.clone(),
                        "CRM".into(),
                        name.into(),
                        format!("{v:.3}"),
                        fmt_cell(cert),
                        fmt_cell(sd),
                        String::new(),
                        String::new(),
                        String::new(),
                    ]);
                }
                if sample_n % 40 == 0 {
                    let v = if batch_n == 23 || batch_n == 52 {
                        0.06 + 0.03 * rng.next_f64()
                    } else {
                        0.0025 + 0.004 * rng.next_f64()
                    };
                    control([
                        batch.clone(),
                        "BLANK".into(),
                        "BLK-QTZ".into(),
                        format!("{v:.4}"),
                        String::new(),
                        String::new(),
                        "0.005".into(),
                        String::new(),
                        String::new(),
                    ]);
                }
                since_dup += 1;
                if since_dup >= 30 && au > 0.05 {
                    since_dup = 0;
                    let v = au * mine_deck_engines::district::lognormal(&mut rng, 0.18);
                    control([
                        batch.clone(),
                        "DUP".into(),
                        "field duplicate".into(),
                        format!("{v:.3}"),
                        String::new(),
                        String::new(),
                        String::new(),
                        sample_id.clone(),
                        fmt_cell(au),
                    ]);
                }
                from = to;
            }
        }
    }
    vec![collars, surveys, assays, qaqc]
}

/// A project holding only what the district answers, and the first target
/// the holes went to.
pub fn project(seed: u64) -> (Project, Option<(f64, f64)>) {
    let d = District::new(seed);
    let mut p = Project::from_parts(
        format!("Sample district {seed}"),
        true,
        surveys(&d),
        Default::default(),
        Vec::new(),
    );
    p.district = Some(d.clone());
    let t1 = first_target(&p);
    if let Some(t) = t1 {
        p.tables.extend(drill(&d, t));
    }
    (p, t1)
}

/// The sample's tables, made once: what the district answers, and the
/// invented mine returns and clay on the same ground.
pub fn tables() -> (Vec<Table>, Vec<Table>) {
    static MADE: OnceLock<(Vec<Table>, Vec<Table>)> = OnceLock::new();
    MADE.get_or_init(|| {
        let (p, t1) = project(SEED);
        let d = p.district.as_ref().expect("a district");
        let invented = crate::demo::tables(d, t1.expect("the sample has a first target"));
        (p.tables, invented)
    })
    .clone()
}

// ------------------------------------------------------------------ Score

/// The score the pre-registration asks for. It runs only from the slow test
/// that pins `fixtures/district/result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use mine_deck_engines::{economics, twins};
    use serde_json::json;

    /// A hit: the first target within this distance of a shoot's footprint, m.
    const HIT_M: f64 = 200.0;

    /// The scored seeds.
    pub const SEEDS: std::ops::RangeInclusive<u64> = 1..=200;

    /// One district's score.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Scored {
        pub seed: u64,
        pub gold: bool,
        pub t1: Option<(f64, f64)>,
        pub hit: bool,
        pub chance: f64,
        /// P10, P50 and P90 of contained gold above cut-off, g.
        pub range: [f64; 3],
        /// True contained gold above cut-off in the same blocks, g.
        pub truth: f64,
    }

    /// True gold above cut-off in the estimated blocks: each block's grade is the
    /// mean of 4 × 4 × 2 points.
    fn true_metal(d: &District, m: &crate::project::Model, cutoff: f64, density: f64) -> f64 {
        let b = &m.blocks;
        let mut metal = 0.0;
        for (n, g) in m.grades.iter().enumerate() {
            if g.is_none() {
                continue;
            }
            let (cx, cy, cz) = b.centre(n);
            let mut sum = 0.0;
            for k in 0..2 {
                for j in 0..4 {
                    for i in 0..4 {
                        let x = cx + b.dx * ((f64::from(i) + 0.5) / 4.0 - 0.5);
                        let y = cy + b.dy * ((f64::from(j) + 0.5) / 4.0 - 0.5);
                        let z = cz + b.dz * ((f64::from(k) + 0.5) / 2.0 - 0.5);
                        sum += d.grade(x, y, d.surface(x, y) - z);
                    }
                }
            }
            let g = sum / 32.0;
            if g >= cutoff {
                metal += g * b.volume() * density;
            }
        }
        metal
    }

    pub fn score(seed: u64) -> Scored {
        let (p, t1) = project(seed);
        let d = p.district.clone().expect("a district");
        let hit = t1.is_some_and(|(x, y)| {
            d.shoots
                .iter()
                .any(|s| d.footprint_distance(s, x, y) <= HIT_M)
        });
        let s = crate::exploration::Settings::from(&HashMap::new());
        let m = p.model();
        let mut metal: Vec<f64> =
            crate::exploration::realisations(&m, s.cutoff, s.density, s.density_sd, s.volume_sd)
                .iter()
                .map(|r| r.metal)
                .collect();
        metal.sort_by(f64::total_cmp);
        let q = |f: f64| {
            if metal.is_empty() {
                0.0
            } else {
                economics::percentile(&metal, f)
            }
        };
        Scored {
            seed,
            gold: d.holds_gold(),
            t1,
            hit,
            chance: if d.holds_gold() {
                d.chance_share(HIT_M, 50.0)
            } else {
                0.0
            },
            range: [q(0.1), q(0.5), q(0.9)],
            truth: true_metal(&d, &m, s.cutoff, s.density),
        }
    }

    fn band(k: usize, n: usize) -> Value {
        let b = twins::wilson(k, n);
        json!({ "k": k, "n": n, "lo": round(b.lo, 3), "hi": round(b.hi, 3) })
    }

    fn round(v: f64, places: i32) -> f64 {
        let f = 10f64.powi(places);
        (v * f).round() / f
    }

    /// The report the pre-registration asks for, over these scores.
    pub fn result_json(rows: &[Scored]) -> Value {
        let gold: Vec<&Scored> = rows.iter().filter(|r| r.gold).collect();
        let barren: Vec<&Scored> = rows.iter().filter(|r| !r.gold).collect();
        let hits = gold.iter().filter(|r| r.hit).count();
        let covered = |r: &&&Scored| r.range[0] <= r.truth && r.truth <= r.range[2];
        let (hit_rows, other): (Vec<&Scored>, Vec<&Scored>) = rows.iter().partition(|r| r.hit);
        let mut ratio: Vec<f64> = hit_rows
            .iter()
            .filter(|r| r.truth > 0.0)
            .map(|r| r.range[1] / r.truth)
            .collect();
        ratio.sort_by(f64::total_cmp);
        let sample = rows.iter().find(|r| r.gold && r.hit).map(|r| r.seed);
        json!({
            "preregistration_hash": FROZEN_HASH,
            "districts": rows.len(),
            "hit_rate": band(hits, gold.len()),
            "chance_rate": round(gold.iter().map(|r| r.chance).sum::<f64>() / gold.len().max(1) as f64, 3),
            "barren_t1": band(barren.iter().filter(|r| r.t1.is_some()).count(), barren.len()),
            "range_coverage_hit": band(hit_rows.iter().filter(covered).count(), hit_rows.len()),
            "range_coverage_other": band(other.iter().filter(covered).count(), other.len()),
            "bias_median": if ratio.is_empty() { Value::Null } else { json!(round(economics::percentile(&ratio, 0.5), 3)) },
            "sample_seed": sample,
            "rows": rows.iter().map(|r| json!({
                "seed": r.seed,
                "gold": r.gold,
                "hit": r.hit,
                "t1": r.t1.map(|(x, y)| [x, y]),
                "p10_g": round(r.range[0], 0),
                "p50_g": round(r.range[1], 0),
                "p90_g": round(r.range[2], 0),
                "true_g": round(r.truth, 0),
            })).collect::<Vec<_>>(),
        })
    }
}

/// The pinned result.
pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned result parses")
}

fn share(v: &Value) -> String {
    format!(
        "{:.0}% ({} of {}; 95% {:.0}–{:.0}%)",
        v["k"].as_f64().unwrap_or(0.0) / v["n"].as_f64().unwrap_or(1.0).max(1.0) * 100.0,
        v["k"],
        v["n"],
        v["lo"].as_f64().unwrap_or(0.0) * 100.0,
        v["hi"].as_f64().unwrap_or(0.0) * 100.0
    )
}

/// How we know (H8): the sample district's score over 200 districts.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let shared: Vec<&str> = pre["shared_with_the_deck"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    html! {
        h1 { "The sample district scores the deck " (badge("synthetic")) }
        p.lede { "Two hundred simulated licences, each with a hidden answer. Half hold gold; half are barren. The deck ran its own steps on each one, and the answer was opened only after. The rules were frozen first (hash " code { (FROZEN_HASH) } ")." }
        div {
            div.card {
                h2 { "Step 4: does the first target sit on gold?" }
                table.t { tbody {
                    tr { td { "Gold districts where the first target is within 200 m of a shoot" } td.n { b { (share(&r["hit_rate"])) } } }
                    tr { td { "The same, for a target picked at random" } td.n { (format!("{:.0}%", r["chance_rate"].as_f64().unwrap_or(0.0) * 100.0)) } }
                    tr { td { "Barren districts where the page still names a first target" } td.n { (share(&r["barren_t1"])) } }
                } }
                p.small.muted { "The map ranks each clue within the licence, so it always finds a best spot, even on barren ground. Absolute thresholds (E38, slice S4) are what can say \"nothing here\"." }
            }
            div.card style="margin-top:14px" {
                h2 { "Step 6: does the range hold the true gold?" }
                table.t { tbody {
                    tr { td { "P10–P90 holds the truth, first target on gold" } td.n { b { (share(&r["range_coverage_hit"])) } } }
                    tr { td { "P10–P90 holds the truth, first target off gold" } td.n { (share(&r["range_coverage_other"])) } }
                    tr { td { "Median P50 ÷ true gold, first target on gold" } td.n { (r["bias_median"].as_f64().map_or("—".into(), |v| format!("{v:.2}"))) } }
                } }
                p.small.muted { "A fair 80% range holds the truth 80% of the time. The range comes from the Exploration page's realisations of density, volume and mean grade." }
            }
        }
        div.card style="margin-top:14px" {
            h2 { "What the district shares with the deck" }
            ul { @for s in &shared { li { (s) } } }
            p.small.muted { "The sample button opens district " (SEED) ": the lowest seed that holds gold and whose first target is a hit, so the later steps have something to show. The score above covers all 200." }
            p.small.muted { "Run history: the first run found that E10 fitted the vein plane through background (77° dip against a true 63°). After that fix (commit 4ffbdfc) the range held the truth in 77 of 87 hits, against 82 before; the first-target results do not use kriging and did not change. The second run found that E10 looked for pairs across the vein only within 22.5° of its normal. The holes cross the vein further off the normal than that, so no short pairs were found, the range across the vein took the full range, and on the sample kriging lost to inverse distance (correlation 0.54 against 0.61). It now looks within 45°: the range holds the truth in 82 of 87 hits, and on the sample kriging beats inverse distance (0.84 against 0.61). This page shows the run after both fixes." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::score::{result_json, score, Scored, SEEDS};
    use super::*;

    #[test]
    fn the_preregistration_is_unchanged_since_the_freeze() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    #[test]
    fn the_sample_holds_only_district_tables_and_its_holes_sit_on_the_first_target() {
        let (p, t1) = project(SEED);
        let names: Vec<&str> = p.tables.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, TABLES);
        let (tx, ty) = t1.expect("a first target");
        let collars = crate::discovery::collars(&p);
        assert_eq!(collars.len(), 23);
        assert!(collars.iter().all(|(x, y)| (x - tx).hypot(y - ty) < 450.0));
        // Nothing sampled in the reserve.
        let d = p.district.as_ref().unwrap();
        let soil = p.table("soil").unwrap();
        assert!(soil.rows.iter().all(|r| {
            let (x, y) = (r[1].parse().unwrap(), r[2].parse().unwrap());
            !d.in_reserve(x, y)
        }));
    }

    #[test]
    fn the_sample_seed_is_the_lowest_gold_hit() {
        let r = result();
        assert_eq!(r["sample_seed"].as_u64(), Some(SEED));
        assert_eq!(r["rows"].as_array().map(Vec::len), Some(200));
        for row in r["rows"].as_array().unwrap() {
            if row["seed"].as_u64() == Some(SEED) {
                break;
            }
            assert!(!(row["gold"] == true && row["hit"] == true));
        }
    }

    #[test]
    fn the_sample_scores_as_the_pinned_row() {
        let pinned = result();
        let now = result_json(&[score(SEED)]);
        let row = pinned["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["seed"].as_u64() == Some(SEED))
            .unwrap();
        assert_eq!(&now["rows"][0], row);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored district`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    #[ignore]
    fn the_saved_district_result_is_what_the_run_gives() {
        let rows: Vec<Scored> = SEEDS.map(score).collect();
        let now = serde_json::to_string_pretty(&result_json(&rows)).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/district/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
