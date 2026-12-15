//! The Processing centre: the gold flowsheet with its mass balance, power,
//! reagents and waste, carried through to ounces, royalty and NPV on the same
//! realisations as the Exploration centre's estimate.

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::economics::{self, Ita, Year};
use mine_deck_engines::gold_plant::{self, Balance, Plant, GRAMS_PER_TROY_OZ};
use mine_deck_engines::pit::{self, PitInputs, PitYear};
use mine_deck_engines::royalty;
use mine_deck_platform::Realisation;

use crate::exploration;
use crate::layout::{badge, slider, stat};
use crate::project::{Method, Project};
use crate::rules::Rules;
use crate::store::num;
use crate::svg;

#[derive(Clone)]
pub struct Settings {
    pub source: String,
    pub method: Method,
    pub cutoff: f64,
    pub manual_tonnes: f64,
    pub manual_grade: f64,
    pub plant: Plant,
    pub price: f64,
    pub price_sd: f64,
    /// The gold price deck from Company rules: low, base and high, US$/oz.
    pub deck: [f64; 3],
    pub payable: f64,
    pub opex_t: f64,
    pub capex_m: f64,
    pub closure_m: f64,
    pub royalty_pct: f64,
    /// The investment tax allowance, from Company rules.
    pub ita: Ita,
    /// The Go bar: the share of outcomes that must be profitable, 0–1.
    pub go: f64,
    pub discount: f64,
    /// A drilling programme to value with E7: holes, metres each, all-in US$/m.
    pub holes: f64,
    pub hole_m: f64,
    pub drill_usd_m: f64,
    /// Overall recovery fixed by the route the journey picks; None uses the plant balance.
    pub recovery: Option<f64>,
    /// Overall pit slope, degrees.
    pub slope: f64,
    /// Mining cost, US$ per tonne moved; None uses the Camm curve.
    pub mine_t: Option<f64>,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        let d = Plant::default();
        let rules = Rules::defaults();
        Settings {
            source: q
                .get("source")
                .cloned()
                .unwrap_or_else(|| "estimate".into()),
            method: Method::from_query(q.get("est")),
            cutoff: g("cutoff", 0.5).max(0.0),
            manual_tonnes: g("mt", 5.0).max(0.01) * 1e6,
            manual_grade: g("mg", 1.5).max(0.0),
            plant: Plant {
                tonnes_per_year: g("mtpa", 0.6).max(0.01) * 1e6,
                head_grade: 0.0,
                availability: g("avail", d.availability * 100.0).clamp(1.0, 100.0) / 100.0,
                bond_wi: g("wi", d.bond_wi),
                f80_um: g("f80", d.f80_um),
                p80_um: g("p80", d.p80_um),
                gravity_recovery: g("grav", d.gravity_recovery * 100.0).clamp(0.0, 100.0) / 100.0,
                leach_recovery: g("leach", d.leach_recovery * 100.0).clamp(0.0, 100.0) / 100.0,
                nacn_kg_t: g("nacn", d.nacn_kg_t),
                lime_kg_t: g("lime", d.lime_kg_t),
                tail_cn_mg_l: g("tcn", d.tail_cn_mg_l),
                tail_solids: g("solids", d.tail_solids * 100.0).clamp(5.0, 95.0) / 100.0,
            },
            price: g("price", rules.gold_deck()[1]),
            price_sd: g("price_sd", rules.gold_price_sd() * 100.0).max(0.0) / 100.0,
            deck: rules.gold_deck(),
            payable: g("payable", 99.5).clamp(0.0, 100.0) / 100.0,
            opex_t: g("opex", 32.0),
            capex_m: g("capex", 120.0),
            closure_m: g("closure", 12.0),
            royalty_pct: g("royalty", rules.gold_royalty_pct()).max(0.0),
            ita: rules.ita(),
            go: rules.go(),
            discount: g("disc", 8.0) / 100.0,
            holes: g("holes", 10.0).round().max(1.0),
            hole_m: g("hole_m", 100.0).max(1.0),
            drill_usd_m: g("drill_usd_m", 150.0).max(0.0),
            recovery: None,
            slope: g("slope", 45.0).clamp(20.0, 70.0),
            mine_t: q.get("mine").and_then(|v| num(v)).map(|v| v.max(0.0)),
        }
    }

    /// The settings for this project: the closure cost is the E25 liability
    /// of its disturbed ground until the user sets their own.
    pub fn for_project(p: &Project, q: &HashMap<String, String>) -> Settings {
        let mut s = Settings::from(q);
        let rules = Rules::of(p);
        if !q.contains_key("royalty") {
            s.royalty_pct = rules.gold_royalty_pct();
        }
        s.ita = rules.ita();
        s.go = rules.go();
        s.deck = rules.gold_deck();
        if !q.contains_key("price") {
            s.price = s.deck[1];
        }
        if !q.contains_key("price_sd") {
            s.price_sd = rules.gold_price_sd();
        }
        if !q.contains_key("closure") {
            if let Some(m) = crate::ops_page::closure_usd_m(p) {
                s.closure_m = m;
            }
        }
        s
    }
}

/// Years of cash for a deposit of `tonnes` at `grade`, at `opex_t` a tonne of ore.
fn years(
    s: &Settings,
    recovery: f64,
    tonnes: f64,
    grade: f64,
    price: f64,
    opex_t: f64,
) -> Vec<Year> {
    let tpy = s.plant.tonnes_per_year;
    let mut left = tonnes;
    let capex = s.capex_m * 1e6;
    let mut out = vec![Year {
        capex,
        ..Year::default()
    }];
    let life = (tonnes / tpy).ceil().max(1.0) as usize;
    let bp = (s.royalty_pct * 100.0).round() as u32;
    for y in 0..life {
        let t = left.min(tpy);
        left -= t;
        let oz = t * grade * recovery / GRAMS_PER_TROY_OZ;
        let revenue = oz * price * s.payable;
        // Royalty through the E24 royalty engine, in cents, rounded half up.
        let royalty = royalty::apply_bp((revenue * 100.0).round() as i64, bp) as f64 / 100.0;
        out.push(Year {
            revenue,
            royalty,
            opex: t * opex_t,
            capex: 0.0,
            // after_tax_cash_ecer sets the allowances.
            depreciation: 0.0,
            closure: if y + 1 == life {
                s.closure_m * 1e6
            } else {
                0.0
            },
        });
    }
    out
}

fn flows(ys: &[Year], ita: Ita) -> Vec<f64> {
    economics::after_tax_cash_my(ys, ita)
        .iter()
        .map(|c| c.cash)
        .collect()
}

