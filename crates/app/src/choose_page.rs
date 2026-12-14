//! Exploration centre: E12 resource classes and E13 method ranking.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::classification::{self, Class, Rule, Tally, DEFAULT_RULES};
use mine_deck_engines::gold_plant::GRAMS_PER_TROY_OZ;
use mine_deck_engines::method::{self, Method, Site, CRITERIA};

use crate::exploration;
use crate::layout::{badge, number};
use crate::project::Project;
use crate::store::num;
use crate::svg;

const RUNS: u32 = 1000;
const SEED: u64 = 20_261_207;

/// The class rules in a form, starting from the deck's assumptions.
pub fn rules(q: &HashMap<String, String>) -> [Rule; 3] {
    let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d).max(0.0);
    let [m, i, f] = DEFAULT_RULES;
    let rule = |p: &str, r: Rule| Rule {
        min_slope: g(&format!("{p}_slope"), r.min_slope),
        holes: g(&format!("{p}_holes"), r.holes as f64).clamp(1.0, 3.0) as usize,
        within: g(&format!("{p}_within"), r.within),
    };
    [
        rule("m", m),
        rule("i", i),
        Rule {
            within: g("f_within", f.within),
            ..f
        },
    ]
}

/// Tallies by class for the kriged blocks at or above the cut-off.
pub fn tallies(p: &Project, cutoff: f64, density: f64, r: &[Rule; 3]) -> [Tally; 4] {
    let m = p.model();
    classification::tally(
        &m.grades,
        &m.support,
        cutoff,
        m.blocks.volume() * density,
        r,
    )
}

/// Step 3's sentence: how much of the gold would be classed how.
pub fn class_sentence(p: &Project) -> String {
    let saved = p.saved("class");
    let t = tallies(p, 0.5, 2.6, &rules(&saved));
    let all: f64 = t.iter().map(|x| x.metal).sum();
    if all <= 0.0 {
        return String::new();
    }
    let share = |x: f64| 100.0 * x / all;
    format!(
        " In the block model, {:.0}% of the gold would be Measured or Indicated and {:.0}% Inferred, on {} class rules. A Competent Person decides the classes.",
        share(t[0].metal + t[1].metal),
        share(t[2].metal),
        if saved.is_empty() { "starting" } else { "your" }
    )
}

/// The pairs of criteria a judgement compares, in matrix order.
const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

/// The judgement scale: how many times as important the first is.
const SCALE: [&str; 9] = ["9", "5", "3", "2", "1", "1/2", "1/3", "1/5", "1/9"];

fn ratio(s: &str) -> Option<f64> {
    match s.split_once('/') {
        Some((a, b)) => Some(num(a)? / num(b)?),
        None => num(s),
    }
    .filter(|v| (1.0 / 9.0..=9.0).contains(v))
}

/// PMC's judgements and what is known about the site.
pub struct Choice {
    pub judgements: [String; 6],
    pub site: Site,
}

impl Choice {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let yes_no = |k: &str| match q.get(k).map(String::as_str) {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            _ => None,
        };
        Choice {
            judgements: std::array::from_fn(|i| {
                q.get(&format!("j{i}"))
                    .filter(|s| ratio(s).is_some())
                    .cloned()
                    .unwrap_or_else(|| "1".into())
            }),
            site: Site {
                forest_reserve: yes_no("forest"),
                false_floor: yes_no("floor"),
                stable_slopes: yes_no("slopes"),
                above_groundwater: yes_no("water"),
            },
        }
    }

    /// Whether anyone has judged: all-equal is the deck's placeholder.
    pub fn judged(&self) -> bool {
        self.judgements.iter().any(|j| j != "1")
    }

    pub fn ahp(&self) -> method::Ahp {
        let upper: Vec<f64> = self
            .judgements
            .iter()
            .map(|j| ratio(j).unwrap_or(1.0))
            .collect();
        method::ahp(&method::pairwise(CRITERIA.len(), &upper))
            .expect("a reciprocal 4 × 4 from checked ratios")
    }

    fn whose(&self) -> &'static str {
        if self.judged() {
            "your weights"
        } else {
            "equal weights (not yet PMC's)"
        }
    }
}

