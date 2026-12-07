//! E5 prospectivity with uncertainty, and E7's "where next" screening rule.
//!
//! Evidence layers (soil geochemistry, distance to structure, host rock,
//! magnetics…) are scaled to 0–1 on one grid and combined by a weighted sum.
//! The weights are not known exactly, so each realisation draws them from a
//! normal around the chosen weight. The output is the mean score, its spread,
//! and the probability that each cell falls in the top share of the ground.
//!
//! This is a knowledge-driven overlay (fuzzy weighted sum). It is not yet held
//! to a published reference: the plan's E5 reference (a weights-of-evidence
//! worked example) is still to be chosen, and the deck says so.

use mine_deck_platform::Realisation;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E5 prospectivity";

/// A regular grid in local metres. Cell `(i, j)` has its centre at
/// `(x0 + (i + 0.5) * cell, y0 + (j + 0.5) * cell)`; values are stored row by
/// row, `j * nx + i`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// Cells east–west.
    pub nx: usize,
    /// Cells north–south.
    pub ny: usize,
    /// West edge, m.
    pub x0: f64,
    /// South edge, m.
    pub y0: f64,
    /// Cell size, m.
    pub cell: f64,
}

impl Grid {
    /// Number of cells.
    pub fn len(&self) -> usize {
        self.nx * self.ny
    }

    /// Whether the grid has no cells.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Centre of cell `k`.
    pub fn centre(&self, k: usize) -> (f64, f64) {
        let (i, j) = (k % self.nx, k / self.nx);
        (
            self.x0 + (i as f64 + 0.5) * self.cell,
            self.y0 + (j as f64 + 0.5) * self.cell,
        )
    }
}

/// One evidence layer, already scaled so 1 is most favourable.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// Layer name.
    pub name: String,
    /// One value in 0–1 per grid cell.
    pub values: Vec<f64>,
    /// Chosen weight (any positive scale; weights are normalised).
    pub weight: f64,
    /// Standard deviation of the weight, same scale.
    pub weight_sd: f64,
}

/// The combined map.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    /// Mean score per cell, 0–1.
    pub mean: Vec<f64>,
    /// Standard deviation of the score across realisations.
    pub sd: Vec<f64>,
    /// Probability that the cell is in the top `top_share` of the ground.
    pub p_top: Vec<f64>,
    /// The share used for `p_top`.
    pub top_share: f64,
    /// Realisations run.
    pub realisations: u32,
}

/// The weights each realisation draws, in order: one row per realisation,
/// one weight per layer, normal about the set weight, floored at zero.
pub fn draws(layers: &[Layer], n: u32, seed: u64) -> Vec<Vec<f64>> {
    (0..n)
        .map(|index| {
            let mut rng = Realisation { index, seed }.stream(ENGINE);
            layers
                .iter()
                .map(|l| (l.weight + l.weight_sd * rng.next_normal()).max(0.0))
                .collect()
        })
        .collect()
}

/// Combine `layers` over `n` realisations of the weights.
///
/// Returns `None` if there are no layers, the layers do not match the grid,
/// or every weight is zero.
pub fn combine(grid: &Grid, layers: &[Layer], n: u32, seed: u64, top_share: f64) -> Option<Map> {
    let cells = grid.len();
    if layers.is_empty() || layers.iter().any(|l| l.values.len() != cells) || n == 0 {
        return None;
    }
    if layers.iter().all(|l| l.weight <= 0.0 && l.weight_sd <= 0.0) {
        return None;
    }
    let mut sum = vec![0.0; cells];
    let mut sum2 = vec![0.0; cells];
    let mut top = vec![0.0; cells];
    let mut score = vec![0.0; cells];
    let mut order: Vec<usize> = (0..cells).collect();
    let k_top = ((cells as f64) * top_share).ceil().max(1.0) as usize;
    let mut used = 0u32;
    for w in draws(layers, n, seed) {
        let total: f64 = w.iter().sum();
        if total <= 0.0 {
            continue;
        }
        used += 1;
        for (c, s) in score.iter_mut().enumerate() {
            *s = layers
                .iter()
                .zip(&w)
                .map(|(l, w)| l.values[c] * w)
                .sum::<f64>()
                / total;
        }
        for c in 0..cells {
            sum[c] += score[c];
            sum2[c] += score[c] * score[c];
        }
        // Cells tied at the cut share the places left, so no cell wins a tie
        // by its index (an unsampled block would otherwise read "100% sure").
        order.sort_unstable_by(|&a, &b| score[b].total_cmp(&score[a]));
        let k = k_top.min(cells);
        let cut = score[order[k - 1]];
        let above = order.iter().take_while(|&&c| score[c] > cut).count();
        let tied = order[above..]
            .iter()
            .take_while(|&&c| score[c] == cut)
            .count();
        let share = (k - above) as f64 / tied as f64;
        for &c in &order[..above] {
            top[c] += 1.0;
        }
        for &c in &order[above..above + tied] {
            top[c] += share;
        }
    }
    if used == 0 {
        return None;
    }
    let nf = f64::from(used);
    let mean: Vec<f64> = sum.iter().map(|s| s / nf).collect();
    let sd = sum2
        .iter()
        .zip(&mean)
        .map(|(s2, m)| (s2 / nf - m * m).max(0.0).sqrt())
        .collect();
    let p_top = top.iter().map(|t| t / nf).collect();
    Some(Map {
        mean,
        sd,
        p_top,
        top_share,
        realisations: used,
    })
}