/// The pit on the estimate (E14 and E15), screening grade.
pub struct PitSummary {
    /// Ore the pit sends to the mill, t, and its grade, g/t.
    pub ore_t: f64,
    pub grade: f64,
    pub waste_t: f64,
    /// Deepest floor, m below the highest collar.
    pub depth: f64,
    /// Tonnes and grade above the cut-off in the estimate, for the pit's share.
    pub resource_t: f64,
    pub resource_grade: f64,
    /// Mining cost used, US$ per tonne moved.
    pub mine_usd_t: f64,
    pub years: Vec<PitYear>,
}

/// One tonne of ore costs `opex_t`, which already pays to mine it: the pit
/// charges `mine` on every tonne and the rest of `opex_t` on ore only.
pub(crate) fn pit_inputs(s: &Settings, recovery: f64, mine: f64) -> PitInputs {
    PitInputs {
        price: s.price,
        recovery,
        mine_cost: mine,
        process_cost: (s.opex_t - mine).max(0.0),
        slope: s.slope,
        density: DENSITY,
        mining_rate: s.plant.tonnes_per_year,
    }
}

/// Dry bulk density, t/m³: one value until density by regolith (J6).
const DENSITY: f64 = 2.6;

/// Shells at 60%, 80% and 100% of the price, mined in that order.
const SHELLS: [f64; 3] = [0.6, 0.8, 1.0];

/// Design the pit on the estimate. The ground is the collar surface. The
/// Camm mining cost depends on the rock moved, so the pit is designed twice:
/// first at Camm's own strip of 1:1, then at the strip that pit gives.
fn design_pit(p: &Project, s: &Settings, recovery: f64) -> Option<PitSummary> {
    let m = p.model_with(s.method);
    let b = &m.blocks;
    let collars: Vec<_> = p.drilling().holes.iter().map(|h| h.collar).collect();
    if collars.is_empty() {
        return None;
    }
    let air: Vec<bool> = (0..b.len())
        .map(|n| {
            let (x, y, z) = b.centre(n);
            z > crate::project::collar_surface(&collars, x, y)
        })
        .collect();
    // Each block at its domain's density when the density table gives one (J6.5).
    let density = m.density.as_ref().map(|d| d.domains.block_density(DENSITY));
    let block_t = |k: usize| b.volume() * density.as_ref().map_or(DENSITY, |d| d[k]);
    let above: Vec<(f64, f64)> = m
        .grades
        .iter()
        .enumerate()
        .filter_map(|(k, g)| g.filter(|&g| g >= s.cutoff).map(|g| (block_t(k), g)))
        .collect();
    if above.is_empty() {
        return None;
    }
    // One density keeps the old sums, so the frozen proofs' replays do not move.
    let (resource_t, resource_grade) = if density.is_some() {
        let t: f64 = above.iter().map(|x| x.0).sum();
        (t, above.iter().map(|x| x.0 * x.1).sum::<f64>() / t)
    } else {
        let n = above.len() as f64;
        (n * block_t(0), above.iter().map(|x| x.1).sum::<f64>() / n)
    };
    let mut strip = 1.0;
    let mut mine = 0.0;
    let mut out = None;
    // Passes 1 and 2 price the mining at the strip. Pass 3 keeps that price and
    // only sizes the fleet to the final strip, so the schedule keeps the plant fed.
    for pass in 0..3 {
        let rate = s.plant.tonnes_per_year * (1.0 + strip);
        if pass < 2 {
            mine = s.mine_t.unwrap_or_else(|| pit::camm_mining_cost_t(rate));
        }
        let mut inp = pit_inputs(s, recovery, mine);
        inp.mining_rate = rate;
        let d = pit::design_with(b, &m.grades, &air, &inp, &SHELLS, density.as_deref());
        let ore_t: f64 = d.years.iter().map(|y| y.ore).sum();
        let moved: f64 = d.years.iter().map(|y| y.moved).sum();
        let grade = d.years.iter().map(|y| y.grade * y.ore).sum::<f64>() / ore_t.max(1e-9);
        strip = if ore_t > 0.0 {
            (moved - ore_t) / ore_t
        } else {
            1.0
        };
        out = Some(PitSummary {
            ore_t,
            grade,
            waste_t: moved - ore_t,
            depth: d.years.iter().map(|y| y.depth).fold(0.0, f64::max),
            resource_t,
            resource_grade,
            mine_usd_t: mine,
            years: d.years,
        });
    }
    out
}

/// The base case at each price of the deck, for the page and step 5.
pub(crate) fn deck_sentence(o: &Outcome) -> String {
    let [(lp, l), (bp, b), (hp, h)] = o.deck;
    format!(
        "At the company's price deck, the base case is worth {} at US${}/oz, {} at US${} and {} at US${}.",
        money(l),
        crate::mine::grouped(lp),
        money(b),
        crate::mine::grouped(bp),
        money(h),
        crate::mine::grouped(hp)
    )
}

impl PitSummary {
    /// One sentence on what the pit takes, for the page and step 5.
    pub fn sentence(&self) -> String {
        format!(
            "A pit takes {} t of ore at {:.2} g/t and {} t of waste ({:.1} t for each tonne of ore), to {:.0} m deep.",
            svg::short(self.ore_t),
            self.grade,
            svg::short(self.waste_t),
            self.waste_t / self.ore_t.max(1.0),
            self.depth
        )
    }
}

pub struct Outcome {
    pub balance: Balance,
    pub tonnes: f64,
    pub grade: f64,
    pub base_years: Vec<Year>,
    pub base_flows: Vec<f64>,
    pub base_npv: f64,
    pub base_irr: Option<f64>,
    pub npvs: Vec<f64>,
    pub summary: Option<economics::NpvSummary>,
    pub source_note: String,
    /// The pit, when the feed is the estimate.
    pub pit: Option<PitSummary>,
    /// Base-case NPV at each price of the deck, on the same pit: (price, NPV).
    pub deck: [(f64, f64); 3],
    /// Each future behind `npvs`: tonnes, grade and gold price.
    pub futures: Vec<[f64; 3]>,
    /// Operating cost a tonne of ore, with the pit's waste in it.
    pub opex_t: f64,
}

/// The NPV of one future of [`Outcome::futures`] on a plant with this
/// recovery and this operating cost a tonne of ore.
pub(crate) fn future_npv(s: &Settings, f: [f64; 3], recovery: f64, opex_t: f64) -> f64 {
    let [t, g, price] = f;
    economics::npv(
        s.discount,
        &flows(&years(s, recovery, t, g, price, opex_t), s.ita),
    )
}

