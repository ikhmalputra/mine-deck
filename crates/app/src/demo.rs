//! The demo tenement: invented data with a known answer, so every centre has
//! something to work on before real data is loaded. Every screen that shows it
//! says "demo data".
//!
//! The ground is 4 km by 3 km in local metres. Two north-east shear zones
//! cross it. Shear A holds a gold shoot that outcrops under soil and has been
//! drilled. Shear B holds a weaker, partly covered shoot that has not been
//! drilled: the discovery the deck should point to.

use mine_deck_platform::SplitMix64;

use crate::store::{fmt_cell, Table};

pub const WIDTH: f64 = 4000.0;
pub const HEIGHT: f64 = 3000.0;

/// A shear zone: a surface trace that dips to the south-east.
#[derive(Debug, Clone, Copy)]
pub struct Shear {
    pub name: &'static str,
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub dip_deg: f64,
    /// Centre of the gold shoot along the trace, m from `a`.
    pub shoot_at: f64,
    /// Spread of the shoot along the trace, m.
    pub shoot_sd: f64,
    /// Peak grade at the core, g/t.
    pub peak: f64,
}

impl Shear {
    fn unit(&self) -> (f64, f64) {
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let l = dx.hypot(dy);
        (dx / l, dy / l)
    }

    /// Strike azimuth, degrees from north.
    pub fn strike(&self) -> f64 {
        let (ux, uy) = self.unit();
        ux.atan2(uy).to_degrees().rem_euclid(360.0)
    }

    /// Distance along the trace and horizontal offset to the dip side.
    pub fn frame(&self, x: f64, y: f64) -> (f64, f64) {
        let (ux, uy) = self.unit();
        let (px, py) = (x - self.a.0, y - self.a.1);
        // Dip direction is strike + 90°: (uy, −ux).
        (px * ux + py * uy, px * uy - py * ux)
    }

    /// Distance from the dipping plane, m, for a point `depth` below surface.
    pub fn plane_distance(&self, x: f64, y: f64, depth: f64) -> f64 {
        let (_, h) = self.frame(x, y);
        let t = self.dip_deg.to_radians();
        (h - depth / t.tan()) * t.sin()
    }

    /// Horizontal distance from the surface trace.
    pub fn trace_distance(&self, x: f64, y: f64) -> f64 {
        let (along, h) = self.frame(x, y);
        let len = (self.b.0 - self.a.0).hypot(self.b.1 - self.a.1);
        if along < 0.0 {
            (x - self.a.0).hypot(y - self.a.1)
        } else if along > len {
            (x - self.b.0).hypot(y - self.b.1)
        } else {
            h.abs()
        }
    }

    fn shoot(&self, x: f64, y: f64) -> f64 {
        let (along, _) = self.frame(x, y);
        (-((along - self.shoot_at) / self.shoot_sd).powi(2) / 2.0).exp()
    }
}

pub const SHEAR_A: Shear = Shear {
    name: "Shear A",
    a: (500.0, 250.0),
    b: (3300.0, 2800.0),
    dip_deg: 60.0,
    shoot_at: 1750.0,
    shoot_sd: 330.0,
    peak: 6.0,
};

pub const SHEAR_B: Shear = Shear {
    name: "Shear B",
    a: (1900.0, 150.0),
    b: (3950.0, 2000.0),
    dip_deg: 65.0,
    shoot_at: 900.0,
    shoot_sd: 260.0,
    peak: 4.0,
};

pub fn shears() -> [Shear; 2] {
    [SHEAR_A, SHEAR_B]
}

/// Ground surface elevation, m.
pub fn surface(x: f64, y: f64) -> f64 {
    150.0 + 25.0 * (x / 700.0).sin() + 15.0 * (y / 500.0).cos()
}

/// Rock unit at a point.
pub fn lithology(x: f64, y: f64) -> &'static str {
    if (x - 750.0).hypot(y - 2350.0) < 620.0 {
        "Granite"
    } else if (y - (0.42 * x - 380.0)).abs() < 140.0 && x > 2300.0 {
        "Alluvium"
    } else if y < 0.55 * x - 1250.0 {
        "Volcanics"
    } else {
        "Metasediment"
    }
}

/// How favourable each rock unit is for orogenic gold, 0–1 (geologist's call).
pub fn rock_favourability(unit: &str) -> f64 {
    match unit {
        "Metasediment" => 0.85,
        "Volcanics" => 0.65,
        "Alluvium" => 0.35,
        _ => 0.15,
    }
}

