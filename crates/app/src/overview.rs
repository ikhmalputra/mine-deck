//! The deck's first screen: step 1 on the left, the score over
//! Malaysia in the middle, the three goals (governance, exploration,
//! environment) on the right, and the five steps along the bottom.

use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::qaqc::{Limits, Verdict};
use mine_deck_engines::{imagery, watch};

use crate::journey::{self, Step};
use crate::layout::foot;
use crate::project::Project;
use crate::{data, peninsula, place, ree_score, states};

/// A map window over the model's cells: its north-west corner, its size in
/// pixels, and how many cells wide one pixel is.
struct Frame {
    west: f64,
    north: f64,
    cols: usize,
    rows: usize,
    step: f64,
    /// Which region's cells it shows: the Peninsula, or Sabah and Sarawak.
    east: bool,
}

/// The Peninsula, with sea to the east for the Borneo inset.
const PEN: Frame = Frame {
    west: 99.6,
    north: 6.8,
    cols: 300,
    rows: 224,
    step: 1.0,
    east: false,
};
/// Sabah and Sarawak, two cells to a pixel.
const BORNEO: Frame = Frame {
    west: 109.5,
    north: 7.45,
    cols: 196,
    rows: 134,
    step: 2.0,
    east: true,
};
/// Where the inset sits on the Peninsula map, as a share of its width.
const INSET_LEFT: f64 = 0.6;
/// The score colours, best first; the last is the rest of the land.
const RAMP: [&str; 6] = [
    "#ffe58a", "#f2b54a", "#e2702e", "#b23a48", "#5c2a52", "#2a3340",
];
/// The Lipis window the watch follows.
const WATCH: &str = "kechau";

impl Frame {
    fn x(&self, lon: f64) -> f64 {
        (lon - self.west) / peninsula::CELL / self.step
    }
    fn y(&self, lat: f64) -> f64 {
        (self.north - lat) / peninsula::CELL / self.step
    }
    fn holds(&self, lon: f64) -> bool {
        (lon >= peninsula::TRAIN_LON) == self.east
    }
}

/// Three marks for how far to trust a step: one red, two amber, three green.
fn trust(level: &str) -> Markup {
    let (n, colour) = match level {
        "good" => (3, "var(--ok)"),
        "fair" | "screening" => (2, "var(--warn)"),
        _ => (1, "var(--bad)"),
    };
    html! {
        span.trust3 title={ "Trust: " (level) } {
            @for i in 0..3 { i style={ "background:" (if i < n { colour } else { "var(--line)" }) } {} }
        }
    }
}

/// Each cell's rank, 0 best, within its own region (Peninsula or Borneo).
fn ranks(ree: bool) -> Vec<f64> {
    let m = peninsula::model();
    if !ree {
        return m.rank.clone();
    }
    // Rare earths: the cell's place by its E36 score among its region's cells.
    let sc = ree_score::scores();
    let mut r = vec![1.0; m.cells.len()];
    for east in [false, true] {
        let mut order: Vec<usize> = (0..m.cells.len())
            .filter(|&k| (m.cells[k].lon >= peninsula::TRAIN_LON) == east)
            .collect();
        order.sort_by(|&a, &b| sc[b].total_cmp(&sc[a]));
        // Tied cells share their middle place, so a flat zero score stays dark.
        let n = order.len().max(1) as f64;
        let mut a = 0;
        while a < order.len() {
            let b = (a..order.len())
                .find(|&b| sc[order[b]] != sc[order[a]])
                .unwrap_or(order.len());
            for &k in &order[a..b] {
                r[k] = (a + b - 1) as f64 / 2.0 / n;
            }
            a = b;
        }
    }
    r
}

/// Each pixel's score colour as one character, row by row: `.` is sea.
/// A pixel over several cells shows the best of them.
fn grid(f: &Frame, rank: &[f64]) -> String {
    let m = peninsula::model();
    let mut g = vec![b'.'; f.cols * f.rows];
    for (k, c) in m.cells.iter().enumerate().filter(|(_, c)| f.holds(c.lon)) {
        let (x, y) = (f.x(c.lon).floor(), f.y(c.lat).floor());
        if x >= 0.0 && y >= 0.0 && (x as usize) < f.cols && (y as usize) < f.rows {
            let colour = place::rank_colour(rank[k]);
            let i = b'0' + RAMP.iter().position(|r| *r == colour).unwrap_or(5) as u8;
            let at = &mut g[y as usize * f.cols + x as usize];
            *at = if *at == b'.' { i } else { (*at).min(i) };
        }
    }
    String::from_utf8(g).expect("ascii")
}

