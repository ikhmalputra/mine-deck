//! Exploration's real screen: the holes Monument Mining drilled at Buffalo
//! Reef, Selinsing, in 2025 and 2026, where its releases put them.

use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

use maud::{html, Markup};
use serde_json::{json, Value};

use crate::space::{self, key, tool, trust, Space};
use crate::{place, states};

const HOLES: &str = include_str!("../data/selinsing_holes.csv");
const HITS: &str = include_str!("../data/selinsing_hits.csv");
const PLANNED: &str = include_str!("../data/selinsing_planned.csv");
/// Copernicus DEM heights on a grid in map metres (`tools/selinsing/terrain.py`).
const GROUND: &str = include_str!("../data/selinsing_ground.json");
/// Sentinel-2 picture of the same ground, 10 m a pixel (`tools/selinsing/picture.py`).
pub const PICTURE: &[u8] = include_bytes!("../data/selinsing_picture.png");
/// Each release: its date as the table gives it, in words, and where to read it.
const RELEASES: [(&str, &str, &str); 3] = [
    ("2025-12-03", "3 December 2025", "https://monumentmining.com/news-media/news/2025/monument-announces-first-16-drill-hole-results-of-selinsing-mine-expansion-drilling-program/"),
    ("2026-02-18", "18 February 2026", "https://monumentmining.com/news-media/news/2026/monument-announces-additional-assay-results-from-the-buffalo-reef-felda-areas-of-selinsing-gold-mine/"),
    ("2026-05-29", "29 May 2026", "https://monumentmining.com/news-media/news/2026/monuments-drill-assay-results-highlight-selinsing-gold-mine-expansion-potential/"),
];
/// The lowest grades the screen can be narrowed to.
const GRADES: [(f64, &str); 3] = [
    (0.0, "All gold"),
    (1.0, "1 g/t or more"),
    (3.0, "3 g/t or more"),
];
/// How thick a cut across the holes is, in metres.
const CUT: f64 = 100.0;
/// The company's local grid is turned this far from the map grid: its azimuth
/// 270 is printed as map azimuth 262.
const TURN: f64 = 8.0;
/// The mine's stated point (2019 NI 43-101): map grid east and north, then
/// latitude and longitude.
const MINE: (f64, f64, f64, f64) = (421_500.0, 470_500.0, 4.2527, 101.7853);
/// The 3-D picture: its origin in grid metres, the floor squares and how much
/// taller than life heights are drawn.
const ORIGIN: [f64; 3] = [421_280.0, 471_700.0, 80.0];
/// Metres of height between contour lines.
const CONTOUR: f64 = 10.0;
const TALL: f64 = 2.0;

/// A gold hit: from and to in metres down the hole, grams a tonne, and which
/// release announced it.
pub struct Hit {
    pub from: f64,
    pub to: f64,
    pub au: f64,
    pub release: usize,
}

/// One drilled hole, in map grid metres (MRSO).
pub struct Hole {
    pub id: &'static str,
    pub east: f64,
    pub north: f64,
    pub rl: f64,
    pub depth: f64,
    pub azimuth: f64,
    pub dip: f64,
    /// Placed from the company's local grid: its printed map position is wrong.
    pub moved: bool,
    /// Metres between the hole's two printed positions.
    pub off: f64,
    pub hits: Vec<Hit>,
}

/// The rows of one of the typed-in tables, without its header.
fn rows(csv: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    csv.lines().skip(1).map(|l| l.split(',').collect())
}

fn n(s: &str) -> f64 {
    s.parse().expect("a number in the typed-in table")
}

