//! `mine-deck-app`: the mine deck's four centres in the browser.
//!
//! Run `cargo run -p mine-deck-app --release` and open <http://127.0.0.1:7878>.
//! Every calculation runs in Rust on this machine; the browser only shows the
//! pages the server draws.

#![allow(missing_docs)]
#![allow(clippy::type_complexity, clippy::too_many_arguments)]

mod claims_page;
mod data;
mod deck;
mod demo;
mod discovery;
mod exploration;
mod home;
mod journey;
mod layout;
mod live;
mod peninsula;
mod processing;
mod project;
mod ree_page;
mod replay_page;
mod route_page;
mod scene;
mod store;
mod svg;

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};

use layout::Nav;
use project::{Planned, Project};
use store::{fmt_cell, num, Table};

type Shared = Arc<RwLock<Project>>;
type Q = Query<HashMap<String, String>>;

fn render(p: &Project, nav: Nav, title: &str, body: maud::Markup) -> Html<String> {
    Html(layout::page(nav, title, &p.name, p.demo, body).into_string())
}

async fn home(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Deck, "Lipis corridor", journey::page(&p))
}

/// One step of the journey on the spatial deck.
async fn step(State(s): State<Shared>, Path(n): Path<usize>) -> Response {
    let p = s.read().expect("lock");
    let steps = journey::steps(&p);
    match n {
        1 => Html(deck::page(&p, n).into_string()).into_response(),
        // shortcut: steps 2 to 5 open their old working page until each has its own scene (phase 2).
        2..=5 => Redirect::to(&deck::tray(&p, n, &steps[n - 1]).href).into_response(),
        _ => (
            StatusCode::NOT_FOUND,
            "There are five steps: /step/1 to /step/5.",
        )
            .into_response(),
    }
}

async fn engines(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Engines, "Engines", home::engines())
}

async fn discovery(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(
        &p,
        Nav::Discovery,
        "Discovery centre",
        discovery::page(&p, &q),
    )
}

async fn data_page(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Data, "Data centre", data::page(&p, &q))
}

async fn exploration(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(
        &p,
        Nav::Exploration,
        "Exploration centre",
        exploration::page(&p, &q),
    )
}

async fn claims(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    // Real public data: the demo banner does not apply.
    let body = claims_page::page();
    Html(layout::page(Nav::Engines, "Claim checks", &p.name, false, body).into_string())
}

async fn replay(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    // Real public data: the demo banner does not apply.
    let body = replay_page::page();
    Html(layout::page(Nav::Exploration, "Selinsing replay", &p.name, false, body).into_string())
}

async fn scene_json(State(s): State<Shared>, Query(q): Q) -> Response {
    let p = s.read().expect("lock");
    (
        [(header::CONTENT_TYPE, "application/json")],
        scene::exploration(&p, &q).to_string(),
    )
        .into_response()
}

async fn sx_json(State(s): State<Shared>, Query(q): Q) -> Response {
    let p = s.read().expect("lock");
    (
        [(header::CONTENT_TYPE, "application/json")],
        ree_page::sx_json(&p, &q).to_string(),
    )
        .into_response()
}

async fn sx_js() -> Response {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("sxsim.js"),
    )
        .into_response()
}

async fn scene_js() -> Response {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("scene3d.js"),
    )
        .into_response()
}

const FONTS: [(&str, &[u8]); 8] = [
    (
        "barlow-semi-condensed-400-latin.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-400-latin.woff2"),
    ),
    (
        "barlow-semi-condensed-400-latin-ext.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-400-latin-ext.woff2"),
    ),
    (
        "barlow-semi-condensed-600-latin.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-600-latin.woff2"),
    ),
    (
        "barlow-semi-condensed-600-latin-ext.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-600-latin-ext.woff2"),
    ),
    (
        "barlow-semi-condensed-700-latin.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-700-latin.woff2"),
    ),
    (
        "barlow-semi-condensed-700-latin-ext.woff2",
        include_bytes!("../fonts/barlow-semi-condensed-700-latin-ext.woff2"),
    ),
    (
        "barlow-condensed-700-latin.woff2",
        include_bytes!("../fonts/barlow-condensed-700-latin.woff2"),
    ),
    (
        "barlow-condensed-700-latin-ext.woff2",
        include_bytes!("../fonts/barlow-condensed-700-latin-ext.woff2"),
    ),
];

