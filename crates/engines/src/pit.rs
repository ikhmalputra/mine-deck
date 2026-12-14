//! E14 pit and E15 schedule, screening grade: nested pit shells by the
//! floating-cone method at rising gold prices, then a year-by-year schedule
//! that mines shell by shell and bench by bench from the top.
//!
//! Floating cone: every block worth mining on its own (value > 0) is tested
//! with the inverted cone of blocks that must come out first at the slope
//! angle; if the cone pays for itself it is mined. Passes repeat until no
//! cone is added. The method is fast and easy to follow but is known to miss
//! pits that only pay when two cones are taken together (Lerchs–Grossmann or
//! a max-flow solver finds those); the deck labels it screening.

use crate::estimate::Blocks;
use crate::gold_plant::GRAMS_PER_TROY_OZ;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E14 pit shells (floating cone) and E15 schedule";

// Camm (1991) small open pit, operating cost per short ton moved, as frozen in
// the Selinsing pre-registration v3 (a test checks the copy).
/// Camm's coefficient, US$ (1989) per short ton moved.
pub const CAMM_A: f64 = 71.0;
/// Camm's exponent on short tons a day.
pub const CAMM_B: f64 = -0.414;
/// The curve's floor, short tons a day.
pub const CAMM_MIN_ST_D: f64 = 500.0;
/// Mining days a year.
pub const CAMM_DAYS: f64 = 260.0;
/// Short tons in a tonne.
pub const SHORT_TONS_PER_TONNE: f64 = 1.10231;
/// US CPI-U 2019 / 1989.
pub const CAMM_ESCALATION: f64 = 2.06175;

/// Mining cost, US$ per tonne moved, for a pit moving `tonnes_a_year` of ore
/// and waste (Camm 1991, in 2019 dollars).
pub fn camm_mining_cost_t(tonnes_a_year: f64) -> f64 {
    let st_day = tonnes_a_year * SHORT_TONS_PER_TONNE / CAMM_DAYS;
    CAMM_A * st_day.max(CAMM_MIN_ST_D).powf(CAMM_B) * CAMM_ESCALATION * SHORT_TONS_PER_TONNE
}

/// Economic and geometric inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitInputs {
    /// Gold price, US$/oz.
    pub price: f64,
    /// Process recovery (0–1).
    pub recovery: f64,
    /// Mining cost, US$/t moved.
    pub mine_cost: f64,
    /// Processing and G&A cost, US$/t of ore.
    pub process_cost: f64,
    /// Overall slope angle, degrees from horizontal.
    pub slope: f64,
    /// Dry bulk density, t/m³.
    pub density: f64,
    /// Material moved a year, t.
    pub mining_rate: f64,
}

impl Default for PitInputs {
    fn default() -> Self {
        PitInputs {
            price: 3600.0,
            recovery: 0.9,
            mine_cost: 3.0,
            process_cost: 20.0,
            slope: 45.0,
            density: 2.6,
            mining_rate: 6.0e6,
        }
    }
}

impl PitInputs {
    /// Grade at which processing a tonne pays for itself, g/t.
    pub fn marginal_cutoff(&self) -> f64 {
        self.process_cost / (self.recovery * self.price / GRAMS_PER_TROY_OZ).max(1e-12)
    }

    /// Value of a block of `tonnes` at `grade` (None = unestimated waste),
    /// at `price_factor` × the price, and whether it goes to the mill.
    pub fn value(&self, tonnes: f64, grade: Option<f64>, price_factor: f64) -> (f64, bool) {
        let g = grade.unwrap_or(0.0);
        let revenue = g * self.recovery * self.price * price_factor / GRAMS_PER_TROY_OZ;
        let ore = revenue > self.process_cost;
        let v = if ore {
            revenue - self.process_cost
        } else {
            0.0
        } - self.mine_cost;
        (v * tonnes, ore)
    }
}

/// One year of the schedule.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PitYear {
    /// Material moved, t.
    pub moved: f64,
    /// Ore to the mill, t.
    pub ore: f64,
    /// Mean ore grade, g/t.
    pub grade: f64,
    /// Gold recovered, oz.
    pub ounces: f64,
    /// Cash after mining and processing costs, US$ (no capital or tax).
    pub cash: f64,
    /// Deepest pit floor, m below the highest collar.
    pub depth: f64,
}

/// The pit and its schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct Pit {
    /// Shell (0 = first, smallest) that takes each block; `None` if not mined.
    pub shell: Vec<Option<u8>>,
    /// Year (0-based) each block is mined.
    pub year: Vec<Option<u16>>,
    /// Whether each mined block goes to the mill.
    pub ore: Vec<bool>,
    /// Price factor of each shell.
    pub shell_factors: Vec<f64>,
    /// The schedule.
    pub years: Vec<PitYear>,
}

