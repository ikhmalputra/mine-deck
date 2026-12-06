//! E17 gold plant: a steady-state mass balance for crush, grind, gravity,
//! cyanide leach (CIL), detox and the gold room.
//!
//! The balance is exact arithmetic on the inputs: tonnes in equal tonnes out,
//! gold in equals gold recovered plus gold to tailings. Recoveries and reagent
//! rates are inputs, not predictions; the deck shows each as an assumption
//! until testwork for the deposit supplies it. Grinding energy comes from E16
//! (Bond), and the SO₂ demand of detox from E20's SO₂ : CN⁻ ratio.

use crate::{comminution, metal};

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E17 gold plant";

/// Grams in one troy ounce (exact by definition).
pub const GRAMS_PER_TROY_OZ: f64 = 31.103_476_8;

/// Hours in a year.
pub const HOURS_PER_YEAR: f64 = 8760.0;

/// Plant settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    /// Ore milled per year, dry tonnes.
    pub tonnes_per_year: f64,
    /// Head grade, g/t Au.
    pub head_grade: f64,
    /// Share of the year the mill runs (0–1).
    pub availability: f64,
    /// Bond ball-mill work index, kWh/t.
    pub bond_wi: f64,
    /// Feed 80% passing size, µm.
    pub f80_um: f64,
    /// Grind 80% passing size, µm.
    pub p80_um: f64,
    /// Share of the gold the gravity circuit recovers (0–1).
    pub gravity_recovery: f64,
    /// Share of the gravity tail's gold the leach recovers (0–1).
    pub leach_recovery: f64,
    /// Sodium cyanide used, kg per tonne milled.
    pub nacn_kg_t: f64,
    /// Lime used, kg per tonne milled.
    pub lime_kg_t: f64,
    /// Weak-acid-dissociable cyanide in the leach tail solution, mg/L.
    pub tail_cn_mg_l: f64,
    /// Solids in the tailings slurry, by mass (0–1).
    pub tail_solids: f64,
}

impl Default for Plant {
    fn default() -> Self {
        Plant {
            tonnes_per_year: 1_000_000.0,
            head_grade: 1.5,
            availability: 0.92,
            bond_wi: 14.0,
            f80_um: 2000.0,
            p80_um: 75.0,
            gravity_recovery: 0.30,
            leach_recovery: 0.88,
            nacn_kg_t: 0.6,
            lime_kg_t: 1.5,
            tail_cn_mg_l: 150.0,
            tail_solids: 0.45,
        }
    }
}

/// One stream in the balance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stream {
    /// Dry solids, t/year.
    pub tonnes: f64,
    /// Gold, g/year.
    pub gold_g: f64,
}

impl Stream {
    /// Grade, g/t.
    pub fn grade(&self) -> f64 {
        if self.tonnes > 0.0 {
            self.gold_g / self.tonnes
        } else {
            0.0
        }
    }

    /// Gold, troy oz/year.
    pub fn oz(&self) -> f64 {
        self.gold_g / GRAMS_PER_TROY_OZ
    }
}

/// The plant's balance for one year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balance {
    /// Mill feed.
    pub feed: Stream,
    /// Gravity concentrate (gold only; its mass is taken as negligible).
    pub gravity: Stream,
    /// Leach feed (the gravity tail).
    pub leach_feed: Stream,
    /// Gold loaded and stripped from carbon.
    pub leach_gold: Stream,
    /// Tailings.
    pub tailings: Stream,
    /// Overall recovery (0–1).
    pub recovery: f64,
    /// Mill throughput while running, t/h.
    pub tph: f64,
    /// Grinding energy, kWh/t (Bond, E16).
    pub grind_kwh_t: f64,
    /// Grinding power draw while running, kW.
    pub grind_kw: f64,
    /// Grinding energy, MWh/year.
    pub grind_mwh_y: f64,
    /// Sodium cyanide, t/year.
    pub nacn_t_y: f64,
    /// Lime, t/year.
    pub lime_t_y: f64,
    /// Water in the tailings slurry, m³/year.
    pub tail_water_m3_y: f64,
    /// WAD cyanide reaching detox, t/year.
    pub tail_cn_t_y: f64,
    /// SO₂ needed to destroy it (1 : 1 molar), t/year.
    pub so2_t_y: f64,
}

