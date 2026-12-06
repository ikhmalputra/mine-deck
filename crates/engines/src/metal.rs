//! E20 Oxide to metal: molten-salt electrolysis sizing, and reagent stoichiometry
//! used across the plant engines.
//!
//! - **Method:** charge is n·F/M (3 electrons per Nd³⁺), 557 Ah/kg Nd at 100%
//!   current efficiency. Energy = V × charge ÷ (η × 1000) kWh/kg.
//! - **Reference:** Faraday's law with CODATA 2018 F and IUPAC atomic weights,
//!   exact to 3 significant figures. The default cell voltage is calibrated to
//!   the cited ~8 kWh/kg at 60–70% current efficiency.
//! - **Limits:** cell voltage is a calibrated default, not a modelled one. The
//!   magnet step is a mass-and-price link, not a process model.

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E20 oxide to metal";

/// Faraday constant, C/mol (CODATA 2018, exact by SI definition).
pub const FARADAY_C_PER_MOL: f64 = 96_485.332_12;

/// Standard atomic weights, g/mol (IUPAC).
pub mod atomic_weight {
    /// Neodymium.
    pub const ND: f64 = 144.242;
    /// Praseodymium.
    pub const PR: f64 = 140.907_66;
    /// Oxygen.
    pub const O: f64 = 15.999;
    /// Carbon.
    pub const C: f64 = 12.011;
    /// Hydrogen.
    pub const H: f64 = 1.008;
    /// Nitrogen.
    pub const N: f64 = 14.007;
    /// Sulphur.
    pub const S: f64 = 32.06;
}

/// Default cell voltage, V. Calibrated so that 65% current efficiency gives
/// about 8 kWh/kg Nd, the cited plant figure.
pub const DEFAULT_CELL_VOLTAGE: f64 = 9.3;

/// Charge needed per kg of metal at 100% current efficiency, Ah/kg.
pub fn charge_ah_per_kg(electrons: f64, molar_mass_g_mol: f64) -> f64 {
    electrons * FARADAY_C_PER_MOL / molar_mass_g_mol * 1000.0 / 3600.0
}

/// Charge per kg of Nd metal at 100% current efficiency, Ah/kg.
pub fn nd_charge_ah_per_kg() -> f64 {
    charge_ah_per_kg(3.0, atomic_weight::ND)
}

/// Energy per kg of metal, kWh/kg, at cell voltage `volts` and current
/// efficiency `efficiency` (0–1].
pub fn energy_kwh_per_kg(volts: f64, charge_ah_kg: f64, efficiency: f64) -> f64 {
    volts * charge_ah_kg / (efficiency * 1000.0)
}

/// Mass fraction of metal in a sesquioxide M₂O₃.
pub fn metal_fraction_in_sesquioxide(metal_g_mol: f64) -> f64 {
    2.0 * metal_g_mol / (2.0 * metal_g_mol + 3.0 * atomic_weight::O)
}

/// Moles of oxalic acid per mole of trivalent REE: RE₂(C₂O₄)₃ gives 3/2.
pub const OXALATE_MOL_PER_MOL_REE: f64 = 1.5;

/// Mass ratio of SO₂ to CN⁻ for SO₂/air cyanide destruction (1:1 molar), g/g.
pub fn so2_per_cn_g_per_g() -> f64 {
    let so2 = atomic_weight::S + 2.0 * atomic_weight::O;
    let cn = atomic_weight::C + atomic_weight::N;
    so2 / cn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faraday_gives_557_ah_per_kg_nd() {
        assert_eq!(format!("{:.0}", nd_charge_ah_per_kg()), "557");
    }

    #[test]
    fn nd2o3_is_85_7_percent_nd() {
        assert_eq!(
            format!(
                "{:.1}",
                100.0 * metal_fraction_in_sesquioxide(atomic_weight::ND)
            ),
            "85.7"
        );
    }

    #[test]
    fn default_voltage_lands_near_8_kwh_per_kg() {
        for eta in [0.60, 0.65, 0.70] {
            let e = energy_kwh_per_kg(DEFAULT_CELL_VOLTAGE, nd_charge_ah_per_kg(), eta);
            assert!((7.0..=9.0).contains(&e), "{eta}: {e}");
        }
    }

    #[test]
    fn reagent_ratios() {
        assert_eq!(format!("{:.2}", so2_per_cn_g_per_g()), "2.46");
        assert_eq!(OXALATE_MOL_PER_MOL_REE, 1.5);
    }
}