pub fn run(p: &Project, s: &Settings) -> Result<Outcome, String> {
    let reals = if s.source == "estimate" {
        let m = p.model_with(s.method);
        exploration::realisations(&m, s.cutoff, 2.6, 0.08, 0.15)
    } else {
        Vec::new()
    };
    let (tonnes, grade, note) = if !reals.is_empty() {
        let mut t: Vec<f64> = reals.iter().map(|r| r.tonnes).collect();
        let mut g: Vec<f64> = reals.iter().map(|r| r.grade).collect();
        t.sort_by(f64::total_cmp);
        g.sort_by(f64::total_cmp);
        (
            economics::percentile(&t, 0.5),
            economics::percentile(&g, 0.5),
            format!(
                "P50 of the Exploration estimate ({}) at {:.2} g/t cut-off",
                s.method.label(),
                s.cutoff
            ),
        )
    } else {
        (
            s.manual_tonnes,
            s.manual_grade,
            "entered by hand".to_string(),
        )
    };
    if tonnes <= 0.0 {
        return Err("The estimate has no tonnes above this cut-off. Lower the cut-off or enter the feed by hand.".into());
    }
    let mut plant = s.plant;
    plant.head_grade = grade;
    let fixed = |mut b: Balance| {
        if let Some(r) = s.recovery {
            b.recovery = r;
        }
        b
    };
    let balance = fixed(
        gold_plant::balance(&plant)
            .map_err(|e| format!("The plant settings are not valid: {e:?}"))?,
    );
    // The feed is what a pit can take, when there is an estimate to design on.
    let pit = if reals.is_empty() {
        None
    } else {
        design_pit(p, s, balance.recovery)
    };
    let (tonnes, grade, balance, note) = match &pit {
        Some(x) if x.ore_t <= 0.0 => {
            return Err("No pit pays at this price and these costs: the ore does not pay for the waste above it.".into())
        }
        Some(x) => {
            plant.head_grade = x.grade;
            let b = gold_plant::balance(&plant).map_or(balance, fixed);
            (x.ore_t, x.grade, b, format!("{note}, cut to what a pit can take"))
        }
        None => (tonnes, grade, balance, note),
    };
    // Waste is mined for each tonne of ore at the pit's strip.
    // shortcut: waste is spread evenly over the ore, not front-loaded as the schedule
    // mines it, so early years look a little better; follow pit.years when a page needs timing.
    let opex_t = s.opex_t
        + pit
            .as_ref()
            .map_or(0.0, |x| x.waste_t / x.ore_t * x.mine_usd_t);
    let base_years = years(s, balance.recovery, tonnes, grade, s.price, opex_t);
    let base_flows = flows(&base_years, s.ita);
    let base_npv = economics::npv(s.discount, &base_flows);
    let base_irr = economics::irr(&base_flows);
    // One path from rock to cash: realisation r of the deposit with price r.
    let n = if reals.is_empty() {
        exploration::REALISATIONS
    } else {
        reals.len() as u32
    };
    let futures: Vec<[f64; 3]> = (0..n)
        .map(|i| {
            // Each outcome keeps its own spread, scaled to the pit's share.
            let (t, g) = reals
                .get(i as usize)
                .map_or((tonnes, grade), |r| match &pit {
                    Some(x) => (
                        r.tonnes * x.ore_t / x.resource_t,
                        r.grade * x.grade / x.resource_grade,
                    ),
                    None => (r.tonnes, r.grade),
                });
            let mut rng = Realisation {
                index: i,
                seed: exploration::SEED,
            }
            .stream("E23 price");
            let price =
                s.price * (s.price_sd * rng.next_normal() - s.price_sd * s.price_sd / 2.0).exp();
            if t <= 0.0 {
                [0.0, 0.0, price]
            } else {
                [t, g, price]
            }
        })
        .collect();
    let npvs: Vec<f64> = futures
        .iter()
        .map(|&f| {
            let mut pl = plant;
            pl.head_grade = f[1];
            let b = gold_plant::balance(&pl).map_or(balance, fixed);
            future_npv(s, f, b.recovery, opex_t)
        })
        .collect();
    let summary = economics::summarise(&npvs);
    Ok(Outcome {
        balance,
        tonnes,
        grade,
        base_years,
        base_flows,
        base_npv,
        base_irr,
        npvs,
        summary,
        source_note: note,
        pit,
        deck: s.deck.map(|price| {
            let f = flows(
                &years(s, balance.recovery, tonnes, grade, price, opex_t),
                s.ita,
            );
            (price, economics::npv(s.discount, &f))
        }),
        futures,
        opex_t,
    })
}

/// Go, sample more or stop: the word, its pill class and why. `go` is the
/// Company rules' bar: the share of outcomes that must be profitable.
pub(crate) fn verdict(
    sm: Option<economics::NpvSummary>,
    go: f64,
) -> (&'static str, &'static str, String) {
    match sm {
        Some(x) if x.p_positive >= go => (
            "Go",
            "pass",
            format!(
                "positive in {:.0}% of realisations, at or above your Go bar of {:.0}%",
                x.p_positive * 100.0,
                go * 100.0
            ),
        ),
        Some(x) if x.p_positive >= 0.5 => (
            "Sample more",
            "warn",
            format!(
                "positive in {:.0}% of realisations: more likely than not, but below your Go bar of {:.0}%",
                x.p_positive * 100.0,
                go * 100.0
            ),
        ),
        Some(_) => ("Stop", "fail", "negative in most realisations".into()),
        None => ("–", "warn", String::new()),
    }
}

