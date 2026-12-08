//! E22 beneficiation: iron ore, bauxite, tin with its amang split, and silica
//! sand, on one mass balance.
//!
//! A stream is dry tonnes plus the tonnes of each named part in it. Every route
//! returns its feed and the streams it makes; nothing is created or destroyed.
//!
//! - **Method:** these are curves fitted to testwork, not physics. A stage is
//!   set by what the test measured (recovery and product grade, or the mass a
//!   screen keeps); the reject is always by difference.
//! - **References:** Sn recovery on a Falcon and shaking-table test (Physicochem.
//!   Probl. Miner. Process. 57(1), 2021, Tables 4, 5 and 8); SiO₂ recovery on a
//!   spiral test (Open J. Geology 13(7), 2023, Tables 7 and 8); fines in Bukit
//!   Goh bauxite (IOP Conf. Ser. Mater. Sci. Eng. 318, 012025, Tables 3 and 4);
//!   the Kuala Lipis Mozley table (Malaysian J. Microscopy 18(2), 2022).
//! - **Limits:** the tin test is on Canadian flotation tailings and the silica
//!   test on Jordanian sandstone. The Kuala Lipis upgrade is read as percentage
//!   points of Fe₃O₄; the paper does not say. Mineral shares in alluvium,
//!   separator efficiencies and bauxite chemistry by size are inputs. The
//!   federal river-sand export gate is not modelled.

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E22 beneficiation";

/// Fe in Fe₃O₄ by mass.
pub const FE_IN_FE3O4: f64 = 3.0 * 55.845 / (3.0 * 55.845 + 4.0 * 15.999);
/// Sn in SnO₂ (cassiterite) by mass.
pub const SN_IN_SNO2: f64 = 118.71 / (118.71 + 2.0 * 15.999);

/// One stream.
#[derive(Debug, Clone, PartialEq)]
pub struct Stream {
    /// Name.
    pub name: &'static str,
    /// Dry tonnes.
    pub t: f64,
    /// Tonnes of each part, in [`Balance::parts`] order.
    pub parts: Vec<f64>,
}

impl Stream {
    /// Mass share of part `i` (0–1).
    pub fn grade(&self, i: usize) -> f64 {
        if self.t > 0.0 {
            self.parts[i] / self.t
        } else {
            0.0
        }
    }
}

fn stream(name: &'static str, t: f64, parts: Vec<f64>) -> Stream {
    Stream { name, t, parts }
}

/// A route's mass balance. The first outlet is the product.
#[derive(Debug, Clone, PartialEq)]
pub struct Balance {
    /// Names of the parts tracked.
    pub parts: Vec<&'static str>,
    /// Feed.
    pub feed: Stream,
    /// Outlets.
    pub out: Vec<Stream>,
}

impl Balance {
    /// Largest imbalance over tonnes and every part, t. Zero to rounding.
    pub fn closure(&self) -> f64 {
        let t = self.feed.t - self.out.iter().map(|s| s.t).sum::<f64>();
        (0..self.parts.len())
            .map(|i| self.feed.parts[i] - self.out.iter().map(|s| s.parts[i]).sum::<f64>())
            .fold(t.abs(), |m, d| m.max(d.abs()))
    }

    /// Share of part `i` in the feed that reaches outlet `o` (0–1).
    pub fn recovery(&self, o: usize, i: usize) -> f64 {
        if self.feed.parts[i] > 0.0 {
            self.out[o].parts[i] / self.feed.parts[i]
        } else {
            0.0
        }
    }

    /// A balance whose last outlet is whatever the others leave of the feed.
    fn by_difference(
        parts: &[&'static str],
        feed: Stream,
        mut out: Vec<Stream>,
        rest: &'static str,
    ) -> Result<Self, &'static str> {
        let left = |all: f64, of: &dyn Fn(&Stream) -> f64| all - out.iter().map(of).sum::<f64>();
        let last = Stream {
            name: rest,
            t: left(feed.t, &|s| s.t),
            parts: (0..parts.len())
                .map(|i| left(feed.parts[i], &|s| s.parts[i]))
                .collect(),
        };
        out.push(last);
        Balance {
            parts: parts.to_vec(),
            feed,
            out,
        }
        .checked()
    }

