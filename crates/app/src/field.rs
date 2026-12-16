//! Step 1's field plan: a sample grid over the target cell, as a CSV that
//! imports straight back into step 2 and a GPX file for a handheld GPS.

use std::collections::HashMap;
use std::fmt::Write;

use crate::project::Project;
use crate::{demo, discovery, journey, peninsula, ree_page};

/// Metres in a degree of latitude, and of longitude at the equator.
pub const M_LAT: f64 = 110_570.0;
const M_LON: f64 = 111_320.0;

/// One place to sample: `x`, `y` are metres east and north of the cell's
/// south-west corner, the frame the deck's tables use.
pub struct Station {
    pub id: String,
    pub line: usize,
    pub x: f64,
    pub y: f64,
    pub lat: f64,
    pub lon: f64,
}

pub struct Plan {
    /// The table the filled file loads into.
    pub table: &'static str,
    id_col: &'static str,
    /// Empty columns the lab fills.
    results: Vec<String>,
    pub stations: Vec<Station>,
    /// Waypoints for the GPS only, such as a drill collar.
    pub marks: Vec<Station>,
}

/// Lines `line_m` apart running east–west (across the belt's north–south
/// trend), with a station every `station_m` along each, over a square `side`
/// degrees wide.
fn grid(
    (lon, lat): (f64, f64),
    side: f64,
    line_m: f64,
    station_m: f64,
    prefix: &str,
) -> Vec<Station> {
    let h = side / 2.0;
    let (lon0, lat0) = (lon - h, lat - h);
    let m_lon = M_LON * lat.to_radians().cos();
    let (w, n) = (side * m_lon, side * M_LAT);
    let mut out = Vec::new();
    let mut y = line_m / 2.0;
    let mut line = 1;
    while y < n {
        let mut x = station_m / 2.0;
        while x < w {
            out.push(Station {
                id: format!("{prefix}{:04}", out.len() + 1),
                line,
                x,
                y,
                lat: lat0 + y / M_LAT,
                lon: lon0 + x / m_lon,
            });
            x += station_m;
        }
        y += line_m;
        line += 1;
    }
    out
}

/// A soil grid: lines 200 m apart, a station every 50 m.
fn soil(at: (f64, f64), side: f64, prefix: &str) -> Plan {
    Plan {
        table: "soil",
        id_col: "sample_id",
        results: vec!["au_ppb".into(), "as_ppm".into()],
        stations: grid(at, side, 200.0, 50.0, prefix),
        marks: Vec::new(),
    }
}

/// The soil grid over step 1's gold target, one model cell.
pub fn gold() -> Plan {
    let t = journey::target();
    soil((t.lon, t.lat), peninsula::CELL, "SS")
}

/// The soil grid over the Nagos ridge: 1.5 km wide, to stay off the sea.
fn nagos() -> Plan {
    soil(journey::NAGOS, 1500.0 / M_LAT, "NG")
}

/// An auger grid over step 1's rare-earth target, holes 200 m apart.
pub fn ree() -> Option<Plan> {
    let t = journey::ree_target()?;
    let mut results: Vec<String> = vec!["from".into(), "to".into()];
    results.extend(demo::ree_columns());
    results.extend(["leach_pct".into(), "th_ppm".into()]);
    Some(Plan {
        table: ree_page::TABLE,
        id_col: "hole_id",
        results,
        stations: grid((t.lon, t.lat), peninsula::CELL, 200.0, 200.0, "AG"),
        marks: Vec::new(),
    })
}

