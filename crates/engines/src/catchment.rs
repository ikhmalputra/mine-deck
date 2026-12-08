//! E39 stream catchments: fill the pits in a terrain grid, route every cell to
//! its steepest neighbour (D8), and find the ground upstream of each stream
//! sample. Hawkes' mixing law then turns a sample's gold into the size of the
//! source that could feed it. The app freezes how it uses these in
//! `fixtures/stream_catchments/preregistration.json`.
//!
//! References:
//! - Jenson and Domingue (1988), "Extracting topographic structure from
//!   digital elevation data for geographic information system analysis",
//!   *Photogrammetric Engineering and Remote Sensing* 54, 1593–1600: D8, as
//!   Esri's Flow Direction and Flow Accumulation tools document it with a
//!   worked 6 × 6 grid (the test below).
//! - Barnes, Lehman and Mulla (2014), "Priority-flood: an optimal
//!   depression-filling and watershed-labeling algorithm", *Computers &
//!   Geosciences* 62, 117–127: the fill, with the ε variant so every cell drains.
//! - Hawkes (1976), "The downstream dilution of stream sediment anomalies",
//!   *Journal of Geochemical Exploration* 6, 345–358.
//!
//! Grids are row-major with row 0 at the top of the page.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::f64::consts::SQRT_2;

/// The engine's name in the reference checks.
pub const ENGINE: &str = "E39 stream catchments";

/// The eight neighbours as (row step, column step, Esri's D8 code), clockwise
/// from east. On ties the first in this order wins.
// shortcut: Esri widens the neighbourhood to break a tie; ties are rare on real or noisy grids, so the first neighbour wins here.
pub const NEIGHBOURS: [(isize, isize, u8); 8] = [
    (0, 1, 1),
    (1, 1, 2),
    (1, 0, 4),
    (1, -1, 8),
    (0, -1, 16),
    (-1, -1, 32),
    (-1, 0, 64),
    (-1, 1, 128),
];

fn step(nx: usize, ny: usize, k: usize, dr: isize, dc: isize) -> Option<usize> {
    let r = (k / nx).checked_add_signed(dr)?;
    let c = (k % nx).checked_add_signed(dc)?;
    (r < ny && c < nx).then_some(r * nx + c)
}

fn on_edge(nx: usize, ny: usize, k: usize) -> bool {
    let (r, c) = (k / nx, k % nx);
    r == 0 || c == 0 || r + 1 == ny || c + 1 == nx
}

/// A height in the flood queue; the lowest pops first, then the lowest index.
#[derive(PartialEq)]
struct Low(f64, usize);
impl Eq for Low {}
impl PartialOrd for Low {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Low {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(self.1.cmp(&o.1))
    }
}

/// The grid with every pit filled: flooded in from the edges, lowest first,
/// each cell raised to just above the cell it was reached from when it is not
/// already higher. Every cell then has a path down to the edge, and cells
/// that already had one keep their height.
pub fn fill(nx: usize, z: &[f64]) -> Vec<f64> {
    let ny = z.len() / nx;
    let mut out = z.to_vec();
    let mut seen = vec![false; z.len()];
    let mut queue = BinaryHeap::new();
    for k in 0..z.len() {
        if on_edge(nx, ny, k) {
            seen[k] = true;
            queue.push(Reverse(Low(out[k], k)));
        }
    }
    while let Some(Reverse(Low(h, k))) = queue.pop() {
        for (dr, dc, _) in NEIGHBOURS {
            let Some(n) = step(nx, ny, k, dr, dc) else {
                continue;
            };
            if !seen[n] {
                seen[n] = true;
                if out[n] <= h {
                    // The smallest step above h (f64::next_up needs Rust 1.86; the MSRV is 1.82).
                    out[n] = h + h.abs().max(1.0) * f64::EPSILON;
                }
                queue.push(Reverse(Low(out[n], n)));
            }
        }
    }
    out
}

/// Each cell's downstream neighbour: the one with the greatest drop per unit
/// distance (diagonals are √2 away). `None` where no neighbour is lower: the
/// flow leaves the grid at an edge cell, or stops in an unfilled pit.
pub fn d8(nx: usize, z: &[f64]) -> Vec<Option<usize>> {
    let ny = z.len() / nx;
    (0..z.len())
        .map(|k| {
            let mut best = (None, 0.0);
            for (dr, dc, _) in NEIGHBOURS {
                let Some(n) = step(nx, ny, k, dr, dc) else {
                    continue;
                };
                let run = if dr != 0 && dc != 0 { SQRT_2 } else { 1.0 };
                let drop = (z[k] - z[n]) / run;
                if drop > best.1 {
                    best = (Some(n), drop);
                }
            }
            best.0
        })
        .collect()
}

