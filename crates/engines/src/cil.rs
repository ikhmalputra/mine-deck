//! E17 CIL kinetics, screening grade: carbon-in-leach tanks in series with
//! first-order leaching and linear-driving-force adsorption on carbon that
//! moves against the slurry.
//!
//! Each tank is well mixed. Gold on the solids is split into a leachable part,
//! which dissolves at `k_leach` per hour, and a part cyanide cannot reach,
//! which passes to tailings. Dissolved gold loads onto carbon at
//! `k_ads · (K · c − q)` per tonne of carbon (Fleming's linear form), and
//! carbon is pumped from each tank to the one before it, so the richest carbon
//! leaves from the first tank for elution and the freshest meets the leanest
//! solution in the last.
//!
//! The rate constants are assumptions until column and bottle-roll testwork
//! on the ore gives them; the deck labels the engine screening. The steady
//! state is solved here; the browser runs the same equations in time and
//! should settle on it.

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E17 CIL kinetics";

/// The tank train and its kinetics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Train {
    /// Tanks in series.
    pub tanks: usize,
    /// Total slurry residence time, h.
    pub residence_h: f64,
    /// Dry solids, t/h.
    pub solids_tph: f64,
    /// Solids in the slurry by mass (0–1).
    pub solids_share: f64,
    /// Gold on the leach feed solids, g/t.
    pub feed_grade: f64,
    /// Share of that gold cyanide can dissolve given time (bottle roll), 0–1.
    pub leachable: f64,
    /// Leach rate constant, 1/h.
    pub k_leach: f64,
    /// Adsorption rate constant, 1/h.
    pub k_ads: f64,
    /// Carbon equilibrium constant, (g/t on carbon) per (mg/L in solution).
    pub k_eq: f64,
    /// Carbon in each tank, kg per m³ of slurry (g/L).
    pub carbon_g_l: f64,
    /// Carbon advanced through the train, t/day.
    pub carbon_t_d: f64,
    /// Gold left on carbon after elution and regeneration, g/t.
    pub barren_carbon: f64,
    /// Slurry density of the solids, t/m³.
    pub solids_density: f64,
}

impl Default for Train {
    fn default() -> Self {
        Train {
            tanks: 6,
            residence_h: 24.0,
            solids_tph: 75.0,
            solids_share: 0.45,
            feed_grade: 1.0,
            leachable: 0.90,
            k_leach: 0.30,
            k_ads: 0.04,
            k_eq: 2000.0,
            carbon_g_l: 12.0,
            carbon_t_d: 8.0,
            barren_carbon: 30.0,
            solids_density: 2.7,
        }
    }
}

impl Train {
    /// Solution flow, m³/h (water at 1 t/m³).
    pub fn solution_m3h(&self) -> f64 {
        self.solids_tph * (1.0 - self.solids_share) / self.solids_share
    }

    /// Slurry flow, m³/h.
    pub fn slurry_m3h(&self) -> f64 {
        self.solution_m3h() + self.solids_tph / self.solids_density
    }

    /// Volume of each tank, m³.
    pub fn tank_m3(&self) -> f64 {
        self.slurry_m3h() * self.residence_h / self.tanks as f64
    }

    /// Residence time in each tank, h.
    pub fn tau_h(&self) -> f64 {
        self.residence_h / self.tanks as f64
    }

    /// Carbon held in each tank, t.
    pub fn carbon_t(&self) -> f64 {
        self.carbon_g_l * self.tank_m3() / 1000.0
    }

    /// Carbon flow, t/h.
    pub fn carbon_tph(&self) -> f64 {
        self.carbon_t_d / 24.0
    }
}

/// The steady state, tank by tank (index 0 is the first tank).
#[derive(Debug, Clone, PartialEq)]
pub struct Steady {
    /// Leachable gold left on the solids, g/t.
    pub leachable: Vec<f64>,
    /// Gold the cyanide cannot reach, g/t.
    pub locked: f64,
    /// Gold in solution, mg/L.
    pub solution: Vec<f64>,
    /// Gold on carbon, g/t.
    pub carbon: Vec<f64>,
    /// Share of the feed gold loaded on carbon (0–1).
    pub recovery: f64,
    /// Share lost as undissolved gold on the tailings solids.
    pub solid_loss: f64,
    /// Share lost as dissolved gold in the tailings solution.
    pub soluble_loss: f64,
    /// Gold to elution, g/h.
    pub gold_gh: f64,
}

