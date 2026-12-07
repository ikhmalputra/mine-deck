//! The 3-D scene behind the Exploration centre: drill holes and their
//! assays, the block model, the kriging ellipsoid, the drilling campaign in
//! order, a pit dug year by year (E14/E15) and the holes to drill next. The
//! browser draws it (`space.js`); every number and its words are made here.

use std::collections::HashMap;

use mine_deck_engines::gold_plant::GRAMS_PER_TROY_OZ;
use mine_deck_engines::pit::{self, PitInputs};
use serde_json::{json, Value};

use crate::exploration::{about, planned, planned_path, section_of, where_next, Settings};
use crate::project::{collar_surface, Method, Planned, Project, IDW};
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
    let s = Settings::from(q);
    let sec = section_of(p, &d.holes);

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

    // Gold above the cut-off that each hole is the first to reach. A block
    // that no sample reaches by distance counts with the last hole.
    let mut adds = vec![0.0; d.holes.len()];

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
        let first = m.grades[n].and_then(|_| {
            let (x, y, z) = b.centre(n);
            first_stage(x, y, z)
        });
        stage.push(first);
        if let Some(g) = m.grades[n].filter(|g| *g >= s.cutoff) {
            let at = first.unwrap_or(adds.len().saturating_sub(1));
            if let Some(a) = adds.get_mut(at) {
                *a += b.volume() * s.density * g / GRAMS_PER_TROY_OZ;
            }
        }
    }
    // Said as a share: a second ounce figure would rival the headline's.
    let all: f64 = adds.iter().sum::<f64>().max(f64::MIN_POSITIVE);
    let mut reached = 0.0;
    let mut drilled =
        vec![json!({ "oz": 0.0, "say": "Before drilling, nothing is known below the ground." })];
    for (k, (h, a)) in d.holes.iter().zip(&adds).enumerate() {
        reached += a;
        drilled.push(json!({ "oz": reached, "say": format!("Hole {} of {} ({}): the samples now reach {:.0}% of the gold in the model above {:.1} g/t.", k + 1, adds.len(), h.id, reached / all * 100.0, s.cutoff) }));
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
    let money = |c: f64| {
        format!(
            "{}US${}m",
            if c < 0.0 { "−" } else { "" },
            about(c.abs() / 1e6)
        )
    };
    let (mut poured, mut cash) = (0.0, 0.0);
    let years: Vec<Value> = design
        .years
        .iter()
        .enumerate()
        .map(|(i, y)| {
            poured += y.ounces;
            cash += y.cash;
            let say = format!("End of year {} of {}: the pit is {:.0} m deep, about {} ounces poured so far, {} cash before capital and tax.", i + 1, design.years.len(), y.depth, about(poured), money(cash));
            json!({ "moved": y.moved, "ore": y.ore, "grade": r3(y.grade), "oz": y.ounces, "cash": y.cash.round(), "depth": r1(y.depth), "total_oz": poured, "say": say })
        })
        .collect();
    let mining = if years.is_empty() {
        "At these prices and costs no pit pays.".to_string()
    } else {
        format!(
            "Press play to dig the pit: {} years at US${:.0} an ounce, about {} ounces poured.",
            years.len(),
            inp.price,
            about(poured)
        )
    };
    let path = |h: &Planned| -> Vec<[f64; 3]> {
        planned_path(h, collar_surface(&collars, h.x, h.y), h.length)
            .iter()
            .map(|&(_, x, y, z)| [r1(x), r1(y), r1(z)])
            .collect()
    };
    let programme: Vec<Value> = p
        .planned
        .iter()
        .map(|h| json!({ "id": h.id, "path": path(h) }))
        .collect();
    let plan = planned(&s, &d.holes, &sec);
    // Kriging variance drives the spots, whichever method draws the blocks.
    let next: Vec<Value> = where_next(&p.model(), s.cutoff, s.density, 5)
        .iter()
        .map(|n| json!({ "x": n.x, "y": n.y, "z": r1(collar_surface(&collars, n.x, n.y)), "p": r3(n.p), "gold_at_stake_g": n.score.round() }))
        .collect();
    json!({
        "method": m.method.label(),
        "grid": { "x0": b.x0, "y0": b.y0, "z0": b.z0, "dx": b.dx, "dy": b.dy, "dz": b.dz, "nx": b.nx, "ny": b.ny, "nz": b.nz },
        "cutoff": s.cutoff,
        "ground": ground.iter().map(|z| r1(*z)).collect::<Vec<_>>(),
        "holes": holes,
        "planned": programme,
        "plan": { "id": plan.id, "path": path(&plan) },
        "next": next,
        "drilled": drilled,
        "section": { "cx": sec.cx, "cy": sec.cy, "sx": sec.strike.0, "sy": sec.strike.1, "offset": s.offset, "width": s.width },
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
            "say": mining,
        },
    })
}
