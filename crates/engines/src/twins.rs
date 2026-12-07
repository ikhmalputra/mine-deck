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
//! What it does not do: the twins come from the same prior and variogram the
//! decision uses, which is the best case for both strategies; a hole gives
//! one grade for its cell, with no depth and no pit shell; kriging smooths
//! grades, and that bias is in the wrong-decision rate.

use mine_deck_platform::SplitMix64;
use serde_json::Value;

use crate::economics::{self, Year};
use crate::estimate::Point;
use crate::kriging::{self, Variogram};

/// The frozen pre-registration.
pub const PREREGISTRATION: &str = include_str!("../fixtures/twins/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "cdb7dfbd4ea1c4a2";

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
    let tonnes = ore.len() as f64 * m.tonnes_per_cell;
    let grade = ore.iter().sum::<f64>() / ore.len() as f64;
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
    let ys = schedule(m, grades);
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

    #[test]
    fn nothing_above_cut_off_is_not_built() {
        let m = ree();
        assert_eq!(project_npv(&m, &vec![m.cutoff * 0.99; N * N]), 0.0);
        assert!(project_npv(&m, &vec![m.cutoff * 3.0; N * N]) > 0.0);
    }
}
