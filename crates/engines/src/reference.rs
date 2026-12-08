//! The reference checks: each engine against its published reference.
//!
//! The same list runs in `cargo test` (`tests/reference.rs`) and from the
//! command line (`mine-deck check`), so what CI proves is what the deck prints.

use crate::{
    beneficiation as bene, cascade, catchment, classification, comminution, datums, drill_plan,
    drillhole, economics, fleet, kriging, liability, metal, method, monazite, mwd, reconcile, ree,
    rig, route, royalty, study, voi, volumes,
};

/// How a result is compared with its reference.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tolerance {
    /// Equal when both are rounded to this many significant figures.
    SigFigs(u32),
    /// Absolute difference at most this.
    Abs(f64),
    /// Exactly equal.
    Exact,
}

/// One check.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// Engine ID and name.
    pub engine: &'static str,
    /// What is reproduced, and where it comes from.
    pub reference: &'static str,
    /// The published value.
    pub expected: f64,
    /// What the engine gives.
    pub got: f64,
    /// The tolerance, stated before the check runs.
    pub tolerance: Tolerance,
}

fn round_sig(v: f64, sig: u32) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    let mag = v.abs().log10().floor() as i32;
    let scale = 10f64.powi(sig as i32 - 1 - mag);
    (v * scale).round() / scale
}

impl Check {
    /// Whether the engine meets its reference.
    pub fn passes(&self) -> bool {
        match self.tolerance {
            Tolerance::SigFigs(s) => round_sig(self.got, s) == round_sig(self.expected, s),
            Tolerance::Abs(t) => (self.got - self.expected).abs() <= t,
            Tolerance::Exact => self.got == self.expected,
        }
    }
}

/// E7 against the normal–normal two-action problem: θ ~ N(2, 5²), a sample
/// X = θ + N(0, 4²), act for θ or walk away for 0. Returns the closed form
/// and the Monte Carlo result with its standard error, for EVPI then EVSI.
fn voi_case() -> [(f64, f64, f64); 2] {
    let (mu0, sd0, noise) = (2.0, 5.0, 4.0);
    let mut rng = mine_deck_platform::SplitMix64::new(20_261_207);
    let n = 100_000;
    let (mut v, mut x) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n {
        let t = mu0 + sd0 * rng.next_normal();
        v.push(vec![t, 0.0]);
        x.push(t + noise * rng.next_normal());
    }
    let (pi, si) = voi::normal_two_action(mu0, sd0, noise);
    // EVPI per run: the best action less acting (acting is best on average).
    let d: Vec<f64> = v.iter().map(|r| r[0].max(0.0) - r[0]).collect();
    let m = d.iter().sum::<f64>() / n as f64;
    let se_pi = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n * (n - 1)) as f64).sqrt();
    let e = voi::evsi(&v, &x).unwrap_or(voi::Evsi {
        value: f64::NAN,
        r2: Vec::new(),
        se: 0.0,
    });
    [(pi, voi::evpi(&v), se_pi), (si, e.value, e.se)]
}

