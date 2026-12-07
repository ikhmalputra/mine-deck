//! E24 royalty: rate rows as data, assessed exactly to the sen.
//!
//! Money is held as integer sen (1 RM = 100 sen) and rates as basis points,
//! so an assessment is exact and reproducible. Rounding is half up, once, on
//! the final amount.
//!
//! - **Rate types:** flat ad valorem; a rate chosen by price band; "higher of
//!   invoice or reference price"; gazetted changes by effective date.
//! - **References:** test vectors for each rate type, exact to the sen; Perak's
//!   RM111 m REE royalty at 12% on 31,171.67 t reproduces its implied value.
//! - **Limits:** royalty rates by mineral are not public. Each row carries its
//!   source and stays "PMC to confirm" until PMC legal signs it.

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E24 royalty";

/// A calendar date, compared as (year, month, day).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// Year.
    pub y: i32,
    /// Month, 1–12.
    pub m: u8,
    /// Day, 1–31.
    pub d: u8,
}

/// How a rate is chosen.
#[derive(Debug, Clone, PartialEq)]
pub enum RateRule {
    /// One rate on the value.
    Flat {
        /// Rate in basis points (1200 = 12%).
        bp: u32,
    },
    /// The rate of the band the unit reference price falls in. Bands are
    /// `(upper bound exclusive in sen per unit, bp)` in rising order; the last
    /// band's bound is ignored.
    PriceBanded {
        /// The bands.
        bands: Vec<(i64, u32)>,
    },
}

/// One row of a jurisdiction pack's royalty table.
#[derive(Debug, Clone, PartialEq)]
pub struct RateRow {
    /// Mineral the row applies to.
    pub mineral: String,
    /// First day the row applies.
    pub effective_from: Date,
    /// The rule.
    pub rule: RateRule,
    /// If true, the base is the higher of invoice and reference value.
    pub higher_of_invoice_or_reference: bool,
    /// Where the row comes from.
    pub source: String,
    /// "PMC to confirm" until signed by PMC legal.
    pub confirmed: bool,
}

/// One sale or removal to assess.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Removal {
    /// Date of removal.
    pub date: Date,
    /// Quantity in the unit the prices are quoted in.
    pub quantity: f64,
    /// Invoice value, sen.
    pub invoice_sen: i64,
    /// Reference price, sen per unit.
    pub reference_price_sen: i64,
}

/// The assessed royalty with the row used.
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    /// Index of the row applied.
    pub row: usize,
    /// Value the rate was applied to, sen.
    pub base_sen: i64,
    /// Rate applied, basis points.
    pub bp: u32,
    /// Royalty due, sen.
    pub amount_sen: i64,
}

/// Royalty in sen on a base in sen at a rate in basis points, half up.
pub fn apply_bp(base_sen: i64, bp: u32) -> i64 {
    let num = i128::from(base_sen) * i128::from(bp);
    ((num + 5_000) / 10_000) as i64
}

/// Assess a removal against a mineral's rows: the latest row in effect on the
/// removal date. `None` if no row is in effect.
pub fn assess(rows: &[RateRow], mineral: &str, r: &Removal) -> Option<Assessment> {
    let (i, row) = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.mineral == mineral && row.effective_from <= r.date)
        .max_by_key(|(_, row)| row.effective_from)?;
    let reference_sen = (r.quantity * r.reference_price_sen as f64).round() as i64;
    let base_sen = if row.higher_of_invoice_or_reference {
        r.invoice_sen.max(reference_sen)
    } else {
        r.invoice_sen
    };
    let bp = match &row.rule {
        RateRule::Flat { bp } => *bp,
        RateRule::PriceBanded { bands } => bands
            .iter()
            .find(|(upper, _)| r.reference_price_sen < *upper)
            .or(bands.last())
            .map(|(_, bp)| *bp)?,
    };
    Some(Assessment {
        row: i,
        base_sen,
        bp,
        amount_sen: apply_bp(base_sen, bp),
    })
}

