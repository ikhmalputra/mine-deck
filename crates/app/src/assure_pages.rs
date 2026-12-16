//! E28–E31 as four questions: is the royalty right, where did this lot come
//! from, is the land coming back, and is anyone mining illegally? Each page
//! reads your table if you have loaded one, and says so when it has not.

use std::collections::{BTreeSet, HashMap};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use maud::{html, Markup, PreEscaped};
use mine_deck_engines::{closure, imagery, lots, royalty_audit, watch};

use crate::layout::{self, badge, foot, panel, Nav};
use crate::project::Project;
use crate::Shared;

type Q = Query<HashMap<String, String>>;

/// The sites E30 follows and E31 watches.
const CLOSURE_SITES: [(&str, &str); 2] = [
    ("bukit_goh", "Bukit Goh, Kuantan (bauxite area)"),
    ("raub", "Bukit Koman, Raub"),
];
const WATCH_SITES: [(&str, &str); 2] = [
    ("kechau", "Sungai Kechau, Lipis"),
    ("sungai_yu", "Sungai Yu, Lipis"),
];

macro_rules! pictures {
    ($($name:literal),+) => {
        [$(($name, include_bytes!(concat!("../data/imagery/", $name, ".png")) as &[u8])),+]
    };
}

const PICTURES: [(&str, &[u8]); 8] = pictures!(
    "bukit_goh_2018",
    "bukit_goh_2026",
    "raub_2018",
    "raub_2026",
    "kechau_2018",
    "kechau_2026",
    "sungai_yu_2018",
    "sungai_yu_2026"
);

pub fn routes() -> Router<Shared> {
    Router::new()
        .route(
            "/operations/royalty",
            get(|State(s): State<Shared>| async move {
                shell(&s, "Royalty", false, royalty(&s.read().expect("lock")))
            }),
        )
        .route(
            "/operations/lots",
            get(|State(s): State<Shared>, Query(q): Q| async move {
                shell(&s, "Lots", false, lot(&s.read().expect("lock"), &q))
            }),
        )
        .route(
            "/operations/closure",
            get(|State(s): State<Shared>, Query(q): Q| async move {
                shell(&s, "Closure", false, land(&s.read().expect("lock"), &q))
            }),
        )
        .route(
            "/operations/watch",
            get(|State(s): State<Shared>, Query(q): Q| async move {
                shell(&s, "Watch", true, watching(&q))
            }),
        )
        .route("/operations/image/{name}", get(picture))
}

/// The demo-tenement banner does not apply: each page labels its own data.
/// A page on public data only (`real`) says so instead of the project's name.
fn shell(s: &Shared, title: &str, real: bool, body: Markup) -> Html<String> {
    let name = if real {
        "Public data".to_string()
    } else {
        s.read().map(|p| p.name.clone()).unwrap_or_default()
    };
    Html(layout::page(Nav::Operations, title, &name, false, body).into_string())
}

async fn picture(Path(name): Path<String>) -> Response {
    match PICTURES.iter().find(|p| p.0 == name) {
        Some((_, bytes)) => ([(header::CONTENT_TYPE, "image/png")], *bytes).into_response(),
        None => (StatusCode::NOT_FOUND, "no such image").into_response(),
    }
}

/// One step of the journey: the answer, how far to trust it, what to do next.
fn step(title: &str, answer: &str, level: &str, reason: &str, next: &str, work: Markup) -> Markup {
    let pill = match level {
        "good" => "pass",
        "fair" => "warn",
        _ => "fail",
    };
    html! {
        section.card.step {
            h2 { (title) }
            p.answer { (answer) }
            p { span class={ "pill " (pill) } { "Confidence: " (level) } " " (reason) }
            p { b { "Next: " } (next) }
            (work)
        }
    }
}

/// The rows of your table, or the demo's when you have not loaded one. The
/// flag is true for yours.
fn rows_of<T>(
    p: &Project,
    table: &str,
    parse: impl Fn(&[String], &[Vec<String>]) -> Result<Vec<T>, String>,
    demo: impl Fn() -> Vec<T>,
) -> (Result<Vec<T>, String>, bool) {
    match p.table(table) {
        // No rows would assess as "nothing wrong".
        Some(t) if t.rows.is_empty() => (Err("it has no rows".into()), true),
        Some(t) => (parse(&t.columns, &t.rows), true),
        None => (Ok(demo()), false),
    }
}

