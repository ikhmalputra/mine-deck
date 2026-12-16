//! The screens that are pinned to one real place: the Deck's spot to test, and
//! the Selinsing mine in Exploration, Processing and Operations as proof.

use std::collections::HashMap;

use maud::{html, Markup, PreEscaped};

use crate::project::Project;
use crate::{data, journey, peninsula, space, states};

/// Half the height of the close-up map, degrees (about 28 km).
const HALF: f64 = 0.25;
/// Its size on screen, and the peninsula inset's.
const W: f64 = 560.0;
const H: f64 = 400.0;

/// The map's rank colours (`space.js` RANK), best first.
pub(crate) fn rank_colour(r: f64) -> &'static str {
    [
        (0.012, "#ffe58a"),
        (0.035, "#f2b54a"),
        (0.075, "#e2702e"),
        (0.15, "#b23a48"),
        (0.3, "#5c2a52"),
    ]
    .iter()
    .find(|(to, _)| r <= *to)
    .map_or("#2a3340", |(_, c)| c)
}

/// The edge of a set of cells as an SVG path; `x` and `y` place a longitude
/// and a latitude.
pub fn outline(cells: &[usize], x: impl Fn(f64) -> f64, y: impl Fn(f64) -> f64) -> String {
    let m = peninsula::model();
    let inside: std::collections::HashSet<_> = cells
        .iter()
        .map(|&k| (m.cells[k].i, m.cells[k].j))
        .collect();
    let h = peninsula::CELL / 2.0;
    let mut d = String::new();
    for c in cells.iter().map(|&k| &m.cells[k]) {
        let (w, e, n, s) = (x(c.lon - h), x(c.lon + h), y(c.lat + h), y(c.lat - h));
        // Rows run south, so j + 1 is the cell below.
        for (next, a, b) in [
            ((c.i, c.j - 1), (w, n), (e, n)),
            ((c.i, c.j + 1), (w, s), (e, s)),
            ((c.i - 1, c.j), (w, n), (w, s)),
            ((c.i + 1, c.j), (e, n), (e, s)),
        ] {
            if !inside.contains(&next) {
                d.push_str(&format!("M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1));
            }
        }
    }
    d
}

/// A close-up around a place, with a peninsula inset that says where it is.
/// `fill` colours each cell of the model, or leaves it bare. Pins are (lon, lat,
/// name, colour); the first one is the centre.
pub fn locator(
    pins: &[(f64, f64, &str, &str)],
    fill: impl Fn(usize) -> Option<&'static str>,
    areas: &[journey::Area],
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
            rect width=(W) height=(H) fill="#0d1218" {}
            @for (k, c) in m.cells.iter().enumerate() {
                @if (c.lon - lon).abs() * per_lon < W / 2.0 + 8.0 && (c.lat - lat).abs() < HALF + size {
                    @if let Some(colour) = fill(k) {
                        rect x=(format!("{:.1}", x(c.lon - size / 2.0))) y=(format!("{:.1}", y(c.lat + size / 2.0)))
                            width=(format!("{:.1}", size * per_lon + 0.5)) height=(format!("{:.1}", size * per_lat + 0.5))
                            fill=(colour) {}
                    }
                }
            }
            @for a in areas { path d=(outline(&a.cells, x, y)) fill="none" stroke="#74bdff" stroke-width="3" stroke-linecap="square" {} }
            @for s in &borders { path d=(path(&s["rings"], &x, &y)) fill="none" stroke="#4f5b69" stroke-width="1.5" {} }
            @for (a, b, name) in &names { text.halo.state x=(a) y=(b) text-anchor="middle" { (name.to_uppercase()) } }
            line x1="16" y1=(H - 18.0) x2=(format!("{:.1}", 16.0 + bar)) y2=(H - 18.0) stroke="#e8eef4" stroke-width="3" {}
            text.halo x="16" y=(H - 26.0) { "10 km" }
            @for (i, (a, b, name, colour)) in pins.iter().enumerate() {
                circle cx=(format!("{:.1}", x(*a))) cy=(format!("{:.1}", y(*b))) r=(if i == 0 { 9 } else { 6 }) fill=(colour) stroke="#05080c" stroke-width="2" {}
                text.halo.pin x=(format!("{:.1}", x(*a))) y=(format!("{:.1}", y(*b) - 14.0)) text-anchor="middle" { (name) }
            }
            rect x=(W - 120.0) y="2" width="118" height="130" rx="6" fill="#11161d" stroke="#1f2833" {}
            @for s in &borders {
                @if s["lon"].as_f64().is_some_and(|l| l < 105.0) { path d=(path(&s["rings"], &ix, &iy)) fill="#1c232d" stroke="#4f5b69" stroke-width="0.7" {} }
            }
            circle cx=(format!("{:.1}", ix(lon))) cy=(format!("{:.1}", iy(lat))) r="4" fill="#ff6b57" {}
        }
    }
}