/// The state borders of one region, in the frame's pixels.
fn borders(f: &Frame) -> String {
    let mut d = String::new();
    for s in states::json()["states"].as_array().into_iter().flatten() {
        if !s["lon"].as_f64().is_some_and(|l| f.holds(l)) {
            continue;
        }
        for ring in s["rings"].as_array().into_iter().flatten() {
            for (i, p) in ring.as_array().into_iter().flatten().enumerate() {
                let (lon, lat) = (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0));
                let _ = write!(
                    d,
                    "{}{:.1} {:.1}",
                    if i == 0 { "M" } else { "L" },
                    f.x(lon),
                    f.y(lat)
                );
            }
            d.push('Z');
        }
    }
    d
}

const LABEL: &str =
    "fill:#e8eef4;font:600 4.4px var(--sans);paint-order:stroke;stroke:#05080c;stroke-width:1.2px";

/// One region's score as a canvas, its borders and known sites over it.
fn layer(f: &Frame, rank: &[f64], ree: bool, extra: Markup) -> Markup {
    let m = peninsula::model();
    // Marks keep one on-screen size though the inset draws more cells per unit.
    let k = if f.east {
        1.0 / (1.0 - INSET_LEFT) * BORNEO.cols as f64 / PEN.cols as f64
    } else {
        1.0
    };
    html! {
        canvas width=(f.cols) height=(f.rows) data-grid=(grid(f, rank)) data-ramp=(RAMP.join(",")) aria-hidden="true" {}
        svg viewBox=(format!("0 0 {} {}", f.cols, f.rows)) aria-hidden="true" {
            path d=(borders(f)) style={ "fill:none;stroke:#0a0e14;opacity:.9;stroke-width:" (0.5 * k) } {}
            @if !ree {
                @for s in m.sites.iter().filter(|s| f.holds(s.lon)) {
                    circle cx=(format!("{:.1}", f.x(s.lon))) cy=(format!("{:.1}", f.y(s.lat))) r=(k) style="fill:#e8eef4;opacity:.7" {}
                }
            }
            (extra)
        }
    }
}

fn map(ree: bool, at: (f64, f64)) -> Markup {
    let watch = imagery::windows().into_iter().find(|w| w.site == WATCH);
    let rank = ranks(ree);
    let f = &PEN;
    // The test spot may be on either side of the sea.
    let spot = |g: &Frame, k: f64| {
        html! {
            @if g.holds(at.0) {
                circle cx=(format!("{:.1}", g.x(at.0))) cy=(format!("{:.1}", g.y(at.1))) r=(3.5 * k) style={ "fill:none;stroke:var(--acc2);stroke-width:" (0.8 * k) } {}
                text text-anchor="end" x=(format!("{:.1}", g.x(at.0) - 5.0 * k)) y=(format!("{:.1}", g.y(at.1) + 1.6 * k)) style={ (LABEL) ";font-size:" (4.4 * k) "px;stroke-width:" (1.2 * k) "px" } { "Test here" }
            }
        }
    };
    let k = 1.0 / (1.0 - INSET_LEFT) * BORNEO.cols as f64 / PEN.cols as f64;
    html! {
        div.hmap role="img" aria-label="How likely each part of Malaysia is to hold the mineral, ranked within the Peninsula and within Sabah and Sarawak, with the test spot and the watched window" {
            (layer(f, &rank, ree, html! {
                @if let Some(w) = &watch {
                    rect x=(format!("{:.1}", f.x(w.lon) - 2.5)) y=(format!("{:.1}", f.y(w.lat) - 2.5)) width="5" height="5" style="fill:none;stroke:var(--bad);stroke-width:.8" {}
                    text x=(format!("{:.1}", f.x(w.lon) + 4.5)) y=(format!("{:.1}", f.y(w.lat) + 1.6)) style=(LABEL) { "Watch: Lipis" }
                }
                @if !ree {
                    @for a in journey::leads() {
                        @let d = place::outline(&a.cells, |l| f.x(l), |l| f.y(l));
                        // A dark edge under the blue, or it is lost on the bright ground.
                        path d=(d) style="fill:none;stroke:#05080c;stroke-width:2.2;stroke-linecap:square" {}
                        path d=(d) style="fill:none;stroke:var(--acc2);stroke-width:1;stroke-linecap:square" {}
                    }
                }
                (spot(f, 1.0))
            }))
            div.inset style=(format!("left:{:.1}%;width:{:.1}%", INSET_LEFT * 100.0, (1.0 - INSET_LEFT) * 100.0)) {
                (layer(&BORNEO, &rank, ree, html! {
                    (spot(&BORNEO, k))
                    @if !ree {
                        @let (x, y) = (BORNEO.x(journey::NAGOS.0), BORNEO.y(journey::NAGOS.1));
                        circle cx=(format!("{x:.1}")) cy=(format!("{y:.1}")) r=(2.5 * k) style={ "fill:none;stroke:var(--acc2);stroke-width:" (0.8 * k) } {}
                        text text-anchor="end" x=(format!("{x:.1}")) y=(format!("{:.1}", y + 8.0 * k)) style={ (LABEL) ";font-size:" (4.4 * k) "px;stroke-width:" (1.2 * k) "px" } { "Nagos" }
                    }
                    text x="4" y=(format!("{:.1}", 6.0 * k)) style={ "fill:var(--muted);font:" (4.6 * k) "px var(--sans)" } {
                        "Sabah and Sarawak, smaller scale"
                        tspan x="4" dy="1.25em" { (if ree { "Sarawak's clay is on volcanic rock, not granite" } else { "Gold ranks no better than chance" }) }
                    }
                }))
            }
        }
        script { (PreEscaped(PAINT)) }
    }
}

