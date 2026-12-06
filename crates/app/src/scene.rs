//! The 3-D and 4-D scene behind the Exploration centre: drill holes and
//! their assays, the block model, the kriging ellipsoid, the drilling
//! campaign in order, and a pit dug year by year (E14/E15). The browser
//! draws it with WebGL (`scene3d.js`); everything numeric is decided here.

use std::collections::HashMap;

use maud::{html, Markup};
use mine_deck_engines::pit::{self, PitInputs};
use serde_json::{json, Value};

use crate::project::{collar_surface, Method, Project, IDW};
use crate::store::num;

/// Pit inputs from the query, with the deck's defaults.
pub fn pit_inputs(q: &HashMap<String, String>) -> PitInputs {
    let g = |k: &str, d: f64| q.get(k).and_then(|v| num(v)).unwrap_or(d);
    let d = PitInputs::default();
    PitInputs {
        price: g("price", d.price).max(100.0),
        recovery: g("prec", d.recovery * 100.0).clamp(1.0, 100.0) / 100.0,
        mine_cost: g("mcost", d.mine_cost).max(0.1),
        process_cost: g("pcost", d.process_cost).max(0.1),
        slope: g("slope", d.slope).clamp(20.0, 70.0),
        density: g("density", d.density).max(0.5),
        mining_rate: g("rate", d.mining_rate / 1e6).max(0.1) * 1e6,
    }
}

/// Revenue factors of the nested shells.
pub const SHELLS: [f64; 6] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

fn r1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// The whole scene as JSON.
pub fn exploration(p: &Project, q: &HashMap<String, String>) -> Value {
    let d = p.drilling();
    let m = p.model_with(Method::from_query(q.get("est")));
    let b = m.blocks;
    let inp = pit_inputs(q);

    // Holes in table order, which is taken as the order they were drilled.
    let holes: Vec<Value> = d
        .holes
        .iter()
        .enumerate()
        .map(|(order, h)| {
            let steps = (h.depth / 5.0).ceil().max(1.0) as usize;
            let trace: Vec<[f64; 3]> = (0..=steps)
                .map(|s| {
                    let a = h.hole.at(h.depth * s as f64 / steps as f64);
                    [r1(a.x), r1(a.y), r1(a.z)]
                })
                .collect();
            let assays: Vec<[f64; 7]> = h
                .intervals
                .iter()
                .map(|iv| {
                    let (a, c) = (h.hole.at(iv.from), h.hole.at(iv.to));
                    [
                        r1(a.x),
                        r1(a.y),
                        r1(a.z),
                        r1(c.x),
                        r1(c.y),
                        r1(c.z),
                        r3(iv.grade),
                    ]
                })
                .collect();
            json!({ "id": h.id, "order": order, "trace": trace, "assays": assays })
        })
        .collect();

    // Ground: collar surface at each column centre; blocks above it are air.
    let collars: Vec<_> = d.holes.iter().map(|h| h.collar).collect();
    let mut ground = vec![0.0; b.nx * b.ny];
    for j in 0..b.ny {
        for i in 0..b.nx {
            let (x, y, _) = b.centre(b.index(i, j, 0));
            ground[j * b.nx + i] = collar_surface(&collars, x, y);
        }
    }
    let air: Vec<bool> = (0..b.len())
        .map(|n| {
            let (i, j, _) = b.ijk(n);
            b.centre(n).2 > ground[j * b.nx + i]
        })
        .collect();
    let design = pit::design(&b, &m.grades, &air, &inp, &SHELLS);

    // The stage of the campaign at which each estimated block first has a
    // sample within the inverse-distance radius.
    let mids: Vec<(usize, f64, f64, f64)> = d
        .holes
        .iter()
        .enumerate()
        .flat_map(|(o, h)| {
            h.intervals.iter().map(move |iv| {
                let c = h.hole.at(0.5 * (iv.from + iv.to));
                (o, c.x, c.y, c.z)
            })
        })
        .collect();
    let first_stage = |x: f64, y: f64, z: f64| -> Option<usize> {
        mids.iter()
            .filter(|(_, px, py, pz)| {
                ((px - x).powi(2) + (py - y).powi(2) + ((pz - z) * IDW.z_scale).powi(2)).sqrt()
                    <= IDW.radius
            })
            .map(|(o, ..)| *o)
            .min()
    };

    // Blocks worth drawing: estimated, or dug by the pit.
    let mut idx = Vec::new();
    let mut grade = Vec::new();
    let mut year = Vec::new();
    let mut shell = Vec::new();
    let mut stage = Vec::new();
    let mut pass = Vec::new();
    let mut ore = Vec::new();
    for n in 0..b.len() {
        if m.grades[n].is_none() && design.year[n].is_none() {
            continue;
        }
        idx.push(n);
        grade.push(m.grades[n].map(r3));
        year.push(design.year[n]);
        shell.push(design.shell[n]);
        pass.push(m.pass.get(n).copied().unwrap_or(0));
        ore.push(design.ore[n]);
        stage.push(m.grades[n].and_then(|_| {
            let (x, y, z) = b.centre(n);
            first_stage(x, y, z)
        }));
    }

    let v = m.variogram;
    let (a1, a2, a3) = v.axes();
    let centre = {
        let n = m.composites.len().max(1) as f64;
        let s = m
            .composites
            .iter()
            .fold((0.0, 0.0, 0.0), |a, c| (a.0 + c.x, a.1 + c.y, a.2 + c.z));
        [s.0 / n, s.1 / n, s.2 / n]
    };
    let years: Vec<Value> = design
        .years
        .iter()
        .map(|y| {
            json!({ "moved": y.moved, "ore": y.ore, "grade": r3(y.grade), "oz": y.ounces.round(), "cash": y.cash.round(), "depth": r1(y.depth) })
        })
        .collect();
    let planned: Vec<Value> = p
        .planned
        .iter()
        .map(|h| json!({ "id": h.id, "x": h.x, "y": h.y, "az": h.azimuth, "dip": h.dip, "len": h.length }))
        .collect();
    json!({
        "method": m.method.label(),
        "grid": { "x0": b.x0, "y0": b.y0, "z0": b.z0, "dx": b.dx, "dy": b.dy, "dz": b.dz, "nx": b.nx, "ny": b.ny, "nz": b.nz },
        "density": inp.density,
        "ground": ground.iter().map(|z| r1(*z)).collect::<Vec<_>>(),
        "holes": holes,
        "planned": planned,
        "blocks": { "idx": idx, "grade": grade, "year": year, "shell": shell, "stage": stage, "pass": pass, "ore": ore },
        "ellipsoid": {
            "centre": centre,
            "axes": [[a1.0, a1.1, a1.2], [a2.0, a2.1, a2.2], [a3.0, a3.1, a3.2]],
            "ranges": [v.range, v.range * v.minor_ratio, v.range * v.vert_ratio],
            "strike": v.azimuth, "dip": v.dip,
        },
        "pit": {
            "inputs": { "price": inp.price, "recovery": inp.recovery, "mine_cost": inp.mine_cost, "process_cost": inp.process_cost, "slope": inp.slope, "rate": inp.mining_rate },
            "cutoff": r3(inp.marginal_cutoff()),
            "shells": SHELLS,
            "years": years,
        },
    })
}