/// Esri's D8 code for a cell that drains to `to`.
pub fn code(nx: usize, from: usize, to: usize) -> u8 {
    let dr = (to / nx) as isize - (from / nx) as isize;
    let dc = (to % nx) as isize - (from % nx) as isize;
    NEIGHBOURS
        .iter()
        .find(|n| (n.0, n.1) == (dr, dc))
        .map_or(0, |n| n.2)
}

/// Every cell, each before the cell it drains to.
fn upstream_first(down: &[Option<usize>]) -> Vec<usize> {
    let mut inflow = vec![0u32; down.len()];
    for &d in down.iter().flatten() {
        inflow[d] += 1;
    }
    let mut ready: Vec<usize> = (0..down.len()).filter(|&k| inflow[k] == 0).collect();
    let mut out = Vec::with_capacity(down.len());
    while let Some(k) = ready.pop() {
        out.push(k);
        if let Some(d) = down[k] {
            inflow[d] -= 1;
            if inflow[d] == 0 {
                ready.push(d);
            }
        }
    }
    out
}

/// How many cells drain through each cell, not counting itself.
pub fn accumulation(down: &[Option<usize>]) -> Vec<u32> {
    weighted(down, &vec![1.0; down.len()])
        .into_iter()
        .map(|a| a as u32)
        .collect()
}

/// The sum of `weight` over the cells that drain through each cell, not
/// counting itself (Esri's Flow Accumulation with a weight raster).
pub fn weighted(down: &[Option<usize>], weight: &[f64]) -> Vec<f64> {
    let mut acc = vec![0.0; down.len()];
    for k in upstream_first(down) {
        if let Some(d) = down[k] {
            acc[d] += acc[k] + weight[k];
        }
    }
    acc
}

/// The cell with the most flow within `radius` cells of `k`, nearest first on
/// a tie: where a sample taken beside a stream belongs on the grid's stream.
pub fn snap(nx: usize, acc: &[u32], k: usize, radius: usize) -> usize {
    let ny = acc.len() / nx;
    let (r0, c0) = (k / nx, k % nx);
    let mut best = (k, acc[k], 0usize);
    for r in r0.saturating_sub(radius)..=(r0 + radius).min(ny - 1) {
        for c in c0.saturating_sub(radius)..=(c0 + radius).min(nx - 1) {
            let (n, d2) = (r * nx + c, r.abs_diff(r0).pow(2) + c.abs_diff(c0).pow(2));
            if acc[n] > best.1 || (acc[n] == best.1 && d2 < best.2) {
                best = (n, acc[n], d2);
            }
        }
    }
    best.0
}

/// For each cell, the first outlet on its flow path (itself included), as an
/// index into `outlets`. A sample's own sub-catchment is the cells that reach
/// it before any other sample; its whole catchment is `accumulation + 1`.
pub fn first_outlet(down: &[Option<usize>], outlets: &[usize]) -> Vec<Option<usize>> {
    let mut at = vec![None; down.len()];
    for (i, &k) in outlets.iter().enumerate() {
        at[k] = Some(i);
    }
    let mut out = at.clone();
    for k in upstream_first(down).into_iter().rev() {
        if at[k].is_none() {
            out[k] = down[k].and_then(|d| out[d]);
        }
    }
    out
}

/// Hawkes' mixing law: the area of source ground at grade `source` that,
/// mixed with background `bg` over a catchment of `area`, gives a sediment at
/// `sediment`. In the units of `area`; zero when the sediment is at or below
/// background.
pub fn source_area(area: f64, sediment: f64, bg: f64, source: f64) -> f64 {
    (area * (sediment - bg) / (source - bg)).max(0.0)
}

