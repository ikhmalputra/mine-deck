//! The deck's front page and the engine register.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::reference;

use crate::layout::badge;
use crate::project::Project;
use crate::{data, discovery, exploration, processing, svg};

/// Where each engine lives, and how far along it is.
pub const ENGINES: [(&str, &str, &str, &str); 34] = [
    ("E1", "Custody ledger and lineage", "Data", "ref"),
    ("E2", "Drillhole desurvey and compositing", "Data", "ref"),
    ("E3", "QA/QC", "Data", "rule"),
    ("E4", "Malaysian datums", "Data", "ref"),
    (
        "E5",
        "Prospectivity with uncertainty",
        "Discovery",
        "screen",
    ),
    ("E6", "HVSR regolith thickness", "Discovery", "planned"),
    (
        "E7",
        "Value of information, where next",
        "Discovery",
        "screen",
    ),
    ("E8", "Fleet planner", "Discovery", "planned"),
    ("E9", "Volumetric Monte Carlo", "Exploration", "screen"),
    (
        "E10",
        "Variogram and ordinary kriging",
        "Exploration",
        "ref",
    ),
    ("E11", "Block store", "Data", "planned"),
    ("E12", "Resource classification", "Exploration", "planned"),
    (
        "E13",
        "Mining and processing method ranking",
        "Exploration",
        "planned",
    ),
    (
        "E14",
        "Pit shells (floating cone, nested by price)",
        "Exploration",
        "screen",
    ),
    (
        "E15",
        "Schedule (shell by shell, bench by bench)",
        "Exploration",
        "screen",
    ),
    ("E16", "Comminution", "Processing", "ref"),
    (
        "E17",
        "Gold route selection, plant balance and CIL kinetics (run live)",
        "Processing",
        "rule",
    ),
    (
        "E18",
        "REE leach, purification and MREC",
        "Processing",
        "rule",
    ),
    (
        "E19",
        "SX design (McCabe–Thiele, 15-element cascade with loading)",
        "Processing",
        "screen",
    ),
    ("E20", "Oxide to metal to magnet", "Processing", "ref"),
    (
        "E21",
        "Monazite and xenotime front end",
        "Processing",
        "planned",
    ),
    (
        "E22",
        "Iron ore, bauxite, tin, sand and silica",
        "Processing",
        "planned",
    ),
    ("E23", "Prices and payability", "Processing", "assume"),
    ("E24", "DCF, royalty and tax", "Processing", "ref"),
    ("E25", "Closure liability", "Operations (later)", "planned"),
    (
        "E26",
        "Monthly return and F-factors",
        "Operations (later)",
        "planned",
    ),
    (
        "E27",
        "Independent volume checks",
        "Operations (later)",
        "planned",
    ),
    (
        "E28",
        "Royalty assessment and risk score",
        "Operations (later)",
        "planned",
    ),
    (
        "E29",
        "Lot genealogy and mass balance",
        "Operations (later)",
        "planned",
    ),
    ("E30", "Closure monitoring", "Operations (later)", "planned"),
    (
        "E31",
        "Watch: illegal mining triage",
        "Operations (later)",
        "planned",
    ),
    ("E32", "Auger rig simulator", "Discovery", "planned"),
    ("E33", "Anchor capacity", "Discovery", "planned"),
    ("E34", "MWD lithology and refusal", "Discovery", "planned"),
];

