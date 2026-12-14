//! E9 volumetric Monte Carlo on an interim inverse-distance block model, and
//! significant-intercept reporting.
//!
//! The block grades come from inverse-distance weighting (IDW) of composites.
//! IDW stands in for E10 kriging until the geostatistics engine lands, and the
//! deck labels the result "screening estimate": it is not a resource under
//! JORC, NI 43-101 or the Malaysian code. The Monte Carlo draws density,
//! volume and the mean grade (by bootstrap of the composites) for each
//! realisation, so the spread of tonnes and metal is shown, not hidden.

use mine_deck_platform::Realisation;

use crate::drillhole::Interval;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E9 volumetric Monte Carlo";

/// A composite as a point in local metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Easting, m.
    pub x: f64,
    /// Northing, m.
    pub y: f64,
    /// Elevation, m.
    pub z: f64,
    /// Grade.
    pub grade: f64,
}

/// A regular block grid. Block `(i, j, k)` is stored at `(k * ny + j) * nx + i`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blocks {
    /// West edge, m.
    pub x0: f64,
    /// South edge, m.
    pub y0: f64,
    /// Bottom, m.
    pub z0: f64,
    /// Block size east, m.
    pub dx: f64,
    /// Block size north, m.
    pub dy: f64,
    /// Block height, m.
    pub dz: f64,
    /// Blocks east.
    pub nx: usize,
    /// Blocks north.
    pub ny: usize,
    /// Blocks up.
    pub nz: usize,
}

impl Blocks {
    /// Number of blocks.
    pub fn len(&self) -> usize {
        self.nx * self.ny * self.nz
    }

    /// Whether there are no blocks.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Volume of one block, m³.
    pub fn volume(&self) -> f64 {
        self.dx * self.dy * self.dz
    }

    /// Column, row and level of block `n`.
    pub fn ijk(&self, n: usize) -> (usize, usize, usize) {
        (
            n % self.nx,
            (n / self.nx) % self.ny,
            n / (self.nx * self.ny),
        )
    }

    /// Index of block (i, j, k).
    pub fn index(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.ny + j) * self.nx + i
    }

    /// Centre of block `n`.
    pub fn centre(&self, n: usize) -> (f64, f64, f64) {
        let i = n % self.nx;
        let j = (n / self.nx) % self.ny;
        let k = n / (self.nx * self.ny);
        (
            self.x0 + (i as f64 + 0.5) * self.dx,
            self.y0 + (j as f64 + 0.5) * self.dy,
            self.z0 + (k as f64 + 0.5) * self.dz,
        )
    }
}

/// IDW search settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Idw {
    /// Distance power (2 is usual).
    pub power: f64,
    /// Search radius, m.
    pub radius: f64,
    /// Most composites used per block.
    pub max_points: usize,
    /// Fewest composites needed to estimate a block.
    pub min_points: usize,
    /// Vertical distances are multiplied by this (anisotropy; 1 for none).
    pub z_scale: f64,
}

/// Estimate each block by IDW. A block above `surface(x, y)` or with too few
/// composites in range is `None`.
pub fn idw(
    blocks: &Blocks,
    points: &[Point],
    s: &Idw,
    surface: impl Fn(f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut near: Vec<(f64, f64)> = Vec::new();
    (0..blocks.len())
        .map(|n| {
            let (x, y, z) = blocks.centre(n);
            if z > surface(x, y) {
                return None;
            }
            near.clear();
            for p in points {
                let dz = (p.z - z) * s.z_scale;
                let d = ((p.x - x).powi(2) + (p.y - y).powi(2) + dz * dz).sqrt();
                if d <= s.radius {
                    near.push((d, p.grade));
                }
            }
            if near.len() < s.min_points.max(1) {
                return None;
            }
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            near.truncate(s.max_points.max(1));
            if near[0].0 < 1e-9 {
                return Some(near[0].1);
            }
            let (mut wsum, mut gsum) = (0.0, 0.0);
            for &(d, g) in near.iter() {
                let w = d.powf(-s.power);
                wsum += w;
                gsum += w * g;
            }
            Some(gsum / wsum)
        })
        .collect()
}

/// One row of a grade–tonnage table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradeTonnage {
    /// Cut-off grade.
    pub cutoff: f64,
    /// Tonnes above cut-off.
    pub tonnes: f64,
    /// Mean grade above cut-off.
    pub grade: f64,
    /// Metal above cut-off, grade unit × t (g for g/t).
    pub metal: f64,
}

/// Grade–tonnage at each cut-off, for blocks of `block_tonnes` each.
pub fn grade_tonnage(
    grades: &[Option<f64>],
    block_tonnes: f64,
    cutoffs: &[f64],
) -> Vec<GradeTonnage> {
    cutoffs
        .iter()
        .map(|&c| {
            let above: Vec<f64> = grades
                .iter()
                .flatten()
                .copied()
                .filter(|g| *g >= c)
                .collect();
            let tonnes = above.len() as f64 * block_tonnes;
            let metal = above.iter().sum::<f64>() * block_tonnes;
            GradeTonnage {
                cutoff: c,
                tonnes,
                grade: if tonnes > 0.0 { metal / tonnes } else { 0.0 },
                metal,
            }
        })
        .collect()
}

