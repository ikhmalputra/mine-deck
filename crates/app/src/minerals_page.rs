//! Processing centre, the other minerals: iron ore, bauxite, tin, silica sand,
//! and monazite and xenotime. Pick the mineral, give the feed, read what comes
//! out (E22 and E21), where it goes next (E19) and what it is worth (E24).

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::beneficiation::{
    self as bene, Balance, Bauxite, Iron, Silica, Tin, FINES_LIMIT, SN_IN_SNO2,
};
use mine_deck_engines::cascade;
use mine_deck_engines::economics::{self, Ita, Year};
use mine_deck_engines::monazite::{self, Crack};
use mine_deck_engines::ree::{ELEMENTS, SPLITS};
use mine_deck_engines::royalty;
use mine_deck_platform::Realisation;

use crate::layout::{badge, slider, stat};
use crate::processing::{money, verdict};
use crate::project::Project;
use crate::rules::Rules;
use crate::store::num;
use crate::{exploration, ree_page, svg};

const MINERALS: [(&str, &str); 5] = [
    ("iron", "Iron ore"),
    ("bauxite", "Bauxite"),
    ("tin", "Tin"),
    ("silica", "Silica sand"),
    ("monazite", "Monazite and xenotime"),
];
/// Least Fe a concentrate must carry to be sold against the 62% index. A
/// scenario input, not a market rule.
const FE_SALE: f64 = 0.55;
/// Most Fe₂O₃ in grade B glass sand (MS 701:2017, as quoted in a secondary
/// source).
const GLASS_FE2O3: f64 = 0.00015;

/// A slider: key, label, default, min, max, step, unit.
type Field = (&'static str, &'static str, f64, f64, f64, f64, &'static str);

/// The route choices of a mineral that has more than one.
fn routes(m: &str) -> &'static [&'static str] {
    match m {
        "iron" => &[
            "Magnetic separator (Kuala Lipis plant)",
            "Table on crusher waste (test A)",
            "Table on tailings (test C)",
        ],
        "silica" => &["Spirals, high yield", "Spirals, low yield"],
        _ => &[],
    }
}

fn iron_of(route: usize) -> Iron {
    match route {
        0 => Iron::magnetic(),
        k => Iron::mozley(k - 1),
    }
}

