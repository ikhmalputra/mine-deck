//! The Processing centre: the gold flowsheet with its mass balance, power,
//! reagents and waste, carried through to ounces, royalty and NPV on the same
//! realisations as the Exploration centre's estimate.

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::economics::{self, Ita, Year};
use mine_deck_engines::gold_plant::{self, Balance, Plant, GRAMS_PER_TROY_OZ};
use mine_deck_engines::royalty;
use mine_deck_platform::Realisation;

use crate::exploration;
use crate::layout::{badge, slider, stat};
use crate::project::{Method, Project};
use crate::rules::Rules;
use crate::store::num;
use crate::svg;

pub struct Settings {
    pub source: String,
    pub method: Method,
    pub cutoff: f64,
    pub manual_tonnes: f64,
    pub manual_grade: f64,
    pub plant: Plant,
    pub price: f64,
    pub price_sd: f64,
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
            price: g("price", 2500.0),
            price_sd: g("price_sd", 15.0).max(0.0) / 100.0,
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
        if !q.contains_key("closure") {
            if let Some(m) = crate::ops_page::closure_usd_m(p) {
                s.closure_m = m;
            }
        }
        s
    }
}

/// Years of cash for a deposit of `tonnes` at `grade`.
fn years(s: &Settings, b: &Balance, tonnes: f64, grade: f64, price: f64) -> Vec<Year> {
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
        let oz = t * grade * b.recovery / GRAMS_PER_TROY_OZ;
        let revenue = oz * price * s.payable;
        // Royalty through the E24 royalty engine, in cents, rounded half up.
        let royalty = royalty::apply_bp((revenue * 100.0).round() as i64, bp) as f64 / 100.0;
        out.push(Year {
            revenue,
            royalty,
            opex: t * s.opex_t,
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
    let base_years = years(s, &balance, tonnes, grade, s.price);
    let base_flows = flows(&base_years, s.ita);
    let base_npv = economics::npv(s.discount, &base_flows);
    let base_irr = economics::irr(&base_flows);
    // One path from rock to cash: realisation r of the deposit with price r.
    let n = if reals.is_empty() {
        exploration::REALISATIONS
    } else {
        reals.len() as u32
    };
    let npvs: Vec<f64> = (0..n)
        .map(|i| {
            let (t, g) = reals
                .get(i as usize)
                .map_or((tonnes, grade), |r| (r.tonnes, r.grade));
            let mut rng = Realisation {
                index: i,
                seed: exploration::SEED,
            }
            .stream("E23 price");
            let price =
                s.price * (s.price_sd * rng.next_normal() - s.price_sd * s.price_sd / 2.0).exp();
            if t <= 0.0 {
                return economics::npv(
                    s.discount,
                    &flows(&years(s, &balance, 0.0, 0.0, price), s.ita),
                );
            }
            let mut pl = plant;
            pl.head_grade = g;
            let b = gold_plant::balance(&pl).map_or(balance, fixed);
            economics::npv(s.discount, &flows(&years(s, &b, t, g, price), s.ita))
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
        h1 { "Processing centre" }
        p.lede { "Turn rock into product on paper first. Choose the gold route the ore calls for and test it against the four Pahang mines, balance the plant to the gram and carry it to NPV, follow ion-adsorption clay through leach, purification and solvent extraction element by element, or run iron ore, bauxite, tin, silica sand and monazite to a product and a value." }
        nav.tabs { @for (k, label) in tabs { a href={"/processing?tab=" (k)} class=[(k == tab).then_some("on")] { (label) } } }
        @if let Some(m) = q.get("msg") { div.flash { (m) } }
        @match tab {
            "route" => (crate::route_page::page(q)),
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
    html! {
        (crate::live::gold_hero())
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
                        (slider("opex", "Operating cost", s.opex_t, 10.0, 80.0, 0.5, "US$/t"))
                        (slider("capex", "Initial capital", s.capex_m, 10.0, 600.0, 5.0, "US$m"))
                        (slider("closure", "Closure cost", s.closure_m, 0.0, s.closure_m.max(80.0).ceil(), 0.1, "US$m"))
                        (slider("royalty", "State royalty (starts at Company rules)", s.royalty_pct, 0.0, 15.0, 0.25, "%"))
                        (slider("disc", "Discount rate", s.discount * 100.0, 0.0, 15.0, 0.5, "%"))
                        (slider("payable", "Payable gold", s.payable * 100.0, 90.0, 100.0, 0.1, "%"))
                        (slider("holes", "More drill holes", s.holes, 1.0, 60.0, 1.0, "holes"))
                        (slider("hole_m", "Length of each hole", s.hole_m, 20.0, 400.0, 10.0, "m"))
                        (slider("drill_usd_m", "Drilling cost, all-in", s.drill_usd_m, 50.0, 600.0, 10.0, "US$/m"))
                        p.small.muted { "Corporate tax 24% (Malaysia) with losses carried forward, Schedule 3 plant allowances (20% then 14% a year) and an investment tax allowance of " (format!("{:.0}% of capital against up to {:.0}% of income", s.ita.share * 100.0, s.ita.offset * 100.0)) " (" a href="/data?tab=rules" { (rules.source("ita_share")) } "). Set the gold price to today's price; it is an input, not a forecast." }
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
    let verdict = verdict(sm, s.go);
    let check = b.feed.gold_g - (b.gravity.gold_g + b.leach_gold.gold_g + b.tailings.gold_g);
    html! {
        div.stats {
            (stat("Feed", &format!("{} t @ {:.2} g/t", svg::short(o.tonnes), o.grade), &o.source_note))
            (stat("Recovery", &format!("{:.1}%", b.recovery * 100.0), &format!("{:.0} oz a year", oz_y)))
            (stat("Mine life", &format!("{life} years"), &format!("{} oz recovered", svg::short(total_oz))))
            (stat("Cash cost", &format!("US${cost_oz:.0}/oz"), "operating cost and royalty"))
            (stat("NPV P50", &sm.map_or("–".into(), |x| money(x.p50)), &sm.map_or(String::new(), |x| format!("P90 {} · P10 {}", money(x.p90), money(x.p10)))))
            div.stat { div.sl { "Decision" } div.sv { span class={"pill " (verdict.1)} style="font-size:18px" { (verdict.0) } } div.sn { (verdict.2) } }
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
                h2 { "NPV across " (o.npvs.len()) " realisations" }
                (PreEscaped(svg::histogram(&o.npvs.iter().map(|v| v / 1e6).collect::<Vec<_>>(), 30, "NPV, US$ millions", &sm.map_or(vec![], |x| vec![("P90", x.p90 / 1e6), ("P50", x.p50 / 1e6), ("P10", x.p10 / 1e6)]))))
                @if let Some(x) = sm {
                    table.t { tbody {
                        tr { td { "Chance NPV is above zero" } td.n { b { (format!("{:.0}%", x.p_positive * 100.0)) } } }
                        tr { td { "Mean of the worst 10% (CVaR)" } td.n { (money(x.cvar10)) } }
                        tr { td { "Base case NPV (P50 feed, base price)" } td.n { (money(o.base_npv)) } }
                        tr { td { "Base case IRR" } td.n { (o.base_irr.map_or("–".into(), |v| format!("{:.1}%", v * 100.0))) } }
                        tr { td { "Spread P10 − P90" } td.n { (money(flows_sorted.last().copied().unwrap_or(0.0).min(x.p10) - x.p90)) } }
                    } }
                }
                p.small.muted { "Each realisation pairs the deposit's tonnes and grade from Exploration with its own gold price, so a rich deposit is never mixed with another run's plant or price. E24 DCF" (badge("ref")) }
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
