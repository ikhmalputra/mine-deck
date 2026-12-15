//! The Exploration centre: the deposit in 3-D with its in-place estimate and
//! range, a planner that predicts what a new hole will cut, and below it the
//! proof: section, intercepts, variograms and cross-validation.

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::economics;
use mine_deck_engines::estimate::{self, Intercept, Realised, Uncertainty};
use mine_deck_engines::gold_plant::GRAMS_PER_TROY_OZ;
use mine_deck_engines::voi;

use crate::layout::{badge, slider};
use crate::project::{collar_surface, HoleData, Method, Model, Planned, Project};
use crate::space::{key, space, tool, trust, Space};
use crate::store::num;
use crate::svg::{self, Frame};

pub struct Settings {
    pub offset: f64,
    pub width: f64,
    pub icut: f64,
    /// The discovery bar, g·m.
    pub bar: f64,
    pub cutoff: f64,
    pub density: f64,
    pub density_sd: f64,
    pub volume_sd: f64,
    pub method: Method,
    pub plan: Planned,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        Settings {
            offset: g("offset", 0.0),
            width: g("width", 60.0).clamp(10.0, 400.0),
            icut: g("icut", 0.5).max(0.0),
            bar: g("bar", crate::scout::BAR).max(0.0),
            cutoff: g("cutoff", 0.5).max(0.0),
            density: g("density", 2.6).max(0.5),
            density_sd: g("density_sd", 0.08).max(0.0),
            volume_sd: g("volume_sd", 0.15).max(0.0),
            method: Method::from_query(q.get("est")),
            plan: Planned {
                id: q
                    .get("pid")
                    .cloned()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "PLAN-1".into()),
                x: g("x", f64::NAN),
                y: g("y", f64::NAN),
                azimuth: g("az", f64::NAN),
                dip: g("dip", -55.0),
                length: g("len", 260.0).clamp(10.0, 2000.0),
            },
        }
    }
}

pub const REALISATIONS: u32 = 500;
pub const SEED: u64 = 20_261_206;

/// The in-place realisations at a cut-off, shared with the Processing centre
/// so both centres walk the same realisations.
pub fn realisations(
    m: &Model,
    cutoff: f64,
    density: f64,
    density_sd: f64,
    volume_sd: f64,
) -> Vec<Realised> {
    let u = Uncertainty {
        density,
        density_sd,
        volume_sd,
        cutoff,
    };
    estimate::monte_carlo_by_domain(
        &m.blocks,
        &m.grades,
        &m.composite_grades,
        &u,
        m.density.as_ref().map(|d| &d.domains),
        REALISATIONS,
        SEED,
    )
}

/// One sentence for step 3 and this page when no core density is loaded.
pub const NO_DENSITY: &str = "No core density is loaded, so every tonne uses one density of 2.6 t/m³. At Selinsing, oxide ore is 2.20 t/m³, so oxide tonnes may be about 15% too high. Weigh core pieces in air and in water in each weathering zone, and load them as a density table.";

/// J6.5: each ore type's density from the core pieces.
fn density_card(m: &Model) -> Markup {
    let Some(d) = &m.density else {
        return html! { p.small { b { "Density by weathering zone. " } (NO_DENSITY) } };
    };
    html! {
        h3 { "Density by weathering zone" }
        table.t {
            thead { tr { th { "Domain" } th.n { "Core pieces" } th.n { "Density, t/m³" } } }
            tbody {
                @for (k, c) in d.codes.iter().enumerate() {
                    tr {
                        td { (c) }
                        td.n { (d.n[k]) }
                        td.n { @match d.domains.density[k] { Some((mean, se)) => (format!("{mean:.2} ± {se:.2}")), None => "not measured: the sliders' density" } }
                    }
                }
            }
        }
        p.small.muted { "Each block takes the domain of the nearest hole's interval at its height. The realisations, the pit and step 5 use these densities; the sliders above set only the domains with no pieces. For comparison, Selinsing's mineralised ore is 2.20 oxide, 2.47 transition and 2.66 fresh (Snowden, 2019)." }
    }
}

/// A collar spot worth drilling next (E7): the centre of a plan column.
pub struct Spot {
    pub x: f64,
    pub y: f64,
    /// Chance that the column's most uncertain block is above the cut-off.
    pub p: f64,
    /// Gold at stake in the column, grams.
    pub score: f64,
}

/// Chance a block is above the cut-off, and the gold at stake in it: that
/// chance times the chance it is not, times the block's metal.
fn at_stake(g: f64, var: f64, cutoff: f64, tonnes: f64) -> (f64, f64) {
    if var <= 0.0 {
        return (if g >= cutoff { 1.0 } else { 0.0 }, 0.0);
    }
    // shortcut: block grade read as normal(kriged grade, kriging variance); gold is skewed, so upgrade to conditional simulation when it exists.
    let p = 1.0 - voi::cdf((cutoff - g) / var.sqrt());
    (p, p * (1.0 - p) * tonnes * g.max(0.0))
}

/// The `n` plan columns with the most gold at stake, at least three blocks
/// apart so the holes test different ground. Needs kriging variance.
pub fn where_next(m: &Model, cutoff: f64, density: f64, n: usize) -> Vec<Spot> {
    let b = &m.blocks;
    let t = b.volume() * density;
    let cols = b.nx * b.ny;
    let mut score = vec![0.0; cols];
    let mut worst = vec![(0.0, 0.5); cols];
    for (k, (g, v)) in m.grades.iter().zip(&m.variance).enumerate() {
        if let (Some(g), Some(v)) = (g, v) {
            let (p, s) = at_stake(*g, *v, cutoff, t);
            score[k % cols] += s;
            if s > worst[k % cols].0 {
                worst[k % cols] = (s, p);
            }
        }
    }
    let mut order: Vec<usize> = (0..cols).filter(|&c| score[c] > 0.0).collect();
    order.sort_by(|a, c| score[*c].total_cmp(&score[*a]));
    let gap = 3.0 * b.dx.max(b.dy);
    let mut spots: Vec<Spot> = Vec::new();
    for c in order {
        let (x, y) = (
            b.x0 + (c % b.nx) as f64 * b.dx + b.dx / 2.0,
            b.y0 + (c / b.nx) as f64 * b.dy + b.dy / 2.0,
        );
        if spots.iter().all(|s| (s.x - x).hypot(s.y - y) >= gap) {
            spots.push(Spot {
                x,
                y,
                p: worst[c].1,
                score: score[c],
            });
            if spots.len() == n {
                break;
            }
        }
    }
    spots
}

