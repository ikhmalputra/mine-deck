//! Processing centre, rare-earth tab: the ion-adsorption clay front end
//! (E18) element by element, its losses and thorium, then the SX split
//! designed by Fenske, McCabe–Thiele and Kremser (E19), carried to revenue.

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::ree::{self, FrontEnd, SPLITS};

use crate::layout::{badge, slider, stat};
use crate::store::num;
use crate::svg::{self, Frame};

pub struct Settings {
    pub fe: FrontEnd,
    pub split: usize,
    pub purity: f64,
    pub reflux: f64,
    pub beta: f64,
    pub e_factor: f64,
    pub basket: f64,
    pub payable: f64,
}

impl Settings {
    pub fn from(q: &HashMap<String, String>) -> Self {
        let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
        let d = FrontEnd::default();
        let split = (g("split", 0.0).max(0.0) as usize).min(SPLITS.len() - 1);
        Settings {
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
            basket: g("basket", 40.0).max(0.0),
            payable: g("payable", 55.0).clamp(0.0, 100.0) / 100.0,
        }
    }
}

pub fn page(q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let f = s.fe;
    html! {
        form.live action="/processing" {
            input type="hidden" name="tab" value="ree";
            div.grid.side {
                div {
                    div.card {
                        h2 { "Clay and leach" }
                        (slider("mtpa", "Clay treated", f.tonnes / 1e6, 0.1, 10.0, 0.1, "Mt/y"))
                        (slider("treo", "TREO in the clay", f.treo_ppm, 100.0, 3000.0, 10.0, "ppm"))
                        (slider("leachable", "Share on exchange sites", f.leachable * 100.0, 10.0, 100.0, 1.0, "%"))
                        (slider("leacheff", "Desorption leach efficiency", f.leach_eff * 100.0, 50.0, 100.0, 0.5, "%"))
                        p.small.muted { "The leachable share is what ammonium-sulfate desorption can reach; measure it on every sample, not only total REE." }
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Purification and MREC" }
                        (slider("alloss", "REE lost at Al removal", f.impurity_loss * 100.0, 0.0, 40.0, 0.01, "%"))
                        p.small.muted { "Default 23.27% at pH 5.4, with 91.03% Al and 92.53% Fe removed (Minerals 12(5):554, 2022)" (badge("sourced")) }
                        (slider("precip", "MREC precipitation", f.precip_eff * 100.0, 80.0, 100.0, 0.5, "%"))
                        (slider("mrecp", "TREO in the MREC", f.mrec_purity * 100.0, 50.0, 99.0, 0.5, "%"))
                        (slider("th", "Thorium in the clay", f.th_ppm, 0.0, 200.0, 1.0, "ppm"))
                        (slider("thmrec", "Thorium reporting to MREC", f.th_to_mrec * 100.0, 0.0, 20.0, 0.1, "%"))
                        p.small.muted { "An assumption" (badge("assume")) ": ammonium-sulfate desorption leaches little thorium, but how little must be measured on the pregnant solution." }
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
                    }
                    div.card style="margin-top:14px" {
                        h2 { "Money " (badge("assume")) }
                        (slider("basket", "Basket price of the oxides", s.basket, 5.0, 150.0, 1.0, "US$/kg"))
                        (slider("payable", "MREC payability", s.payable * 100.0, 20.0, 90.0, 1.0, "%"))
                        p.small.muted { "Separated oxides earn the basket price; a mixed carbonate sold to a refiner earns a share of it." }
                    }
                }
                div.out #ree { (results(&s)) }
            }
        }
    }
}

