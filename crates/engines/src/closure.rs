//! E30 closure monitoring: is the land coming back?
//!
//! - **From imagery:** a cell is disturbed once half of it is bare, and green
//!   again when its NDVI reaches 0.6 with at most a tenth bare. The progressive
//!   rehabilitation ratio is green disturbed land over all disturbed land.
//! - **From closure domains:** the same ratio from their statuses, and a bond
//!   release test that needs greenness, field plots and water together.
//! - **Reference:** yearly Sentinel-2 NDVI of each window within ±0.10 of NASA
//!   MODIS MOD13Q1.
//! - **Limits:** NDVI saturates in the tropics and cannot tell oil palm from
//!   forest, so no bond is released on it alone. Towns and roads in a window
//!   count as disturbed. No LiDAR canopy height yet.

use std::collections::BTreeSet;

use crate::imagery::{Cell, CELL_HA, MIN_CLEAR};

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E30 closure monitoring";

/// A cell this bare or barer is disturbed.
pub const DISTURBED_BARE: f64 = 0.5;
/// A disturbed cell is green again from this NDVI…
pub const GREEN_NDVI: f64 = 0.6;
/// …with at most this share bare.
pub const GREEN_BARE: f64 = 0.1;
/// Greenness and species richness needed, as a share of the reference forest.
pub const OF_REFERENCE: f64 = 0.8;

/// The columns of a `closure_domains` table.
pub const COLUMNS: [&str; 10] = [
    "domain",
    "area_ha",
    "status",
    "bond_rm",
    "ndvi",
    "reference_ndvi",
    "species",
    "reference_species",
    "water",
    "water_trigger",
];

/// Statuses in order; all but the first count as under rehabilitation.
pub const STATUSES: [&str; 4] = ["active", "rehabilitating", "monitoring", "accepted"];

const DEMO: &str = include_str!("../fixtures/ops/domains_demo.csv");

/// One year of a window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Year {
    /// Year.
    pub year: i32,
    /// All bare ground seen clear in the window, ha.
    pub bare_ha: f64,
    /// Land disturbed in this or an earlier year and seen clear now, ha.
    pub disturbed_ha: f64,
    /// Of that, green again, ha.
    pub green_ha: f64,
}

impl Year {
    /// The progressive rehabilitation ratio; `None` with nothing disturbed.
    pub fn ratio(&self) -> Option<f64> {
        (self.disturbed_ha > 0.0).then(|| self.green_ha / self.disturbed_ha)
    }
}

/// One closure domain.
#[derive(Debug, Clone, PartialEq)]
pub struct Domain {
    /// Name.
    pub name: String,
    /// Area, ha.
    pub area_ha: f64,
    /// Index into [`STATUSES`].
    pub status: usize,
    /// Assurance held, RM.
    pub bond_rm: f64,
    /// NDVI now and in the reference forest.
    pub ndvi: Option<(f64, f64)>,
    /// Species in field plots, here and in the reference forest.
    pub species: Option<(f64, f64)>,
    /// Latest water reading and its trigger level.
    pub water: Option<(f64, f64)>,
}

/// The yearly rehabilitation of one site's window.
pub fn series(cells: &[Cell], site: &str) -> Vec<Year> {
    let mut mine: Vec<&Cell> = cells.iter().filter(|c| c.site == site).collect();
    mine.sort_by_key(|c| c.year);
    let mut disturbed = BTreeSet::new();
    let mut out: Vec<Year> = Vec::new();
    for c in mine {
        if out.last().map(|y| y.year) != Some(c.year) {
            out.push(Year {
                year: c.year,
                bare_ha: 0.0,
                disturbed_ha: 0.0,
                green_ha: 0.0,
            });
        }
        if c.clear < MIN_CLEAR {
            continue;
        }
        out.last_mut().expect("pushed above").bare_ha += c.bare * CELL_HA;
        if c.bare >= DISTURBED_BARE {
            disturbed.insert((c.col, c.row));
        }
        if disturbed.contains(&(c.col, c.row)) {
            let y = out.last_mut().expect("pushed above");
            y.disturbed_ha += CELL_HA;
            if c.ndvi >= GREEN_NDVI && c.bare <= GREEN_BARE {
                y.green_ha += CELL_HA;
            }
        }
    }
    out
}

/// What stands between a domain and a bond release; empty if nothing.
pub fn blockers(d: &Domain) -> Vec<String> {
    let mut out = Vec::new();
    if d.status < 2 {
        out.push(format!("still {}, not in monitoring", STATUSES[d.status]));
    }
    let share = |value: Option<(f64, f64)>, what: &str| match value {
        Some((v, r)) if v >= OF_REFERENCE * r => None,
        Some((v, r)) => Some(format!("{what} {v} against {r} in the reference forest")),
        None => Some(format!("no {what} reading")),
    };
    out.extend(share(d.ndvi, "greenness (NDVI)"));
    out.extend(share(d.species, "field plots (species)"));
    match d.water {
        Some((v, t)) if v <= t => {}
        Some((v, t)) => out.push(format!("water at {v}, over its trigger of {t}")),
        None => out.push("no water reading".into()),
    }
    out
}

/// Land under rehabilitation or beyond, over all disturbed land.
pub fn domain_ratio(domains: &[Domain]) -> Option<f64> {
    let ha = |from: usize| -> f64 {
        domains
            .iter()
            .filter(|d| d.status >= from)
            .map(|d| d.area_ha)
            .sum()
    };
    (ha(0) > 0.0).then(|| ha(1) / ha(0))
}

