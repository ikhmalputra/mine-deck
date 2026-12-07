//! E19 SX cascade: the stage-by-stage steady state of a countercurrent
//! fractional-extraction battery, for every rare earth at once.
//!
//! Barren organic enters stage 1 and leaves loaded from stage N. Scrub acid
//! enters stage N and flows to stage 1, joined by the aqueous feed at stage
//! f; the raffinate leaves stage 1. Stages 1..=f extract, f+1..=N scrub. In
//! each stage the phases are at equilibrium, y = D·x, with a constant
//! distribution ratio per element. The balance of every element on every
//! stage is then a tridiagonal linear system, solved exactly (Thomas
//! algorithm), so each element's feed leaves in the extract or the raffinate
//! to rounding.
//!
//! Reference check: with one element and no scrub section the solver must
//! reproduce Kremser, (E − 1)/(E^(N+1) − 1) unextracted.
//!
//! Organic loading: [`solve_loaded`] lets each stage's distribution ratios
//! fall as the extractant fills, by mass action for a trivalent rare earth
//! and a dimeric acidic extractant (RE³⁺ + 3 (HA)₂ ⇌ RE(HA₂)₃ + 3 H⁺), so
//! D = D₀ · φ³ with φ the free share of the extractant, 1 − loading ÷
//! capacity, at constant acidity. The stage profile and φ are solved
//! together by damped iteration. What it still does not do: acidity that
//! changes from stage to stage as H⁺ is released.
//!
//! Relative distribution ratios come from a ladder of adjacent separation
//! factors. Ce/La and Nd/Pr are measured β; the rest are ratios
//! of Turgeon et al. (2023)'s P507 equilibrium constants (Minerals 13:714,
//! Table 1). Replace them with measured D for the plant's own extractant.

use crate::ree::ELEMENTS;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E19 SX cascade";

/// The order of extraction by P507 (EHEHPA) in chloride media, least to most
/// extracted, as indices into [`ELEMENTS`]. Y sits between Ho and Er.
pub const LADDER: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 14, 10, 11, 12, 13];

/// Separation factor of each ladder element over the one before it (the
/// first entry is unused), and whether the value is sourced.
pub const ADJACENT_BETA: [(f64, bool); 15] = [
    (1.0, true),           // La
    (3.0, true),           // Ce/La: PC88A, US 10227676
    (4.28 / 2.86, true),   // Pr/Ce: P507 K ratio, Turgeon et al. 2023 Table 1
    (1.47, true),          // Nd/Pr: P507, Hydrometallurgy 2019
    (18.1 / 5.33, true),   // Sm/Nd: Turgeon 2023 Table 1, as below
    (132.0 / 18.1, true),  // Eu/Sm
    (0.198 / 0.132, true), // Gd/Eu
    (1.15 / 0.198, true),  // Tb/Gd
    (3.24 / 1.15, true),   // Dy/Tb
    (6.48 / 3.24, true),   // Ho/Dy
    (12.4 / 6.48, true),   // Y/Ho
    (17.7 / 12.4, true),   // Er/Y
    (59.1 / 17.7, true),   // Tm/Er
    (210.0 / 59.1, true),  // Yb/Tm
    (375.0 / 210.0, true), // Lu/Yb
];

/// Distribution ratios in [`ELEMENTS`] order, scaled so the element at ladder
/// position `cut` (the light key) has D = 1, with the light/heavy key pair's
/// separation factor set to `key_beta`.
pub fn ladder_d(cut: usize, key_beta: f64) -> [f64; 15] {
    let mut log_d = [0.0; 15];
    for k in 1..15 {
        let b = if k == cut + 1 {
            key_beta
        } else {
            ADJACENT_BETA[k].0
        };
        log_d[k] = log_d[k - 1] + b.ln();
    }
    let base = log_d[cut];
    let mut d = [0.0; 15];
    for (pos, &el) in LADDER.iter().enumerate() {
        d[el] = (log_d[pos] - base).exp();
    }
    d
}

