//! The two screens that are pinned to one real place: the Deck's spot to test
//! and the Exploration replay of the Selinsing mine, with their map.

use std::collections::HashMap;
use std::sync::OnceLock;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::replay::{self, Replay, PREREGISTRATION_V3};

use crate::project::Project;
use crate::{data, journey, peninsula, replay_page, space, states};

/// Half the height of the close-up map, degrees (about 28 km).
const HALF: f64 = 0.25;
/// Its size on screen, and the peninsula inset's.
const W: f64 = 560.0;
const H: f64 = 400.0;

/// The map's rank colours (`space.js` RANK), best first.
fn rank_colour(r: f64) -> &'static str {
    [
        (0.012, "#8e0063"),
        (0.035, "#e8283f"),
        (0.075, "#ff8a00"),
        (0.15, "#ffd21f"),
        (0.3, "#8fd39a"),
    ]
    .iter()
    .find(|(to, _)| r <= *to)
    .map_or("#e9e4d6", |(_, c)| c)
}

/// A close-up around a place, with a peninsula inset that says where it is.
/// `fill` colours each cell of the model, or leaves it bare. Pins are (lon, lat,
/// name, colour); the first one is the centre.
pub fn locator(
    pins: &[(f64, f64, &str, &str)],
    fill: impl Fn(usize) -> Option<&'static str>,
) -> Markup {
    let (lon, lat) = (pins[0].0, pins[0].1);
    let km_per_lon = 111.32 * lat.to_radians().cos();
    let per_lat = H / (2.0 * HALF);
    let per_lon = per_lat * km_per_lon / 110.57;
    let x = |l: f64| W / 2.0 + (l - lon) * per_lon;
    let y = |l: f64| H / 2.0 - (l - lat) * per_lat;
    let size = peninsula::CELL;
    let m = peninsula::model();
    let path = |rings: &serde_json::Value, x: &dyn Fn(f64) -> f64, y: &dyn Fn(f64) -> f64| {
        let mut d = String::new();
        for ring in rings.as_array().into_iter().flatten() {
            for (i, p) in ring.as_array().into_iter().flatten().enumerate() {
                let (a, b) = (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0));
                d.push_str(&format!(
                    "{}{:.1} {:.1}",
                    if i == 0 { "M" } else { "L" },
                    x(a),
                    y(b)
                ));
            }
            d.push('Z');
        }
        d
    };
    let borders = states::json()["states"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    // The inset: the peninsula, 100 to 105 degrees east, with the place as a dot.
    let (ix, iy) = (
        |l: f64| W - 112.0 + (l - 99.6) * 20.0,
        |l: f64| 10.0 + (6.9 - l) * 20.0,
    );
    let bar = 10.0 / km_per_lon * per_lon;
    // Name the states in view, sampled at the left and the lower right.
    let mut names: Vec<(f64, f64, &str)> = [(60.0, H * 0.5), (W - 90.0, H * 0.85)]
        .into_iter()
        .filter_map(|(a, b)| {
            let name = states::at(lon + (a - W / 2.0) / per_lon, lat - (b - H / 2.0) / per_lat)?;
            Some((a, b, name))
        })
        .collect();
    names.dedup_by(|a, b| a.2 == b.2);
    html! {
        svg.locator viewBox=(format!("0 0 {W} {H}")) role="img"
            aria-label=(format!("Map of {} and the ground around it", pins[0].2)) {
            rect width=(W) height=(H) fill="#eef1f6" {}
            @for (k, c) in m.cells.iter().enumerate() {
                @if (c.lon - lon).abs() * per_lon < W / 2.0 + 8.0 && (c.lat - lat).abs() < HALF + size {
                    @if let Some(colour) = fill(k) {
                        rect x=(format!("{:.1}", x(c.lon - size / 2.0))) y=(format!("{:.1}", y(c.lat + size / 2.0)))
                            width=(format!("{:.1}", size * per_lon + 0.5)) height=(format!("{:.1}", size * per_lat + 0.5))
                            fill=(colour) {}
                    }
                }
            }
            @for s in &borders { path d=(path(&s["rings"], &x, &y)) fill="none" stroke="#566583" stroke-width="1.5" {} }
            @for (a, b, name) in &names { text.halo.state x=(a) y=(b) text-anchor="middle" { (name.to_uppercase()) } }
            line x1="16" y1=(H - 18.0) x2=(format!("{:.1}", 16.0 + bar)) y2=(H - 18.0) stroke="#10203a" stroke-width="3" {}
            text.halo x="16" y=(H - 26.0) { "10 km" }
            @for (i, (a, b, name, colour)) in pins.iter().enumerate() {
                circle cx=(format!("{:.1}", x(*a))) cy=(format!("{:.1}", y(*b))) r=(if i == 0 { 9 } else { 6 }) fill=(colour) stroke="#fff" stroke-width="2" {}
                text.halo.pin x=(format!("{:.1}", x(*a))) y=(format!("{:.1}", y(*b) - 14.0)) text-anchor="middle" { (name) }
            }
            rect x=(W - 120.0) y="2" width="118" height="130" rx="6" fill="#fff" stroke="#dde4f0" {}
            @for s in &borders {
                @if s["lon"].as_f64().is_some_and(|l| l < 105.0) { path d=(path(&s["rings"], &ix, &iy)) fill="#e9eef7" stroke="#8a97b1" stroke-width="0.7" {} }
            }
            circle cx=(format!("{:.1}", ix(lon))) cy=(format!("{:.1}", iy(lat))) r="4" fill="#e8283f" {}
        }
    }
}

