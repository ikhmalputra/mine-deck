//! Exploration's real screen: the holes Monument Mining drilled at Buffalo
//! Reef, Selinsing, in 2025 and 2026, where its releases put them.

use std::collections::HashSet;
use std::sync::OnceLock;

use maud::{html, Markup};
use serde_json::{json, Value};

use crate::space::{self, key, tool, trust, Space};
use crate::{place, states};

const HOLES: &str = include_str!("../data/selinsing_holes.csv");
const HITS: &str = include_str!("../data/selinsing_hits.csv");
const PLANNED: &str = include_str!("../data/selinsing_planned.csv");
const RELEASES: [(&str, &str); 3] = [
    ("3 December 2025", "https://monumentmining.com/news-media/news/2025/monument-announces-first-16-drill-hole-results-of-selinsing-mine-expansion-drilling-program/"),
    ("18 February 2026", "https://monumentmining.com/news-media/news/2026/monument-announces-additional-assay-results-from-the-buffalo-reef-felda-areas-of-selinsing-gold-mine/"),
    ("29 May 2026", "https://monumentmining.com/news-media/news/2026/monuments-drill-assay-results-highlight-selinsing-gold-mine-expansion-potential/"),
];
/// The company's local grid is turned this far from the map grid: its azimuth
/// 270 is printed as map azimuth 262.
const TURN: f64 = 8.0;
/// The mine's stated point (2019 NI 43-101): map grid east and north, then
/// latitude and longitude.
const PIT: (f64, f64, f64, f64) = (421_500.0, 470_500.0, 4.2527, 101.7853);
/// The 3-D picture: its origin in grid metres, the floor squares and how much
/// taller than life heights are drawn.
const ORIGIN: [f64; 3] = [421_280.0, 471_700.0, 80.0];
const SQUARE: f64 = 200.0;
const TALL: f64 = 2.0;

