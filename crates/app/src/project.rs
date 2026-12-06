//! The open project: its tables, its change log, and what the centres derive
//! from them (desurveyed holes, composites, the block model).

use std::sync::{Arc, Mutex};

use mine_deck_engines::drillhole::{composite, Collar, Hole, Interval, Station, Xyz};
use mine_deck_engines::estimate::{self, Blocks, Idw, Point};
use mine_deck_engines::kriging::{self, Lag, Variogram};

use crate::demo;
use crate::store::{num, ChangeLog, Table};

/// A drill hole planned in the Exploration centre.
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub azimuth: f64,
    pub dip: f64,
    pub length: f64,
}

pub struct Project {
    pub name: String,
    pub demo: bool,
    pub tables: Vec<Table>,
    pub log: ChangeLog,
    /// Bumped on every change, so caches know when to rebuild.
    pub revision: u64,
    pub planned: Vec<Planned>,
    model: Mutex<Vec<(u64, Method, Arc<Model>)>>,
}

/// How the blocks are estimated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Inverse distance squared (E9's interim estimator).
    Idw,
    /// Ordinary block kriging on a fitted spherical variogram (E10).
    Kriging,
}

impl Method {
    /// From the `est` query value.
    pub fn from_query(v: Option<&String>) -> Method {
        match v.map(String::as_str) {
            Some("idw") => Method::Idw,
            _ => Method::Kriging,
        }
    }

    /// A short label.
    pub fn label(self) -> &'static str {
        match self {
            Method::Idw => "inverse distance",
            Method::Kriging => "ordinary kriging",
        }
    }
}

/// One hole, read from the tables.
pub struct HoleData {
    pub id: String,
    pub collar: Xyz,
    pub hole: Hole,
    pub depth: f64,
    pub intervals: Vec<Interval>,
    pub surveyed: bool,
}

/// What reading the drilling tables found.
pub struct Drilling {
    pub holes: Vec<HoleData>,
    pub issues: Vec<String>,
    pub below_detection: usize,
}

/// The block model and the composites it came from.
pub struct Model {
    pub method: Method,
    pub blocks: Blocks,
    pub grades: Vec<Option<f64>>,
    /// Kriging variance by block (kriging only).
    pub variance: Vec<Option<f64>>,
    pub composites: Vec<Point>,
    pub composite_grades: Vec<f64>,
    /// The experimental variogram of the composites and the fitted model.
    pub lags: Vec<Lag>,
    pub variogram: Variogram,
}

/// Variogram lag, m, and number of lags.
pub const LAG: f64 = 10.0;
pub const N_LAGS: usize = 14;

pub const COMPOSITE_M: f64 = 2.0;
pub const IDW: Idw = Idw {
    power: 2.0,
    radius: 55.0,
    max_points: 12,
    min_points: 2,
    z_scale: 1.0,
};

