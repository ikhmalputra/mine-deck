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

/// What a pre-registered test found, in one word.
#[derive(Clone, Copy, PartialEq)]
enum Verdict {
    Passes,
    Fails,
    Mixed,
    NoGain,
}

/// The pre-registered tests: id, question, page, verdict, and the key number
/// read from the test's saved result, so the line moves when a rerun does.
// shortcut: the verdict word is set here from each result's own "meaning"; a
// rerun that flips a result must change it here too.
fn tests() -> Vec<(&'static str, &'static str, &'static str, Verdict, String)> {
    use crate::{
        angled, density_proof, desk_proof, infill, ree_score, sample, scout, soil_signal, streams,
        testwork_proof, vein, zoned_proof,
    };
    use serde_json::Value;
    let of = |v: &Value| format!("{} of {}", v["k"], v["n"]);
    let pc = |v: &Value| format!("{:.0}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let pc1 = |v: &Value| format!("{:.1}%", v.as_f64().unwrap_or(0.0) * 100.0);
    let (h8, h9, h10, h11) = (
        sample::result(),
        ree_score::result(),
        soil_signal::result(),
        streams::result(),
    );
    let (h12, h13, h14, h15) = (
        scout::result(),
        infill::result(),
        vein::result(),
        angled::result(),
    );
    let (h16, h17, h18, h19) = (
        testwork_proof::result(),
        desk_proof::result(),
        density_proof::result(),
        zoned_proof::result(),
    );
    let share =
        h17["samples"].as_f64().unwrap_or(0.0) / h17["all"].as_f64().unwrap_or(1.0).max(1.0);
    use Verdict::*;
    vec![
        (
            "H8",
            "Does the deck find gold it cannot see?",
            "/engines/district",
            Passes,
            format!(
                "First target on the gold in {}; by chance {}",
                of(&h8["hit_rate"]),
                pc(&h8["chance_rate"])
            ),
        ),
        (
            "H9",
            "Does the clay score agree with JMG's areas?",
            "/engines/ree-score",
            Mixed,
            format!(
                "Rank agreement {:.2}, but {} of JMG's 6 sites sit in the best 20%",
                h9["spearman"].as_f64().unwrap_or(0.0),
                h9["in_top_20"]
            ),
        ),
        (
            "H10",
            "Can it tell a gold signal in soil from noise?",
            "/engines/soil-signal",
            Passes,
            format!(
                "Shoot located in {}; false alarm in {}",
                of(&h10["located"]),
                of(&h10["false_alarm"])
            ),
        ),
        (
            "H11",
            "Do stream samples lead to the gold?",
            "/engines/stream-catchments",
            Fails,
            format!(
                "Follow-up holds the shoot in {}; false alarm in {}",
                of(&h11["located"]),
                of(&h11["false_alarm"])
            ),
        ),
        (
            "H12",
            "Do four holes on the first target find it?",
            "/engines/scout",
            Passes,
            format!(
                "{} where the first target is right",
                of(&h12["discovery_hit"])
            ),
        ),
        (
            "H13",
            "Do the next five holes teach the most?",
            "/engines/infill",
            Fails,
            format!(
                "Error rises from {} to {}; random holes leave {}",
                pc(&h13["error_none"]),
                pc(&h13["error_deck"]),
                pc(&h13["error_random"])
            ),
        ),
        (
            "H14",
            "Does a vein domain make the ounces more accurate?",
            "/engines/vein",
            if h14["passes"].as_bool() == Some(true) {
                Passes
            } else {
                Fails
            },
            format!(
                "Better than kriging, {} against {}, but misses the frozen mark",
                pc(&h14["vein"]["error_none"]),
                pc(&h14["kriging"]["error_none"])
            ),
        ),
        (
            "H15",
            "Do angled infill holes stop the damage?",
            "/engines/angled-holes",
            Passes,
            format!(
                "Error {} after them; vertical holes give {}",
                pc(&h15["error_deck"]),
                pc(&h15["error_vertical"])
            ),
        ),
        (
            "H16",
            "Does the test-work planner pick the right leaches?",
            "/engines/test-work",
            Passes,
            format!(
                "Right plant in {}, against {} untested",
                of(&h16["right_deck"]),
                h16["right_none"]["k"]
            ),
        ),
        (
            "H17",
            "Does the desk study point the first soil at the gold?",
            "/engines/desk-study",
            Passes,
            format!(
                "{:.0}% of the soil samples cover {} of the gold ground",
                share * 100.0,
                pc(&h17["capture"]["mean"])
            ),
        ),
        (
            "H18",
            "Does density by zone make the range hold?",
            "/engines/density",
            NoGain,
            format!("Range holds in {} either way", of(&h18["covered_domain"])),
        ),
        (
            "H19",
            "Does each zone from its own samples fix oxide gold?",
            "/engines/zoned",
            Fails,
            format!(
                "Worse: the P50 misses by {} against {}",
                pc1(&h19["error_zoned"]),
                pc1(&h19["error_vein"])
            ),
        ),
    ]
}

/// Checks of the deck on real mines and published figures.
const REAL: [(&str, &str, &str); 7] = [
    (
        "H1",
        "Selinsing replay, batch by batch",
        "/exploration/replay",
    ),
    (
        "H2",
        "The real holes at Selinsing",
        "/exploration?proof=selinsing",
    ),
    (
        "H3",
        "Route selector on four Pahang mines",
        "/processing?tab=route",
    ),
    (
        "H4",
        "Selinsing's route and its 2019 study",
        "/processing?proof=selinsing",
    ),
    (
        "H5",
        "The quarterly ounce check",
        "/operations?proof=selinsing",
    ),
    (
        "H6",
        "SX designer against published batteries",
        "/engines/sx",
    ),
    ("H7", "Claim checks on public figures", "/engines/claims"),
];

pub fn engines() -> Markup {
    use crate::layout::{panel, split};
    let checks = reference::checks();
    let passing = checks.iter().filter(|c| c.passes()).count();
    let tests = tests();
    let count = |v: Verdict| tests.iter().filter(|t| t.3 == v).count();
    let look = |v: Verdict| match v {
        Verdict::Passes => ("passes", "ok"),
        Verdict::Fails => ("fails", "bad"),
        Verdict::Mixed => ("mixed", "warn"),
        Verdict::NoGain => ("no gain", "mute"),
    };
    let live: Vec<_> = ENGINES.iter().filter(|e| e.3 != "planned").collect();
    let kinds = [
        ("ref", "reference-checked", "#4fa59f"),
        ("rule", "rule check", "#74bdff"),
        ("screen", "screening", "#d9a13b"),
        ("assume", "assumption", "#ff6b57"),
        ("synthetic", "synthetic", "#66737f"),
    ];
    let centres = [
        "Discovery",
        "Data",
        "Exploration",
        "Processing",
        "Operations (later)",
    ];
    let headline = html! {
        (tests.len()) " pre-registered tests. " span.ok { (count(Verdict::Passes)) " pass" } ", " span.bad { (count(Verdict::Fails)) " fail" } ", and we show all of them."
    };
    let main = html! {
        (panel("Pre-registered tests on 200 simulated districts", html! { span.small.muted { "rules frozen with a hash before each run" } }, html! {
            div.vstrip {
                @for (id, _, href, v, _) in &tests { a class={"chip " (look(*v).1)} href=(href) title=(look(*v).0) { (id) } }
            }
            table.t.tests {
                thead { tr { th { "Test" } th { "Question" } th { "Verdict" } th { "The number" } } }
                tbody {
                    @for (id, q, href, v, n) in &tests {
                        tr { td.mono { (id) } td { a href=(href) { (q) } } td { span class={"vd " (look(*v).1)} { (look(*v).0) } } td.muted { (n) } }
                    }
                }
            }
        }))
        (panel("Every engine, by centre", html! { span.small.muted { (live.len()) " live · " (ENGINES.len() - live.len()) " planned" } }, html! {
            div.centres {
                @for c in centres {
                    div {
                        h3 { (c) }
                        @for (id, name, _, st) in ENGINES.iter().filter(|e| e.2 == c) {
                            div.eng { span.mono { (id) } span { (name) } @if *st == "planned" { span.muted.small { "planned" } } @else { (badge(st)) } }
                        }
                    }
                }
            }
        }))
    };
    let side = html! {
        (panel("Engine reference checks", html! { span class={"vd " (if passing == checks.len() { "ok" } else { "bad" })} { (passing) " of " (checks.len()) " pass" } }, html! {
            div.squares { @for c in &checks { span class={ (if c.passes() { "sq ok" } else { "sq bad" }) } title={ (c.engine) ": " (c.reference) } {} } }
            p.small.muted { "Each reproduces a published worked example, such as Bond, Isaaks and Srivastava, GSLIB, Saaty and Selinsing's 2019 study. Run " code { "mine-deck check" } "." }
        }))
        (panel(&format!("{} live engines, by how far they can be trusted", live.len()), html! {}, html! {
            div.stack { @for (k, _, c) in kinds { @let n = live.iter().filter(|e| e.3 == k).count(); @if n > 0 { span style={"flex:" (n) ";background:" (c)} title={ (n) } {} } } }
            div.legend { @for (k, name, c) in kinds { @let n = live.iter().filter(|e| e.3 == k).count(); @if n > 0 { span { i style={"background:" (c)} {} (name) " " b { (n) } } } } }
            p.small.muted { "Screening engines are stand-ins that a fuller engine will replace. An assumption is a number you set: the deck carries it but does not know it." }
        }))
        (panel("Checks on real mines", html! {}, html! {
            @for (id, name, href) in REAL { div.kv.long { span { (id) } span { a href=(href) { (name) } } } }
        }))
    };
    split(
        "Engines · how far each answer can be trusted",
        headline,
        main,
        side,
    )
}