pub fn page(p: &Project) -> Markup {
    let empty = HashMap::new();
    let ds = discovery::Settings::from(&empty);
    let disc = discovery::run(p, &ds);
    let collars = discovery::collars(p);
    let untested = disc.as_ref().map_or(0, |r| {
        r.targets
            .iter()
            .filter(|t| !discovery::tested(&collars, t.x, t.y))
            .count()
    });
    let rows: usize = p.tables.iter().map(|t| t.rows.len()).sum();
    let qc = data::run_qc(p, &data::limits(&empty));
    let qc_fail = qc.as_ref().map_or(0, |q| {
        q.crm
            .values()
            .flatten()
            .filter(|r| r.6 == mine_deck_engines::qaqc::Verdict::Fail)
            .count()
            + q.blanks
                .iter()
                .filter(|b| b.4 == mine_deck_engines::qaqc::Verdict::Fail)
                .count()
    });
    let d = p.drilling();
    let m = p.model();
    let reals = exploration::realisations(&m, 0.5, 2.6, 0.08, 0.15);
    let mut oz: Vec<f64> = reals
        .iter()
        .map(|r| r.metal / mine_deck_engines::gold_plant::GRAMS_PER_TROY_OZ)
        .collect();
    oz.sort_by(f64::total_cmp);
    let oz50 = if oz.is_empty() {
        0.0
    } else {
        mine_deck_engines::economics::percentile(&oz, 0.5)
    };
    let proc = processing::run(p, &processing::Settings::from(&empty)).ok();
    let checks = reference::checks();
    let passing = checks.iter().filter(|c| c.passes()).count();
    let stages = [
        "1 Evidence",
        "2 Explore",
        "3 Prove",
        "4 Choose",
        "5 Extract",
        "6 Process",
        "7 Value",
        "8 Operate",
        "9 Collect",
        "10 Close",
    ];
    html! {
        h1 { (p.name) }
        p.lede { "One deck from the first soil sample to the gold bar. Four centres share one set of data and one set of realisations, so a change in the Data centre moves the targets, the estimate and the NPV together." }
        div.chain { @for (i, s) in stages.iter().enumerate() { span class=@if i < 7 { "hit" } { (s) } } span { "stages 8–10: Operations centre, later" } }
        div.centres {
            a.centre href="/discovery" {
                div.ct { span { "◎" } "Discovery centre" }
                p { "Where is the gold? Weigh soil, arsenic, structure, rock and magnetics into one prospectivity map with its uncertainty, rank targets and choose where to sample next." }
                div.kp {
                    div { b { (disc.as_ref().map_or(0, |r| r.targets.len())) } "targets ranked" }
                    div { b { (untested) } "not yet drilled" }
                    div { b { (disc.as_ref().map_or(0, |r| r.next.len())) } "next sample sites" }
                }
            }
            a.centre href="/data" {
                div.ct { span { "▦" } "Data centre" }
                p { "All the data in one place: view, filter, fix, derive, join, import and export, check the lab's standards, blanks and duplicates, with every change in a tamper-evident log." }
                div.kp {
                    div { b { (p.tables.len()) } "tables" }
                    div { b { (svg::short(rows as f64)) } "rows" }
                    div { b { (qc_fail) } "QA/QC failures to act on" }
                    div { b { (p.log.entries().len()) } "logged changes" }
                }
            }
            a.centre href="/exploration" {
                div.ct { span { "⟂" } "Exploration centre" }
                p { "From target to tonnes: holes on plan and section, significant intercepts, an interim block model, contained gold with P90/P50/P10, and a planner that predicts what a new hole will cut." }
                div.kp {
                    div { b { (d.holes.len()) } "holes" }
                    div { b { (m.composites.len()) } "composites" }
                    div { b { (svg::short(oz50)) " oz" } "contained gold, P50" }
                }
            }
            a.centre href="/processing" {
                div.ct { span { "⚙" } "Processing centre" }
                p { "Crush, grind, gravity, leach and gold room with a closed mass balance, power, reagents, water and tailings, carried through royalty and tax to NPV for every realisation." }
                div.kp {
                    @if let Some(o) = &proc {
                        div { b { (format!("{:.1}%", o.balance.recovery * 100.0)) } "recovery" }
                        div { b { (format!("{:.1} kWh/t", o.balance.grind_kwh_t)) } "grinding" }
                        div { b { (o.summary.map_or("–".into(), |s| format!("{:.0}%", s.p_positive * 100.0))) } "chance NPV > 0" }
                    }
                }
            }
        }
        div.grid.g2e style="margin-top:18px" {
            div.card {
                h2 { "Engine reference checks" }
                p.small.muted { (passing) " of " (checks.len()) " checks pass. These run in CI and from " code { "mine-deck check" } "." }
                table.t { tbody { @for c in &checks { tr { td { (c.engine) } td style="white-space:normal" { (c.reference) } td { @if c.passes() { span.pill.pass { "pass" } } @else { span.pill.fail { "fail" } } } } } } }
            }
            div.card {
                h2 { "How far each result can be trusted" }
                p { (badge("ref")) " reproduces a published reference to a stated tolerance." }
                p { (badge("rule")) " applies a standard rule exactly; its published worked example is still to be added." }
                p { (badge("screen")) " a screening method that a fuller engine will replace (for example IDW before kriging)." }
                p { (badge("assume")) " a number you set; the deck carries it but does not know it." }
                p.small.muted { a href="/engines" { "See every engine and its centre →" } }
            }
        }
    }
}

pub fn engines() -> Markup {
    let centres = [
        "Discovery",
        "Data",
        "Exploration",
        "Processing",
        "Operations (later)",
    ];
    html! {
        h1 { "Engines" }
        p.lede { "The 34 engines in the plan, grouped by the centre that uses them. Badged engines are live in this build; the rest are planned." }
        div.grid.g3 {
            @for c in centres {
                div.card {
                    h2 { (c) }
                    table.t { tbody {
                        @for (id, name, _, st) in ENGINES.iter().filter(|e| e.2 == c) {
                            tr { td { b { (id) } } td style="white-space:normal" { (name) } td { @if *st == "planned" { span.muted.small { "planned" } } @else { (badge(st)) } } }
                        }
                    } }
                    @if c == "Operations (later)" {
                        p.small.muted { "Stages 8 to 10 (operate, collect and trace, close and watch) come after the four centres." }
                        p.small { a href="/engines/claims" { "Proof F · Public claim checks →" } " Do the public figures add up?" }
                    }
                }
            }
        }
    }
}
