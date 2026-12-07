//! The Discovery centre: where on the ground is gold most likely, how sure is
//! that, and where should the next sample go?

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::hvsr;
use mine_deck_engines::prospectivity::{self, Grid, Layer, Map, NextSample, Target};

use crate::demo;
use crate::layout::{badge, slider, stat};
use crate::project::Project;
use crate::store::num;
use crate::svg::{self, Frame};

pub const GRID: Grid = Grid {
    nx: 80,
    ny: 60,
    x0: 0.0,
    y0: 0.0,
    cell: 50.0,
};

/// Settings from the page's controls.
pub struct Settings {
    pub weights: [f64; 6],
    pub sd: f64,
    pub view: String,
    pub nogo: bool,
    pub top_pct: f64,
    pub soil: bool,
}

pub const LAYERS: [(&str, &str, &str); 6] = [
    (
        "soil",
        "Soil gold",
        "Gold in soil: 0 at the median, 1 at the 98th percentile (IDW of the soil table)",
    ),
    (
        "arsenic",
        "Arsenic pathfinder",
        "Arsenic in soil: 0 at the median, 1 at the 98th percentile",
    ),
    (
        "structure",
        "Near a shear zone",
        "Closeness to a mapped shear (300 m decay)",
    ),
    (
        "rock",
        "Favourable rock",
        "Geologist's score for each rock unit",
    ),
    (
        "magnetics",
        "Magnetic low",
        "Demagnetised ground, where fluids altered the rock (your survey from the geophysics table, kind mag, when loaded; otherwise the demo field)",
    ),
    (
        "ip",
        "IP chargeability high",
        "Chargeable ground, where sulphides that carry gold sit (geophysics table, kind ip); flat until a survey is loaded",
    ),
];

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        Settings {
            weights: [
                g("w_soil", 3.0),
                g("w_arsenic", 1.5),
                g("w_structure", 2.5),
                g("w_rock", 1.5),
                g("w_magnetics", 1.0),
                g("w_ip", 1.5),
            ],
            sd: g("sd", 0.6).clamp(0.0, 3.0),
            view: q.get("view").cloned().unwrap_or_else(|| "ptop".into()),
            nogo: q.get("nogo").is_none_or(|v| v != "off"),
            top_pct: g("top", 5.0).clamp(1.0, 30.0),
            soil: q.get("soil").is_some_and(|v| v == "on"),
        }
    }
}

/// Rank-scale values to 0–1; `None` stays at 0.5 (no data counts as average).
fn ranked(raw: &[Option<f64>]) -> Vec<f64> {
    let mut known: Vec<f64> = raw.iter().flatten().copied().collect();
    known.sort_by(f64::total_cmp);
    let n = known.len().max(1) as f64;
    raw.iter()
        .map(|v| match v {
            Some(v) => known.partition_point(|k| k < v) as f64 / n,
            None => 0.5,
        })
        .collect()
}

/// Fuzzy membership for a geochemical anomaly: 0 at or below the median,
/// 1 at or above the 98th percentile, linear between (on log values). Cells
/// with no sample nearby get 0.25, a little above background.
fn anomaly(raw: &[Option<f64>]) -> Vec<f64> {
    let mut known: Vec<f64> = raw.iter().flatten().copied().collect();
    if known.is_empty() {
        return vec![0.25; raw.len()];
    }
    known.sort_by(f64::total_cmp);
    let lo = mine_deck_engines::economics::percentile(&known, 0.5);
    let hi = mine_deck_engines::economics::percentile(&known, 0.98).max(lo + 1e-9);
    raw.iter()
        .map(|v| v.map_or(0.25, |v| ((v - lo) / (hi - lo)).clamp(0.0, 1.0)))
        .collect()
}

/// IDW of `log10(value)` at each cell from point samples within 250 m.
fn interpolate(pts: &[(f64, f64, f64)]) -> Vec<Option<f64>> {
    let logs: Vec<_> = pts
        .iter()
        .map(|&(x, y, v)| (x, y, v.max(1e-3).log10()))
        .collect();
    idw(&logs)
}