/// Distribution ratios from measurements (in [`ELEMENTS`] order; `None`
/// where not measured), scaled so the light key at ladder position `cut`
/// has D = 1. An element not measured takes the ladder's ratio to the
/// nearest measured one. `None` if nothing was measured.
pub fn measured_d(measured: &[Option<f64>; 15], cut: usize) -> Option<[f64; 15]> {
    let ladder = ladder_d(cut, ADJACENT_BETA[cut + 1].0);
    let known: Vec<usize> = (0..15)
        .filter(|&pos| measured[LADDER[pos]].is_some_and(|v| v > 0.0))
        .collect();
    if known.is_empty() {
        return None;
    }
    let mut d = [0.0; 15];
    for (pos, &el) in LADDER.iter().enumerate() {
        d[el] = match measured[el].filter(|v| *v > 0.0) {
            Some(v) => v,
            None => {
                let near = *known
                    .iter()
                    .min_by_key(|&&k| k.abs_diff(pos))
                    .expect("known is not empty");
                let ne = LADDER[near];
                measured[ne].unwrap_or(1.0) * ladder[el] / ladder[ne]
            }
        };
    }
    let base = d[LADDER[cut]];
    Some(std::array::from_fn(|i| d[i] / base))
}

/// Ladder position of an element symbol.
pub fn ladder_pos(el: &str) -> Option<usize> {
    let i = ELEMENTS.iter().position(|e| *e == el)?;
    LADDER.iter().position(|&x| x == i)
}

/// A battery and its flows (aqueous feed flow is 1).
#[derive(Debug, Clone, PartialEq)]
pub struct Battery {
    /// Extraction stages (the feed enters the last of them).
    pub extract: usize,
    /// Scrub stages.
    pub scrub: usize,
    /// Organic flow ÷ feed flow.
    pub o_f: f64,
    /// Scrub flow ÷ feed flow.
    pub s_f: f64,
    /// Feed concentration of each element (any unit, e.g. g/L oxide).
    pub feed: [f64; 15],
    /// Distribution ratio of each element.
    pub d: [f64; 15],
}

/// The steady state.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// Aqueous concentration by stage (1..=N, index 0 is stage 1), per element.
    pub x: Vec<[f64; 15]>,
    /// Organic concentration by stage, per element.
    pub y: Vec<[f64; 15]>,
    /// Element flow to the raffinate (feed flow units × concentration).
    pub raffinate: [f64; 15],
    /// Element flow to the loaded organic (extract).
    pub extract: [f64; 15],
}

impl Profile {
    /// Share of each element's feed that reports to the extract.
    pub fn to_extract(&self, feed: &[f64; 15]) -> [f64; 15] {
        let mut out = [0.0; 15];
        for i in 0..15 {
            out[i] = if feed[i] > 0.0 {
                self.extract[i] / feed[i]
            } else {
                0.0
            };
        }
        out
    }

    /// Largest feed − (extract + raffinate) over the elements.
    pub fn closure(&self, feed: &[f64; 15]) -> f64 {
        (0..15)
            .map(|i| (feed[i] - self.extract[i] - self.raffinate[i]).abs())
            .fold(0.0, f64::max)
    }

    /// Total organic loading by stage.
    pub fn loading(&self) -> Vec<f64> {
        self.y.iter().map(|r| r.iter().sum()).collect()
    }
}

/// Solve a tridiagonal system (sub, diag, sup) x = rhs.
fn thomas(sub: &[f64], diag: &[f64], sup: &[f64], rhs: &[f64]) -> Vec<f64> {
    let n = diag.len();
    let mut c = vec![0.0; n];
    let mut d = vec![0.0; n];
    c[0] = sup[0] / diag[0];
    d[0] = rhs[0] / diag[0];
    for i in 1..n {
        let m = diag[i] - sub[i] * c[i - 1];
        c[i] = if i + 1 < n { sup[i] / m } else { 0.0 };
        d[i] = (rhs[i] - sub[i] * d[i - 1]) / m;
    }
    let mut x = vec![0.0; n];
    x[n - 1] = d[n - 1];
    for i in (0..n - 1).rev() {
        x[i] = d[i] - c[i] * x[i + 1];
    }
    x
}

/// Solve the battery with constant distribution ratios.
pub fn solve(b: &Battery) -> Profile {
    let n = (b.extract + b.scrub).max(1);
    solve_with(b, &vec![1.0; n])
}

/// A battery solved with organic loading.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// The steady state.
    pub profile: Profile,
    /// Free share of the extractant by stage.
    pub free: Vec<f64>,
    /// Iterations taken.
    pub iterations: usize,
    /// Whether the free shares settled to 1e-9.
    pub converged: bool,
}

