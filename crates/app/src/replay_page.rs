//! Exploration centre, Proof A: the Selinsing replay, batch by batch.

use maud::{html, Markup};
use mine_deck_engines::replay::{self, Replay};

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
    format!("US${:.0} M", v / 1e6)
}

fn koz(v: f64) -> String {
    format!("{:.0}", v / 1e3)
}

pub fn page() -> Markup {
    let r = replay::run();
    let last = r.batches.last().expect("the replay has batches");
    let (go_at, go_note) = settled(&r, r.go_settles, if last.go { "Go" } else { "No go" });
    let (rt_at, rt_note) = settled(&r, r.route_settles, last.route_name);
    html! {
        h1 { "Proof A · Selinsing replay" }
        p.lede {
            "Monument Mining's public drill releases for the Selinsing mine, run in the order they came out. After each release the deck takes every intercept released so far and makes the call: go or not, and which processing route. The question is how early the calls stop changing, set against what really happened: the mine was built, and its sulphide ore now goes to flotation concentrate."
        }
        div.stats {
            (stat("Go call settles", &go_at, &go_note))
            (stat("Route settles", &rt_at, &rt_note))
            (stat("Pass mark", if r.passes { "Met" } else { "Missed" }, "Go and flotation each settle before the last batch"))
            (stat("Pre-registration", "Frozen", &format!("Hash {}, set before any data was loaded", r.preregistration)))
        }
        div.card {
            h2 { "Batch by batch" }
            p.small.muted {
                "Each row uses every intercept released up to that date. Ounces are E9 " (badge("screen")) " (bootstrap of the intercepts, area of influence per intercept); the route is E17 " (badge("screen")) "; NPV is E24 at the frozen US$1,300/oz. A settle row is marked ◆. Hover a date to see how that release was read."
            }
            div style="overflow-x:auto" {
                table.t {
                    thead { tr {
                        th { "#" } th { "Release" } th.n { "Holes" } th.n { "Intercepts" } th.n { "Grade g/t" } th.n { "Oxide" }
                        th.n { "koz P90" } th.n { "koz P50" } th.n { "koz P10" } th.n { "NPV P50" } th.n { "P(NPV>0)" } th { "Go" } th { "Route" }
                    } }
                    tbody {
                        @for (i, b) in r.batches.iter().enumerate() {
                            tr {
                                td { (i + 1) @if r.go_settles == Some(i) || r.route_settles == Some(i) { " ◆" } }
                                td { a href=(b.release.url) title=(b.release.how_read) { (b.release.date) } }
                                td.n { (b.holes) }
                                td.n { (b.intercepts) }
                                td.n { (format!("{:.2}", b.grade)) }
                                td.n { (format!("{:.0}%", b.oxide * 100.0)) }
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
                ul.small {
                    li { "2008: production decision; a gravity and CIL plant for the oxide ore, commercial production in 2010." }
                    li { "2018 to 2019: feasibility work on the sulphide ore (FEED update 2018, feasibility study February 2019)." }
                    li { "2021 to 2023: flotation plant built; first gold concentrate shipped in 2023." }
                }
                p.small.muted { "From Monument's own release titles and dates; the deck compares its settle batches with these." }
            }
            div.card {
                h2 { "How far to trust it" }
                ul.small {
                    li { "The go call is close to a grade test. Capital scales with plant size under Taylor's rule and has no fixed part, so a small high-grade find pays from the first batch. Frozen as pre-registered; read the first-batch go with that in mind." }
                    li { "Tonnes come from a fixed area of influence per intercept " (badge("assume")) ", and only from Monument's own released holes, not the earlier owners' drilling." }
                    li { "Drill releases carry no metallurgy. The route moves only with depth (oxide above a 40 m base " (badge("assume")) "); the share of gold locked in sulphides in fresh rock is E17's existing Selinsing reading, which leans on the known outcome." }
                    li { "The 2009 tables are images transcribed by hand; the May 2026 release gives a highlight list only, so that batch leans high-grade. Rows whose published width disagrees with their depths are kept as published and flagged in the data." }
                    li { "Later releases label each intercept oxide or sulphide. The frozen rule uses depth, so the labels are not used here." }
                }
            }
        }
    }
}