/// The feed and plant sliders, starting from the engine's own defaults.
fn feed_fields(m: &str, route: usize) -> Vec<Field> {
    let pc = |v: f64| v * 100.0;
    match m {
        "bauxite" => {
            let d = Bauxite::default();
            vec![
                ("mt", "Raw ore", d.tonnes / 1e6, 0.1, 5.0, 0.05, "Mt/y"),
                (
                    "fines",
                    "Fines under 2.5 mm",
                    pc(d.fines),
                    5.0,
                    70.0,
                    0.01,
                    "%",
                ),
                (
                    "kept",
                    "Fines the screen keeps",
                    pc(d.kept),
                    0.0,
                    100.0,
                    0.01,
                    "%",
                ),
                (
                    "al_l",
                    "Al₂O₃ in lumps",
                    pc(d.lump[0]),
                    25.0,
                    60.0,
                    0.5,
                    "%",
                ),
                (
                    "al_f",
                    "Al₂O₃ in fines",
                    pc(d.fine[0]),
                    15.0,
                    60.0,
                    0.5,
                    "%",
                ),
                ("si_l", "SiO₂ in lumps", pc(d.lump[1]), 0.0, 20.0, 0.1, "%"),
                ("si_f", "SiO₂ in fines", pc(d.fine[1]), 0.0, 40.0, 0.1, "%"),
            ]
        }
        "tin" => {
            let d = Tin::default();
            vec![
                ("mt", "Alluvium", d.tonnes / 1e6, 0.1, 10.0, 0.05, "Mt/y"),
                (
                    "sn",
                    "Tin in the ground",
                    pc(d.sn),
                    0.005,
                    0.5,
                    0.005,
                    "% Sn",
                ),
                ("ilm", "Ilmenite", pc(d.heavies[0]), 0.0, 2.0, 0.01, "%"),
                ("mon", "Monazite", pc(d.heavies[1]), 0.0, 0.5, 0.005, "%"),
                ("xen", "Xenotime", pc(d.heavies[2]), 0.0, 0.5, 0.005, "%"),
                ("zir", "Zircon", pc(d.heavies[3]), 0.0, 1.0, 0.01, "%"),
                (
                    "grav",
                    "Cassiterite to gravity concentrate",
                    pc(d.gravity[0]),
                    20.0,
                    98.0,
                    0.01,
                    "%",
                ),
                (
                    "hgrav",
                    "Other heavies to it",
                    pc(d.gravity[1]),
                    10.0,
                    95.0,
                    1.0,
                    "%",
                ),
                (
                    "magnet",
                    "Magnet efficiency",
                    pc(d.magnet),
                    50.0,
                    100.0,
                    0.5,
                    "%",
                ),
                (
                    "tension",
                    "High-tension efficiency",
                    pc(d.tension),
                    50.0,
                    100.0,
                    0.5,
                    "%",
                ),
            ]
        }
        "silica" => {
            let d = Silica::default();
            vec![
                ("mt", "Raw sand", d.tonnes / 1e6, 0.05, 3.0, 0.05, "Mt/y"),
                (
                    "si",
                    "SiO₂ in raw sand",
                    pc(d.feed[0]),
                    90.0,
                    99.2,
                    0.01,
                    "%",
                ),
                (
                    "fe",
                    "Fe₂O₃ in raw sand",
                    pc(d.feed[1]),
                    0.04,
                    2.0,
                    0.01,
                    "%",
                ),
                (
                    "slimes",
                    "Lost as slimes",
                    pc(d.slimes.0),
                    0.0,
                    20.0,
                    0.5,
                    "%",
                ),
                (
                    "magrem",
                    "Fe₂O₃ the magnets remove",
                    pc(d.mag_removal),
                    0.0,
                    95.0,
                    1.0,
                    "%",
                ),
            ]
        }
        "monazite" => {
            // Starts from what the tin route makes.
            let t = bene::tin(&Tin::default()).expect("the defaults balance");
            let (conc, d) = (&t.out[2], Crack::default());
            vec![
                (
                    "mt",
                    "Concentrate",
                    conc.t.round(),
                    0.0,
                    200_000.0,
                    1.0,
                    "t/y",
                ),
                (
                    "mon",
                    "Monazite in it",
                    pc(conc.grade(2)),
                    0.0,
                    100.0,
                    0.1,
                    "%",
                ),
                (
                    "xen",
                    "Xenotime in it",
                    pc(conc.grade(3)),
                    0.0,
                    100.0,
                    0.1,
                    "%",
                ),
                (
                    "tho",
                    "ThO₂ in monazite",
                    pc(d.tho2[0]),
                    0.0,
                    12.0,
                    0.1,
                    "%",
                ),
                (
                    "crack",
                    "Cracked by caustic",
                    pc(d.crack),
                    50.0,
                    100.0,
                    0.5,
                    "%",
                ),
                (
                    "diss",
                    "Dissolved by acid",
                    pc(d.dissolve),
                    50.0,
                    100.0,
                    0.5,
                    "%",
                ),
                (
                    "thr",
                    "Thorium removed at pH 5.5",
                    pc(d.th_removal),
                    0.0,
                    100.0,
                    0.5,
                    "%",
                ),
            ]
        }
        _ => {
            let d = iron_of(route);
            vec![
                ("mt", "Feed", d.tonnes / 1e6, 0.05, 5.0, 0.05, "Mt/y"),
                ("fe", "Fe in feed", pc(d.fe), 5.0, 69.0, 0.01, "%"),
                (
                    "cfe",
                    "Fe in concentrate",
                    pc(d.conc_fe),
                    5.0,
                    70.0,
                    0.01,
                    "%",
                ),
                ("rec", "Fe recovery", pc(d.recovery), 0.0, 100.0, 0.01, "%"),
            ]
        }
    }
}