/// The likely-gold colour of each cell.
fn gold(k: usize) -> Option<&'static str> {
    Some(rank_colour(peninsula::model().rank[k]))
}

/// Where a point is from the nearest listed gold site: its position, its name
/// and the words.
fn from_site(lon: f64, lat: f64) -> Option<(f64, f64, String, String)> {
    let p = peninsula::km(lon, lat);
    let (s, q) = peninsula::model()
        .sites
        .iter()
        .map(|s| (s, peninsula::km(s.lon, s.lat)))
        .min_by(|a, b| {
            (a.1 .0 - p.0)
                .hypot(a.1 .1 - p.1)
                .total_cmp(&(b.1 .0 - p.0).hypot(b.1 .1 - p.1))
        })?;
    let d = (q.0 - p.0).hypot(q.1 - p.1);
    let words = format!("{d:.0} km {} of {}", journey::bearing(q, p), s.name);
    Some((s.lon, s.lat, words, s.name.clone()))
}

/// The frozen replay, run once.
fn selinsing() -> &'static Replay {
    static R: OnceLock<Replay> = OnceLock::new();
    R.get_or_init(|| replay::run(PREREGISTRATION_V3))
}

/// The gold estimate after each release: the middle case, the range it could
/// sit in, and where the two calls stopped changing.
fn history(r: &Replay) -> Markup {
    const CW: f64 = 560.0;
    const CH: f64 = 220.0;
    let n = r.batches.len();
    let top = r.batches.iter().map(|b| b.oz_p10).fold(1.0, f64::max);
    let x = |i: usize| 16.0 + i as f64 * (CW - 32.0) / (n - 1).max(1) as f64;
    let y = |oz: f64| CH - 28.0 - oz / top * (CH - 60.0);
    let pt = |i: usize, oz: f64| format!("{:.1},{:.1}", x(i), y(oz));
    let band: Vec<String> = (0..n)
        .map(|i| pt(i, r.batches[i].oz_p10))
        .chain((0..n).rev().map(|i| pt(i, r.batches[i].oz_p90)))
        .collect();
    let line: Vec<String> = (0..n).map(|i| pt(i, r.batches[i].oz_p50)).collect();
    let calls = [(r.go_settles, "Go"), (r.route_settles, "Flotation")];
    let k = |oz: f64| format!("{:.0}k oz", oz / 1e3);
    html! {
        svg.history viewBox=(format!("0 0 {CW} {CH}")) role="img" aria-label="Gold estimate after each company release" {
            polygon points=(band.join(" ")) fill="#1757ff22" {}
            polyline points=(line.join(" ")) fill="none" stroke="#1757ff" stroke-width="2.5" {}
            @for (at, name) in calls {
                @if let Some(i) = at {
                    line x1=(x(i)) y1="22" x2=(x(i)) y2=(CH - 28.0) stroke="#8a97b1" stroke-dasharray="3 4" {}
                    text x=(x(i)) y="16" text-anchor="middle" { (name) " (release " (i + 1) ")" }
                }
            }
            @for (i, b) in r.batches.iter().enumerate() {
                circle cx=(x(i)) cy=(y(b.oz_p50)) r="4" fill="#1757ff" {
                    title { (b.release.date) ": " (b.holes) " holes, about " (k(b.oz_p50)) }
                }
            }
            line x1="16" y1=(CH - 28.0) x2=(CW - 16.0) y2=(CH - 28.0) stroke="#dde4f0" {}
            text x="16" y=(CH - 10.0) { (r.batches[0].release.date.get(..4).unwrap_or("")) }
            text x=(CW - 16.0) y=(CH - 10.0) text-anchor="end" { (r.batches[n - 1].release.date.get(..4).unwrap_or("")) }
            text.halo x="16" y=(y(r.batches[0].oz_p10) - 12.0) { (k(r.batches[0].oz_p50)) }
            text.halo x=(CW - 16.0) y=(y(r.batches[n - 1].oz_p10) - 8.0) text-anchor="end" { (k(r.batches[n - 1].oz_p50)) }
        }
    }
}

