//! The live views of the Discovery, Data and Processing (gold) centres: the
//! numbers each browser scene draws, and the controls around it. Everything
//! numeric is decided here or in the engines; the scripts only draw and step
//! time.
//!
//! - Discovery (`discover3d.js`): the evidence layers over the ground, and
//!   the weight draws the prospectivity engine (E5) runs, one by one.
//! - Data (`data3d.js`): every assay in place, replayed batch by batch in the
//!   order the lab reported them, with each batch's quality controls.
//! - Gold plant (`goldsim.js`): the CIL train (E17 kinetics) run in time.

use std::collections::{BTreeMap, HashMap};

use maud::{html, Markup};
use mine_deck_engines::cil::{self, Train};
use mine_deck_engines::prospectivity;
use mine_deck_engines::qaqc::Verdict;
use serde_json::{json, Value};

use crate::discovery::{self, GRID, LAYERS};
use crate::project::Project;
use crate::store::num;
use crate::{data, demo, processing};

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn rng(name: &str, label: &str, v: f64, min: f64, max: f64, step: f64, unit: &str) -> Markup {
    html! {
        label.c3 { span { (label) } input type="range" name=(name) min=(min) max=(max) step=(step) value=(v); output { (v) } i { (unit) } }
    }
}

/// One layout for every live view: the scene fills the width; a short
/// caption sits top left, three live figures top right, and a timeline along
/// the bottom. The controls live in a drawer that opens on demand, and the
/// running explanation and its chart sit below the picture, not on it.
pub struct Stage<'a> {
    /// `data-view` value the script looks for.
    pub view: &'a str,
    /// Small caps line above the title: which engines drive it.
    pub kicker: Markup,
    pub title: &'a str,
    /// Mode buttons or event buttons beside the timeline.
    pub seg: Markup,
    /// Whether there is a time slider (`t`) to scrub.
    pub timeline: bool,
    /// Controls in the drawer.
    pub drawer: Markup,
    /// The chart under the story (an SVG holder or a canvas).
    pub under: Markup,
    pub scripts: &'a [&'a str],
}

pub fn stage(s: Stage) -> Markup {
    html! {
        section.stage data-view=(s.view) {
            div.view {
                canvas.gl {}
                div.hud {}
                div.cap { div.kick { (s.kicker) } h2 { (s.title) } p.sub {} }
                div.kpis {}
                div.key {}
                div.tip {}
                div.loading { span {} "Building the scene" }
                div.bar {
                    button.play type="button" aria-label="Play or pause" {}
                    @if s.timeline {
                        div.scrub { div.spark {} input type="range" name="t" min="0" max="1" step="1" value="0" aria-label="Time"; }
                        output.tl {}
                    } @else {
                        div.clock {}
                    }
                    div.seg { (s.seg) }
                    button.adj type="button" { "Adjust" }
                }
                aside.drawer {
                    div.dh { b { "Adjust" } button.x type="button" aria-label="Close" { "×" } }
                    (s.drawer)
                    p.keys { "Drag to turn · right-drag to move · wheel to zoom · double-click to reset · hover for detail" }
                }
            }
            div.under { p.story {} div.chart { (s.under) } }
        }
        script src="/assets/stage.js" defer {}
        @for js in s.scripts { script src=(js) defer {} }
    }
}

fn seg(name: &str, opts: &[(&str, &str)]) -> Markup {
    html! {
        @for (i, (v, l)) in opts.iter().enumerate() {
            label { input type="radio" name=(name) value=(v) checked[i == 0]; span { (l) } }
        }
    }
}

// ------------------------------------------------------------- Discovery

/// Realisations and seed, as the Discovery page runs them.
pub const DRAWS: u32 = 200;
const SEED: u64 = 7;