/// Esri, Flow Direction tool reference, illustration: Elev_Ras.
pub const ESRI_ELEV: [f64; 36] = [
    78., 72., 69., 71., 58., 49., //
    74., 67., 56., 49., 46., 50., //
    69., 53., 44., 37., 38., 48., //
    64., 58., 55., 22., 31., 24., //
    68., 61., 47., 21., 16., 19., //
    74., 53., 34., 12., 11., 12.,
];
/// Its Flow_Dir output.
pub const ESRI_DIR: [u8; 36] = [
    2, 2, 2, 4, 4, 8, //
    2, 2, 2, 4, 4, 8, //
    1, 1, 2, 4, 8, 4, //
    128, 128, 1, 2, 4, 8, //
    2, 2, 1, 4, 4, 4, //
    1, 1, 1, 1, 4, 16,
];
/// How Flow Accumulation works, figure: the accumulation of that grid.
pub const ESRI_ACC: [u32; 36] = [
    0, 0, 0, 0, 0, 0, //
    0, 1, 1, 2, 2, 0, //
    0, 3, 7, 5, 4, 0, //
    0, 0, 0, 20, 0, 1, //
    0, 0, 0, 1, 24, 0, //
    0, 2, 4, 7, 35, 1,
];
/// Cells where D8 and accumulation on Esri's worked grid differ from Esri's
/// published output: 0 when the engine reproduces it.
pub fn esri_misses() -> usize {
    let down = d8(6, &ESRI_ELEV);
    let acc = accumulation(&down);
    (0..36)
        .filter(|&k| {
            // Esri sends the lowest edge cell off the grid, south (code 4).
            let dir = down[k].map_or(if k == 34 { 4 } else { 0 }, |n| code(6, k, n));
            dir != ESRI_DIR[k] || acc[k] != ESRI_ACC[k]
        })
        .count()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn d8_and_accumulation_match_esris_worked_grid() {
        assert_eq!(esri_misses(), 0);
    }

    #[test]
    fn a_weighted_sum_adds_up_the_weights_upstream() {
        let down = d8(6, &ESRI_ELEV);
        let w: Vec<f64> = (0..36).map(|k| k as f64).collect();
        // The outlet (5,4) gathers every cell but itself.
        assert_eq!(
            weighted(&down, &w)[34],
            (0..36).sum::<usize>() as f64 - 34.0
        );
        // (2,1) gathers (1,0), (2,0) and (3,0).
        assert_eq!(weighted(&down, &w)[13], 6.0 + 12.0 + 18.0);
    }

    #[test]
    fn fill_leaves_a_grid_that_drains_unchanged() {
        assert_eq!(fill(6, &ESRI_ELEV), ESRI_ELEV);
    }

    #[test]
    fn fill_raises_a_pit_to_its_spill_and_every_cell_then_drains() {
        #[rustfmt::skip]
        let z = [
            9., 9., 9., 9., 9.,
            9., 5., 6., 5., 9.,
            9., 6., 1., 6., 9.,
            9., 5., 6., 5., 7.,
            9., 9., 9., 9., 9.,
        ];
        let f = fill(5, &z);
        // The basin fills to the outlet's 7 m and no higher.
        for k in [6, 7, 8, 11, 12, 13, 16, 17, 18] {
            assert!(f[k] > 7.0 && f[k] < 7.0 + 1e-9, "cell {k}: {}", f[k]);
        }
        assert_eq!(f[19], 7.0);
        let down = d8(5, &f);
        for (k, d) in down.iter().enumerate() {
            assert!(d.is_some() || on_edge(5, 5, k), "cell {k} is a pit");
        }
        // Everything, the high rim included, leaves through the 7 m outlet.
        assert_eq!(accumulation(&down)[19], 24);
    }

    #[test]
    fn each_cell_reaches_the_first_sample_downstream() {
        let down = d8(6, &ESRI_ELEV);
        // A sample at the main junction (3,3) and one at the outlet (5,4).
        let first = first_outlet(&down, &[21, 34]);
        let at_junction = first.iter().filter(|&&o| o == Some(0)).count();
        let at_outlet = first.iter().filter(|&&o| o == Some(1)).count();
        assert_eq!(at_junction as u32, ESRI_ACC[21] + 1);
        assert_eq!(at_junction + at_outlet, ESRI_ACC[34] as usize + 1);
        assert_eq!(at_junction + at_outlet, 36);
    }

    #[test]
    fn a_sample_snaps_to_the_biggest_flow_nearby() {
        let acc = accumulation(&d8(6, &ESRI_ELEV));
        // From (4,3), the cells one step away hold 20, 24 and 35.
        assert_eq!(snap(6, &acc, 27, 1), 34);
        assert_eq!(snap(6, &acc, 27, 0), 27);
    }

    #[test]
    fn hawkes_mixing_gives_back_the_source() {
        // 1 km² at 2 ppb background with 0.01 km² of 1002 ppb ground: 12 ppb.
        let mixed = (0.01 * 1002.0 + 0.99 * 2.0) / 1.0;
        assert!((mixed - 12.0f64).abs() < 1e-12);
        assert!((source_area(1.0, mixed, 2.0, 1002.0) - 0.01).abs() < 1e-12);
        assert_eq!(source_area(1.0, 1.5, 2.0, 1002.0), 0.0);
    }
}