/// The likely-gold colour of each cell.
pub fn gold(k: usize) -> Option<&'static str> {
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

/// The Deck is one real spot until the company loads data or opens the sample.
pub fn front(p: &Project) -> bool {
    !p.demo && !data::INPUTS.iter().any(|(t, ..)| p.is_yours(t))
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
                    .map_or(String::new(), |(_, w)| w.to_string())
                    .split("Open ground:")
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
            ),
            None => (None, step.answer.clone()),
        }
    } else {
        let t = journey::target();
        let why = journey::gold_answer(journey::leads(), &t);
        (Some((t.lon, t.lat)), why)
    };
    let near = spot.and_then(|(lon, lat)| from_site(lon, lat));
    let c = if ree { "ree" } else { "gold" };
    let table = if ree { "ree_auger" } else { "soil" };
    html! {
        style { (PreEscaped(space::CSS)) (PreEscaped(CSS)) }
        div.place {
            div {
                nav.tabs {
                    a href="/?c=gold" class=[(!ree).then_some("on")] { "Gold" }
                    a href="/?c=ree" class=[ree.then_some("on")] { "Rare earths" }
                }
                h1 { "Test this spot first" }
                @if let Some((lon, lat)) = spot {
                    p.where {
                        (format!("{lat:.3}°N {lon:.3}°E")) @if let Some(s) = states::at(lon, lat) { ", " (s) }
                        @if let Some(n) = &near { " · " (n.2) }
                    }
                }
                (space::trust(step.confidence.level, &step.confidence.reason))
                h2 { "What we know there" }
                p { "There are no samples and no drill holes yet. So there are no ounces and no value to show." }
                h2 { "Why this spot" }
                p { (why) }
                @if let Some(k) = step.answer.find("Open ground:") {
                    h2 { "Open ground" }
                    p { (&step.answer[k + "Open ground: ".len()..]) }
                }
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
                    @let mine = near.as_ref().map(|n| (n.0, n.1, n.3.as_str(), "#97a4b2"));
                    @let pins: Vec<_> = std::iter::once((lon, lat, "Test here", "#74bdff")).chain(mine).collect();
                    @if ree {
                        @let rule = |k: usize| (crate::ree_score::scores()[k] >= crate::ree_score::HIGH).then_some("#8fd39a");
                        (locator(&pins, rule, &[]))
                        p.small { "Green: ground scoring 0.5 or more for rare-earth clay (gentle granite). The test spot is the best-scoring ground with the gentlest relief in Malaysia." }
                    } @else {
                        (locator(&pins, gold, journey::leads()))
                        p.small { "Colour: how likely gold is, from bright gold (most) to dark grey (least). Blue line: the lead area." }
                    }
                }
                @if !ree { h2 { "Sabah: check Nagos" } (journey::nagos()) }
                h2 { "See what comes after sampling" }
                p { "The sample district shows the next four steps, to a value and a mine route, on simulated ground with a hidden answer." }
                div.actions { (sample_button(if ree { "/?c=ree" } else { "/" })) }
            }
        }
        @if let Some(st) = spot.and_then(|(lon, lat)| states::at(lon, lat)) {
            (crate::permits::card(st, c))
        }
    }
}

/// The Selinsing pages are proof under "How we know", shown only when asked for.
pub fn proof(q: &HashMap<String, String>) -> bool {
    q.get("proof").is_some_and(|v| v == "selinsing")
}

/// A centre's front page for a company that has loaded none of these tables.
/// The sample and any query (a tab, a setting) open the centre itself.
fn not_yet(p: &Project, q: &HashMap<String, String>, tables: &[&str]) -> bool {
    !p.demo && q.is_empty() && !tables.iter().any(|t| p.is_yours(t))
}

/// A button that opens the sample district and comes back to `to`.
pub fn sample_button(to: &str) -> Markup {
    html! {
        form.inline method="post" action="/sample" {
            input type="hidden" name="to" value=(to);
            button { "Try the sample district" }
        }
    }
}

/// What a centre will answer, what the company does first, and how we know
/// the engines behind it work.
struct Waiting<'a> {
    centre: &'a str,
    title: &'a str,
    answers: &'a str,
    next: &'a str,
    load: (&'a str, &'a str),
    proof: &'a str,
}