pub fn discovery_json(p: &Project, q: &HashMap<String, String>) -> Value {
    let s = discovery::Settings::from(q);
    let Some(r) = discovery::run(p, &s) else {
        return json!({ "error": "Set at least one evidence weight above zero." });
    };
    let cells = GRID.len();
    let terrain: Vec<f64> = (0..cells)
        .map(|c| {
            let (x, y) = GRID.centre(c);
            (demo::surface(x, y) * 10.0).round() / 10.0
        })
        .collect();
    let rocks = ["Metasediment", "Volcanics", "Alluvium", "Granite"];
    let rock: Vec<usize> = (0..cells)
        .map(|c| {
            let (x, y) = GRID.centre(c);
            let u = demo::lithology(x, y);
            rocks.iter().position(|r| *r == u).unwrap_or(0)
        })
        .collect();
    let layers: Vec<Value> = r
        .ev
        .layers
        .iter()
        .zip(LAYERS)
        .map(|(l, (key, label, about))| {
            json!({ "key": key, "label": label, "about": about, "weight": l.weight, "sd": l.weight_sd,
                    "values": l.values.iter().map(|v| (v * 1e6).round() / 1e6).collect::<Vec<_>>() })
        })
        .collect();
    // Full precision: the browser ranks cells with these, and a rounded
    // weight can flip a cell that sits on the top-share line.
    let draws = prospectivity::draws(&r.ev.layers, DRAWS, SEED);
    let collars = discovery::collars(p);
    let targets: Vec<Value> = r
        .targets
        .iter()
        .map(|t| {
            json!({ "rank": t.rank, "cell": t.cell, "x": t.x, "y": t.y, "score": r3(t.score), "sd": r3(t.sd),
                    "p_top": r3(t.p_top), "tested": discovery::tested(&collars, t.x, t.y), "rock": demo::lithology(t.x, t.y) })
        })
        .collect();
    let next: Vec<Value> = r
        .next
        .iter()
        .map(|n| json!({ "rank": n.rank, "x": n.x, "y": n.y, "value": r3(n.value) }))
        .collect();
    let shears: Vec<Value> = demo::shears()
        .iter()
        .map(|s| json!({ "name": s.name, "a": [s.a.0, s.a.1], "b": [s.b.0, s.b.1] }))
        .collect();
    json!({
        "grid": { "nx": GRID.nx, "ny": GRID.ny, "x0": GRID.x0, "y0": GRID.y0, "cell": GRID.cell },
        "terrain": terrain,
        "rocks": rocks, "rock": rock,
        "layers": layers,
        "map": {
            "mean": r.map.mean.iter().map(|v| r3(*v)).collect::<Vec<_>>(),
            "sd": r.map.sd.iter().map(|v| r3(*v)).collect::<Vec<_>>(),
            "p_top": r.map.p_top.iter().map(|v| (v * 1e4).round() / 1e4).collect::<Vec<_>>(),
            "realisations": r.map.realisations,
        },
        "top_share": s.top_pct / 100.0,
        "draws": draws,
        "targets": targets,
        "next": next,
        "soil": r.ev.soil_points.iter().map(|(x, y)| [x.round(), y.round()]).collect::<Vec<_>>(),
        "collars": collars.iter().map(|(x, y)| [x.round(), y.round()]).collect::<Vec<_>>(),
        "shears": shears,
        "nogo": if s.nogo { demo::NO_GO.iter().map(|(x, y)| [*x, *y]).collect::<Vec<_>>() } else { Vec::new() },
    })
}

