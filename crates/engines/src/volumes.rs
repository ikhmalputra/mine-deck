//! E27 independent volume checks: the volume removed between two surveys of
//! the same grid, with the survey's own error carried through, then tonnes =
//! volume × density, set against the tonnes reported.
//!
//! - **Method:** net removed volume = Σ (z before − z after) × cell area, so
//!   noise on untouched ground cancels. Point noise averages out over the
//!   cells; a datum offset between the two surveys does not.
//!   σ_V = A·√(n(σ₁² + σ₂²) + (n·σ_datum)²). A month is flagged only beyond
//!   two standard deviations.
//! - **Reference:** a synthetic pit with a closed-form volume (a frustum),
//!   recovered within 0.1% without noise and within 2σ with it.
//! - **Limits:** the two surveys must share one regular grid. Ground control
//!   decides the datum error; the deck does not measure it. The datum error is
//!   taken over the whole grid, which overstates it when stable ground is used
//!   to align the surveys. Density must be the in-place density.

use std::collections::HashMap;

use crate::drillhole::Xyz;

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E27 independent volume checks";

/// How many standard deviations a mismatch must exceed to be flagged.
pub const FLAG_SIGMAS: f64 = 2.0;

/// One grid cell seen by both surveys.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    /// Easting of the point, m.
    pub x: f64,
    /// Northing of the point, m.
    pub y: f64,
    /// Elevation at the first survey, m.
    pub before: f64,
    /// Elevation at the second survey, m.
    pub after: f64,
}

/// Two surveys paired on their grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Paired {
    /// Cells both surveys cover.
    pub cells: Vec<Cell>,
    /// Area each point stands for, m².
    pub area: f64,
    /// Points in only one of the two surveys.
    pub unmatched: usize,
}

/// The grid step and origin along one axis.
fn spacing(values: impl Iterator<Item = f64>) -> Result<(f64, f64), String> {
    let mut v: Vec<f64> = values.collect();
    v.sort_by(f64::total_cmp);
    let step = v
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|d| *d > 1e-6)
        .fold(f64::INFINITY, f64::min);
    match v.first() {
        Some(&origin) if step.is_finite() => Ok((step, origin)),
        _ => Err("A survey needs a grid at least two points wide each way.".into()),
    }
}

/// Pair two surveys of one regular grid.
pub fn pair(before: &[Xyz], after: &[Xyz]) -> Result<Paired, String> {
    let (dx, x0) = spacing(before.iter().chain(after).map(|p| p.x))?;
    let (dy, y0) = spacing(before.iter().chain(after).map(|p| p.y))?;
    let grid = |s: &[Xyz]| -> Result<HashMap<(i64, i64), Xyz>, String> {
        let mut m = HashMap::new();
        for p in s {
            let (i, j) = ((p.x - x0) / dx, (p.y - y0) / dy);
            if (i - i.round()).abs() > 0.01 || (j - j.round()).abs() > 0.01 {
                return Err(format!(
                    "The point ({}, {}) is off the survey grid.",
                    p.x, p.y
                ));
            }
            if m.insert((i.round() as i64, j.round() as i64), *p).is_some() {
                return Err(format!("The point ({}, {}) is surveyed twice.", p.x, p.y));
            }
        }
        Ok(m)
    };
    let (a, mut b) = (grid(before)?, grid(after)?);
    let mut keys: Vec<_> = a.keys().copied().collect();
    // A fixed order: the same surveys give the same sums.
    keys.sort_unstable();
    let mut cells = Vec::new();
    let mut unmatched = 0;
    for k in keys {
        let p = a[&k];
        match b.remove(&k) {
            Some(q) => cells.push(Cell {
                x: p.x,
                y: p.y,
                before: p.z,
                after: q.z,
            }),
            None => unmatched += 1,
        }
    }
    unmatched += b.len();
    if cells.is_empty() {
        return Err("The two surveys share no point.".into());
    }
    Ok(Paired {
        cells,
        area: dx * dy,
        unmatched,
    })
}

/// Survey error, one standard deviation, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errors {
    /// Random error of each point's elevation, in each survey.
    pub point: f64,
    /// Offset between the two surveys' datums: shared by every point.
    pub datum: f64,
}

/// A value with one standard deviation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Measured {
    /// The value.
    pub value: f64,
    /// Its standard deviation.
    pub sigma: f64,
}

impl Measured {
    /// Standard deviations by which `reported` differs from the measurement.
    pub fn sigmas_from(&self, reported: f64) -> f64 {
        (reported - self.value) / self.sigma.max(f64::MIN_POSITIVE)
    }
}

/// Net volume removed between the surveys, m³ (negative if ground was added).
pub fn volume(p: &Paired, e: Errors) -> Measured {
    let n = p.cells.len() as f64;
    let value = p.area * p.cells.iter().map(|c| c.before - c.after).sum::<f64>();
    let sigma = p.area * (n * 2.0 * e.point * e.point + (n * e.datum).powi(2)).sqrt();
    Measured { value, sigma }
}

/// Tonnes in `volume` at `density` t/m³ known to `density_rel` (a fraction).
pub fn tonnes(volume: Measured, density: f64, density_rel: f64) -> Measured {
    Measured {
        value: volume.value * density,
        sigma: (volume.sigma * density).hypot(volume.value * density * density_rel),
    }
}