/// Prices and costs. None of them is sourced.
fn money_fields(m: &str) -> Vec<Field> {
    let (prices, opex, capex, closure): (Vec<Field>, f64, f64, f64) = match m {
        "bauxite" => (
            vec![(
                "price",
                "Bauxite FOB Kuantan",
                40.0,
                10.0,
                100.0,
                1.0,
                "US$/t",
            )],
            6.0,
            10.0,
            2.0,
        ),
        "tin" => (
            vec![
                (
                    "price",
                    "Tin (MSC)",
                    30_000.0,
                    10_000.0,
                    60_000.0,
                    500.0,
                    "US$/t Sn",
                ),
                ("payable", "Payable tin", 90.0, 40.0, 100.0, 1.0, "%"),
                ("ilmp", "Ilmenite", 250.0, 0.0, 600.0, 10.0, "US$/t"),
                ("zirp", "Zircon", 1500.0, 0.0, 3000.0, 50.0, "US$/t"),
            ],
            4.0,
            8.0,
            1.5,
        ),
        "silica" => (
            vec![
                ("price", "Glass-grade sand", 45.0, 10.0, 200.0, 1.0, "US$/t"),
                (
                    "price2",
                    "Sand off specification",
                    15.0,
                    0.0,
                    100.0,
                    1.0,
                    "US$/t",
                ),
            ],
            8.0,
            12.0,
            2.0,
        ),
        "monazite" => (
            vec![
                (
                    "price",
                    "Rare-earth basket",
                    25.0,
                    5.0,
                    100.0,
                    1.0,
                    "US$/kg",
                ),
                (
                    "payable",
                    "Paid for in solution",
                    35.0,
                    5.0,
                    100.0,
                    1.0,
                    "%",
                ),
            ],
            3000.0,
            15.0,
            3.0,
        ),
        _ => (
            vec![("price", "62% Fe index", 100.0, 40.0, 200.0, 1.0, "US$/t")],
            15.0,
            20.0,
            2.0,
        ),
    };
    let mut f = prices;
    f.extend([
        (
            "opex",
            "Operating cost per tonne fed",
            opex,
            0.0,
            opex * 4.0,
            opex / 20.0,
            "US$/t",
        ),
        ("capex", "Initial capital", capex, 0.0, 100.0, 0.5, "US$m"),
        ("closure", "Closure cost", closure, 0.0, 20.0, 0.5, "US$m"),
        ("life", "Years of ore", 10.0, 1.0, 30.0, 1.0, "years"),
        (
            "royalty",
            "State royalty (PMC to confirm)",
            10.0,
            0.0,
            20.0,
            0.25,
            "%",
        ),
        ("sd", "Price uncertainty", 15.0, 0.0, 40.0, 1.0, "%"),
        ("disc", "Discount rate", 8.0, 0.0, 15.0, 0.5, "%"),
    ]);
    f
}

