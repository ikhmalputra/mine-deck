//! E10 variography and ordinary block kriging.
//!
//! References: Isaaks & Srivastava (1989), *An Introduction to Applied
//! Geostatistics*; Deutsch & Journel (1998), GSLIB. The tests check the
//! kriging system's defining properties: weights sum to one, the estimate is
//! exact at a datum when there is no nugget, and the symmetric two-point case
//! gives the textbook variance. The variogram fit must recover the spherical
//! model it was given.
//!
//! `reference.rs` also matches GSLIB `kt3d` on a tilted 3-D case, as point
//! and as block kriging.
//!
//! What it does not do: multiple nested structures, or a `kt3d` run on
//! GSLIB's own `cluster.dat`.

use crate::estimate::{Blocks, Point};

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E10 ordinary kriging";

/// A nugget plus one anisotropic spherical structure.
///
/// The anisotropy is an ellipsoid in a plane: the plane strikes along
/// `azimuth` and dips `dip` degrees to the right of strike (dip direction =
/// azimuth + 90°); the major axis lies in the plane, `rake` degrees down
/// from strike; the semi-major axis is in the plane at right angles to it,
/// and the minor axis is normal to the plane. With dip and rake 0 the major
/// axis is horizontal along `azimuth`, the semi-major horizontal across it
/// and the minor vertical.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Variogram {
    /// Nugget.
    pub nugget: f64,
    /// Partial sill of the spherical structure.
    pub sill: f64,
    /// Range along the major axis, m.
    pub range: f64,
    /// Strike of the anisotropy plane, degrees from north.
    pub azimuth: f64,
    /// Semi-major range ÷ major range.
    pub minor_ratio: f64,
    /// Minor range (normal to the plane) ÷ major range.
    pub vert_ratio: f64,
    /// Dip of the plane, degrees.
    pub dip: f64,
    /// Rake of the major axis in the plane, degrees from strike.
    pub rake: f64,
    /// Shape of the structure.
    pub shape: Shape,
}

/// The shape of the variogram's one structure (GSLIB conventions: `range`
/// is the range of the spherical and the practical range, where 95% of the
/// sill is reached, of the exponential).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    /// 1.5 r − 0.5 r³ up to the range, then the sill.
    #[default]
    Spherical,
    /// 1 − exp(−3h / range).
    Exponential,
}

impl Default for Variogram {
    fn default() -> Self {
        Variogram {
            nugget: 0.0,
            sill: 1.0,
            range: 60.0,
            azimuth: 0.0,
            minor_ratio: 1.0,
            vert_ratio: 1.0,
            dip: 0.0,
            rake: 0.0,
            shape: Shape::Spherical,
        }
    }
}

/// A 3-vector (east, north, up).
pub type V3 = (f64, f64, f64);

fn dot(a: V3, b: V3) -> f64 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}

/// The plane's strike and down-dip unit vectors.
pub fn plane_axes(azimuth: f64, dip: f64) -> (V3, V3) {
    let (a, d) = (azimuth.to_radians(), dip.to_radians());
    let strike = (a.sin(), a.cos(), 0.0);
    // Dip direction is strike + 90°: (cos a, −sin a) horizontally.
    let down = (d.cos() * a.cos(), -d.cos() * a.sin(), -d.sin());
    (strike, down)
}

/// Major, semi-major and minor unit vectors for a plane and rake.
pub fn axes(azimuth: f64, dip: f64, rake: f64) -> (V3, V3, V3) {
    let (s, d) = plane_axes(azimuth, dip);
    let r = rake.to_radians();
    let (c, sn) = (r.cos(), r.sin());
    let major = (c * s.0 + sn * d.0, c * s.1 + sn * d.1, c * s.2 + sn * d.2);
    let semi = (
        -sn * s.0 + c * d.0,
        -sn * s.1 + c * d.1,
        -sn * s.2 + c * d.2,
    );
    let n = (
        s.1 * d.2 - s.2 * d.1,
        s.2 * d.0 - s.0 * d.2,
        s.0 * d.1 - s.1 * d.0,
    );
    (major, semi, n)
}

impl Variogram {
    /// The major, semi-major and minor axes.
    pub fn axes(&self) -> (V3, V3, V3) {
        axes(self.azimuth, self.dip, self.rake)
    }

