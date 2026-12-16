//! E31 watch: places that may be new, unlicensed mining, for someone to visit.
//!
//! - **Method:** a cell that was closed vegetation in its first clear year and
//!   is now bare or under water is a change. Touching cells make one alert. An
//!   alert with new turbid water is mine-like and ranks first.
//! - **Reference:** on a synthetic scene the planted pit and pond rank first,
//!   and regrown replanting and an old river raise nothing.
//! - **Radar:** Sentinel-1 agrees with an alert when its echo fell by half or
//!   more over 5% of one of the alert's cells. The 5% comes from 2018, where
//!   the worst forest cell read 1.6%. It was not tuned on the clearings, but
//!   their results were in view when it was chosen. New sites must confirm it.
//! - **Limits:** a screening rule, not a detector. It does not reproduce Earth
//!   Genome's holdout scores, and no Malaysian accuracy figure exists until
//!   field-verified labels do: radar is scored against the pictures, not the
//!   ground. No licence boundaries. Under about 0.9 ha in one cell is missed. An alert is a place to check, never an
//!   accusation.

use std::collections::{BTreeMap, BTreeSet};

use crate::imagery::{Cell, RadarCell, CELL_HA, MIN_CLEAR};

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E31 watch";

/// Closed vegetation: NDVI from this, with next to no bare ground or water.
pub const FOREST_NDVI: f64 = 0.7;
const FOREST_MAX_OPEN: f64 = 0.05;
/// A changed cell is at least this share bare or water.
pub const CHANGED: f64 = 0.15;
/// New turbid water from this area makes an alert mine-like, ha.
pub const POND_HA: f64 = 0.2;
/// Radar sees a change from this share of a cell.
pub const RADAR_DROP: f64 = 0.05;

/// One alert.
#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    /// Site key.
    pub site: String,
    /// Its cells as (column, row).
    pub cells: Vec<(u32, u32)>,
    /// Ground now bare or water, ha.
    pub open_ha: f64,
    /// Of that, turbid water, ha.
    pub turbid_ha: f64,
    /// First year of the change that still holds.
    pub since: i32,
}

impl Alert {
    /// New turbid water: the mark of washing or ponding ore.
    pub fn mine_like(&self) -> bool {
        self.turbid_ha >= POND_HA
    }
}

/// Closed vegetation with next to no bare ground or water.
fn forest(c: &Cell) -> bool {
    c.ndvi >= FOREST_NDVI && c.bare <= FOREST_MAX_OPEN && c.water <= FOREST_MAX_OPEN
}

/// Does radar also see a change in one of the alert's cells?
pub fn radar_agrees(a: &Alert, radar: &[RadarCell]) -> bool {
    radar
        .iter()
        .any(|r| r.now >= RADAR_DROP && r.site == a.site && a.cells.contains(&(r.col, r.row)))
}

/// How the radar rule does against the pictures, in cells.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RadarCheck {
    /// Forest in 2018.
    pub forest: usize,
    /// Of those, flagged within 2018, when little changed: false alarms.
    pub false_then: usize,
    /// Forest in 2018 that the pictures show open in the latest year.
    pub known: usize,
    /// Of those, the radar finds.
    pub found: usize,
    /// Forest in 2018 that the pictures raise no alert on.
    pub other: usize,
    /// Of those, flagged by radar.
    pub extra: usize,
}

/// Scores the radar rule on every cell that was forest in 2018.
pub fn radar_check(cells: &[Cell], radar: &[RadarCell]) -> RadarCheck {
    let last = cells.iter().map(|c| c.year).max();
    let mut first = BTreeMap::new();
    let mut now = BTreeMap::new();
    for c in cells.iter().filter(|c| c.clear >= MIN_CLEAR) {
        let at = (c.site.as_str(), c.col, c.row);
        if c.year == 2018 {
            first.insert(at, c);
        } else if Some(c.year) == last {
            now.insert(at, c);
        }
    }
    let mut out = RadarCheck::default();
    for r in radar {
        let at = (r.site.as_str(), r.col, r.row);
        if !first.get(&at).is_some_and(|c| forest(c)) {
            continue;
        }
        out.forest += 1;
        out.false_then += usize::from(r.then >= RADAR_DROP);
        let flagged = usize::from(r.now >= RADAR_DROP);
        match now.get(&at) {
            Some(c) if c.bare + c.water >= CHANGED => {
                out.known += 1;
                out.found += flagged;
            }
            Some(_) => {
                out.other += 1;
                out.extra += flagged;
            }
            None => {}
        }
    }
    out
}