fn rng(name: &str, label: &str, v: f64, min: f64, max: f64, step: f64, unit: &str) -> Markup {
    html! {
        label.c3 { span { (label) } input type="range" name=(name) min=(min) max=(max) step=(step) value=(v); output { (v) } i { (unit) } }
    }
}

/// The 3-D / 4-D scene: canvas, controls and the running story.
pub fn explore_hero(q: &HashMap<String, String>) -> Markup {
    let i = pit_inputs(q);
    html! {
        section.scene data-scene="explore" {
            div.view {
                canvas {}
                div.hud {}
                div.tip style="display:none" {}
                div.keys { "drag to turn · right-drag or shift-drag to move · wheel to zoom · click a block" }
            }
            div.ctl3d {
                div.modes {
                    label { input type="radio" name="mode" value="drill" checked; span { "Drilling, hole by hole" } }
                    label { input type="radio" name="mode" value="mine"; span { "Mining, year by year" } }
                }
                div.time {
                    button.play type="button" { "▶ Play" }
                    label.c3 { span { "Step" } input type="range" name="t" min="0" max="23" step="1" value="23"; output { "23" } }
                }
                div.tchart {}
                p.story {}
                details open {
                    summary { "What to show" }
                    (rng("cut", "Grade cut-off", 0.5, 0.0, 5.0, 0.05, "g/t"))
                    div.layers {
                        label { input type="checkbox" name="l_blocks" checked; " blocks" }
                        label { input type="checkbox" name="l_holes" checked; " holes" }
                        label { input type="checkbox" name="l_ground" checked; " ground and pit" }
                        label { input type="checkbox" name="l_ellipsoid"; " search ellipsoid" }
                        label { input type="checkbox" name="l_section"; " slice across strike" }
                    }
                    (rng("secpos", "Slice position", 0.0, -800.0, 800.0, 10.0, "m"))
                    (rng("secw", "Slice width", 40.0, 10.0, 200.0, 5.0, "m"))
                    (rng("ex", "Vertical exaggeration", 1.0, 1.0, 3.0, 0.1, "×"))
                }
                details {
                    summary { "Pit and money (redesigns the pit)" }
                    (rng("price", "Gold price", i.price, 1500.0, 5000.0, 50.0, "US$/oz"))
                    (rng("pcost", "Processing cost", i.process_cost, 5.0, 60.0, 0.5, "US$/t ore"))
                    (rng("mcost", "Mining cost", i.mine_cost, 1.0, 10.0, 0.1, "US$/t"))
                    (rng("prec", "Recovery", i.recovery * 100.0, 50.0, 98.0, 1.0, "%"))
                    (rng("slope", "Pit slope", i.slope, 30.0, 60.0, 1.0, "°"))
                    (rng("rate", "Material moved", i.mining_rate / 1e6, 1.0, 20.0, 0.5, "Mt/y"))
                    p.small.muted { "E14 nested pit shells by floating cone at 50–100% of the price, mined shell by shell and bench by bench (E15). A screening pit: it can miss ore that only pays when two cones are taken together." }
                }
            }
        }
        script src="/assets/scene3d.js" defer {}
    }
}