/// IDW of the values themselves at each cell from points within 250 m.
fn idw(pts: &[(f64, f64, f64)]) -> Vec<Option<f64>> {
    (0..GRID.len())
        .map(|c| {
            let (x, y) = GRID.centre(c);
            let (mut w, mut s, mut n) = (0.0, 0.0, 0);
            for &(px, py, v) in pts {
                let d2 = (px - x).powi(2) + (py - y).powi(2);
                if d2 < 250.0 * 250.0 {
                    let wt = 1.0 / (d2 + 400.0);
                    w += wt;
                    s += wt * v;
                    n += 1;
                }
            }
            (n > 0).then(|| s / w)
        })
        .collect()
}

pub struct Evidence {
    pub layers: Vec<Layer>,
    pub soil_points: Vec<(f64, f64)>,
    pub coverage: f64,
    /// Cells with a soil sample within 250 m.
    pub covered: Vec<bool>,
}

/// Survey readings of one kind from the `geophysics` table: (x, y, value).
fn survey(p: &Project, kind: &str) -> Vec<(f64, f64, f64)> {
    let Some(t) = p.table("geophysics") else {
        return Vec::new();
    };
    let (Some(cx), Some(cy), Some(ck), Some(cv)) =
        (t.col("x"), t.col("y"), t.col("kind"), t.col("value"))
    else {
        return Vec::new();
    };
    t.rows
        .iter()
        .filter(|r| {
            r.get(ck)
                .is_some_and(|k| k.trim().eq_ignore_ascii_case(kind))
        })
        .filter_map(|r| Some((num(r.get(cx)?)?, num(r.get(cy)?)?, num(r.get(cv)?)?)))
        .collect()
}

pub fn evidence(p: &Project, s: &Settings) -> Evidence {
    let mut au = Vec::new();
    let mut ars = Vec::new();
    let mut soil_points = Vec::new();
    if let Some(t) = p.table("soil") {
        let (cx, cy, ca, cs) = (t.col("x"), t.col("y"), t.col("au_ppb"), t.col("as_ppm"));
        for r in &t.rows {
            let (Some(x), Some(y)) = (cx.and_then(|k| num(&r[k])), cy.and_then(|k| num(&r[k])))
            else {
                continue;
            };
            soil_points.push((x, y));
            if let Some(v) = ca.and_then(|k| num(&r[k])) {
                au.push((x, y, v));
            }
            if let Some(v) = cs.and_then(|k| num(&r[k])) {
                ars.push((x, y, v));
            }
        }
    }
    // The shears, rock units, fallback magnetics and no-go zone belong to the
    // demo tenement: they apply only while the soil is the demo's too.
    let demo_ground = !p.is_yours("soil");
    let flat = || vec![0.5; GRID.len()];
    let au_grid = interpolate(&au);
    let covered: Vec<bool> = au_grid.iter().map(Option::is_some).collect();
    let coverage = covered.iter().filter(|&&c| c).count() as f64 / GRID.len() as f64;
    let mut values: Vec<Vec<f64>> = vec![
        anomaly(&au_grid),
        anomaly(&interpolate(&ars)),
        if demo_ground {
            (0..GRID.len())
                .map(|c| {
                    let (x, y) = GRID.centre(c);
                    let d = demo::shears()
                        .iter()
                        .map(|s| s.trace_distance(x, y))
                        .fold(f64::INFINITY, f64::min);
                    (-d / 300.0).exp()
                })
                .collect()
        } else {
            flat()
        },
        if demo_ground {
            (0..GRID.len())
                .map(|c| {
                    let (x, y) = GRID.centre(c);
                    demo::rock_favourability(demo::lithology(x, y))
                })
                .collect()
        } else {
            flat()
        },
        {
            let mag = survey(p, "mag");
            let m: Vec<Option<f64>> = if mag.is_empty() && !demo_ground {
                vec![None; GRID.len()]
            } else if mag.is_empty() {
                (0..GRID.len())
                    .map(|c| {
                        let (x, y) = GRID.centre(c);
                        Some(-demo::magnetics(x, y))
                    })
                    .collect()
            } else {
                idw(&mag).into_iter().map(|v| v.map(|v| -v)).collect()
            };
            ranked(&m)
        },
        ranked(&idw(&survey(p, "ip"))),
    ];
    if s.nogo && demo_ground {
        for c in 0..GRID.len() {
            let (x, y) = GRID.centre(c);
            if demo::in_polygon(&demo::NO_GO, x, y) {
                for v in values.iter_mut() {
                    v[c] = 0.0;
                }
            }
        }
    }
    let layers = LAYERS
        .iter()
        .zip(values)
        .zip(s.weights)
        .map(|(((key, _, _), values), w)| Layer {
            name: key.to_string(),
            values,
            weight: w,
            weight_sd: s.sd * w.max(0.2),
        })
        .collect();
    Evidence {
        layers,
        soil_points,
        coverage,
        covered,
    }
}