/// Section frame: origin at the collar centroid, `dir` along the drilling.
pub(crate) struct Section {
    pub cx: f64,
    pub cy: f64,
    dir: (f64, f64),
    pub strike: (f64, f64),
}

impl Section {
    fn uv(&self, x: f64, y: f64) -> (f64, f64) {
        let (px, py) = (x - self.cx, y - self.cy);
        (
            px * self.dir.0 + py * self.dir.1,
            px * self.strike.0 + py * self.strike.1,
        )
    }
    fn xy(&self, u: f64, v: f64) -> (f64, f64) {
        (
            self.cx + u * self.dir.0 + v * self.strike.0,
            self.cy + u * self.dir.1 + v * self.strike.1,
        )
    }
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

pub(crate) fn section_of(p: &Project, holes: &[HoleData]) -> Section {
    let n = holes.len().max(1) as f64;
    let cx = holes.iter().map(|h| h.collar.x).sum::<f64>() / n;
    let cy = holes.iter().map(|h| h.collar.y).sum::<f64>() / n;
    let az_col = p.table("collars").and_then(|t| t.col("azimuth"));
    let az = median(
        p.table("collars")
            .zip(az_col)
            .map(|(t, k)| t.rows.iter().filter_map(|r| num(&r[k])).collect())
            .unwrap_or_default(),
    );
    let a = az.to_radians();
    let dir = (a.sin(), a.cos());
    Section {
        cx,
        cy,
        dir,
        strike: (dir.1, -dir.0),
    }
}

/// Points along a planned hole, straight from the collar.
pub(crate) fn planned_path(pl: &Planned, z0: f64, step: f64) -> Vec<(f64, f64, f64, f64)> {
    let (a, d) = (pl.azimuth.to_radians(), pl.dip.to_radians());
    let t = (d.cos() * a.sin(), d.cos() * a.cos(), d.sin());
    let mut out = Vec::new();
    let mut md = 0.0;
    while md <= pl.length + 1e-9 {
        out.push((md, pl.x + t.0 * md, pl.y + t.1 * md, z0 + t.2 * md));
        md += step;
    }
    out
}

pub(crate) fn block_at(m: &Model, x: f64, y: f64, z: f64) -> Option<f64> {
    let b = &m.blocks;
    let i = ((x - b.x0) / b.dx).floor();
    let j = ((y - b.y0) / b.dy).floor();
    let k = ((z - b.z0) / b.dz).floor();
    if i < 0.0 || j < 0.0 || k < 0.0 || i >= b.nx as f64 || j >= b.ny as f64 || k >= b.nz as f64 {
        return None;
    }
    m.grades[(k as usize * b.ny + j as usize) * b.nx + i as usize]
}

pub struct Prediction {
    pub intercepts: Vec<Intercept>,
    pub nearest: f64,
    pub z0: f64,
}

pub fn predict(
    m: &Model,
    collars: &[mine_deck_engines::drillhole::Xyz],
    pl: &Planned,
    icut: f64,
) -> Prediction {
    let z0 = collar_surface(collars, pl.x, pl.y);
    let path = planned_path(pl, z0, 2.0);
    let mut intervals = Vec::new();
    let mut nearest = f64::INFINITY;
    for w in path.windows(2) {
        let (md0, _, _, _) = w[0];
        let (md1, x, y, z) = w[1];
        for c in &m.composites {
            let d = ((c.x - x).powi(2) + (c.y - y).powi(2) + (c.z - z).powi(2)).sqrt();
            nearest = nearest.min(d);
        }
        let g = block_at(m, x, y, z).unwrap_or(0.0);
        intervals.push(mine_deck_engines::drillhole::Interval {
            from: md0,
            to: md1,
            grade: g,
            domain: String::new(),
        });
    }
    let intercepts = estimate::intercepts(&intervals, icut, 4.0, 2.0);
    Prediction {
        intercepts,
        nearest,
        z0,
    }
}

/// The hole being planned. With no position given: a step-out behind the
/// deepest collar on the current section, to test down-dip of the drilling.
pub(crate) fn planned(s: &Settings, holes: &[HoleData], sec: &Section) -> Planned {
    let mut pl = s.plan.clone();
    if !(pl.x.is_finite() && pl.y.is_finite()) {
        let back = holes
            .iter()
            .map(|h| sec.uv(h.collar.x, h.collar.y))
            .filter(|(_, v)| (v - s.offset).abs() <= s.width / 2.0)
            .map(|(u, _)| u)
            .fold(f64::INFINITY, f64::min);
        let u = if back.is_finite() {
            back - 70.0
        } else {
            -150.0
        };
        let (x, y) = sec.xy(u, s.offset);
        pl.x = x.round();
        pl.y = y.round();
    }
    if !pl.azimuth.is_finite() {
        pl.azimuth = (sec.dir.0.atan2(sec.dir.1).to_degrees() + 360.0)
            .rem_euclid(360.0)
            .round();
    }
    pl
}

/// A quantity as said aloud: two figures, thousands grouped.
pub(crate) fn about(v: f64) -> String {
    if v < 0.5 {
        return "0".into();
    }
    let step = 10f64.powi((v.log10().floor() as i32 - 1).max(0));
    let s = (((v / step).round() * step) as u64).to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let d = p.drilling();
    if d.holes.is_empty() {
        return html! { h1 { "Exploration centre" } div.card { p { "No drilled holes could be read. Load collars, surveys and assays in the Data centre." } @for i in &d.issues { p.small.muted { (i) } } } };
    }
    let m = p.model_with(s.method);
    let sec = section_of(p, &d.holes);
    let collars: Vec<_> = d.holes.iter().map(|h| h.collar).collect();

    // Intercepts per hole.
    let mut ints: Vec<(String, Intercept)> = Vec::new();
    for h in &d.holes {
        for i in estimate::intercepts(&h.intervals, s.icut, 2.0, 2.0) {
            ints.push((h.id.clone(), i));
        }
    }
    ints.sort_by(|a, b| (b.1.grade * b.1.length()).total_cmp(&(a.1.grade * a.1.length())));
    let metres: f64 = d.holes.iter().map(|h| h.depth).sum();

    // Estimate.
    let block_t = m.blocks.volume() * s.density;
    let cutoffs = [0.2, 0.3, 0.5, 0.8, 1.0, 1.5, 2.0, 3.0];
    let gt = estimate::grade_tonnage(&m.grades, block_t, &cutoffs);
    let reals = realisations(&m, s.cutoff, s.density, s.density_sd, s.volume_sd);
    let mut oz: Vec<f64> = reals.iter().map(|r| r.metal / GRAMS_PER_TROY_OZ).collect();
    oz.sort_by(f64::total_cmp);
    let mut tn: Vec<f64> = reals.iter().map(|r| r.tonnes).collect();
    tn.sort_by(f64::total_cmp);
    let mut gr: Vec<f64> = reals.iter().map(|r| r.grade).collect();
    gr.sort_by(f64::total_cmp);
    let pc = |v: &[f64], q: f64| {
        if v.is_empty() {
            0.0
        } else {
            economics::percentile(v, q)
        }
    };

    let pl = planned(&s, &d.holes, &sec);
    let pred = predict(&m, &collars, &pl, s.icut);
    // Kriging variance drives the spots, whichever method draws the blocks.
    let spots = where_next(&p.model(), s.cutoff, s.density, 5);

    let source = if p.demo {
        ("synthetic", "Sample district: simulated holes, scored")
    } else {
        ("yours", "Your data")
    };
    let p50 = pc(&oz, 0.5);
    let near = gt
        .iter()
        .map(|r| (r.cutoff - s.cutoff).abs())
        .fold(f64::INFINITY, f64::min);
    let most = gt.first().map_or(0.0, |r| r.metal).max(1e-9);
    let body = format!("{:.1} g/t and up", s.cutoff);
    html! {
        form.live action="/exploration" #exf {
            (space(Space {
                view: "deposit",
                source,
                panel: html! {
                    nav.places {
                        @if let Some(t) = q.get("from") { a href="/discovery?place=tenement" { "← Back to " (t) " on the tenement" } }
                        @if p.is_yours("collars") || p.is_yours("assays") { a href="/exploration/replay" { "Proof: the Selinsing replay →" } }
                        @else { a href="/exploration" { "← Selinsing, the real mine" } }
                    }
                    div.out #ex-head {
                        @if d.holes.len() < 3 {
                            h1 { "Too few holes to size a deposit" }
                            p.ans { (d.holes.len()) " holes read. Drill or load at least three before trusting any total." }
                        } @else if p50 <= 0.0 {
                            h1 { (format!("No rock reaches {:.1} g/t", s.cutoff)) }
                            p.ans { "Lower the cut-off to see what the holes found." }
                        } @else {
                            h1 { "About " (about(p50)) " ounces of gold" }
                            p.ans { (format!("It could be less or more: 9 chances in 10 of at least {}, 1 in 10 of more than {}. That is {} tonnes at {:.2} g/t.", about(pc(&oz, 0.1)), about(pc(&oz, 0.9)), svg::short(pc(&tn, 0.5)), pc(&gr, 0.5))) }
                        }
                        (trust("screening", &format!("From {} holes, {metres:.0} m of drilling. Not a reportable resource.", d.holes.len())))
                    }
                    (tool(1, "Choose the lowest grade worth mining", "Rock poorer than this is left out. The gold shape and the ounces change to match.", html! {
                        (slider("cutoff", "Lowest grade", s.cutoff, 0.2, 3.0, 0.1, "g/t"))
                        div.chips {
                            label title="Kriging that estimates the vein and the rock around it apart (E42)" { input type="radio" name="est" value="vein" checked[s.method == Method::Vein]; span { "Vein domain" } }
                            label title="The vein domain within each weathering zone: a block takes grade only from samples in its own zone (E42)" { input type="radio" name="est" value="zoned" checked[s.method == Method::Zoned]; span { "Vein domain by zone" } }
                            label title="Ordinary block kriging without a vein domain, kept for comparison" { input type="radio" name="est" value="ok" checked[s.method == Method::Kriging]; span { "Kriging" } }
                            label title="Inverse distance, a simpler estimate kept for comparison" { input type="radio" name="est" value="idw" checked[s.method == Method::Idw]; span { "Inverse distance" } }
                        }
                    }))
                    (tool(2, "Choose what you see", "Turn parts off to look at one thing at a time.", html! {
                        div.chips {
                            @for (v, label, on) in [("body", "Gold shape", true), ("holes", "Drill holes", true), ("ground", "Ground", true), ("next", "Drill next", true), ("ellipsoid", "Search reach", false)] {
                                label { input type="checkbox" data-show=(v) checked[on]; span { (label) } }
                            }
                        }
                    }))
                    (tool(3, "Cut a slice", "Look inside: keep one slab across the deposit. The section further down shows the same slab.", html! {
                        div.chips { label { input type="checkbox" data-show="slice"; span { "Show only the slice" } } }
                        (slider("offset", "Position along the deposit", s.offset, -600.0, 600.0, 20.0, "m"))
                        (slider("width", "Thickness", s.width, 20.0, 200.0, 10.0, "m"))
                    }))
                    (tool(4, "Plan the next hole", "Drag the white ✥ label in the picture, or click the ground, to try a spot. The blue marker is where one hole teaches the most.", html! {
                        div.out #ex-next {
                            @if let Some(b) = spots.first() {
                                p.small { b { (format!("Blue marker: {:.0} E, {:.0} N. ", b.x, b.y)) } (format!("The ground there has a {:.0}% chance of beating the cut-off, the closest call with the most gold at stake.", b.p * 100.0)) }
                            }
                        }
                        div.fields {
                            label { "ID" input name="pid" value=(pl.id); }
                            label { "East" input name="x" value=(format!("{:.0}", pl.x)); }
                            label { "North" input name="y" value=(format!("{:.0}", pl.y)); }
                            label { "Azimuth" input name="az" value=(format!("{:.0}", pl.azimuth)); }
                            label { "Dip" input name="dip" value=(format!("{:.0}", pl.dip)); }
                            label { "Length m" input name="len" value=(format!("{:.0}", pl.length)); }
                        }
                        div.out #ex-pred {
                            h3 { "What it should cut" }
                            @if pred.intercepts.is_empty() { p.small.muted { "No interval above " (s.icut) " g/t in the model along this path." } }
                            @for i in &pred.intercepts { p.small { b { (format!("{:.0} m @ {:.2} g/t", i.length(), i.grade)) } " from " (format!("{:.0}", i.from)) " m" } }
                            p.small.muted { "Nearest sample: " (format!("{:.0} m", pred.nearest)) ". " @if pred.nearest > 40.0 { "The model has no data this far out, so this is a guess: the hole would test new ground." } @else { "Close to existing data: a fair prediction, but it teaches less." } }
                        }
                        button type="submit" formaction="/exploration/plan" formmethod="post" { "Add to the drill programme" }
                        div.out #ex-prog {
                            @let planned = p.planned();
                            @if !planned.is_empty() {
                                table.t { tbody { @for h in &planned { tr { td { (h.id) } td.n { (format!("{:.0} E {:.0} N", h.x, h.y)) } td.n { (format!("{:.0}/{:.0}", h.azimuth, h.dip)) } td.n { (format!("{:.0} m", h.length)) } } } } }
                                p.small.muted { "Export it from the Data centre (table planned_holes)." }
                            }
                        }
                    }))
                },
                key: html! {
                    div.out #ex-key {
                        (key("Gold in the rock", &[("#ffc21a", body.as_str()), ("#ff6a00", "1.5 g/t and up"), ("#ff2d78", "2 g/t and up, richest")]))
                        div style="margin-top:6px" { (key("Marks", &[("#a9bbee", "Drill hole"), ("#35e0ff", "Drill here next"), ("#ffffff", "Your planned hole"), ("#5f86e8", "Ground")])) }
                    }
                },
                chart: html! {
                    b { "Be pickier, keep fewer ounces" }
                    span.small.muted { "Ounces left at each lowest grade (g/t), counted block by block, so a little off the headline's middle of 500 trials. Click one." }
                    div.out #ex-gt {
                        @for r in &gt {
                            button.bar type="button" data-cut=(r.cutoff) {
                                span { (format!("{:.1}", r.cutoff)) }
                                i { em style=(format!("width:{:.0}%", r.metal / most * 100.0)) class=[((r.cutoff - s.cutoff).abs() <= near).then_some("on")] {} }
                                span { (svg::short(r.metal / GRAMS_PER_TROY_OZ)) }
                            }
                        }
                    }
                },
            }))
            div.proofs {
                h2 { "How we know" }
                p.small.muted { "The gold shape above is smoothed for the eye. Tonnes, grades and ounces come from the block model below it." }
                div.out #ex-class { (crate::choose_page::cards(p, s.cutoff, s.density)) }
                @if !d.issues.is_empty() {
                    details.card.tight style="margin-bottom:12px" { summary { (d.issues.len()) " data issues found while reading the holes (they were left out)" } @for i in d.issues.iter().take(30) { div.small.muted { (i) } } }
                }
                @if d.below_detection > 0 || d.holes.iter().any(|h| !h.surveyed) {
                    p.small.muted { (d.below_detection) " assays below detection are used at half the detection limit. " (d.holes.iter().filter(|h| !h.surveyed).count()) " holes have no downhole survey and are drawn straight from the collar." }
                }
                div.card {
                    div.row style="justify-content:space-between" { h2 style="margin:0" { "Cross-section" } span.small.muted { "looking along strike; blocks by " (m.method.label()) (badge("screen")) } }
                    div.out #ex-sec { (PreEscaped(section_svg(&d.holes, &m, &sec, &s, &pl, &pred, &collars))) (PreEscaped(svg::grade_legend())) }
                }
                div.grid.g2e style="margin-top:14px" {
                div.card {
                    h2 { "Significant intercepts" }
                    (slider("icut", "Intercept cut-off", s.icut, 0.1, 3.0, 0.1, "g/t"))
                    div.out #ex-ints {
                        div.scroll style="max-height:330px" {
                            table.t {
                                thead { tr { th { "Hole" } th.n { "From" } th.n { "Length" } th.n { "g/t" } th.n { "g·m" } } }
                                tbody { @for (h, i) in ints.iter().take(60) { tr { td { (h) } td.n { (format!("{:.0}", i.from)) } td.n { (format!("{:.0} m", i.length())) } td.n { (format!("{:.2}", i.grade)) } td.n { (format!("{:.1}", i.grade * i.length())) } } } }
                            }
                        }
                        p.small.muted { (ints.len()) " intercepts. Up to 2 m of internal waste, at least 2 m long." }
                    }
                    h3 { "Discovery test" }
                    (slider("bar", "Discovery bar", s.bar, 2.0, 50.0, 1.0, "g·m"))
                    div.out #ex-disc { (crate::scout::test_card(p, &d, &m, s.bar)) }
                }
                div.card {
                    h2 { "How wide the range is" }
                    (slider("density", "Dry bulk density", s.density, 1.6, 3.2, 0.05, "t/m³"))
                    (slider("density_sd", "± density", s.density_sd, 0.0, 0.4, 0.01, "t/m³"))
                    (slider("volume_sd", "± volume (share)", s.volume_sd, 0.0, 0.5, 0.01, ""))
                    (density_card(&m))
                    p.small.muted { "E9 volumetric Monte Carlo" (badge("screen")) ": " (REALISATIONS) " realisations of density, volume and mean grade (bootstrap of the composites). Blocks are 20 × 20 × 10 m, estimated from up to 12 composites. E10 kriging" (badge("ref")) " (it reproduces the Isaaks & Srivastava worked example) uses 2 × 2 × 2 block discretisation on the variogram fitted below, in two search passes; inverse distance searches 55 m and is kept for comparison. This is a screening estimate, not a reportable resource." }
                }
                }
            div.grid.g2e.out #ex-vario style="margin-top:14px" {
                div.card {
                    h2 { "Directional variograms" }
                    (PreEscaped(variogram_svg(&m)))
                    p.small.muted { "Points: experimental semivariograms along the three axes of the fitted ellipsoid (±22.5° cones, " (crate::project::LAG) " m lags, sized by pairs). Lines: the spherical model along each axis. Nugget and sill come from the omnidirectional variogram; ranges are fitted per axis by weighted least squares (Cressie weights)." }
                }
                div.card {
                    h2 { "Model, orientation and proof" }
                    @let v = m.variogram;
                    table.t { tbody {
                        tr { td { "Plane through the mineralised composites" } td.n { (format!("strike {:03.0}°, dip {:.0}°", v.azimuth, v.dip)) } td.n.muted { (m.aniso.plane_points) " composites above background" } }
                        tr { td { "Major axis" } td.n { (format!("{:.0} m", v.range)) } td.n.muted { (format!("rake {:.0}° from strike, in the plane", v.rake)) } }
                        tr { td { "Semi-major axis" } td.n { (format!("{:.0} m", v.range * v.minor_ratio)) } td.n.muted { "in the plane, at right angles" } }
                        tr { td { "Minor axis" } td.n { (format!("{:.0} m", v.range * v.vert_ratio)) } td.n.muted { "across the plane (thickness direction)" } }
                        tr { td { "Nugget" } td.n { (format!("{:.3}", v.nugget)) } td.n.muted { (format!("{:.0}% of the sill", v.nugget / (v.nugget + v.sill).max(1e-12) * 100.0)) } }
                        tr { td { "Sill (nugget + spherical)" } td.n { (format!("{:.3}", v.nugget + v.sill)) } td.n.muted { (format!("composite variance {:.3}", variance_of(&m.composite_grades))) } }
                    } }
                    @if matches!(m.method, Method::Vein | Method::Zoned) {
                        p.small { (vein_note(&m)) " " @if m.zones.is_empty() { a href="/engines/vein" { "How well it works (H14)" } } @else { a href="/engines/zoned" { "How well it works (H19): worse than the vein domain" } } }
                    }
                    h3 { "Cross-validation: each hole estimated without itself" }
                    @if let (Some(ok), Some(iw)) = (m.xval_ok, m.xval_idw) {
                        table.t {
                            thead { tr { th { "" } th.n { "Kriging" } th.n { "Inverse distance" } th { "Best" } } }
                            tbody {
                                tr { td { "Correlation, estimate to truth" } td.n { b { (format!("{:.2}", ok.correlation)) } } td.n { (format!("{:.2}", iw.correlation)) } td.small.muted { "1" } }
                                tr { td { "RMSE, g/t" } td.n { b { (format!("{:.2}", ok.rmse)) } } td.n { (format!("{:.2}", iw.rmse)) } td.small.muted { "low" } }
                                tr { td { "Mean error (bias), g/t" } td.n { (signed3(ok.mean_error)) } td.n { (signed3(iw.mean_error)) } td.small.muted { "0" } }
                                tr { td { "Slope, truth on estimate" } td.n { (format!("{:.2}", ok.slope)) } td.n { (format!("{:.2}", iw.slope)) } td.small.muted { "1 (no conditional bias)" } }
                            }
                        }
                        p.small.muted { (ok.n) " composites that both methods could estimate from other holes. Leaving out a whole hole (not one sample) stops the down-hole neighbours from flattering either method. Inverse distance searches a 55 m sphere; kriging searches the fitted ellipsoid in two passes, at most 8 composites from one hole, so it follows the dipping zone." }
                    } @else {
                        p.muted { "Too few composites to cross-validate." }
                    }
                    @let (ki, kv) = method_compare(&m, s.cutoff, block_t);
                    @if let Some((mean_var, rel)) = kv {
                        p.small { "Mean kriging variance " b { (format!("{mean_var:.3}")) } " (" (format!("{:.0}%", rel * 100.0)) " of the composite variance): high-variance blocks are where the next holes add most." }
                    }
                    p.small.muted { (ki) }
                    @if m.method != Method::Idw {
                        @let rows = by_pass(&m, s.cutoff, block_t);
                        h4 { "By search pass" }
                        table.t {
                            thead { tr { th { "Pass" } th.n { "Blocks" } th.n { "Tonnes above cut-off" } th.n { "g/t" } th { "Search" } } }
                            tbody {
                                @for (label, blocks, t, g, how) in &rows {
                                    @if *blocks > 0 {
                                        tr { td { (label) } td.n { (blocks) } td.n { (svg::short(*t)) } td.n { (format!("{g:.2}")) } td.small.muted { (how) } }
                                    }
                                }
                            }
                        }
                        p.small.muted { "Each estimate takes the 12 nearest composites, at most 8 from one hole. Pass 1 searches the fitted ellipsoid and needs composites from at least two holes. Pass 2 doubles it (and is never narrower than IDW's 55 m sphere), so every block IDW reaches is kriged. Tonnes from pass 2 rest on wider-spaced data: treat them as the least certain, and as the first place to drill." }
                    }
                }
            }
            div.grid.g2e.out #ex-est style="margin-top:14px" {
                div.card {
                    h2 { "Contained gold across " (REALISATIONS) " realisations" }
                    (PreEscaped(svg::histogram(&oz, 30, "troy oz above cut-off", &[("P90", pc(&oz, 0.1)), ("P50", pc(&oz, 0.5)), ("P10", pc(&oz, 0.9))])))
                    p.small.muted { "P90 is the amount exceeded in 90% of realisations (the mining convention). The Processing centre uses these same realisations." }
                }
                div.card {
                    h2 { "Grade–tonnage" }
                    table.t {
                        thead { tr { th.n { "Cut-off" } th.n { "Tonnes" } th.n { "g/t" } th.n { "oz" } } }
                        tbody { @for r in &gt { tr { td.n { (format!("{:.1}", r.cutoff)) } td.n { (svg::short(r.tonnes)) } td.n { (format!("{:.2}", r.grade)) } td.n { (svg::short(r.metal / GRAMS_PER_TROY_OZ)) } } } }
                    }
                }
            }
            }
        }
    }
}

