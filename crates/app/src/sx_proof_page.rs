//! Engines, Proof E: the SX designer against a published bench battery and
//! published plant designs.

use maud::{html, Markup};
use mine_deck_engines::sx_proof::{self, PREREGISTRATION};
use mine_deck_engines::{cascade, replay::preregistration_hash};

use crate::layout::stat;

fn verdict(passes: bool) -> Markup {
    if passes {
        html! { span class="badge pass" { "passes" } }
    } else {
        html! { span class="badge fail" { "misses" } }
    }
}

pub fn page() -> Markup {
    let bench = sx_proof::bench();
    let plant = sx_proof::plant();
    let slates = sx_proof::aclara(&plant);
    let e1 = bench.predicted.iter().all(|p| p.passes);
    let n_ok = plant.circuits.iter().filter(|c| c.passes).count();
    html! {
        h1 { "Proof E · SX batteries" }
        p.lede {
            "Does the SX designer match real batteries and published plant designs? Three comparisons, each with its inputs and pass mark frozen before the engine was run on them."
        }
        div.stats {
            (stat("Pass mark", if e1 && plant.passes { "Met" } else { "Missed" }, "The bench battery misses on La; the plant designs miss on one of ten circuits"))
            (stat("Pre-registration", "Frozen", &format!("Hash {}, set before the engine ran", preregistration_hash(PREREGISTRATION))))
            (stat("Engines", cascade::ENGINE, "Stage-by-stage solver and Fenske shortcut"))
        }
        div.card style="margin-top:14px" {
            h2 { "E-1 · A 10-stage P507 battery (CETEM, 2016) " (verdict(e1)) }
            p.small { "Ten countercurrent extraction stages, no scrub, equal organic and aqueous flows. The solver uses published P507 equilibrium constants for the ratios between elements, with one acid level fitted so Nd matches its measured " (format!("{:.1}", bench.fitted)) "%. La and Pr are then predicted with nothing else fitted. Pass: within a factor of 1.5." }
            div style="overflow-x:auto" { table.t {
                thead { tr { th { "Element" } th.n { "Predicted extracted" } th.n { "Measured" } th.n { "Ratio" } th { "" } } }
                tbody {
                    @for p in &bench.predicted {
                        tr {
                            td { (p.element) }
                            td.n { (format!("{:.1}%", p.predicted)) }
                            td.n { (format!("{:.1}%", p.measured)) }
                            td.n { (format!("×{:.2}", p.predicted / p.measured)) }
                            td { (verdict(p.passes)) }
                        }
                    }
                }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "E-2 · A 9-product separation plant (Turgeon et al., 2023) " (verdict(plant.passes)) }
            p.small { "Each circuit sized as 2 × the Fenske minimum for 99.5% purity of both products, against the extraction and scrub stages the paper's full simulator needed. Pass: every circuit and the total within a factor of 1.5. " (n_ok) " of " (plant.circuits.len()) " circuits are." }
            div style="overflow-x:auto" {
                table.t {
                    thead { tr { th { "Circuit" } th { "Split" } th.n { "β" } th.n { "Designed" } th.n { "Published" } th.n { "Ratio" } th { "" } } }
                    tbody {
                        @for c in &plant.circuits {
                            tr {
                                td { (c.name) }
                                td { (c.split) }
                                td.n { (format!("{:.2}", c.beta)) }
                                td.n { (c.designed) }
                                td.n { (c.published) }
                                td.n { (format!("×{:.2}", c.designed as f64 / c.published as f64)) }
                                td { (verdict(c.passes)) }
                            }
                        }
                        tr {
                            td { b { "Total" } }
                            td {}
                            td {}
                            td.n { b { (plant.designed) } }
                            td.n { b { (plant.published) } }
                            td.n { (format!("×{:.2}", plant.designed as f64 / plant.published as f64)) }
                            td {}
                        }
                    }
                }
            }
        }
        div.card style="margin-top:14px" {
            h2 { "E-2 · Aclara's plant, two product slates" }
            p.small { "Total mixer-settlers, adding each circuit's strip stages from Turgeon. Weaker evidence: Aclara's split sequence is not published, so Turgeon's is used, cut to the products sold." }
            div style="overflow-x:auto" { table.t {
                thead { tr { th { "Products" } th.n { "Designed" } th.n { "Published" } th.n { "Ratio" } th { "" } } }
                tbody {
                    @for s in &slates {
                        tr {
                            td { (s.name) }
                            td.n { (s.designed) }
                            td.n { (s.published) }
                            td.n { (format!("×{:.2}", s.designed as f64 / s.published as f64)) }
                            td { (verdict(s.passes)) }
                        }
                    }
                }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "How far to trust it" }
            ul.small {
                li { "La is the weak end. The published constants put Pr only 2.2 times more extractable than La; the CETEM battery behaved as if it were about 11 times. Published La-side separation factors for P507 vary most between studies (Ce/La from 1.3 to 13.8). Treat any La or Ce split the deck designs as a first guess until the plant's own distribution ratios are measured." }
                li { "The Pr to Nd ratio holds: with Nd fitted, Pr came within 9% of the measurement." }
                li { "Stage counts run about 15% low overall. Gd/Tb falls furthest short (×0.65): its β is high, so the Fenske minimum is only 6 stages, and doubling it leaves less margin than the paper used." }
                li { "Turgeon's stage counts come from their own simulator, not a running plant, so E-2 compares a shortcut with a fuller model. The CETEM battery's acidity rose along the stages; the solver holds it constant." }
                li { "The 24-stage bench battery the plan named (Blasi et al., 2014) could not be reached, so this proof uses the CETEM battery instead." }
            }
            p.small.muted {
                "Sources: "
                a href="https://doi.org/10.3390/min13060714" { "Turgeon, Boulanger and Bazin (2023), Minerals 13:714" }
                ", Tables 1 and 9; "
                a href="https://www.cetem.gov.br/antigo/images/congressos/2016/CAC00280016.pdf" { "Vera, Scal and Seruff (2016), Hydroprocess 2016" }
                ", Table 2; Aclara trade press, October 2026. Run it with " code { "mine-deck sx" } "."
            }
        }
    }
}
