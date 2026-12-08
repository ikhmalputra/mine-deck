//! E45 · Sample district: a simulated licence with a hidden answer.
//!
//! A seed makes one district: rolling ground, rock units, two to four mapped
//! shear zones, maybe a forest reserve, and, in half of the districts, one to
//! three gold shoots on some of the shears. The rest are barren. The district
//! answers the field requests the deck makes (a soil sample, a magnetic
//! reading, a passive-seismic station, a metre of drill core) with lab noise,
//! and keeps its true grade for scoring.
//!
//! The model is frozen in `crates/app/fixtures/district/preregistration.json`.
//!
//! What it shares with the deck: every shear is mapped, so the deck's
//! structure layer reads the true traces, and barren shears are the only
//! decoys; the rock map is the true surface geology; density has no error.
//! The truth is a set of planar veins with a lognormal nugget, which no
//! estimator in the deck assumes.

use mine_deck_platform::SplitMix64;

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

        District {
            seed,
            shears,
            shoots,
            reserve,
            relief,
            weathering,
            granite,
            volcanics,
            alluvium,
        }
    }

    /// Whether any shoot exists.
    pub fn holds_gold(&self) -> bool {
        !self.shoots.is_empty()
    }

    /// Ground surface elevation, m.
    pub fn surface(&self, x: f64, y: f64) -> f64 {
        let [a1, l1, p1, a2, l2, p2] = self.relief;
        150.0 + a1 * (x / l1 + p1).sin() + a2 * (y / l2 + p2).cos()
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
        let cover = if self.lithology(x, y) == "Alluvium" {
            0.3
        } else {
            1.0
        };
        let mut au = 2.0 * lognormal(r, 0.5);
        let mut ars = 8.0;
        for s in &self.shears {
            ars += 40.0 * (-(s.trace_distance(x, y) / 140.0).powi(2)).exp();
        }
        for s in &self.shoots {
            let t = self.shears[s.shear].trace_distance(x, y);
            let k = self.along(s, x, y) * cover * (-s.top / 30.0).exp();
            au += 25.0 * s.peak * (-(t / 70.0).powi(2)).exp() * k;
            ars += 90.0 * (-(t / 140.0).powi(2)).exp() * k;
        }
        (au, ars * lognormal(r, 0.35))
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
}