pub(crate) fn money(v: f64) -> String {
    let a = v.abs();
    let s = if a >= 1e9 {
        format!("{:.2}b", a / 1e9)
    } else if a >= 1e6 {
        format!("{:.1}m", a / 1e6)
    } else if a >= 1e3 {
        format!("{:.0}k", a / 1e3)
    } else {
        format!("{a:.0}")
    };
    if v < 0.0 {
        format!("−US${s}")
    } else {
        format!("US${s}")
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let tab = q.get("tab").map(String::as_str).unwrap_or("gold");
    let tabs = [
        ("gold", "Gold plant"),
        ("route", "Gold route selection"),
        ("ree", "Rare earths: front end and SX"),
        ("minerals", "Iron, bauxite, tin, silica, monazite"),
    ];
    html! {
        div.crumb { "Processing centre · turn rock into product on paper first, balanced to the gram and carried to NPV" }
        nav.tabs { @for (k, label) in tabs { a href={"/processing?tab=" (k)} class=[(k == tab).then_some("on")] { (label) } } }
        @if let Some(m) = q.get("msg") { div.flash { (m) } }
        @match tab {
            "route" => (crate::route_page::page(p, q)),
            "ree" => (crate::ree_page::page(p, q)),
            "minerals" => (crate::minerals_page::page(p, q)),
            _ => (gold(p, q)),
        }
    }
}

fn gold(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::for_project(p, q);
    let rules = Rules::of(p);
    let r = run(p, &s);
    let pp = s.plant;
    let five = &crate::journey::steps(p)[4];
    html! {
        (crate::live::gold_hero(html! {
            div.out #goldside {
                @match &r {
                    Err(e) => p.small { (e) },
                    Ok(o) => (side(o)),
                }
            }
            details.small {
                summary { "Step 5's call" }
                p { (five.answer) }
                p.muted { "The plant step 4 picks, its recovery on the ore still untested (E43), and your saved settings. " a href="/" { "Back to the deck" } }
            }
        }))
        details.deep {
        summary { "Behind the simulation: feed, plant and money settings, the balance to the gram, and NPV" }
        form.live action="/processing" {
            input type="hidden" name="tab" value="gold";
            div.row style="margin-bottom:10px" { button.sec formaction="/settings" formmethod="post" { "Save as my settings" } span.small.muted { "This page and the journey will start from them." } }
            div.grid.side {
                div {
                    div.card {
                        h2 { "Feed" }
                        div.row style="margin-bottom:8px" {
                            label.pick { input type="radio" name="source" value="estimate" checked[s.source == "estimate"]; span { "From Exploration" } }
                            label.pick { input type="radio" name="source" value="manual" checked[s.source != "estimate"]; span { "Enter by hand" } }
                        }
                        div.row style="margin-bottom:8px" {
                            label.pick { input type="radio" name="est" value="vein" checked[s.method == Method::Vein]; span { "Vein domain" } }
                            label.pick { input type="radio" name="est" value="zoned" checked[s.method == Method::Zoned]; span { "Vein domain by zone" } }
                            label.pick { input type="radio" name="est" value="ok" checked[s.method == Method::Kriging]; span { "Kriged" } }
                            label.pick { input type="radio" name="est" value="idw" checked[s.method == Method::Idw]; span { "Inverse distance" } }
                        }
                        (slider("cutoff", "Cut-off grade (Exploration feed)", s.cutoff, 0.0, 3.0, 0.1, "g/t"))
                        (slider("mt", "Tonnes (by hand)", s.manual_tonnes / 1e6, 0.1, 50.0, 0.1, "Mt"))
                        (slider("mg", "Head grade (by hand)", s.manual_grade, 0.2, 10.0, 0.05, "g/t"))
                        (slider("mtpa", "Mill throughput", pp.tonnes_per_year / 1e6, 0.1, 5.0, 0.05, "Mt/y"))
                        (slider("avail", "Mill availability", pp.availability * 100.0, 70.0, 98.0, 1.0, "%"))
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Plant " (badge("assume")) }
                        p.small.muted { "Recoveries and reagent rates are inputs until testwork on the ore gives them." }
                        (slider("wi", "Bond work index", pp.bond_wi, 6.0, 25.0, 0.5, "kWh/t"))
                        (slider("f80", "Grinding feed F80", pp.f80_um, 500.0, 10000.0, 100.0, "µm"))
                        (slider("p80", "Grind P80", pp.p80_um, 38.0, 250.0, 1.0, "µm"))
                        (slider("grav", "Gravity recovery", pp.gravity_recovery * 100.0, 0.0, 70.0, 1.0, "%"))
                        (slider("leach", "Leach recovery of gravity tail", pp.leach_recovery * 100.0, 50.0, 98.0, 0.5, "%"))
                        (slider("nacn", "Sodium cyanide", pp.nacn_kg_t, 0.1, 3.0, 0.05, "kg/t"))
                        (slider("lime", "Lime", pp.lime_kg_t, 0.2, 6.0, 0.1, "kg/t"))
                        (slider("tcn", "WAD cyanide to detox", pp.tail_cn_mg_l, 10.0, 400.0, 5.0, "mg/L"))
                        (slider("solids", "Tailings solids", pp.tail_solids * 100.0, 20.0, 70.0, 1.0, "%"))
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (slider("price", "Gold price", s.price, 1000.0, 5000.0, 25.0, "US$/oz"))
                        (slider("price_sd", "Price uncertainty", s.price_sd * 100.0, 0.0, 40.0, 1.0, "%"))
                        (slider("opex", "Operating cost, per tonne of ore", s.opex_t, 10.0, 80.0, 0.5, "US$/t"))
                        @if let Ok(Some(x)) = r.as_ref().map(|o| o.pit.as_ref()) {
                            (slider("mine", "Mining cost, per tonne moved (starts at the Camm 1991 curve)", x.mine_usd_t, 0.5, 15.0, 0.05, "US$/t"))
                        }
                        (slider("slope", "Overall pit slope (screening default until a geotechnical study)", s.slope, 20.0, 70.0, 1.0, "°"))
                        (slider("capex", "Initial capital", s.capex_m, 10.0, 600.0, 5.0, "US$m"))
                        (slider("closure", "Closure cost", s.closure_m, 0.0, s.closure_m.max(80.0).ceil(), 0.1, "US$m"))
                        (slider("royalty", "State royalty (starts at Company rules)", s.royalty_pct, 0.0, 15.0, 0.25, "%"))
                        (slider("disc", "Discount rate", s.discount * 100.0, 0.0, 15.0, 0.5, "%"))
                        (slider("payable", "Payable gold", s.payable * 100.0, 90.0, 100.0, 0.1, "%"))
                        (slider("holes", "More drill holes", s.holes, 1.0, 60.0, 1.0, "holes"))
                        (slider("hole_m", "Length of each hole", s.hole_m, 20.0, 400.0, 10.0, "m"))
                        (slider("drill_usd_m", "Drilling cost, all-in", s.drill_usd_m, 50.0, 600.0, 10.0, "US$/m"))
                        p.small.muted { "Corporate tax 24% (Malaysia) with losses carried forward, Schedule 3 plant allowances (20% then 14% a year) and an investment tax allowance of " (format!("{:.0}% of capital against up to {:.0}% of income", s.ita.share * 100.0, s.ita.offset * 100.0)) " (" a href="/data?tab=rules" { (rules.source("ita_share")) } "). The gold price and its uncertainty start at the price deck in " a href="/data?tab=rules" { "Company rules" } " (" (rules.source("gold_base")) "): the base price, with the low and high as the 10th and 90th percentiles. Move a slider for a what-if." }
                    }
                }
                div.out #proc {
                    @match &r {
                        Err(e) => div.flash.err { (e) },
                        Ok(o) => (results(&s, o)),
                    }
                }
            }
        }
        }
    }
}

