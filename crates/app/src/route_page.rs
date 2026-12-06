//! Processing centre, gold route tab: rank the six gold routes for an ore
//! profile, and the back-test on the four Pahang gold mines.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::route::{self, OreProfile, PAHANG_CASES};

use crate::layout::{badge, slider, stat};
use crate::store::num;

pub struct Settings {
    pub ore: OreProfile,
    pub price: f64,
    pub social: f64,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        Settings {
            ore: OreProfile {
                name: "This ore",
                oxide: g("oxide", 40.0).clamp(0.0, 100.0) / 100.0,
                sulphide_hosted: g("sulph", 30.0).clamp(0.0, 100.0) / 100.0,
                pri: g("pri", 0.3).max(0.0),
                grg: g("grg", 25.0).clamp(0.0, 100.0) / 100.0,
                grade: g("grade", 1.5).max(0.0),
                no_cyanide: q.contains_key("nocn"),
            },
            price: g("price", 3600.0),
            social: g("social", 15.0).max(0.0) / 100.0,
        }
    }
}

fn preset_href(o: &OreProfile) -> String {
    format!(
        "/processing?tab=route&oxide={:.0}&sulph={:.0}&pri={}&grg={:.0}&grade={}{}",
        o.oxide * 100.0,
        o.sulphide_hosted * 100.0,
        o.pri,
        o.grg * 100.0,
        o.grade,
        if o.no_cyanide { "&nocn=on" } else { "" }
    )
}

pub fn page(q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let o = s.ore;
    html! {
        form.live action="/processing" {
            input type="hidden" name="tab" value="route";
            div.grid.side {
                div {
                    div.card {
                        h2 { "Ore profile" }
                        p.small.muted { "Load a Pahang mine as its public description reads, or set your own:" }
                        div.row style="margin-bottom:8px" {
                            @for c in &PAHANG_CASES { a.btn.sec href=(preset_href(&c.profile)) { (c.profile.name) } }
                        }
                        (slider("oxide", "Oxide share of the feed", o.oxide * 100.0, 0.0, 100.0, 1.0, "%"))
                        (slider("sulph", "Gold locked in sulphides", o.sulphide_hosted * 100.0, 0.0, 100.0, 1.0, "%"))
                        (slider("pri", "Preg-robbing index (PRI)", o.pri, 0.0, 2.0, 0.05, ""))
                        (slider("grg", "Gravity-recoverable gold (GRG)", o.grg * 100.0, 0.0, 80.0, 1.0, "%"))
                        (slider("grade", "Head grade", o.grade, 0.3, 8.0, 0.05, "g/t"))
                        label.ctl { span.cl { "No cyanide allowed on site" } input type="checkbox" name="nocn" checked[o.no_cyanide]; }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (slider("price", "Gold price", s.price, 1000.0, 5000.0, 25.0, "US$/oz"))
                        (slider("social", "Weight for no cyanide on site", s.social * 100.0, 0.0, 50.0, 1.0, "%"))
                        p.small.muted { "Pahang's social licence makes cyanide-free routes worth more than their cash alone. PMC sets this weight; 0 scores on cash only." }
                    }
                }
                div.out #route { (results(&s)) }
            }
        }
    }
}