/// E6: depth to fresh rock from the `hvsr` table.
pub struct Regolith {
    /// The law used: fitted on holes at stations, or the published one.
    pub law: hvsr::Law,
    /// Stations: (x, y, f0 in Hz).
    pub stations: Vec<(f64, f64, f64)>,
    /// Depth at each grid cell, m, where a station is within 250 m.
    pub depth: Vec<Option<f64>>,
}

pub fn regolith(p: &Project) -> Option<Regolith> {
    let t = p.table("hvsr")?;
    let (cx, cy, cf) = (t.col("x")?, t.col("y")?, t.col("f0_hz")?);
    let cd = t.col("depth_m");
    let (mut stations, mut holes) = (Vec::new(), Vec::new());
    for r in &t.rows {
        let g = |c: usize| r.get(c).and_then(|v| num(v));
        let (Some(x), Some(y), Some(f)) = (g(cx), g(cy), g(cf)) else {
            continue;
        };
        if f > 0.0 {
            stations.push((x, y, f));
            if let Some(h) = cd.and_then(g) {
                holes.push((f, h));
            }
        }
    }
    if stations.is_empty() {
        return None;
    }
    let law = hvsr::fit(&holes).unwrap_or(hvsr::IBS_VON_SEHT);
    let depths: Vec<_> = stations
        .iter()
        .map(|&(x, y, f)| (x, y, law.depth(f)))
        .collect();
    Some(Regolith {
        law,
        depth: idw(&depths),
        stations,
    })
}

fn regolith_card(p: &Project) -> Markup {
    let Some(r) = regolith(p) else {
        return html! {
            div.card style="margin-top:18px" {
                h2 { "Depth to fresh rock (passive seismic, E6) " (badge("rule")) }
                p { "Load HVSR stations (x, y, f0_hz, and depth_m where a hole proved the depth) to map how deep the weathered rock goes." }
            }
        };
    };
    let known: Vec<f64> = r.depth.iter().flatten().copied().collect();
    let (lo, hi) = known
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
    let f = map_frame(560.0);
    let mut map = format!(
        "<svg class=map style=\"max-width:560px\" viewBox=\"0 0 {:.0} {:.0}\" xmlns=\"http://www.w3.org/2000/svg\">",
        f.w, f.h
    );
    map.push_str(&svg::heat_grid(
        &f,
        GRID.nx,
        GRID.ny,
        GRID.x0,
        GRID.y0,
        GRID.cell,
        |c| r.depth[c].map(|d| svg::ramp((d - lo) / (hi - lo).max(1e-9))),
    ));
    map.push_str(&f.axes("east, m", "north, m"));
    for &(x, y, _) in &r.stations {
        let _ = write!(
            map,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"1.6\" fill=\"#0b1017\" opacity=\".7\"/>",
            f.px(x),
            f.py(y)
        );
    }
    map.push_str("</svg>");
    let calibrated = r.law.n > 0;
    html! {
        div.card style="margin-top:18px" {
            div.row style="justify-content:space-between" {
                h2 style="margin:0" { "Depth to fresh rock (passive seismic, E6)" }
                (badge("rule"))
            }
            p {
                "Weathered rock runs from " b { (format!("{lo:.0} m")) } " to " b { (format!("{hi:.0} m")) } " deep across " (r.stations.len()) " stations. "
                "Thick weathered ground holds ion-adsorption clay and the oxide gold that leaches easily; thin ground means fresh rock, and harder digging, sooner."
            }
            (PreEscaped(map))
            (PreEscaped(svg::ramp_legend("shallow", "deep")))
            @if calibrated {
                p.small.muted { (format!("Depth = {:.1} × f0^{:.3}, fitted on {} stations where a hole proved the depth (typical error ±{:.0}%). ", r.law.a, r.law.b, r.law.n, (r.law.rmse_ln.exp() - 1.0) * 100.0)) "A soft layer over stiff rock resonates at about f0 = Vs / 4h; the law turns each station's peak frequency into a depth." }
            } @else {
                p.small.muted { "Depth = 96 × f0^−1.388, the published law of Ibs-von Seht and Wohlenberg (1999) for Rhine sediments: " b { "not calibrated here, so the depths are rough" } ". Auger or drill three or more stations to refusal and add depth_m to fit a local law." }
            }
        }
    }
}