/// The plant's right panel: where the gold goes, what it uses, and the
/// what-if these settings give.
fn side(o: &Outcome) -> Markup {
    let b = &o.balance;
    let check = b.feed.gold_g - (b.gravity.gold_g + b.leach_gold.gold_g + b.tailings.gold_g);
    let feed = b.feed.gold_g.max(1e-9);
    let parts = [
        ("Gravity", b.gravity, "var(--acc)"),
        ("Leach (CIL)", b.leach_gold, "var(--acc)"),
        ("Tailings", b.tailings, "var(--bad)"),
    ];
    // Feed on the left, three outlets in the middle, the gold room on the right.
    let (h, gap) = (150.0, 8.0);
    let mut y = 10.0;
    let mut left = 10.0;
    let mut flows = String::new();
    let mut nodes = Vec::new();
    for (name, st, col) in parts {
        let t = h * st.gold_g / feed;
        let _ = write!(flows, "<path d=\"M10 {left:.1}C70 {left:.1} 70 {y:.1} 130 {y:.1}V{:.1}C70 {:.1} 70 {:.1} 10 {:.1}Z\" style=\"fill:{col};opacity:.28\"/>", y + t, y + t, left + t, left + t);
        nodes.push((name, st, col, y, t));
        left += t;
        y += t + gap;
    }
    let won = nodes[0].4 + nodes[1].4;
    html! {
        div.ph {
            span.eb { "Where the gold goes, per year" }
            span class={"vd " (if check.abs() < 1e-3 { "ok" } else { "bad" })} { (if check.abs() < 1e-3 { "balance closes" } else { "balance off" }) }
        }
        svg viewBox="0 0 360 180" style="width:100%;display:block" role="img" aria-label="Where the gold goes" {
            (PreEscaped(flows))
            rect x="2" y="10" width="8" height=(h) style="fill:var(--ink)" {}
            text x="14" y="26" style="fill:var(--ink);font-size:11px;font-weight:600" { "Mill feed" }
            text x="14" y="39" style="fill:var(--muted);font:10px var(--mono)" { (format!("{:.0} oz", b.feed.oz())) }
            @for (name, st, col, y, t) in &nodes {
                rect x="130" y=(format!("{y:.1}")) width="8" height=(format!("{:.1}", t.max(1.5))) style={"fill:" (col)} {}
                text x="144" y=(format!("{:.1}", y + 12.0)) style="fill:var(--ink);font-size:11px;font-weight:600" { (name) }
                text x="144" y=(format!("{:.1}", y + 24.0)) style="fill:var(--muted);font:10px var(--mono)" { (format!("{:.0} oz · {:.0}%", st.oz(), 100.0 * st.gold_g / feed)) }
            }
            path d=(format!("M138 {top:.1}C200 {top:.1} 220 10 268 10V{end:.1}C220 {end:.1} 200 {bot:.1} 138 {bot:.1}Z", top = nodes[0].3, end = 10.0 + won, bot = nodes[1].3 + nodes[1].4)) style="fill:var(--acc);opacity:.18" {}
            rect x="268" y="10" width="8" height=(format!("{won:.1}")) style="fill:var(--acc)" {}
            text x="282" y=(format!("{:.1}", 10.0 + won / 2.0 - 6.0)) style="fill:var(--ink);font-size:11px;font-weight:600" { "Gold room" }
            text x="282" y=(format!("{:.1}", 10.0 + won / 2.0 + 7.0)) style="fill:var(--muted);font:10px var(--mono)" { (format!("{:.0} oz", (b.gravity.gold_g + b.leach_gold.gold_g) / GRAMS_PER_TROY_OZ)) }
            text x="282" y=(format!("{:.1}", 10.0 + won / 2.0 + 19.0)) style="fill:var(--acc);font:600 10px var(--mono)" { (format!("{:.1}%", b.recovery * 100.0)) }
        }
        p.small.muted style="margin:0" { "Gold in − gold out = " (format!("{check:.1e}")) " g." }
        span.eb style="margin-top:6px" { "Power, reagents and waste, per year" }
        div {
            div.kv { span { "Grinding energy (Bond)" } span { (format!("{:.0} MWh", b.grind_mwh_y)) } }
            div.kv { span { "Sodium cyanide" } span { (format!("{:.0} t", b.nacn_t_y)) } }
            div.kv { span { "Lime" } span { (format!("{:.0} t", b.lime_t_y)) } }
            div.kv { span { "SO₂ to destroy cyanide" } span { (format!("{:.0} t", b.so2_t_y)) } }
            div.kv { span { "Water with the tailings" } span { (svg::short(b.tail_water_m3_y)) " m³" } }
        }
        span.eb style="margin-top:6px" { "A what-if, not the call" }
        p.small style="margin:0" {
            "These settings: " (format!("{:.1}%", b.recovery * 100.0)) " recovery"
            @if let Some(x) = o.summary { ", NPV P50 " b { (money(x.p50)) } }
            ". Step 5 uses your saved settings: save these below to move the call."
        }
    }
}

