//! The decision pack (J9): the end of the journey on one printable page.
//! It decides nothing new. Every section reuses the code that makes the
//! answer on its own page, and the board makes the final choice.

use std::collections::HashMap;

use maud::{html, Markup, PreEscaped};

use crate::journey::{self, Step};
use crate::project::Project;
use crate::rules::{Rules, RULES};
use crate::{permits, processing, states};

/// Journey work the deck does not do yet, so the pack lists it as missing.
pub const MISSING: [&str; 1] = [
    "Mining tenements, catchments and Orang Asli land: no public map with a usable licence (J0)",
];

const CSS: &str = "
.pack section{margin:0 0 18px}
.pack h2{margin:18px 0 6px}
.pack .board td{height:34px;border-bottom:1px solid #8a94a6;min-width:160px}
.pack td.hash{font-family:ui-monospace,monospace;font-size:11px;word-break:break-all}
.pack .tabs button{margin-left:auto}
.pack .meters{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:8px;margin:6px 0 10px}.pack .meters a{display:block;padding:8px 10px;border:1px solid var(--line);border-radius:4px;color:var(--ink);text-decoration:none;font-size:12.5px}.pack .meters a.weak{border-color:var(--bad)}
.pack .m{display:flex;gap:3px;margin-top:6px}.pack .m i{width:16px;height:5px;border-radius:1px;background:#26303c}.pack .m.low i:first-child{background:var(--bad)}.pack .m.fair i:nth-child(-n+2){background:var(--warn)}.pack .m.good i{background:var(--ok)}
.pack .rules{display:grid;grid-template-columns:1fr 1fr;gap:0 18px}
@media print{header,nav,.noprint{display:none!important}body{background:#fff;color:#000}.pn{background:#fff;border:1px solid #999}.split{display:block}}
";

fn trust(s: &Step) -> Markup {
    let class = match s.confidence.level {
        "good" => "pass",
        "fair" => "warn",
        _ => "fail",
    };
    html! {
        p.answer { (s.answer) }
        p { span class={ "pill " (class) } { "Confidence: " (s.confidence.level) } " " (s.confidence.reason) }
        p.small.muted { "Source: " (s.source) ". " a.noprint href=(s.working) { "See the working →" } }
    }
}

/// The open risks: low trust, rules not confirmed, tables changed outside the
/// log, and the journey work still missing.
pub fn risks(p: &Project, steps: &[Step]) -> Vec<String> {
    let rules = Rules::of(p);
    let mut out: Vec<String> = steps
        .iter()
        .filter(|s| s.confidence.level == "low")
        .map(|s| format!("{}: trust is low. {}", s.title, s.confidence.reason))
        .collect();
    out.extend(RULES.iter().filter(|r| !rules.entered(r.key)).map(|r| {
        format!(
            "{}: {}{} is a default, not confirmed. Confirm it with {}.",
            r.label,
            rules.pct(r.key),
            r.unit,
            r.confirm_with
        )
    }));
    let off = p.unlogged();
    if !off.is_empty() {
        out.push(format!(
            "Changed outside the change log: {}.",
            off.join(", ")
        ));
    }
    if !p.drilling().holes.is_empty() && p.model().density.is_none() {
        out.push(format!("Density: {}", crate::exploration::NO_DENSITY));
    }
    out.extend(MISSING.iter().map(|m| format!("Not done yet: {m}.")));
    out
}

/// Step 5's futures for gold: the NPV of the chosen route in each, and what
/// more drilling is worth to the call (E7).
fn call(p: &Project) -> Option<(Vec<f64>, journey::Drilling, processing::Settings)> {
    let (chosen, gs) = journey::valued_route(p);
    let chosen = chosen?;
    let o = processing::run(p, &gs).ok()?;
    let npvs = journey::ore_npvs(p, &gs, &chosen.route, &o);
    let d = journey::drilling(p, &gs, &npvs)?;
    Some((npvs, d, gs))
}

/// The next stage for gold: what more drilling is worth against its cost.
fn next_stage(d: &journey::Drilling, gs: &processing::Settings) -> String {
    format!(
        "Perfect knowledge of the deposit would be worth at most {}. {:.0} more holes of {:.0} m would add about {} of value, against a cost of {}.",
        processing::money(d.evpi),
        gs.holes,
        gs.hole_m,
        processing::money(d.evsi.value),
        processing::money(d.cost)
    )
}

/// The futures as a histogram of value today: red below zero, green above,
/// with the go bar's share beside the share that makes money.
fn futures(npvs: &[f64], go: f64) -> String {
    let mut v: Vec<f64> = npvs.iter().copied().filter(|x| x.is_finite()).collect();
    if v.len() < 10 {
        return String::new();
    }
    v.sort_by(f64::total_cmp);
    let q = |f: f64| v[((v.len() - 1) as f64 * f).round() as usize];
    let (lo, hi) = (q(0.01).min(0.0), q(0.99).max(0.0));
    let (w, h, bins) = (900.0, 150.0, 40usize);
    let step = (hi - lo) / bins as f64;
    let mut n = vec![0usize; bins];
    for x in &v {
        n[(((x - lo) / step) as usize).min(bins - 1)] += 1;
    }
    let top = *n.iter().max().unwrap_or(&1) as f64;
    let x = |m: f64| (m - lo) / (hi - lo) * w;
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {:.0}" role="img" aria-label="Value today in each simulated future">"#,
        h + 34.0
    );
    for (i, c) in n.iter().enumerate() {
        let x0 = lo + i as f64 * step;
        let bh = *c as f64 / top * h;
        let fill = if x0 + step / 2.0 < 0.0 {
            "#ff6b57"
        } else {
            "#4fa59f"
        };
        o += &format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{bh:.1}" style="fill:{fill}"/>"#,
            x(x0) + 0.5,
            h - bh,
            (w / bins as f64 - 1.0).max(1.0)
        );
    }
    o += &format!(
        r#"<line x1="{0:.1}" x2="{0:.1}" y1="0" y2="{h}" style="stroke:#e8eef4"/><text x="{0:.1}" y="{1:.0}" text-anchor="middle" style="fill:#e8eef4;font-size:11px">0</text>"#,
        x(0.0),
        h + 14.0
    );
    for (f, name) in [(0.1, "P10"), (0.5, "P50"), (0.9, "P90")] {
        o += &format!(
            r#"<text x="{:.1}" y="{:.0}" text-anchor="middle" style="fill:#97a4b2;font:11px var(--mono)">{name} {}</text>"#,
            x(q(f)).clamp(40.0, w - 40.0),
            h + 30.0,
            processing::money(q(f))
        );
    }
    let make = v.iter().filter(|x| **x > 0.0).count() as f64 / v.len() as f64;
    let (mw, gw, tx) = (make * w, go * w, (make * w).clamp(50.0, w - 150.0));
    let (mp, gp) = (make * 100.0, go * 100.0);
    let bar = format!(
        r#"<svg viewBox="0 0 {w} 34" role="img" aria-label="Share of futures that make money against the go bar"><rect x="0" y="4" width="{w}" height="10" style="fill:#26303c"/><rect x="0" y="4" width="{mw:.1}" height="10" style="fill:#f2b54a"/><line x1="{gw:.1}" x2="{gw:.1}" y1="0" y2="18" style="stroke:#e8eef4;stroke-width:2"/><text x="{tx:.1}" y="30" text-anchor="middle" style="fill:#f2b54a;font:600 11px var(--mono)">{mp:.0}% make money</text><text x="{gw:.1}" y="30" text-anchor="end" style="fill:#97a4b2;font-size:11px">go bar {gp:.0}%</text></svg>"#
    );
    o + "</svg>" + &bar
}

/// The rows for [`buy`]: each lab test the plan weighs, then more drilling.
fn buy_rows(
    plan: Option<&crate::testwork::Plan>,
    d: &journey::Drilling,
    gs: &processing::Settings,
) -> Vec<(String, f64, f64)> {
    let mut rows: Vec<_> = plan
        .iter()
        .flat_map(|t| &t.rows)
        .map(|r| (format!("{}, {}", r.test.name(), r.samples), r.cost, r.value))
        .collect();
    rows.push((
        format!("{:.0} more holes of {:.0} m", gs.holes, gs.hole_m),
        d.cost,
        d.evsi.value,
    ));
    rows
}

/// What to buy next: each test's cost (ring) against its value to the call
/// (dot), on a log scale, under the most perfect knowledge could be worth.
fn buy(rows: &[(String, f64, f64)], evpi: f64) -> String {
    let (w, lw) = (900.0, 190.0);
    let x = |v: f64| lw + (v.max(1e3).log10() - 3.0) / 5.0 * (w - lw - 20.0);
    let h = rows.len() as f64 * 30.0 + 40.0;
    let mut o = format!(
        r#"<svg viewBox="0 0 {w} {h:.0}" role="img" aria-label="Cost against value of each test, log scale">"#
    );
    for e in 3..=8 {
        let v = 10f64.powi(e);
        o += &format!(
            r#"<line x1="{0:.1}" x2="{0:.1}" y1="0" y2="{1:.0}" style="stroke:#1f2833"/><text x="{0:.1}" y="{2:.0}" text-anchor="middle" style="fill:#66737f;font-size:11px">{3}</text>"#,
            x(v),
            h - 28.0,
            h - 14.0,
            processing::money(v)
        );
    }
    if evpi > 0.0 {
        o += &format!(
            r#"<line x1="{0:.1}" x2="{0:.1}" y1="0" y2="{1:.0}" style="stroke:#f2b54a;stroke-dasharray:3 4"/><text x="{0:.1}" y="{2:.0}" text-anchor="end" style="fill:#f2b54a;font-size:11px">perfect knowledge {3} </text>"#,
            x(evpi),
            h - 28.0,
            h - 2.0,
            processing::money(evpi)
        );
    }
    for (i, (name, cost, value)) in rows.iter().enumerate() {
        let y = 14.0 + i as f64 * 30.0;
        o += &format!(
            r#"<text x="0" y="{:.0}" style="fill:#e8eef4;font-size:13px">{name}</text>"#,
            y + 4.0
        );
        if *value > *cost {
            o += &format!(
                r#"<line x1="{:.1}" x2="{:.1}" y1="{y}" y2="{y}" style="stroke:#4fa59f;stroke-width:3"/><circle cx="{:.1}" cy="{y}" r="6" style="fill:#4fa59f"/>"#,
                x(*cost),
                x(*value),
                x(*value)
            );
        } else {
            o += &format!(
                r#"<text x="{:.1}" y="{:.0}" style="fill:#ff6b57;font-size:11px">worth {} · less than it costs</text>"#,
                x(*cost) + 12.0,
                y + 4.0,
                processing::money(*value)
            );
        }
        o += &format!(
            r#"<circle cx="{:.1}" cy="{y}" r="6" style="fill:#11161d;stroke:#97a4b2;stroke-width:2"/>"#,
            x(*cost)
        );
    }
    o + "</svg>"
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let ree = q.get("c").is_some_and(|c| c == "ree");
    let c = if ree { "ree" } else { "gold" };
    let steps = if ree {
        journey::ree_steps(p)
    } else {
        journey::steps(p)
    };
    let spot = if ree {
        journey::ree_target().map(|t| (t.lon, t.lat))
    } else {
        let t = journey::target();
        Some((t.lon, t.lat))
    };
    let state = spot.and_then(|(lon, lat)| states::at(lon, lat));
    let rules = Rules::of(p);
    let risks = risks(p, &steps);
    let log_ok = p.log.verify().is_ok();
    use crate::layout::{panel, split};
    let gold = if ree { None } else { call(p) };
    let plan = if ree {
        None
    } else {
        crate::testwork::plan(
            p,
            &crate::route_page::Settings::for_project(p, &p.saved("route")),
        )
    };
    let weakest = journey::weakest(&steps).map_or(0, |n| n - 1);
    let first = steps[4]
        .answer
        .split_once(". ")
        .map_or(steps[4].answer.clone(), |(a, _)| format!("{a}."));
    let confirmed = RULES.iter().filter(|r| rules.entered(r.key)).count();
    let crumb = format!(
        "Decision pack · the end of discovery on one page · {}",
        if p.demo {
            "built on the simulated sample district, not on the company's data"
        } else {
            "sections without the company's data say so"
        }
    );
    let main = html! {
        nav.tabs.noprint {
            a href="/pack" class=[(!ree).then_some("on")] { "Gold" }
            a href="/pack?c=ree" class=[ree.then_some("on")] { "Rare earths" }
            button type="button" onclick="window.print()" { "Print or save as PDF" }
        }
        (panel("The call", html! { span.small.muted { "go bar " (format!("{:.0}%", rules.go() * 100.0)) " (" (rules.source("go")) ")" } }, html! {
            (trust(&steps[4]))
            @if let Some((npvs, _, _)) = &gold { (PreEscaped(futures(npvs, rules.go()))) p.small.muted { "Value today in each of " (npvs.len()) " simulated futures of the ore, the price and the costs." } }
        }))
        @if let Some((_, d, gs)) = &gold {
            (panel("Test work plan · what to buy next: cost (ring) against value (dot)", html! { span.small.muted { "log scale" } }, html! {
                (PreEscaped(buy(&buy_rows(plan.as_ref(), d, gs), d.evpi)))
                p { (next_stage(d, gs)) }
            }))
        }
        (panel("No surer than the weakest step", html! { span.bad.small { "weakest: " (steps[weakest].title) } }, html! {
            div.meters {
                @for (i, s) in steps.iter().take(5).enumerate() {
                    a href=(s.working) class=[(i == weakest).then_some("weak")] { (i + 1) " · " (s.title) div class={"m " (s.confidence.level)} { i {} i {} i {} } }
                }
            }
            p.small { (steps[weakest].confidence.reason) }
        }))
        (panel(&format!("Permit path{}", state.map(|s| format!(" · {s}")).unwrap_or_default()), html! {}, html! {
            @match state {
                Some(st) => (permits::card(st, c)),
                None => p { "Not yet: the spot has no state to look up." },
            }
        }))
        (panel("Each step's answer", html! {}, html! {
            @for (i, s) in steps.iter().take(4).enumerate() {
                div.kv.long { span { (i + 1) " · " (s.title) } span { (trust(s)) @if i == 2 { p.small { b { "The deck proposes. A Competent Person signs." } " Cut-off 0.5 g/t, " (if p.model().density.is_some() { "density by weathering zone from the core pieces" } else { "one density of 2.6 t/m³" }) ", and the estimator chosen in the Exploration centre." } } } }
            }
            div.kv.long { span { "Next stage" } span { (steps[4].next) } }
        }))
    };
    let side = html! {
        (panel("Company rules", html! { span class={"vd " (if confirmed == RULES.len() { "ok" } else { "warn" })} { (confirmed) " of " (RULES.len()) " confirmed" } }, html! {
            div.rules { @for r in &RULES { div.kv { span { (r.label) } span { (format!("{}{}", rules.pct(r.key), r.unit)) @if !rules.entered(r.key) { span.mute { " default" } } } } } }
            p.small.muted { "Every rule is a default until you set yours; the call is recomputed." }
        }))
        (panel("Open risks", html! { span.small.muted { (risks.len()) } }, html! {
            @for r in &risks { div.kv { span { (r) } span {} } }
        }))
        (panel("Data room", html! {
            @if log_ok { span.vd.ok { "change log verified: " (p.log.entries().len()) " entries" } } @else { span.vd.bad { "the change log does not verify" } }
        }, html! {
            p.small { a.noprint href="/project/save" { "Download the project file (every table, the log and its hash chain)" } }
            @if p.tables.is_empty() {
                p { "Not yet: no tables are loaded." }
            } @else {
                table.t {
                    thead { tr { th { "Table" } th.n { "Rows" } th { "SHA-256 of the table as CSV" } } }
                    tbody { @for t in &p.tables { tr { td { (t.name) } td.n { (t.rows.len()) } td.hash { (t.sha256()) } } } }
                }
            }
        }))
        (panel("The board's choice", html! {}, html! {
            p.small.muted { "The deck gives the facts. The board decides: build, find a partner, sell, or drop." }
            table.board { tbody {
                tr { th { "Choice" } td {} }
                tr { th { "Signed by" } td {} }
                tr { th { "Date" } td {} }
            } }
        }))
    };
    html! {
        style { (PreEscaped(CSS)) }
        div.pack { (split(&crumb, html! { (first) " " span.small.muted { (if ree { "rare earths" } else { "gold" }) } }, main, side)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(p: &Project, ree: bool) -> String {
        let q: HashMap<String, String> = if ree {
            [("c".to_string(), "ree".to_string())].into()
        } else {
            HashMap::new()
        };
        page(p, &q).into_string()
    }

    #[test]
    fn a_new_companys_pack_shows_its_own_gaps_and_no_demo() {
        let p = Project::company();
        let h = html(&p, false);
        let s = journey::steps(&p);
        for i in [1, 2, 4] {
            assert!(
                h.contains(&maud::html! { (s[i].answer) }.into_string()),
                "step {}",
                i + 1
            );
        }
        assert!(h.contains("Not yet: no tables are loaded."));
        assert!(
            h.contains("Not yet known"),
            "the call says it is not known yet"
        );
        assert!(!h.contains("simulated sample district"));
    }

    #[test]
    fn the_samples_pack_carries_step_fives_call() {
        let p = Project::demo();
        let h = html(&p, false);
        let s = journey::steps(&p);
        assert!(h.contains(&maud::html! { (s[4].answer) }.into_string()));
        assert!(h.contains("simulated sample district"));
        assert!(h.contains("Test work plan") && h.contains("Diagnostic leach"));
        assert!(
            h.contains("Perfect knowledge of the deposit"),
            "the next stage is valued"
        );
        // The pack values drilling on step 5's futures, so both give one figure.
        let (v, gs) = journey::valued_route(&p);
        let o = processing::run(&p, &gs).unwrap();
        let npvs = journey::ore_npvs(&p, &gs, &v.unwrap().route, &o);
        let d = journey::drilling(&p, &gs, &npvs).unwrap();
        let worth = format!(
            "would add about {} of value",
            processing::money(d.evsi.value)
        );
        assert!(h.contains(&worth), "pack lacks {worth}");
        assert!(
            s[4].answer.contains(&processing::money(d.evsi.value)),
            "{}",
            s[4].answer
        );
        let r = html(&p, true);
        let s = journey::ree_steps(&p);
        assert!(r.contains(&maud::html! { (s[4].answer) }.into_string()));
    }

    #[test]
    fn an_unconfirmed_rule_is_an_open_risk_until_it_is_entered() {
        let mut p = Project::demo();
        let steps = journey::steps(&p);
        assert!(risks(&p, &steps).iter().any(|r| r.starts_with("Go bar")));
        p.save_settings(
            crate::rules::PAGE,
            &[("go".to_string(), "85".to_string())].into(),
        );
        assert!(!risks(&p, &steps).iter().any(|r| r.starts_with("Go bar")));
        // The sample weighs core pieces, so density is not an open risk there.
        assert!(!risks(&p, &steps)
            .iter()
            .any(|r| r.contains("No core density")));
        assert!(!risks(&p, &steps)
            .iter()
            .any(|r| r.contains("test-work plan")));
    }

    #[test]
    fn the_data_room_lists_each_tables_hash() {
        let p = Project::demo();
        let h = html(&p, false);
        for t in &p.tables {
            assert!(h.contains(&t.sha256()), "{}", t.name);
        }
        assert!(h.contains("change log verified"));
    }
}