fn results(s: &Settings) -> Markup {
    let r = ree::front_end(&s.fe);
    let sp = SPLITS[s.split];
    let ih = ree::ELEMENTS
        .iter()
        .position(|e| *e == sp.heavy)
        .unwrap_or(0);
    let il = ree::ELEMENTS
        .iter()
        .position(|e| *e == sp.light)
        .unwrap_or(0);
    let (dh, dl) = (s.fe.dist[ih], s.fe.dist[il]);
    let zf = dh / (dh + dl).max(1e-12);
    let xd = s.purity;
    let xb = 1.0 - s.purity;
    let mt = ree::mccabe_thiele(s.beta, xd, xb, zf, s.reflux);
    let nmin = ree::fenske(s.beta, xd, s.purity);
    let kr_stages = ree::kremser_stages(s.e_factor, 0.01);
    let revenue = r.mrec_treo * 1000.0 * s.basket * s.payable;
    let th_ok = r.th_bq_g < 1.0;
    let pair_t = (r.by_element[ih].mrec, r.by_element[il].mrec);
    html! {
        div.stats {
            (stat("TREO in the feed", &format!("{} t/y", svg::short(r.feed_treo)), &format!("{} t of clay at {:.0} ppm", svg::short(s.fe.tonnes), s.fe.treo_ppm)))
            (stat("MREC", &format!("{} t/y", svg::short(r.mrec_mass)), &format!("{} t TREO at {:.0}%", svg::short(r.mrec_treo), s.fe.mrec_purity * 100.0)))
            (stat("Overall recovery", &format!("{:.1}%", r.overall * 100.0), "clay to MREC"))
            div.stat { div.sl { "Thorium in the MREC" } div.sv { span class={"pill " (if th_ok { "pass" } else { "fail" })} style="font-size:16px" { (format!("{:.2} Bq/g", r.th_bq_g)) } } div.sn { (format!("{:.0} ppm Th; regulated at 1 Bq/g ≈ 246 ppm", r.th_ppm_mrec)) @if !th_ok { ": needs a thorium removal step or a licensed buyer" } } }
            (stat("MREC revenue", &format!("US${}/y", svg::short(revenue)), &format!("{:.0}% of US${:.0}/kg", s.payable * 100.0, s.basket)))
        }
        div.grid.g2e {
            div.card {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "Where the rare earths go" } span.small.muted { "E18 front end" (badge("rule")) } }
                (PreEscaped(waterfall(&r)))
                table.t {
                    tbody {
                        tr { td { "TREO in the feed" } td.n { (format!("{:.1} t", r.feed_treo)) } td.n { "100%" } }
                        @for (stage, t) in &r.losses { tr { td.muted { "− " (stage) } td.n { (format!("{t:.1} t")) } td.n { (format!("{:.1}%", t / r.feed_treo.max(1e-12) * 100.0)) } } }
                        tr { td { b { "TREO in the MREC" } } td.n { b { (format!("{:.1} t", r.mrec_treo)) } } td.n { b { (format!("{:.1}%", r.overall * 100.0)) } } }
                    }
                }
                p.small.muted { "In − out = " (format!("{:.1e}", r.closure())) " t: every tonne is in the MREC or a named loss." }
            }
            div.card {
                h2 { "By element, t/y of oxide in the MREC" }
                (PreEscaped(element_bars(&r, ih, il)))
                p.small.muted { "Distribution is a scenario input (an illustrative ion-adsorption profile): no public Pahang distribution exists. Highlighted: the split being designed." }
            }
        }
        div.grid.g2e style="margin-top:14px" {
            div.card {
                div.row style="justify-content:space-between" { h2 style="margin:0" { "McCabe–Thiele: " (sp.pair) } span.small.muted { "E19 SX design" (badge("screen")) } }
                (PreEscaped(mccabe_svg(&mt)))
                p.small.muted { "x: " (sp.heavy) " share in the aqueous; y: in the organic. Curve: equilibrium y = βx / (1 + (β − 1)x). Steps from the extract end; lines: scrub (top) and extraction (bottom) operating lines meeting on the feed line at x = " (format!("{zf:.3}")) "." }
            }
            div.card {
                h2 { "Stage count" }
                table.t { tbody {
                    tr { td { "Feed: " (sp.heavy) " / (" (sp.heavy) " + " (sp.light) ")" } td.n { (format!("{:.1}%", zf * 100.0)) } }
                    tr { td { "Fenske minimum stages, total reflux" } td.n { (format!("{nmin:.1}")) } }
                    tr { td { "Minimum reflux ratio Rmin" } td.n { (format!("{:.2}", mt.rmin)) } }
                    tr { td { "Reflux ratio used" } td.n { (format!("{:.2}", mt.r)) } }
                    tr { td { b { "Theoretical stages" } } td.n { b { @if mt.ok { (mt.stages) } @else { "over 400" } } } }
                    tr { td { "Extraction stages" } td.n { (mt.extract) } }
                    tr { td { "Scrub stages" } td.n { (mt.scrub) } }
                    tr { td { "Feed stage (from the extract end)" } td.n { (mt.feed_stage) } }
                    tr { td { (sp.heavy) " oxide in this pair, t/y" } td.n { (format!("{:.1}", pair_t.0)) } }
                    tr { td { (sp.light) " oxide in this pair, t/y" } td.n { (format!("{:.1}", pair_t.1)) } }
                } }
                h3 { "Kremser: loading the extract" }
                p { "At extraction factor E = " (format!("{:.2}", s.e_factor)) ", " b { (format!("{:.1}", kr_stages.max(0.0))) } " countercurrent stages leave 1% of the extracted element in the raffinate; "
                    (pct_small(ree::kremser_unextracted(s.e_factor, mt.extract as f64))) " is left after the " (mt.extract) " extraction stages above." }
                p.small.muted { "Checked: Fenske 34.07 stages at β 1.5, 99.9%/99.9%; Kremser E 2, N 3 leaves 1/15; McCabe–Thiele at total reflux steps the Fenske count (" a href="/engines" { "Engines" } "). Constant β and constant flows: a real circuit needs distribution data for its organic, acid and loading." }
            }
        }
    }
}