/// The Deck is one real spot until you load data or ask for the practice run.
pub fn front(p: &Project, q: &HashMap<String, String>) -> bool {
    !q.contains_key("practice") && !data::INPUTS.iter().any(|(t, ..)| p.is_yours(t))
}

/// The Deck's front page: the one spot to test next, and what to do there.
pub fn deck(p: &Project, ree: bool) -> Markup {
    let step = if ree {
        journey::ree_steps(p).swap_remove(0)
    } else {
        journey::where_to_test()
    };
    // Where the spot is and why it was picked.
    let (spot, why) = if ree {
        match journey::ree_target() {
            Some(t) => (
                Some((t.lon, t.lat)),
                step.answer
                    .split_once(". ")
                    .map_or(String::new(), |(_, w)| w.to_string()),
            ),
            None => (None, step.answer.clone()),
        }
    } else {
        let t = journey::target();
        let why = format!(
            "The model puts it in the best {:.0}% of Peninsular Malaysia for gold, and no listed site is nearer than {}.",
            (t.rank * 100.0).max(1.0),
            t.near
        );
        (Some((t.lon, t.lat)), why)
    };
    let near = spot.and_then(|(lon, lat)| from_site(lon, lat));
    let c = if ree { "ree" } else { "gold" };
    let table = if ree { "ree_auger" } else { "soil" };
    html! {
        style { (PreEscaped(space::LIGHT)) (PreEscaped(CSS)) }
        div.place {
            div {
                nav.tabs {
                    a href="/?c=gold" class=[(!ree).then_some("on")] { "Gold" }
                    a href="/?c=ree" class=[ree.then_some("on")] { "Rare earths" }
                }
                h1 { "Test this spot first" }
                @if let Some((lon, lat)) = spot {
                    p.where {
                        (format!("{lat:.3}°N {lon:.3}°E, {}", states::at(lon, lat).unwrap_or("Pahang")))
                        @if let Some(n) = &near { " · " (n.2) }
                    }
                }
                (space::trust(step.confidence.level, &step.confidence.reason))
                h2 { "What we know there" }
                p { "There are no samples and no drill holes yet. So there are no ounces and no value to show." }
                h2 { "Why this spot" }
                p { (why) }
                h2 { "Do next" }
                p { (step.next) }
                div.actions {
                    a.main href={ "/field-plan.csv?c=" (c) } { "Sample list (CSV)" }
                    a href={ "/field-plan.gpx?c=" (c) } { "GPS file (GPX)" }
                    a href={ "/data?tab=import&name=" (table) } { "Load the results →" }
                    a href="/discovery" { "See it on the map →" }
                }
                p.small { "Source: " (step.source) "." }
            }
            div {
                @if let Some((lon, lat)) = spot {
                    @let mine = near.as_ref().map(|n| (n.0, n.1, n.3.as_str(), "#10203a"));
                    @let pins: Vec<_> = std::iter::once((lon, lat, "Test here", "#1757ff")).chain(mine).collect();
                    @if ree {
                        @let rule = |k: usize| journey::ree_fits(&peninsula::model().cells[k]).then_some("#8fd39a");
                        (locator(&pins, rule))
                        p.small { "Green: granite on the right slope for rare-earth clay. The test spot is the green ground with the gentlest relief in the corridor." }
                    } @else {
                        (locator(&pins, gold))
                        p.small { "Colour: how likely gold is, from plum and red (most) to grey (least)." }
                    }
                }
                h2 { "See what comes after sampling" }
                p { "A practice run shows the next four steps, to a value and a mine route, on an invented deposit." }
                div.actions { a href=(if ree { "/?c=ree&practice=1" } else { "/?practice=1" }) { "Practice with an invented deposit →" } }
            }
        }
    }
}

