//! `mine-deck`: the command line for the mine deck.
//!
//! `mine-deck check` runs every engine against its published reference and
//! exits non-zero if any fails.

use std::process::ExitCode;

use mine_deck_engines::reference::{checks, Tolerance};

fn usage() -> ExitCode {
    eprintln!("usage: mine-deck <check|version>");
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

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("check") => check(),
        Some("version" | "--version" | "-V") => {
            println!("mine-deck {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
