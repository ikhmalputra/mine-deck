//! E39 on screen: stream sediments, the ground each one drains, and which
//! sub-catchment to follow up. The rules are frozen in
//! `fixtures/stream_catchments/preregistration.json`; the score over the 200
//! sample districts (H11) is pinned in `result.json` beside it.

use maud::{html, Markup};
use mine_deck_engines::anomaly::{self, Sample};
use mine_deck_engines::catchment::{self, accumulation, d8, fill, first_outlet, snap};
use mine_deck_engines::economics::percentile;
use serde_json::Value;

use crate::layout::badge;
use crate::project::Project;
use crate::store::{num, Table};

pub const PREREGISTRATION: &str =
    include_str!("../fixtures/stream_catchments/preregistration.json");
pub const FROZEN_HASH: &str = "acc234754e67c867";
pub const RESULT: &str = include_str!("../fixtures/stream_catchments/result.json");

/// A sample moves to the biggest flow within this many DEM cells.
const SNAP: usize = 2;
/// Hawkes' assumed source: gold in soil over a gold zone, ppb.
pub const SOURCE_PPB: f64 = 100.0;
/// Creeks and streams on the map: cells draining at least this much ground, m².
const CREEK_M2: f64 = 40_000.0;
const STREAM_M2: f64 = 250_000.0;

/// One stream sample and the ground it drains.
pub struct Site {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub au: f64,
    /// Levelled score over all stream samples.
    pub z: f64,
    /// Its whole catchment, m².
    pub area_m2: f64,
    /// The ground that reaches it before any other sample, m².
    pub sub_m2: f64,
}

/// E39 on a stream table and a DEM.
pub struct Found {
    pub nx: usize,
    pub cell: f64,
    /// The centre of the north-west cell.
    pub x0: f64,
    pub y0: f64,
    pub sites: Vec<Site>,
    /// For each cell, the first sample its flow reaches.
    pub outlet: Vec<Option<usize>>,
    pub acc: Vec<u32>,
    /// The median stream gold, ppb.
    pub background: f64,
    /// The anomalous sample with the highest score.
    pub follow: Option<usize>,
}

impl Found {
    /// The centre of cell `k`.
    #[cfg(test)]
    pub fn centre(&self, k: usize) -> (f64, f64) {
        (
            self.x0 + (k % self.nx) as f64 * self.cell,
            self.y0 - (k / self.nx) as f64 * self.cell,
        )
    }

    /// Hawkes: hectares of soil at `SOURCE_PPB` that give the sample's gold.
    pub fn source_ha(&self, s: &Site) -> f64 {
        catchment::source_area(s.area_m2, s.au, self.background, SOURCE_PPB) / 1e4
    }
}

/// Whether a sample is above the threshold.
pub fn anomalous(s: &Site) -> bool {
    s.z > anomaly::Z_ANOMALOUS
}

/// A DEM table as a full regular grid: width in cells, spacing, the centre
/// of the north-west cell, and heights with row 0 at the north.
fn grid(t: &Table) -> Option<(usize, f64, (f64, f64), Vec<f64>)> {
    let (cx, cy, cz) = (t.col("x")?, t.col("y")?, t.col("z")?);
    let pts: Vec<(f64, f64, f64)> = t
        .rows
        .iter()
        .filter_map(|r| Some((num(r.get(cx)?)?, num(r.get(cy)?)?, num(r.get(cz)?)?)))
        .collect();
    let axis = |f: fn(&(f64, f64, f64)) -> f64| {
        let mut v: Vec<f64> = pts.iter().map(f).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    };
    let (xs, ys) = (axis(|p| p.0), axis(|p| p.1));
    if xs.len() < 2 || ys.len() < 2 || pts.len() != xs.len() * ys.len() {
        return None;
    }
    let cell = xs[1] - xs[0];
    let regular = |v: &[f64]| {
        v.iter()
            .enumerate()
            .all(|(i, a)| (a - v[0] - i as f64 * cell).abs() < 1e-6 * cell)
    };
    if !regular(&xs) || !regular(&ys) {
        return None;
    }
    let (nx, top) = (xs.len(), ys[ys.len() - 1]);
    let mut z = vec![f64::NAN; pts.len()];
    for (x, y, h) in pts {
        let (c, r) = (((x - xs[0]) / cell).round(), ((top - y) / cell).round());
        z[r as usize * nx + c as usize] = h;
    }
    // A repeated point leaves another cell empty.
    z.iter()
        .all(|v| !v.is_nan())
        .then_some((nx, cell, (xs[0], top), z))
}