/// A synthetic survey pair with a known answer: flat ground at 100 m, then the
/// same grid with a round pit dug in it, with a flat floor and straight walls.
/// The volume is π·h·(R² + R·r + r²) / 3. `noise` adds point error and a datum
/// offset of 0.8 × the stated datum error, from `seed`.
pub fn frustum_pit(spacing: f64, noise: Option<(Errors, u64)>) -> (Vec<Xyz>, Vec<Xyz>, f64) {
    const R: f64 = 100.0;
    const FLOOR: f64 = 40.0;
    const H: f64 = 30.0;
    let truth = std::f64::consts::PI * H * (R * R + R * FLOOR + FLOOR * FLOOR) / 3.0;
    let mut rng = mine_deck_platform::SplitMix64::new(noise.map_or(0, |n| n.1));
    let n = (240.0 / spacing).round() as i64;
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for j in 0..n {
        for i in 0..n {
            let x = -120.0 + (i as f64 + 0.5) * spacing;
            let y = -120.0 + (j as f64 + 0.5) * spacing;
            let d = H * ((R - x.hypot(y)) / (R - FLOOR)).clamp(0.0, 1.0);
            let (mut a, mut b) = (100.0, 100.0 - d);
            if let Some((e, _)) = noise {
                a += e.point * rng.next_normal();
                b += e.point * rng.next_normal() + 0.8 * e.datum;
            }
            before.push(Xyz { x, y, z: a });
            after.push(Xyz { x, y, z: b });
        }
    }
    (before, after, truth)
}

#[cfg(test)]
mod tests {
    use super::*;

    const E: Errors = Errors {
        point: 0.05,
        datum: 0.03,
    };

    fn at(x: f64, y: f64, z: f64) -> Xyz {
        Xyz { x, y, z }
    }

    #[test]
    fn a_clean_grid_gives_the_closed_form_volume_within_a_tenth_of_a_percent() {
        let (a, b, truth) = frustum_pit(2.0, None);
        let v = volume(&pair(&a, &b).unwrap(), E);
        assert!((v.value / truth - 1.0).abs() < 0.001, "{} {truth}", v.value);
    }

    #[test]
    fn a_noisy_grid_gives_the_volume_within_two_sigma() {
        for seed in 1..=40 {
            let (a, b, truth) = frustum_pit(2.0, Some((E, seed)));
            let v = volume(&pair(&a, &b).unwrap(), E);
            assert!(
                (v.value - truth).abs() <= 2.0 * v.sigma + 0.001 * truth,
                "seed {seed}: {} {truth} σ {}",
                v.value,
                v.sigma
            );
        }
    }

    #[test]
    fn sigma_is_the_stated_formula() {
        // Four points 10 m apart: A = 100, n = 4.
        let a: Vec<Xyz> = [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (10.0, 10.0)]
            .iter()
            .map(|&(x, y)| at(x, y, 5.0))
            .collect();
        let b: Vec<Xyz> = a.iter().map(|p| at(p.x, p.y, 3.0)).collect();
        let v = volume(&pair(&a, &b).unwrap(), E);
        assert_eq!(v.value, 800.0);
        let want = 100.0 * (4.0f64 * 2.0 * 0.05 * 0.05 + (4.0f64 * 0.03).powi(2)).sqrt();
        assert!((v.sigma - want).abs() < 1e-9);
        // Swapping the surveys flips the sign and keeps the error.
        let back = volume(&pair(&b, &a).unwrap(), E);
        assert_eq!((back.value, back.sigma), (-v.value, v.sigma));
    }

    #[test]
    fn points_seen_once_are_counted_and_left_out() {
        let a = [at(0.0, 0.0, 1.0), at(5.0, 0.0, 1.0), at(0.0, 5.0, 1.0)];
        let b = [at(0.0, 0.0, 0.0), at(5.0, 0.0, 0.0), at(5.0, 5.0, 0.0)];
        let p = pair(&a, &b).unwrap();
        assert_eq!((p.cells.len(), p.unmatched, p.area), (2, 2, 25.0));
    }

    #[test]
    fn a_grid_that_is_not_regular_is_refused() {
        let a = [at(0.0, 0.0, 1.0), at(5.0, 0.0, 1.0), at(7.0, 5.0, 1.0)];
        assert!(pair(&a, &a).is_err());
        // A repeated point is a data fault, not a bigger pit.
        let d = [at(0.0, 0.0, 1.0), at(5.0, 5.0, 1.0), at(5.0, 5.0, 2.0)];
        assert!(pair(&d, &d).is_err());
        assert!(pair(&[], &[]).is_err());
    }

    #[test]
    fn tonnes_carry_both_volume_and_density_error() {
        let t = tonnes(
            Measured {
                value: 1000.0,
                sigma: 30.0,
            },
            2.5,
            0.04,
        );
        assert_eq!(t.value, 2500.0);
        assert!((t.sigma - 2500.0 * (0.03f64.hypot(0.04))).abs() < 1e-9);
        assert!((t.sigmas_from(2500.0 + 2.0 * t.sigma) - 2.0).abs() < 1e-9);
        assert!(t.sigmas_from(2000.0) < 0.0);
    }
}
