//! Proof C: synthetic twins.
//!
//! Each twin is a simulated deposit whose true grade is known in every cell.
//! It is drilled twice, once on a regular grid and once by E7's where-next
//! score, with the same start holes, the same assay values and the same
//! decision rule. The proof reports how many holes each strategy needs to
//! reach a go or stop call, how often that call is wrong against the twin's
//! true NPV, and how many holes the VOI plan saves. It has no pass mark: the
//! result is reported with its confidence band, whatever it is.
//!
//! Every setting is read from the frozen pre-registration, whose hash is
//! pinned here.
//!
//! Version 1 read ore from the kriged grades as they are. Kriging smooths
//! away rich cells, so gold calls stopped almost every economic twin.
//! Version 2, frozen after that result, reads each kriged cell as a
//! lognormal grade with the kriging sd, and runs on version 1's twins and on
//! fresh twins. Version 3, frozen after version 2's result, picks VOI holes
//! that most cut the area mean's kriging variance, the preposterior answer
//! for version 2's one-factor call.
//!
//! What it does not do: the twins come from the same prior and variogram the
//! decision uses, which is the best case for both strategies; a hole gives
//! one grade for its cell, with no depth and no pit shell; version 2's
//! lognormal cell approximates conditional simulation, which E10 does not
//! yet do.

use mine_deck_platform::SplitMix64;
use serde_json::Value;

use crate::economics::{self, Year};
use crate::estimate::Point;
use crate::kriging::{self, Search, Variogram};
use crate::voi;

/// The frozen pre-registration.
pub const PREREGISTRATION: &str = include_str!("../fixtures/twins/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "cdb7dfbd4ea1c4a2";

/// Version 2, frozen after version 1's result was seen: the call reads each
/// kriged cell as a lognormal grade.
pub const PREREGISTRATION_V2: &str = include_str!("../fixtures/twins/preregistration_v2.json");

/// Version 2's revision hash at freezing.
pub const FROZEN_HASH_V2: &str = "a6b78a59ff170295";

/// Version 3, frozen after version 2's result was seen: VOI holes cut the
/// area mean's kriging variance.
pub const PREREGISTRATION_V3: &str = include_str!("../fixtures/twins/preregistration_v3.json");

/// Version 3's revision hash at freezing.
pub const FROZEN_HASH_V3: &str = "1af33c340060bc64";

/// The result of `mine-deck twins v1`, saved once and pinned.
pub const RESULT: &str = include_str!("../fixtures/twins/result.json");

/// The result of `mine-deck twins v2`, saved once and pinned.
pub const RESULT_V2: &str = include_str!("../fixtures/twins/result_v2.json");

/// The result of `mine-deck twins` (version 3), saved once and pinned.
pub const RESULT_V3: &str = include_str!("../fixtures/twins/result_v3.json");

/// Cells per side of the square.
pub const N: usize = 40;

/// Cell size, m.
pub const CELL: f64 = 25.0;

/// One mineral's twin settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Mineral {
    /// "gold" or "ree".
    pub name: String,
    /// Seed of twin 0; twin i mixes i into it.
    pub seed: u64,
    /// Seed of a second, fresh set of twins (version 2).
    pub fresh_seed: Option<u64>,
    /// Seed of a third set of twins (version 3).
    pub fresh_seed_2: Option<u64>,
    /// How many twins.
    pub twins: usize,
    /// Radius of the moving-average disc, in cells.
    pub kernel_cells: usize,
    /// Share of the log-grade variance that has no spatial structure.
    pub nugget: f64,
    /// Standard deviation of log grade.
    pub log_sd: f64,
    /// Standard deviation of the multiplicative assay error, in log units.
    pub assay_log_sd: f64,
    /// Median of the prior on a twin's mean grade (calibrated before the freeze).
    pub mean_median: Option<f64>,
    /// Log standard deviation of the prior on a twin's mean grade.
    pub mean_log_sd: f64,
    /// Tonnes in one cell.
    pub tonnes_per_cell: f64,
    /// Cut-off grade.
    pub cutoff: f64,
    /// US$ per grade unit per tonne: price × units × recovery × payable.
    pub usd_per_grade_tonne: f64,
    /// Operating cost, US$ per tonne mined and processed.
    pub opex_t: f64,
    /// Capital at the reference throughput, US$.
    pub capex_ref: f64,
    /// Reference throughput, t a year.
    pub tpa_ref: f64,
    /// Closure cost in the last year, US$.
    pub closure: f64,
    /// Royalty, share of revenue.
    pub royalty: f64,
    /// Real discount rate.
    pub discount: f64,
    /// Relative variogram (fitted before the freeze).
    pub variogram: Option<Variogram>,
}

impl Mineral {
    /// Reads one mineral from the pre-registration.
    pub fn read(m: &Value) -> Mineral {
        let f = |v: &Value, k: &str| v.as_f64().unwrap_or_else(|| panic!("{k}"));
        Mineral {
            name: m["name"].as_str().expect("name").to_string(),
            seed: m["seed"].as_u64().expect("seed"),
            fresh_seed: m["fresh_seed"].as_u64(),
            fresh_seed_2: m["fresh_seed_2"].as_u64(),
            twins: m["twins"].as_u64().expect("twins") as usize,
            kernel_cells: m["field"]["kernel_cells"].as_u64().expect("kernel") as usize,
            nugget: f(&m["field"]["log_nugget_share"], "nugget"),
            log_sd: f(&m["field"]["log_sd"], "log_sd"),
            assay_log_sd: f(&m["assay_log_sd"], "assay"),
            mean_median: m["prior"]["mean_median"].as_f64(),
            mean_log_sd: f(&m["prior"]["mean_log_sd"], "mean_log_sd"),
            tonnes_per_cell: f(&m["tonnes_per_cell"]["value"], "tonnes"),
            cutoff: f(&m["cutoff"], "cutoff"),
            usd_per_grade_tonne: f(&m["price"]["value"], "price")
                * f(&m["units_per_grade_tonne"]["value"], "units")
                * f(&m["recovery"], "recovery")
                * f(&m["payable"], "payable"),
            opex_t: f(&m["opex_per_t"], "opex"),
            capex_ref: f(&m["capex_ref"], "capex"),
            tpa_ref: f(&m["tpa_ref"], "tpa"),
            closure: f(&m["closure"], "closure"),
            royalty: f(&m["royalty"], "royalty"),
            discount: f(&m["discount"], "discount"),
            variogram: m["variogram"].as_object().map(|v| Variogram {
                nugget: v["nugget"].as_f64().expect("nugget"),
                sill: v["sill"].as_f64().expect("sill"),
                range: v["range"].as_f64().expect("range"),
                ..Variogram::default()
            }),
        }
    }
}

/// Both minerals from a pre-registration text.
pub fn minerals(text: &str) -> Vec<Mineral> {
    let p: Value = serde_json::from_str(text).expect("pre-registration parses");
    p["minerals"]
        .as_array()
        .expect("minerals")
        .iter()
        .map(Mineral::read)
        .collect()
}

/// The random parts of one twin, which do not depend on the prior's median.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Standard normal field, one value per cell, with the mineral's structure.
    pub field: Vec<f64>,
    /// Standard normal draw for the twin's mean grade.
    pub z_mean: f64,
    /// Standard normal assay error per cell.
    pub assay: Vec<f64>,
}