    /// The balance, or why the inputs cannot all be true at once.
    fn checked(self) -> Result<Self, &'static str> {
        let eps = 1e-9 * self.feed.t.max(1.0);
        let ok = std::iter::once(&self.feed)
            .chain(&self.out)
            .all(|s| s.t >= -eps && s.parts.iter().all(|p| *p >= -eps && *p <= s.t + eps));
        if ok {
            Ok(self)
        } else {
            Err("These inputs do not balance: a stream would hold more of something than its own mass, or less than none. Check the grades against the feed.")
        }
    }
}

/// Close a balance from each product's mass share and grade, both in any one
/// unit: the feed grade and each product's recovery (0–1).
pub fn account(products: &[(f64, f64)]) -> (f64, Vec<f64>) {
    let mass: f64 = products.iter().map(|p| p.0).sum();
    let metal: f64 = products.iter().map(|p| p.0 * p.1).sum();
    (
        metal / mass,
        products.iter().map(|p| p.0 * p.1 / metal).collect(),
    )
}

/// Two-product formula from feed, concentrate and tailing grades: mass share
/// and recovery to concentrate (0–1).
pub fn two_product(feed: f64, conc: f64, tail: f64) -> (f64, f64) {
    let y = (feed - tail) / (conc - tail);
    (y, y * conc / feed)
}

/// One stage on a single valuable: `recovery` of it into a product of `grade`.
/// Returns (product mass, product valuable) for a feed of `t` at `head`.
pub fn separate(t: f64, head: f64, recovery: f64, grade: f64) -> (f64, f64) {
    let v = t * head * recovery;
    (v / grade.max(1e-12), v)
}

/// Share passing `size` mm, %, from a sieve analysis of (mm, % passing) pairs,
/// by straight-line interpolation.
pub fn passing(sieves: &[(f64, f64)], size: f64) -> Option<f64> {
    sieves.windows(2).find_map(|w| {
        let ((a, pa), (b, pb)) = (w[0], w[1]);
        (a..=b)
            .contains(&size)
            .then(|| pa + (pb - pa) * (size - a) / (b - a))
    })
}

/// Kuala Lipis plant samples, % Fe₃O₄: crusher ore, magnetic concentrate and
/// tailings (Table 1, samples B, D, C).
pub const KL_PLANT: [f64; 3] = [40.86, 89.24, 31.10];
/// Kuala Lipis Mozley table: (name, feed % Fe₃O₄, feed g, concentrate g,
/// upgrade in points) for samples A and C.
pub const KL_MOZLEY: [(&str, f64, f64, f64, f64); 2] = [
    ("A, crusher waste", 26.48, 200.37, 67.12, 11.10),
    ("C, tailings", 31.10, 200.30, 84.53, 7.02),
];

/// Iron ore through one magnetic or gravity step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Iron {
    /// Feed, t.
    pub tonnes: f64,
    /// Fe in the feed (0–1).
    pub fe: f64,
    /// Fe in the concentrate (0–1).
    pub conc_fe: f64,
    /// Fe recovery (0–1).
    pub recovery: f64,
}

impl Iron {
    /// Magnetic separation, as the Kuala Lipis plant's samples balance.
    pub fn magnetic() -> Iron {
        let [f, c, t] = KL_PLANT.map(|v| v / 100.0 * FE_IN_FE3O4);
        Iron {
            tonnes: 600_000.0,
            fe: f,
            conc_fe: c,
            recovery: two_product(f, c, t).1,
        }
    }

    /// The Mozley table test on sample `k` of [`KL_MOZLEY`].
    pub fn mozley(k: usize) -> Iron {
        let (_, head, feed_g, conc_g, up) = KL_MOZLEY[k.min(1)];
        Iron {
            tonnes: 600_000.0,
            fe: head / 100.0 * FE_IN_FE3O4,
            conc_fe: (head + up) / 100.0 * FE_IN_FE3O4,
            recovery: conc_g / feed_g * (head + up) / head,
        }
    }
}

