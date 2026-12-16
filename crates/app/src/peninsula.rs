//! Malaysia: E5 learned from real gold sites on public data.
//!
//! Unlike the demo tenement, nothing here is invented. The cells, the layers
//! and the sites come from `tools/peninsula/build.py` (sources in
//! `crates/app/data/SOURCES.md`). The engine (`learn`) fits a logistic
//! regression to where gold is known on the peninsula and is tested by hiding
//! each group of sites in turn. Sabah and Sarawak are scored but not trained
//! on: their gold is of other kinds, so their sites test the model, and ground
//! unlike any it learned from is marked outside its area of applicability.

use std::sync::OnceLock;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::learn::{self, Fit, HeldOut, Problem};
use serde_json::Value;

use crate::layout::{badge, stat};
use crate::space::{key, space, tool, trust, Space};
use crate::store::parse_csv;

/// Grid of the build: west and north edges, cell size (degrees), size.
pub const LON0: f64 = 99.6;
pub const LAT1: f64 = 7.5;
pub const CELL: f64 = 0.025;
pub const NX: usize = 792;
pub const NY: usize = 268;
/// Cells west of this longitude are the peninsula, where the model trains.
pub const TRAIN_LON: f64 = 105.0;
/// Sites closer than this (km) form one group, hidden together.
pub const LINK_KM: f64 = 25.0;
/// Ground this close (km) to a hidden group is left out of the refit.
pub const BUFFER_KM: f64 = 25.0;
/// L2 penalty on the feature weights.
pub const L2: f64 = 10.0;
/// Bootstrap refits for the spread.
pub const BOOT: u32 = 40;
/// Top shares of the ground the areas are tried at; the first is the rule.
pub const TOPS: [f64; 3] = [0.05, 0.03, 0.07];
/// How far (km) the traced suture may be wrong.
pub const SUTURE_ERROR_KM: f64 = 10.0;
/// How far (km) the areas are tried with the suture moved. The first is the
/// rule; `SOURCES.md` gives the trace as good to 10 to 15 km.
pub const SUTURE_TRIES_KM: [f64; 2] = [SUTURE_ERROR_KM, 15.0];
/// The hold-out with the site groups moved to random ground: `counts[k]`
/// runs caught k hidden sites in the best 20%. Written by
/// `the_saved_moved_site_runs_are_what_the_run_gives`.
const MOVED_RUNS: &str = include_str!("../fixtures/e5_moved_sites/result.json");

/// The chance that sites on random ground score at least `k` hidden sites in
/// the best 20%. One is added to the hits and to the runs, so a score that
/// no run reached reads as "under 1 in 201", not as zero.
pub fn luck(k: usize) -> f64 {
    let v: Value = serde_json::from_str(MOVED_RUNS).expect("moved-site runs parse");
    let c: Vec<f64> = v["counts"]
        .as_array()
        .expect("counts")
        .iter()
        .map(|x| x.as_f64().expect("count"))
        .collect();
    (c[k.min(c.len())..].iter().sum::<f64>() + 1.0) / (c.iter().sum::<f64>() + 1.0)
}

/// What each feature is, as the page names it.
pub const FEATURES: [(&str, &str); 9] = [
    (
        "Elevation",
        "mean height of the cell, log of metres (Copernicus GLO-90)",
    ),
    (
        "Slope",
        "mean slope in the cell, degrees (Copernicus GLO-90)",
    ),
    (
        "Relief",
        "spread of heights inside the cell, log of metres (Copernicus GLO-90)",
    ),
    (
        "Distance to granite",
        "to the nearest mapped granite or other intrusion, log of km (world geology map)",
    ),
    (
        "Palaeozoic sediments",
        "cell on Palaeozoic sedimentary rocks (world geology map)",
    ),
    (
        "Mesozoic granite",
        "cell on Mesozoic intrusive rocks (world geology map)",
    ),
    (
        "Mesozoic sediments",
        "cell on Mesozoic sedimentary rocks (world geology map)",
    ),
    (
        "Distance to the suture",
        "to the Bentong–Raub suture, log of km (traced from a published map; not used in Borneo)",
    ),
    (
        "North–south grain",
        "whether ridges and valleys within 4 km run north–south (Copernicus GLO-90)",
    ),
];
const UNITS: [&str; 3] = [
    "Paleozoic sedimentary rocks",
    "Mesozoic intrusive rocks",
    "Mesozoic sedimentary rocks",
];

/// One land cell.
pub struct Cell {
    pub i: usize,
    pub j: usize,
    pub lon: f64,
    pub lat: f64,
    pub x: Vec<f64>,
    pub mag_missing: bool,
    /// On the peninsula, where the model trains.
    pub train: bool,
}

/// One known gold site.
pub struct Site {
    pub name: String,
    pub lon: f64,
    pub lat: f64,
    pub status: String,
    pub source: String,
    pub cell: usize,
}

/// A place the model ranks high that no listed site is near.
pub struct Lead {
    pub lon: f64,
    pub lat: f64,
    pub rank: f64,
    pub sd: f64,
    pub near: String,
    pub near_km: f64,
}

/// Everything the page shows, computed once.
pub struct Model {
    pub cells: Vec<Cell>,
    pub sites: Vec<Site>,
    pub fit: Fit,
    pub held: HeldOut,
    /// Rank of each cell among the cells of its own region (0 = best).
    pub rank: Vec<f64>,
    /// Spread of each training cell's rank (NaN in Sabah and Sarawak).
    pub boot_sd: Vec<f64>,
    pub leads: Vec<Lead>,
    /// Inside the area of applicability (always, for training cells).
    pub inside: Vec<bool>,
    /// Known sites in Sabah and Sarawak, and each one's rank there.
    pub east_sites: Vec<Site>,
    pub east_rank: Vec<f64>,
    /// Hidden sites in the best 20% with the suture moved by its error: fewest, most.
    pub moved: (usize, usize),
    /// For each distance in [`SUTURE_TRIES_KM`], each cell's worst rank with the
    /// suture as traced and moved both ways (NaN in Sabah and Sarawak).
    pub worst: Vec<Vec<f64>>,
    /// For each share in [`TOPS`], how often the refits put the cell in it.
    pub often: Vec<Vec<f64>>,
}