fn which_data(yours: bool, table: &str, columns: &[&str]) -> Markup {
    html! {
        @if yours {
            p.note { "Reading your " code { (table) } " table." }
        } @else {
            p.note {
                b { "Demo, invented. " }
                "To use your own, import a table named " code { (table) } " in the "
                a href="/data?tab=import" { "Data centre" } " with the columns " code { (columns.join(", ")) } "."
            }
        }
    }
}

fn unreadable(table: &str, why: &str) -> Markup {
    html! { p.flash.err { "Your " code { (table) } " table could not be read: " (why) ". Nothing is assessed from it." } }
}

fn rm(sen: i64) -> String {
    let whole = (sen.unsigned_abs() + 50) / 100;
    let digits = whole.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{}RM{out}", if sen < 0 { "−" } else { "" })
}

/// The audit's rate rows, with gold and rare earths from Company rules.
pub(crate) fn rates(p: &Project) -> Vec<mine_deck_engines::royalty::RateRow> {
    let rules = crate::rules::Rules::of(p);
    royalty_audit::rates()
        .into_iter()
        .map(|mut r| {
            let key = match r.mineral.as_str() {
                "gold" => "gold_royalty",
                "ree" => "ree_royalty",
                _ => return r,
            };
            r.rule = mine_deck_engines::royalty::RateRule::Flat {
                bp: (rules.pct(key) * 100.0).round() as u32,
            };
            r.source = format!(
                "{}% from Company rules, {}",
                rules.pct(key),
                if rules.entered(key) {
                    "entered by you"
                } else {
                    "a default"
                }
            );
            r.confirmed = rules.entered(key);
            r
        })
        .collect()
}

/// Each operator's royalty due (grey) over what was paid (green, red when
/// short), with how many things the audit queue would query.
fn paid_chart(q: &[royalty_audit::Operator]) -> String {
    let top = q
        .iter()
        .map(|o| o.due_sen.max(o.paid_sen))
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let (w, lw) = (600.0, 100.0);
    let x = |v: i64| v as f64 / top * (w - lw - 110.0);
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {}" role="img" aria-label="Royalty due against paid, by operator">"#,
        q.len() * 40 + 20
    );
    for (i, op) in q.iter().enumerate() {
        let y = 8.0 + i as f64 * 40.0;
        let paid = if op.shortfall_sen > 0 {
            "#ff6b57"
        } else {
            "#4fa59f"
        };
        let name = maud::html! { (op.name) }.into_string();
        let n = op.signals.len();
        let (flag, c) = if n == 0 {
            ("nothing to query".to_string(), "#4fa59f")
        } else {
            (format!("{n} to query"), "#ff6b57")
        };
        o += &format!(
            r#"<text x="0" y="{:.0}" style="fill:#e8eef4;font-size:13px">{name}</text><rect x="{lw}" y="{y:.0}" width="{:.1}" height="9" style="fill:#4f5b69"/><rect x="{lw}" y="{:.0}" width="{:.1}" height="9" style="fill:{paid}"/><text x="{:.0}" y="{:.0}" style="fill:{c};font:11px var(--mono)">{flag}</text>"#,
            y + 14.0,
            x(op.due_sen),
            y + 12.0,
            x(op.paid_sen),
            w - 104.0,
            y + 14.0
        );
    }
    o += &format!(
        r#"<text x="{lw}" y="{}" style="fill:#97a4b2;font-size:11px">▬ due   ▬ paid</text>"#,
        q.len() * 40 + 16
    );
    o + "</svg>"
}

