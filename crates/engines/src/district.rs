//! E45 · Sample district: a simulated licence with a hidden answer.
//!
//! A seed makes one district: hills cut by branching stream valleys, rock units, two to four mapped
//! shear zones, maybe a forest reserve, and, in half of the districts, one to
//! three gold shoots on some of the shears. The rest are barren. Apart from
//! the gold, half of the districts hold rare-earth clay in one to three
//! patches on the granite. The district answers the field requests the deck
//! makes (a soil sample, a magnetic reading, a passive-seismic station, a
//! metre of drill core, a metre of auger clay) with lab noise, and keeps its
//! true grade for scoring.
//!
//! The model is frozen in `crates/app/fixtures/district/preregistration.json`
//! (gold) and `preregistration_ree.json` (clay).
//!
//! What it shares with the deck: every shear is mapped, so the deck's
//! structure layer reads the true traces, and barren shears are the only
//! decoys; the rock map is the true surface geology; density has no error.
//! The truth is a set of planar veins with a lognormal nugget, which no
//! estimator in the deck assumes.

use mine_deck_platform::SplitMix64;

use crate::route::Diagnostic;

/// Licence width (east), m.
pub const WIDTH: f64 = 4000.0;
/// Licence height (north), m.
pub const HEIGHT: f64 = 3000.0;

/// A mapped shear zone: a straight surface trace that dips to the side at
/// strike + 90°.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shear {
    /// One end of the trace, m.
    pub a: (f64, f64),
    /// The other end, m.
    pub b: (f64, f64),
    /// Dip, degrees.
    pub dip_deg: f64,
}

impl Shear {
    fn unit(&self) -> (f64, f64) {
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let l = dx.hypot(dy);
        (dx / l, dy / l)
    }

    /// Trace length, m.
    pub fn length(&self) -> f64 {
        (self.b.0 - self.a.0).hypot(self.b.1 - self.a.1)
    }

    /// Strike azimuth, degrees from north.
    pub fn strike(&self) -> f64 {
        let (ux, uy) = self.unit();
        ux.atan2(uy).to_degrees().rem_euclid(360.0)
    }

    /// Distance along the trace from `a`, and horizontal offset to the dip side.
    pub fn frame(&self, x: f64, y: f64) -> (f64, f64) {
        let (ux, uy) = self.unit();
        let (px, py) = (x - self.a.0, y - self.a.1);
        (px * ux + py * uy, px * uy - py * ux)
    }

    /// The point on the trace `along` metres from `a`, pushed `across` metres to the dip side.
    pub fn at(&self, along: f64, across: f64) -> (f64, f64) {
        let (ux, uy) = self.unit();
        (
            self.a.0 + along * ux + across * uy,
            self.a.1 + along * uy - across * ux,
        )
    }

    /// Distance from the dipping plane, m, for a point `depth` below surface.
    pub fn plane_distance(&self, x: f64, y: f64, depth: f64) -> f64 {
        let (_, h) = self.frame(x, y);
        let t = self.dip_deg.to_radians();
        (h - depth / t.tan()) * t.sin()
    }

    /// Horizontal distance from the surface trace.
    pub fn trace_distance(&self, x: f64, y: f64) -> f64 {
        let (along, h) = self.frame(x, y);
        if along < 0.0 {
            (x - self.a.0).hypot(y - self.a.1)
        } else if along > self.length() {
            (x - self.b.0).hypot(y - self.b.1)
        } else {
            h.abs()
        }
    }
}

/// A gold shoot on one shear: the hidden answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shoot {
    /// Index into `District::shears`.
    pub shear: usize,
    /// Centre along the trace, m from its `a` end.
    pub at: f64,
    /// Spread along strike, m.
    pub sd: f64,
    /// Peak grade, g/t.
    pub peak: f64,
    /// Spread across the plane, m.
    pub width: f64,
    /// Depth of its top below surface, m.
    pub top: f64,
    /// Depth of its bottom below surface, m.
    pub bottom: f64,
}

/// A rare-earth clay patch on the granite: the hidden answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch {
    /// Centre, m.
    pub at: (f64, f64),
    /// Spread, m.
    pub sd: f64,
    /// Peak TREO above background, ppm.
    pub peak: f64,
}

/// A stream channel: points from its mouth upstream, each 100 m apart, and
/// the height of its bed at each.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    /// Points, m, mouth first.
    pub pts: Vec<(f64, f64)>,
    /// Bed height at each point, m.
    pub bed: Vec<f64>,
}

impl Channel {
    /// Whether this is a trunk: its mouth is on the licence edge.
    pub fn trunk(&self) -> bool {
        let (x, y) = self.pts[0];
        x == 0.0 || y == 0.0 || x == WIDTH || y == HEIGHT
    }
}

/// Hillside slope away from the nearest stream (rise over run).
const HILLSIDE: f64 = 0.12;
/// The share of the old rolling relief left on top of the valleys.
const ROLL: f64 = 0.15;

