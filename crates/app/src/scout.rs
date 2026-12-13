//! J5 scout drilling: four holes planned on the first target (E40), and the
//! discovery test on the holes a company has drilled (E41). Both are scored
//! on the sample districts as H12 (`fixtures/scout/`).

use std::collections::HashMap;

use mine_deck_engines::discovery_test;
use mine_deck_engines::district::Shear;
use mine_deck_engines::drill_plan::{self, Planned};
use mine_deck_engines::gold_plant;

use maud::{html, Markup};
use serde_json::Value;

use crate::layout::badge;
use crate::project::{Drilling, Model, Project};

pub const PREREGISTRATION: &str = include_str!("../fixtures/scout/preregistration.json");
pub const FROZEN_HASH: &str = "1fb0434f7cda80d4";
pub const RESULT: &str = include_str!("../fixtures/scout/result.json");

pub fn result() -> serde_json::Value {
    serde_json::from_str(RESULT).expect("the pinned H12 result parses")
}

/// Sections along strike from the target's point on the trace, m.
pub const OFFSETS: [f64; 4] = [-120.0, -40.0, 40.0, 120.0];
/// Vertical depth below the collar where each hole meets the shear, m.
pub const DEPTH: f64 = 80.0;
/// Plunge of each hole, degrees.
pub const PLUNGE: f64 = 55.0;
/// Hole drilled past the shear, m.
pub const TAIL: f64 = 40.0;
/// The gram-metre bar a discovery must reach, until the company sets its own.
pub const BAR: f64 = 10.0;

/// The scout fence on the shear nearest a target: one hole on each section.
pub fn plan(s: &Shear, target: (f64, f64)) -> Vec<Planned> {
    let (along, _) = s.frame(target.0, target.1);
    OFFSETS
        .iter()
        .filter_map(|o| {
            drill_plan::aim(
                s.at(along + o, 0.0),
                s.strike(),
                s.dip_deg,
                PLUNGE,
                DEPTH,
                TAIL,
            )
        })
        .collect()
}

/// The gold price the H12 pre-registration froze its cut-off at: the
/// Processing default on 8 December 2026, before the price deck.
#[cfg(test)]
const H12_PRICE: f64 = 2500.0;

/// The break-even cut-off at the Processing page's costs, plant and price.
pub fn cutoff(p: &Project) -> f64 {
    cutoff_at(p, None)
}

/// The cut-off the H12 test scores with: the same, at its frozen price.
#[cfg(test)]
fn h12_cutoff(p: &Project) -> f64 {
    cutoff_at(p, Some(H12_PRICE))
}

fn cutoff_at(p: &Project, price: Option<f64>) -> f64 {
    let mut s = crate::processing::Settings::for_project(p, &HashMap::new());
    if let Some(x) = price {
        s.price = x;
    }
    let mut plant = s.plant;
    plant.head_grade = 1.0;
    let recovery = s
        .recovery
        .unwrap_or_else(|| gold_plant::balance(&plant).map_or(0.0, |b| b.recovery));
    discovery_test::break_even(
        s.opex_t,
        s.price,
        s.payable,
        recovery,
        s.royalty_pct / 100.0,
    )
}

/// A pinned band as "k of n".
fn of(v: &Value) -> String {
    format!("{} of {}", v["k"], v["n"])
}

