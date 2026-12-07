//! E7: value of information. Is more data worth buying, and how much?
//!
//! Both measures compare deciding after new data with deciding now, over
//! the same Monte Carlo runs the rest of the deck uses (Eidsvik, Mukerji and
//! Bhattacharjya, *Value of Information in the Earth Sciences*, 2015).

/// Engine name in reports and checks.
pub const ENGINE: &str = "E7 value of information";

/// Expected value of perfect information. `values[r][a]` is the value of
/// action `a` in run `r`: the mean of the best action in each run, less the
/// best action on average. Zero when one action wins every run.
pub fn evpi(values: &[Vec<f64>]) -> f64 {
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    let after = values
        .iter()
        .map(|r| r.iter().copied().fold(f64::NEG_INFINITY, f64::max))
        .sum::<f64>()
        / n as f64;
    (after - best_mean(values)).max(0.0)
}

fn best_mean(values: &[Vec<f64>]) -> f64 {
    let k = values.first().map_or(0, Vec::len);
    (0..k)
        .map(|a| values.iter().map(|r| r[a]).sum::<f64>() / values.len() as f64)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Expected value of sample information, by regression.
#[derive(Debug, Clone, PartialEq)]
pub struct Evsi {
    /// The value, in the units of `values`.
    pub value: f64,
    /// R² of each action's regression on the signal (NaN for an action whose
    /// value never varies).
    pub r2: Vec<f64>,
    /// Monte Carlo standard error of `value`.
    pub se: f64,
}

/// EVSI by regressing each action's value on `signal[r]`, the summary of
/// what the data would show in run `r` (Strong, Oakley and Brennan 2014,
/// Medical Decision Making 34: 311). The fitted value is what the action is
/// expected to be worth once that data is seen. The regression is quadratic
/// in the standardised signal. `None` for fewer than 10 runs, mismatched
/// lengths or a signal that never varies.
pub fn evsi(values: &[Vec<f64>], signal: &[f64]) -> Option<Evsi> {
    let n = values.len();
    if n < 10 || signal.len() != n {
        return None;
    }
    let m = signal.iter().sum::<f64>() / n as f64;
    let sd = (signal.iter().map(|s| (s - m).powi(2)).sum::<f64>() / n as f64).sqrt();
    if sd.is_nan() || sd <= 0.0 {
        return None;
    }
    let z: Vec<f64> = signal.iter().map(|s| (s - m) / sd).collect();
    let k = values[0].len();
    let mut fitted = vec![vec![0.0; k]; n];
    let mut r2 = Vec::with_capacity(k);
    for a in 0..k {
        let y: Vec<f64> = values.iter().map(|r| r[a]).collect();
        let c = quadratic(&z, &y)?;
        let ym = y.iter().sum::<f64>() / n as f64;
        let (mut ss_res, mut ss_tot) = (0.0, 0.0);
        for (r, (&zi, &yi)) in z.iter().zip(&y).enumerate() {
            let f = c[0] + c[1] * zi + c[2] * zi * zi;
            fitted[r][a] = f;
            ss_res += (yi - f).powi(2);
            ss_tot += (yi - ym).powi(2);
        }
        r2.push(if ss_tot > 1e-12 * n as f64 {
            1.0 - ss_res / ss_tot
        } else {
            f64::NAN
        });
    }
    // Gain per run of acting on the data over the action best on average.
    let now = (0..k)
        .max_by(|&a, &b| {
            let mean = |a: usize| fitted.iter().map(|r| r[a]).sum::<f64>();
            mean(a).total_cmp(&mean(b))
        })
        .unwrap_or(0);
    let gain: Vec<f64> = fitted
        .iter()
        .map(|r| r.iter().copied().fold(f64::NEG_INFINITY, f64::max) - r[now])
        .collect();
    let value = gain.iter().sum::<f64>() / n as f64;
    let var = gain.iter().map(|g| (g - value).powi(2)).sum::<f64>() / (n - 1) as f64;
    Some(Evsi {
        value,
        r2,
        se: (var / n as f64).sqrt(),
    })
}

/// Least squares of y on [1, z, z²]; `None` if the system is singular.
fn quadratic(z: &[f64], y: &[f64]) -> Option<[f64; 3]> {
    let mut a = [[0.0; 4]; 3];
    for (&zi, &yi) in z.iter().zip(y) {
        let p = [1.0, zi, zi * zi];
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] += p[i] * p[j];
            }
            a[i][3] += p[i] * yi;
        }
    }
    // Gauss–Jordan with partial pivoting.
    for col in 0..3 {
        let piv = (col..3).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[piv][col].abs() < 1e-12 {
            return None;
        }
        a.swap(col, piv);
        for row in 0..3 {
            if row != col {
                let f = a[row][col] / a[col][col];
                for j in col..4 {
                    a[row][j] -= f * a[col][j];
                }
            }
        }
    }
    Some([a[0][3] / a[0][0], a[1][3] / a[1][1], a[2][3] / a[2][2]])
}