fn royalty(p: &Project) -> Markup {
    const TABLE: &str = "operator_returns";
    let (read, yours) = rows_of(p, TABLE, royalty_audit::parse, royalty_audit::demo);
    let rates = rates(p);
    let queue = read.and_then(|r| royalty_audit::queue(&r, &rates));
    html! {
        div.crumb { "Operations · is the royalty right? Each monthly return is assessed against the rate table, set against what was paid, and the operators are ordered for audit." }
        (which_data(yours, TABLE, &royalty_audit::COLUMNS))
        @match queue {
            Err(e) => (unreadable(TABLE, &e)),
            Ok(q) => {
                @let short: Vec<&royalty_audit::Operator> = q.iter().filter(|o| o.shortfall_sen > 0).collect();
                @let flagged: Vec<&royalty_audit::Operator> = q.iter().filter(|o| !o.signals.is_empty()).collect();
                div.two {
                    (step(
                        "1. Paid against due",
                        &if short.is_empty() {
                            "Yes: every operator paid at least what the rate table gives.".to_string()
                        } else {
                            format!(
                                "Not for {} of {} operators: their short returns came to {} less than the rate table gives.",
                                short.len(), q.len(), rm(short.iter().map(|o| o.shortfall_sen).sum())
                            )
                        },
                        "fair",
                        "The arithmetic is exact to the sen, but the rates are not confirmed by PMC and the quantities are the operator's own.",
                        "Ask PMC legal to confirm the rate for each mineral.",
                        html! {
                            (PreEscaped(paid_chart(&q)))
                            div style="overflow-x:auto" { table.t {
                                thead { tr { th { "Operator" } th.n { "Due" } th.n { "Paid" } th.n { "Short" } } }
                                tbody { @for o in &q { tr { td { (o.name) } td.n { (rm(o.due_sen)) } td.n { (rm(o.paid_sen)) } td.n { (rm(o.short_sen())) } } } }
                            } }
                            ul.small { @for r in &rates { li { (r.mineral) ": " (r.source) "." @if !r.confirmed { " " span.muted { "PMC to confirm." } } } } }
                        },
                    ))
                    (step(
                        "2. Whom to audit first",
                        &match flagged.first() {
                            Some(o) => format!("Start with {}: {} things to query.", o.name, o.signals.len()),
                            None => "Nobody: no signal fired.".to_string(),
                        },
                        "fair",
                        "The score is this deck's own method. A flag is a query, not an accusation.",
                        "Ask each flagged operator for the record behind the first line.",
                        html! {
                            ol {
                                @for o in &flagged {
                                    li {
                                        b { (o.name) }
                                        ul.small {
                                            @for s in &o.signals { li { (s) } }
                                            @if !o.not_checked.is_empty() { li.muted { "Not checked for want of data: " (o.not_checked.join(", ")) } }
                                        }
                                    }
                                }
                            }
                            @for o in q.iter().filter(|o| o.signals.is_empty()) {
                                p.small.muted { (o.name) ": nothing to query" @if !o.not_checked.is_empty() { " (not checked: " (o.not_checked.join(", ")) ")" } "." }
                            }
                        },
                    ))
                }
            }
        }
        p.small { (badge("rule")) " " (royalty_audit::ENGINE) ". " a href="/engines/claims" { "Do the public figures add up? (Proof F) →" } }
    }
}

fn lot(p: &Project, q: &HashMap<String, String>) -> Markup {
    const TABLE: &str = "lots";
    let (read, yours) = rows_of(p, TABLE, lots::parse, lots::demo);
    html! {
        div.crumb { "Operations · where did this lot come from? Quantities are contained metal in the unit recorded (demo: grams of gold, kilograms of Nd and Th)." }
        (which_data(yours, TABLE, &lots::COLUMNS))
        @match read.and_then(|l| lots::balance(&l).map(|n| (l, n))) {
            Err(e) => (unreadable(TABLE, &e)),
            Ok((all, nodes)) => (lot_answer(&all, &nodes, q.get("lot"))),
        }
    }
}

