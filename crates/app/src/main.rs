//! `mine-deck-app`: the mine deck's four centres in the browser.
//!
//! Run `cargo run -p mine-deck-app --release` and open <http://127.0.0.1:7878>.
//! Every calculation runs in Rust on this machine; the browser only shows the
//! pages the server draws.

#![allow(missing_docs)]
#![allow(clippy::type_complexity, clippy::too_many_arguments)]

mod angled;
mod assure_pages;
mod choose_page;
mod claims_page;
mod data;
mod deck;
mod demo;
#[cfg(test)]
mod demo_script;
mod density_proof;
mod desk_proof;
mod discovery;
mod exploration;
mod field;
mod fleet_page;
mod holes;
mod home;
mod infill;
mod journey;
mod layout;
mod live;
mod mine;
mod minerals_page;
mod mwd_page;
mod open_ground;
mod ops_page;
mod overview;
mod pack;
mod peninsula;
mod permits;
mod place;
mod processing;
mod project;
mod project_file;
mod ree_page;
mod ree_score;
mod replay_page;
mod route_page;
mod rules;
mod sample;
mod scene;
mod scout;
mod soil_signal;
mod space;
mod spot;
mod states;
mod store;
mod streams;
mod svg;
mod sx_proof_page;
mod testwork;
mod testwork_proof;
mod vein;
mod zoned_proof;

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};

use layout::Nav;
use project::{Desk, Project};
use store::{fmt_cell, num, Table};

type Shared = Arc<RwLock<Desk>>;
type Q = Query<HashMap<String, String>>;

fn render(p: &Project, nav: Nav, title: &str, body: maud::Markup) -> Html<String> {
    Html(layout::page(nav, title, &p.name, p.demo, body).into_string())
}

/// A screen that shows one real place holds public data only: no demo name or banner.
fn on_place(p: &Project, nav: Nav, title: &str, real: bool, body: maud::Markup) -> Html<String> {
    let name = if real { "Public data" } else { &p.name };
    Html(layout::page(nav, title, name, p.demo && !real, body).into_string())
}

async fn home(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    // The one-spot front page holds public data only: no demo name or banner there.
    let front = place::front(&p);
    let name = if front { "Public data" } else { &p.name };
    let demo = p.demo && !front;
    Html(layout::page(Nav::Deck, "Deck", name, demo, journey::page(&p, &q)).into_string())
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
    // Published references only: no demo name or banner.
    on_place(&p, Nav::Engines, "Engines", true, home::engines())
}

async fn discovery(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    let body = discovery::page(&p, &q);
    // The screen says where its numbers come from, so no banner.
    let name = if discovery::on_tenement(&q) {
        &p.name
    } else {
        "Public data"
    };
    Html(layout::page(Nav::Discovery, "Discovery centre", name, false, body).into_string())
}

async fn pack_page(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Deck, "Decision pack", pack::page(&p, &q))
}

async fn data_page(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Data, "Data centre", data::page(&p, &q))
}

async fn exploration(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    // The screen's own source chip says whose data it is: no banner.
    let body = place::exploration(&p, &q);
    let name = if place::proof(&q) {
        "Public data"
    } else {
        &p.name
    };
    Html(layout::page(Nav::Exploration, "Exploration centre", name, false, body).into_string())
}

async fn classes(State(s): State<Shared>, Query(mut q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    q.insert("tab".into(), "class".into());
    let body = choose_page::classes_page(&p, &with_saved(&p, &q));
    render(&p, Nav::Exploration, "Resource classes", body)
}

async fn method_choice(State(s): State<Shared>, Query(mut q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    q.insert("tab".into(), "method".into());
    let body = choose_page::method_page(&p, &with_saved(&p, &q));
    render(&p, Nav::Exploration, "Method", body)
}

async fn claims(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    on_place(&p, Nav::Engines, "Claim checks", true, claims_page::page())
}

async fn district_proof() -> Html<String> {
    // Simulated licences, not public data and not the company's: no banner.
    let page = layout::page(
        Nav::Engines,
        "Sample district",
        "How we know",
        false,
        sample::page(),
    );
    Html(page.into_string())
}

async fn soil_signal_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Soil anomalies",
        "How we know",
        false,
        soil_signal::page(),
    );
    Html(page.into_string())
}

async fn infill_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "The next five holes",
        "How we know",
        false,
        infill::page(),
    );
    Html(page.into_string())
}

