//! E38 on screen: is there a gold signal in the soil, and where? The rules
//! are frozen in `fixtures/soil_signal/preregistration.json`; the score over
//! the 200 sample districts (H10) is pinned in `result.json` beside it.

use maud::{html, Markup};
use mine_deck_engines::anomaly::{self, Report, Sample};
use serde_json::Value;

use crate::layout::badge;
use crate::project::Project;
use crate::store::{num, Table};

pub const PREREGISTRATION: &str = include_str!("../fixtures/soil_signal/preregistration.json");
pub const FROZEN_HASH: &str = "881a7c0003bb24c4";
pub const RESULT: &str = include_str!("../fixtures/soil_signal/result.json");

/// The soil stations E38 reads, and what it finds.
pub struct Found {
    pub xy: Vec<(f64, f64)>,
    pub au: Vec<f64>,
    pub report: Report,
}

/// E38 on a soil table: rows with a position and a positive gold value,
/// levelled by `lithology` when the table has it (else one domain).
pub fn on_table(t: &Table, by_rock: bool) -> Option<Found> {
    let (cx, cy, ca) = (t.col("x")?, t.col("y")?, t.col("au_ppb")?);
    let cl = t.col("lithology").filter(|_| by_rock);
    let rows: Vec<(f64, f64, f64, &str)> = t
        .rows
        .iter()
        .filter_map(|r| {
            let (x, y, au) = (num(r.get(cx)?)?, num(r.get(cy)?)?, num(r.get(ca)?)?);
            let dom = cl.and_then(|c| r.get(c)).map_or("", |s| s.trim());
            (au > 0.0).then_some((x, y, au, dom))
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let samples: Vec<Sample> = rows
        .iter()
        .map(|&(x, y, au, domain)| Sample { x, y, au, domain })
        .collect();
    let report = anomaly::find(&samples, anomaly::LINK_M, anomaly::SHUFFLES, anomaly::SEED);
    Some(Found {
        xy: rows.iter().map(|r| (r.0, r.1)).collect(),
        au: rows.iter().map(|r| r.2).collect(),
        report,
    })
}

/// E38 on the project's soil, levelled by rock.
pub fn found(p: &Project) -> Option<Found> {
    on_table(p.table("soil")?, true)
}

/// What E38 found, under the tenement answer.
pub fn card(f: &Found) -> Markup {
    let r = &f.report;
    html! {
        div.small style="margin-top:10px" {
            b { "Soil anomalies (E38) " } (badge("screen"))
            p.small { "Threshold: gold above the median plus two robust spreads of log gold, within each rock. Neighbours within " (anomaly::LINK_M) " m form one anomaly; each is tested against the values shuffled " (anomaly::SHUFFLES) " times." }
            @if r.anomalies.is_empty() {
                p.small { "No sample is above the threshold." }
            } @else {
                table.t {
                    thead { tr { th { "Anomaly, peak at" } th.n { "Samples" } th.n { "Peak, ppb" } th.n { "Chance" } } }
                    tbody { @for (k, a) in r.anomalies.iter().take(3).enumerate() {
                        @let (x, y) = f.xy[a.peak];
                        tr {
                            td { "A" (k + 1) br; span.small.muted { (format!("{x:.0} E, {y:.0} N")) } }
                            td.n { (a.members.len()) }
                            td.n { (format!("{:.1}", f.au[a.peak])) }

                            td.n { (format!("{:.1}%", a.p * 100.0)) }
                        }
                    } }
                }
                p.small.muted { "Chance: the share of shuffles whose strongest anomaly is as strong. At 5% or less the anomaly is a signal. " a href="/engines/soil-signal" { "How we know →" } }
            }
        }
    }
}

/// The pinned score.
pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned E38 result parses")
}

fn share(v: &Value) -> String {
    format!(
        "{:.0}% ({} of {}; 95% {:.0}–{:.0}%)",
        v["k"].as_f64().unwrap_or(0.0) / v["n"].as_f64().unwrap_or(1.0).max(1.0) * 100.0,
        v["k"],
        v["n"],
        v["lo"].as_f64().unwrap_or(0.0) * 100.0,
        v["hi"].as_f64().unwrap_or(0.0) * 100.0
    )
}

/// How we know (H10): E38 on the 200 sample districts.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let u = &r["unlevelled"];
    html! {
        h1 { "Soil anomalies: signal or noise " (badge("synthetic")) }
        p.lede { "The deck ranks soil gold within the licence, so it always finds a best spot, even on barren ground. E38 asks first whether the soil holds a signal at all. It levels gold by the rock under each sample, flags samples above the median plus two robust spreads, links neighbours into anomalies, and tests the strongest against the same values shuffled 999 times. The rules were frozen first (hash " code { (FROZEN_HASH) } ") and scored on the 200 simulated licences of the sample district." }
        div.card {
            h2 { "On 200 districts" }
            table.t {
                thead { tr { th { "" } th.n { "Levelled by rock" } th.n { "One domain" } } }
                tbody {
                    tr { td { "Gold districts where E38 finds a signal" } td.n { b { (share(&r["signal_gold"])) } } td.n { (share(&u["signal_gold"])) } }
                    tr { td { "… and its strongest anomaly peaks within 200 m of a gold shoot" } td.n { b { (share(&r["located"])) } } td.n { (share(&u["located"])) } }
                    tr { td { "Barren districts where E38 still finds a signal (a fair test: about 5%)" } td.n { b { (share(&r["false_alarm"])) } } td.n { (share(&u["false_alarm"])) } }
                }
            }
            p.small.muted { "A signal: the strongest anomaly scores higher than in at least 95% of the shuffles. Without one, the tenement page names no target and says to stop sampling." }
            p { b { "What it means: " } "on these districts the test finds every gold halo and false-alarms at the rate a fair test should. The simulated halos are clean and the background has no trend, so this is the easy case. Real soil, with trends across the licence and mixed labs, will alarm more often." }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["levelling", "threshold", "anomaly", "significance", "deck"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre["rules"][k])) } }
                }
            } }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
            p.small.muted { "Added after the freeze: when over half of all values tie, as at a detection limit, the robust spread is 0 and every score would be infinite. E38 then uses the mean absolute deviation instead. The 200 districts never reach this case, and the result above was rerun unchanged." }
        }
    }
}

