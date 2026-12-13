//! Company rules: the policy numbers each client sets for itself. The deck
//! starts with plausible defaults, marks them "not confirmed", and every
//! page that uses one reads it from here. Saving goes through the settings
//! table, so each change lands in the tamper-evident change log.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::economics::Ita;

use crate::project::Project;
use crate::store::num;

/// The settings page the rules are saved under.
pub const PAGE: &str = "rules";

/// One rule: its form key, what it means, its default and its range.
pub struct Rule {
    pub key: &'static str,
    pub label: &'static str,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    /// Written after the value: "%" or " US$/oz".
    pub unit: &'static str,
    pub confirm_with: &'static str,
}

/// The rules, in the order the page shows them.
pub const RULES: [Rule; 8] = [
    Rule {
        key: "gold_royalty",
        label: "Gold royalty, % of revenue",
        default: 5.0,
        min: 0.0,
        max: 30.0,
        unit: "%",
        confirm_with: "the state Lands and Mines Office (PTG)",
    },
    Rule {
        key: "ree_royalty",
        label: "Rare-earth royalty, % of revenue",
        default: 10.0,
        min: 0.0,
        max: 30.0,
        unit: "%",
        confirm_with: "the state Lands and Mines Office (PTG)",
    },
    Rule {
        key: "ita_share",
        label: "Investment tax allowance, % of capital spent",
        // Malaysia's standard ITA: 60% of capital against 70% of income.
        default: 60.0,
        min: 0.0,
        max: 100.0,
        unit: "%",
        confirm_with: "a tax adviser (ECER projects may get 100%)",
    },
    Rule {
        key: "ita_offset",
        label: "Tax allowance set against up to this % of statutory income",
        default: 70.0,
        min: 0.0,
        max: 100.0,
        unit: "%",
        confirm_with: "a tax adviser (ECER projects may get 100%)",
    },
    Rule {
        key: "go",
        label: "Go bar: % of outcomes that must be profitable",
        default: 90.0,
        min: 50.0,
        max: 100.0,
        unit: "%",
        confirm_with: "your board",
    },
    // The gold price deck. Defaults are 2026 study decks; see docs/Price deck plan.md.
    Rule {
        key: "gold_low",
        label: "Gold price deck, low, US$/oz",
        default: 3100.0,
        min: 500.0,
        max: 20000.0,
        unit: " US$/oz",
        confirm_with: "your board (default: the Fenn-Gib PFS deck, 2026)",
    },
    Rule {
        key: "gold_base",
        label: "Gold price deck, base, US$/oz",
        default: 3650.0,
        min: 500.0,
        max: 20000.0,
        unit: " US$/oz",
        confirm_with:
            "your board (default: the Lemhi FS base, 2026; spot was about 3,667 on 2 Dec 2026)",
    },
    Rule {
        key: "gold_high",
        label: "Gold price deck, high, US$/oz",
        default: 4350.0,
        min: 500.0,
        max: 20000.0,
        unit: " US$/oz",
        confirm_with: "your board (default: the Lemhi FS upside, 2026)",
    },
];

/// The rules of one project: saved values over the defaults.
pub struct Rules {
    saved: HashMap<String, String>,
}

impl Rules {
    pub fn of(p: &Project) -> Rules {
        Rules {
            saved: p.saved(PAGE),
        }
    }

    /// The defaults, for code that has no project.
    pub fn defaults() -> Rules {
        Rules {
            saved: HashMap::new(),
        }
    }

    fn rule(key: &str) -> &'static Rule {
        RULES.iter().find(|r| r.key == key).expect("a known rule")
    }

    /// The client's value, if it is a number in range.
    fn entry(&self, key: &str) -> Option<f64> {
        let r = Self::rule(key);
        self.saved
            .get(key)
            .and_then(|v| num(v))
            .filter(|v| (r.min..=r.max).contains(v))
    }

    /// True once the client has entered a usable value.
    pub fn entered(&self, key: &str) -> bool {
        self.entry(key).is_some()
    }

    /// The value, in the rule's unit: the client's, else the default.
    pub fn pct(&self, key: &str) -> f64 {
        self.entry(key).unwrap_or(Self::rule(key).default)
    }

    pub fn gold_royalty_pct(&self) -> f64 {
        self.pct("gold_royalty")
    }

    pub fn ree_royalty_pct(&self) -> f64 {
        self.pct("ree_royalty")
    }

    pub fn ita(&self) -> Ita {
        Ita {
            share: self.pct("ita_share") / 100.0,
            offset: self.pct("ita_offset") / 100.0,
        }
    }

    /// The gold price deck: low, base and high, US$/oz.
    pub fn gold_deck(&self) -> [f64; 3] {
        ["gold_low", "gold_base", "gold_high"].map(|k| self.pct(k))
    }

    /// The gold price spread (log-normal sigma) that puts the deck's low and
    /// high at the 10th and 90th percentiles, whichever way round they are.
    pub fn gold_price_sd(&self) -> f64 {
        let [l, _, h] = self.gold_deck();
        (h / l).ln().abs() / (2.0 * 1.2816)
    }

    /// The share of outcomes that must be profitable for a "Go", 0–1.
    pub fn go(&self) -> f64 {
        self.pct("go") / 100.0
    }

    /// How a page names the source of a rule's value.
    pub fn source(&self, key: &str) -> &'static str {
        if self.entered(key) {
            "set in Company rules"
        } else {
            "default, not confirmed: set yours in Company rules"
        }
    }
}

