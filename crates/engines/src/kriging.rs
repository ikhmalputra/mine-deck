//! E10 variography and ordinary block kriging.
//!
//! References: Isaaks & Srivastava (1989), *An Introduction to Applied
//! Geostatistics*; Deutsch & Journel (1998), GSLIB. The tests check the
//! kriging system's defining properties: weights sum to one, the estimate is
//! exact at a datum when there is no nugget, and the symmetric two-point case
//! gives the textbook variance. The variogram fit must recover the spherical
//! model it was given.
//!
//! What it does not do: multiple nested structures, a 3-D rotation beyond
//! azimuth, or a GSLIB `kt3d` regression on the GSLIB test data (that check
//! is planned once the data set is in `fixtures/`).

use crate::estimate::{Blocks, Point};

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E10 ordinary kriging";

/// A nugget plus one anisotropic spherical structure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Variogram {
    /// Nugget.
    pub nugget: f64,
    /// Partial sill of the spherical structure.
    pub sill: f64,
    /// Range along the major axis, m.
    pub range: f64,
    /// Major-axis azimuth, degrees from north.
    pub azimuth: f64,
    /// Minor horizontal range ÷ major range.
    pub minor_ratio: f64,
    /// Vertical range ÷ major range.
    pub vert_ratio: f64,
}

impl Variogram {
    /// Anisotropic distance, scaled to the major axis.
    pub fn dist(&self, dx: f64, dy: f64, dz: f64) -> f64 {
        let a = self.azimuth.to_radians();
        let major = dx * a.sin() + dy * a.cos();
        let minor = dx * a.cos() - dy * a.sin();
        (major * major + (minor / self.minor_ratio).powi(2) + (dz / self.vert_ratio).powi(2)).sqrt()
    }

    /// γ(h).
    pub fn gamma(&self, h: f64) -> f64 {
        if h <= 1e-12 {
            return 0.0;
        }
        if h >= self.range {
            return self.nugget + self.sill;
        }
        let r = h / self.range;
        self.nugget + self.sill * (1.5 * r - 0.5 * r * r * r)
    }

    /// C(h) = C(0) − γ(h).
    pub fn cov(&self, h: f64) -> f64 {
        self.nugget + self.sill - self.gamma(h)
    }
}

/// One lag of an experimental variogram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lag {
    /// Mean separation, m.
    pub h: f64,
    /// Semivariance.
    pub gamma: f64,
    /// Pairs.
    pub pairs: usize,
}

/// Experimental semivariogram, with distances scaled by the model's
/// anisotropy when one is given.
pub fn experimental(points: &[Point], lag: f64, n_lags: usize, m: Option<&Variogram>) -> Vec<Lag> {
    let mut sum = vec![0.0; n_lags];
    let mut cnt = vec![0usize; n_lags];
    let mut hs = vec![0.0; n_lags];
    for (i, p) in points.iter().enumerate() {
        for q in &points[i + 1..] {
            let (dx, dy, dz) = (q.x - p.x, q.y - p.y, q.z - p.z);
            let h = match m {
                Some(m) => m.dist(dx, dy, dz),
                None => (dx * dx + dy * dy + dz * dz).sqrt(),
            };
            let k = (h / lag + 0.5).floor() as usize;
            if k < 1 || k > n_lags {
                continue;
            }
            sum[k - 1] += 0.5 * (p.grade - q.grade).powi(2);
            cnt[k - 1] += 1;
            hs[k - 1] += h;
        }
    }
    (0..n_lags)
        .filter(|&k| cnt[k] > 0)
        .map(|k| Lag {
            h: hs[k] / cnt[k] as f64,
            gamma: sum[k] / cnt[k] as f64,
            pairs: cnt[k],
        })
        .collect()
}

/// Fit nugget, sill and range of a spherical model by weighted least squares
/// with Cressie's weights (pairs ÷ γ²), on a grid search. Anisotropy is kept
/// from `base`.
pub fn fit_spherical(lags: &[Lag], base: &Variogram) -> Variogram {
    if lags.len() < 3 {
        return *base;
    }
    let max_h = lags[lags.len() - 1].h;
    let variance = lags.iter().map(|l| l.gamma).fold(0.0, f64::max);
    if variance <= 0.0 {
        return *base;
    }
    let mut best = *base;
    let mut best_err = f64::INFINITY;
    for ai in 1..=60 {
        let range = max_h * 1.2 * ai as f64 / 60.0;
        for ni in 0..=20 {
            for ti in 0..=10 {
                let tot = variance * (0.7 + 0.06 * ti as f64);
                let nugget = tot * ni as f64 / 40.0;
                let m = Variogram {
                    nugget,
                    sill: tot - nugget,
                    range,
                    ..*base
                };
                let err: f64 = lags
                    .iter()
                    .map(|l| {
                        let g = m.gamma(l.h);
                        l.pairs as f64 / (g * g).max(1e-12) * (l.gamma - g).powi(2)
                    })
                    .sum();
                if err < best_err {
                    best_err = err;
                    best = m;
                }
            }
        }
    }
    best
}