/// Total magnetic intensity, nT (demagnetised along the shears).
/// True depth to fresh rock, m: a rolling weathering front, deeper along
/// the shears where fluids broke the rock down further.
pub fn regolith_depth(x: f64, y: f64) -> f64 {
    let shear = shears()
        .iter()
        .map(|s| s.trace_distance(x, y))
        .fold(f64::INFINITY, f64::min);
    14.0 + 10.0 * (0.5 + 0.5 * (x / 650.0).sin() * (y / 480.0).cos())
        + 6.0 * (-(shear / 250.0).powi(2)).exp()
}

/// Passive seismic stations every 250 m. The ground follows a local law
/// (h = 70 f0^-1.25) that differs from the published one, and every 32nd
/// station has an auger hole to its refusal depth to calibrate against.
fn hvsr() -> Table {
    let mut rng = SplitMix64::new(20_261_208);
    let mut t = Table::new(
        "hvsr",
        "Passive seismic (HVSR) stations: resonance frequency, and depth where a hole proved it",
        &["station", "x", "y", "f0_hz", "depth_m"],
    );
    let mut n = 0;
    for j in 0..12 {
        for i in 0..16 {
            let (x, y) = (125.0 + 250.0 * i as f64, 125.0 + 250.0 * j as f64);
            let h = regolith_depth(x, y);
            let f0 = (h / 70.0).powf(-1.0 / 1.25) * (0.04 * rng.next_normal()).exp();
            let hole = n % 32 == 5;
            let depth = (h * (0.03 * rng.next_normal()).exp()).max(0.5);
            n += 1;
            t.rows.push(vec![
                format!("HV{n:03}"),
                fmt_cell(x),
                fmt_cell(y),
                format!("{f0:.3}"),
                if hole {
                    format!("{depth:.1}")
                } else {
                    String::new()
                },
            ]);
        }
    }
    t
}

pub fn magnetics(x: f64, y: f64) -> f64 {
    let mut m = 42_000.0 + 60.0 * (x / 900.0).sin() * (y / 1100.0).cos();
    if lithology(x, y) == "Granite" {
        m += 140.0;
    }
    for s in shears() {
        m -= 110.0 * (-(s.trace_distance(x, y) / 160.0).powi(2)).exp();
    }
    m
}

/// The forest reserve, closed to work: a polygon in local metres.
pub const NO_GO: [(f64, f64); 5] = [
    (0.0, 1950.0),
    (650.0, 1800.0),
    (1050.0, 2400.0),
    (900.0, 3000.0),
    (0.0, 3000.0),
];

pub fn in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[(i + n - 1) % n];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
    }
    inside
}

/// Cover over Shear B's shoot that mutes its soil signal.
fn cover(x: f64, y: f64) -> f64 {
    if lithology(x, y) == "Alluvium" {
        0.3
    } else {
        1.0
    }
}

/// True gold grade, g/t, at a point `depth` metres below surface (before noise).
pub fn true_grade(x: f64, y: f64, depth: f64) -> f64 {
    let mut g = 0.015;
    for s in shears() {
        let d = s.plane_distance(x, y, depth);
        g += s.peak * (-(d / 5.5).powi(2)).exp() * s.shoot(x, y);
    }
    g
}

fn lognormal(rng: &mut SplitMix64, sigma: f64) -> f64 {
    (sigma * rng.next_normal() - sigma * sigma / 2.0).exp()
}

fn domain(depth: f64) -> &'static str {
    if depth < 25.0 {
        "OX"
    } else if depth < 45.0 {
        "TR"
    } else {
        "FR"
    }
}