async fn density_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Density",
        "How we know",
        false,
        density_proof::page(),
    );
    Html(page.into_string())
}

async fn zoned_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Zones",
        "How we know",
        false,
        zoned_proof::page(),
    );
    Html(page.into_string())
}

async fn desk_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Desk study",
        "How we know",
        false,
        desk_proof::page(),
    );
    Html(page.into_string())
}

async fn testwork_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Lab tests",
        "How we know",
        false,
        testwork_proof::page(),
    );
    Html(page.into_string())
}

async fn angled_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Infill holes across the vein",
        "How we know",
        false,
        angled::page(),
    );
    Html(page.into_string())
}

async fn vein_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "The vein domain",
        "How we know",
        false,
        vein::page(),
    );
    Html(page.into_string())
}

async fn scout_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Scout drilling",
        "How we know",
        false,
        scout::page(),
    );
    Html(page.into_string())
}

async fn streams_proof() -> Html<String> {
    // Simulated licences: no banner, as for H8.
    let page = layout::page(
        Nav::Engines,
        "Stream catchments",
        "How we know",
        false,
        streams::page(),
    );
    Html(page.into_string())
}

async fn ree_score_proof() -> Html<String> {
    let page = layout::page(
        Nav::Engines,
        "Rare-earth score",
        "How we know",
        false,
        ree_score::page(),
    );
    Html(page.into_string())
}

async fn sx_proof(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    on_place(
        &p,
        Nav::Engines,
        "SX batteries",
        true,
        sx_proof_page::page(),
    )
}

async fn replay(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    on_place(
        &p,
        Nav::Exploration,
        "Selinsing replay",
        true,
        replay_page::page(),
    )
}

async fn operations(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    let body = place::operations(&p, &q);
    on_place(&p, Nav::Operations, "Operations", place::proof(&q), body)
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

const FONTS: [(&str, &[u8]); 11] = [
    (
        "InterVariable.woff2",
        include_bytes!("../fonts/InterVariable.woff2"),
    ),
    (
        "JetBrainsMono-Regular.woff2",
        include_bytes!("../fonts/JetBrainsMono-Regular.woff2"),
    ),
    (
        "JetBrainsMono-SemiBold.woff2",
        include_bytes!("../fonts/JetBrainsMono-SemiBold.woff2"),
    ),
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

async fn peninsula_json() -> Response {
    static MAP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    (
        [(header::CONTENT_TYPE, "application/json")],
        MAP.get_or_init(|| peninsula::json().to_string()).as_str(),
    )
        .into_response()
}

async fn discovery_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::discovery_json(&s.read().expect("lock"), &q))
}

/// The card for a spot clicked on a Discovery map.
async fn discovery_spot(State(s): State<Shared>, Query(q): Q) -> Response {
    let at = |k: &str| q.get(k).and_then(|v| store::num(v));
    let card = match (at("lon"), at("lat"), at("x"), at("y")) {
        (Some(lon), Some(lat), ..) => spot::malaysia(lon, lat),
        (.., Some(x), Some(y)) => spot::tenement(&s.read().expect("lock"), &q, x, y),
        _ => None,
    };
    match card {
        Some(c) => Html(c.into_string()).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn data_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::data_json(&s.read().expect("lock"), &q))
}

async fn gold_json(State(s): State<Shared>, Query(q): Q) -> Response {
    json(live::gold_json(&s.read().expect("lock"), &q))
}

async fn processing(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    let q = with_saved(&p, &q);
    let body = place::processing(&p, &q);
    // The route tab reads the four mines' public descriptions, not the project.
    let real = place::proof(&q) || q.get("tab").is_some_and(|t| t == "route");
    on_place(&p, Nav::Processing, "Processing centre", real, body)
}