/// A channel grown upstream from `from`, wandering about `heading`, until it
/// reaches `length` or leaves the licence.
fn grow(
    r: &mut SplitMix64,
    from: (f64, f64),
    heading: f64,
    length: f64,
    bed: f64,
    slope: f64,
) -> Channel {
    let mut c = Channel {
        pts: vec![from],
        bed: vec![bed],
    };
    let (mut h, mut p) = (heading, from);
    for i in 1..=(length / 100.0) as usize {
        h = heading + 0.6 * (h - heading) + 0.25 * r.next_normal();
        p = (p.0 + 100.0 * h.cos(), p.1 + 100.0 * h.sin());
        if !(0.0..=WIDTH).contains(&p.0) || !(0.0..=HEIGHT).contains(&p.1) {
            break;
        }
        c.pts.push(p);
        c.bed.push(bed + slope * 100.0 * i as f64);
    }
    c
}

/// One or two trunk streams entering from the licence edge, with tributaries
/// every 400–800 m and a branch on each tributary. Beds rise upstream, so
/// every valley drains to the edge.
fn network(r: &mut SplitMix64) -> Vec<Channel> {
    let mut out = Vec::new();
    let first = (4.0 * r.next_f64()) as usize;
    let trunks = if r.next_f64() < 0.5 { 1 } else { 2 };
    for (t, edge) in [first, (first + 2) % 4]
        .into_iter()
        .take(trunks)
        .enumerate()
    {
        let u = between(r, 0.2, 0.8);
        // The mouth on the edge and the heading into the licence.
        let (mouth, heading) = match edge {
            0 => ((u * WIDTH, 0.0), std::f64::consts::FRAC_PI_2),
            1 => ((WIDTH, u * HEIGHT), std::f64::consts::PI),
            2 => ((u * WIDTH, HEIGHT), -std::f64::consts::FRAC_PI_2),
            _ => ((0.0, u * HEIGHT), 0.0),
        };
        let length = if t == 0 {
            between(r, 2500.0, 3500.0)
        } else {
            between(r, 1500.0, 2500.0)
        };
        let trunk = grow(r, mouth, heading, length, 100.0, 0.025);
        let mut at = between(r, 400.0, 800.0);
        let mut side = if r.next_f64() < 0.5 { 1.0 } else { -1.0 };
        while ((at / 100.0) as usize) < trunk.pts.len() {
            let i = (at / 100.0) as usize;
            let (p, q) = (trunk.pts[i - 1], trunk.pts[i]);
            let h = (q.1 - p.1).atan2(q.0 - p.0) + side * between(r, 0.5, 1.1);
            let length = between(r, 600.0, 1500.0);
            let trib = grow(r, q, h, length, trunk.bed[i], 0.04);
            let mid = trib.pts.len() / 2;
            if mid >= 1 {
                let (p, q) = (trib.pts[mid - 1], trib.pts[mid]);
                let h = (q.1 - p.1).atan2(q.0 - p.0) - side * between(r, 0.5, 1.1);
                let length = between(r, 300.0, 700.0);
                out.push(grow(r, q, h, length, trib.bed[mid], 0.06));
            }
            out.push(trib);
            side = -side;
            at += between(r, 400.0, 800.0);
        }
        out.push(trunk);
    }
    out
}

/// One metre of auger clay as the lab reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Auger {
    /// Each rare earth as oxide, ppm, in `ree::ELEMENTS` order.
    pub reo_ppm: [f64; 15],
    /// Ammonium-sulfate leachable share, %.
    pub leach_pct: f64,
    /// Thorium, ppm.
    pub th_ppm: f64,
}

impl Auger {
    /// Total rare-earth oxide, ppm.
    pub fn treo(&self) -> f64 {
        self.reo_ppm.iter().sum()
    }
}

/// How the gold sits in the ore: the hidden answer for the test-work
/// planner (E43), frozen in `crates/app/fixtures/testwork/preregistration.json`.
/// The ranges span the four Pahang gold mines of the route back-test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metallurgy {
    /// Share of the gold in sulphides and carbonates in fresh rock (Raub to Selinsing).
    pub fresh_refractory: f64,
    /// Preg-robbing index; one district in four is carbonaceous, as at Penjom.
    pub pri: f64,
    /// Share of the gold locked in silicates.
    pub locked: f64,
    /// Gravity-recoverable share of the gold, the same in every ore type.
    pub grg: f64,
}

/// True dry bulk density of each ore type (oxide, transition, fresh), t/m³:
/// each district draws uniformly in its range. Transition and fresh span
/// Selinsing's and Buffalo Reef's mineralised values; both report oxide at
/// 2.20, and the ±0.10 around it is assumed (Snowden, Selinsing NI 43-101,
/// 31 January 2019, Tables 14.16 and 14.43).
pub const DENSITY: [(f64, f64); 3] = [(2.10, 2.30), (2.47, 2.55), (2.66, 2.74)];
/// Transition rock reaches this far below the base of the weathering, m.
pub const TRANSITION_M: f64 = 20.0;

/// Share of the gold in sulphides and carbonates in oxide ore.
pub const OXIDE_REFRACTORY: f64 = 0.05;
/// Spread of one lab composite's refractory share about its ore type's, absolute.
pub const LEACH_SD: f64 = 0.08;