/// A site's alerts, the first to visit first.
pub fn alerts(cells: &[Cell], site: &str) -> Vec<Alert> {
    let last = cells
        .iter()
        .filter(|c| c.site == site)
        .map(|c| c.year)
        .max();
    let mut years: BTreeMap<(u32, u32), Vec<&Cell>> = BTreeMap::new();
    for c in cells
        .iter()
        .filter(|c| c.site == site && c.clear >= MIN_CLEAR)
    {
        years.entry((c.col, c.row)).or_default().push(c);
    }
    let open = |c: &Cell| c.bare + c.water >= CHANGED;
    // Changed cells: (cell now, first year of the change that still holds).
    let mut changed: BTreeMap<(u32, u32), (&Cell, i32)> = BTreeMap::new();
    for (at, mut ys) in years {
        ys.sort_by_key(|c| c.year);
        let (first, now) = (ys[0], ys[ys.len() - 1]);
        if forest(first) && Some(now.year) == last && open(now) {
            let since = ys.iter().rev().take_while(|c| open(c)).last();
            changed.insert(at, (now, since.map_or(now.year, |c| c.year)));
        }
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for &start in changed.keys() {
        let mut queue = vec![start];
        let mut group = Vec::new();
        while let Some((col, row)) = queue.pop() {
            if !changed.contains_key(&(col, row)) || !seen.insert((col, row)) {
                continue;
            }
            group.push((col, row));
            queue.extend([
                (col + 1, row),
                (col, row + 1),
                (col.wrapping_sub(1), row),
                (col, row.wrapping_sub(1)),
            ]);
        }
        if group.is_empty() {
            continue;
        }
        group.sort_unstable();
        let sum =
            |f: fn(&Cell) -> f64| -> f64 { group.iter().map(|k| f(changed[k].0) * CELL_HA).sum() };
        out.push(Alert {
            site: site.into(),
            open_ha: sum(|c| c.bare + c.water),
            turbid_ha: sum(|c| c.turbid),
            since: group.iter().map(|k| changed[k].1).min().unwrap_or(0),
            cells: group,
        });
    }
    out.sort_by(|a, b| {
        (b.mine_like(), b.turbid_ha, b.open_ha)
            .partial_cmp(&(a.mine_like(), a.turbid_ha, a.open_ha))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// A synthetic scene for the reference check: a pit with a turbid pond at
/// columns 2–3, a larger dry clearing at 6–8, replanting that has regrown at
/// 12 and a river that was always there at 16.
pub fn planted() -> Vec<Cell> {
    let mut out = Vec::new();
    for year in 2018..=2021 {
        for col in 0..20 {
            let (ndvi, bare, water, turbid) = match col {
                2 | 3 if year >= 2020 => (0.2, 0.5, 0.2, 0.2),
                6..=8 if year >= 2019 => (0.3, 0.8, 0.0, 0.0),
                12 if year == 2019 => (0.3, 0.9, 0.0, 0.0),
                16 => (0.3, 0.0, 0.5, 0.5),
                _ => (0.85, 0.0, 0.0, 0.0),
            };
            out.push(Cell {
                site: "planted".into(),
                year,
                col,
                row: 0,
                clear: 1.0,
                ndvi,
                bare,
                water,
                turbid,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pit_ranks_first_and_look_alikes_raise_nothing() {
        let a = alerts(&planted(), "planted");
        assert_eq!(a.len(), 2, "{a:#?}");
        assert_eq!(a[0].cells, [(2, 0), (3, 0)]);
        assert!(a[0].mine_like() && !a[1].mine_like());
        assert_eq!(a[1].cells.len(), 3);
        assert!(a[1].open_ha > a[0].open_ha);
        assert_eq!((a[0].since, a[1].since), (2020, 2019));
        assert!((a[0].turbid_ha - 0.4 * CELL_HA).abs() < 1e-9);
    }

    /// One cell: forest in 2018, then `now` in 2019.
    fn one(first: (f64, f64, f64), now: (f64, f64, f64), clear: f64) -> Vec<Alert> {
        let cell = |year, (ndvi, bare, water): (f64, f64, f64), turbid, clear| Cell {
            site: "s".into(),
            year,
            col: 0,
            row: 0,
            clear,
            ndvi,
            bare,
            water,
            turbid,
        };
        alerts(
            &[cell(2018, first, 0.0, 1.0), cell(2019, now, now.2, clear)],
            "s",
        )
    }

    #[test]
    fn thresholds_hold_at_their_edges() {
        const FOREST: (f64, f64, f64) = (0.7, 0.05, 0.05);
        assert_eq!(one(FOREST, (0.5, 0.15, 0.0), 1.0).len(), 1);
        assert!(one(FOREST, (0.5, 0.14, 0.0), 1.0).is_empty());
        // Ground that was never forest is not news.
        for first in [(0.69, 0.0, 0.0), (0.8, 0.06, 0.0), (0.8, 0.0, 0.06)] {
            assert!(one(first, (0.2, 0.9, 0.0), 1.0).is_empty(), "{first:?}");
        }
        // Cloud now: nothing can be said.
        assert!(one(FOREST, (0.2, 0.9, 0.0), 0.5).is_empty());
        // 0.2 ha of turbid water is 3.5% of a cell.
        assert!(one(FOREST, (0.2, 0.2, 0.035), 1.0)[0].mine_like());
        assert!(!one(FOREST, (0.2, 0.2, 0.034), 1.0)[0].mine_like());
    }

    #[test]
    fn a_cell_not_seen_in_the_latest_year_raises_nothing() {
        let mut cells = planted();
        for c in &mut cells {
            if c.year == 2021 && c.col == 2 {
                c.clear = 0.0;
            }
        }
        let a = alerts(&cells, "planted");
        assert!(a.iter().all(|a| !a.cells.contains(&(2, 0))), "{a:#?}");
    }

    #[test]
    fn only_touching_cells_join() {
        let mut cells = Vec::new();
        for (col, row) in [(0, 0), (0, 1), (1, 2)] {
            for (year, bare) in [(2018, 0.0), (2019, 0.9)] {
                cells.push(Cell {
                    site: "s".into(),
                    year,
                    col,
                    row,
                    clear: 1.0,
                    ndvi: 0.85 - bare / 2.0,
                    bare,
                    water: 0.0,
                    turbid: 0.0,
                });
            }
        }
        let sizes: Vec<usize> = alerts(&cells, "s").iter().map(|a| a.cells.len()).collect();
        assert_eq!(sizes, [2, 1]);
    }

    /// Sentinel-1 against the Sentinel-2 alerts, on the committed windows.
    #[test]
    fn radar_raises_no_false_alarm_in_2018_and_finds_most_clearings() {
        let c = radar_check(&crate::imagery::cells(), &crate::imagery::radar());
        assert_eq!((c.false_then, c.forest), (0, 1925), "{c:?}");
        assert_eq!((c.found, c.known), (17, 24), "{c:?}");
        // Forest that the pictures still show as forest is rarely flagged.
        assert!(c.other > 1800 && c.extra * 100 < c.other, "{c:?}");
    }

    #[test]
    fn radar_agrees_from_5_percent_of_a_cell_of_the_same_place() {
        let a = &alerts(&planted(), "planted")[0];
        let cell = |site: &str, col, now| RadarCell {
            site: site.into(),
            col,
            row: 0,
            then: 0.0,
            now,
        };
        assert!(radar_agrees(a, &[cell("planted", 3, 0.05)]));
        assert!(!radar_agrees(a, &[cell("planted", 3, 0.049)]));
        assert!(!radar_agrees(a, &[cell("planted", 4, 0.9)]), "next door");
        assert!(!radar_agrees(a, &[cell("other", 3, 0.9)]), "another site");
    }
}