/// E21 and E22, each route against its published testwork.
fn mineral_checks() -> Vec<Check> {
    let check = |engine, reference, expected, got, tol| Check {
        engine,
        reference,
        expected,
        got,
        tolerance: Tolerance::Abs(tol),
    };
    let rougher = bene::account(&[(38.78, 1.63), (61.22, 0.11)]).1[0] * 100.0;
    let table = bene::account(&[
        (2.37, 54.31),
        (12.70, 0.81),
        (38.34, 0.11),
        (7.30, 1.66),
        (25.96, 0.08),
        (3.51, 1.35),
        (9.82, 0.28),
    ])
    .1[0]
        * 100.0;
    let (t, v) = bene::separate(100.0, 0.0070, bene::SN_ROUGHER.0, bene::SN_ROUGHER.1);
    let tin_pull = bene::separate(t, v / t, bene::SN_TABLE.0, bene::SN_TABLE.1).0;
    let spiral_high = bene::account(&[(88.22, 99.18), (10.77, 99.36), (1.02, 98.84)]).1[0] * 100.0;
    let spiral_low = bene::account(&[(68.55, 98.99), (22.09, 99.43), (9.36, 99.32)]).1[0] * 100.0;
    let fines = [36.0, 44.0, 31.0]
        .iter()
        .zip(&bene::BUKIT_GOH)
        .map(|(want, s)| (bene::passing(&s.1, bene::FINES_MM).unwrap_or(f64::NAN) - want).abs())
        .fold(0.0, f64::max);
    let mozley =
        |k| bene::iron(&bene::Iron::mozley(k)).map_or(f64::NAN, |b| b.out[0].t / b.feed.t * 100.0);
    let closure = [
        bene::iron(&bene::Iron::magnetic()),
        bene::bauxite(&bene::Bauxite::default()),
        bene::tin(&bene::Tin::default()),
        bene::silica(&bene::Silica::default()),
    ]
    .into_iter()
    .map(|b| b.map_or(f64::NAN, |b| b.closure()))
    .fold(0.0, |m: f64, c| if c.is_nan() { c } else { m.max(c) });
    // 1 t of CePO4 as its Ce2O3 content.
    let (cepo4, ce2o3) = (235.086, 2.0 * 140.116 + 3.0 * 15.999);
    let mut ce = [0.0; 15];
    ce[1] = ce2o3 / (2.0 * cepo4);
    let e22 = bene::ENGINE;
    vec![
        check(
            monazite::ENGINE,
            "Steenkampskraal caustic crack (UCT 2017): 89% of TREO; stage efficiencies are set to it",
            89.0,
            monazite::crack(&monazite::Crack::default()).overall * 100.0,
            0.5,
        ),
        check(
            monazite::ENGINE,
            "CePO4 + 3 NaOH: t of NaOH per t of CePO4",
            3.0 * 39.997 / cepo4,
            monazite::reagents(&ce, 0.0).0,
            1e-9,
        ),
        check(e22, "Tin, Falcon test (PPMP 57(1) 2021, Table 4): Sn recovery 90.37%", 90.37, rougher, 0.1),
        check(e22, "Tin, shaking table (same, Table 5): Sn recovery 78.03%", 78.03, table, 0.1),
        check(e22, "Tin, both stages run in turn (same, Table 8): 0.92% of the mass", 0.92, tin_pull, 0.02),
        check(e22, "Silica spiral, high yield (Open J. Geol. 13(7) 2023): SiO2 recovery 88.19%", 88.19, spiral_high, 0.1),
        check(e22, "Silica spiral, low yield (same): SiO2 recovery 68.47%", 68.47, spiral_low, 0.1),
        check(e22, "Bukit Goh sieves (IOP MSE 318 012025): fines of 3 samples, largest error in points", 0.0, fines, 1.0),
        check(e22, "Kuala Lipis Mozley table, sample A (MJM 18(2) 2022): 33.50% to concentrate", 33.50, mozley(0), 0.05),
        check(e22, "Kuala Lipis Mozley table, sample C (same): 42.20% to concentrate", 42.20, mozley(1), 0.05),
        check(e22, "Every route's mass balance closes: largest imbalance, t", 0.0, closure, 1e-6),
    ]
}

/// Parker (2012), Mining Technology 121(3), Table 9: Antamina, 2003–2004.
/// Each stage is (Mt, kt of metal): long-range model depletions, short-range
/// model depletions, received at mill. Then the published F1, F2 and F3 as
/// (tonnes, grade, metal). Returns the largest difference from any of the 36.
fn antamina() -> f64 {
    type Published = [(f64, f64, f64); 3];
    let cases: [(f64, f64, f64, [f64; 3], Published); 4] = [
        // Copper-only ore: Cu, then Zn.
        (
            30.5,
            32.3,
            30.1,
            [460.6, 539.4, 457.5],
            [(1.06, 1.11, 1.17), (0.93, 0.91, 0.85), (0.99, 1.01, 0.99)],
        ),
        (
            30.5,
            32.3,
            30.1,
            [76.3, 71.1, 75.3],
            [(1.06, 0.88, 0.93), (0.93, 1.14, 1.06), (0.99, 1.00, 0.99)],
        ),
        // Copper-zinc ore: Cu, then Zn.
        (
            23.9,
            27.1,
            27.6,
            [229.4, 290.0, 278.8],
            [(1.13, 1.11, 1.26), (1.02, 0.94, 0.96), (1.15, 1.05, 1.21)],
        ),
        (
            23.9,
            27.1,
            27.6,
            [726.6, 869.9, 720.4],
            [(1.13, 1.06, 1.20), (1.02, 0.81, 0.83), (1.15, 0.86, 0.99)],
        ),
    ];
    let mut worst = 0.0f64;
    for (model, short, mill, metal, published) in cases {
        let parcel = |tonnes, metal| reconcile::Parcel { tonnes, metal };
        let f = reconcile::factors(&reconcile::Period {
            model: parcel(model, metal[0]),
            grade_control: Some(parcel(short, metal[1])),
            mill: parcel(mill, metal[2]),
            ..reconcile::Period::default()
        });
        for (got, want) in [f.f1, f.f2, f.f3].into_iter().zip(published) {
            let g = got.unwrap_or_default();
            for d in [g.tonnes - want.0, g.grade - want.1, g.metal - want.2] {
                worst = worst.max(d.abs());
            }
        }
    }
    worst
}