fn variance_of(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (v.len() - 1) as f64
}

/// A sentence on the estimate's size by this method, and the mean kriging variance.
/// Tonnes and grade above cut-off by kriging search pass.
fn by_pass(m: &Model, cutoff: f64, block_t: f64) -> Vec<(&'static str, usize, f64, f64, String)> {
    let first = crate::project::krige_search(&m.variogram);
    let second = crate::project::second_pass(&m.variogram, first);
    let axes = |r: f64| {
        format!(
            "{:.0} × {:.0} × {:.0} m",
            r,
            r * m.variogram.minor_ratio,
            r * m.variogram.vert_ratio
        )
    };
    let spec = [
        ("1", 1u8, axes(first)),
        ("2", 2, axes(second)),
        ("IDW kept", 0, "too few data in either pass".to_string()),
    ];
    spec.into_iter()
        .map(|(label, p, how)| {
            let mut n = 0;
            let (mut t, mut gt) = (0.0, 0.0);
            for (g, q) in m.grades.iter().zip(&m.pass) {
                if let Some(g) = g {
                    if *q == p {
                        n += 1;
                        if *g >= cutoff {
                            t += block_t;
                            gt += block_t * g;
                        }
                    }
                }
            }
            (label, n, t, if t > 0.0 { gt / t } else { 0.0 }, how)
        })
        .collect()
}