/// Every drilled hole with a readable position.
pub fn drilled() -> &'static [Hole] {
    static H: OnceLock<Vec<Hole>> = OnceLock::new();
    H.get_or_init(|| {
        let (sin, cos) = TURN.to_radians().sin_cos();
        let turned = |c: &[&str]| {
            let (e, no) = (n(c[7]), n(c[8]));
            (cos * e - sin * no, sin * e + cos * no)
        };
        // Where the local grid sits on the map: the middle of what each hole
        // says, so the wrong ones cannot pull it.
        let middle = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        let east0 = middle(rows(HOLES).map(|c| n(c[1]) - turned(&c).0).collect());
        let north0 = middle(rows(HOLES).map(|c| n(c[2]) - turned(&c).1).collect());
        rows(HOLES)
            .map(|c| {
                let grid = (east0 + turned(&c).0, north0 + turned(&c).1);
                let off = (n(c[1]) - grid.0).hypot(n(c[2]) - grid.1);
                // The swapped positions are kilometres out. A smaller
                // difference cannot say which of the two is wrong.
                let moved = off > 1000.0;
                let (east, north) = if moved { grid } else { (n(c[1]), n(c[2])) };
                Hole {
                    id: c[0],
                    east,
                    north,
                    rl: n(c[3]),
                    depth: n(c[4]),
                    azimuth: n(c[5]),
                    dip: n(c[6]),
                    moved,
                    off,
                    hits: rows(HITS)
                        .filter(|x| x[0] == c[0])
                        .map(|x| Hit {
                            from: n(x[1]),
                            to: n(x[2]),
                            au: n(x[3]),
                            release: RELEASES
                                .iter()
                                .position(|r| r.0 == x[4])
                                .expect("a known release date"),
                        })
                        .collect(),
                }
            })
            .collect()
    })
}

/// A point `down` metres from a start along an azimuth and a dip (negative is
/// down), drawn straight: (east, north, height).
fn along(start: [f64; 3], azimuth: f64, dip: f64, down: f64) -> [f64; 3] {
    let (sd, cd) = dip.to_radians().sin_cos();
    let (sa, ca) = azimuth.to_radians().sin_cos();
    [
        start[0] + down * cd * sa,
        start[1] + down * cd * ca,
        start[2] + down * sd,
    ]
}

/// Where a point `down` metres along a hole is.
pub fn at(h: &Hole, down: f64) -> [f64; 3] {
    along([h.east, h.north, h.rl], h.azimuth, h.dip, down)
}

/// Metres from the picture's origin.
fn local(p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|k| ((p[k] - ORIGIN[k]) * 10.0).round() / 10.0)
}

/// Height of the ground in metres at a grid point, if the cut covers it.
pub fn ground(east: f64, north: f64) -> Option<f64> {
    let g = cut();
    let (x, y) = ((east - g.east0) / g.step, (north - g.north0) / g.step);
    if x < 0.0 || y < 0.0 || x > (g.nx - 1) as f64 || y > (g.ny - 1) as f64 {
        return None;
    }
    // A point on the north or east edge reads from the last cell.
    let i = x.floor().min((g.nx - 2) as f64);
    let j = y.floor().min((g.ny - 2) as f64);
    let (a, b, k) = (x - i, y - j, j as usize * g.nx + i as usize);
    let low = g.z[k] * (1.0 - a) + g.z[k + 1] * a;
    let high = g.z[k + g.nx] * (1.0 - a) + g.z[k + g.nx + 1] * a;
    Some(low * (1.0 - b) + high * b)
}

/// The cut of ground: its south-west corner, spacing and heights, west to east
/// then south to north.
#[derive(serde::Deserialize)]
struct Cut {
    east0: f64,
    north0: f64,
    step: f64,
    nx: usize,
    ny: usize,
    z: Vec<f64>,
}

fn cut() -> &'static Cut {
    static G: OnceLock<Cut> = OnceLock::new();
    G.get_or_init(|| serde_json::from_str(GROUND).expect("the typed-out ground file"))
}

/// The colour of a gold grade, as the key names it.
pub fn colour(au: f64) -> &'static str {
    if au >= 3.0 {
        "#ff2d78"
    } else if au >= 1.0 {
        "#ff7a00"
    } else {
        "#ffd02a"
    }
}

/// Metres below where the hole starts, straight down, `down` metres along it.
fn below(h: &Hole, down: f64) -> f64 {
    h.rl - at(h, down)[2]
}

/// What a click on a hole reads out.
pub fn card(h: &Hole) -> Markup {
    let mut hits: Vec<&Hit> = h.hits.iter().collect();
    hits.sort_by(|a, b| a.from.total_cmp(&b.from));
    html! {
        h3 { "Hole " (h.id) }
        p.where { (format!("{:.0} m long, angled {:.0}° down towards the west", h.depth, -h.dip)) @if h.moved { ", placed from the company's local grid" } }
        @if hits.is_empty() {
            p { "The releases report no gold in this hole." }
        } @else {
            table.why { tbody {
                @for x in &hits {
                    tr {
                        td {
                            (format!("{} to {} m down", x.from, x.to))
                            div.muted { (format!("about {:.0} m below the start · announced {}", below(h, x.from), RELEASES[x.release].1)) }
                        }
                        td.e { (x.au) " g/t" i style={"width:" (format!("{:.0}", (x.au * 12.0).clamp(6.0, 100.0))) "px;background:" (colour(x.au))} {} }
                    }
                }
            } }
        }
    }
}

