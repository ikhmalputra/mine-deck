//! The Discovery centre: where on the ground is gold most likely, how sure is
//! that, and where should the next sample go?

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::prospectivity::{self, Grid, Layer, Map, NextSample, Target};
use mine_deck_engines::{district, hvsr};

use crate::layout::{badge, slider};
use crate::project::Project;
use crate::space::{key, space, tool, trust, Space};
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
        "Demagnetised ground, where fluids altered the rock (geophysics table, kind mag); flat until a survey is loaded",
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
        }
    }
}

/// How favourable each rock unit is for orogenic gold, 0–1 (geologist's call).
pub fn rock_favourability(unit: &str) -> f64 {
    match unit {
        "Metasediment" => 0.85,
        "Volcanics" => 0.65,
        "Alluvium" => 0.35,
        _ => 0.15,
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
    // The shears, rock units and reserve come from the sample district's map:
    // a company's ground never gets them.
    let map = p.district.as_ref();
    let flat = || vec![0.5; GRID.len()];
    let au_grid = interpolate(&au);
    let covered: Vec<bool> = au_grid.iter().map(Option::is_some).collect();
    let coverage = covered.iter().filter(|&&c| c).count() as f64 / GRID.len() as f64;
    let mut values: Vec<Vec<f64>> = vec![
        anomaly(&au_grid),
        anomaly(&interpolate(&ars)),
        match map {
            Some(d) => (0..GRID.len())
                .map(|c| {
                    let (x, y) = GRID.centre(c);
                    let near = d
                        .shears
                        .iter()
                        .map(|s| s.trace_distance(x, y))
                        .fold(f64::INFINITY, f64::min);
                    (-near / 300.0).exp()
                })
                .collect(),
            None => flat(),
        },
        match map {
            Some(d) => (0..GRID.len())
                .map(|c| {
                    let (x, y) = GRID.centre(c);
                    rock_favourability(d.lithology(x, y))
                })
                .collect(),
            None => flat(),
        },
        ranked(
            &idw(&survey(p, "mag"))
                .into_iter()
                .map(|v| v.map(|v| -v))
                .collect::<Vec<_>>(),
        ),
        ranked(&idw(&survey(p, "ip"))),
    ];
    if let (true, Some(d)) = (s.nogo, map) {
        for c in 0..GRID.len() {
            let (x, y) = GRID.centre(c);
            if d.in_reserve(x, y) {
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

/// J2: the share of the open licence the first soil lines cover.
pub const DESK_SHARE: f64 = 0.3;
/// The layers known before any field work: shears, rock and magnetics.
const DESK_LAYERS: [usize; 3] = [2, 3, 4];

/// J2 desk study: where the first soil goes, from the map layers alone.
pub struct Desk {
    /// The weighted mean of the desk layers in each cell, 0–1.
    #[cfg_attr(not(test), expect(dead_code))]
    pub score: Vec<f64>,
    /// The top `DESK_SHARE` of the open cells by score.
    pub area: Vec<bool>,
    /// Soil samples over the area, and over the whole open licence.
    pub samples: usize,
    pub all: usize,
}

/// `None` without the district's geology map: a company's ground has none yet.
pub fn desk(p: &Project, s: &Settings) -> Option<Desk> {
    let map = p.district.as_ref()?;
    let ev = evidence(p, s);
    let w: f64 = DESK_LAYERS.iter().map(|&k| s.weights[k]).sum();
    let score: Vec<f64> = (0..GRID.len())
        .map(|c| {
            DESK_LAYERS
                .iter()
                .map(|&k| s.weights[k] * ev.layers[k].values[c])
                .sum::<f64>()
                / w.max(1e-9)
        })
        .collect();
    let mut open: Vec<usize> = (0..GRID.len())
        .filter(|&c| {
            let (x, y) = GRID.centre(c);
            !map.in_reserve(x, y)
        })
        .collect();
    let all = open.len();
    open.sort_by(|&a, &b| score[b].total_cmp(&score[a]));
    let mut area = vec![false; GRID.len()];
    let n = (all as f64 * DESK_SHARE).round() as usize;
    for &c in &open[..n] {
        area[c] = true;
    }
    // The J3 soil grid: lines 150 m apart, stations 50 m apart.
    let samples =
        |cells: usize| (cells as f64 * GRID.cell * GRID.cell / (150.0 * 50.0)).round() as usize;
    Some(Desk {
        score,
        area,
        samples: samples(n),
        all: samples(all),
    })
}

fn desk_card(p: &Project, s: &Settings) -> Markup {
    html! {
        div.card style="margin-top:12px" {
            h2 style="margin:0 0 6px" { "Before the soil: the desk study" }
            @match desk(p, s) {
                Some(d) => {
                    p { b { (format!("Sample here first: {} soil samples", d.samples)) } (format!(" over the {:.0}% of the licence the map ranks highest: near the mapped shears, on favourable rock and on magnetic lows, against {} for the whole licence.", DESK_SHARE * 100.0, d.all)) }
                    p.small.muted { "Run a few lines outside it too: a real map misses shears. Colour the ground by Desk study to see it. " a href="/engines/desk-study" { "Proof H17: how often that area holds the gold →" } }
                }
                None => p.small { "The deck cannot load a geology map yet, so it cannot rank the licence before the soil. Until it can, sample the whole licence." }
            }
        }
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
    /// E38 on the soil, when a soil table is loaded.
    pub soil: Option<crate::soil_signal::Found>,
}

impl Result {
    /// Soil is loaded and E38 finds no gold signal in it: name no target.
    pub fn quiet(&self) -> bool {
        self.soil.as_ref().is_some_and(|f| !f.report.signal())
    }
}

pub fn run(p: &Project, s: &Settings) -> Option<Result> {
    let ev = evidence(p, s);
    let map = prospectivity::combine(
        &GRID,
        &ev.layers,
        crate::live::DRAWS,
        crate::live::SEED,
        s.top_pct / 100.0,
    )?;
    let soil = crate::soil_signal::found(p);
    if soil.as_ref().is_some_and(|f| !f.report.signal()) {
        return Some(Result {
            map,
            targets: Vec::new(),
            next: Vec::new(),
            ev,
            soil,
        });
    }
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
        soil,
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
    Frame::fit(0.0, district::WIDTH, 0.0, district::HEIGHT, w, 34.0)
}

/// The two places Discovery looks at: real Malaysia, and one tenement.
fn places(p: &Project, tenement: bool) -> Markup {
    let name = if p.demo {
        "Sample district"
    } else {
        "Your tenement"
    };
    html! {
        nav.places {
            a href="/discovery" class=[(!tenement).then_some("on")] { "All Malaysia" }
            a href="/discovery?place=tenement" class=[tenement.then_some("on")] { (name) }
            a href="/discovery/fleet" { "Plan crews and rigs →" }
        }
    }
}

/// The screen opens on real Malaysia; the tenement is asked for by name.
pub fn on_tenement(q: &HashMap<String, String>) -> bool {
    q.get("place").is_some_and(|v| v == "tenement")
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    if !on_tenement(q) {
        return html! {
            (crate::peninsula::screen(places(p, false)))
            div.proofs {
                h2 { "How we know" }
                (crate::peninsula::section())
            }
        };
    }
    let s = Settings::from(q);
    let Some(r) = run(p, &s) else {
        return html! { div.proofs { (places(p, true)) p.flash.err { "Set at least one clue's weight above zero. " a href="/discovery?place=tenement" { "Reset the weights" } } } };
    };
    let collars = collars(p);
    let untested: Vec<&Target> = r
        .targets
        .iter()
        .filter(|t| !tested(&collars, t.x, t.y))
        .collect();
    let next = untested.iter().max_by(|a, b| a.score.total_cmp(&b.score));
    let sure = r.targets.iter().filter(|t| t.p_top >= 0.95).count();
    let source = if p.demo {
        ("synthetic", "Sample district: simulated, scored")
    } else {
        ("yours", "Your data")
    };
    html! {
        form.live #discf action="/discovery" {
            input type="hidden" name="place" value="tenement";
            (space(Space {
                view: "tenement",
                source,
                panel: html! {
                    (places(p, true))
                    div.out #disc-answer {
                        @match next {
                            _ if r.quiet() => {
                                h1 { "No gold signal in the soil" }
                                p.ans { "No anomaly in the soil stands out from the same values shuffled among the stations. Stop sampling here: drop the licence, or test the ground another way." }
                            }
                            Some(t) => {
                                h1 { (format!("Test T{} next, at {:.0} E, {:.0} N", t.rank, t.x, t.y)) }
                                p.ans { (format!("The strongest of {} targets that no hole has tested, out of {} ranked. It has a {:.0}% chance of being in the best {:.0}% of the ground.", untested.len(), r.targets.len(), t.p_top * 100.0, s.top_pct)) }
                            }
                            None => {
                                h1 { "Every target has a hole" }
                                p.ans { (format!("All {} ranked targets are within 300 m of a drill collar.", r.targets.len())) }
                            }
                        }
                        @if !r.quiet() {
                            (trust("screening", &format!("The weights are judgement. {sure} of {} targets stay on top however the weights are redrawn.", r.targets.len())))
                        }
                        (desk_card(p, &s))
                        @if let Some(f) = &r.soil { (crate::soil_signal::card(f)) }
                        @if let Some(f) = crate::streams::found(p) { (crate::streams::card(&f)) }
                        @if let (Some(t), false) = (next, r.quiet()) { (crate::scout::plan_card(p, t.rank, (t.x, t.y))) }
                    }
                    (tool(1, "Say how much each clue counts", "Move a slider and the map, the targets and the answer change together.", html! {
                        @for ((key, label, about), w) in LAYERS.iter().zip(s.weights) {
                            div title=(about) { (slider(&format!("w_{key}"), label, w, 0.0, 5.0, 0.5, "")) }
                        }
                        (slider("sd", "How unsure you are of these weights", s.sd, 0.0, 1.5, 0.1, "±"))
                        (slider("top", "Call it a target if in the best", s.top_pct, 1.0, 20.0, 1.0, "%"))
                        label.row { input type="checkbox" name="nogo" value="on" checked[s.nogo] onchange="this.nextElementSibling.disabled=this.checked"; input type="hidden" name="nogo" value="off" disabled[s.nogo]; "Keep out of the forest reserve" }
                    }))
                    (tool(2, "Colour the ground by", "The combined answer, or one clue on its own to see what drives it.", html! {
                        div.chips {
                            @for (v, label) in [("ptop", "Chance of a target"), ("mean", "Score"), ("sd", "Doubt")].into_iter().chain(p.district.as_ref().map(|_| ("desk", "Desk study"))).chain(LAYERS.iter().map(|l| (l.0, l.1))) {
                                label { input type="radio" name="view" value=(v) checked[s.view == v]; span { (label) } }
                            }
                        }
                    }))
                    (tool(3, "Test your judgement", &format!("Nobody knows the right weights. Play {} draws of them and watch which ground stays on top.", crate::live::DRAWS), html! {
                        div.chips { button type="button" #play { "Play" } button type="button" #stop { "Back to the answer" } }
                        input #call type="range" min="0" max=(crate::live::DRAWS) value="0" aria-label="Judgement call";
                        output #callout {}
                    }))
                    (tool(4, "Choose what to show", "Turn marks off to look at one thing at a time.", html! {
                        div.chips {
                            @for (v, label, on) in [("targets", "Targets", true), ("next", "Sample next", true), ("collars", "Drill holes", true), ("shears", "Shear zones", true), ("soil", "Soil samples", false)] {
                                label { input type="checkbox" data-show=(v) checked[on]; span { (label) } }
                            }
                        }
                    }))
                },
                key: html! {
                    (key("Low to high", &[("#c4ecdf", "Low"), ("#55c795", ""), ("#ffd21f", "Middle"), ("#ff8a00", ""), ("#e8283f", ""), ("#8e0063", "High")]))
                    div style="margin-top:6px" { (key("Pins", &[("#e8283f", "Target, not drilled"), ("#10203a", "Target, drilled"), ("#1757ff", "Sample here next")])) }
                },
                chart: html! {
                    b { "Ranked targets" }
                    span.small.muted { "Chance of being in the best ground. Click to fly there." }
                    div.out #disc-bars {
                        @for (k, t) in r.targets.iter().enumerate() {
                            button.bar type="button" data-target=(k) {
                                span { "T" (t.rank) }
                                i { em style=(format!("width:{:.0}%", t.p_top * 100.0)) class=[tested(&collars, t.x, t.y).then_some("done")] {} }
                                span { (format!("{:.0}%", t.p_top * 100.0)) }
                            }
                        }
                    }
                },
            }))
        }
        div.proofs {
            h2 { "How we know" }
            p.muted { "E5 weighted overlay" (badge("screen")) " on a 50 m grid; soil covers " (format!("{:.0}%", r.ev.coverage * 100.0)) " of the ground, and cells with no sample within 250 m score 0.25. E7 where to sample next" (badge("screen")) "." }
            div.grid.g2e #disc-tables {
                div.card {
                    h2 { "Ranked targets" }
                    table.t {
                        thead { tr { th { "#" } th.n { "East" } th.n { "North" } th.n { "Score" } th.n { "± " } th.n { "P(top)" } th { "Rock" } th { "Status" } } }
                        tbody {
                            @for t in &r.targets {
                                tr {
                                    td { (t.rank) } td.n { (format!("{:.0}", t.x)) } td.n { (format!("{:.0}", t.y)) }
                                    td.n { (format!("{:.2}", t.score)) } td.n { (format!("{:.2}", t.sd)) } td.n { (format!("{:.0}%", t.p_top * 100.0)) }
                                    td { (crate::live::rock_at(p, t.x, t.y)) }
                                    td { @if tested(&collars, t.x, t.y) { span.pill.pass { "drilled" } } @else { span.pill.warn { "untested" } } }
                                }
                            }
                        }
                    }
                    p.small.muted { "Peaks at least 400 m apart. The Exploration centre plans the holes." }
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
                    p.small.muted { "Screening rule: value = P(top) × (1 − P(top)) × score, at least 120 m from any soil sample." }
                }
            }
            (regolith_card(p))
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

    /// The shears, rock units, fallback magnetics and no-go zone are the sample
    /// tenement's. A company's ground, even with the same soil, never gets them.
    #[test]
    fn demo_geology_stays_out_of_the_users_ground() {
        let sample = Project::demo();
        let flat = |v: &[f64]| v.iter().all(|x| (x - v[0]).abs() < 1e-12);
        let e = evidence(&sample, &Settings::from(&HashMap::new()));
        assert!(
            !flat(&e.layers[2].values) && !flat(&e.layers[3].values) && !flat(&e.layers[4].values)
        );
        let none = evidence(&Project::company(), &Settings::from(&HashMap::new()));
        for k in [2, 3, 4] {
            assert!(
                flat(&none.layers[k].values),
                "{} on empty ground",
                none.layers[k].name
            );
        }
        let csv = sample.table("soil").unwrap().to_csv();
        let mut p = Project::company();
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
    fn the_tenement_screen_leads_with_the_best_untested_target() {
        let p = Project::demo();
        let r = run(&p, &Settings::from(&tenement())).unwrap();
        let drilled = collars(&p);
        let best = r
            .targets
            .iter()
            .filter(|t| !tested(&drilled, t.x, t.y))
            .max_by(|a, b| a.score.total_cmp(&b.score))
            .expect("the demo has an untested target");
        let h = page(&p, &tenement()).into_string();
        assert!(h.contains("data-view=\"tenement\"") && h.contains("Sample district: simulated"));
        // The headline names the same pin the map shows.
        let want = format!(
            "Test T{} next, at {:.0} E, {:.0} N",
            best.rank, best.x, best.y
        );
        assert!(h.contains(&want), "{want}");
        // The streams sit under the answer. In the sample they show no gold,
        // as in most gold districts of H11.
        assert!(h.contains("Stream catchments (E39)"), "no card");
        assert!(h.contains("No stream sample is above the threshold"));
        // The drill plan is for the target the headline names.
        assert!(h.contains(&format!("Drill plan for T{} (E40)", best.rank)));
    }

    /// J2: before any soil, the map layers alone pick the first 30% to sample.
    #[test]
    fn the_desk_study_ranks_the_licence_on_the_map_alone() {
        // The sample district has no reserve; take the first district with one.
        let seed = (1..)
            .find(|&s| {
                !mine_deck_engines::district::District::new(s)
                    .reserve
                    .is_empty()
            })
            .expect("a district with a reserve");
        let p = crate::sample::project(seed).0;
        let map = p.district.as_ref().expect("a map");
        let open: Vec<usize> = (0..GRID.len())
            .filter(|&c| {
                let (x, y) = GRID.centre(c);
                !map.in_reserve(x, y)
            })
            .collect();
        assert!(open.len() < GRID.len(), "the district has a reserve");
        // With the reserve layers live, its ground could rank high; it is still out.
        let s = Settings::from(&HashMap::from([("nogo".to_string(), "off".to_string())]));
        let d = desk(&p, &s).expect("the sample has a map");
        let n = d.area.iter().filter(|&&a| a).count();
        assert_eq!(n, (open.len() as f64 * DESK_SHARE).round() as usize);
        assert!(
            open.iter().filter(|&&c| d.area[c]).count() == n,
            "none in the reserve"
        );
        // One soil station in three 50 m cells: lines 150 m apart, stations 50 m apart.
        assert_eq!(d.samples, (n as f64 / 3.0).round() as usize);
        assert_eq!(d.all, (open.len() as f64 / 3.0).round() as usize);
        // The area is the top of the desk score: no cell outside beats one inside.
        let low = open
            .iter()
            .filter(|&&c| d.area[c])
            .map(|&c| d.score[c])
            .fold(f64::INFINITY, f64::min);
        assert!(open
            .iter()
            .filter(|&&c| !d.area[c])
            .all(|&c| d.score[c] <= low));
        // The soil does not move it.
        let mut q = crate::sample::project(seed).0;
        q.tables.retain(|t| t.name != "soil");
        assert_eq!(desk(&q, &s).expect("a map").area, d.area);
        // Closer to a shear scores higher, all else equal.
        let mut far = Settings::from(&tenement());
        far.weights = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        let only = desk(&p, &far).expect("a map");
        let sh = &map.shears[0];
        let (on, off) = (
            sh.at(sh.length() / 2.0, 0.0),
            sh.at(sh.length() / 2.0, 600.0),
        );
        assert!(only.score[cell(on.0, on.1)] > only.score[cell(off.0, off.1)]);
        // A company's ground has no map, so nothing is ranked.
        assert!(desk(&Project::company(), &s).is_none());
    }

    #[test]
    fn the_tenement_screen_says_where_to_sample_first() {
        let p = Project::demo();
        let d = desk(&p, &Settings::from(&tenement())).expect("a map");
        let h = page(&p, &tenement()).into_string();
        let want = format!("Sample here first: {} soil samples", d.samples);
        assert!(h.contains(&want), "{want}");
        assert!(h.contains(&format!("{} for the whole licence", d.all)));
        assert!(h.contains("value=\"desk\"") && h.contains("/engines/desk-study"));
        let c = page(&Project::company(), &tenement()).into_string();
        assert!(c.contains("cannot load a geology map yet") && !c.contains("value=\"desk\""));
    }

    /// H8 found the page names a target on every barren licence; E38 lets it stop.
    #[test]
    fn a_licence_with_no_soil_signal_gets_no_target_and_is_told_to_stop() {
        use mine_deck_engines::district::District;
        let quiet = |s: u64| {
            let d = District::new(s);
            let soil = crate::sample::soil(&d);
            !d.holds_gold()
                && !crate::soil_signal::on_table(&soil, true)
                    .unwrap()
                    .report
                    .signal()
        };
        let seed = (1..=200)
            .find(|&s| quiet(s))
            .expect("a barren district with no signal");
        let (p, t1) = crate::sample::project(seed);
        assert!(t1.is_none());
        let r = run(&p, &Settings::from(&tenement())).unwrap();
        assert!(r.quiet() && r.targets.is_empty() && r.next.is_empty());
        let h = page(&p, &tenement()).into_string();
        assert!(h.contains("No gold signal in the soil"));
        assert!(h.contains("Threshold: gold above the median"));
        let step = &crate::journey::steps(&p)[2];
        assert!(step.next.contains("stop sampling"), "{}", step.next);
        // The sample district's gold does show, so its targets stay.
        let demo = run(&Project::demo(), &Settings::from(&tenement())).unwrap();
        assert!(!demo.quiet() && !demo.targets.is_empty());
    }

    #[test]
    fn calibrated_hvsr_recovers_the_demo_depth_better_than_the_published_law() {
        let mut p = Project::demo();
        let r = regolith(&p).expect("demo stations");
        assert!(r.law.n >= 3, "calibrated on the holes at stations");
        let err = |law: &mine_deck_engines::hvsr::Law| {
            r.stations
                .iter()
                .map(|&(x, y, f)| {
                    (law.depth(f) / p.district.as_ref().unwrap().regolith_depth(x, y) - 1.0).abs()
                })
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