/// Draws twin `i`'s field, mean draw and assay errors.
pub fn shape(m: &Mineral, i: usize) -> Shape {
    let mut rng = SplitMix64::new(m.seed ^ (i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let r = m.kernel_cells as isize;
    let w = N + 2 * m.kernel_cells;
    let noise: Vec<f64> = (0..w * w).map(|_| rng.next_normal()).collect();
    let disc: Vec<(isize, isize)> = (-r..=r)
        .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
        .filter(|(dx, dy)| dx * dx + dy * dy <= r * r)
        .collect();
    let k = (disc.len() as f64).sqrt();
    let (a, b) = ((1.0 - m.nugget).sqrt(), m.nugget.sqrt());
    let field = (0..N * N)
        .map(|c| {
            let (row, col) = ((c / N) as isize + r, (c % N) as isize + r);
            let s: f64 = disc
                .iter()
                .map(|(dx, dy)| noise[((row + dy) * w as isize + col + dx) as usize])
                .sum();
            a * s / k + b * rng.next_normal()
        })
        .collect();
    let z_mean = rng.next_normal();
    let assay = (0..N * N).map(|_| rng.next_normal()).collect();
    Shape {
        field,
        z_mean,
        assay,
    }
}

/// One twin: its true grades, the assay a hole would return, and its true NPV.
#[derive(Debug, Clone, PartialEq)]
pub struct Twin {
    /// Mean grade.
    pub mean: f64,
    /// True grade by cell.
    pub grade: Vec<f64>,
    /// What a hole in each cell returns.
    pub assay: Vec<f64>,
    /// True after-tax NPV, US$.
    pub npv: f64,
}

/// Builds twin `i` with a given median for the mean-grade prior.
pub fn twin_with(m: &Mineral, s: &Shape, median: f64) -> Twin {
    let mean = median * (m.mean_log_sd * s.z_mean).exp();
    // Lognormal with the stated mean: exp(σY − σ²/2) has mean 1.
    let lognormal = |sd: f64, z: f64| (sd * z - sd * sd / 2.0).exp();
    let grade: Vec<f64> = s
        .field
        .iter()
        .map(|&y| mean * lognormal(m.log_sd, y))
        .collect();
    let assay = grade
        .iter()
        .zip(&s.assay)
        .map(|(g, &e)| g * lognormal(m.assay_log_sd, e))
        .collect();
    let npv = project_npv(m, &grade);
    Twin {
        mean,
        grade,
        assay,
        npv,
    }
}

/// Twin `i` at the frozen prior.
pub fn twin(m: &Mineral, i: usize) -> Twin {
    twin_with(m, &shape(m, i), m.mean_median.expect("calibrated median"))
}

/// The yearly lines of mining every cell at or above cut-off.
pub fn schedule(m: &Mineral, grades: &[f64]) -> Vec<Year> {
    let ore: Vec<f64> = grades.iter().copied().filter(|&g| g >= m.cutoff).collect();
    if ore.is_empty() {
        return Vec::new();
    }
    let n = ore.len() as f64;
    schedule_of(m, n * m.tonnes_per_cell, ore.iter().sum::<f64>() / n)
}

/// The yearly lines of mining `tonnes` at `grade`.
pub fn schedule_of(m: &Mineral, tonnes: f64, grade: f64) -> Vec<Year> {
    if tonnes <= 0.0 {
        return Vec::new();
    }
    let life = 0.2 * tonnes.powf(0.25); // Taylor's rule
    let tpa = tonnes / life;
    let years = life.ceil() as usize;
    let mut ys = vec![Year {
        capex: m.capex_ref * (tpa / m.tpa_ref).powf(0.6), // six-tenths rule
        ..Year::default()
    }];
    let mut left = tonnes;
    for y in 0..years {
        let t = tpa.min(left);
        left -= t;
        let revenue = t * grade * m.usd_per_grade_tonne;
        ys.push(Year {
            revenue,
            royalty: revenue * m.royalty,
            opex: t * m.opex_t,
            closure: if y + 1 == years { m.closure } else { 0.0 },
            ..Year::default()
        });
    }
    ys
}

/// After-tax NPV of mining every cell at or above cut-off (0 when none is).
pub fn project_npv(m: &Mineral, grades: &[f64]) -> f64 {
    npv_of(m, schedule(m, grades))
}

/// After-tax NPV of a schedule (0 when nothing is mined).
fn npv_of(m: &Mineral, ys: Vec<Year>) -> f64 {
    if ys.is_empty() {
        return 0.0;
    }
    let cash: Vec<f64> = economics::after_tax_cash_ecer(&ys)
        .iter()
        .map(|c| c.cash)
        .collect();
    economics::npv(m.discount, &cash)
}

/// Calibration, run once before the freeze on truth only: the prior's
/// median mean grade at which half of the twins have a true NPV at or below
/// zero (bisection in log space).
pub fn calibrate_median(m: &Mineral) -> f64 {
    let shapes: Vec<Shape> = (0..m.twins).map(|i| shape(m, i)).collect();
    let uneconomic = |median: f64| {
        shapes
            .iter()
            .filter(|s| twin_with(m, s, median).npv <= 0.0)
            .count() as f64
            / shapes.len() as f64
    };
    let (mut lo, mut hi) = ((m.cutoff / 20.0).ln(), (m.cutoff * 20.0).ln());
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if uneconomic(mid.exp()) > 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi.exp()
}

/// Calibration, run once before the freeze: a spherical variogram fitted to
/// the assays of `n` dense twins, each divided by its own mean (a relative
/// variogram). Twins are placed far apart so no pair spans two of them.
pub fn fit_variogram(m: &Mineral, n: usize) -> Variogram {
    let mut pts = Vec::with_capacity(n * N * N);
    for i in 0..n {
        let t = twin_with(m, &shape(m, i), 1.0);
        for c in 0..N * N {
            let (x, y) = centre(c);
            pts.push(Point {
                x: x + i as f64 * 1e5,
                y,
                z: 0.0,
                grade: t.assay[c] / t.mean,
            });
        }
    }
    kriging::fit_spherical(
        &kriging::experimental(&pts, CELL, 16, None),
        &Variogram::default(),
    )
}

/// Centre of cell `c`, m.
pub fn centre(c: usize) -> (f64, f64) {
    (((c % N) as f64 + 0.5) * CELL, ((c / N) as f64 + 0.5) * CELL)
}

/// The shared drilling and decision rules.
#[derive(Debug, Clone, PartialEq)]
pub struct Rules {
    /// Go when P(NPV > 0) is at least this.
    pub go: f64,
    /// Stop when P(NPV > 0) is at most this.
    pub stop: f64,
    /// Holes in a batch.
    pub batch: usize,
    /// Most holes drilled.
    pub cap: usize,
    /// Grid spacings, in cells, coarse to fine; the first is the start.
    pub spacings: Vec<usize>,
    /// Seed that orders each finer spacing's new cells.
    pub grid_seed: u64,
    /// Least distance between VOI holes, in cells.
    pub clearance_cells: f64,
    /// Most data used to krige a cell.
    pub max_data: usize,
    /// Normal quantiles used for the NPV draws.
    pub quantiles: usize,
    /// Version 2: read each kriged cell as a lognormal grade.
    pub lognormal: bool,
    /// Version 3: VOI holes cut the area mean's kriging variance.
    pub voi_variance: bool,
}

/// The rules from a pre-registration text.
pub fn rules(text: &str) -> Rules {
    let p: Value = serde_json::from_str(text).expect("pre-registration parses");
    let r = &p["rules"];
    let u = |k: &str| r[k].as_u64().unwrap_or_else(|| panic!("{k}"));
    Rules {
        go: r["go"].as_f64().expect("go"),
        stop: r["stop"].as_f64().expect("stop"),
        batch: u("batch") as usize,
        cap: u("cap") as usize,
        spacings: r["grid_spacings_cells"]
            .as_array()
            .expect("spacings")
            .iter()
            .map(|v| v.as_u64().expect("spacing") as usize)
            .collect(),
        grid_seed: u("grid_seed"),
        clearance_cells: r["voi_clearance_cells"].as_f64().expect("clearance"),
        max_data: u("max_data") as usize,
        quantiles: u("npv_quantiles") as usize,
        lognormal: r["decision_method"] == "lognormal",
        voi_variance: r["voi_method"] == "area_mean_variance",
    }
}

/// Every grid cell in drilling order: the coarsest spacing row by row, then
/// each finer spacing's new cells in an order shuffled once with the seed.
pub fn grid_order(r: &Rules) -> Vec<usize> {
    let mut rng = SplitMix64::new(r.grid_seed);
    let on = |c: usize, s: usize| (c % N) % s == 4 % s && (c / N) % s == 4 % s;
    let mut out: Vec<usize> = (0..N * N).filter(|&c| on(c, r.spacings[0])).collect();
    let mut levels = r.spacings[1..].to_vec();
    levels.push(1);
    for s in levels {
        let mut new: Vec<usize> = (0..N * N)
            .filter(|&c| on(c, s) && !out.contains(&c))
            .collect();
        for i in (1..new.len()).rev() {
            new.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
        }
        out.extend(new);
    }
    out
}

/// Holes both strategies start with: the coarsest spacing.
pub fn start(r: &Rules) -> usize {
    let s = r.spacings[0];
    let per_side = (0..N).filter(|p| p % s == 4 % s).count();
    per_side * per_side
}

/// Kriged grades and the area mean, with standard deviations.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// Kriged grade by cell.
    pub grade: Vec<f64>,
    /// Kriging standard deviation by cell.
    pub sd: Vec<f64>,
    /// Block-kriged mean of the whole square.
    pub mean: f64,
    /// Its kriging standard deviation.
    pub mean_sd: f64,
}

/// Ordinary kriging of the assays at `holes`.
pub fn estimate(m: &Mineral, r: &Rules, assay: &[f64], holes: &[usize]) -> Estimate {
    let v = m.variogram.expect("frozen variogram");
    let pts: Vec<Point> = holes
        .iter()
        .map(|&c| {
            let (x, y) = centre(c);
            Point {
                x,
                y,
                z: 0.0,
                grade: assay[c],
            }
        })
        .collect();
    let side = N as f64 * CELL;
    let whole = Search {
        max: pts.len(),
        radius: f64::INFINITY,
        disc: kriging::discretise(side, side, 0.0, 8, 8, 1),
    };
    let k = kriging::krige_at(&pts, side / 2.0, side / 2.0, 0.0, &v, &whole)
        .expect("two or more holes");
    // The variogram is relative: variances scale with the mean squared.
    let scale = k.est.max(0.0).powi(2);
    let point = Search {
        max: r.max_data,
        radius: f64::INFINITY,
        disc: vec![(0.0, 0.0, 0.0)],
    };
    let (grade, sd) = (0..N * N)
        .map(|c| {
            let (x, y) = centre(c);
            let p = kriging::krige_at(&pts, x, y, 0.0, &v, &point).expect("two or more holes");
            (p.est, (p.variance * scale).sqrt())
        })
        .unzip();
    Estimate {
        grade,
        sd,
        mean: k.est,
        mean_sd: (k.variance * scale).sqrt(),
    }
}

/// The standard normal quantile at `p` (bisection on `voi::cdf`).
fn probit(p: f64) -> f64 {
    let (mut lo, mut hi) = (-10.0, 10.0);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if voi::cdf(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// P(NPV > 0): the share of NPV draws above zero, each draw shifting every
/// kriged cell by a normal quantile of the area mean's sd.
pub fn p_positive(m: &Mineral, r: &Rules, e: &Estimate) -> f64 {
    if r.lognormal {
        return p_positive_lognormal(m, r, e);
    }
    let k = r.quantiles;
    let mut shifted = vec![0.0; e.grade.len()];
    let above = (0..k)
        .filter(|&i| {
            let shift = probit((i as f64 + 0.5) / k as f64) * e.mean_sd;
            for (s, g) in shifted.iter_mut().zip(&e.grade) {
                *s = g + shift;
            }
            project_npv(m, &shifted) > 0.0
        })
        .count();
    above as f64 / k as f64
}

/// Version 2's P(NPV > 0): each cell is a lognormal grade, and each draw
/// scales every cell by a lognormal factor with the area mean's relative sd.
fn p_positive_lognormal(m: &Mineral, r: &Rules, e: &Estimate) -> f64 {
    let rel = if e.mean > 0.0 {
        e.mean_sd / e.mean
    } else {
        0.0
    };
    let tau = (1.0 + rel * rel).ln().sqrt();
    let k = r.quantiles;
    let above = (0..k)
        .filter(|&i| {
            let f = (probit((i as f64 + 0.5) / k as f64) * tau - tau * tau / 2.0).exp();
            let (share, metal) = e
                .grade
                .iter()
                .zip(&e.sd)
                .map(|(&g, &sd)| ore(g * f, sd * f, m.cutoff))
                .fold((0.0, 0.0), |(a, b), (p, x)| (a + p, b + x));
            let tonnes = share * m.tonnes_per_cell;
            let grade = if share > 0.0 { metal / share } else { 0.0 };
            npv_of(m, schedule_of(m, tonnes, grade)) > 0.0
        })
        .count();
    above as f64 / k as f64
}

/// A lognormal grade with mean `g` and sd `sd` at cut-off `c`: the share
/// above cut-off, and the metal above cut-off per tonne.
pub fn ore(g: f64, sd: f64, c: f64) -> (f64, f64) {
    if g <= 0.0 {
        return (0.0, 0.0);
    }
    if sd <= 0.0 {
        return if g >= c { (1.0, g) } else { (0.0, 0.0) };
    }
    let s2 = (1.0 + sd * sd / (g * g)).ln();
    let (s, mu) = (s2.sqrt(), g.ln() - s2 / 2.0);
    let z = (c.ln() - mu) / s;
    (1.0 - voi::cdf(z), g * (1.0 - voi::cdf(z - s)))
}

/// A decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// Build.
    Go,
    /// Walk away.
    Stop,
}

/// The call at P(NPV > 0) = `p`, or none (drill more).
pub fn call(r: &Rules, p: f64) -> Option<Call> {
    if p >= r.go {
        Some(Call::Go)
    } else if p <= r.stop {
        Some(Call::Stop)
    } else {
        None
    }
}

/// The next `n` VOI holes: undrilled cells with the most metal at stake,
/// p(1 − p) × grade, at least the clearance from every hole and each other.
pub fn voi_batch(m: &Mineral, r: &Rules, e: &Estimate, holes: &[usize], n: usize) -> Vec<usize> {
    let mut scored: Vec<(usize, f64)> = (0..N * N)
        .filter(|c| !holes.contains(c))
        .map(|c| {
            let (g, sd) = (e.grade[c], e.sd[c]);
            let p = if sd > 0.0 {
                1.0 - voi::cdf((m.cutoff - g) / sd)
            } else if g >= m.cutoff {
                1.0
            } else {
                0.0
            };
            (c, p * (1.0 - p) * g.max(0.0))
        })
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let clear = r.clearance_cells * CELL;
    let far = |c: usize, others: &[usize]| {
        let (x, y) = centre(c);
        others.iter().all(|&o| {
            let (ox, oy) = centre(o);
            (x - ox).hypot(y - oy) >= clear
        })
    };
    let mut out: Vec<usize> = Vec::with_capacity(n);
    for &(c, _) in &scored {
        if out.len() == n {
            break;
        }
        if far(c, holes) && far(c, &out) {
            out.push(c);
        }
    }
    // shortcut: when the clearance leaves too few cells, the best remaining cells fill the batch.
    for &(c, _) in &scored {
        if out.len() == n {
            break;
        }
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// For every cell, how much a hole there would cut the area mean's
/// ordinary-kriging variance (relative units); 0 for drilled cells.
pub fn variance_cuts(m: &Mineral, holes: &[usize]) -> Vec<f64> {
    let v = m.variogram.expect("frozen variogram");
    let side = N as f64 * CELL;
    let disc = kriging::discretise(side, side, 0.0, 8, 8, 1);
    let cov = |a: (f64, f64), b: (f64, f64)| v.cov(v.dist(a.0 - b.0, a.1 - b.1, 0.0));
    // Mean covariance of a point with the whole-square block, as krige_at forms it.
    let cbar = |p: (f64, f64)| {
        disc.iter()
            .map(|d| cov(p, (side / 2.0 + d.0, side / 2.0 + d.1)))
            .sum::<f64>()
            / disc.len() as f64
    };
    let k = holes.len();
    let pts: Vec<(f64, f64)> = holes.iter().map(|&c| centre(c)).collect();
    let mut a = vec![vec![1.0; k + 1]; k + 1];
    a[k][k] = 0.0;
    for i in 0..k {
        for j in 0..k {
            a[i][j] = cov(pts[i], pts[j]);
        }
    }
    let mut b: Vec<f64> = pts.iter().map(|&p| cbar(p)).collect();
    b.push(1.0);
    let inv = invert(a).expect("kriging system is regular");
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let w: Vec<f64> = inv.iter().map(|row| dot(row, &b)).collect();
    let c0 = v.cov(0.0);
    (0..N * N)
        .map(|c| {
            if holes.contains(&c) {
                return 0.0;
            }
            let x = centre(c);
            let mut av: Vec<f64> = pts.iter().map(|&p| cov(x, p)).collect();
            av.push(1.0);
            let ia: Vec<f64> = inv.iter().map(|row| dot(row, &av)).collect();
            // Bordered-system update: the new datum's share of b'ᵀA'⁻¹b'.
            (cbar(x) - dot(&av, &w)).powi(2) / (c0 - dot(&av, &ia))
        })
        .collect()
}

/// The inverse of a square matrix by Gauss–Jordan elimination with partial
/// pivoting; `None` if it is singular.
fn invert(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut inv: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    for c in 0..n {
        let piv = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[piv][c].abs() < 1e-14 {
            return None;
        }
        a.swap(piv, c);
        inv.swap(piv, c);
        let p = a[c][c];
        a[c].iter_mut().for_each(|x| *x /= p);
        inv[c].iter_mut().for_each(|x| *x /= p);
        let (ac, ic) = (a[c].clone(), inv[c].clone());
        for r in (0..n).filter(|&r| r != c) {
            let f = a[r][c];
            if f != 0.0 {
                a[r].iter_mut().zip(&ac).for_each(|(x, y)| *x -= f * y);
                inv[r].iter_mut().zip(&ic).for_each(|(x, y)| *x -= f * y);
            }
        }
    }
    Some(inv)
}

/// Version 3's VOI batch: greedy picks that most cut the area mean's
/// kriging variance, each clear of every hole and earlier pick.
pub fn voi_variance_batch(m: &Mineral, r: &Rules, holes: &[usize], n: usize) -> Vec<usize> {
    let clear = r.clearance_cells * CELL;
    let mut chosen = holes.to_vec();
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let cuts = variance_cuts(m, &chosen);
        let far = |c: usize| {
            let (x, y) = centre(c);
            chosen.iter().all(|&o| {
                let (ox, oy) = centre(o);
                (x - ox).hypot(y - oy) >= clear
            })
        };
        // Ties go to the lower cell index.
        let best = |ok: &dyn Fn(usize) -> bool| {
            (0..N * N)
                .filter(|&c| !chosen.contains(&c) && ok(c))
                .max_by(|&a, &b| cuts[a].total_cmp(&cuts[b]).then(b.cmp(&a)))
        };
        // shortcut: when no cell is clear, the clearance is dropped for that pick.
        match best(&far).or_else(|| best(&|_| true)) {
            Some(c) => {
                chosen.push(c);
                out.push(c);
            }
            None => break,
        }
    }
    out
}

/// Where the holes go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    /// The regular grid, coarse to fine.
    Grid,
    /// E7's where-next score.
    Voi,
}

/// One drilling run on one twin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    /// Holes drilled when the call was made, or the cap.
    pub holes: usize,
    /// The call, or none by the cap.
    pub call: Option<Call>,
}

/// Drills a twin batch by batch until a call or the cap.
pub fn drill(m: &Mineral, r: &Rules, t: &Twin, s: Strategy) -> Run {
    let order = grid_order(r);
    let mut holes = order[..start(r)].to_vec();
    loop {
        let e = estimate(m, r, &t.assay, &holes);
        if let Some(c) = call(r, p_positive(m, r, &e)) {
            return Run {
                holes: holes.len(),
                call: Some(c),
            };
        }
        if holes.len() >= r.cap {
            return Run {
                holes: holes.len(),
                call: None,
            };
        }
        let n = r.batch.min(r.cap - holes.len());
        let next = next_batch(m, r, &e, &holes, n, s);
        holes.extend(next);
    }
}

/// The next `n` holes a strategy drills, given the holes so far.
pub fn next_batch(
    m: &Mineral,
    r: &Rules,
    e: &Estimate,
    holes: &[usize],
    n: usize,
    s: Strategy,
) -> Vec<usize> {
    match s {
        Strategy::Grid => grid_order(r)
            .into_iter()
            .filter(|c| !holes.contains(c))
            .take(n)
            .collect(),
        Strategy::Voi if r.voi_variance => voi_variance_batch(m, r, holes, n),
        Strategy::Voi => voi_batch(m, r, e, holes, n),
    }
}

/// A value with a 95% interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// Point value.
    pub value: f64,
    /// Lower end.
    pub lo: f64,
    /// Upper end.
    pub hi: f64,
}

