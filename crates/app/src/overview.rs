//! The deck's first screen: step 1 on the left, the score over the
//! Peninsula in the middle, the three goals (governance, exploration,
//! environment) on the right, and the five steps along the bottom.

use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::qaqc::{Limits, Verdict};
use mine_deck_engines::{imagery, watch};

use crate::journey::{self, Step};
use crate::layout::foot;
use crate::project::Project;
use crate::{data, peninsula, place, ree_score, states};

/// The map's window: the Peninsula, one character per model cell.
const WEST: f64 = 99.6;
const NORTH: f64 = 6.8;
const COLS: usize = 200;
const ROWS: usize = 224;
/// The score colours, best first; the last is the rest of the land.
const RAMP: [&str; 6] = [
    "#ffe58a", "#f2b54a", "#e2702e", "#b23a48", "#5c2a52", "#2a3340",
];
/// The Lipis window the watch follows.
const WATCH: &str = "kechau";

fn col(lon: f64) -> f64 {
    (lon - WEST) / peninsula::CELL
}

fn row(lat: f64) -> f64 {
    (NORTH - lat) / peninsula::CELL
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

/// Each cell's score colour as one character, row by row: `.` is sea.
fn grid(ree: bool) -> String {
    let m = peninsula::model();
    // Rare earths: the cell's place among Peninsula cells by its E36 score.
    let rank: Vec<f64> = if ree {
        let sc = ree_score::scores();
        let mut order: Vec<usize> = (0..m.cells.len()).filter(|&k| m.cells[k].train).collect();
        order.sort_by(|&a, &b| sc[b].total_cmp(&sc[a]));
        let mut r = vec![1.0; m.cells.len()];
        let n = order.len().max(1) as f64;
        for (place, k) in order.into_iter().enumerate() {
            r[k] = place as f64 / n;
        }
        r
    } else {
        m.rank.clone()
    };
    let mut g = vec![b'.'; COLS * ROWS];
    for (k, c) in m.cells.iter().enumerate().filter(|(_, c)| c.train) {
        let (x, y) = (col(c.lon).floor(), row(c.lat).floor());
        if x >= 0.0 && y >= 0.0 && (x as usize) < COLS && (y as usize) < ROWS {
            let colour = place::rank_colour(rank[k]);
            let i = RAMP.iter().position(|r| *r == colour).unwrap_or(5);
            g[y as usize * COLS + x as usize] = b'0' + i as u8;
        }
    }
    String::from_utf8(g).expect("ascii")
}

fn map(ree: bool, at: (f64, f64)) -> Markup {
    let m = peninsula::model();
    let watch = imagery::windows().into_iter().find(|w| w.site == WATCH);
    let mut borders = String::new();
    for s in states::json()["states"].as_array().into_iter().flatten() {
        if !s["lon"].as_f64().is_some_and(|l| l < 105.0) {
            continue;
        }
        for ring in s["rings"].as_array().into_iter().flatten() {
            for (i, p) in ring.as_array().into_iter().flatten().enumerate() {
                let (lon, lat) = (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0));
                let _ = write!(
                    borders,
                    "{}{:.1} {:.1}",
                    if i == 0 { "M" } else { "L" },
                    col(lon),
                    row(lat)
                );
            }
            borders.push('Z');
        }
    }
    html! {
        div.hmap {
            canvas #score width=(COLS) height=(ROWS) data-grid=(grid(ree)) data-ramp=(RAMP.join(",")) aria-hidden="true" {}
            svg viewBox=(format!("0 0 {COLS} {ROWS}")) role="img" aria-label="How likely each part of the Peninsula is to hold the mineral, with the test spot and the watched window" {
                path d=(borders) style="fill:none;stroke:#0a0e14;stroke-width:.5;opacity:.9" {}
                @if !ree {
                    @for s in m.sites.iter().filter(|s| s.lon < 105.0) {
                        circle cx=(format!("{:.1}", col(s.lon))) cy=(format!("{:.1}", row(s.lat))) r="1" style="fill:#e8eef4;opacity:.7" {}
                    }
                }
                @if let Some(w) = &watch {
                    rect x=(format!("{:.1}", col(w.lon) - 2.5)) y=(format!("{:.1}", row(w.lat) - 2.5)) width="5" height="5" style="fill:none;stroke:var(--bad);stroke-width:.8" {}
                    text x=(format!("{:.1}", col(w.lon) + 4.5)) y=(format!("{:.1}", row(w.lat) + 1.6)) style="fill:#e8eef4;font:600 4.4px var(--sans);paint-order:stroke;stroke:#05080c;stroke-width:1.2px" { "Watch: Lipis" }
                }
                circle cx=(format!("{:.1}", col(at.0))) cy=(format!("{:.1}", row(at.1))) r="3.5" style="fill:none;stroke:var(--acc2);stroke-width:.8" {}
                text x=(format!("{:.1}", col(at.0) + 5.0)) y=(format!("{:.1}", row(at.1) + 1.6)) style="fill:#e8eef4;font:600 4.4px var(--sans);paint-order:stroke;stroke:#05080c;stroke-width:1.2px" { "Test here" }
            }
        }
        script { (PreEscaped(PAINT)) }
    }
}

/// Paints the cells, then the browser's smoothing makes them glow.
const PAINT: &str = r#"(function(){var c=document.getElementById('score');if(!c)return;var g=c.dataset.grid,r=c.dataset.ramp.split(','),x=c.getContext('2d'),im=x.createImageData(c.width,c.height);
var rgb=r.map(function(h){return [1,3,5].map(function(i){return parseInt(h.substr(i,2),16)})});
for(var k=0;k<g.length;k++){var d=g.charCodeAt(k)-48;if(d<0||d>5)continue;var q=rgb[d];im.data.set([q[0],q[1],q[2],255],k*4);}x.putImageData(im,0,0);})();"#;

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

fn watching() -> Markup {
    let alerts = watch::alerts(&imagery::cells(), WATCH);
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
            p.small style="margin:0" { "Forest to open ground since 2018. Sentinel-1 radar not built." }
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
                "{best} of the Peninsula · {:.0} km {} of {}",
                t.near_km, t.bearing, t.near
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
                    p.small style="margin:0" { "Hide the known sites and refit: " (caught) " of " (n) " land in the best 20%." }
                    svg viewBox=(format!("0 0 {} 12", n * 12)) style="width:100%;display:block" role="img" aria-label="Hidden sites found in the best 20%" {
                        @for i in 0..n {
                            circle cx=(i * 12 + 6) cy="6" r="5" style=(if i < caught { "fill:var(--acc)" } else { "fill:none;stroke:var(--faint)" }) {}
                        }
                    }
                }
                div.ramp {}
                div.kv.small style="border:0;padding:0" { span { "rest of the Peninsula" } span { "best 30%" } span { "best 1%" } }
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