/// Where to drill first: the target with the strongest evidence (highest
/// mean score), not the one most often in the top share.
pub fn strongest(targets: &[Target]) -> Option<&Target> {
    targets.iter().max_by(|a, b| a.score.total_cmp(&b.score))
}

pub struct Result {
    pub map: Map,
    pub targets: Vec<Target>,
    pub next: Vec<NextSample>,
    pub ev: Evidence,
}

pub fn run(p: &Project, s: &Settings) -> Option<Result> {
    let ev = evidence(p, s);
    let map = prospectivity::combine(&GRID, &ev.layers, 200, 7, s.top_pct / 100.0)?;
    let targets = prospectivity::targets(&GRID, &map, 8, 400.0);
    let next = if p.is_yours("soil") {
        // Off the user's survey every cell scores the same 0.25, so a pick
        // there is arbitrary: sample inside it, between its lines.
        let mut inside = map.clone();
        for (t, &c) in inside.p_top.iter_mut().zip(&ev.covered) {
            if !c {
                *t = 0.0;
            }
        }
        // shortcut: 75 m clears 50 m stations and finds the 100 m gap between 200 m lines; derive it from the survey's spacing when other grids arrive.
        prospectivity::where_next(&GRID, &inside, &ev.soil_points, 75.0, 8)
    } else {
        prospectivity::where_next(&GRID, &map, &ev.soil_points, 120.0, 8)
    };
    Some(Result {
        map,
        targets,
        next,
        ev,
    })
}

/// Collars of drilled holes, for marking targets as tested.
pub fn collars(p: &Project) -> Vec<(f64, f64)> {
    let Some(t) = p.table("collars") else {
        return Vec::new();
    };
    let (Some(cx), Some(cy)) = (t.col("x"), t.col("y")) else {
        return Vec::new();
    };
    t.rows
        .iter()
        .filter_map(|r| Some((num(&r[cx])?, num(&r[cy])?)))
        .collect()
}

pub fn tested(collars: &[(f64, f64)], x: f64, y: f64) -> bool {
    collars
        .iter()
        .any(|&(cx, cy)| (cx - x).hypot(cy - y) < 300.0)
}

pub fn map_frame(w: f64) -> Frame {
    Frame::fit(0.0, demo::WIDTH, 0.0, demo::HEIGHT, w, 34.0)
}

