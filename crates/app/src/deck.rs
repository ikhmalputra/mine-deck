//! The spatial deck: one full-screen scene, the five-step journey as a row of
//! core trays, and the current step's answer card over the ground.

use maud::{html, Markup, PreEscaped, DOCTYPE};
use serde_json::{json, Value};

use crate::journey::{self, Step};
use crate::peninsula;
use crate::project::Project;

/// Step 1's ground: a box round step 1's target and its nearest listed site,
/// which dev now picks from all of Malaysia. Longitude and latitude.
fn area() -> ((f64, f64), (f64, f64), String) {
    let t = journey::target();
    let m = peninsula::model();
    let n = m
        .sites
        .iter()
        .chain(&m.east_sites)
        .find(|s| s.name == t.near)
        .expect("the target's nearest site is listed");
    let pad = 0.1;
    (
        (t.lon.min(n.lon) - pad, t.lon.max(n.lon) + pad),
        (t.lat.min(n.lat) - pad, t.lat.max(n.lat) + pad),
        format!("Near {}", t.near),
    )
}

/// How a tray on the rail stands.
pub struct Tray {
    /// `answered`, `waiting` (for the client's own data) or `preview` (on demo data).
    pub state: &'static str,
    pub note: String,
    pub href: String,
}

/// Steps that have their own scene on the deck; the rest open their working page.
const ON_DECK: [usize; 1] = [1];

pub fn tray(p: &Project, i: usize, s: &Step) -> Tray {
    let basis = journey::basis(p, s.inputs);
    let (state, note) = match basis {
        "public data" | "your data" => ("answered", format!("Answered from {basis}")),
        _ if i == 2 => ("waiting", "Waiting for your samples".to_string()),
        _ => ("preview", "Preview on demo data".to_string()),
    };
    let href = if ON_DECK.contains(&i) {
        format!("/step/{i}")
    } else {
        s.working.to_string()
    };
    Tray { state, note, href }
}

/// Core segments filled in the current tray, out of [`SEGMENTS`].
pub const SEGMENTS: usize = 9;
pub fn fill(level: &str) -> usize {
    match level {
        "good" => SEGMENTS,
        "fair" => SEGMENTS * 2 / 3,
        _ => SEGMENTS / 3,
    }
}