/// What each layer adds to the mean score of one cell, over the same draws as
/// [`combine`], so the parts add up to its mean.
pub fn contributions(layers: &[Layer], n: u32, seed: u64, cell: usize) -> Vec<f64> {
    let mut sum = vec![0.0; layers.len()];
    let mut used = 0.0;
    for w in draws(layers, n, seed) {
        let total: f64 = w.iter().sum();
        if total <= 0.0 {
            continue;
        }
        used += 1.0;
        for ((s, l), w) in sum.iter_mut().zip(layers).zip(&w) {
            *s += l.values.get(cell).copied().unwrap_or(0.0) * w / total;
        }
    }
    sum.iter().map(|s| s / f64::max(used, 1.0)).collect()
}

/// A ranked target.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    /// Rank, 1 is best.
    pub rank: usize,
    /// Cell index of the peak.
    pub cell: usize,
    /// Peak centre, m.
    pub x: f64,
    /// Peak centre, m.
    pub y: f64,
    /// Mean score at the peak.
    pub score: f64,
    /// Spread of the score at the peak.
    pub sd: f64,
    /// Probability the peak is in the top share.
    pub p_top: f64,
}

/// Peaks of the mean score, at least `min_sep` metres apart, best first.
pub fn targets(grid: &Grid, map: &Map, max: usize, min_sep: f64) -> Vec<Target> {
    let mut order: Vec<usize> = (0..grid.len()).collect();
    order.sort_by(|&a, &b| {
        map.p_top[b]
            .total_cmp(&map.p_top[a])
            .then(map.mean[b].total_cmp(&map.mean[a]))
    });
    let mut out: Vec<Target> = Vec::new();
    for c in order {
        if out.len() >= max || map.p_top[c] <= 0.0 {
            break;
        }
        let (x, y) = grid.centre(c);
        if out.iter().all(|t| (t.x - x).hypot(t.y - y) >= min_sep) {
            out.push(Target {
                rank: out.len() + 1,
                cell: c,
                x,
                y,
                score: map.mean[c],
                sd: map.sd[c],
                p_top: map.p_top[c],
            });
        }
    }
    out
}

/// A proposed sample site from the "where next" screening rule.
#[derive(Debug, Clone, PartialEq)]
pub struct NextSample {
    /// Rank, 1 is first to sample.
    pub rank: usize,
    /// Site, m.
    pub x: f64,
    /// Site, m.
    pub y: f64,
    /// Screening value: p(1 − p) for the top-share call, times the mean score.
    pub value: f64,
}