/// The synthetic pit through E27: the measured volume and the closed form.
fn pit_volume(noise: Option<u64>) -> (f64, volumes::Measured) {
    let e = volumes::Errors {
        point: 0.05,
        datum: 0.03,
    };
    let (before, after, truth) = volumes::frustum_pit(2.0, noise.map(|seed| (e, seed)));
    let v = volumes::pair(&before, &after).map(|p| volumes::volume(&p, e));
    (truth, v.unwrap_or_default())
}

/// GSLIB `kt3d` 2.0 (opengeostat/gslib77, built with gfortran, output format
/// widened) on 60 points and 3 × 3 × 2 blocks: ordinary kriging, nugget 0.2,
/// spherical 0.8, ranges 80, 48, 24 m on the plane 040°, dip 55°, rake 25°
/// (GSLIB angles 54.974, −20.254, 52.311). (estimate, variance) by block.
const KT3D_POINT: [(f64, f64); 18] = [
    (2.289983, 0.477165),
    (1.856382, 0.539717),
    (1.752253, 0.565998),
    (1.403414, 0.530850),
    (2.021435, 0.561567),
    (1.741376, 0.569985),
    (1.748057, 0.569200),
    (1.505320, 0.523288),
    (1.756902, 0.507954),
    (1.997307, 0.551273),
    (1.043313, 0.477724),
    (2.256954, 0.487145),
    (1.729967, 0.574231),
    (1.810088, 0.662311),
    (1.666032, 0.566288),
    (2.152813, 0.512541),
    (1.710819, 0.553583),
    (1.803836, 0.565678),
];
const KT3D_BLOCK: [(f64, f64); 18] = [
    (2.042015, 0.119613),
    (1.793722, 0.133677),
    (1.759770, 0.130461),
    (1.543791, 0.145427),
    (1.925394, 0.164160),
    (1.768262, 0.164461),
    (1.649832, 0.147679),
    (1.601712, 0.122502),
    (1.725846, 0.121007),
    (1.842009, 0.147890),
    (1.263776, 0.121362),
    (1.982443, 0.126685),
    (1.762663, 0.146978),
    (1.781115, 0.199712),
    (1.776763, 0.146351),
    (1.949552, 0.114688),
    (1.697620, 0.122947),
    (1.766673, 0.128591),
];

/// The largest difference from `kt3d`, over estimates and variances.
fn kt3d_gap(disc: usize, want: &[(f64, f64); 18]) -> f64 {
    let pts: Vec<crate::estimate::Point> = (0..60u32)
        .map(|i| crate::estimate::Point {
            x: f64::from(i * 37 % 101),
            y: f64::from(i * 53 % 103),
            z: f64::from(i * 29 % 47),
            grade: f64::from(i * 17 % 31) / 10.0,
        })
        .collect();
    let m = kriging::Variogram {
        nugget: 0.2,
        sill: 0.8,
        range: 80.0,
        azimuth: 40.0,
        dip: 55.0,
        rake: 25.0,
        minor_ratio: 0.6,
        vert_ratio: 0.3,
        ..kriging::Variogram::default()
    };
    let s = kriging::Search {
        max: 12,
        radius: 120.0,
        disc: kriging::discretise(20.0, 20.0, 10.0, disc, disc, disc),
    };
    let mut gap: f64 = 0.0;
    for (n, (est, var)) in want.iter().enumerate() {
        let (i, j, k) = (n % 3, n / 3 % 3, n / 9);
        let at = (
            30.0 + 20.0 * i as f64,
            30.0 + 20.0 * j as f64,
            15.0 + 10.0 * k as f64,
        );
        let Some(got) = kriging::krige_at(&pts, at.0, at.1, at.2, &m, &s) else {
            return f64::NAN;
        };
        gap = gap
            .max((got.est - est).abs())
            .max((got.variance - var).abs());
    }
    gap
}