/// "3 December 2025" as "3 Dec 2025", short enough for a button.
fn short(date: &str) -> String {
    let p: Vec<&str> = date.split(' ').collect();
    format!("{} {} {}", p[0], &p[1][..3], p[2])
}

/// What the screen holds with gold announced by release `by` at `min` or more.
fn say(by: usize, min: f64) -> String {
    let left: Vec<usize> = drilled()
        .iter()
        .map(|h| {
            h.hits
                .iter()
                .filter(|x| x.release <= by && x.au >= min)
                .count()
        })
        .filter(|&k| k > 0)
        .collect();
    format!(
        "{} gold hits in {} holes on the screen.",
        left.iter().sum::<usize>(),
        left.len()
    )
}

/// How far along the drilled line a point is, in metres, and how far east
/// across it. The line is the company's local north.
fn along_line(east: f64, north: f64) -> f64 {
    let (sin, cos) = TURN.to_radians().sin_cos();
    cos * (north - ORIGIN[1]) - sin * (east - ORIGIN[0])
}

fn across_line(east: f64, north: f64) -> f64 {
    let (sin, cos) = TURN.to_radians().sin_cos();
    cos * (east - ORIGIN[0]) + sin * (north - ORIGIN[1])
}

/// One cut across the drilled line: where its middle is and the holes in it.
pub struct Slice {
    pub mid: f64,
    pub holes: Vec<&'static Hole>,
}

/// The cuts that hold holes, south to north.
pub fn cuts() -> Vec<Slice> {
    let place = |h: &Hole| along_line(h.east, h.north);
    let first = drilled().iter().map(place).fold(f64::MAX, f64::min);
    let mut by: BTreeMap<usize, Vec<&'static Hole>> = BTreeMap::new();
    for h in drilled() {
        by.entry(((place(h) - first) / CUT) as usize)
            .or_default()
            .push(h);
    }
    by.into_iter()
        .map(|(k, holes)| Slice {
            mid: first + (k as f64 + 0.5) * CUT,
            holes,
        })
        .collect()
}