pub fn discovery_hero(q: &HashMap<String, String>) -> Markup {
    let s = discovery::Settings::from(q);
    stage(Stage {
        view: "discover",
        kicker: html! { "E5 prospectivity · " (DRAWS) " weight draws" (crate::layout::badge("screen")) },
        title: "Where the gold is likely to be",
        seg: seg(
            "mode",
            &[("stack", "Evidence"), ("draws", "Judgement calls")],
        ),
        timeline: true,
        drawer: html! {
            h4 { "Weights: how much each layer counts" }
            @for ((key, label, _), w) in LAYERS.iter().zip(s.weights) {
                (rng(&format!("w_{key}"), label, w, 0.0, 5.0, 0.5, ""))
            }
            (rng("sd", "Doubt in the weights", s.sd, 0.0, 1.5, 0.1, "×"))
            (rng("top", "A target is the top", s.top_pct, 1.0, 20.0, 1.0, "%"))
            h4 { "Colour the ground by" }
            div.pills {
                label { input type="radio" name="colour" value="ptop" checked; span { "chance of a target" } }
                label { input type="radio" name="colour" value="mean"; span { "score" } }
                label { input type="radio" name="colour" value="sd"; span { "uncertainty" } }
            }
            h4 { "Show" }
            div.pills {
                label { input type="checkbox" name="l_targets" checked; span { "targets" } }
                label { input type="checkbox" name="l_next" checked; span { "sample next" } }
                label { input type="checkbox" name="l_collars" checked; span { "drill collars" } }
                label { input type="checkbox" name="l_shears" checked; span { "shear zones" } }
                label { input type="checkbox" name="l_soil"; span { "soil samples" } }
                label { input type="checkbox" name="l_nogo" checked; span { "forest reserve" } }
            }
            (rng("ex", "Vertical exaggeration", 3.0, 1.0, 10.0, 0.5, "×"))
            p.small.muted { "Ground relief is the demo tenement's surface; the land beyond it is drawn for context only." }
        },
        under: html! { div.tchart {} },
        scripts: &["/assets/discover3d.js"],
    })
}

// ------------------------------------------------------------------ Data

/// A lab batch and what its controls say.
struct Batch {
    verdict: Verdict,
    reasons: Vec<String>,
    crm: Vec<(String, f64, Verdict)>,
    blanks: Vec<(f64, Verdict)>,
}

