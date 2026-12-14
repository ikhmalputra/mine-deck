//! The open project: its tables, its change log, and what the centres derive
//! from them (desurveyed holes, composites, the block model).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mine_deck_engines::classification::Support;
use mine_deck_engines::drillhole::{composite, Collar, Hole, Interval, Station, Xyz};
use mine_deck_engines::estimate::{self, Blocks, Idw, Point};
use mine_deck_engines::kriging::{self, Anisotropic, CrossValidation, Variogram};
use serde::{Deserialize, Serialize};

use crate::sample;
use crate::store::{num, ChangeLog, Table};
use mine_deck_engines::district::District;

/// A drill hole planned in the Exploration centre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    /// The sample's simulated district, with its hidden answer; none for a company.
    pub district: Option<District>,
    model: Mutex<Vec<(u64, Method, Arc<Model>)>>,
}

/// How the blocks are estimated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Inverse distance squared (E9's interim estimator).
    Idw,
    /// Ordinary block kriging on a fitted spherical variogram (E10).
    Kriging,
    /// Kriging in a vein domain (E42): the vein's share of each block from
    /// its own indicator variogram, then the vein and the rock around it
    /// each from their own composites.
    Vein,
    /// The vein domain within each weathering zone (E42): each zone's blocks
    /// from that zone's composites only, a hard boundary at each zone's edge.
    Zoned,
}

impl Method {
    /// From the `est` query value.
    pub fn from_query(v: Option<&String>) -> Method {
        match v.map(String::as_str) {
            Some("idw") => Method::Idw,
            Some("ok") => Method::Kriging,
            Some("zoned") => Method::Zoned,
            // The default since H14: it beat kriging on the sample districts.
            _ => Method::Vein,
        }
    }

    /// A short label.
    pub fn label(self) -> &'static str {
        match self {
            Method::Idw => "inverse distance",
            Method::Kriging => "ordinary kriging",
            Method::Vein => "kriging in a vein domain",
            Method::Zoned => "kriging in a vein domain within each weathering zone",
        }
    }
}

/// One hole, read from the tables.
#[derive(Clone)]
pub struct HoleData {
    pub id: String,
    pub collar: Xyz,
    pub hole: Hole,
    pub depth: f64,
    pub intervals: Vec<Interval>,
    pub surveyed: bool,
}

/// What reading the drilling tables found.
#[derive(Clone)]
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
    /// The fitted variogram model.
    pub variogram: Variogram,
    /// Directional variograms and the anisotropy fitted from them.
    pub aniso: Anisotropic,
    /// Leave-one-hole-out cross-validation of each method.
    pub xval_ok: Option<CrossValidation>,
    pub xval_idw: Option<CrossValidation>,
    /// Search pass that estimated each block: 1 = the fitted ellipsoid,
    /// 2 = the wider second pass, 0 = kriging found too few data and the
    /// block keeps its inverse-distance grade (or is not estimated).
    pub pass: Vec<u8>,
    /// What supports each kriged block (E12); empty values elsewhere.
    pub support: Vec<Option<Support>>,
    /// The vein's share of each block (vein domain only).
    pub share: Vec<Option<f64>>,
    /// The top-cut on vein composites, g/t, when one applies (vein domain only).
    pub cap: Option<f64>,
    /// The weathering zones estimated apart (the zoned method with domain codes only).
    pub zones: Vec<String>,
    /// Density by domain from the `density` table (J6.5); None: one density.
    pub density: Option<DensityByDomain>,
}

/// Density by domain: the assays' domain codes, each one's measured core
/// pieces, and each block's domain.
#[derive(Debug, Clone)]
pub struct DensityByDomain {
    pub codes: Vec<String>,
    /// Core pieces measured in each domain.
    pub n: Vec<usize>,
    pub domains: estimate::Domains,
}

/// The spread of one core piece's density when a domain has only one, t/m³.
/// shortcut: an assumed piece-to-piece spread; take it from the company's own pieces once there are more.
pub const PIECE_SD: f64 = 0.1;

impl Model {
    /// Blocks estimated by each kriging pass, and those left to IDW.
    #[cfg(test)]
    pub fn pass_counts(&self) -> [usize; 3] {
        let mut c = [0; 3];
        for (p, g) in self.pass.iter().zip(&self.grades) {
            if g.is_some() {
                c[(*p as usize).min(2)] += 1;
            }
        }
        c
    }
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

/// The deepest hole the deck accepts. Deeper is a typo, and the 3-D trace
/// of a hole is one point every 5 m, so a depth of 1e9 would fill memory.
pub(crate) const MAX_HOLE_M: f64 = 5_000.0;

impl Project {
    /// True once the user has imported this table; the change log says so.
    pub fn is_yours(&self, table: &str) -> bool {
        self.log
            .entries()
            .iter()
            .any(|e| e.event.table == table && e.event.action.starts_with("import"))
    }

    /// A project from its parts, as read from a project file.
    pub fn from_parts(name: String, demo: bool, tables: Vec<Table>, log: ChangeLog) -> Self {
        Project {
            name,
            demo,
            tables,
            log,
            revision: 1,
            district: demo.then(|| District::new(sample::SEED)),
            model: Mutex::new(Vec::new()),
        }
    }

    /// The sample: the district's gold data, and the invented mine and
    /// rare-earth tables.
    pub fn demo() -> Self {
        let mut log = ChangeLog::default();
        let (mut tables, invented) = sample::tables();
        for t in &tables {
            let from = format!("sample district {} (simulated, scored)", sample::SEED);
            log.record(&t.name, "load", from, t.rows.len(), Some(t.sha256()), None);
        }
        for t in invented {
            let sha = Some(t.sha256());
            log.record(
                &t.name,
                "load",
                "demo (invented data)".into(),
                t.rows.len(),
                sha,
                None,
            );
            tables.push(t);
        }
        let name = format!("Sample district {}", sample::SEED);
        Project::from_parts(name, true, tables, log)
    }

    /// A new company's project: nothing loaded, nothing invented.
    pub fn company() -> Self {
        let name = "Your company".into();
        Project::from_parts(name, false, Vec::new(), ChangeLog::default())
    }

    /// Log a change to `table`, with the hash of the table as it now stands.
    pub fn record(&mut self, table: &str, action: &str, detail: String, rows: usize) {
        let sha = self.table(table).map(Table::sha256);
        self.log.record(table, action, detail, rows, sha, None);
    }