/// The score the pre-registration asks for. It runs only from the slow test
/// that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::sample::score::{band, SEEDS};
    use mine_deck_engines::district::District;
    use serde_json::json;

    const HIT_M: f64 = 200.0;

    /// One district: gold or not, and (signal, located) levelled and not.
    pub fn score(seed: u64) -> (bool, [(bool, bool); 2]) {
        let d = District::new(seed);
        let t = crate::sample::soil(&d);
        let one = |by_rock: bool| {
            let f = on_table(&t, by_rock).expect("soil");
            let signal = f.report.signal();
            let located = signal && {
                let (x, y) = f.xy[f.report.anomalies[0].peak];
                d.shoots
                    .iter()
                    .any(|s| d.footprint_distance(s, x, y) <= HIT_M)
            };
            (signal, located)
        };
        (d.holds_gold(), [one(true), one(false)])
    }

    pub fn result_json(rows: &[(bool, [(bool, bool); 2])]) -> Value {
        let gold = rows.iter().filter(|r| r.0).count();
        let barren = rows.len() - gold;
        let part = |i: usize| {
            let count = |f: &dyn Fn(&(bool, [(bool, bool); 2])) -> bool| {
                rows.iter().filter(|r| f(r)).count()
            };
            json!({
                "signal_gold": band(count(&|r| r.0 && r.1[i].0), gold),
                "located": band(count(&|r| r.0 && r.1[i].1), gold),
                "false_alarm": band(count(&|r| !r.0 && r.1[i].0), barren),
            })
        };
        let mut v = part(0);
        v["unlevelled"] = part(1);
        v["districts"] = json!(rows.len());
        v["preregistration_hash"] = json!(FROZEN_HASH);
        v
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored soil_signal`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    #[ignore]
    fn the_saved_soil_signal_result_is_what_the_run_gives() {
        let rows: Vec<_> = SEEDS.map(score).collect();
        let now = serde_json::to_string_pretty(&result_json(&rows)).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/soil_signal/result.json"
                ),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
