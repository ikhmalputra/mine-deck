//! E36 on screen (H9): every land cell of Malaysia scored for rare-earth clay,
//! then checked against JMG's follow-up sites and state areas. The rules were
//! frozen in `fixtures/ree_score/preregistration.json` before any score was
//! computed; the result is pinned in `result.json` beside it.

use std::sync::OnceLock;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::ree_region;
use serde_json::Value;

use crate::layout::badge;
use crate::peninsula::{self, Cell, CELL, LAT1, LON0, NX, NY};

pub const PREREGISTRATION: &str = include_str!("../fixtures/ree_score/preregistration.json");
pub const FROZEN_HASH: &str = "7c9806808770dfa3";
pub const RESULT: &str = include_str!("../fixtures/ree_score/result.json");

/// The score at and above which the map colours a cell.
pub const HIGH: f64 = 0.5;

/// A cell's E36 score, from the model's features (stored as ln(1 + value)).
pub fn of(c: &Cell) -> f64 {
    ree_region::score(c.x[3].exp_m1(), c.x[1], c.x[2].exp_m1())
}

/// The score of every model cell, in the model's order.
pub fn scores() -> &'static [f64] {
    static S: OnceLock<Vec<f64>> = OnceLock::new();
    S.get_or_init(|| peninsula::model().cells.iter().map(of).collect())
}

/// The pinned result.
pub fn result() -> Value {
    serde_json::from_str(RESULT).expect("the pinned E36 result parses")
}

/// The frozen tests: only the pinning test runs them; the page reads
/// `result.json`.
#[cfg(test)]
pub mod score {
    use super::*;
    use crate::states;
    use mine_deck_platform::SplitMix64;
    use serde_json::json;

    /// JMG's six follow-up areas (Fauzi et al. 2023 and 2026), town coordinates.
    const SITES: [(&str, f64, f64); 6] = [
        ("Bukit Enggang, Sik, Kedah", 5.81, 100.74),
        ("Kampung Bandar, Baling, Kedah", 5.68, 100.92),
        ("Tibang, Slim River, Perak", 3.83, 101.40),
        ("Kerling, Hulu Selangor", 3.62, 101.62),
        ("Kampung Purun, Kuala Pilah, Negeri Sembilan", 2.74, 102.25),
        ("Ladang Pagoh, Muar, Johor", 2.05, 102.57),
    ];

    /// JMG's inferred potential area per state, km² (NRES business model, Table 4.2).
    const JMG_KM2: [(&str, f64); 10] = [
        ("Terengganu", 5750.0),
        ("Kelantan", 2050.0),
        ("Perak", 1350.0),
        ("Kedah", 1005.0),
        ("Pahang", 1000.0),
        ("Selangor", 600.0),
        ("Negeri Sembilan", 550.0),
        ("Johor", 450.0),
        ("Sarawak", 100.0),
        ("Melaka", 100.0),
    ];

    const WINDOW_KM: f64 = 10.0;
    const TOP: f64 = 0.2;
    const SHUFFLES: u32 = 10_000;

    /// The best score among cells whose centre is within 10 km of a point.
    pub fn best_within(grid: &[f64], lon: f64, lat: f64) -> f64 {
        let (i0, j0) = (
            ((lon - LON0) / CELL).floor() as i64,
            ((LAT1 - lat) / CELL).floor() as i64,
        );
        let p = peninsula::km(lon, lat);
        let mut best = f64::NAN;
        for j in j0 - 5..=j0 + 5 {
            for i in i0 - 5..=i0 + 5 {
                if !(0..NX as i64).contains(&i) || !(0..NY as i64).contains(&j) {
                    continue;
                }
                let s = grid[j as usize * NX + i as usize];
                let q = peninsula::km(
                    LON0 + (i as f64 + 0.5) * CELL,
                    LAT1 - (j as f64 + 0.5) * CELL,
                );
                if s.is_finite()
                    && (p.0 - q.0).hypot(p.1 - q.1) <= WINDOW_KM
                    && (best.is_nan() || s > best)
                {
                    best = s;
                }
            }
        }
        best
    }