fn results(s: &Settings, o: &Outcome) -> Markup {
    let b = &o.balance;
    let life = o.base_years.len() - 1;
    let oz_y = (b.gravity.gold_g + b.leach_gold.gold_g) / GRAMS_PER_TROY_OZ;
    let total_oz: f64 =
        o.base_years.iter().skip(1).map(|y| y.revenue).sum::<f64>() / (s.price * s.payable);
    let cost_oz = o
        .base_years
        .iter()
        .skip(1)
        .map(|y| y.opex + y.royalty)
        .sum::<f64>()
        / total_oz.max(1.0);
    let sm = o.summary;
    let flows_sorted = {
        let mut v = o.npvs.clone();
        v.sort_by(f64::total_cmp);
        v
    };
    let check = b.feed.gold_g - (b.gravity.gold_g + b.leach_gold.gold_g + b.tailings.gold_g);
    html! {
        div.stats {
            (stat("Feed", &format!("{} t @ {:.2} g/t", svg::short(o.tonnes), o.grade), &o.source_note))
            (stat("Recovery", &format!("{:.1}%", b.recovery * 100.0), &format!("{:.0} oz a year", oz_y)))
            (stat("Mine life", &format!("{life} years"), &format!("{} oz recovered", svg::short(total_oz))))
            (stat("Cash cost", &format!("US${cost_oz:.0}/oz"), "operating cost and royalty"))
            (stat("NPV P50", &sm.map_or("–".into(), |x| money(x.p50)), &sm.map_or(String::new(), |x| format!("P90 {} · P10 {}", money(x.p90), money(x.p10)))))
            (stat("Futures that make money", &sm.map_or("–".into(), |x| format!("{:.0}%", x.p_positive * 100.0)), "this plant, with the ore as assumed"))
        }
        div.card {
            div.row style="justify-content:space-between" { h2 style="margin:0" { "Flowsheet and mass balance (per year)" } span.small.muted { "E17 gold plant" (badge("rule")) " · E16 Bond" (badge("ref")) " · E20 SO₂ : CN⁻" (badge("ref")) } }
            (PreEscaped(flowsheet(b)))
            p.small.muted { "Gold in − gold out = " (format!("{check:.3e}")) " g: the balance closes. Gravity concentrate mass is taken as negligible, so all solids report to tailings." }
        }
        div.grid.g2e style="margin-top:14px" {
            div.card {
                h2 { "Balance" }
                table.t {
                    thead { tr { th { "Stream" } th.n { "Solids t/y" } th.n { "Gold g/t" } th.n { "Gold oz/y" } th.n { "Share" } } }
                    tbody {
                        @for (name, st) in [("Mill feed", b.feed), ("Gravity concentrate", b.gravity), ("Leach feed", b.leach_feed), ("Gold from carbon", b.leach_gold), ("Tailings", b.tailings)] {
                            tr { td { (name) } td.n { (svg::short(st.tonnes)) } td.n { @if st.tonnes > 0.0 { (format!("{:.3}", st.grade())) } @else { "–" } } td.n { (format!("{:.0}", st.oz())) } td.n { (format!("{:.1}%", st.gold_g / b.feed.gold_g.max(1e-9) * 100.0)) } }
                        }
                    }
                }
                h3 { "Power, reagents and waste" }
                table.t { tbody {
                    tr { td { "Grinding energy (Bond)" } td.n { (format!("{:.1} kWh/t", b.grind_kwh_t)) } td.n { (format!("{:.0} MWh/y", b.grind_mwh_y)) } }
                    tr { td { "Mill power while running" } td.n { (format!("{:.0} t/h", b.tph)) } td.n { (format!("{:.2} MW", b.grind_kw / 1000.0)) } }
                    tr { td { "Sodium cyanide" } td.n { (format!("{:.2} kg/t", s.plant.nacn_kg_t)) } td.n { (format!("{:.0} t/y", b.nacn_t_y)) } }
                    tr { td { "Lime" } td.n { (format!("{:.2} kg/t", s.plant.lime_kg_t)) } td.n { (format!("{:.0} t/y", b.lime_t_y)) } }
                    tr { td { "WAD cyanide to detox" } td.n { (format!("{:.0} mg/L", s.plant.tail_cn_mg_l)) } td.n { (format!("{:.1} t/y", b.tail_cn_t_y)) } }
                    tr { td { "SO₂ to destroy it (1:1 molar)" } td.n { "2.46 g/g" } td.n { (format!("{:.1} t/y", b.so2_t_y)) } }
                    tr { td { "Tailings solids" } td.n { (format!("{:.0}% solids", s.plant.tail_solids * 100.0)) } td.n { (svg::short(b.tailings.tonnes)) " t/y" } }
                    tr { td { "Water with the tailings" } td.n {} td.n { (svg::short(b.tail_water_m3_y)) " m³/y" } }
                } }
            }
            div.card {
                h2 { "This plant, with the ore as assumed: NPV across " (o.npvs.len()) " realisations" }
                (PreEscaped(svg::histogram(&o.npvs.iter().map(|v| v / 1e6).collect::<Vec<_>>(), 30, "NPV, US$ millions", &sm.map_or(vec![], |x| vec![("P90", x.p90 / 1e6), ("P50", x.p50 / 1e6), ("P10", x.p10 / 1e6)]))))
                @if let Some(x) = sm {
                    table.t { tbody {
                        tr { td { "Chance NPV is above zero" } td.n { b { (format!("{:.0}%", x.p_positive * 100.0)) } } }
                        tr { td { "Mean of the worst 10% (CVaR)" } td.n { (money(x.cvar10)) } }
                        tr { td { "Base case NPV (P50 feed, base price)" } td.n { (money(o.base_npv)) } }
                        @for (price, npv) in o.deck {
                            tr { td { "Base case at the price deck's US$" (crate::mine::grouped(price)) "/oz" } td.n { (money(npv)) } }
                        }
                        tr { td { "Base case IRR" } td.n { (o.base_irr.map_or("–".into(), |v| format!("{:.1}%", v * 100.0))) } }
                        tr { td { "Spread P10 − P90" } td.n { (money(flows_sorted.last().copied().unwrap_or(0.0).min(x.p10) - x.p90)) } }
                    } }
                }
                p.small.muted { "Each realisation pairs the deposit's tonnes and grade from Exploration with its own gold price, so a rich deposit is never mixed with another run's plant or price. E24 DCF" (badge("ref")) }
            }
        }
        @if let Some(x) = &o.pit {
            div.card style="margin-top:14px" {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "Pit shell and schedule" } span.small.muted { (pit::ENGINE) (badge("rule")) } }
                p { (x.sentence()) " The estimate holds " (svg::short(x.resource_t)) " t above the " (format!("{:.2}", s.cutoff)) " g/t cut-off; the pit mines only what pays for the waste above it, down to its own break-even grade." }
                p.small.muted { "Screening: the floating cone can miss a pit that pays only when two cones are taken together. Shells at 60%, 80% and 100% of the gold price are mined in turn, bench by bench from the top. The ground is the collar surface; density is 2.6 t/m³. Mining costs US$" (format!("{:.2}", x.mine_usd_t)) " a tonne moved; the operating cost already pays for mining the ore, so the cash flow adds it for the waste only. The cash flow feeds the plant evenly and spreads the waste over the ore; it does not yet follow this schedule's uneven years." }
                div.scroll style="max-height:300px" {
                    table.t {
                        thead { tr { th { "Year" } th.n { "Moved" } th.n { "Ore" } th.n { "Grade g/t" } th.n { "Gold oz" } th.n { "Pit depth m" } } }
                        tbody {
                            @for (i, y) in x.years.iter().enumerate() {
                                tr { td { (i + 1) } td.n { (svg::short(y.moved)) } td.n { (svg::short(y.ore)) } td.n { @if y.ore > 0.0 { (format!("{:.2}", y.grade)) } @else { "–" } } td.n { (format!("{:.0}", y.ounces)) } td.n { (format!("{:.0}", y.depth)) } }
                            }
                        }
                    }
                }
            }
        }
        div.card style="margin-top:14px" {
            h2 { "Base case cash flow" }
            (PreEscaped(svg::lines_w(&[("after-tax cash, US$m", "#e2b44a", o.base_flows.iter().enumerate().map(|(i, v)| (i as f64, v / 1e6)).collect()), ("cumulative, US$m", "#4fb3a9", o.base_flows.iter().scan(0.0, |a, v| { *a += v; Some(*a) }).enumerate().map(|(i, v)| (i as f64, v / 1e6)).collect())], "year", "US$m", true, 1100.0, 260.0)))
            div.scroll style="max-height:300px;margin-top:8px" {
                table.t {
                    thead { tr { th { "Year" } th.n { "Revenue" } th.n { "Royalty" } th.n { "Opex" } th.n { "Capex" } th.n { "Closure" } th.n { "Tax" } th.n { "Cash" } } }
                    tbody {
                        @for (i, (y, c)) in o.base_years.iter().zip(economics::after_tax_cash_my(&o.base_years, s.ita)).enumerate() {
                            tr { td { (i) } td.n { (money(y.revenue)) } td.n { (money(y.royalty)) } td.n { (money(y.opex)) } td.n { (money(y.capex)) } td.n { (money(y.closure)) } td.n { (money(c.tax)) } td.n { b { (money(c.cash)) } } }
                        }
                    }
                }
            }
        }
    }
}