fn lot_answer(all: &[lots::Lot], nodes: &[lots::Node], asked: Option<&String>) -> Markup {
    let mut ids: Vec<&str> = all.iter().map(|l| l.lot.as_str()).collect();
    ids.dedup();
    // Without a choice: the demo's bar, or the last lot recorded.
    let id = asked
        .map(String::as_str)
        .or_else(|| ids.iter().copied().find(|i| *i == "BAR-0917"))
        .or_else(|| ids.last().copied())
        .unwrap_or("");
    let cert = lots::certificate(all, id);
    html! {
        form method="get" action="/operations/lots" class="row" {
            label { "Lot" select name="lot" { @for i in &ids { option value=(i) selected[*i == id] { (i) } } } }
            button { "Trace it" }
        }
        @match cert {
            Err(e) => p.flash.err { (e) },
            Ok(c) => {
                @let entries = c.chain.entries();
                @let origins: BTreeSet<&str> = entries.iter().filter(|e| e.event.from.is_empty()).map(|e| e.event.lot.as_str()).collect();
                @let count = entries.iter().map(|e| e.event.lot.as_str()).collect::<BTreeSet<_>>().len();
                @let weak_of = |lot: &str| c.weak.iter().find(|w| w.starts_with(&format!("{lot} ("))).map(|w| w.split_once("): ").map_or(w.as_str(), |x| x.1));
                @let top = entries.iter().map(|e| e.event.qty).fold(0.0, f64::max).max(1e-9);
                h1.big {
                    (id) " comes from " (origins.iter().copied().collect::<Vec<_>>().join(" and ")) ", through " (count) " recorded lots."
                    @if !c.weak.is_empty() { " " span.bad { (c.weak.len()) " weak link" @if c.weak.len() > 1 { "s" } "." } }
                }
                (crate::layout::panel(
                    &format!("The path back · {}, as recorded at each step", entries.first().map_or("", |e| e.event.element.as_str())),
                    html! { span class={ "pill " (if c.weak.is_empty() { "pass" } else { "warn" }) } { "Confidence: " (if c.weak.is_empty() { "good" } else { "fair" }) } },
                    html! {
                        div.lotpath {
                            @for e in entries {
                                @let w = weak_of(&e.event.lot);
                                div class={ "link" @if w.is_some() { " weak" } } {
                                    b.mono { (e.event.lot) } span.small.muted { (e.event.step) }
                                    div.bar { i style={ "height:" (format!("{:.0}", e.event.qty / top * 100.0)) "%" } {} }
                                    div.mono.q { (e.event.qty) }
                                    div.small.muted { (e.event.actor) " · " (e.event.at) }
                                    @match w { Some(w) => div.small.bad { (w) }, None => div.small { (e.event.evidence) } }
                                    div.hash { "#" (e.hash.get(..8).unwrap_or(&e.hash)) }
                                }
                            }
                        }
                        p.small style="word-break:break-all" { "Certificate hash " span.hash { (entries.last().map_or("", |e| e.hash.as_str())) } ". It is as good as the custody records behind it: the hashes show that no row was changed after this certificate was made, not that a row was true." }
                        p.small { b.acc2 { "Next" } " · Hand the certificate to the buyer with its hash." }
                        details.deep {
                            summary { "Every record behind the certificate" }
                            div style="overflow-x:auto" { table.t {
                                thead { tr { th { "Lot" } th { "Step" } th { "Element" } th.n { "Quantity" } th { "When" } th { "Who" } th { "Evidence" } th { "Hash" } } }
                                tbody { @for e in entries { tr {
                                    td { (e.event.lot) } td { (e.event.step) } td { (e.event.element) } td.n { (e.event.qty) }
                                    td { (e.event.at) } td { (e.event.actor) } td { (e.event.evidence) }
                                    td.hash { (e.hash.get(..12).unwrap_or(&e.hash)) }
                                } } }
                            } }
                        }
                    },
                ))
                div.two {
                    (step(
                        "Weak links",
                        &if c.weak.is_empty() { "None found.".to_string() } else { format!("{} to fix before relying on it.", c.weak.len()) },
                        if c.weak.is_empty() { "good" } else { "low" },
                        "Every lot needs a name and a document, and every step on the path must balance.",
                        "Get the missing record, or say on the certificate that it is missing.",
                        html! { ul.small { @for w in &c.weak { li { (w) } } } },
                    ))
                    @let off = nodes.iter().filter(|n| !n.balanced()).count();
                    (step(
                        "Does the metal add up, everywhere?",
                        &if off == 0 {
                            format!("Yes: all {} step balances agree within {}%.", nodes.len(), lots::TOLERANCE_PCT)
                        } else {
                            format!("No: {off} of {} step balances are out by more than {}%.", nodes.len(), lots::TOLERANCE_PCT)
                        },
                        "fair",
                        "Assay and weighing error inside the tolerance cannot be told from a small loss.",
                        "Re-assay the first step that is out.",
                        html! {
                            div style="overflow-x:auto" { table.t {
                                thead { tr { th { "From" } th { "To" } th { "Element" } th.n { "In" } th.n { "Out" } th.n { "Unaccounted" } } }
                                tbody { @for n in nodes { tr {
                                    td { (n.inputs.join(" + ")) } td { (n.outputs.join(" + ")) } td { (n.element) }
                                    td.n { (n.qty_in) } td.n { (format!("{:.1}", n.qty_out)) }
                                    td.n { span class={ "pill " (if n.balanced() { "pass" } else { "fail" }) } { (format!("{:+.2}%", n.gap_pct())) } }
                                } } }
                            } }
                        },
                    ))
                }
            }
        }
        p.small { (badge("rule")) " " (lots::ENGINE) }
    }
}