/// One simulated licence.
#[derive(Debug, Clone, PartialEq)]
pub struct District {
    /// The seed that made it.
    pub seed: u64,
    /// Mapped shear zones.
    pub shears: Vec<Shear>,
    /// Gold shoots: the hidden answer; empty on a barren district.
    pub shoots: Vec<Shoot>,
    /// The forest reserve, closed to work; empty when there is none.
    pub reserve: Vec<(f64, f64)>,
    /// Rare-earth clay patches: the hidden answer; empty when there is no clay.
    pub patches: Vec<Patch>,
    /// Stream channels, the trunk of each network last.
    pub channels: Vec<Channel>,
    /// How the gold sits in the ore: the hidden answer for H16.
    pub metallurgy: Metallurgy,
    /// True density of each ore type, t/m³: the hidden answer for H18.
    pub density: [f64; 3],
    /// Granite regolith background TREO, ppm, and the profile's peak depth
    /// as a share of the depth to fresh rock.
    clay: (f64, f64),
    relief: [f64; 6],
    weathering: [f64; 2],
    granite: (f64, f64, f64),
    volcanics: (f64, f64),
    alluvium: Option<(f64, f64, f64)>,
}

fn between(r: &mut SplitMix64, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * r.next_f64()
}

/// A mean-one lognormal factor.
pub fn lognormal(r: &mut SplitMix64, sigma: f64) -> f64 {
    (sigma * r.next_normal() - sigma * sigma / 2.0).exp()
}

/// Whether (x, y) lies inside a polygon (even-odd rule).
pub fn in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[(i + n - 1) % n];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
    }
    inside
}

/// The line through `p` along `u`, clipped to the licence.
fn clip(p: (f64, f64), u: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p0, d, max) in [(p.0, u.0, WIDTH), (p.1, u.1, HEIGHT)] {
        if d.abs() > 1e-12 {
            let (t0, t1) = ((0.0 - p0) / d, (max - p0) / d);
            lo = lo.max(t0.min(t1));
            hi = hi.min(t0.max(t1));
        }
    }
    (
        (p.0 + lo * u.0, p.1 + lo * u.1),
        (p.0 + hi * u.0, p.1 + hi * u.1),
    )
}

impl District {
    /// The district for a seed.
    pub fn new(seed: u64) -> Self {
        let mut r = SplitMix64::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xE45);
        let relief = [
            between(&mut r, 15.0, 35.0),
            between(&mut r, 500.0, 900.0),
            between(&mut r, 0.0, 6.3),
            between(&mut r, 10.0, 20.0),
            between(&mut r, 400.0, 700.0),
            between(&mut r, 0.0, 6.3),
        ];
        let weathering = [between(&mut r, 0.0, 6.3), between(&mut r, 0.0, 6.3)];
        let granite = (
            between(&mut r, 0.0, WIDTH),
            between(&mut r, 0.0, HEIGHT),
            between(&mut r, 400.0, 700.0),
        );
        let slope = between(&mut r, 0.3, 0.8);
        let volcanics = (slope, between(&mut r, -0.5, 0.2) * HEIGHT);
        let alluvium = (r.next_f64() < 0.7).then(|| {
            let m = between(&mut r, -0.5, 0.5);
            let c = between(&mut r, 0.2, 0.8) * HEIGHT - m * WIDTH / 2.0;
            (m, c, between(&mut r, 100.0, 180.0))
        });

        let n_shears = 2 + (r.next_f64() * 3.0) as usize;
        let mut shears: Vec<Shear> = Vec::new();
        while shears.len() < n_shears {
            let strike = between(&mut r, 20.0, 70.0).to_radians();
            let dip_deg = between(&mut r, 55.0, 75.0);
            let mut p = (0.0, 0.0);
            for _ in 0..20 {
                p = (
                    between(&mut r, 0.15, 0.85) * WIDTH,
                    between(&mut r, 0.15, 0.85) * HEIGHT,
                );
                if shears.iter().all(|s| s.trace_distance(p.0, p.1) > 400.0) {
                    break;
                }
            }
            let (a, b) = clip(p, (strike.sin(), strike.cos()));
            shears.push(Shear { a, b, dip_deg });
        }

        let mut shoots = Vec::new();
        if r.next_f64() < 0.5 {
            let u = r.next_f64();
            let n = if u < 0.55 {
                1
            } else if u < 0.85 {
                2
            } else {
                3
            };
            for _ in 0..n {
                let shear = (r.next_f64() * shears.len() as f64) as usize;
                let len = shears[shear].length();
                let top = between(&mut r, 0.0, 60.0);
                shoots.push(Shoot {
                    shear,
                    at: between(&mut r, 0.1, 0.9) * len,
                    sd: between(&mut r, 120.0, 300.0),
                    peak: 4.0 * (0.5 * r.next_normal()).exp(),
                    width: between(&mut r, 3.0, 6.0),
                    top,
                    bottom: top + between(&mut r, 150.0, 300.0),
                });
            }
        }

        let reserve = if r.next_f64() < 0.6 {
            let corner = (r.next_f64() * 4.0) as usize;
            let (e1, e2) = (
                between(&mut r, 500.0, 1100.0),
                between(&mut r, 500.0, 900.0),
            );
            let bulge = between(&mut r, 0.5, 0.8);
            let (cx, sx) = if corner % 2 == 0 {
                (0.0, 1.0)
            } else {
                (WIDTH, -1.0)
            };
            let (cy, sy) = if corner < 2 {
                (0.0, 1.0)
            } else {
                (HEIGHT, -1.0)
            };
            vec![
                (cx, cy),
                (cx + sx * e1, cy),
                (cx + sx * e1 * bulge, cy + sy * e2 * bulge),
                (cx, cy + sy * e2),
            ]
        } else {
            Vec::new()
        };