fn back_with(back: Option<&String>, fallback: String, key: &str, msg: &str) -> Redirect {
    let base = back.filter(|b| local(b)).cloned().unwrap_or(fallback);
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
    let back = match tab.as_str() {
        "class" => "/exploration/classes".into(),
        "method" => "/exploration/method".into(),
        rules::PAGE => "/data?tab=rules".into(),
        _ => format!("/processing?tab={}", data::enc(&tab)),
    };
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
    let mut file = Vec::new();
    let too_large = || {
        Redirect::to(&format!(
            "/data?tab=import&err={}",
            data::enc(&format!(
                "The file is too large or did not arrive whole. Files up to {} MB import.",
                MAX_UPLOAD / (1024 * 1024)
            ))
        ))
    };
    loop {
        let field = match mp.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => return too_large(),
        };
        let name = field.name().unwrap_or("").to_string();
        let Ok(bytes) = field.bytes().await else {
            return too_large();
        };
        if name == "file" {
            file = bytes.to_vec();
        } else {
            fields.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    let (text, sent) = if String::from_utf8_lossy(&file).trim().is_empty() {
        let t = fields.get("text").cloned().unwrap_or_default();
        let h = store::sha256_hex(t.as_bytes());
        (t, h)
    } else {
        (
            String::from_utf8_lossy(&file).into_owned(),
            store::sha256_hex(&file),
        )
    };
    let name = fields.get("name").cloned().unwrap_or_default();
    let mode = fields
        .get("mode")
        .cloned()
        .unwrap_or_else(|| "replace".into());
    let mut d = s.write().expect("lock");
    match data::import_file(d.company_mut(), &name, &mode, &text, sent) {
        Ok(m) => Redirect::to(&format!(
            "/data?table={}&msg={}",
            data::enc(&name.trim().to_lowercase()),
            data::enc(&m)
        )),
        Err(e) => Redirect::to(&format!("/data?tab=import&err={}", data::enc(&e))),
    }
}

async fn data_reset(State(s): State<Shared>) -> Redirect {
    *s.write().expect("lock").company_mut() = Project::company();
    Redirect::to("/data?msg=New%20company%20started.")
}

/// A path on this site. `//host` and `/\host` are other sites to a browser.
fn local(to: &str) -> bool {
    to.starts_with('/') && !to.starts_with("//") && !to.starts_with("/\\")
}

/// Where a form may send the browser: a local path, or the front page.
fn on_site(to: Option<&String>) -> String {
    to.filter(|t| local(t))
        .cloned()
        .unwrap_or_else(|| "/".into())
}

/// Open the sample district, then go back to the page that asked.
async fn to_sample(State(s): State<Shared>, Form(f): Form<HashMap<String, String>>) -> Redirect {
    s.write().expect("lock").on_sample = true;
    Redirect::to(&on_site(f.get("to")))
}

/// Close the sample and open the company's project again.
async fn to_company(State(s): State<Shared>, Form(f): Form<HashMap<String, String>>) -> Redirect {
    s.write().expect("lock").on_sample = false;
    Redirect::to(&on_site(f.get("to")))
}

async fn project_save(State(s): State<Shared>) -> Response {
    // The company's work, even while the sample is on screen.
    let body = project_file::save(&s.read().expect("lock").company);
    (
        [
            (header::CONTENT_TYPE, "application/octet-stream"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"project.minedeck\"",
            ),
        ],
        body,
    )
        .into_response()
}

/// Largest file Import and Open accept, bytes (axum stops at 2 MB by default).
const MAX_UPLOAD: usize = 200 * 1024 * 1024;

async fn project_open(State(s): State<Shared>, mut mp: Multipart) -> Redirect {
    let text = match mp.next_field().await {
        Ok(Some(f)) => f.text().await.ok(),
        _ => None,
    };
    let opened = text
        .ok_or_else(|| "The file could not be read (200 MB at most).".to_string())
        .and_then(|t| project_file::open(&t));
    match opened {
        Ok((p, same_model)) => {
            let mut msg = format!("Opened {}.", p.name);
            if !same_model {
                msg.push_str(" Its block model was saved by a different version of the engines and has been estimated again: check the numbers before relying on them.");
            }
            *s.write().expect("lock").company_mut() = p;
            Redirect::to(&format!("/data?msg={}", data::enc(&msg)))
        }
        Err(e) => Redirect::to(&format!("/data?tab=import&err={}", data::enc(&e))),
    }
}

async fn fleet(State(s): State<Shared>, Query(q): Q) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Discovery, "Field plan", fleet_page::page(&p, &q))
}

async fn mwd(State(s): State<Shared>) -> Html<String> {
    let p = s.read().expect("lock");
    render(&p, Nav::Discovery, "A rig hole streams", mwd_page::page(&p))
}

async fn fleet_csv(State(s): State<Shared>, Query(q): Q) -> Response {
    fleet_file(&s.read().expect("lock"), &q, "csv")
}

async fn fleet_gpx(State(s): State<Shared>, Query(q): Q) -> Response {
    fleet_file(&s.read().expect("lock"), &q, "gpx")
}

