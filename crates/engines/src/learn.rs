//! E5, learned from known deposits: logistic regression with spatial hold-out.
//!
//! The overlay in `prospectivity` takes its weights from judgement. This
//! engine learns them from where deposits are already known, the method the
//! plan names for E5 ("logistic regression with spatial cross-validation …
//! the uncertainty is a bootstrap over training points").
//!
//! - **Fit**: L2-regularised logistic regression by Newton's method (IRLS),
//!   on standardised features, with a weight per row so the few deposit cells
//!   can count as much as the many background cells.
//! - **Honest test**: deposits that sit close together are grouped (single
//!   linkage), and each group is hidden in turn. The model is refit without
//!   the group and without any ground within a buffer of it, then asked where
//!   the hidden deposits rank among all the ground. A model that has learned
//!   something puts hidden deposits in a small share of the ground; guessing
//!   puts them, on average, halfway.
//! - **Spread**: the groups are resampled with replacement and the model
//!   refit, giving each cell a mean rank and how much it moves.
//!
//! Background cells are treated as barren. They are not: some hold deposits
//! nobody has found, which is the point. The scores rank ground; they are not
//! the probability that a cell holds a deposit.
//!
//! Reference: for one binary feature with no penalty, the maximum-likelihood
//! fit reproduces the observed share in each class exactly (the saturated
//! model), which the tests check to 1e-9.

// Index loops read more plainly than iterator chains in the linear algebra below.
#![allow(clippy::needless_range_loop)]

use mine_deck_platform::Realisation;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E5 learned prospectivity";

/// A fitted model. Scores are on the standardised features.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    /// Weight per feature, per standard deviation of that feature.
    pub weights: Vec<f64>,
    /// Intercept.
    pub bias: f64,
    /// Feature means used to standardise.
    pub mean: Vec<f64>,
    /// Feature standard deviations used to standardise (1 where constant).
    pub sd: Vec<f64>,
    /// Newton steps taken.
    pub iterations: u32,
}

impl Fit {
    /// Linear score (log-odds) of one row of raw features.
    pub fn score(&self, row: &[f64]) -> f64 {
        self.bias + self.effects(row).iter().sum::<f64>()
    }

    /// What each feature adds to the log-odds, against a row of mean values.
    pub fn effects(&self, row: &[f64]) -> Vec<f64> {
        row.iter()
            .zip(&self.weights)
            .zip(self.mean.iter().zip(&self.sd))
            .map(|((v, w), (m, s))| w * (v - m) / s)
            .collect()
    }

    /// Fitted probability of one row.
    pub fn prob(&self, row: &[f64]) -> f64 {
        sigmoid(self.score(row))
    }
}

fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let e = z.exp();
        e / (1.0 + e)
    }
}

