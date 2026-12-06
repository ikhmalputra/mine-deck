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
//! What it does not do: distribution ratios that change with acidity or
//! organic loading. The organic loading is reported against a stated
//! capacity, so a design that would overload the extractant is flagged, not
//! hidden. Relative distribution ratios come from a ladder of adjacent
//! separation factors: the sourced ones are marked, the rest are assumptions
//! to be replaced by measured D for the plant's own extractant.

use crate::ree::ELEMENTS;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E19 SX cascade";

/// The order of extraction by P507 (EHEHPA) in chloride media, least to most
/// extracted, as indices into [`ELEMENTS`]. Y sits between Ho and Er.
pub const LADDER: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 14, 10, 11, 12, 13];

/// Separation factor of each ladder element over the one before it (the
/// first entry is unused), and whether the value is sourced.
pub const ADJACENT_BETA: [(f64, bool); 15] = [
    (1.0, true),  // La
    (3.0, true),  // Ce/La: PC88A, US 10227676
    (2.0, false), // Pr/Ce
    (1.47, true), // Nd/Pr: P507, Hydrometallurgy 2019
    (5.0, false), // Sm/Nd
    (2.0, false), // Eu/Sm
    (1.5, false), // Gd/Eu
    (3.0, false), // Tb/Gd
    (2.0, false), // Dy/Tb
    (1.8, false), // Ho/Dy
    (1.3, false), // Y/Ho
    (1.3, false), // Er/Y
    (2.5, false), // Tm/Er
    (2.5, false), // Yb/Tm
    (1.8, false), // Lu/Yb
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

/// Solve the battery.
pub fn solve(b: &Battery) -> Profile {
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
        let d = b.d[el];
        let (mut sub, mut diag, mut sup, mut rhs) =
            (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for j in 1..=n {
            let k = j - 1;
            // Out: A_j x_j + O D x_j. In: O D x_{j-1} + A_{j+1} x_{j+1} + feed.
            diag[k] = a(j) + o * d;
            if j > 1 {
                sub[k] = -o * d;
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
            y[j][el] = d * xs[j];
        }
        raff[el] = a(1) * xs[0];
        ext[el] = o * d * xs[n - 1];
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
    fn ladder_keys_are_beta_apart() {
        let cut = ladder_pos("Pr").unwrap();
        let d = ladder_d(cut, 1.6);
        assert!((d[3] / d[2] - 1.6).abs() < 1e-12);
        assert!((d[2] - 1.0).abs() < 1e-12);
    }
}