/// What a route says: the balance, the headline numbers, what it earns a year.
struct Answer {
    balance: Option<Balance>,
    stats: Vec<(&'static str, String, String)>,
    /// Whether the product meets what its buyer needs, and the sentence.
    spec: (bool, String),
    revenue: f64,
    feed_t: f64,
    note: &'static str,
}

fn share(v: f64) -> String {
    let p = v * 100.0;
    if p != 0.0 && p.abs() < 0.1 {
        format!("{p:.3}%")
    } else {
        format!("{p:.2}%")
    }
}

fn product_stat(b: &Balance) -> (&'static str, String, String) {
    (
        "Product",
        format!("{} t/y", svg::short(b.out[0].t)),
        format!(
            "{}, {} of the feed",
            b.out[0].name,
            share(b.out[0].t / b.feed.t)
        ),
    )
}

fn run(m: &str, route: usize, v: &dyn Fn(&str) -> f64) -> Result<Answer, &'static str> {
    let pc = |k: &str| v(k) / 100.0;
    Ok(match m {
        "bauxite" => {
            let b = bene::bauxite(&Bauxite {
                tonnes: v("mt") * 1e6,
                fines: pc("fines"),
                kept: pc("kept"),
                lump: [pc("al_l"), pc("si_l")],
                fine: [pc("al_f"), pc("si_f")],
            })?;
            let p = &b.out[0];
            let ok = p.grade(0) <= FINES_LIMIT;
            Answer {
                stats: vec![
                    product_stat(&b),
                    ("Grade", format!("{} Al₂O₃", share(p.grade(1))), format!("{} SiO₂; the sale spec is about 44% and 3%", share(p.grade(2)))),
                    ("Fines in product", share(p.grade(0)), format!("{} in the raw ore", share(b.feed.grade(0)))),
                ],
                spec: (ok, if ok { "Under the 30% fines limit for sea transport. Moisture (10% at most) is not modelled.".into() } else { "Over the 30% fines limit: this cargo cannot be shipped, so it earns nothing.".into() }),
                revenue: if ok { p.t * v("price") } else { 0.0 },
                feed_t: b.feed.t,
                note: "Fines and what the screen keeps come from Bukit Goh samples. Al₂O₃ and SiO₂ by size are assumptions until the ore is assayed size by size.",
                balance: Some(b),
            }
        }
        "tin" => {
            let g = pc("hgrav");
            let d = Tin::default();
            let b = bene::tin(&Tin {
                tonnes: v("mt") * 1e6,
                sn: pc("sn"),
                heavies: [pc("ilm"), pc("mon"), pc("xen"), pc("zir")],
                gravity: [pc("grav"), g, g, g, g, d.gravity[5]],
                magnet: pc("magnet"),
                tension: pc("tension"),
            })?;
            let tin = &b.out[0];
            let sn_t = tin.parts[0] * SN_IN_SNO2;
            let sn_grade = tin.grade(0) * SN_IN_SNO2;
            Answer {
                stats: vec![
                    ("Tin concentrate", format!("{} t/y", svg::short(tin.t)), format!("{} Sn", share(sn_grade))),
                    ("Tin recovered", format!("{} t/y Sn", svg::short(sn_t)), format!("{} of the tin in the ground", share(b.recovery(0, 0)))),
                    ("Rare-earth concentrate", format!("{} t/y", svg::short(b.out[2].t)), "monazite and xenotime, for E21".into()),
                ],
                spec: (true, "Tin sold on its Sn content. The rare-earth concentrate is radioactive: amang rules apply, and it is valued on the monazite page, not here.".into()),
                revenue: sn_t * v("price") * pc("payable") + b.out[1].parts[1] * v("ilmp") + b.out[3].parts[4] * v("zirp"),
                feed_t: b.feed.t,
                note: "Cassiterite recovery starts at a Falcon and shaking-table test on Canadian tailings. Mineral shares in the ground and separator efficiencies are assumptions.",
                balance: Some(b),
            }
        }
        "silica" => {
            let (_, recovery, grade) = bene::SPIRAL[route];
            let d = Silica::default();
            let b = bene::silica(&Silica {
                tonnes: v("mt") * 1e6,
                feed: [pc("si"), pc("fe")],
                slimes: (pc("slimes"), d.slimes.1),
                spiral: (recovery, grade),
                mag_removal: pc("magrem"),
                ..d
            })?;
            let p = &b.out[0];
            let ok = p.grade(1) <= GLASS_FE2O3;
            Answer {
                stats: vec![
                    product_stat(&b),
                    ("Grade", format!("{} SiO₂", share(p.grade(0))), format!("{:.0} ppm Fe₂O₃", p.grade(1) * 1e6)),
                    ("SiO₂ recovery", share(b.recovery(0, 0)), String::new()),
                ],
                spec: (ok, if ok { "Within 150 ppm Fe₂O₃, the grade B glass-sand limit.".into() } else { "Over 150 ppm Fe₂O₃: sold as off-specification sand.".into() }),
                revenue: p.t * v(if ok { "price" } else { "price2" }),
                feed_t: b.feed.t,
                note: "Spiral recovery and grade come from a test on Jordanian sandstone; slimes and magnet removal are assumptions. The federal export gate for river sand is not modelled.",
                balance: Some(b),
            }
        }
        "monazite" => {
            let r = monazite::crack(&crack_of(v));
            Answer {
                stats: vec![
                    ("Rare earths in solution", format!("{:.1} t/y TREO", r.solution_treo), "mixed chloride, for solvent extraction".into()),
                    ("Recovery", share(r.overall), format!("{:.1} t/y TREO in the concentrate", r.feed_treo)),
                    ("Thorium residue", format!("{:.1} t/y ThO₂", r.th[1]), format!("{:.3} t/y stays in solution", r.th[2])),
                ],
                spec: (false, "Needs an Atom Malaysia licence: the residue is radioactive. The licence and its cost are not modelled.".into()),
                revenue: r.solution_treo * 1000.0 * v("price") * pc("payable"),
                feed_t: v("mt"),
                note: "The three stage efficiencies together are set to the 89% of a Steenkampskraal caustic crack. Element shares and mineral grades are assumptions until the concentrate is assayed.",
                balance: None,
            }
        }
        _ => {
            let b = bene::iron(&Iron {
                tonnes: v("mt") * 1e6,
                fe: pc("fe"),
                conc_fe: pc("cfe"),
                recovery: pc("rec"),
            })?;
            let p = &b.out[0];
            let ok = p.grade(0) >= FE_SALE;
            Answer {
                stats: vec![
                    product_stat(&b),
                    ("Grade", format!("{} Fe", share(p.grade(0))), format!("{} Fe in the feed", share(b.feed.grade(0)))),
                    ("Fe recovery", share(b.recovery(0, 0)), format!("{} Fe left in tailings", share(b.out[1].grade(0)))),
                ],
                spec: (ok, if ok { "Saleable, priced pro rata to the 62% Fe index.".into() } else { "Below the 55% Fe sale grade: it needs another stage, so it earns nothing.".into() }),
                revenue: if ok { p.t * v("price") * p.grade(0) / 0.62 } else { 0.0 },
                feed_t: b.feed.t,
                note: "Kuala Lipis samples: the plant's ore, concentrate and tailings, or its table tests. The paper prints Fe₃O₄, converted here to Fe.",
                balance: Some(b),
            }
        }
    })
}

