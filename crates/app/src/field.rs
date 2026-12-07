//! Step 1's field plan: a sample grid over the target cell, as a CSV that
//! imports straight back into step 2 and a GPX file for a handheld GPS.

use std::fmt::Write;

use crate::{demo, journey, peninsula, ree_page};

/// Metres in a degree of latitude, and of longitude at the equator.
const M_LAT: f64 = 110_570.0;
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
}

/// Lines `line_m` apart running east–west (across the belt's north–south
/// trend), with a station every `station_m` along each, over one model cell.
fn grid(lon: f64, lat: f64, line_m: f64, station_m: f64, prefix: &str) -> Vec<Station> {
    let h = peninsula::CELL / 2.0;
    let (lon0, lat0) = (lon - h, lat - h);
    let m_lon = M_LON * lat.to_radians().cos();
    let (w, n) = (peninsula::CELL * m_lon, peninsula::CELL * M_LAT);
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

/// A soil grid over step 1's gold target: lines 200 m apart, a station every 50 m.
pub fn gold() -> Plan {
    let t = journey::target();
    Plan {
        table: "soil",
        id_col: "sample_id",
        results: vec!["au_ppb".into(), "as_ppm".into()],
        stations: grid(t.lon, t.lat, 200.0, 50.0, "SS"),
    }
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
        stations: grid(t.lon, t.lat, 200.0, 200.0, "AG"),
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
        for s in &self.stations {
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
pub fn file(c: &str, kind: &str) -> Option<(String, &'static str, String)> {
    let plan = if c == "ree" { ree()? } else { gold() };
    // Named after the table it loads back into.
    let name = format!("field-plan-{}.{kind}", plan.table);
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
        let (name, kind, body) = file("ree", "csv").unwrap();
        assert_eq!(
            (name.as_str(), kind),
            ("field-plan-ree_auger.csv", "text/csv; charset=utf-8")
        );
        assert!(body.starts_with("hole_id,"));
        let (name, kind, body) = file("gold", "gpx").unwrap();
        assert_eq!(
            (name.as_str(), kind),
            ("field-plan-soil.gpx", "application/gpx+xml")
        );
        assert!(body.contains("<name>SS0001</name>"));
        assert!(file("gold", "exe").is_none());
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
