//! E35 open ground: which model cells lie in a mapped forest reserve or
//! protected area. Built by tools/peninsula/open_ground.py from OpenStreetMap
//! (ODbL); each state's mapped share is checked against DOSM's gazetted area.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::store::parse_csv;

/// Half or more of a cell in a mapped reserve: no exploration without a
/// permit that is rarely given for mining.
pub const NO_GO: f64 = 0.5;

/// The mapped reserve over one cell.
pub struct Mask {
    /// Share of the cell inside a mapped reserve or protected area, 0 to 1.
    pub share: f64,
    /// The name of the area that covers most of the cell; may be empty.
    pub name: String,
}

fn masks() -> &'static HashMap<(usize, usize), Mask> {
    static M: OnceLock<HashMap<(usize, usize), Mask>> = OnceLock::new();
    M.get_or_init(|| {
        let (h, rows) =
            parse_csv(include_str!("../data/open_ground.csv")).expect("open_ground.csv");
        let c = |n: &str| h.iter().position(|x| x == n).expect("column");
        let (i, j, s, n) = (c("i"), c("j"), c("share"), c("name"));
        rows.iter()
            .map(|r| {
                let at = (r[i].parse().expect("i"), r[j].parse().expect("j"));
                let m = Mask {
                    share: r[s].parse().expect("share"),
                    name: r[n].clone(),
                };
                (at, m)
            })
            .collect()
    })
}

/// The mapped reserve over cell (i, j), if any.
pub fn at(i: usize, j: usize) -> Option<&'static Mask> {
    masks().get(&(i, j))
}

/// Half or more of the cell is in a mapped reserve.
pub fn no_go(i: usize, j: usize) -> bool {
    at(i, j).is_some_and(|m| m.share >= NO_GO)
}

/// Mapped and gazetted forest reserve area of a state, km².
pub struct Coverage {
    pub mapped_km2: f64,
    pub gazetted_km2: f64,
    pub year: String,
}

pub fn coverage(state: &str) -> Option<Coverage> {
    static C: OnceLock<Vec<(String, Coverage)>> = OnceLock::new();
    C.get_or_init(|| {
        let (h, rows) = parse_csv(include_str!("../data/open_ground_states.csv"))
            .expect("open_ground_states.csv");
        let c = |n: &str| h.iter().position(|x| x == n).expect("column");
        rows.iter()
            .filter_map(|r| {
                Some((
                    r[c("state")].clone(),
                    Coverage {
                        mapped_km2: r[c("mapped_km2")].parse().ok()?,
                        gazetted_km2: r[c("gazetted_km2")].parse().ok()?,
                        year: r[c("year")].clone(),
                    },
                ))
            })
            .collect()
    })
    .iter()
    .find(|(s, _)| s == state)
    .map(|(_, c)| Coverage {
        mapped_km2: c.mapped_km2,
        gazetted_km2: c.gazetted_km2,
        year: c.year.clone(),
    })
}

/// The area of a model cell at this latitude, km².
pub fn cell_km2(lat: f64) -> f64 {
    let cell = crate::peninsula::CELL;
    cell * 110.57 * cell * 111.32 * lat.to_radians().cos()
}

/// What step 1 says about the ground at cell (i, j) in `state`.
pub fn sentence(i: usize, j: usize, lat: f64, state: Option<&str>) -> String {
    let km2 = cell_km2(lat);
    let open = km2 * (1.0 - at(i, j).map_or(0.0, |m| m.share));
    let rest = at(i, j)
        .filter(|m| !m.name.is_empty())
        .map_or(String::new(), |m| format!(" The rest is in {}.", m.name));
    let mapped = state.and_then(coverage).map_or(
        "No state figure checks how complete the map is here".to_string(),
        |c| {
            format!(
                "OpenStreetMap maps {:.0}% of {}'s gazetted forest reserve area ({:.0} of {:.0} km², DOSM {})",
                (100.0 * c.mapped_km2 / c.gazetted_km2).min(100.0),
                state.unwrap_or_default(),
                c.mapped_km2,
                c.gazetted_km2,
                c.year
            )
        },
    );
    format!(
        "Open ground: {open:.1} of the cell's {km2:.1} km² is outside every mapped forest reserve and protected area.{rest} {mapped}, so confirm with the state Forestry Department. Mining tenements are not checked: there is no public tenement map. Forest map © OpenStreetMap contributors (ODbL)."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{journey, peninsula};

    fn cell(lon: f64, lat: f64) -> (usize, usize) {
        (
            ((lon - peninsula::LON0) / peninsula::CELL) as usize,
            ((peninsula::LAT1 - lat) / peninsula::CELL) as usize,
        )
    }

    #[test]
    fn the_heart_of_taman_negara_is_no_go() {
        // Gunung Tahan, deep inside the national park.
        let (i, j) = cell(102.23, 4.63);
        assert!(no_go(i, j), "{:?}", at(i, j).map(|m| (m.share, &m.name)));
    }

    #[test]
    fn step_one_never_sends_a_company_into_a_mapped_reserve() {
        let t = journey::target();
        assert!(!no_go(t.i, t.j), "gold spot in a reserve");
        let r = journey::ree_target().unwrap();
        let c = &peninsula::model().cells[r.cell];
        assert!(!no_go(c.i, c.j), "rare-earth spot in a reserve");
        let s = &journey::where_to_test().answer;
        assert!(
            s.contains("outside every mapped forest reserve") && s.contains("Forestry Department"),
            "{s}"
        );
        assert!(s.contains("tenements are not checked"), "{s}");
        // ODbL: the forest map must credit its source where it is used.
        assert!(s.contains("© OpenStreetMap contributors"), "{s}");
    }

    #[test]
    fn each_states_mapped_share_is_a_share() {
        let mut n = 0;
        for st in ["Pahang", "Kelantan", "Perak", "Johor", "Negeri Sembilan"] {
            let c = coverage(st).unwrap_or_else(|| panic!("{st}"));
            assert!(c.gazetted_km2 > 0.0 && c.mapped_km2 >= 0.0, "{st}");
            n += 1;
        }
        assert_eq!(n, 5);
    }
}