/// Errors from the balance.
#[derive(Debug, Clone, PartialEq)]
pub enum PlantError {
    /// A share is outside 0–1, or a rate is negative.
    OutOfRange(&'static str),
    /// From the comminution engine.
    Comminution(comminution::ComminutionError),
}

/// Solve the balance.
pub fn balance(p: &Plant) -> Result<Balance, PlantError> {
    for (name, v) in [
        ("availability", p.availability),
        ("gravity_recovery", p.gravity_recovery),
        ("leach_recovery", p.leach_recovery),
        ("tail_solids", p.tail_solids),
    ] {
        if !(0.0..=1.0).contains(&v) {
            return Err(PlantError::OutOfRange(name));
        }
    }
    if p.tail_solids == 0.0 || p.availability == 0.0 {
        return Err(PlantError::OutOfRange(
            "tail_solids or availability is zero",
        ));
    }
    for (name, v) in [
        ("tonnes_per_year", p.tonnes_per_year),
        ("head_grade", p.head_grade),
        ("nacn_kg_t", p.nacn_kg_t),
        ("lime_kg_t", p.lime_kg_t),
        ("tail_cn_mg_l", p.tail_cn_mg_l),
    ] {
        if !(v.is_finite() && v >= 0.0) {
            return Err(PlantError::OutOfRange(name));
        }
    }
    let grind = comminution::bond_specific_energy(p.bond_wi, p.f80_um, p.p80_um, 1.0)
        .map_err(PlantError::Comminution)?;
    let t = p.tonnes_per_year;
    let feed = Stream {
        tonnes: t,
        gold_g: t * p.head_grade,
    };
    let gravity = Stream {
        tonnes: 0.0,
        gold_g: feed.gold_g * p.gravity_recovery,
    };
    let leach_feed = Stream {
        tonnes: t,
        gold_g: feed.gold_g - gravity.gold_g,
    };
    let leach_gold = Stream {
        tonnes: 0.0,
        gold_g: leach_feed.gold_g * p.leach_recovery,
    };
    let tailings = Stream {
        tonnes: t,
        gold_g: leach_feed.gold_g - leach_gold.gold_g,
    };
    let recovered = gravity.gold_g + leach_gold.gold_g;
    let tph = t / (HOURS_PER_YEAR * p.availability);
    // Water with the tailings: solids / share − solids, at 1 t/m³.
    let water = t / p.tail_solids - t;
    let tail_cn_t_y = water * p.tail_cn_mg_l * 1e-6; // m³ × mg/L = g; /1e6 → t
    Ok(Balance {
        feed,
        gravity,
        leach_feed,
        leach_gold,
        tailings,
        recovery: if feed.gold_g > 0.0 {
            recovered / feed.gold_g
        } else {
            0.0
        },
        tph,
        grind_kwh_t: grind,
        grind_kw: comminution::mill_power_kw(grind, tph),
        grind_mwh_y: grind * t / 1000.0,
        nacn_t_y: p.nacn_kg_t * t / 1000.0,
        lime_t_y: p.lime_kg_t * t / 1000.0,
        tail_water_m3_y: water,
        tail_cn_t_y,
        so2_t_y: tail_cn_t_y * metal::so2_per_cn_g_per_g(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_and_tonnes_balance() {
        let b = balance(&Plant::default()).unwrap();
        let out = b.gravity.gold_g + b.leach_gold.gold_g + b.tailings.gold_g;
        assert!((out - b.feed.gold_g).abs() < 1e-6);
        assert_eq!(b.tailings.tonnes, b.feed.tonnes);
        // 0.30 + 0.70 × 0.88 = 0.916.
        assert!((b.recovery - 0.916).abs() < 1e-12);
    }

    #[test]
    fn troy_ounce() {
        let s = Stream {
            tonnes: 1.0,
            gold_g: GRAMS_PER_TROY_OZ,
        };
        assert!((s.oz() - 1.0).abs() < 1e-15);
    }

    #[test]
    fn water_and_cyanide() {
        let p = Plant {
            tonnes_per_year: 1000.0,
            tail_solids: 0.5,
            tail_cn_mg_l: 100.0,
            ..Plant::default()
        };
        let b = balance(&p).unwrap();
        assert!((b.tail_water_m3_y - 1000.0).abs() < 1e-9);
        assert!((b.tail_cn_t_y - 0.1).abs() < 1e-12);
    }

    #[test]
    fn rejects_a_share_above_one() {
        let p = Plant {
            leach_recovery: 1.2,
            ..Plant::default()
        };
        assert_eq!(balance(&p), Err(PlantError::OutOfRange("leach_recovery")));
    }
}