fn site<'a>(q: &HashMap<String, String>, sites: &[(&'a str, &'a str)]) -> (&'a str, &'a str) {
    let asked = q.get("site").map(String::as_str);
    *sites
        .iter()
        .find(|s| Some(s.0) == asked)
        .unwrap_or(&sites[0])
}

fn tabs(path: &str, on: &str, sites: &[(&str, &str)]) -> Markup {
    html! {
        nav.tabs { @for (key, label) in sites { a href={ (path) "?site=" (key) } class=[(*key == on).then_some("on")] { (label) } } }
    }
}

/// A window's picture, with numbered boxes over the alerts.
fn view(site: &str, year: i32, alerts: &[watch::Alert]) -> Markup {
    html! {
        figure style="margin:0" {
            svg viewBox="0 0 300 300" role="img" aria-label=(format!("Satellite view, {year}")) {
                image href=(format!("/operations/image/{site}_{year}")) width="300" height="300" {}
                @for (i, a) in alerts.iter().enumerate() {
                    @let c0 = a.cells.iter().map(|c| c.0).min().unwrap_or(0);
                    @let r0 = a.cells.iter().map(|c| c.1).min().unwrap_or(0);
                    @let c1 = a.cells.iter().map(|c| c.0).max().unwrap_or(0);
                    @let r1 = a.cells.iter().map(|c| c.1).max().unwrap_or(0);
                    rect x=(c0 * 12) y=(r0 * 12) width=((c1 - c0 + 1) * 12) height=((r1 - r0 + 1) * 12)
                        fill="none" stroke=(if a.mine_like() { "#ffffff" } else { "#ffe27a" }) stroke-width="1.5" {}
                    text x=(c0 * 12 + 1) y=((r0 * 12).max(9)) style="fill:#fff;font-weight:700;font-size:10px;paint-order:stroke;stroke:#000;stroke-width:2px" { (i + 1) }
                }
            }
            figcaption.kv.mono style="border:0" { span { "Sentinel-2 · " (year) } span { "6 km across" } }
        }
    }
}

fn pct(v: Option<f64>) -> String {
    v.map_or("–".into(), |v| format!("{:.0}%", 100.0 * v))
}