/// The largest difference between two lists.
fn worst(got: &[f64], want: &[f64]) -> f64 {
    if got.len() != want.len() {
        return f64::NAN;
    }
    got.iter()
        .zip(want)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}

/// Saaty (2008), which drinks are drunk more in the US: coffee, wine, tea,
/// beer, soda, milk, water. Read from the AHPy README, which cites it.
fn saaty_drinks() -> method::Ahp {
    let upper = [
        &[9.0, 5.0, 2.0, 1.0, 1.0, 0.5][..],
        &[1.0 / 3.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0],
        &[1.0 / 3.0, 0.25, 1.0 / 3.0, 1.0 / 9.0],
        &[0.5, 1.0, 1.0 / 3.0],
        &[2.0, 0.5],
        &[1.0 / 3.0],
    ]
    .concat();
    method::ahp(&method::pairwise(7, &upper)).unwrap_or(method::Ahp {
        weights: Vec::new(),
        lambda_max: f64::NAN,
        cr: f64::NAN,
    })
}

/// Hwang and Yoon (1981), choosing a fighter aircraft: speed, range, payload,
/// cost, reliability, manoeuvrability. The data are quoted from memory of the
/// textbook, not read from it.
fn fighter_closeness() -> Vec<f64> {
    let x = [
        [2.0, 1500.0, 20000.0, 5.5, 5.0, 9.0],
        [2.5, 2700.0, 18000.0, 6.5, 3.0, 5.0],
        [1.8, 2000.0, 21000.0, 4.5, 7.0, 7.0],
        [2.2, 1800.0, 20000.0, 5.0, 5.0, 5.0],
    ];
    method::topsis(
        &x.map(|r| r.to_vec()),
        &[0.2, 0.1, 0.1, 0.1, 0.2, 0.3],
        &[true, true, true, false, true, true],
    )
}