    /// Ranks from 1, ties sharing their average rank.
    pub fn ranks(v: &[f64]) -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
        let mut r = vec![0.0; v.len()];
        let mut k = 0;
        while k < idx.len() {
            let mut e = k;
            while e + 1 < idx.len() && v[idx[e + 1]] == v[idx[k]] {
                e += 1;
            }
            for &t in &idx[k..=e] {
                r[t] = (k + e) as f64 / 2.0 + 1.0;
            }
            k = e + 1;
        }
        r
    }

    /// Spearman's rank correlation, ties averaged.
    pub fn spearman(a: &[f64], b: &[f64]) -> f64 {
        let (ra, rb) = (ranks(a), ranks(b));
        let n = ra.len() as f64;
        let (ma, mb) = (ra.iter().sum::<f64>() / n, rb.iter().sum::<f64>() / n);
        let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
        for (x, y) in ra.iter().zip(&rb) {
            sab += (x - ma) * (y - mb);
            saa += (x - ma) * (x - ma);
            sbb += (y - mb) * (y - mb);
        }
        sab / (saa * sbb).sqrt()
    }

    /// P(at least k of n), each with chance p.
    pub fn binomial_at_least(k: usize, n: usize, p: f64) -> f64 {
        let choose =
            |n: usize, i: usize| (0..i).fold(1.0, |c, t| c * (n - t) as f64 / (t + 1) as f64);
        (k..=n)
            .map(|i| choose(n, i) * p.powi(i as i32) * (1.0 - p).powi((n - i) as i32))
            .sum()
    }

    fn round(v: f64, dp: i32) -> f64 {
        let f = 10f64.powi(dp);
        (v * f).round() / f
    }

    /// The frozen tests, run now.
    pub fn run() -> Value {
        let m = peninsula::model();
        let s = scores();
        let mut grid = vec![f64::NAN; NX * NY];
        for (c, &v) in m.cells.iter().zip(s) {
            grid[c.j * NX + c.i] = v;
        }
        let mut field: Vec<f64> = m
            .cells
            .iter()
            .filter(|c| c.train)
            .map(|c| best_within(&grid, c.lon, c.lat))
            .collect();
        field.sort_by(f64::total_cmp);
        // Share of peninsula cells whose own best is at least as high.
        let rank = |b: f64| {
            let below = field.partition_point(|&v| v < b);
            (field.len() - below) as f64 / field.len() as f64
        };
        let sites: Vec<(f64, f64)> = SITES
            .iter()
            .map(|&(_, lat, lon)| {
                let b = best_within(&grid, lon, lat);
                (b, rank(b))
            })
            .collect();
        let top = sites.iter().filter(|s| s.1 <= TOP).count();
        let mut area = [0.0; JMG_KM2.len()];
        for (c, &v) in m.cells.iter().zip(s) {
            if v < HIGH {
                continue;
            }
            let Some(st) = states::at(c.lon, c.lat) else {
                continue;
            };
            if let Some(k) = JMG_KM2.iter().position(|j| j.0 == st) {
                let (w, h) = (CELL * 111.32 * c.lat.to_radians().cos(), CELL * 110.57);
                area[k] += w * h;
            }
        }
        let jmg: Vec<f64> = JMG_KM2.iter().map(|j| j.1).collect();
        let rho = spearman(&area, &jmg);
        let mut rng = SplitMix64::new(36);
        let mut shuffled = jmg.clone();
        let as_high = (0..SHUFFLES)
            .filter(|_| {
                for k in (1..shuffled.len()).rev() {
                    shuffled.swap(k, (rng.next_u64() % (k as u64 + 1)) as usize);
                }
                spearman(&area, &shuffled) >= rho
            })
            .count();
        json!({
            "preregistration_hash": FROZEN_HASH,
            "sites": SITES.iter().zip(&sites).map(|(&(name, lat, lon), &(b, r))| json!({
                "name": name, "lat": lat, "lon": lon,
                "best_score": round(b, 3), "rank": round(r, 4),
            })).collect::<Vec<_>>(),
            "mean_rank": round(sites.iter().map(|s| s.1).sum::<f64>() / sites.len() as f64, 4),
            "in_top_20": top,
            "chance_of_at_least": round(binomial_at_least(top, sites.len(), TOP), 4),
            "states": JMG_KM2.iter().zip(&area).map(|(&(name, j), &a)| json!({
                "state": name, "jmg_km2": j, "high_km2": a.round(),
            })).collect::<Vec<_>>(),
            "spearman": round(rho, 3),
            "permutation_p": round(as_high as f64 / SHUFFLES as f64, 4),
        })
    }
}