/// Exponent of the free extractant in D for a trivalent rare earth.
pub const FREE_EXTRACTANT_ORDER: i32 = 3;

/// Solve the battery with distribution ratios that fall as the organic
/// loads: D = D₀ φ³ on each stage, φ = 1 − Σ y ÷ `capacity` (the same unit
/// as the feed). `b.d` holds D₀, the ratios on barren organic.
pub fn solve_loaded(b: &Battery, capacity: f64) -> Loaded {
    let direct = newton_loaded(b, capacity, None);
    if direct.converged {
        return direct;
    }
    // Continuation: from a capacity so large the organic barely loads, down
    // to the real one, each step starting from the last solution.
    let mut free: Option<Vec<f64>> = None;
    let mut last = direct;
    for k in [100.0, 30.0, 10.0, 5.0, 3.0, 2.0, 1.5, 1.25, 1.1, 1.0] {
        last = newton_loaded(b, capacity * k, free.as_deref());
        if !last.converged {
            return last;
        }
        free = Some(last.free.clone());
    }
    last
}

/// [`solve_loaded`] from a starting guess of the free shares (a nearby
/// battery's solution), falling back to a cold start.
pub fn solve_loaded_from(b: &Battery, capacity: f64, start: Option<&[f64]>) -> Loaded {
    match start {
        Some(_) => {
            let l = newton_loaded(b, capacity, start);
            if l.converged {
                l
            } else {
                solve_loaded(b, capacity)
            }
        }
        None => solve_loaded(b, capacity),
    }
}

/// Newton's method for the loaded battery from a starting guess.
fn newton_loaded(b: &Battery, capacity: f64, start: Option<&[f64]>) -> Loaded {
    let n = (b.extract + b.scrub).max(1);
    // Unknowns u = ln φ per stage. Residual: loading ÷ capacity − (1 − φ),
    // zero when every stage's organic is in equilibrium with its free
    // extractant. Newton with a finite-difference Jacobian, kept up to date
    // by Broyden's update between refreshes, and a backtracking line search
    // on the residual norm.
    let floor = 1e-6_f64.ln();
    let resid = |u: &[f64]| -> (Vec<f64>, Profile) {
        let free: Vec<f64> = u.iter().map(|v| v.exp()).collect();
        let p = solve_with(b, &free);
        let r = p
            .loading()
            .iter()
            .zip(&free)
            .map(|(y, f)| y / capacity - (1.0 - f))
            .collect();
        (r, p)
    };
    let jacobian = |u: &[f64], r: &[f64]| {
        let h = 1e-7;
        let mut jac = vec![vec![0.0; n]; n];
        for k in 0..n {
            let mut uk = u.to_vec();
            uk[k] += h;
            let (rk, _) = resid(&uk);
            for j in 0..n {
                jac[j][k] = (rk[j] - r[j]) / h;
            }
        }
        jac
    };
    let norm = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>().sqrt();
    let mut u: Vec<f64> = match start {
        Some(f) if f.len() == n => f.iter().map(|v| v.max(1e-6).ln().min(0.0)).collect(),
        _ => vec![0.0; n],
    };
    let (mut r, mut profile) = resid(&u);
    let mut jac = jacobian(&u, &r);
    let mut fresh = true;
    for it in 1..=200 {
        let r0 = norm(&r);
        if r0 < 1e-11 {
            let free = u.iter().map(|v| v.exp()).collect();
            return Loaded {
                profile,
                free,
                iterations: it - 1,
                converged: true,
            };
        }
        let Some(du) = crate::kriging::solve(jac.clone(), r.iter().map(|v| -v).collect()) else {
            if fresh {
                break;
            }
            jac = jacobian(&u, &r);
            fresh = true;
            continue;
        };
        let mut t = 1.0;
        let mut accepted = None;
        while t >= 1e-4 {
            let trial: Vec<f64> = u
                .iter()
                .zip(&du)
                .map(|(a, d)| (a + t * d).clamp(floor, 0.0))
                .collect();
            let (rt, pt) = resid(&trial);
            if norm(&rt) < (1.0 - 1e-4 * t) * r0 {
                accepted = Some((trial, rt, pt));
                break;
            }
            t *= 0.5;
        }
        match accepted {
            Some((trial, rt, pt)) => {
                // Broyden: J += (Δr − J Δu) Δuᵀ / (Δuᵀ Δu).
                let s_: Vec<f64> = trial.iter().zip(&u).map(|(a, b)| a - b).collect();
                let ss: f64 = s_.iter().map(|v| v * v).sum();
                if ss > 0.0 {
                    for j in 0..n {
                        let js: f64 = (0..n).map(|k| jac[j][k] * s_[k]).sum();
                        let c = (rt[j] - r[j] - js) / ss;
                        for k in 0..n {
                            jac[j][k] += c * s_[k];
                        }
                    }
                }
                u = trial;
                r = rt;
                profile = pt;
                fresh = false;
            }
            None if fresh => break,
            None => {
                jac = jacobian(&u, &r);
                fresh = true;
            }
        }
    }
    let converged = norm(&r) < 1e-9;
    let free = u.iter().map(|v| v.exp()).collect();
    Loaded {
        profile,
        free,
        iterations: 200,
        converged,
    }
}

