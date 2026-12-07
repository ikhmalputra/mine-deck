//! `mine-deck`: the command line for the mine deck.
//!
//! `mine-deck check` runs every engine against its published reference and
//! exits non-zero if any fails.

use std::process::ExitCode;

use mine_deck_engines::reference::{checks, Tolerance};
use mine_deck_engines::{sx_proof, twins};

fn usage() -> ExitCode {
    eprintln!("usage: mine-deck <check|sx|twins|twins v1|twins v2|twins calibrate|version>");
    ExitCode::from(2)
}

fn check() -> ExitCode {
    let all = checks();
    let mut failed = 0;
    for c in &all {
        let tol = match c.tolerance {
            Tolerance::SigFigs(s) => format!("{s} s.f."),
            Tolerance::Abs(t) => format!("±{t:e}"),
            Tolerance::Exact => "exact".into(),
        };
        let mark = if c.passes() {
            "pass"
        } else {
            failed += 1;
            "FAIL"
        };
        println!(
            "{mark}  {:<28} {}\n      expected {}  got {}  ({tol})",
            c.engine, c.reference, c.expected, c.got
        );
    }
    println!(
        "\n{} of {} reference checks pass",
        all.len() - failed,
        all.len()
    );
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Runs every twin of one version: a summary on stderr, the JSON on stdout.
fn twins_report(text: &str, hash: &str) -> ExitCode {
    let reports = twins::run_all(text);
    for r in &reports {
        for (name, a) in [("grid", &r.grid), ("voi", &r.voi)] {
            eprintln!(
                "{} ({}) {name}: {} calls, {} wrong ({:.1}%, {:.1}–{:.1}); go {} ({} wrong), stop {} ({} wrong); {} no call; mean holes {:.1}",
                r.name,
                r.set,
                a.calls,
                a.wrong,
                a.wrong_rate.value * 100.0,
                a.wrong_rate.lo * 100.0,
                a.wrong_rate.hi * 100.0,
                a.go_calls,
                a.go_wrong,
                a.stop_calls,
                a.stop_wrong,
                a.no_call,
                a.mean_holes
            );
        }
        eprintln!(
            "{} ({}): VOI saves {:.1} holes ({:.1} to {:.1}); fewer on {:.0}% of twins; {} of {} uneconomic",
            r.name,
            r.set,
            r.holes_saved.value,
            r.holes_saved.lo,
            r.holes_saved.hi,
            r.voi_fewer * 100.0,
            r.uneconomic,
            r.twins
        );
    }
    let json = twins::result_json(hash, &reports);
    println!(
        "{}",
        serde_json::to_string_pretty(&json).expect("result serialises")
    );
    ExitCode::SUCCESS
}

/// Proof C. `calibrate` prints the numbers frozen into the pre-registration.
fn twins(arg: Option<&str>) -> ExitCode {
    let all = twins::minerals(twins::PREREGISTRATION);
    match arg {
        Some("calibrate") => {
            for m in &all {
                let v = twins::fit_variogram(m, 10);
                println!(
                    "{}: mean_median {:.6}; variogram nugget {:.6}, sill {:.6}, range {:.3}",
                    m.name,
                    twins::calibrate_median(m),
                    v.nugget,
                    v.sill,
                    v.range
                );
            }
            ExitCode::SUCCESS
        }
        None => twins_report(twins::PREREGISTRATION_V3, twins::FROZEN_HASH_V3),
        Some("v2") => twins_report(twins::PREREGISTRATION_V2, twins::FROZEN_HASH_V2),
        Some("v1") => twins_report(twins::PREREGISTRATION, twins::FROZEN_HASH),
        _ => usage(),
    }
}

/// Proof E: prints each pre-registered comparison and its verdict.
fn sx() -> ExitCode {
    println!("Proof E, pre-registration {}", sx_proof::FROZEN_HASH);
    let b = sx_proof::bench();
    println!(
        "E-1 CETEM 10 stages: D = {:.4} × K, Nd fitted to {:.1}%",
        b.scale, b.fitted
    );
    for p in &b.predicted {
        let mark = if p.passes { "pass" } else { "FAIL" };
        println!(
            "  {mark}  {}: predicted {:.1}%, measured {:.1}% (×{:.2})",
            p.element,
            p.predicted,
            p.measured,
            p.predicted / p.measured
        );
    }
    let plant = sx_proof::plant();
    println!("E-2 Turgeon circuits (extraction + scrub):");
    for c in &plant.circuits {
        let mark = if c.passes { "pass" } else { "FAIL" };
        println!(
            "  {mark}  {:<6} {:<14} β {:.3}: designed {}, published {} (×{:.2})",
            c.name,
            c.split,
            c.beta,
            c.designed,
            c.published,
            c.designed as f64 / c.published as f64
        );
    }
    println!(
        "  total: designed {}, published {} (×{:.2})",
        plant.designed,
        plant.published,
        plant.designed as f64 / plant.published as f64
    );
    println!("E-2 Aclara slates (with strip stages):");
    for s in sx_proof::aclara(&plant) {
        let mark = if s.passes { "pass" } else { "FAIL" };
        println!(
            "  {mark}  {}: designed {}, published {} (×{:.2})",
            s.name,
            s.designed,
            s.published,
            s.designed as f64 / s.published as f64
        );
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("check") => check(),
        Some("sx") => sx(),
        Some("twins") => twins(std::env::args().nth(2).as_deref()),
        Some("version" | "--version" | "-V") => {
            println!("mine-deck {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
