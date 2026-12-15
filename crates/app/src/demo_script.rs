//! The demo script (`docs/DEMO.md`) is the target for every screen. These
//! tests run it: each step's page must load and show what the script says,
//! on the data the script says. A new engine module lands only in the commit
//! that closes the script row that needs it (docs/JOURNEY.md).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, RwLock};

use crate::project::Desk;

const SCRIPT: &str = include_str!("../../../docs/DEMO.md");
const ENGINES: &str = include_str!("../../engines/src/lib.rs");

/// The engine modules the script allows. Add a name only in the commit that
/// turns the script row needing it from missing or demo to real or synthetic.
const ENGINES_AT_FREEZE: &[&str] = &[
    "anomaly",
    "assure_checks",
    "beneficiation",
    "cascade",
    "catchment",
    "cil",
    "claims",
    "classification",
    "closure",
    "comminution",
    "datums",
    "discovery_test",
    "district",
    "drill_plan",
    "drillhole",
    "economics",
    "estimate",
    "fleet",
    "gold_plant",
    "hvsr",
    "imagery",
    "intake",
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
    "ree_region",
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

/// Words that mark a page as showing invented data: a note or a chip that
/// says the table behind it is invented.
const DEMO_MARKS: &[&str] = &["Demo, invented", "Demo data:"];

/// Words that mark a page as on the sample district: the banner, or the
/// source chip on the pages that carry one instead.
const SYNTHETIC_MARKS: &[&str] = &["<b>Sample district.</b>", "Sample district: simulated"];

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
            // An id is a letter and a digit: J0.1, H2.
            let id = first.chars().nth(1).is_some_and(|ch| ch.is_ascii_digit());
            if c.len() != 5 || !id {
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

/// Steps the script cannot run on real data yet.
fn gaps() -> Vec<String> {
    steps()
        .into_iter()
        .filter(|s| s.data == "demo" || s.data == "missing")
        .map(|s| s.id)
        .collect()
}

/// Serve the app on a free port, in its own thread: a new company's desk, or
/// the same desk with the sample district open.
fn serve(sample: bool) -> SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    let addr = listener.local_addr().expect("its address");
    listener.set_nonblocking(true).expect("non-blocking");
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("a runtime");
        rt.block_on(async {
            let l = tokio::net::TcpListener::from_std(listener).expect("tokio listener");
            let d = Desk {
                on_sample: sample,
                ..Desk::default()
            };
            let app = crate::app(Arc::new(RwLock::new(d)));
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
    let (company, sample) = (serve(false), serve(true));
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
        if !["real", "synthetic", "demo"].contains(&s.data.as_str()) {
            wrong.push(format!(
                "{}: data must be real, synthetic, demo or missing",
                s.id
            ));
            continue;
        }
        let addr = if s.data == "real" { company } else { sample };
        let (status, body) = get(addr, &s.url);
        let page = if DEMO_MARKS.iter().any(|m| body.contains(m)) {
            "demo"
        } else if SYNTHETIC_MARKS.iter().any(|m| body.contains(m)) {
            "synthetic"
        } else {
            "real"
        };
        if !status.contains(" 200 ") {
            wrong.push(format!("{} {}: {status}", s.id, s.url));
        } else if !body.contains(&s.shows) {
            wrong.push(format!("{} {}: does not show {:?}", s.id, s.url, s.shows));
        } else if page != s.data {
            wrong.push(format!(
                "{} {}: the page is {page}, the script says {}",
                s.id, s.url, s.data
            ));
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
        "New engine module(s) {new:?} while the demo script has gaps {gaps:?}. Add one only with the docs/DEMO.md row it closes, and list it in ENGINES_AT_FREEZE."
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

/// Every page a link can reach loads for a new company with no data, and on
/// the sample district.
#[test]
fn every_page_loads_for_a_new_company_and_on_the_sample() {
    const PAGES: &[&str] = &[
        "/",
        "/?c=ree",
        "/engines",
        "/engines/claims",
        "/engines/sx",
        "/engines/district",
        "/engines/ree-score",
        "/engines/soil-signal",
        "/engines/stream-catchments",
        "/engines/scout",
        "/engines/infill",
        "/engines/vein",
        "/engines/angled-holes",
        "/engines/test-work",
        "/engines/desk-study",
        "/engines/density",
        "/engines/zoned",
        "/field-plan.csv?c=gold",
        "/field-plan.gpx?c=ree",
        "/discovery",
        "/discovery?place=tenement",
        "/discovery/fleet",
        "/discovery/scene.json",
        "/discovery/peninsula.json",
        "/data",
        "/data?tab=import",
        "/data/scene.json",
        "/project/save",
        "/exploration",
        "/exploration?proof=selinsing",
        "/exploration?est=idw",
        "/exploration/replay",
        "/exploration/classes",
        "/exploration/method",
        "/exploration/scene.json",
        "/exploration/holes.json",
        "/processing",
        "/processing?proof=selinsing",
        "/processing?tab=gold",
        "/processing?tab=route",
        "/processing?tab=ree",
        "/processing?tab=minerals",
        "/processing/gold.json",
        "/processing/sx.json",
        "/operations",
        "/operations?proof=selinsing",
        "/operations?tab=returns",
        "/operations/royalty",
        "/operations/lots",
        "/operations/closure",
        "/operations/watch",
    ];
    let mut wrong = Vec::new();
    for (who, addr) in [("company", serve(false)), ("sample", serve(true))] {
        for url in PAGES {
            let (status, _) = get(addr, url);
            if !status.contains(" 200 ") {
                wrong.push(format!("{who} {url}: {status}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