    /// Anisotropic distance, scaled to the major axis.
    pub fn dist(&self, dx: f64, dy: f64, dz: f64) -> f64 {
        let (a, b, c) = self.axes();
        let v = (dx, dy, dz);
        (dot(v, a).powi(2)
            + (dot(v, b) / self.minor_ratio).powi(2)
            + (dot(v, c) / self.vert_ratio).powi(2))
        .sqrt()
    }

    /// γ(h).
    pub fn gamma(&self, h: f64) -> f64 {
        if h <= 1e-12 {
            return 0.0;
        }
        let r = h / self.range;
        match self.shape {
            Shape::Spherical if r >= 1.0 => self.nugget + self.sill,
            Shape::Spherical => self.nugget + self.sill * (1.5 * r - 0.5 * r * r * r),
            Shape::Exponential => self.nugget + self.sill * (1.0 - (-3.0 * r).exp()),
        }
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

/// Which pairs a directional variogram uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    /// Near-horizontal pairs (plunge under 30°) whose azimuth is within
    /// `tol` degrees of `azimuth` (either way along the line).
    Horizontal {
        /// Azimuth, degrees from north.
        azimuth: f64,
        /// Half-angle tolerance, degrees.
        tol: f64,
    },
    /// Near-vertical pairs (plunge over 60°).
    Vertical,
    /// Pairs within `tol` degrees of a 3-D axis (either way along it).
    Axis {
        /// Unit vector.
        u: V3,
        /// Half-angle tolerance, degrees.
        tol: f64,
    },
}

/// A directional experimental semivariogram (Euclidean separations).
pub fn directional(points: &[Point], lag: f64, n_lags: usize, dir: Direction) -> Vec<Lag> {
    let mut sum = vec![0.0; n_lags];
    let mut cnt = vec![0usize; n_lags];
    let mut hs = vec![0.0; n_lags];
    for (i, p) in points.iter().enumerate() {
        for q in &points[i + 1..] {
            let (dx, dy, dz) = (q.x - p.x, q.y - p.y, q.z - p.z);
            let hh = (dx * dx + dy * dy).sqrt();
            let h = (hh * hh + dz * dz).sqrt();
            if h <= 0.0 {
                continue;
            }
            let plunge = dz.abs().atan2(hh).to_degrees();
            let keep = match dir {
                Direction::Vertical => plunge > 60.0,
                Direction::Axis { u, tol } => {
                    dot((dx, dy, dz), u).abs() / h >= tol.to_radians().cos()
                }
                Direction::Horizontal { azimuth, tol } => {
                    if plunge >= 30.0 {
                        false
                    } else {
                        let az = dx.atan2(dy).to_degrees();
                        let diff = (az - azimuth).rem_euclid(180.0);
                        diff.min(180.0 - diff) <= tol
                    }
                }
            };
            if !keep {
                continue;
            }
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

/// Fit only the range of a spherical model with nugget and sill held,
/// weighted by pairs ÷ γ². `None` with fewer than three lags.
pub fn fit_range(lags: &[Lag], nugget: f64, sill: f64, max_range: f64) -> Option<f64> {
    // Lags with few pairs are noise; a direction needs three good lags.
    let lags: Vec<Lag> = lags.iter().copied().filter(|l| l.pairs >= 20).collect();
    if lags.len() < 3 {
        return None;
    }
    let min_range = lags[0].h * 0.5;
    let mut best = None;
    let mut best_err = f64::INFINITY;
    for i in 0..=200 {
        let range = min_range + (max_range - min_range) * i as f64 / 200.0;
        let m = Variogram {
            nugget,
            sill,
            range,
            ..Variogram::default()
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
            best = Some(range);
        }
    }
    best
}

/// An anisotropic fit and the directional variograms behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct Anisotropic {
    /// The fitted model.
    pub model: Variogram,
    /// Experimental variogram along the major axis.
    pub major: Vec<Lag>,
    /// Along the semi-major axis.
    pub semi: Vec<Lag>,
    /// Along the minor axis (normal to the plane).
    pub minor: Vec<Lag>,
    /// Fitted range along each rake tried in the plane (rake, range).
    pub rose: Vec<(f64, f64)>,
    /// Composites used to find the plane (above background and the 75th percentile).
    pub plane_points: usize,
}

/// Eigenvector of the smallest eigenvalue of a symmetric 3×3 matrix (Jacobi).
#[allow(clippy::needless_range_loop)] // index form mirrors the textbook rotation
fn smallest_eigenvector(mut a: [[f64; 3]; 3]) -> V3 {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut big) = (0, 1, 0.0);
        for i in 0..3 {
            for j in i + 1..3 {
                if a[i][j].abs() > big {
                    big = a[i][j].abs();
                    p = i;
                    q = j;
                }
            }
        }
        if big < 1e-12 {
            break;
        }
        let theta = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
        let (c, s) = (theta.cos(), theta.sin());
        let mut b = a;
        for k in 0..3 {
            b[k][p] = c * a[k][p] - s * a[k][q];
            b[k][q] = s * a[k][p] + c * a[k][q];
        }
        let mut cc = b;
        for k in 0..3 {
            cc[p][k] = c * b[p][k] - s * b[q][k];
            cc[q][k] = s * b[p][k] + c * b[q][k];
        }
        a = cc;
        for row in v.iter_mut() {
            let (x, y) = (row[p], row[q]);
            row[p] = c * x - s * y;
            row[q] = s * x + c * y;
        }
    }
    let k = (0..3)
        .min_by(|&i, &j| a[i][i].total_cmp(&a[j][j]))
        .unwrap_or(2);
    (v[0][k], v[1][k], v[2][k])
}

/// Strike and dip of the best-fit plane through points (principal
/// components: the plane is normal to the direction of least spread).
pub fn plane_of(points: &[Point]) -> Option<(f64, f64)> {
    if points.len() < 10 {
        return None;
    }
    let n = points.len() as f64;
    let m = (
        points.iter().map(|p| p.x).sum::<f64>() / n,
        points.iter().map(|p| p.y).sum::<f64>() / n,
        points.iter().map(|p| p.z).sum::<f64>() / n,
    );
    let mut c = [[0.0; 3]; 3];
    for p in points {
        let d = [p.x - m.0, p.y - m.1, p.z - m.2];
        for (row, di) in c.iter_mut().zip(d) {
            for (cell, dj) in row.iter_mut().zip(d) {
                *cell += di * dj / n;
            }
        }
    }
    let mut nrm = smallest_eigenvector(c);
    if nrm.2 < 0.0 {
        nrm = (-nrm.0, -nrm.1, -nrm.2);
    }
    let dip = nrm.2.clamp(-1.0, 1.0).acos().to_degrees();
    // The upward normal leans toward the dip direction.
    let dip_dir = nrm.0.atan2(nrm.1).to_degrees();
    let strike = if dip < 1.0 {
        0.0
    } else {
        (dip_dir - 90.0).rem_euclid(360.0)
    };
    Some((strike, dip))
}

/// The background threshold of sorted grades: exp(median + 3 × 1.4826 ×
/// MAD) of the positive grades' logs (Reimann, Filzmoser and Garrett 2005).
fn background_threshold(sorted: &[f64]) -> Option<f64> {
    let logs: Vec<f64> = sorted
        .iter()
        .filter(|g| **g > 0.0)
        .map(|g| g.ln())
        .collect();
    if logs.len() < 10 {
        return None;
    }
    let mid = |v: &[f64]| v[v.len() / 2];
    let m = mid(&logs);
    let mut dev: Vec<f64> = logs.iter().map(|l| (l - m).abs()).collect();
    dev.sort_by(f64::total_cmp);
    Some((m + 3.0 * 1.4826 * mid(&dev)).exp())
}

/// Fit an anisotropic spherical model. Nugget and sill come from the
/// omnidirectional variogram. The plane is the best-fit plane through the
/// composites above both the 75th percentile and the background threshold,
/// the median plus three robust spreads (1.4826 × MAD) of log grade
/// (horizontal if there are too few). A narrow vein is often less than a
/// quarter of the composites, and the rest of a top quarter would be
/// background scattered round the drilling. With fewer than ten above the
/// threshold, the top quarter stands in.
/// In that plane the range is fitted along rakes 0° to 165° (15° steps,
/// ±22.5° cones); the longest is the major axis, the semi-major is at right
/// angles to it in the plane, and the minor is normal to the plane, in a
/// ±45° cone.
/// Directions with too few pairs take the omnidirectional range.
pub fn fit_anisotropic(points: &[Point], lag: f64, n_lags: usize) -> Anisotropic {
    let omni = fit_spherical(
        &experimental(points, lag, n_lags, None),
        &Variogram::default(),
    );
    let mut grades: Vec<f64> = points.iter().map(|p| p.grade).collect();
    grades.sort_by(f64::total_cmp);
    let q75 = grades.get(grades.len() * 3 / 4).copied().unwrap_or(0.0);
    let above = |cut: f64| -> Vec<Point> {
        points
            .iter()
            .copied()
            .filter(|p| p.grade >= cut && p.grade > 0.0)
            .collect()
    };
    let high = match background_threshold(&grades) {
        Some(t) if above(t.max(q75)).len() >= 10 => above(t.max(q75)),
        _ => above(q75),
    };
    let (azimuth, dip) = plane_of(&high).unwrap_or((0.0, 0.0));
    let max_range = lag * n_lags as f64 * 1.5;
    let fit = |l: &[Lag]| fit_range(l, omni.nugget, omni.sill, max_range).unwrap_or(omni.range);
    let along = |u: V3| directional(points, lag, n_lags, Direction::Axis { u, tol: 22.5 });
    let rose: Vec<(f64, f64)> = (0..12)
        .map(|k| {
            let rake = k as f64 * 15.0;
            (rake, fit(&along(axes(azimuth, dip, rake).0)))
        })
        .collect();
    let (rake, major_range) = rose
        .iter()
        .copied()
        .fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    let (ma, se, mi) = axes(azimuth, dip, rake);
    // Across a vein the short pairs are down the holes, which rarely run
    // within 22.5° of the normal.
    let minor = directional(points, lag, n_lags, Direction::Axis { u: mi, tol: 45.0 });
    let (major, semi) = (along(ma), along(se));
    let major_range = major_range.max(1e-6);
    let model = Variogram {
        range: major_range,
        azimuth,
        dip,
        rake,
        minor_ratio: (fit(&semi) / major_range).clamp(0.02, 1.0),
        vert_ratio: (fit(&minor) / major_range).clamp(0.02, 1.0),
        ..omni
    };
    Anisotropic {
        model,
        major,
        semi,
        minor,
        rose,
        plane_points: high.len(),
    }
}

/// Cross-validation statistics: each datum estimated without its own hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossValidation {
    /// Data estimated.
    pub n: usize,
    /// Mean of estimate − truth (bias; 0 is unbiased).
    pub mean_error: f64,
    /// Root mean squared error.
    pub rmse: f64,
    /// Correlation of estimate and truth.
    pub correlation: f64,
    /// Slope of truth regressed on estimate (1 means no conditional bias;
    /// under 1 means high estimates are too high).
    pub slope: f64,
}