/// Every land cell, one pixel each, merged into runs along each row.
fn map(r: &Value) -> String {
    let m = peninsula::model();
    let s = scores();
    let mut class = vec![0u8; NX * NY];
    for (c, &v) in m.cells.iter().zip(s) {
        class[c.j * NX + c.i] = if v >= HIGH { 2 } else { 1 };
    }
    let mut out = format!(
        r#"<svg viewBox="0 0 {NX} {NY}" width="100%" role="img" aria-label="Rare-earth score map of Malaysia">"#
    );
    // All land grey, then the high cells green on top; rows overlap so no seams show.
    for (least, fill) in [(1, "#e3e6ea"), (2, "#8fd39a")] {
        for (j, row) in class.chunks(NX).enumerate() {
            let mut i = 0;
            while i < NX {
                let start = i;
                let on = row[i] >= least;
                while i < NX && (row[i] >= least) == on {
                    i += 1;
                }
                if on {
                    out.push_str(&format!(
                        r#"<rect x="{start}" y="{j}" width="{}" height="1.6" fill="{fill}"/>"#,
                        i - start
                    ));
                }
            }
        }
    }
    for st in r["sites"].as_array().into_iter().flatten() {
        let (lon, lat) = (
            st["lon"].as_f64().unwrap_or(0.0),
            st["lat"].as_f64().unwrap_or(0.0),
        );
        out.push_str(&format!(
            r##"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="#1757ff" stroke="#fff"><title>{}</title></circle>"##,
            (lon - LON0) / CELL,
            (LAT1 - lat) / CELL,
            st["name"].as_str().unwrap_or("")
        ));
    }
    out.push_str("</svg>");
    out
}