/// Blocks above the ground are air: free to remove, worth nothing.
fn cone_value(
    b: &Blocks,
    base: usize,
    mined: &[bool],
    air: &[bool],
    values: &[f64],
    tan_slope: f64,
    out: &mut Vec<usize>,
) -> f64 {
    out.clear();
    let (i0, j0, k0) = b.ijk(base);
    let mut sum = 0.0;
    for k in k0..b.nz {
        let rise = (k - k0) as f64 * b.dz;
        let r = rise / tan_slope + 0.5 * b.dx.min(b.dy);
        let (ri, rj) = ((r / b.dx).floor() as i64, (r / b.dy).floor() as i64);
        for di in -ri..=ri {
            let i = i0 as i64 + di;
            if i < 0 || i >= b.nx as i64 {
                continue;
            }
            for dj in -rj..=rj {
                let j = j0 as i64 + dj;
                if j < 0 || j >= b.ny as i64 {
                    continue;
                }
                let (hx, hy) = (di as f64 * b.dx, dj as f64 * b.dy);
                if hx.hypot(hy) > r {
                    continue;
                }
                let n = b.index(i as usize, j as usize, k);
                if mined[n] || air[n] {
                    continue;
                }
                sum += values[n];
                out.push(n);
            }
        }
    }
    sum
}

/// Floating-cone pit at one price factor, growing `mined` in place.
fn float_cones(b: &Blocks, values: &[f64], air: &[bool], tan_slope: f64, mined: &mut [bool]) {
    let mut order: Vec<usize> = (0..b.len())
        .filter(|&n| values[n] > 0.0 && !air[n])
        .collect();
    // Top down: shallow cones first, so deeper ones see them as paid for.
    order.sort_by_key(|&n| std::cmp::Reverse(b.ijk(n).2));
    let mut cone = Vec::new();
    loop {
        let mut added = false;
        for &n in &order {
            if mined[n] {
                continue;
            }
            if cone_value(b, n, mined, air, values, tan_slope, &mut cone) > 0.0 {
                for &m in &cone {
                    mined[m] = true;
                }
                added = true;
            }
        }
        if !added {
            break;
        }
    }
}

/// Nested shells at price factors `factors` (rising), then the schedule.
/// `grades` has one entry per block (None = not estimated); `air` marks
/// blocks above the ground surface.
pub fn design(
    b: &Blocks,
    grades: &[Option<f64>],
    air: &[bool],
    inp: &PitInputs,
    factors: &[f64],
) -> Pit {
    design_with(b, grades, air, inp, factors, None)
}