/// A cut seen from the south: the ground, its holes and where they hit gold,
/// at the same scale up and across, and in the same frame for every cut.
pub fn side(c: &Slice) -> Markup {
    const W: f64 = 600.0;
    const H: f64 = 300.0;
    let ends = |h: &Hole| [at(h, 0.0), at(h, h.depth)];
    let points: Vec<[f64; 3]> = drilled().iter().flat_map(ends).collect();
    let span = |f: &dyn Fn(&[f64; 3]) -> f64| {
        let v: Vec<f64> = points.iter().map(f).collect();
        (
            v.iter().copied().fold(f64::MAX, f64::min),
            v.iter().copied().fold(f64::MIN, f64::max),
        )
    };
    let (west, east) = span(&|p| across_line(p[0], p[1]));
    let (low, high) = span(&|p| p[2]);
    let (west, east, low, high) = (west - 40.0, east + 40.0, low - 10.0, high + 60.0);
    let k = (W / (east - west)).min(H / (high - low));
    let xy = |p: [f64; 3]| ((across_line(p[0], p[1]) - west) * k, H - (p[2] - low) * k);
    let line = |a: [f64; 3], b: [f64; 3]| {
        let ((x1, y1), (x2, y2)) = (xy(a), xy(b));
        format!("M{x1:.1} {y1:.1}L{x2:.1} {y2:.1}")
    };
    // The ground along the middle of the cut.
    let (sin, cos) = TURN.to_radians().sin_cos();
    let surface: String = (0..=((east - west) / 20.0) as usize)
        .filter_map(|i| {
            let t = west + 20.0 * i as f64;
            let e = ORIGIN[0] + t * cos - c.mid * sin;
            let no = ORIGIN[1] + t * sin + c.mid * cos;
            ground(e, no)
                .map(|z| format!("{:.1},{:.1} ", t.mul_add(k, -west * k), H - (z - low) * k))
        })
        .collect();
    let levels = (-6..=8)
        .map(|i| 50.0 * f64::from(i))
        .filter(|z| *z > low && *z < high);
    html! {
        svg viewBox=(format!("0 0 {W} {H}")) role="img" aria-label="Side view of the cut" {
            @for z in levels {
                path d=(format!("M0 {0:.1}H{W}", H - (z - low) * k)) stroke="#dfe4ee" fill="none" {}
                text x="4" y=(format!("{:.1}", H - (z - low) * k - 3.0)) { (format!("{z:.0} m")) }
            }
            polyline points=(surface) fill="none" stroke="#5b8f6a" stroke-width="3" {}
            text x="90" y="16" style="fill:#3f6e4e" { "Green: Ground, as measured 2011 to 2015" }
            text x="90" y=(format!("{:.0}", H - 8.0)) { "Heights above sea level" }
            @for h in &c.holes {
                path d=(line(at(h, 0.0), at(h, h.depth))) stroke="#7d8db5" stroke-width="2" fill="none" {}
                circle cx=(format!("{:.1}", xy(at(h, 0.0)).0)) cy=(format!("{:.1}", xy(at(h, 0.0)).1)) r="4" fill="#fff" stroke="#10203a" {}
                @for x in &h.hits {
                    path class="hit" d=(line(at(h, x.from), at(h, x.to))) stroke=(colour(x.au)) stroke-width="8" stroke-linecap="round" fill="none" {}
                }
            }
            path d=(format!("M{:.1} {1:.1}h{2:.1}", W - 100.0 * k - 8.0, H - 8.0, 100.0 * k)) stroke="#10203a" stroke-width="3" {}
            text x=(format!("{:.1}", W - 100.0 * k - 8.0)) y=(format!("{:.1}", H - 14.0)) { "100 m" }
            text x="4" y="16" { "West" }
            text x=(format!("{:.0}", W - 34.0)) y="16" { "East" }
        }
    }
}

/// What the screen says about one cut.
fn cut_say(i: usize, of: usize, c: &Slice) -> String {
    let holes = match c.holes.len() {
        1 => "1 hole".to_string(),
        k => format!("{k} holes"),
    };
    let depths: Vec<f64> = c
        .holes
        .iter()
        .flat_map(|h| {
            h.hits
                .iter()
                .flat_map(move |x| [below(h, x.from), below(h, x.to)])
        })
        .collect();
    let gold = if depths.is_empty() {
        "No gold reported in this cut.".to_string()
    } else {
        format!(
            "Gold from {:.0} to {:.0} m below where the holes start.",
            depths.iter().copied().fold(f64::MAX, f64::min),
            depths.iter().copied().fold(0.0, f64::max)
        )
    };
    format!("Cut {} of {of}, south to north: {holes}. {gold}", i + 1)
}