/// How we know (H9): the rare-earth score against JMG's own areas.
pub fn page() -> Markup {
    let r = result();
    let pre: Value = serde_json::from_str(PREREGISTRATION).expect("parses");
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    let pct = |v: &Value| format!("{:.0}%", v.as_f64().unwrap_or(f64::NAN) * 100.0);
    html! {
        h1 { "The rare-earth score against JMG's own areas " (badge("screen")) }
        p.lede { "Step 1 for rare earths scores every land cell of Malaysia for ion-adsorption clay: granite, gentle slopes, subdued relief. No deposit list exists to learn from, so the score was written from the geology, frozen (hash " code { (FROZEN_HASH) } "), and only then checked against the places JMG itself followed up and the areas it reports by state." }
        div.card {
            h2 { "The score over all of Malaysia" }
            (PreEscaped(map(&r)))
            p.small { "Green: score 0.5 or more. Grey: other land. Dots: JMG's six follow-up sites." }
            table.t { tbody {
                tr { td { "Granite" } td { (text(&pre["score"]["host"])) } }
                tr { td { "Slope" } td { (text(&pre["score"]["slope"])) } }
                tr { td { "Relief" } td { (text(&pre["score"]["relief"])) } }
                tr { td { "Score" } td { (text(&pre["score"]["combined"])) } }
            } }
            p.small.muted { (text(&pre["score"]["why"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "Does the score rank JMG's follow-up sites high?" }
            table.t {
                thead { tr { th { "Site" } th.n { "Best score within 10 km" } th.n { "Peninsula ground scoring as high" } } }
                tbody { @for s in r["sites"].as_array().into_iter().flatten() {
                    tr { td { (text(&s["name"])) } td.n { (format!("{:.2}", s["best_score"].as_f64().unwrap_or(f64::NAN))) } td.n { (pct(&s["rank"])) } }
                } }
            }
            p { "Mean share " b { (pct(&r["mean_rank"])) } " (chance 50%). " b { (r["in_top_20"]) } " of 6 sites in the best 20% (chance 1.2); the chance of at least that many is " b { (pct(&r["chance_of_at_least"])) } "." }
            p { b { "What it means: " } "five of the six sites reach the top score, but so does ground near a third of the peninsula. The score marks gentle granite country; it cannot say which hill in it holds the clay. It narrows the region. The auger finds the spot." }
            p.small.muted { "A share of 30% means 30% of the peninsula scores at least as high near it; lower is better. " (text(&pre["tests"]["sites"]["note"])) }
        }
        div.card style="margin-top:14px" {
            h2 { "Does it put the clay in the same states as JMG?" }
            table.t {
                thead { tr { th { "State" } th.n { "JMG potential area, km²" } th.n { "Area scoring 0.5 or more, km²" } } }
                tbody { @for s in r["states"].as_array().into_iter().flatten() {
                    tr { td { (text(&s["state"])) } td.n { (format!("{:.0}", s["jmg_km2"].as_f64().unwrap_or(f64::NAN))) } td.n { (format!("{:.0}", s["high_km2"].as_f64().unwrap_or(f64::NAN))) } }
                } }
            }
            p { "Rank correlation " b { (format!("{:.2}", r["spearman"].as_f64().unwrap_or(f64::NAN))) } "; " (pct(&r["permutation_p"])) " of 10,000 random orderings of JMG's areas do at least as well." }
        }
        div.card style="margin-top:14px" {
            h2 { "What the tests share with the score" }
            ul { @for s in pre["shared_with_the_tests"].as_array().into_iter().flatten() { li { (text(s)) } } }
            p.small.muted { "No pass mark was set: the result is shown with its chance level, whatever it is." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::score::*;
    use super::*;

    #[test]
    fn the_preregistration_is_unchanged() {
        assert_eq!(
            mine_deck_engines::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
        assert_eq!(result()["preregistration_hash"], FROZEN_HASH);
    }

    /// `cargo test --release -p mine-deck-app -- the_saved_ree_score`.
    /// With WRITE_RESULT=1 it writes the result instead of checking it.
    #[test]
    fn the_saved_ree_score_is_what_the_run_gives() {
        let now = serde_json::to_string_pretty(&run()).expect("serialises");
        if std::env::var("WRITE_RESULT").is_ok() {
            std::fs::write(
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/fixtures/ree_score/result.json"
                ),
                format!("{now}\n"),
            )
            .expect("write");
            return;
        }
        assert_eq!(now, RESULT.trim_end());
    }

    #[test]
    fn ranks_average_ties_and_spearman_reads_order_only() {
        assert_eq!(ranks(&[3.0, 1.0, 3.0, 2.0]), vec![3.5, 1.0, 3.5, 2.0]);
        assert!((spearman(&[1.0, 2.0, 3.0], &[10.0, 20.0, 300.0]) - 1.0).abs() < 1e-12);
        assert!((spearman(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn the_binomial_tail_matches_hand_values() {
        assert!((binomial_at_least(0, 6, 0.2) - 1.0).abs() < 1e-12);
        assert!((binomial_at_least(6, 6, 0.2) - 0.2f64.powi(6)).abs() < 1e-15);
        // 1 − 0.8⁶ − 6 · 0.2 · 0.8⁵
        assert!((binomial_at_least(2, 6, 0.2) - 0.344_640).abs() < 1e-6);
    }

    #[test]
    fn the_window_takes_the_best_cell_within_10_km_only() {
        let mut grid = vec![f64::NAN; NX * NY];
        let (i, j) = (400usize, 150usize);
        let (lon, lat) = (
            LON0 + (i as f64 + 0.5) * CELL,
            LAT1 - (j as f64 + 0.5) * CELL,
        );
        grid[j * NX + i] = 0.3;
        grid[j * NX + i + 3] = 0.9; // about 8 km east
        grid[j * NX + i + 5] = 1.0; // about 14 km east
        assert_eq!(best_within(&grid, lon, lat), 0.9);
    }
}
