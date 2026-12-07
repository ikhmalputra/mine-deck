//! E26 monthly return and F-factors, as Parker (2012) defines them:
//!
//! - F1 = grade control ÷ resource model, over the same mined volume;
//! - F2 = received at the mill ÷ delivered to the mill, where delivered is
//!   grade control less what went to stockpile plus what was reclaimed;
//! - F3 = F1 × F2, for tonnes, grade and metal.
//!
//! Without grade control (a minimum return) only F3 exists: the mill, put back
//! for stockpile movements, against the model.
//!
//! Ranges come from 2,000 seeded draws that move each measured tonnage and
//! grade by its stated error. The model is the prediction under test, so it is
//! not moved.
//!
//! - **Reference:** Parker, Mining Technology 121(3), Table 9 (Antamina,
//!   2003–2004): every published factor within ±0.01.
//! - **Limits:** each month's errors are drawn on their own, so ranges narrow
//!   with more months. A bias that repeats every month (a miscalibrated
//!   weightometer or sampler) does not average out and is not in the range.
//!   No public source shows a state auditing royalties with F-factors; that
//!   use is the deck's own.

use mine_deck_platform::SplitMix64;

use crate::economics::percentile;
use crate::estimate::Blocks;
use crate::volumes::Paired;

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E26 monthly return and F-factors";

const DRAWS: usize = 2000;

/// Tonnes and the metal in them. Metal is tonnes × grade, in the grade's unit.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Parcel {
    /// Tonnes.
    pub tonnes: f64,
    /// Tonnes × grade.
    pub metal: f64,
}

impl Parcel {
    /// A parcel at a grade.
    pub fn new(tonnes: f64, grade: f64) -> Parcel {
        Parcel {
            tonnes,
            metal: tonnes * grade,
        }
    }

    /// Mean grade; 0 for no tonnes.
    pub fn grade(&self) -> f64 {
        if self.tonnes == 0.0 {
            0.0
        } else {
            self.metal / self.tonnes
        }
    }

    fn plus(self, o: Parcel) -> Parcel {
        Parcel {
            tonnes: self.tonnes + o.tonnes,
            metal: self.metal + o.metal,
        }
    }

    fn less(self, o: Parcel) -> Parcel {
        Parcel {
            tonnes: self.tonnes - o.tonnes,
            metal: self.metal - o.metal,
        }
    }
}

/// One return: a month, or several added together.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Period {
    /// What the resource model held in the ground that was mined.
    pub model: Parcel,
    /// What grade control found there. `None` on a minimum return.
    pub grade_control: Option<Parcel>,
    /// Ore put on stockpile.
    pub to_stock: Parcel,
    /// Ore reclaimed from stockpile.
    pub from_stock: Parcel,
    /// What the mill measured as received.
    pub mill: Parcel,
}

/// Add periods. Grade control survives only if every period has it.
pub fn total(periods: &[Period]) -> Period {
    let mut t = Period {
        grade_control: (!periods.is_empty()).then(Parcel::default),
        ..Period::default()
    };
    for p in periods {
        t.model = t.model.plus(p.model);
        t.grade_control = t.grade_control.zip(p.grade_control).map(|(a, b)| a.plus(b));
        t.to_stock = t.to_stock.plus(p.to_stock);
        t.from_stock = t.from_stock.plus(p.from_stock);
        t.mill = t.mill.plus(p.mill);
    }
    t
}

/// One reconciliation factor.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Factor {
    /// Tonnes ratio.
    pub tonnes: f64,
    /// Grade ratio.
    pub grade: f64,
    /// Metal ratio.
    pub metal: f64,
}

/// F1, F2 and F3; `None` where the return cannot give one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Factors {
    /// Grade control against the model.
    pub f1: Option<Factor>,
    /// Mill against what was delivered to it.
    pub f2: Option<Factor>,
    /// Mill against the model.
    pub f3: Option<Factor>,
}

fn ratio(a: Parcel, b: Parcel) -> Option<Factor> {
    (b.tonnes > 0.0 && b.metal > 0.0 && a.tonnes > 0.0).then(|| Factor {
        tonnes: a.tonnes / b.tonnes,
        grade: a.grade() / b.grade(),
        metal: a.metal / b.metal,
    })
}