pub(crate) fn km(lon: f64, lat: f64) -> (f64, f64) {
    (
        (lon - 102.0) * 111.32 * 4.0f64.to_radians().cos(),
        lat * 110.57,
    )
}

const CELLS_CSV: &str = include_str!("../data/malaysia.csv");
const SITES_CSV: &str = include_str!("../data/malaysia_sites.csv");
const SUTURE_CSV: &str = include_str!("../data/suture.csv");

/// Distance (km) from a point to the traced Bentong–Raub suture.
fn suture_km(lon: f64, lat: f64) -> f64 {
    static LINE: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    let line = LINE.get_or_init(|| {
        let (_, rows) = parse_csv(SUTURE_CSV).expect("suture.csv");
        rows.iter()
            .map(|r| km(r[1].parse().expect("lon"), r[0].parse().expect("lat")))
            .collect()
    });
    let p = km(lon, lat);
    line.windows(2)
        .map(|w| {
            let (ax, ay) = w[0];
            let (dx, dy) = (w[1].0 - ax, w[1].1 - ay);
            let t = (((p.0 - ax) * dx + (p.1 - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (p.0 - ax - t * dx).hypot(p.1 - ay - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

fn load() -> Model {
    let (head, rows) = parse_csv(CELLS_CSV).expect("malaysia.csv");
    let col = |n: &str| head.iter().position(|h| h == n).expect("column");
    let (ci, cj, ce, cs, cr, cm, cg, cgeo) = (
        col("i"),
        col("j"),
        col("elev_m"),
        col("slope_deg"),
        col("relief_m"),
        col("mag_nt"),
        col("granite_km"),
        col("geology"),
    );
    let cns = col("ns_grain");
    let f = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    let mut cells = Vec::with_capacity(rows.len());
    for r in &rows {
        let (i, j): (usize, usize) = (r[ci].parse().expect("i"), r[cj].parse().expect("j"));
        let geology = r[cgeo].clone();
        let mut x = vec![
            f(&r[ce]).max(1.0).ln(),
            f(&r[cs]),
            f(&r[cr]).ln_1p(),
            f(&r[cg]).ln_1p(),
        ];
        x.extend(UNITS.iter().map(|u| if geology == *u { 1.0 } else { 0.0 }));
        if x.iter().any(|v| !v.is_finite()) {
            continue;
        }
        let lon = LON0 + (i as f64 + 0.5) * CELL;
        x.push(suture_km(lon, LAT1 - (j as f64 + 0.5) * CELL).ln_1p());
        x.push(f(&r[cns]));
        cells.push(Cell {
            i,
            j,
            lon,
            lat: LAT1 - (j as f64 + 0.5) * CELL,
            x,
            mag_missing: !f(&r[cm]).is_finite(),
            train: lon < TRAIN_LON,
        });
    }
    // The suture is the peninsula's: elsewhere the clue sits at its mean and says nothing.
    let home: Vec<f64> = cells.iter().filter(|c| c.train).map(|c| c.x[7]).collect();
    let mean = home.iter().sum::<f64>() / home.len() as f64;
    for c in cells.iter_mut().filter(|c| !c.train) {
        c.x[7] = mean;
    }
    let mut at = vec![None; NX * NY];
    for (k, c) in cells.iter().enumerate() {
        at[c.j * NX + c.i] = Some(k);
    }
    let (sh, srows) = parse_csv(SITES_CSV).expect("sites");
    let sc = |n: &str| sh.iter().position(|h| h == n).expect("column");
    let (sites, east_sites): (Vec<Site>, Vec<Site>) = srows
        .iter()
        .filter_map(|r| {
            let (lon, lat) = (f(&r[sc("lon")]), f(&r[sc("lat")]));
            let (i, j) = (
                ((lon - LON0) / CELL) as usize,
                ((LAT1 - lat) / CELL) as usize,
            );
            let cell = (i < NX && j < NY).then(|| at[j * NX + i]).flatten()?;
            Some(Site {
                name: r[sc("name")].trim().to_string(),
                lon,
                lat,
                status: r[sc("status")].trim().to_string(),
                source: r[sc("source")].clone(),
                cell,
            })
        })
        .partition(|s| cells[s.cell].train);
    // Train on the peninsula only: `tr` maps a training row to its cell.
    let tr: Vec<usize> = (0..cells.len()).filter(|&k| cells[k].train).collect();
    let mut row = vec![usize::MAX; cells.len()];
    for (r, &k) in tr.iter().enumerate() {
        row[k] = r;
    }
    let pb = Problem {
        x: tr.iter().map(|&k| cells[k].x.clone()).collect(),
        xy: tr.iter().map(|&k| km(cells[k].lon, cells[k].lat)).collect(),
        sites: sites.iter().map(|s| row[s.cell]).collect(),
        l2: L2,
    };
    let fit = pb.fit_all().expect("fit");
    let held = learn::held_out(&pb, LINK_KM, BUFFER_KM).expect("held out");
    let spread = learn::bootstrap(&pb, LINK_KM, BOOT, 20_261_206, &TOPS).expect("bootstrap");
    // A peninsula value for every cell of the map; Borneo has none.
    let on_map = |v: &[f64]| {
        let mut all = vec![f64::NAN; cells.len()];
        for (&k, &v) in tr.iter().zip(v) {
            all[k] = v;
        }
        all
    };
    let boot_sd = on_map(&spread.sd);
    let often = spread.often.iter().map(|v| on_map(v)).collect();
    // Rank each region's cells among themselves.
    let mut rank = vec![0.0; cells.len()];
    for region in [true, false] {
        let ks: Vec<usize> = (0..cells.len())
            .filter(|&k| cells[k].train == region)
            .collect();
        let r = learn::ranks(
            &ks.iter()
                .map(|&k| fit.score(&cells[k].x))
                .collect::<Vec<_>>(),
        );
        for (&k, v) in ks.iter().zip(r) {
            rank[k] = v;
        }
    }
    let east_rank = east_sites.iter().map(|s| rank[s.cell]).collect();
    // The same test with the suture moved west, then east, by how far it may be wrong.
    let best = |h: &HeldOut| (h.captured(0.20) * sites.len() as f64).round() as usize;
    let mut moved = (best(&held), best(&held));
    let shifted = |east_km: f64| {
        let d = east_km / (111.32 * 4.0f64.to_radians().cos());
        let mut other = pb.clone();
        for (row, &k) in other.x.iter_mut().zip(&tr) {
            row[7] = suture_km(cells[k].lon - d, cells[k].lat).ln_1p();
        }
        other
    };
    // Each cell's worst rank with the suture as traced and moved by `km`.
    let worst_at = |km: f64| {
        let mut worst: Vec<f64> = tr.iter().map(|&k| rank[k]).collect();
        for east_km in [-km, km] {
            let other = shifted(east_km);
            let f = other.fit_all().expect("fit");
            let r = learn::ranks(&other.x.iter().map(|x| f.score(x)).collect::<Vec<_>>());
            for (w, v) in worst.iter_mut().zip(r) {
                *w = w.max(v);
            }
        }
        on_map(&worst)
    };
    let worst = SUTURE_TRIES_KM.iter().map(|&km| worst_at(km)).collect();
    for east_km in [-SUTURE_ERROR_KM, SUTURE_ERROR_KM] {
        let other = shifted(east_km);
        let n = best(&learn::held_out(&other, LINK_KM, BUFFER_KM).expect("held out"));
        moved = (moved.0.min(n), moved.1.max(n));
    }
    // Area of applicability; training folds are one-degree squares.
    let east: Vec<usize> = (0..cells.len()).filter(|&k| !cells[k].train).collect();
    let folds: Vec<usize> = tr
        .iter()
        .map(|&k| (cells[k].lon.floor() as usize) * 100 + cells[k].lat.floor() as usize)
        .collect();
    let target: Vec<Vec<f64>> = east.iter().map(|&k| cells[k].x.clone()).collect();
    let aoa = learn::applicability(&pb.x, &folds, &target, &fit).expect("applicability");
    let mut inside = vec![true; cells.len()];
    for (&k, i) in east.iter().zip(aoa.inside()) {
        inside[k] = i;
    }
    // Leads: best ground at least 20 km from any listed site and 25 km apart.
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by(|&a, &b| rank[a].total_cmp(&rank[b]));
    let mut leads: Vec<Lead> = Vec::new();
    for k in order {
        if !cells[k].train {
            continue;
        }
        if rank[k] > 0.10 || leads.len() == 8 {
            break;
        }
        let p = km(cells[k].lon, cells[k].lat);
        let d = |q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1);
        let (near, near_km) = sites
            .iter()
            .map(|s| (s, d(km(s.lon, s.lat))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or((String::new(), f64::INFINITY), |(s, x)| (s.name.clone(), x));
        let square = |lon: f64, lat: f64| (lon.floor() as i32, lat.floor() as i32);
        let crowded = leads
            .iter()
            .filter(|l| square(l.lon, l.lat) == square(cells[k].lon, cells[k].lat))
            .count()
            >= 2;
        if near_km < 20.0 || crowded || leads.iter().any(|l| d(km(l.lon, l.lat)) < 25.0) {
            continue;
        }
        leads.push(Lead {
            lon: cells[k].lon,
            lat: cells[k].lat,
            rank: rank[k],
            sd: boot_sd[k],
            near,
            near_km,
        });
    }
    Model {
        cells,
        sites,
        fit,
        held,
        rank,
        boot_sd,
        leads,
        inside,
        east_sites,
        east_rank,
        moved,
        worst,
        often,
    }
}

/// The model, built on first use.
pub fn model() -> &'static Model {
    static M: OnceLock<Model> = OnceLock::new();
    M.get_or_init(load)
}

/// The map's data for `space.js`: every cell and site with the engine's own
/// numbers. `found[k]` is how many hidden sites the best k% of ground holds.
pub fn json() -> Value {
    let m = model();
    let n = m.sites.len() as f64;
    let r4 = |v: f64| (v * 1e4).round() / 1e4;
    let cells: Vec<Value> = m
        .cells
        .iter()
        .enumerate()
        .map(|(k, c)| {
            // [i, j, height m, rank, spread of the rank, inside what was learned]
            serde_json::json!([
                c.i,
                c.j,
                c.x[0].exp().round(),
                r4(m.rank[k]),
                r4(m.boot_sd[k]),
                u8::from(m.inside[k])
            ])
        })
        .collect();
    let sites: Vec<Value> = m
        .sites
        .iter()
        .zip(&m.held.rank)
        .map(|(s, r)| serde_json::json!({ "name": s.name, "status": s.status, "lon": s.lon, "lat": s.lat, "rank": r4(*r) }))
        .collect();
    let east: Vec<Value> = m
        .east_sites
        .iter()
        .zip(&m.east_rank)
        .map(|(s, r)| serde_json::json!({ "name": s.name, "status": s.status, "lon": s.lon, "lat": s.lat, "rank_text": test_rank(m, s, *r) }))
        .collect();
    let leads: Vec<Value> = m
        .leads
        .iter()
        .map(|l| serde_json::json!({ "lon": l.lon, "lat": l.lat }))
        .collect();
    let t = crate::journey::target();
    serde_json::json!({
        "grid": { "nx": NX, "ny": NY, "lon0": LON0, "lat1": LAT1, "cell": CELL },
        "cells": cells,
        "sd_max": m.boot_sd.iter().copied().filter(|v| v.is_finite()).fold(0.0, f64::max),
        "found": (0..=100).map(|k| (m.held.captured(f64::from(k) / 100.0) * n).round() as u64).collect::<Vec<_>>(),
        "sites": sites,
        "east_sites": east,
        "leads": leads,
        "target": { "lon": t.lon, "lat": t.lat },
        // Where the second area starts, when there is one.
        "or_here": crate::journey::leads().get(1).map(|a| {
            let c = &m.cells[a.start()];
            serde_json::json!({ "lon": c.lon, "lat": c.lat })
        }),
        "nagos": { "lon": crate::journey::NAGOS.0, "lat": crate::journey::NAGOS.1 },
        "borders": crate::states::json(),
    })
}

/// The map screen: where to test, how far to trust it, and the tools.
pub fn screen(places: Markup) -> Markup {
    let step = crate::journey::where_to_test();
    let t = crate::journey::target();
    space(Space {
        view: "malaysia",
        source: ("real", "Real public data"),
        panel: html! {
            (places)
            h1 { "Test near " (t.near) " first" }
            p.ans { (step.answer) }
            (trust(step.confidence.level, &step.confidence.reason))
            (tool(1, "Narrow the search", "Drag left to keep only the best ground lit. The count says how many hidden gold sites it still holds.", html! {
                input #best type="range" min="2" max="100" value="100" aria-label="Share of ground to keep, best first";
                output #bestout {}
            }))
            (tool(2, "Choose what the colour means", "Where gold is likely, or how much that rank moves when the known sites are redrawn (peninsula only).", html! {
                div.chips {
                    label { input type="radio" name="colour" value="rank" checked; span { "Where gold is likely" } }
                    label { input type="radio" name="colour" value="sd"; span { "How sure we are" } }
                }
            }))
            (tool(3, "Go and look", "Press Peninsula, then click a blue number to fly to a lead: high-ranked ground with no listed mine. Click any spot to ask why.", html! {
                div.chips {
                    button type="button" data-fly="malaysia" { "All of Malaysia" }
                    button type="button" data-fly="peninsula" { "Peninsula" }
                    button type="button" data-fly="borneo" { "Sabah and Sarawak" }
                }
                p.small { "In Sabah and Sarawak a white dot is a test site. Ranks there test the model; they are not targets." }
            }))
            (tool(4, "Take it to the field", "The sample points for the first spot, as a list for the lab or a file for a handheld GPS.", html! {
                div.chips {
                    a href="/field-plan.csv" { "Sample list (CSV)" }
                    a href="/field-plan.gpx" { "GPS file (GPX)" }
                }
            }))
        },
        key: html! {
            div #key-rank {
                (key("How likely is gold?", &[("#ffe58a", "Best 2%"), ("#f2b54a", "Next best"), ("#e2702e", "Good"), ("#b23a48", "Fair"), ("#5c2a52", "Weak"), ("#2a3340", "Unlikely")]))
            }
            div #key-sd hidden {
                (key("How much the rank moves", &[("#2436a8", "Steady"), ("#2fb6c9", "Some"), ("#ffd21f", "A lot"), ("#e8283f", "Most")]))
            }
            div.muted style="margin-top:6px" { (key("Pins", &[("#e8eef4", "Known gold"), ("#2f7fd0", "Lead"), ("#05080c", "Test site, never trained on"), ("#161c24", "Grey ground: not learned")])) }
            div.muted { "Borders: Natural Earth, for orientation" }
        },
        chart: html! {
            b { "Is the map better than guessing?" }
            span.small.muted { "Blue above the dashes means yes." }
            (PreEscaped(capture_svg(&model().held)))
        },
    })
}

pub(crate) fn pct(r: f64) -> String {
    if r < 0.01 {
        "top 1%".into()
    } else {
        format!("top {:.0}%", (r * 100.0).ceil())
    }
}

/// What a test site's rank reads as when its ground is unlike the training ground.
const NO_RANK: &str = "no rank: unlike any ground the model learned from";

/// A test site's rank, or [`NO_RANK`] when the model cannot speak for its ground.
fn test_rank(m: &Model, s: &Site, r: f64) -> String {
    if m.inside[s.cell] {
        pct(r)
    } else {
        NO_RANK.into()
    }
}

/// Share of hidden sites found against share of ground searched.
fn capture_svg(h: &HeldOut) -> String {
    let (w, ht, pad) = (300.0, 200.0, 40.0);
    let px = |a: f64| pad + a * (w - pad - 8.0);
    let py = |b: f64| ht - pad + 4.0 - b * (ht - pad - 10.0);
    let mut r = h.rank.clone();
    r.sort_by(f64::total_cmp);
    let n = r.len() as f64;
    let mut d = format!("M{:.1} {:.1}", px(0.0), py(0.0));
    for (k, v) in r.iter().enumerate() {
        d += &format!(
            " L{:.1} {:.1} L{:.1} {:.1}",
            px(*v),
            py(k as f64 / n),
            px(*v),
            py((k + 1) as f64 / n)
        );
    }
    d += &format!(" L{:.1} {:.1}", px(1.0), py(1.0));
    let mut s = format!(
        r##"<svg viewBox="0 0 {w} {ht}" class="cap"><path d="M{:.1} {:.1}L{:.1} {:.1}" stroke="#8b97a8" stroke-dasharray="3 3" fill="none"/><path d="{d}" stroke="#74bdff" stroke-width="2.5" fill="none"/>"##,
        px(0.0),
        py(0.0),
        px(1.0),
        py(1.0)
    );
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        s += &format!(
            r##"<text x="{:.1}" y="{:.1}" text-anchor="middle">{:.0}%</text><text x="{:.1}" y="{:.1}" text-anchor="end">{:.0}%</text>"##,
            px(t),
            ht - pad + 16.0,
            t * 100.0,
            pad - 4.0,
            py(t) + 3.0,
            t * 100.0
        );
    }
    s += &format!(
        r##"<text x="{:.1}" y="{}" text-anchor="middle">share of the ground searched, best first</text><text x="10" y="{:.1}" transform="rotate(-90 10 {:.1})" text-anchor="middle">hidden sites found</text><line class="at" data-x0="{:.1}" data-x1="{:.1}" x1="{:.1}" x2="{:.1}" y1="{:.1}" y2="{:.1}" stroke="#e8283f" stroke-width="2"/></svg>"##,
        px(0.5),
        ht - 2.0,
        py(0.5),
        py(0.5),
        px(0.0),
        px(1.0),
        px(1.0),
        px(1.0),
        py(0.0),
        py(1.0)
    );
    s
}

/// The Peninsula section of the Discovery page.
pub fn section() -> Markup {
    let m = model();
    let h = &m.held;
    let n = m.sites.len();
    let found10 = (h.captured(0.10) * n as f64).round();
    let caught20 = h.rank.iter().filter(|&&r| r < 0.20).count();
    let mag_gap = m.cells.iter().filter(|c| c.mag_missing).count() as f64 / m.cells.len() as f64;
    // Effects: odds multiplier for one standard deviation (continuous) or for
    // being on the unit (geology), from the fit on every site.
    let effects: Vec<(&str, &str, f64)> = FEATURES
        .iter()
        .enumerate()
        .map(|(k, (name, about))| {
            let e = if (4..7).contains(&k) {
                m.fit.weights[k] / m.fit.sd[k]
            } else {
                m.fit.weights[k]
            };
            (*name, *about, e.exp())
        })
        .collect();
    let east = m.cells.iter().filter(|c| !c.train).count();
    let east_in = m
        .cells
        .iter()
        .zip(&m.inside)
        .filter(|(c, &i)| !c.train && i)
        .count();
    html! {
        section.card.real {
            div.row style="justify-content:space-between;align-items:baseline" {
                h2 style="margin:0" { "Malaysia: a gold model learned from real sites" }
                span.small.muted { (learn::ENGINE) (badge("screen")) }
            }
            p.small {
                "Real public data, nothing invented: " (n) " known gold mines and prospects (USGS), terrain from the Copernicus 90 m elevation model, the world geology map and the traced Bentong–Raub suture, on "
                (m.cells.len()) " cells of 2.8 km across the peninsula, Sabah and Sarawak. The engine learns which ground the peninsula's known gold sits on and ranks the ground of each region. "
                "To test it honestly, each group of nearby sites is hidden in turn (" (h.groups()) " groups), the model is retrained without it, and we see where the hidden sites land."
            }
            div.stats {
                (stat("Hidden sites in the best 10% of ground", &format!("{found10:.0} of {n}"), &format!("guessing finds about {:.0}", n as f64 * 0.1)))
                (stat("Hidden sites in the best 20%", &format!("{caught20} of {n}"), &format!("guessing finds about {:.0}; with the sites moved to random ground the test finds {caught20} or more about {:.0}% of the time (200 runs)", n as f64 * 0.2, luck(caught20) * 100.0)))
                (stat("Median rank of a hidden site", &pct(h.median()), "guessing gives top 50%"))
                (stat("New leads", &m.leads.len().to_string(), "best 10% of ground, 20 km from any listed site, at most 2 per degree square"))
            }
            div.grid.g2e style="margin-top:12px" {
                div {
                    h3 { "Does it work? Hidden sites against guessing" }
                    (PreEscaped(capture_svg(h)))
                    p.small.muted { "Gold line above the dashed line means the model finds hidden gold faster than searching at random. Each step is one hidden site." }
                    h3 { "What it learned" }
                    table.t {
                        thead { tr { th { "Evidence" } th.num { "Effect on the odds" } } }
                        tbody {
                            @for (name, about, x) in &effects {
                                tr title=(about) { td { (name) } td.num { @if *x >= 1.0 { (format!("×{x:.2}")) } @else { (format!("÷{:.2}", 1.0 / x)) } } }
                            }
                        }
                    }
                    p.small.muted { "Per standard deviation for terrain and distance; for a geology unit, being on it against the rest. Hover a row for the source." }
                    p.small.muted {
                        "Distance to the suture and north–south grain were added on 7 December 2026, with the pass mark fixed first: 8 of 20 hidden sites in the best 20%, up from 5. The result is exactly on the pass mark. The line is only good to about "
                        (format!("{SUTURE_ERROR_KM:.0}")) " km, and moved that far the count runs from " (m.moved.0) " to " (m.moved.1) "."
                    }
                    p.small.muted {
                        "Can open data make this test stronger? Checked on 8 December 2026: more Malaysian gold place names (GSM papers, GeoNames) all fall in groups the test already has. Thailand's open gold points (DMR, 237, CC BY) hold at most 4 independent groups on any belt that may continue the Bentong–Raub suture, and 9 on all of them together. A fair test needs 10. A stronger test needs survey data that is not public."
                    }
                }
                div {
                    h3 { "Sabah and Sarawak: scored, not trained" }
                    div.stats {
                        (stat("Cells", &east.to_string(), "Sabah and Sarawak"))
                        (stat("Like ground the model learned from", &format!("{:.0}%", 100.0 * east_in as f64 / east.max(1) as f64), "the rest is grey on the map"))
                        (stat("Test sites", &m.east_sites.len().to_string(), "known gold, never trained on"))
                    }
                    table.t {
                        thead { tr { th { "Test site" } th { "Status" } th.num { "Rank among Sabah and Sarawak" } } }
                        tbody {
                            @for (s, r) in m.east_sites.iter().zip(&m.east_rank) {
                                tr title=(s.source) { td { (s.name) } td { (s.status) } td.num { (test_rank(m, s, *r)) } }
                            }
                        }
                    }
                    p.small.muted {
                        "The model learned the peninsula's gold, mostly quartz veins along the Central Belt. Borneo's known gold is of other kinds: Bau's gold in shale and limestone (Sarawak), and in Sabah Mamut's copper-gold porphyry and Mantri's veins in young volcanic rock. So its ranks there are a test of how far the model carries, not targets. Grey ground is unlike any ground it learned from (area of applicability, Meyer and Pebesma 2021), and nothing there should be read from the colour. "
                        "Bau's three sites are one district, so they count about once. With Mamut and Mantri that is three districts, too few to pass or fail the model. "
                        "The free rock map calls Bau's ground granite, where the company's 2013 study maps limestone and shale, so read those ranks with care."
                    }
                }
            }
            div.grid.g2e style="margin-top:12px" {
                div {
                    h3 { "New leads: high-ranked ground with no listed site" }
                    table.t {
                        thead { tr { th { "#" } th { "Where" } th { "State" } th.num { "Rank" } th.num { "Spread" } th { "Nearest known site" } } }
                        tbody {
                            @for (i, l) in m.leads.iter().enumerate() {
                                tr { td { (i + 1) } td { (format!("{:.3}°N {:.3}°E", l.lat, l.lon)) } td { (crate::states::at(l.lon, l.lat).unwrap_or("–")) } td.num { (pct(l.rank)) } td.num { (format!("±{:.0}%", l.sd * 100.0)) } td { (l.near) " (" (format!("{:.0} km", l.near_km)) ")" } }
                            }
                        }
                    }
                    p.small.muted { "A lead is a reason to look, not a deposit: send a geologist and a stream-sediment or soil crew before anything else. With so few sites and a world-scale geology map, the model leans on whichever rock and terrain the largest clusters of sites sit on, so leads are capped at two per degree square. Read the held-out table before trusting any of them." }
                }
                div {
                    h3 { "Each site, hidden" }
                    div style="max-height:300px;overflow:auto" {
                        table.t {
                            thead { tr { th { "Site" } th { "Status" } th.num { "Group" } th.num { "Ranked in" } } }
                            tbody {
                                @for (k, s) in m.sites.iter().enumerate() {
                                    tr title=(s.source) { td { (s.name) } td { (s.status) } td.num { (h.group[k] + 1) } td.num { (pct(h.rank[k])) } }
                                }
                            }
                        }
                    }
                }
            }
            details.deep style="margin-top:12px" {
                summary { "What limits it, and the data that would lift it" }
                ul.small {
                    li { "The geology is a world map (Chorlton 2007), a few units for the whole peninsula. JMG's 1:500,000 geological map of Peninsular Malaysia, with its faults and a surveyed Bentong–Raub suture, is the single biggest lift." }
                    li { (format!("{:.0}%", mag_gap * 100.0)) " of the cells have no value in the global magnetic grid (EMAG2v3), and the gaps fall over the Central Belt where the gold is. Filling them would invent data, and flagging them would teach the model that missing means gold, so magnetics is left out. Airborne magnetics and radiometrics (JMG or a new survey) would add structure and alteration." }
                    li { "No geochemistry is public. Stream-sediment gold and arsenic from JMG's regional surveys are what the soil layer does on the tenement, at the scale of the peninsula." }
                    li { "The site list is what USGS compiled, cleaned: five Mersing land parcels from one licence deal, a tin field, a copper skarn and a point 93 km from its mine are dropped, and records within 6 km count as one centre (" code { "tools/peninsula/build.py" } "). Many sites are located only to about 1 km. JMG's mineral occurrence records would add the many small workings and make the background less often wrong." }
                    li { "Rare earths: no ion-adsorption clay deposit is in any open list for Malaysia, so there is nothing to learn from yet. With JMG's REE occurrences, the same engine learns on granite, weathering depth, slope and radiometric thorium." }
                    li { "Background ground is treated as barren, so the scores rank ground; they are not the chance a cell holds a deposit." }
                }
                p.small { "Sources and licences: " a href="https://doi.org/10.5066/P13YRCDU" { "USGS Indo-Pacific mineral industries GIS (2024)" } ", USGS MRDS, Copernicus DEM GLO-90 (© DLR e.V. 2010–2014 and © Airbus 2014–2018, provided under COPERNICUS by the European Union and ESA), EMAG2v3 (NOAA NCEI), Generalized Geology of the World (GSC Open File 5529) via Macrostrat (CC-BY 4.0), and the suture traced from Makoundi et al. (2023), Minerals 13(2):221 (CC BY 4.0). Built by " code { "tools/peninsula/build.py" } "." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sites closer than this (km) are one centre and one label (`build.py` MERGE_KM).
    const MERGE_KM: f64 = 6.0;

    /// The training problem as `load` builds it, from the model's cells and sites.
    fn problem(m: &Model) -> Problem {
        let tr: Vec<usize> = (0..m.cells.len()).filter(|&k| m.cells[k].train).collect();
        let mut row = vec![usize::MAX; m.cells.len()];
        for (r, &k) in tr.iter().enumerate() {
            row[k] = r;
        }
        Problem {
            x: tr.iter().map(|&k| m.cells[k].x.clone()).collect(),
            xy: tr
                .iter()
                .map(|&k| km(m.cells[k].lon, m.cells[k].lat))
                .collect(),
            sites: m.sites.iter().map(|s| row[s.cell]).collect(),
            l2: L2,
        }
    }

    /// Runs of the hold-out on sites that carry no signal. Each run keeps the
    /// real features and moves every group of sites, in its own shape, to a
    /// random place on the peninsula. Random features would be too kind:
    /// real ground is smooth, so near sites are found or missed together.
    fn moved_counts(pb: &Problem, group: &[usize], runs: u32) -> Vec<u32> {
        let n = pb.x.len();
        let ng = group.iter().max().map_or(0, |g| g + 1);
        let mut counts = vec![0u32; pb.sites.len() + 1];
        let mut r = mine_deck_platform::SplitMix64::new(20_261_208);
        let (mut done, mut tries) = (0, 0);
        while done < runs {
            tries += 1;
            assert!(tries <= 100 * runs, "too few draws land: {done} of {tries}");
            let mut sites = vec![usize::MAX; pb.sites.len()];
            let mut on_land = true;
            for g in 0..ng {
                let members: Vec<usize> = (0..group.len()).filter(|&i| group[i] == g).collect();
                let from = pb.xy[pb.sites[members[0]]];
                let to = pb.xy[((r.next_f64() * n as f64) as usize).min(n - 1)];
                for &i in &members {
                    let p = pb.xy[pb.sites[i]];
                    let q = (to.0 + p.0 - from.0, to.1 + p.1 - from.1);
                    let (k, d) = (0..n)
                        .map(|k| (k, (pb.xy[k].0 - q.0).hypot(pb.xy[k].1 - q.1)))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .expect("cells");
                    // A moved site must land on a cell (cells are 2.8 km) of its own.
                    on_land &= d <= 3.0 && !sites.contains(&k);
                    sites[i] = k;
                }
            }
            if !on_land {
                continue;
            }
            let h = learn::held_out(
                &Problem {
                    sites,
                    ..pb.clone()
                },
                LINK_KM,
                BUFFER_KM,
            )
            .expect("held out");
            // Two groups that land together would be one group: draw again.
            if h.groups() != ng {
                continue;
            }
            counts[h.rank.iter().filter(|&&x| x < 0.20).count()] += 1;
            done += 1;
        }
        counts
    }

    /// The saved runs are fair: on average they catch what guessing does
    /// (20% of the hidden sites), and the chance reads off them.
    #[test]
    fn the_moved_site_runs_catch_what_guessing_does() {
        let v: Value = serde_json::from_str(MOVED_RUNS).unwrap();
        let c: Vec<f64> = v["counts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect();
        let runs: f64 = c.iter().sum();
        assert_eq!(runs, 200.0);
        assert_eq!(c.len(), model().sites.len() + 1);
        let mean = c.iter().enumerate().map(|(k, n)| k as f64 * n).sum::<f64>() / runs;
        assert!((3.3..=4.7).contains(&mean), "mean catch {mean}");
        assert_eq!(luck(0), 1.0);
        // No run caught them all, but 200 runs cannot show a chance of zero.
        assert_eq!(luck(c.len()), 1.0 / 201.0);
        let k = 8;
        assert_eq!(luck(k), (c[k..].iter().sum::<f64>() + 1.0) / 201.0);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_moved`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    #[ignore]
    fn the_saved_moved_site_runs_are_what_the_run_gives() {
        let pb = problem(model());
        let now = serde_json::to_string_pretty(&serde_json::json!({
            "about": "Hold-out runs on the real features with every group of sites moved, in its own shape, to random ground; counts[k] runs caught k of the hidden sites in the best 20% of ground.",
            "runs": 200,
            "counts": moved_counts(&pb, &model().held.group, 200),
        }))
        .unwrap();
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/e5_moved_sites/result.json"
                ),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, MOVED_RUNS.trim_end());
    }

    /// The yardstick on a planted rule: 20 sites put where a known mix of the
    /// real features is highest are found by the same test.
    #[test]
    fn the_hold_out_finds_a_planted_rule() {
        let pb = problem(model());
        assert_eq!(
            pb.fit_all().unwrap().weights,
            model().fit.weights,
            "the helper rebuilds load's problem"
        );
        // Near the suture, on Palaeozoic sediments, on north-south grain.
        let rule = |x: &[f64]| -x[7] + x[4] + x[8];
        let mut order: Vec<usize> = (0..pb.x.len()).collect();
        order.sort_by(|&a, &b| rule(&pb.x[b]).total_cmp(&rule(&pb.x[a])));
        // The best-scoring cells more than LINK_KM apart, from the top 10%.
        let mut sites: Vec<usize> = Vec::new();
        for &k in &order[..pb.x.len() / 10] {
            let (x, y) = pb.xy[k];
            if sites.len() < 20
                && sites
                    .iter()
                    .all(|&s| (pb.xy[s].0 - x).hypot(pb.xy[s].1 - y) > LINK_KM)
            {
                sites.push(k);
            }
        }
        assert_eq!(sites.len(), 20, "the top 10% holds 20 spaced sites");
        let h = learn::held_out(&Problem { sites, ..pb }, LINK_KM, BUFFER_KM).unwrap();
        let found = h.rank.iter().filter(|&&r| r < 0.20).count();
        assert!(found >= 16, "{found} of 20");
    }

    /// The 3-D map draws the engine's own numbers, cell for cell.
    #[test]
    fn the_map_data_is_the_engines_own() {
        let m = model();
        let j = json();
        let cells = j["cells"].as_array().unwrap();
        assert_eq!(cells.len(), m.cells.len());
        for k in [0, m.cells.len() / 2, m.cells.len() - 1] {
            let c = &cells[k];
            assert_eq!(c[0].as_u64().unwrap() as usize, m.cells[k].i);
            assert!((c[3].as_f64().unwrap() - m.rank[k]).abs() < 5e-5);
            assert_eq!(c[5].as_u64().unwrap() == 1, m.inside[k]);
        }
        let n = m.sites.len() as f64;
        let found = j["found"].as_array().unwrap();
        assert_eq!(found.len(), 101);
        for k in [10, 20, 100] {
            let want = (m.held.captured(k as f64 / 100.0) * n).round() as u64;
            assert_eq!(found[k].as_u64().unwrap(), want, "{k}%");
        }
        assert_eq!(j["sites"].as_array().unwrap().len(), m.sites.len());
        assert_eq!(j["leads"].as_array().unwrap().len(), m.leads.len());
        let t = crate::journey::target();
        assert_eq!(j["target"]["lat"].as_f64().unwrap(), t.lat);
        assert_eq!(j["nagos"]["lat"].as_f64().unwrap(), 4.345);
        assert_eq!(j["borders"]["states"].as_array().unwrap().len(), 16);
        // A person places the spot by its state, not by its coordinates.
        let say = crate::journey::where_to_test().answer;
        assert!(say.contains("101.737°E in Pahang,"), "{say}");
        assert!(section().into_string().contains("<th>State</th>"));
    }

    #[test]
    fn real_data_loads_and_model_beats_guessing() {
        let m = model();
        assert!(m.cells.len() > 15_000);
        assert!(m.sites.len() >= 18, "{} sites", m.sites.len());
        assert_eq!(m.held.rank.len(), m.sites.len());
        // Hidden sites rank better than halfway: the model has learned something.
        assert!(m.held.median() < 0.5, "median {}", m.held.median());
    }

    /// Sabah and Sarawak are on the map and tested, never trained on.
    #[test]
    fn sabah_and_sarawak_are_scored_not_trained() {
        let m = model();
        let east = m.cells.iter().filter(|c| !c.train).count();
        assert!(east > 15_000, "{east} cells in Sabah and Sarawak");
        assert!(m.sites.iter().all(|s| m.cells[s.cell].train));
        assert!(m.east_sites.iter().any(|s| s.name == "Mamut"));
        // Bau, Sarawak: one test site for each centre more than MERGE_KM apart.
        for bau in ["Jugan (Bau)", "Tai Parit (Bau)", "Pejiru (Bau)"] {
            assert!(m.east_sites.iter().any(|s| s.name == bau), "{bau} missing");
        }
        // Mantri, Sabah: the model calls its ground familiar, so it has a rank.
        let mantri = m.east_sites.iter().find(|s| s.name == "Bukit Mantri");
        assert!(m.inside[mantri.expect("Bukit Mantri missing").cell]);
        assert_eq!(m.east_sites.len(), 5);
        // The screen says how little they prove.
        let shown = section().into_string();
        assert!(shown.contains("one district, so they count about once"));
        assert!(shown.contains("calls Bau's ground granite"));
        assert_eq!(m.east_rank.len(), m.east_sites.len());
        // Training ground is inside by definition; some Borneo ground is not.
        assert!(m.cells.iter().zip(&m.inside).all(|(c, &i)| i || !c.train));
        let out = m.inside.iter().filter(|&&i| !i).count();
        assert!(out > 0 && out < east, "{out} of {east} outside");
        // A rank on ground unlike the training ground means nothing: say so instead.
        for (s, &r) in m.east_sites.iter().zip(&m.east_rank) {
            let shown = test_rank(m, s, r);
            assert_eq!(shown == NO_RANK, !m.inside[s.cell], "{}: {shown}", s.name);
        }
    }

    /// The two open clues, and the pass mark fixed for them before the run
    /// (`research_notes/Gold and REE prospectivity models/open_clues_test.md`).
    #[test]
    fn the_two_open_clues_pass_the_mark_set_for_them() {
        let m = model();
        assert_eq!(FEATURES.len(), m.cells[0].x.len());
        let found = (m.held.captured(0.20) * m.sites.len() as f64).round() as usize;
        assert!(found >= 8, "{found} of {}", m.sites.len());
        // Nearer the suture and a north-south grain count for gold, as geology expects.
        assert!(m.fit.weights[7] < 0.0 && m.fit.weights[8] > 0.0);
        // The suture is the peninsula's: in Borneo every cell reads the same.
        let mut east = m.cells.iter().filter(|c| !c.train).map(|c| c.x[7]);
        let first = east.next().unwrap();
        assert!(east.all(|v| v == first));
        // The line is only good to about 10 km, and the count moves with it.
        let (low, high) = m.moved;
        assert!(low < found && found < high, "{low} {found} {high}");
        let step = crate::journey::where_to_test();
        assert_eq!(
            step.confidence.level, "low",
            "judged at the weakest placing"
        );
        assert!(
            step.confidence
                .reason
                .contains(&format!("from {low} to {high}")),
            "{}",
            step.confidence.reason
        );
        let shown = section().into_string();
        for say in [
            "Distance to the suture",
            "North–south grain",
            "exactly on the pass mark",
        ] {
            assert!(shown.contains(say), "{say}");
        }
        // A distance is read per standard deviation, not as a rock unit is.
        let row = format!("÷{:.2}", (-m.fit.weights[7]).exp());
        assert!(shown.contains(&row), "{row}");
    }

    /// The traced suture passes the towns it is described by.
    #[test]
    fn the_suture_passes_its_towns() {
        for (town, lon, lat, near, far) in [
            ("Bentong", 101.909, 3.522, 3.0, 8.0),
            ("Raub", 101.857, 3.790, 8.0, 14.0),
            ("Melaka", 102.250, 2.196, 10.0, 16.0),
        ] {
            let d = suture_km(lon, lat);
            assert!(d > near && d < far, "{town}: {d:.1} km");
        }
        // On the line is 0, and the line ends where it ends: it is not extended.
        assert!(suture_km(101.678, 5.819) < 0.01);
        assert!(suture_km(101.678, 6.719) > 95.0);
    }

    /// The label faults found in `reports/Gold and REE prospectivity models.md`.
    #[test]
    fn gold_labels_hold_no_known_faults() {
        let m = model();
        let names: Vec<&str> = m.sites.iter().map(|s| s.name.as_str()).collect();
        // Tenure parcels of one licence deal, a tin field, a copper skarn, a misplaced point.
        for bad in [
            "Land in Padang Endau",
            "Land in Penyabong",
            "Land in Tenglu",
            "Mersing",
            "Tenggaroh Prospect",
            "Jelebu Tin Field",
            "Fortress Mengapur",
        ] {
            assert!(!names.contains(&bad), "{bad} is not a gold occurrence");
        }
        assert!(
            !m.sites
                .iter()
                .any(|s| s.name.contains("Lubuk Mandi") && (s.lat - 4.41).abs() < 0.05),
            "Lubuk Mandi sits 93 km from the mine"
        );
        assert!(names.contains(&"Selinsing"), "Selinsing is missing");
        // USGS calls an unnamed mine "Mine in <town>"; a client reads that as a placeholder.
        assert!(!names.iter().any(|n| n.starts_with("Mine in ")));
        assert!(names.contains(&"Tersang"), "Tersang is missing");
        // A merge keeps the precisely located record (USGS location E) over a rough one.
        assert!(names.contains(&"Penjom Mine"), "Penjom is missing");
        // One label per centre: no two sites closer than the merge distance.
        for (a, s) in m.sites.iter().enumerate() {
            for t in &m.sites[a + 1..] {
                let (p, q) = (km(s.lon, s.lat), km(t.lon, t.lat));
                let d = (p.0 - q.0).hypot(p.1 - q.1);
                assert!(
                    d > MERGE_KM,
                    "{} and {} are {d:.1} km apart",
                    s.name,
                    t.name
                );
            }
        }
    }
}