/// What the 3-D view draws.
pub fn json() -> Value {
    let holes: Vec<Value> = drilled()
        .iter()
        .map(|h| {
            let gold = match h.hits.len() {
                0 => "no gold reported".to_string(),
                1 => "1 gold hit".to_string(),
                k => format!("{k} gold hits"),
            };
            let placed = if h.moved { ", placed from the local grid" } else { "" };
            json!({ "a": local(at(h, 0.0)), "b": local(at(h, h.depth)), "card": card(h).into_string(),
                "tip": [format!("Hole {}", h.id), format!("{:.0} m long, {gold}{placed}", h.depth)] })
        })
        .collect();
    let hits: Vec<Value> = drilled()
        .iter()
        .enumerate()
        .flat_map(|(i, h)| h.hits.iter().map(move |x| (i, h, x)))
        .map(|(i, h, x)| {
            json!({ "a": local(at(h, x.from)), "b": local(at(h, x.to)), "au": x.au,
                "hole": i, "release": x.release, "colour": colour(x.au),
                "tip": [format!("{} g/t over {:.1} m", x.au, x.to - x.from),
                    format!("Hole {}, {} to {} m down", h.id, x.from, x.to)] })
        })
        .collect();
    let planned: Vec<Value> = rows(PLANNED)
        .map(|c| {
            let start = [n(c[0]), n(c[1]), n(c[2])];
            let end = along(start, n(c[4]) - TURN, n(c[5]), n(c[3]));
            json!([local(start), local(end)])
        })
        .collect();
    let g = cut();
    let corner = local([g.east0, g.north0, 0.0]);
    let heights: Vec<f64> = g.z.iter().map(|&h| local([0.0, 0.0, h])[2]).collect();
    // A point on the ground, for the labels and the scale.
    let on = |east: f64, north: f64| local([east, north, ground(east, north).unwrap_or(ORIGIN[2])]);
    let top = (0..g.z.len())
        .max_by(|&a, &b| g.z[a].total_cmp(&g.z[b]))
        .unwrap_or(0);
    let peak = (
        g.east0 + (top % g.nx) as f64 * g.step,
        g.north0 + (top / g.nx) as f64 * g.step,
    );
    let (sin, cos) = TURN.to_radians().sin_cos();
    let every = cuts();
    let sliced: Vec<Value> = every
        .iter()
        .enumerate()
        .map(|(i, c)| {
            // The view keeps what lies within half a cut of this line.
            json!({ "slab": [-sin, cos, c.mid, CUT / 2.0], "say": cut_say(i, every.len(), c),
                "svg": side(c).into_string() })
        })
        .collect();
    let says: Vec<Vec<String>> = (0..RELEASES.len())
        .map(|by| GRADES.iter().map(|g| say(by, g.0)).collect())
        .collect();
    json!({
        "holes": holes, "hits": hits, "planned": planned, "cuts": sliced, "say": says,
        "ground": { "x0": corner[0], "y0": corner[1], "step": g.step, "nx": g.nx, "ny": g.ny, "z": heights,
            "contour": CONTOUR, "base": ORIGIN[2], "picture": "/exploration/ground.png" },
        "labels": [
            { "at": on(MINE.0, MINE.1), "text": "Selinsing mine" },
            { "at": on(peak.0, peak.1), "text": format!("Hill, {:.0} m", g.z[top]) },
            { "at": on(ORIGIN[0], 472_500.0), "text": "North" },
        ],
        "scale": { "from": on(421_900.0, 470_900.0), "to": on(421_900.0, 471_400.0), "text": "500 m" },
        "tall": TALL,
    })
}

/// Latitude and longitude of a grid point, from the mine's stated point. Good
/// to a few hundred metres, which is what two decimals say.
fn lat_lon(east: f64, north: f64) -> (f64, f64) {
    let lat = MINE.2 + (north - MINE.1) / 110_570.0;
    let lon = MINE.3 + (east - MINE.0) / (111_320.0 * MINE.2.to_radians().cos());
    (lat, lon)
}

