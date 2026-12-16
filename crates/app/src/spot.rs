//! Click any spot on a Discovery map: why it ranks as it does, and what to do
//! there. `space.js` only asks and shows; the numbers and words are made here.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::{estimate, prospectivity};

use crate::discovery::{self, GRID, LAYERS};
use crate::peninsula::{self, CELL, LAT1, LON0};
use crate::project::Project;
use crate::{journey, live, states};

/// Ground this close (km) to a listed site is that site's ground (`build.py` MERGE_KM).
const LISTED_KM: f64 = 6.0;
/// A deposit model this close (m) to a spot is worth diving to.
const DIVE_M: f64 = 150.0;

/// One reason: what it is, what the spot reads, what that does to the answer,
/// and the length (0–1) and sense of its bar.
struct Why {
    name: &'static str,
    reads: String,
    effect: String,
    bar: f64,
    up: bool,
}

fn reasons(title: &str, rows: &[Why]) -> Markup {
    html! {
        b.sec { (title) }
        table.why { tbody { @for r in rows {
            tr {
                td { (r.name) br; span.muted { (r.reads) } }
                td.e { (r.effect) i class=[(!r.up).then_some("down")] style=(format!("width:{:.0}%", r.bar.clamp(0.0, 1.0) * 100.0)) {} }
            }
        } } }
    }
}

/// The card for a point on the Malaysia map; `None` off the land the model covers.
pub fn malaysia(lon: f64, lat: f64) -> Option<Markup> {
    let m = peninsula::model();
    // The model has no cell at Nagos: the old survey speaks for it.
    if (lon - journey::NAGOS.0).hypot(lat - journey::NAGOS.1) < CELL / 2.0 {
        return Some(html! { h3 { "Sabah: check Nagos" } (journey::nagos()) });
    }
    let (fi, fj) = (((lon - LON0) / CELL).floor(), ((LAT1 - lat) / CELL).floor());
    if !(fi >= 0.0 && fj >= 0.0) {
        return None;
    }
    let k = m
        .cells
        .iter()
        .position(|c| c.i == fi as usize && c.j == fj as usize)?;
    let c = &m.cells[k];
    let rank = m.rank[k];
    let p = peninsula::km(c.lon, c.lat);
    let away = |lon: f64, lat: f64| {
        let q = peninsula::km(lon, lat);
        (p.0 - q.0).hypot(p.1 - q.1)
    };
    let near = m
        .sites
        .iter()
        .chain(&m.east_sites)
        .min_by(|a, b| away(a.lon, a.lat).total_cmp(&away(b.lon, b.lat)))?;
    let km = away(near.lon, near.lat);
    let region = if c.train {
        "Peninsular Malaysia"
    } else {
        "Sabah and Sarawak"
    };

    // Against the average ground the model trained on.
    let mut average = [0.0; peninsula::FEATURES.len()];
    let mut n = 0.0;
    for t in m.cells.iter().filter(|c| c.train) {
        n += 1.0;
        for (a, e) in average.iter_mut().zip(m.fit.effects(&t.x)) {
            *a += e;
        }
    }
    let d: Vec<f64> = m
        .fit
        .effects(&c.x)
        .iter()
        .zip(&average)
        .map(|(e, a)| e - a / n)
        .collect();
    let unit = [
        "Palaeozoic sediments",
        "Mesozoic granite",
        "Mesozoic sediments",
    ]
    .iter()
    .zip(&c.x[4..])
    .find(|(_, v)| **v > 0.5)
    .map_or("another rock", |(u, _)| *u);
    let mut parts = [
        ("Elevation", format!("{:.0} m high", c.x[0].exp()), d[0]),
        ("Slope", format!("{:.0}° steep", c.x[1]), d[1]),
        (
            "Relief",
            format!("{:.0} m of ups and downs", c.x[2].exp_m1()),
            d[2],
        ),
        (
            "Distance to granite",
            format!("{:.0} km away", c.x[3].exp_m1()),
            d[3],
        ),
        ("Rock", unit.to_string(), d[4] + d[5] + d[6]),
        (
            "Distance to the suture",
            if c.train {
                format!("{:.0} km away", c.x[7].exp_m1())
            } else {
                "not used in Borneo".to_string()
            },
            d[7],
        ),
        (
            "North–south grain",
            match c.x[8] {
                g if g > 0.15 => "ridges run north–south",
                g if g < -0.15 => "ridges run east–west",
                _ => "no clear direction",
            }
            .to_string(),
            d[8],
        ),
    ];
    parts.sort_by(|a, b| b.2.abs().total_cmp(&a.2.abs()));
    let top = parts[0].2.abs().max(1e-9);
    let rows: Vec<Why> = parts
        .into_iter()
        .map(|(name, reads, e)| Why {
            name,
            reads,
            effect: if e.abs() < 0.05 {
                "no difference".into()
            } else if e > 0.0 {
                format!("odds ×{:.1}", e.exp())
            } else {
                format!("odds ÷{:.1}", (-e).exp())
            },
            bar: e.abs() / top,
            up: e >= 0.0,
        })
        .collect();

    let action = if !m.inside[k] {
        "Do not use the map here: this ground is unlike any the model learned from. Map and sample it first.".to_string()
    } else if !c.train {
        "Not a target: the model learned the peninsula's gold, so ranks here only test it."
            .to_string()
    } else if km <= LISTED_KM {
        format!(
            "Gold is already listed here ({}). Find who holds the ground before any field work.",
            near.name
        )
    } else if rank <= 0.05 {
        "Worth a visit. Take soil samples on a grid across this 2.8 km cell and stream sediments from its creeks, and assay them for gold and arsenic.".to_string()
    } else if rank <= 0.20 {
        "Second choice. Go only after the best 5% of ground has been walked.".to_string()
    } else {
        format!(
            "Leave it. {:.0}% of the peninsula ranks higher.",
            rank * 100.0
        )
    };

    Some(html! {
        h3 { @if m.inside[k] { (peninsula::pct(rank).replacen('t', "T", 1)) " of " (region) } @else { "No rank here" } }
        p.where {
            (format!("{:.3}°N {:.3}°E", c.lat, c.lon))
            @if let Some(s) = states::at(c.lon, c.lat) { " · " (s) }
            (format!(" · {km:.0} km {} of {}", journey::bearing(peninsula::km(near.lon, near.lat), p), near.name))
        }
        @if m.inside[k] {
            (reasons("Why, against average peninsula ground", &rows))
            @if m.boot_sd[k].is_finite() {
                p.small.muted { (format!("This rank moves ±{:.0}% when the known sites are redrawn. Trust the map: low.", m.boot_sd[k] * 100.0)) }
            }
        }
        p.todo { b { "Do: " } (action) }
    })
}