/// The value a royalty implies at a flat rate, sen: amount ÷ rate.
pub fn implied_value_sen(amount_sen: i64, bp: u32) -> f64 {
    amount_sen as f64 * 10_000.0 / f64::from(bp)
}

#[cfg(test)]
mod tests {
    use super::*;

    const D0: Date = Date {
        y: 2020,
        m: 1,
        d: 1,
    };
    const D1: Date = Date {
        y: 2025,
        m: 7,
        d: 1,
    };

    fn row(from: Date, rule: RateRule, higher: bool) -> RateRow {
        RateRow {
            mineral: "gold".into(),
            effective_from: from,
            rule,
            higher_of_invoice_or_reference: higher,
            source: "test vector".into(),
            confirmed: false,
        }
    }

    fn removal(date: Date, invoice_sen: i64, ref_price: i64) -> Removal {
        Removal {
            date,
            quantity: 10.0,
            invoice_sen,
            reference_price_sen: ref_price,
        }
    }

    #[test]
    fn flat_rate_rounds_half_up_to_the_sen() {
        assert_eq!(apply_bp(12_345, 500), 617); // 617.25
        assert_eq!(apply_bp(12_350, 500), 618); // 617.5
        let rows = [row(D0, RateRule::Flat { bp: 500 }, false)];
        let a = assess(&rows, "gold", &removal(D1, 1_000_001, 0)).unwrap();
        assert_eq!(a.amount_sen, 50_000); // 50,000.05 sen
    }

    #[test]
    fn gazetted_change_applies_from_its_date() {
        let rows = [
            row(D0, RateRule::Flat { bp: 500 }, false),
            row(D1, RateRule::Flat { bp: 800 }, false),
        ];
        let before = Date {
            y: 2025,
            m: 6,
            d: 30,
        };
        assert_eq!(
            assess(&rows, "gold", &removal(before, 100_000, 0))
                .unwrap()
                .amount_sen,
            5_000
        );
        assert_eq!(
            assess(&rows, "gold", &removal(D1, 100_000, 0))
                .unwrap()
                .amount_sen,
            8_000
        );
        assert_eq!(
            assess(
                &rows,
                "gold",
                &removal(
                    Date {
                        y: 2019,
                        m: 1,
                        d: 1
                    },
                    1,
                    0
                )
            ),
            None
        );
    }

    #[test]
    fn price_band_picks_the_band_of_the_reference_price() {
        let rule = RateRule::PriceBanded {
            bands: vec![(100_00, 300), (200_00, 500), (0, 700)],
        };
        let rows = [row(D0, rule, false)];
        assert_eq!(
            assess(&rows, "gold", &removal(D1, 10_000, 99_99))
                .unwrap()
                .bp,
            300
        );
        assert_eq!(
            assess(&rows, "gold", &removal(D1, 10_000, 100_00))
                .unwrap()
                .bp,
            500
        );
        assert_eq!(
            assess(&rows, "gold", &removal(D1, 10_000, 900_00))
                .unwrap()
                .bp,
            700
        );
    }

    #[test]
    fn higher_of_invoice_or_reference() {
        let rows = [row(D0, RateRule::Flat { bp: 1000 }, true)];
        // 10 units at RM50 reference = RM500 > RM400 invoice.
        let a = assess(&rows, "gold", &removal(D1, 400_00, 50_00)).unwrap();
        assert_eq!(a.base_sen, 500_00);
        assert_eq!(a.amount_sen, 50_00);
        let b = assess(&rows, "gold", &removal(D1, 600_00, 50_00)).unwrap();
        assert_eq!(b.base_sen, 600_00);
    }

    #[test]
    fn perak_ree_royalty_implies_value_per_tonne() {
        // RM111 m at 12% on 31,171.67 t (public record, POC report).
        let value_rm = implied_value_sen(111_000_000_00, 1200) / 100.0;
        assert_eq!(value_rm, 925_000_000.0);
        let per_t = value_rm / 31_171.67;
        assert_eq!(format!("{per_t:.2}"), "29674.38");
    }
}