/// Paints the cells, then the browser's smoothing makes them glow.
const PAINT: &str = r#"document.querySelectorAll('.hmap canvas').forEach(function(c){var g=c.dataset.grid,r=c.dataset.ramp.split(','),x=c.getContext('2d'),im=x.createImageData(c.width,c.height);
var rgb=r.map(function(h){return [1,3,5].map(function(i){return parseInt(h.substr(i,2),16)})});
for(var k=0;k<g.length;k++){var d=g.charCodeAt(k)-48;if(d<0||d>5)continue;var q=rgb[d];im.data.set([q[0],q[1],q[2],255],k*4);}x.putImageData(im,0,0);});"#;

fn worse(a: Verdict, b: Verdict) -> Verdict {
    let bad = |v: Verdict| match v {
        Verdict::Fail => 2,
        Verdict::Warn => 1,
        _ => 0,
    };
    if bad(b) > bad(a) {
        b
    } else {
        a
    }
}

fn lab(p: &Project, s: &Step) -> Markup {
    let lim = Limits::default();
    let rows: usize = p.tables.iter().map(|t| t.rows.len()).sum();
    html! {
        a.goal href="/data" {
            div.ph { span.eb { "Governance · the lab" } (trust(s.confidence.level)) }
            @match data::run_qc(p, &lim) {
                None => {
                    div.nums { b { (crate::mine::grouped(rows as f64)) } span { "rows" } }
                    p.small.muted { "No lab results yet. Load assays with their standards and blanks." }
                }
                Some(qc) => {
                    @let mut batches = std::collections::BTreeMap::new();
                    @for r in qc.crm.values().flatten() { @let _ = batches.entry(r.1.clone()).and_modify(|v: &mut Verdict| *v = worse(*v, r.6)).or_insert(r.6); }
                    @for b in &qc.blanks { @let _ = batches.entry(b.1.clone()).and_modify(|v: &mut Verdict| *v = worse(*v, b.4)).or_insert(b.4); }
                    @let failed = batches.values().filter(|v| **v == Verdict::Fail).count();
                    @let warned = batches.values().filter(|v| **v == Verdict::Warn).count();
                    div.nums { b { (crate::mine::grouped(rows as f64)) } span { "rows" } b { (batches.len()) } span { "batches" } }
                    svg viewBox="0 0 360 16" style="width:100%;display:block" role="img" aria-label="Each batch: passed, warned or failed" {
                        @for (i, v) in batches.values().enumerate() {
                            rect x=(format!("{:.1}", i as f64 * 360.0 / batches.len() as f64)) y="0" width=(format!("{:.1}", 360.0 / batches.len() as f64 - 1.0)) height="16"
                                style={ "fill:" (match v { Verdict::Fail => "var(--bad)", Verdict::Warn => "var(--warn)", _ => "var(--ok)" }) } {}
                        }
                    }
                    (data::z_chart(&qc, &lim))
                    p.small style="margin:0" { (failed) " failed, " (warned) " warned." }
                }
            }
        }
    }
}