fn land(p: &Project, q: &HashMap<String, String>) -> Markup {
    const TABLE: &str = "closure_domains";
    let (key, label) = site(q, &CLOSURE_SITES);
    let series = closure::series(&imagery::cells(), key);
    let windows: Vec<imagery::Window> = imagery::windows()
        .into_iter()
        .filter(|w| w.site == key)
        .collect();
    let (read, yours) = rows_of(p, TABLE, closure::parse, closure::demo);
    let widest = windows
        .iter()
        .map(|w| (w.s2_ndvi - w.modis_ndvi).abs())
        .fold(0.0, f64::max);
    let answer = match (series.first(), series.last()) {
        (Some(first), Some(last)) if last.disturbed_ha > 0.0 => format!(
            "Bare ground went from {:.0} ha in {} to {:.0} ha in {}. Of {:.0} ha seen half bare at some time, {} is green again.",
            first.bare_ha,
            first.year,
            last.bare_ha,
            last.year,
            last.disturbed_ha,
            pct(last.ratio())
        ),
        _ => "No disturbed land was seen in this window.".into(),
    };
    html! {
        h1 { "Is the land coming back?" }
        p.lede { "Public satellite images show what greened up. Your closure plan says what can be signed off." }
        (tabs("/operations/closure", key, &CLOSURE_SITES))
        div.journey {
            (step(
                &format!("1. From the sky: {label}"),
                &answer,
                "low",
                "Green is not forest: oil palm and scrub count. Towns and roads in the 6 km window count as bare land, because no closure boundaries are loaded.",
                "Load the closure domain boundaries so that only mined land is counted.",
                html! {
                    div.grid.g2e { (view(key, 2018, &[])) (view(key, 2026, &[])) }
                    div style="overflow-x:auto" { table.t {
                        thead { tr { th { "Year" } th.n { "Bare now, ha" } th.n { "Disturbed so far, ha" } th.n { "Green again, ha" } th.n { "Ratio" } } }
                        tbody { @for y in &series { tr { td { (y.year) } td.n { (format!("{:.0}", y.bare_ha)) } td.n { (format!("{:.0}", y.disturbed_ha)) } td.n { (format!("{:.0}", y.green_ha)) } td.n { (pct(y.ratio())) } } } }
                    } }
                    p.small.muted { "Cross-check: the window's yearly Sentinel-2 NDVI is within " (format!("{widest:.2}")) " of NASA MODIS in all " (windows.len()) " years compared (tolerance 0.10). Contains modified Copernicus Sentinel data." }
                },
            ))
        }
        (which_data(yours, TABLE, &closure::COLUMNS))
        @match read {
            Err(e) => (unreadable(TABLE, &e)),
            Ok(domains) => div.journey {
                (step(
                    "2. Against your closure plan",
                    &format!(
                        "{} of disturbed hectares are under rehabilitation or accepted. {} of {} domains can be put forward for release.",
                        pct(closure::domain_ratio(&domains)),
                        domains.iter().filter(|d| d.status == 2 && closure::blockers(d).is_empty()).count(),
                        domains.len()
                    ),
                    "fair",
                    "No bond is released on greenness alone: it needs monitoring status, field plots and water together.",
                    "Collect the first missing reading for the domain with the largest bond.",
                    html! {
                        div style="overflow-x:auto" { table.t {
                            thead { tr { th { "Domain" } th.n { "ha" } th { "Status" } th.n { "Bond held" } th { "What stands in the way of release" } } }
                            tbody { @for d in &domains { tr {
                                td { (d.name) } td.n { (d.area_ha) } td { (closure::STATUSES[d.status]) } td.n { (rm((d.bond_rm * 100.0).round() as i64)) }
                                td.wrap {
                                    @if d.status == 3 { "accepted" }
                                    @else if closure::blockers(d).is_empty() { "nothing: ready to put forward" }
                                    @else { (closure::blockers(d).join("; ")) }
                                }
                            } } }
                        } }
                    },
                ))
            }
        }
        p.small { (badge("screen")) " " (closure::ENGINE) }
    }
}