/// The tenement page's card: the scout fence on the target the page names.
pub fn plan_card(p: &Project, rank: usize, target: (f64, f64)) -> Markup {
    let r = result();
    html! {
        div.small style="margin-top:10px" {
            b { "Drill plan for T" (rank) " (E40) " } (badge("screen"))
            @match &p.district {
                None => p.small { "The planner needs the strike and dip of the structure under the target. The deck has no table for mapped structures yet, so it cannot plan holes on your ground." },
                Some(d) => {
                    @let s = crate::sample::nearest_shear(d, target.0, target.1);
                    @let holes = plan(&s, target);
                    @let metres: f64 = holes.iter().map(|h| h.length).sum();
                    @let rate = crate::processing::Settings::for_project(p, &HashMap::new()).drill_usd_m;
                    @let chance = &r["discovery_named"];
                    p.ans {
                        b { "Stage gate (E37): " }
                        "Drill T" (rank) " first: " (holes.len()) " holes, " (format!("{metres:.0}")) " m, about " (crate::processing::money(metres * rate)) " at US$" (format!("{rate:.0}")) "/m. "
                        "The chance of a discovery is " (format!("{:.0}%", chance["k"].as_f64().unwrap_or(0.0) / chance["n"].as_f64().unwrap_or(1.0).max(1.0) * 100.0))
                        " (" (format!("{:.0}–{:.0}%", chance["lo"].as_f64().unwrap_or(0.0) * 100.0, chance["hi"].as_f64().unwrap_or(0.0) * 100.0)) ") on the simulated licences (H12). Real ground has unmapped and barren shears, so expect less."
                    }
                    p.small { (holes.len()) " holes, one on each section 80 m apart across the nearest mapped shear (strike " (format!("{:03.0}", s.strike())) "°, dip " (format!("{:.0}", s.dip_deg)) "°). Each is aimed to cut the shear " (DEPTH) " m below its collar: " (format!("{metres:.0}")) " m in all." }
                    div.scroll {
                        table.t {
                            thead { tr { th { "Hole" } th.n { "East" } th.n { "North" } th.n { "Azimuth" } th.n { "Dip" } th.n { "Length" } th.n { "To shear, down hole" } th.n { "True width" } } }
                            tbody { @for (k, h) in holes.iter().enumerate() {
                                tr {
                                    td { "P" (k + 1) }
                                    td.n { (format!("{:.0}", h.x)) }
                                    td.n { (format!("{:.0}", h.y)) }
                                    td.n { (format!("{:03.0}°", h.azimuth)) }
                                    td.n { (format!("{:.0}°", h.dip)) }
                                    td.n { (format!("{:.0} m", h.length)) }
                                    td.n { (format!("{:.0} m", h.cut_at)) }
                                    td.n { (format!("{:.0}%", h.true_ratio * 100.0)) }
                                }
                            } }
                        }
                    }
                    p.small { "On 200 simulated licences (H12), this fence found an intercept of at least " (BAR) " g·m in " (of(&r["discovery_hit"])) " licences where the first target was right, and in " (of(&r["false_discovery"])) " barren ones. " a href="/engines/scout" { "How we know →" } }
                    p.small.muted { "True width: the share of an intercept's length that is the vein's thickness. The planner takes the ground as flat at each collar." }
                }
            }
        }
    }
}

/// One JORC Table 1 criterion: Some(true) when the deck holds its data,
/// Some(false) when that data is missing, None when the company writes it.
fn jorc(p: &Project, plane: bool, criterion: &str) -> Option<bool> {
    let rows = |t: &str| p.table(t).is_some_and(|t| !t.rows.is_empty());
    let col = |t: &str, c: &str| p.table(t).is_some_and(|t| t.col(c).is_some());
    match criterion {
        "Drilling techniques" => Some(col("collars", "type")),
        "Drill sample recovery" => Some(col("assays", "recovery")),
        "Logging" => Some(rows("logging")),
        "Quality of assay data and laboratory tests" => Some(rows("qaqc")),
        "Location of data points" => Some(rows("collars") && rows("surveys")),
        "Data spacing and distribution" | "Drill hole Information" => {
            Some(rows("collars") && rows("assays"))
        }
        "Orientation of data in relation to geological structure"
        | "Relationship between mineralisation widths and intercept lengths" => Some(plane),
        "Data aggregation methods" | "Diagrams" => Some(true),
        _ => None,
    }
}

