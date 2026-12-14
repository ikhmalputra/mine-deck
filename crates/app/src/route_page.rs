//! Processing centre, gold route tab: rank the six gold routes for an ore
//! profile, and the back-test on the four Pahang gold mines.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::route::{self, Diagnostic, OreProfile, PAHANG_CASES};

use crate::layout::{badge, slider, stat};
use crate::project::Project;
use crate::rules::Rules;
use crate::store::num;

#[derive(Clone)]
pub struct Settings {
    pub ore: OreProfile,
    pub price: f64,
    pub social: f64,
    /// A diagnostic leach, when one is entered.
    pub diag: Option<Diagnostic>,
    /// Cost a sample of each test the planner weighs, US$, in `testwork::Test::ALL` order.
    pub test_cost: [f64; 3],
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
            price: g("price", Rules::defaults().gold_deck()[1]),
            social: g("social", 15.0).max(0.0) / 100.0,
            diag: q.contains_key("diag").then(|| Diagnostic {
                direct: g("dl_direct", 85.0).max(0.0),
                preg_robbed: g("dl_preg", 5.0).max(0.0),
                carbonate: g("dl_carb", 3.0).max(0.0),
                sulphide: g("dl_sulph", 5.0).max(0.0),
                locked: g("dl_locked", 2.0).max(0.0),
            }),
            test_cost: crate::testwork::Test::ALL.map(|t| g(t.key(), t.default_cost()).max(0.0)),
        }
    }

    /// The settings for this project: the price starts at its deck's base,
    /// and a drilled project's grade and oxide share at what its holes show.
    pub fn for_project(p: &Project, q: &HashMap<String, String>) -> Self {
        let mut s = Settings::from(q);
        if !q.contains_key("price") {
            s.price = Rules::of(p).gold_deck()[1];
        }
        if p.drilling().holes.len() >= crate::journey::MIN_HOLES {
            if !q.contains_key("grade") {
                // Step 3's middle grade above 0.5 g/t.
                let reals = crate::exploration::realisations(&p.model(), 0.5, 2.6, 0.08, 0.15);
                let mut g: Vec<f64> = reals.iter().map(|r| r.grade).collect();
                g.sort_by(f64::total_cmp);
                if !g.is_empty() {
                    s.ore.grade = mine_deck_engines::economics::percentile(&g, 0.5);
                }
            }
            let types = crate::testwork::ore_types(p, 0.5);
            if !q.contains_key("oxide") && !types.is_empty() {
                s.ore.oxide = types.iter().find(|t| t.0 == "oxide").map_or(0.0, |t| t.1);
            }
        }
        s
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

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::for_project(p, q);
    let o = s.ore;
    html! {
        form.live action="/processing" {
            input type="hidden" name="tab" value="route";
            div.row style="margin-bottom:10px" { button.sec formaction="/settings" formmethod="post" { "Save as my settings" } span.small.muted { "This page and the journey will start from them." } }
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
                        h2 { "Diagnostic leach" }
                        label.ctl { span.cl { "Use a measured deportment" } input type="checkbox" name="diag" checked[s.diag.is_some()]; }
                        @let d = s.diag.unwrap_or(Diagnostic { direct: 85.0, preg_robbed: 5.0, carbonate: 3.0, sulphide: 5.0, locked: 2.0 });
                        @if s.diag.is_some() {
                            (slider("dl_direct", "Direct cyanide (free gold)", d.direct, 0.0, 100.0, 0.5, "%"))
                            (slider("dl_preg", "Only with carbon (preg-robbed)", d.preg_robbed, 0.0, 100.0, 0.5, "%"))
                            (slider("dl_carb", "After HCl (in carbonates)", d.carbonate, 0.0, 100.0, 0.5, "%"))
                            (slider("dl_sulph", "After HNO₃ (in sulphides)", d.sulphide, 0.0, 100.0, 0.5, "%"))
                            (slider("dl_locked", "Residue (in silicates)", d.locked, 0.0, 100.0, 0.5, "%"))
                            @let tot = d.direct + d.preg_robbed + d.carbonate + d.sulphide + d.locked;
                            p.small.muted { "Stages sum to " (format!("{tot:.1}%")) @if (tot - 100.0).abs() > 0.5 { " and are scaled to 100%" } ". The measured sulphide and carbonate shares replace the sulphide slider, and no route may recover more than its stages can reach: cyanide alone the free gold, carbon also the preg-robbed, oxidation or a concentrate everything but the silicate-locked." }
                        } @else {
                            p.small.muted { "Tick to enter the lab's sequential leach (direct cyanide, CIL, HCl, HNO₃, residue). It replaces the reading of a public description with a measurement, and caps each route's recovery at what the deportment allows." }
                        }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (slider("price", "Gold price", s.price, 1000.0, 5000.0, 25.0, "US$/oz"))
                        (slider("social", "Weight for no cyanide on site", s.social * 100.0, 0.0, 50.0, 1.0, "%"))
                        p.small.muted { "Pahang's social licence makes cyanide-free routes worth more than their cash alone. PMC sets this weight; 0 scores on cash only." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Lab test costs " (badge("assume")) }
                        @for (t, c) in crate::testwork::Test::ALL.iter().zip(s.test_cost) {
                            (slider(t.key(), &format!("{}, a sample", t.name()), c, 0.0, 20000.0, 100.0, "US$"))
                        }
                        p.small.muted { "Assumed: no public lab price list was found. Enter your lab's quote." }
                    }
                }
                div.out #route { (results(&s)) (plan_card(p, &s)) }
            }
        }
    }
}