/// Exploration shows the real mine until you have holes of your own. Any query
/// (practice, a spot to dive to, a slider) asks for the 3-D view instead.
pub fn real_mine(p: &Project, q: &HashMap<String, String>) -> bool {
    q.is_empty() && !p.is_yours("collars") && !p.is_yours("assays")
}

/// Exploration: the real mine, or the 3-D view of the holes.
pub fn exploration(p: &Project, q: &HashMap<String, String>) -> Markup {
    if !real_mine(p, q) {
        return crate::exploration::page(p, q);
    }
    let r = selinsing();
    let m = peninsula::model();
    let site = m.sites.iter().find(|s| s.name == "Selinsing");
    let (lon, lat) = site.map_or((101.7853, 4.2527), |s| (s.lon, s.lat));
    let first = r
        .batches
        .first()
        .map_or("", |b| b.release.date.get(..4).unwrap_or(""));
    let last = r
        .batches
        .last()
        .map_or("", |b| b.release.date.get(..4).unwrap_or(""));
    let headline = match r.go_settles {
        Some(i) => format!(
            "Drilling would have said \"go\" after {} holes",
            r.batches[i].holes
        ),
        None => "The drilling never settled the call".to_string(),
    };
    html! {
        style { (PreEscaped(space::LIGHT)) (PreEscaped(CSS)) }
        div.place {
            div {
                p.where { "Selinsing mine, " (states::at(lon, lat).unwrap_or("Pahang")) " · " (format!("{lat:.3}°N {lon:.3}°E")) " · real public data" }
                h1 { (headline) }
                p { "The engine made the call again after each of " (r.batches.len()) " public releases from the company, " (first) " to " (last) ", using only what had been published by then." }
                (space::trust("screening", "These are rough estimates from released drill results, not the company's official figure. The costing rule was chosen after two earlier versions were seen, so this is not a blind test."))
                (history(r))
                p.small { "Line: the middle estimate of the gold. Shaded: the range it could sit in. Hover a dot for its date and holes." }
            }
            div {
                (locator(&[(lon, lat, "Selinsing", "#10203a")], gold))
                p.small { "Colour: how likely gold is, from the Discovery map." }
                h2 { "What really happened" }
                p { "The company decided to build in 2008, so the engine's \"go\" agrees but came after it." }
                (replay_page::happened())
                div.actions {
                    a href="/exploration/replay" { "Every release and number →" }
                    a href="/data?tab=import&name=collars" { "Load your own drill holes →" }
                    a href="/exploration?practice=1" { "Practice with an invented deposit →" }
                }
            }
        }
    }
}