/// What the vein domain did: its threshold, the vein's share and the top-cut.
fn vein_note(m: &Model) -> String {
    let s: Vec<f64> = m.share.iter().flatten().copied().collect();
    let mean = s.iter().sum::<f64>() / (s.len().max(1) as f64);
    let cap = match m.cap {
        Some(c) => format!("vein composites are capped at {c:.2} g/t, their 97.5th percentile."),
        None => "none: the vein composites are too few or not skewed enough to need one.".into(),
    };
    let zones = if m.zones.is_empty() {
        String::new()
    } else {
        format!(" Each weathering zone is estimated apart: {}. A block takes grade only from samples in its own zone.", m.zones.join(", "))
    };
    format!(
        "Vein domain (E42): composites at or above {:.2} g/t are vein. The vein fills {:.0}% of the estimated rock; each block mixes the vein's grade and the grade of the rock around it by the vein's share of the block. Top-cut: {cap}{zones}",
        crate::project::VEIN_G_T,
        mean * 100.0
    )
}

fn method_compare(m: &Model, cutoff: f64, block_t: f64) -> (String, Option<(f64, f64)>) {
    let above: Vec<f64> = m
        .grades
        .iter()
        .flatten()
        .copied()
        .filter(|g| *g >= cutoff)
        .collect();
    let t = above.len() as f64 * block_t;
    let g = if above.is_empty() {
        0.0
    } else {
        above.iter().sum::<f64>() / above.len() as f64
    };
    let text = format!(
        "By {}: {} t at {:.2} g/t above {:.2} g/t in {} estimated blocks. Switch the method to compare: kriging smooths less where data are dense and declusters clustered holes.",
        m.method.label(),
        svg::short(t),
        g,
        cutoff,
        m.grades.iter().flatten().count()
    );
    let vars: Vec<f64> = m.variance.iter().flatten().copied().collect();
    let kv = if vars.is_empty() {
        None
    } else {
        let mean = vars.iter().sum::<f64>() / vars.len() as f64;
        Some((mean, mean / variance_of(&m.composite_grades).max(1e-12)))
    };
    (text, kv)
}