/// Methods that pass the screens, with how often each ranks first.
pub struct Ranking {
    pub methods: Vec<Method>,
    pub p_first: Vec<f64>,
    /// Who wins when each criterion counts double.
    pub doubled: Vec<usize>,
}

impl Ranking {
    fn of(methods: Vec<Method>, w: &[f64], benefit: &[bool]) -> Self {
        let scores: Vec<_> = methods.iter().map(|m| m.scores.clone()).collect();
        let p_first = method::p_first(&scores, w, benefit, RUNS, SEED);
        let doubled = if methods.is_empty() {
            Vec::new()
        } else {
            method::if_doubled(&scores, w, benefit)
        };
        Ranking {
            methods,
            p_first,
            doubled,
        }
    }

    /// The method that ranks first most often, and how often.
    pub fn best(&self) -> Option<(&Method, f64)> {
        self.methods
            .iter()
            .zip(self.p_first.iter().copied())
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

pub fn ree_ranking(c: &Choice) -> Ranking {
    let live = method::ree_methods()
        .into_iter()
        .filter(|m| method::failed(m.key, &c.site).is_empty())
        .collect();
    Ranking::of(live, &c.ahp().weights, &method::REE_BENEFIT)
}

/// Step 4's rare-earth sentence, and whether any method is allowed at all.
pub fn ree_sentence(c: &Choice) -> (String, bool) {
    let r = ree_ranking(c);
    if r.methods.is_empty() {
        let why = method::failed("heap", &c.site)
            .first()
            .map_or("every method is screened out", |s| s.why);
        return (format!("Do not mine here: {why}."), false);
    }
    let isl = method::failed("isl", &c.site);
    let out = isl.first().map_or(String::new(), |s| {
        format!(" In-situ leaching is ruled out because {}.", s.why)
    });
    let unchecked = if c.site.forest_reserve.is_none() {
        " Nobody has checked yet that the ground is outside a permanent forest reserve."
    } else {
        ""
    };
    let first = if c.ahp().accepted() {
        let (best, p) = r.best().expect("not empty");
        format!(
            "Use {}: on {}, it ranks first in {:.0}% of {RUNS} runs.",
            best.name.to_lowercase(),
            c.whose(),
            p * 100.0
        )
    } else {
        "No ranking: the saved judgements contradict each other.".into()
    };
    (format!("{first}{out}{unchecked}"), true)
}

/// Step 4's gold sentence, and whether PMC's own weights point elsewhere.
pub fn gold_sentence(c: &Choice, ranked: &[mine_deck_engines::route::Verdict]) -> (String, bool) {
    let r = Ranking::of(
        method::gold_methods(ranked),
        &c.ahp().weights,
        &method::GOLD_BENEFIT,
    );
    // E17's pick is the first method: the ranking keeps E17's order.
    let (Some(pick), Some((best, p)), true) = (r.methods.first(), r.best(), c.ahp().accepted())
    else {
        return (String::new(), false);
    };
    if r.methods.len() < 2 {
        return (String::new(), false);
    }
    if best.key == pick.key {
        (
            format!(
                " Weighed on margin, capital, recovery and harm with {}, it ranks first in {:.0}% of {RUNS} runs.",
                c.whose(),
                p * 100.0
            ),
            false,
        )
    } else {
        (
            format!(
                " Weighed on margin, capital, recovery and harm with {}, {} ranks first more often ({:.0}% of {RUNS} runs), so the choice depends on what PMC values.",
                c.whose(),
                best.key,
                p * 100.0
            ),
            c.judged(),
        )
    }
}

fn class_table(t: &[Tally; 4]) -> Markup {
    html! {
        table.t {
            thead { tr { th { "Class" } th { "UNFC" } th.n { "Tonnes" } th.n { "g/t" } th.n { "oz" } } }
            tbody {
                @for (i, x) in t.iter().enumerate() {
                    tr {
                        td { (Class::ALL.get(i).map_or("Not a resource", |c| c.name())) }
                        td { @if let Some(c) = Class::ALL.get(i) { (c.unfc()) } @else { "–" } }
                        td.n { (svg::short(x.tonnes)) }
                        td.n { (format!("{:.2}", x.grade())) }
                        td.n { (svg::short(x.metal / GRAMS_PER_TROY_OZ)) }
                    }
                }
            }
        }
    }
}

/// The two cards on the Exploration centre.
pub fn cards(p: &Project, cutoff: f64, density: f64) -> Markup {
    let t = tallies(p, cutoff, density, &rules(&p.saved("class")));
    let c = Choice::from(&p.saved("method"));
    let (ree, _) = ree_sentence(&c);
    // The journey's routes, so the measured ore tests count here too.
    let gold = Ranking::of(
        method::gold_methods(&crate::journey::routes(p).2),
        &c.ahp().weights,
        &method::GOLD_BENEFIT,
    );
    html! {
        div.grid.g2e style="margin-bottom:14px" {
            div.card {
                h2 { "Resource classes, proposed " (badge("screen")) }
                (class_table(&t))
                p.small { a href="/exploration/classes" { "Set the class rules →" } " No Ore Reserve: that needs at least a pre-feasibility study." }
            }
            div.card {
                h2 { "Mining and processing method " (badge("screen")) }
                @if let (Some((best, share)), true) = (gold.best(), c.ahp().accepted()) {
                    p { "Gold: " b { (best.name) } " ranks first in " (format!("{:.0}%", share * 100.0)) " of runs on " (c.whose()) "." }
                }
                p { "Rare earths: " (ree) }
                p.small { a href="/exploration/method" { "Weigh the criteria and answer the screens →" } }
            }
        }
    }
}

/// `/exploration/classes`: the class rules and what they give.
pub fn classes_page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let r = rules(q);
    let s = exploration::Settings::from(q);
    let t = tallies(p, s.cutoff, s.density, &r);
    let boxes = |p: &str, name: &str, r: &Rule| {
        html! {
            h3 { (name) }
            (number(&format!("{p}_slope"), "Least kriging slope", r.min_slope, 0.01, ""))
            (number(&format!("{p}_holes"), "Holes needed (1 to 3)", r.holes as f64, 1.0, ""))
            (number(&format!("{p}_within"), "All within", r.within, 1.0, "m"))
        }
    };
    html! {
        h1 { "Resource classes" }
        @if let Some(m) = q.get("msg") { div.flash { (m) } }
        p.lede { "How sure is each block? A block is Measured, Indicated or Inferred by how well the drilling around it supports its grade. PMC's geologists set the rules; the deck starts from assumptions." }
        p.small { a href="/exploration" { "← Exploration centre" } }
        form.live action="/exploration/classes" {
            input type="hidden" name="tab" value="class";
            div.grid.side {
                div.card {
                    (boxes("m", "Measured", &r[0]))
                    (boxes("i", "Indicated", &r[1]))
                    h3 { "Inferred" }
                    (number("f_within", "A hole within", r[2].within, 1.0, "m"))
                    (number("cutoff", "Cut-off grade", s.cutoff, 0.1, "g/t"))
                    (number("density", "Dry bulk density", s.density, 0.05, "t/m³"))
                    button.sec formaction="/settings" formmethod="post" { "Save as my settings" }
                }
                div.out #cl-out {
                    div.card {
                        h2 { "At or above " (s.cutoff) " g/t " (badge("screen")) }
                        (class_table(&t))
                        p.small.muted { "Distance is from the middle of a block to the nearest sample in a hole. A block reached only by the wider second search is never better than Inferred." }
                        p.small.muted { "UNFC codes are from the CRIRSCO to UNFC bridging document of 2015; the 2025 update has not been checked. The deck proposes classes. Only a Competent Person classifies for public reporting. It does not test the prospects for economic extraction, use simulation spread, or smooth blocks into domains." }
                    }
                    (crate::infill::card(p, s.cutoff, s.density, &r))
                }
            }
        }
    }
}