fn flowsheet(b: &Balance) -> String {
    let mut s = String::from("<svg class=chart viewBox=\"0 0 1100 300\" xmlns=\"http://www.w3.org/2000/svg\"><defs><marker id=ar viewBox=\"0 0 10 10\" refX=9 refY=5 markerWidth=7 markerHeight=7 orient=auto><path d=\"M0 0L10 5L0 10z\" fill=\"#8fa3bf\"/></marker></defs>");
    let boxx = |s: &mut String,
                x: f64,
                y: f64,
                w: f64,
                title: &str,
                l1: &str,
                l2: &str,
                col: &str| {
        let _ = write!(s, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"70\" rx=8 fill=\"#1b2537\" stroke=\"{col}\" stroke-width=1.5 /><text x=\"{}\" y=\"{}\" text-anchor=middle style=\"fill:#e6ebf3;font-weight:650;font-size:13px\">{title}</text><text x=\"{}\" y=\"{}\" text-anchor=middle>{l1}</text><text x=\"{}\" y=\"{}\" text-anchor=middle>{l2}</text>", x + w / 2.0, y + 22.0, x + w / 2.0, y + 42.0, x + w / 2.0, y + 58.0);
    };
    let arrow = |s: &mut String, d: &str, label: &str, lx: f64, ly: f64| {
        let _ = write!(s, "<path d=\"{d}\" fill=none stroke=\"#8fa3bf\" stroke-width=1.6 marker-end=\"url(#ar)\" /><text x=\"{lx}\" y=\"{ly}\" text-anchor=middle style=\"font-size:10.5px\">{label}</text>");
    };
    let oz = |g: f64| format!("{:.0} oz", g / GRAMS_PER_TROY_OZ);
    boxx(
        &mut s,
        10.0,
        40.0,
        120.0,
        "ROM ore",
        &format!("{} t/y", svg::short(b.feed.tonnes)),
        &format!("{:.2} g/t", b.feed.grade()),
        "#6f7f98",
    );
    boxx(
        &mut s,
        170.0,
        40.0,
        140.0,
        "Crush and grind",
        &format!("{:.1} kWh/t", b.grind_kwh_t),
        &format!("{:.2} MW, {:.0} t/h", b.grind_kw / 1000.0, b.tph),
        "#6f7f98",
    );
    boxx(
        &mut s,
        350.0,
        40.0,
        130.0,
        "Gravity",
        &format!(
            "{:.0}% of gold",
            b.gravity.gold_g / b.feed.gold_g.max(1e-9) * 100.0
        ),
        &oz(b.gravity.gold_g),
        "#e2b44a",
    );
    boxx(
        &mut s,
        520.0,
        40.0,
        150.0,
        "CIL leach",
        &format!("{:.0} t/y NaCN", b.nacn_t_y),
        &format!("{:.0} t/y lime", b.lime_t_y),
        "#4fb3a9",
    );
    boxx(
        &mut s,
        710.0,
        40.0,
        150.0,
        "Elution and EW",
        "strip carbon",
        &oz(b.leach_gold.gold_g),
        "#4fb3a9",
    );
    boxx(
        &mut s,
        900.0,
        40.0,
        180.0,
        "Gold room: doré",
        &oz(b.gravity.gold_g + b.leach_gold.gold_g),
        &format!("{:.1}% recovery", b.recovery * 100.0),
        "#e2b44a",
    );
    boxx(
        &mut s,
        520.0,
        190.0,
        150.0,
        "Cyanide detox",
        &format!("{:.1} t/y WAD CN", b.tail_cn_t_y),
        &format!("{:.1} t/y SO₂", b.so2_t_y),
        "#e0604f",
    );
    boxx(
        &mut s,
        710.0,
        190.0,
        200.0,
        "Tailings storage",
        &format!(
            "{} t/y @ {:.3} g/t",
            svg::short(b.tailings.tonnes),
            b.tailings.grade()
        ),
        &format!("{} m³/y water", svg::short(b.tail_water_m3_y)),
        "#e0604f",
    );
    arrow(&mut s, "M130 75H168", "", 0.0, 0.0);
    arrow(&mut s, "M310 75H348", "", 0.0, 0.0);
    arrow(&mut s, "M480 75H518", "", 0.0, 0.0);
    arrow(&mut s, "M670 75H708", "", 0.0, 0.0);
    arrow(&mut s, "M860 75H898", "", 0.0, 0.0);
    arrow(
        &mut s,
        "M415 40V18H990V38",
        "concentrate (intensive leach)",
        700.0,
        13.0,
    );
    arrow(
        &mut s,
        "M595 110V188",
        &format!("{:.0} oz in tail", b.tailings.gold_g / GRAMS_PER_TROY_OZ),
        640.0,
        152.0,
    );
    arrow(&mut s, "M670 225H708", "", 0.0, 0.0);
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// J6.5: the pit and step 5 size each block at its domain's density.
    #[test]
    fn the_pit_and_step_5_use_the_density_by_domain() {
        let demo = Project::demo();
        let mut p = Project::company();
        for t in ["collars", "surveys", "assays"] {
            let csv = demo.table(t).expect(t).to_csv();
            crate::data::import(&mut p, t, "replace", &csv).unwrap();
        }
        let s = Settings::for_project(&p, &HashMap::new());
        let before = run(&p, &s).unwrap();
        // Every domain measured at 2.0 t/m³, against the one density of 2.6.
        let d = p.drilling();
        let mut csv = String::from("hole_id,from,to,density\n");
        for c in ["OX", "TR", "FR"] {
            let (h, i) = d
                .holes
                .iter()
                .find_map(|h| h.intervals.iter().find(|i| i.domain == c).map(|i| (h, i)))
                .expect(c);
            csv.push_str(&format!("{},{},{},2.0\n", h.id, i.from, i.to));
        }
        crate::data::import(&mut p, "density", "replace", &csv).unwrap();
        let after = run(&p, &s).unwrap();
        let (a, b) = (after.pit.as_ref().unwrap(), before.pit.as_ref().unwrap());
        assert!(
            (a.resource_t / b.resource_t - 2.0 / 2.6).abs() < 1e-9,
            "{} {}",
            a.resource_t,
            b.resource_t
        );
        let moved = |x: &PitSummary| x.ore_t + x.waste_t;
        assert!(moved(a) < moved(b) * 0.9, "the pit moves lighter rock");
        assert!(after.tonnes < before.tonnes * 0.9);
    }

    /// Step 5's working page leads with step 5's own call, and the plant
    /// sandbox below it makes no call of its own.
    #[test]
    fn the_gold_page_leads_with_step_5s_call() {
        let p = Project::demo();
        let h = page(&p, &HashMap::new()).into_string();
        let five = &crate::journey::steps(&p)[4];
        let answer = maud::html! { (five.answer) }.into_string();
        assert!(h.contains(&answer), "{}", five.answer);
        assert!(
            h.find(&answer) < h.find("This plant, with the ore as assumed"),
            "step 5 first"
        );
        assert!(
            !h.contains("Go bar") && !h.contains(">Decision<"),
            "one call on the page"
        );
        // Too few holes: step 5 says so, and the sandbox still shows.
        let c = Project::company();
        let h = page(&c, &HashMap::new()).into_string();
        let answer = maud::html! { (crate::journey::steps(&c)[4].answer) }.into_string();
        assert!(h.contains(&answer) && h.contains("id=\"proc\""));
    }

    fn with(kv: &[(&str, &str)]) -> Settings {
        Settings::from(
            &kv.iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
    }

    #[test]
    fn a_pit_takes_less_ore_than_the_resource_and_moves_waste() {
        // At US$2,500/oz the pit leaves deep ore behind. At the deck's base it
        // reaches down to a lower break-even grade, so it can take more.
        let o = run(&Project::demo(), &with(&[("price", "2500")])).unwrap();
        let pit = o.pit.as_ref().expect("a pit on the estimate");
        assert!(
            pit.ore_t > 0.0 && pit.ore_t < pit.resource_t,
            "{} of {}",
            pit.ore_t,
            pit.resource_t
        );
        assert!(pit.waste_t > 0.0 && pit.depth > 0.0);
        assert_eq!((o.tonnes, o.grade), (pit.ore_t, pit.grade));
    }

    #[test]
    fn dearer_mining_makes_a_smaller_pit_and_a_lower_value() {
        let p = Project::demo();
        let cheap = run(&p, &with(&[("mine", "2")])).unwrap();
        let dear = run(&p, &with(&[("mine", "9")])).unwrap();
        let (c, d) = (cheap.pit.unwrap(), dear.pit.unwrap());
        assert!(
            d.ore_t + d.waste_t < c.ore_t + c.waste_t,
            "the dear pit moves less"
        );
        assert!(dear.base_npv < cheap.base_npv);
    }

    #[test]
    fn ore_pays_the_operating_cost_once_and_waste_adds_to_it() {
        let s = with(&[]);
        let i = pit_inputs(&s, 0.9, 4.0);
        assert!((i.process_cost + i.mine_cost - s.opex_t).abs() < 1e-9);
        let o = run(&Project::demo(), &s).unwrap();
        let pit = o.pit.unwrap();
        let y = &o.base_years[1];
        let t = s.plant.tonnes_per_year.min(pit.ore_t);
        let want = t * (s.opex_t + pit.waste_t / pit.ore_t * pit.mine_usd_t);
        assert!((y.opex / want - 1.0).abs() < 1e-9, "{} vs {want}", y.opex);
    }

    #[test]
    fn the_mine_moves_rock_fast_enough_to_feed_the_plant() {
        let o = run(&Project::demo(), &with(&[])).unwrap();
        let pit = o.pit.unwrap();
        let plant_years = o.base_years.len() - 1;
        assert!(
            pit.years.len().abs_diff(plant_years) <= 1,
            "{} vs {plant_years}",
            pit.years.len()
        );
    }

    #[test]
    fn the_deck_npvs_rise_with_the_price_and_the_base_one_is_the_base_case() {
        let o = run(&Project::demo(), &with(&[])).unwrap();
        let [(lp, l), (bp, b), (hp, h)] = o.deck;
        assert_eq!((lp, bp, hp), (3100.0, 3650.0, 4350.0));
        assert!(l < b && b < h, "{l} {b} {h}");
        assert!((b - o.base_npv).abs() < 1.0, "{b} vs {}", o.base_npv);
    }

    #[test]
    fn hand_entered_feed_skips_the_pit() {
        let o = run(&Project::demo(), &with(&[("source", "manual")])).unwrap();
        assert!(o.pit.is_none());
        assert_eq!(o.tonnes, 5e6);
    }

    #[test]
    fn the_outcomes_are_scaled_to_the_pit() {
        let o = run(&Project::demo(), &with(&[])).unwrap();
        let mut v = o.npvs.clone();
        v.sort_by(f64::total_cmp);
        let p50 = economics::percentile(&v, 0.5);
        // The outcomes and the base case value the same pit, so they agree.
        assert!(
            (p50 - o.base_npv).abs() < 0.25 * o.base_npv.abs().max(1e6),
            "{p50} vs {}",
            o.base_npv
        );
    }

    #[test]
    fn the_cash_flow_uses_malaysian_allowances_and_the_ecer_allowance() {
        let o = run(&Project::demo(), &Settings::from(&HashMap::new())).expect("demo runs");
        let want: Vec<f64> = economics::after_tax_cash_my(&o.base_years, Rules::defaults().ita())
            .iter()
            .map(|c| c.cash)
            .collect();
        assert_eq!(o.base_flows, want);
    }
}
