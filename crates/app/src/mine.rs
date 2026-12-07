//! Selinsing as a running mine: the real Processing and Operations views.
//! Every number is Monument Mining's own published figure or an engine's
//! result on one: the E17 route from the replay, the E28 check of the reported
//! quarter, and E24 on the 2019 feasibility study's cash flow.

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::claims::{self, Finding, Row, Verdict};
use mine_deck_engines::{replay, route, study};

use crate::{place, replay_page, space};

/// The reported quarter in the claims fixture.
const QUARTER: &str = "selinsing_q4_fy2026";

/// The quarter's stated numbers and E28's verdict on them.
fn quarter() -> (Vec<Row>, Finding) {
    let rows = claims::rows()
        .into_iter()
        .filter(|r| r.claim == QUARTER)
        .collect();
    let finding = claims::check(claims::PREREGISTRATION)
        .into_iter()
        .find(|f| f.claim == QUARTER)
        .expect("the Selinsing quarter is in the claims fixture");
    (rows, finding)
}

/// One stated number of the quarter.
fn stated(rows: &[Row], quantity: &str) -> f64 {
    rows.iter()
        .find(|r| r.quantity == quantity)
        .map_or(f64::NAN, |r| r.value)
}

/// A whole number with thousands commas: 234007 → "234,007".
fn grouped(v: f64) -> String {
    let s = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// What the quarter says, in one sentence.
fn reported(rows: &[Row]) -> String {
    format!(
        "From April to June 2026 the plant processed {} t of ore at {} g/t and recovered {}%, for {} oz of gold.",
        grouped(stated(rows, "ore_t")),
        stated(rows, "grade_gpt"),
        stated(rows, "recovery_pct"),
        grouped(stated(rows, "produced_oz")),
    )
}

/// The quarter's check and its source, for "How we know".
fn quarter_working(rows: &[Row], f: &Finding) -> Markup {
    let src = rows.first();
    html! {
        h2 { "The reported quarter (E28)" }
        ul { @for l in &f.lines { li { (l) } } }
        @if let Some(r) = src {
            p.small { "Source: " a href=(r.url) { "Monument Mining's fourth-quarter fiscal 2026 results" } ", published " (r.published) ", read " (r.read_on) "." }
        }
    }
}

/// E28's verdict on the quarter, in words.
fn sums(f: &Finding) -> &'static str {
    match f.verdict {
        Verdict::Passes => "adds up",
        Verdict::Inconsistent => "does not add up",
        Verdict::NeedsYearAndScope => "cannot be checked: it states no period or scope",
    }
}

/// A route's full name: "Flotation to a saleable concentrate".
fn route_name(key: route::RouteKey) -> &'static str {
    route::ROUTES
        .iter()
        .find(|r| r.key == key)
        .map_or("an unnamed route", |r| r.name)
}

/// The real light look, with the place's two columns.
fn look() -> Markup {
    html! { style { (PreEscaped(space::LIGHT)) (PreEscaped(place::CSS)) } }
}

