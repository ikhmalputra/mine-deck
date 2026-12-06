//! Processing centre, rare-earth tab. From the clay auger data (or numbers
//! entered by hand) to a resource with its range (E9-style bootstrap), the
//! front end element by element (E18), the split designed by Fenske,
//! McCabe–Thiele and Kremser and then solved stage by stage for every
//! element (E19), and an NPV for every realisation (E24).

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::cascade::{self, Battery};
use mine_deck_engines::economics::{self, Year, MY_CORPORATE_TAX};
use mine_deck_engines::ree::{self, Clay, ClayInterval, FrontEnd, ELEMENTS, SPLITS};
use mine_deck_platform::Realisation;

use crate::layout::{badge, slider, stat};
use crate::project::Project;
use crate::store::num;
use crate::svg::{self, Frame};

/// The auger table the tab reads.
pub const TABLE: &str = "ree_auger";
const REALISATIONS: u32 = 500;
const SEED: u64 = 20_261_207;

pub struct Settings {
    pub from_data: bool,
    pub cutoff: f64,
    pub spacing: f64,
    pub density: f64,
    pub hand_mt: f64,
    pub fe: FrontEnd,
    pub split: usize,
    pub purity: f64,
    pub reflux: f64,
    pub beta: f64,
    pub e_factor: f64,
    pub n_extract: Option<usize>,
    pub n_scrub: Option<usize>,
    pub feed_gl: f64,
    pub capacity_gl: f64,
    pub o_f: Option<f64>,
    pub basket: f64,
    pub price_sd: f64,
    pub payable: f64,
    pub opex_t: f64,
    pub capex_m: f64,
    pub closure_m: f64,
    pub royalty: f64,
    pub discount: f64,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>, has_data: bool) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        let d = FrontEnd::default();
        let split = (g("split", 0.0).max(0.0) as usize).min(SPLITS.len() - 1);
        let stages = |k: &str| {
            q.get(k)
                .and_then(|v| num(v))
                .map(|v| v.clamp(1.0, 200.0) as usize)
        };
        Settings {
            from_data: has_data && q.get("feed").is_none_or(|v| v == "data"),
            cutoff: g("rcut", 500.0).max(0.0),
            spacing: g("spacing", 100.0).clamp(10.0, 1000.0),
            density: g("rdens", 1.6).clamp(1.0, 2.6),
            hand_mt: g("rmt", 12.0).max(0.1),
            fe: FrontEnd {
                tonnes: g("mtpa", d.tonnes / 1e6).max(0.01) * 1e6,
                treo_ppm: g("treo", d.treo_ppm).max(1.0),
                leachable: g("leachable", d.leachable * 100.0).clamp(0.0, 100.0) / 100.0,
                leach_eff: g("leacheff", d.leach_eff * 100.0).clamp(0.0, 100.0) / 100.0,
                impurity_loss: g("alloss", d.impurity_loss * 100.0).clamp(0.0, 100.0) / 100.0,
                precip_eff: g("precip", d.precip_eff * 100.0).clamp(0.0, 100.0) / 100.0,
                mrec_purity: g("mrecp", d.mrec_purity * 100.0).clamp(10.0, 100.0) / 100.0,
                dist: d.dist,
                th_ppm: g("th", d.th_ppm).max(0.0),
                th_to_mrec: g("thmrec", d.th_to_mrec * 100.0).clamp(0.0, 100.0) / 100.0,
            },
            split,
            purity: g("purity", 99.5).clamp(90.0, 99.99) / 100.0,
            reflux: g("reflux", 1.5).max(1.01),
            beta: g(&format!("beta{split}"), SPLITS[split].beta).max(1.01),
            e_factor: g("ef", 1.6).max(0.1),
            n_extract: stages("nex"),
            n_scrub: stages("nsc"),
            feed_gl: g("feedgl", 40.0).max(0.1),
            capacity_gl: g("capgl", 25.0).max(0.1),
            o_f: q
                .get("ofr")
                .and_then(|v| num(v))
                .map(|v| v.clamp(0.05, 20.0)),
            basket: g("basket", 40.0).max(0.0),
            price_sd: g("rpsd", 25.0).max(0.0) / 100.0,
            payable: g("payable", 55.0).clamp(0.0, 100.0) / 100.0,
            opex_t: g("ropex", 11.5).max(0.0),
            capex_m: g("rcapex", 70.0).max(0.0),
            closure_m: g("rclosure", 8.0).max(0.0),
            royalty: g("rroyalty", 10.0).max(0.0) / 100.0,
            discount: g("rdisc", 8.0) / 100.0,
        }
    }
}