/// The Company rules tab of the Data centre.
pub fn page(p: &Project) -> Markup {
    let rules = Rules::of(p);
    let last = p
        .log
        .entries()
        .iter()
        .rev()
        .map(|e| &e.event)
        .find(|c| c.table == "settings" && c.detail == format!("{PAGE} page"));
    html! {
        div.card {
            h2 style="margin:0" { "Company rules" }
            p.small.muted { "The policy numbers behind the value and the call. The deck starts with plausible defaults, marked not confirmed. Enter yours, and every page uses them. Each save is written to the change log." }
            @if let Some(c) = last {
                p.small { "Last saved " (c.at.get(..10).unwrap_or(&c.at)) " UTC, change log entry " (c.seq) "." }
            }
            form method="post" action="/settings" {
                input type="hidden" name="tab" value=(PAGE);
                table.t {
                    thead { tr { th { "Rule" } th.n { "Value" } th { "Status" } th { "Confirm with" } } }
                    tbody {
                        @for r in &RULES {
                            tr {
                                td { label for={"rule-" (r.key)} { (r.label) } }
                                td.n {
                                    input id={"rule-" (r.key)} type="number" name=(r.key) step="any" min=(r.min) max=(r.max)
                                        value=(rules.pct(r.key)) style="width:7em";
                                }
                                td {
                                    @if rules.entered(r.key) {
                                        span.pill.pass { "entered" }
                                    } @else {
                                        span.pill.warn { "default, not confirmed" }
                                    }
                                }
                                td.small { (r.confirm_with) }
                            }
                        }
                    }
                }
                p { button type="submit" { "Save the rules" } }
            }
            p.small.muted { "Saving stores every value shown, so a default you keep becomes yours. A value outside its range is ignored and the default stays." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processing;

    fn with(kv: &[(&str, &str)]) -> Project {
        let mut p = Project::demo();
        let f: HashMap<String, String> = kv
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        p.save_settings(PAGE, &f);
        p
    }

    /// At US$3,600/oz the sample's pit makes a taxable profit, so every rule bites.
    fn gold_npv(p: &Project) -> f64 {
        let q = HashMap::from([("price".to_string(), "3600".to_string())]);
        let s = processing::Settings::for_project(p, &q);
        processing::run(p, &s).expect("demo runs").base_npv
    }

    #[test]
    fn defaults_hold_until_the_client_enters_a_number_in_range() {
        let r = Rules::of(&Project::company());
        assert_eq!(r.gold_royalty_pct(), 5.0);
        assert_eq!(r.go(), 0.9);
        assert_eq!(
            r.ita(),
            Ita {
                share: 0.6,
                offset: 0.7
            }
        );
        assert!(!r.entered("go"));
        let r = Rules::of(&with(&[
            ("go", "80"),
            ("gold_royalty", "abc"),
            ("ree_royalty", "99"),
        ]));
        assert_eq!(r.go(), 0.8);
        assert!(r.entered("go"));
        assert_eq!(r.gold_royalty_pct(), 5.0, "not a number: the default stays");
        assert_eq!(r.ree_royalty_pct(), 10.0, "out of range: the default stays");
        assert!(!r.entered("ree_royalty"));
    }

    #[test]
    fn saving_the_rules_is_logged() {
        let p = with(&[("go", "80")]);
        let c = p.log.last("settings").expect("logged");
        assert_eq!(c.detail, "rules page");
        assert!(page(&p)
            .into_string()
            .contains(&format!("change log entry {}", c.seq)));
    }

    #[test]
    fn the_gold_royalty_rule_moves_the_npv_and_the_royalty_audit() {
        let low = with(&[("gold_royalty", "2")]);
        let high = with(&[("gold_royalty", "15")]);
        assert!(gold_npv(&low) > gold_npv(&high));
        assert_eq!(
            processing::Settings::for_project(&high, &HashMap::new()).royalty_pct,
            15.0
        );
        let gold = crate::assure_pages::rates(&high)
            .into_iter()
            .find(|r| r.mineral == "gold")
            .expect("a gold rate");
        assert_eq!(
            gold.rule,
            mine_deck_engines::royalty::RateRule::Flat { bp: 1500 }
        );
        assert!(gold.confirmed);
    }

    #[test]
    fn a_page_slider_still_overrides_the_rule_for_a_what_if() {
        let p = with(&[("gold_royalty", "15")]);
        let q: HashMap<String, String> = [("royalty".to_string(), "3".to_string())].into();
        assert_eq!(processing::Settings::for_project(&p, &q).royalty_pct, 3.0);
    }

    #[test]
    fn the_price_deck_sets_every_gold_price_until_a_slider_moves_it() {
        let none = HashMap::new();
        let prices = |p: &Project, q: &HashMap<String, String>| {
            (
                processing::Settings::for_project(p, q).price,
                crate::route_page::Settings::for_project(p, q).price,
            )
        };
        let p = Project::demo();
        assert_eq!(prices(&p, &none), (3650.0, 3650.0));
        assert_eq!(crate::journey::valued_route(&p).1.price, 3650.0);
        let p = with(&[
            ("gold_low", "2000"),
            ("gold_base", "3000"),
            ("gold_high", "4000"),
        ]);
        assert_eq!(prices(&p, &none), (3000.0, 3000.0));
        let sd = processing::Settings::for_project(&p, &none).price_sd;
        assert!((sd - 2f64.ln() / (2.0 * 1.2816)).abs() < 1e-4, "{sd}");
        let q: HashMap<String, String> = [("price", "2800"), ("price_sd", "20")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(prices(&p, &q), (2800.0, 2800.0));
        assert_eq!(processing::Settings::for_project(&p, &q).price_sd, 0.2);
    }

    #[test]
    fn the_price_spread_does_not_care_which_end_is_low() {
        let a = with(&[("gold_low", "2000"), ("gold_high", "4000")]);
        let b = with(&[("gold_low", "4000"), ("gold_high", "2000")]);
        let sd = |p: &Project| processing::Settings::for_project(p, &HashMap::new()).price_sd;
        assert_eq!(sd(&a), sd(&b));
        assert!(sd(&a) > 0.0);
    }

    #[test]
    fn a_price_rule_reads_in_dollars_in_the_pack() {
        let p = Project::demo();
        let r = crate::pack::risks(&p, &[]);
        assert!(r.iter().any(|r| r.contains("3650 US$/oz")), "{r:?}");
    }

    #[test]
    fn the_tax_allowance_rule_moves_the_npv() {
        let none = with(&[("ita_share", "0")]);
        let full = with(&[("ita_share", "100"), ("ita_offset", "100")]);
        assert!(gold_npv(&full) > gold_npv(&none));
    }

    #[test]
    fn the_ree_rules_reach_the_rare_earth_page() {
        let p = with(&[("ree_royalty", "20"), ("go", "60")]);
        let s =
            crate::ree_page::Settings::from(&HashMap::new(), true).with_rules(&p, &HashMap::new());
        assert_eq!(s.royalty, 0.2);
        assert_eq!(s.go, 0.6);
    }

    #[test]
    fn one_go_bar_for_the_deck_and_the_processing_page() {
        let sm = |p: f64| mine_deck_engines::economics::NpvSummary {
            p_positive: p,
            ..mine_deck_engines::economics::summarise(&[1.0, 2.0, 3.0]).expect("a summary")
        };
        assert_eq!(processing::verdict(Some(sm(0.85)), 0.9).0, "Sample more");
        assert_eq!(processing::verdict(Some(sm(0.85)), 0.8).0, "Go");
        assert_eq!(processing::verdict(Some(sm(0.3)), 0.8).0, "Stop");
        // The deck's step 5 reads the same rule. Drilling is made too dear to
        // pay, so the call rests on the Go bar alone. At US$3,800/oz the pit
        // makes money in 69% of outcomes.
        let call = |go: &str| {
            let mut p = with(&[("go", go)]);
            let dear: HashMap<String, String> = [
                ("drill_usd_m", "600"),
                ("holes", "60"),
                ("hole_m", "400"),
                ("price", "3800"),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
            p.save_settings("gold", &dear);
            crate::journey::steps(&p)[4].answer.clone()
        };
        // A Go is softened to "Promising" while an earlier step is low (journey::steps).
        assert!(call("50").starts_with("Promising"), "{}", call("50"));
        assert!(call("90").starts_with("Test more"), "{}", call("90"));
    }
}