/// Errors.
#[derive(Debug, Clone, PartialEq)]
pub enum CilError {
    /// An input is out of range.
    OutOfRange(&'static str),
}

/// Solve the steady state.
pub fn steady(t: &Train) -> Result<Steady, CilError> {
    if t.tanks == 0 || t.tanks > 20 {
        return Err(CilError::OutOfRange("tanks"));
    }
    for (name, v) in [
        ("residence_h", t.residence_h),
        ("solids_tph", t.solids_tph),
        ("solids_density", t.solids_density),
    ] {
        if !(v.is_finite() && v > 0.0) {
            return Err(CilError::OutOfRange(name));
        }
    }
    if !(0.01..=0.99).contains(&t.solids_share) {
        return Err(CilError::OutOfRange("solids_share"));
    }
    if !(0.0..=1.0).contains(&t.leachable) {
        return Err(CilError::OutOfRange("leachable"));
    }
    for (name, v) in [
        ("feed_grade", t.feed_grade),
        ("k_leach", t.k_leach),
        ("k_ads", t.k_ads),
        ("k_eq", t.k_eq),
        ("carbon_g_l", t.carbon_g_l),
        ("carbon_t_d", t.carbon_t_d),
        ("barren_carbon", t.barren_carbon),
    ] {
        if !(v.is_finite() && v >= 0.0) {
            return Err(CilError::OutOfRange(name));
        }
    }
    let n = t.tanks;
    let (f, q, g) = (t.solids_tph, t.solution_m3h(), t.carbon_tph());
    let (tau, cm) = (t.tau_h(), t.carbon_t());
    let held = f * tau; // solids in a tank, t
    let a = t.k_ads * cm; // adsorption, t/h of carbon-equivalent
                          // Solids: leachable gold falls by 1/(1 + kτ) in each tank.
    let mut leach = Vec::with_capacity(n);
    let mut l = t.feed_grade * t.leachable;
    for _ in 0..n {
        l /= 1.0 + t.k_leach * tau;
        leach.push(l);
    }
    let locked = t.feed_grade * (1.0 - t.leachable);
    // Solution c_j and carbon q_j: 2n linear equations, solved directly.
    //   q·c_{j-1} − q·c_j + k·L_j·held − a·(K·c_j − q_j) = 0
    //   g·q_{j+1} − g·q_j + a·(K·c_j − q_j) = 0,  q_{n} = barren carbon
    let m = 2 * n;
    let mut mat = vec![vec![0.0; m + 1]; m];
    for j in 0..n {
        let (rc, rq) = (2 * j, 2 * j + 1);
        let (ic, iq) = (2 * j, 2 * j + 1);
        // Solution balance.
        if j > 0 {
            mat[rc][2 * (j - 1)] += q;
        }
        mat[rc][ic] += -q - a * t.k_eq;
        mat[rc][iq] += a;
        mat[rc][m] -= t.k_leach * leach[j] * held;
        // Carbon balance.
        mat[rq][ic] += a * t.k_eq;
        mat[rq][iq] += -g - a;
        if j + 1 < n {
            mat[rq][2 * (j + 1) + 1] += g;
        } else {
            mat[rq][m] -= g * t.barren_carbon;
        }
    }
    let x = solve(mat).ok_or(CilError::OutOfRange("no carbon and no solution flow"))?;
    let solution: Vec<f64> = (0..n).map(|j| x[2 * j]).collect();
    let carbon: Vec<f64> = (0..n).map(|j| x[2 * j + 1]).collect();
    let fed = f * t.feed_grade;
    let gold_gh = g * (carbon[0] - t.barren_carbon);
    let solid_loss = f * (leach[n - 1] + locked);
    let soluble_loss = q * solution[n - 1];
    let share = |v: f64| if fed > 0.0 { v / fed } else { 0.0 };
    Ok(Steady {
        leachable: leach,
        locked,
        solution,
        carbon,
        recovery: share(gold_gh),
        solid_loss: share(solid_loss),
        soluble_loss: share(soluble_loss),
        gold_gh,
    })
}

/// Gaussian elimination with partial pivoting on an augmented matrix.
fn solve(mut a: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = a.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-14 {
            return None;
        }
        a.swap(c, p);
        let (top, rest) = a.split_at_mut(c + 1);
        let pivot = &top[c];
        for row in rest.iter_mut() {
            let f = row[c] / pivot[c];
            if f != 0.0 {
                for (x, y) in row[c..].iter_mut().zip(&pivot[c..]) {
                    *x -= f * y;
                }
            }
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|k| a[r][k] * x[k]).sum();
        x[r] = (a[r][n] - s) / a[r][r];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_balances_across_the_train() {
        let t = Train::default();
        let s = steady(&t).unwrap();
        let total = s.recovery + s.solid_loss + s.soluble_loss;
        assert!((total - 1.0).abs() < 1e-9, "{total}");
        // Carbon loads more towards the front; solution falls towards the tail.
        assert!(s.carbon.windows(2).all(|w| w[0] >= w[1]));
        assert!(s.solution.last().unwrap() < s.solution.first().unwrap());
        // Recovery cannot pass the leachable share.
        assert!(s.recovery <= t.leachable + 1e-12);
    }

    #[test]
    fn leaching_alone_follows_tanks_in_series() {
        let t = Train {
            k_ads: 1e3,
            carbon_t_d: 1e4,
            barren_carbon: 0.0,
            ..Train::default()
        };
        let s = steady(&t).unwrap();
        // With carbon that takes every gram at once, recovery is the leach of
        // n mixed tanks: leachable × (1 − 1/(1 + kτ)^n).
        let want = t.leachable * (1.0 - (1.0 + t.k_leach * t.tau_h()).powi(-(t.tanks as i32)));
        assert!((s.recovery - want).abs() < 1e-4, "{} {}", s.recovery, want);
    }

    #[test]
    fn less_carbon_loses_more_gold_in_solution() {
        let a = steady(&Train::default()).unwrap();
        let b = steady(&Train {
            carbon_g_l: 2.0,
            ..Train::default()
        })
        .unwrap();
        assert!(b.soluble_loss > a.soluble_loss);
    }
}