const Z95: f64 = 1.959_964;

/// The Wilson score interval for `k` of `n` (Wilson 1927; Newcombe 1998).
pub fn wilson(k: usize, n: usize) -> Band {
    if n == 0 {
        return Band {
            value: f64::NAN,
            lo: 0.0,
            hi: 1.0,
        };
    }
    let (p, n) = (k as f64 / n as f64, n as f64);
    let d = 1.0 + Z95 * Z95 / n;
    let c = (p + Z95 * Z95 / (2.0 * n)) / d;
    let h = Z95 * (p * (1.0 - p) / n + Z95 * Z95 / (4.0 * n * n)).sqrt() / d;
    Band {
        value: p,
        lo: c - h,
        hi: c + h,
    }
}

/// The mean of paired differences with a normal 95% interval.
pub fn paired(d: &[f64]) -> Band {
    let n = d.len() as f64;
    let mean = d.iter().sum::<f64>() / n;
    let sd = (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    let h = Z95 * sd / n.sqrt();
    Band {
        value: mean,
        lo: mean - h,
        hi: mean + h,
    }
}

/// One strategy's results over all twins.
#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    /// Calls made.
    pub calls: usize,
    /// Wrong calls.
    pub wrong: usize,
    /// Twins with no call by the cap.
    pub no_call: usize,
    /// Mean holes used (the cap when no call).
    pub mean_holes: f64,
    /// Mean holes to a correct call.
    pub mean_holes_correct: f64,
    /// Wrong calls / calls made.
    pub wrong_rate: Band,
    /// No call / all twins.
    pub no_call_rate: Band,
    /// Go calls.
    pub go_calls: usize,
    /// Go calls on twins whose true NPV is at or below zero.
    pub go_wrong: usize,
    /// Stop calls.
    pub stop_calls: usize,
    /// Stop calls on twins whose true NPV is above zero.
    pub stop_wrong: usize,
    /// Wrong go calls / go calls.
    pub go_wrong_rate: Band,
    /// Wrong stop calls / stop calls.
    pub stop_wrong_rate: Band,
}