fn variogram_svg(m: &Model) -> String {
    let dirs = [
        ("major", "#e2b44a", &m.aniso.major, 1.0),
        (
            "semi-major",
            "#4fb3a9",
            &m.aniso.semi,
            m.variogram.minor_ratio,
        ),
        (
            "minor (across)",
            "#e0604f",
            &m.aniso.minor,
            m.variogram.vert_ratio,
        ),
    ];
    if dirs.iter().all(|d| d.2.is_empty()) {
        return "<p class=muted>Too few composites for a variogram.</p>".into();
    }
    let hmax = dirs
        .iter()
        .flat_map(|d| d.2.iter().map(|l| l.h))
        .fold(0.0, f64::max)
        * 1.05;
    let sill = m.variogram.nugget + m.variogram.sill;
    let gmax = dirs
        .iter()
        .flat_map(|d| d.2.iter().map(|l| l.gamma))
        .fold(sill, f64::max)
        * 1.1;
    let f = Frame {
        x0: 0.0,
        x1: hmax,
        y0: 0.0,
        y1: gmax,
        w: 520.0,
        h: 260.0,
        pad: 40.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes("separation, m", "γ(h)"));
    let pmax = dirs
        .iter()
        .flat_map(|d| d.2.iter().map(|l| l.pairs))
        .max()
        .unwrap_or(1) as f64;
    for (k, (name, col, lags, ratio)) in dirs.iter().enumerate() {
        for l in lags.iter() {
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{col}\" fill-opacity=0.75><title>{name}, {:.0} m: γ {:.3}, {} pairs</title></circle>", f.px(l.h), f.py(l.gamma), 1.5 + 4.0 * (l.pairs as f64 / pmax).sqrt(), l.h, l.gamma, l.pairs);
        }
        let model = mine_deck_engines::kriging::Variogram {
            range: m.variogram.range * ratio,
            ..m.variogram
        };
        let mut d = String::new();
        for i in 0..=80 {
            let h = hmax * i as f64 / 80.0;
            let _ = write!(
                d,
                "{}{:.1} {:.1}",
                if i == 0 { "M" } else { "L" },
                f.px(h),
                f.py(model.gamma(h))
            );
        }
        let _ = write!(s, "<path d=\"{d}\" fill=none stroke=\"{col}\" stroke-width=2 /><text x=\"{:.1}\" y=\"{:.1}\" class=tl style=\"fill:{col}\">{name}: {:.0} m</text>", f.px(hmax) - 130.0, f.py(gmax) + 14.0 + 13.0 * k as f64, model.range);
    }
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"#8fa3bf\" stroke-dasharray=\"4 4\" />", f.px(0.0), f.px(hmax), f.py(sill), f.py(sill));
    s.push_str("</svg>");
    s
}