/// Every demo table.
pub fn tables() -> Vec<Table> {
    let mut rng = SplitMix64::new(20_261_206);
    let mut collars = Table::new(
        "collars",
        "Drillhole collars: position, planned direction and depth",
        &[
            "hole_id", "x", "y", "z", "azimuth", "dip", "depth", "type", "status",
        ],
    );
    let mut surveys = Table::new(
        "surveys",
        "Downhole surveys: azimuth and dip at depth",
        &["hole_id", "depth", "azimuth", "dip"],
    );
    let mut assays = Table::new(
        "assays",
        "Sample intervals and gold assays (g/t = ppm)",
        &[
            "hole_id",
            "sample_id",
            "from",
            "to",
            "au_ppm",
            "domain",
            "batch",
        ],
    );
    let mut qaqc = Table::new(
        "qaqc",
        "Control samples inserted in each lab batch",
        &[
            "control_id",
            "batch",
            "type",
            "standard",
            "value",
            "certified",
            "sd",
            "detection_limit",
            "original_id",
            "original_value",
        ],
    );
    let mut soil = Table::new(
        "soil",
        "Soil samples on east–west lines (ppb gold, ppm arsenic)",
        &["sample_id", "x", "y", "au_ppb", "as_ppm", "line"],
    );

    // Drilling on Shear A's shoot: sections across strike every 80 m.
    let s = SHEAR_A;
    let strike = s.strike();
    let dip_dir = (strike + 90.0).rem_euclid(360.0);
    let drill_az = (dip_dir + 180.0).rem_euclid(360.0);
    let (ux, uy) = (strike.to_radians().sin(), strike.to_radians().cos());
    let (dx, dy) = (dip_dir.to_radians().sin(), dip_dir.to_radians().cos());
    let mut hole_n = 0;
    let mut sample_n = 0;
    let mut batch_n = 0;
    let mut in_batch = 0;
    let mut control_n = 0;
    let crms = [
        ("GLD-LOW", 0.52, 0.03),
        ("GLD-MED", 1.85, 0.08),
        ("GLD-HIGH", 5.21, 0.20),
    ];
    let mut assays_since_dup = 0;
    for sec in 0..9 {
        let along = s.shoot_at - 4.0 * 80.0 + f64::from(sec) * 80.0;
        for (k, h0) in [45.0, 110.0, 175.0].into_iter().enumerate() {
            if sec % 2 == 1 && k == 2 {
                continue;
            }
            hole_n += 1;
            let hole_id = format!("MDD{hole_n:03}");
            let jitter = 6.0 * rng.next_normal();
            let x = s.a.0 + along * ux + (h0 + jitter) * dx;
            let y = s.a.1 + along * uy + (h0 + jitter) * dy;
            let z = surface(x, y);
            let dip0: f64 = -55.0;
            let t = h0
                / (dip0.abs().to_radians().cos()
                    + dip0.abs().to_radians().sin() / s.dip_deg.to_radians().tan());
            let depth = (t + 45.0 + 10.0 * rng.next_f64()).round();
            collars.push(vec![
                hole_id.clone(),
                format!("{x:.1}"),
                format!("{y:.1}"),
                format!("{z:.1}"),
                format!("{drill_az:.1}"),
                format!("{dip0:.1}"),
                fmt_cell(depth),
                "DD".into(),
                "drilled".into(),
            ]);
            let mut d = 0.0;
            while d <= depth {
                surveys.push(vec![
                    hole_id.clone(),
                    fmt_cell(d),
                    format!("{:.1}", drill_az + 0.025 * d),
                    format!("{:.1}", dip0 + 0.02 * d),
                ]);
                d += 30.0;
            }
            // Assay along the true path of the hole.
            let collar = mine_deck_engines::drillhole::Collar {
                at: mine_deck_engines::drillhole::Xyz { x, y, z },
                azimuth: drill_az,
                dip: dip0,
            };
            let stations: Vec<_> = (0..=(depth as i64 / 30))
                .map(|i| {
                    let d = i as f64 * 30.0;
                    mine_deck_engines::drillhole::Station {
                        depth: d,
                        azimuth: drill_az + 0.025 * d,
                        dip: dip0 + 0.02 * d,
                    }
                })
                .collect();
            let hole = mine_deck_engines::drillhole::Hole::desurvey(collar, &stations);
            let mut from = 0.0;
            while from < depth {
                let to = (from + 1.0f64).min(depth);
                let p = hole.at((from + to) / 2.0);
                let below = surface(p.x, p.y) - p.z;
                let g = true_grade(p.x, p.y, below) * lognormal(&mut rng, 0.55);
                // Oxide zone is leached a little.
                let g = if below < 25.0 { g * 0.8 } else { g };
                sample_n += 1;
                in_batch += 1;
                if in_batch > 60 || batch_n == 0 {
                    batch_n += 1;
                    in_batch = 1;
                }
                let batch = format!("B{batch_n:03}");
                let sample_id = format!("S{sample_n:05}");
                let au = (g * 1000.0).round() / 1000.0;
                let au_cell = if au < 0.005 {
                    "<0.005".to_string()
                } else {
                    fmt_cell(au)
                };
                assays.push(vec![
                    hole_id.clone(),
                    sample_id.clone(),
                    fmt_cell(from),
                    fmt_cell(to),
                    au_cell,
                    domain(below).into(),
                    batch.clone(),
                ]);
                // Controls: a standard every 25, a blank every 40, a duplicate every 30.
                if sample_n % 25 == 0 {
                    control_n += 1;
                    let (name, cert, sd) = crms[(sample_n / 25) % 3];
                    // Batches 38–41 read high: a lab drift to find.
                    let drift = if (38..=41).contains(&batch_n) {
                        1.6 * sd
                    } else {
                        0.0
                    };
                    let mut v = cert + drift + sd * 0.9 * rng.next_normal();
                    if batch_n == 17 && name == "GLD-HIGH" {
                        v = cert - 4.2 * sd; // a failed standard
                    }
                    qaqc.push(vec![
                        format!("C{control_n:04}"),
                        batch.clone(),
                        "CRM".into(),
                        name.into(),
                        format!("{v:.3}"),
                        fmt_cell(cert),
                        fmt_cell(sd),
                        String::new(),
                        String::new(),
                        String::new(),
                    ]);
                }
                if sample_n % 40 == 0 {
                    control_n += 1;
                    let contaminated = batch_n == 23 || batch_n == 52;
                    let v = if contaminated {
                        0.06 + 0.03 * rng.next_f64()
                    } else {
                        0.0025 + 0.004 * rng.next_f64()
                    };
                    qaqc.push(vec![
                        format!("C{control_n:04}"),
                        batch.clone(),
                        "BLANK".into(),
                        "BLK-QTZ".into(),
                        format!("{v:.4}"),
                        String::new(),
                        String::new(),
                        "0.005".into(),
                        String::new(),
                        String::new(),
                    ]);
                }
                assays_since_dup += 1;
                if assays_since_dup >= 30 && au > 0.05 {
                    assays_since_dup = 0;
                    control_n += 1;
                    let v = au * lognormal(&mut rng, 0.18);
                    qaqc.push(vec![
                        format!("C{control_n:04}"),
                        batch.clone(),
                        "DUP".into(),
                        "field duplicate".into(),
                        format!("{v:.3}"),
                        String::new(),
                        String::new(),
                        String::new(),
                        sample_id.clone(),
                        fmt_cell(au),
                    ]);
                }
                from = to;
            }
        }
    }

    // Soil lines every 150 m; sparser over the alluvium in the south-east.
    let mut n = 0;
    let mut line_y = 75.0;
    let mut line_no = 0;
    while line_y < HEIGHT {
        line_no += 1;
        let mut x = 25.0;
        while x < WIDTH {
            let skip_cover = lithology(x, line_y) == "Alluvium" && line_no % 3 != 0;
            let skip_reserve = in_polygon(&NO_GO, x, line_y);
            let skip_south_east = x > 2900.0 && line_y < 1300.0 && line_no % 2 == 0;
            if !(skip_cover || skip_reserve || skip_south_east) {
                n += 1;
                let mut au = 2.0;
                let mut ars = 8.0;
                for sh in shears() {
                    let d = sh.trace_distance(x, line_y);
                    let shoot = sh.shoot(x, line_y);
                    au += 25.0 * sh.peak * (-(d / 70.0).powi(2)).exp() * shoot * cover(x, line_y);
                    ars += 90.0 * (-(d / 140.0).powi(2)).exp() * (0.4 + shoot) * cover(x, line_y);
                }
                let au = au * lognormal(&mut rng, 0.5);
                let ars = ars * lognormal(&mut rng, 0.35);
                soil.push(vec![
                    format!("SL{n:05}"),
                    fmt_cell(x),
                    fmt_cell(line_y),
                    format!("{au:.1}"),
                    format!("{ars:.1}"),
                    format!("L{line_no:02}"),
                ]);
            }
            x += 50.0;
        }
        line_y += 150.0;
    }

    let mut all = vec![collars, surveys, assays, qaqc, soil, ree_auger(), hvsr()];
    all.extend(operations());
    all
}