fn crack_of(v: &dyn Fn(&str) -> f64) -> Crack {
    let pc = |k: &str| v(k) / 100.0;
    let d = Crack::default();
    // Two minerals cannot make up more than the whole concentrate.
    let over = (pc("mon") + pc("xen")).max(1.0);
    Crack {
        tonnes: v("mt"),
        minerals: [pc("mon") / over, pc("xen") / over],
        tho2: [pc("tho"), d.tho2[1]],
        crack: pc("crack"),
        dissolve: pc("diss"),
        th_removal: pc("thr"),
        ..d
    }
}

/// NPV of `life` equal years, over price draws.
fn value(a: &Answer, v: &dyn Fn(&str) -> f64, ita: Ita) -> Option<economics::NpvSummary> {
    let life = v("life") as usize;
    let bp = (v("royalty") * 100.0).round() as u32;
    let sd = v("sd") / 100.0;
    let npvs: Vec<f64> = (0..exploration::REALISATIONS)
        .map(|i| {
            let mut rng = Realisation {
                index: i,
                seed: exploration::SEED,
            }
            .stream("E23 price");
            let revenue = a.revenue * (sd * rng.next_normal() - sd * sd / 2.0).exp();
            let royalty = royalty::apply_bp((revenue * 100.0).round() as i64, bp) as f64 / 100.0;
            let mut years = vec![Year {
                capex: v("capex") * 1e6,
                ..Year::default()
            }];
            years.extend((1..=life).map(|y| Year {
                revenue,
                royalty,
                opex: a.feed_t * v("opex"),
                closure: if y == life { v("closure") * 1e6 } else { 0.0 },
                ..Year::default()
            }));
            let flows: Vec<f64> = economics::after_tax_cash_my(&years, ita)
                .iter()
                .map(|c| c.cash)
                .collect();
            economics::npv(v("disc") / 100.0, &flows)
        })
        .collect();
    economics::summarise(&npvs)
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let m = q
        .get("m")
        .and_then(|m| MINERALS.iter().find(|x| x.0 == m))
        .map_or("iron", |x| x.0);
    let pick = |k: &str, n: usize| {
        (q.get(k).and_then(|v| num(v)).unwrap_or(0.0).max(0.0) as usize).min(n.saturating_sub(1))
    };
    let route = pick("route", routes(m).len());
    let rules = Rules::of(p);
    let split = pick("split", SPLITS.len());
    let (feed, cash) = (feed_fields(m, route), money_fields(m));
    let value_of = |f: &Field| {
        q.get(f.0)
            .and_then(|v| num(v))
            .map_or(f.2, |v| v.clamp(f.3, f.4))
    };
    let v = |k: &str| {
        feed.iter()
            .chain(&cash)
            .find(|f| f.0 == k)
            .map_or(0.0, value_of)
    };
    let sliders = |fields: &[Field]| {
        html! { @for f in fields { (slider(f.0, f.1, value_of(f), f.3, f.4, f.5, f.6)) } }
    };
    html! {
        nav.tabs { @for (k, label) in MINERALS { a href={"/processing?tab=minerals&m=" (k)} class=[(k == m).then_some("on")] { (label) } } }
        @if !routes(m).is_empty() {
            nav.tabs { @for (k, label) in routes(m).iter().enumerate() { a href={"/processing?tab=minerals&m=" (m) "&route=" (k)} class=[(k == route).then_some("on")] { (label) } } }
        }
        form.live action="/processing" {
            input type="hidden" name="tab" value="minerals";
            input type="hidden" name="m" value=(m);
            input type="hidden" name="route" value=(route);
            div.grid.side {
                div {
                    div.card { h2 { "Your feed " (badge("assume")) } (sliders(&feed)) }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (sliders(&cash))
                        p.small.muted { "Corporate tax 24% with Schedule 3 allowances and the investment tax allowance in " a href="/data?tab=rules" { "Company rules" } ". No price here is a forecast." }
                    }
                    @if m == "monazite" {
                        div.card style="margin-top:14px" {
                            h2 { "Split to design" }
                            div.row { @for (k, s) in SPLITS.iter().enumerate() { label.pick { input type="radio" name="split" value=(k) checked[k == split]; span { (s.pair) } } } }
                        }
                    }
                }
                div.out #proc {
                    @match run(m, route, &v) {
                        Err(e) => div.flash.err { (e) },
                        Ok(a) => {
                            (results(&a, value(&a, &v, rules.ita()), rules.go()))
                            @if m == "tin" { (handoff(&a)) }
                            @if m == "monazite" { (front_end(p, split, &crack_of(&v))) }
                        }
                    }
                }
            }
        }
    }
}