/// E39 on a stream table (`x`, `y`, `au_ppb`) and a DEM table (`x`, `y`, `z`).
pub fn on_tables(stream: &Table, dem: &Table) -> Option<Found> {
    let (nx, cell, (x0, y0), z) = grid(dem)?;
    let ny = z.len() / nx;
    let (cx, cy, ca) = (stream.col("x")?, stream.col("y")?, stream.col("au_ppb")?);
    let ci = stream.col("sample_id");
    let rows: Vec<(String, f64, f64, f64)> = stream
        .rows
        .iter()
        .enumerate()
        .filter_map(|(n, r)| {
            let (x, y, au) = (num(r.get(cx)?)?, num(r.get(cy)?)?, num(r.get(ca)?)?);
            let id = ci
                .and_then(|c| r.get(c))
                .cloned()
                .unwrap_or_else(|| format!("row {}", n + 1));
            (au > 0.0).then_some((id, x, y, au))
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let down = d8(nx, &fill(nx, &z));
    let acc = accumulation(&down);
    let cells: Vec<usize> = rows
        .iter()
        .map(|r| {
            let c = ((r.1 - x0) / cell).round().clamp(0.0, (nx - 1) as f64) as usize;
            let row = ((y0 - r.2) / cell).round().clamp(0.0, (ny - 1) as f64) as usize;
            snap(nx, &acc, row * nx + c, SNAP)
        })
        .collect();
    let outlet = first_outlet(&down, &cells);
    let mut sub = vec![0usize; rows.len()];
    for &o in outlet.iter().flatten() {
        sub[o] += 1;
    }
    let samples: Vec<Sample> = rows
        .iter()
        .map(|r| Sample {
            x: r.1,
            y: r.2,
            au: r.3,
            domain: "",
        })
        .collect();
    let zs = anomaly::levelled(&samples);
    let mut au: Vec<f64> = rows.iter().map(|r| r.3).collect();
    au.sort_by(f64::total_cmp);
    let sites: Vec<Site> = rows
        .into_iter()
        .enumerate()
        .map(|(i, (id, x, y, au))| Site {
            id,
            x,
            y,
            au,
            z: zs[i],
            area_m2: (f64::from(acc[cells[i]]) + 1.0) * cell * cell,
            sub_m2: sub[i] as f64 * cell * cell,
        })
        .collect();
    let follow = (0..sites.len())
        .filter(|&i| anomalous(&sites[i]))
        .max_by(|&a, &b| sites[a].z.total_cmp(&sites[b].z));
    Some(Found {
        nx,
        cell,
        x0,
        y0,
        sites,
        outlet,
        acc,
        background: percentile(&au, 0.5),
        follow,
    })
}

/// E39 on the project's stream table and DEM.
pub fn found(p: &Project) -> Option<Found> {
    on_tables(p.table("stream")?, p.table("dem")?)
}

/// Runs of cells in each row where `on` holds, as SVG rects in cell units.
fn runs(f: &Found, on: impl Fn(usize) -> bool, fill: &str, opacity: f64) -> Markup {
    let ny = f.outlet.len() / f.nx;
    let mut spans = Vec::new();
    for r in 0..ny {
        let mut c = 0;
        while c < f.nx {
            if on(r * f.nx + c) {
                let start = c;
                while c < f.nx && on(r * f.nx + c) {
                    c += 1;
                }
                spans.push((start, r, c - start));
            } else {
                c += 1;
            }
        }
    }
    html! {
        @for (c, r, w) in spans {
            rect x=(c) y=(r) width=(w) height="1" fill=(fill) fill-opacity=(opacity) {}
        }
    }
}

/// The catchment map: streams, the sampled ground, the follow-up
/// sub-catchment, and the samples.
fn map(f: &Found) -> Markup {
    let ny = f.outlet.len() / f.nx;
    let cells = |m2: f64| (m2 / (f.cell * f.cell)) as u32;
    let (creek, stream) = (cells(CREEK_M2), cells(STREAM_M2));
    let at = |s: &Site| ((s.x - f.x0) / f.cell + 0.5, (f.y0 - s.y) / f.cell + 0.5);
    html! {
        svg viewBox=(format!("0 0 {} {}", f.nx, ny)) style="width:100%;height:auto;display:block;background:#1d2421;border-radius:4px" shape-rendering="crispEdges" role="img" aria-label="Stream catchment map" {
            (runs(f, |k| f.outlet[k].is_some(), "#7d8b84", 0.25))
            @if let Some(i) = f.follow {
                (runs(f, |k| f.outlet[k] == Some(i), "#e8b84a", 0.55))
            }
            (runs(f, |k| f.acc[k] >= creek && f.acc[k] < stream, "#5fa8d3", 0.4))
            (runs(f, |k| f.acc[k] >= stream, "#5fa8d3", 0.95))
            @for s in &f.sites {
                @let (x, y) = at(s);
                circle cx=(format!("{x:.1}")) cy=(format!("{y:.1}")) r="1.8" fill=(if anomalous(s) { "#e0603a" } else { "#f4efe4" }) stroke="#17110a" stroke-width="0.4" {}
            }
            @if let Some(i) = f.follow {
                @let (x, y) = at(&f.sites[i]);
                text x=(format!("{:.1}", x + 2.5)) y=(format!("{:.1}", y + 1.5)) font-size="4.5" fill="#f4efe4" { (f.sites[i].id) }
            }
        }
    }
}

/// What E39 found, on the tenement page.
pub fn card(f: &Found) -> Markup {
    let mut order: Vec<usize> = (0..f.sites.len()).collect();
    order.sort_by(|&a, &b| f.sites[b].z.total_cmp(&f.sites[a].z));
    html! {
        div.small style="margin-top:10px" {
            b { "Stream catchments (E39) " } (badge("screen"))
            p.small { "Each sample drains the ground upstream of it on the DEM. Threshold: gold above the median plus two robust spreads of log gold, over all " (f.sites.len()) " samples." }
            (map(f))
            p.small.muted { "Blue: streams; faint blue: small creeks. Grey: ground the samples drain. Red dot: above the threshold. Amber: where to follow up." }
            @match f.follow {
                Some(i) => p.small { b { "Follow up: " } "the ground that drains to " (f.sites[i].id) " before any other sample (" (format!("{:.2}", f.sites[i].sub_m2 / 1e6)) " km²). Take soil there." },
                None => p.small { b { "No stream sample is above the threshold: " } "the streams hold no gold signal." },
            }
            @let (r, pct) = (result(), |v: &Value| v["k"].as_f64().unwrap_or(0.0) / v["n"].as_f64().unwrap_or(1.0).max(1.0) * 100.0);
            p.small { "On 200 simulated licences (H11) this rule flagged a sample in " (format!("{:.0}%", pct(&r["false_alarm"]))) " of barren licences and " (format!("{:.0}%", pct(&r["signal_gold"]))) " of gold ones. Treat a stream anomaly alone as a weak lead." }
            table.t {
                thead { tr { th { "Sample" } th.n { "Drains, km²" } th.n { "Gold, ppb" } th.n { "Score" } th.n { "Source, ha" } } }
                tbody { @for &i in &order {
                    @let s = &f.sites[i];
                    tr style=(if Some(i) == f.follow { "font-weight:600" } else { "" }) {
                        td { (s.id) }
                        td.n { (format!("{:.2}", s.area_m2 / 1e6)) }
                        td.n { (format!("{:.1}", s.au)) }
                        td.n { (format!("{:.1}", s.z)) }
                        td.n { @if anomalous(s) { (format!("{:.1}", f.source_ha(s))) } @else { "—" } }
                    }
                } }
            }
            p.small.muted { "Score: robust spreads above the median. Source: the soil at " (SOURCE_PPB) " ppb gold that would give the sample's gold, mixed over all the ground it drains (Hawkes 1976). " a href="/engines/stream-catchments" { "How we know →" } }
        }
    }
}

/// The pinned score.
pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned E39 result parses")
}

fn share(v: &Value) -> String {
    format!(
        "{:.0}% ({} of {}; 95% {:.0}–{:.0}%)",
        v["k"].as_f64().unwrap_or(0.0) / v["n"].as_f64().unwrap_or(1.0).max(1.0) * 100.0,
        v["k"],
        v["n"],
        v["lo"].as_f64().unwrap_or(0.0) * 100.0,
        v["hi"].as_f64().unwrap_or(0.0) * 100.0
    )
}

/// How we know (H11): E39 on the 200 sample districts.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let num = |k: &str, places: usize| {
        r[k].as_f64()
            .map_or("—".into(), |v| format!("{v:.places$}"))
    };
    html! {
        h1 { "Stream catchments: do streams lead to the gold " (badge("synthetic")) }
        p.lede { "A crew samples the sediment in every creek. Gold in a sample comes from the ground upstream, diluted by everything else that drains there. E39 finds that ground on a DEM, flags samples above a robust threshold, and names the sub-catchment of the strongest one to follow up with soil. The rules were frozen first (hash " code { (FROZEN_HASH) } ") and scored on the 200 simulated licences of the sample district." }
        div.card {
            h2 { "On 200 districts" }
            table.t { tbody {
                tr { td { "Gold districts with a stream sample above the threshold" } td.n { b { (share(&r["signal_gold"])) } } }
                tr { td { "… and the follow-up sub-catchment holds a gold shoot" } td.n { b { (share(&r["located"])) } } }
                tr { td { "In the " (r["signal_gold"]["k"]) " flagged gold districts, a sub-catchment picked at random holds a shoot" } td.n { (num("chance_located", 2).parse::<f64>().map_or("—".into(), |v| format!("{:.0}%", v * 100.0))) } }
                tr { td { "Barren districts with a sample above the threshold" } td.n { b { (share(&r["false_alarm"])) } } }
                tr { td { "Median follow-up area, km²" } td.n { (num("follow_up_km2", 2)) } }
                tr { td { "Median stream samples per district" } td.n { (num("sites", 0)) } }
            } }
            p { b { "What it means: " } (text(&r["meaning"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "The rules" }
            table.t { tbody {
                @for k in ["terrain", "snap", "threshold", "sub_catchment", "follow_up", "source_size", "deck"] {
                    tr { td { (k) } td style="white-space:normal" { (text(&pre["rules"][k])) } }
                }
            } }
            p.small.muted { "D8 and flow accumulation reproduce Esri's worked grid exactly (a reference check)." }
        }
        div.card style="margin-top:14px" {
            h2 { "What the districts share with the deck" }
            ul { @for s in pre["shared_with_the_deck"].as_array().into_iter().flatten() { li { (text(s)) } } }
        }
    }
}

/// The score the pre-registration asks for. It runs only from the slow test
/// that pins `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::sample::score::{band, round, SEEDS};
    use mine_deck_engines::district::District;
    use serde_json::json;

    /// A follow-up sub-catchment holds a shoot when a cell centre is this
    /// close to its footprint, m.
    const HOLD_M: f64 = 50.0;

    pub struct Row {
        pub gold: bool,
        pub signal: bool,
        pub located: bool,
        /// The share of sub-catchments holding a shoot, when there is a signal.
        pub chance: Option<f64>,
        pub follow_km2: Option<f64>,
        pub sites: usize,
    }

    pub fn score(seed: u64) -> Row {
        let d = District::new(seed);
        let f = on_tables(&crate::sample::stream_sediment(&d), &crate::sample::dem(&d))
            .expect("streams and a DEM");
        let near: Vec<bool> = (0..f.outlet.len())
            .map(|k| {
                let (x, y) = f.centre(k);
                d.shoots
                    .iter()
                    .any(|s| d.footprint_distance(s, x, y) <= HOLD_M)
            })
            .collect();
        let holds = |i: usize| f.outlet.iter().zip(&near).any(|(o, n)| *o == Some(i) && *n);
        let n = f.sites.len();
        Row {
            gold: d.holds_gold(),
            signal: f.follow.is_some(),
            located: f.follow.is_some_and(holds),
            chance: f
                .follow
                .map(|_| (0..n).filter(|&i| holds(i)).count() as f64 / n as f64),
            follow_km2: f.follow.map(|i| f.sites[i].sub_m2 / 1e6),
            sites: n,
        }
    }

    fn median(mut v: Vec<f64>) -> Value {
        if v.is_empty() {
            return Value::Null;
        }
        v.sort_by(f64::total_cmp);
        json!(round(percentile(&v, 0.5), 3))
    }

    pub fn result_json(rows: &[Row]) -> Value {
        let gold = rows.iter().filter(|r| r.gold).count();
        let count = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count();
        let chances: Vec<f64> = rows
            .iter()
            .filter(|r| r.gold)
            .filter_map(|r| r.chance)
            .collect();
        json!({
            "districts": rows.len(),
            "signal_gold": band(count(&|r| r.gold && r.signal), gold),
            "located": band(count(&|r| r.gold && r.located), gold),
            "chance_located": if chances.is_empty() { Value::Null } else { json!(round(chances.iter().sum::<f64>() / chances.len() as f64, 3)) },
            "false_alarm": band(count(&|r| !r.gold && r.signal), rows.len() - gold),
            "follow_up_km2": median(rows.iter().filter_map(|r| r.follow_km2).collect()),
            "sites": median(rows.iter().map(|r| r.sites as f64).collect()),
            "preregistration_hash": FROZEN_HASH,
        })
    }

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// Slow: `cargo test --release -p mine-deck-app -- --ignored stream_catchments`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it; the
    /// `meaning` line is written by hand after the run and kept.
    #[test]
    #[ignore]
    fn the_saved_stream_catchments_result_is_what_the_run_gives() {
        let rows: Vec<Row> = SEEDS.map(score).collect();
        let mut now = result_json(&rows);
        now["meaning"] = result()["meaning"].clone();
        let now = serde_json::to_string_pretty(&now).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/stream_catchments/result.json"
                ),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mine_deck_engines::catchment::ESRI_ELEV;

    /// Esri's worked grid as a 30 m DEM, x from 15 m, y from 165 m down.
    fn esri_dem() -> Table {
        let mut t = Table::new("dem", "", &["x", "y", "z"]);
        for (k, z) in ESRI_ELEV.iter().enumerate() {
            let (c, r) = (k % 6, k / 6);
            t.push(vec![
                format!("{}", 15 + 30 * c),
                format!("{}", 165 - 30 * r),
                format!("{z}"),
            ]);
        }
        t
    }

    fn streams(rows: &[(&str, f64, f64, f64)]) -> Table {
        let mut t = Table::new("stream", "", &["sample_id", "x", "y", "au_ppb"]);
        for (id, x, y, au) in rows {
            t.push(vec![
                id.to_string(),
                x.to_string(),
                y.to_string(),
                au.to_string(),
            ]);
        }
        t
    }

    #[test]
    fn samples_snap_to_the_stream_and_split_the_ground_between_them() {
        // One sample near (1,2), which snaps 2 cells down to the junction
        // (3,3); one at the outlet (5,4).
        let f = on_tables(
            &streams(&[("J", 80.0, 130.0, 3.0), ("O", 135.0, 15.0, 2.0)]),
            &esri_dem(),
        )
        .unwrap();
        // The junction drains 21 cells; the outlet 36, of which 15 reach it first.
        assert_eq!(f.sites[0].area_m2, 21.0 * 900.0);
        assert_eq!(f.sites[1].area_m2, 36.0 * 900.0);
        assert_eq!(f.sites[0].sub_m2, 21.0 * 900.0);
        assert_eq!(f.sites[1].sub_m2, 15.0 * 900.0);
    }

    #[test]
    fn the_strongest_sample_above_the_threshold_is_followed_up() {
        let mut rows: Vec<(&str, f64, f64, f64)> =
            vec![("J", 105.0, 75.0, 40.0), ("K", 15.0, 15.0, 20.0)];
        let ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
        for (i, id) in ids.iter().enumerate() {
            rows.push((
                id,
                15.0 + 30.0 * (i % 6) as f64,
                165.0,
                2.0 + 0.1 * i as f64,
            ));
        }
        let f = on_tables(&streams(&rows), &esri_dem()).unwrap();
        assert!(anomalous(&f.sites[1]), "K is above the threshold too");
        assert_eq!(f.follow, Some(0));
        assert!(f.source_ha(&f.sites[0]) > 0.0);
        // Without the strong ones, nothing stands out.
        let f = on_tables(&streams(&rows[2..]), &esri_dem()).unwrap();
        assert_eq!(f.follow, None);
    }

    #[test]
    fn a_dem_with_a_hole_or_an_uneven_grid_is_refused() {
        let mut t = esri_dem();
        t.rows.pop();
        assert!(grid(&t).is_none());
        // The last column 5 m off the grid: complete, but uneven.
        let mut t = esri_dem();
        for r in t.rows.iter_mut().filter(|r| r[0] == "165") {
            r[0] = "170".into();
        }
        assert!(grid(&t).is_none());
    }

    #[test]
    fn the_sample_district_shows_its_streams() {
        let (p, _) = crate::sample::project(crate::sample::SEED);
        let f = found(&p).expect("the sample has streams and a DEM");
        let html = card(&f).into_string();
        assert!(html.contains("Stream catchments (E39)"));
        assert!(html.contains("<svg"));
        assert!(html.contains("Treat a stream anomaly alone as a weak lead"));
        assert_eq!(html.matches("<circle").count(), f.sites.len());
    }
}