/// Solve the battery with the free extractant share `free` on each stage.
fn solve_with(b: &Battery, free: &[f64]) -> Profile {
    let n = (b.extract + b.scrub).max(1);
    let f = b.extract.clamp(1, n);
    let o = b.o_f;
    // Aqueous flow leaving stage j (1-based): scrub flow above the feed,
    // scrub + feed at and below it.
    let a = |j: usize| if j > f { b.s_f } else { b.s_f + 1.0 };
    let mut x = vec![[0.0; 15]; n];
    let mut y = vec![[0.0; 15]; n];
    let mut raff = [0.0; 15];
    let mut ext = [0.0; 15];
    for el in 0..15 {
        let dj: Vec<f64> = free
            .iter()
            .map(|p| b.d[el] * p.powi(FREE_EXTRACTANT_ORDER))
            .collect();
        let (mut sub, mut diag, mut sup, mut rhs) =
            (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for j in 1..=n {
            let k = j - 1;
            // Out: A_j x_j + O D_j x_j. In: O D_{j-1} x_{j-1} + A_{j+1} x_{j+1} + feed.
            diag[k] = a(j) + o * dj[k];
            if j > 1 {
                sub[k] = -o * dj[k - 1];
            }
            if j < n {
                sup[k] = -a(j + 1);
            }
            if j == f {
                rhs[k] = b.feed[el];
            }
        }
        let xs = thomas(&sub, &diag, &sup, &rhs);
        for j in 0..n {
            x[j][el] = xs[j];
            y[j][el] = dj[j] * xs[j];
        }
        raff[el] = a(1) * xs[0];
        ext[el] = o * dj[n - 1] * xs[n - 1];
    }
    Profile {
        x,
        y,
        raffinate: raff,
        extract: ext,
    }
}

/// How well a battery splits the feed at the key pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    /// Heavy group (ladder position above the cut) recovered to the extract.
    pub heavy_recovery: f64,
    /// Light group recovered to the raffinate.
    pub light_recovery: f64,
    /// Heavy group's share of the extract.
    pub extract_purity: f64,
    /// Light group's share of the raffinate.
    pub raffinate_purity: f64,
}

/// Group recoveries and purities, with the cut after ladder position `cut`.
pub fn split(p: &Profile, cut: usize) -> Split {
    let (mut he, mut hr, mut le, mut lr) = (0.0, 0.0, 0.0, 0.0);
    for (pos, &el) in LADDER.iter().enumerate() {
        if pos > cut {
            he += p.extract[el];
            hr += p.raffinate[el];
        } else {
            le += p.extract[el];
            lr += p.raffinate[el];
        }
    }
    let r = |a: f64, b: f64| if a + b > 0.0 { a / (a + b) } else { 0.0 };
    Split {
        heavy_recovery: r(he, hr),
        light_recovery: r(lr, le),
        extract_purity: r(he, le),
        raffinate_purity: r(lr, hr),
    }
}

