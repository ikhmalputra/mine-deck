//! Malaysia's state borders (Natural Earth, `tools/peninsula/states.py`):
//! drawn on the map, and used to say which state a spot is in.

use std::sync::OnceLock;

use serde_json::Value;

/// The borders as the map draws them.
pub fn json() -> &'static Value {
    static J: OnceLock<Value> = OnceLock::new();
    J.get_or_init(|| {
        serde_json::from_str(include_str!("../data/malaysia_states.json")).expect("states")
    })
}

/// The state or federal territory a point is in.
pub fn at(lon: f64, lat: f64) -> Option<&'static str> {
    // Even-odd over all of a state's rings, so a hole (Kuala Lumpur in
    // Selangor) is outside the state around it.
    json()["states"].as_array()?.iter().find_map(|s| {
        let crossings = s["rings"]
            .as_array()?
            .iter()
            .filter_map(Value::as_array)
            .flat_map(|r| r.windows(2))
            .filter(|w| {
                let p = |v: &Value| (v[0].as_f64(), v[1].as_f64());
                let ((Some(ax), Some(ay)), (Some(bx), Some(by))) = (p(&w[0]), p(&w[1])) else {
                    return false;
                };
                (ay > lat) != (by > lat) && lon < ax + (lat - ay) / (by - ay) * (bx - ax)
            })
            .count();
        if crossings % 2 == 1 {
            s["name"].as_str()
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_places_are_in_their_states() {
        for (lon, lat, want) in [
            (101.785, 4.253, "Pahang"), // Selinsing
            (101.69, 3.139, "Kuala Lumpur"),
            (101.52, 3.07, "Selangor"), // Shah Alam
            (100.33, 5.41, "Pulau Pinang"),
            (103.74, 1.49, "Johor"),
            (110.35, 1.55, "Sarawak"), // Kuching
            (116.66, 5.95, "Sabah"),   // Ranau, inland
        ] {
            assert_eq!(at(lon, lat), Some(want), "{lat}N {lon}E");
        }
        // Open sea, Bangkok and Brunei are in no Malaysian state.
        for (lon, lat) in [(106.0, 4.0), (100.5, 13.75), (114.65, 4.5), (f64::NAN, 4.0)] {
            assert_eq!(at(lon, lat), None, "{lat}N {lon}E");
        }
    }

    #[test]
    fn all_sixteen_are_there_and_hold_the_known_gold() {
        assert_eq!(json()["states"].as_array().unwrap().len(), 16);
        let m = crate::peninsula::model();
        for s in m.sites.iter().chain(&m.east_sites) {
            assert!(at(s.lon, s.lat).is_some(), "{} is in no state", s.name);
        }
    }
}