fn pct_small(v: f64) -> String {
    if v >= 0.001 {
        format!("{:.1}%", v * 100.0)
    } else {
        format!("{:.1e}%", v * 100.0)
    }
}

fn waterfall(r: &ree::FrontEndResult) -> String {
    let w = 520.0;
    let h = 200.0;
    let pad = 30.0;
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

fn element_bars(r: &ree::FrontEndResult, ih: usize, il: usize) -> String {
    let w = 520.0;
    let h = 210.0;
    let pad = 30.0;
    let max = r
        .by_element
        .iter()
        .map(|e| e.mrec)
        .fold(0.0, f64::max)
        .max(1e-12);
    let n = r.by_element.len();
    let bw = (w - 2.0 * pad) / n as f64;
    let mut s =
        format!("<svg class=chart viewBox=\"0 0 {w} {h}\" xmlns=\"http://www.w3.org/2000/svg\">");
    for (i, e) in r.by_element.iter().enumerate() {
        let bh = e.mrec / max * (h - 2.0 * pad - 12.0);
        let x = pad + i as f64 * bw + 3.0;
        let col = if i == ih || i == il {
            "#e2b44a"
        } else {
            "#4fb3a9"
        };
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{bh:.1}\" fill=\"{col}\" rx=2><title>{}: {:.1} t/y ({:.1}% of TREO)</title></rect><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle class=tl>{}</text><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=middle class=tl style=\"font-size:9px\">{}</text>", h - pad - bh, bw - 6.0, e.el, e.mrec, e.share * 100.0, x + (bw - 6.0) / 2.0, h - pad + 14.0, e.el, x + (bw - 6.0) / 2.0, h - pad - bh - 3.0, svg::short(e.mrec));
    }
    s.push_str("</svg>");
    s
}

fn mccabe_svg(m: &ree::McCabe) -> String {
    let f = Frame {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
        w: 520.0,
        h: 420.0,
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