/// Pick the extraction level and scrub flow that give the best worse-of-two
/// group recovery, on a log grid. Only the product O/F × D matters to the
/// separation, so the first value returned is that product for D as given
/// (the plant reaches it through the acid strength at its chosen organic
/// flow). The scrub flow is kept between 0.05 and 5 × the feed flow, the
/// range a plant runs in. Returns (O/F × D-scale, S/F).
pub fn best_flows(
    extract: usize,
    scrub: usize,
    feed: &[f64; 15],
    d: &[f64; 15],
    cut: usize,
) -> (f64, f64) {
    let grid = |i: usize, lo: f64, hi: f64, n: usize| {
        (lo.ln() + (hi / lo).ln() * i as f64 / (n - 1) as f64).exp()
    };
    let mut best = (1.0, 1.0);
    let mut score = f64::NEG_INFINITY;
    for i in 0..36 {
        let o_f = grid(i, 0.05, 50.0, 36);
        for k in 0..36 {
            let s_f = grid(k, 0.05, 5.0, 36);
            let p = solve(&Battery {
                extract,
                scrub,
                o_f,
                s_f,
                feed: *feed,
                d: *d,
            });
            let s = split(&p, cut);
            let v = s.heavy_recovery.min(s.light_recovery);
            if v > score {
                score = v;
                best = (o_f, s_f);
            }
        }
    }
    best
}