/// The test-work plan (E43) for the route these settings pick.
fn plan_card(p: &Project, s: &Settings) -> Markup {
    html! {
        div.card style="margin-top:14px" {
            div.row style="justify-content:space-between" { h2 style="margin:0" { "Test work plan" } span.small.muted { (crate::testwork::ENGINE) (badge("screen")) } }
            @match crate::testwork::plan(p, s) {
                Some(plan) => {
                    p { @match plan.best() { Some(r) => (r.sentence()), None => "No lab test pays for itself at these costs." } }
                    (crate::testwork::table(&plan))
                }
                None => p.small.muted { "The planner values each lab test against the plant's value, so it needs a route and an estimate from at least 3 drill holes. Until then, run the scoping set on 2 composites of each ore type: head assay, diagnostic leach, GRG, PRI, bottle roll and Bond work index." }
            }
            // The rest of this tab reads public descriptions; this card reads the project.
            p.small.muted {
                @if p.demo { "Sample district: simulated holes, scored. " } @else { "Your data. " }
                "It uses the project's holes, ore tests and the gold page's saved settings, on the ore profile set here."
            }
        }
    }
}

fn results(s: &Settings) -> Markup {
    let ranked = route::select_measured(&s.ore, s.diag.as_ref(), s.price, s.social);
    let ore = s.diag.map_or(s.ore, |d| d.apply(&s.ore));
    let top = &ranked[0];
    let bt = route::back_test(s.price, s.social);
    let hits = bt.iter().filter(|b| b.2).count();
    let robust: Vec<f64> = bt
        .iter()
        .map(|(c, _, _)| route::robustness(c, s.price, s.social, 1000, 7))
        .collect();
    let tips = route::tipping_points(&ore, s.price, s.social);
    html! {
        div.stats {
            (stat("Recommended route", top.route.short, top.route.name))
            (stat("Recovery", &format!("{:.0}%", top.recovery * 100.0), if s.diag.is_some() { "screening model, capped by the diagnostic leach" } else { "screening model" }))
            (stat("Net after opex", &format!("US${:.0}/t", top.net_per_tonne), &format!("at US${:.0}/oz", s.price)))
            (stat("Pahang back-test", &format!("{hits} of 4"), "mines where the selector picks the route they built"))
        }
        div.card {
            div.row style="justify-content:space-between" { h2 style="margin:0" { "All six routes, ranked" } span.small.muted { "E17 route selection" (badge("screen")) } }
            table.t {
                thead { tr { th { "#" } th { "Route" } th.n { "Recovery" } @if s.diag.is_some() { th.n { "Ceiling" } } th.n { "Net US$/t" } th.n { "Capex US$/t·yr" } th.n { "Score" } th { "Why" } } }
                tbody {
                    @for (i, v) in ranked.iter().enumerate() {
                        tr style=[v.excluded.as_ref().map(|_| "opacity:.55")] {
                            td { (i + 1) }
                            td { b { (v.route.short) } div.small.muted { (v.route.name) } }
                            td.n { (format!("{:.0}%", v.recovery * 100.0)) }
                            @if let Some(d) = &s.diag { td.n { (format!("{:.0}%", d.ceiling(v.route.key) * 100.0)) } }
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
            @if s.diag.is_some() { p.small.muted { "Tipping points are for the model without the diagnostic caps, on the measured sulphide share." } }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drilled_project_routes_on_its_own_grade_and_oxide() {
        let p = Project::demo();
        let s = Settings::for_project(&p, &HashMap::new());
        // Step 3's estimate: the middle grade above 0.5 g/t.
        let reals = crate::exploration::realisations(&p.model(), 0.5, 2.6, 0.08, 0.15);
        let mut g: Vec<f64> = reals.iter().map(|r| r.grade).collect();
        g.sort_by(f64::total_cmp);
        let mid = mine_deck_engines::economics::percentile(&g, 0.5);
        assert!((s.ore.grade - mid).abs() < 1e-9, "{} vs {mid}", s.ore.grade);
        // The sample's assays above the cut-off are transition and fresh rock.
        assert_eq!(s.ore.oxide, 0.0);
        // What the user sets still wins.
        let q = HashMap::from([
            ("grade".to_string(), "2".to_string()),
            ("oxide".to_string(), "70".to_string()),
        ]);
        let s = Settings::for_project(&p, &q);
        assert_eq!((s.ore.grade, s.ore.oxide), (2.0, 0.7));
        // Undrilled: the profile stays assumed.
        let s = Settings::for_project(&Project::company(), &HashMap::new());
        assert_eq!((s.ore.grade, s.ore.oxide), (1.5, 0.4));
    }
}