fn fleet_file(p: &Project, q: &HashMap<String, String>, kind: &str) -> Response {
    match fleet_page::file(p, q, kind) {
        Ok((name, ct, body)) => download(name, ct, body),
        Err(why) => (StatusCode::FORBIDDEN, why).into_response(),
    }
}

async fn field_csv(State(s): State<Shared>, Query(q): Q) -> Response {
    field_file(&s.read().expect("lock"), &q, "csv")
}

async fn field_gpx(State(s): State<Shared>, Query(q): Q) -> Response {
    field_file(&s.read().expect("lock"), &q, "gpx")
}

fn download(name: String, ct: &str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, ct.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
        ],
        body,
    )
        .into_response()
}

fn field_file(p: &Project, q: &HashMap<String, String>, kind: &str) -> Response {
    match field::file(p, q.get("c").map_or("gold", String::as_str), kind) {
        Some((name, ct, body)) => download(name, ct, body),
        None => (StatusCode::NOT_FOUND, "no target for a field plan").into_response(),
    }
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
    let len = g("len").filter(|l| (1.0..=project::MAX_HOLE_M).contains(l));
    if let (Some(x), Some(y), Some(az), Some(dip), Some(len)) =
        (g("x"), g("y"), g("az"), g("dip"), len)
    {
        let id = f
            .get("pid")
            .cloned()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| format!("PLAN-{}", p.planned().len() + 1));
        if p.table("planned_holes").is_none() {
            p.tables.push(Table::new(
                "planned_holes",
                "Holes planned in the Exploration centre",
                &["hole_id", "x", "y", "azimuth", "dip", "length"],
            ));
        }
        if let Some(t) = p.table_mut("planned_holes") {
            // By column name: the user may have changed this table's columns.
            let mut row = vec![String::new(); t.columns.len()];
            for (col, v) in [
                ("hole_id", id.clone()),
                ("x", fmt_cell(x.round())),
                ("y", fmt_cell(y.round())),
                ("azimuth", fmt_cell(az)),
                ("dip", fmt_cell(dip)),
                ("length", fmt_cell(len)),
            ] {
                if let Some(k) = t.col(col) {
                    row[k] = v;
                }
            }
            t.push(row);
        }
        p.record(
            "planned_holes",
            "plan hole",
            format!("{id} at {x:.0} E, {y:.0} N, {az:.0}/{dip:.0}, {len:.0} m"),
            1,
        );
        p.touch();
    }
    let n = p.planned().len() + 1;
    let mut q: Vec<String> = f
        .iter()
        .filter(|(k, _)| k.as_str() != "pid")
        .map(|(k, v)| format!("{}={}", data::enc(k), data::enc(v)))
        .collect();
    q.push(format!("pid=PLAN-{n}"));
    q.sort();
    Redirect::to(&format!("/exploration?{}", q.join("&")))
}