pub fn data_json(p: &Project, q: &HashMap<String, String>) -> Value {
    let lim = data::limits(q);
    let mut batches: BTreeMap<String, Batch> = BTreeMap::new();
    fn entry<'a>(batches: &'a mut BTreeMap<String, Batch>, b: &str) -> &'a mut Batch {
        batches.entry(b.to_string()).or_insert_with(|| Batch {
            verdict: Verdict::Pass,
            reasons: Vec::new(),
            crm: Vec::new(),
            blanks: Vec::new(),
        })
    }
    let worse = |a: Verdict, b: Verdict| match (a, b) {
        (Verdict::Fail, _) | (_, Verdict::Fail) => Verdict::Fail,
        (Verdict::Warn, _) | (_, Verdict::Warn) => Verdict::Warn,
        _ => Verdict::Pass,
    };
    if let Some(qc) = data::run_qc(p, &lim) {
        for (std, rows) in &qc.crm {
            for r in rows {
                let b = entry(&mut batches, &r.1);
                b.crm.push((std.clone(), r3(r.5), r.6));
                b.verdict = worse(b.verdict, r.6);
                match r.6 {
                    Verdict::Fail => b.reasons.push(format!(
                        "standard {std} read {:.3} g/t against {:.3} certified ({:+.1} SD): failed",
                        r.2, r.3, r.5
                    )),
                    Verdict::Warn => b.reasons.push(format!(
                        "standard {std} at {:+.1} SD: outside the warning limit",
                        r.5
                    )),
                    Verdict::Pass => {}
                }
            }
            // Drift: four in a row on the same side, beyond 1 SD.
            for w in rows.windows(4) {
                if w.iter().all(|r| r.5 > 1.0) || w.iter().all(|r| r.5 < -1.0) {
                    let side = if w[0].5 > 0.0 { "high" } else { "low" };
                    for r in w {
                        let b = entry(&mut batches, &r.1);
                        let msg = format!("standard {std} reads {side} four times running: the lab may be drifting");
                        if !b.reasons.contains(&msg) {
                            b.reasons.push(msg);
                        }
                        b.verdict = worse(b.verdict, Verdict::Warn);
                    }
                }
            }
        }
        for bl in &qc.blanks {
            let b = entry(&mut batches, &bl.1);
            b.blanks.push((r2(bl.2 / bl.3.max(1e-9)), bl.4));
            b.verdict = worse(b.verdict, bl.4);
            if bl.4 == Verdict::Fail {
                b.reasons.push(format!(
                    "blank {} read {:.3} g/t, {:.0}× the detection limit: samples were contaminated",
                    bl.0,
                    bl.2,
                    bl.2 / bl.3.max(1e-9)
                ));
            }
        }
    }
    // Assays in place, from the assays table and the desurveyed holes.
    let d = p.drilling();
    let hole_at: HashMap<&str, usize> = d
        .holes
        .iter()
        .enumerate()
        .map(|(i, h)| (h.id.as_str(), i))
        .collect();
    let mut assays: Vec<Value> = Vec::new();
    let mut batch_assays: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(t) = p.table("assays") {
        let c = |n: &str| t.col(n);
        if let (Some(ch), Some(cf), Some(ct), Some(ca)) =
            (c("hole_id"), c("from"), c("to"), c("au_ppm"))
        {
            let (cs, cb) = (c("sample_id"), c("batch"));
            for r in &t.rows {
                let Some(&hi) = hole_at.get(r[ch].as_str()) else {
                    continue;
                };
                let (Some(f), Some(to)) = (num(&r[cf]), num(&r[ct])) else {
                    continue;
                };
                let au = num(&r[ca]);
                let h = &d.holes[hi].hole;
                let (a, b) = (h.at(f), h.at(to));
                let batch = cb.map(|k| r[k].clone()).unwrap_or_default();
                *batch_assays.entry(batch.clone()).or_default() += 1;
                let id = cs.map(|k| r[k].clone()).unwrap_or_default();
                assays.push(json!([
                    hi,
                    id,
                    batch,
                    (f * 10.0).round() / 10.0,
                    (to * 10.0).round() / 10.0,
                    [a.x.round(), a.y.round(), (a.z * 10.0).round() / 10.0],
                    [b.x.round(), b.y.round(), (b.z * 10.0).round() / 10.0],
                    au.map(r3)
                ]));
            }
        }
    }
    for b in batch_assays.keys() {
        entry(&mut batches, b);
    }
    let holes: Vec<Value> = d
        .holes
        .iter()
        .map(|h| {
            let steps = (h.depth / 10.0).ceil().max(1.0) as usize;
            let trace: Vec<[f64; 3]> = (0..=steps)
                .map(|s| {
                    let a = h.hole.at(h.depth * s as f64 / steps as f64);
                    [a.x.round(), a.y.round(), a.z.round()]
                })
                .collect();
            json!({ "id": h.id, "trace": trace })
        })
        .collect();
    let batches: Vec<Value> = batches
        .iter()
        .map(|(name, b)| {
            json!({ "name": name, "verdict": b.verdict.label(), "reasons": b.reasons, "assays": batch_assays.get(name).copied().unwrap_or(0),
                    "crm": b.crm.iter().map(|(s, z, v)| json!([s, z, v.label()])).collect::<Vec<_>>(),
                    "blanks": b.blanks.iter().map(|(x, v)| json!([x, v.label()])).collect::<Vec<_>>() })
        })
        .collect();
    json!({
        "holes": holes,
        "assays": assays,
        "batches": batches,
        "limits": { "warn": lim.crm_warn_sd, "fail": lim.crm_fail_sd, "blank": lim.blank_multiple },
    })
}

pub fn data_hero() -> Markup {
    stage(Stage {
        view: "data",
        kicker: html! { "E3 QA/QC · every assay, in lab order" },
        title: "Which numbers can be trusted",
        seg: seg("colour", &[("qa", "Lab check"), ("grade", "Grade")]),
        timeline: true,
        drawer: html! {
            h4 { "Show" }
            div.pills {
                label { input type="checkbox" name="hold"; span { "hold back failed batches" } }
                label { input type="checkbox" name="labels"; span { "hole names" } }
            }
            (rng("ex", "Vertical exaggeration", 1.0, 1.0, 3.0, 0.1, "×"))
            p.small.muted { "A batch fails if a standard reads beyond the failure limit or a blank is contaminated; it warns on a standard beyond the warning limit or four in a row on one side. Limits are set in the Quality tab." }
        },
        under: html! { div.qchart {} },
        scripts: &["/assets/data3d.js"],
    })
}

// ------------------------------------------------------------- Gold plant