/// The factors of one period.
pub fn factors(p: &Period) -> Factors {
    match p.grade_control {
        Some(gc) => {
            let delivered = gc.less(p.to_stock).plus(p.from_stock);
            let f1 = ratio(gc, p.model);
            let f2 = ratio(p.mill, delivered);
            let f3 = f1.zip(f2).map(|(a, b)| Factor {
                tonnes: a.tonnes * b.tonnes,
                grade: a.grade * b.grade,
                metal: a.metal * b.metal,
            });
            Factors { f1, f2, f3 }
        }
        None => Factors {
            f3: ratio(p.mill.plus(p.to_stock).less(p.from_stock), p.model),
            ..Factors::default()
        },
    }
}

/// Measurement error of each tonnage and grade, one standard deviation, as a
/// fraction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errors {
    /// Of tonnes.
    pub tonnes: f64,
    /// Of grade.
    pub grade: f64,
}

/// The 5th and 95th percentile of each factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bands {
    /// 5th percentile.
    pub lo: Factors,
    /// 95th percentile.
    pub hi: Factors,
}

/// 90% ranges on the factors of the periods added up, from measurement error
/// drawn separately for every period.
pub fn bands(periods: &[Period], e: Errors, seed: u64) -> Bands {
    let mut rng = SplitMix64::new(seed);
    let draws: Vec<Factors> = (0..DRAWS)
        .map(|_| {
            let mut moved = |q: Parcel| {
                let t = q.tonnes * (1.0 + e.tonnes * rng.next_normal());
                Parcel::new(t, q.grade() * (1.0 + e.grade * rng.next_normal()))
            };
            let drawn: Vec<Period> = periods
                .iter()
                .map(|p| Period {
                    model: p.model,
                    grade_control: p.grade_control.map(&mut moved),
                    to_stock: moved(p.to_stock),
                    from_stock: moved(p.from_stock),
                    mill: moved(p.mill),
                })
                .collect();
            factors(&total(&drawn))
        })
        .collect();
    let at = |q: f64| {
        let one = |pick: fn(&Factors) -> Option<Factor>| {
            let v: Vec<Factor> = draws.iter().filter_map(pick).collect();
            let of = |field: fn(&Factor) -> f64| {
                let mut x: Vec<f64> = v.iter().map(field).collect();
                x.sort_by(f64::total_cmp);
                percentile(&x, q)
            };
            (!v.is_empty()).then(|| Factor {
                tonnes: of(|f| f.tonnes),
                grade: of(|f| f.grade),
                metal: of(|f| f.metal),
            })
        };
        Factors {
            f1: one(|f| f.f1),
            f2: one(|f| f.f2),
            f3: one(|f| f.f3),
        }
    };
    Bands {
        lo: at(0.05),
        hi: at(0.95),
    }
}

/// What the block model holds between two surveys.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Depletion {
    /// Material at or above the cut-off, grade in g/t.
    pub ore: Parcel,
    /// All the volume removed, m³.
    pub volume: f64,
    /// Of that, volume the model gives no grade to (counted as waste), m³.
    pub unestimated: f64,
}