/// Processing: the route Selinsing's ore calls for, how the plant did, and
/// what the 2019 study says it is worth.
pub fn processing() -> Markup {
    let (rows, f) = quarter();
    let r = replay::run(replay::PREREGISTRATION_V3);
    let last = r.batches.last().expect("the replay has batches");
    let settled = r.route_settles.map(|i| &r.batches[i]);
    let fs = study::reproduce();
    let pre: serde_json::Value =
        serde_json::from_str(study::PREREGISTRATION).expect("the study pre-registration is JSON");
    let said = &pre["source"]["stated"];
    let royalty = study::lines()
        .into_iter()
        .find(|l| l.name == "royalty_government")
        .map_or(f64::NAN, |l| l.total);
    html! {
        (look())
        div.place {
            div {
                p.where { "Selinsing gold mine, Pahang · public data" }
                h1 { (route_name(last.route)) ", for Selinsing's sulphide ore" }
                p { (reported(&rows)) }
                p { (format!(
                    "The 2019 feasibility study values the sulphide project at US${:.1} M at {:.0}%, with an IRR of {:.0}%.",
                    fs.npv / 1e3, said["discount_rate_annual"].as_f64().unwrap_or(f64::NAN) * 100.0, fs.irr_percent
                )) }
                (space::trust("screening", &format!(
                    "These are the company's own figures. Our checks redo their arithmetic: the quarter {}, and E24 recomputes the study's NPV from its own cash lines. They do not test the study's assumptions. Grind and hardness are not public, so there is no plant balance for Selinsing here.",
                    sums(&f)
                )))
                h2 { "Do next" }
                p { "Ask for Selinsing's metallurgical test work and its monthly plant reports (items 5 and 6 of the request to PMC). With them the deck balances the plant month by month." }
                div.actions {
                    a.main href="/exploration/replay" { "How the route was found →" }
                    a href="/processing?tab=route" { "The route on four Pahang mines →" }
                    a href="/processing?tab=ree" { "Rare earths →" }
                    a href="/processing?practice=1" { "Practice with an invented deposit →" }
                }
            }
            div {
                h2 { "The route (E17, in the Selinsing replay)" }
                @if let Some(b) = settled {
                    p { (format!(
                        "Our replay of Monument's releases settles on {} from the {} {} release, and keeps it to the last of {} releases.",
                        route_name(b.route).to_lowercase(), b.release.date, if b.testwork { "test-work" } else { "drill" }, r.batches.len()
                    )) }
                } @else {
                    p { "Our replay of Monument's releases does not settle on one route." }
                }
                p.small { "The replay reads the sulphide share from the company's test work. How much gold the ore robs from carbon and how much is free gravity gold are our assumptions, not measured values. What the company did:" }
                (replay_page::happened())
                (quarter_working(&rows, &f))
                h2 { "The value (E24, on the 2019 study)" }
                ul {
                    li { (format!(
                        "NPV US${}k and IRR {:.1}% from Table 22.3's printed lines, against US${}k and {}% stated.",
                        grouped(fs.npv),
                        fs.irr_percent,
                        grouped(said["npv_usd_k"].as_f64().unwrap_or(f64::NAN)),
                        said["irr_percent"].as_f64().unwrap_or(f64::NAN)
                    )) }
                    li { (format!(
                        "The study budgets US${:.1} M of government royalty over the mine's life. The rate is not stated, and the deck holds no sourced Pahang gold rate (item 4 of the request).",
                        royalty / 1e3
                    )) }
                }
                p.small { "Source: Snowden's 2019 Selinsing NI 43-101 report, Table 22.3. " a href="/engines" { "All engine checks →" } }
            }
        }
    }
}

/// Operations: whether Selinsing's reported quarter adds up, and what the
/// other checks need.
pub fn operations() -> Markup {
    let (rows, f) = quarter();
    let needs = [
        (
            "Did the tonnes reported really leave the pit?",
            "two pit surveys and the monthly returns",
            &["monthly_returns", "pit_survey"][..],
        ),
        (
            "Did the ground give what the model promised?",
            "the monthly returns, the pit surveys and the drill holes the deck builds its model from",
            &["monthly_returns", "pit_survey", "collars", "assays"][..],
        ),
        (
            "Is the closure money enough?",
            "the disturbed ground and the closure plan",
            &["disturbance", "closure_plan"][..],
        ),
    ];
    html! {
        (look())
        div.place {
            div {
                p.where { "Selinsing gold mine, Pahang · public data" }
                h1 { "Selinsing's last reported quarter " (sums(&f)) }
                p { (reported(&rows)) }
                (space::trust("screening", "One quarter of the company's own figures. The check redoes their arithmetic. It cannot see the pit, the ore or the money."))
                h2 { "Do next" }
                p { "Ask PMC for Selinsing's monthly returns, two pit surveys, the disturbed-ground map and the closure fund it holds, then load them here. Each check then runs month by month." }
                div.actions {
                    a.main href="/engines/claims" { "All public claim checks →" }
                    a href="/operations?practice=1" { "Practice with an invented mine →" }
                }
            }
            div {
                (quarter_working(&rows, &f))
                h2 { "What the other checks need" }
                @for (question, need, tables) in needs {
                    p { b { (question) } }
                    p { "Not checkable from public data. It needs " (need) "." }
                    p.small {
                        @for (i, t) in tables.iter().enumerate() {
                            @if i > 0 { " · " }
                            a href={ "/data?tab=import&name=" (t) } { "load " (t) }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_headline_follows_the_verdict() {
        let f = |verdict| Finding {
            claim: QUARTER.into(),
            verdict,
            lines: vec![],
        };
        assert_eq!(sums(&f(Verdict::Passes)), "adds up");
        assert_eq!(sums(&f(Verdict::Inconsistent)), "does not add up");
        assert!(sums(&f(Verdict::NeedsYearAndScope)).starts_with("cannot be checked"));
    }

    #[test]
    fn grouped_puts_commas_every_three_digits() {
        assert_eq!(grouped(0.0), "0");
        assert_eq!(grouped(999.0), "999");
        assert_eq!(grouped(1000.0), "1,000");
        assert_eq!(grouped(234_007.0), "234,007");
        assert_eq!(grouped(-27_554.4), "-27,554");
    }
}