/// Summarise estimates against the truths they left out. `None` entries are skipped.
pub fn cross_validation(truth: &[f64], est: &[Option<f64>]) -> Option<CrossValidation> {
    let pairs: Vec<(f64, f64)> = truth
        .iter()
        .zip(est)
        .filter_map(|(t, e)| e.map(|e| (*t, e)))
        .collect();
    let n = pairs.len();
    if n < 3 {
        return None;
    }
    let nf = n as f64;
    let mt = pairs.iter().map(|p| p.0).sum::<f64>() / nf;
    let me = pairs.iter().map(|p| p.1).sum::<f64>() / nf;
    let (mut ste, mut see, mut stt, mut sq) = (0.0, 0.0, 0.0, 0.0);
    for (t, e) in &pairs {
        ste += (t - mt) * (e - me);
        see += (e - me).powi(2);
        stt += (t - mt).powi(2);
        sq += (e - t).powi(2);
    }
    Some(CrossValidation {
        n,
        mean_error: me - mt,
        rmse: (sq / nf).sqrt(),
        correlation: if see > 0.0 && stt > 0.0 {
            ste / (see * stt).sqrt()
        } else {
            0.0
        },
        slope: if see > 0.0 { ste / see } else { 0.0 },
    })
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
    /// Slope of the true value regressed on the estimate: 1 means no
    /// conditional bias.
    pub slope: f64,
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
    // A block averages the nugget away: GSLIB `kt3d` drops it where a
    // discretisation point meets itself.
    if s.disc.len() > 1 {
        cvv -= nd * m.nugget;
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
        // Cov(Z, Z*) = Σwb and Var(Z*) = Σwb − μ, since Cw = b − μ.
        slope: if wc - w[n] > 0.0 {
            wc / (wc - w[n])
        } else {
            0.0
        },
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

    /// Holes cut a 3 m vein at 28° off its normal, sampled every 2 m. The
    /// range across the vein must come from those down-hole pairs, which a
    /// 22.5° cone round the normal leaves out.
    #[test]
    fn the_range_across_a_thin_vein_is_short() {
        let mut r = mine_deck_platform::SplitMix64::new(5);
        let (strike, dip) = (69.0f64.to_radians(), 63.0f64.to_radians());
        let dd = strike + std::f64::consts::FRAC_PI_2;
        // Unit vectors: along strike, down dip, and the plane's normal.
        let along = (strike.sin(), strike.cos(), 0.0);
        let down = (dd.sin() * dip.cos(), dd.cos() * dip.cos(), -dip.sin());
        let normal = (dd.sin() * dip.sin(), dd.cos() * dip.sin(), dip.cos());
        // Holes run 28° off the normal, tilted down dip.
        let t = 28.0f64.to_radians();
        let hole = (
            normal.0 * t.cos() + down.0 * t.sin(),
            normal.1 * t.cos() + down.1 * t.sin(),
            normal.2 * t.cos() + down.2 * t.sin(),
        );
        let mut pts = Vec::new();
        for i in 0..9 {
            for j in 0..3 {
                let (u, v) = (40.0 * f64::from(i) - 160.0, 50.0 * f64::from(j) + 30.0);
                let o = (
                    u * along.0 + v * down.0,
                    u * along.1 + v * down.1,
                    u * along.2 + v * down.2,
                );
                for k in -15..=15 {
                    let s = 2.0 * f64::from(k);
                    let p = (o.0 + s * hole.0, o.1 + s * hole.1, o.2 + s * hole.2);
                    let d = p.0 * normal.0 + p.1 * normal.1 + p.2 * normal.2;
                    let rich = 1.0 + 0.5 * (u / 80.0).sin();
                    let g = 0.01 + 3.0 * rich * (-(d / 3.0).powi(2) / 2.0).exp();
                    pts.push(Point {
                        x: p.0,
                        y: p.1,
                        z: p.2,
                        grade: g * (0.5 * r.next_normal() - 0.125).exp(),
                    });
                }
            }
        }
        let a = fit_anisotropic(&pts, 10.0, 14);
        let across = a.model.range * a.model.vert_ratio;
        assert!(
            across < 0.25 * a.model.range && across > 4.0,
            "across {across:.1} m of {:?}",
            a.model
        );
    }

    /// A narrow vein is a small share of the composites: the plane must come
    /// from the vein, not from the richest of the background.
    #[test]
    fn the_plane_follows_a_narrow_vein_in_background() {
        let mut r = mine_deck_platform::SplitMix64::new(3);
        let (strike, dip) = (69.0f64.to_radians(), 63.0f64.to_radians());
        let along = (strike.sin(), strike.cos(), 0.0);
        let dd = strike + std::f64::consts::FRAC_PI_2;
        let down = (dd.sin() * dip.cos(), dd.cos() * dip.cos(), -dip.sin());
        let mut pts = Vec::new();
        for _ in 0..60 {
            let (u, v) = (300.0 * r.next_f64() - 150.0, 150.0 * r.next_f64());
            pts.push(Point {
                x: u * along.0 + v * down.0,
                y: u * along.1 + v * down.1,
                z: v * down.2,
                grade: 2.0 + r.next_f64(),
            });
        }
        for _ in 0..1140 {
            pts.push(Point {
                x: 400.0 * r.next_f64() - 200.0,
                y: 400.0 * r.next_f64() - 200.0,
                z: -150.0 * r.next_f64(),
                grade: 0.01 * (0.7 * r.next_normal()).exp(),
            });
        }
        let a = fit_anisotropic(&pts, 10.0, 14);
        let daz = (a.model.azimuth - 69.0).rem_euclid(180.0);
        assert!(daz.min(180.0 - daz) < 3.0, "{:?}", a.model);
        assert!((a.model.dip - 63.0).abs() < 3.0, "{:?}", a.model);
    }

    fn unit() -> Variogram {
        Variogram {
            nugget: 0.0,
            sill: 1.0,
            range: 100.0,
            azimuth: 0.0,
            minor_ratio: 1.0,
            vert_ratio: 1.0,
            dip: 0.0,
            rake: 0.0,
            shape: Shape::Spherical,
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
    fn slope_of_regression_is_the_covariance_over_the_estimate_variance() {
        let m = Variogram {
            nugget: 0.2,
            sill: 0.8,
            ..unit()
        };
        let pts = four();
        let k = krige_at(&pts, 20.0, 30.0, 0.0, &m, &point_search()).unwrap();
        let cov = |a: &Point, x: f64, y: f64| m.cov(m.dist(a.x - x, a.y - y, 0.0));
        let (mut to_truth, mut spread) = (0.0, 0.0);
        for (wi, &i) in k.weights.iter().zip(&k.idx) {
            to_truth += wi * cov(&pts[i], 20.0, 30.0);
            for (wj, &j) in k.weights.iter().zip(&k.idx) {
                spread += wi * wj * cov(&pts[i], pts[j].x, pts[j].y);
            }
        }
        assert!((k.slope - to_truth / spread).abs() < 1e-10, "{k:?}");
        // At a datum with no nugget the estimate is the truth.
        let at = krige_at(&pts, 50.0, 0.0, 0.0, &unit(), &point_search()).unwrap();
        assert!((at.slope - 1.0).abs() < 1e-8);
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
    fn anisotropy_is_found_along_the_long_axis() {
        // A field that varies slowly north-east and fast north-west.
        let mut pts = Vec::new();
        for i in 0..30 {
            for j in 0..30 {
                let (x, y) = (i as f64 * 10.0, j as f64 * 10.0);
                let u = (x + y) / 2f64.sqrt();
                let v = (x - y) / 2f64.sqrt();
                pts.push(Point {
                    x,
                    y,
                    z: 0.0,
                    grade: (u / 120.0).sin() + (v / 18.0).sin(),
                });
            }
        }
        let a = fit_anisotropic(&pts, 10.0, 12);
        let (major, _, _) = a.model.axes();
        let az = major.0.atan2(major.1).to_degrees().rem_euclid(180.0);
        assert!((az - 45.0).abs() <= 15.0, "{az} {:?}", a.model);
        assert!(a.model.minor_ratio < 0.8, "{:?}", a.model);
    }

    #[test]
    fn finds_a_dipping_plane() {
        // Points on a plane striking 040° and dipping 60° to the south-east.
        let (s, d) = plane_axes(40.0, 60.0);
        let mut pts = Vec::new();
        for i in 0..20 {
            for j in 0..10 {
                let (u, v) = (i as f64 * 10.0, j as f64 * 10.0);
                pts.push(Point {
                    x: u * s.0 + v * d.0,
                    y: u * s.1 + v * d.1,
                    z: u * s.2 + v * d.2,
                    grade: 1.0,
                });
            }
        }
        let (az, dip) = plane_of(&pts).unwrap();
        let daz = (az - 40.0).rem_euclid(360.0);
        assert!(
            daz.min(360.0 - daz) < 1e-6 && (dip - 60.0).abs() < 1e-6,
            "{az} {dip}"
        );
    }

    #[test]
    fn rotation_with_no_dip_matches_the_horizontal_case() {
        let m = Variogram {
            azimuth: 30.0,
            minor_ratio: 0.5,
            vert_ratio: 0.25,
            ..Variogram::default()
        };
        let a = 30f64.to_radians();
        let (dx, dy, dz): (f64, f64, f64) = (3.0, -7.0, 2.0);
        let major = dx * a.sin() + dy * a.cos();
        let minor = dx * a.cos() - dy * a.sin();
        let want = (major * major + (minor / 0.5).powi(2) + (dz / 0.25).powi(2)).sqrt();
        assert!((m.dist(dx, dy, dz) - want).abs() < 1e-12);
    }

    #[test]
    fn cross_validation_of_a_perfect_estimate() {
        let t = [1.0, 2.0, 3.0, 4.0];
        let e: Vec<Option<f64>> = t.iter().map(|v| Some(*v)).collect();
        let x = cross_validation(&t, &e).unwrap();
        assert!(
            x.rmse.abs() < 1e-12
                && (x.slope - 1.0).abs() < 1e-12
                && (x.correlation - 1.0).abs() < 1e-12
        );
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
