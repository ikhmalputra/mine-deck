//! The public imagery fixture E30 and E31 read: Sentinel-2 L2A in 240 m cells
//! over four Pahang windows, one composite a year, with NASA MODIS NDVI over
//! the same windows as the cross-check. `tools/imagery/fetch.py` builds it.
//! Contains modified Copernicus Sentinel data (2018–2026).

const CELLS: &str = include_str!("../fixtures/imagery/cells.csv");
const WINDOWS: &str = include_str!("../fixtures/imagery/windows.csv");
// Sentinel-1 over the same cells, built by `tools/imagery/radar.py`.
const RADAR: &str = include_str!("../fixtures/imagery/radar.csv");
const RADAR_PASSES: &str = include_str!("../fixtures/imagery/radar_passes.csv");

/// Cells along one side of a window.
pub const SIDE: u32 = 25;
/// Metres along one side of a cell.
pub const CELL_M: f64 = 240.0;
/// Hectares in a cell.
pub const CELL_HA: f64 = CELL_M * CELL_M / 10_000.0;
/// A cell with less than this share of clear pixels says nothing that year.
pub const MIN_CLEAR: f64 = 0.8;

/// One cell in one year.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Site key.
    pub site: String,
    /// Year.
    pub year: i32,
    /// Column from the west edge.
    pub col: u32,
    /// Row from the north edge.
    pub row: u32,
    /// Share of pixels seen clear of cloud.
    pub clear: f64,
    /// Mean NDVI of the clear pixels.
    pub ndvi: f64,
    /// Share that is bare ground.
    pub bare: f64,
    /// Share that is open water.
    pub water: f64,
    /// Share that is turbid (sediment-laden) water.
    pub turbid: f64,
}

/// One window in one year, with the independent MODIS reading.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    /// Site key.
    pub site: String,
    /// Year.
    pub year: i32,
    /// Centre latitude.
    pub lat: f64,
    /// Centre longitude.
    pub lon: f64,
    /// Median Sentinel-2 NDVI.
    pub s2_ndvi: f64,
    /// Median MODIS MOD13Q1 NDVI.
    pub modis_ndvi: f64,
    /// The Sentinel-2 scenes used, space-separated.
    pub scenes: String,
}

/// One cell seen by radar: the share of it whose echo fell by half or more.
#[derive(Debug, Clone, PartialEq)]
pub struct RadarCell {
    /// Site key.
    pub site: String,
    /// Column from the west edge.
    pub col: u32,
    /// Row from the north edge.
    pub row: u32,
    /// April to June 2018 against the passes before it: little changed, so
    /// this is the false-alarm reading.
    pub then: f64,
    /// June 2026 against January to June 2018.
    pub now: f64,
}

/// Every radar cell of the fixture.
pub fn radar() -> Vec<RadarCell> {
    crate::table::split(RADAR)
        .1
        .iter()
        .map(|c| {
            let n = |i: usize| c[i].parse::<f64>().expect("a number in radar.csv");
            RadarCell {
                site: c[0].clone(),
                col: n(1) as u32,
                row: n(2) as u32,
                then: n(3),
                now: n(4),
            }
        })
        .collect()
}

/// The dates of the radar passes behind `now` at a site: before, after.
pub fn radar_passes(site: &str) -> Option<(String, String)> {
    crate::table::split(RADAR_PASSES)
        .1
        .iter()
        .find(|r| r[0] == site && r[1] == "now")
        .map(|r| (r[2].clone(), r[3].clone()))
}

/// Latitude and longitude of a cell's centre, to within the window's own tilt
/// on the map grid.
pub fn position(w: &Window, col: u32, row: u32) -> (f64, f64) {
    let off = |i: u32| (f64::from(i) + 0.5 - f64::from(SIDE) / 2.0) * CELL_M;
    (
        w.lat - off(row) / 110_574.0,
        w.lon + off(col) / (111_320.0 * w.lat.to_radians().cos()),
    )
}

/// Every cell of the fixture.
pub fn cells() -> Vec<Cell> {
    crate::table::split(CELLS)
        .1
        .iter()
        .map(|c| {
            // A blank is a cell never seen clear: its `clear` is zero.
            let n = |i: usize| c[i].parse::<f64>().unwrap_or(0.0);
            Cell {
                site: c[0].clone(),
                year: n(1) as i32,
                col: n(2) as u32,
                row: n(3) as u32,
                clear: n(4),
                ndvi: n(5),
                bare: n(6),
                water: n(7),
                turbid: n(8),
            }
        })
        .collect()
}

/// Every window-year of the fixture.
pub fn windows() -> Vec<Window> {
    crate::table::split(WINDOWS)
        .1
        .iter()
        .map(|c| {
            let n = |i: usize| c[i].parse::<f64>().unwrap_or(f64::NAN);
            Window {
                site: c[0].clone(),
                year: n(1) as i32,
                lat: n(2),
                lon: n(3),
                s2_ndvi: n(4),
                modis_ndvi: n(6),
                scenes: c[8].clone(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_run_south_and_columns_run_east_from_the_centre() {
        let w = Window {
            site: String::new(),
            year: 0,
            lat: 4.0,
            lon: 102.0,
            s2_ndvi: 0.0,
            modis_ndvi: 0.0,
            scenes: String::new(),
        };
        assert_eq!(position(&w, 12, 12), (4.0, 102.0));
        let (lat, lon) = position(&w, 24, 0);
        assert!(lat > 4.0 && lon > 102.0);
        assert!(((lat - 4.0) * 110_574.0 - 2880.0).abs() < 1e-6);
    }
}
