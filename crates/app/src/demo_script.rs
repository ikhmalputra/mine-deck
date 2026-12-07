//! The demo script (`docs/DEMO.md`) is the target for every screen. These
//! tests run it: each step's page must load and show what the script says,
//! on the data the script says. While the script has gaps, no new engine
//! module may land (review of 8 December 2026, findings 4 and 5).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, RwLock};

use crate::project::Project;

const SCRIPT: &str = include_str!("../../../docs/DEMO.md");
const ENGINES: &str = include_str!("../../engines/src/lib.rs");

/// The engine modules when the script was written. A new name here must
/// wait until the script has no gaps.
const ENGINES_AT_FREEZE: &[&str] = &[
    "assure_checks",
    "beneficiation",
    "cascade",
    "cil",
    "claims",
    "classification",
    "closure",
    "comminution",
    "datums",
    "drillhole",
    "economics",
    "estimate",
    "fleet",
    "gold_plant",
    "hvsr",
    "imagery",
    "kriging",
    "learn",
    "ledger",
    "liability",
    "lots",
    "makuutu",
    "metal",
    "method",
    "monazite",
    "mwd",
    "pit",
    "prospectivity",
    "qaqc",
    "reconcile",
    "ree",
    "reference",
    "replay",
    "rig",
    "route",
    "royalty",
    "royalty_audit",
    "study",
    "sx_proof",
    "table",
    "twins",
    "voi",
    "volumes",
    "watch",
];

/// Words that mark a page as showing invented data: the banner, the demo
/// project's name in the header, and a table the page says is invented.
const DEMO_MARKS: &[&str] = &[
    "<b>Demo data.</b>",
    "class=\"proj\">Demo tenement",
    "Demo, invented",
];

/// One row of the script's table.
#[derive(Debug)]
struct Step {
    id: String,
    url: String,
    shows: String,
    data: String,
}

/// The script's rows: `| id | beat | url | must show | data |`.
fn steps() -> Vec<Step> {
    SCRIPT
        .lines()
        .filter_map(|l| {
            let c: Vec<&str> = l
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            let first = c.first()?;
            if c.len() != 5 || !first.starts_with(|ch: char| ch.is_ascii_digit()) {
                return None;
            }
            Some(Step {
                id: c[0].into(),
                url: c[2].trim_matches('`').into(),
                shows: c[3].trim_matches('`').into(),
                data: c[4].into(),
            })
        })
        .collect()
}

/// Steps the PMC demo cannot run on real or allowed data yet.
fn gaps() -> Vec<String> {
    steps()
        .into_iter()
        .filter(|s| s.data == "demo" || s.data == "missing")
        .map(|s| s.id)
        .collect()
}

/// Serve the app on a free port, in its own thread.
fn serve() -> SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let addr = listener.local_addr().expect("its address");
    listener.set_nonblocking(true).expect("non-blocking");
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("a runtime");
        rt.block_on(async {
            let l = tokio::net::TcpListener::from_std(listener).expect("tokio listener");
            let app = crate::app(Arc::new(RwLock::new(Project::demo())));
            axum::serve(l, app).await.expect("serve");
        });
    });
    addr
}

/// The status line and body of `GET url`.
fn get(addr: SocketAddr, url: &str) -> (String, String) {
    let mut s = TcpStream::connect(addr).expect("connect");
    write!(s, "GET {url} HTTP/1.0\r\nHost: deck\r\n\r\n").expect("send");
    let mut all = String::new();
    s.read_to_string(&mut all).expect("read");
    let (head, body) = all.split_once("\r\n\r\n").unwrap_or((&all, ""));
    (head.lines().next().unwrap_or("").into(), body.into())
}

#[test]
fn every_step_shows_what_the_script_says_on_the_data_it_says() {
    let all = steps();
    assert!(all.len() >= 20, "the script has {} steps", all.len());
    let addr = serve();
    let mut wrong = Vec::new();
    for s in &all {
        if s.data == "missing" {
            if s.url != "—" {
                wrong.push(format!(
                    "{}: a missing step has no page, so its URL is —",
                    s.id
                ));
            }
            continue;
        }
        let (status, body) = get(addr, &s.url);
        let demo = DEMO_MARKS.iter().any(|m| body.contains(m));
        if !status.contains(" 200 ") {
            wrong.push(format!("{} {}: {status}", s.id, s.url));
        } else if !body.contains(&s.shows) {
            wrong.push(format!("{} {}: does not show {:?}", s.id, s.url, s.shows));
        } else if demo != (s.data == "demo") {
            let said = if demo { "invented" } else { "not invented" };
            wrong.push(format!(
                "{} {}: the page is {said}, the script says {}",
                s.id, s.url, s.data
            ));
        } else if !["real", "demo"].contains(&s.data.as_str()) {
            wrong.push(format!("{}: data must be real, demo or missing", s.id));
        }
    }
    assert!(
        wrong.is_empty(),
        "docs/DEMO.md is out of step:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn no_new_engine_while_the_script_has_gaps() {
    let gaps = gaps();
    if gaps.is_empty() {
        return;
    }
    let new: Vec<&str> = ENGINES
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            l.strip_prefix("pub mod ")
                .or_else(|| l.strip_prefix("mod "))
        })
        .map(|m| m.trim_end_matches(';'))
        .filter(|m| !ENGINES_AT_FREEZE.contains(m))
        .collect();
    assert!(
        new.is_empty(),
        "New engine module(s) {new:?} while the demo script has gaps {gaps:?}. Close a gap in docs/DEMO.md first."
    );
}

#[test]
fn the_parser_reads_rows_and_skips_the_rest() {
    let rows: Vec<Step> = steps();
    assert!(rows.iter().all(|s| !s.id.is_empty() && !s.shows.is_empty()));
    assert!(
        !rows.iter().any(|s| s.id == "Step"),
        "the header is not a step"
    );
}