fn waiting(w: &Waiting) -> Markup {
    html! {
        style { (PreEscaped(space::CSS)) (PreEscaped(CSS)) }
        div.place {
            div {
                p.where { "Not yet" }
                h1 { (w.title) }
                p { (w.answers) }
                h2 { "Do next" }
                p { (w.next) }
                div.actions {
                    a.main href="/" { "The spot to test first →" }
                    a href={ "/data?tab=import&name=" (w.load.0) } { (w.load.1) }
                    (sample_button(&format!("/{}", w.centre)))
                }
            }
            div {
                h2 { "How we know" }
                p { "The engines behind this centre have run on a real mine, from public data:" }
                div.actions { a href={ "/" (w.centre) "?proof=selinsing" } { (w.proof) } }
            }
        }
    }
}

/// Exploration: your holes in 3-D, the sample's, or Selinsing's as proof.
pub fn exploration(p: &Project, q: &HashMap<String, String>) -> Markup {
    if proof(q) {
        return crate::holes::page();
    }
    if not_yet(p, q, &["collars", "assays"]) {
        return waiting(&Waiting {
            centre: "exploration",
            title: "No drill holes yet",
            answers: "This centre shows what is in the ground, how much and how sure, once you load your holes.",
            next: "Sample the spot on the Deck first. When a target is worth drilling, load the collars, surveys and assays here.",
            load: ("collars", "Load your holes →"),
            proof: "Selinsing's real holes →",
        });
    }
    crate::exploration::page(p, q)
}

/// Processing: your route and plant, the sample's, or Selinsing's as proof.
pub fn processing(p: &Project, q: &HashMap<String, String>) -> Markup {
    if proof(q) {
        return crate::mine::processing();
    }
    let tables = [
        "collars",
        "assays",
        "ore_tests",
        "ree_auger",
        "sx_distribution",
    ];
    if not_yet(p, q, &tables) {
        return waiting(&Waiting {
            centre: "processing",
            title: "No test work yet",
            answers: "This centre picks a processing route from your holes and lab tests, and says what it is worth.",
            next: "Find and drill a deposit first. Then send samples for bottle rolls (gold) or desorption tests (rare earths) and load the results here.",
            load: ("ore_tests", "Load your lab tests →"),
            proof: "Selinsing's route and its reproduced study →",
        });
    }
    crate::processing::page(p, q)
}