/// Solve A x = b by Gaussian elimination with partial pivoting. `None` if singular.
pub fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let piv = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[piv][c].abs() < 1e-14 {
            return None;
        }
        a.swap(piv, c);
        b.swap(piv, c);
        let (head, tail) = a.split_at_mut(c + 1);
        let pivot = &head[c];
        for (off, row) in tail.iter_mut().enumerate() {
            let f = row[c] / pivot[c];
            if f == 0.0 {
                continue;
            }
            for (x, p) in row[c..n].iter_mut().zip(&pivot[c..n]) {
                *x -= f * p;
            }
            b[c + 1 + off] -= f * b[c];
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let s: f64 = b[r] - (r + 1..n).map(|k| a[r][k] * x[k]).sum::<f64>();
        x[r] = s / a[r][r];
    }
    Some(x)
}

/// Neighbourhood and block discretisation.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    /// Most data used.
    pub max: usize,
    /// Search radius, in anisotropic distance.
    pub radius: f64,
    /// Offsets that discretise the block; `[(0,0,0)]` is point kriging.
    pub disc: Vec<(f64, f64, f64)>,
}

/// One kriged location.
#[derive(Debug, Clone, PartialEq)]
pub struct Krige {
    /// Estimate.
    pub est: f64,
    /// Kriging variance.
    pub variance: f64,
    /// Weights, by datum.
    pub weights: Vec<f64>,
    /// Indices of the data used.
    pub idx: Vec<usize>,
    /// Lagrange multiplier.
    pub mu: f64,
}

/// Ordinary kriging at (x, y, z).
pub fn krige_at(pts: &[Point], x: f64, y: f64, z: f64, m: &Variogram, s: &Search) -> Option<Krige> {
    let mut nb: Vec<(usize, f64)> = pts
        .iter()
        .enumerate()
        .map(|(i, p)| (i, m.dist(p.x - x, p.y - y, p.z - z)))
        .filter(|&(_, d)| d <= s.radius)
        .collect();
    nb.sort_by(|a, b| a.1.total_cmp(&b.1));
    nb.truncate(s.max);
    let n = nb.len();
    if n < 2 {
        return None;
    }
    let p: Vec<&Point> = nb.iter().map(|&(i, _)| &pts[i]).collect();
    let nd = s.disc.len() as f64;
    let mut a = Vec::with_capacity(n + 1);
    let mut b = vec![0.0; n + 1];
    for i in 0..n {
        let mut row = vec![1.0; n + 1];
        for j in 0..n {
            row[j] = m.cov(m.dist(p[i].x - p[j].x, p[i].y - p[j].y, p[i].z - p[j].z));
        }
        a.push(row);
        b[i] = s
            .disc
            .iter()
            .map(|d| m.cov(m.dist(p[i].x - (x + d.0), p[i].y - (y + d.1), p[i].z - (z + d.2))))
            .sum::<f64>()
            / nd;
    }
    let mut last = vec![1.0; n + 1];
    last[n] = 0.0;
    a.push(last);
    b[n] = 1.0;
    let rhs = b.clone();
    let w = solve(a, b)?;
    let mut cvv = 0.0;
    for d1 in &s.disc {
        for d2 in &s.disc {
            cvv += m.cov(m.dist(d1.0 - d2.0, d1.1 - d2.1, d1.2 - d2.2));
        }
    }
    cvv /= nd * nd;
    let est = (0..n).map(|i| w[i] * p[i].grade).sum();
    let wc: f64 = (0..n).map(|i| w[i] * rhs[i]).sum();
    Some(Krige {
        est,
        variance: (cvv - wc - w[n]).max(0.0),
        weights: w[..n].to_vec(),
        idx: nb.iter().map(|&(i, _)| i).collect(),
        mu: w[n],
    })
}

/// Offsets that discretise a block of size (dx, dy, dz) into nx·ny·nz points.
pub fn discretise(
    dx: f64,
    dy: f64,
    dz: f64,
    nx: usize,
    ny: usize,
    nz: usize,
) -> Vec<(f64, f64, f64)> {
    let mut out = Vec::with_capacity(nx * ny * nz);
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                out.push((
                    ((i as f64 + 0.5) / nx as f64 - 0.5) * dx,
                    ((j as f64 + 0.5) / ny as f64 - 0.5) * dy,
                    ((k as f64 + 0.5) / nz as f64 - 0.5) * dz,
                ));
            }
        }
    }
    out
}