fn ranking_table(r: &Ranking) -> Markup {
    html! {
        table.t {
            thead { tr { th { "Method" } th.n { "Ranks first" } } }
            tbody { @for (m, share) in r.methods.iter().zip(&r.p_first) {
                tr { td style="white-space:normal" { (m.name) } td.n { (format!("{:.0}%", share * 100.0)) } }
            } }
        }
        @if !r.doubled.is_empty() {
            p.small { "If one criterion counted twice as much: "
                @for (i, w) in r.doubled.iter().enumerate() {
                    (CRITERIA[i].to_lowercase()) " → " b { (r.methods[*w].name) } @if i + 1 < r.doubled.len() { "; " }
                }
                "."
            }
        }
    }
}

/// `/exploration/method`: the screens, the weights and the ranking.
pub fn method_page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let c = Choice::from(q);
    let a = c.ahp();
    let ranked = crate::journey::routes(p).2;
    let gold = Ranking::of(
        method::gold_methods(&ranked),
        &a.weights,
        &method::GOLD_BENEFIT,
    );
    let ree = ree_ranking(&c);
    let ask = |name: &str, label: &str, v: Option<bool>| {
        html! {
            label.ctl { span.cl { (label) }
                select name=(name) {
                    option value="" selected[v.is_none()] { "Not checked" }
                    option value="yes" selected[v == Some(true)] { "Yes" }
                    option value="no" selected[v == Some(false)] { "No" }
                }
            }
        }
    };
    html! {
        h1 { "Mining and processing method" }
        @if let Some(m) = q.get("msg") { div.flash { (m) } }
        p.lede { "Which method, and why? First the hard rules remove what cannot be done. Then PMC's judgements weigh the rest, and the deck counts how often each method comes first when its figures are uncertain." }
        p.small { a href="/exploration" { "← Exploration centre" } }
        form.live action="/exploration/method" {
            input type="hidden" name="tab" value="method";
            div.grid.side {
                div {
                    div.card {
                        h2 { "What matters more?" }
                        @for (k, (i, j)) in PAIRS.iter().enumerate() {
                            label.ctl { span.cl { (CRITERIA[*i]) " against " (CRITERIA[*j].to_lowercase()) }
                                select name=(format!("j{k}")) {
                                    @for v in SCALE { option value=(v) selected[c.judgements[k] == v] { (v) " ×" } }
                                }
                            }
                        }
                        p.small.muted { "3 × means the first is three times as important as the second." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Rare-earth ground" }
                        (ask("forest", "In a permanent forest reserve?", c.site.forest_reserve))
                        (ask("floor", "Confining floor under the ore proven?", c.site.false_floor))
                        (ask("slopes", "Slopes shown stable when wet?", c.site.stable_slopes))
                        (ask("water", "Clay shown above the groundwater?", c.site.above_groundwater))
                        button.sec formaction="/settings" formmethod="post" { "Save as my settings" }
                    }
                }
                div.out #me-out {
                    div.card {
                        h2 { "Weights " (badge("ref")) }
                        table.t { tbody { @for (name, w) in CRITERIA.iter().zip(&a.weights) { tr { td { (name) } td.n { (format!("{:.0}%", w * 100.0)) } } } } }
                        p.small { "Consistency ratio " b { (format!("{:.3}", a.cr)) } ". "
                            @if a.accepted() { "Under 0.10, so the judgements are used." }
                            @else { span.pill.fail { "0.10 or more" } " The judgements contradict each other. Change them before using the ranking." }
                        }
                    }
                    @if a.accepted() {
                        div.card style="margin-top:14px" {
                            h2 { "Gold " (badge("screen")) }
                            (ranking_table(&gold))
                            @for v in ranked.iter().filter(|v| v.excluded.is_some()) {
                                p.small.muted { b { (v.route.short) } " is out: " (v.excluded.as_deref().unwrap_or("")) }
                            }
                            p.small.muted { "Ore profile, price and screens from the gold route tab (E17). Margin ±30% of operating cost, capital ±30%, recovery ±5 points; harm is scored higher where cyanide is on site." }
                        }
                        div.card style="margin-top:14px" {
                            h2 { "Rare earths from ionic clay " (badge("assume")) }
                            @if ree.methods.is_empty() { p { (ree_sentence(&c).0) } } @else { (ranking_table(&ree)) }
                            @for m in method::ree_methods() {
                                @for s in method::failed(m.key, &c.site) {
                                    p.small.muted { b { (m.name) } " is out: " (s.why) ". Source: " (s.source) "." }
                                }
                            }
                            p.small.muted { "Heap and tank leaching's operating costs centre on cited all-in costs a tonne of clay: US$12.40 (Makuutu Stage 1 DFS, 2023) and US$28.9 (Aclara Penco updated PEA, 2026). No public study costs in-situ leaching. Every other cost, recovery and harm score is an assumption until PMC's testwork and quotes replace it. Step 5 costs the clay at the first-ranked method's middle cost." }
                        }
                    }
                }
            }
        }
    }
}