/// The auger holes in the project, each as its intervals.
pub fn holes(p: &Project) -> Option<Vec<(String, f64, f64, Vec<ClayInterval>)>> {
    let t = p.table(TABLE)?;
    let c = |n: &str| t.col(n);
    let (hid, x, y, from, to, leach, th) = (
        c("hole_id")?,
        c("x")?,
        c("y")?,
        c("from")?,
        c("to")?,
        c("leach_pct")?,
        c("th_ppm")?,
    );
    let el: Vec<usize> = crate::demo::ree_columns()
        .iter()
        .map(|n| t.col(n))
        .collect::<Option<_>>()?;
    let mut out: Vec<(String, f64, f64, Vec<ClayInterval>)> = Vec::new();
    for r in &t.rows {
        let (Some(f), Some(tt)) = (num(&r[from]), num(&r[to])) else {
            continue;
        };
        let mut reo = [0.0; 15];
        for (k, &col) in el.iter().enumerate() {
            reo[k] = num(&r[col]).unwrap_or(0.0).max(0.0);
        }
        let iv = ClayInterval {
            from: f,
            to: tt,
            reo_ppm: reo,
            leachable: num(&r[leach]).unwrap_or(0.0).clamp(0.0, 100.0) / 100.0,
            th_ppm: num(&r[th]).unwrap_or(0.0).max(0.0),
        };
        match out.iter_mut().find(|h| h.0 == r[hid]) {
            Some(h) => h.3.push(iv),
            None => out.push((
                r[hid].clone(),
                num(&r[x]).unwrap_or(0.0),
                num(&r[y]).unwrap_or(0.0),
                vec![iv],
            )),
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The economics of one realisation.
fn npv_of(s: &Settings, c: &Clay, basket: f64) -> (f64, Vec<Year>, ree::FrontEndResult) {
    let fe = FrontEnd {
        treo_ppm: c.treo_ppm,
        leachable: c.leachable,
        dist: c.dist,
        th_ppm: c.th_ppm,
        ..s.fe
    };
    let r = ree::front_end(&fe);
    let tpy = s.fe.tonnes;
    let capex = s.capex_m * 1e6;
    let mut ys = vec![Year {
        capex,
        ..Year::default()
    }];
    let mut left = c.tonnes;
    let life = (c.tonnes / tpy).ceil().clamp(1.0, 60.0) as usize;
    for y in 0..life {
        let t = left.min(tpy).max(0.0);
        left -= t;
        let revenue = r.mrec_treo * (t / tpy) * 1000.0 * basket * s.payable;
        ys.push(Year {
            revenue,
            royalty: revenue * s.royalty,
            opex: t * s.opex_t,
            capex: 0.0,
            depreciation: if y < 5 {
                capex / life.min(5) as f64
            } else {
                0.0
            },
            closure: if y + 1 == life {
                s.closure_m * 1e6
            } else {
                0.0
            },
        });
    }
    let flows: Vec<f64> = economics::after_tax_cash(&ys, MY_CORPORATE_TAX)
        .iter()
        .map(|c| c.cash)
        .collect();
    (economics::npv(s.discount, &flows), ys, r)
}

fn hand_clay(s: &Settings) -> Clay {
    Clay {
        holes: 0,
        tonnes: s.hand_mt * 1e6,
        treo_ppm: s.fe.treo_ppm,
        leachable: s.fe.leachable,
        dist: s.fe.dist,
        th_ppm: s.fe.th_ppm,
        thickness: 0.0,
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let data = holes(p);
    let s = Settings::from(q, data.is_some());
    let f = s.fe;
    let (ne, ns) = stages(&s, data.as_deref());
    html! {
        form.live action="/processing" {
            input type="hidden" name="tab" value="ree";
            div.grid.side {
                div {
                    div.card {
                        h2 { "Feed" }
                        div.row style="margin-bottom:8px" {
                            @if data.is_some() { label.pick { input type="radio" name="feed" value="data" checked[s.from_data]; span { "From auger data" } } }
                            label.pick { input type="radio" name="feed" value="hand" checked[!s.from_data]; span { "Enter by hand" } }
                        }
                        @if s.from_data {
                            p.small.muted { "Table " code { (TABLE) } ": every element, the leachable share and thorium, interval by interval." }
                            (slider("rcut", "TREO cut-off", s.cutoff, 0.0, 1500.0, 25.0, "ppm"))
                            (slider("spacing", "Auger grid spacing", s.spacing, 25.0, 400.0, 5.0, "m"))
                            (slider("rdens", "Clay dry density", s.density, 1.2, 2.2, 0.05, "t/m³"))
                        } @else {
                            @if data.is_none() { p.small.muted { "Load a table called " code { (TABLE) } " (hole_id, x, y, from, to, La_ppm … Y_ppm, leach_pct, th_ppm) in the Data centre to work from samples." } }
                            (slider("rmt", "Clay tonnes", s.hand_mt, 0.5, 100.0, 0.5, "Mt"))
                            (slider("treo", "TREO in the clay", f.treo_ppm, 100.0, 3000.0, 10.0, "ppm"))
                            (slider("leachable", "Share on exchange sites", f.leachable * 100.0, 10.0, 100.0, 1.0, "%"))
                            (slider("th", "Thorium in the clay", f.th_ppm, 0.0, 200.0, 1.0, "ppm"))
                        }
                        (slider("mtpa", "Clay treated", f.tonnes / 1e6, 0.1, 10.0, 0.1, "Mt/y"))
                        (slider("leacheff", "Desorption leach efficiency", f.leach_eff * 100.0, 50.0, 100.0, 0.5, "%"))
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Purification and MREC" }
                        (slider("alloss", "REE lost at Al removal", f.impurity_loss * 100.0, 0.0, 40.0, 0.01, "%"))
                        p.small.muted { "Default 23.27% at pH 5.4, with 91.03% Al and 92.53% Fe removed (Minerals 12(5):554, 2022)" (badge("sourced")) }
                        (slider("precip", "MREC precipitation", f.precip_eff * 100.0, 80.0, 100.0, 0.5, "%"))
                        (slider("mrecp", "TREO in the MREC", f.mrec_purity * 100.0, 50.0, 99.0, 0.5, "%"))
                        (slider("thmrec", "Thorium reporting to MREC", f.th_to_mrec * 100.0, 0.0, 20.0, 0.1, "%"))
                        p.small.muted { "An assumption" (badge("assume")) ": ammonium-sulfate desorption leaches little thorium, but how little must be measured on the pregnant solution. The deck shows the share at which the MREC becomes regulated." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "SX split " (badge("screen")) }
                        div.row style="margin-bottom:8px;flex-wrap:wrap" {
                            @for (i, sp) in SPLITS.iter().enumerate() {
                                label.pick { input type="radio" name="split" value=(i) checked[i == s.split]; span { (sp.pair) } }
                            }
                        }
                        (slider(&format!("beta{}", s.split), "Separation factor β", s.beta, 1.05, 6.0, 0.01, ""))
                        p.small.muted { (SPLITS[s.split].source) @if SPLITS[s.split].sourced { (badge("sourced")) } @else { (badge("assume")) } }
                        (slider("purity", "Purity of each product", s.purity * 100.0, 95.0, 99.99, 0.01, "%"))
                        (slider("reflux", "Reflux, multiple of minimum", s.reflux, 1.05, 4.0, 0.05, "× Rmin"))
                        (slider("ef", "Extraction factor E (Kremser)", s.e_factor, 1.05, 4.0, 0.05, ""))
                        h3 { "Cascade" }
                        p.small.muted { "Stage counts start from McCabe–Thiele; change them to see what the full battery does." }
                        (slider(&format!("nex{}", s.split), "Extraction stages", ne as f64, 1.0, 120.0, 1.0, ""))
                        (slider(&format!("nsc{}", s.split), "Scrub stages", ns as f64, 1.0, 120.0, 1.0, ""))
                        (slider("feedgl", "Feed REO concentration", s.feed_gl, 5.0, 300.0, 5.0, "g/L"))
                        (slider("capgl", "Organic loading capacity", s.capacity_gl, 5.0, 60.0, 1.0, "g/L"))
                        (slider("ofr", "Organic : feed flow", s.o_f.unwrap_or(auto_of(&s)), 0.1, 10.0, 0.05, "O/F"))
                        p.small.muted { "Starts where the organic leaving the battery is about 70% loaded. The acid strength then sets the extraction level the separation needs." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (slider("basket", "Basket price of the oxides", s.basket, 5.0, 150.0, 1.0, "US$/kg"))
                        (slider("rpsd", "Price uncertainty", s.price_sd * 100.0, 0.0, 60.0, 1.0, "%"))
                        (slider("payable", "MREC payability", s.payable * 100.0, 20.0, 90.0, 1.0, "%"))
                        (slider("ropex", "Mining and processing cost", s.opex_t, 2.0, 40.0, 0.5, "US$/t clay"))
                        (slider("rcapex", "Initial capital", s.capex_m, 5.0, 400.0, 5.0, "US$m"))
                        (slider("rclosure", "Closure cost", s.closure_m, 0.0, 60.0, 1.0, "US$m"))
                        (slider("rroyalty", "State royalty (PMC to confirm)", s.royalty * 100.0, 0.0, 20.0, 0.5, "%"))
                        (slider("rdisc", "Discount rate", s.discount * 100.0, 0.0, 15.0, 0.5, "%"))
                        p.small.muted { "Separated oxides earn the basket price; a mixed carbonate sold to a refiner earns a share of it. Corporate tax 24% with losses carried forward." }
                    }
                }
                div.out #ree { (results(&s, data.as_deref())) }
            }
        }
    }
}

/// Organic flow at which the loaded organic would carry the whole feed at
/// 70% of capacity.
fn auto_of(s: &Settings) -> f64 {
    (s.feed_gl / (0.7 * s.capacity_gl)).clamp(0.1, 10.0)
}

/// The basket price at which the base case NPV is zero (bisection).
fn break_even_basket(s: &Settings, c: &Clay) -> Option<f64> {
    let f = |b: f64| npv_of(s, c, b).0;
    let (mut lo, mut hi) = (0.0, 2000.0);
    if f(hi) < 0.0 {
        return None;
    }
    if f(lo) >= 0.0 {
        return Some(0.0);
    }
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if f(mid) >= 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(hi)
}

/// The base-case resource.
fn base_clay(s: &Settings, data: Option<&[(String, f64, f64, Vec<ClayInterval>)]>) -> Clay {
    match data.filter(|_| s.from_data) {
        Some(h) => {
            let refs: Vec<&[ClayInterval]> = h.iter().map(|x| x.3.as_slice()).collect();
            ree::clay(&refs, s.cutoff, s.spacing * s.spacing, s.density)
        }
        None => hand_clay(s),
    }
}

/// The key pair's McCabe–Thiele design on the MREC's own mix.
fn key_design(s: &Settings, base: &Clay) -> (ree::FrontEndResult, usize, f64, ree::McCabe) {
    let fe = FrontEnd {
        treo_ppm: base.treo_ppm,
        leachable: base.leachable,
        dist: base.dist,
        th_ppm: base.th_ppm,
        ..s.fe
    };
    let r = ree::front_end(&fe);
    let sp = SPLITS[s.split];
    let cut = cascade::ladder_pos(sp.heavy)
        .unwrap_or(3)
        .min(cascade::ladder_pos(sp.light).unwrap_or(2));
    let (dl, dh) = (
        r.by_element[cascade::LADDER[cut]].mrec,
        r.by_element[cascade::LADDER[cut + 1]].mrec,
    );
    let zf = (dh / (dh + dl).max(1e-12)).clamp(0.01, 0.99);
    let mt = ree::mccabe_thiele(s.beta, s.purity, 1.0 - s.purity, zf, s.reflux);
    (r, cut, zf, mt)
}

/// Stage counts: the user's, else McCabe–Thiele's.
fn stages(s: &Settings, data: Option<&[(String, f64, f64, Vec<ClayInterval>)]>) -> (usize, usize) {
    let (_, _, _, mt) = key_design(s, &base_clay(s, data));
    (
        s.n_extract.unwrap_or(mt.extract.max(1)),
        s.n_scrub.unwrap_or(mt.scrub.max(1)),
    )
}

fn results(s: &Settings, data: Option<&[(String, f64, f64, Vec<ClayInterval>)]>) -> Markup {
    let area = s.spacing * s.spacing;
    let (base, reals): (Clay, Vec<Clay>) = match data.filter(|_| s.from_data) {
        Some(h) => {
            let refs: Vec<&[ClayInterval]> = h.iter().map(|x| x.3.as_slice()).collect();
            (
                ree::clay(&refs, s.cutoff, area, s.density),
                ree::clay_realisations(&refs, s.cutoff, area, s.density, REALISATIONS, SEED),
            )
        }
        None => (hand_clay(s), Vec::new()),
    };
    if base.tonnes <= 0.0 {
        return html! { div.flash.err { "No clay is above this TREO cut-off. Lower the cut-off." } };
    }
    let (base_npv, base_years, r) = npv_of(s, &base, s.basket);
    let fe_used = FrontEnd {
        treo_ppm: base.treo_ppm,
        leachable: base.leachable,
        dist: base.dist,
        th_ppm: base.th_ppm,
        ..s.fe
    };
    let th_limit = ree::th_share_at_limit(&fe_used);
    // One path per realisation: the resource drawn with its own basket price.
    let npvs: Vec<f64> = (0..REALISATIONS)
        .map(|i| {
            let c = reals.get(i as usize).copied().unwrap_or(base);
            let mut rng = Realisation {
                index: i,
                seed: SEED,
            }
            .stream("E23 basket price");
            let price =
                s.basket * (s.price_sd * rng.next_normal() - s.price_sd * s.price_sd / 2.0).exp();
            npv_of(s, &c, price).0
        })
        .collect();
    let sm = economics::summarise(&npvs);
    let verdict = match sm {
        Some(x) if x.p90 > 0.0 => ("Go", "pass", "positive in 90% of realisations"),
        Some(x) if x.p_positive >= 0.5 => (
            "Sample more",
            "warn",
            "more likely positive than not, but the range crosses zero",
        ),
        Some(_) => ("Stop", "fail", "negative in most realisations"),
        None => ("–", "warn", ""),
    };
    let mut tn: Vec<f64> = reals.iter().map(|c| c.tonnes).collect();
    tn.sort_by(f64::total_cmp);
    let mut gr: Vec<f64> = reals.iter().map(|c| c.treo_ppm).collect();
    gr.sort_by(f64::total_cmp);
    let pc = |v: &[f64], q: f64| {
        if v.is_empty() {
            f64::NAN
        } else {
            economics::percentile(v, q)
        }
    };
    let th_ok = r.th_bq_g < 1.0;
    let revenue = r.mrec_treo * 1000.0 * s.basket * s.payable;

    // SX design on the MREC's own element mix.
    let sp = SPLITS[s.split];
    let (ph, pl) = (
        cascade::ladder_pos(sp.heavy).unwrap_or(3),
        cascade::ladder_pos(sp.light).unwrap_or(2),
    );
    let cut = ph.min(pl);
    let (lo_el, hi_el) = (
        ELEMENTS[cascade::LADDER[cut]],
        ELEMENTS[cascade::LADDER[cut + 1]],
    );
    let mrec: [f64; 15] = std::array::from_fn(|k| r.by_element[k].mrec);
    let (dl, dh) = (mrec[cascade::LADDER[cut]], mrec[cascade::LADDER[cut + 1]]);
    let zf = dh / (dh + dl).max(1e-12);
    let mt = ree::mccabe_thiele(s.beta, s.purity, 1.0 - s.purity, zf, s.reflux);
    let nmin = ree::fenske(s.beta, s.purity, s.purity);
    let kr_stages = ree::kremser_stages(s.e_factor, 0.01);
    let ne = s.n_extract.unwrap_or(mt.extract.max(1));
    let ns = s.n_scrub.unwrap_or(mt.scrub.max(1));
    let total: f64 = mrec.iter().sum::<f64>().max(1e-12);
    let feed: [f64; 15] = std::array::from_fn(|k| mrec[k] / total * s.feed_gl);
    let d = cascade::ladder_d(cut, s.beta);
    let (e_scale, s_f) = cascade::best_flows(ne, ns, &feed, &d, cut);
    // The organic flow is the plant's choice; D follows from the acid
    // strength so that O/F × D gives the extraction level found above.
    let o_f = s.o_f.unwrap_or(auto_of(s));
    let d_level = e_scale / o_f;
    let d: [f64; 15] = std::array::from_fn(|k| d[k] * d_level);
    let prof = cascade::solve(&Battery {
        extract: ne,
        scrub: ns,
        o_f,
        s_f,
        feed,
        d,
    });
    let sx = cascade::split(&prof, cut);
    let to_ext = prof.to_extract(&feed);
    let max_load = prof.loading().into_iter().fold(0.0, f64::max);

    html! {
        div.stats {
            @if s.from_data {
                (stat("Clay above cut-off", &format!("{} t", svg::short(base.tonnes)), &format!("P90 {} · P10 {}", svg::short(pc(&tn, 0.1)), svg::short(pc(&tn, 0.9)))))
            } @else {
                (stat("Clay", &format!("{} t", svg::short(base.tonnes)), "entered by hand"))
            }
            (stat("TREO, leachable", &format!("{:.0} ppm", base.treo_ppm), &format!("{:.0}% leachable · {:.0} ppm Th", base.leachable * 100.0, base.th_ppm)))
            (stat("MREC", &format!("{} t/y", svg::short(r.mrec_mass)), &format!("{:.1}% of the TREO recovered", r.overall * 100.0)))
            div.stat { div.sl { "Thorium in the MREC" } div.sv { span class={"pill " (if th_ok { "pass" } else { "fail" })} style="font-size:16px" { (format!("{:.2} Bq/g", r.th_bq_g)) } } div.sn { @match th_limit { Some(v) => { "regulated above " (format!("{:.2}%", v * 100.0)) " of the Th reporting to MREC" }, None => "no thorium in the feed" } } }
            (stat("NPV P50", &sm.map_or("–".into(), |x| money(x.p50)), &sm.map_or(String::new(), |x| format!("P90 {} · P10 {}", money(x.p90), money(x.p10)))))
            div.stat { div.sl { "Decision" } div.sv { span class={"pill " (verdict.1)} style="font-size:18px" { (verdict.0) } } div.sn { (verdict.2) } }
        }
        @if let Some(h) = data.filter(|_| s.from_data) {
            div.grid.g2e {
                div.card {
                    div.row style="justify-content:space-between" { h2 style="margin:0" { "The clay blanket" } span.small.muted { "TREO × thickness above cut-off, per auger hole" } }
                    (PreEscaped(clay_map(h, s.cutoff)))
                }
                div.card {
                    h2 { "Resource across " (REALISATIONS) " bootstrap realisations " (badge("screen")) }
                    table.t {
                        thead { tr { th {} th.n { "P90" } th.n { "P50" } th.n { "P10" } } }
                        tbody {
                            tr { td { "Clay tonnes" } td.n { (svg::short(pc(&tn, 0.1))) } td.n { (svg::short(pc(&tn, 0.5))) } td.n { (svg::short(pc(&tn, 0.9))) } }
                            tr { td { "TREO, ppm" } td.n { (format!("{:.0}", pc(&gr, 0.1))) } td.n { (format!("{:.0}", pc(&gr, 0.5))) } td.n { (format!("{:.0}", pc(&gr, 0.9))) } }
                        }
                    }
                    table.t style="margin-top:8px" { tbody {
                        tr { td { "Holes above cut-off" } td.n { (base.holes) " of " (h.len()) } }
                        tr { td { "Mean mineralised thickness" } td.n { (format!("{:.1} m", base.thickness)) } }
                        tr { td { "Leachable share (TREO-weighted)" } td.n { (format!("{:.1}%", base.leachable * 100.0)) } }
                        tr { td { "TREO in place" } td.n { (format!("{} t", svg::short(base.tonnes * base.treo_ppm / 1e6))) } }
                        tr { td { "Leachable TREO in place" } td.n { (format!("{} t", svg::short(base.tonnes * base.treo_ppm * base.leachable / 1e6))) } }
                        tr { td { "Years at this throughput" } td.n { (format!("{:.1}", base.tonnes / s.fe.tonnes)) } }
                    } }
                    p.small.muted { "Each hole stands for its square of the auger grid. The bootstrap resamples holes, so the spread says how much the answer depends on which holes were drilled. A screening estimate, not a reportable resource. Distribution, leachable share and thorium below all come from the samples." }
                }
            }
        }
        div.grid.g2e style="margin-top:14px" {
            div.card {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "Where the rare earths go" } span.small.muted { "E18 front end" (badge("rule")) } }
                (PreEscaped(waterfall(&r)))
                table.t { tbody {
                    tr { td { "TREO in the feed" } td.n { (format!("{:.1} t/y", r.feed_treo)) } td.n { "100%" } }
                    @for (stage, t) in &r.losses { tr { td.muted { "− " (stage) } td.n { (format!("{t:.1} t")) } td.n { (format!("{:.1}%", t / r.feed_treo.max(1e-12) * 100.0)) } } }
                    tr { td { b { "TREO in the MREC" } } td.n { b { (format!("{:.1} t", r.mrec_treo)) } } td.n { b { (format!("{:.1}%", r.overall * 100.0)) } } }
                } }
                p.small.muted { "In − out = " (format!("{:.1}", r.closure().abs())) " t (the balance closes). MREC revenue " (format!("US${}/y", svg::short(revenue))) " at " (format!("{:.0}% of US${:.0}/kg", s.payable * 100.0, s.basket)) "." }
            }
            div.card {
                h2 { "By element, t/y of oxide in the MREC" }
                (PreEscaped(element_bars(&r, cascade::LADDER[cut], cascade::LADDER[cut + 1])))
                p.small.muted { @if s.from_data { "Distribution from the auger samples above cut-off." } @else { "Distribution is a scenario input (an illustrative ion-adsorption profile)." } " Highlighted: the key pair of the split." }
            }
        }
        div.grid.g2e style="margin-top:14px" {
            div.card {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "McCabe–Thiele: " (hi_el) " / " (lo_el) } span.small.muted { "E19 SX design" (badge("screen")) } }
                (PreEscaped(mccabe_svg(&mt)))
                p.small.muted { "Binary key pair at constant β, feed " (format!("{:.1}%", zf * 100.0)) " " (hi_el) ". Fenske minimum " (format!("{nmin:.1}")) " stages; Rmin " (format!("{:.2}", mt.rmin)) "; " (mt.stages) " stages at " (format!("{:.2}", s.reflux)) " × Rmin (" (mt.extract) " extraction, " (mt.scrub) " scrub). Kremser: " (format!("{:.1}", kr_stages.max(0.0))) " stages leave 1% at E = " (format!("{:.2}", s.e_factor)) "." }
            }
            div.card {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "Cascade, stage by stage, all 15 elements" } span.small.muted { "E19 SX cascade" (badge("rule")) } }
                div.stats style="margin-bottom:8px" {
                    (stat(&format!("{} to raffinate", if cut == 0 { lo_el.to_string() } else { format!("La–{lo_el}") }), &format!("{:.2}%", sx.light_recovery * 100.0), &format!("purity {:.2}%", sx.raffinate_purity * 100.0)))
                    (stat(&format!("{} to extract", if cut + 1 == 14 { hi_el.to_string() } else { format!("{hi_el}–Lu") }), &format!("{:.2}%", sx.heavy_recovery * 100.0), &format!("purity {:.2}%", sx.extract_purity * 100.0)))
                    div.stat { div.sl { "Peak organic loading" } div.sv { span class={"pill " (if max_load <= 0.8 * s.capacity_gl { "pass" } else { "fail" })} style="font-size:16px" { (format!("{:.0}%", max_load / s.capacity_gl * 100.0)) } } div.sn { (format!("{max_load:.1} of {:.0} g/L", s.capacity_gl)) } }
                }
                (PreEscaped(cascade_svg(&prof, cut)))
                p.small.muted { (ne) " extraction + " (ns) " scrub stages at organic " (format!("{o_f:.2}")) " and scrub " (format!("{s_f:.2}")) " × feed flow. The extraction level (D of " (lo_el) " = " (format!("{d_level:.2}")) ", set by acid strength) and the scrub flow are chosen for the best worse-of-two group recovery, scrub kept within 0.05–5 × feed. Each element's feed leaves in the extract or the raffinate (largest imbalance " (format!("{:.1e}", prof.closure(&feed))) " g/L); with one element and no scrub the solver gives Kremser exactly. Distribution ratios follow the P507 ladder: sourced β for Ce/La and Nd/Pr, the rest assumptions until measured. D is held constant: above about 80% loading it would fall, so a red loading means more organic or a lower feed." }
                details { summary { "Each element's split" }
                    table.t { thead { tr { th { "Element (extraction order)" } th.n { "D" } th.n { "Feed g/L" } th.n { "To extract" } } }
                        tbody { @for &el in &cascade::LADDER { tr { td { (ELEMENTS[el]) } td.n { (format!("{:.3}", d[el])) } td.n { (format!("{:.2}", feed[el])) } td.n { (format!("{:.2}%", to_ext[el] * 100.0)) } } } } }
                }
            }
        }
        div.grid.g2e style="margin-top:14px" {
            div.card {
                h2 { "NPV across " (npvs.len()) " realisations" }
                (PreEscaped(svg::histogram(&npvs.iter().map(|v| v / 1e6).collect::<Vec<_>>(), 30, "NPV, US$ millions", &sm.map_or(vec![], |x| vec![("P90", x.p90 / 1e6), ("P50", x.p50 / 1e6), ("P10", x.p10 / 1e6)]))))
                p.small.muted { @if s.from_data { "Each realisation pairs a bootstrap resource with its own basket price." } @else { "Resource entered by hand, so only the basket price varies." } " E24 DCF" (badge("ref")) }
            }
            div.card {
                h2 { "Base case" }
                @if let Some(x) = sm { table.t { tbody {
                    tr { td { "Chance NPV is above zero" } td.n { b { (format!("{:.0}%", x.p_positive * 100.0)) } } }
                    tr { td { "Mean of the worst 10% (CVaR)" } td.n { (money(x.cvar10)) } }
                    tr { td { "Base case NPV" } td.n { (money(base_npv)) } }
                    tr { td { "Mine life" } td.n { (base_years.len() - 1) " years" } }
                    tr { td { "Revenue a year (full year)" } td.n { (money(revenue)) } }
                    tr { td { "Operating cost a year" } td.n { (money(s.fe.tonnes * s.opex_t)) } }
                    tr { td { b { "Break-even basket price" } } td.n { b { @match break_even_basket(s, &base) { Some(v) => (format!("US${v:.0}/kg")), None => "above US$2,000/kg" } } } }
                    tr { td { "Recovered oxide per tonne of clay" } td.n { (format!("{:.2} kg", r.mrec_treo / s.fe.tonnes * 1000.0)) } }
                    tr { td { "Revenue per tonne of clay" } td.n { (format!("US${:.2}", revenue / s.fe.tonnes)) } }
                } } }
                p.small { "At the inputs set here the clay earns " (format!("US${:.2}", revenue / s.fe.tonnes)) " a tonne against a cost of " (format!("US${:.2}", s.opex_t)) ". What moves it most: the leachable share and the overall recovery (" (format!("{:.0}%", r.overall * 100.0)) " here), the payability of a mixed carbonate, and the cost per tonne, which in-situ or heap leaching can cut well below tank leaching." }
                p.small.muted { "Every price and cost here is an input" (badge("assume")) ". The point is the shape: which of grade, leachable share, recovery and price moves the answer most." }
            }
        }
    }
}

