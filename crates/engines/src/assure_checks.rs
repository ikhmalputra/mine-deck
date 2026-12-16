//! The reference checks of E28–E31, appended to [`crate::reference::checks`].
//! E28's public claim checks (Proof F) are in the main list.

use crate::reference::{Check, Tolerance};
use crate::{closure, imagery, lots, royalty, royalty_audit, watch};

fn exact(engine: &'static str, reference: &'static str, expected: f64, got: f64) -> Check {
    Check {
        engine,
        reference,
        expected,
        got,
        tolerance: Tolerance::Exact,
    }
}

/// The checks.
pub(crate) fn checks() -> Vec<Check> {
    let chain = lots::demo();
    let out_of_balance = |l: &[lots::Lot]| -> Vec<Vec<String>> {
        lots::balance(l)
            .unwrap_or_default()
            .into_iter()
            .filter(|n| !n.balanced())
            .map(|n| n.inputs)
            .collect()
    };
    let mill = vec!["MILL-45".to_string()];
    let leaked = out_of_balance(&lots::leak(&chain, &mill, 2.0));
    // Flagged steps, or -1 if any of them is not the mill.
    let at_mill = if leaked.iter().all(|s| *s == mill) {
        leaked.len() as f64
    } else {
        -1.0
    };
    let widest = imagery::windows()
        .iter()
        .map(|w| (w.s2_ndvi - w.modis_ndvi).abs())
        .reduce(f64::max)
        .unwrap_or(f64::NAN);
    let alerts = watch::alerts(&watch::planted(), "planted");
    let pit_rank = alerts
        .iter()
        .position(|a| a.cells.contains(&(2, 0)))
        .map_or(0.0, |i| i as f64 + 1.0);
    vec![
        exact(
            royalty_audit::ENGINE,
            "Assessment exact to the sen: RM1,234,567.89 of gold at 10% → RM123,456.79",
            12_345_679.0,
            royalty::apply_bp(123_456_789, 1000) as f64,
        ),
        exact(
            lots::ENGINE,
            "Synthetic gold and REE chains close: steps out of balance",
            0.0,
            out_of_balance(&chain).len() as f64,
        ),
        exact(
            lots::ENGINE,
            "Synthetic 2% leak at the mill: one step flagged, at the mill",
            1.0,
            at_mill,
        ),
        Check {
            engine: closure::ENGINE,
            reference: "Yearly Sentinel-2 NDVI against NASA MODIS MOD13Q1, four Pahang windows: largest difference",
            expected: 0.0,
            got: widest,
            tolerance: Tolerance::Abs(0.10),
        },
        exact(
            watch::ENGINE,
            "Synthetic scene: rank of the planted pit with a turbid pond",
            1.0,
            pit_rank,
        ),
        exact(
            watch::ENGINE,
            "Synthetic scene: alerts raised (pit and dry clearing; not replanting or the river)",
            2.0,
            alerts.len() as f64,
        ),
        exact(
            watch::ENGINE,
            "Sentinel-1 radar, four Pahang windows: forest cells flagged within 2018, when little changed",
            0.0,
            watch::radar_check(&imagery::cells(), &imagery::radar()).false_then as f64,
        ),
    ]
}