/// Re-tune a loaded battery as a plant would: the acid strength (a common
/// multiple of every D) and the scrub flow, for the best worse-of-two group
/// recovery with loading. Golden-section search on each in turn (log D
/// multiple within 0.1–30 × the given D, scrub 0.05–5 × feed), from the
/// battery as given. Returns the tuned battery and its loaded solution.
pub fn tune_loaded(b: &Battery, capacity: f64, cut: usize) -> (Battery, Loaded) {
    let warm: std::cell::RefCell<Option<Vec<f64>>> = Default::default();
    let score = |bb: &Battery| {
        let start = warm.borrow().clone();
        let l = solve_loaded_from(bb, capacity, start.as_deref());
        if !l.converged {
            // An unsettled solution is no evidence either way.
            return -1.0;
        }
        let s = split(&l.profile, cut);
        *warm.borrow_mut() = Some(l.free.clone());
        s.heavy_recovery.min(s.light_recovery)
    };
    let with = |base: &Battery, k: f64, s_f: f64| Battery {
        d: std::array::from_fn(|i| b.d[i] * k),
        s_f,
        ..base.clone()
    };
    let golden = |lo: f64, hi: f64, f: &dyn Fn(f64) -> f64| {
        let g = 0.5 * (5f64.sqrt() - 1.0);
        let (mut a, mut c) = (lo, hi);
        let (mut x1, mut x2) = (c - g * (c - a), a + g * (c - a));
        let (mut f1, mut f2) = (f(x1), f(x2));
        for _ in 0..22 {
            if f1 >= f2 {
                c = x2;
                x2 = x1;
                f2 = f1;
                x1 = c - g * (c - a);
                f1 = f(x1);
            } else {
                a = x1;
                x1 = x2;
                f1 = f2;
                x2 = a + g * (c - a);
                f2 = f(x2);
            }
        }
        if f1 >= f2 {
            x1
        } else {
            x2
        }
    };
    let (mut lk, mut ls) = (0.0_f64, b.s_f.max(0.05).ln());
    for _ in 0..2 {
        lk = golden(0.1f64.ln(), 30f64.ln(), &|v| {
            score(&with(b, v.exp(), ls.exp()))
        });
        ls = golden(0.05f64.ln(), 5f64.ln(), &|v| {
            score(&with(b, lk.exp(), v.exp()))
        });
    }
    let tuned = with(b, lk.exp(), ls.exp());
    // Keep the battery as given if the search found nothing better.
    let a = solve_loaded_from(&tuned, capacity, warm.borrow().as_deref());
    let g = solve_loaded(b, capacity);
    let sc = |l: &Loaded| {
        let s = split(&l.profile, cut);
        if l.converged {
            s.heavy_recovery.min(s.light_recovery)
        } else {
            -1.0
        }
    };
    if sc(&a) >= sc(&g) {
        (tuned, a)
    } else {
        (b.clone(), g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(el: usize, c: f64) -> [f64; 15] {
        let mut a = [0.0; 15];
        a[el] = c;
        a
    }

    #[test]
    fn extraction_only_reproduces_kremser() {
        for &(dv, n, o_f) in &[(2.0, 3, 1.0), (1.5, 6, 2.0), (0.8, 4, 1.0)] {
            let b = Battery {
                extract: n,
                scrub: 0,
                o_f,
                s_f: 0.0,
                feed: one(3, 10.0),
                d: [dv; 15],
            };
            let p = solve(&b);
            let e = dv * o_f;
            let k = crate::ree::kremser_unextracted(e, n as f64);
            assert!((p.raffinate[3] / 10.0 - k).abs() < 1e-12, "{dv} {n}");
        }
    }

    #[test]
    fn every_element_balances() {
        let d = ladder_d(2, 1.47);
        let feed = crate::ree::DEFAULT_DIST;
        let p = solve(&Battery {
            extract: 20,
            scrub: 18,
            o_f: 1.3,
            s_f: 0.6,
            feed,
            d,
        });
        assert!(p.closure(&feed) < 1e-9);
    }

    #[test]
    fn more_stages_split_better() {
        let d = ladder_d(2, 1.47);
        let feed = crate::ree::DEFAULT_DIST;
        let worse = |e: usize, s: usize| {
            let (o, sf) = best_flows(e, s, &feed, &d, 2);
            let x = split(
                &solve(&Battery {
                    extract: e,
                    scrub: s,
                    o_f: o,
                    s_f: sf,
                    feed,
                    d,
                }),
                2,
            );
            x.heavy_recovery.min(x.light_recovery)
        };
        assert!(worse(30, 30) > worse(10, 10));
    }

    #[test]
    fn loading_balances_and_stays_under_capacity() {
        let d = ladder_d(2, 1.47);
        let feed = crate::ree::DEFAULT_DIST;
        let total: f64 = feed.iter().sum();
        let b = Battery {
            extract: 20,
            scrub: 18,
            o_f: 1.3,
            s_f: 0.6,
            feed,
            d,
        };
        // Unbounded capacity is the constant-D solution.
        let free = solve_loaded(&b, 1e12);
        let flat = solve(&b);
        for i in 0..15 {
            assert!((free.profile.extract[i] - flat.extract[i]).abs() < 1e-6);
        }
        // A tight capacity: balanced, converged, never above capacity, and
        // extracting less than the unloaded battery.
        let cap = 0.6 * total / b.o_f;
        let l = solve_loaded(&b, cap);
        assert!(l.converged, "{}", l.iterations);
        assert!(l.profile.closure(&feed) < 1e-9);
        assert!(l.profile.loading().iter().all(|&y| y < cap));
        let e = |p: &Profile| p.extract.iter().sum::<f64>();
        assert!(e(&l.profile) < e(&flat));
    }

    #[test]
    fn retuning_the_acid_recovers_split_under_loading() {
        let d = ladder_d(2, 1.47);
        let feed = crate::ree::DEFAULT_DIST;
        let total: f64 = feed.iter().sum();
        let (o, sf) = best_flows(24, 20, &feed, &d, 2);
        let b = Battery {
            extract: 24,
            scrub: 20,
            o_f: 1.0,
            s_f: sf,
            feed,
            d: std::array::from_fn(|i| d[i] * o),
        };
        let cap = 2.0 * total;
        let worse = |p: &Profile| {
            let s = split(p, 2);
            s.heavy_recovery.min(s.light_recovery)
        };
        let as_is = solve_loaded(&b, cap);
        let (_, tuned) = tune_loaded(&b, cap, 2);
        assert!(tuned.converged);
        assert!(worse(&tuned.profile) > worse(&as_is.profile));
    }

    #[test]
    fn measured_ratios_replace_the_ladder() {
        let mut m = [None; 15];
        m[2] = Some(0.8); // Pr
        m[3] = Some(1.36); // Nd
        let d = measured_d(&m, 2).unwrap();
        assert!((d[2] - 1.0).abs() < 1e-12);
        assert!((d[3] - 1.7).abs() < 1e-12);
        // Sm (not measured) keeps the ladder's ratio to Nd.
        let l = ladder_d(2, ADJACENT_BETA[3].0);
        assert!((d[4] / d[3] - l[4] / l[3]).abs() < 1e-12);
        assert!(measured_d(&[None; 15], 2).is_none());
    }

    #[test]
    fn ladder_keys_are_beta_apart() {
        let cut = ladder_pos("Pr").unwrap();
        let d = ladder_d(cut, 1.6);
        assert!((d[3] / d[2] - 1.6).abs() < 1e-12);
        assert!((d[2] - 1.0).abs() < 1e-12);
    }
}