impl Project {
    pub fn demo() -> Self {
        let mut log = ChangeLog::default();
        let tables = demo::tables();
        for t in &tables {
            log.record(
                &t.name,
                "load",
                "demo tenement (invented data)".into(),
                t.rows.len(),
            );
        }
        Project {
            name: "Demo tenement, Pahang-style ground".into(),
            demo: true,
            tables,
            log,
            revision: 1,
            planned: Vec::new(),
            model: Mutex::new(Vec::new()),
        }
    }

    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.name == name)
    }

    pub fn table_mut(&mut self, name: &str) -> Option<&mut Table> {
        self.tables.iter_mut().find(|t| t.name == name)
    }

    pub fn touch(&mut self) {
        self.revision += 1;
    }

    /// Read collars, surveys and assays into desurveyed holes.
    pub fn drilling(&self) -> Drilling {
        let mut issues = Vec::new();
        let mut holes = Vec::new();
        let mut below_detection = 0;
        let Some(c) = self.table("collars") else {
            return Drilling {
                holes,
                issues: vec!["There is no collars table.".into()],
                below_detection,
            };
        };
        let need = |t: &Table, cols: &[&str], issues: &mut Vec<String>| -> Option<Vec<usize>> {
            let idx: Vec<Option<usize>> = cols.iter().map(|n| t.col(n)).collect();
            if idx.iter().any(Option::is_none) {
                issues.push(format!(
                    "Table {} needs columns {}.",
                    t.name,
                    cols.join(", ")
                ));
                None
            } else {
                Some(idx.into_iter().flatten().collect())
            }
        };
        let Some(ci) = need(
            c,
            &["hole_id", "x", "y", "z", "azimuth", "dip", "depth"],
            &mut issues,
        ) else {
            return Drilling {
                holes,
                issues,
                below_detection,
            };
        };
        let surveys = self.table("surveys");
        let si =
            surveys.and_then(|t| need(t, &["hole_id", "depth", "azimuth", "dip"], &mut issues));
        let assays = self.table("assays");
        let ai = assays.and_then(|t| need(t, &["hole_id", "from", "to", "au_ppm"], &mut issues));
        let dom = assays.and_then(|t| t.col("domain"));
        for (r, row) in c.rows.iter().enumerate() {
            let v: Vec<Option<f64>> = ci[1..].iter().map(|&k| num(&row[k])).collect();
            if v.iter().any(Option::is_none) {
                issues.push(format!(
                    "Collar row {} ({}) has a missing or unreadable number.",
                    r + 1,
                    row[ci[0]]
                ));
                continue;
            }
            let v: Vec<f64> = v.into_iter().flatten().collect();
            let id = row[ci[0]].clone();
            if row
                .get(c.col("status").unwrap_or(usize::MAX))
                .is_some_and(|s| s == "planned")
            {
                continue;
            }
            let collar = Collar {
                at: Xyz {
                    x: v[0],
                    y: v[1],
                    z: v[2],
                },
                azimuth: v[3],
                dip: v[4],
            };
            let stations: Vec<Station> = match (surveys, &si) {
                (Some(t), Some(si)) => t
                    .rows
                    .iter()
                    .filter(|s| s[si[0]] == id)
                    .filter_map(|s| {
                        Some(Station {
                            depth: num(&s[si[1]])?,
                            azimuth: num(&s[si[2]])?,
                            dip: num(&s[si[3]])?,
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let surveyed = !stations.is_empty();
            let hole = Hole::desurvey(collar, &stations);
            let mut intervals: Vec<Interval> = Vec::new();
            if let (Some(t), Some(ai)) = (assays, &ai) {
                for s in t.rows.iter().filter(|s| s[ai[0]] == id) {
                    let (Some(from), Some(to)) = (num(&s[ai[1]]), num(&s[ai[2]])) else {
                        continue;
                    };
                    let raw = s[ai[3]].trim();
                    let g = if let Some(dl) = raw.strip_prefix('<').and_then(num) {
                        below_detection += 1;
                        dl / 2.0
                    } else if let Some(g) = num(raw) {
                        g
                    } else {
                        continue;
                    };
                    let domain = dom.map(|k| s[k].clone()).unwrap_or_default();
                    intervals.push(Interval {
                        from,
                        to,
                        grade: g,
                        domain,
                    });
                }
            }
            intervals.sort_by(|a, b| a.from.total_cmp(&b.from));
            let mut clean: Vec<Interval> = Vec::with_capacity(intervals.len());
            for iv in intervals {
                if iv.to <= iv.from
                    || clean
                        .last()
                        .is_some_and(|l: &Interval| iv.from < l.to - 1e-9)
                {
                    issues.push(format!(
                        "{id}: interval {}–{} m overlaps or is empty; left out.",
                        iv.from, iv.to
                    ));
                    continue;
                }
                clean.push(iv);
            }
            holes.push(HoleData {
                id,
                collar: collar.at,
                hole,
                depth: v[5],
                intervals: clean,
                surveyed,
            });
        }
        Drilling {
            holes,
            issues,
            below_detection,
        }
    }

    /// The kriged block model, rebuilt only when the data changes.
    pub fn model(&self) -> Arc<Model> {
        self.model_with(Method::Kriging)
    }

    /// The block model by a chosen method, rebuilt only when the data changes.
    pub fn model_with(&self, method: Method) -> Arc<Model> {
        let mut cache = self.model.lock().expect("model cache");
        cache.retain(|(rev, _, _)| *rev == self.revision);
        if let Some((_, _, m)) = cache.iter().find(|(_, k, _)| *k == method) {
            return m.clone();
        }
        let m = Arc::new(build_model(&self.drilling(), method));
        cache.push((self.revision, method, m.clone()));
        m
    }
}

fn build_model(d: &Drilling, method: Method) -> Model {
    let mut composites = Vec::new();
    for h in &d.holes {
        if let Ok(cs) = composite(&h.intervals, COMPOSITE_M) {
            for c in cs.iter().filter(|c| c.sampled > 0.5) {
                let p = h.hole.at((c.from + c.to) / 2.0);
                composites.push(Point {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                    grade: c.grade,
                });
            }
        }
    }
    let (mut x0, mut x1, mut y0, mut y1, mut z0) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
    );
    for p in &composites {
        x0 = x0.min(p.x);
        x1 = x1.max(p.x);
        y0 = y0.min(p.y);
        y1 = y1.max(p.y);
        z0 = z0.min(p.z);
    }
    let top = d
        .holes
        .iter()
        .map(|h| h.collar.z)
        .fold(f64::NEG_INFINITY, f64::max)
        + 10.0;
    let blocks = if composites.is_empty() {
        Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 20.0,
            dy: 20.0,
            dz: 10.0,
            nx: 0,
            ny: 0,
            nz: 0,
        }
    } else {
        let (dx, dy, dz) = (20.0, 20.0, 10.0);
        let (bx0, by0, bz0) = ((x0 - 40.0) / dx, (y0 - 40.0) / dy, (z0 - 20.0) / dz);
        let (bx0, by0, bz0) = (bx0.floor() * dx, by0.floor() * dy, bz0.floor() * dz);
        Blocks {
            x0: bx0,
            y0: by0,
            z0: bz0,
            dx,
            dy,
            dz,
            nx: ((x1 + 40.0 - bx0) / dx).ceil() as usize,
            ny: ((y1 + 40.0 - by0) / dy).ceil() as usize,
            nz: ((top - bz0) / dz).ceil() as usize,
        }
    };
    // The ground surface comes from the collar elevations (IDW of the six
    // nearest), so the model needs no separate topography table.
    let collars: Vec<Xyz> = d.holes.iter().map(|h| h.collar).collect();
    let surface = |x: f64, y: f64| collar_surface(&collars, x, y);
    let idw = estimate::idw(&blocks, &composites, &IDW, surface);
    let composite_grades = composites.iter().map(|p| p.grade).collect();
    // E10: the experimental variogram of the composites, and a spherical
    // model fitted to it. Isotropic in plan and depth: a domain's anisotropy
    // is a geologist's call, set from the variogram map, not guessed here.
    let base = Variogram {
        nugget: 0.0,
        sill: 1.0,
        range: 60.0,
        azimuth: 0.0,
        minor_ratio: 1.0,
        vert_ratio: 1.0,
    };
    let lags = kriging::experimental(&composites, LAG, N_LAGS, None);
    let variogram = kriging::fit_spherical(&lags, &base);
    let (grades, variance) = match method {
        Method::Idw => (idw, vec![None; blocks.len()]),
        Method::Kriging => krige(&blocks, &composites, &variogram, &idw),
    };
    Model {
        method,
        blocks,
        grades,
        variance,
        composites,
        composite_grades,
        lags,
        variogram,
    }
}

/// Krige the blocks IDW could estimate (the same footprint and search), so
/// the two methods are compared on the same volume.
fn krige(
    blocks: &Blocks,
    pts: &[Point],
    m: &Variogram,
    footprint: &[Option<f64>],
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    // Bucket the composites on a coarse plan grid for the neighbour search.
    let cell = IDW.radius;
    let key = |x: f64, y: f64| ((x / cell).floor() as i64, (y / cell).floor() as i64);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<Point>> = Default::default();
    for p in pts {
        grid.entry(key(p.x, p.y)).or_default().push(*p);
    }
    let search = kriging::Search {
        max: IDW.max_points,
        radius: IDW.radius,
        disc: kriging::discretise(blocks.dx, blocks.dy, blocks.dz, 2, 2, 2),
    };
    let mut near = Vec::new();
    let mut grades = Vec::with_capacity(blocks.len());
    let mut variance = Vec::with_capacity(blocks.len());
    for (n, f) in footprint.iter().enumerate() {
        if f.is_none() {
            grades.push(None);
            variance.push(None);
            continue;
        }
        let (x, y, z) = blocks.centre(n);
        let (cx, cy) = key(x, y);
        near.clear();
        for i in -1..=1 {
            for j in -1..=1 {
                if let Some(v) = grid.get(&(cx + i, cy + j)) {
                    near.extend_from_slice(v);
                }
            }
        }
        match kriging::krige_at(&near, x, y, z, m, &search) {
            Some(k) => {
                grades.push(Some(k.est.max(0.0)));
                variance.push(Some(k.variance));
            }
            None => {
                grades.push(*f);
                variance.push(None);
            }
        }
    }
    (grades, variance)
}

/// Ground elevation from collar elevations: IDW of the six nearest collars.
pub fn collar_surface(collars: &[Xyz], x: f64, y: f64) -> f64 {
    let mut d: Vec<(f64, f64)> = collars
        .iter()
        .map(|c| ((c.x - x).hypot(c.y - y), c.z))
        .collect();
    d.sort_by(|a, b| a.0.total_cmp(&b.0));
    d.truncate(6);
    if d.is_empty() {
        return 0.0;
    }
    if d[0].0 < 1e-6 {
        return d[0].1;
    }
    let (w, z) = d.iter().fold((0.0, 0.0), |(w, z), (dist, e)| {
        (w + 1.0 / (dist * dist), z + e / (dist * dist))
    });
    z / w
}