/// A kriged block model.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// Grade by block; `None` where too few data are in range.
    pub grades: Vec<Option<f64>>,
    /// Kriging variance by block.
    pub variance: Vec<Option<f64>>,
}

/// Krige every block of a grid (2×2×2 discretisation).
pub fn krige_blocks(
    pts: &[Point],
    blocks: &Blocks,
    m: &Variogram,
    max: usize,
    radius: f64,
) -> Model {
    let s = Search {
        max,
        radius,
        disc: discretise(blocks.dx, blocks.dy, blocks.dz, 2, 2, 2),
    };
    let mut grades = Vec::with_capacity(blocks.len());
    let mut variance = Vec::with_capacity(blocks.len());
    for n in 0..blocks.len() {
        let (x, y, z) = blocks.centre(n);
        match krige_at(pts, x, y, z, m, &s) {
            Some(k) => {
                grades.push(Some(k.est.max(0.0)));
                variance.push(Some(k.variance));
            }
            None => {
                grades.push(None);
                variance.push(None);
            }
        }
    }
    Model { grades, variance }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit() -> Variogram {
        Variogram {
            nugget: 0.0,
            sill: 1.0,
            range: 100.0,
            azimuth: 0.0,
            minor_ratio: 1.0,
            vert_ratio: 1.0,
        }
    }

    fn p(x: f64, y: f64, g: f64) -> Point {
        Point {
            x,
            y,
            z: 0.0,
            grade: g,
        }
    }

    fn point_search() -> Search {
        Search {
            max: 10,
            radius: 500.0,
            disc: vec![(0.0, 0.0, 0.0)],
        }
    }

    fn four() -> Vec<Point> {
        vec![
            p(0.0, 0.0, 1.0),
            p(50.0, 0.0, 3.0),
            p(0.0, 50.0, 2.0),
            p(60.0, 70.0, 5.0),
        ]
    }

    #[test]
    fn weights_sum_to_one() {
        let k = krige_at(&four(), 20.0, 20.0, 0.0, &unit(), &point_search()).unwrap();
        assert!((k.weights.iter().sum::<f64>() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn exact_at_a_datum_without_nugget() {
        let k = krige_at(&four(), 50.0, 0.0, 0.0, &unit(), &point_search()).unwrap();
        assert!((k.est - 3.0).abs() < 1e-8);
        assert!(k.variance.abs() < 1e-8);
    }

    #[test]
    fn symmetric_two_point_textbook_variance() {
        let m = unit();
        let two = vec![p(-30.0, 0.0, 2.0), p(30.0, 0.0, 4.0)];
        let k = krige_at(&two, 0.0, 0.0, 0.0, &m, &point_search()).unwrap();
        assert!((k.est - 3.0).abs() < 1e-10);
        let c30 = m.cov(30.0);
        let c60 = m.cov(60.0);
        let mu = c30 - (1.0 + c60) / 2.0;
        assert!((k.variance - (1.0 - c30 - mu)).abs() < 1e-10);
    }

    #[test]
    fn fit_recovers_the_model() {
        let truth = Variogram {
            nugget: 0.2,
            sill: 0.8,
            range: 120.0,
            ..unit()
        };
        let lags: Vec<Lag> = (1..=12)
            .map(|k| Lag {
                h: k as f64 * 15.0,
                gamma: truth.gamma(k as f64 * 15.0),
                pairs: 500,
            })
            .collect();
        let fit = fit_spherical(&lags, &unit());
        assert!((fit.range - 120.0).abs() / 120.0 < 0.06, "{fit:?}");
        assert!((fit.nugget + fit.sill - 1.0).abs() < 0.05);
    }

    #[test]
    fn constant_field_has_zero_variogram() {
        let pts: Vec<Point> = (0..50).map(|k| p(k as f64 * 10.0, 0.0, 7.0)).collect();
        assert!(experimental(&pts, 10.0, 5, None)
            .iter()
            .all(|l| l.gamma == 0.0));
    }

    #[test]
    fn block_variance_below_point_variance() {
        let m = Variogram {
            nugget: 0.1,
            sill: 0.9,
            ..unit()
        };
        let pt = krige_at(&four(), 25.0, 25.0, 0.0, &m, &point_search()).unwrap();
        let blk = krige_at(
            &four(),
            25.0,
            25.0,
            0.0,
            &m,
            &Search {
                disc: discretise(20.0, 20.0, 1.0, 3, 3, 1),
                ..point_search()
            },
        )
        .unwrap();
        assert!(blk.variance < pt.variance);
    }
}