/// Read a table's rows. `Err` names the first cell that cannot be read.
pub fn parse(columns: &[String], rows: &[Vec<String>]) -> Result<Vec<Domain>, String> {
    let at = crate::table::columns(columns, &COLUMNS)?;
    rows.iter()
        .enumerate()
        .map(|(n, r)| {
            let c = |i: usize| r.get(at[i]).map_or("", |s| s.trim());
            let bad = |i: usize| format!("row {}: {} cannot be read", n + 1, COLUMNS[i]);
            let opt = |i: usize| -> Result<Option<f64>, String> {
                if c(i).is_empty() {
                    return Ok(None);
                }
                c(i).parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .map(Some)
                    .ok_or_else(|| bad(i))
            };
            Ok(Domain {
                name: c(0).into(),
                area_ha: opt(1)?.ok_or_else(|| bad(1))?,
                status: STATUSES
                    .iter()
                    .position(|s| s.eq_ignore_ascii_case(c(2)))
                    .ok_or_else(|| bad(2))?,
                bond_rm: opt(3)?.ok_or_else(|| bad(3))?,
                ndvi: opt(4)?.zip(opt(5)?),
                species: opt(6)?.zip(opt(7)?),
                water: opt(8)?.zip(opt(9)?),
            })
        })
        .collect()
}

/// The synthetic closure domains.
pub fn demo() -> Vec<Domain> {
    let (columns, rows) = crate::table::split(DEMO);
    parse(&columns, &rows).expect("the demo domains parse")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(year: i32, col: u32, ndvi: f64, bare: f64) -> Cell {
        Cell {
            site: "s".into(),
            year,
            col,
            row: 0,
            clear: 1.0,
            ndvi,
            bare,
            water: 0.0,
            turbid: 0.0,
        }
    }

    #[test]
    fn disturbed_land_that_greens_up_raises_the_ratio() {
        let cells = [
            cell(2018, 0, 0.2, 0.9),
            cell(2018, 1, 0.2, 0.5),
            cell(2018, 2, 0.8, 0.0), // never disturbed
            cell(2019, 0, 0.7, 0.05),
            cell(2019, 1, 0.2, 0.8),
            cell(2019, 2, 0.8, 0.0),
        ];
        let s = series(&cells, "s");
        assert_eq!((s[0].disturbed_ha, s[0].green_ha), (2.0 * CELL_HA, 0.0));
        assert_eq!(s[1].ratio(), Some(0.5));
        assert!((s[0].bare_ha - 1.4 * CELL_HA).abs() < 1e-9);
        assert!(series(&cells, "other").is_empty());
    }

    #[test]
    fn green_needs_both_ndvi_and_little_bare_ground() {
        let at = |ndvi, bare| {
            series(&[cell(2018, 0, 0.2, 0.9), cell(2019, 0, ndvi, bare)], "s")[1].green_ha
        };
        assert_eq!(at(0.6, 0.1), CELL_HA);
        assert_eq!(at(0.59, 0.0), 0.0);
        assert_eq!(at(0.8, 0.11), 0.0);
    }

    #[test]
    fn a_cloudy_cell_says_nothing() {
        let mut cloudy = cell(2019, 0, 0.9, 0.0);
        cloudy.clear = 0.5;
        let s = series(&[cell(2018, 0, 0.2, 0.9), cloudy], "s");
        assert_eq!((s[1].disturbed_ha, s[1].ratio()), (0.0, None));
        let mut first = cell(2018, 0, 0.1, 1.0);
        first.clear = 0.5;
        assert_eq!(series(&[first], "s")[0].disturbed_ha, 0.0);
    }

    fn ready() -> Domain {
        Domain {
            name: "d".into(),
            area_ha: 10.0,
            status: 2,
            bond_rm: 1.0,
            ndvi: Some((0.8, 0.85)),
            species: Some((40.0, 45.0)),
            water: Some((5.0, 10.0)),
        }
    }

    #[test]
    fn no_bond_is_released_on_greenness_alone() {
        assert!(blockers(&ready()).is_empty());
        let mut d = ready();
        d.species = None;
        d.water = None;
        let b = blockers(&d).join("; ");
        assert!(b.contains("field plots") && b.contains("water"), "{b}");
    }

    #[test]
    fn each_release_condition_blocks_on_its_own() {
        let one = |change: fn(&mut Domain), word: &str| {
            let mut d = ready();
            change(&mut d);
            let b = blockers(&d);
            assert!(b.len() == 1 && b[0].contains(word), "{word}: {b:?}");
        };
        one(|d| d.status = 1, "monitoring");
        one(|d| d.ndvi = Some((0.6, 0.85)), "greenness");
        one(|d| d.ndvi = None, "greenness");
        one(|d| d.species = Some((30.0, 45.0)), "species");
        one(|d| d.water = Some((10.1, 10.0)), "water");
    }

    #[test]
    fn the_domain_ratio_counts_everything_past_active() {
        let mut a = ready();
        a.status = 0;
        a.area_ha = 30.0;
        let mut b = ready();
        b.status = 1;
        assert_eq!(domain_ratio(&[a, b, ready()]), Some(0.4));
        assert_eq!(domain_ratio(&[]), None);
        assert!(!demo().is_empty());
    }
}
