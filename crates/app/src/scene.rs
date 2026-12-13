//! The 3-D scene behind the Exploration centre: drill holes and their
//! assays, the block model, the kriging ellipsoid and the holes to drill
//! next. The browser draws it (`space.js`); every number is made here.

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::exploration::{planned, planned_path, section_of, where_next, Settings};
use crate::project::{collar_surface, Method, Planned, Project};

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
    // Blocks worth drawing: the estimated ones.
    let mut idx = Vec::new();
    let mut grade = Vec::new();
    let mut pass = Vec::new();
    for n in (0..b.len()).filter(|&n| m.grades[n].is_some()) {
        idx.push(n);
        grade.push(m.grades[n].map(r3));
        pass.push(m.pass.get(n).copied().unwrap_or(0));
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
    let path = |h: &Planned| -> Vec<[f64; 3]> {
        planned_path(h, collar_surface(&collars, h.x, h.y), h.length)
            .iter()
            .map(|&(_, x, y, z)| [r1(x), r1(y), r1(z)])
            .collect()
    };
    let programme: Vec<Value> = p
        .planned()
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
        "section": { "cx": sec.cx, "cy": sec.cy, "sx": sec.strike.0, "sy": sec.strike.1, "offset": s.offset, "width": s.width },
        "blocks": { "idx": idx, "grade": grade, "pass": pass },
        "ellipsoid": {
            "centre": centre,
            "axes": [[a1.0, a1.1, a1.2], [a2.0, a2.1, a2.2], [a3.0, a3.1, a3.2]],
            "ranges": [v.range, v.range * v.minor_ratio, v.range * v.vert_ratio],
            "strike": v.azimuth, "dip": v.dip,
        },
    })
}
