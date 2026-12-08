//! Exploration centre, Proof A: the Selinsing replay, batch by batch.

use maud::{html, Markup};
use mine_deck_engines::replay::{
    self, Replay, PREREGISTRATION, PREREGISTRATION_V2, PREREGISTRATION_V3,
};

use crate::layout::{badge, stat};

fn settled(r: &Replay, at: Option<usize>, what: &str) -> (String, String) {
    match at {
        Some(i) => {
            let b = &r.batches[i];
            (
                format!("Batch {} of {}", i + 1, r.batches.len()),
                format!("{what} from {}, after {} holes", b.release.date, b.holes),
            )
        }
        None => ("Never".into(), String::new()),
    }
}

fn money(v: f64) -> String {
    let m = (v / 1e6).round();
    format!("{}US${:.0} M", if m < 0.0 { "−" } else { "" }, m.abs())
}

fn koz(v: f64) -> String {
    format!("{:.0}", v / 1e3)
}

/// What the company did, from its own release titles and dates.
pub fn happened() -> Markup {
    html! {
        ul.small {
            li { "2008: production decision; a gravity and CIL plant for the oxide ore, commercial production in 2010." }
            li { "February 2014: Monument picks a flotation concentrate route for the sulphide ore." }
            li { "2018 to 2019: feasibility work on the sulphide ore (FEED update 2018, feasibility study February 2019)." }
            li { "2021 to 2023: flotation plant built; first gold concentrate shipped in 2023." }
        }
    }
}

pub fn page() -> Markup {
    let r = replay::run(PREREGISTRATION_V3);
    let v2 = replay::run(PREREGISTRATION_V2);
    let v1 = replay::run(PREREGISTRATION);
    // "go batch 1, flotation batch 9 of 17"
    let short = |x: &Replay| {
        let at = |i: Option<usize>| i.map_or("never".into(), |i| format!("batch {}", i + 1));
        format!(
            "Go {}, route {} of {}",
            at(x.go_settles),
            at(x.route_settles),
            x.batches.len()
        )
    };
    let last = r.batches.last().expect("the replay has batches");
    let (go_at, go_note) = settled(&r, r.go_settles, if last.go { "Go" } else { "No go" });
    let (rt_at, rt_note) = settled(&r, r.route_settles, last.route_name);
    html! {
        h1 { "Proof A · Selinsing replay" }
        p.lede {
            "Monument Mining's public drill and metallurgical test-work releases for the Selinsing mine, run in the order they came out. After each release the deck takes every intercept and every recovery figure released so far and makes the call: go or not, and which processing route. The question is how early the calls stop changing, set against what really happened: the mine was built, and its sulphide ore now goes to flotation concentrate."
        }
        div.stats {
            (stat("Go call settles", &go_at, &go_note))
            (stat("Route settles", &rt_at, &rt_note))
            (stat("Pass mark", if r.passes { "Met" } else { "Missed" }, "Go and flotation each settle before the last batch"))
            (stat("Version 2", &short(&v2), "Flat capital per tonne of capacity and no mining cost, so the go call could not fail"))
            (stat("Version 1", &short(&v1), "Drill releases only, sulphide share 0.85"))
            (stat("Pre-registration", "Frozen", &format!("Version 3, hash {}: a sensitivity version, chosen after versions 1 ({}) and 2 ({}) were seen and frozen before it ran", r.preregistration, v1.preregistration, v2.preregistration)))
        }
        div.card {
            h2 { "Batch by batch" }
            p.small.muted {
                "Each row uses every intercept released up to that date. Ounces are E9 " (badge("screen")) " (bootstrap of the intercepts, area of influence per intercept); the route is E17 " (badge("screen")) "; NPV is E24 at the frozen US$1,300/oz, with plant and mine capital and mining cost from the USBM cost models (Camm 1991), escalated to 2019 by US CPI-U. Test-work rows add no holes; they move only the fresh-rock sulphide share, which starts at a neutral 0.5 and becomes the mean of the shares the recoveries imply under E17. A settle row is marked ◆. Hover a date to see how that release was read."
            }
            div style="overflow-x:auto" {
                table.t {
                    thead { tr {
                        th { "#" } th { "Release" } th.n { "Holes" } th.n { "Intercepts" } th.n { "Grade g/t" } th.n { "Oxide" } th.n { "Fresh sulph." }
                        th.n { "koz P90" } th.n { "koz P50" } th.n { "koz P10" } th.n { "NPV P50" } th.n { "P(NPV>0)" } th { "Go" } th { "Route" }
                    } }
                    tbody {
                        @for (i, b) in r.batches.iter().enumerate() {
                            tr {
                                td { (i + 1) @if r.go_settles == Some(i) || r.route_settles == Some(i) { " ◆" } }
                                td { a href=(b.release.url) title=(b.release.how_read) { (b.release.date) } @if b.testwork { " " (badge("test work")) } }
                                td.n { (b.holes) }
                                td.n { (b.intercepts) }
                                td.n { (format!("{:.2}", b.grade)) }
                                td.n { (format!("{:.0}%", b.oxide * 100.0)) }
                                td.n { (format!("{:.2}", b.fresh_sulphide)) }
                                td.n { (koz(b.oz_p90)) }
                                td.n { (koz(b.oz_p50)) }
                                td.n { (koz(b.oz_p10)) }
                                td.n { (money(b.npv_p50)) }
                                td.n { (format!("{:.0}%", b.p_npv_positive * 100.0)) }
                                td { span class=(if b.go { "badge pass" } else { "badge fail" }) { (if b.go { "go" } else { "no go" }) } }
                                td { (b.route_name) }
                            }
                        }
                    }
                }
            }
        }
        div.grid style="grid-template-columns:repeat(auto-fit,minmax(320px,1fr));margin-top:14px" {
            div.card {
                h2 { "What really happened" }
                (happened())
                p.small.muted { "From Monument's own release titles and dates; the deck compares its settle batches with these." }
            }
            div.card {
                h2 { "How far to trust it" }
                ul.small {
                    li { "Costs come from Camm's 1989 USBM models " (badge("assume")) ": no plant or mine is costed below Camm's smallest (500 short tons a day), which is the fixed part; the strip ratio is Camm's base case of 1:1, not Selinsing's pit; costs are escalated by US consumer prices because Camm's Marshall & Swift index is not public. Version 3 was chosen after versions 1 and 2 were seen, so it is a sensitivity, not a blind test." }
                    li { "Tonnes come from a fixed area of influence per intercept " (badge("assume")) ", and only from Monument's own released holes, not the earlier owners' drilling." }
                    li { "Drill releases carry no metallurgy, so between test-work releases the route moves only with depth (oxide above a 40 m base " (badge("assume")) "). Version 1 used E17's Selinsing sulphide share of 0.85, which leans on the known outcome; version 2 starts neutral and learns it from the recoveries." }
                    li { "The test-work figures are flotation recoveries only, mostly on Buffalo Reef samples next door; Monument published no direct cyanidation figure on fresh ore. Concentrate-treatment and plant recoveries are left out, each with its reason in the data." }
                    li { "The 2009 tables are images transcribed by hand; the May 2026 release gives a highlight list only, so that batch leans high-grade. Rows whose published width disagrees with their depths are kept as published and flagged in the data." }
                    li { "Later releases label each intercept oxide or sulphide. The frozen rule uses depth, so the labels are not used here." }
                }
            }
        }
    }
}