/// The one-place screens: two columns in the light look.
pub const CSS: &str = r#"
.place{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:32px;max-width:1180px;margin:0 auto}
.place h1{font-size:28px;line-height:1.2;letter-spacing:-.02em;margin:4px 0 10px}
.place h2{font-size:16px;margin:18px 0 4px}
.place p{font-size:15px}.place .small,.place li{font-size:13px;color:var(--muted)}
.place a{color:var(--acc)}
.place .where{margin:0;font-size:13px;color:var(--muted)}
.place svg{width:100%;display:block}
.place svg text{font-size:12px;fill:#10203a}
.place svg .halo{paint-order:stroke;stroke:#fff;stroke-width:4px;stroke-linejoin:round}
.place svg .pin{font-weight:700;font-size:13px}
.place svg .state{fill:#566583;letter-spacing:.12em;font-weight:600}
.place .locator{border:1px solid var(--line);border-radius:12px;overflow:hidden}
.place .history{margin-top:14px}
.place .actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:14px}
.place .actions a{border:1px solid var(--line);border-radius:99px;padding:7px 14px;font-weight:600;font-size:13px;text-decoration:none}
.place .actions a.main{background:var(--acc);border-color:var(--acc);color:#fff}
@media (max-width:900px){.place{grid-template-columns:minmax(0,1fr)}}
.demo{background:#fff3d1;color:#6b4a00;border-color:#f0dca0}
.pass{background:#d9f7e8;color:#066a41}.warn{background:#fff3d1;color:#6b4a00}.fail{background:#ffeae6;color:#8f1d0b}
table.t td{border-color:var(--line)}table.t tr:hover td{background:var(--panel2)}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn with_own(tables: &[&str]) -> Project {
        let mut p = Project::demo();
        for t in tables {
            let csv = p.table(t).unwrap().to_csv();
            crate::data::import(&mut p, t, "replace", &csv).unwrap();
        }
        p
    }

    /// With nothing of your own loaded, the front page shows one real place and
    /// nothing invented.
    #[test]
    fn the_deck_is_one_real_spot_until_you_load_data() {
        let h = crate::journey::page(&Project::demo(), &q(&[])).into_string();
        for want in [
            "Test this spot first",
            "4.162°N 101.737°E, Pahang",
            "no samples and no drill holes",
            "Trust: low",
            "/field-plan.csv?c=gold",
            "href=\"/?practice=1\"",
            "<svg",
            ">Selinsing<",
            ">Test here<",
            ">PAHANG<",
        ] {
            assert!(h.contains(want), "no {want}");
        }
        for invented in ["ounces of gold", "oz of gold", "US$", "9105 rows"] {
            assert!(!h.contains(invented), "invented figure: {invented}");
        }
    }

    /// A lone dot on an empty map pins nothing: show what the rule picked from.
    #[test]
    fn the_rare_earth_spot_shows_its_landmark_and_its_rule() {
        let h = crate::journey::page(&Project::demo(), &q(&[("c", "ree")])).into_string();
        for want in [
            "Test this spot first",
            " km south of Penjom Mine",
            ">Penjom Mine<",
            "granite on the right slope",
            "fill=\"#8fd39a\"",
        ] {
            assert!(h.contains(want), "no {want}");
        }
    }

    /// The five steps stay for practice and for your own data, and say which is which.
    #[test]
    fn practice_and_your_data_show_the_five_steps() {
        let h = crate::journey::page(&Project::demo(), &q(&[("practice", "1")])).into_string();
        assert!(h.contains("Is it worth it"), "{h}");
        assert!(h.contains("an invented deposit that is not at that spot"));
        assert!(h.contains("href=\"/exploration?practice=1\""));
        let h = crate::journey::page(&with_own(&["soil"]), &q(&[])).into_string();
        assert!(h.contains("Is it worth it") && h.contains("Your five steps"));
    }

    /// Your holes with the demo's assays are not "your data".
    #[test]
    fn the_3d_view_says_when_demo_tables_are_still_in_it() {
        let label = |p: &Project| exploration(p, &q(&[])).into_string();
        assert!(label(&with_own(&["collars"])).contains("Part yours, part demo data"));
        let both = label(&with_own(&["collars", "assays"]));
        assert!(both.contains("Your data") && !both.contains("part demo"));
    }

    #[test]
    fn exploration_opens_on_the_real_mine() {
        let h = exploration(&Project::demo(), &q(&[])).into_string();
        for want in [
            "Selinsing mine",
            "4.253°N 101.785°E",
            "after 50 holes",
            "not a blind test",
            "decided to build in 2008",
            "<svg",
            "href=\"/exploration?practice=1\"",
            "href=\"/exploration/replay\"",
        ] {
            assert!(h.contains(want), "no {want}");
        }
        assert!(!h.contains("data-view=\"deposit\""));
    }

    #[test]
    fn your_holes_and_deposit_links_keep_the_3d_view() {
        for (p, query) in [
            (Project::demo(), q(&[("practice", "1")])),
            (Project::demo(), q(&[("at", "1625,1275")])),
            (with_own(&["collars"]), q(&[])),
        ] {
            let h = exploration(&p, &query).into_string();
            assert!(h.contains("data-view=\"deposit\""), "{query:?}");
        }
    }
}