/// Run the iron route.
pub fn iron(p: &Iron) -> Result<Balance, &'static str> {
    let (t, v) = separate(p.tonnes, p.fe, p.recovery, p.conc_fe);
    Balance::by_difference(
        &["Fe"],
        stream("Feed", p.tonnes, vec![p.tonnes * p.fe]),
        vec![stream("Iron concentrate", t, vec![v])],
        "Tailings",
    )
}

/// Bukit Goh sieve analyses, (mm, % passing), four samples (Table 3).
pub const BUKIT_GOH: [(&str, [(f64, f64); 4]); 4] = [
    (
        "M2L2B1",
        [(0.6, 17.84), (1.18, 22.67), (3.35, 44.10), (5.0, 59.49)],
    ),
    (
        "M2L2B2",
        [(0.6, 20.59), (1.18, 25.35), (3.35, 55.61), (5.0, 72.61)],
    ),
    (
        "PTSTL1B1",
        [(0.6, 12.13), (1.18, 16.26), (3.35, 39.38), (5.0, 53.78)],
    ),
    (
        "PTSTL2B1",
        [(0.6, 14.98), (1.18, 20.70), (3.35, 43.49), (5.0, 58.61)],
    ),
];
/// Fines are under this size, mm (IMSBC schedule for bauxite).
pub const FINES_MM: f64 = 2.5;
/// Most fines a bauxite cargo may carry for sea transport (0–1).
pub const FINES_LIMIT: f64 = 0.30;
/// Share of the fines that stays with the product, set so that 38.40% fines
/// in leaves 21.40% (the raw and processed Bukit Goh averages).
pub const FINES_KEPT: f64 = 0.214 * (1.0 - 0.384) / (0.384 * (1.0 - 0.214));

/// Bauxite wash and screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bauxite {
    /// Feed, t.
    pub tonnes: f64,
    /// Share under [`FINES_MM`] in the feed (0–1).
    pub fines: f64,
    /// Share of those fines the screen leaves in the product (0–1).
    pub kept: f64,
    /// Al₂O₃ and SiO₂ in the lumps (0–1).
    pub lump: [f64; 2],
    /// Al₂O₃ and SiO₂ in the fines (0–1).
    pub fine: [f64; 2],
}

impl Default for Bauxite {
    fn default() -> Self {
        Bauxite {
            tonnes: 1_000_000.0,
            fines: 0.3775,
            kept: FINES_KEPT,
            lump: [0.46, 0.025],
            fine: [0.36, 0.09],
        }
    }
}

/// Run the bauxite route. Parts: fines, Al₂O₃, SiO₂.
pub fn bauxite(p: &Bauxite) -> Result<Balance, &'static str> {
    let fines = p.tonnes * p.fines;
    let lumps = p.tonnes - fines;
    let of = |name, lumps: f64, fines: f64| {
        let ox = |k: usize| lumps * p.lump[k] + fines * p.fine[k];
        stream(name, lumps + fines, vec![fines, ox(0), ox(1)])
    };
    Balance::by_difference(
        &["Fines under 2.5 mm", "Al₂O₃", "SiO₂"],
        of("Feed", lumps, fines),
        vec![of("Washed bauxite", lumps, fines * p.kept)],
        "Fines washed out",
    )
}

/// Minerals in tin ground: name, magnetic, conductor.
pub const MINERALS: [(&str, bool, bool); 6] = [
    ("Cassiterite", false, true),
    ("Ilmenite", true, true),
    ("Monazite", true, false),
    ("Xenotime", true, false),
    ("Zircon", false, false),
    ("Quartz and clay", false, false),
];
/// Falcon concentrator Sn recovery (Table 4).
pub const SN_ROUGHER: (f64, f64) = (0.9037, 0.0163);
/// Shaking table Sn recovery and concentrate grade (Table 5).
pub const SN_TABLE: (f64, f64) = (0.7803, 0.5431);