    /// Tables that differ from the hash logged with their last change, or
    /// that no change ever logged. Logs saved before the deck kept table
    /// hashes have none to compare, so their tables pass.
    pub fn unlogged(&self) -> Vec<&str> {
        self.tables
            .iter()
            .filter(|t| match self.log.last(&t.name) {
                None => true,
                Some(c) => c.table_sha256.as_ref().is_some_and(|h| *h != t.sha256()),
            })
            .map(|t| t.name.as_str())
            .collect()
    }

    /// Holes planned in the Exploration centre. The planned_holes table is the
    /// only copy, so a row the user deletes leaves every view.
    pub fn planned(&self) -> Vec<Planned> {
        let Some(t) = self.table("planned_holes") else {
            return Vec::new();
        };
        let (Some(i), Some(x), Some(y), Some(az), Some(dip), Some(len)) = (
            t.col("hole_id"),
            t.col("x"),
            t.col("y"),
            t.col("azimuth"),
            t.col("dip"),
            t.col("length"),
        ) else {
            return Vec::new();
        };
        t.rows
            .iter()
            .filter_map(|r| {
                Some(Planned {
                    id: r[i].clone(),
                    x: num(&r[x])?,
                    y: num(&r[y])?,
                    azimuth: num(&r[az])?,
                    dip: num(&r[dip])?,
                    length: num(&r[len])?,
                })
            })
            .collect()
    }

    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.name == name)
    }

    pub fn table_mut(&mut self, name: &str) -> Option<&mut Table> {
        self.tables.iter_mut().find(|t| t.name == name)
    }

    /// The settings the user saved from one page's form (table `settings`).
    pub fn saved(&self, page: &str) -> HashMap<String, String> {
        let Some(t) = self.table("settings") else {
            return HashMap::new();
        };
        let (Some(pg), Some(k), Some(v)) = (t.col("page"), t.col("key"), t.col("value")) else {
            return HashMap::new();
        };
        t.rows
            .iter()
            .filter(|r| r.get(pg).is_some_and(|x| x == page))
            .filter_map(|r| Some((r.get(k)?.clone(), r.get(v)?.clone())))
            .collect()
    }

    /// Replace one page's saved settings with these form fields, so a box the
    /// user unticked does not stay ticked. Returns how many were saved.
    pub fn save_settings(&mut self, page: &str, fields: &HashMap<String, String>) -> usize {
        const COLS: [&str; 3] = ["page", "key", "value"];
        let ok = |t: &Table| COLS.iter().all(|c| t.col(c).is_some());
        if !self.table("settings").is_some_and(ok) {
            self.tables.retain(|t| t.name != "settings");
            self.tables.push(Table::new(
                "settings",
                "Settings saved from the Processing pages",
                &COLS,
            ));
        }
        let t = self.table_mut("settings").expect("made above");
        let at = COLS.map(|c| t.col(c).expect("checked above"));
        t.rows.retain(|r| r.get(at[0]).is_none_or(|x| x != page));
        let mut kv: Vec<_> = fields
            .iter()
            .filter(|(k, _)| !["tab", "msg", "err"].contains(&k.as_str()))
            .collect();
        kv.sort();
        for (k, v) in &kv {
            let mut row = vec![String::new(); t.columns.len()];
            row[at[0]] = page.into();
            row[at[1]] = (*k).clone();
            row[at[2]] = (*v).clone();
            t.rows.push(row);
        }
        self.record(
            "settings",
            "import (saved from a form)",
            format!("{page} page"),
            kv.len(),
        );
        self.touch();
        kv.len()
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
            if !(0.0..=MAX_HOLE_M).contains(&v[5]) {
                issues.push(format!(
                    "{id}: depth {} m is outside 0–{MAX_HOLE_M} m; left out.",
                    v[5]
                ));
                continue;
            }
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
            for mut iv in intervals {
                // An overlap of float noise is closed, so compositing (which
                // allows none) does not reject the whole hole.
                if let Some(l) = clean.last() {
                    if iv.from < l.to && iv.from >= l.to - 1e-9 {
                        iv.from = l.to;
                    }
                }
                if iv.to <= iv.from || clean.last().is_some_and(|l: &Interval| iv.from < l.to) {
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

    /// The default block model (the vein domain), rebuilt only when the data changes.
    pub fn model(&self) -> Arc<Model> {
        self.model_with(Method::Vein)
    }

    /// The block model by a chosen method, rebuilt only when the data changes.
    pub fn model_with(&self, method: Method) -> Arc<Model> {
        let mut cache = self.model.lock().expect("model cache");
        cache.retain(|(rev, _, _)| *rev == self.revision);
        if let Some((_, _, m)) = cache.iter().find(|(_, k, _)| *k == method) {
            return m.clone();
        }
        let d = self.drilling();
        let mut m = build_model(&d, method);
        m.density = self.density_by_domain(&d, &m.blocks);
        let m = Arc::new(m);
        cache.push((self.revision, method, m.clone()));
        m
    }
}

/// The assays' domain codes, sorted, and each block's code: the nearest
/// hole's interval at the block's height. None without domain codes.
pub(crate) fn zones(d: &Drilling, b: &Blocks) -> Option<(Vec<String>, Vec<usize>)> {
    let mut codes: Vec<String> = d
        .holes
        .iter()
        .flat_map(|h| h.intervals.iter().map(|i| i.domain.clone()))
        .filter(|c| !c.is_empty())
        .collect();
    codes.sort();
    codes.dedup();
    if codes.is_empty() {
        return None;
    }
    let at = |c: &str| codes.iter().position(|x| x == c);
    // Each hole's domained intervals by height: (elevation of the middle, domain).
    let marks: Vec<(Xyz, Vec<(f64, usize)>)> = d
        .holes
        .iter()
        .map(|h| {
            let m = h
                .intervals
                .iter()
                .filter_map(|i| Some((h.hole.at((i.from + i.to) / 2.0).z, at(&i.domain)?)))
                .collect();
            (h.collar, m)
        })
        .filter(|(_, m): &(Xyz, Vec<(f64, usize)>)| !m.is_empty())
        .collect();
    // shortcut: the nearest collar in plan, then that hole's interval nearest in height; angled holes drift from their collar, so upgrade to the nearest interval in 3D if domains look patchy.
    let of_block: Vec<usize> = (0..b.len())
        .map(|k| {
            let (x, y, z) = b.centre(k);
            let near = marks.iter().min_by(|a, c| {
                let d2 = |p: &Xyz| (p.x - x).powi(2) + (p.y - y).powi(2);
                d2(&a.0).total_cmp(&d2(&c.0))
            });
            near.and_then(|(_, m)| {
                m.iter()
                    .min_by(|a, c| (a.0 - z).abs().total_cmp(&(c.0 - z).abs()))
            })
            .map_or(0, |&(_, k)| k)
        })
        .collect();
    Some((codes, of_block))
}

impl Project {
    /// J6.5: each domain's density from the `density` table (hole_id, from,
    /// to, density), and each block's domain. None without that table or
    /// without a `domain` column in the assays.
    fn density_by_domain(&self, d: &Drilling, b: &Blocks) -> Option<DensityByDomain> {
        let t = self.table("density")?;
        let (ch, cf, ct, cd) = (
            t.col("hole_id")?,
            t.col("from")?,
            t.col("to")?,
            t.col("density")?,
        );
        let (codes, of_block) = zones(d, b)?;
        let at = |c: &str| codes.iter().position(|x| x == c);
        let mut pieces: Vec<Vec<f64>> = vec![Vec::new(); codes.len()];
        for r in &t.rows {
            let (Some(from), Some(to), Some(v)) = (num(&r[cf]), num(&r[ct]), num(&r[cd])) else {
                continue;
            };
            let mid = (from + to) / 2.0;
            let k = d
                .holes
                .iter()
                .find(|h| h.id == r[ch])
                .and_then(|h| h.intervals.iter().find(|i| i.from <= mid && mid < i.to))
                .and_then(|i| at(&i.domain));
            if let Some(k) = k {
                pieces[k].push(v);
            }
        }
        let density = pieces
            .iter()
            .map(|xs| {
                let n = xs.len() as f64;
                (!xs.is_empty()).then(|| {
                    let mean = xs.iter().sum::<f64>() / n;
                    let sd = if xs.len() >= 2 {
                        (xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt()
                    } else {
                        PIECE_SD
                    };
                    (mean, sd / n.sqrt())
                })
            })
            .collect();
        Some(DensityByDomain {
            n: pieces.iter().map(Vec::len).collect(),
            codes,
            domains: estimate::Domains { of_block, density },
        })
    }
}

pub(crate) fn build_model(d: &Drilling, method: Method) -> Model {
    build_model_with(d, method, None)
}

/// The block model, on `fixed` instead of the fitted variogram when given:
/// how a what-if adds samples without refitting on predicted grades.
pub(crate) fn build_model_with(d: &Drilling, method: Method, fixed: Option<Variogram>) -> Model {
    build(d, method, fixed, true)
}

/// A composite at or above this grade is vein, g/t: the break-even cut-off
/// at the Processing defaults of 8 December 2026, at US$2,500/oz.
pub const VEIN_G_T: f64 = 0.46;

/// The top-cut: vein composites are capped at this percentile when their
/// coefficient of variation is above `TOP_CUT_CV` and there are enough of them.
pub const TOP_CUT_P: f64 = 0.975;
pub const TOP_CUT_CV: f64 = 1.2;
pub const TOP_CUT_MIN: usize = 20;

/// The cap for these grades, or None when they are too few or not skewed.
pub fn top_cut(grades: &[f64]) -> Option<f64> {
    let n = grades.len();
    if n < TOP_CUT_MIN {
        return None;
    }
    let mean = grades.iter().sum::<f64>() / n as f64;
    let sd = (grades.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
    if mean <= 0.0 || sd / mean <= TOP_CUT_CV {
        return None;
    }
    let mut v = grades.to_vec();
    v.sort_by(f64::total_cmp);
    Some(mine_deck_engines::economics::percentile(&v, TOP_CUT_P))
}

/// The block model; `cap` turns the vein domain's top-cut on (H14 scores it off too).
pub(crate) fn build(d: &Drilling, method: Method, fixed: Option<Variogram>, cap: bool) -> Model {
    let mut composites = Vec::new();
    let mut hole_of = Vec::new();
    let mut zone_of: Vec<&str> = Vec::new();
    for (hi, h) in d.holes.iter().enumerate() {
        if let Ok(cs) = composite(&h.intervals, COMPOSITE_M) {
            for c in cs.iter().filter(|c| c.sampled > 0.5) {
                let mid = (c.from + c.to) / 2.0;
                let p = h.hole.at(mid);
                // shortcut: a composite across a zone boundary takes its middle's zone; split composites at boundaries if contacts look smeared.
                zone_of.push(
                    h.intervals
                        .iter()
                        .find(|i| i.from <= mid && mid < i.to)
                        .map_or("", |i| i.domain.as_str()),
                );
                hole_of.push(hi);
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
    // E10: directional variograms and the anisotropy fitted from them (major axis along the
    // azimuth with the longest range). A geologist can still overrule it per
    // domain; the deck shows every direction so they can.
    let aniso = kriging::fit_anisotropic(&composites, LAG, N_LAGS);
    let variogram = fixed.unwrap_or(aniso.model);
    let search = krige_search(&variogram);
    let (xval_ok, xval_idw) = cross_validate(&composites, &hole_of, &variogram, search);
    let (mut share, mut top, mut zone_codes) = (vec![None; blocks.len()], None, Vec::new());
    let (grades, variance, pass, support) = match method {
        Method::Idw => (
            idw,
            vec![None; blocks.len()],
            vec![0; blocks.len()],
            vec![None; blocks.len()],
        ),
        Method::Kriging => krige(&blocks, &composites, &hole_of, &variogram, &idw, search),
        Method::Vein | Method::Zoned => {
            // The indicator variogram and the top-cut come from every composite, so a thin zone needs no fit of its own.
            let (mi, cut) = vein_fit(&composites, cap);
            top = cut;
            let zoned = (method == Method::Zoned)
                .then(|| zones(d, &blocks))
                .flatten();
            match zoned {
                None => {
                    let ok = krige(&blocks, &composites, &hole_of, &variogram, &idw, search);
                    let v = vein(
                        &blocks,
                        &composites,
                        &hole_of,
                        &variogram,
                        &mi,
                        &ok.0,
                        search,
                        top,
                    );
                    share = v.1;
                    (v.0, ok.1, ok.2, ok.3)
                }
                Some((codes, zone)) => {
                    zone_codes.clone_from(&codes);
                    let mut out = (
                        vec![None; blocks.len()],
                        vec![None; blocks.len()],
                        vec![0; blocks.len()],
                        vec![None; blocks.len()],
                    );
                    for (k, code) in codes.iter().enumerate() {
                        let (pts, holes): (Vec<Point>, Vec<usize>) = composites
                            .iter()
                            .zip(&hole_of)
                            .zip(&zone_of)
                            .filter(|(_, z)| **z == code.as_str())
                            .map(|((p, h), _)| (*p, *h))
                            .unzip();
                        // The zone's own inverse distance picks the blocks to estimate: a zone with too few samples leaves its blocks empty rather than take other zones' grade.
                        let own = estimate::idw(&blocks, &pts, &IDW, surface);
                        let foot: Vec<Option<f64>> = (0..blocks.len())
                            .map(|n| own[n].filter(|_| zone[n] == k))
                            .collect();
                        let ok = krige(&blocks, &pts, &holes, &variogram, &foot, search);
                        let v = vein(&blocks, &pts, &holes, &variogram, &mi, &ok.0, search, top);
                        for n in (0..blocks.len()).filter(|&n| foot[n].is_some()) {
                            (out.0[n], out.1[n], out.2[n], out.3[n], share[n]) =
                                (v.0[n], ok.1[n], ok.2[n], ok.3[n], v.1[n]);
                        }
                    }
                    out
                }
            }
        }
    };
    Model {
        method,
        blocks,
        grades,
        variance,
        composites,
        composite_grades,
        variogram,
        aniso,
        xval_ok,
        xval_idw,
        pass,
        support,
        share,
        cap: top,
        zones: zone_codes,
        density: None,
    }
}

/// The vein domain on kriging's blocks: grade = share × vein grade +
/// (1 − share) × grade of the rock around it. Blocks kriging left alone stay
/// so; the search pass, variance and support stay kriging's, so the
/// classes do not move. Returns grades, shares and the top-cut.
/// The vein domain's indicator variogram, and its top-cut when `cap` is on.
fn vein_fit(pts: &[Point], cap: bool) -> (Variogram, Option<f64>) {
    let ind: Vec<Point> = pts
        .iter()
        .map(|p| Point {
            grade: if p.grade >= VEIN_G_T { 1.0 } else { 0.0 },
            ..*p
        })
        .collect();
    let vein: Vec<f64> = pts
        .iter()
        .map(|p| p.grade)
        .filter(|&g| g >= VEIN_G_T)
        .collect();
    (
        kriging::fit_anisotropic(&ind, LAG, N_LAGS).model,
        if cap { top_cut(&vein) } else { None },
    )
}

#[allow(clippy::too_many_arguments)]
fn vein(
    blocks: &Blocks,
    pts: &[Point],
    hole_of: &[usize],
    m: &Variogram,
    mi: &Variogram,
    ok: &[Option<f64>],
    radius: f64,
    top: Option<f64>,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let flag = |p: &Point| p.grade >= VEIN_G_T;
    let ind: Vec<Point> = pts
        .iter()
        .map(|p| Point {
            grade: if flag(p) { 1.0 } else { 0.0 },
            ..*p
        })
        .collect();
    let (share, _, sp, _) = krige(blocks, &ind, hole_of, mi, ok, krige_search(mi));
    let part = |inside: bool| -> (Vec<Point>, Vec<usize>) {
        pts.iter()
            .zip(hole_of)
            .filter(|(p, _)| flag(p) == inside)
            .map(|(p, h)| (*p, *h))
            .unzip()
    };
    let (mut vp, vh) = part(true);
    let (rp, rh) = part(false);
    if let Some(c) = top {
        vp.iter_mut().for_each(|p| p.grade = p.grade.min(c));
    }
    let (gv, _, pv, _) = krige(blocks, &vp, &vh, m, ok, radius);
    let (gr, _, pr, _) = krige(blocks, &rp, &rh, m, ok, radius);
    let mut grades = ok.to_vec();
    let mut shares = vec![None; blocks.len()];
    for n in 0..blocks.len() {
        if ok[n].is_none() {
            continue;
        }
        // No vein kriged here: none of it, or none of the rock around it.
        let s = if sp[n] == 0 || pv[n] == 0 {
            0.0
        } else if pr[n] == 0 {
            1.0
        } else {
            share[n].unwrap_or(0.0).clamp(0.0, 1.0)
        };
        shares[n] = Some(s);
        let (v, r) = (gv[n].unwrap_or(0.0), gr[n].unwrap_or(0.0));
        if s > 0.0 || pr[n] > 0 {
            grades[n] = Some(s * v + (1.0 - s) * r);
        }
    }
    (grades, shares)
}

/// Kriging search radius in anisotropic distance: the ellipsoid holds the
/// same volume as IDW's 55 m sphere.
pub fn krige_search(m: &Variogram) -> f64 {
    IDW.radius / (m.minor_ratio * m.vert_ratio).cbrt()
}

/// The second search pass: twice the first, and never narrower than IDW's
/// sphere along any axis, so every block IDW reaches is kriged.
pub fn second_pass(m: &Variogram, first: f64) -> f64 {
    (2.0 * first).max(IDW.radius / m.minor_ratio.min(m.vert_ratio).min(1.0))
}

/// Ordinary kriging in two passes: the fitted ellipsoid, then a wider one
/// where the first finds fewer than two composites from at least two holes.
fn krige_two_pass(
    near: &[Point],
    hole: &[usize],
    (x, y, z): (f64, f64, f64),
    m: &Variogram,
    passes: [&kriging::Search; 2],
) -> Option<(kriging::Krige, u8)> {
    // Nearest first, at most MAX_PER_HOLE from any one hole, so the
    // neighbourhood spans holes instead of one hole's down-hole string.
    let mut order: Vec<(usize, f64)> = near
        .iter()
        .enumerate()
        .map(|(i, p)| (i, m.dist(p.x - x, p.y - y, p.z - z)))
        .collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (k, s) in passes.iter().enumerate() {
        let mut per: std::collections::HashMap<usize, usize> = Default::default();
        let mut pick = Vec::new();
        for &(i, d) in &order {
            if d > s.radius || pick.len() == s.max {
                break;
            }
            let c = per.entry(hole[i]).or_default();
            if *c < MAX_PER_HOLE {
                *c += 1;
                pick.push(near[i]);
            }
        }
        let holes = per.len();
        if holes >= 2 || (k == 1 && pick.len() >= 2) {
            let wide = kriging::Search {
                radius: f64::INFINITY,
                ..(*s).clone()
            };
            if let Some(r) = kriging::krige_at(&pick, x, y, z, m, &wide) {
                return Some((r, k as u8 + 1));
            }
        }
    }
    None
}

/// Most composites taken from one hole for one estimate.
pub const MAX_PER_HOLE: usize = 8;

/// Composites bucketed on a plan grid of `cell` metres.
struct Buckets {
    cell: f64,
    map: std::collections::HashMap<(i64, i64), Vec<usize>>,
}

impl Buckets {
    fn new(pts: &[Point], cell: f64) -> Self {
        let mut map: std::collections::HashMap<(i64, i64), Vec<usize>> = Default::default();
        for (i, p) in pts.iter().enumerate() {
            map.entry(((p.x / cell).floor() as i64, (p.y / cell).floor() as i64))
                .or_default()
                .push(i);
        }
        Buckets { cell, map }
    }

    fn near(&self, x: f64, y: f64, out: &mut Vec<usize>) {
        out.clear();
        let (cx, cy) = (
            (x / self.cell).floor() as i64,
            (y / self.cell).floor() as i64,
        );
        for i in -1..=1 {
            for j in -1..=1 {
                if let Some(v) = self.map.get(&(cx + i, cy + j)) {
                    out.extend_from_slice(v);
                }
            }
        }
    }
}

/// Inverse distance squared at a point from candidate composites.
fn idw_at(pts: &[Point], x: f64, y: f64, z: f64) -> Option<f64> {
    let mut near: Vec<(f64, f64)> = pts
        .iter()
        .map(|p| {
            (
                ((p.x - x).powi(2) + (p.y - y).powi(2) + ((p.z - z) * IDW.z_scale).powi(2)).sqrt(),
                p.grade,
            )
        })
        .filter(|(d, _)| *d <= IDW.radius)
        .collect();
    if near.len() < IDW.min_points {
        return None;
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(IDW.max_points);
    let (mut w, mut g) = (0.0, 0.0);
    for (d, v) in near {
        let k = d.max(1e-6).powf(-IDW.power);
        w += k;
        g += k * v;
    }
    Some(g / w)
}

/// Leave-one-hole-out cross-validation of kriging and IDW: every composite
/// is estimated from the composites of the other holes only.
fn cross_validate(
    pts: &[Point],
    hole_of: &[usize],
    m: &Variogram,
    radius: f64,
) -> (Option<CrossValidation>, Option<CrossValidation>) {
    let wide = second_pass(m, radius);
    let b = Buckets::new(pts, wide.max(IDW.radius));
    let search = kriging::Search {
        max: IDW.max_points,
        radius,
        disc: vec![(0.0, 0.0, 0.0)],
    };
    let search2 = kriging::Search {
        radius: wide,
        ..search.clone()
    };
    let mut idx = Vec::new();
    let mut ok = Vec::with_capacity(pts.len());
    let mut iw = Vec::with_capacity(pts.len());
    for (i, p) in pts.iter().enumerate() {
        b.near(p.x, p.y, &mut idx);
        let keep: Vec<usize> = idx
            .iter()
            .copied()
            .filter(|&k| hole_of[k] != hole_of[i])
            .collect();
        let others: Vec<Point> = keep.iter().map(|&k| pts[k]).collect();
        let holes: Vec<usize> = keep.iter().map(|&k| hole_of[k]).collect();
        ok.push(
            krige_two_pass(&others, &holes, (p.x, p.y, p.z), m, [&search, &search2])
                .map(|(k, _)| k.est.max(0.0)),
        );
        iw.push(idw_at(&others, p.x, p.y, p.z));
    }
    // Score both on the same data: those both methods could estimate.
    let both: Vec<usize> = (0..pts.len())
        .filter(|&i| ok[i].is_some() && iw[i].is_some())
        .collect();
    let truth: Vec<f64> = both.iter().map(|&i| pts[i].grade).collect();
    let pick = |v: &[Option<f64>]| both.iter().map(|&i| v[i]).collect::<Vec<_>>();
    (
        kriging::cross_validation(&truth, &pick(&ok)),
        kriging::cross_validation(&truth, &pick(&iw)),
    )
}

/// Krige the blocks IDW could estimate (the same footprint), so the two
/// methods are compared on the same volume. Returns grades, kriging
/// variance and the pass that estimated each block.
fn krige(
    blocks: &Blocks,
    pts: &[Point],
    hole_of: &[usize],
    m: &Variogram,
    footprint: &[Option<f64>],
    radius: f64,
) -> (
    Vec<Option<f64>>,
    Vec<Option<f64>>,
    Vec<u8>,
    Vec<Option<Support>>,
) {
    let wide = second_pass(m, radius);
    let b = Buckets::new(pts, wide.max(IDW.radius));
    let search = kriging::Search {
        max: IDW.max_points,
        radius,
        disc: kriging::discretise(blocks.dx, blocks.dy, blocks.dz, 2, 2, 2),
    };
    let search2 = kriging::Search {
        radius: wide,
        ..search.clone()
    };
    let mut idx = Vec::new();
    let mut grades = Vec::with_capacity(blocks.len());
    let mut variance = Vec::with_capacity(blocks.len());
    let mut pass = Vec::with_capacity(blocks.len());
    let mut support = Vec::with_capacity(blocks.len());
    for (n, f) in footprint.iter().enumerate() {
        if f.is_none() {
            grades.push(None);
            variance.push(None);
            pass.push(0);
            support.push(None);
            continue;
        }
        let (x, y, z) = blocks.centre(n);
        b.near(x, y, &mut idx);
        let near: Vec<Point> = idx.iter().map(|&k| pts[k]).collect();
        let holes: Vec<usize> = idx.iter().map(|&k| hole_of[k]).collect();
        match krige_two_pass(&near, &holes, (x, y, z), m, [&search, &search2]) {
            Some((k, p)) => {
                support.push(Some(Support {
                    slope: k.slope,
                    reach: reach(pts, hole_of, (x, y, z)),
                    wide: p == 2,
                }));
                grades.push(Some(k.est.max(0.0)));
                variance.push(Some(k.variance));
                pass.push(p);
            }
            None => {
                grades.push(*f);
                variance.push(None);
                pass.push(0);
                support.push(None);
            }
        }
    }
    (grades, variance, pass, support)
}

/// Distance to the nearest sample of each of the three nearest holes, m.
/// `hole` runs in order: a hole's samples are next to each other.
fn reach(pts: &[Point], hole: &[usize], (x, y, z): (f64, f64, f64)) -> [f64; 3] {
    let mut out = [f64::INFINITY; 3];
    let mut best = f64::INFINITY;
    for (i, p) in pts.iter().enumerate() {
        best = best.min((p.x - x).powi(2) + (p.y - y).powi(2) + (p.z - z).powi(2));
        if hole.get(i + 1) != Some(&hole[i]) {
            // The hole is done: slot its nearest sample in.
            let mut d = best.sqrt();
            for slot in &mut out {
                if d < *slot {
                    std::mem::swap(slot, &mut d);
                }
            }
            best = f64::INFINITY;
        }
    }
    out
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

/// What the server holds: the company's own project and the sample district.
/// Pages read whichever is open; imports always go to the company.
pub struct Desk {
    pub company: Project,
    pub sample: Project,
    pub on_sample: bool,
}

/// A new company, with the sample district one click away.
impl Default for Desk {
    fn default() -> Self {
        Desk {
            company: Project::company(),
            sample: Project::demo(),
            on_sample: false,
        }
    }
}

impl Desk {
    /// The company's project, opened, for a change that must be the company's.
    pub fn company_mut(&mut self) -> &mut Project {
        self.on_sample = false;
        &mut self.company
    }
}

impl std::ops::Deref for Desk {
    type Target = Project;
    fn deref(&self) -> &Project {
        if self.on_sample {
            &self.sample
        } else {
            &self.company
        }
    }
}

impl std::ops::DerefMut for Desk {
    fn deref_mut(&mut self) -> &mut Project {
        if self.on_sample {
            &mut self.sample
        } else {
            &mut self.company
        }
    }
}

#[cfg(test)]
mod support_tests {
    use super::*;

    #[test]
    fn reach_takes_each_holes_nearest_sample() {
        let at = |x: f64| Point {
            x,
            y: 0.0,
            z: 0.0,
            grade: 1.0,
        };
        let pts = [at(90.0), at(30.0), at(40.0), at(20.0), at(10.0)];
        let from = (0.0, 0.0, 0.0);
        assert_eq!(reach(&pts, &[0, 0, 1, 2, 3], from), [10.0, 20.0, 30.0]);
        assert_eq!(
            reach(&pts[..2], &[0, 0], from),
            [30.0, f64::INFINITY, f64::INFINITY]
        );
    }

    #[test]
    fn a_collar_depth_out_of_range_is_left_out_with_an_issue() {
        let mut p = Project::demo();
        let t = p.table_mut("collars").unwrap();
        let (k, id) = (t.col("depth").unwrap(), t.col("hole_id").unwrap());
        t.rows[0][k] = "1e9".into();
        t.rows[1][k] = "-5".into();
        let (a, b) = (t.rows[0][id].clone(), t.rows[1][id].clone());
        let d = p.drilling();
        assert!(d.holes.iter().all(|h| h.id != a && h.id != b));
        assert!(
            d.issues
                .iter()
                .any(|i| i.contains(&a) && i.contains("depth")),
            "{:?}",
            d.issues
        );
        assert!(d.holes.iter().all(|h| h.depth <= MAX_HOLE_M));
    }

    #[test]
    fn an_overlap_of_float_noise_does_not_drop_the_hole_from_the_model() {
        let mut p = Project::demo();
        let t = p.table_mut("assays").unwrap();
        let (h, f, to) = (
            t.col("hole_id").unwrap(),
            t.col("from").unwrap(),
            t.col("to").unwrap(),
        );
        let id = t.rows[0][h].clone();
        let mut rows: Vec<usize> = (0..t.rows.len()).filter(|&i| t.rows[i][h] == id).collect();
        rows.sort_by(|&a, &b| {
            num(&t.rows[a][f])
                .unwrap()
                .total_cmp(&num(&t.rows[b][f]).unwrap())
        });
        let end = num(&t.rows[rows[0]][to]).unwrap();
        t.rows[rows[1]][f] = format!("{:.12}", end - 5e-10);
        let d = p.drilling();
        let hole = d
            .holes
            .iter()
            .find(|x| x.id == id)
            .expect("the hole is kept");
        assert!(composite(&hole.intervals, COMPOSITE_M).is_ok());
    }

    #[test]
    fn only_second_pass_blocks_are_marked_wide() {
        let m = Project::demo().model();
        assert!(m.support.iter().flatten().any(|s| s.wide));
        for (s, pass) in m.support.iter().zip(&m.pass) {
            assert_eq!(s.map(|s| s.wide), (*pass > 0).then_some(*pass == 2));
        }
    }
}

#[cfg(test)]
mod desk_tests {
    use super::*;

    #[test]
    fn every_logged_change_holds_the_table_hash_and_an_import_the_file_hash() {
        use crate::store::sha256_hex;
        let mut p = Project::company();
        let file = "hole_id,from,to,au_ppm\nA,0,1,2.5\n";
        crate::data::import(&mut p, "assays", "replace", file).unwrap();
        let e = &p.log.entries().last().unwrap().event;
        let csv = p.table("assays").unwrap().to_csv();
        assert_eq!(
            e.table_sha256.as_deref(),
            Some(sha256_hex(csv.as_bytes()).as_str())
        );
        assert_eq!(
            e.file_sha256.as_deref(),
            Some(sha256_hex(file.as_bytes()).as_str())
        );
        assert!(p.unlogged().is_empty());
        // A logged edit records the table as it now stands.
        p.save_settings("gold", &[("price".to_string(), "2000".to_string())].into());
        let settings = p.table("settings").unwrap().sha256();
        assert_eq!(p.log.last("settings").unwrap().table_sha256, Some(settings));
        assert!(p.unlogged().is_empty());
        // A table no change ever logged shows.
        p.tables.push(Table::new("rock", "", &["x"]));
        assert_eq!(p.unlogged(), ["rock"]);
        p.tables.pop();
        // A change that skips the log shows.
        p.table_mut("assays").unwrap().rows[0][3] = "25".into();
        assert_eq!(p.unlogged(), ["assays"]);
    }

    #[test]
    fn the_sample_matches_its_log() {
        assert!(Project::demo().unlogged().is_empty());
    }

    #[test]
    fn a_new_company_starts_with_nothing_invented() {
        let p = Project::company();
        assert!(!p.demo);
        assert!(p.tables.is_empty() && p.log.entries().is_empty());
    }

    #[test]
    fn imports_go_to_the_company_even_from_the_sample() {
        let mut d = Desk {
            on_sample: true,
            ..Desk::default()
        };
        assert!(d.demo, "the sample is the active project");
        let csv = "sample_id,x,y,au_ppb\nS1,0,0,5\n";
        crate::data::import(d.company_mut(), "soil", "replace", csv).expect("imports");
        assert!(!d.on_sample && !d.demo, "the company is active again");
        assert_eq!(d.tables.len(), 1, "no sample table came with it");
        assert!(d.sample.table("soil").is_some_and(|t| t.rows.len() > 1));
        assert!(!d.sample.is_yours("soil"), "the sample is untouched");
    }
}

#[cfg(test)]
mod vein_tests {
    use super::*;

    #[test]
    fn the_top_cut_caps_only_many_skewed_grades() {
        let mut g = vec![1.0; 39];
        g.push(100.0);
        let mut s = g.clone();
        s.sort_by(f64::total_cmp);
        let p = mine_deck_engines::economics::percentile(&s, TOP_CUT_P);
        assert_eq!(top_cut(&g), Some(p));
        assert!(p < 100.0);
        assert_eq!(top_cut(&g[21..]), None, "too few");
        let even: Vec<f64> = (1..=40).map(f64::from).collect();
        assert_eq!(top_cut(&even), None, "not skewed");
    }

    /// Nine vertical holes 30 m apart through a flat vein 10 m thick.
    fn flat_vein(vein: f64, rock: f64) -> (Blocks, Vec<Point>, Vec<usize>) {
        let (mut pts, mut hole) = (Vec::new(), Vec::new());
        for h in 0..9u32 {
            for k in 0..50 {
                let z = 1.0 + 2.0 * f64::from(k);
                hole.push(h as usize);
                pts.push(Point {
                    x: 30.0 * f64::from(h % 3),
                    y: 30.0 * f64::from(h / 3),
                    z,
                    grade: if (40.0..50.0).contains(&z) {
                        vein
                    } else {
                        rock
                    },
                });
            }
        }
        let b = Blocks {
            x0: -20.0,
            y0: -20.0,
            z0: 0.0,
            dx: 20.0,
            dy: 20.0,
            dz: 10.0,
            nx: 5,
            ny: 5,
            nz: 10,
        };
        (b, pts, hole)
    }

    fn run(
        b: &Blocks,
        pts: &[Point],
        hole: &[usize],
        cap: bool,
    ) -> (Vec<f64>, Vec<f64>, Option<f64>) {
        let m = kriging::fit_anisotropic(pts, LAG, N_LAGS).model;
        let ok = vec![Some(0.0); b.len()];
        let (mi, top) = vein_fit(pts, cap);
        let (g, s) = vein(b, pts, hole, &m, &mi, &ok, krige_search(&m), top);
        (
            g.into_iter().flatten().collect(),
            s.into_iter().flatten().collect(),
            top,
        )
    }

    #[test]
    fn the_vein_domain_mixes_vein_and_rock_by_the_vein_s_share() {
        let (b, pts, hole) = flat_vein(4.0, 0.1);
        let (g, s, top) = run(&b, &pts, &hole, true);
        assert_eq!((g.len(), s.len(), top), (b.len(), b.len(), None));
        // Kriging a constant gives the constant: 4 in the vein, 0.1 around it.
        for (g, s) in g.iter().zip(&s) {
            assert!((0.0..=1.0).contains(s));
            assert!((g - (s * 4.0 + (1.0 - s) * 0.1)).abs() < 1e-9, "{g} {s}");
        }
        // The share is the 0/1 vein flags kriged on their own variogram.
        let ind: Vec<Point> = pts
            .iter()
            .map(|p| Point {
                grade: if p.grade >= VEIN_G_T { 1.0 } else { 0.0 },
                ..*p
            })
            .collect();
        let mi = kriging::fit_anisotropic(&ind, LAG, N_LAGS).model;
        let ok = vec![Some(0.0); b.len()];
        let (want, ..) = krige(&b, &ind, &hole, &mi, &ok, krige_search(&mi));
        for (s, w) in s.iter().zip(&want) {
            assert_eq!(*s, w.unwrap().clamp(0.0, 1.0));
        }
        let layer = |k: usize| s[k * 25 + 12];
        assert!(
            layer(0) < 0.05 && layer(4) > 0.5,
            "{} {}",
            layer(0),
            layer(4)
        );
        // All vein, or no vein: one side alone sets every block.
        let (g, s, _) = run(&b, &flat_vein(4.0, 4.0).1, &hole, true);
        assert!(s.iter().all(|s| *s == 1.0) && g.iter().all(|g| (g - 4.0).abs() < 1e-9));
        let (g, s, _) = run(&b, &flat_vein(0.1, 0.1).1, &hole, true);
        assert!(s.iter().all(|s| *s == 0.0) && g.iter().all(|g| (g - 0.1).abs() < 1e-9));
    }

    #[test]
    fn the_top_cut_caps_the_vein_composites_it_estimates_from() {
        let (b, mut pts, hole) = flat_vein(4.0, 0.1);
        assert_eq!(pts[22].grade, 4.0);
        pts[22].grade = 200.0;
        let (g, _, top) = run(&b, &pts, &hole, true);
        let cap = top.expect("skewed vein grades are capped");
        assert!(cap < 200.0 && g.iter().all(|g| *g <= cap * 1.05), "{cap}");
        let (g, _, top) = run(&b, &pts, &hole, false);
        assert!(top.is_none() && g.iter().any(|g| *g > cap * 1.05));
    }

    #[test]
    fn the_vein_domain_keeps_kriging_s_classes_and_mixes_each_block() {
        let p = Project::demo();
        let (ok, v) = (p.model_with(Method::Kriging), p.model());
        let q = |v: &str| Method::from_query(Some(&v.to_string()));
        assert_eq!(
            (q("vein"), q("ok"), q("idw")),
            (Method::Vein, Method::Kriging, Method::Idw)
        );
        assert_eq!(Method::from_query(None), Method::Vein, "the default");
        assert_eq!(
            (&v.blocks, &v.variance, &v.pass, &v.support, &v.variogram),
            (
                &ok.blocks,
                &ok.variance,
                &ok.pass,
                &ok.support,
                &ok.variogram
            )
        );
        assert!(ok.share.iter().all(Option::is_none) && ok.cap.is_none());
        assert_eq!(
            v.share.iter().map(Option::is_some).collect::<Vec<_>>(),
            ok.grades.iter().map(Option::is_some).collect::<Vec<_>>()
        );
        let s: Vec<f64> = v.share.iter().flatten().copied().collect();
        assert!(s.iter().all(|s| (0.0..=1.0).contains(s)));
        assert!(s.iter().any(|s| *s > 0.0 && *s < 1.0));
        // A block with no vein takes the rock around it: below the vein grade.
        for (g, s) in v.grades.iter().zip(&v.share) {
            if *s == Some(0.0) {
                assert!(g.unwrap() < VEIN_G_T, "{g:?}");
            }
        }
        // The vein and the rock bound the mix, so no block beats the richest vein composite.
        let top = v.composites.iter().map(|c| c.grade).fold(0.0, f64::max);
        assert!(v.grades.iter().flatten().all(|g| *g <= top));
        assert_ne!(v.grades, ok.grades);
    }
}

#[cfg(test)]
mod density_tests {
    use super::*;

    /// Oxide blocks whose grade moves when fresh rock's vein grades double,
    /// and the oxide blocks estimated. The indicators do not move, and the
    /// variogram is fixed.
    fn oxide_moves(d: &Drilling, method: Method, v: Variogram) -> (usize, usize) {
        let mut richer = d.clone();
        for h in &mut richer.holes {
            for i in h
                .intervals
                .iter_mut()
                .filter(|i| i.domain == "FR" && i.grade >= VEIN_G_T)
            {
                i.grade *= 2.0;
            }
        }
        let (a, b) = (
            build(d, method, Some(v), false),
            build(&richer, method, Some(v), false),
        );
        let (codes, zone) = zones(d, &a.blocks).expect("zones");
        let ox = codes.iter().position(|c| c == "OX").expect("oxide");
        let oxide: Vec<usize> = (0..a.blocks.len())
            .filter(|&n| zone[n] == ox && a.grades[n].is_some())
            .collect();
        let moved = oxide
            .iter()
            .filter(|&&n| (a.grades[n].unwrap() - b.grades[n].unwrap_or(0.0)).abs() > 1e-9)
            .count();
        (moved, oxide.len())
    }

    /// E42 by weathering zone: a hard boundary. Fresh rock's vein grades do
    /// not reach an oxide block in the zoned method; they do in the vein domain.
    #[test]
    fn the_zoned_vein_domain_keeps_each_zone_to_its_own_samples() {
        let p = Project::demo();
        let (d, v) = (p.drilling(), p.model().variogram);
        assert!(
            oxide_moves(&d, Method::Vein, v).0 > 0,
            "the vein domain carries fresh grade into oxide"
        );
        assert_eq!(oxide_moves(&d, Method::Zoned, v).0, 0);
        // Oxide logged on one composite's length only: too few samples to estimate. The
        // oxide blocks stay empty rather than take other zones' grade.
        let mut one = d.clone();
        let keep = one
            .holes
            .iter()
            .position(|h| h.intervals.iter().any(|i| i.domain == "OX"))
            .expect("a hole in oxide");
        let first = one.holes[keep]
            .intervals
            .iter()
            .find(|i| i.domain == "OX")
            .expect("oxide")
            .from;
        let c = (first / COMPOSITE_M).ceil() * COMPOSITE_M;
        for (k, h) in one.holes.iter_mut().enumerate() {
            for i in h.intervals.iter_mut().filter(|i| i.domain == "OX") {
                if k != keep || i.from < c || i.to > c + COMPOSITE_M {
                    i.domain = "TR".into();
                }
            }
        }
        assert_eq!(oxide_moves(&one, Method::Zoned, v), (0, 0));
    }

    /// Without domain codes the zoned method is the vein domain.
    #[test]
    fn without_domain_codes_the_zoned_method_is_the_vein_domain() {
        let mut d = Project::demo().drilling();
        for h in &mut d.holes {
            h.intervals.iter_mut().for_each(|i| i.domain.clear());
        }
        assert_eq!(
            build(&d, Method::Zoned, None, true).grades,
            build(&d, Method::Vein, None, true).grades
        );
    }

    /// J6.5: core pieces give each domain its density, and each block takes
    /// the domain of the nearest hole's interval at its height.
    #[test]
    fn density_pieces_size_each_domain() {
        let demo = Project::demo();
        let mut p = Project::company();
        for t in ["collars", "surveys", "assays"] {
            let csv = demo.table(t).expect(t).to_csv();
            crate::data::import(&mut p, t, "replace", &csv).unwrap();
        }
        let before = p.model();
        assert!(before.density.is_none(), "no density table: one density");
        let d = p.drilling();
        let h = d
            .holes
            .iter()
            .find(|h| {
                ["OX", "FR"]
                    .iter()
                    .all(|c| h.intervals.iter().any(|i| i.domain == *c))
            })
            .expect("a hole through oxide into fresh rock");
        let ox: Vec<&Interval> = h
            .intervals
            .iter()
            .filter(|i| i.domain == "OX")
            .take(2)
            .collect();
        // A fresh interval from the middle of the fresh zone, away from its boundary.
        let frs: Vec<&Interval> = h.intervals.iter().filter(|i| i.domain == "FR").collect();
        let fr = frs[frs.len() / 2];
        let csv = format!(
            "hole_id,from,to,density\n{id},{},{},1.9\n{id},{},{},2.1\n{id},{},{},2.8\n",
            ox[0].from,
            ox[0].to,
            ox[1].from,
            ox[1].to,
            fr.from,
            fr.to,
            id = h.id
        );
        crate::data::import(&mut p, "density", "replace", &csv).unwrap();
        let m = p.model();
        let dd = m.density.as_ref().expect("density by domain");
        let at = |c: &str| dd.codes.iter().position(|x| x == c).expect(c);
        let (mean, se) = dd.domains.density[at("OX")].expect("oxide measured");
        assert!((mean - 2.0).abs() < 1e-9 && dd.n[at("OX")] == 2, "{mean}");
        assert!((se - 0.1).abs() < 1e-9, "sd 0.141 over root 2: {se}");
        assert_eq!(dd.domains.density[at("FR")].map(|x| x.0), Some(2.8));
        assert!(
            dd.domains.density[at("TR")].is_none(),
            "transition not measured"
        );
        // The block holding the first oxide piece is oxide; the fresh one, fresh.
        let block = |iv: &Interval| {
            let c = h.hole.at((iv.from + iv.to) / 2.0);
            let b = &m.blocks;
            let ijk = |v: f64, o: f64, s: f64| ((v - o) / s).floor() as usize;
            b.index(
                ijk(c.x, b.x0, b.dx),
                ijk(c.y, b.y0, b.dy),
                ijk(c.z, b.z0, b.dz),
            )
        };
        assert_eq!(dd.domains.of_block[block(ox[0])], at("OX"));
        assert_eq!(dd.domains.of_block[block(fr)], at("FR"));
        // The realisations follow: the same model at one density gives other tonnes.
        let t = |m: &Model| crate::exploration::realisations(m, 0.5, 2.6, 0.08, 0.15)[0].tonnes;
        assert_ne!(t(&m), t(&before));
    }
}