pub fn page() -> Markup {
    let all = drilled();
    let gold: Vec<&Hole> = all.iter().filter(|h| !h.hits.is_empty()).collect();
    let metres: f64 = all.iter().map(|h| h.depth).sum();
    let best = all
        .iter()
        .flat_map(|h| h.hits.iter().map(move |x| (h, x)))
        .max_by(|a, b| a.1.au.total_cmp(&b.1.au));
    let mean = |f: fn(&Hole) -> f64| all.iter().map(f).sum::<f64>() / all.len() as f64;
    let (lat, lon) = lat_lon(mean(|h| h.east), mean(|h| h.north));
    let km_north = |h: &Hole| (h.north - MINE.1) / 1000.0;
    let near = all.iter().map(km_north).fold(f64::MAX, f64::min);
    let far = all.iter().map(km_north).fold(0.0, f64::max);
    let moved = all.iter().filter(|h| h.moved).count();
    let unsure: Vec<&Hole> = all.iter().filter(|h| !h.moved && h.off > 20.0).collect();
    let placed: HashSet<&str> = all.iter().map(|h| h.id).collect();
    let unplaced: HashSet<&str> = rows(HITS)
        .map(|c| c[0])
        .filter(|id| !placed.contains(id))
        .collect();
    space::space(Space {
        view: "holes",
        source: ("real", "Real drill holes: Monument Mining releases"),
        panel: html! {
            nav.places {
                a href="/exploration/replay" { "Has our engine been tested? →" }
                a href="/exploration?practice=1" { "Practice with an invented deposit →" }
            }
            p.small.muted { "Buffalo Reef, Selinsing gold mine, " (states::at(lon, lat).unwrap_or("Pahang")) " · about " (format!("{lat:.2}°N {lon:.2}°E, {near:.1} to {far:.1} km north of the listed Selinsing mine point")) }
            h1 { (all.len()) " holes drilled here in 2025 and 2026" }
            p.ans {
                (gold.len()) " of them report gold, from " (format!("{metres:.0}")) " m of drilling."
                @if let Some((h, x)) = best {
                    (format!(" The richest hit is {} g/t over {:.1} m, in hole {}.", x.au, x.to - x.from, h.id))
                }
            }
            (trust("screening", "The company's own published results. Hit lengths are along the hole, not true thickness, and holes are drawn straight. There is no total of ounces: older holes were drilled here too, and these releases do not give their positions."))
            (tool(1, "Choose the gold you see", "Coloured bars are where a hole hit gold. Click any hole in the picture to read it.", html! {
                div.chips {
                    @for (i, (min, name)) in GRADES.iter().enumerate() {
                        label { input type="radio" name="min" value=(min) data-i=(i) checked[i == 0]; span { (name) } }
                    }
                }
                p.small.muted { "Gold announced by:" }
                div.chips {
                    @for (i, r) in RELEASES.iter().enumerate() {
                        label { input type="radio" name="by" value=(i) checked[i + 1 == RELEASES.len()]; span { (short(r.1)) } }
                    }
                    button type="button" #replay { "Replay" }
                }
                p.small #hitsay { (say(RELEASES.len() - 1, 0.0)) }
            }))
            (tool(2, "Cut across the holes", &format!("Keep one {CUT:.0} m slice and see, from the side, how deep its gold sits."), html! {
                div.chips { label { input type="checkbox" data-show="cut"; span { "Cut" } } }
                input #cutat type="range" min="0" max=(cuts().len() - 1) value=(cuts().len() / 2) aria-label="Which cut";
                p.small #cutsay {}
            }))
            (tool(3, "Choose the view", &format!("Look straight down like a map, or from the side with the ground faded. Faint lines are the {} holes in the December 2025 plan.", rows(PLANNED).count()), html! {
                div.chips {
                    button type="button" data-look="above" { "From above" }
                    button type="button" data-look="side" { "From the side" }
                    button type="button" data-look="start" { "Start view" }
                }
                div.chips style="margin-top:8px" {
                    @for (v, name) in [("picture", "Satellite picture"), ("contours", "Contour lines"), ("planned", "Planned holes")] {
                        label { input type="checkbox" data-show=(v) checked; span { (name) } }
                    }
                }
            }))
            (tool(4, "Where is this?", "The blue dot is these holes. The small map shows the peninsula.", place::locator(&[(lon, lat, "These holes", "#1757ff")], |_| None)))
            p.small.muted { "Satellite picture of 7 April 2026 (Sentinel-2, 10 m). Contains modified Copernicus Sentinel data 2026." }
            p.small.muted { "The shape of the ground was measured from space in 2011 to 2015 (Copernicus DEM, 90 m). Pits dug since then show in the picture but not in the shape, so some holes start below the surface drawn." }
            p.small.muted {
                "Left out or changed: the release prints a wrong map position for " (moved) " holes, so they are placed from the company's own local grid. "
                @for h in &unsure { (format!("The two printed positions of hole {} differ by {:.0} m; the map position is used. ", h.id, h.off)) }
                (unplaced.len()) " more holes report gold, but the releases give no readable position for them."
            }
            p.small.muted { "Sources: " @for (_, date, url) in RELEASES { a href=(url) target="_blank" rel="noreferrer" { (date) } " " } }
        },
        key: html! {
            (key("Gold, in grams per tonne of rock", &[(colour(0.0), "under 1 g/t"), (colour(1.0), "1 to 3 g/t"), (colour(3.0), "3 g/t or more")]))
            (key("Marks", &[("#a9bbee", "drilled hole"), ("#ffffff", "where it starts"), ("#7c88b8", "planned hole")]))
            div { (format!("Contour lines every {CONTOUR:.0} m. Heights drawn {TALL:.0}× taller.")) }
            div { "Holes and gold show through the ground." }
        },
        chart: html! { b { "Side view of the cut" } div #section {} },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hole(id: &str) -> &'static Hole {
        drilled().iter().find(|h| h.id == id).expect("hole")
    }

    #[test]
    fn every_hit_lies_inside_its_hole() {
        let all = drilled();
        assert_eq!(all.len(), 39);
        assert_eq!(all.iter().filter(|h| !h.hits.is_empty()).count(), 28);
        for h in all {
            for x in &h.hits {
                assert!(x.from < x.to && x.to <= h.depth + 0.5, "{}", h.id);
            }
        }
        let best = hole("MBRDD618")
            .hits
            .iter()
            .map(|x| x.au)
            .fold(0.0, f64::max);
        assert_eq!(best, 28.0);
    }

    /// The release prints 12 map positions 5 km away, with east and north
    /// swapped; the same table's local grid puts them beside the others.
    #[test]
    fn a_wrong_map_position_is_replaced_from_the_local_grid() {
        let all = drilled();
        assert_eq!(all.iter().filter(|h| h.moved).count(), 12);
        for h in all {
            assert!(
                (421_000.0..421_600.0).contains(&h.east)
                    && (470_900.0..472_400.0).contains(&h.north),
                "{} at {} {}",
                h.id,
                h.east,
                h.north
            );
        }
        // 25 m apart on the local grid, so about that on the map.
        let (a, b) = (hole("MBRDD618"), hole("MBRDD604"));
        assert!((a.east - b.east).hypot(a.north - b.north) < 50.0);
        assert!(a.moved && !b.moved);
        // 134 m apart: too little to say which is wrong, so it stays.
        let c = hole("MBRRC578");
        assert!(!c.moved && (c.off - 134.0).abs() < 2.0);
    }

    /// Azimuth 262 and dip -60: the hole runs west and down.
    #[test]
    fn a_hole_runs_the_way_its_azimuth_and_dip_say() {
        let h = hole("MBRDD600");
        let end = at(h, 100.0);
        assert!((end[0] - (h.east - 49.51)).abs() < 0.1, "{end:?}");
        assert!((end[1] - (h.north - 6.96)).abs() < 0.1, "{end:?}");
        assert!((end[2] - (h.rl - 86.60)).abs() < 0.1, "{end:?}");
    }

    /// The ground must sit under the right holes: where holes start on ground
    /// not yet dug, it agrees with their surveyed height.
    #[test]
    fn the_ground_lines_up_with_the_surveyed_holes() {
        let mut off: Vec<f64> = drilled()
            .iter()
            .filter(|h| h.rl >= 95.0 && !h.moved)
            .map(|h| ground(h.east, h.north).expect("ground under the hole") - h.rl)
            .collect();
        off.sort_by(f64::total_cmp);
        assert!(off[off.len() / 2].abs() < 15.0, "{off:?}");
        // The collars sit on a flat floor, so they cannot show a sideways shift.
        // The hilltop and the hollow beside the mine can.
        let at = |e, n| ground(e, n).map(f64::round);
        assert_eq!(at(420_150.0, 473_000.0), Some(318.0));
        assert_eq!(at(421_650.0, 470_050.0), Some(64.0));
        assert!(ground(MINE.0, MINE.1).is_some());
        // That point stands on a rise in the heights, so it is not called a pit.
        assert_eq!(json()["labels"][0]["text"], "Selinsing mine");
        assert!(ground(0.0, 0.0).is_none());
        assert!(json()["ground"]["z"]
            .as_array()
            .is_some_and(|z| z.len() == 51 * 69));
    }

    /// The satellite picture has one pixel for each 10 m of the ground cut, so
    /// it lies on the ground without being stretched or shifted.
    #[test]
    fn the_picture_covers_the_same_ground_as_the_heights() {
        assert_eq!(&PICTURE[1..4], b"PNG");
        let side = |at: usize| u32::from_be_bytes(PICTURE[at..at + 4].try_into().unwrap());
        let g = cut();
        let px = |n: usize| ((n - 1) as f64 * g.step / 10.0) as u32;
        assert_eq!((side(16), side(20)), (px(g.nx), px(g.ny)));
        assert_eq!(json()["ground"]["picture"], "/exploration/ground.png");
    }

    /// The chips' hidden inputs are placed absolutely. Unless the side panel
    /// contains them, they stretch the page and a click scrolls into blank space.
    #[test]
    fn the_side_panel_contains_its_hidden_controls() {
        assert!(page()
            .into_string()
            .contains(".space .panel{position:relative;"));
    }

    #[test]
    fn a_clicked_hole_reads_out_its_gold() {
        let c = card(hole("MBRDD618")).into_string();
        for want in [
            "Hole MBRDD618",
            "28 g/t",
            "m down",
            "m below the start",
            "announced",
        ] {
            assert!(c.contains(want), "{want}: {c}");
        }
        let dry = drilled().iter().find(|h| h.hits.is_empty()).unwrap();
        assert!(card(dry).into_string().contains("report no gold"));
        let j = json();
        assert_eq!(j["holes"][0]["card"], card(&drilled()[0]).into_string());
        assert!(j["hits"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["hole"].as_u64().unwrap() < 39));
    }

    /// The replay shows the gold as the three releases announced it.
    #[test]
    fn gold_arrives_release_by_release() {
        let placed = |upto: &str| {
            rows(HITS)
                .filter(|x| x[4] <= upto && drilled().iter().any(|h| h.id == x[0]))
                .count()
        };
        let j = json();
        for (r, upto) in ["2025-12-03", "2026-02-18", "2026-05-29"]
            .iter()
            .enumerate()
        {
            let shown = j["hits"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|x| x["release"].as_u64().unwrap() <= r as u64)
                .count();
            assert_eq!(shown, placed(upto));
            let say = j["say"][r][0].as_str().unwrap();
            assert!(say.starts_with(&format!("{shown} gold hits")), "{say}");
        }
        assert_eq!(j["say"][2][0], "83 gold hits in 28 holes on the screen.");
    }

    /// Every hole is in one 100 m cut, stays inside it, and is drawn in its
    /// side view.
    #[test]
    fn the_cuts_hold_every_hole_once() {
        let all = cuts();
        let mut ids: Vec<&str> = all
            .iter()
            .flat_map(|c| c.holes.iter().map(|h| h.id))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 39);
        assert_eq!(all.iter().map(|c| c.holes.len()).sum::<usize>(), 39);
        for c in &all {
            for h in &c.holes {
                let end = at(h, h.depth);
                assert!(
                    (along_line(end[0], end[1]) - c.mid).abs() <= CUT / 2.0 + 15.0,
                    "{}",
                    h.id
                );
            }
            let hits: usize = c.holes.iter().map(|h| h.hits.len()).sum();
            assert_eq!(side(c).into_string().matches("class=\"hit\"").count(), hits);
        }
        let rich = all
            .iter()
            .find(|c| c.holes.iter().any(|h| h.id == "MBRDD618"))
            .unwrap();
        let drawn = side(rich).into_string();
        assert!(drawn.contains(colour(28.0)) && drawn.contains("Ground, as measured 2011 to 2015"));
        assert_eq!(drawn.matches("<circle").count(), rich.holes.len());
        let j = json();
        assert_eq!(j["cuts"].as_array().unwrap().len(), all.len());
        assert!(j["cuts"][0]["say"].as_str().unwrap().contains("hole"));
    }

    #[test]
    fn the_screen_says_where_what_and_what_is_missing() {
        let h = page().into_string();
        for want in [
            "data-view=\"holes\"",
            "39 holes drilled here in 2025 and 2026",
            "28 of them report gold",
            "Buffalo Reef",
            "Pahang",
            "north of the listed Selinsing mine point",
            "no total of ounces",
            "12 holes",
            "hole MBRRC578 differ by 134 m",
            "16 more holes",
            "href=\"/exploration/replay\"",
            "href=\"/exploration?practice=1\"",
            "name=\"min\"",
            "data-show=\"planned\"",
            "<svg",
            "Contour lines every 10 m",
            "Cut across the holes",
            "data-look=\"above\"",
            "data-look=\"side\"",
            "data-show=\"picture\"",
            "data-show=\"contours\"",
            "Gold announced by",
            "3 Dec 2025",
            "29 May 2026",
            "Click any hole",
            "measured from space in 2011 to 2015",
            "Satellite picture of 7 April 2026",
            "Contains modified Copernicus Sentinel data 2026",
            "dug since",
        ] {
            assert!(h.contains(want), "no {want}");
        }
    }
}
