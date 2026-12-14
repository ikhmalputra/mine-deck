//! The sample district on screen: the gold data a company would collect on an
//! E45 district, collected by the deck's own rules. The soil, magnetics and
//! passive-seismic surveys cover the licence; the holes go where the Discovery
//! page puts its first target; the auger holes cover the granite. Every rule
//! is frozen in `fixtures/district/preregistration.json` (gold) and
//! `preregistration_ree.json` (clay), and the scores over 200 districts are in
//! `result.json` and `result_ree.json` beside them.

use std::collections::HashMap;
use std::sync::OnceLock;

use maud::{html, Markup};
use mine_deck_engines::district::{District, Shear};
use mine_deck_engines::drillhole::{Collar, Hole, Station, Xyz};
use mine_deck_platform::SplitMix64;
use serde_json::Value;

use crate::layout::badge;
use crate::project::Project;
use crate::store::{fmt_cell, Table};

pub const PREREGISTRATION: &str = include_str!("../fixtures/district/preregistration.json");
pub const FROZEN_HASH: &str = "79e93eb3b843c582";
pub const RESULT: &str = include_str!("../fixtures/district/result.json");
pub const PREREGISTRATION_REE: &str = include_str!("../fixtures/district/preregistration_ree.json");
pub const FROZEN_HASH_REE: &str = "aaaf3cd1500b35b8";
pub const RESULT_REE: &str = include_str!("../fixtures/district/result_ree.json");

/// The district the sample button opens: the lowest seed whose gold first
/// target is a hit and where the deck finds clay the truth holds (the clay
/// pre-registration's `sample_on_screen`).
pub const SEED: u64 = 2;

/// The tables the district answers; the sample's other tables are invented.
pub const TABLES: [&str; 10] = [
    "soil",
    "geophysics",
    "hvsr",
    "collars",
    "surveys",
    "assays",
    "qaqc",
    "ree_auger",
    "stream",
    "dem",
];

/// A measurement stream for one kind of request, so one survey's noise does
/// not move with another's.
pub(crate) fn stream(d: &District, kind: u64) -> SplitMix64 {
    SplitMix64::new(d.seed.wrapping_mul(1_000_003) ^ kind)
}

/// The assays' domain code of each ore type.
pub const ORE_TYPES: [&str; 3] = ["OX", "TR", "FR"];

/// J6.5: one core piece in `every` assay intervals weighed in air and in
/// water: its ore type's true density plus a piece-to-piece spread.
pub(crate) fn density(d: &District, assays: &Table, every: usize) -> Table {
    let mut r = stream(d, 20);
    let mut t = Table::new(
        "density",
        "Dry bulk density of core pieces, weighed in air and in water (t/m³)",
        &["hole_id", "from", "to", "density"],
    );
    let (Some(h), Some(f), Some(to), Some(dm)) = (
        assays.col("hole_id"),
        assays.col("from"),
        assays.col("to"),
        assays.col("domain"),
    ) else {
        return t;
    };
    for row in assays.rows.iter().step_by(every.max(1)) {
        let Some(k) = ORE_TYPES.iter().position(|c| *c == row[dm]) else {
            continue;
        };
        let v = d.density[k] + crate::project::PIECE_SD * r.next_normal();
        t.push(vec![
            row[h].clone(),
            row[f].clone(),
            row[to].clone(),
            format!("{v:.2}"),
        ]);
    }
    t
}

/// Soil lines every 150 m, stations every 50 m, none in the reserve.
pub(crate) fn soil(d: &District) -> Table {
    let mut r = stream(d, 1);
    let mut t = Table::new(
        "soil",
        "Soil samples on east–west lines (ppb gold, ppm arsenic, the rock under each)",
        &[
            "sample_id",
            "x",
            "y",
            "au_ppb",
            "as_ppm",
            "line",
            "lithology",
        ],
    );
    let (mut n, mut line) = (0, 0);
    let mut y = 75.0;
    while y < mine_deck_engines::district::HEIGHT {
        line += 1;
        let mut x = 25.0;
        while x < mine_deck_engines::district::WIDTH {
            if !d.in_reserve(x, y) {
                n += 1;
                let (au, ars) = d.soil(x, y, &mut r);
                t.push(vec![
                    format!("SL{n:05}"),
                    fmt_cell(x),
                    fmt_cell(y),
                    format!("{au:.1}"),
                    format!("{ars:.1}"),
                    format!("L{line:02}"),
                    d.lithology(x, y).to_string(),
                ]);
            }
            x += 50.0;
        }
        y += 150.0;
    }
    t
}

/// Ground magnetics on a 100 m grid, outside the reserve.
fn magnetics(d: &District) -> Table {
    let mut r = stream(d, 2);
    let mut t = Table::new(
        "geophysics",
        "Ground magnetic survey on a 100 m grid (total magnetic intensity, nT)",
        &["x", "y", "kind", "value"],
    );
    for j in 0..30 {
        for i in 0..40 {
            let (x, y) = (50.0 + 100.0 * f64::from(i), 50.0 + 100.0 * f64::from(j));
            if !d.in_reserve(x, y) {
                t.push(vec![
                    fmt_cell(x),
                    fmt_cell(y),
                    "mag".into(),
                    format!("{:.1}", d.mag_reading(x, y, &mut r)),
                ]);
            }
        }
    }
    t
}