fn results(a: &Answer, npv: Option<economics::NpvSummary>, go: f64) -> Markup {
    let decision = verdict(npv, go);
    html! {
        div.stats {
            @for (label, value, note) in &a.stats { (stat(label, value, note)) }
            (stat("NPV P50", &npv.map_or("–".into(), |x| money(x.p50)), &npv.map_or(String::new(), |x| format!("P90 {} · P10 {}", money(x.p90), money(x.p10)))))
            div.stat { div.sl { "Decision" } div.sv { span class={"pill " (decision.1)} style="font-size:18px" { (decision.0) } } div.sn { (decision.2) } }
        }
        div class=(if a.spec.0 { "flash" } else { "flash err" }) { (a.spec.1) }
        div.card {
            div.row style="justify-content:space-between" {
                h2 style="margin:0" { @if a.balance.is_some() { "Mass balance (per year)" } @else { "Where these numbers come from" } }
                span.small.muted { @if a.balance.is_some() { "E22" } @else { "E21" } (badge("screen")) " · E24 DCF" (badge("ref")) }
            }
            @if let Some(b) = &a.balance {
                div style="overflow-x:auto" {
                    table.t {
                        thead { tr { th { "Stream" } th.n { "t/y" } th.n { "Of feed" } @for part in &b.parts { th.n { (part) } } } }
                        tbody {
                            @for s in std::iter::once(&b.feed).chain(&b.out) {
                                tr { td { (s.name) } td.n { (svg::short(s.t)) } td.n { (share(s.t / b.feed.t)) } @for i in 0..b.parts.len() { td.n { (share(s.grade(i))) } } }
                            }
                        }
                    }
                }
                p.small.muted { "The last stream is what the others leave of the feed, and no stream may hold less than nothing or more than its own mass. " (a.note) }
            } @else {
                p.small.muted { (a.note) }
            }
            p.small.muted { "NPV varies the price only. It does not yet carry how much ore there is or its grade." }
        }
    }
}