fn section_svg(
    holes: &[HoleData],
    m: &Model,
    sec: &Section,
    s: &Settings,
    pl: &Planned,
    pred: &Prediction,
    collars: &[mine_deck_engines::drillhole::Xyz],
) -> String {
    let half = s.width / 2.0;
    let zt = collars
        .iter()
        .map(|c| c.z)
        .fold(f64::NEG_INFINITY, f64::max)
        + 20.0;
    let zb = m.blocks.z0.min(zt - 200.0);
    let (u0, u1) = (-260.0, 260.0);
    let f = Frame::fit(u0, u1, zb, zt, 640.0, 40.0);
    let mut o = f.open("map");
    // Blocks whose centre lies in the slice.
    let b = &m.blocks;
    let side = b.dx.max(b.dy);
    for (n, g) in m.grades.iter().enumerate() {
        let Some(g) = g else { continue };
        if *g < 0.1 {
            continue;
        }
        let (x, y, z) = b.centre(n);
        let (u, v) = sec.uv(x, y);
        if (v - s.offset).abs() > side / 2.0 || u < u0 || u > u1 {
            continue;
        }
        let _ = write!(o, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" fill-opacity=.5 />", f.px(u - side / 2.0), f.py(z + b.dz / 2.0), f.px(u + side / 2.0) - f.px(u - side / 2.0), f.py(z - b.dz / 2.0) - f.py(z + b.dz / 2.0), svg::grade_colour(*g));
    }
    o.push_str(&f.axes("across strike, m", "elevation, m"));
    // Ground surface.
    let mut d = String::new();
    let mut u = u0;
    while u <= u1 {
        let (x, y) = sec.xy(u, s.offset);
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if d.is_empty() { "M" } else { "L" },
            f.px(u),
            f.py(collar_surface(collars, x, y))
        );
        u += 10.0;
    }
    let _ = write!(
        o,
        "<path d=\"{d}\" fill=none stroke=\"#9bb07a\" stroke-width=1.6 />"
    );
    for h in holes {
        let (_, v) = sec.uv(h.collar.x, h.collar.y);
        if (v - s.offset).abs() > half {
            continue;
        }
        let mut path = String::new();
        let mut md = 0.0;
        while md <= h.depth {
            let p = h.hole.at(md);
            let (u, _) = sec.uv(p.x, p.y);
            let _ = write!(
                path,
                "{}{:.1} {:.1}",
                if path.is_empty() { "M" } else { "L" },
                f.px(u),
                f.py(p.z)
            );
            md += 5.0;
        }
        let _ = write!(
            o,
            "<path d=\"{path}\" fill=none stroke=\"#8090a8\" stroke-width=1 />"
        );
        for iv in &h.intervals {
            if iv.grade < 0.1 {
                continue;
            }
            let (a, bq) = (h.hole.at(iv.from), h.hole.at(iv.to));
            let (ua, _) = sec.uv(a.x, a.y);
            let (ub, _) = sec.uv(bq.x, bq.y);
            let _ = write!(o, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=5><title>{} {:.0}–{:.0} m: {:.2} g/t</title></line>", f.px(ua), f.py(a.z), f.px(ub), f.py(bq.z), svg::grade_colour(iv.grade), h.id, iv.from, iv.to, iv.grade);
        }
        let (uc, _) = sec.uv(h.collar.x, h.collar.y);
        let _ = write!(
            o,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle style=\"fill:#e8eef4\">{}</text>",
            f.px(uc),
            f.py(h.collar.z) - 6.0,
            h.id
        );
    }
    // The planned hole, if it lies near this section.
    let path = planned_path(pl, pred.z0, 5.0);
    let (_, v) = sec.uv(pl.x, pl.y);
    if (v - s.offset).abs() <= half * 3.0 {
        let mut dd = String::new();
        for (_, x, y, z) in &path {
            let (u, _) = sec.uv(*x, *y);
            let _ = write!(
                dd,
                "{}{:.1} {:.1}",
                if dd.is_empty() { "M" } else { "L" },
                f.px(u),
                f.py(*z)
            );
        }
        let _ = write!(o, "<path d=\"{dd}\" fill=none stroke=\"#e8eef4\" stroke-width=2 stroke-dasharray=\"6 4\" />");
        for i in &pred.intercepts {
            let mid = (i.from + i.to) / 2.0;
            if let Some((_, x, y, z)) = path
                .iter()
                .min_by(|a, b| (a.0 - mid).abs().total_cmp(&(b.0 - mid).abs()))
            {
                let (u, _) = sec.uv(*x, *y);
                let _ = write!(o, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=7 fill=none stroke=\"#e8eef4\" stroke-width=2 /><text x=\"{:.1}\" y=\"{:.1}\" style=\"fill:#e8eef4;font-weight:600\">{:.0} m @ {:.1}</text>", f.px(u), f.py(*z), f.px(u) + 10.0, f.py(*z) + 4.0, i.length(), i.grade);
            }
        }
        let (uc, _) = sec.uv(pl.x, pl.y);
        let _ = write!(
            o,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle style=\"fill:#e8eef4\">{}</text>",
            f.px(uc),
            f.py(pred.z0) - 6.0,
            pl.id
        );
    }
    o.push_str("</svg>");
    o
}