fn money(v: f64) -> String {
    let a = v.abs();
    let s = if a >= 1e9 {
        format!("{:.2}b", a / 1e9)
    } else if a >= 1e6 {
        format!("{:.1}m", a / 1e6)
    } else {
        format!("{:.0}k", a / 1e3)
    };
    if v < 0.0 {
        format!("−US${s}")
    } else {
        format!("US${s}")
    }
}

fn clay_map(h: &[(String, f64, f64, Vec<ClayInterval>)], cutoff: f64) -> String {
    let (mut x0, mut x1, mut y0, mut y1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (_, x, y, _) in h {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    let pad = 60.0;
    let f = Frame::fit(x0 - pad, x1 + pad, y0 - pad, y1 + pad, 520.0, 40.0);
    let gt: Vec<f64> = h
        .iter()
        .map(|(_, _, _, iv)| {
            iv.iter()
                .filter(|i| i.treo() >= cutoff)
                .map(|i| i.treo() * (i.to - i.from))
                .sum::<f64>()
        })
        .collect();
    let max = gt.iter().copied().fold(1e-9, f64::max);
    let mut s = f.open("chart");
    s.push_str(&f.axes("east, m", "north, m"));
    for ((id, x, y, iv), g) in h.iter().zip(&gt) {
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"#0b111b\"><title>{id}: {:.0} ppm·m above cut-off, {} m augered</title></circle>", f.px(*x), f.py(*y), 3.0 + 9.0 * (g / max).sqrt(), if *g > 0.0 { svg::ramp(g / max) } else { "#3a4558" }, g, iv.len());
    }
    s.push_str("</svg>");
    s.push_str(&svg::ramp_legend("low", "high ppm·m"));
    s
}

fn waterfall(r: &ree::FrontEndResult) -> String {
    let (w, h, pad) = (520.0, 200.0, 30.0);
    let n = r.losses.len() + 2;
    let bw = (w - 2.0 * pad) / n as f64;
    let y = |t: f64| h - pad - t / r.feed_treo.max(1e-12) * (h - 2.0 * pad);
    let mut s =
        format!("<svg class=chart viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">");
    let bar = |s: &mut String, i: usize, top: f64, bot: f64, col: &str, label: &str| {
        let x = pad + i as f64 * bw + 6.0;
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{col}\" rx=2 /><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle class=tl>{label}</text>", y(top), bw - 12.0, (y(bot) - y(top)).max(0.5), x + (bw - 12.0) / 2.0, h - pad + 14.0);
    };
    bar(&mut s, 0, r.feed_treo, 0.0, "#6f7f98", "feed");
    let mut level = r.feed_treo;
    let names = ["not leachable", "unleached", "Al removal", "precipitation"];
    for (i, (_, t)) in r.losses.iter().enumerate() {
        bar(
            &mut s,
            i + 1,
            level,
            level - t,
            "#e0604f",
            names.get(i).copied().unwrap_or(""),
        );
        level -= t;
    }
    bar(&mut s, n - 1, r.mrec_treo, 0.0, "#4fb3a9", "MREC");
    s.push_str("</svg>");
    s
}

fn element_bars(r: &ree::FrontEndResult, ia: usize, ib: usize) -> String {
    let (w, h, pad) = (520.0, 210.0, 30.0);
    let max = r
        .by_element
        .iter()
        .map(|e| e.mrec)
        .fold(0.0, f64::max)
        .max(1e-12);
    let bw = (w - 2.0 * pad) / r.by_element.len() as f64;
    let mut s =
        format!("<svg class=chart viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">");
    for (i, e) in r.by_element.iter().enumerate() {
        let bh = e.mrec / max * (h - 2.0 * pad - 12.0);
        let x = pad + i as f64 * bw + 3.0;
        let col = if i == ia || i == ib {
            "#e2b44a"
        } else {
            "#4fb3a9"
        };
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{bh:.1}\" fill=\"{col}\" rx=2><title>{}: {:.1} t/y ({:.1}% of TREO)</title></rect><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle class=tl>{}</text><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle class=tl style=\"font-size:9px\">{}</text>", h - pad - bh, bw - 6.0, e.el, e.mrec, e.share * 100.0, x + (bw - 6.0) / 2.0, h - pad + 14.0, e.el, x + (bw - 6.0) / 2.0, h - pad - bh - 3.0, svg::short(e.mrec));
    }
    s.push_str("</svg>");
    s
}

/// Share of the light and heavy groups in the aqueous, by stage, and the
/// organic loading.
fn cascade_svg(p: &cascade::Profile, cut: usize) -> String {
    let n = p.x.len();
    let heavy_share: Vec<(f64, f64)> =
        p.x.iter()
            .zip(&p.y)
            .enumerate()
            .map(|(j, (x, y))| {
                let tot = |v: &[f64; 15], hi: bool| {
                    cascade::LADDER
                        .iter()
                        .enumerate()
                        .filter(|(pos, _)| (*pos > cut) == hi)
                        .map(|(_, &el)| v[el])
                        .sum::<f64>()
                };
                let (h, l) = (tot(x, true) + tot(y, true), tot(x, false) + tot(y, false));
                (
                    (j + 1) as f64,
                    if h + l > 0.0 {
                        h / (h + l) * 100.0
                    } else {
                        0.0
                    },
                )
            })
            .collect();
    let mut s = svg::lines_w(
        &[("heavy group, % of REE in the stage", "#e2b44a", heavy_share)],
        "stage (1 = raffinate end, feed between extraction and scrub)",
        "%",
        false,
        520.0,
        220.0,
    );
    if n == 0 {
        s.clear();
    }
    s
}

fn mccabe_svg(m: &ree::McCabe) -> String {
    let f = Frame {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
        w: 520.0,
        h: 380.0,
        pad: 40.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes("x, aqueous", "y, organic"));
    let _ = write!(
        s,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#56657d\" />",
        f.px(0.0),
        f.py(0.0),
        f.px(1.0),
        f.py(1.0)
    );
    let mut d = String::new();
    for i in 0..=100 {
        let x = i as f64 / 100.0;
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if i == 0 { "M" } else { "L" },
            f.px(x),
            f.py(m.equilibrium(x))
        );
    }
    let _ = write!(
        s,
        "<path d=\"{d}\" fill=none stroke=\"#4fb3a9\" stroke-width=2 />"
    );
    let top_y = |x: f64| m.r / (m.r + 1.0) * x + m.xd / (m.r + 1.0);
    let yq = top_y(m.zf);
    let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e2b44a\" stroke-dasharray=\"5 3\" />", f.px(m.xd), f.py(m.xd), f.px(m.zf), f.py(yq));
    let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e0604f\" stroke-dasharray=\"5 3\" />", f.px(m.zf), f.py(yq), f.px(m.xb), f.py(m.xb));
    let _ = write!(s, "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#8fa3bf\" stroke-dasharray=\"2 3\" />", f.px(m.zf), f.py(0.0), f.px(m.zf), f.py(1.0));
    let mut d = String::new();
    for (i, (x, y)) in m.steps.iter().enumerate() {
        let _ = write!(
            d,
            "{}{:.1} {:.1}",
            if i == 0 { "M" } else { "L" },
            f.px(*x),
            f.py(*y)
        );
    }
    let _ = write!(
        s,
        "<path d=\"{d}\" fill=none stroke=\"#e6ebf3\" stroke-width=1 />"
    );
    let _ = write!(
        s,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=tl>{} stages</text>",
        f.px(0.05),
        f.py(0.92),
        m.stages
    );
    s.push_str("</svg>");
    s
}