/// The Exploration page's discovery test: E41 on the loaded holes.
pub fn test_card(p: &Project, d: &Drilling, m: &Model, bar: f64) -> Markup {
    let cut = cutoff(p);
    let v = discovery_test::test(
        d.holes
            .iter()
            .map(|h| (h.id.as_str(), h.intervals.as_slice())),
        cut,
        bar,
    );
    // The plane through the mineralised composites, when there are enough.
    let plane = (m.aniso.plane_points >= 10).then_some((m.variogram.azimuth, m.variogram.dip));
    let true_width = |id: &str, from: f64, to: f64| {
        let ((strike, dip), h) = (plane?, d.holes.iter().find(|h| h.id == id)?);
        let (a, b, n) = (
            h.hole.at(from),
            h.hole.at(to),
            drill_plan::normal(strike, dip),
        );
        Some(((b.x - a.x) * n[0] + (b.y - a.y) * n[1] + (b.z - a.z) * n[2]).abs())
    };
    let items: Vec<(u8, &str, Option<bool>)> = discovery_test::TABLE1
        .iter()
        .map(|&(sec, c)| (sec, c, jorc(p, plane.is_some(), c)))
        .collect();
    let held = items.iter().filter(|i| i.2 == Some(true)).count();
    html! {
            @match v.ranked.first() {
                None => p.ans { "No interval reaches the break-even cut-off of " (format!("{cut:.2}")) " g/t. No discovery: test the next target, or drop the licence." },
                Some((id, i)) => {
                    p.ans {
                        (id) " cut " (format!("{:.0} m at {:.2} g/t from {:.0} m", i.length(), i.grade, i.from))
                        @if let Some(w) = true_width(id, i.from, i.to) { ", about " (format!("{w:.0}")) " m true width" }
                        ". "
                        @if v.discovery() { "That reaches the " (bar) " g·m bar: a discovery. Next: resource drilling around it." }
                        @else { "That is below the " (bar) " g·m bar: no discovery yet. Next: the next target, or drop the licence." }
                    }
                }
            }
            p.small { "Cut-off " (format!("{cut:.2}")) " g/t: the grade that pays its own operating cost at the Processing page's defaults. " (v.passing()) " of " (v.ranked.len()) " intercepts at that cut-off reach the bar. E41 " (badge("screen")) }
            details {
                summary.small { "JORC Table 1, sections 1 and 2: the deck holds data for " (held) " of " (items.len()) " criteria" }
                table.t {
                    thead { tr { th { "Section" } th { "Criterion" } th { "In the deck" } } }
                    tbody { @for (sec, c, have) in &items {
                        tr { td { (sec) } td { (c) } td { @match have { Some(true) => "Yes", Some(false) => b { "Missing" }, None => span.muted { "Your words" } } } }
                    } }
                }
                p.small.muted { "A checklist, not a sign-off. A Competent Person signs the report." }
            }
            p.small.muted { a href="/engines/scout" { "How we know →" } }
    }
}

/// The H12 proof page.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let band = |v: &Value| {
        let pc = |k: &str| v[k].as_f64().unwrap_or(0.0) * 100.0;
        format!("{} ({:.0}–{:.0}%)", of(v), pc("lo"), pc("hi"))
    };
    html! {
        h1 { "Scout drilling: do four holes find the gold " (badge("synthetic")) }
        p.lede { "E40 plans four holes across the shear under the deck's first target, each aimed to cut it " (DEPTH) " m down. E41 calls a discovery when an intercept at the break-even cut-off (" (r["cutoff_g_t"]) " g/t) reaches " (BAR) " gram-metres. The rules were frozen first (hash " code { (FROZEN_HASH) } ") and scored on the 200 simulated licences of the sample district." }
        div.card {
            h2 { "On 200 districts" }
            table.t { tbody {
                tr { td { "Licences where the deck names a first target" } td.n { (r["named"]) } }
                tr { td { "… where the fence calls a discovery: the chance a company that follows the deck sees one" } td.n { b { (band(&r["discovery_named"])) } } }
                tr { td { "Gold licences with a first target, called a discovery" } td.n { b { (band(&r["discovery_gold"])) } } }
                tr { td { "… where the first target was right (H8)" } td.n { b { (band(&r["discovery_hit"])) } } }
                tr { td { "Barren licences with a first target, called a discovery" } td.n { b { (band(&r["false_discovery"])) } } }
                tr { td { "Gold licences called on the true grades, without lab noise" } td.n { (band(&r["truth_gold"])) } }
                tr { td { "The call on assays agrees with the call on true grades" } td.n { (band(&r["agreement"])) } }
                tr { td { "Median metres in the fence" } td.n { (format!("{:.0} m", r["metres_median"].as_f64().unwrap_or(0.0))) } }
                tr { td { "Licences with a collar outside the licence or in the reserve" } td.n { (r["off_ground"]) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for (part, k) in [("plan", "sections"), ("plan", "hole"), ("plan", "ground"), ("rules", "cutoff"), ("rules", "intercepts"), ("rules", "call"), ("rules", "truth_call"), ("rules", "deck")] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre[part][k])) } }
                }
            } }
            p.small.muted { "E40's planned hole, desurveyed by E2, meets the plane at the aimed depth to 1 nm (a reference check)." }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
        }
    }
}

