//! Engines, Proof F: the claim checks on public Malaysian figures.

use maud::{html, Markup};
use mine_deck_engines::claims::{self, Verdict, PREREGISTRATION};
use mine_deck_engines::replay::preregistration_hash;

use crate::layout::stat;

fn verdict(v: Verdict) -> Markup {
    let (class, text) = match v {
        Verdict::Passes => ("badge pass", "passes"),
        Verdict::Inconsistent => ("badge fail", "inconsistent"),
        Verdict::NeedsYearAndScope => ("badge fail", "needs year and scope"),
    };
    html! { span class=(class) { (text) } }
}

fn title(claim: &str) -> &str {
    match claim {
        "selinsing_q4_fy2026" => "Selinsing, Q4 FY2026 gold produced (Monument Mining)",
        "bukit_ibam_tailings" => "Bukit Ibam tailings gold (Borneo Oil)",
        "pahang_gold_output" => "Pahang gold output (Menteri Besar, state assembly)",
        "perak_ree_royalty" => "Perak rare earth royalty (Menteri Besar, state assembly)",
        other => other,
    }
}

pub fn page() -> Markup {
    let findings = claims::check(PREREGISTRATION);
    let rows = claims::rows();
    let met = claims::meets_pass_mark(PREREGISTRATION, &findings);
    html! {
        h1 { "Proof F · Public claim checks" }
        p.lede {
            "Four public figures about Malaysian mines, each checked by redoing the arithmetic that ties its numbers together. A flag is a query, not an accusation: it says which stated numbers disagree, or what the figure leaves out."
        }
        div.stats {
            (stat("Pass mark", if met { "Met" } else { "Missed" }, "Selinsing passes; Bukit Ibam flagged; Pahang output needs a year and scope; Perak passes"))
            (stat("Pre-registration", "Frozen", &format!("Hash {}, set before the figures were loaded", preregistration_hash(PREREGISTRATION))))
            (stat("Engines", claims::ENGINE, "Perak's royalty goes through E24"))
        }
        @for f in &findings {
            div.card style="margin-top:14px" {
                h2 { (title(&f.claim)) " " (verdict(f.verdict)) }
                ul.small { @for l in &f.lines { li { (l) } } }
                div style="overflow-x:auto" {
                    table.t {
                        thead { tr { th { "Stated" } th.n { "Value" } th { "Period" } th { "Scope" } th { "Source's words" } th { "Published" } } }
                        tbody {
                            @for r in rows.iter().filter(|r| r.claim == f.claim) {
                                tr {
                                    td { (r.quantity) }
                                    td.n { (r.value) " " (r.unit) }
                                    td { @if r.period.is_empty() { span.muted { "not stated" } } @else { (r.period) } }
                                    td style="white-space:normal" { @if r.scope.is_empty() { span.muted { "not named" } } @else { (r.scope) } }
                                    td style="white-space:normal" { "“" (r.quote) "”" }
                                    td { a href=(r.url) title=(format!("Read on {}", r.read_on)) { (r.published) } }
                                }
                            }
                        }
                    }
                }
            }
        }
        div.card style="margin-top:14px" {
            h2 { "How far to trust it" }
            ul.small {
                li { "Selinsing's 9,902 oz includes a 603 oz adjustment that Monument does not explain. Without it the plant made 9,299 oz, 6% under tonnes × grade × recovery, so the stated recovery matches only the adjusted total." }
                li { "Bukit Ibam's tonnage and gold are from February 2026 (1.18 Mt); the 1.4 g/t is from December 2026, which speaks of more than 2 Mt. More tonnes with the same gold would make the head grade lower still, so the flag holds either way." }
                li { "Pahang's 720.8 kg was said in December 2024 about \"last year\". It names no operations, so it cannot be set against any one mine's output." }
                li { "Perak's 12% is the flat rate the state applied before its new rates; the sale value it implies is not published, so it cannot be checked against prices." }
            }
        }
    }
}