/// Tin's rare-earth concentrate, passed to E21.
fn handoff(a: &Answer) -> Markup {
    let Some(c) = a.balance.as_ref().map(|b| &b.out[2]) else {
        return html! {};
    };
    let url = format!(
        "/processing?tab=minerals&m=monazite&mt={:.0}&mon={:.1}&xen={:.1}",
        c.t,
        c.grade(2) * 100.0,
        c.grade(3) * 100.0
    );
    html! {
        div.card style="margin-top:14px" {
            h2 { "Next: the rare earths" }
            p { a href=(url) { "Crack this " (svg::short(c.t)) " t/y of concentrate (E21) and design its separation →" } }
        }
    }
}

/// E21's losses and reagents, and the E19 split of its solution.
fn front_end(p: &Project, split: usize, c: &Crack) -> Markup {
    let r = monazite::crack(c);
    let sx = (r.solution_treo > 0.0).then(|| {
        let q = HashMap::from([("split".to_string(), split.to_string())]);
        let s = ree_page::Settings::from(&q, false).with_measured(ree_page::measured(p));
        let d = ree_page::design(&s, &r.solution);
        (cascade::split(&d.loaded.profile, d.cut), d)
    });
    html! {
        div.grid.g2e style="margin-top:14px" {
            div.card {
                h2 { "Mass balance and reagents (per year)" }
                table.t { tbody {
                    tr { td { "In solution" } td.n { (format!("{:.1} t/y", r.solution_treo)) } }
                    @for (name, t) in &r.losses { tr { td { (name) } td.n { (format!("{t:.1} t/y")) } } }
                    tr { td { "Caustic soda fed" } td.n { (format!("{:.0} t/y", r.naoh)) } }
                    tr { td { "Hydrochloric acid used (as HCl)" } td.n { (format!("{:.0} t/y", r.hcl)) } }
                    tr { td { "Trisodium phosphate made" } td.n { (format!("{:.0} t/y", r.na3po4)) } }
                    tr { td { "Thorium (ThO₂) in feed" } td.n { (format!("{:.2} t/y", r.th[0])) } }
                } }
                p.small.muted { "TREO fed, less what is in solution and lost: " (format!("{:.1e}", r.closure())) " t." }
            }
            @if let Some((st, d)) = &sx {
                div.card {
                    h2 { "Solvent extraction (E19)" (badge("screen")) }
                    p { "Split " (d.lo_el) " from " (d.hi_el) ": " b { (d.ne) " extraction + " (d.ns) " scrub stages" } "." }
                    table.t { tbody {
                        tr { td { "Heavy side purity" } td.n { (share(st.extract_purity)) } }
                        tr { td { "Light side purity" } td.n { (share(st.raffinate_purity)) } }
                        tr { td { "Heavy side recovered" } td.n { (share(st.heavy_recovery)) } }
                        tr { td { "Light side recovered" } td.n { (share(st.light_recovery)) } }
                    } }
                    p.small.muted { "Largest in solution: " (largest(&r.solution)) ". The battery is solved element by element with organic loading, as for clay." }
                }
            }
        }
    }
}