pub fn page(p: &Project, n: usize) -> Markup {
    let steps = journey::steps(p);
    let s = &steps[n - 1];
    let trays: Vec<Tray> = steps
        .iter()
        .enumerate()
        .map(|(i, s)| tray(p, i + 1, s))
        .collect();
    let next = steps.get(n).map(|ns| (n + 1, ns.title, &trays[n].href));
    let t = journey::target();
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (s.title) " · " (area().2) " · Mine Deck" }
                style { (PreEscaped(include_str!("deck.css"))) }
            }
            body data-step=(n) {
                div #scene .view role="img" tabindex="0"
                    aria-label={ "3-D view of the ground " (area().2.to_lowercase()) ", coloured by the chance of gold" }
                    aria-describedby="scene-desc" {
                    canvas {}
                    div.hud {}
                }
                p #scene-desc .vh {
                    "Ground from 3.8° to 4.65° north and 101.25° to 102.25° east, about 110 by 95 km. "
                    "Brighter rust means the model ranks the ground higher for gold; grey means it is unsure. "
                    "The test cell is at " (format!("{:.3}°N {:.3}°E", t.lat, t.lon)) ", "
                    (format!("{:.0}", t.near_km)) " km " (t.bearing) " of " (t.near) ". "
                    "Known gold sites are marked as rings."
                }
                header.title {
                    h1 { "Mine Deck" }
                    p { (area().2) }
                    @if p.demo { span.tag { "Demo data: steps 2 to 5 run on an invented tenement" } }
                }
                div.lens role="group" aria-label="Colour the ground by" {
                    button type="button" data-lens="chance" aria-pressed="true" { "Chance of gold" }
                    button type="button" data-lens="sure" aria-pressed="false" { "How sure" }
                }
                section.card aria-labelledby="card-h" {
                    header {
                        b.num { (n) }
                        h2 #card-h { (s.title) }
                        span.basis { (journey::basis(p, s.inputs)) }
                    }
                    dl {
                        dt { "Answer" }
                        dd.ans { (s.answer) }
                        dt { "Confidence" }
                        dd.conf { b { (s.confidence.level) } " " (s.confidence.reason) }
                        dt { "Next" }
                        dd { (s.next) }
                    }
                    footer {
                        @if let Some((k, title, href)) = next {
                            a.go href=(href) { "Step " (k) ": " (title) }
                        }
                        a.how href=(s.working) { "How we know" }
                    }
                }
                nav.rail aria-label="The five steps" {
                    ol {
                        @for (i, (st, tr)) in steps.iter().zip(&trays).enumerate() {
                            @let cur = i + 1 == n;
                            li class={ "tray " (tr.state) @if cur { " cur" } } {
                                a href=(tr.href) aria-current=[cur.then_some("step")] {
                                    span.top { b.num { (i + 1) } span { (st.title) } }
                                    em { (tr.note) }
                                    span.slot aria-hidden="true" {
                                        @for k in 0..SEGMENTS {
                                            i class=[(cur && k < fill(st.confidence.level)).then_some("on")] {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                aside.legend aria-label="Legend" {
                    h2 #legend-h { "Chance of gold" }
                    div.ramp {}
                    div.ends { span #legend-lo { "Bottom half" } span #legend-hi { "Best 1%" } }
                    p.unsure { i {} "Greyed where refits move the rank 20 points or more" }
                }
                div.cam role="group" aria-label="Camera" {
                    button type="button" data-cam="in" aria-label="Zoom in" { "+" }
                    button type="button" data-cam="out" aria-label="Zoom out" { "−" }
                    button type="button" data-cam="fit" { "Fit this step" }
                }
                div #live .vh aria-live="polite" {}
                script src="/assets/stage.js" {}
                script src="/assets/deck.js" {}
            }
        }
    }
}

/// Step 1's ground: the box round the target and its surroundings from the
/// Malaysia model, in metres east and north (see `peninsula::km`).
pub fn corridor() -> Value {
    let m = peninsula::model();
    let (lon, lat, _) = area();
    let (lon0, lon1) = (lon.0 - 0.2, lon.1 + 0.2);
    let (lat0, lat1) = (lat.0 - 0.2, lat.1 + 0.2);
    let c = peninsula::CELL;
    let i0 = ((lon0 - peninsula::LON0) / c).floor() as usize;
    let i1 = ((lon1 - peninsula::LON0) / c).ceil() as usize;
    // Rows run south to north, so j counts down from the southern edge.
    let j_s = ((peninsula::LAT1 - lat0) / c).ceil() as usize;
    let j_n = ((peninsula::LAT1 - lat1) / c).floor() as usize;
    let (nx, ny) = (i1 - i0, j_s - j_n);
    let mut at = std::collections::HashMap::new();
    for (k, cell) in m.cells.iter().enumerate() {
        at.insert((cell.i, cell.j), k);
    }
    let (mut rank, mut elev, mut sd) = (vec![], vec![], vec![]);
    for gy in 0..ny {
        for gx in 0..nx {
            match at.get(&(i0 + gx, j_s - 1 - gy)) {
                Some(&k) => {
                    rank.push(json!(m.rank[k]));
                    elev.push(json!(m.cells[k].x[0].exp().round()));
                    sd.push(if m.boot_sd[k].is_finite() {
                        json!(m.boot_sd[k])
                    } else {
                        Value::Null
                    });
                }
                None => {
                    rank.push(Value::Null);
                    elev.push(json!(0.0));
                    sd.push(Value::Null);
                }
            }
        }
    }
    let xy = |lon: f64, lat: f64| {
        let (x, y) = peninsula::km(lon, lat);
        (x * 1000.0, y * 1000.0)
    };
    let west = peninsula::LON0 + i0 as f64 * c;
    let south = peninsula::LAT1 - j_s as f64 * c;
    let (x0, y0) = xy(west, south);
    let (x1, y1) = xy(west + nx as f64 * c, south + ny as f64 * c);
    let inside = |lon: f64, lat: f64| {
        lon > west && lon < west + nx as f64 * c && lat > south && lat < south + ny as f64 * c
    };
    let sites: Vec<Value> = m
        .sites
        .iter()
        .chain(&m.east_sites)
        .filter(|s| inside(s.lon, s.lat))
        .map(|s| {
            let (x, y) = xy(s.lon, s.lat);
            json!({ "name": s.name, "status": s.status, "x": x, "y": y })
        })
        .collect();
    let t = journey::target();
    let (tx, ty) = xy(t.lon, t.lat);
    let (cx0, cy0) = xy(lon.0, lat.0);
    let (cx1, cy1) = xy(lon.1, lat.1);
    json!({
        "grid": { "x0": x0, "y0": y0, "dx": (x1 - x0) / nx as f64, "dy": (y1 - y0) / ny as f64, "nx": nx, "ny": ny },
        "rank": rank, "elev": elev, "sd": sd, "sites": sites,
        "corridor": [cx0, cy0, cx1, cy1],
        "target": { "x": tx, "y": ty, "lon": t.lon, "lat": t.lat, "rank": t.rank, "near": t.near, "near_km": t.near_km,
                    "half": c * 111.32 * 4.0f64.to_radians().cos() * 500.0 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journey;

    #[test]
    fn step_one_shows_the_answer_its_confidence_and_every_tray() {
        let p = Project::demo();
        let s = journey::steps(&p);
        let h = page(&p, 1).into_string();
        assert!(h.contains(&s[0].answer), "answer missing");
        assert!(
            h.contains(&s[0].confidence.reason),
            "confidence reason missing"
        );
        assert!(h.contains(&s[0].next), "next action missing");
        for st in &s {
            assert!(h.contains(st.title), "tray {} missing", st.title);
        }
        assert!(h.contains("Demo data"), "demo label missing");
        // The scene is one canvas a screen reader can name, with a text equivalent.
        assert!(h.contains(r#"role="img""#) && h.contains("aria-describedby"));
        assert!(h.contains(r#"aria-current="step""#));
        assert!(h.contains("/assets/deck.js"));
    }

    #[test]
    fn trays_say_what_they_wait_for() {
        let mut p = Project::demo();
        let s = journey::steps(&p);
        let t: Vec<_> = s
            .iter()
            .enumerate()
            .map(|(i, s)| tray(&p, i + 1, s))
            .collect();
        assert_eq!(t[0].state, "answered");
        assert_eq!(t[0].href, "/step/1");
        assert_eq!(t[1].state, "waiting");
        assert!(t[1].note.contains("samples"), "{}", t[1].note);
        assert!(t[2..].iter().all(|t| t.state == "preview"));
        // Steps without their own view yet open the working page.
        assert_eq!(t[1].href, s[1].working);
        // Load real holes and step 3 is answered from your data.
        for name in ["collars", "surveys", "assays"] {
            let csv = p.table(name).unwrap().to_csv();
            crate::data::import(&mut p, name, "replace", &csv).unwrap();
        }
        let s = journey::steps(&p);
        assert_eq!(tray(&p, 3, &s[2]).state, "answered");
    }

    #[test]
    fn the_tray_fills_with_confidence() {
        assert!(fill("low") < fill("fair") && fill("fair") < fill("good"));
        assert_eq!(fill("good"), SEGMENTS);
        assert!(fill("low") > 0);
    }

    #[test]
    fn the_corridor_scene_holds_the_target_and_ranked_ground() {
        let v = corridor();
        let g = &v["grid"];
        let (nx, ny) = (g["nx"].as_u64().unwrap(), g["ny"].as_u64().unwrap());
        assert!(nx > 10 && ny > 10);
        let rank = v["rank"].as_array().unwrap();
        let elev = v["elev"].as_array().unwrap();
        let sd = v["sd"].as_array().unwrap();
        assert_eq!(rank.len() as u64, nx * ny);
        assert_eq!(elev.len(), rank.len());
        assert_eq!(sd.len(), rank.len());
        // Land cells carry a rank in [0, 1]; sea is null.
        assert!(rank
            .iter()
            .filter_map(Value::as_f64)
            .all(|r| (0.0..=1.0).contains(&r)));
        assert!(rank.iter().filter(|r| r.is_null()).count() < rank.len());
        // The test cell is the journey's own target, inside the grid.
        let t = journey::target();
        let (tx, ty) = (
            v["target"]["x"].as_f64().unwrap(),
            v["target"]["y"].as_f64().unwrap(),
        );
        let f = |k: &str| g[k].as_f64().unwrap();
        assert!(tx > f("x0") && tx < f("x0") + nx as f64 * f("dx"));
        assert!(ty > f("y0") && ty < f("y0") + ny as f64 * f("dy"));
        assert!((v["target"]["lat"].as_f64().unwrap() - t.lat).abs() < 1e-9);
        assert!(v["sites"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["name"] == t.near.as_str()));
    }
}