/// Three months of mining on Shear A's shoot: the month-end surveys, the
/// operator's returns and the disturbed ground. Planted for the deck to catch:
/// October reports 20% fewer tonnes than left the pit, and the mill gets 12%
/// less grade than grade control found.
fn operations() -> Vec<Table> {
    let mut rng = SplitMix64::new(20_261_207);
    let mut survey = Table::new(
        "pit_survey",
        "Pit surveys on a 10 m grid; each label is the month it closes",
        &["survey", "x", "y", "z"],
    );
    let mut returns = Table::new(
        "monthly_returns",
        "The operator's monthly return: tonnes and g/t; model_t and model_g if they have a model",
        &[
            "month",
            "moved_t",
            "model_t",
            "model_g",
            "gc_t",
            "gc_g",
            "to_stock_t",
            "to_stock_g",
            "from_stock_t",
            "from_stock_g",
            "mill_t",
            "mill_g",
        ],
    );
    let s = SHEAR_A;
    // Pit depth below ground: a trench along the shoot with 45° walls.
    let dig = |x: f64, y: f64, floor: f64| {
        let (along, across) = s.frame(x, y);
        floor
            .min(100.0 - (along - s.shoot_at).abs())
            .min(45.0 - (across - 8.0).abs())
            .max(0.0)
    };
    let months = [
        ("2026-08", 4.0),
        ("2026-09", 10.0),
        ("2026-10", 16.0),
        ("2026-11", 22.0),
    ];
    let points: Vec<(f64, f64)> = (0..26 * 24)
        .map(|n| {
            (
                1660.0 + 10.0 * f64::from(n % 26),
                1310.0 + 10.0 * f64::from(n / 26),
            )
        })
        .collect();
    for (k, &(label, floor)) in months.iter().enumerate() {
        for &(x, y) in &points {
            let z = surface(x, y) - dig(x, y, floor) + 0.04 * rng.next_normal();
            survey.push(vec![
                label.into(),
                fmt_cell(x),
                fmt_cell(y),
                format!("{z:.2}"),
            ]);
        }
        if k == 0 {
            continue;
        }
        // The month's ground, metre by metre, at its true grade.
        let (mut moved, mut ore, mut metal) = (0.0, 0.0, 0.0);
        for &(x, y) in &points {
            // 100 m² per point, split into 2 m squares for the pit walls.
            for i in 0..25 {
                let px = x - 4.0 + 2.0 * f64::from(i % 5);
                let py = y - 4.0 + 2.0 * f64::from(i / 5);
                let (mut d, to) = (dig(px, py, months[k - 1].1), dig(px, py, floor));
                while d < to {
                    let h = (to - d).min(1.0);
                    let t = 4.0 * h * 2.6;
                    let g = true_grade(px, py, d + h / 2.0);
                    moved += t;
                    if g >= 0.5 {
                        ore += t;
                        metal += t * g;
                    }
                    d += h;
                }
            }
        }
        let noise = |rng: &mut SplitMix64, sd: f64| 1.0 + sd * rng.next_normal();
        let gc_t = ore * noise(&mut rng, 0.01);
        let gc_g = metal / ore * noise(&mut rng, 0.02);
        let stock_t = 0.1 * gc_t;
        let reclaim_t = 0.05 * gc_t;
        let (stock_g, reclaim_g) = (0.8 * gc_g, 0.8 * gc_g);
        let delivered_t = gc_t - stock_t + reclaim_t;
        let delivered_g = (gc_t * gc_g - stock_t * stock_g + reclaim_t * reclaim_g) / delivered_t;
        let reported = if label == "2026-10" { 0.8 } else { 1.0 };
        returns.push(vec![
            label.into(),
            format!("{:.0}", moved * reported * noise(&mut rng, 0.01)),
            String::new(),
            String::new(),
            format!("{gc_t:.0}"),
            format!("{gc_g:.2}"),
            format!("{stock_t:.0}"),
            format!("{stock_g:.2}"),
            format!("{reclaim_t:.0}"),
            format!("{reclaim_g:.2}"),
            format!("{:.0}", delivered_t * noise(&mut rng, 0.01)),
            format!("{:.2}", delivered_g * 0.88 * noise(&mut rng, 0.01)),
        ]);
    }
    let mut ground = Table::new(
        "disturbance",
        "Disturbed ground by tenement; a blank rate takes the Western Australian one",
        &["tenement", "item", "wa_category", "hectares", "rate_usd_ha"],
    );
    for (item, category, hectares) in [
        ("Open pit above water table", "C", "18"),
        ("Waste dump, class 1", "A", "40"),
        ("Tailings facility, class 1", "A", "35"),
        ("Plant site", "B", "8"),
        ("Roads and camp", "C", "16"),
    ] {
        ground.push(vec![
            "ML-DEMO".into(),
            item.into(),
            category.into(),
            hectares.into(),
            String::new(),
        ]);
    }
    let mut plan = Table::new(
        "closure_plan",
        "Monitoring, indirect costs and security held, by tenement",
        &[
            "tenement",
            "monitoring_years",
            "monitoring_usd_year",
            "indirect_pct",
            "assurance_usd",
            "aud_usd",
        ],
    );
    plan.push(
        ["ML-DEMO", "10", "120000", "30", "2000000", "0.65"]
            .map(String::from)
            .to_vec(),
    );
    vec![returns, survey, ground, plan]
}