/// Alluvial tin: gravity, then the amang split by magnet and high tension.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tin {
    /// Ground treated, t.
    pub tonnes: f64,
    /// Sn in the ground (0–1).
    pub sn: f64,
    /// Ilmenite, monazite, xenotime and zircon in the ground (0–1).
    pub heavies: [f64; 4],
    /// Recovery of each mineral to the gravity concentrate, in [`MINERALS`]
    /// order (0–1).
    pub gravity: [f64; 6],
    /// Share of each mineral the magnet sends to the right side (0.5–1).
    pub magnet: f64,
    /// Share the high-tension roll sends to the right side (0.5–1).
    pub tension: f64,
}

impl Default for Tin {
    fn default() -> Self {
        let sn = SN_ROUGHER.0 * SN_TABLE.0;
        Tin {
            tonnes: 1_000_000.0,
            sn: 0.0005,
            heavies: [0.002, 0.0002, 0.0001, 0.0005],
            gravity: [sn, 0.6, 0.6, 0.6, 0.6, 0.0003],
            magnet: 0.95,
            tension: 0.95,
        }
    }
}

/// Run the tin route. Parts are the [`MINERALS`]; outlets are tin concentrate,
/// ilmenite, rare-earth concentrate, zircon, and gravity tailings.
pub fn tin(p: &Tin) -> Result<Balance, &'static str> {
    let mut share = [0.0; 6];
    share[0] = p.sn / SN_IN_SNO2;
    share[1..5].copy_from_slice(&p.heavies);
    share[5] = 1.0 - share[..5].iter().sum::<f64>();
    let outlet = |name, magnetic: bool, conductor: bool| {
        let parts: Vec<f64> = MINERALS
            .iter()
            .enumerate()
            .map(|(m, &(_, mag, cond))| {
                let right = |eff: f64, side: bool| if side { eff } else { 1.0 - eff };
                p.tonnes
                    * share[m]
                    * p.gravity[m]
                    * right(p.magnet, mag == magnetic)
                    * right(p.tension, cond == conductor)
            })
            .collect();
        stream(name, parts.iter().sum(), parts)
    };
    Balance::by_difference(
        &MINERALS.map(|m| m.0),
        stream("Ground", p.tonnes, share.map(|s| p.tonnes * s).to_vec()),
        vec![
            outlet("Tin concentrate", false, true),
            outlet("Ilmenite concentrate", true, true),
            outlet("Rare-earth concentrate", true, false),
            outlet("Zircon concentrate", false, false),
        ],
        "Gravity tailings",
    )
}

/// The spiral test's two runs: (name, SiO₂ recovery, product SiO₂).
pub const SPIRAL: [(&str, f64, f64); 2] = [
    ("high yield", 0.8819, 0.9918),
    ("low yield", 0.6847, 0.9899),
];
/// Fe₂O₃ in the high-yield spiral product (Table 11).
pub const SPIRAL_FE2O3: f64 = 0.00021;

/// Silica sand: scrub and deslime, spirals, then magnets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Silica {
    /// Feed, t.
    pub tonnes: f64,
    /// SiO₂ and Fe₂O₃ in the feed (0–1).
    pub feed: [f64; 2],
    /// Mass lost as slimes (0–1) and its SiO₂ and Fe₂O₃.
    pub slimes: (f64, [f64; 2]),
    /// Spiral SiO₂ recovery and product SiO₂ (0–1).
    pub spiral: (f64, f64),
    /// Fe₂O₃ in the spiral product (0–1).
    pub spiral_fe: f64,
    /// Share of that Fe₂O₃ the magnets take out (0–1).
    pub mag_removal: f64,
    /// Share of the spiral product's mass the magnets take with it (0–1).
    pub mag_mass: f64,
}