async fn font(Path(name): Path<String>) -> Response {
    match FONTS.iter().find(|(n, _)| *n == name) {
        Some((_, bytes)) => (
            [
                (header::CONTENT_TYPE, "font/woff2"),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            *bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

fn json(v: serde_json::Value) -> Response {
    ([(header::CONTENT_TYPE, "application/json")], v.to_string()).into_response()
}

fn js(src: &'static str) -> Response {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        src,
    )
        .into_response()
}

async fn peninsula_png(Query(q): Q) -> Response {
    let v = q.get("v").map_or("rank", String::as_str);
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        peninsula::png(v),
    )
        .into_response()
}

async fn discovery_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::discovery_json(&s.read().expect("lock"), &q))
}

async fn data_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::data_json(&s.read().expect("lock"), &q))
}

async fn gold_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::gold_json(&s.read().expect("lock"), &q))
}

async fn processing(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(
        &p,
        Nav::Processing,
        "Processing centre",
        processing::page(&p, &with_saved(&p, &q)),
    )
}

fn back_with(back: Option<&String>, fallback: String, key: &str, msg: &str) -> Redirect {
    let base = back
        .filter(|b| b.starts_with('/'))
        .cloned()
        .unwrap_or(fallback);
    let sep = if base.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{base}{sep}{key}={}", data::enc(msg)))
}

/// A Processing tab opens on the user's saved settings; once they edit the
/// form, the form wins.
fn with_saved(p: &Project, q: &HashMap<String, String>) -> HashMap<String, String> {
    if q.keys()
        .any(|k| !["tab", "msg", "err"].contains(&k.as_str()))
    {
        return q.clone();
    }
    let mut m = p.saved(q.get("tab").map_or("gold", String::as_str));
    m.extend(q.clone());
    m
}

async fn save_settings(
    State(s): State<Shared>,
    Form(f): Form<HashMap<String, String>>,
) -> Redirect {
    let mut p = s.write().expect("lock");
    let tab = f.get("tab").cloned().unwrap_or_else(|| "gold".into());
    let n = p.save_settings(&tab, &f);
    let back = format!("/processing?tab={}", data::enc(&tab));
    back_with(
        None,
        back,
        "msg",
        &format!(
            "Saved {n} settings for this page. The journey and this page now start from them."
        ),
    )
}

async fn data_op(State(s): State<Shared>, Form(f): Form<HashMap<String, String>>) -> Redirect {
    let mut p = s.write().expect("lock");
    let table = f.get("table").cloned().unwrap_or_default();
    let fallback = format!("/data?table={}", data::enc(&table));
    match data::apply(&mut p, &f) {
        Ok(m) => back_with(f.get("back"), fallback, "msg", &m),
        Err(e) => back_with(f.get("back"), fallback, "err", &e),
    }
}

async fn data_import(State(s): State<Shared>, mut mp: Multipart) -> Redirect {
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut file = String::new();
    while let Ok(Some(field)) = mp.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        let Ok(bytes) = field.bytes().await else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if name == "file" {
            file = text;
        } else {
            fields.insert(name, text);
        }
    }
    let text = if file.trim().is_empty() {
        fields.get("text").cloned().unwrap_or_default()
    } else {
        file
    };
    let name = fields.get("name").cloned().unwrap_or_default();
    let mode = fields
        .get("mode")
        .cloned()
        .unwrap_or_else(|| "replace".into());
    let mut p = s.write().expect("lock");
    match data::import(&mut p, &name, &mode, &text) {
        Ok(m) => Redirect::to(&format!(
            "/data?table={}&msg={}",
            data::enc(&name.trim().to_lowercase()),
            data::enc(&m)
        )),
        Err(e) => Redirect::to(&format!("/data?tab=import&err={}", data::enc(&e))),
    }
}