/// The card for a point on the tenement; `None` off its grid.
pub fn tenement(p: &Project, q: &HashMap<String, String>, x: f64, y: f64) -> Option<Markup> {
    let (fi, fj) = (
        ((x - GRID.x0) / GRID.cell).floor(),
        ((y - GRID.y0) / GRID.cell).floor(),
    );
    if !(fi >= 0.0 && fj >= 0.0 && fi < GRID.nx as f64 && fj < GRID.ny as f64) {
        return None;
    }
    let c = fj as usize * GRID.nx + fi as usize;
    let s = discovery::Settings::from(q);
    let r = discovery::run(p, &s)?;
    let parts = prospectivity::contributions(&r.ev.layers, live::DRAWS, live::SEED, c);
    let mut rows: Vec<(usize, f64)> = parts.iter().copied().enumerate().collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    let top = rows.first().map_or(0.0, |r| r.1).max(1e-9);
    let rows: Vec<Why> = rows
        .into_iter()
        .map(|(l, v)| Why {
            name: LAYERS[l].1,
            reads: format!("reads {:.2} of 1", r.ev.layers[l].values[c]),
            effect: format!("+{v:.2}"),
            bar: v / top,
            up: true,
        })
        .collect();

    let pin = r.targets.iter().find(|t| (t.x - x).hypot(t.y - y) < 100.0);
    let p_top = r.map.p_top[c];

    // What the drilling found around the spot.
    let drilling = p.drilling();
    let near: Vec<_> = drilling
        .holes
        .iter()
        .filter(|h| (h.collar.x - x).hypot(h.collar.y - y) < 300.0)
        .collect();
    let best = near
        .iter()
        .flat_map(|h| {
            estimate::intercepts(&h.intervals, 0.5, 2.0, 2.0)
                .into_iter()
                .map(move |i| (h.id.as_str(), i))
        })
        .max_by(|a, b| (a.1.grade * a.1.length()).total_cmp(&(b.1.grade * b.1.length())));
    let drilled = discovery::tested(&discovery::collars(p), x, y);

    // How far to the deposit model, if one reaches this way.
    let model = p.model();
    let to_model = model
        .grades
        .iter()
        .enumerate()
        .filter(|(_, g)| g.is_some())
        .map(|(n, _)| {
            let (bx, by, _) = model.blocks.centre(n);
            (bx - x).hypot(by - y)
        })
        .fold(f64::INFINITY, f64::min);

    let reserve = s.nogo && p.district.as_ref().is_some_and(|d| d.in_reserve(x, y));
    let sample_here = r.next.iter().any(|n| (n.x - x).hypot(n.y - y) < 100.0);
    let action = if reserve {
        "Keep out: forest reserve. It scores zero while that box is ticked."
    } else if drilled {
        "Already drilled. Judge it on what the holes found, not on this map."
    } else if !r.ev.covered[c] {
        "Sample the soil first: none was taken within 250 m, so the map is guessing here."
    } else if p_top >= 0.5 {
        "A drill target no hole has tested. Plan a first hole here."
    } else if sample_here || p_top >= 0.1 {
        "Sample here: the map cannot yet say whether this is a target."
    } else {
        "Leave it. Better ground is elsewhere on the tenement."
    };
    let name = pin.map(|t| format!("T{}", t.rank));

    Some(html! {
        h3 { @if let Some(n) = &name { (n) " · " } (format!("{:.0}% chance of being in the best {:.0}%", p_top * 100.0, s.top_pct)) }
        p.where { (format!("{x:.0} E, {y:.0} N · {} · score {:.2}", crate::live::rock_at(p, x, y), r.map.mean[c])) }
        (reasons("Why: what each clue adds to the score", &rows))
        p.under {
            @if near.is_empty() { "Under here: no hole within 300 m." }
            @else {
                "Under here: " (near.len()) " holes within 300 m."
                @if let Some((id, i)) = &best { (format!(" Best: {:.0} m at {:.2} g/t in hole {id}.", i.length(), i.grade)) }
            }
        }
        p.todo { b { "Do: " } (action) }
        @if to_model <= DIVE_M {
            a.dive href=(format!("/exploration?at={x:.0},{y:.0}{}", name.map(|n| format!("&from={n}")).unwrap_or_default())) { "Go underground →" }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peninsula::{self, Cell};
    use mine_deck_engines::prospectivity::Target;

    /// The model has no cell at Nagos, so its card is the survey's, and only there.
    #[test]
    fn the_nagos_card_is_the_survey_not_the_model() {
        let h = malaysia(118.391, 4.345).expect("a card").into_string();
        for want in [
            "Sabah: check Nagos",
            "Trust: low",
            "1.18 g/t",
            "one of 10",
            "model did not pick it",
            "3% of Sabah's forest reserves",
            "no public tenement map",
            "href=\"/field-plan.csv?c=nagos\"",
            "href=\"/field-plan.gpx?c=nagos\"",
        ] {
            assert!(h.contains(want), "{want} not in {h}");
        }
        let inland = malaysia(118.3875, 4.3875)
            .expect("a model card")
            .into_string();
        assert!(!inland.contains("Sabah: check Nagos"), "{inland}");
    }

    fn card_of(pick: impl Fn(usize, &Cell) -> bool) -> String {
        let m = peninsula::model();
        let (_, c) = m
            .cells
            .iter()
            .enumerate()
            .find(|(k, c)| pick(*k, c))
            .expect("such a cell");
        malaysia(c.lon, c.lat).expect("a card").into_string()
    }

    fn far_from_sites(c: &Cell) -> bool {
        let p = peninsula::km(c.lon, c.lat);
        peninsula::model().sites.iter().all(|s| {
            let q = peninsula::km(s.lon, s.lat);
            (p.0 - q.0).hypot(p.1 - q.1) > 10.0
        })
    }

    #[test]
    fn the_best_spot_says_why_and_sends_you_to_sample_it() {
        let t = crate::journey::target();
        let h = malaysia(t.lon, t.lat).expect("a card").into_string();
        assert!(h.contains("<h3>Top 1% of Peninsular Malaysia"), "{h}");
        for why in [
            "Elevation",
            "Slope",
            "Relief",
            "Distance to granite",
            "Distance to the suture",
            "North–south grain",
            "Rock",
        ] {
            assert!(h.contains(why), "{why} in {h}");
        }
        assert!(h.contains("Worth a visit"), "{h}");
        assert!(h.contains(&format!("of {}", t.near)), "{h}");
        assert!(h.contains("· Pahang ·"), "{h}");
    }

    #[test]
    fn other_ground_gets_other_advice() {
        let m = peninsula::model();
        let s = m.sites.iter().find(|s| s.name == "Selinsing").unwrap();
        let at_site = malaysia(s.lon, s.lat).unwrap().into_string();
        assert!(at_site.contains("already listed here"), "{at_site}");

        let poor = card_of(|k, c| c.train && m.rank[k] > 0.6 && far_from_sites(c));
        assert!(poor.contains("Leave it"), "{poor}");

        let second =
            card_of(|k, c| c.train && m.rank[k] > 0.1 && m.rank[k] < 0.15 && far_from_sites(c));
        assert!(second.contains("Second choice"), "{second}");

        let borneo = card_of(|k, c| !c.train && m.inside[k]);
        assert!(borneo.contains("Not a target"), "{borneo}");
        assert!(borneo.contains("not used in Borneo"), "{borneo}");

        let unlike = card_of(|k, c| !c.train && !m.inside[k]);
        assert!(unlike.contains("Do not use the map here"), "{unlike}");
        assert!(
            !unlike.contains('×') && !unlike.contains('÷'),
            "no reasons off the map: {unlike}"
        );

        assert!(malaysia(101.0, 9.9).is_none(), "open sea");
        assert!(malaysia(f64::NAN, 4.0).is_none());
    }

    fn tenement_card(x: f64, y: f64, q: &[(&str, &str)]) -> String {
        let q = q
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        tenement(&Project::demo(), &q, x, y)
            .expect("a card")
            .into_string()
    }

    /// The sample's ranked targets, and whether a hole has tested each.
    fn targets() -> Vec<(Target, bool)> {
        let p = Project::demo();
        let r = crate::discovery::run(&p, &crate::discovery::Settings::from(&HashMap::new()))
            .expect("a map");
        let holes = crate::discovery::collars(&p);
        r.targets
            .into_iter()
            .map(|t| {
                let tested = crate::discovery::tested(&holes, t.x, t.y);
                (t, tested)
            })
            .collect()
    }

    #[test]
    fn a_drilled_target_shows_what_was_found_and_the_way_down() {
        // The sample's holes went to its first target.
        let (t, _) = targets()
            .into_iter()
            .find(|(_, tested)| *tested)
            .expect("a drilled target");
        let h = tenement_card(t.x, t.y, &[]);
        let name = format!("T{}", t.rank);
        assert!(h.contains(&name) && h.contains("Soil gold"), "{h}");
        assert!(h.contains("within 300 m") && h.contains("g/t"), "{h}");
        assert!(h.contains("Already drilled"), "{h}");
        let link = format!(
            "href=\"/exploration?at={:.0},{:.0}&amp;from={name}\"",
            t.x, t.y
        );
        assert!(h.contains(&link), "{link} in {h}");
    }

    #[test]
    fn an_untested_target_has_no_deposit_to_dive_into() {
        let (t, _) = targets()
            .into_iter()
            .find(|(t, tested)| !tested && t.p_top >= 0.5)
            .expect("an untested target");
        let h = tenement_card(t.x, t.y, &[]);
        assert!(
            h.contains(&format!("T{}", t.rank)) && h.contains("no hole within 300 m"),
            "{h}"
        );
        assert!(h.contains("Plan a first hole"), "{h}");
        assert!(!h.contains("/exploration?at="), "{h}");
    }

    #[test]
    fn the_forest_reserve_and_the_weights_are_honoured() {
        // The sample has no reserve, so use the first scored district that has one.
        let p = (1..)
            .map(|k| crate::sample::project(k).0)
            .find(|p| !p.district.as_ref().unwrap().reserve.is_empty())
            .expect("a district with a reserve");
        let reserve = &p.district.as_ref().unwrap().reserve;
        let n = reserve.len() as f64;
        let (x, y) = reserve
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
        let card = |q: &[(&str, &str)]| {
            let q = q
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            tenement(&p, &q, x, y).expect("a card").into_string()
        };
        assert!(card(&[]).contains("Keep out"));
        assert!(!card(&[("nogo", "off")]).contains("Keep out"));
        // The map closes the reserve: no score, so no target, inside it.
        let r = crate::discovery::run(&p, &crate::discovery::Settings::from(&HashMap::new()))
            .expect("a map");
        let g = crate::discovery::GRID;
        let c = ((y - g.y0) / g.cell) as usize * g.nx + ((x - g.x0) / g.cell) as usize;
        assert_eq!(r.map.mean[c], 0.0);
        let d = p.district.as_ref().unwrap();
        assert!(r.targets.iter().all(|t| !d.in_reserve(t.x, t.y)));
        // A clue weighted zero, with no doubt about it, adds nothing.
        let (t, _) = targets()[0].clone();
        let h = tenement_card(t.x, t.y, &[("w_soil", "0"), ("sd", "0")]);
        assert!(h.contains("+0.00"), "{h}");
        assert!(tenement(&Project::demo(), &HashMap::new(), -10.0, 100.0).is_none());
        assert!(tenement(&Project::demo(), &HashMap::new(), f64::NAN, 100.0).is_none());
    }

    #[test]
    fn quiet_ground_is_left_alone() {
        let h = tenement_card(3900.0, 2900.0, &[]);
        assert!(h.contains("Leave it") || h.contains("Sample"), "{h}");
        assert!(!h.contains("Plan a first hole"), "{h}");
    }
}