fn watching(q: &HashMap<String, String>) -> Markup {
    let (key, _) = site(q, &WATCH_SITES);
    let alerts = watch::alerts(&imagery::cells(), key);
    let windows: Vec<imagery::Window> = imagery::windows()
        .into_iter()
        .filter(|w| w.site == key)
        .collect();
    let now = windows.iter().find(|w| w.year == 2026);
    let then = windows.iter().find(|w| w.year == 2018);
    let here: Vec<imagery::Cell> = imagery::cells()
        .into_iter()
        .filter(|c| c.site == key && c.year == 2026)
        .collect();
    let hidden = here.iter().filter(|c| c.clear < imagery::MIN_CLEAR).count();
    let cleared: f64 = alerts.iter().map(|a| a.open_ha).sum();
    let muddy: f64 = alerts.iter().map(|a| a.turbid_ha).sum();
    let radar = imagery::radar();
    let agree = alerts
        .iter()
        .filter(|a| watch::radar_agrees(a, &radar))
        .count();
    let check = watch::radar_check(&imagery::cells(), &radar);
    // Only the first ten are drawn and listed.
    let top = &alerts[..alerts.len().min(10)];
    let widest = top.iter().map(|a| a.open_ha).fold(0.1, f64::max);
    let tiers = [
        (
            "Optical change",
            "Sentinel-2: forest to open ground",
            "every place".to_string(),
            "ok",
        ),
        (
            "Radar agrees",
            "Sentinel-1: sees through cloud",
            format!("{agree} of {} places", alerts.len()),
            if agree > 0 { "ok" } else { "mute" },
        ),
        (
            "Checked on the ground",
            "permit records, drone or ranger",
            "not done".to_string(),
            "mute",
        ),
    ];
    html! {
        div.w3 {
            section.pn {
                (tabs("/operations/watch", key, &WATCH_SITES))
                h1.big style="margin:0" { "Is anyone mining or logging illegally?" }
                p.small.muted style="margin:0" { "The images cannot say what is legal. They say where forest became open ground, and which place to visit first." }
                div.nums { b { (format!("{cleared:.1}")) } span { "ha cleared" } b { (alerts.len()) } span { "places" } }
                p.small.muted style="margin:0" {
                    "since 2018 · muddy water: " (format!("{muddy:.1}")) " ha · cloud hid "
                    (pct(Some(hidden as f64 / here.len().max(1) as f64))) " in 2026"
                }
                @if let Some(w) = now { (crate::place::locator(&[(w.lon, w.lat, "Watch", "#ff6b57")], crate::place::gold, &[])) }
                (foot(&format!("{} · Copernicus Sentinel-2 L2A and Sentinel-1", watch::ENGINE)))
            }
            div.col {
                div.two style="margin:0" { (view(key, 2018, &[])) (view(key, 2026, top)) }
                (panel("Forest to open ground, 2018 to 2026", html! { span.small.muted { "hectares" } }, html! {
                    @if top.is_empty() {
                        p.small { "No place turned from forest into open ground between 2018 and 2026." }
                    } @else {
                        svg viewBox=(format!("0 0 600 {}", top.len() * 22)) role="img" aria-label="Hectares opened, by place" {
                            @for (i, a) in top.iter().enumerate() {
                                @let y = i * 22;
                                @let w = 420.0 * a.open_ha / widest;
                                text x="0" y=(y + 14) style="fill:var(--muted);font-size:12px" { "Place " (i + 1) }
                                rect x="70" y=(y + 4) width=(format!("{w:.1}")) height="13" style="fill:var(--acc2)" {}
                                text x=(format!("{:.1}", 76.0 + w)) y=(y + 15) style="fill:var(--ink);font:600 11px var(--mono)" { (format!("{:.1} ha", a.open_ha)) }
                            }
                        }
                    }
                    p.small.muted style="margin:0" { "In the pictures, green is vegetation; pink and purple are bare ground; black is water or a gap left by cloud." }
                }))
                (panel("How good is the radar check?", html! { span.small.muted { "Sentinel-1, four windows" } }, html! {
                    p style="margin:0" { "It finds " (check.found) " of the " (check.known) " squares that the pictures show cleared. It misses mostly small clearings." }
                    (crate::overview::dots(check.found, check.known, "Cleared squares that the radar finds"))
                    p style="margin:0" {
                        @if check.false_then == 0 { "No false alarm" } @else { (check.false_then) " false alarms" }
                        " on " (crate::mine::grouped(check.forest as f64)) " forest squares inside 2018, when little changed. By 2026 it also flags " (check.extra) " of " (crate::mine::grouped(check.other as f64)) " squares where the pictures show no clearing."
                    }
                    p.small.muted style="margin:0" { "Scored against the pictures, not against visits. A square is 240 m. The last radar pass is 28 June 2026, so a later clearing does not show." }
                }))
            }
            div.col {
                section.pn {
                    span.eb { "Places to visit, in order" }
                    @if top.is_empty() { p.small { "None." } }
                    @for (i, a) in top.iter().enumerate() {
                        @let at = now.map(|w| imagery::position(w, a.cells[0].0, a.cells[0].1));
                        div.kv.mono {
                            div {
                                span.acc { (i + 1) } "  " @if let Some((lat, lon)) = at { (format!("{lat:.4} N, {lon:.4} E")) }
                                div.small.muted { @if watch::radar_agrees(a, &radar) { "radar agrees" } @else { "radar sees no change" } }
                            }
                            span { (format!("{:.1} ha", a.open_ha)) " " span.mute { @if a.mine_like() { "muddy pond" } @else { "clearing" } } }
                        }
                    }
                    @if alerts.len() > top.len() { p.small.muted { (alerts.len() - top.len()) " smaller places are not listed." } }
                    span.eb style="margin-top:8px" { "How sure, by tier" }
                    @for (n, (name, how, state, class)) in tiers.iter().enumerate() {
                        div.kv style="align-items:center" {
                            div { span.mute { (n + 1) "  " } b { (name) } div.small.muted { (how) } }
                            span class={"vd " (class)} { (state) }
                        }
                    }
                    p.small.muted style="margin:0" { "No accuracy checked on the ground yet. Replanting, quarries, roads and licensed work look the same from above." }
                    span.eb style="margin-top:8px" { "Next" }
                    p style="margin:0" { "Check place 1 against tenement and forest permit boundaries, then send a drone or a ranger." }
                    details.small {
                        summary { "Evidence: the images behind this" }
                        ul { @for w in [then, now].into_iter().flatten() { li { (w.year) ": " (w.scenes) } } }
                        p.muted { "Sentinel-2 L2A scene IDs, median of the clear pixels. Contains modified Copernicus Sentinel data." }
                        @if let Some((before, after)) = imagery::radar_passes(key) {
                            p { "Radar before: " (before) }
                            p { "Radar after: " (after) }
                            p.muted { "Sentinel-1A RTC, VH, track 172, from Microsoft Planetary Computer (CC-BY-4.0)." }
                        }
                    }
                    (foot("A list of places to check, not a finding against anyone"))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Table;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn each_page_answers_its_question() {
        let p = Project::demo();
        let has = |page: Markup, words: &[&str]| {
            let s = page.into_string();
            for w in words {
                assert!(s.contains(w), "{w}: {s}");
            }
        };
        has(
            royalty(&p),
            &["Demo, invented", "Start with Operator C", "PMC to confirm"],
        );
        has(
            lot(&p, &q(&[])),
            &["BAR-0917 comes from BLK-14", "STK-A (Stockpile)"],
        );
        has(lot(&p, &q(&[("lot", "OXIDE-5")])), &["comes from CLAY-3"]);
        has(lot(&p, &q(&[("lot", "NOPE")])), &["no lot called NOPE"]);
        has(
            land(&p, &q(&[])),
            &["Bare ground went from", "Bukit Goh", "East backfill"],
        );
        has(
            watching(&q(&[])),
            &[
                "Sungai Kechau",
                "not a finding against anyone",
                "It finds 17 of the 24",
                "No false alarm on 1,925",
                "radar agrees",
                "radar sees no change",
                "28 June 2026",
            ],
        );
        assert!(!watching(&q(&[])).into_string().contains("not built"));
    }

    #[test]
    fn your_table_replaces_the_demo_and_a_bad_one_is_not_assessed() {
        let mut p = Project::demo();
        let mut t = Table::new("lots", "test", &lots::COLUMNS);
        t.push(
            ["X1", "Pit block", "Au", "5", "", "2026", "me", "sheet"]
                .map(String::from)
                .to_vec(),
        );
        p.tables.push(t);
        let s = lot(&p, &q(&[])).into_string();
        assert!(
            s.contains("X1 comes from X1") && !s.contains("BAR-0917"),
            "{s}"
        );
        p.table_mut("lots").unwrap().rows[0][3] = "lots".into();
        let s = lot(&p, &q(&[])).into_string();
        assert!(
            s.contains("could not be read") && !s.contains("comes from"),
            "{s}"
        );
    }

    #[test]
    fn the_demo_flags_operator_b_short_under_the_default_rules() {
        let s = royalty(&Project::demo()).into_string();
        assert!(
            s.contains("Not for 1 of 4 operators") && !s.contains("Operator B: nothing to query"),
            "{s}"
        );
    }

    #[test]
    fn an_empty_table_is_not_a_clean_bill() {
        let mut p = Project::demo();
        p.tables.push(Table::new(
            "operator_returns",
            "test",
            &royalty_audit::COLUMNS,
        ));
        let s = royalty(&p).into_string();
        assert!(s.contains("it has no rows") && !s.contains("Yes:"), "{s}");
    }

    #[test]
    fn money_reads_in_ringgit() {
        assert_eq!(rm(1_234_567_89), "RM1,234,568");
        assert_eq!(rm(-100), "−RM1");
        assert_eq!(rm(0), "RM0");
    }
}