/// Where the user's soil sits on the map, from its own lat, lon, x and y:
/// the origin's latitude and longitude, and metres in a degree of longitude.
/// None unless the four agree to 5 m everywhere, as the field plan's do.
pub fn origin(p: &Project) -> Option<(f64, f64, f64)> {
    let t = p.table("soil")?;
    let k = ["lat", "lon", "x", "y"].map(|c| t.col(c));
    let pts: Vec<[f64; 4]> = t
        .rows
        .iter()
        .filter_map(|r| {
            let mut v = [0.0; 4];
            for (v, c) in v.iter_mut().zip(&k) {
                *v = r[(*c)?].trim().parse().ok()?;
            }
            Some(v)
        })
        .collect();
    if pts.is_empty() {
        return None;
    }
    let n = pts.len() as f64;
    let m_lon = M_LON
        * (pts.iter().map(|v| v[0]).sum::<f64>() / n)
            .to_radians()
            .cos();
    let lat0 = pts.iter().map(|v| v[0] - v[3] / M_LAT).sum::<f64>() / n;
    let lon0 = pts.iter().map(|v| v[1] - v[2] / m_lon).sum::<f64>() / n;
    let worst = pts
        .iter()
        .map(|v| {
            ((v[0] - lat0) * M_LAT - v[3])
                .abs()
                .max(((v[1] - lon0) * m_lon - v[2]).abs())
        })
        .fold(0.0, f64::max);
    (worst < 5.0).then_some((lat0, lon0, m_lon))
}

/// Step 3's next field work on the user's own soil: infill samples where the
/// target call is least sure, and the first hole on the strongest target.
pub fn next(p: &Project) -> Option<Plan> {
    let (lat0, lon0, m_lon) = origin(p)?;
    let r = discovery::run(p, &discovery::Settings::from(&HashMap::new()))?;
    let at = |id: String, x: f64, y: f64| Station {
        id,
        line: 0,
        x,
        y,
        lat: lat0 + y / M_LAT,
        lon: lon0 + x / m_lon,
    };
    // Numbered after the highest earlier infill ID, so a second round's IDs
    // stay unique even after a row is deleted.
    let done = p.table("soil").map_or(0, |t| {
        t.col("sample_id").map_or(0, |k| {
            t.rows
                .iter()
                .filter_map(|r| r[k].strip_prefix("IN")?.parse::<usize>().ok())
                .max()
                .unwrap_or(0)
        })
    });
    Some(Plan {
        table: "soil",
        id_col: "sample_id",
        results: vec!["au_ppb".into(), "as_ppm".into()],
        stations: r
            .next
            .iter()
            .enumerate()
            .map(|(i, n)| at(format!("IN{:04}", done + i + 1), n.x, n.y))
            .collect(),
        marks: discovery::strongest(&r.targets)
            .map(|t| at("DH0001".into(), t.x, t.y))
            .into_iter()
            .collect(),
    })
}

impl Plan {
    /// The deck's import columns, with the results left empty for the lab.
    pub fn csv(&self) -> String {
        let mut o = format!("{},line,lat,lon,x,y", self.id_col);
        for r in &self.results {
            let _ = write!(o, ",{r}");
        }
        o.push('\n');
        let blank = ",".repeat(self.results.len());
        for s in &self.stations {
            let _ = writeln!(
                o,
                "{},{},{:.6},{:.6},{:.0},{:.0}{blank}",
                s.id, s.line, s.lat, s.lon, s.x, s.y
            );
        }
        o
    }

    /// Waypoints for a handheld GPS (GPX 1.1, WGS84).
    pub fn gpx(&self) -> String {
        let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"mine-deck\" xmlns=\"http://www.topografix.com/GPX/1/1\">\n");
        for s in self.stations.iter().chain(&self.marks) {
            let _ = writeln!(
                o,
                "<wpt lat=\"{:.6}\" lon=\"{:.6}\"><name>{}</name></wpt>",
                s.lat, s.lon, s.id
            );
        }
        o.push_str("</gpx>\n");
        o
    }
}