fn draw_map(
    p: &Project,
    s: &Settings,
    r: &Result,
    values: &[f64],
    lo: f64,
    hi: f64,
    w: f64,
    marks: bool,
) -> String {
    let f = map_frame(w);
    let mut out = format!(
        "<svg class=map viewBox=\"0 0 {:.0} {:.0}\" xmlns=\"http://www.w3.org/2000/svg\">",
        f.w, f.h
    );
    out.push_str(&svg::heat_grid(
        &f,
        GRID.nx,
        GRID.ny,
        GRID.x0,
        GRID.y0,
        GRID.cell,
        |c| Some(svg::ramp((values[c] - lo) / (hi - lo).max(1e-12))),
    ));
    if marks {
        out.push_str(&f.axes("east, m", "north, m"));
    }
    // No-go area.
    let pts: Vec<String> = demo::NO_GO
        .iter()
        .map(|(x, y)| format!("{:.1},{:.1}", f.px(*x), f.py(*y)))
        .collect();
    let _ = write!(
        out,
        "<polygon points=\"{}\" fill=\"#e0604f\" fill-opacity=\"{}\" stroke=\"#e0604f\" stroke-dasharray=\"5 4\" stroke-width=1.4 />",
        pts.join(" "),
        if s.nogo { "0.18" } else { "0.04" }
    );
    for sh in demo::shears() {
        let _ = write!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#f2f2f2\" stroke-opacity=.55 stroke-width=1.3 stroke-dasharray=\"10 4\" />",
            f.px(sh.a.0), f.py(sh.a.1), f.px(sh.b.0), f.py(sh.b.1)
        );
        if marks {
            let _ = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#ddd\" style=\"fill:#dfe6f0\">{}</text>",
                f.px(sh.b.0) + 6.0,
                f.py(sh.b.1) + 18.0,
                sh.name
            );
        }
    }
    if !marks {
        out.push_str("</svg>");
        return out;
    }
    if s.soil {
        for (x, y) in &r.ev.soil_points {
            let _ = write!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=1.1 fill=\"#cfd8e6\" fill-opacity=.6 />",
                f.px(*x),
                f.py(*y)
            );
        }
    }
    for (x, y) in collars(p) {
        let (sx, sy) = (f.px(x), f.py(y));
        let _ = write!(
            out,
            "<path d=\"M{:.1} {sy:.1}h6M{sx:.1} {:.1}v6\" stroke=\"#fff\" stroke-width=1.3 />",
            sx - 3.0,
            sy - 3.0
        );
    }
    for n in &r.next {
        let (sx, sy) = (f.px(n.x), f.py(n.y));
        let _ = write!(
            out,
            "<path d=\"M{sx:.1} {:.1}l7 7l-7 7l-7 -7z\" fill=\"#4fb3a9\" stroke=\"#0b111b\" stroke-width=1.2><title>Sample next #{} at {:.0} E, {:.0} N</title></path><text x=\"{sx:.1}\" y=\"{:.1}\" text-anchor=middle style=\"fill:#0b111b;font-size:9px;font-weight:700\">{}</text>",
            sy - 7.0, n.rank, n.x, n.y, sy + 3.0, n.rank
        );
    }
    for t in &r.targets {
        let (sx, sy) = (f.px(t.x), f.py(t.y));
        let _ = write!(
            out,
            "<circle cx=\"{sx:.1}\" cy=\"{sy:.1}\" r=11 fill=\"#e2b44a\" stroke=\"#0b111b\" stroke-width=2><title>Target {}: score {:.2} ± {:.2}, P(top) {:.0}%</title></circle><text x=\"{sx:.1}\" y=\"{:.1}\" text-anchor=middle style=\"fill:#1b1405;font-weight:800;font-size:11px\">{}</text>",
            t.rank, t.score, t.sd, t.p_top * 100.0, sy + 4.0, t.rank
        );
    }
    out.push_str("</svg>");
    out
}