/// Every page and asset, on one shared project.
fn app(state: Shared) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/step/{n}", get(step))
        .route(
            "/scene/country.json",
            get(|| async {
                static C: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                let body = C.get_or_init(|| deck::country().to_string()).as_str();
                ([(header::CONTENT_TYPE, "application/json")], body).into_response()
            }),
        )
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
        .route("/field-plan.csv", get(field_csv))
        .route("/field-plan.gpx", get(field_gpx))
        .route("/engines/claims", get(claims))
        .route("/engines/sx", get(sx_proof))
        .route("/engines/district", get(district_proof))
        .route("/engines/ree-score", get(ree_score_proof))
        .route("/engines/soil-signal", get(soil_signal_proof))
        .route("/engines/stream-catchments", get(streams_proof))
        .route("/engines/scout", get(scout_proof))
        .route("/engines/infill", get(infill_proof))
        .route("/engines/vein", get(vein_proof))
        .route("/engines/angled-holes", get(angled_proof))
        .route("/engines/test-work", get(testwork_proof))
        .route("/engines/desk-study", get(desk_proof))
        .route("/engines/density", get(density_proof))
        .route("/engines/zoned", get(zoned_proof))
        .route("/discovery", get(discovery))
        .route("/discovery/fleet", get(fleet))
        .route("/discovery/spot", get(discovery_spot))
        .route("/discovery/mwd", get(mwd))
        .route("/discovery/fleet.csv", get(fleet_csv))
        .route("/discovery/fleet.gpx", get(fleet_gpx))
        .route("/operations", get(operations))
        .route("/pack", get(pack_page))
        .route("/data", get(data_page))
        .route("/data/op", post(data_op))
        .route(
            "/data/import",
            post(data_import).layer(DefaultBodyLimit::max(MAX_UPLOAD)),
        )
        .route("/data/reset", post(data_reset))
        .route("/sample", post(to_sample))
        .route("/company", post(to_company))
        .route("/project/save", get(project_save))
        .route(
            "/project/open",
            post(project_open).layer(DefaultBodyLimit::max(MAX_UPLOAD)),
        )
        .route("/data/export/{name}", get(export))
        .route("/exploration", get(exploration))
        .route("/exploration/plan", post(plan_hole))
        .route("/exploration/replay", get(replay))
        .route("/exploration/classes", get(classes))
        .route("/exploration/method", get(method_choice))
        .route("/exploration/scene.json", get(scene_json))
        .route(
            "/exploration/ground.png",
            get(|| async { ([(header::CONTENT_TYPE, "image/png")], holes::PICTURE) }),
        )
        .route(
            "/exploration/holes.json",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    holes::json().to_string(),
                )
            }),
        )
        .route("/processing/sx.json", get(sx_json))
        .route("/assets/sxsim.js", get(sx_js))
        .route("/processing", get(processing))
        .route("/settings", post(save_settings))
        .route("/discovery/scene.json", get(discovery_json))
        .route("/discovery/peninsula.json", get(peninsula_json))
        .route(
            "/assets/space.js",
            get(|| async { js(include_str!("space.js")) }),
        )
        .route("/data/scene.json", get(data_json))
        .route("/processing/gold.json", get(gold_json))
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
        .merge(assure_pages::routes())
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let app = app(Arc::new(RwLock::new(Desk::default())));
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
        let s: Shared = Arc::new(RwLock::new(Desk {
            on_sample: true,
            ..Desk::default()
        }));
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
        let css = [include_str!("deck.css"), layout::CSS].concat();
        let urls: Vec<&str> = css
            .split("url(\"/assets/fonts/")
            .skip(1)
            .map(|r| &r[..r.find('"').expect("closing quote")])
            .collect();
        assert_eq!(
            urls.len(),
            FONTS.len(),
            "the stylesheets name every font once"
        );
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

    fn desk(sample: bool) -> Shared {
        Arc::new(RwLock::new(Desk {
            on_sample: sample,
            ..Desk::default()
        }))
    }

    async fn import_form(name: &str, file: &[u8]) -> Multipart {
        use axum::extract::FromRequest;
        let mut body = format!("--X\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\n{name}\r\n--X\r\nContent-Disposition: form-data; name=\"file\"; filename=\"f.csv\"\r\n\r\n").into_bytes();
        body.extend_from_slice(file);
        body.extend_from_slice(b"\r\n--X--\r\n");
        let req = axum::http::Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=X")
            .body(axum::body::Body::from(body))
            .unwrap();
        Multipart::from_request(req, &()).await.unwrap()
    }

    #[tokio::test]
    async fn import_logs_the_hash_of_the_file_as_sent_and_names_a_file_too_large() {
        let s = desk(false);
        // Excel's Latin-1 degree sign is not UTF-8.
        let raw = b"id,dip\nA,60\xb0\n";
        let _ = data_import(State(s.clone()), import_form("collars_x", raw).await).await;
        let got = s
            .read()
            .unwrap()
            .company
            .log
            .last("collars_x")
            .unwrap()
            .file_sha256
            .clone();
        assert_eq!(got, Some(store::sha256_hex(raw)));
        // Over axum's default limit, as the real limit would be.
        let big = vec![b'a'; 3 * 1024 * 1024];
        let r = data_import(State(s.clone()), import_form("big", &big).await).await;
        let to = r.into_response().headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .to_string();
        assert!(to.contains("too%20large"), "{to}");
    }

    #[tokio::test]
    async fn save_writes_the_company_even_while_the_sample_is_open() {
        let s = desk(true);
        let r = project_save(State(s.clone())).await;
        let body = axum::body::to_bytes(r.into_body(), usize::MAX)
            .await
            .unwrap();
        let (p, _) = project_file::open(std::str::from_utf8(&body).unwrap()).unwrap();
        let company = &s.read().unwrap().company;
        assert_eq!(p.tables.len(), company.tables.len(), "the sample was saved");
        assert!(p.table("assays").is_none());
    }

    #[tokio::test]
    async fn a_new_company_sees_no_demo_and_no_selinsing_by_default() {
        let s = desk(false);
        let centres = [
            (
                "exploration",
                exploration(State(s.clone()), Query(q(&[]))).await.0,
            ),
            (
                "processing",
                processing(State(s.clone()), Query(q(&[]))).await.0,
            ),
            (
                "operations",
                operations(State(s.clone()), Query(q(&[]))).await.0,
            ),
        ];
        for (name, h) in &centres {
            assert!(!h.contains("<b>Sample district.</b>"), "{name}: banner");
            assert!(
                !h.contains("Selinsing gold mine"),
                "{name}: Selinsing by default"
            );
            assert!(h.contains("Not yet"), "{name}: says what is missing");
            assert!(
                h.contains(&format!("/{name}?proof=selinsing")),
                "{name}: How we know"
            );
            assert!(
                h.contains("action=\"/sample\""),
                "{name}: the sample is one click away"
            );
        }
        let others = [
            ("deck", home(State(s.clone()), Query(q(&[]))).await.0),
            (
                "tenement",
                discovery(State(s.clone()), Query(q(&[("place", "tenement")])))
                    .await
                    .0,
            ),
        ];
        for (name, h) in &others {
            assert!(!h.contains("<b>Sample district.</b>"), "{name}: banner");
            assert!(!h.contains("Demo tenement"), "{name}: demo name");
        }
    }

    #[tokio::test]
    async fn selinsing_opens_only_as_proof() {
        let s = desk(true);
        let proof = q(&[("proof", "selinsing")]);
        let pages = [
            (
                "Buffalo Reef",
                exploration(State(s.clone()), Query(proof.clone())).await.0,
            ),
            (
                "Table 22.3",
                processing(State(s.clone()), Query(proof.clone())).await.0,
            ),
            (
                "9,902 oz",
                operations(State(s.clone()), Query(proof.clone())).await.0,
            ),
        ];
        for (words, h) in &pages {
            assert!(h.contains(words), "{words}");
            assert!(
                h.contains("Public data") && !h.contains("<b>Sample district.</b>"),
                "{words}"
            );
        }
    }

    #[test]
    fn form_redirects_stay_on_the_site() {
        let to = |r: Redirect| r.into_response().headers()[header::LOCATION].clone();
        let back = "//elsewhere.example/x".to_string();
        assert_eq!(
            to(back_with(Some(&back), "/data".into(), "msg", "ok")),
            "/data?msg=ok"
        );
        let back = "/processing?tab=ree".to_string();
        let r = back_with(Some(&back), "/data".into(), "msg", "ok");
        assert_eq!(to(r), "/processing?tab=ree&msg=ok");
    }

    #[tokio::test]
    async fn the_sample_is_one_click_away_and_back() {
        let s = desk(false);
        let to = |r: Redirect| r.into_response().headers()[header::LOCATION].clone();
        let r = to_sample(State(s.clone()), Form(q(&[("to", "/processing")]))).await;
        assert_eq!(to(r), "/processing");
        assert!(s.read().unwrap().on_sample);
        let h = processing(State(s.clone()), Query(q(&[]))).await.0;
        assert!(h.contains("<b>Sample district.</b>") && h.contains("action=\"/company\""));
        let r = to_company(State(s.clone()), Form(q(&[("to", "//elsewhere.example")]))).await;
        assert_eq!(to(r), "/", "no redirect off the site");
        assert!(!s.read().unwrap().on_sample);
    }

    #[tokio::test]
    async fn a_new_company_clears_only_the_company() {
        let s = desk(false);
        s.write().unwrap().company.name = "Old".into();
        let _ = data_reset(State(s.clone())).await;
        let d = s.read().unwrap();
        assert!(d.company.tables.is_empty() && d.company.name != "Old");
        assert!(d.sample.demo && !d.sample.tables.is_empty());
    }

    /// Pages that hold public data only must not call it the demo tenement.
    #[tokio::test]
    async fn pages_on_public_data_carry_no_demo_label() {
        let s = desk(true);
        let pages = [
            ("replay", replay(State(s.clone())).await.0),
            ("claims", claims(State(s.clone())).await.0),
            ("sx", sx_proof(State(s.clone())).await.0),
            ("engines", engines(State(s.clone())).await.0),
            (
                "route",
                processing(State(s.clone()), Query(q(&[("tab", "route")])))
                    .await
                    .0,
            ),
        ];
        for (name, h) in &pages {
            assert!(!h.contains("<b>Sample district.</b>"), "{name}: banner");
            assert!(
                !h.contains("class=\"proj\">Demo tenement"),
                "{name}: header"
            );
            assert!(h.contains("Public data"), "{name}");
        }
    }

    #[tokio::test]
    async fn planned_hole_rows_follow_the_tables_columns() {
        let s = desk(false);
        s.write()
            .unwrap()
            .tables
            .push(Table::new("planned_holes", "", &["note", "y", "hole_id"]));
        let f = q(&[
            ("x", "1"),
            ("y", "2"),
            ("az", "90"),
            ("dip", "-60"),
            ("len", "100"),
        ]);
        let _ = plan_hole(State(s.clone()), Form(f)).await;
        let p = s.read().unwrap();
        assert_eq!(
            p.table("planned_holes").unwrap().rows,
            vec![vec!["".to_string(), "2".into(), "PLAN-1".into()]]
        );
    }

    #[tokio::test]
    async fn a_planned_hole_deleted_from_its_table_leaves_the_3d_view() {
        let s = desk(true);
        for id in ["PLAN-A", "PLAN-B"] {
            let f = q(&[
                ("x", "1000"),
                ("y", "1500"),
                ("az", "90"),
                ("dip", "-60"),
                ("len", "200"),
                ("pid", id),
            ]);
            let _ = plan_hole(State(s.clone()), Form(f)).await;
        }
        let ids = |s: &Shared| -> Vec<String> {
            let d = s.read().unwrap();
            scene::exploration(&d, &HashMap::new())["planned"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| h["id"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(ids(&s), ["PLAN-A", "PLAN-B"]);
        {
            let mut d = s.write().unwrap();
            let t = d.table_mut("planned_holes").unwrap();
            t.rows.retain(|r| r[0] != "PLAN-A");
        }
        assert_eq!(ids(&s), ["PLAN-B"]);
    }

    #[tokio::test]
    async fn a_planned_hole_longer_than_any_real_hole_is_refused() {
        let s = desk(false);
        for len in ["1e9", "-10"] {
            let f = q(&[
                ("x", "1"),
                ("y", "2"),
                ("az", "90"),
                ("dip", "-60"),
                ("len", len),
            ]);
            let _ = plan_hole(State(s.clone()), Form(f)).await;
        }
        assert!(s.read().unwrap().planned().is_empty());
    }

    #[test]
    fn every_centre_renders_on_the_demo_tenement() {
        let p = Project::demo();
        let empty = HashMap::new();
        assert!(journey::page(&p, &q(&[("practice", "1")]))
            .into_string()
            .contains("Where to test"));
        assert!(home::engines()
            .into_string()
            .contains("Engine reference checks"));
        let map = discovery::page(&p, &empty).into_string();
        assert!(map.contains("data-view=\"malaysia\"") && map.contains("Real public data"));
        assert!(discovery::page(&p, &q(&[("place", "tenement")]))
            .into_string()
            .contains("Ranked targets"));
        for tab in ["tables", "quality", "log", "import"] {
            assert!(data::page(&p, &q(&[("tab", tab)]))
                .into_string()
                .contains("Data centre"));
        }
        let ex = exploration::page(&p, &empty).into_string();
        assert!(ex.contains("Significant intercepts"), "{ex}");
        assert!(ex.contains("Resource classes") && ex.contains("/exploration/method"));
        let cl = choose_page::classes_page(&p, &empty).into_string();
        assert!(
            cl.contains("Measured") && cl.contains("Competent Person"),
            "{cl}"
        );
        let me = choose_page::method_page(&p, &empty).into_string();
        assert!(
            me.contains("Consistency ratio") && me.contains("is out"),
            "{me}"
        );
        // Judgements that go round in a circle give no ranking.
        let bad = q(&[("j0", "9"), ("j3", "9"), ("j1", "1/9")]);
        let me = choose_page::method_page(&p, &bad).into_string();
        assert!(
            me.contains("contradict") && !me.contains("Ranks first"),
            "{me}"
        );
        let rp = replay_page::page().into_string();
        assert!(
            rp.contains("Batch by batch") && rp.contains("Pass mark") && !rp.contains("US$-"),
            "{rp}"
        );
        let cl = claims_page::page().into_string();
        assert!(cl.contains("Pass mark") && cl.contains("Met"), "{cl}");
        let sx = sx_proof_page::page().into_string();
        assert!(
            sx.contains("Missed") && sx.contains("SX-5") && sx.contains("×4.62"),
            "{sx}"
        );
        assert!(home::engines().into_string().contains("/engines/sx"));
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
    fn the_sample_plane_follows_the_drilled_shear() {
        let p = Project::demo();
        let m = p.model_with(project::Method::Kriging);
        // The holes cut the shear nearest the first target: the plane is that shear's.
        let d = p.district.as_ref().expect("the sample's district");
        let (tx, ty) = sample::first_target(&p).expect("a first target");
        let shear = sample::nearest_shear(d, tx, ty);
        let v = m.variogram;
        let daz = (v.azimuth - shear.strike()).rem_euclid(180.0);
        assert!(daz.min(180.0 - daz) < 3.0, "{v:?}");
        assert!((v.dip - shear.dip_deg).abs() < 3.0, "{v:?} vs {shear:?}");
    }

    /// The across-plane range comes from down-hole pairs; in a 22.5° cone
    /// there were none, the range took the full range and kriging lost.
    #[test]
    fn the_sample_kriging_beats_idw_on_held_out_holes() {
        let m = Project::demo().model_with(project::Method::Kriging);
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
                ("fval", "SD001"),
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
        for k in ["grade", "pass"] {
            assert_eq!(sc["blocks"][k].as_array().unwrap().len(), n, "{k}");
        }

        let sx = ree_page::sx_json(&p, &empty);
        let ne = sx["elements"].as_array().unwrap().len();
        assert_eq!(sx["d0"].as_array().unwrap().len(), ne);
        let st = &sx["steady"];
        for k in ["light_recovery", "heavy_recovery"] {
            let v = st[k].as_f64().unwrap();
            assert!(v > 0.5 && v <= 1.0, "{k} {v}");
        }

        let ex = exploration::page(&p, &empty).into_string();
        assert!(ex.contains("data-view=\"deposit\"") && ex.contains("/assets/space.js"));
        let re = processing::page(&p, &q(&[("tab", "ree")])).into_string();
        assert!(re.contains("data-view=\"sx\"") && re.contains("/assets/sxsim.js"));
    }

    #[test]
    fn a_new_company_tenement_scene_draws_no_sample_ground() {
        let p = Project::company();
        let d = live::discovery_json(&p, &HashMap::new());
        assert_eq!(d["shears"].as_array().map(Vec::len), Some(0), "shears");
        assert_eq!(d["nogo"].as_array().map(Vec::len), Some(0), "reserve");
        let flat = |k: &str| {
            let v = d[k].as_array().unwrap();
            v.iter().all(|x| x == &v[0])
        };
        assert!(flat("terrain") && flat("rock"), "terrain and rocks");
        assert!(d["targets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["rock"] == "Unmapped"));
        let card = spot::tenement(&p, &HashMap::new(), 300.0, 2700.0)
            .expect("a card")
            .into_string();
        assert!(
            !card.contains("Keep out") && card.contains("Unmapped"),
            "{card}"
        );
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
        let mut count = vec![0.0; n];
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
            // Cells tied at the cut share the places left.
            let cut = {
                let mut s = score.clone();
                s.sort_by(|a, b| b.total_cmp(a));
                s[top - 1]
            };
            let above = score.iter().filter(|&&v| v > cut).count();
            let tied = score.iter().filter(|&&v| v == cut).count();
            for c in 0..n {
                if score[c] > cut {
                    count[c] += 1.0;
                } else if score[c] == cut {
                    count[c] += (top - above) as f64 / tied as f64;
                }
            }
        }
        let p_top = d["map"]["p_top"].as_array().unwrap();
        for c in 0..n {
            let want = p_top[c].as_f64().unwrap();
            assert!((count[c] / f64::from(used) - want).abs() < 1e-3, "cell {c}");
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

        assert!(discovery::page(&p, &q(&[("place", "tenement")]))
            .into_string()
            .contains("data-view=\"tenement\""));
        assert!(data::page(&p, &empty)
            .into_string()
            .contains("data-view=\"data\""));
        assert!(processing::page(&p, &empty)
            .into_string()
            .contains("data-view=\"gold\""));
    }
}
