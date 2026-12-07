//! The reference checks: each engine against its published reference.
//!
//! The same list runs in `cargo test` (`tests/reference.rs`) and from the
//! command line (`mine-deck check`), so what CI proves is what the deck prints.

use crate::{
    cascade, classification, comminution, datums, drillhole, economics, kriging, metal, method,
    ree, route, royalty, study, voi,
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

    vec![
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
    ]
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