/// E7 screening: sample where the target call is most uncertain and the
/// ground is still favourable, away from existing samples.
///
/// The value of a cell is `p_top × (1 − p_top) × mean`: largest where the
/// map cannot yet say whether the cell is a target. Cells within `clearance`
/// of an existing sample, or of an already chosen site, are skipped. This is a
/// screening rule, not the full value-of-information calculation the plan
/// specifies for E7.
pub fn where_next(
    grid: &Grid,
    map: &Map,
    existing: &[(f64, f64)],
    clearance: f64,
    max: usize,
) -> Vec<NextSample> {
    let mut scored: Vec<(usize, f64)> = (0..grid.len())
        .map(|c| (c, map.p_top[c] * (1.0 - map.p_top[c]) * map.mean[c]))
        .filter(|(_, v)| *v > 0.0)
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut out: Vec<NextSample> = Vec::new();
    for (c, value) in scored {
        if out.len() >= max {
            break;
        }
        let (x, y) = grid.centre(c);
        let clear = existing
            .iter()
            .all(|&(ex, ey)| (ex - x).hypot(ey - y) >= clearance)
            && out.iter().all(|s| (s.x - x).hypot(s.y - y) >= clearance);
        if clear {
            out.push(NextSample {
                rank: out.len() + 1,
                x,
                y,
                value,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid {
            nx: 10,
            ny: 10,
            x0: 0.0,
            y0: 0.0,
            cell: 10.0,
        }
    }

    #[test]
    fn fixed_weights_give_the_weighted_mean_and_no_spread() {
        let g = grid();
        let a = Layer {
            name: "a".into(),
            values: vec![1.0; 100],
            weight: 3.0,
            weight_sd: 0.0,
        };
        let b = Layer {
            name: "b".into(),
            values: vec![0.0; 100],
            weight: 1.0,
            weight_sd: 0.0,
        };
        let m = combine(&g, &[a, b], 20, 1, 0.1).unwrap();
        assert!(m.mean.iter().all(|v| (v - 0.75).abs() < 1e-12));
        assert!(m.sd.iter().all(|v| v.abs() < 1e-9));
    }

    #[test]
    fn contributions_add_up_to_the_mean_score() {
        let g = grid();
        let vals: Vec<f64> = (0..100).map(|k| f64::from(k) / 100.0).collect();
        let l = [
            ("a", vals.clone()),
            ("b", vals.iter().rev().copied().collect()),
        ]
        .map(|(name, values)| Layer {
            name: name.into(),
            values,
            weight: 1.0,
            weight_sd: 0.8,
        });
        let m = combine(&g, &l, 200, 9, 0.1).unwrap();
        for c in [0, 37, 99] {
            let parts = contributions(&l, 200, 9, c);
            assert_eq!(parts.len(), 2);
            assert!((parts.iter().sum::<f64>() - m.mean[c]).abs() < 1e-12);
        }
        // A layer that is empty at a cell adds nothing there.
        assert_eq!(contributions(&l, 200, 9, 0)[0], 0.0);
    }

    #[test]
    fn same_seed_same_map() {
        let g = grid();
        let vals: Vec<f64> = (0..100).map(|k| f64::from(k) / 100.0).collect();
        let l = vec![
            Layer {
                name: "a".into(),
                values: vals.clone(),
                weight: 1.0,
                weight_sd: 0.5,
            },
            Layer {
                name: "b".into(),
                values: vals.iter().rev().copied().collect(),
                weight: 1.0,
                weight_sd: 0.5,
            },
        ];
        assert_eq!(combine(&g, &l, 50, 9, 0.1), combine(&g, &l, 50, 9, 0.1));
    }

    #[test]
    fn tied_cells_share_the_last_top_places() {
        // One clear peak, then 99 equal cells for the 9 places left.
        let mut vals = vec![0.25; 100];
        vals[60] = 1.0;
        let l = [Layer {
            name: "a".into(),
            values: vals,
            weight: 1.0,
            weight_sd: 0.0,
        }];
        let m = combine(&grid(), &l, 5, 1, 0.1).unwrap();
        assert_eq!(m.p_top[60], 1.0);
        for c in (0..100).filter(|&c| c != 60) {
            assert!(
                (m.p_top[c] - 9.0 / 99.0).abs() < 1e-12,
                "cell {c}: {}",
                m.p_top[c]
            );
        }
        assert_eq!(targets(&grid(), &m, 1, 0.0)[0].cell, 60);
    }

    #[test]
    fn the_top_cell_is_the_first_target_and_targets_are_separated() {
        let g = grid();
        let mut vals = vec![0.0; 100];
        vals[55] = 1.0;
        vals[56] = 0.9;
        vals[11] = 0.8;
        let l = [Layer {
            name: "a".into(),
            values: vals,
            weight: 1.0,
            weight_sd: 0.0,
        }];
        let m = combine(&g, &l, 5, 1, 0.03).unwrap();
        let t = targets(&g, &m, 5, 25.0);
        assert_eq!(t[0].cell, 55);
        assert!(t.iter().all(|x| x.cell != 56), "56 is too close to 55");
        assert!(t.iter().any(|x| x.cell == 11));
    }

    #[test]
    fn where_next_keeps_clear_of_existing_samples() {
        let g = grid();
        let vals: Vec<f64> = (0..100).map(|k| f64::from(k % 10) / 10.0).collect();
        let l = [
            Layer {
                name: "a".into(),
                values: vals,
                weight: 1.0,
                weight_sd: 0.8,
            },
            Layer {
                name: "b".into(),
                values: (0..100).map(|k| f64::from(k / 10) / 10.0).collect(),
                weight: 1.0,
                weight_sd: 0.8,
            },
        ];
        let m = combine(&g, &l, 200, 3, 0.2).unwrap();
        let existing = [(55.0, 55.0)];
        let next = where_next(&g, &m, &existing, 20.0, 5);
        assert!(!next.is_empty());
        for s in &next {
            assert!((s.x - 55.0).hypot(s.y - 55.0) >= 20.0);
        }
    }
}