async fn data_reset(State(s): State<Shared>) -> Redirect {
    let mut p = s.write().expect("lock");
    *p = Project::demo();
    Redirect::to("/data?msg=Demo%20tenement%20reloaded.")
}

async fn export(State(s): State<Shared>, Path(name): Path<String>) -> Response {
    let p = s.read().expect("lock");
    let name = name.trim_end_matches(".csv");
    match p.table(name) {
        Some(t) => (
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{name}.csv\""),
                ),
            ],
            t.to_csv(),
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "no such table").into_response(),
    }
}

async fn plan_hole(State(s): State<Shared>, Form(f): Form<HashMap<String, String>>) -> Redirect {
    let g = |k: &str| f.get(k).and_then(|v| num(v));
    let mut p = s.write().expect("lock");
    if let (Some(x), Some(y), Some(az), Some(dip), Some(len)) =
        (g("x"), g("y"), g("az"), g("dip"), g("len"))
    {
        let id = f
            .get("pid")
            .cloned()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| format!("PLAN-{}", p.planned.len() + 1));
        let h = Planned {
            id: id.clone(),
            x,
            y,
            azimuth: az,
            dip,
            length: len,
        };
        if p.table("planned_holes").is_none() {
            p.tables.push(Table::new(
                "planned_holes",
                "Holes planned in the Exploration centre",
                &["hole_id", "x", "y", "azimuth", "dip", "length"],
            ));
        }
        if let Some(t) = p.table_mut("planned_holes") {
            t.push(vec![
                id.clone(),
                fmt_cell(x.round()),
                fmt_cell(y.round()),
                fmt_cell(az),
                fmt_cell(dip),
                fmt_cell(len),
            ]);
        }
        p.planned.push(h);
        p.log.record(
            "planned_holes",
            "plan hole",
            format!("{id} at {x:.0} E, {y:.0} N, {az:.0}/{dip:.0}, {len:.0} m"),
            1,
        );
        p.touch();
    }
    let n = p.planned.len() + 1;
    let mut q: Vec<String> = f
        .iter()
        .filter(|(k, _)| k.as_str() != "pid")
        .map(|(k, v)| format!("{}={}", data::enc(k), data::enc(v)))
        .collect();
    q.push(format!("pid=PLAN-{n}"));
    q.sort();
    Redirect::to(&format!("/exploration?{}", q.join("&")))
}