/// Passive-seismic stations every 250 m; every 32nd has an auger depth.
fn hvsr(d: &District) -> Table {
    let mut r = stream(d, 3);
    let mut t = Table::new(
        "hvsr",
        "Passive seismic (HVSR) stations: resonance frequency, and depth where a hole proved it",
        &["station", "x", "y", "f0_hz", "depth_m"],
    );
    let mut n = 0;
    for j in 0..12 {
        for i in 0..16 {
            let (x, y) = (125.0 + 250.0 * f64::from(i), 125.0 + 250.0 * f64::from(j));
            let (f0, depth) = d.hvsr(x, y, &mut r);
            let hole = n % 32 == 5;
            n += 1;
            t.push(vec![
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

/// The truth grid for stream catchments, m (the H11 pre-registration).
const TRUE_CELL: f64 = 25.0;
/// The deck's DEM spacing, m.
pub const DEM_CELL: f64 = 30.0;

/// Heights at the centres of a `cell` grid over the licence, row 0 at the
/// north edge, and the grid's width in cells.
fn heights(d: &District, cell: f64) -> (usize, Vec<f64>) {
    let (nx, ny) = (
        (mine_deck_engines::district::WIDTH / cell) as usize,
        (mine_deck_engines::district::HEIGHT / cell) as usize,
    );
    let z = (0..nx * ny)
        .map(|k| {
            let (x, y) = centre(cell, k % nx, k / nx);
            d.surface(x, y)
        })
        .collect();
    (nx, z)
}

/// The centre of grid cell (column, row), row 0 at the north edge.
fn centre(cell: f64, c: usize, r: usize) -> (f64, f64) {
    (
        (c as f64 + 0.5) * cell,
        mine_deck_engines::district::HEIGHT - (r as f64 + 0.5) * cell,
    )
}

/// Where the crew takes stream sediments: just above every channel's mouth,
/// then up each trunk every 400 m; outside the reserve, 300 m apart, at most 20.
pub fn stream_sites(d: &District) -> Vec<(f64, f64)> {
    let mut sites: Vec<(f64, f64)> = Vec::new();
    let above_mouths = d.channels.iter().filter_map(|c| c.pts.get(1));
    let up_trunks = d
        .channels
        .iter()
        .filter(|c| c.trunk())
        .flat_map(|c| c.pts.iter().skip(5).step_by(4));
    for &(x, y) in above_mouths.chain(up_trunks) {
        if sites.len() < 20
            && !d.in_reserve(x, y)
            && sites.iter().all(|q| (q.0 - x).hypot(q.1 - y) >= 300.0)
        {
            sites.push((x, y));
        }
    }
    sites
}

/// Stream sediments: background plus the soil gold of the whole catchment,
/// mixed in proportion to area (Hawkes 1976), with lab noise.
pub(crate) fn stream_sediment(d: &District) -> Table {
    use mine_deck_engines::catchment::{accumulation, d8, fill, snap, weighted};
    use mine_deck_engines::district::lognormal;
    let (nx, z) = heights(d, TRUE_CELL);
    let down = d8(nx, &fill(nx, &z));
    let acc = accumulation(&down);
    let gold: Vec<f64> = (0..z.len())
        .map(|k| {
            let (x, y) = centre(TRUE_CELL, k % nx, k / nx);
            d.soil_gold(x, y)
        })
        .collect();
    let up = weighted(&down, &gold);
    let mut r = stream(d, 6);
    let mut t = Table::new(
        "stream",
        "Stream sediment samples (ppb gold)",
        &["sample_id", "x", "y", "au_ppb"],
    );
    for (n, (x, y)) in stream_sites(d).into_iter().enumerate() {
        let c = ((x / TRUE_CELL) as usize).min(nx - 1);
        let row = (((mine_deck_engines::district::HEIGHT - y) / TRUE_CELL) as usize)
            .min(z.len() / nx - 1);
        let k = snap(nx, &acc, row * nx + c, 1);
        let e = (up[k] + gold[k]) / (f64::from(acc[k]) + 1.0);
        let au = (2.0 * lognormal(&mut r, 0.5) + e) * lognormal(&mut r, 0.4);
        t.push(vec![
            format!("SS{:03}", n + 1),
            format!("{x:.1}"),
            format!("{y:.1}"),
            format!("{au:.1}"),
        ]);
    }
    t
}

/// The ground as a 30 m satellite DEM gives it: the true surface plus smooth
/// error, sd 2 m (each cell's noise averaged over the 5 × 5 cells around it).
pub(crate) fn dem(d: &District) -> Table {
    let (nx, z) = heights(d, DEM_CELL);
    let ny = z.len() / nx;
    let mut r = stream(d, 7);
    let noise: Vec<f64> = (0..z.len()).map(|_| r.next_normal()).collect();
    let mut t = Table::new(
        "dem",
        "Ground height on a 30 m grid, as a satellite DEM gives it (m)",
        &["x", "y", "z"],
    );
    for (k, h) in z.iter().enumerate() {
        let (c, row) = (k % nx, k / nx);
        let (mut sum, mut n) = (0.0, 0.0);
        for rr in row.saturating_sub(2)..=(row + 2).min(ny - 1) {
            for cc in c.saturating_sub(2)..=(c + 2).min(nx - 1) {
                sum += noise[rr * nx + cc];
                n += 1.0;
            }
        }
        let (x, y) = centre(DEM_CELL, c, row);
        t.push(vec![
            fmt_cell(x),
            fmt_cell(y),
            format!("{:.1}", h + 10.0 * sum / n),
        ]);
    }
    t
}

/// The surveys a company runs before it drills.
fn surveys(d: &District) -> Vec<Table> {
    vec![soil(d), magnetics(d), hvsr(d)]
}

/// Auger holes on a 100 m grid over the mapped granite, outside the reserve,
/// each metre to refusal at fresh rock.
fn auger(d: &District) -> Table {
    let mut r = stream(d, 5);
    let mut cols: Vec<String> = ["hole_id", "x", "y", "from", "to"]
        .iter()
        .map(|c| c.to_string())
        .collect();
    cols.extend(crate::demo::ree_columns());
    cols.push("leach_pct".into());
    cols.push("th_ppm".into());
    let refs: Vec<&str> = cols.iter().map(String::as_str).collect();
    let mut t = Table::new(
        "ree_auger",
        "Clay auger samples: rare earths as oxide (ppm), ammonium-sulfate leachable share, thorium",
        &refs,
    );
    let mut n = 0;
    for (x, y) in auger_grid(d) {
        n += 1;
        let id = format!("AG{n:03}");
        for m in 0..d.regolith_depth(x, y) as u32 {
            let a = d.auger(x, y, f64::from(m) + 0.5, &mut r);
            let mut row = vec![
                id.clone(),
                fmt_cell(x),
                fmt_cell(y),
                m.to_string(),
                (m + 1).to_string(),
            ];
            row.extend(a.reo_ppm.iter().map(|v| format!("{v:.1}")));
            row.push(format!("{:.1}", a.leach_pct));
            row.push(format!("{:.1}", a.th_ppm));
            t.push(row);
        }
    }
    t
}

/// The pre-registered auger grid: 100 m cells on the mapped granite, outside the reserve.
pub fn auger_grid(d: &District) -> Vec<(f64, f64)> {
    let (nx, ny) = (
        (mine_deck_engines::district::WIDTH / 100.0) as u32,
        (mine_deck_engines::district::HEIGHT / 100.0) as u32,
    );
    (0..ny)
        .flat_map(|j| {
            (0..nx).map(move |i| (50.0 + 100.0 * f64::from(i), 50.0 + 100.0 * f64::from(j)))
        })
        .filter(|&(x, y)| d.lithology(x, y) == "Granite" && !d.in_reserve(x, y))
        .collect()
}

/// The Discovery page's first target at its default settings: the target
/// with the highest mean score.
pub fn first_target(p: &Project) -> Option<(f64, f64)> {
    let s = crate::discovery::Settings::from(&HashMap::new());
    let r = crate::discovery::run(p, &s)?;
    crate::discovery::strongest(&r.targets).map(|t| (t.x, t.y))
}

/// The mapped shear nearest to a point.
pub fn nearest_shear(d: &District, x: f64, y: f64) -> Shear {
    *d.shears
        .iter()
        .min_by(|a, b| a.trace_distance(x, y).total_cmp(&b.trace_distance(x, y)))
        .expect("every district has shears")
}

/// The pre-registered pattern on a target: nine sections 40 m apart across
/// the nearest shear, collars 45, 110 and 175 m to the dip side (175 on even
/// sections), at −55° towards the trace.
fn drill(d: &District, target: (f64, f64)) -> Vec<Table> {
    let mut rng = stream(d, 4);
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
    let s = nearest_shear(d, target.0, target.1);
    let (along0, _) = s.frame(target.0, target.1);
    let drill_az = (s.strike() + 270.0).rem_euclid(360.0);
    let dip0: f64 = -55.0;
    let crms = [
        ("GLD-LOW", 0.52, 0.03),
        ("GLD-MED", 1.85, 0.08),
        ("GLD-HIGH", 5.21, 0.20),
    ];
    let (mut hole_n, mut sample_n, mut batch_n, mut in_batch, mut control_n) = (0, 0, 0, 0, 0);
    let mut since_dup = 0;
    for sec in 0..9 {
        let along = along0 + f64::from(sec - 4) * 40.0;
        for (k, h0) in [45.0, 110.0, 175.0].into_iter().enumerate() {
            if sec % 2 == 1 && k == 2 {
                continue;
            }
            hole_n += 1;
            let hole_id = format!("SD{hole_n:03}");
            let (x, y) = s.at(along, h0);
            let z = d.surface(x, y);
            let to_plane = h0
                / (dip0.abs().to_radians().cos()
                    + dip0.abs().to_radians().sin() / s.dip_deg.to_radians().tan());
            let depth = (to_plane + 45.0 + 10.0 * rng.next_f64()).round();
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
            let stations: Vec<Station> = (0..=(depth as i64 / 30))
                .map(|i| Station {
                    depth: i as f64 * 30.0,
                    azimuth: drill_az,
                    dip: dip0,
                })
                .collect();
            for st in &stations {
                surveys.push(vec![
                    hole_id.clone(),
                    fmt_cell(st.depth),
                    format!("{drill_az:.1}"),
                    format!("{dip0:.1}"),
                ]);
            }
            let hole = Hole::desurvey(
                Collar {
                    at: Xyz { x, y, z },
                    azimuth: drill_az,
                    dip: dip0,
                },
                &stations,
            );
            let mut from = 0.0;
            while from < depth {
                let to = (from + 1.0f64).min(depth);
                let p = hole.at((from + to) / 2.0);
                let below = d.surface(p.x, p.y) - p.z;
                let au = (d.assay(p.x, p.y, below, &mut rng) * 1000.0).round() / 1000.0;
                sample_n += 1;
                in_batch += 1;
                if in_batch > 60 || batch_n == 0 {
                    batch_n += 1;
                    in_batch = 1;
                }
                let batch = format!("B{batch_n:03}");
                let sample_id = format!("S{sample_n:05}");
                let domain = ORE_TYPES[d.ore_type(p.x, p.y, below)];
                assays.push(vec![
                    hole_id.clone(),
                    sample_id.clone(),
                    fmt_cell(from),
                    fmt_cell(to),
                    if au < 0.005 {
                        "<0.005".into()
                    } else {
                        fmt_cell(au)
                    },
                    domain.into(),
                    batch.clone(),
                ]);
                // Controls: a standard every 25, a blank every 40, a duplicate every 30.
                let mut control = |row: [String; 9]| {
                    control_n += 1;
                    let mut r = vec![format!("C{control_n:04}")];
                    r.extend(row);
                    qaqc.push(r);
                };
                if sample_n % 25 == 0 {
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
                    control([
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
                    let v = if batch_n == 23 || batch_n == 52 {
                        0.06 + 0.03 * rng.next_f64()
                    } else {
                        0.0025 + 0.004 * rng.next_f64()
                    };
                    control([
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
                since_dup += 1;
                if since_dup >= 30 && au > 0.05 {
                    since_dup = 0;
                    let v = au * mine_deck_engines::district::lognormal(&mut rng, 0.18);
                    control([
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
    vec![collars, surveys, assays, qaqc]
}

/// A project holding only what the district answers, and the first target
/// the holes went to.
pub fn project(seed: u64) -> (Project, Option<(f64, f64)>) {
    let d = District::new(seed);
    let mut p = Project::from_parts(
        format!("Sample district {seed}"),
        true,
        surveys(&d),
        Default::default(),
    );
    p.district = Some(d.clone());
    let t1 = first_target(&p);
    if let Some(t) = t1 {
        p.tables.extend(drill(&d, t));
    }
    p.tables.push(auger(&d));
    p.tables.push(stream_sediment(&d));
    p.tables.push(dem(&d));
    (p, t1)
}

/// The sample's tables, made once: what the district answers, and the
/// invented mine returns and clay on the same ground.
pub fn tables() -> (Vec<Table>, Vec<Table>) {
    static MADE: OnceLock<(Vec<Table>, Vec<Table>)> = OnceLock::new();
    MADE.get_or_init(|| {
        let (mut p, t1) = project(SEED);
        let d = p.district.clone().expect("a district");
        let invented = crate::demo::tables(&d, t1.expect("the sample has a first target"));
        // Only the sample loads core density (J6.5): the scored districts of
        // H8, H13, H14 and H15 keep the one density their rules froze.
        let assays = p.table("assays").expect("the sample is drilled");
        let pieces = density(&d, assays, 10);
        p.tables.push(pieces);
        (p.tables, invented)
    })
    .clone()
}

// ------------------------------------------------------------------ Score

/// The score the pre-registration asks for. It runs only from the slow test
/// that pins `fixtures/district/result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use mine_deck_engines::{economics, twins};
    use serde_json::json;

    /// A hit: the first target within this distance of a shoot's footprint, m.
    pub(crate) const HIT_M: f64 = 200.0;

    /// The scored seeds.
    pub const SEEDS: std::ops::RangeInclusive<u64> = 1..=200;

    /// One district's score.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Scored {
        pub seed: u64,
        pub gold: bool,
        pub t1: Option<(f64, f64)>,
        pub hit: bool,
        pub chance: f64,
        /// P10, P50 and P90 of contained gold above cut-off, g.
        pub range: [f64; 3],
        /// True contained gold above cut-off in the same blocks, g.
        pub truth: f64,
    }

    /// True gold above cut-off in the estimated blocks: each block's grade is the
    /// mean of 4 × 4 × 2 points.
    pub(crate) fn true_metal(
        d: &District,
        m: &crate::project::Model,
        cutoff: f64,
        density: f64,
    ) -> f64 {
        let b = &m.blocks;
        let mut metal = 0.0;
        for (n, g) in m.grades.iter().enumerate() {
            if g.is_none() {
                continue;
            }
            let (cx, cy, cz) = b.centre(n);
            let mut sum = 0.0;
            for k in 0..2 {
                for j in 0..4 {
                    for i in 0..4 {
                        let x = cx + b.dx * ((f64::from(i) + 0.5) / 4.0 - 0.5);
                        let y = cy + b.dy * ((f64::from(j) + 0.5) / 4.0 - 0.5);
                        let z = cz + b.dz * ((f64::from(k) + 0.5) / 2.0 - 0.5);
                        sum += d.grade(x, y, d.surface(x, y) - z);
                    }
                }
            }
            let g = sum / 32.0;
            if g >= cutoff {
                metal += g * b.volume() * density;
            }
        }
        metal
    }

    pub fn score(seed: u64) -> Scored {
        let (p, t1) = project(seed);
        let d = p.district.clone().expect("a district");
        let hit = t1.is_some_and(|(x, y)| {
            d.shoots
                .iter()
                .any(|s| d.footprint_distance(s, x, y) <= HIT_M)
        });
        let s = crate::exploration::Settings::from(&HashMap::new());
        let m = p.model();
        let mut metal: Vec<f64> =
            crate::exploration::realisations(&m, s.cutoff, s.density, s.density_sd, s.volume_sd)
                .iter()
                .map(|r| r.metal)
                .collect();
        metal.sort_by(f64::total_cmp);
        let q = |f: f64| {
            if metal.is_empty() {
                0.0
            } else {
                economics::percentile(&metal, f)
            }
        };
        Scored {
            seed,
            gold: d.holds_gold(),
            t1,
            hit,
            chance: if d.holds_gold() {
                d.chance_share(HIT_M, 50.0)
            } else {
                0.0
            },
            range: [q(0.1), q(0.5), q(0.9)],
            truth: true_metal(&d, &m, s.cutoff, s.density),
        }
    }

    /// One district's clay score.
    #[derive(Debug, Clone, PartialEq)]
    pub struct ScoredRee {
        pub seed: u64,
        pub clay: bool,
        pub holes: usize,
        /// Whether the REE page reports clay above cut-off.
        pub reports: bool,
        /// P10, P50 and P90 of contained TREO above cut-off, t.
        pub range: [f64; 3],
        /// True TREO above cut-off in the augered cells, t.
        pub truth: f64,
    }

    /// True TREO above cut-off in each hole's 100 m cell: 1 m slices, each
    /// the mean of 4 × 4 points.
    fn true_treo(d: &District, cutoff: f64, density: f64) -> f64 {
        let mut t = 0.0;
        for (x, y) in auger_grid(d) {
            for m in 0..d.regolith_depth(x, y) as u32 {
                let mid = f64::from(m) + 0.5;
                let mut sum = 0.0;
                for j in 0..4 {
                    for i in 0..4 {
                        let px = x - 50.0 + 25.0 * (f64::from(i) + 0.5);
                        let py = y - 50.0 + 25.0 * (f64::from(j) + 0.5);
                        sum += d.treo(px, py, mid);
                    }
                }
                let g = sum / 16.0;
                if g >= cutoff {
                    t += g / 1e6 * 100.0 * 100.0 * density;
                }
            }
        }
        t
    }

    pub fn score_ree(seed: u64) -> ScoredRee {
        let d = District::new(seed);
        let mut p = Project::from_parts(
            format!("Sample district {seed}"),
            true,
            vec![auger(&d)],
            Default::default(),
        );
        p.district = Some(d.clone());
        let o = crate::ree_page::outlook(&p, &HashMap::new());
        let treo = |c: &mine_deck_engines::ree::Clay| c.tonnes * c.treo_ppm / 1e6;
        let (range, cutoff) = match &o {
            Some(o) => {
                let mut v: Vec<f64> = o.reals.iter().map(treo).collect();
                v.sort_by(f64::total_cmp);
                let q = |f: f64| economics::percentile(&v, f);
                ([q(0.1), q(0.5), q(0.9)], o.cutoff)
            }
            None => ([0.0; 3], 500.0),
        };
        ScoredRee {
            seed,
            clay: d.holds_clay(),
            holes: auger_grid(&d).len(),
            reports: o.is_some(),
            range,
            truth: true_treo(&d, cutoff, 1.6),
        }
    }

    /// The clay report the version 2 pre-registration asks for. `gold_hits`
    /// are the seeds whose gold first target is a hit (version 1's result).
    pub fn result_ree_json(rows: &[ScoredRee], gold_hits: &[u64]) -> Value {
        let found_rows: Vec<&ScoredRee> = rows.iter().filter(|r| r.truth > 0.0).collect();
        let found = found_rows.iter().filter(|r| r.reports).count();
        let empty: Vec<&ScoredRee> = rows
            .iter()
            .filter(|r| r.truth <= 0.0 && r.holes > 0)
            .collect();
        let found_both: Vec<&&ScoredRee> = found_rows.iter().filter(|r| r.reports).collect();
        let covered = found_both
            .iter()
            .filter(|r| r.range[0] <= r.truth && r.truth <= r.range[2])
            .count();
        let mut ratio: Vec<f64> = found_both.iter().map(|r| r.range[1] / r.truth).collect();
        ratio.sort_by(f64::total_cmp);
        let sample = rows
            .iter()
            .find(|r| r.reports && r.truth > 0.0 && gold_hits.contains(&r.seed))
            .map(|r| r.seed);
        json!({
            "preregistration_hash": FROZEN_HASH_REE,
            "districts": rows.len(),
            "clay_districts": rows.iter().filter(|r| r.clay).count(),
            "found": band(found, found_rows.len()),
            "false_alarm": band(empty.iter().filter(|r| r.reports).count(), empty.len()),
            "range_coverage": band(covered, found_both.len()),
            "bias_median": if ratio.is_empty() { Value::Null } else { json!(round(economics::percentile(&ratio, 0.5), 3)) },
            "no_holes": rows.iter().filter(|r| r.holes == 0).count(),
            "sample_seed": sample,
            "rows": rows.iter().map(|r| json!({
                "seed": r.seed,
                "clay": r.clay,
                "holes": r.holes,
                "reports": r.reports,
                "p10_t": round(r.range[0], 1),
                "p50_t": round(r.range[1], 1),
                "p90_t": round(r.range[2], 1),
                "true_t": round(r.truth, 1),
            })).collect::<Vec<_>>(),
        })
    }

    pub fn band(k: usize, n: usize) -> Value {
        let b = twins::wilson(k, n);
        json!({ "k": k, "n": n, "lo": round(b.lo, 3), "hi": round(b.hi, 3) })
    }

    pub fn round(v: f64, places: i32) -> f64 {
        let f = 10f64.powi(places);
        (v * f).round() / f
    }

    /// The report the pre-registration asks for, over these scores.
    pub fn result_json(rows: &[Scored]) -> Value {
        let gold: Vec<&Scored> = rows.iter().filter(|r| r.gold).collect();
        let barren: Vec<&Scored> = rows.iter().filter(|r| !r.gold).collect();
        let hits = gold.iter().filter(|r| r.hit).count();
        let covered = |r: &&&Scored| r.range[0] <= r.truth && r.truth <= r.range[2];
        let (hit_rows, other): (Vec<&Scored>, Vec<&Scored>) = rows.iter().partition(|r| r.hit);
        let mut ratio: Vec<f64> = hit_rows
            .iter()
            .filter(|r| r.truth > 0.0)
            .map(|r| r.range[1] / r.truth)
            .collect();
        ratio.sort_by(f64::total_cmp);
        let sample = rows.iter().find(|r| r.gold && r.hit).map(|r| r.seed);
        json!({
            "preregistration_hash": FROZEN_HASH,
            "districts": rows.len(),
            "hit_rate": band(hits, gold.len()),
            "chance_rate": round(gold.iter().map(|r| r.chance).sum::<f64>() / gold.len().max(1) as f64, 3),
            "barren_t1": band(barren.iter().filter(|r| r.t1.is_some()).count(), barren.len()),
            "range_coverage_hit": band(hit_rows.iter().filter(covered).count(), hit_rows.len()),
            "range_coverage_other": band(other.iter().filter(covered).count(), other.len()),
            "bias_median": if ratio.is_empty() { Value::Null } else { json!(round(economics::percentile(&ratio, 0.5), 3)) },
            "sample_seed": sample,
            "rows": rows.iter().map(|r| json!({
                "seed": r.seed,
                "gold": r.gold,
                "hit": r.hit,
                "t1": r.t1.map(|(x, y)| [x, y]),
                "p10_g": round(r.range[0], 0),
                "p50_g": round(r.range[1], 0),
                "p90_g": round(r.range[2], 0),
                "true_g": round(r.truth, 0),
            })).collect::<Vec<_>>(),
        })
    }
}

/// The pinned result.
pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned result parses")
}

/// The pinned clay result.
pub fn result_ree() -> Value {
    serde_json::from_str(RESULT_REE).expect("the pinned clay result parses")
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

/// How we know (H8): the sample district's score over 200 districts.
pub fn page() -> Markup {
    let (r, c) = (result(), result_ree());
    let shared_of = |text: &str| -> Vec<String> {
        let pre: Value = serde_json::from_str(text).expect("parses");
        pre["shared_with_the_deck"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    };
    let (shared, shared_ree) = (shared_of(PREREGISTRATION), shared_of(PREREGISTRATION_REE));
    html! {
        h1 { "The sample district scores the deck " (badge("synthetic")) }
        p.lede { "Two hundred simulated licences, each with a hidden answer. About half hold gold, and, apart from that, about half hold rare-earth clay on their granite. The deck ran its own steps on each one, and the answer was opened only after. The rules were frozen first (gold: hash " code { (FROZEN_HASH) } "; clay: hash " code { (FROZEN_HASH_REE) } ")." }
        div {
            div.card {
                h2 { "Step 4: does the first target sit on gold?" }
                table.t { tbody {
                    tr { td { "Gold districts where the first target is within 200 m of a shoot" } td.n { b { (share(&r["hit_rate"])) } } }
                    tr { td { "The same, for a target picked at random" } td.n { (format!("{:.0}%", r["chance_rate"].as_f64().unwrap_or(0.0) * 100.0)) } }
                    tr { td { "Barren districts where the page still names a first target" } td.n { (share(&r["barren_t1"])) } }
                } }
                p.small.muted { "Run history: the first run named a first target in 108 of 108 barren districts, because the map ranks each clue within the licence and always finds a best spot. The page now names a target only when E38 finds a gold signal in the soil (" a href="/engines/soil-signal" { "H10" } "): 5 of 108 barren districts still get one, and no gold district's result changed. This page shows the run after the fix." }
            }
            div.card style="margin-top:14px" {
                h2 { "Step 6: does the range hold the true gold?" }
                table.t { tbody {
                    tr { td { "P10–P90 holds the truth, first target on gold" } td.n { b { (share(&r["range_coverage_hit"])) } } }
                    tr { td { "P10–P90 holds the truth, first target off gold" } td.n { (share(&r["range_coverage_other"])) } }
                    tr { td { "Median P50 ÷ true gold, first target on gold" } td.n { (r["bias_median"].as_f64().map_or("—".into(), |v| format!("{v:.2}"))) } }
                } }
                p.small.muted { "A fair 80% range holds the truth 80% of the time. The range comes from the Exploration page's realisations of density, volume and mean grade." }
            }
            div.card style="margin-top:14px" {
                h2 { "Rare earths, step 6: does the auger find the clay, and does the range hold it?" }
                table.t { tbody {
                    tr { td { "Districts with clay above cut-off where the deck reports it" } td.n { b { (share(&c["found"])) } } }
                    tr { td { "P10–P90 of contained rare-earth oxide holds the truth" } td.n { b { (share(&c["range_coverage"])) } } }
                    tr { td { "Median P50 ÷ true oxide" } td.n { (c["bias_median"].as_f64().map_or("—".into(), |v| format!("{v:.2}"))) } }
                    tr { td { "Districts with no clay above cut-off where the deck still reports some" } td.n { b { (share(&c["false_alarm"])) } } }
                } }
                p.small.muted { "The auger goes on a 100 m grid over the mapped granite, to fresh rock. The range comes from the REE page's resampling of the holes." }
                p.small.muted { "Run history: the first run counted any one metre above the 500 ppm cut-off as clay. On barren granite the background with lab noise crosses it, so the deck reported clay that was not there in 72 of 105 districts, and the range held the truth in 80 of 95. The page now counts only runs above cut-off at least 3 m thick: false alarms fell to 2 of 105, and the range holds the truth in 91 of 95. This page shows the run after the fix." }
            }
        }
        div.card style="margin-top:14px" {
            h2 { "What the district shares with the deck" }
            ul { @for s in shared.iter().chain(&shared_ree) { li { (s) } } }
            p.small.muted { "The sample button opens district " (SEED) ": the lowest seed whose gold first target is a hit and where the deck finds clay that the truth holds, so the later steps have something to show. The scores above cover all 200." }
            p.small.muted { "Run history: the first run found that E10 fitted the vein plane through background (77° dip against a true 63°). After that fix (commit 4ffbdfc) the range held the truth in 77 of 87 hits, against 82 before; the first-target results do not use kriging and did not change. The second run found that E10 looked for pairs across the vein only within 22.5° of its normal. The holes cross the vein further off the normal than that, so no short pairs were found, the range across the vein took the full range, and on the sample kriging lost to inverse distance (correlation 0.54 against 0.61). It now looks within 45°: the range holds the truth in 82 of 87 hits, and on the sample kriging beats inverse distance (0.84 against 0.61). The third run departs from the frozen model: the rolling surface (two sine terms) became hills cut by branching stream valleys, for E39 (" a href="/engines/stream-catchments" { "H11" } "), which moved the collar heights: no first target or hit changed, the range holds the truth in 84 of 87 hits, and the median P50 ÷ true gold went from 1.11 to 1.12. The fourth run changes the deck's estimator: after " a href="/engines/vein" { "H14" } ", the vein domain (E42) replaced plain kriging as the default. The range still holds the truth in 84 of 87 hits, and the median P50 ÷ true gold went from 1.12 to 1.04. This page shows the fourth run." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::score::{result_json, score, Scored, SEEDS};
    use super::*;

    /// J6.5: the sample weighs one core piece in ten, and the deck's density
    /// for each ore type lands on that type's true density.
    #[test]
    fn the_sample_measures_density_on_one_core_piece_in_ten() {
        let (tables, _) = tables();
        let t = tables
            .iter()
            .find(|t| t.name == "density")
            .expect("a density table");
        let a = tables.iter().find(|t| t.name == "assays").expect("assays");
        assert_eq!(t.rows.len(), a.rows.len().div_ceil(10));
        let p = crate::project::Project::demo();
        let m = p.model();
        let dd = m.density.as_ref().expect("density by domain");
        let d = District::new(SEED);
        for (k, c) in ORE_TYPES.iter().enumerate() {
            let i = dd.codes.iter().position(|x| x == c).expect(c);
            let (mean, se) = dd.domains.density[i].expect("measured");
            assert!(
                (mean - d.density[k]).abs() < 4.0 * se.max(0.01),
                "{c}: {mean} against {}",
                d.density[k]
            );
        }
    }

    #[test]
    fn the_preregistration_is_unchanged_since_the_freeze() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION_REE),
            FROZEN_HASH_REE
        );
        assert_eq!(result_ree()["preregistration_hash"], FROZEN_HASH_REE);
    }

    #[test]
    fn the_sample_holds_only_district_tables_and_its_holes_sit_on_the_first_target() {
        let (p, t1) = project(SEED);
        let names: Vec<&str> = p.tables.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, TABLES);
        let (tx, ty) = t1.expect("a first target");
        let collars = crate::discovery::collars(&p);
        assert_eq!(collars.len(), 23);
        assert!(collars.iter().all(|(x, y)| (x - tx).hypot(y - ty) < 450.0));
        // Nothing sampled in the reserve.
        let d = p.district.as_ref().unwrap();
        let soil = p.table("soil").unwrap();
        assert!(soil.rows.iter().all(|r| {
            let (x, y) = (r[1].parse().unwrap(), r[2].parse().unwrap());
            !d.in_reserve(x, y)
        }));
        // Each station records the rock under it, so anomalies can be levelled by rock.
        let lith = soil.col("lithology").expect("a lithology column");
        assert!(soil.rows.iter().all(|r| {
            let (x, y) = (r[1].parse().unwrap(), r[2].parse().unwrap());
            r[lith] == d.lithology(x, y)
        }));
    }

    #[test]
    fn stream_samples_sit_on_channels_apart_and_outside_the_reserve() {
        // Seeds 29 and 55 have streams through the reserve.
        for seed in (1..=20).chain([29, 55]) {
            let d = District::new(seed);
            let t = stream_sediment(&d);
            assert!(
                (4..=20).contains(&t.rows.len()),
                "seed {seed}: {} sites",
                t.rows.len()
            );
            let xy: Vec<(f64, f64)> = t
                .rows
                .iter()
                .map(|r| (r[1].parse().unwrap(), r[2].parse().unwrap()))
                .collect();
            for (i, &(x, y)) in xy.iter().enumerate() {
                assert!(!d.in_reserve(x, y));
                assert!(d
                    .channels
                    .iter()
                    .any(|c| c.pts.iter().any(|p| (p.0 - x).hypot(p.1 - y) < 0.1)));
                assert!(xy[..i].iter().all(|q| (q.0 - x).hypot(q.1 - y) >= 299.9));
            }
            assert!(t.rows.iter().all(|r| r[3].parse::<f64>().unwrap() > 0.0));
        }
    }

    #[test]
    fn stream_gold_comes_from_the_soil_upstream() {
        let d = District::new(SEED);
        let mut barren = d.clone();
        barren.shoots.clear();
        let au = |d: &District| -> Vec<f64> {
            stream_sediment(d)
                .rows
                .iter()
                .map(|r| r[3].parse().unwrap())
                .collect()
        };
        let (with, without) = (au(&d), au(&barren));
        // The same noise; only the shoots' gold upstream differs.
        assert!(with.iter().zip(&without).all(|(a, b)| a >= b));
        let gained = with.iter().zip(&without).filter(|(a, b)| a > b).count();
        // Halos are narrow: only samples draining one gain (4 of 12 here).
        assert!(gained >= 3, "{gained} of {}", with.len());
    }

    #[test]
    fn the_dem_is_a_full_30_m_grid_with_about_2_m_of_error() {
        let d = District::new(SEED);
        let t = dem(&d);
        assert_eq!(t.rows.len(), 133 * 100);
        let err: Vec<f64> = t
            .rows
            .iter()
            .map(|r| {
                let v: Vec<f64> = r.iter().map(|c| c.parse().unwrap()).collect();
                v[2] - d.surface(v[0], v[1])
            })
            .collect();
        let mean = err.iter().sum::<f64>() / err.len() as f64;
        let sd = (err.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / err.len() as f64).sqrt();
        assert!(
            mean.abs() < 0.5 && (1.6..2.4).contains(&sd),
            "mean {mean} sd {sd}"
        );
        // Correlated: neighbours share most of their error.
        let r = (0..err.len() - 1)
            .filter(|k| (k + 1) % 133 != 0)
            .map(|k| err[k] * err[k + 1])
            .sum::<f64>()
            / (err.len() as f64 * sd * sd);
        assert!(r > 0.6, "neighbour correlation {r}");
    }

    /// District 7 has no clay; on the first run one noisy metre at a time
    /// added up to over a thousand tonnes of oxide.
    #[test]
    fn a_barren_granite_reports_no_clay() {
        let r = super::score::score_ree(7);
        assert!(!r.clay && r.holes > 100);
        assert!(!r.reports, "{r:?}");
    }

    #[test]
    fn the_auger_grid_covers_the_open_granite_only() {
        // A district whose reserve covers part of its granite.
        let d = (1..=200)
            .map(District::new)
            .find(|d| {
                (0..40 * 30).any(|n| {
                    let (x, y) = (
                        50.0 + 100.0 * f64::from(n % 40),
                        50.0 + 100.0 * f64::from(n / 40),
                    );
                    d.lithology(x, y) == "Granite" && d.in_reserve(x, y)
                })
            })
            .expect("a reserve over granite");
        let grid = auger_grid(&d);
        assert!(!grid.is_empty());
        assert!(grid
            .iter()
            .all(|&(x, y)| d.lithology(x, y) == "Granite" && !d.in_reserve(x, y)));
        let t = auger(&d);
        let last = |c: &str| {
            t.rows.last().unwrap()[t.col(c).unwrap()]
                .parse::<f64>()
                .unwrap()
        };
        // Each hole stops at the last whole metre above fresh rock.
        assert!(last("to") <= d.regolith_depth(last("x"), last("y")));
    }

    #[test]
    fn the_sample_seed_is_the_lowest_gold_hit_with_found_clay() {
        let (gold, clay) = (result(), result_ree());
        assert_eq!(clay["sample_seed"].as_u64(), Some(SEED));
        let rows = |v: &Value| v["rows"].as_array().unwrap().clone();
        assert_eq!(rows(&gold).len(), 200);
        for (g, c) in rows(&gold).iter().zip(rows(&clay)) {
            assert_eq!(g["seed"], c["seed"]);
            let both = g["gold"] == true
                && g["hit"] == true
                && c["reports"] == true
                && c["true_t"].as_f64().unwrap_or(0.0) > 0.0;
            let at = g["seed"].as_u64() == Some(SEED);
            assert_eq!(both, at, "{g} {c}");
            if at {
                break;
            }
        }
    }

    #[test]
    fn the_sample_scores_as_the_pinned_row() {
        let pinned = result();
        let now = result_json(&[score(SEED)]);
        let row = pinned["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["seed"].as_u64() == Some(SEED))
            .unwrap();
        assert_eq!(&now["rows"][0], row);
    }

    /// Slow-ish: `cargo test --release -p mine-deck-app -- --ignored clay_result`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    #[ignore]
    fn the_saved_clay_result_is_what_the_run_gives() {
        let hits: Vec<u64> = result()["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["gold"] == true && r["hit"] == true)
            .filter_map(|r| r["seed"].as_u64())
            .collect();
        let rows: Vec<_> = SEEDS.map(super::score::score_ree).collect();
        let now = serde_json::to_string_pretty(&super::score::result_ree_json(&rows, &hits))
            .expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/district/result_ree.json"
                ),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT_REE.trim_end());
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored district`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    #[ignore]
    fn the_saved_district_result_is_what_the_run_gives() {
        let rows: Vec<Scored> = SEEDS.map(score).collect();
        let now = serde_json::to_string_pretty(&result_json(&rows)).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/district/result.json"),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}
