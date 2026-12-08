//! The invented part of the sample: the operator's returns for three months
//! of mining on the sample district's drilled ground. The ground, its gold
//! and its clay come from the district (`sample.rs`, E45); the returns are
//! invented, and the screens that show them say so.

use mine_deck_engines::district::District;
use mine_deck_platform::SplitMix64;

use crate::store::{fmt_cell, Table};

/// Every invented table, for a district drilled on `target`.
pub fn tables(d: &District, target: (f64, f64)) -> Vec<Table> {
    operations(d, target)
}

/// Three months of mining on the drilled ground: the month-end surveys, the
/// operator's returns and the disturbed ground. Planted for the deck to catch:
/// October reports 20% fewer tonnes than left the pit, and the mill gets 12%
/// less grade than grade control found.
fn operations(d: &District, target: (f64, f64)) -> Vec<Table> {
    let mut rng = SplitMix64::new(20_261_207);
    let mut survey = Table::new(
        "pit_survey",
        "Pit surveys on a 10 m grid; each label is the month it closes",
        &["survey", "x", "y", "z"],
    );
    let mut returns = Table::new(
        "monthly_returns",
        "The operator's monthly return: tonnes and g/t; model_t and model_g if they have a model",
        &[
            "month",
            "moved_t",
            "model_t",
            "model_g",
            "gc_t",
            "gc_g",
            "to_stock_t",
            "to_stock_g",
            "from_stock_t",
            "from_stock_g",
            "mill_t",
            "mill_g",
        ],
    );
    // A trench pit along the drilled shear, centred where the holes are, with
    // 45° walls. It was pre-stripped to just above the shoot before August.
    let s = crate::sample::nearest_shear(d, target.0, target.1);
    let (centre, _) = s.frame(target.0, target.1);
    let top = d
        .shoots
        .iter()
        .filter(|sh| d.shears[sh.shear] == s)
        .map(|sh| sh.top)
        .fold(f64::INFINITY, f64::min);
    let pre = if top.is_finite() {
        (top - 4.0).max(0.0)
    } else {
        0.0
    };
    let dig = |x: f64, y: f64, floor: f64| {
        let (along, across) = s.frame(x, y);
        floor
            .min(100.0 - (along - centre).abs())
            .min(45.0 - (across - 8.0).abs())
            .max(0.0)
    };
    let months = [
        ("2026-08", pre + 4.0),
        ("2026-09", pre + 10.0),
        ("2026-10", pre + 16.0),
        ("2026-11", pre + 22.0),
    ];
    let (cx, cy) = s.at(centre, 8.0);
    let points: Vec<(f64, f64)> = (0..26 * 24)
        .map(|n| {
            (
                (cx - 125.0 + 10.0 * f64::from(n % 26)).round(),
                (cy - 115.0 + 10.0 * f64::from(n / 26)).round(),
            )
        })
        .collect();
    for (k, &(label, floor)) in months.iter().enumerate() {
        for &(x, y) in &points {
            let z = d.surface(x, y) - dig(x, y, floor) + 0.04 * rng.next_normal();
            survey.push(vec![
                label.into(),
                fmt_cell(x),
                fmt_cell(y),
                format!("{z:.2}"),
            ]);
        }
        if k == 0 {
            continue;
        }
        // The month's ground, metre by metre, at its true grade.
        let (mut moved, mut ore, mut metal) = (0.0, 0.0, 0.0);
        for &(x, y) in &points {
            // 100 m² per point, split into 2 m squares for the pit walls.
            for i in 0..25 {
                let px = x - 4.0 + 2.0 * f64::from(i % 5);
                let py = y - 4.0 + 2.0 * f64::from(i / 5);
                let (mut dd, to) = (dig(px, py, months[k - 1].1), dig(px, py, floor));
                while dd < to {
                    let h = (to - dd).min(1.0);
                    let t = 4.0 * h * 2.6;
                    let g = d.grade(px, py, dd + h / 2.0);
                    moved += t;
                    if g >= 0.5 {
                        ore += t;
                        metal += t * g;
                    }
                    dd += h;
                }
            }
        }
        let noise = |rng: &mut SplitMix64, sd: f64| 1.0 + sd * rng.next_normal();
        let gc_t = ore * noise(&mut rng, 0.01);
        let gc_g = metal / ore * noise(&mut rng, 0.02);
        let stock_t = 0.1 * gc_t;
        let reclaim_t = 0.05 * gc_t;
        let (stock_g, reclaim_g) = (0.8 * gc_g, 0.8 * gc_g);
        let delivered_t = gc_t - stock_t + reclaim_t;
        let delivered_g = (gc_t * gc_g - stock_t * stock_g + reclaim_t * reclaim_g) / delivered_t;
        let reported = if label == "2026-10" { 0.8 } else { 1.0 };
        returns.push(vec![
            label.into(),
            format!("{:.0}", moved * reported * noise(&mut rng, 0.01)),
            String::new(),
            String::new(),
            format!("{gc_t:.0}"),
            format!("{gc_g:.2}"),
            format!("{stock_t:.0}"),
            format!("{stock_g:.2}"),
            format!("{reclaim_t:.0}"),
            format!("{reclaim_g:.2}"),
            format!("{:.0}", delivered_t * noise(&mut rng, 0.01)),
            format!("{:.2}", delivered_g * 0.88 * noise(&mut rng, 0.01)),
        ]);
    }
    let mut ground = Table::new(
        "disturbance",
        "Disturbed ground by tenement; a blank rate takes the Western Australian one",
        &["tenement", "item", "wa_category", "hectares", "rate_usd_ha"],
    );
    for (item, category, hectares) in [
        ("Open pit above water table", "C", "18"),
        ("Waste dump, class 1", "A", "40"),
        ("Tailings facility, class 1", "A", "35"),
        ("Plant site", "B", "8"),
        ("Roads and camp", "C", "16"),
    ] {
        ground.push(vec![
            "ML-DEMO".into(),
            item.into(),
            category.into(),
            hectares.into(),
            String::new(),
        ]);
    }
    let mut plan = Table::new(
        "closure_plan",
        "Monitoring, indirect costs and security held, by tenement",
        &[
            "tenement",
            "monitoring_years",
            "monitoring_usd_year",
            "indirect_pct",
            "assurance_usd",
            "aud_usd",
        ],
    );
    plan.push(
        ["ML-DEMO", "10", "120000", "30", "2000000", "0.65"]
            .map(String::from)
            .to_vec(),
    );
    vec![returns, survey, ground, plan]
}

/// Columns of each rare earth (as oxide, ppm) in the auger table.
pub fn ree_columns() -> Vec<String> {
    mine_deck_engines::ree::ELEMENTS
        .iter()
        .map(|e| format!("{e}_ppm"))
        .collect()
}