fn results(s: &Settings) -> Markup {
    let ranked = route::select(&s.ore, s.price, s.social);
    let top = &ranked[0];
    let bt = route::back_test(s.price, s.social);
    let hits = bt.iter().filter(|b| b.2).count();
    let robust: Vec<f64> = bt
        .iter()
        .map(|(c, _, _)| route::robustness(c, s.price, s.social, 1000, 7))
        .collect();
    let tips = route::tipping_points(&s.ore, s.price, s.social);
    html! {
        div.stats {
            (stat("Recommended route", top.route.short, top.route.name))
            (stat("Recovery", &format!("{:.0}%", top.recovery * 100.0), "screening model"))
            (stat("Net after opex", &format!("US${:.0}/t", top.net_per_tonne), &format!("at US${:.0}/oz", s.price)))
            (stat("Pahang back-test", &format!("{hits} of 4"), "mines where the selector picks the route they built"))
        }
        div.card {
            div.row style="justify-content:space-between" { h2 style="margin:0" { "All six routes, ranked" } span.small.muted { "E17 route selection" (badge("screen")) } }
            table.t {
                thead { tr { th { "#" } th { "Route" } th.n { "Recovery" } th.n { "Net US$/t" } th.n { "Capex US$/t·yr" } th.n { "Score" } th { "Why" } } }
                tbody {
                    @for (i, v) in ranked.iter().enumerate() {
                        tr style=[v.excluded.as_ref().map(|_| "opacity:.55")] {
                            td { (i + 1) }
                            td { b { (v.route.short) } div.small.muted { (v.route.name) } }
                            td.n { (format!("{:.0}%", v.recovery * 100.0)) }
                            td.n { (format!("{:.0}", v.net_per_tonne)) }
                            td.n { (format!("{:.0}", v.route.capex_per_tpa)) }
                            td.n { @if v.excluded.is_some() { "–" } @else { (format!("{:.0}", v.score)) } }
                            td.small.wrap {
                                @if let Some(x) = &v.excluded { span.pill.fail { "screened out" } " " (x) br; }
                                (v.reasons.join(" · "))
                            }
                        }
                    }
                }
            }
            p.small.muted { "Hard screens first, then score = net US$/t × (1 + no-cyanide weight) − 12% of capital per annual tonne. Recovery models are screening grade; the preg-robbing response follows the cited study (recovery from over 85% to under 40% as PRI reaches 1.3–1.6). Unit costs are scenario inputs until PMC's or a study's replace them." }
        }
        div.card style="margin-top:14px" {
            h2 { "How far this answer can move" }
            p.small.muted { "Each input swept across its range with the others held: the nearest value at which " b { (top.route.short) } " stops being the recommendation. A pick far from every tipping point is safe to act on; one close to a tipping point needs that input measured first." }
            table.t {
                thead { tr { th { "Input" } th.n { "Now" } th.n { "Pick changes at" } th { "Becomes" } th.n { "Margin" } } }
                tbody {
                    @for t in &tips {
                        @let pct = matches!(t.input, "Oxide share" | "Gold in sulphides" | "Gravity-recoverable gold");
                        @let f = |v: f64| if pct { format!("{:.0}%", v * 100.0) } else { format!("{v:.2}") };
                        tr {
                            td { (t.input) }
                            td.n { (f(t.now)) }
                            td.n { @match t.at { Some(v) => (f(v)), None => span.muted { "never, across its range" } } }
                            td { (t.becomes.unwrap_or("")) }
                            td.n { @if let Some(v) = t.at { @let m = (v - t.now).abs(); @let close = if pct { m < 0.1 } else { m / t.now.abs().max(0.1) < 0.2 }; span class={"pill " (if close { "warn" } else { "pass" })} { @if pct { (format!("{:.0} pts", m * 100.0)) } @else { (format!("{m:.2}")) } } } }
                        }
                    }
                }
            }
        }
        div.card style="margin-top:14px" {
            div.row style="justify-content:space-between" { h2 style="margin:0" { "Back-test: the four Pahang gold mines" } span.small.muted { "proof test B" (badge("ref")) } }
            table.t {
                thead { tr { th { "Mine" } th { "Public record" } th { "Built" } th { "Selector picks" } th { "" } th.n { "Holds in" } } }
                tbody {
                    @for ((c, v, hit), rb) in bt.iter().zip(&robust) {
                        tr {
                            td.wrap { b { (c.profile.name) } div.small.muted { (format!("oxide {:.0}% · sulphide {:.0}% · PRI {} · GRG {:.0}% · {} g/t{}", c.profile.oxide * 100.0, c.profile.sulphide_hosted * 100.0, c.profile.pri, c.profile.grg * 100.0, c.profile.grade, if c.profile.no_cyanide { " · no cyanide" } else { "" })) } }
                            td.small.wrap { (c.described) }
                            td { (c.actual.iter().map(|k| route::ROUTES.iter().find(|r| r.key == *k).map_or("", |r| r.short)).collect::<Vec<_>>().join(" or ")) }
                            td { (v.route.short) }
                            td { @if *hit { span.pill.pass { "match" } } @else { span.pill.fail { "miss" } } }
                            td.n { span class={"pill " (if *rb >= 0.9 { "pass" } else if *rb >= 0.7 { "warn" } else { "fail" })} { (format!("{:.0}%", rb * 100.0)) } }
                        }
                    }
                }
            }
            p.small.muted { b { "Holds in" } ": the share of 1,000 plausible profiles around each reading (" (route::PROFILE_SPREAD) ") for which the selector still picks the route the mine built. It answers the fair objection that the profiles are our reading: the picks do not hang on the exact numbers. " "The ore profiles are our reading of each mine's public description, not measured values; PMC's metallurgists should replace them with testwork. The test runs in CI at US$3,600/oz with a 15% no-cyanide weight; here it runs at the price and weight you set, so you can see where the answer would change." }
        }
    }
}