/// H12: the scout fence on the deck's first target, drilled on each sample
/// district and put to the discovery test (`fixtures/scout/preregistration.json`).
/// It runs only from the slow test that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::sample::score::{band, round, HIT_M, SEEDS};
    use mine_deck_engines::district::{District, HEIGHT, WIDTH};
    use mine_deck_engines::drillhole::{Collar, Hole, Interval, Xyz};
    use serde_json::{json, Value};

    pub struct Row {
        pub gold: bool,
        /// The page names a first target.
        pub named: bool,
        pub hit: bool,
        /// E41 calls a discovery on the assays.
        pub call: bool,
        /// E41 calls a discovery on the true grades of the same metres.
        pub truth: bool,
        pub metres: f64,
        /// A collar falls outside the licence or in the reserve.
        pub off_ground: bool,
    }

    /// Each hole's 1 m intervals: the lab's gold and the true gold.
    fn drill(d: &District, holes: &[Planned]) -> Vec<(Vec<Interval>, Vec<Interval>)> {
        let mut r = crate::sample::stream(d, 8);
        holes
            .iter()
            .map(|h| {
                let hole = Hole::desurvey(
                    Collar {
                        at: Xyz {
                            x: h.x,
                            y: h.y,
                            z: d.surface(h.x, h.y),
                        },
                        azimuth: h.azimuth,
                        dip: h.dip,
                    },
                    &[],
                );
                let (mut lab, mut truth) = (Vec::new(), Vec::new());
                let mut from = 0.0;
                while from < h.length {
                    let p = hole.at(from + 0.5);
                    let below = d.surface(p.x, p.y) - p.z;
                    let au = (d.assay(p.x, p.y, below, &mut r) * 1000.0).round() / 1000.0;
                    let at = |grade: f64| Interval {
                        from,
                        to: from + 1.0,
                        grade,
                        domain: String::new(),
                    };
                    // Read as the Exploration page reads it: below detection at half the limit.
                    lab.push(at(if au < 0.005 { 0.0025 } else { au }));
                    truth.push(at(d.grade(p.x, p.y, below)));
                    from += 1.0;
                }
                (lab, truth)
            })
            .collect()
    }

    pub fn score(seed: u64) -> Row {
        let (p, t1) = crate::sample::project(seed);
        let d = p.district.clone().expect("a district");
        let gold = d.holds_gold();
        let Some(t) = t1 else {
            return Row {
                gold,
                named: false,
                hit: false,
                call: false,
                truth: false,
                metres: 0.0,
                off_ground: false,
            };
        };
        let holes = plan(&crate::sample::nearest_shear(&d, t.0, t.1), t);
        let cut = h12_cutoff(&p);
        let runs = drill(&d, &holes);
        let call = |pick: fn(&(Vec<Interval>, Vec<Interval>)) -> &Vec<Interval>| {
            discovery_test::test(runs.iter().map(|r| ("", pick(r).as_slice())), cut, BAR)
                .discovery()
        };
        Row {
            gold,
            named: true,
            hit: d
                .shoots
                .iter()
                .any(|s| d.footprint_distance(s, t.0, t.1) <= HIT_M),
            call: call(|r| &r.0),
            truth: call(|r| &r.1),
            metres: holes.iter().map(|h| h.length).sum(),
            off_ground: holes.iter().any(|h| {
                !(0.0..=WIDTH).contains(&h.x)
                    || !(0.0..=HEIGHT).contains(&h.y)
                    || d.in_reserve(h.x, h.y)
            }),
        }
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let count = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count();
        let mut metres: Vec<f64> = rows.iter().filter(|r| r.named).map(|r| r.metres).collect();
        metres.sort_by(f64::total_cmp);
        json!({
            "districts": rows.len(),
            "cutoff_g_t": round(h12_cutoff(&Project::company()), 3),
            "bar_g_m": BAR,
            "named": count(&|r| r.named),
            "discovery_named": band(count(&|r| r.named && r.call), count(&|r| r.named)),
            "discovery_gold": band(count(&|r| r.gold && r.named && r.call), count(&|r| r.gold && r.named)),
            "discovery_hit": band(count(&|r| r.hit && r.call), count(&|r| r.hit)),
            "false_discovery": band(count(&|r| !r.gold && r.named && r.call), count(&|r| !r.gold && r.named)),
            "truth_gold": band(count(&|r| r.gold && r.named && r.truth), count(&|r| r.gold && r.named)),
            "agreement": band(count(&|r| r.named && r.call == r.truth), count(&|r| r.named)),
            "metres_median": metres.get(metres.len() / 2).copied(),
            "off_ground": count(&|r| r.off_ground),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored the_saved_scout`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_scout_result_is_what_the_run_gives() {
        let rows: Vec<Row> = SEEDS.map(score).collect();
        let mut now = result_json(&rows);
        now["meaning"] = result().get("meaning").cloned().unwrap_or(Value::Null);
        let now = serde_json::to_string_pretty(&now).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/scout/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fence_cuts_the_shear_at_the_aimed_depth() {
        let p = Project::demo();
        let d = p.district.clone().expect("the sample district");
        let t = crate::sample::first_target(&p).expect("a first target");
        let s = crate::sample::nearest_shear(&d, t.0, t.1);
        let holes = plan(&s, t);
        assert_eq!(holes.len(), 4);
        let (along, _) = s.frame(t.0, t.1);
        for (h, o) in holes.iter().zip(OFFSETS) {
            assert!((h.azimuth - (s.strike() + 270.0).rem_euclid(360.0)).abs() < 1e-9);
            assert_eq!(h.dip, -PLUNGE);
            // Where it meets the shear: on the plane, on its section.
            let reach = h.cut_at * PLUNGE.to_radians().cos();
            let az = h.azimuth.to_radians();
            let (x, y) = (h.x + reach * az.sin(), h.y + reach * az.cos());
            assert!(s.plane_distance(x, y, DEPTH).abs() < 1e-9);
            assert!((s.frame(x, y).0 - (along + o)).abs() < 1e-9);
        }
    }

    #[test]
    fn the_cutoff_is_the_break_even_at_the_processing_defaults() {
        // The scored test keeps the price it was frozen at, whatever the deck says.
        let c = h12_cutoff(&Project::company());
        assert_eq!((c * 1000.0).round(), 460.0, "{c}");
        // A live page follows the company's price deck: a higher price, a lower cut-off.
        assert!(cutoff(&Project::company()) < c);
    }

    #[test]
    fn the_plan_card_lists_the_fence_or_says_why_not() {
        let p = Project::demo();
        let t = crate::sample::first_target(&p).unwrap();
        let h = plan_card(&p, 3, t).into_string();
        assert!(h.contains("Drill plan for T3 (E40)"));
        // Eight columns are wider than the side panel: the table scrolls.
        assert!(h.contains("<div class=\"scroll\"><table class=\"t\"><thead><tr><th>Hole</th>"));
        let d = p.district.clone().unwrap();
        let holes = plan(&crate::sample::nearest_shear(&d, t.0, t.1), t);
        for (k, x) in holes.iter().enumerate() {
            assert!(
                h.contains(&format!(
                    "<td>P{}</td><td class=\"n\">{:.0}</td>",
                    k + 1,
                    x.x
                )),
                "P{}",
                k + 1
            );
        }
        let metres: f64 = holes.iter().map(|h| h.length).sum();
        assert!(h.contains(&format!("{metres:.0} m in all")));
        // The gate: the fence's cost at the Processing page's rate, and H12's chance.
        let rate = crate::processing::Settings::from(&HashMap::new()).drill_usd_m;
        let r = result();
        let k = r["discovery_named"]["k"].as_f64().unwrap();
        let n = r["discovery_named"]["n"].as_f64().unwrap();
        let gate = format!(
            "Drill T3 first: 4 holes, {metres:.0} m, about {} at US${rate:.0}/m. The chance of a discovery is {:.0}%",
            crate::processing::money(metres * rate),
            k / n * 100.0
        );
        assert!(h.contains(&gate), "{gate}");
        let none = plan_card(&Project::company(), 1, t).into_string();
        assert!(none.contains("cannot plan holes on your ground") && !none.contains("P1"));
    }

    #[test]
    fn the_discovery_test_reads_the_loaded_holes() {
        let p = Project::demo();
        let (d, m) = (p.drilling(), p.model());
        let v = discovery_test::test(
            d.holes
                .iter()
                .map(|h| (h.id.as_str(), h.intervals.as_slice())),
            cutoff(&p),
            BAR,
        );
        let (id, i) = v.ranked.first().expect("the sample has intercepts");
        let h = test_card(&p, &d, &m, BAR).into_string();
        let lead = format!(
            "{id} cut {:.0} m at {:.2} g/t from {:.0} m, about ",
            i.length(),
            i.grade,
            i.from
        );
        assert!(h.contains(&lead), "{lead}");
        assert!(h.contains("a discovery. Next: resource drilling"));
        let h = test_card(&p, &d, &m, 1e6).into_string();
        assert!(h.contains("no discovery yet"));
    }

    #[test]
    fn the_checklist_follows_the_loaded_tables() {
        let mut p = Project::demo();
        let q = "Quality of assay data and laboratory tests";
        assert_eq!(jorc(&p, true, q), Some(true));
        assert_eq!(jorc(&p, true, "Geology"), None);
        assert_eq!(jorc(&p, false, "Diagrams"), Some(true));
        assert_eq!(
            jorc(
                &p,
                false,
                "Relationship between mineralisation widths and intercept lengths"
            ),
            Some(false)
        );
        p.tables.retain(|t| t.name != "qaqc");
        assert_eq!(jorc(&p, true, q), Some(false));
    }
}