/// Uncertainty inputs for the Monte Carlo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertainty {
    /// Dry bulk density, t/m³.
    pub density: f64,
    /// Standard deviation of density.
    pub density_sd: f64,
    /// Standard deviation of the volume, as a fraction (0.1 = ±10%).
    pub volume_sd: f64,
    /// Cut-off grade.
    pub cutoff: f64,
}

/// One realisation of the in-place estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Realised {
    /// Realisation index.
    pub index: u32,
    /// Tonnes above cut-off.
    pub tonnes: f64,
    /// Grade above cut-off.
    pub grade: f64,
    /// Metal above cut-off (g for g/t).
    pub metal: f64,
}

/// Run `n` realisations. Each draws density and a volume factor from normals,
/// and a grade factor from a bootstrap of the composite grades (resampled
/// mean ÷ mean), then applies cut-off to the scaled blocks.
pub fn monte_carlo(
    blocks: &Blocks,
    grades: &[Option<f64>],
    composites: &[f64],
    u: &Uncertainty,
    n: u32,
    seed: u64,
) -> Vec<Realised> {
    monte_carlo_by_domain(blocks, grades, composites, u, None, n, seed)
}

/// Density by domain (oxide, transition, fresh): each block's domain, and
/// each domain's measured mean density and the spread of that mean, t/m³.
#[derive(Debug, Clone, PartialEq)]
pub struct Domains {
    /// The domain of each block: an index into `density`.
    pub of_block: Vec<usize>,
    /// Each domain's (mean, sd of the mean); None where nothing is measured,
    /// so its blocks keep the one density of [`Uncertainty`].
    pub density: Vec<Option<(f64, f64)>>,
}

impl Domains {
    /// Each block's density at the domains' means; `fallback` where unmeasured.
    pub fn block_density(&self, fallback: f64) -> Vec<f64> {
        self.of_block
            .iter()
            .map(|&d| self.density[d].map_or(fallback, |(m, _)| m))
            .collect()
    }
}

/// [`monte_carlo`], with each measured domain's density drawn in each
/// realisation and applied to its own blocks.
pub fn monte_carlo_by_domain(
    blocks: &Blocks,
    grades: &[Option<f64>],
    composites: &[f64],
    u: &Uncertainty,
    domains: Option<&Domains>,
    n: u32,
    seed: u64,
) -> Vec<Realised> {
    let mean = if composites.is_empty() {
        0.0
    } else {
        composites.iter().sum::<f64>() / composites.len() as f64
    };
    (0..n)
        .map(|index| {
            let mut rng = Realisation { index, seed }.stream(ENGINE);
            let density = (u.density + u.density_sd * rng.next_normal()).max(0.1);
            let vol = (1.0 + u.volume_sd * rng.next_normal()).max(0.0);
            let by_domain: Vec<f64> = domains.map_or_else(Vec::new, |d| {
                d.density
                    .iter()
                    .map(|x| x.map_or(density, |(m, s)| (m + s * rng.next_normal()).max(0.1)))
                    .collect()
            });
            let gf = if mean > 0.0 {
                let m = composites.len();
                let s: f64 = (0..m)
                    .map(|_| composites[(rng.next_f64() * m as f64) as usize % m])
                    .sum();
                (s / m as f64) / mean
            } else {
                1.0
            };
            let mut tonnes = 0.0;
            let mut metal = 0.0;
            for (k, g) in grades.iter().enumerate() {
                let Some(g) = g else { continue };
                // Same order as the one-density run, so its results do not move.
                let bt =
                    blocks.volume() * domains.map_or(density, |d| by_domain[d.of_block[k]]) * vol;
                let g = g * gf;
                if g >= u.cutoff {
                    tonnes += bt;
                    metal += g * bt;
                }
            }
            Realised {
                index,
                tonnes,
                grade: if tonnes > 0.0 { metal / tonnes } else { 0.0 },
                metal,
            }
        })
        .collect()
}

/// A significant intercept down one hole.
#[derive(Debug, Clone, PartialEq)]
pub struct Intercept {
    /// From depth, m.
    pub from: f64,
    /// To depth, m.
    pub to: f64,
    /// Length-weighted grade.
    pub grade: f64,
}

impl Intercept {
    /// Length, m.
    pub fn length(&self) -> f64 {
        self.to - self.from
    }
}