/// The two places Discovery looks at: real Malaysia, and one tenement.
fn places(p: &Project, tenement: bool) -> Markup {
    let name = if p.is_yours("soil") {
        "Your tenement"
    } else {
        "Demo tenement"
    };
    html! {
        nav.places {
            a href="/discovery" class=[(!tenement).then_some("on")] { "All Malaysia" }
            a href="/discovery?place=tenement" class=[tenement.then_some("on")] { (name) }
            a href="/discovery/fleet" { "Plan crews and rigs →" }
        }
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let Some(r) = run(p, &s) else {
        return html! { h1 { "Discovery centre" } p.flash.err { "Set at least one evidence weight above zero." } };
    };
    let (values, lo, hi, legend): (Vec<f64>, f64, f64, String) = match s.view.as_str() {
        "mean" => (
            r.map.mean.clone(),
            0.0,
            1.0,
            svg::ramp_legend("low score", "high score"),
        ),
        "sd" => {
            let hi = r.map.sd.iter().copied().fold(0.0, f64::max);
            (
                r.map.sd.clone(),
                0.0,
                hi,
                svg::ramp_legend("sure", "unsure"),
            )
        }
        "ptop" => (
            r.map.p_top.clone(),
            0.0,
            1.0,
            svg::ramp_legend("0%", &format!("100% chance of top {:.0}%", s.top_pct)),
        ),
        other => match r.ev.layers.iter().find(|l| l.name == other) {
            Some(l) => (
                l.values.clone(),
                0.0,
                1.0,
                svg::ramp_legend("unfavourable", "favourable"),
            ),
            None => (
                r.map.p_top.clone(),
                0.0,
                1.0,
                svg::ramp_legend("0%", "100%"),
            ),
        },
    };
    let collars = collars(p);
    let untested = r
        .targets
        .iter()
        .filter(|t| !tested(&collars, t.x, t.y))
        .count();
    let views = [
        ("ptop", "Chance of a target"),
        ("mean", "Prospectivity score"),
        ("sd", "Uncertainty"),
    ];
    if q.get("place").is_none_or(|v| v != "tenement") {
        return html! {
            (crate::peninsula::screen(places(p, false)))
            div.proofs {
                h2 { "How we know" }
                (crate::peninsula::section())
            }
        };
    }
    html! {
        (places(p, true))
        p.lede { "The tenement in 3-D. Watch six kinds of evidence stack up and merge into one map of where gold is likely, then play the " (crate::live::DRAWS) " judgement calls behind it to see how sure each target is. Move a weight and everything redraws." }
        (crate::live::discovery_hero(q))
        (regolith_card(p))
        details.deep {
        summary { "Behind the map: evidence layers, the flat map, ranked targets and where to sample next" }
        form.live action="/discovery" {
            input type="hidden" name="place" value="tenement";
            div.grid.side {
                div {
                    div.card {
                        h2 { "Evidence weights" }
                        @for ((key, label, _), w) in LAYERS.iter().zip(s.weights) {
                            (slider(&format!("w_{key}"), label, w, 0.0, 5.0, 0.5, ""))
                        }
                        (slider("sd", "Doubt in the weights (± share of each weight)", s.sd, 0.0, 1.5, 0.1, ""))
                        (slider("top", "A target is the top … of the ground", s.top_pct, 1.0, 20.0, 1.0, "%"))
                        label.row { input type="checkbox" name="nogo" value="on" checked[s.nogo] onchange="this.nextElementSibling.disabled=this.checked"; input type="hidden" name="nogo" value="off" disabled[s.nogo]; "Exclude the forest reserve" }
                        label.row { input type="checkbox" name="soil" value="on" checked[s.soil]; "Show soil sample sites" }
                        p.small.muted { "Each of 200 realisations draws the weights afresh, so the map shows how much the ranking depends on judgement." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Evidence layers" }
                        div.grid style="grid-template-columns:1fr 1fr;gap:8px" {
                            @for (l, (_, label, about)) in r.ev.layers.iter().zip(LAYERS) {
                                label.thumb title=(about) {
                                    input type="radio" name="view" value=(l.name) checked[s.view == l.name];
                                    div.small.muted { (label) }
                                    (PreEscaped(draw_map(p, &s, &r, &l.values, 0.0, 1.0, 132.0, false)))
                                }
                            }
                        }
                        p.small.muted { "Click a layer to view it full size. Soil covers " (format!("{:.0}%", r.ev.coverage * 100.0)) " of the ground; cells with no sample within 250 m score 0.25, a little above background." }
                    }
                }
                div {
                    div.out #disc-stats {
                        div.stats {
                            (stat("Targets ranked", &r.targets.len().to_string(), &format!("{untested} not yet drilled")))
                            (stat("Best target", &r.targets.first().map_or("–".into(), |t| format!("{:.0}% sure", t.p_top * 100.0)), "chance it is in the top share"))
                            (stat("Next samples", &r.next.len().to_string(), "where the call is least certain"))
                            (stat("Soil samples", &r.ev.soil_points.len().to_string(), "read from the Data centre"))
                        }
                    }
                    div.card {
                        div.row style="justify-content:space-between" {
                            div.tabs style="margin:0" {
                                @for (v, label) in views {
                                    label.pick { input type="radio" name="view" value=(v) checked[s.view == v]; span { (label) } }
                                }
                            }
                            span.small.muted { "E5 prospectivity" (badge("screen")) " · E7 where next" (badge("screen")) }
                        }
                        div.out #disc-map {
                            (PreEscaped(draw_map(p, &s, &r, &values, lo, hi, 900.0, true)))
                            (PreEscaped(legend))
                            div.legend { span { i style="background:#e2b44a;border-radius:50%" {} "ranked target" } span { i style="background:#4fb3a9;transform:rotate(45deg)" {} "sample next" } span { "✚ drill collar" } span { i style="background:#e0604f;opacity:.6" {} "forest reserve (no-go)" } span { "– – shear zone" } }
                        }
                    }
                    div.grid.g2e.out #disc-tables style="margin-top:14px" {
                        div.card {
                            h2 { "Ranked targets" }
                            table.t {
                                thead { tr { th { "#" } th.n { "East" } th.n { "North" } th.n { "Score" } th.n { "± " } th.n { "P(top)" } th { "Rock" } th { "Status" } } }
                                tbody {
                                    @for t in &r.targets {
                                        tr {
                                            td { (t.rank) } td.n { (format!("{:.0}", t.x)) } td.n { (format!("{:.0}", t.y)) }
                                            td.n { (format!("{:.2}", t.score)) } td.n { (format!("{:.2}", t.sd)) } td.n { (format!("{:.0}%", t.p_top * 100.0)) }
                                            td { (demo::lithology(t.x, t.y)) }
                                            td { @if tested(&collars, t.x, t.y) { span.pill.pass { "drilled" } } @else { span.pill.warn { "untested" } } }
                                        }
                                    }
                                }
                            }
                            p.small.muted { "Peaks at least 400 m apart. An untested target with a high chance is where to look next; the Exploration centre plans the holes." }
                        }
                        div.card {
                            h2 { "Where to sample next" }
                            table.t {
                                thead { tr { th { "#" } th.n { "East" } th.n { "North" } th.n { "Value" } th { "Why" } } }
                                tbody {
                                    @for n in &r.next {
                                        tr {
                                            td { (n.rank) } td.n { (format!("{:.0}", n.x)) } td.n { (format!("{:.0}", n.y)) } td.n { (format!("{:.3}", n.value)) }
                                            td.small.muted { (why(&r.map, n)) }
                                        }
                                    }
                                }
                            }
                            p.small.muted { "Screening rule: value = P(top) × (1 − P(top)) × score, at least 120 m from any soil sample. It finds ground that is favourable but undecided. The full value-of-information engine (E7) replaces it later." }
                        }
                    }
                }
            }
        }
        }
    }
}