/// Deplete the block model by the ground removed between two surveys: each
/// survey cell is a column, cut through the blocks it passes. Ground filled
/// back in is ignored. A block model drops a block whose centre is above the
/// ground, so the rock in it takes the grade of the block below.
pub fn depletion(
    p: &Paired,
    blocks: &Blocks,
    grades: &[Option<f64>],
    density: f64,
    cutoff: f64,
) -> Depletion {
    let mut d = Depletion::default();
    for c in &p.cells {
        if c.before <= c.after {
            continue;
        }
        let height = c.before - c.after;
        d.volume += height * p.area;
        let (i, j) = (
            ((c.x - blocks.x0) / blocks.dx).floor(),
            ((c.y - blocks.y0) / blocks.dy).floor(),
        );
        let mut estimated = 0.0;
        if i >= 0.0 && j >= 0.0 && (i as usize) < blocks.nx && (j as usize) < blocks.ny {
            let grade = |k: usize| {
                (k < blocks.nz).then(|| grades[blocks.index(i as usize, j as usize, k)])?
            };
            let top = (0..blocks.nz).rev().find(|&k| grade(k).is_some());
            for k in 0..=blocks.nz {
                let bottom = blocks.z0 + k as f64 * blocks.dz;
                let overlap = c.before.min(bottom + blocks.dz) - c.after.max(bottom);
                let g = grade(k).or_else(|| grade(top.filter(|t| t + 1 == k)?));
                let Some(g) = g.filter(|_| overlap > 0.0) else {
                    continue;
                };
                estimated += overlap;
                if g >= cutoff {
                    d.ore = d.ore.plus(Parcel::new(overlap * p.area * density, g));
                }
            }
        }
        d.unestimated += (height - estimated) * p.area;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::volumes::Cell;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    fn month(model: Parcel, gc: Parcel, mill: Parcel) -> Period {
        Period {
            model,
            grade_control: Some(gc),
            mill,
            ..Period::default()
        }
    }

    #[test]
    fn stockpiles_change_what_was_delivered() {
        let p = Period {
            to_stock: Parcel::new(20.0, 1.0),
            from_stock: Parcel::new(10.0, 3.0),
            ..month(
                Parcel::new(100.0, 2.0),
                Parcel::new(100.0, 2.0),
                Parcel::new(90.0, 2.1),
            )
        };
        let f2 = factors(&p).f2.unwrap();
        // Delivered 90 t holding 200 - 20 + 30 = 210; received 90 t holding 189.
        assert!(near(f2.tonnes, 1.0) && near(f2.metal, 0.9) && near(f2.grade, 0.9));
    }

    #[test]
    fn a_minimum_return_gives_only_f3_with_stockpiles_put_back() {
        let p = Period {
            model: Parcel::new(100.0, 2.0),
            to_stock: Parcel::new(20.0, 1.0),
            mill: Parcel::new(70.0, 2.0),
            ..Period::default()
        };
        let f = factors(&p);
        assert!(f.f1.is_none() && f.f2.is_none());
        assert!(near(f.f3.unwrap().tonnes, 0.9) && near(f.f3.unwrap().metal, 0.8));
    }

    #[test]
    fn nothing_to_divide_by_gives_no_factor() {
        let p = month(Parcel::default(), Parcel::default(), Parcel::new(10.0, 1.0));
        assert_eq!(factors(&p), Factors::default());
    }

    #[test]
    fn months_add_and_f3_is_f1_times_f2_for_any_return() {
        let mut rng = SplitMix64::new(26);
        let mut parcel = |scale: f64| {
            Parcel::new(
                scale * (50.0 + 100.0 * rng.next_f64()),
                0.5 + rng.next_f64(),
            )
        };
        for _ in 0..200 {
            let months: Vec<Period> = (0..3)
                .map(|_| Period {
                    to_stock: parcel(0.1),
                    from_stock: parcel(0.1),
                    ..month(parcel(1.0), parcel(1.0), parcel(1.0))
                })
                .collect();
            let t = total(&months);
            let want: f64 = months.iter().map(|m| m.mill.metal).sum();
            assert!(near(t.mill.metal, want));
            let f = factors(&t);
            let (a, b, c) = (f.f1.unwrap(), f.f2.unwrap(), f.f3.unwrap());
            assert!(near(c.tonnes, a.tonnes * b.tonnes) && near(c.metal, a.metal * b.metal));
            assert!(near(c.metal, c.tonnes * c.grade));
        }
        let minimum = Period {
            grade_control: None,
            ..Period::default()
        };
        assert!(
            total(&[month(parcel(1.0), parcel(1.0), parcel(1.0)), minimum])
                .grade_control
                .is_none()
        );
    }

    #[test]
    fn ranges_hold_the_value_widen_with_error_and_repeat_with_the_seed() {
        let p = month(
            Parcel::new(100.0, 2.0),
            Parcel::new(105.0, 1.9),
            Parcel::new(100.0, 1.8),
        );
        let e = Errors {
            tonnes: 0.02,
            grade: 0.05,
        };
        let one = [p];
        let b = bands(&one, e, 1);
        assert_eq!(b, bands(&one, e, 1));
        let (lo, mid, hi) = (b.lo.f3.unwrap(), factors(&p).f3.unwrap(), b.hi.f3.unwrap());
        assert!(lo.metal < mid.metal && mid.metal < hi.metal);
        // 90% of draws lie within about ±1.645σ. Grade control cancels out of
        // F3 when nothing is stockpiled, so F3 carries the mill's error alone;
        // F2 = mill ÷ grade control carries both, √2 × 2%.
        let half = |lo: f64, hi: f64, v: f64| (hi - lo) / 2.0 / v;
        let f3 = half(lo.tonnes, hi.tonnes, mid.tonnes);
        assert!((f3 - 1.645 * 0.02).abs() < 0.003, "{f3}");
        let f2 = factors(&p).f2.unwrap();
        let f2 = half(b.lo.f2.unwrap().tonnes, b.hi.f2.unwrap().tonnes, f2.tonnes);
        assert!((f2 - 1.645 * 0.02 * 2.0f64.sqrt()).abs() < 0.004, "{f2}");
        // Four like months: each month's error is its own, so the range halves.
        let four = bands(&[p; 4], e, 1);
        let narrower = half(
            four.lo.f3.unwrap().tonnes,
            four.hi.f3.unwrap().tonnes,
            mid.tonnes,
        );
        assert!((narrower - f3 / 2.0).abs() < 0.003, "{narrower}");
        let none = bands(
            &one,
            Errors {
                tonnes: 0.0,
                grade: 0.0,
            },
            1,
        );
        assert!(near(none.lo.f3.unwrap().metal, none.hi.f3.unwrap().metal));
    }

    #[test]
    fn depletion_cuts_columns_through_the_blocks_they_pass() {
        // Two blocks stacked, 10 m cubes: ore below at 2 g/t, waste above.
        let blocks = Blocks {
            x0: 0.0,
            y0: 0.0,
            z0: 0.0,
            dx: 10.0,
            dy: 10.0,
            dz: 10.0,
            nx: 1,
            ny: 1,
            nz: 2,
        };
        let grades = [Some(2.0), Some(0.1)];
        let cell = |x, before, after| Cell {
            x,
            y: 5.0,
            before,
            after,
        };
        let paired = |cells| Paired {
            cells,
            area: 25.0,
            unmatched: 0,
        };
        // From 25 m (5 m above the model) down to 4 m.
        let d = depletion(
            &paired(vec![cell(5.0, 25.0, 4.0)]),
            &blocks,
            &grades,
            2.0,
            0.5,
        );
        assert!(near(d.volume, 21.0 * 25.0));
        assert!(near(d.ore.tonnes, 6.0 * 25.0 * 2.0) && near(d.ore.grade(), 2.0));
        // The 5 m above the model is within a block of its top: waste, not unknown.
        assert!(near(d.unestimated, 0.0));
        // The model drops a block whose centre is in the air, so the ground in
        // it takes the grade of the block below, up to one block higher.
        let air = [Some(2.0), None];
        let d = depletion(&paired(vec![cell(5.0, 25.0, 4.0)]), &blocks, &air, 2.0, 0.5);
        assert!(near(d.ore.tonnes, 16.0 * 25.0 * 2.0) && near(d.unestimated, 5.0 * 25.0));
        // A gap below the estimated ground is not filled.
        let hole = [None, Some(2.0)];
        let d = depletion(
            &paired(vec![cell(5.0, 20.0, 0.0)]),
            &blocks,
            &hole,
            2.0,
            0.5,
        );
        assert!(near(d.unestimated, 10.0 * 25.0));
        // A column beside the model is all unestimated; fill is ignored.
        let d = depletion(
            &paired(vec![cell(50.0, 10.0, 8.0), cell(5.0, 5.0, 9.0)]),
            &blocks,
            &grades,
            2.0,
            0.5,
        );
        assert!(near(d.volume, 50.0) && near(d.unestimated, 50.0) && d.ore.tonnes == 0.0);
    }
}