/// A gold hit: from and to in metres down the hole, and grams a tonne.
pub struct Hit {
    pub from: f64,
    pub to: f64,
    pub au: f64,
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
            json!({ "a": local(at(h, 0.0)), "b": local(at(h, h.depth)),
                "tip": [format!("Hole {}", h.id), format!("{:.0} m deep, {gold}{placed}", h.depth)] })
        })
        .collect();
    let hits: Vec<Value> = drilled()
        .iter()
        .flat_map(|h| h.hits.iter().map(move |x| (h, x)))
        .map(|(h, x)| {
            json!({ "a": local(at(h, x.from)), "b": local(at(h, x.to)), "au": x.au,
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
    json!({
        "holes": holes, "hits": hits, "planned": planned,
        "pit": local([PIT.0, PIT.1, 105.0]),
        "north": local([ORIGIN[0], 472_800.0, -100.0]),
        "floor": { "box": [-600.0, -2200.0, 800.0, 1400.0], "z": -260.0 },
        "square": SQUARE, "tall": TALL,
    })
}

/// Latitude and longitude of a grid point, from the mine's stated point. Good
/// to a few hundred metres, which is what two decimals say.
fn lat_lon(east: f64, north: f64) -> (f64, f64) {
    let lat = PIT.2 + (north - PIT.1) / 110_570.0;
    let lon = PIT.3 + (east - PIT.0) / (111_320.0 * PIT.2.to_radians().cos());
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
    let km_north = |h: &Hole| (h.north - PIT.1) / 1000.0;
    let near = all.iter().map(km_north).fold(f64::MAX, f64::min);
    let far = all.iter().map(km_north).fold(0.0, f64::max);
    let moved = all.iter().filter(|h| h.moved).count();
    let unsure: Vec<&Hole> = all.iter().filter(|h| !h.moved && h.off > 20.0).collect();
    let placed: HashSet<&str> = all.iter().map(|h| h.id).collect();
    let unplaced: HashSet<&str> = rows(HITS)
        .map(|c| c[0])
        .filter(|id| !placed.contains(id))
        .collect();
    // What each choice of lowest grade leaves on the screen.
    let say = |min: f64| {
        let left: Vec<usize> = all
            .iter()
            .map(|h| h.hits.iter().filter(|x| x.au >= min).count())
            .filter(|&k| k > 0)
            .collect();
        format!(
            "{} gold hits in {} holes on the screen.",
            left.iter().sum::<usize>(),
            left.len()
        )
    };
    let choices = [
        (0.0, "All gold"),
        (1.0, "1 g/t or more"),
        (3.0, "3 g/t or more"),
    ];
    space::space(Space {
        view: "holes",
        source: ("real", "Real drill holes: Monument Mining releases"),
        panel: html! {
            nav.places {
                a href="/exploration/replay" { "Has our engine been tested? →" }
                a href="/exploration?practice=1" { "Practice with an invented deposit →" }
            }
            p.small.muted { "Buffalo Reef, Selinsing gold mine, " (states::at(lon, lat).unwrap_or("Pahang")) " · about " (format!("{lat:.2}°N {lon:.2}°E, {near:.1} to {far:.1} km north of the Selinsing pit")) }
            h1 { (all.len()) " holes drilled here in 2025 and 2026" }
            p.ans {
                (gold.len()) " of them report gold, from " (format!("{metres:.0}")) " m of drilling."
                @if let Some((h, x)) = best {
                    (format!(" The richest hit is {} g/t over {:.1} m, in hole {}.", x.au, x.to - x.from, h.id))
                }
            }
            (trust("screening", "The company's own published results. Hit lengths are along the hole, not true thickness, and holes are drawn straight. There is no total of ounces: older holes were drilled here too, and these releases do not give their positions."))
            (tool(1, "Show only the richer gold", "Coloured bars are where a hole hit gold. Hide the poorer ones to see where the rich rock sits.", html! {
                div.chips {
                    @for (i, (min, name)) in choices.iter().enumerate() {
                        label { input type="radio" name="min" value=(min) data-say=(say(*min)) checked[i == 0]; span { (name) } }
                    }
                }
                p.small #hitsay { (say(0.0)) }
            }))
            (tool(2, "See where they planned to drill", &format!("Faint lines are the {} holes in the company's December 2025 plan. Some have since been drilled.", rows(PLANNED).count()), html! {
                div.chips { label { input type="checkbox" data-show="planned" checked; span { "Planned holes" } } }
            }))
            (tool(3, "Where is this?", "The blue dot is these holes. The small map shows the peninsula.", place::locator(&[(lon, lat, "These holes", "#1757ff")], |_| None)))
            p.small.muted {
                "Left out or changed: the release prints a wrong map position for " (moved) " holes, so they are placed from the company's own local grid. "
                @for h in &unsure { (format!("The two printed positions of hole {} differ by {:.0} m; the map position is used. ", h.id, h.off)) }
                (unplaced.len()) " more holes report gold, but the releases give no readable position for them."
            }
            p.small.muted { "Sources: " @for (date, url) in RELEASES { a href=(url) target="_blank" rel="noreferrer" { (date) } " " } }
        },
        key: html! {
            (key("Gold, in grams per tonne of rock", &[("#ffd02a", "under 1 g/t"), ("#ff7a00", "1 to 3 g/t"), ("#ff2d78", "3 g/t or more")]))
            (key("Marks", &[("#a9bbee", "drilled hole"), ("#ffffff", "where it starts"), ("#7c88b8", "planned hole")]))
            div { (format!("Floor squares are {SQUARE:.0} m. Heights drawn {TALL:.0}× taller.")) }
        },
        chart: html! {},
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

    #[test]
    fn the_screen_says_where_what_and_what_is_missing() {
        let h = page().into_string();
        for want in [
            "data-view=\"holes\"",
            "39 holes drilled here in 2025 and 2026",
            "28 of them report gold",
            "Buffalo Reef",
            "Pahang",
            "north of the Selinsing pit",
            "no total of ounces",
            "12 holes",
            "hole MBRRC578 differ by 134 m",
            "16 more holes",
            "href=\"/exploration/replay\"",
            "href=\"/exploration?practice=1\"",
            "name=\"min\"",
            "data-show=\"planned\"",
            "<svg",
        ] {
            assert!(h.contains(want), "no {want}");
        }
    }
}