fn largest(solution: &[f64; 15]) -> String {
    let total: f64 = solution.iter().sum();
    let mut by: Vec<(usize, f64)> = solution.iter().copied().enumerate().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    by.iter()
        .take(4)
        .map(|(k, v)| format!("{} {:.0}%", ELEMENTS[*k], v / total * 100.0))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(pairs: &[(&str, &str)]) -> String {
        page(
            &Project::demo(),
            &pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
        .into_string()
    }

    #[test]
    fn every_mineral_runs_and_is_valued() {
        for m in ["iron", "bauxite", "tin", "silica", "monazite"] {
            let p = at(&[("m", m)]);
            for want in ["Mass balance", "NPV P50", "Decision", "id=\"proc\""] {
                assert!(p.contains(want), "{m}: {want}");
            }
            assert!(!p.contains("NaN") && !p.contains("inf%"), "{m}");
        }
    }

    #[test]
    fn tin_hands_its_rare_earths_to_e21_and_e21_to_sx() {
        let tin = at(&[("m", "tin")]);
        assert!(tin.contains("m=monazite&amp;mt="), "{tin}");
        let ree = at(&[("m", "monazite")]);
        assert!(ree.contains("Solvent extraction (E19)") && ree.contains("stages"));
        assert!(ree.contains("Thorium"));
        // Nothing to separate: no SX design and no division by zero.
        let none = at(&[("m", "monazite"), ("mon", "0"), ("xen", "0")]);
        assert!(!none.contains("Solvent extraction (E19)") && !none.contains("NaN"));
    }

    #[test]
    fn bauxite_over_the_fines_limit_cannot_be_shipped() {
        let wet = at(&[("m", "bauxite"), ("fines", "45"), ("kept", "100")]);
        assert!(
            wet.contains("cannot be shipped") && wet.contains(">Stop<"),
            "{wet}"
        );
        assert!(at(&[("m", "bauxite")]).contains("Under the 30% fines limit"));
    }

    #[test]
    fn low_grade_iron_is_not_sold() {
        let a = at(&[("m", "iron"), ("route", "1")]);
        assert!(a.contains("Below the 55% Fe sale grade"), "{a}");
        assert!(at(&[("m", "iron")]).contains("Saleable"));
    }

    /// The headline NPV, as printed.
    fn npv(pairs: &[(&str, &str)]) -> String {
        let p = at(pairs);
        let tail = &p[p.find("NPV P50").expect("an NPV")..];
        let tail = &tail[tail.find("class=\"sv\">").expect("a value") + 11..];
        tail[..tail.find('<').expect("closed")].to_string()
    }

    #[test]
    fn price_royalty_and_the_glass_limit_move_the_npv() {
        let tin = |k, v| npv(&[("m", "tin"), (k, v)]);
        assert_ne!(tin("price", "20000"), tin("price", "40000"));
        assert_ne!(tin("royalty", "0"), tin("royalty", "20"));
        let dirty = [("m", "silica"), ("magrem", "0")];
        assert!(at(&dirty).contains("off-specification"));
        assert_ne!(npv(&dirty), npv(&[("m", "silica")]));
    }

    #[test]
    fn the_largest_and_smallest_tin_hand_overs_are_not_clipped() {
        for (mt, grade) in [("10", "0.5"), ("0.1", "0")] {
            let tin = at(&[("m", "tin"), ("mt", mt), ("mon", grade), ("xen", grade)]);
            let link = &tin[tin.find("m=monazite&amp;mt=").expect("a link") + 18..];
            let t = &link[..link.find('&').expect("more")];
            let ree = at(&[("m", "monazite"), ("mt", t)]);
            assert!(ree.contains(&format!("value=\"{t}\"")), "{mt}: {t}");
        }
    }

    #[test]
    fn minerals_cannot_exceed_the_concentrate() {
        let full = at(&[
            ("m", "monazite"),
            ("mt", "100"),
            ("mon", "90"),
            ("xen", "90"),
        ]);
        // 100 t holds 60 t of TREO at most.
        assert!(full.contains("60.0 t/y TREO in the concentrate"), "{full}");
    }

    #[test]
    fn impossible_or_junk_inputs_are_answered_not_crashed() {
        let bad = at(&[("m", "iron"), ("cfe", "10"), ("rec", "100")]);
        assert!(bad.contains("do not balance"), "{bad}");
        let junk = at(&[("m", "nope"), ("route", "9"), ("mt", "NaN"), ("rec", "-5")]);
        assert!(!junk.contains("NaN") && junk.contains("Product"), "{junk}");
    }
}