/// Fit an L2-regularised logistic regression.
///
/// `x` is one row per sample, `y` the label, `w` the weight of each row (0
/// leaves a row out). `l2` penalises the feature weights, not the intercept.
/// Returns `None` if the shapes disagree, there are no rows, or the weighted
/// data hold only one class.
pub fn fit(x: &[Vec<f64>], y: &[bool], w: &[f64], l2: f64) -> Option<Fit> {
    let n = x.len();
    if n == 0 || y.len() != n || w.len() != n {
        return None;
    }
    let p = x[0].len();
    if x.iter().any(|r| r.len() != p) {
        return None;
    }
    let (wp, wn) = y.iter().zip(w).fold(
        (0.0, 0.0),
        |(a, b), (&t, &v)| if t { (a + v, b) } else { (a, b + v) },
    );
    if wp <= 0.0 || wn <= 0.0 {
        return None;
    }
    // Weighted standardisation.
    let tot = wp + wn;
    let mut mean = vec![0.0; p];
    for (r, &v) in x.iter().zip(w) {
        for (m, a) in mean.iter_mut().zip(r) {
            *m += v * a / tot;
        }
    }
    let mut sd = vec![0.0; p];
    for (r, &v) in x.iter().zip(w) {
        for ((s, a), m) in sd.iter_mut().zip(r).zip(&mean) {
            *s += v * (a - m) * (a - m) / tot;
        }
    }
    for s in sd.iter_mut() {
        *s = if *s > 1e-24 { s.sqrt() } else { 1.0 };
    }
    // Newton on beta = (bias, weights).
    let k = p + 1;
    let mut beta = vec![0.0; k];
    beta[0] = (wp / wn).ln();
    let mut z = vec![0.0; k];
    let mut iterations = 0;
    for _ in 0..100 {
        iterations += 1;
        let mut g = vec![0.0; k];
        let mut h = vec![vec![0.0; k]; k];
        for ((r, &t), &v) in x.iter().zip(y).zip(w) {
            if v == 0.0 {
                continue;
            }
            z[0] = 1.0;
            for j in 0..p {
                z[j + 1] = (r[j] - mean[j]) / sd[j];
            }
            let eta: f64 = z.iter().zip(&beta).map(|(a, b)| a * b).sum();
            let mu = sigmoid(eta);
            let resid = v * ((if t { 1.0 } else { 0.0 }) - mu);
            let curv = v * mu * (1.0 - mu);
            for a in 0..k {
                g[a] += resid * z[a];
                for b in 0..=a {
                    h[a][b] += curv * z[a] * z[b];
                }
            }
        }
        for a in 1..k {
            g[a] -= l2 * beta[a];
            h[a][a] += l2;
        }
        for a in 0..k {
            for b in 0..a {
                h[b][a] = h[a][b];
            }
        }
        let step = solve(h, g)?;
        let mut big = 0.0f64;
        for (b, s) in beta.iter_mut().zip(&step) {
            *b += s;
            big = big.max(s.abs());
        }
        if big < 1e-12 {
            break;
        }
    }
    Some(Fit {
        bias: beta[0],
        weights: beta[1..].to_vec(),
        mean,
        sd,
        iterations,
    })
}

/// Solve `a x = b` by Gaussian elimination with partial pivoting.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let piv = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[piv][c].abs() < 1e-300 {
            return None;
        }
        a.swap(c, piv);
        b.swap(c, piv);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f != 0.0 {
                for j in c..n {
                    a[r][j] -= f * a[c][j];
                }
                b[r] -= f * b[c];
            }
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|j| a[r][j] * x[j]).sum();
        x[r] = (b[r] - s) / a[r][r];
    }
    Some(x)
}

/// Row weights that give the deposit rows, together, the same weight as the
/// background rows. Rows with `keep == false` get 0.
pub fn balanced(y: &[bool], keep: &[bool]) -> Vec<f64> {
    let pos = y.iter().zip(keep).filter(|(t, k)| **t && **k).count() as f64;
    let neg = y.iter().zip(keep).filter(|(t, k)| !**t && **k).count() as f64;
    let n = pos + neg;
    y.iter()
        .zip(keep)
        .map(|(&t, &k)| match (k, t) {
            (false, _) => 0.0,
            (true, true) => n / (2.0 * pos.max(1.0)),
            (true, false) => n / (2.0 * neg.max(1.0)),
        })
        .collect()
}