/// The download for `c` (gold or ree) as `kind` (csv or gpx): file name,
/// content type and body. None when there is no target or the kind is unknown.
pub fn file(p: &Project, c: &str, kind: &str) -> Option<(String, &'static str, String)> {
    let plan = match c {
        "ree" => ree()?,
        "next" => next(p)?,
        "nagos" => nagos(),
        _ => gold(),
    };
    // Named after the table it loads back into.
    let what = match c {
        "next" => "next-plan",
        "nagos" => "nagos-plan",
        _ => "field-plan",
    };
    let name = format!("{what}-{}.{kind}", plan.table);
    match kind {
        "csv" => Some((name, "text/csv; charset=utf-8", plan.csv())),
        "gpx" => Some((name, "application/gpx+xml", plan.gpx())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;
    use crate::{data, discovery, journey, peninsula, ree_page};
    use std::collections::{HashMap, HashSet};

    #[test]
    fn the_gold_grid_covers_the_target_cell_on_200_by_50_m() {
        let p = gold();
        let t = journey::target();
        let h = peninsula::CELL / 2.0;
        // A 2.8 km cell: 14 lines 200 m apart, 55 or 56 stations 50 m apart on each.
        let lines: HashSet<usize> = p.stations.iter().map(|s| s.line).collect();
        assert_eq!(lines.len(), 14);
        assert!(
            (14 * 55..=14 * 56).contains(&p.stations.len()),
            "{}",
            p.stations.len()
        );
        let ids: HashSet<&str> = p.stations.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids.len(), p.stations.len(), "sample IDs repeat");
        for s in &p.stations {
            assert!(
                (s.lon - t.lon).abs() < h && (s.lat - t.lat).abs() < h,
                "{} is outside the cell",
                s.id
            );
        }
        // Neighbours on a line are 50 m apart, and lines 200 m apart.
        let (a, b) = (&p.stations[0], &p.stations[1]);
        assert_eq!(a.line, b.line);
        assert!(((b.x - a.x) - 50.0).abs() < 1e-9 && a.y == b.y);
        let next = p.stations.iter().find(|s| s.line == a.line + 1).unwrap();
        assert!(((next.y - a.y) - 200.0).abs() < 1e-9);
        // The local metres and the coordinates agree (about 111 km a degree).
        let east_m = (b.lon - a.lon) * 111_320.0 * a.lat.to_radians().cos();
        assert!((east_m - 50.0).abs() < 0.01, "{east_m}");
    }

    /// Nagos stands on the coast: a whole 2.8 km cell would put samples in the sea.
    #[test]
    fn the_nagos_grid_stays_within_750_m_of_the_gold_sample() {
        let (name, _, csv) = file(&Project::demo(), "nagos", "csv").unwrap();
        assert_eq!(name, "nagos-plan-soil.csv");
        let rows: Vec<Vec<&str>> = csv
            .lines()
            .skip(1)
            .map(|l| l.split(',').collect())
            .collect();
        assert_eq!(rows.len(), 7 * 30, "7 lines of 30 stations");
        for r in &rows {
            // Its own IDs, so they never meet the first spot's in one table.
            assert!(r[0].starts_with("NG"), "{}", r[0]);
            let (lat, lon): (f64, f64) = (r[2].parse().unwrap(), r[3].parse().unwrap());
            let east = (lon - 118.391) * 111_320.0 * lat.to_radians().cos();
            let north = (lat - 4.345) * 110_570.0;
            assert!(east.abs() < 760.0 && north.abs() < 760.0, "{r:?}");
        }
    }

    #[test]
    fn a_filled_soil_plan_imports_and_reaches_discovery() {
        let plan = gold();
        // The lab fills the empty au_ppb and as_ppm columns.
        let csv = plan.csv();
        let mut lines = csv.lines();
        let head = lines.next().unwrap().to_string();
        assert!(head.ends_with(",au_ppb,as_ppm"), "{head}");
        let filled: Vec<String> = std::iter::once(head)
            .chain(
                lines.map(|l| l.trim_end_matches(',').trim_end_matches(',').to_string() + ",12,30"),
            )
            .collect();
        let mut p = Project::demo();
        data::import(&mut p, "soil", "replace", &filled.join("\n")).unwrap();
        let e = discovery::evidence(&p, &discovery::Settings::from(&HashMap::new()));
        assert_eq!(e.soil_points.len(), plan.stations.len());
    }

    #[test]
    fn a_filled_auger_plan_imports_as_ree_auger() {
        let plan = ree().expect("a rare-earth target");
        assert_eq!(plan.table, ree_page::TABLE);
        let csv = plan.csv();
        let head = csv.lines().next().unwrap();
        let cols: Vec<&str> = head.split(',').collect();
        for c in ["hole_id", "x", "y", "from", "to", "leach_pct", "th_ppm"] {
            assert!(cols.contains(&c), "{c} missing from {head}");
        }
        // One metre from each hole, every column filled with 100.
        let n = cols.len();
        let fill = |l: &str| {
            let mut v: Vec<String> = l.split(',').map(String::from).collect();
            for (k, c) in cols.iter().enumerate().take(n) {
                if v[k].is_empty() {
                    v[k] = if *c == "from" {
                        "0".into()
                    } else if *c == "to" {
                        "1".into()
                    } else {
                        "100".into()
                    };
                }
            }
            v.join(",")
        };
        let filled: Vec<String> = std::iter::once(head.to_string())
            .chain(csv.lines().skip(1).map(fill))
            .collect();
        let mut p = Project::demo();
        data::import(&mut p, ree_page::TABLE, "replace", &filled.join("\n")).unwrap();
        assert_eq!(ree_page::holes(&p).unwrap().len(), plan.stations.len());
    }

    #[test]
    fn each_journey_offers_its_own_plan() {
        let (name, kind, body) = file(&Project::demo(), "ree", "csv").unwrap();
        assert_eq!(
            (name.as_str(), kind),
            ("field-plan-ree_auger.csv", "text/csv; charset=utf-8")
        );
        assert!(body.starts_with("hole_id,"));
        let (name, kind, body) = file(&Project::demo(), "gold", "gpx").unwrap();
        assert_eq!(
            (name.as_str(), kind),
            ("field-plan-soil.gpx", "application/gpx+xml")
        );
        assert!(body.contains("<name>SS0001</name>"));
        assert!(file(&Project::demo(), "gold", "exe").is_none());
        for c in ["gold", "ree"] {
            let h = journey::page(
                &Project::demo(),
                &HashMap::from([("c".to_string(), c.to_string())]),
            )
            .into_string();
            for k in ["csv", "gpx"] {
                assert!(
                    h.contains(&format!("href=\"/field-plan.{k}?c={c}\"")),
                    "{c} {k}"
                );
            }
        }
    }

    /// The field plan back from the lab: a hotspot near (1400, 1300), no holes yet.
    fn hot_soil() -> Project {
        let plan = gold();
        let csv = plan.csv();
        let mut rows = csv.lines();
        let mut text = vec![rows.next().unwrap().to_string()];
        for (l, st) in rows.zip(&plan.stations) {
            let hot = (st.x - 2600.0).hypot(st.y - 1000.0) < 150.0;
            text.push(format!(
                "{},{},{}",
                l.trim_end_matches(','),
                if hot { 400 } else { 3 },
                if hot { 90 } else { 8 }
            ));
        }
        let mut p = Project::demo();
        p.tables
            .retain(|t| !["collars", "surveys", "assays", "qaqc"].contains(&t.name.as_str()));
        data::import(&mut p, "soil", "replace", &text.join("\n")).unwrap();
        p
    }

    #[test]
    fn the_next_plan_puts_infill_and_the_first_hole_on_the_map() {
        let mut p = hot_soil();
        let plan = next(&p).expect("a next plan");
        let r = discovery::run(&p, &discovery::Settings::from(&HashMap::new())).unwrap();
        // The infill stations are Discovery's next samples, in order.
        assert!(!plan.stations.is_empty());
        assert_eq!(plan.stations.len(), r.next.len());
        for (s, n) in plan.stations.iter().zip(&r.next) {
            assert_eq!((s.x, s.y), (n.x, n.y));
        }
        assert_eq!(plan.stations[0].id, "IN0001");
        // Their coordinates sit in the frame of the field plan the soil came from.
        let g = gold();
        let (a, s) = (&g.stations[0], &plan.stations[0]);
        let m_lon = M_LON * journey::target().lat.to_radians().cos();
        assert!(((s.lat - a.lat) * M_LAT - (s.y - a.y)).abs() < 0.5);
        assert!(((s.lon - a.lon) * m_lon - (s.x - a.x)).abs() < 0.5);
        // The first hole is at the strongest soil target, on the GPS only.
        let best = discovery::strongest(&r.targets).unwrap();
        assert_eq!(plan.marks.len(), 1);
        let h = &plan.marks[0];
        assert_eq!((h.id.as_str(), h.x, h.y), ("DH0001", best.x, best.y));
        assert!(plan.gpx().contains("<name>DH0001</name>"));
        assert!(
            !plan.csv().contains("DH0001"),
            "a hole is not a soil sample"
        );
        // Step 3 links it while nothing is drilled.
        let page = journey::page(&p, &HashMap::new()).into_string();
        assert!(page.contains("href=\"/field-plan.gpx?c=next\""));
        assert!(!journey::page(&Project::demo(), &HashMap::new())
            .into_string()
            .contains("c=next"));
        // Once holes exist, step 3 is about the drilling instead.
        let mut drilled = Project::demo();
        let soil = p.table("soil").unwrap().clone();
        drilled.tables.retain(|t| t.name != "soil");
        drilled.tables.push(soil);
        assert!(origin(&drilled).is_some());
        assert!(!journey::page(&drilled, &HashMap::new())
            .into_string()
            .contains("c=next"));
        // The CSV adds the infill stations to the soil table.
        data::import(&mut p, "soil", "append", &plan.csv()).unwrap();
        assert_eq!(
            p.table("soil").unwrap().rows.len(),
            g.stations.len() + plan.stations.len()
        );
        // A second round numbers on from the first.
        let again = next(&p).expect("a second plan");
        assert_eq!(
            again.stations[0].id,
            format!("IN{:04}", plan.stations.len() + 1)
        );
    }

    #[test]
    fn infill_ids_stay_unique_after_a_row_is_deleted() {
        let mut p = hot_soil();
        let plan = next(&p).expect("a next plan");
        assert!(plan.stations.len() >= 2);
        data::import(&mut p, "soil", "append", &plan.csv()).unwrap();
        let t = p.table_mut("soil").unwrap();
        let k = t.col("sample_id").unwrap();
        t.rows.retain(|r| r[k] != "IN0001");
        let ids: Vec<String> = t.rows.iter().map(|r| r[k].clone()).collect();
        let again = next(&p).expect("a second plan");
        for s in &again.stations {
            assert!(
                !ids.contains(&s.id),
                "{} is already in the soil table",
                s.id
            );
        }
    }

    #[test]
    fn the_infill_closes_the_lines_over_the_anomaly() {
        let plan = next(&hot_soil()).unwrap();
        let g = gold();
        let near =
            |s: &Station, d: f64| g.stations.iter().any(|t| (t.x - s.x).hypot(t.y - s.y) <= d);
        for s in &plan.stations {
            // Inside the survey, but not on a station already sampled.
            assert!(
                near(s, 250.0),
                "{} at {} {} is off the survey",
                s.id,
                s.x,
                s.y
            );
            assert!(!near(s, 74.0), "{} sits on a sampled station", s.id);
        }
        let first = &plan.stations[0];
        assert!(
            (first.x - 2600.0).hypot(first.y - 1000.0) < 400.0,
            "first infill at {} {}",
            first.x,
            first.y
        );
    }

    #[test]
    fn no_next_plan_without_your_own_mapped_soil() {
        assert!(next(&Project::demo()).is_none());
        // x that does not follow the longitude: another local grid.
        let mut p = hot_soil();
        let t = p.table_mut("soil").unwrap();
        let k = t.col("x").unwrap();
        for r in &mut t.rows {
            let v: f64 = r[k].parse().unwrap();
            r[k] = format!("{}", v * 2.0);
        }
        assert!(next(&p).is_none());
        assert!(file(&p, "next", "csv").is_none());
        assert!(!journey::page(&p, &HashMap::new())
            .into_string()
            .contains("c=next"));
    }

    #[test]
    fn the_gpx_has_one_waypoint_per_station() {
        let plan = gold();
        let g = plan.gpx();
        assert!(g.starts_with("<?xml") && g.contains("<gpx ") && g.trim_end().ends_with("</gpx>"));
        assert_eq!(g.matches("<wpt ").count(), plan.stations.len());
        let s = &plan.stations[0];
        assert!(g.contains(&format!(
            "<wpt lat=\"{:.6}\" lon=\"{:.6}\"><name>{}</name>",
            s.lat, s.lon, s.id
        )));
    }
}