/// Operations: your mine's checks, the sample's, or Selinsing's quarter as proof.
pub fn operations(p: &Project, q: &HashMap<String, String>) -> Markup {
    if proof(q) {
        return crate::mine::operations();
    }
    if not_yet(p, q, &crate::ops_page::INPUTS) {
        return waiting(&Waiting {
            centre: "operations",
            title: "No mine yet",
            answers: "This centre checks a running mine: production against plan, royalty and closure. A new company reaches it after discovery.",
            next: "Follow the steps on the Deck to the end of discovery first.",
            load: ("monthly_returns", "Load monthly returns →"),
            proof: "Selinsing's reported quarter →",
        });
    }
    crate::ops_page::page(p, q)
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
.place svg text{font-size:12px;fill:#e8eef4}
.place svg .halo{paint-order:stroke;stroke:#05080c;stroke-width:4px;stroke-linejoin:round}
.place svg .pin{font-weight:700;font-size:13px}
.place svg .state{fill:#97a4b2;letter-spacing:.12em;font-weight:600}
.place .locator{border:1px solid var(--line);border-radius:12px;overflow:hidden}
.place .actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:14px}
.place .actions a{border:1px solid var(--line);border-radius:99px;padding:7px 14px;font-weight:600;font-size:13px;text-decoration:none}
.place .actions a.main{background:var(--acc);border-color:var(--acc);color:#0a0e14}
form.inline{display:inline;margin:0}
form.inline button{border:1px solid var(--line);border-radius:99px;padding:7px 14px;font:inherit;font-weight:600;font-size:13px;background:none;color:var(--acc);cursor:pointer}
@media (max-width:900px){.place{grid-template-columns:minmax(0,1fr)}}
.demo{background:#3b2f14;color:#f0cf7d;border-color:#5a4720}
.pass{background:#173a28;color:#8fe0ab}.warn{background:#3b2f14;color:#f0cf7d}.fail{background:#3d1f1c;color:#ffb3a8}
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

    /// A company that loaded these of the sample's tables as its own.
    fn with_own(tables: &[&str]) -> Project {
        let (sample, mut p) = (Project::demo(), Project::company());
        for t in tables {
            let csv = sample.table(t).unwrap().to_csv();
            crate::data::import(&mut p, t, "replace", &csv).unwrap();
        }
        p
    }

    /// With nothing of your own loaded, the front page shows one real place and
    /// nothing invented.
    #[test]
    fn the_deck_is_one_real_spot_until_you_load_data() {
        let h = crate::journey::page(&Project::company(), &q(&[])).into_string();
        for want in [
            "Test this spot first",
            "101.737°E, Pahang",
            "Test one of two areas first",
            "Sabah: check Nagos",
            "no samples and no drill holes",
            "Trust: low",
            "/field-plan.csv?c=gold",
            "action=\"/sample\"",
            "<svg",
            &format!("of {}", crate::journey::target().near),
            "8% of Pahang",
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
        let h = crate::journey::page(&Project::company(), &q(&[("c", "ree")])).into_string();
        assert!(!h.contains("Nagos"), "Nagos is a gold lead");
        for want in [
            "Test this spot first",
            " km west of Marang gold mine",
            ">Marang gold mine<",
            "scoring 0.5 or more for rare-earth clay",
            "fill=\"#8fd39a\"",
        ] {
            assert!(h.contains(want), "no {want}");
        }
    }

    /// The five steps stay for the sample and for your own data, and say which is which.
    #[test]
    fn the_sample_and_your_data_show_the_five_steps() {
        let h = crate::journey::page(&Project::demo(), &q(&[])).into_string();
        assert!(h.contains("Is it worth it"), "{h}");
        assert!(h.contains("a simulated district that is not at that spot"));
        assert!(h.contains("action=\"/company\""));
        let h = crate::journey::page(&with_own(&["soil"]), &q(&[])).into_string();
        assert!(h.contains("Is it worth it") && h.contains("Your five steps"));
        for words in ["demo data", ">demo<", "Demo"] {
            assert!(!h.contains(words), "{words} in a company's steps");
        }
    }

    /// The 3-D view names the sample as simulated and the company's as its own.
    #[test]
    fn the_3d_view_says_whose_data_it_is() {
        let label = |p: &Project| exploration(p, &q(&[])).into_string();
        assert!(label(&Project::demo()).contains("Sample district: simulated holes"));
        let own = label(&with_own(&["collars", "assays"]));
        assert!(own.contains("Your data") && !own.contains("Sample district"));
    }

    #[test]
    fn exploration_shows_selinsing_only_as_proof() {
        let h = exploration(&Project::company(), &q(&[("proof", "selinsing")])).into_string();
        assert!(h.contains("data-view=\"holes\"") && h.contains("Buffalo Reef"));
        assert!(!h.contains("data-view=\"deposit\""));
        let h = exploration(&Project::company(), &q(&[])).into_string();
        assert!(h.contains("No drill holes yet") && !h.contains("Buffalo Reef"));
    }

    #[test]
    fn your_holes_and_deposit_links_keep_the_3d_view() {
        for (p, query) in [
            (Project::demo(), q(&[])),
            (Project::demo(), q(&[("at", "1625,1275")])),
            (with_own(&["collars"]), q(&[])),
        ] {
            let h = exploration(&p, &query).into_string();
            assert!(h.contains("data-view=\"deposit\""), "{query:?}");
        }
    }

    /// As proof, Processing is the real Selinsing plant, and its value is E24's
    /// own result on the 2019 study.
    #[test]
    fn processing_proof_is_selinsing_with_the_engines_numbers() {
        let h = processing(&Project::company(), &q(&[("proof", "selinsing")])).into_string();
        let npv = format!(
            "US${:.1} M",
            mine_deck_engines::study::reproduce().npv / 1e3
        );
        for want in [
            "Selinsing",
            "234,007 t",
            "88.77%",
            "9,902 oz",
            "Flotation to a saleable concentrate, for Selinsing",
            npv.as_str(),
            "action=\"/sample\"",
        ] {
            assert!(h.contains(want), "{want}");
        }
        assert!(!h.contains("The gold plant, running"));
    }

    #[test]
    fn the_sample_and_your_holes_keep_the_gold_plant() {
        for (p, query) in [(Project::demo(), q(&[])), (with_own(&["collars"]), q(&[]))] {
            let h = processing(&p, &query).into_string();
            assert!(h.contains("The gold plant, running"), "{query:?}");
        }
    }

    /// As proof, Operations checks Selinsing's reported quarter and names the
    /// tables the other checks need.
    #[test]
    fn operations_proof_is_selinsing_and_names_what_it_needs() {
        let h = operations(&Project::company(), &q(&[("proof", "selinsing")])).into_string();
        for want in [
            "Selinsing",
            "9,902 oz",
            "= 9884 oz against 9902 oz reported",
            "Not checkable from public data",
            "name=pit_survey",
            "action=\"/sample\"",
        ] {
            assert!(h.contains(want), "{want}");
        }
        assert!(!h.contains("What the error bars assume"));
    }

    #[test]
    fn the_sample_and_your_returns_keep_the_checks() {
        for (p, query) in [
            (Project::demo(), q(&[])),
            (with_own(&["monthly_returns"]), q(&[])),
            (with_own(&["disturbance"]), q(&[])),
        ] {
            let h = operations(&p, &query).into_string();
            assert!(h.contains("What the error bars assume"), "{query:?}");
        }
    }
}