/// [`design`] with each block at its own density, t/m³ (`inp.density` when None).
pub fn design_with(
    b: &Blocks,
    grades: &[Option<f64>],
    air: &[bool],
    inp: &PitInputs,
    factors: &[f64],
    density: Option<&[f64]>,
) -> Pit {
    let n = b.len();
    let tonnes_of = |k: usize| b.volume() * density.map_or(inp.density, |d| d[k]);
    let tan_slope = inp.slope.to_radians().tan().max(0.05);
    let mut mined = vec![false; n];
    let mut shell = vec![None; n];
    for (s, &f) in factors.iter().enumerate() {
        let values: Vec<f64> = (0..n)
            .map(|k| inp.value(tonnes_of(k), grades[k], f).0)
            .collect();
        float_cones(b, &values, air, tan_slope, &mut mined);
        for k in 0..n {
            if mined[k] && shell[k].is_none() {
                shell[k] = Some(s as u8);
            }
        }
    }
    // Schedule: shell by shell, each from the top bench down; within a bench
    // by distance from the shell's first block, so the pit grows outward.
    let mut order: Vec<usize> = (0..n).filter(|&k| shell[k].is_some()).collect();
    order.sort_by_key(|&k| {
        let (i, j, kk) = b.ijk(k);
        (shell[k], std::cmp::Reverse(kk), i, j)
    });
    let top = (b.nz as f64) * b.dz + b.z0;
    let mut year = vec![None; n];
    let mut ore = vec![false; n];
    let mut years: Vec<PitYear> = Vec::new();
    let mut moved = 0.0;
    for &k in &order {
        let y = (moved / inp.mining_rate).floor() as usize;
        let tonnes = tonnes_of(k);
        moved += tonnes;
        if years.len() <= y {
            years.resize(y + 1, PitYear::default());
        }
        let (v, is_ore) = inp.value(tonnes, grades[k], 1.0);
        let yr = &mut years[y];
        yr.moved += tonnes;
        if is_ore {
            let g = grades[k].unwrap_or(0.0);
            yr.grade = (yr.grade * yr.ore + g * tonnes) / (yr.ore + tonnes);
            yr.ore += tonnes;
            yr.ounces += tonnes * g * inp.recovery / GRAMS_PER_TROY_OZ;
        }
        yr.cash += v;
        let (_, _, kk) = b.ijk(k);
        let floor = top - (kk as f64 * b.dz + b.z0);
        yr.depth = yr.depth.max(floor);
        year[k] = Some(y as u16);
        ore[k] = is_ore;
    }
    // Depth is cumulative: the pit floor never rises.
    for y in 1..years.len() {
        years[y].depth = years[y].depth.max(years[y - 1].depth);
    }
    Pit {
        shell,
        year,
        ore,
        shell_factors: factors.to_vec(),
        years,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The constants are copied from the frozen Selinsing pre-registration v3.
    #[test]
    fn camm_mining_cost_matches_the_frozen_preregistration() {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../fixtures/selinsing/preregistration_v3.json"
        ))
        .unwrap();
        let c = &v["priors"]["costs"];
        let m = &c["mine"];
        let op = &m["operating_per_short_ton_moved"];
        let f = |x: &serde_json::Value| x.as_f64().unwrap();
        assert_eq!(
            [
                CAMM_A,
                CAMM_B,
                CAMM_MIN_ST_D,
                CAMM_DAYS,
                SHORT_TONS_PER_TONNE,
                CAMM_ESCALATION
            ],
            [
                f(&op["a"]),
                f(&op["b"]),
                f(&op["min"]),
                f(&m["days_per_year"]),
                f(&c["short_tons_per_tonne"]),
                f(&c["escalation"]["value"])
            ]
        );
        // 1.2 Mt a year moved: about 5,090 short tons a day.
        let want = 71.0 * (1.2e6 * 1.10231 / 260.0_f64).powf(-0.414) * 2.06175 * 1.10231;
        assert!((camm_mining_cost_t(1.2e6) / want - 1.0).abs() < 1e-12);
        // Bigger pits move rock more cheaply.
        assert!(camm_mining_cost_t(6e6) < camm_mining_cost_t(1.2e6));
    }

    fn grid() -> Blocks {
        Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 10.0,
            dy: 10.0,
            dz: 10.0,
            nx: 21,
            ny: 21,
            nz: 10,
        }
    }

    #[test]
    fn a_rich_block_pulls_its_cone_and_a_poor_one_does_not() {
        let b = grid();
        let mut grades = vec![None; b.len()];
        let rich = b.index(10, 10, 4);
        let poor = b.index(3, 3, 1);
        grades[rich] = Some(60.0);
        grades[poor] = Some(1.0);
        let air = vec![false; b.len()];
        let p = design(&b, &grades, &air, &PitInputs::default(), &[1.0]);
        assert!(p.shell[rich].is_some());
        assert!(p.shell[poor].is_none());
        // The block straight above the rich one comes out too, and earlier.
        let above = b.index(10, 10, 8);
        assert!(p.shell[above].is_some());
        assert!(p.year[above] <= p.year[rich]);
        // Nothing outside the 45° cone is taken.
        let far = b.index(0, 0, 9);
        assert!(p.shell[far].is_none());
    }

    #[test]
    fn shells_nest_and_years_add_up() {
        let b = grid();
        let mut grades = vec![None; b.len()];
        for k in 2..6 {
            for i in 8..13 {
                grades[b.index(i, 10, k)] = Some(3.0);
            }
        }
        let air = vec![false; b.len()];
        let inp = PitInputs {
            mining_rate: 50_000.0,
            ..PitInputs::default()
        };
        let p = design(&b, &grades, &air, &inp, &[0.6, 1.0, 1.5]);
        // A shell at a higher price contains every lower one.
        let count = |s: u8| p.shell.iter().filter(|x| x.is_some_and(|v| v <= s)).count();
        assert!(count(0) <= count(1) && count(1) <= count(2));
        let moved: f64 = p.years.iter().map(|y| y.moved).sum();
        let mined = p.shell.iter().flatten().count() as f64;
        assert!((moved - mined * b.volume() * inp.density).abs() < 1e-6);
        assert!(p.years.windows(2).all(|w| w[1].depth >= w[0].depth));
        // Each block at its own density: half the density, half the tonnes moved.
        let light = vec![inp.density / 2.0; b.len()];
        let q = design_with(&b, &grades, &air, &inp, &[0.6, 1.0, 1.5], Some(&light));
        let ore = |p: &Pit| p.years.iter().map(|y| y.ore).sum::<f64>();
        let moved_q: f64 = q.years.iter().map(|y| y.moved).sum();
        let mined_q = q.shell.iter().flatten().count() as f64;
        assert!((moved_q - mined_q * b.volume() * inp.density / 2.0).abs() < 1e-6);
        assert!(ore(&q) < ore(&p));
    }

    #[test]
    fn marginal_cutoff_balances_revenue_and_cost() {
        let i = PitInputs::default();
        let g = i.marginal_cutoff();
        let (v, _) = i.value(1.0, Some(g), 1.0);
        assert!((v + i.mine_cost).abs() < 1e-9);
    }
}