fn how_much(p: &Project, s: &Step, ree: bool) -> Markup {
    html! {
        a.goal href=(s.working) {
            div.ph { span.eb { "Exploration · how much" } (trust(s.confidence.level)) }
            @if ree {
                p.small style="margin:0" { (s.answer) }
            } @else {
                @let (low, mid, high, _) = journey::ounces(p);
                @let (a, b) = (low * 0.7, high * 1.15);
                @let x = |v: f64| 10.0 + 340.0 * (v - a) / (b - a).max(1.0);
                div.nums { b { (crate::svg::short(mid)) } span { "oz, P50" } }
                svg viewBox="0 0 360 46" style="width:100%;display:block" role="img" aria-label="The ounce range: P90, P50 and P10" {
                    rect x=(format!("{:.1}", x(low))) y="16" width=(format!("{:.1}", x(high) - x(low))) height="10" rx="2" style="fill:var(--acc);opacity:.45" {}
                    line x1=(format!("{:.1}", x(mid))) x2=(format!("{:.1}", x(mid))) y1="12" y2="30" style="stroke:var(--acc);stroke-width:2" {}
                    @for (v, label, anchor) in [(low, "P90", "middle"), (mid, "P50", "middle"), (high, "P10", "middle")] {
                        text x=(format!("{:.1}", x(v))) y="9" text-anchor=(anchor) style="fill:var(--muted);font:10px var(--mono)" { (label) " " (crate::svg::short(v)) }
                    }
                    line x1="10" x2="350" y1="36" y2="36" style="stroke:var(--line)" {}
                    text x="10" y="45" style="fill:var(--faint);font:9px var(--mono)" { (crate::svg::short(a)) }
                    text x="350" y="45" text-anchor="end" style="fill:var(--faint);font:9px var(--mono)" { (crate::svg::short(b)) }
                }
                p.small style="margin:0" { (p.drilling().holes.len()) " holes drilled." }
            }
        }
    }
}

/// `n` dots in a row, the first `lit` filled.
pub(crate) fn dots(lit: usize, n: usize, label: &str) -> Markup {
    html! {
        svg viewBox=(format!("0 0 {} 12", n * 12)) style="width:100%;display:block" role="img" aria-label=(label) {
            @for i in 0..n {
                circle cx=(i * 12 + 6) cy="6" r="5" style=(if i < lit { "fill:var(--acc)" } else { "fill:none;stroke:var(--faint)" }) {}
            }
        }
    }
}

fn watching() -> Markup {
    let alerts = watch::alerts(&imagery::cells(), WATCH);
    let radar = imagery::radar();
    let agree = alerts
        .iter()
        .filter(|a| watch::radar_agrees(a, &radar))
        .count();
    let cleared: f64 = alerts.iter().map(|a| a.open_ha).sum();
    html! {
        a.goal href="/operations/watch" {
            div.ph { span.eb { "Environment · Lipis watch" } (trust("low")) }
            div.nums { b { (format!("{cleared:.1}")) } span { "ha cleared" } b { (alerts.len()) } span { "places" } }
            div.two style="margin:0;gap:8px" {
                @for year in [2018, 2026] {
                    figure style="margin:0" {
                        img src=(format!("/operations/image/{WATCH}_{year}")) alt=(format!("Sentinel-2, {year}")) style="width:100%;height:118px;object-fit:cover;display:block;border-radius:3px";
                        figcaption.small.muted.mono { "Sentinel-2 · " (year) }
                    }
                }
            }
            p.small style="margin:0" { "Forest to open ground since 2018. Radar agrees at " (agree) " of " (alerts.len()) "." }
        }
    }
}