pub fn gold_json(p: &Project, q: &HashMap<String, String>) -> Value {
    let s = processing::Settings::for_project(p, q);
    let o = match processing::run(p, &s) {
        Ok(o) => o,
        Err(e) => return json!({ "error": e }),
    };
    let b = o.balance;
    let pp = s.plant;
    let train = Train {
        solids_tph: b.tph,
        solids_share: pp.tail_solids,
        feed_grade: b.leach_feed.grade(),
        ..Train::default()
    };
    let st = cil::steady(&train);
    let steady = match &st {
        Ok(x) => json!({
            "leachable": x.leachable.iter().map(|v| r3(*v)).collect::<Vec<_>>(),
            "locked": r3(x.locked),
            "solution": x.solution.iter().map(|v| (v * 1e4).round() / 1e4).collect::<Vec<_>>(),
            "carbon": x.carbon.iter().map(|v| r2(*v)).collect::<Vec<_>>(),
            "recovery": x.recovery, "solid_loss": x.solid_loss, "soluble_loss": x.soluble_loss,
        }),
        Err(e) => json!({ "error": format!("{e:?}") }),
    };
    json!({
        "tph": b.tph,
        "head": b.feed.grade(),
        "gravity": pp.gravity_recovery,
        "leach_assumed": pp.leach_recovery,
        "recovery_assumed": b.recovery,
        "grind": { "kwh_t": b.grind_kwh_t, "kw": b.grind_kw, "wi": pp.bond_wi, "f80": pp.f80_um, "p80": pp.p80_um },
        "nacn_kg_t": pp.nacn_kg_t,
        "price": s.price, "opex_t": s.opex_t, "payable": s.payable,
        "train": {
            "tanks": train.tanks, "residence_h": train.residence_h, "solids_share": train.solids_share,
            "leachable": train.leachable, "k_leach": train.k_leach, "k_ads": train.k_ads, "k_eq": train.k_eq,
            "carbon_g_l": train.carbon_g_l, "carbon_t_d": train.carbon_t_d, "barren_carbon": train.barren_carbon,
            "solids_density": train.solids_density,
            "tank_m3": train.tank_m3(), "solution_m3h": train.solution_m3h(),
        },
        "steady": steady,
    })
}

pub fn gold_hero() -> Markup {
    stage(Stage {
        view: "gold",
        kicker: html! { "E17 balance and CIL kinetics" (crate::layout::badge("screen")) " · E16 grind" },
        title: "The gold plant, running",
        seg: html! {
            button.ev type="button" data-ev="spike" { "Rich patch" }
            button.ev type="button" data-ev="cn" { "Cyanide pump trips" }
            button.ev type="button" data-ev="carbon" { "Carbon transfer stops" }
        },
        timeline: false,
        drawer: html! {
            div.row style="gap:6px" { button.restart type="button" { "↺ Empty the plant and restart" } }
            (rng("g_speed", "Simulation speed", 6.0, 0.25, 300.0, 0.25, "× ⅙ h a frame"))
            h4 { "Move the plant" }
            (rng("g_tph", "Mill feed", 1.0, 0.5, 1.5, 0.05, "× design"))
            (rng("g_head", "Head grade", 1.0, 0.3, 3.0, 0.05, "× plan"))
            (rng("g_cn", "Cyanide strength (leach rate)", 1.0, 0.0, 2.0, 0.05, "× design"))
            (rng("g_carbon", "Carbon in the tanks", 1.0, 0.1, 2.0, 0.05, "× design"))
            (rng("g_adv", "Carbon advance", 1.0, 0.0, 3.0, 0.05, "× design"))
            p.small.muted { "Events: a rich patch doubles the grade for 12 h; the cyanide pump trip stops leaching for 8 h; the carbon transfer stops for 24 h. Leach and adsorption rates, the carbon loading constant and the leachable share are assumptions until testwork gives them. Plant settings (throughput, grade, gravity, grind) come from the controls further down." }
        },
        under: html! { canvas.trend {} },
        scripts: &["/assets/goldsim.js"],
    })
}