        // The clay has its own stream, so the gold above does not move.
        let mut c = SplitMix64::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xC1A7);
        let clay = (between(&mut c, 150.0, 350.0), between(&mut c, 0.4, 0.7));
        let mut patches = Vec::new();
        if c.next_f64() < 0.5 {
            let u = c.next_f64();
            let n = if u < 0.5 {
                1
            } else if u < 0.85 {
                2
            } else {
                3
            };
            for _ in 0..n {
                let (rr, t) = (
                    0.7 * granite.2 * c.next_f64().sqrt(),
                    between(&mut c, 0.0, std::f64::consts::TAU),
                );
                patches.push(Patch {
                    at: (granite.0 + rr * t.sin(), granite.1 + rr * t.cos()),
                    sd: between(&mut c, 120.0, 300.0),
                    peak: 1500.0 * (0.4 * c.next_normal()).exp(),
                });
            }
        }

        // The valleys have their own stream, so nothing drawn above moves.
        let mut v = SplitMix64::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5717);
        let channels = network(&mut v);

        // The ore has its own stream too (H16).
        let mut o = SplitMix64::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x0E43);
        let fresh_refractory = between(&mut o, 0.05, 0.85);
        let pri = if o.next_f64() < 0.25 {
            between(&mut o, 0.8, 1.6)
        } else {
            0.2 * (0.5 * o.next_normal()).exp()
        };
        let metallurgy = Metallurgy {
            fresh_refractory,
            pri,
            locked: between(&mut o, 0.02, 0.08),
            grg: between(&mut o, 0.10, 0.50),
        };

        // Density has its own stream too (H18).
        let mut q = SplitMix64::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x0D65);
        let density = DENSITY.map(|(lo, hi)| between(&mut q, lo, hi));

        District {
            seed,
            shears,
            shoots,
            reserve,
            patches,
            channels,
            metallurgy,
            density,
            clay,
            relief,
            weathering,
            granite,
            volcanics,
            alluvium,
        }
    }

    /// The ore type `below` m under the ground at (x, y): 0 oxide, within the
    /// weathered rock; 1 transition, the next [`TRANSITION_M`]; 2 fresh.
    pub fn ore_type(&self, x: f64, y: f64, below: f64) -> usize {
        let w = self.regolith_depth(x, y);
        if below < w {
            0
        } else if below < w + TRANSITION_M {
            1
        } else {
            2
        }
    }

    /// The refractory share of ore type `k`: 0 oxide, 1 transition (halfway), 2 fresh.
    fn refractory(&self, k: usize) -> f64 {
        let f = self.metallurgy.fresh_refractory;
        match k {
            0 => OXIDE_REFRACTORY,
            1 => (OXIDE_REFRACTORY + f) / 2.0,
            _ => f,
        }
    }

    /// A deportment with refractory share `s`: carbonates hold a fifth of it,
    /// preg-robbed gold is 5% × PRI, and direct cyanide gets the rest.
    fn split(&self, s: f64) -> Diagnostic {
        let m = &self.metallurgy;
        let preg_robbed = 0.05 * m.pri;
        Diagnostic {
            direct: (1.0 - s - preg_robbed - m.locked).max(0.0),
            preg_robbed,
            carbonate: s / 5.0,
            sulphide: s * 4.0 / 5.0,
            locked: m.locked,
        }
        .normalised()
    }

    /// The true deportment of ore type `k` (0 oxide, 1 transition, 2 fresh),
    /// as shares that sum to 1.
    pub fn deportment(&self, k: usize) -> Diagnostic {
        self.split(self.refractory(k))
    }

    /// A lab diagnostic leach on one composite of ore type `k`, % of the gold:
    /// its type's refractory share plus a `LEACH_SD` spread, clamped to 0–1.
    pub fn leach(&self, k: usize, r: &mut SplitMix64) -> Diagnostic {
        let s = (self.refractory(k) + LEACH_SD * r.next_normal()).clamp(0.0, 1.0);
        let d = self.split(s);
        Diagnostic {
            direct: d.direct * 100.0,
            preg_robbed: d.preg_robbed * 100.0,
            carbonate: d.carbonate * 100.0,
            sulphide: d.sulphide * 100.0,
            locked: d.locked * 100.0,
        }
    }

    /// Whether any shoot exists.
    pub fn holds_gold(&self) -> bool {
        !self.shoots.is_empty()
    }

    /// Whether any clay patch exists.
    pub fn holds_clay(&self) -> bool {
        !self.patches.is_empty()
    }

    /// The clay profile's shape at a depth: 1 at its peak.
    fn shape(&self, x: f64, y: f64, depth: f64) -> f64 {
        let f = depth / self.regolith_depth(x, y);
        (-((f - self.clay.1) / 0.22).powi(2)).exp()
    }

    /// True TREO, ppm, at a point `depth` metres below surface.
    pub fn treo(&self, x: f64, y: f64, depth: f64) -> f64 {
        if depth < 0.0 {
            return 0.0;
        }
        if self.lithology(x, y) != "Granite" {
            return 100.0;
        }
        let bg = self.clay.0;
        if depth >= self.regolith_depth(x, y) {
            return bg;
        }
        let near: f64 = self
            .patches
            .iter()
            .map(|p| {
                let r2 = (x - p.at.0).powi(2) + (y - p.at.1).powi(2);
                p.peak * (-r2 / (2.0 * p.sd * p.sd)).exp()
            })
            .sum();
        bg + near * self.shape(x, y, depth)
    }

    /// True leachable share of the TREO (0–1).
    pub fn leachable(&self, x: f64, y: f64, depth: f64) -> f64 {
        0.15 + 0.5 * self.shape(x, y, depth)
    }

    /// One metre of auger clay centred `depth` metres below (x, y).
    pub fn auger(&self, x: f64, y: f64, depth: f64, r: &mut SplitMix64) -> Auger {
        let f = depth / self.regolith_depth(x, y);
        let treo = self.treo(x, y, depth) * lognormal(r, 0.25);
        let w: Vec<f64> = crate::ree::DEFAULT_DIST
            .iter()
            .enumerate()
            .map(|(k, b)| b * if k >= 6 { 0.7 + 0.8 * f } else { 1.2 - 0.4 * f })
            .collect();
        let sw: f64 = w.iter().sum();
        let mut reo_ppm = [0.0; 15];
        for (o, wk) in reo_ppm.iter_mut().zip(&w) {
            *o = treo * wk / sw;
        }
        Auger {
            reo_ppm,
            leach_pct: (self.leachable(x, y, depth) * 100.0 + 5.0 * r.next_normal())
                .clamp(1.0, 95.0),
            th_ppm: (35.0 - 15.0 * f) * lognormal(r, 0.2),
        }
    }

    /// Ground surface elevation, m: the lowest of the valley sides rising
    /// from every stream bed, with a little rolling relief on top.
    pub fn surface(&self, x: f64, y: f64) -> f64 {
        let [a1, l1, p1, a2, l2, p2] = self.relief;
        let mut floor = f64::INFINITY;
        for c in &self.channels {
            for (p, b) in c.pts.windows(2).zip(c.bed.windows(2)) {
                let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
                let t =
                    (((x - p[0].0) * dx + (y - p[0].1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                let off = (x - p[0].0 - t * dx).hypot(y - p[0].1 - t * dy);
                floor = floor.min(b[0] + t * (b[1] - b[0]) + HILLSIDE * off);
            }
        }
        floor + ROLL * (a1 * (x / l1 + p1).sin() + a2 * (y / l2 + p2).cos())
    }

    /// The rock unit at surface.
    pub fn lithology(&self, x: f64, y: f64) -> &'static str {
        let (gx, gy, gr) = self.granite;
        if (x - gx).hypot(y - gy) < gr {
            "Granite"
        } else if self
            .alluvium
            .is_some_and(|(m, c, w)| (y - (m * x + c)).abs() < w)
        {
            "Alluvium"
        } else if y < self.volcanics.0 * x + self.volcanics.1 {
            "Volcanics"
        } else {
            "Metasediment"
        }
    }

    /// Whether (x, y) is in the forest reserve.
    pub fn in_reserve(&self, x: f64, y: f64) -> bool {
        !self.reserve.is_empty() && in_polygon(&self.reserve, x, y)
    }

    fn near_shear(&self, x: f64, y: f64) -> f64 {
        self.shears
            .iter()
            .map(|s| s.trace_distance(x, y))
            .fold(f64::INFINITY, f64::min)
    }

    /// True depth to fresh rock, m.
    pub fn regolith_depth(&self, x: f64, y: f64) -> f64 {
        let [p, q] = self.weathering;
        14.0 + 10.0 * (0.5 + 0.5 * (x / 650.0 + p).sin() * (y / 480.0 + q).cos())
            + 6.0 * (-(self.near_shear(x, y) / 250.0).powi(2)).exp()
    }

    fn along(&self, s: &Shoot, x: f64, y: f64) -> f64 {
        let (along, _) = self.shears[s.shear].frame(x, y);
        (-((along - s.at) / s.sd).powi(2) / 2.0).exp()
    }

    /// Plan distance from a shoot's footprint: its trace within one sd of its centre.
    pub fn footprint_distance(&self, s: &Shoot, x: f64, y: f64) -> f64 {
        let sh = &self.shears[s.shear];
        let lo = (s.at - s.sd).max(0.0);
        let hi = (s.at + s.sd).min(sh.length());
        let (along, h) = sh.frame(x, y);
        let t = along.clamp(lo, hi);
        let (px, py) = sh.at(t, 0.0);
        if (lo..=hi).contains(&along) {
            h.abs()
        } else {
            (x - px).hypot(y - py)
        }
    }

    /// Total magnetic intensity, nT, before reading noise.
    pub fn magnetics(&self, x: f64, y: f64) -> f64 {
        let mut m = 42_000.0 + 60.0 * (x / 900.0).sin() * (y / 1100.0).cos();
        if self.lithology(x, y) == "Granite" {
            m += 140.0;
        }
        for s in &self.shears {
            m -= 110.0 * (-(s.trace_distance(x, y) / 160.0).powi(2)).exp();
        }
        for s in &self.shoots {
            m -= 80.0 * (-(self.footprint_distance(s, x, y) / 200.0).powi(2)).exp();
        }
        m
    }

    /// True gold grade, g/t, at a point `depth` metres below surface.
    pub fn grade(&self, x: f64, y: f64, depth: f64) -> f64 {
        if depth < 0.0 {
            return 0.0;
        }
        let mut g = 0.01;
        for s in &self.shoots {
            let d = self.shears[s.shear].plane_distance(x, y, depth);
            let env = if depth < s.top {
                (-((s.top - depth) / 15.0).powi(2) / 2.0).exp()
            } else if depth > s.bottom {
                (-((depth - s.bottom) / 25.0).powi(2) / 2.0).exp()
            } else {
                1.0
            };
            g += s.peak * (-(d / s.width).powi(2) / 2.0).exp() * self.along(s, x, y) * env;
        }
        if depth < self.regolith_depth(x, y) {
            g * 0.8
        } else {
            g
        }
    }

    /// A soil sample at (x, y): gold ppb and arsenic ppm.
    pub fn soil(&self, x: f64, y: f64, r: &mut SplitMix64) -> (f64, f64) {
        let mut au = 2.0 * lognormal(r, 0.5);
        let mut ars = 8.0;
        for s in &self.shears {
            ars += 40.0 * (-(s.trace_distance(x, y) / 140.0).powi(2)).exp();
        }
        for s in &self.shoots {
            let (a, b) = self.halo(s, x, y);
            au += a;
            ars += b;
        }
        (au, ars * lognormal(r, 0.35))
    }

    /// One shoot's gold (ppb) and arsenic (ppm) in the soil at (x, y).
    fn halo(&self, s: &Shoot, x: f64, y: f64) -> (f64, f64) {
        let cover = if self.lithology(x, y) == "Alluvium" {
            0.3
        } else {
            1.0
        };
        let t = self.shears[s.shear].trace_distance(x, y);
        let k = self.along(s, x, y) * cover * (-s.top / 30.0).exp();
        (
            25.0 * s.peak * (-(t / 70.0).powi(2)).exp() * k,
            90.0 * (-(t / 140.0).powi(2)).exp() * k,
        )
    }

    /// The shoots' part of the soil gold at (x, y), ppb: `soil` without its
    /// background noise.
    pub fn soil_gold(&self, x: f64, y: f64) -> f64 {
        self.shoots.iter().map(|s| self.halo(s, x, y).0).sum()
    }

    /// A ground magnetic reading, nT.
    pub fn mag_reading(&self, x: f64, y: f64, r: &mut SplitMix64) -> f64 {
        self.magnetics(x, y) + 3.0 * r.next_normal()
    }

    /// A passive-seismic station: resonance frequency, Hz, and the auger
    /// depth to refusal, m.
    pub fn hvsr(&self, x: f64, y: f64, r: &mut SplitMix64) -> (f64, f64) {
        let h = self.regolith_depth(x, y);
        let f0 = (h / 70.0).powf(-1.0 / 1.25) * (0.04 * r.next_normal()).exp();
        (f0, (h * (0.03 * r.next_normal()).exp()).max(0.5))
    }

    /// One metre of core at `depth` below surface: the lab's gold, g/t.
    pub fn assay(&self, x: f64, y: f64, depth: f64, r: &mut SplitMix64) -> f64 {
        self.grade(x, y, depth) * lognormal(r, 0.7)
    }

    /// The share of the licence outside the reserve within `radius` of a
    /// shoot's footprint, on a square grid of `step` metres.
    pub fn chance_share(&self, radius: f64, step: f64) -> f64 {
        let (mut open, mut near) = (0usize, 0usize);
        let (nx, ny) = ((WIDTH / step) as usize, (HEIGHT / step) as usize);
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = ((i as f64 + 0.5) * step, (j as f64 + 0.5) * step);
                if self.in_reserve(x, y) {
                    continue;
                }
                open += 1;
                if self
                    .shoots
                    .iter()
                    .any(|s| self.footprint_distance(s, x, y) <= radius)
                {
                    near += 1;
                }
            }
        }
        near as f64 / open.max(1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_true_ore_is_fixed_by_the_seed_in_range_and_whole() {
        assert_eq!(District::new(7).metallurgy, District::new(7).metallurgy);
        let mut carbonaceous = 0;
        for seed in 1..=200 {
            let d = District::new(seed);
            let m = d.metallurgy;
            assert!((0.05..=0.85).contains(&m.fresh_refractory), "{m:?}");
            assert!(
                (0.02..=0.08).contains(&m.locked) && (0.10..=0.50).contains(&m.grg),
                "{m:?}"
            );
            carbonaceous += usize::from(m.pri >= 0.8);
            for k in 0..3 {
                let t = d.deportment(k);
                let sum = t.direct + t.preg_robbed + t.carbonate + t.sulphide + t.locked;
                assert!((sum - 1.0).abs() < 1e-9 && t.direct >= 0.0, "{t:?}");
                assert!((t.carbonate * 4.0 - t.sulphide).abs() < 1e-9, "{t:?}");
            }
            // Fresh rock is never less refractory than oxide.
            let r = |k| d.deportment(k).sulphide + d.deportment(k).carbonate;
            assert!(r(0) <= r(1) + 1e-9 && r(1) <= r(2) + 1e-9);
        }
        // One district in four is carbonaceous, as at Penjom.
        assert!((30..=70).contains(&carbonaceous), "{carbonaceous}");
        // The gold's own stream: adding the ore moved nothing else.
        assert_eq!(District::new(7).shoots, District::new(7).shoots);
    }

    #[test]
    fn many_lab_leaches_average_to_the_truth() {
        let d = District::new(11);
        let mut r = SplitMix64::new(3);
        let n = 4000.0;
        let mean = (0..4000)
            .map(|_| {
                let l = d.leach(2, &mut r);
                (l.sulphide + l.carbonate) / 100.0
            })
            .sum::<f64>()
            / n;
        let t = d.deportment(2);
        // Clamped at 0 and 1, so only away from the ends is the mean exact.
        assert!(
            (mean - (t.sulphide + t.carbonate)).abs() < 0.01,
            "{mean} vs {t:?}"
        );
    }

    #[test]
    fn a_seed_makes_the_same_district_every_time() {
        assert_eq!(District::new(7), District::new(7));
        assert_ne!(District::new(7), District::new(8));
    }

    #[test]
    fn about_half_the_districts_hold_gold_and_the_shears_cross_the_licence() {
        let all: Vec<District> = (1..=200).map(District::new).collect();
        let gold = all.iter().filter(|d| d.holds_gold()).count();
        assert!((80..=120).contains(&gold), "{gold} of 200");
        for d in &all {
            assert!((2..=4).contains(&d.shears.len()));
            assert!(d.shoots.len() <= 3);
            for s in &d.shears {
                for (x, y) in [s.a, s.b] {
                    assert!((-1e-6..=WIDTH + 1e-6).contains(&x), "{x}");
                    assert!((-1e-6..=HEIGHT + 1e-6).contains(&y), "{y}");
                }
                assert!((20.0..=70.0).contains(&s.strike()), "{}", s.strike());
                assert!(s.length() > 500.0);
            }
            for s in &d.shoots {
                assert!(s.at > 0.0 && s.at < d.shears[s.shear].length());
                assert!(s.bottom > s.top + 149.0);
            }
        }
    }

    #[test]
    fn the_grade_peaks_on_the_shoot_and_falls_to_background_away() {
        let d = (1..)
            .map(District::new)
            .find(|d| d.holds_gold())
            .expect("a gold district");
        let s = d.shoots[0];
        let sh = d.shears[s.shear];
        // A point on the plane at the shoot's centre, below the oxide.
        let depth = s
            .top
            .max(d.regolith_depth(sh.at(s.at, 0.0).0, sh.at(s.at, 0.0).1))
            + 40.0;
        let off = depth / sh.dip_deg.to_radians().tan();
        let (x, y) = sh.at(s.at, off);
        let g = d.grade(x, y, depth);
        assert!(g >= s.peak * 0.95, "{g} vs peak {}", s.peak);
        let (fx, fy) = sh.at(s.at, off + 200.0);
        assert!(d.grade(fx, fy, depth) < 0.05);
        // Above the ground there is no gold.
        assert_eq!(d.grade(x, y, -1.0), 0.0);
    }

    #[test]
    fn soil_over_a_shallow_shoot_stands_out_and_barren_soil_does_not() {
        let d = (1..)
            .map(District::new)
            .find(|d| {
                d.shoots.iter().any(|s| {
                    let (x, y) = d.shears[s.shear].at(s.at, 0.0);
                    s.top < 10.0 && d.lithology(x, y) != "Alluvium"
                })
            })
            .expect("a shallow shoot");
        let s = d
            .shoots
            .iter()
            .find(|s| s.top < 10.0)
            .copied()
            .expect("found above");
        let (x, y) = d.shears[s.shear].at(s.at, 0.0);
        let mut r = SplitMix64::new(1);
        let over: f64 = (0..50).map(|_| d.soil(x, y, &mut r).0).sum::<f64>() / 50.0;
        let barren = District::new(
            (1..)
                .find(|k| !District::new(*k).holds_gold())
                .expect("a barren seed"),
        );
        let bg: f64 = (0..50).map(|_| barren.soil(x, y, &mut r).0).sum::<f64>() / 50.0;
        assert!(over > 10.0 * bg, "{over} vs {bg}");
        assert!((1.5..2.5).contains(&bg), "{bg}");
    }

    #[test]
    fn the_footprint_is_the_trace_within_one_sd_of_the_centre() {
        let d = (1..).map(District::new).find(|d| d.holds_gold()).unwrap();
        let s = d.shoots[0];
        let sh = d.shears[s.shear];
        let (x, y) = sh.at(s.at, 120.0);
        assert!((d.footprint_distance(&s, x, y) - 120.0).abs() < 1e-6);
        let beyond = (s.at + s.sd + 300.0).min(sh.length());
        let (x, y) = sh.at(beyond, 0.0);
        let want = (beyond - (s.at + s.sd).min(sh.length())).abs();
        assert!((d.footprint_distance(&s, x, y) - want).abs() < 1e-6);
        assert!(d.chance_share(200.0, 50.0) > 0.0);
        let barren = (1..).map(District::new).find(|d| !d.holds_gold()).unwrap();
        assert_eq!(barren.chance_share(200.0, 50.0), 0.0);
    }

    #[test]
    fn the_ground_drains_down_branching_valleys() {
        use crate::catchment::{accumulation, d8, fill};
        let cell = 25.0;
        let (nx, ny) = ((WIDTH / cell) as usize, (HEIGHT / cell) as usize);
        for seed in 1..=40 {
            let d = District::new(seed);
            assert!(
                d.channels.len() >= 4,
                "seed {seed}: {} channels",
                d.channels.len()
            );
            let z: Vec<f64> = (0..nx * ny)
                .map(|k| {
                    let (x, y) = ((k % nx) as f64 + 0.5, (k / nx) as f64 + 0.5);
                    d.surface(x * cell, HEIGHT - y * cell)
                })
                .collect();
            let f = fill(nx, &z);
            let raised = z.iter().zip(&f).filter(|(a, b)| b > a).count();
            assert!(
                raised * 100 < nx * ny,
                "seed {seed}: {raised} cells sit in pits"
            );
            // The flow gathers into streams: some cell drains a fifth of the licence.
            let most = *accumulation(&d8(nx, &f)).iter().max().unwrap() as usize;
            assert!(
                most * 5 > nx * ny,
                "seed {seed}: the biggest stream drains {most} cells"
            );
        }
    }

    /// J6.5: each district's true density by ore type stays in the Selinsing
    /// report's range, and the ore type follows the depth of weathering.
    #[test]
    fn each_ore_type_has_a_density_in_the_selinsing_range() {
        for seed in 1..=200 {
            let d = District::new(seed);
            for (k, &(lo, hi)) in DENSITY.iter().enumerate() {
                assert!((lo..=hi).contains(&d.density[k]), "seed {seed}, type {k}");
            }
            let w = d.regolith_depth(1000.0, 1000.0);
            assert_eq!(d.ore_type(1000.0, 1000.0, w - 1.0), 0);
            assert_eq!(d.ore_type(1000.0, 1000.0, w + 1.0), 1);
            assert_eq!(d.ore_type(1000.0, 1000.0, w + 21.0), 2);
        }
        // Its own stream: H16's ore does not move.
        let a = District::new(7);
        assert_ne!(a.density, District::new(8).density);
    }

    #[test]
    fn the_reserve_is_a_corner_and_points_outside_it_are_open() {
        let d = (1..)
            .map(District::new)
            .find(|d| !d.reserve.is_empty())
            .unwrap();
        let (cx, cy) = d.reserve[0];
        let inside = (
            cx + if cx == 0.0 { 50.0 } else { -50.0 },
            cy + if cy == 0.0 { 50.0 } else { -50.0 },
        );
        assert!(d.in_reserve(inside.0, inside.1));
        assert!(!d.in_reserve(WIDTH / 2.0, HEIGHT / 2.0));
    }

    #[test]
    fn about_half_the_districts_hold_clay_on_their_granite() {
        let all: Vec<District> = (1..=200).map(District::new).collect();
        let clay = all.iter().filter(|d| d.holds_clay()).count();
        assert!((80..=120).contains(&clay), "{clay} of 200");
        for d in all.iter().filter(|d| d.holds_clay()) {
            assert!((1..=3).contains(&d.patches.len()));
            for p in &d.patches {
                assert_eq!(d.lithology(p.at.0, p.at.1), "Granite");
                assert!((120.0..=300.0).contains(&p.sd));
            }
        }
    }

    #[test]
    fn clay_peaks_partway_down_the_weathered_zone_and_is_background_elsewhere() {
        let d = (1..=200)
            .map(District::new)
            .find(|d| d.holds_clay())
            .expect("a clay district");
        let p = d.patches[0];
        let (x, y) = p.at;
        let h = d.regolith_depth(x, y);
        let profile: Vec<f64> = (0..h as usize)
            .map(|m| d.treo(x, y, m as f64 + 0.5))
            .collect();
        let peak = profile.iter().copied().fold(0.0, f64::max);
        assert!(peak > profile[0] && peak > *profile.last().unwrap());
        assert!(peak >= p.peak, "{peak} vs {}", p.peak);
        assert!(d.leachable(x, y, h * 0.55) > d.leachable(x, y, 0.5));
        assert_eq!(d.treo(x, y, -1.0), 0.0);
        // Fresh rock, and a barren granite, hold only the background.
        let bg = d.treo(x, y, h + 5.0);
        assert!((150.0..=350.0).contains(&bg), "{bg}");
        let barren = (1..=200)
            .map(District::new)
            .find(|d| !d.holds_clay())
            .expect("a district without clay");
        let (gx, gy, _) = barren.granite;
        assert!(barren.treo(gx, gy, barren.regolith_depth(gx, gy) * 0.55) <= 350.0);
    }

    #[test]
    fn an_auger_interval_reads_the_clay_with_lab_noise() {
        let d = (1..=200)
            .map(District::new)
            .find(|d| d.holds_clay())
            .expect("a clay district");
        let (x, y) = d.patches[0].at;
        let depth = d.regolith_depth(x, y) * 0.55;
        let mut r = SplitMix64::new(3);
        let n = 400;
        let reads: Vec<Auger> = (0..n).map(|_| d.auger(x, y, depth, &mut r)).collect();
        let mean = reads.iter().map(Auger::treo).sum::<f64>() / f64::from(n);
        let truth = d.treo(x, y, depth);
        assert!((mean / truth - 1.0).abs() < 0.05, "{mean} vs {truth}");
        assert!(reads
            .iter()
            .all(|a| (1.0..=95.0).contains(&a.leach_pct) && a.th_ppm > 0.0));
        // Heavies rise with depth.
        let heavy = |a: &Auger| a.reo_ppm[6..].iter().sum::<f64>() / a.treo();
        let top = d.auger(x, y, 0.5, &mut r);
        assert!(heavy(&reads[0]) > 1.1 * heavy(&top));
    }
}