/// The first screen of the deck.
pub fn hero(p: &Project, ree: bool, steps: &[Step]) -> Markup {
    let one = &steps[0];
    let m = peninsula::model();
    let (lon, lat, line) = if ree {
        match journey::ree_target() {
            Some(t) => (
                t.lon,
                t.lat,
                format!(
                    "{} of {} land cells score 0.5 or more for rare-earth clay",
                    t.fits, t.of
                ),
            ),
            None => (102.3, 3.5, String::new()),
        }
    } else {
        let t = journey::target();
        let best = if t.rank < 0.01 {
            "best 1%".to_string()
        } else {
            format!("best {:.0}%", (t.rank * 100.0).ceil())
        };
        (
            t.lon,
            t.lat,
            format!(
                "{best} of {} · {:.0} km {} of {}",
                if t.lon < peninsula::TRAIN_LON {
                    "the Peninsula"
                } else {
                    "Sabah and Sarawak"
                },
                t.near_km,
                t.bearing,
                t.near
            ),
        )
    };
    let state = states::at(lon, lat).unwrap_or("Malaysia");
    let n = m.held.rank.len();
    let caught = m.held.rank.iter().filter(|&&r| r < 0.20).count();
    let c = if ree { "ree" } else { "gold" };
    html! {
        div.home {
            section.pn {
                nav.tabs style="margin:0" {
                    a href="/?c=gold" class=[(!ree).then_some("on")] { "Gold" }
                    a href="/?c=ree" class=[ree.then_some("on")] { "Rare earths" }
                }
                div.ph { span.eb { "Step 1 · where to test" } (trust(one.confidence.level)) }
                h1.big style="margin:0" { "Test the ground in " (state) " first." }
                p.small.muted style="margin:0" { (format!("{lat:.3}°N {lon:.3}°E")) " · " (line) }
                @if !ree {
                    @if let [a, b] = journey::leads() {
                        p.small style="margin:0" { "Two areas hold up (blue lines): " (a.name()) ", or " (b.name()) ". The model cannot say which is better." }
                    }
                    p.small style="margin:0" { b { "Sabah: check Nagos" } ", trust low. One of 10 rock samples held 1.2 g/t gold in 1991. The model did not pick it. " a href="/field-plan.csv?c=nagos" { "Sample list" } " · " a href="/field-plan.gpx?c=nagos" { "GPS file" } }
                    @if let Some(c) = crate::open_ground::coverage(state) {
                        p.small style="margin:0" { "The open map shows " (format!("{:.0}%", (100.0 * c.mapped_km2 / c.gazetted_km2).min(100.0))) " of " (state) "'s forest reserves. Check the start cell with the state first." }
                    }
                    p.small style="margin:0" { "Hide the known sites and refit: " (caught) " of " (n) " land in the best 20%." }
                    (dots(caught, n, "Hidden sites found in the best 20%"))
                }
                div.ramp {}
                div.kv.small style="border:0;padding:0" { span { "rest of the region" } span { "best 30%" } span { "best 1%" } }
                div.links {
                    a href={ "/field-plan.csv?c=" (c) } { "Sample list (CSV)" }
                    a href={ "/field-plan.gpx?c=" (c) } { "GPS file (GPX)" }
                    a href=(one.working) { "Why this spot →" }
                }
                (foot(&one.source))
            }
            (map(ree, (lon, lat)))
            div.col {
                (lab(p, &steps[1]))
                (how_much(p, &steps[2], ree))
                (watching())
            }
        }
        nav.strip {
            @for (i, s) in steps.iter().enumerate() {
                a href=(s.working) class=[(i == 0).then_some("on")] {
                    span.n { (i + 1) } span.t { (s.title) } (trust(s.confidence.level))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_map_covers_all_of_malaysia() {
        let rank = ranks(false);
        // Borneo cells reach the inset, not only the Peninsula.
        assert!(grid(&BORNEO, &rank).bytes().filter(|b| *b != b'.').count() > 1000);
        assert!(grid(&PEN, &rank).bytes().filter(|b| *b != b'.').count() > 1000);
        let p = Project::demo();
        for c in ["gold", "ree"] {
            let steps = if c == "ree" {
                journey::ree_steps(&p)
            } else {
                journey::steps(&p)
            };
            let html = hero(&p, c == "ree", &steps).into_string();
            assert!(html.contains("Sabah and Sarawak, smaller scale"), "{c}");
            assert!(html.contains("Radar agrees at "), "{c}");
            // The Sabah lead is for gold: a line in the panel and a pin on the inset.
            let gold = c == "gold";
            assert_eq!(html.contains("Sabah: check Nagos"), gold, "{c}");
            assert_eq!(html.contains(">Nagos</text>"), gold, "{c}");
        }
    }
}