/// Group points closer than `link` to any other member (single linkage).
/// Returns a group number per point, numbered in order of first member.
pub fn groups(pts: &[(f64, f64)], link: f64) -> Vec<usize> {
    let n = pts.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    for a in 0..n {
        for b in a + 1..n {
            if (pts[a].0 - pts[b].0).hypot(pts[a].1 - pts[b].1) < link {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                parent[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    let mut ids = vec![usize::MAX; n];
    let mut next = 0;
    let mut out = vec![0; n];
    for a in 0..n {
        let r = root(&mut parent, a);
        if ids[r] == usize::MAX {
            ids[r] = next;
            next += 1;
        }
        out[a] = ids[r];
    }
    out
}

/// Share of `scores` strictly above `s`: 0 is the best cell, 1 the worst.
pub fn rank_of(scores: &[f64], s: f64) -> f64 {
    scores.iter().filter(|&&v| v > s).count() as f64 / scores.len().max(1) as f64
}

/// Each cell's rank as a share of the ground scoring higher (0 = best).
pub fn ranks(scores: &[f64]) -> Vec<f64> {
    let n = scores.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    let mut out = vec![0.0; n];
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && scores[order[j + 1]] == scores[order[i]] {
            j += 1;
        }
        for &k in &order[i..=j] {
            out[k] = i as f64 / n as f64;
        }
        i = j + 1;
    }
    out
}

/// The training problem: features per cell, where each cell is (km), and
/// which cells hold known deposits.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// Features, one row per cell.
    pub x: Vec<Vec<f64>>,
    /// Cell centres in km (any local frame).
    pub xy: Vec<(f64, f64)>,
    /// Index of the cell holding each known deposit (repeats allowed).
    pub sites: Vec<usize>,
    /// L2 penalty on the feature weights.
    pub l2: f64,
}

impl Problem {
    fn labels(&self) -> Vec<bool> {
        let mut y = vec![false; self.x.len()];
        for &s in &self.sites {
            y[s] = true;
        }
        y
    }

    /// Fit on every cell and every deposit.
    pub fn fit_all(&self) -> Option<Fit> {
        let y = self.labels();
        let keep = vec![true; y.len()];
        fit(&self.x, &y, &balanced(&y, &keep), self.l2)
    }
}

/// What the spatial hold-out found.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldOut {
    /// Group of each deposit (same order as `Problem::sites`).
    pub group: Vec<usize>,
    /// Rank of each deposit when its group was hidden: the share of all the
    /// ground the refit model scored higher. 0.5 is what guessing gives.
    pub rank: Vec<f64>,
}

impl HeldOut {
    /// Share of the hidden deposits found in the best `area` share of ground.
    pub fn captured(&self, area: f64) -> f64 {
        self.rank.iter().filter(|&&r| r < area).count() as f64 / self.rank.len().max(1) as f64
    }

    /// Median rank of the hidden deposits.
    pub fn median(&self) -> f64 {
        let mut r = self.rank.clone();
        r.sort_by(f64::total_cmp);
        let n = r.len();
        match n {
            0 => 0.5,
            _ if n % 2 == 1 => r[n / 2],
            _ => (r[n / 2 - 1] + r[n / 2]) / 2.0,
        }
    }

    /// Number of groups.
    pub fn groups(&self) -> usize {
        self.group.iter().max().map_or(0, |g| g + 1)
    }
}

/// Hide each group of deposits in turn (groups link deposits closer than
/// `link` km), refit without it and without ground within `buffer` km of it,
/// and rank the hidden deposits among all the ground.
pub fn held_out(pb: &Problem, link: f64, buffer: f64) -> Option<HeldOut> {
    let pts: Vec<(f64, f64)> = pb.sites.iter().map(|&s| pb.xy[s]).collect();
    let group = groups(&pts, link);
    let ng = group.iter().max().map_or(0, |g| g + 1);
    let mut rank = vec![0.0; pb.sites.len()];
    for g in 0..ng {
        let hidden: Vec<(f64, f64)> = pts
            .iter()
            .zip(&group)
            .filter(|(_, &h)| h == g)
            .map(|(p, _)| *p)
            .collect();
        let keep: Vec<bool> = pb
            .xy
            .iter()
            .map(|c| hidden.iter().all(|h| (c.0 - h.0).hypot(c.1 - h.1) > buffer))
            .collect();
        let mut y = vec![false; pb.x.len()];
        for (&s, &h) in pb.sites.iter().zip(&group) {
            if h != g {
                y[s] = true;
            }
        }
        let f = fit(&pb.x, &y, &balanced(&y, &keep), pb.l2)?;
        let scores: Vec<f64> = pb.x.iter().map(|r| f.score(r)).collect();
        for (i, (&s, &h)) in pb.sites.iter().zip(&group).enumerate() {
            if h == g {
                rank[i] = rank_of(&scores, scores[s]);
            }
        }
    }
    Some(HeldOut { group, rank })
}

/// How each cell's rank (0 = best ground) moves over the refits.
pub struct Spread {
    /// Each cell's mean rank.
    pub mean: Vec<f64>,
    /// The standard deviation of its rank.
    pub sd: Vec<f64>,
    /// For each top share asked for, the share of refits that put the cell in it.
    pub often: Vec<Vec<f64>>,
}

/// The map with its spread: refit on `n` resamples of the deposit groups
/// (drawn with replacement).
pub fn bootstrap(pb: &Problem, link: f64, n: u32, seed: u64, tops: &[f64]) -> Option<Spread> {
    let pts: Vec<(f64, f64)> = pb.sites.iter().map(|&s| pb.xy[s]).collect();
    let group = groups(&pts, link);
    let ng = group.iter().max().map_or(0, |g| g + 1);
    let cells = pb.x.len();
    let (mut sum, mut sq) = (vec![0.0; cells], vec![0.0; cells]);
    let mut often = vec![vec![0.0; cells]; tops.len()];
    let mut done = 0u32;
    for index in 0..n {
        let mut rng = Realisation { index, seed }.stream(ENGINE);
        let mut times = vec![0usize; ng];
        for _ in 0..ng {
            times[((rng.next_f64() * ng as f64) as usize).min(ng - 1)] += 1;
        }
        // Deposit cells count once per draw of their group; background as usual.
        let mut y = vec![false; cells];
        let mut mult = vec![0.0; cells];
        for (&s, &g) in pb.sites.iter().zip(&group) {
            if times[g] > 0 {
                y[s] = true;
                mult[s] += times[g] as f64;
            }
        }
        let pos: f64 = mult.iter().sum();
        if pos == 0.0 {
            continue;
        }
        let neg = (cells - y.iter().filter(|&&t| t).count()) as f64;
        let w: Vec<f64> = (0..cells)
            .map(|k| {
                if y[k] {
                    (pos + neg) / 2.0 * mult[k] / pos
                } else {
                    (pos + neg) / (2.0 * neg)
                }
            })
            .collect();
        let f = fit(&pb.x, &y, &w, pb.l2)?;
        let r = ranks(&pb.x.iter().map(|row| f.score(row)).collect::<Vec<_>>());
        for k in 0..cells {
            sum[k] += r[k];
            sq[k] += r[k] * r[k];
        }
        for (count, &top) in often.iter_mut().zip(tops) {
            for (c, &v) in count.iter_mut().zip(&r) {
                *c += f64::from(u8::from(v < top));
            }
        }
        done += 1;
    }
    if done == 0 {
        return None;
    }
    let d = f64::from(done);
    let mean: Vec<f64> = sum.iter().map(|s| s / d).collect();
    let sd = sq
        .iter()
        .zip(&mean)
        .map(|(q, m)| (q / d - m * m).max(0.0).sqrt())
        .collect();
    for c in often.iter_mut().flatten() {
        *c /= d;
    }
    Some(Spread { mean, sd, often })
}

/// Where a model may be applied (Meyer & Pebesma 2021, "Predicting into
/// unknown space?", Methods in Ecology and Evolution 12:1620).
#[derive(Debug, Clone, PartialEq)]
pub struct Applicability {
    /// Dissimilarity index of each target row.
    pub di: Vec<f64>,
    /// Largest index still inside: the 95th percentile of the training rows'
    /// own index, each measured against the other folds.
    pub threshold: f64,
}

impl Applicability {
    /// Whether each target row is inside the area of applicability.
    pub fn inside(&self) -> Vec<bool> {
        self.di.iter().map(|&d| d <= self.threshold).collect()
    }
}

/// Area of applicability of `fit` for `target` rows, given its `train` rows
/// and their spatial `folds`. Features are standardised as the fit did and
/// weighted by the size of the fit's weight on each. The dissimilarity index
/// of a row is its distance to the nearest training row (for a training row,
/// the nearest in another fold), divided by the mean distance between
/// training rows. Returns `None` for fewer than two training rows.
pub fn applicability(
    train: &[Vec<f64>],
    folds: &[usize],
    target: &[Vec<f64>],
    fit: &Fit,
) -> Option<Applicability> {
    if train.len() < 2 || folds.len() != train.len() {
        return None;
    }
    let scale = |r: &Vec<f64>| -> Vec<f64> {
        r.iter()
            .zip(&fit.weights)
            .zip(fit.mean.iter().zip(&fit.sd))
            .map(|((v, w), (m, s))| w.abs() * (v - m) / s)
            .collect()
    };
    let t: Vec<Vec<f64>> = train.iter().map(scale).collect();
    let dist = |a: &[f64], b: &[f64]| -> f64 {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y) * (x - y))
            .sum::<f64>()
            .sqrt()
    };
    // shortcut: mean pairwise distance from at most 1,000 evenly spaced
    // training rows; use all rows if a run ever needs the exact mean.
    let step = t.len().div_ceil(1000);
    let sample: Vec<&Vec<f64>> = t.iter().step_by(step).collect();
    let (mut sum, mut pairs) = (0.0, 0.0);
    for a in 0..sample.len() {
        for b in a + 1..sample.len() {
            sum += dist(sample[a], sample[b]);
            pairs += 1.0;
        }
    }
    let dbar = sum / pairs;
    if dbar <= 0.0 {
        return None;
    }
    let nearest = |r: &[f64], skip: Option<usize>| -> f64 {
        t.iter()
            .zip(folds)
            .filter(|(_, &f)| Some(f) != skip)
            .map(|(q, _)| dist(r, q))
            .fold(f64::INFINITY, f64::min)
    };
    let mut own: Vec<f64> = t
        .iter()
        .zip(folds)
        .map(|(r, &f)| nearest(r, Some(f)) / dbar)
        .collect();
    own.sort_by(f64::total_cmp);
    let threshold = own[((own.len() as f64 * 0.95).ceil() as usize).max(1) - 1];
    let di = target
        .iter()
        .map(|r| nearest(&scale(r), None) / dbar)
        .collect();
    Some(Applicability { di, threshold })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked by hand: 2 × (5 − 3) / 2 = 2 and −1 × (1 − 4) / 3 = 1.
    #[test]
    fn effects_split_the_score_by_feature() {
        let f = Fit {
            weights: vec![2.0, -1.0],
            bias: 0.5,
            mean: vec![3.0, 4.0],
            sd: vec![2.0, 3.0],
            iterations: 1,
        };
        assert_eq!(f.effects(&[5.0, 1.0]), vec![2.0, 1.0]);
        assert_eq!(f.score(&[5.0, 1.0]), 3.5);
    }

    /// Area of applicability, worked by hand: training points 0..9 in one
    /// feature, each its own fold. Mean pairwise distance is 165/45; each
    /// training point's nearest other point is 1 away, so the threshold is
    /// 45/165. A target at 4.5 is 0.5 from the data (inside); at 12, 3 away (outside).
    #[test]
    fn applicability_matches_hand_worked_case() {
        let f = Fit {
            weights: vec![1.0],
            bias: 0.0,
            mean: vec![0.0],
            sd: vec![1.0],
            iterations: 0,
        };
        let train: Vec<Vec<f64>> = (0..10).map(|i| vec![f64::from(i)]).collect();
        let folds: Vec<usize> = (0..10).collect();
        let a = applicability(&train, &folds, &[vec![4.5], vec![12.0]], &f).unwrap();
        let dbar = 165.0 / 45.0;
        assert!((a.threshold - 1.0 / dbar).abs() < 1e-12, "{}", a.threshold);
        assert!((a.di[0] - 0.5 / dbar).abs() < 1e-12);
        assert!((a.di[1] - 3.0 / dbar).abs() < 1e-12);
        assert_eq!(a.inside(), vec![true, false]);
    }

    /// A feature the model gives no weight cannot push ground outside.
    #[test]
    fn applicability_ignores_unweighted_features() {
        let f = Fit {
            weights: vec![1.0, 0.0],
            bias: 0.0,
            mean: vec![0.0, 0.0],
            sd: vec![1.0, 1.0],
            iterations: 0,
        };
        let train: Vec<Vec<f64>> = (0..10).map(|i| vec![f64::from(i), 0.0]).collect();
        let folds: Vec<usize> = (0..10).collect();
        let a = applicability(&train, &folds, &[vec![4.5, 1e6]], &f).unwrap();
        assert_eq!(a.inside(), vec![true]);
    }

    /// Saturated model: one binary feature, no penalty. The MLE reproduces
    /// the observed share in each class exactly.
    #[test]
    fn saturated_fit_reproduces_class_shares() {
        let mut x = Vec::new();
        let mut y = Vec::new();
        for i in 0..100 {
            x.push(vec![0.0]);
            y.push(i < 30);
        }
        for i in 0..80 {
            x.push(vec![1.0]);
            y.push(i < 60);
        }
        let w = vec![1.0; x.len()];
        let f = fit(&x, &y, &w, 0.0).unwrap();
        assert!((f.prob(&[0.0]) - 0.30).abs() < 1e-9, "{}", f.prob(&[0.0]));
        assert!((f.prob(&[1.0]) - 0.75).abs() < 1e-9, "{}", f.prob(&[1.0]));
        // Odds ratio (0.75/0.25)/(0.3/0.7) = 7 per unit of the raw feature.
        let per_unit = f.weights[0] / f.sd[0];
        assert!((per_unit - 7.0f64.ln()).abs() < 1e-9);
    }

    #[test]
    fn penalty_shrinks_weights_and_one_class_fails() {
        let x: Vec<Vec<f64>> = (0..50).map(|i| vec![f64::from(i)]).collect();
        let y: Vec<bool> = (0..50).map(|i| i % 7 == 0 || i > 40).collect();
        let w = vec![1.0; 50];
        let a = fit(&x, &y, &w, 0.0).unwrap();
        let b = fit(&x, &y, &w, 50.0).unwrap();
        assert!(b.weights[0].abs() < a.weights[0].abs());
        assert!(fit(&x, &[false; 50], &w, 1.0).is_none());
    }

    #[test]
    fn groups_link_by_distance() {
        let g = groups(
            &[
                (0.0, 0.0),
                (10.0, 0.0),
                (100.0, 0.0),
                (18.0, 0.0),
                (130.0, 0.0),
            ],
            12.0,
        );
        assert_eq!(g, vec![0, 0, 1, 0, 2]);
    }

    #[test]
    fn ranks_put_best_first_and_tie() {
        assert_eq!(ranks(&[1.0, 3.0, 2.0, 3.0]), vec![0.75, 0.0, 0.5, 0.0]);
        assert_eq!(rank_of(&[1.0, 3.0, 2.0, 3.0], 2.0), 0.5);
    }

    /// Deposits lie where one feature is high, in three separate places. With
    /// each place hidden in turn the model still ranks them near the top;
    /// with a feature that carries nothing, it ranks them about halfway.
    #[test]
    fn hold_out_finds_signal_and_not_noise() {
        let (nx, ny) = (60, 60);
        let mut x = Vec::new();
        let mut xy = Vec::new();
        let mut rng = Realisation { index: 0, seed: 7 }.stream("test");
        for j in 0..ny {
            for i in 0..nx {
                let host = if (i / 10 + j / 10) % 3 == 0 { 1.0 } else { 0.0 };
                x.push(vec![host + 0.3 * rng.next_normal(), rng.next_normal()]);
                xy.push((f64::from(i) * 2.0, f64::from(j) * 2.0));
            }
        }
        let host: Vec<usize> = (0..x.len()).filter(|&k| x[k][0] > 0.9).collect();
        let sites: Vec<usize> = host
            .iter()
            .copied()
            .step_by(host.len() / 24)
            .take(24)
            .collect();
        let pb = Problem {
            x: x.clone(),
            xy: xy.clone(),
            sites: sites.clone(),
            l2: 1.0,
        };
        let h = held_out(&pb, 9.0, 9.0).unwrap();
        assert!(h.groups() >= 3);
        assert!(h.median() < 0.3, "median {}", h.median());
        // Only the noise feature.
        let noise: Vec<Vec<f64>> = x.iter().map(|r| vec![r[1]]).collect();
        let pb2 = Problem {
            x: noise,
            xy,
            sites,
            l2: 1.0,
        };
        let h2 = held_out(&pb2, 9.0, 9.0).unwrap();
        assert!(h2.median() > 0.3, "noise median {}", h2.median());
        let b = bootstrap(&pb, 9.0, 8, 3, &[0.1, 0.5, 1.0]).unwrap();
        assert_eq!(b.mean.len(), pb.x.len());
        assert!(b.sd.iter().all(|s| s.is_finite()));
        // How often a cell makes the top share: always for all ground, never
        // more for a smaller share, and the planted ground far above the rest.
        assert!(b.often[2].iter().all(|&v| v == 1.0));
        assert!(b.often[0].iter().zip(&b.often[1]).all(|(a, b)| a <= b));
        let of = |on: bool| {
            let v: Vec<f64> = (0..pb.x.len())
                .filter(|k| host.contains(k) == on)
                .map(|k| b.often[1][k])
                .collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        assert!(
            of(true) > 0.9 && of(false) < 0.5,
            "{} {}",
            of(true),
            of(false)
        );
    }
}