impl Default for Silica {
    fn default() -> Self {
        Silica {
            tonnes: 500_000.0,
            // So that the washed sand is the spiral test's 99.20% feed.
            feed: [0.992 * 0.95 + 0.92 * 0.05, 0.001],
            slimes: (0.05, [0.92, 0.005]),
            spiral: (SPIRAL[0].1, SPIRAL[0].2),
            spiral_fe: SPIRAL_FE2O3,
            mag_removal: 0.6,
            mag_mass: 0.02,
        }
    }
}

/// Run the silica route. Parts: SiO₂, Fe₂O₃.
pub fn silica(p: &Silica) -> Result<Balance, &'static str> {
    let slimes = p.tonnes * p.slimes.0;
    let slimes = stream("Slimes", slimes, p.slimes.1.map(|g| g * slimes).to_vec());
    let washed_si = p.tonnes * p.feed[0] - slimes.parts[0];
    let (t, si) = separate(
        p.tonnes - slimes.t,
        washed_si / (p.tonnes - slimes.t).max(1e-12),
        p.spiral.0,
        p.spiral.1,
    );
    let fe = t * p.spiral_fe;
    let magnetics = stream(
        "Magnetics",
        t * p.mag_mass,
        vec![si * p.mag_mass, fe * p.mag_removal],
    );
    let product = stream(
        "Silica sand",
        t - magnetics.t,
        vec![si - magnetics.parts[0], fe - magnetics.parts[1]],
    );
    let b = Balance::by_difference(
        &["SiO₂", "Fe₂O₃"],
        stream("Feed", p.tonnes, p.feed.map(|g| g * p.tonnes).to_vec()),
        vec![product, slimes, magnetics],
        "Spiral rejects",
    )?;
    // The two oxides are separate parts of the sand, so they add up too.
    let over = std::iter::once(&b.feed)
        .chain(&b.out)
        .any(|s| s.parts.iter().sum::<f64>() > s.t * (1.0 + 1e-9));
    if over {
        return Err("SiO₂ and Fe₂O₃ together come to more than the whole sand. Lower one of them.");
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_routes() -> Vec<Balance> {
        [
            iron(&Iron::magnetic()),
            iron(&Iron::mozley(0)),
            iron(&Iron::mozley(1)),
            bauxite(&Bauxite::default()),
            tin(&Tin::default()),
            silica(&Silica::default()),
        ]
        .into_iter()
        .map(|b| b.expect("the default inputs balance"))
        .collect()
    }

    #[test]
    fn every_route_closes_and_no_stream_is_impossible() {
        for b in all_routes() {
            assert!(b.closure() < 1e-6, "{} {}", b.out[0].name, b.closure());
            for s in &b.out {
                assert!(s.t >= 0.0 && (0..b.parts.len()).all(|i| s.grade(i) <= 1.0 + 1e-12));
            }
        }
    }

    #[test]
    fn tin_account_reproduces_tables_4_and_5() {
        let (feed, r) = account(&[(38.78, 1.63), (61.22, 0.11)]);
        assert!((feed - 0.70).abs() < 0.01 && (r[0] * 100.0 - 90.37).abs() < 0.1);
        let (feed, r) = account(&[
            (2.37, 54.31),
            (12.70, 0.81),
            (38.34, 0.11),
            (7.30, 1.66),
            (25.96, 0.08),
            (3.51, 1.35),
            (9.82, 0.28),
        ]);
        assert!((feed - 1.63).abs() < 0.1 && (r[0] * 100.0 - 78.03).abs() < 0.1);
    }

    #[test]
    fn two_tin_stages_give_the_published_mass_pull() {
        let (t, v) = separate(100.0, 0.0070, SN_ROUGHER.0, SN_ROUGHER.1);
        assert!((t - 38.78).abs() < 0.2, "{t}");
        let (t, _) = separate(t, v / t, SN_TABLE.0, SN_TABLE.1);
        assert!((t - 0.92).abs() < 0.02, "{t}");
    }

    #[test]
    fn silica_account_reproduces_the_spiral_test() {
        let (feed, r) = account(&[(88.22, 99.18), (10.77, 99.36), (1.02, 98.84)]);
        assert!((feed - 99.20).abs() < 0.01 && (r[0] * 100.0 - 88.19).abs() < 0.1);
        let (_, r) = account(&[(68.55, 98.99), (22.09, 99.43), (9.36, 99.32)]);
        assert!((r[0] * 100.0 - 68.47).abs() < 0.1);
    }

    #[test]
    fn bukit_goh_fines_from_the_sieves() {
        for (k, want) in [(0, 36.0), (1, 44.0), (2, 31.0)] {
            let got = passing(&BUKIT_GOH[k].1, FINES_MM).expect("in range");
            assert!((got - want).abs() < 1.0, "{k} {got}");
        }
        // The paper prints 40% for the fourth sample; its own sieves give 35%.
        let got = passing(&BUKIT_GOH[3].1, FINES_MM).expect("in range");
        assert!((got - 34.6).abs() < 0.1, "{got}");
        assert_eq!(passing(&BUKIT_GOH[0].1, 50.0), None);
    }

    #[test]
    fn mozley_mass_pull_and_upgrade() {
        for (k, pull) in [(0, 33.50), (1, 42.20)] {
            let p = Iron::mozley(k);
            let b = iron(&p).unwrap();
            assert!((b.out[0].t / b.feed.t * 100.0 - pull).abs() < 0.05);
            let up = (b.out[0].grade(0) - b.feed.grade(0)) / FE_IN_FE3O4 * 100.0;
            assert!((up - KL_MOZLEY[k].4).abs() < 1e-9);
        }
    }

    #[test]
    fn kuala_lipis_plant_concentrate_is_saleable_iron() {
        let b = iron(&Iron::magnetic()).unwrap();
        assert!((b.out[0].grade(0) * 100.0 - 64.57).abs() < 0.01);
        assert!((b.out[1].grade(0) * 100.0 - 22.50).abs() < 0.01);
    }

    #[test]
    fn screening_brings_bukit_goh_under_the_limit() {
        let p = Bauxite {
            fines: 0.384,
            ..Bauxite::default()
        };
        let b = bauxite(&p).unwrap();
        assert!((b.out[0].grade(0) - 0.214).abs() < 1e-9);
        assert!(b.out[0].grade(0) < FINES_LIMIT && b.feed.grade(0) > FINES_LIMIT);
    }

    #[test]
    fn the_amang_split_sends_each_mineral_by_its_properties() {
        let perfect = Tin {
            magnet: 1.0,
            tension: 1.0,
            ..Tin::default()
        };
        let b = tin(&perfect).unwrap();
        // Outlets: tin, ilmenite, rare-earth, zircon.
        for (m, o) in [(0, 0), (1, 1), (2, 2), (3, 2), (4, 3), (5, 3)] {
            let in_concentrate: f64 = (0..4).map(|k| b.out[k].parts[m]).sum();
            assert!((b.out[o].parts[m] - in_concentrate).abs() < 1e-9, "{m}");
        }
        let b = tin(&Tin::default()).unwrap();
        let sn: f64 = (0..4).map(|k| b.recovery(k, 0)).sum();
        assert!((sn - SN_ROUGHER.0 * SN_TABLE.0).abs() < 1e-9);
    }

    #[test]
    fn magnets_take_iron_out_of_silica() {
        let b = silica(&Silica::default()).unwrap();
        assert!((b.out[0].grade(0) - SPIRAL[0].2).abs() < 1e-9);
        assert!((b.out[0].grade(1) - SPIRAL_FE2O3 * 0.4 / 0.98).abs() < 1e-12);
    }

    #[test]
    fn impossible_inputs_are_refused() {
        let rich = Iron {
            conc_fe: 0.10,
            recovery: 0.9,
            ..Iron::magnetic()
        };
        assert!(iron(&rich).is_err());
        let no_iron = Silica {
            feed: [0.9884, 0.0],
            ..Silica::default()
        };
        assert!(silica(&no_iron).is_err());
        let over_100 = Silica {
            feed: [0.992, 0.02],
            slimes: (0.0, [0.0, 0.0]),
            ..Silica::default()
        };
        assert!(silica(&over_100).is_err());
    }
}
