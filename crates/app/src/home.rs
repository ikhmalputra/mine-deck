//! The engine register and the reference checks.

use maud::{html, Markup};
use mine_deck_engines::reference;

use crate::layout::badge;

/// Where each engine lives, and how far along it is.
pub const ENGINES: [(&str, &str, &str, &str); 38] = [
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
    ("E6", "HVSR regolith thickness", "Discovery", "rule"),
    ("E7", "Value of information, where next", "Discovery", "ref"),
    ("E8", "Fleet planner", "Discovery", "rule"),
    ("E9", "Volumetric Monte Carlo", "Exploration", "screen"),
    (
        "E10",
        "Variogram and ordinary kriging",
        "Exploration",
        "ref",
    ),
    ("E11", "Block store", "Data", "rule"),
    ("E12", "Resource classification", "Exploration", "screen"),
    (
        "E13",
        "Mining and processing method ranking",
        "Exploration",
        "screen",
    ),
    (
        "E14",
        "Pit shells (floating cone, nested by price). No screen now",
        "Exploration",
        "screen",
    ),
    (
        "E15",
        "Schedule (shell by shell, bench by bench). No screen now",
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
        "screen",
    ),
    (
        "E22",
        "Iron ore, bauxite, tin, sand and silica",
        "Processing",
        "screen",
    ),
    ("E23", "Prices and payability", "Processing", "assume"),
    ("E24", "DCF, royalty and tax", "Processing", "ref"),
    ("E25", "Closure liability", "Operations (later)", "ref"),
    (
        "E26",
        "Monthly return and F-factors",
        "Operations (later)",
        "ref",
    ),
    (
        "E27",
        "Independent volume checks",
        "Operations (later)",
        "ref",
    ),
    (
        "E28",
        "Royalty assessment and risk score",
        "Operations (later)",
        "rule",
    ),
    (
        "E29",
        "Lot genealogy and mass balance",
        "Operations (later)",
        "rule",
    ),
    ("E30", "Closure monitoring", "Operations (later)", "screen"),
    (
        "E31",
        "Watch: illegal mining triage",
        "Operations (later)",
        "screen",
    ),
    ("E32", "Auger rig simulator", "Discovery", "assume"),
    ("E33", "Anchor capacity", "Discovery", "ref"),
    ("E34", "MWD lithology and refusal", "Discovery", "screen"),
    ("E36", "Rare-earth regional score", "Discovery", "screen"),
    (
        "E38",
        "Soil anomalies: levelled, thresholded, tested",
        "Discovery",
        "screen",
    ),
    (
        "E39",
        "Stream catchments: D8 flow and Hawkes dilution",
        "Discovery",
        "screen",
    ),
    (
        "E45",
        "Sample district (simulated licences with a hidden answer)",
        "Discovery",
        "synthetic",
    ),
];

pub fn engines() -> Markup {
    let checks = reference::checks();
    let passing = checks.iter().filter(|c| c.passes()).count();
    let centres = [
        "Discovery",
        "Data",
        "Exploration",
        "Processing",
        "Operations (later)",
    ];
    html! {
        h1 { "Engines" }
        p.lede { "The " (ENGINES.len()) " engines in the plan, grouped by the centre that uses them. Badged engines are live in this build; the rest are planned." }
        div.grid.g3 {
            @for c in centres {
                div.card {
                    h2 { (c) }
                    table.t { tbody {
                        @for (id, name, _, st) in ENGINES.iter().filter(|e| e.2 == c) {
                            tr { td { b { (id) } } td style="white-space:normal" { (name) } td { @if *st == "planned" { span.muted.small { "planned" } } @else { (badge(st)) } } }
                        }
                    } }
                    @if c == "Discovery" {
                        p.small { a href="/discovery/fleet" { "Field plan for crews and rigs →" } }
                        p.small { a href="/engines/district" { "Proof H8 · Sample district →" } " Does the deck find gold it cannot see, and does its range hold it?" }
                        p.small { a href="/engines/ree-score" { "Proof H9 · Rare-earth score →" } " Does the clay score agree with JMG's own areas?" }
                        p.small { a href="/engines/soil-signal" { "Proof H10 · Soil anomalies →" } " Can the deck tell a gold signal in soil from noise?" }
                        p.small { a href="/engines/stream-catchments" { "Proof H11 · Stream catchments →" } " Do stream samples lead to the gold?" }
                        p.small { a href="/engines/desk-study" { "Proof H17 · The desk study →" } " Does the map point the first soil at the gold?" }
                        p.small { a href="/engines/scout" { "Proof H12 · Scout drilling →" } " Do four holes on the first target find the gold?" }
                        p.small { a href="/engines/infill" { "Proof H13 · The next five holes →" } " Do the deck's infill holes teach the most?" }
                        p.small { a href="/engines/vein" { "Proof H14 · The vein domain →" } " Does estimating the vein apart make the ounces more accurate?" }
                        p.small { a href="/engines/angled-holes" { "Proof H15 · Infill holes across the vein →" } " Do angled infill holes stop making the ounces worse?" }
                        p.small { a href="/engines/density" { "Proof H18 · Density by weathering zone →" } " Does weighing core pieces make the range of gold hold the truth?" }
                        p.small { a href="/engines/zoned" { "Proof H19 · The vein domain by weathering zone →" } " Does estimating each zone from its own samples stop the false oxide gold?" }
                    }
                    @if c == "Processing" {
                        p.small { a href="/engines/sx" { "Proof E · SX batteries →" } " Does the SX designer match real batteries and plants?" }
                        p.small { a href="/engines/test-work" { "Proof H16 · Lab tests →" } " Does the test-work planner pick the leaches that change the plant choice?" }
                    }
                    @if c == "Operations (later)" {
                        p.small { a href="/operations" { "Operations →" } " Is the mine delivering?" }
                        p.small.muted { "Stages 9 and 10 (collect and trace, watch) come after." }
                        p.small { a href="/engines/claims" { "Proof F · Public claim checks →" } " Do the public figures add up?" }
                        p.small { a href="/operations/royalty" { "Is the royalty right? →" } }
                        p.small { a href="/operations/lots" { "Where did this lot come from? →" } }
                        p.small { a href="/operations/closure" { "Is the land coming back? →" } }
                        p.small { a href="/operations/watch" { "Is anyone mining illegally? →" } }
                    }
                }
            }
        }
        div.grid.g2e style="margin-top:18px" {
            div.card {
                h2 { "Engine reference checks" }
                p.small.muted { (passing) " of " (checks.len()) " checks pass. Run them with " code { "mine-deck check" } "." }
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