fn why(map: &Map, n: &NextSample) -> String {
    let i = ((n.x - GRID.x0) / GRID.cell).floor() as usize;
    let j = ((n.y - GRID.y0) / GRID.cell).floor() as usize;
    let c = j * GRID.nx + i.min(GRID.nx - 1);
    let p = map.p_top.get(c).copied().unwrap_or(0.0);
    format!("{:.0}% chance of a target, no sample nearby", p * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenement() -> HashMap<String, String> {
        HashMap::from([("place".to_string(), "tenement".to_string())])
    }

    fn cell(x: f64, y: f64) -> usize {
        ((y - GRID.y0) / GRID.cell) as usize * GRID.nx + ((x - GRID.x0) / GRID.cell) as usize
    }

    fn layer<'a>(ev: &'a Evidence, name: &str) -> &'a [f64] {
        &ev.layers
            .iter()
            .find(|l| l.name == name)
            .expect(name)
            .values
    }

    /// The shears, rock units, fallback magnetics and no-go zone are the demo
    /// tenement's. Once the soil is the user's, they must not steer the map.
    #[test]
    fn demo_geology_stays_out_of_the_users_ground() {
        let mut p = Project::demo();
        let flat = |v: &[f64]| v.iter().all(|x| (x - v[0]).abs() < 1e-12);
        let e = evidence(&p, &Settings::from(&HashMap::new()));
        assert!(
            !flat(&e.layers[2].values) && !flat(&e.layers[3].values) && !flat(&e.layers[4].values)
        );
        let csv = p.table("soil").unwrap().to_csv();
        crate::data::import(&mut p, "soil", "replace", &csv).unwrap();
        let e = evidence(&p, &Settings::from(&HashMap::new()));
        for k in [2, 3, 4] {
            assert!(
                flat(&e.layers[k].values),
                "{} still varies",
                e.layers[k].name
            );
        }
        // The demo no-go zone no longer zeroes any layer.
        let off = evidence(
            &p,
            &Settings::from(&HashMap::from([("nogo".to_string(), "off".to_string())])),
        );
        for (a, b) in e.layers.iter().zip(&off.layers) {
            assert_eq!(a.values, b.values, "{}", a.name);
        }
    }

    #[test]
    fn a_loaded_survey_drives_the_geophysics_layers() {
        let mut p = Project::demo();
        // No-go ground zeroes every layer; switch it off to see the layers alone.
        let s = Settings::from(&HashMap::from([("nogo".to_string(), "off".to_string())]));
        let before = evidence(&p, &s);
        // No IP survey yet: the layer is flat, so it cannot move the ranking.
        let ip = layer(&before, "ip");
        assert!(ip.iter().all(|v| *v == ip[0]), "flat without a survey");
        let csv = "x,y,kind,value\n\
                   1000,1000,mag,-250\n3000,2000,mag,180\n\
                   2000,1500,ip,32\n500,2500,ip,3\n";
        crate::data::import(&mut p, "geophysics", "replace", csv).unwrap();
        let after = evidence(&p, &s);
        let (mag, ip) = (layer(&after, "magnetics"), layer(&after, "ip"));
        // A magnetic low is favourable; a chargeability high is favourable.
        assert!(mag[cell(1000.0, 1000.0)] > mag[cell(3000.0, 2000.0)]);
        assert!(ip[cell(2000.0, 1500.0)] > ip[cell(500.0, 2500.0)]);
        // Magnetic readings must not leak into the IP layer: no IP reading there.
        assert_eq!(ip[cell(1000.0, 1000.0)], 0.5);
        assert_ne!(
            layer(&before, "magnetics"),
            mag,
            "the survey replaces the demo field"
        );
    }

    #[test]
    fn calibrated_hvsr_recovers_the_demo_depth_better_than_the_published_law() {
        let mut p = Project::demo();
        let r = regolith(&p).expect("demo stations");
        assert!(r.law.n >= 3, "calibrated on the holes at stations");
        let err = |law: &mine_deck_engines::hvsr::Law| {
            r.stations
                .iter()
                .map(|&(x, y, f)| (law.depth(f) / demo::regolith_depth(x, y) - 1.0).abs())
                .sum::<f64>()
                / r.stations.len() as f64
        };
        let (local, published) = (err(&r.law), err(&mine_deck_engines::hvsr::IBS_VON_SEHT));
        assert!(
            local < 0.08 && local < 0.5 * published,
            "{local} vs {published}"
        );
        let h = page(&p, &tenement()).into_string();
        assert!(
            h.contains("Depth to fresh rock") && h.contains("fitted on"),
            "card"
        );
        // Without holes the published law stands in, and the page says so.
        let csv = "x,y,f0_hz\n100,100,2.5\n900,700,3.1\n2000,1500,1.9\n";
        crate::data::import(&mut p, "hvsr", "replace", csv).unwrap();
        // The published law carries NaN for its fit error, so compare its parts.
        let law = regolith(&p).unwrap().law;
        assert!(law.n == 0 && law.a == 96.0, "{law:?}");
        assert!(page(&p, &tenement())
            .into_string()
            .contains("not calibrated"));
    }
}