/// Columns of each rare earth (as oxide, ppm) in the auger table.
pub fn ree_columns() -> Vec<String> {
    mine_deck_engines::ree::ELEMENTS
        .iter()
        .map(|e| format!("{e}_ppm"))
        .collect()
}

/// A weathered-granite clay blanket in the north-west of the tenement,
/// augered on a 100 m grid to the base of the clay. TREO peaks in the
/// completely weathered zone; heavy rare earths and the leachable share rise
/// with depth toward it, then fall into saprock. Invented, like the rest.
fn ree_auger() -> Table {
    let mut rng = SplitMix64::new(20_261_207);
    let mut cols: Vec<String> = ["hole_id", "x", "y", "from", "to"]
        .iter()
        .map(|c| c.to_string())
        .collect();
    cols.extend(ree_columns());
    cols.push("leach_pct".into());
    cols.push("th_ppm".into());
    let refs: Vec<&str> = cols.iter().map(String::as_str).collect();
    let mut t = Table::new(
        "ree_auger",
        "Clay auger samples: rare earths as oxide (ppm), ammonium-sulfate leachable share, thorium",
        &refs,
    );
    let base = mine_deck_engines::ree::DEFAULT_DIST;
    let heavy = |k: usize| k >= 6; // Gd onward, and Y (index 14)
    let mut n = 0;
    let mut y: f64 = 1900.0;
    while y <= 2700.0 {
        let mut x: f64 = 300.0;
        while x <= 1300.0 {
            n += 1;
            let id = format!("AG{n:03}");
            // A smooth richness field with a north-east-trending high.
            let rich = 0.55
                + 0.45 * (-(((x - 850.0) * 0.7 + (y - 2300.0) * 0.7) / 260.0).powi(2)).exp()
                + 0.12 * ((x / 230.0).sin() * (y / 310.0).cos());
            let thick = (8.0 + 7.0 * rich + 2.5 * rng.next_normal())
                .clamp(4.0, 20.0)
                .round();
            let peak_depth = 0.6 * thick;
            let mut d = 0.0;
            while d < thick {
                let mid = d + 0.5;
                let f = mid / thick;
                let shape = (-((mid - peak_depth) / (0.35 * thick)).powi(2)).exp();
                let treo = (220.0 + 1500.0 * rich * shape) * lognormal(&mut rng, 0.25);
                let mut row = vec![
                    id.clone(),
                    fmt_cell(x),
                    fmt_cell(y),
                    fmt_cell(d),
                    fmt_cell(d + 1.0),
                ];
                let w: Vec<f64> = (0..15)
                    .map(|k| {
                        base[k]
                            * if heavy(k) {
                                0.7 + 0.8 * f
                            } else {
                                1.2 - 0.4 * f
                            }
                    })
                    .collect();
                let sw: f64 = w.iter().sum();
                for wk in &w {
                    row.push(format!("{:.1}", treo * wk / sw));
                }
                let leach = (0.25 + 0.45 * shape + 0.05 * rng.next_normal()).clamp(0.05, 0.9);
                row.push(format!("{:.1}", leach * 100.0));
                row.push(format!(
                    "{:.1}",
                    (32.0 - 12.0 * f) * lognormal(&mut rng, 0.2)
                ));
                t.push(row);
                d += 1.0;
            }
            x += 100.0;
        }
        y += 100.0;
    }
    t
}
