//! E16 Comminution: grinding energy by Bond's law.
//!
//! - **Method:** W = 10 · Wi · (1/√P80 − 1/√F80), times the product of the
//!   standard efficiency factors (Rowland's EF1–EF8), which the caller supplies.
//! - **Reference:** the worked example Wi 16.5 kWh/t, F80 2,000 µm, P80 75 µm
//!   gives 15.4 kWh/t (exact to 3 significant figures).
//! - **Limits:** no SAG model at screening grade. Wi is a block attribute, never
//!   a deposit constant.

/// Engine ID and version stamped on every output.
pub const ENGINE: &str = "E16 comminution";

/// Errors from the comminution engine.
#[derive(Debug, Clone, PartialEq)]
pub enum ComminutionError {
    /// A size or work index was not a positive, finite number.
    NotPositive(&'static str),
    /// The product is not finer than the feed.
    ProductNotFinerThanFeed,
}

/// Specific grinding energy in kWh per tonne by Bond's law.
///
/// `wi` is the Bond work index in kWh/t; `f80_um` and `p80_um` are the 80%
/// passing sizes of feed and product in micrometres; `efficiency_factor` is
/// the product of the applicable correction factors (1.0 for none).
pub fn bond_specific_energy(
    wi: f64,
    f80_um: f64,
    p80_um: f64,
    efficiency_factor: f64,
) -> Result<f64, ComminutionError> {
    for (name, v) in [
        ("wi", wi),
        ("f80_um", f80_um),
        ("p80_um", p80_um),
        ("efficiency_factor", efficiency_factor),
    ] {
        if !(v.is_finite() && v > 0.0) {
            return Err(ComminutionError::NotPositive(name));
        }
    }
    if p80_um >= f80_um {
        return Err(ComminutionError::ProductNotFinerThanFeed);
    }
    Ok(10.0 * wi * (1.0 / p80_um.sqrt() - 1.0 / f80_um.sqrt()) * efficiency_factor)
}

/// Mill power draw in kW for a throughput in dry tonnes per hour.
pub fn mill_power_kw(specific_energy_kwh_t: f64, throughput_tph: f64) -> f64 {
    specific_energy_kwh_t * throughput_tph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worked_example_gives_15_4() {
        let w = bond_specific_energy(16.5, 2000.0, 75.0, 1.0).unwrap();
        assert_eq!(format!("{w:.1}"), "15.4");
    }

    #[test]
    fn finer_product_needs_more_energy() {
        let mut last = 0.0;
        for p80 in [150.0, 106.0, 75.0, 53.0, 38.0] {
            let w = bond_specific_energy(14.0, 2000.0, p80, 1.0).unwrap();
            assert!(w > last);
            last = w;
        }
    }

    #[test]
    fn bad_inputs_are_refused() {
        assert_eq!(
            bond_specific_energy(16.5, 75.0, 2000.0, 1.0),
            Err(ComminutionError::ProductNotFinerThanFeed)
        );
        assert_eq!(
            bond_specific_energy(-1.0, 2000.0, 75.0, 1.0),
            Err(ComminutionError::NotPositive("wi"))
        );
    }
}