#[tokio::main]
async fn main() {
    let state: Shared = Arc::new(RwLock::new(Project::demo()));
    let app = Router::new()
        .route("/", get(home))
        .route("/step/{n}", get(step))
        .route(
            "/scene/corridor.json",
            get(|| async { json(deck::corridor()) }),
        )
        .route(
            "/assets/deck.js",
            get(|| async { js(include_str!("deck.js")) }),
        )
        .route("/assets/fonts/{name}", get(font))
        .route("/engines", get(engines))
        .route("/engines/claims", get(claims))
        .route("/discovery", get(discovery))
        .route("/data", get(data_page))
        .route("/data/op", post(data_op))
        .route("/data/import", post(data_import))
        .route("/data/reset", post(data_reset))
        .route("/data/export/{name}", get(export))
        .route("/exploration", get(exploration))
        .route("/exploration/plan", post(plan_hole))
        .route("/exploration/replay", get(replay))
        .route("/exploration/scene.json", get(scene_json))
        .route("/assets/scene3d.js", get(scene_js))
        .route("/processing/sx.json", get(sx_json))
        .route("/assets/sxsim.js", get(sx_js))
        .route("/processing", get(processing))
        .route("/settings", post(save_settings))
        .route("/discovery/scene.json", get(discovery_json))
        .route("/discovery/peninsula.png", get(peninsula_png))
        .route("/data/scene.json", get(data_json))
        .route("/processing/gold.json", get(gold_json))
        .route(
            "/assets/discover3d.js",
            get(|| async { js(include_str!("discover3d.js")) }),
        )
        .route(
            "/assets/data3d.js",
            get(|| async { js(include_str!("data3d.js")) }),
        )
        .route(
            "/assets/stage.js",
            get(|| async { js(include_str!("stage.js")) }),
        )
        .route(
            "/assets/goldsim.js",
            get(|| async { js(include_str!("goldsim.js")) }),
        )
        .with_state(state);
    let host = std::env::var("MINE_DECK_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("MINE_DECK_PORT").unwrap_or_else(|_| "7878".into());
    let addr = format!("{host}:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Could not listen on {addr}: {e}. Set MINE_DECK_PORT to another port.");
            std::process::exit(1);
        }
    };
    println!("Mine Deck is running. Open http://{addr} in your browser. Press Ctrl+C to stop.");
    let _ = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[tokio::test]
    async fn steps_one_to_five_exist_and_no_others() {
        let s: Shared = Arc::new(RwLock::new(Project::demo()));
        let ok = step(State(s.clone()), Path(1)).await;
        assert_eq!(ok.status(), StatusCode::OK);
        for n in 2..=5 {
            assert!(step(State(s.clone()), Path(n))
                .await
                .status()
                .is_redirection());
        }
        for n in [0, 6, 9] {
            assert_eq!(
                step(State(s.clone()), Path(n)).await.status(),
                StatusCode::NOT_FOUND
            );
        }
    }

    #[tokio::test]
    async fn every_font_the_deck_asks_for_is_served() {
        let css = include_str!("deck.css");
        let urls: Vec<&str> = css
            .split("url(\"/assets/fonts/")
            .skip(1)
            .map(|r| &r[..r.find('"').expect("closing quote")])
            .collect();
        assert_eq!(urls.len(), FONTS.len(), "deck.css names every font once");
        for name in urls {
            let r = font(Path(name.to_string())).await;
            assert_eq!(r.status(), StatusCode::OK, "{name}");
            assert_eq!(r.headers()[header::CONTENT_TYPE], "font/woff2");
        }
        let miss = font(Path("../main.rs".to_string())).await;
        assert_eq!(miss.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn saved_settings_replace_per_page_and_seed_the_form() {
        let mut p = Project::demo();
        p.save_settings(
            "route",
            &q(&[("tab", "route"), ("price", "1500"), ("nocn", "on")]),
        );
        p.save_settings("gold", &q(&[("tab", "gold"), ("price", "2000")]));
        // Saved again with the no-cyanide box unticked: the old tick must go.
        p.save_settings("route", &q(&[("tab", "route"), ("price", "1600")]));
        let r = p.saved("route");
        assert_eq!(r.get("price").map(String::as_str), Some("1600"));
        assert!(!r.contains_key("nocn") && !r.contains_key("tab"), "{r:?}");
        assert_eq!(
            p.saved("gold").get("price").map(String::as_str),
            Some("2000")
        );
        assert!(p.is_yours("settings"));
        // A tab opens on the saved settings; editing the form overrides them.
        let open = with_saved(&p, &q(&[("tab", "route")]));
        assert_eq!(open.get("price").map(String::as_str), Some("1600"));
        let edit = with_saved(&p, &q(&[("tab", "route"), ("price", "3000")]));
        assert_eq!(edit.get("price").map(String::as_str), Some("3000"));
        // A box saved ticked, then unticked while editing, stays unticked.
        p.save_settings("route", &q(&[("price", "1600"), ("nocn", "on")]));
        assert!(!with_saved(&p, &q(&[("tab", "route"), ("price", "1600")])).contains_key("nocn"));
        assert!(processing::page(&p, &open)
            .into_string()
            .contains("Save as my settings"));
    }

    #[test]
    fn every_centre_renders_on_the_demo_tenement() {
        let p = Project::demo();
        let empty = HashMap::new();
        assert!(journey::page(&p).into_string().contains("Where to test"));
        assert!(home::engines()
            .into_string()
            .contains("Engine reference checks"));
        assert!(discovery::page(&p, &empty)
            .into_string()
            .contains("Ranked targets"));
        for tab in ["tables", "quality", "log", "import"] {
            assert!(data::page(&p, &q(&[("tab", tab)]))
                .into_string()
                .contains("Data centre"));
        }
        let ex = exploration::page(&p, &empty).into_string();
        assert!(ex.contains("Significant intercepts"), "{ex}");
        let rp = replay_page::page().into_string();
        assert!(
            rp.contains("Batch by batch") && rp.contains("Pass mark") && !rp.contains("US$-"),
            "{rp}"
        );
        let cl = claims_page::page().into_string();
        assert!(cl.contains("Pass mark") && cl.contains("Met"), "{cl}");
        let pr = processing::page(&p, &empty).into_string();
        assert!(pr.contains("Flowsheet"), "{pr}");
        let ok = exploration::page(&p, &q(&[("est", "ok")])).into_string();
        assert!(ok.contains("Directional variograms") && ok.contains("Cross-validation"));
        let rt = processing::page(&p, &q(&[("tab", "route")])).into_string();
        assert!(rt.contains("4 of 4") && rt.contains("Holds in"), "{rt}");
        let re = processing::page(&p, &q(&[("tab", "ree")])).into_string();
        assert!(re.contains("McCabe"), "{re}");
        assert!(re.contains("With organic loading") && re.contains("What has to be true"));
        assert!(ok.contains("By search pass"));
        let dl = processing::page(
            &p,
            &q(&[
                ("tab", "route"),
                ("diag", "on"),
                ("dl_direct", "30"),
                ("dl_sulph", "60"),
            ]),
        )
        .into_string();
        assert!(
            dl.contains("Ceiling") && dl.contains("diagnostic leach ceiling"),
            "{dl}"
        );
    }

    #[test]
    fn the_demo_plane_and_kriging_beat_idw_on_held_out_holes() {
        let p = Project::demo();
        let m = p.model_with(project::Method::Kriging);
        // Shear A strikes from (500, 250) to (3300, 2800) and dips 60°.
        let strike = 2800f64.atan2(2550.0).to_degrees();
        let v = m.variogram;
        let daz = (v.azimuth - strike).rem_euclid(180.0);
        assert!(daz.min(180.0 - daz) < 3.0, "{v:?}");
        assert!((v.dip - 60.0).abs() < 3.0, "{v:?}");
        let (ok, iw) = (m.xval_ok.unwrap(), m.xval_idw.unwrap());
        assert!(
            ok.rmse < iw.rmse && ok.correlation > iw.correlation,
            "{ok:?} {iw:?}"
        );
        assert!((ok.slope - 1.0).abs() < 0.3, "{ok:?}");
    }

    #[test]
    fn the_rare_earth_tab_works_from_the_auger_data() {
        let p = Project::demo();
        let h = ree_page::holes(&p).expect("demo auger table");
        assert!(h.len() > 50);
        let page = processing::page(&p, &q(&[("tab", "ree")])).into_string();
        assert!(
            page.contains("The clay blanket") && page.contains("Cascade, stage by stage"),
            "{page}"
        );
        let hand = processing::page(&p, &q(&[("tab", "ree"), ("feed", "hand")])).into_string();
        assert!(!hand.contains("The clay blanket"));
    }

    #[test]
    fn measured_distribution_ratios_replace_the_ladder() {
        let mut p = Project::demo();
        let mut t = store::Table::new(ree_page::D_TABLE, "test", &["element", "d"]);
        t.push(vec!["Pr".into(), "0.80".into()]);
        t.push(vec!["Nd".into(), "1.36".into()]);
        p.tables.push(t);
        let page = processing::page(&p, &q(&[("tab", "ree")])).into_string();
        assert!(
            page.contains("1.700") && page.contains("2 of 15 measured"),
            "{page}"
        );
    }

    #[test]
    fn kriging_and_idw_estimate_the_same_blocks() {
        let p = Project::demo();
        let ok = p.model_with(project::Method::Kriging);
        let idw = p.model_with(project::Method::Idw);
        let n_ok = ok.grades.iter().flatten().count();
        assert_eq!(n_ok, idw.grades.iter().flatten().count());
        assert!(ok.variance.iter().flatten().all(|v| *v >= 0.0));
        assert!(ok.variogram.range > 0.0);
        // Two passes leave no block to inverse distance.
        let [idw_kept, first, second] = ok.pass_counts();
        assert_eq!(idw_kept, 0, "{first} {second}");
        assert!(first > 0 && second > 0, "{first} {second}");
    }

    #[test]
    fn latitude_and_longitude_project_to_pahang_grid() {
        let mut p = Project::demo();
        let mut t = store::Table::new("sites", "test", &["site", "lat", "lon"]);
        t.rows
            .push(vec!["PROJ".into(), "3.8".into(), "102.3".into()]);
        t.rows.push(vec!["bad".into(), "x".into(), "102.3".into()]);
        p.tables.push(t);
        let r = data::apply(
            &mut p,
            &q(&[
                ("table", "sites"),
                ("op", "pahang_grid"),
                ("lat", "lat"),
                ("lon", "lon"),
            ]),
        );
        assert!(r.is_ok(), "{r:?}");
        let t = p.table("sites").unwrap();
        assert_eq!(t.rows[0][3], "-14954.632");
        assert_eq!(t.rows[0][4], "9871.196");
        assert_eq!(t.rows[1][3], "");
    }

    #[test]
    fn the_demo_finds_the_undrilled_shoot_on_shear_b() {
        let p = Project::demo();
        let r = discovery::run(&p, &discovery::Settings::from(&HashMap::new())).unwrap();
        let collars = discovery::collars(&p);
        let on_b = r
            .targets
            .iter()
            .filter(|t| !discovery::tested(&collars, t.x, t.y))
            .any(|t| demo::SHEAR_B.trace_distance(t.x, t.y) < 200.0);
        assert!(on_b, "{:?}", r.targets);
    }

    #[test]
    fn a_data_change_reaches_the_estimate() {
        let mut p = Project::demo();
        let before = p.model().composites.len();
        let r = data::apply(
            &mut p,
            &q(&[
                ("table", "assays"),
                ("op", "delete_rows"),
                ("fcol", "hole_id"),
                ("fop", "="),
                ("fval", "MDD001"),
            ]),
        );
        assert!(r.is_ok(), "{r:?}");
        assert!(p.model().composites.len() < before);
        assert_eq!(p.log.verify(), Ok(()));
    }

    #[test]
    fn the_processing_balance_closes_on_the_estimate() {
        let p = Project::demo();
        let o = processing::run(&p, &processing::Settings::from(&HashMap::new())).unwrap();
        let b = o.balance;
        let out = b.gravity.gold_g + b.leach_gold.gold_g + b.tailings.gold_g;
        assert!((out - b.feed.gold_g).abs() < 1e-6 * b.feed.gold_g);
        assert_eq!(o.npvs.len(), exploration::REALISATIONS as usize);
    }

    #[test]
    fn the_3d_scene_and_the_live_plant_have_their_data() {
        let p = Project::demo();
        let empty = HashMap::new();
        let sc = scene::exploration(&p, &empty);
        let holes = sc["holes"].as_array().unwrap();
        assert_eq!(holes.len(), p.drilling().holes.len());
        assert!(holes
            .iter()
            .all(|h| h["trace"].as_array().unwrap().len() >= 2));
        let n = sc["blocks"]["idx"].as_array().unwrap().len();
        assert!(n > 100);
        for k in ["grade", "year", "shell", "stage", "pass", "ore"] {
            assert_eq!(sc["blocks"][k].as_array().unwrap().len(), n, "{k}");
        }
        let years = sc["pit"]["years"].as_array().unwrap();
        assert!(!years.is_empty());
        assert!(years.iter().map(|y| y["oz"].as_f64().unwrap()).sum::<f64>() > 0.0);
        // A higher price can only make the pit bigger.
        let rich = scene::exploration(&p, &q(&[("price", "4800")]));
        let moved = |v: &serde_json::Value| -> f64 {
            v["pit"]["years"]
                .as_array()
                .unwrap()
                .iter()
                .map(|y| y["moved"].as_f64().unwrap())
                .sum()
        };
        assert!(moved(&rich) >= moved(&sc));

        let sx = ree_page::sx_json(&p, &empty);
        let ne = sx["elements"].as_array().unwrap().len();
        assert_eq!(sx["d0"].as_array().unwrap().len(), ne);
        let st = &sx["steady"];
        for k in ["light_recovery", "heavy_recovery"] {
            let v = st[k].as_f64().unwrap();
            assert!(v > 0.5 && v <= 1.0, "{k} {v}");
        }

        let ex = exploration::page(&p, &empty).into_string();
        assert!(ex.contains("data-view=\"explore\"") && ex.contains("/assets/scene3d.js"));
        assert!(ex.contains("/assets/stage.js"));
        let re = processing::page(&p, &q(&[("tab", "ree")])).into_string();
        assert!(re.contains("data-view=\"sx\"") && re.contains("/assets/sxsim.js"));
    }

    #[test]
    fn the_discovery_data_and_gold_scenes_have_their_data() {
        let p = Project::demo();
        let empty = HashMap::new();
        // Discovery: re-ranking the engine's own draws gives its own map.
        let d = live::discovery_json(&p, &empty);
        let layers = d["layers"].as_array().unwrap();
        let n = d["terrain"].as_array().unwrap().len();
        let top = (n as f64 * d["top_share"].as_f64().unwrap()).ceil() as usize;
        let vals: Vec<Vec<f64>> = layers
            .iter()
            .map(|l| {
                l["values"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap())
                    .collect()
            })
            .collect();
        let mut count = vec![0u32; n];
        let mut used = 0;
        for w in d["draws"].as_array().unwrap() {
            let w: Vec<f64> = w
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect();
            let tot: f64 = w.iter().sum();
            if tot <= 0.0 {
                continue;
            }
            used += 1;
            let score: Vec<f64> = (0..n)
                .map(|c| vals.iter().zip(&w).map(|(v, w)| v[c] * w).sum::<f64>() / tot)
                .collect();
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
            for &c in &order[..top] {
                count[c] += 1;
            }
        }
        let p_top = d["map"]["p_top"].as_array().unwrap();
        for c in 0..n {
            let want = p_top[c].as_f64().unwrap();
            assert!(
                (f64::from(count[c]) / f64::from(used) - want).abs() < 1e-3,
                "cell {c}"
            );
        }
        assert!(!d["targets"].as_array().unwrap().is_empty());

        // Data: every assay sits in a batch, and the planted problems fail.
        let s = live::data_json(&p, &empty);
        let batches = s["batches"].as_array().unwrap();
        let names: Vec<&str> = batches
            .iter()
            .map(|b| b["name"].as_str().unwrap())
            .collect();
        assert!(s["assays"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| names.contains(&a[2].as_str().unwrap())));
        let failed: Vec<&str> = batches
            .iter()
            .filter(|b| b["verdict"] == "fail")
            .map(|b| b["name"].as_str().unwrap())
            .collect();
        assert!(
            failed.contains(&"B023") && failed.contains(&"B052"),
            "{failed:?}"
        );

        // Gold: the CIL steady state balances and sits near the assumption.
        let g = live::gold_json(&p, &empty);
        let st = &g["steady"];
        let total = st["recovery"].as_f64().unwrap()
            + st["solid_loss"].as_f64().unwrap()
            + st["soluble_loss"].as_f64().unwrap();
        assert!((total - 1.0).abs() < 1e-9);
        assert!(st["recovery"].as_f64().unwrap() > 0.7);

        assert!(discovery::page(&p, &empty)
            .into_string()
            .contains("data-view=\"discover\""));
        assert!(data::page(&p, &empty)
            .into_string()
            .contains("data-view=\"data\""));
        assert!(processing::page(&p, &empty)
            .into_string()
            .contains("data-view=\"gold\""));
    }
}