/// Every reference check.
pub fn checks() -> Vec<Check> {
    let [voi_pi, voi_si] = voi_case();
    let (planned, best) = fleet::smith_case(20_261_207);
    let clay = rig::drill(
        &[(f64::INFINITY, rig::Material::Clay)],
        rig::Rig {
            torque_knm: 100.0,
            ..rig::RIG_10M
        },
        8.0,
        1,
    );
    // Perko's K as published in inches and 1/ft, brought to 1/m.
    let imperial = |mm: f64| 22.285 * (mm / 25.4).powf(-0.9195) / 0.3048;
    let (pit_truth, pit_clean) = pit_volume(None);
    let (_, pit_noisy) = pit_volume(Some(20_261_207));
    // WA Auditor General, Report 20 of 2014, Table 2: tenement X-123.
    let x123 = [("A", 10.0), ("B", 17.0), ("B", 23.0), ("C", 21.0)].map(|(c, hectares)| {
        liability::Disturbance {
            hectares,
            rate: liability::wa_rate(c).unwrap_or(f64::NAN),
        }
    });
    let fs = study::reproduce();
    let bond = comminution::bond_specific_energy(16.5, 2000.0, 75.0, 1.0).unwrap_or(f64::NAN);

    let r = 100.0;
    let md = std::f64::consts::PI * r / 2.0;
    let hole = drillhole::Hole::desurvey(
        drillhole::Collar {
            at: drillhole::Xyz {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            azimuth: 90.0,
            dip: -90.0,
        },
        &[
            drillhole::Station {
                depth: 0.0,
                azimuth: 90.0,
                dip: -90.0,
            },
            drillhole::Station {
                depth: md,
                azimuth: 90.0,
                dip: 0.0,
            },
        ],
    );
    let end = hole.at(md);

    let flows = [-100.0, 60.0, 60.0];

    let (te, tn) = datums::cassini_forward(&datums::trinidad(), 10.0, -62.0);
    let (pe, pn) = datums::cassini_forward(&datums::pahang_grid(), 3.8, 102.3);
    let backtest = route::back_test(3600.0, 0.15);
    let hits = backtest.iter().filter(|b| b.2).count() as f64;
    let mt = ree::mccabe_thiele(1.5, 0.99, 0.01, 0.5, 1e6);
    let two = [
        crate::estimate::Point {
            x: -30.0,
            y: 0.0,
            z: 0.0,
            grade: 2.0,
        },
        crate::estimate::Point {
            x: 30.0,
            y: 0.0,
            z: 0.0,
            grade: 4.0,
        },
    ];
    let vg = kriging::Variogram {
        nugget: 0.0,
        sill: 1.0,
        range: 100.0,
        azimuth: 0.0,
        minor_ratio: 1.0,
        vert_ratio: 1.0,
        ..kriging::Variogram::default()
    };
    let k = kriging::krige_at(
        &two,
        0.0,
        0.0,
        0.0,
        &vg,
        &kriging::Search {
            max: 2,
            radius: 500.0,
            disc: vec![(0.0, 0.0, 0.0)],
        },
    );
    // Isaaks & Srivastava (1989), An Introduction to Applied Geostatistics,
    // ch. 12: seven V samples around (65 E, 137 N), covariance 10·e^(−0.3h).
    let is_data: Vec<crate::estimate::Point> = [
        (61.0, 139.0, 477.0),
        (63.0, 140.0, 696.0),
        (64.0, 129.0, 227.0),
        (68.0, 128.0, 646.0),
        (71.0, 140.0, 606.0),
        (73.0, 141.0, 791.0),
        (75.0, 128.0, 783.0),
    ]
    .iter()
    .map(|&(x, y, grade)| crate::estimate::Point {
        x,
        y,
        z: 0.0,
        grade,
    })
    .collect();
    let is_model = kriging::Variogram {
        nugget: 0.0,
        sill: 10.0,
        // Practical range 10 m: e^(−3h/10) = e^(−0.3h).
        range: 10.0,
        shape: kriging::Shape::Exponential,
        ..kriging::Variogram::default()
    };
    let is_ok = kriging::krige_at(
        &is_data,
        65.0,
        137.0,
        0.0,
        &is_model,
        &kriging::Search {
            max: 7,
            radius: 1e6,
            disc: vec![(0.0, 0.0, 0.0)],
        },
    );
    let ok_var = 1.0 - vg.cov(30.0) - (vg.cov(30.0) - (1.0 + vg.cov(60.0)) / 2.0);
    let x = (-60.0 + 27_600f64.sqrt()) / 120.0;

    let mut all = vec![
        Check {
            engine: comminution::ENGINE,
            reference: "Bond worked example: Wi 16.5, F80 2,000 µm, P80 75 µm → 15.4 kWh/t",
            expected: 15.4,
            got: bond,
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "Faraday: 3F/M for Nd → 557 Ah/kg",
            expected: 557.0,
            got: metal::nd_charge_ah_per_kg(),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "Nd2O3 is 85.7% Nd by mass",
            expected: 85.7,
            got: 100.0 * metal::metal_fraction_in_sesquioxide(metal::atomic_weight::ND),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: metal::ENGINE,
            reference: "SO2 : CN- = 2.46 g/g for cyanide destruction",
            expected: 2.46,
            got: metal::so2_per_cn_g_per_g(),
            tolerance: Tolerance::SigFigs(3),
        },
        Check {
            engine: drillhole::ENGINE,
            reference:
                "Quarter-circle build, R 100 m: end 100 m east, 100 m down; largest error, m",
            expected: 0.0,
            got: (end.x - r).abs().max((end.z + r).abs()).max(end.y.abs()),
            tolerance: Tolerance::Abs(1e-9),
        },
        Check {
            engine: economics::ENGINE,
            reference: "IRR of −100, 60, 60 against its closed-form root",
            expected: 1.0 / x - 1.0,
            got: economics::irr(&flows).unwrap_or(f64::NAN),
            tolerance: Tolerance::Abs(1e-9),
        },
        Check {
            engine: economics::ENGINE,
            reference: "Selinsing 2019 FS (Snowden, Table 22.3): NPV at 8% → US$27,557k (±0.5%)",
            expected: 27_557.0,
            got: fs.npv,
            tolerance: Tolerance::Abs(137.785),
        },
        Check {
            engine: economics::ENGINE,
            reference: "Selinsing 2019 FS (Snowden, Table 22.3): IRR → 49%, stated to the whole percent (±0.5 point)",
            expected: 49.0,
            got: fs.irr_percent,
            tolerance: Tolerance::Abs(0.5),
        },
        Check {
            engine: economics::ENGINE,
            reference: "Selinsing 2019 FS: E24's own Malaysian tax (Schedule 3 allowances, ECER allowance) → NPV US$27,557k (±0.5%)",
            expected: 27_557.0,
            got: fs.malaysian_tax_npv,
            tolerance: Tolerance::Abs(137.785),
        },
        Check {
            engine: royalty::ENGINE,
            reference: "Perak: RM111 m REE royalty at 12% implies RM925 m value",
            expected: 925_000_000.0,
            got: royalty::implied_value_sen(111_000_000_00, 1200) / 100.0,
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: datums::ENGINE,
            reference: "IOGP GN7-2 Cassini–Soldner, Trinidad: easting 66,644.94 links",
            expected: 66_644.94,
            got: te,
            tolerance: Tolerance::Abs(0.01),
        },
        Check {
            engine: datums::ENGINE,
            reference: "IOGP GN7-2 Cassini–Soldner, Trinidad: northing 82,536.22 links",
            expected: 82_536.22,
            got: tn,
            tolerance: Tolerance::Abs(0.01),
        },
        Check {
            engine: datums::ENGINE,
            reference: "EPSG:3379 Pahang Grid at 102.30° E, 3.80° N (PROJ): easting −14,954.6321 m",
            expected: -14_954.6321,
            got: pe,
            tolerance: Tolerance::Abs(0.001),
        },
        Check {
            engine: datums::ENGINE,
            reference: "EPSG:3379 Pahang Grid at 102.30° E, 3.80° N (PROJ): northing 9,871.1957 m",
            expected: 9871.1957,
            got: pn,
            tolerance: Tolerance::Abs(0.001),
        },
        Check {
            engine: kriging::ENGINE,
            reference: "Ordinary kriging, symmetric two-point case: textbook variance (Isaaks & Srivastava)",
            expected: ok_var,
            got: k.map(|k| k.variance).unwrap_or(f64::NAN),
            tolerance: Tolerance::Abs(1e-10),
        },
        Check {
            engine: kriging::ENGINE,
            reference: "Isaaks & Srivastava (1989) ch. 12: ordinary kriging of 7 samples, C(h) = 10e^(−0.3h) → 592.7 ppm",
            expected: 592.7,
            got: is_ok.as_ref().map(|k| k.est).unwrap_or(f64::NAN),
            tolerance: Tolerance::Abs(0.05),
        },
        Check {
            engine: kriging::ENGINE,
            reference: "Isaaks & Srivastava (1989) ch. 12: the same estimate's kriging variance → 8.96 ppm²",
            expected: 8.96,
            got: is_ok.as_ref().map(|k| k.variance).unwrap_or(f64::NAN),
            tolerance: Tolerance::Abs(0.005),
        },
        Check {
            engine: kriging::ENGINE,
            reference: "GSLIB kt3d, tilted 3-D anisotropy, point kriging of 18 locations: largest difference",
            expected: 0.0,
            got: kt3d_gap(1, &KT3D_POINT),
            tolerance: Tolerance::Abs(1e-5),
        },
        Check {
            engine: kriging::ENGINE,
            reference: "GSLIB kt3d, the same as 2 × 2 × 2 block kriging with a nugget: largest difference",
            expected: 0.0,
            got: kt3d_gap(2, &KT3D_BLOCK),
            tolerance: Tolerance::Abs(1e-5),
        },
        Check {
            engine: classification::ENGINE,
            reference: "CRIRSCO–UNFC bridging document (1 May 2015): Proved, Probable, Measured, Indicated, Inferred carry 111, 112, 221, 222, 223; largest difference",
            expected: 0.0,
            got: {
                use classification::{Class, Reserve};
                let got = [Reserve::Proved.unfc(), Reserve::Probable.unfc(), Class::Measured.unfc(), Class::Indicated.unfc(), Class::Inferred.unfc()];
                worst(&got.map(f64::from), &[111.0, 112.0, 221.0, 222.0, 223.0])
            },
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: method::ENGINE,
            reference: "Saaty (2008) drinks, 7 × 7: printed priorities 0.177 … 0.327, largest difference",
            expected: 0.0,
            got: worst(&saaty_drinks().weights, &[0.177, 0.019, 0.042, 0.116, 0.190, 0.129, 0.327]),
            tolerance: Tolerance::Abs(0.0005),
        },
        Check {
            engine: method::ENGINE,
            reference: "Saaty (2008) drinks: consistency ratio 0.022",
            expected: 0.022,
            got: saaty_drinks().cr,
            tolerance: Tolerance::Abs(0.0005),
        },
        Check {
            engine: method::ENGINE,
            reference: "The same matrix against a numpy eigen solve: λmax, priorities and CR, largest difference",
            expected: 0.0,
            got: {
                let a = saaty_drinks();
                let mut got = a.weights.clone();
                got.extend([a.lambda_max, a.cr]);
                worst(&got, &[0.1775, 0.0191, 0.0418, 0.1164, 0.1896, 0.1288, 0.3268, 7.17663, 0.02230])
            },
            tolerance: Tolerance::Abs(1e-4),
        },
        Check {
            engine: method::ENGINE,
            reference: "TOPSIS fighter example (Hwang and Yoon, from memory, not read from the book): closeness against numpy, largest difference",
            expected: 0.0,
            got: worst(&fighter_closeness(), &[0.64328, 0.26838, 0.61354, 0.31229]),
            tolerance: Tolerance::Abs(1e-4),
        },
        Check {
            engine: route::ENGINE,
            reference: "Back-test: picks the route each of the 4 Pahang gold mines built",
            expected: 4.0,
            got: hits,
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: ree::ENGINE_SX,
            reference: "Fenske: β 1.5, 99.9% / 99.9% → 34.07 stages at total reflux",
            expected: 34.07,
            got: ree::fenske(1.5, 0.999, 0.999),
            tolerance: Tolerance::Abs(0.005),
        },
        Check {
            engine: ree::ENGINE_SX,
            reference: "Kremser: E 2, N 3 leaves 1/15 unextracted",
            expected: 1.0 / 15.0,
            got: ree::kremser_unextracted(2.0, 3.0),
            tolerance: Tolerance::Abs(1e-12),
        },
        Check {
            engine: cascade::ENGINE,
            reference: "Stage-by-stage solver, one element, extraction only: E 2, N 3 → Kremser 1/15",
            expected: 1.0 / 15.0,
            got: {
                let mut feed = [0.0; 15];
                feed[0] = 1.0;
                let b = cascade::Battery { extract: 3, scrub: 0, o_f: 1.0, s_f: 0.0, feed, d: [2.0; 15] };
                cascade::solve(&b).raffinate[0]
            },
            tolerance: Tolerance::Abs(1e-12),
        },
        Check {
            engine: ree::ENGINE_SX,
            reference: "McCabe–Thiele at total reflux steps the Fenske count (β 1.5, 99%/99%)",
            expected: ree::fenske(1.5, 0.99, 0.99).ceil(),
            got: mt.stages as f64,
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: crate::gold_plant::ENGINE,
            reference: "Selinsing Q4 FY2026: 234,007 t × 1.48 g/t × 88.77% → 9,902 oz reported (±0.5%)",
            expected: 9902.0,
            got: 234_007.0 * 1.48 * 0.8877 / crate::gold_plant::GRAMS_PER_TROY_OZ,
            tolerance: Tolerance::Abs(49.5),
        },
        Check {
            engine: crate::claims::ENGINE,
            reference: "Proof F (pre-registered): Selinsing passes, Bukit Ibam inconsistent, Pahang output needs year and scope, Perak passes",
            expected: 1.0,
            got: f64::from(u8::from(crate::claims::meets_pass_mark(
                crate::claims::PREREGISTRATION,
                &crate::claims::check(crate::claims::PREREGISTRATION),
            ))),
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: voi::ENGINE,
            reference: "Normal–normal two-action problem (Raiffa and Schlaifer 1961), μ0 2, σ0 5: EVPI from 100,000 runs, within 3 Monte Carlo SE",
            expected: voi_pi.0,
            got: voi_pi.1,
            tolerance: Tolerance::Abs(3.0 * voi_pi.2),
        },
        Check {
            engine: voi::ENGINE,
            reference: "The same problem with a sample of noise σ 4: EVSI by regression, within 3 Monte Carlo SE",
            expected: voi_si.0,
            got: voi_si.1,
            tolerance: Tolerance::Abs(3.0 * voi_si.2),
        },
        Check {
            engine: fleet::ENGINE,
            reference: "Smith's rule (1956): six jobs, one crew, no walking; the plan's value-weighted finish equals the best of all 720 orders",
            expected: best,
            got: planned,
            tolerance: Tolerance::Abs(1e-9),
        },
        Check {
            engine: rig::ENGINE,
            reference: "docs/PLAN.md assumption, not a measurement: stiff clay adds 0.5–1 kN·m of torque per metre of 150 mm auger",
            expected: 0.75,
            got: rig::torque_per_m(&clay),
            tolerance: Tolerance::Abs(0.25),
        },
        Check {
            engine: rig::ENGINE_ANCHOR,
            reference: "Perko (2009) capacity-to-torque ratio, 38 mm shaft: the SI form against the inch form, within 1%",
            expected: imperial(38.0),
            got: rig::kt_per_m(38.0),
            tolerance: Tolerance::Abs(0.01 * imperial(38.0)),
        },
        Check {
            engine: rig::ENGINE_ANCHOR,
            reference: "The same, 219 mm shaft",
            expected: imperial(219.0),
            got: rig::kt_per_m(219.0),
            tolerance: Tolerance::Abs(0.01 * imperial(219.0)),
        },
        Check {
            engine: mwd::ENGINE,
            reference: "Synthetic E32 holes the forest never saw (split by hole): at least 85% of samples named right",
            expected: 1.0,
            got: mwd::held_out().accuracy,
            tolerance: Tolerance::Abs(0.15),
        },
        Check {
            engine: liability::ENGINE,
            reference: "WA Auditor General (2014) Table 2, tenement X-123: rehabilitation liability A$2,078,000",
            expected: 2_078_000.0,
            got: liability::liability(&x123, &liability::Plan::default()).total,
            tolerance: Tolerance::Exact,
        },
        Check {
            engine: reconcile::ENGINE,
            reference: "Parker (2012) Table 9, Antamina 2003–2004: largest miss over 36 published F1, F2, F3 factors",
            expected: 0.0,
            got: antamina(),
            tolerance: Tolerance::Abs(0.01),
        },
        Check {
            engine: volumes::ENGINE,
            reference: "Frustum pit, π·h(R² + Rr + r²)/3 on a clean 2 m grid: volume within 0.1%",
            expected: pit_truth,
            got: pit_clean.value,
            tolerance: Tolerance::Abs(0.001 * pit_truth),
        },
        Check {
            engine: volumes::ENGINE,
            reference: "The same pit with 0.05 m point noise and a 0.024 m datum offset: within 2σ",
            expected: pit_truth,
            got: pit_noisy.value,
            tolerance: Tolerance::Abs(2.0 * pit_noisy.sigma),
        },
    ];
    all.push(Check {
        engine: catchment::ENGINE,
        reference: "Esri Flow Direction and Flow Accumulation (Jenson and Domingue 1988 D8), worked 6 × 6 grid: cells that differ",
        expected: 0.0,
        got: catchment::esri_misses() as f64,
        tolerance: Tolerance::Exact,
    });
    all.push(Check {
        engine: drill_plan::ENGINE,
        reference: "Exact geometry: four planned holes, desurveyed by E2, meet the plane they were aimed at, at the aimed depth; largest miss, m",
        expected: 0.0,
        got: drill_plan::reference_miss(),
        tolerance: Tolerance::Abs(1e-9),
    });
    all.extend(mineral_checks());
    all.extend(crate::assure_checks::checks());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn significant_figures() {
        assert_eq!(round_sig(15.363, 3), 15.4);
        assert_eq!(round_sig(557.43, 3), 557.0);
        assert_eq!(round_sig(0.0012345, 2), 0.0012);
    }
}