fn arm(runs: &[(bool, Run)]) -> Arm {
    let wrong = |&(economic, r): &(bool, Run)| {
        matches!(
            (economic, r.call),
            (false, Some(Call::Go)) | (true, Some(Call::Stop))
        )
    };
    let calls = runs.iter().filter(|(_, r)| r.call.is_some()).count();
    let n_wrong = runs.iter().filter(|x| wrong(x)).count();
    let correct: Vec<f64> = runs
        .iter()
        .filter(|x| x.1.call.is_some() && !wrong(x))
        .map(|x| x.1.holes as f64)
        .collect();
    let count = |c: Call, economic: bool| {
        let made = runs.iter().filter(|x| x.1.call == Some(c)).count();
        let bad = runs
            .iter()
            .filter(|x| x.1.call == Some(c) && x.0 == economic)
            .count();
        (made, bad)
    };
    let (go_calls, go_wrong) = count(Call::Go, false);
    let (stop_calls, stop_wrong) = count(Call::Stop, true);
    Arm {
        go_calls,
        go_wrong,
        stop_calls,
        stop_wrong,
        go_wrong_rate: wilson(go_wrong, go_calls),
        stop_wrong_rate: wilson(stop_wrong, stop_calls),
        calls,
        wrong: n_wrong,
        no_call: runs.len() - calls,
        mean_holes: runs.iter().map(|x| x.1.holes as f64).sum::<f64>() / runs.len() as f64,
        mean_holes_correct: correct.iter().sum::<f64>() / correct.len() as f64,
        wrong_rate: wilson(n_wrong, calls),
        no_call_rate: wilson(runs.len() - calls, runs.len()),
    }
}