/// Signed to three decimals, without a "-0.000" for values that round to zero.
fn signed3(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 {
        "0.000".into()
    } else {
        format!("{r:+.3}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// J6.5: the page shows each ore type's measured density, and with no
    /// density table says every tonne uses one density.
    #[test]
    fn the_page_shows_density_by_weathering_zone() {
        let p = Project::demo();
        let h = page(&p, &HashMap::new()).into_string();
        assert!(
            h.contains("Density by weathering zone") && h.contains("<td>OX</td>"),
            "the sample's pieces"
        );
        let mut c = Project::company();
        for t in ["collars", "surveys", "assays"] {
            let csv = p.table(t).expect(t).to_csv();
            crate::data::import(&mut c, t, "replace", &csv).unwrap();
        }
        let h = page(&c, &HashMap::new()).into_string();
        assert!(h.contains("No core density is loaded"));
        let three = &crate::journey::steps(&c)[2];
        assert!(
            three
                .confidence
                .reason
                .contains("No core density is loaded"),
            "{}",
            three.confidence.reason
        );
        let steps = crate::journey::steps(&c);
        assert!(crate::pack::risks(&c, &steps)
            .iter()
            .any(|r| r.contains("No core density")));
        assert!(!crate::journey::steps(&p)[2]
            .confidence
            .reason
            .contains("No core density"));
    }

    #[test]
    fn gold_at_stake_peaks_where_the_call_is_a_coin_flip() {
        // A block known exactly can't be misclassified.
        assert_eq!(at_stake(0.8, 0.0, 0.5, 1000.0).1, 0.0);
        let (p, _) = at_stake(0.5, 0.04, 0.5, 1000.0);
        assert!((p - 0.5).abs() < 1e-9, "{p}");
        // Ten sd above the cut-off: surely ore, nothing at stake.
        let (p, far) = at_stake(2.5, 0.04, 0.5, 1000.0);
        assert!(p > 0.999_999 && far < 1e-6, "{p} {far}");
        assert!(at_stake(0.55, 0.04, 0.5, 1000.0).1 > at_stake(1.0, 0.04, 0.5, 1000.0).1);
    }

    #[test]
    fn where_next_ranks_spaced_spots_inside_the_model() {
        let p = Project::demo();
        let m = p.model();
        let spots = where_next(&m, 0.5, 2.6, 5);
        assert!(spots.len() >= 3, "{}", spots.len());
        let b = &m.blocks;
        let gap = 60.0; // three 20 m demo blocks
        for (i, a) in spots.iter().enumerate() {
            assert!(a.p > 0.0 && a.p < 1.0 && a.score > 0.0);
            assert!(a.x > b.x0 && a.x < b.x0 + b.nx as f64 * b.dx);
            assert!(a.y > b.y0 && a.y < b.y0 + b.ny as f64 * b.dy);
            for c in &spots[i + 1..] {
                assert!(a.score >= c.score);
                assert!((a.x - c.x).hypot(a.y - c.y) >= gap, "too close");
            }
        }
    }

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn ounces_are_said_to_two_figures() {
        assert_eq!(about(541_234.0), "540,000");
        assert_eq!(about(1_254_000.0), "1,300,000");
        assert_eq!(about(87.0), "87");
        assert_eq!(about(0.0), "0");
    }

    #[test]
    fn the_discovery_bar_follows_its_slider() {
        let p = Project::demo();
        assert!(page(&p, &q(&[]))
            .into_string()
            .contains("a discovery. Next"));
        let h = page(&p, &q(&[("bar", "1000000")])).into_string();
        assert!(h.contains("no discovery yet"));
    }

    #[test]
    fn the_vein_domain_is_the_default_estimator() {
        let p = Project::demo();
        let h = page(&p, &q(&[])).into_string();
        assert!(h.contains(r#"value="vein" checked"#));
        let m = p.model_with(Method::Vein);
        assert!(h.contains(&vein_note(&m)));
        assert!(h.contains("Top-cut: none") || h.contains("are capped at"));
        assert!(h.contains("By search pass"));
        let ok = page(&p, &q(&[("est", "ok")])).into_string();
        assert!(ok.contains(r#"value="ok" checked"#) && !ok.contains("Vein domain (E42)"));
        // The zoned vein domain is a choice, and says which zones it kept apart.
        let z = page(&p, &q(&[("est", "zoned")])).into_string();
        assert!(
            z.contains(r#"value="zoned" checked"#),
            "the choice is offered"
        );
        assert!(z.contains("Vein domain (E42)") && z.contains("estimated apart: FR, OX, TR"));
        assert!(
            z.contains(r#"href="/engines/zoned""#),
            "it points at H19's result"
        );
    }

    #[test]
    fn arriving_from_a_target_offers_the_way_back() {
        let p = Project::demo();
        let h = page(&p, &q(&[("at", "1625,1275"), ("from", "T2")])).into_string();
        assert!(h.contains("Back to T2 on the tenement"));
        assert!(!page(&p, &q(&[])).into_string().contains("Back to T"));
    }

    #[test]
    fn the_underground_screen_leads_with_the_middle_estimate() {
        let p = Project::demo();
        let s = Settings::from(&q(&[]));
        let m = p.model_with(s.method);
        let mut oz: Vec<f64> = realisations(&m, s.cutoff, s.density, s.density_sd, s.volume_sd)
            .iter()
            .map(|r| r.metal / GRAMS_PER_TROY_OZ)
            .collect();
        oz.sort_by(f64::total_cmp);
        let h = page(&p, &q(&[])).into_string();
        assert!(h.contains("data-view=\"deposit\"") && h.contains("/assets/space.js"));
        assert!(h.contains("Sample district: simulated"));
        let want = format!(
            "About {} ounces of gold",
            about(economics::percentile(&oz, 0.5))
        );
        assert!(h.contains(&want), "{want}");
        // One control per setting, or the browser sends the value twice.
        assert_eq!(h.matches("name=\"cutoff\"").count(), 1);
        assert_eq!(h.matches("name=\"offset\"").count(), 1);
    }

    /// The practice view played the finished answer back as if it were being
    /// drilled and mined. It is gone; the planning tools stay.
    #[test]
    fn the_practice_view_has_no_playback() {
        let p = Project::demo();
        let h = page(&p, &q(&[])).into_string();
        for gone in [
            "Watch it drilled",
            "id=\"play\"",
            "id=\"when\"",
            "name=\"price\"",
            "The pit, darker",
        ] {
            assert!(!h.contains(gone), "{gone}");
        }
        let v = crate::scene::exploration(&p, &q(&[("cutoff", "1.0")]));
        assert!(v["pit"].is_null() && v["drilled"].is_null());
        // The spots to drill next are the engine's.
        let spot = &where_next(&p.model(), 1.0, 2.6, 5)[0];
        assert_eq!(v["next"][0]["x"].as_f64().unwrap(), spot.x);
        assert!(v["plan"]["path"].as_array().unwrap().len() > 1);
        assert!(v["section"]["sx"].is_number());
    }

    #[test]
    fn two_holes_are_not_enough_to_size_a_deposit() {
        let mut p = Project::demo();
        let t = p.tables.iter_mut().find(|t| t.name == "collars").unwrap();
        t.rows.truncate(2);
        let h = page(&p, &q(&[])).into_string();
        assert!(h.contains("Too few holes to size a deposit"));
        assert!(!h.contains("ounces of gold"));
    }
}