fn pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// Standard normal CDF, Abramowitz and Stegun 7.1.26 (error below 1.5e-7).
pub fn cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-x * x).exp();
    if z >= 0.0 {
        0.5 * (1.0 + erf)
    } else {
        0.5 * (1.0 - erf)
    }
}

/// E[max(Y, 0)] - max(E[Y], 0) for Y ~ N(mu, s²).
fn gain(mu: f64, s: f64) -> f64 {
    if s <= 0.0 {
        return 0.0;
    }
    s * pdf(mu / s) + mu * cdf(mu / s) - mu.max(0.0)
}

/// The normal–normal two-action problem in closed form (Raiffa and
/// Schlaifer 1961): θ ~ N(μ0, σ0²); act and gain θ, or walk away with 0; a
/// sample shows X = θ + ε, ε ~ N(0, σε²). The posterior mean then has
/// spread σ0² / √(σ0² + σε²). Returns (EVPI, EVSI).
pub fn normal_two_action(mu0: f64, sd0: f64, noise_sd: f64) -> (f64, f64) {
    let s = sd0 * sd0 / (sd0 * sd0 + noise_sd * noise_sd).sqrt();
    (gain(mu0, sd0), gain(mu0, s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mine_deck_platform::SplitMix64;

    #[test]
    fn evpi_is_the_gain_from_knowing_before_choosing() {
        // Run 1: act wins 10; run 2: act loses 6. Acting is worth 2 on average,
        // walking away 0. Knowing first: 10 or 0, worth 5. EVPI = 5 - 2 = 3.
        let v = vec![vec![10.0, 0.0], vec![-6.0, 0.0]];
        assert!((evpi(&v) - 3.0).abs() < 1e-12);
        // When one action always wins, perfect information is worth nothing.
        assert_eq!(evpi(&[vec![5.0, 0.0], vec![1.0, 0.0]]), 0.0);
    }

    #[test]
    fn closed_form_matches_hand_worked_values() {
        // μ0 = 0: EVPI = σ0 φ(0) = 5 × 0.398942 = 1.99471.
        let (pi, si) = normal_two_action(0.0, 5.0, 5.0);
        assert!((pi - 1.99471).abs() < 1e-4, "{pi}");
        // s = 25 / √50 = 3.53553; EVSI = s φ(0) = 1.41047.
        assert!((si - 1.41047).abs() < 1e-4, "{si}");
        // EVSI never exceeds EVPI, and both fall as the prior mean leaves 0.
        let (pi2, si2) = normal_two_action(4.0, 5.0, 5.0);
        assert!(si2 < pi2 && pi2 < pi && si2 < si);
    }

    #[test]
    fn regression_evsi_matches_the_closed_form() {
        let (mu0, sd0, noise) = (2.0, 5.0, 4.0);
        let mut rng = SplitMix64::new(7);
        let n = 100_000;
        let (mut v, mut x) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for _ in 0..n {
            let t = mu0 + sd0 * rng.next_normal();
            v.push(vec![t, 0.0]);
            x.push(t + noise * rng.next_normal());
        }
        let (pi, si) = normal_two_action(mu0, sd0, noise);
        let e = evsi(&v, &x).expect("fits");
        assert!(
            (e.value - si).abs() < 3.0 * e.se,
            "{} vs {si} (se {})",
            e.value,
            e.se
        );
        assert!((evpi(&v) - pi).abs() < 0.05, "{} vs {pi}", evpi(&v));
        assert!(e.r2[0] > 0.5 && e.r2[1].is_nan(), "{:?}", e.r2);
    }

    #[test]
    fn a_signal_that_says_nothing_is_worth_nothing() {
        let mut rng = SplitMix64::new(8);
        let v: Vec<Vec<f64>> = (0..20_000)
            .map(|_| vec![1.0 + 5.0 * rng.next_normal(), 0.0])
            .collect();
        let noise: Vec<f64> = (0..20_000).map(|_| rng.next_normal()).collect();
        let e = evsi(&v, &noise).expect("fits");
        assert!(e.value.abs() < 3.0 * e.se + 0.02, "{e:?}");
        assert!(evsi(&v, &noise[..10]).is_none(), "lengths must match");
    }
}