/// One mineral's Proof C result.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// Mineral.
    pub name: String,
    /// "same" (the seed's twins) or "fresh" (the fresh seed's).
    pub set: String,
    /// Twins drilled.
    pub twins: usize,
    /// Twins whose true NPV is at or below zero.
    pub uneconomic: usize,
    /// The regular grid.
    pub grid: Arm,
    /// The VOI plan.
    pub voi: Arm,
    /// Grid holes minus VOI holes, paired by twin.
    pub holes_saved: Band,
    /// Share of twins where VOI used fewer holes than the grid.
    pub voi_fewer: f64,
}

/// Drills the first `n` twins both ways, on all cores.
pub fn report(m: &Mineral, r: &Rules, n: usize) -> Report {
    let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
    let mut runs: Vec<(usize, bool, Run, Run)> = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..threads)
            .map(|k| {
                sc.spawn(move || {
                    (k..n)
                        .step_by(threads)
                        .map(|i| {
                            let t = twin(m, i);
                            let g = drill(m, r, &t, Strategy::Grid);
                            let v = drill(m, r, &t, Strategy::Voi);
                            (i, t.npv > 0.0, g, v)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("twin thread"))
            .collect()
    });
    runs.sort_by_key(|x| x.0);
    let grid: Vec<(bool, Run)> = runs.iter().map(|x| (x.1, x.2)).collect();
    let voi: Vec<(bool, Run)> = runs.iter().map(|x| (x.1, x.3)).collect();
    let saved: Vec<f64> = runs
        .iter()
        .map(|x| x.2.holes as f64 - x.3.holes as f64)
        .collect();
    Report {
        name: m.name.clone(),
        set: if Some(m.seed) == m.fresh_seed {
            "fresh"
        } else if Some(m.seed) == m.fresh_seed_2 {
            "fresh 2"
        } else {
            "same"
        }
        .into(),
        twins: n,
        uneconomic: runs.iter().filter(|x| !x.1).count(),
        grid: arm(&grid),
        voi: arm(&voi),
        holes_saved: paired(&saved),
        voi_fewer: saved.iter().filter(|&&d| d > 0.0).count() as f64 / n as f64,
    }
}

fn band_json(b: &Band) -> Value {
    serde_json::json!({ "value": b.value, "lo": b.lo, "hi": b.hi })
}

fn arm_json(a: &Arm) -> Value {
    serde_json::json!({
        "calls": a.calls,
        "wrong": a.wrong,
        "no_call": a.no_call,
        "mean_holes": a.mean_holes,
        "mean_holes_correct": a.mean_holes_correct,
        "wrong_rate": band_json(&a.wrong_rate),
        "no_call_rate": band_json(&a.no_call_rate),
        "go_calls": a.go_calls,
        "go_wrong": a.go_wrong,
        "go_wrong_rate": band_json(&a.go_wrong_rate),
        "stop_calls": a.stop_calls,
        "stop_wrong": a.stop_wrong,
        "stop_wrong_rate": band_json(&a.stop_wrong_rate),
    })
}

/// The whole result as JSON, tied to the pre-registration's hash.
pub fn result_json(hash: &str, reports: &[Report]) -> Value {
    serde_json::json!({
        "preregistration_hash": hash,
        "minerals": reports.iter().map(|r| serde_json::json!({
            "name": r.name,
            "set": r.set,
            "twins": r.twins,
            "uneconomic": r.uneconomic,
            "grid": arm_json(&r.grid),
            "voi": arm_json(&r.voi),
            "holes_saved": band_json(&r.holes_saved),
            "voi_fewer": r.voi_fewer,
        })).collect::<Vec<_>>(),
    })
}

/// Every twin of both minerals, as a pre-registration says: the seed's
/// twins, then the fresh seed's when it names one.
pub fn run_all(text: &str) -> Vec<Report> {
    let r = rules(text);
    sets(text).iter().map(|m| report(m, &r, m.twins)).collect()
}

/// The twin sets a pre-registration names: each mineral at its seed, then
/// at its fresh seed when it has one.
pub fn sets(text: &str) -> Vec<Mineral> {
    minerals(text)
        .iter()
        .flat_map(|m| {
            let more = [m.fresh_seed, m.fresh_seed_2]
                .into_iter()
                .flatten()
                .map(|seed| Mineral { seed, ..m.clone() });
            std::iter::once(m.clone()).chain(more)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gold() -> Mineral {
        minerals(PREREGISTRATION).remove(0)
    }

    fn ree() -> Mineral {
        minerals(PREREGISTRATION).remove(1)
    }

    /// Cells of a disc of radius r that also lie in the same disc moved by
    /// (0, h): the moving average's covariance at lag h is this over the disc.
    fn overlap(r: isize, h: isize) -> usize {
        let disc = |dx: isize, dy: isize| dx * dx + dy * dy <= r * r;
        let mut n = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                if disc(dx, dy) && disc(dx, dy - h) {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn the_field_has_unit_variance_and_the_moving_average_correlation() {
        for m in [gold(), ree()] {
            let r = m.kernel_cells as isize;
            let k = overlap(r, 0) as f64;
            let (mut s0, mut s1, mut s2, mut c, mut n, mut nc) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            let h = 2;
            for i in 0..40 {
                let f = shape(&m, i).field;
                for row in 0..N {
                    for col in 0..N {
                        let v = f[row * N + col];
                        s0 += 1.0;
                        s1 += v;
                        s2 += v * v;
                        n += 1.0;
                        if col + h < N {
                            c += v * f[row * N + col + h];
                            nc += 1.0;
                        }
                    }
                }
            }
            let mean = s1 / s0;
            let var = s2 / n - mean * mean;
            let want = (1.0 - m.nugget) * overlap(r, h as isize) as f64 / k;
            assert!(mean.abs() < 0.05, "{} mean {mean}", m.name);
            assert!((var - 1.0).abs() < 0.05, "{} variance {var}", m.name);
            assert!(
                (c / nc - want).abs() < 0.05,
                "{} lag {h}: {} vs {want}",
                m.name,
                c / nc
            );
        }
    }

    #[test]
    fn a_twin_keeps_its_mean_grade_and_its_assays_are_unbiased() {
        let mut m = gold();
        let (mut g, mut a) = (0.0, 0.0);
        let n = 60;
        for i in 0..n {
            let t = twin_with(&m, &shape(&m, i), 1.0);
            g += t.grade.iter().sum::<f64>() / t.mean;
            a += t.assay.iter().sum::<f64>() / t.mean;
        }
        let cells = (n * N * N) as f64;
        assert!((g / cells - 1.0).abs() < 0.05, "grade {}", g / cells);
        assert!((a / cells - 1.0).abs() < 0.05, "assay {}", a / cells);
        // The mean draw follows the prior: the median scales it.
        m.mean_log_sd = 0.0;
        let t = twin_with(&m, &shape(&m, 0), 2.5);
        assert_eq!(t.mean, 2.5);
    }

    #[test]
    fn the_schedule_follows_taylor_and_six_tenths() {
        let m = gold();
        // 100 cells at 2 g/t and the rest below cut-off.
        let mut g = vec![0.1; N * N];
        g[..100].iter_mut().for_each(|v| *v = 2.0);
        let ys = schedule(&m, &g);
        let tonnes = 100.0 * m.tonnes_per_cell;
        let life = 0.2 * tonnes.powf(0.25);
        let tpa = tonnes / life;
        assert_eq!(ys.len(), 1 + life.ceil() as usize);
        assert!((ys[0].capex - m.capex_ref * (tpa / m.tpa_ref).powf(0.6)).abs() < 1e-6);
        assert!((ys[1].revenue - tpa * 2.0 * m.usd_per_grade_tonne).abs() < 1e-6);
        assert!((ys[1].royalty - ys[1].revenue * m.royalty).abs() < 1e-6);
        assert!((ys[1].opex - tpa * m.opex_t).abs() < 1e-6);
        let mined: f64 = ys.iter().map(|y| y.opex / m.opex_t).sum();
        assert!((mined - tonnes).abs() < 1e-3);
        assert_eq!(ys.last().unwrap().closure, m.closure);
        let cash: Vec<f64> = economics::after_tax_cash_ecer(&ys)
            .iter()
            .map(|c| c.cash)
            .collect();
        assert_eq!(project_npv(&m, &g), economics::npv(m.discount, &cash));
    }

    #[test]
    fn the_preregistration_is_unchanged_since_the_freeze() {
        assert_eq!(
            crate::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(
            crate::replay::preregistration_hash(PREREGISTRATION_V2),
            FROZEN_HASH_V2
        );
        assert_eq!(
            crate::replay::preregistration_hash(PREREGISTRATION_V3),
            FROZEN_HASH_V3
        );
    }

    #[test]
    fn the_frozen_calibration_is_what_the_calibration_gives() {
        for m in minerals(PREREGISTRATION) {
            let median = m.mean_median.expect("median");
            assert!(
                (calibrate_median(&m) / median - 1.0).abs() < 1e-5,
                "{}",
                m.name
            );
            let (v, f) = (m.variogram.expect("variogram"), fit_variogram(&m, 10));
            for (a, b) in [(v.nugget, f.nugget), (v.sill, f.sill), (v.range, f.range)] {
                assert!((a / b - 1.0).abs() < 1e-4, "{}: {a} vs {b}", m.name);
            }
        }
    }

    #[test]
    fn the_calibrated_median_makes_half_the_twins_uneconomic() {
        let mut m = ree();
        m.twins = 40;
        let median = calibrate_median(&m);
        let bad = (0..m.twins)
            .filter(|&i| twin_with(&m, &shape(&m, i), median).npv <= 0.0)
            .count();
        assert_eq!(bad, 20);
    }

    fn rules_() -> Rules {
        rules(PREREGISTRATION)
    }

    #[test]
    fn the_grid_starts_at_400_m_and_refines_without_repeats() {
        let r = rules_();
        let o = grid_order(&r);
        assert_eq!(start(&r), 9);
        assert_eq!(o.len(), N * N);
        let mut seen = o.clone();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), N * N);
        let on = |c: usize, s: usize| (c % N) % s == 4 % s && (c / N) % s == 4 % s;
        assert!(o[..9].iter().all(|&c| on(c, 16)));
        assert!(o[..25].iter().all(|&c| on(c, 8)));
        assert!(o[..100].iter().all(|&c| on(c, 4)));
        assert!(o[100..].iter().all(|&c| !on(c, 4)));
        // The 200 m cells are shuffled, not row by row.
        assert!(o[9..25].windows(2).any(|w| w[1] < w[0]));
    }

    #[test]
    fn the_call_follows_the_thresholds() {
        let r = rules_();
        assert_eq!(call(&r, r.go), Some(Call::Go));
        assert_eq!(call(&r, r.go - 1e-9), None);
        assert_eq!(call(&r, r.stop + 1e-9), None);
        assert_eq!(call(&r, r.stop), Some(Call::Stop));
    }

    #[test]
    fn kriging_honours_the_holes_and_the_mean_lies_within_them() {
        let (m, r) = (ree(), rules_());
        let t = twin(&m, 3);
        let holes = grid_order(&r)[..25].to_vec();
        let e = estimate(&m, &r, &t.assay, &holes);
        let a: Vec<f64> = holes.iter().map(|&c| t.assay[c]).collect();
        let (lo, hi) = a
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(e.mean > lo && e.mean < hi && e.mean_sd > 0.0);
        // A drilled cell's estimate is pulled to its own assay.
        let c = holes[0];
        let far = (0..N * N).find(|c| !holes.contains(c)).unwrap();
        assert!(
            (e.grade[c] - t.assay[c]).abs() < (e.grade[far] - t.assay[c]).abs().max(1e-9) + 1.0
        );
        assert!(e.sd[c] < e.sd[far]);
        // The variogram is relative: ten times the grades, ten times the spread.
        let ten: Vec<f64> = t.assay.iter().map(|a| a * 10.0).collect();
        let e10 = estimate(&m, &r, &ten, &holes);
        assert!((e10.mean_sd / e.mean_sd - 10.0).abs() < 1e-9);
        assert!((e10.sd[far] / e.sd[far] - 10.0).abs() < 1e-9);
    }

    #[test]
    fn with_no_uncertainty_p_is_the_sign_of_the_npv() {
        let (m, r) = (gold(), rules_());
        let mk = |g: f64| Estimate {
            grade: vec![g; N * N],
            sd: vec![0.0; N * N],
            mean: g,
            mean_sd: 0.0,
        };
        assert_eq!(p_positive(&m, &r, &mk(5.0)), 1.0);
        assert_eq!(p_positive(&m, &r, &mk(0.1)), 0.0);
        // Spread around a break-even grade gives a middling chance.
        let mut e = mk(5.0);
        e.mean_sd = 50.0;
        let p = p_positive(&m, &r, &e);
        assert!(p > 0.0 && p < 1.0, "{p}");
    }

    #[test]
    fn voi_holes_go_where_most_is_at_stake_and_keep_their_distance() {
        let (m, r) = (gold(), rules_());
        let mut e = Estimate {
            grade: vec![m.cutoff; N * N],
            sd: vec![0.1; N * N],
            mean: m.cutoff,
            mean_sd: 0.0,
        };
        e.grade[N * 30 + 30] = m.cutoff * 1.01;
        // Certain ore is not worth a hole: p(1 − p) is zero, however rich.
        e.grade[N * 10 + 10] = m.cutoff * 10.0;
        let holes = grid_order(&r)[..9].to_vec();
        let b = voi_batch(&m, &r, &e, &holes, 8);
        assert_eq!(b.len(), 8);
        // Near the cut-off p(1 − p) is near its peak, so the slightly richer cell wins on grade.
        assert_eq!(b[0], N * 30 + 30, "{b:?}");
        assert!(!b.contains(&(N * 10 + 10)));
        let d = |a: usize, b: usize| {
            let ((ax, ay), (bx, by)) = (centre(a), centre(b));
            (ax - bx).hypot(ay - by)
        };
        for (i, &x) in b.iter().enumerate() {
            assert!(!holes.contains(&x));
            for &y in holes.iter().chain(&b[..i]) {
                assert!(d(x, y) >= r.clearance_cells * CELL, "{x} {y}");
            }
        }
    }

    #[test]
    fn both_strategies_start_alike_and_a_run_ends_in_a_call_or_the_cap() {
        let (m, r) = (ree(), rules_());
        for i in 0..3 {
            let t = twin(&m, i);
            for s in [Strategy::Grid, Strategy::Voi] {
                let a = drill(&m, &r, &t, s);
                assert_eq!(a, drill(&m, &r, &t, s));
                assert!(a.holes >= start(&r) && a.holes <= r.cap);
                assert!(a.call.is_some() || a.holes == r.cap);
            }
        }
        // At the start both see the same holes, so the first call is the same.
        let t = twin(&m, 0);
        let first = |s| {
            let mut r = r.clone();
            r.cap = start(&r);
            drill(&m, &r, &t, s)
        };
        assert_eq!(first(Strategy::Grid), first(Strategy::Voi));
    }

    #[test]
    fn wilson_matches_newcombe() {
        // Newcombe (1998), Table I: 81 of 263, Wilson score interval 0.2553 to 0.3662.
        let b = wilson(81, 263);
        assert!(
            (b.lo - 0.2553).abs() < 5e-5 && (b.hi - 0.3662).abs() < 5e-5,
            "{b:?}"
        );
        let p = paired(&[1.0, 3.0]);
        assert_eq!(p.value, 2.0);
        assert!((p.hi - p.value - Z95 * 2f64.sqrt() / 2f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn a_wrong_call_is_go_on_a_loser_or_stop_on_a_winner() {
        let run = |holes, call| Run { holes, call };
        let a = arm(&[
            (true, run(9, Some(Call::Go))),
            (false, run(17, Some(Call::Go))),
            (true, run(25, Some(Call::Stop))),
            (false, run(33, Some(Call::Stop))),
            (true, run(160, None)),
        ]);
        assert_eq!((a.calls, a.wrong, a.no_call), (4, 2, 1));
        assert_eq!(a.mean_holes, (9.0 + 17.0 + 25.0 + 33.0 + 160.0) / 5.0);
        assert_eq!(a.mean_holes_correct, 21.0);
        assert_eq!(a.wrong_rate.value, 0.5);
        assert_eq!(
            (a.go_calls, a.go_wrong, a.stop_calls, a.stop_wrong),
            (2, 1, 2, 1)
        );
        assert_eq!(a.go_wrong_rate.value, 0.5);
        let b = arm(&[
            (true, run(9, Some(Call::Go))),
            (true, run(9, Some(Call::Go))),
            (false, run(9, Some(Call::Go))),
            (false, run(9, Some(Call::Stop))),
        ]);
        assert_eq!(
            (b.go_calls, b.go_wrong, b.stop_calls, b.stop_wrong),
            (3, 1, 1, 0)
        );
    }

    #[test]
    fn the_report_adds_up() {
        let (m, r) = (ree(), rules_());
        let rep = report(&m, &r, 6);
        for a in [&rep.grid, &rep.voi] {
            assert_eq!(a.calls + a.no_call, 6);
            assert!(a.wrong <= a.calls);
        }
        assert_eq!(rep, report(&m, &r, 6));
    }

    #[test]
    fn the_saved_result_belongs_to_this_freeze() {
        let v: Value = serde_json::from_str(RESULT).expect("result parses");
        assert_eq!(v["preregistration_hash"], FROZEN_HASH);
        assert_eq!(v["minerals"].as_array().map(Vec::len), Some(2));
        let v: Value = serde_json::from_str(RESULT_V2).expect("result parses");
        assert_eq!(v["preregistration_hash"], FROZEN_HASH_V2);
        assert_eq!(v["minerals"].as_array().map(Vec::len), Some(4));
        let v: Value = serde_json::from_str(RESULT_V3).expect("result parses");
        assert_eq!(v["preregistration_hash"], FROZEN_HASH_V3);
        assert_eq!(v["minerals"].as_array().map(Vec::len), Some(6));
    }

    /// Slow (about a minute in release): `cargo test -p mine-deck-engines -- --ignored`.
    #[test]
    #[ignore]
    fn the_saved_result_is_what_the_run_gives() {
        // Compared as text: parsing JSON floats can move the last digit.
        for (text, hash, saved) in [
            (PREREGISTRATION, FROZEN_HASH, RESULT),
            (PREREGISTRATION_V2, FROZEN_HASH_V2, RESULT_V2),
            (PREREGISTRATION_V3, FROZEN_HASH_V3, RESULT_V3),
        ] {
            let now = serde_json::to_string_pretty(&result_json(hash, &run_all(text)))
                .expect("serialises");
            assert_eq!(now, saved.trim_end());
        }
    }

    #[test]
    fn a_lognormal_cell_gives_the_closed_form_ore_and_metal() {
        // Checked against 400,000 lognormal draws: share 0.2272, metal 0.2521.
        let (p, metal) = ore(0.4, 0.6, 0.5);
        assert!((p - 0.227_119_454_751_461).abs() < 1e-6, "{p}");
        assert!((metal - 0.252_820_631_500_319).abs() < 1e-6, "{metal}");
        // With no spread a cell is ore or not, as in version 1.
        assert_eq!(ore(0.6, 0.0, 0.5), (1.0, 0.6));
        assert_eq!(ore(0.4, 0.0, 0.5), (0.0, 0.0));
        assert_eq!(ore(-0.1, 0.5, 0.5), (0.0, 0.0));
    }

    #[test]
    fn version_2_reads_ore_that_kriging_smoothed_away() {
        let (m, r1) = (gold(), rules_());
        let r2 = rules(PREREGISTRATION_V2);
        assert!(r2.lognormal && !r1.lognormal);
        let flat = |g: f64, sd: f64| Estimate {
            grade: vec![g; N * N],
            sd: vec![sd; N * N],
            mean: g,
            mean_sd: 0.0,
        };
        // Every kriged cell just under the cut-off, but spread: version 1 sees no ore.
        let e = flat(0.45, 0.45);
        assert_eq!(p_positive(&m, &r1, &e), 0.0);
        assert_eq!(p_positive(&m, &r2, &e), 1.0);
        // With no spread both read the same ore.
        for g in [0.3, 0.6, 2.0] {
            let mut e = flat(g, 0.0);
            e.mean_sd = 0.2 * g;
            assert_eq!(
                p_positive(&m, &r1, &e) > 0.5,
                p_positive(&m, &r2, &e) > 0.5,
                "{g}"
            );
        }
        // The draws spread the call: near break-even P is neither 0 nor 1.
        let mut e = flat(0.6, 0.0);
        e.mean_sd = 0.6;
        let p = p_positive(&m, &r2, &e);
        assert!(p > 0.0 && p < 1.0, "{p}");
        let v2 = minerals(PREREGISTRATION_V2);
        assert_eq!(v2[0].seed, m.seed);
        assert!(v2.iter().all(|m| m.fresh_seed.is_some_and(|f| f != m.seed)));
        // Version 2 drills each mineral's same twins and its fresh twins.
        let seeds: Vec<u64> = sets(PREREGISTRATION_V2).iter().map(|m| m.seed).collect();
        assert_eq!(
            seeds,
            [
                v2[0].seed,
                v2[0].fresh_seed.unwrap(),
                v2[1].seed,
                v2[1].fresh_seed.unwrap()
            ]
        );
        assert_eq!(sets(PREREGISTRATION).len(), 2);
    }

    fn area_variance(m: &Mineral, holes: &[usize]) -> f64 {
        let pts: Vec<Point> = holes
            .iter()
            .map(|&c| {
                let (x, y) = centre(c);
                Point {
                    x,
                    y,
                    z: 0.0,
                    grade: 1.0,
                }
            })
            .collect();
        let side = N as f64 * CELL;
        let s = Search {
            max: pts.len(),
            radius: f64::INFINITY,
            disc: kriging::discretise(side, side, 0.0, 8, 8, 1),
        };
        kriging::krige_at(&pts, side / 2.0, side / 2.0, 0.0, &m.variogram.unwrap(), &s)
            .unwrap()
            .variance
    }

    #[test]
    fn the_variance_cut_equals_a_full_re_krige() {
        let r = rules(PREREGISTRATION_V3);
        for m in [gold(), ree()] {
            let holes = grid_order(&r)[..17].to_vec();
            let cuts = variance_cuts(&m, &holes);
            let before = area_variance(&m, &holes);
            for c in [0, 401, 777, 1599] {
                let mut with = holes.clone();
                with.push(c);
                let want = before - area_variance(&m, &with);
                assert!(
                    (cuts[c] - want).abs() < 1e-9,
                    "{} cell {c}: {} vs {want}",
                    m.name,
                    cuts[c]
                );
            }
            assert!(holes.iter().all(|&h| cuts[h] == 0.0));
        }
    }

    #[test]
    fn version_3_voi_takes_the_biggest_cut_first_and_keeps_clear() {
        let (m, r) = (ree(), rules(PREREGISTRATION_V3));
        assert!(r.voi_variance && !rules(PREREGISTRATION_V2).voi_variance);
        let holes = grid_order(&r)[..9].to_vec();
        let cuts = variance_cuts(&m, &holes);
        let best = (0..N * N)
            .max_by(|&a, &b| cuts[a].total_cmp(&cuts[b]).then(b.cmp(&a)))
            .unwrap();
        let b = voi_variance_batch(&m, &r, &holes, 8);
        assert_eq!(b.len(), 8);
        assert_eq!(b[0], best);
        // Every pick is the best clear cut once the earlier picks are drilled,
        // at the frozen clearance and at a wider one that binds.
        for cells in [r.clearance_cells, 7.0] {
            let r = Rules {
                clearance_cells: cells,
                ..r.clone()
            };
            let b = voi_variance_batch(&m, &r, &holes, 8);
            let mut with = holes.clone();
            for &pick in &b {
                let cuts = variance_cuts(&m, &with);
                let clear = |c: usize| {
                    let (x, y) = centre(c);
                    with.iter().all(|&o| {
                        let (ox, oy) = centre(o);
                        (x - ox).hypot(y - oy) >= cells * CELL
                    })
                };
                let want = (0..N * N)
                    .filter(|&c| clear(c))
                    .max_by(|&a, &b| cuts[a].total_cmp(&cuts[b]).then(b.cmp(&a)))
                    .unwrap();
                assert_eq!(pick, want, "clearance {cells}");
                with.push(pick);
            }
        }
        // The drill loop uses this rule for version 3 and the screening score before.
        let e = estimate(&m, &r, &twin(&m, 0).assay, &holes);
        assert_eq!(next_batch(&m, &r, &e, &holes, 8, Strategy::Voi), b);
        let r2 = rules(PREREGISTRATION_V2);
        assert_eq!(
            next_batch(&m, &r2, &e, &holes, 8, Strategy::Voi),
            voi_batch(&m, &r2, &e, &holes, 8)
        );
        // The grid arm is version 2's, so the two versions pair.
        let t = twin(&m, 0);
        assert_eq!(
            drill(&m, &r, &t, Strategy::Grid),
            drill(&m, &r2, &t, Strategy::Grid)
        );
        assert_eq!(sets(PREREGISTRATION_V3).len(), 6);
    }

    #[test]
    fn nothing_above_cut_off_is_not_built() {
        let m = ree();
        assert_eq!(project_npv(&m, &vec![m.cutoff * 0.99; N * N]), 0.0);
        assert!(project_npv(&m, &vec![m.cutoff * 3.0; N * N]) > 0.0);
    }
}
