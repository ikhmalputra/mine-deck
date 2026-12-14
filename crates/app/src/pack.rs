//! The decision pack (J9): the end of the journey on one printable page.
//! It decides nothing new. Every section reuses the code that makes the
//! answer on its own page, and the board makes the final choice.

use std::collections::HashMap;

use maud::{html, Markup, PreEscaped};

use crate::journey::{self, Step};
use crate::project::Project;
use crate::rules::{Rules, RULES};
use crate::{permits, processing, states};

/// Journey work the deck does not do yet, so the pack lists it as missing.
pub const MISSING: [&str; 1] = [
    "Mining tenements, catchments and Orang Asli land: no public map with a usable licence (J0)",
];

const CSS: &str = "
.pack section{margin:0 0 18px}
.pack h2{margin:18px 0 6px}
.pack .board td{height:34px;border-bottom:1px solid #8a94a6;min-width:160px}
.pack td.hash{font-family:ui-monospace,monospace;font-size:11px;word-break:break-all}
@media print{header,nav,.noprint{display:none!important}body{background:#fff;color:#000}.card{border:1px solid #999;box-shadow:none}}
";

fn trust(s: &Step) -> Markup {
    let class = match s.confidence.level {
        "good" => "pass",
        "fair" => "warn",
        _ => "fail",
    };
    html! {
        p.answer { (s.answer) }
        p { span class={ "pill " (class) } { "Confidence: " (s.confidence.level) } " " (s.confidence.reason) }
        p.small.muted { "Source: " (s.source) ". " a.noprint href=(s.working) { "See the working →" } }
    }
}

/// The open risks: low trust, rules not confirmed, tables changed outside the
/// log, and the journey work still missing.
pub fn risks(p: &Project, steps: &[Step]) -> Vec<String> {
    let rules = Rules::of(p);
    let mut out: Vec<String> = steps
        .iter()
        .filter(|s| s.confidence.level == "low")
        .map(|s| format!("{}: trust is low. {}", s.title, s.confidence.reason))
        .collect();
    out.extend(RULES.iter().filter(|r| !rules.entered(r.key)).map(|r| {
        format!(
            "{}: {}{} is a default, not confirmed. Confirm it with {}.",
            r.label,
            rules.pct(r.key),
            r.unit,
            r.confirm_with
        )
    }));
    let off = p.unlogged();
    if !off.is_empty() {
        out.push(format!(
            "Changed outside the change log: {}.",
            off.join(", ")
        ));
    }
    if !p.drilling().holes.is_empty() && p.model().density.is_none() {
        out.push(format!("Density: {}", crate::exploration::NO_DENSITY));
    }
    out.extend(MISSING.iter().map(|m| format!("Not done yet: {m}.")));
    out
}

/// The next stage for gold: what more drilling is worth against its cost.
fn next_stage(p: &Project) -> Option<String> {
    let (chosen, gs) = journey::valued_route(p);
    let chosen = chosen?;
    let o = processing::run(p, &gs).ok()?;
    let d = journey::drilling(p, &gs, &journey::ore_npvs(p, &gs, &chosen.route, &o))?;
    Some(format!(
        "Perfect knowledge of the deposit would be worth at most {}. {:.0} more holes of {:.0} m would add about {} of value, against a cost of {}.",
        processing::money(d.evpi),
        gs.holes,
        gs.hole_m,
        processing::money(d.evsi.value),
        processing::money(d.cost)
    ))
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let ree = q.get("c").is_some_and(|c| c == "ree");
    let c = if ree { "ree" } else { "gold" };
    let steps = if ree {
        journey::ree_steps(p)
    } else {
        journey::steps(p)
    };
    let spot = if ree {
        journey::ree_target().map(|t| (t.lon, t.lat))
    } else {
        let t = journey::target();
        Some((t.lon, t.lat))
    };
    let state = spot.and_then(|(lon, lat)| states::at(lon, lat));
    let rules = Rules::of(p);
    let risks = risks(p, &steps);
    let log_ok = p.log.verify().is_ok();
    html! {
        style { (PreEscaped(CSS)) }
        div.pack {
            h1 { "Decision pack · " (if ree { "rare earths" } else { "gold" }) }
            p.lede {
                "The end of discovery on one page: the call, how far to trust it, what is missing, and the data behind it. "
                @if p.demo { "This pack is built on the simulated sample district, not on the company's data." }
                @else { "Sections without the company's data say so." }
            }
            nav.tabs.noprint {
                a href="/pack" class=[(!ree).then_some("on")] { "Gold" }
                a href="/pack?c=ree" class=[ree.then_some("on")] { "Rare earths" }
                button type="button" onclick="window.print()" { "Print or save as PDF" }
            }
            section.card {
                h2 { "1. The call" }
                (trust(&steps[4]))
                p { "Go bar: " (format!("{:.0}%", rules.go() * 100.0)) " of outcomes must make money (" (rules.source("go")) ")." }
            }
            section.card {
                h2 { "2. The next stage" }
                p { (steps[4].next) }
                @if !ree { @if let Some(s) = next_stage(p) { p { (s) } } }
            }
            section.card {
                h2 { "3. Where and why" }
                (trust(&steps[0]))
            }
            section.card {
                h2 { "4. Data and QA/QC" }
                (trust(&steps[1]))
            }
            section.card {
                h2 { "5. Resource inputs for the Competent Person" }
                (trust(&steps[2]))
                p { b { "The deck proposes. A Competent Person signs." } " Cut-off 0.5 g/t, " (if p.model().density.is_some() { "density by weathering zone from the core pieces" } else { "one density of 2.6 t/m³" }) ", and the estimator chosen in the Exploration centre." }
            }
            section.card {
                h2 { "6. Route and value" }
                (trust(&steps[3]))
                @if !ree { @if let Some(t) = crate::testwork::plan(p, &crate::route_page::Settings::for_project(p, &p.saved("route"))) {
                    h3 { "Test work plan" }
                    (crate::testwork::table(&t))
                } }
                table.t {
                    thead { tr { th { "Company rule" } th.n { "Value" } th { "Status" } } }
                    tbody {
                        @for r in &RULES {
                            tr { td { (r.label) } td.n { (format!("{}{}", rules.pct(r.key), r.unit)) } td { @if rules.entered(r.key) { "entered" } @else { "default, not confirmed" } } }
                        }
                    }
                }
            }
            section.card {
                h2 { "7. Permit path" }
                @match state {
                    Some(st) => (permits::card(st, c)),
                    None => p { "Not yet: the spot has no state to look up." },
                }
            }
            section.card {
                h2 { "8. Open risks" }
                ul { @for r in &risks { li { (r) } } }
            }
            section.card {
                h2 { "9. Data room" }
                p {
                    @if log_ok { span.pill.pass { "change log verified: " (p.log.entries().len()) " entries" } }
                    @else { span.pill.fail { "the change log does not verify" } }
                    " "
                    a.noprint href="/project/save" { "Download the project file (every table, the log and its hash chain)" }
                }
                @if p.tables.is_empty() {
                    p { "Not yet: no tables are loaded." }
                } @else {
                    table.t {
                        thead { tr { th { "Table" } th.n { "Rows" } th { "SHA-256 of the table as CSV" } } }
                        tbody { @for t in &p.tables { tr { td { (t.name) } td.n { (t.rows.len()) } td.hash { (t.sha256()) } } } }
                    }
                }
            }
            section.card {
                h2 { "The board's choice" }
                p.small.muted { "The deck gives the facts. The board decides: build, find a partner, sell, or drop." }
                table.board { tbody {
                    tr { th { "Choice" } td {} }
                    tr { th { "Signed by" } td {} }
                    tr { th { "Date" } td {} }
                } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(p: &Project, ree: bool) -> String {
        let q: HashMap<String, String> = if ree {
            [("c".to_string(), "ree".to_string())].into()
        } else {
            HashMap::new()
        };
        page(p, &q).into_string()
    }

    #[test]
    fn a_new_companys_pack_shows_its_own_gaps_and_no_demo() {
        let p = Project::company();
        let h = html(&p, false);
        let s = journey::steps(&p);
        for i in [1, 2, 4] {
            assert!(
                h.contains(&maud::html! { (s[i].answer) }.into_string()),
                "step {}",
                i + 1
            );
        }
        assert!(h.contains("Not yet: no tables are loaded."));
        assert!(
            h.contains("Not yet known"),
            "the call says it is not known yet"
        );
        assert!(!h.contains("simulated sample district"));
    }

    #[test]
    fn the_samples_pack_carries_step_fives_call() {
        let p = Project::demo();
        let h = html(&p, false);
        let s = journey::steps(&p);
        assert!(h.contains(&maud::html! { (s[4].answer) }.into_string()));
        assert!(h.contains("simulated sample district"));
        assert!(h.contains("Test work plan") && h.contains("Diagnostic leach"));
        assert!(
            h.contains("Perfect knowledge of the deposit"),
            "the next stage is valued"
        );
        // The pack values drilling on step 5's futures, so both give one figure.
        let (v, gs) = journey::valued_route(&p);
        let o = processing::run(&p, &gs).unwrap();
        let npvs = journey::ore_npvs(&p, &gs, &v.unwrap().route, &o);
        let d = journey::drilling(&p, &gs, &npvs).unwrap();
        let worth = format!(
            "would add about {} of value",
            processing::money(d.evsi.value)
        );
        assert!(h.contains(&worth), "pack lacks {worth}");
        assert!(
            s[4].answer.contains(&processing::money(d.evsi.value)),
            "{}",
            s[4].answer
        );
        let r = html(&p, true);
        let s = journey::ree_steps(&p);
        assert!(r.contains(&maud::html! { (s[4].answer) }.into_string()));
    }

    #[test]
    fn an_unconfirmed_rule_is_an_open_risk_until_it_is_entered() {
        let mut p = Project::demo();
        let steps = journey::steps(&p);
        assert!(risks(&p, &steps).iter().any(|r| r.starts_with("Go bar")));
        p.save_settings(
            crate::rules::PAGE,
            &[("go".to_string(), "85".to_string())].into(),
        );
        assert!(!risks(&p, &steps).iter().any(|r| r.starts_with("Go bar")));
        // The sample weighs core pieces, so density is not an open risk there.
        assert!(!risks(&p, &steps)
            .iter()
            .any(|r| r.contains("No core density")));
        assert!(!risks(&p, &steps)
            .iter()
            .any(|r| r.contains("test-work plan")));
    }

    #[test]
    fn the_data_room_lists_each_tables_hash() {
        let p = Project::demo();
        let h = html(&p, false);
        for t in &p.tables {
            assert!(h.contains(&t.sha256()), "{}", t.name);
        }
        assert!(h.contains("change log verified"));
    }
}