/// Significant intercepts: runs of intervals at or above `cutoff`, allowing up
/// to `max_waste` metres of consecutive internal dilution, at least `min_len`
/// long. Intervals must be sorted by depth. Grades are length-weighted over
/// the whole run including the dilution.
pub fn intercepts(
    intervals: &[Interval],
    cutoff: f64,
    max_waste: f64,
    min_len: f64,
) -> Vec<Intercept> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < intervals.len() {
        if intervals[i].grade < cutoff {
            i += 1;
            continue;
        }
        let start = i;
        let mut last_ore = i;
        let mut j = i + 1;
        let mut waste = 0.0;
        while j < intervals.len() {
            let iv = &intervals[j];
            if (iv.from - intervals[j - 1].to).abs() > 1e-6 {
                break; // a gap ends the run
            }
            if iv.grade >= cutoff {
                last_ore = j;
                waste = 0.0;
            } else {
                waste += iv.to - iv.from;
                if waste > max_waste {
                    break;
                }
            }
            j += 1;
        }
        let run = &intervals[start..=last_ore];
        let len: f64 = run.iter().map(|v| v.to - v.from).sum();
        let gm: f64 = run.iter().map(|v| (v.to - v.from) * v.grade).sum();
        if len >= min_len {
            out.push(Intercept {
                from: run[0].from,
                to: run[run.len() - 1].to,
                grade: gm / len,
            });
        }
        i = last_ore + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iv(from: f64, to: f64, grade: f64) -> Interval {
        Interval {
            from,
            to,
            grade,
            domain: "ox".into(),
        }
    }

    #[test]
    fn idw_honours_a_coincident_point_and_averages_equidistant_ones() {
        let b = Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 10.0,
            dy: 10.0,
            dz: 10.0,
            nx: 1,
            ny: 1,
            nz: 1,
        };
        let s = Idw {
            power: 2.0,
            radius: 100.0,
            max_points: 8,
            min_points: 1,
            z_scale: 1.0,
        };
        let on = [Point {
            x: 5.0,
            y: 5.0,
            z: 5.0,
            grade: 3.0,
        }];
        assert_eq!(idw(&b, &on, &s, |_, _| 100.0)[0], Some(3.0));
        let pair = [
            Point {
                x: 0.0,
                y: 5.0,
                z: 5.0,
                grade: 1.0,
            },
            Point {
                x: 10.0,
                y: 5.0,
                z: 5.0,
                grade: 3.0,
            },
        ];
        assert!((idw(&b, &pair, &s, |_, _| 100.0)[0].unwrap() - 2.0).abs() < 1e-12);
        assert_eq!(idw(&b, &pair, &s, |_, _| 0.0)[0], None, "above surface");
    }

    #[test]
    fn grade_tonnage_conserves_metal_at_zero_cutoff() {
        let g = [Some(1.0), Some(2.0), None, Some(4.0)];
        let gt = grade_tonnage(&g, 100.0, &[0.0, 1.5]);
        assert_eq!(gt[0].tonnes, 300.0);
        assert!((gt[0].metal - 700.0).abs() < 1e-12);
        assert_eq!(gt[1].tonnes, 200.0);
        assert!((gt[1].grade - 3.0).abs() < 1e-12);
    }

    #[test]
    fn monte_carlo_without_uncertainty_matches_the_table() {
        let b = Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 10.0,
            dy: 10.0,
            dz: 10.0,
            nx: 3,
            ny: 1,
            nz: 1,
        };
        let g = [Some(1.0), Some(1.0), Some(0.2)];
        let u = Uncertainty {
            density: 2.5,
            density_sd: 0.0,
            volume_sd: 0.0,
            cutoff: 0.5,
        };
        // All composites equal, so the bootstrap factor is exactly 1.
        let r = monte_carlo(&b, &g, &[1.0, 1.0, 1.0], &u, 4, 1);
        for x in r {
            assert!((x.tonnes - 5000.0).abs() < 1e-9);
            assert!((x.grade - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn density_by_domain_sizes_each_block() {
        let b = Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 10.0,
            dy: 10.0,
            dz: 10.0,
            nx: 3,
            ny: 1,
            nz: 1,
        };
        let g = [Some(1.0), Some(1.0), Some(1.0)];
        let u = Uncertainty {
            density: 2.5,
            density_sd: 0.0,
            volume_sd: 0.0,
            cutoff: 0.5,
        };
        // Two blocks of a measured domain at 2.0; the third's domain is not
        // measured, so it keeps the one density.
        let d = Domains {
            of_block: vec![0, 0, 1],
            density: vec![Some((2.0, 0.0)), None],
        };
        let r = monte_carlo_by_domain(&b, &g, &[1.0, 1.0, 1.0], &u, Some(&d), 4, 1);
        for x in r {
            assert!((x.tonnes - 6500.0).abs() < 1e-9, "{}", x.tonnes);
        }
    }

    #[test]
    fn intercepts_with_internal_dilution() {
        let ivs = [
            iv(0.0, 1.0, 0.1),
            iv(1.0, 2.0, 2.0),
            iv(2.0, 3.0, 0.2),
            iv(3.0, 4.0, 4.0),
            iv(4.0, 5.0, 0.1),
            iv(5.0, 6.0, 0.1),
            iv(6.0, 7.0, 0.1),
            iv(7.0, 8.0, 1.0),
        ];
        let x = intercepts(&ivs, 0.5, 2.0, 2.0);
        assert_eq!(x.len(), 1, "{x:?}");
        assert_eq!((x[0].from, x[0].to), (1.0, 4.0));
        assert!((x[0].grade - 6.2 / 3.0).abs() < 1e-12);
    }
}
