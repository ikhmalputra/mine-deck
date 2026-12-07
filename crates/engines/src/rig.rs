//! E32: auger rig simulator, and E33: helical anchor capacity.
//!
//! E32 drills a seeded, hidden profile of tropical regolith second by second
//! and records what a rig's sensors would. No measured auger log in this
//! ground is published: every coefficient is an assumption until contractor
//! holes calibrate it (`docs/PLAN.md`, robot fleet stage 0).
//!
//! E33 turns anchor installation torque into pull capacity (Hoyt and
//! Clemence 1989), with K from Perko (2009), and cross-checks it against
//! plate bearing in clay (Skempton's Nc = 9).

use mine_deck_platform::SplitMix64;

/// Engine name in reports and checks.
pub const ENGINE: &str = "E32 auger rig simulator";
/// Engine name of the anchor check.
pub const ENGINE_ANCHOR: &str = "E33 anchor capacity";

/// What the bit is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    /// Residual clay at the top.
    Clay,
    /// Soft weathered rock.
    Saprolite,
    /// Weathered rock over fresh rock: refusal is ahead.
    Saprock,
    /// Fresh rock or a corestone: a solid auger stops here.
    Rock,
}

impl Material {
    /// (flight drag kN·m per m, bit torque kN·m, thrust kN, m/min, vibration g)
    fn properties(self) -> (f64, f64, f64, f64, f64) {
        // Stiff clay drag = adhesion 0.2 × su 100 kPa × π D²/2 for D 0.15 m.
        match self {
            Material::Clay => (0.71, 0.4, 8.0, 1.2, 0.10),
            Material::Saprolite => (0.80, 0.8, 15.0, 0.7, 0.25),
            Material::Saprock => (0.80, 1.4, 28.0, 0.3, 0.60),
            Material::Rock => (0.80, 2.2, 40.0, 0.02, 1.50),
        }
    }
}

/// A rig's limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rig {
    /// Rotary head limit, kN·m.
    pub torque_knm: f64,
    /// Push limit, kN.
    pub push_kn: f64,
    /// Pull-back, the load the anchors must hold.
    pub pull_kn: f64,
}

/// The 10 m rig of the robot fleet programme, torque at the top of its range.
pub const RIG_10M: Rig = Rig {
    torque_knm: 4.0,
    push_kn: 40.0,
    pull_kn: 60.0,
};

/// What the sensors record, once a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Seconds since the start.
    pub t_s: f64,
    /// Bit depth, m.
    pub depth_m: f64,
    /// Penetration rate, m/min.
    pub rop_m_min: f64,
    /// Rotary torque, kN·m.
    pub torque_knm: f64,
    /// Push on the string, kN.
    pub thrust_kn: f64,
    /// Rotation, rev/min.
    pub rpm: f64,
    /// Vibration, g.
    pub vib_g: f64,
}

/// A drilled hole. The ground is hidden until the debrief.
#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    /// One sample a second.
    pub log: Vec<Sample>,
    /// Stopped short of the target.
    pub refused: bool,
    truth: Vec<Material>,
}

impl Hole {
    /// The material at each sample of the log.
    pub fn debrief(&self) -> &[Material] {
        &self.truth
    }
    /// Depth reached, m.
    pub fn depth_m(&self) -> f64 {
        self.log.last().map_or(0.0, |s| s.depth_m)
    }
    /// Time spent drilling.
    pub fn minutes(&self) -> f64 {
        self.log.last().map_or(0.0, |s| s.t_s / 60.0)
    }
}

fn between(rng: &mut SplitMix64, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * rng.next_f64()
}

/// A seeded profile as (bottom depth, material), top down: clay, saprolite
/// with the odd corestone, a metre of saprock, then rock.
pub fn profile(seed: u64) -> Vec<(f64, Material)> {
    let mut rng = SplitMix64::new(seed);
    let mut z = between(&mut rng, 1.0, 4.0);
    let mut p = vec![(z, Material::Clay)];
    let rockhead = between(&mut rng, 5.0, 25.0);
    while z < rockhead - 1.0 {
        let end = (z + 1.0).min(rockhead - 1.0);
        if rng.next_f64() < 0.04 {
            let stone = between(&mut rng, 0.3, 1.0).min(end - z);
            p.push((end - stone, Material::Saprolite));
            p.push((end, Material::Rock));
        } else {
            p.push((end, Material::Saprolite));
        }
        z = end;
    }
    p.push((rockhead.max(z), Material::Saprock));
    p.push((f64::INFINITY, Material::Rock));
    p
}

/// Drill `ground` to `target_m`. Refusal is a stalled rotary head, or a
/// minute on rock.
pub fn drill(ground: &[(f64, Material)], rig: Rig, target_m: f64, seed: u64) -> Hole {
    let mut rng = SplitMix64::new(seed ^ 0x5eed);
    // This hole's ground is a little stronger or weaker than the average.
    let site = between(&mut rng, 0.85, 1.15);
    // Sensors in broken ground scatter widely; torque is the steadiest.
    let mut noisy = move |v: f64, sd: f64| (v * (1.0 + sd * rng.next_normal())).max(0.0);
    let (mut depth, mut drag, mut on_rock, mut t) = (0.0, 0.0, 0, 0.0);
    let (mut log, mut truth, mut refused) = (Vec::new(), Vec::new(), false);
    let mut k = 0;
    while depth < target_m && !refused {
        while k + 1 < ground.len() && depth >= ground[k].0 {
            k += 1;
        }
        let m = ground[k].1;
        let (drag_per_m, mut bit, mut thrust, mut rop, mut vib) = m.properties();
        if m == Material::Saprock {
            // It grades in: saprolite at its top, nearly rock at its foot.
            let top = if k > 0 { ground[k - 1].0 } else { 0.0 };
            let f = ((depth - top) / (ground[k].0 - top)).clamp(0.0, 1.0);
            let (above, f) = (
                Material::Saprolite.properties(),
                if f.is_nan() { 1.0 } else { f },
            );
            let mix = |a: f64, b: f64| a + f * (b - a);
            bit = mix(above.1, bit);
            thrust = mix(above.2, thrust);
            rop = mix(above.3, rop);
            vib = mix(above.4, vib);
        }
        let step = noisy(rop, 0.3) / 60.0;
        depth = (depth + step).min(target_m);
        drag += drag_per_m * site * step;
        t += 1.0;
        let torque = noisy(drag + bit * site, 0.1);
        log.push(Sample {
            t_s: t,
            depth_m: depth,
            rop_m_min: step * 60.0,
            torque_knm: torque.min(rig.torque_knm),
            thrust_kn: noisy(thrust * site, 0.25).min(rig.push_kn),
            rpm: noisy(
                60.0 * (1.0 - 0.3 * (torque / rig.torque_knm).min(1.0)),
                0.05,
            ),
            vib_g: noisy(vib, 0.4),
        });
        truth.push(m);
        on_rock = if m == Material::Rock { on_rock + 1 } else { 0 };
        // The stall uses the true torque, so one noisy reading cannot end a hole.
        refused = on_rock >= 60 || drag + bit * site >= rig.torque_knm;
    }
    Hole {
        log,
        refused,
        truth,
    }
}

/// Least-squares rise of torque with depth, kN·m per m.
pub fn torque_per_m(h: &Hole) -> f64 {
    let n = h.log.len().max(1) as f64;
    let mz = h.log.iter().map(|s| s.depth_m).sum::<f64>() / n;
    let mt = h.log.iter().map(|s| s.torque_knm).sum::<f64>() / n;
    let (mut zt, mut zz) = (0.0, 0.0);
    for s in &h.log {
        zt += (s.depth_m - mz) * (s.torque_knm - mt);
        zz += (s.depth_m - mz).powi(2);
    }
    zt / zz
}

/// A hole in a seeded profile.
pub fn simulate(seed: u64, rig: Rig, target_m: f64) -> Hole {
    drill(&profile(seed), rig, target_m, seed)
}

/// What to expect of a hole before it is drilled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outlook {
    /// Mean drilling time.
    pub minutes: f64,
    /// Share of holes that stop short.
    pub refusal: f64,
    /// Median depth reached, m.
    pub depth_m: f64,
}

/// `n` seeded holes with this rig to this depth.
pub fn outlook(rig: Rig, target_m: f64, n: usize) -> Outlook {
    let holes: Vec<Hole> = (0..n)
        .map(|i| simulate(1000 + i as u64, rig, target_m))
        .collect();
    let mut depth: Vec<f64> = holes.iter().map(Hole::depth_m).collect();
    depth.sort_by(f64::total_cmp);
    Outlook {
        minutes: holes.iter().map(Hole::minutes).sum::<f64>() / n.max(1) as f64,
        refusal: holes.iter().filter(|h| h.refused).count() as f64 / n.max(1) as f64,
        depth_m: depth.get(n / 2).copied().unwrap_or(0.0),
    }
}

/// Capacity-to-torque ratio K (1/m) for a shaft of this diameter:
/// K = 1433 d^-0.92 with d in mm (Perko 2009).
pub fn kt_per_m(shaft_mm: f64) -> f64 {
    1433.0 * shaft_mm.powf(-0.92)
}

/// Ultimate pull capacity from installation torque, kN: Q = K T.
pub fn torque_capacity_kn(torque_knm: f64, shaft_mm: f64) -> f64 {
    kt_per_m(shaft_mm) * torque_knm
}

/// Ultimate capacity of one deep helix in clay by plate bearing, kN:
/// A × 9 × su.
pub fn bearing_capacity_kn(helix_mm: f64, su_kpa: f64) -> f64 {
    let d = helix_mm / 1000.0;
    std::f64::consts::PI / 4.0 * d * d * 9.0 * su_kpa
}

/// What the crew must do to hold a pull load.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anchoring {
    /// Anchors to install.
    pub anchors: usize,
    /// Installation torque each anchor must reach, kN·m.
    pub torque_knm: f64,
    /// Ultimate load each anchor must carry, kN.
    pub each_kn: f64,
    /// What one helix gives by bearing, kN.
    pub bearing_kn: f64,
}

/// The fewest anchors (at least `min`) whose bearing carries `pull_kn` × the
/// safety factor, and the torque each must reach. `None` for sizes that are
/// not positive.
pub fn anchoring(
    pull_kn: f64,
    safety: f64,
    min: usize,
    shaft_mm: f64,
    helix_mm: f64,
    su_kpa: f64,
) -> Option<Anchoring> {
    let bearing = bearing_capacity_kn(helix_mm, su_kpa);
    let load = pull_kn * safety;
    if !(shaft_mm > 0.0 && bearing > 0.0 && load > 0.0 && load.is_finite()) {
        return None;
    }
    let anchors = ((load / bearing).ceil() as usize).max(min).max(1);
    let each = load / anchors as f64;
    Some(Anchoring {
        anchors,
        torque_knm: each / kt_per_m(shaft_mm),
        each_kn: each,
        bearing_kn: bearing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_drills_the_same_hole() {
        assert_eq!(simulate(3, RIG_10M, 10.0), simulate(3, RIG_10M, 10.0));
        assert_ne!(simulate(3, RIG_10M, 10.0), simulate(4, RIG_10M, 10.0));
        assert_ne!(profile(3), profile(4), "the ground itself must vary");
        let h = simulate(3, RIG_10M, 10.0);
        assert_eq!(h.log.len(), h.debrief().len());
    }

    #[test]
    fn stiff_clay_torque_grows_inside_the_plans_band() {
        // docs/PLAN.md E32: 0.5–1 kN·m per metre of 150 mm auger.
        let strong = Rig {
            torque_knm: 100.0,
            ..RIG_10M
        };
        let h = drill(&[(f64::INFINITY, Material::Clay)], strong, 8.0, 1);
        let per_m = torque_per_m(&h);
        assert!((0.5..=1.0).contains(&per_m), "{per_m}");
    }

    #[test]
    fn rock_and_the_torque_limit_both_refuse() {
        let rock = drill(
            &[(2.0, Material::Clay), (9.0, Material::Rock)],
            RIG_10M,
            8.0,
            1,
        );
        assert!(rock.refused && rock.depth_m() < 2.1, "{}", rock.depth_m());
        assert_eq!(rock.debrief().last(), Some(&Material::Rock));
        // 4 kN·m at about 0.7 kN·m per metre: the head stalls near 5 m.
        let stall = drill(&[(f64::INFINITY, Material::Clay)], RIG_10M, 10.0, 1);
        assert!(stall.refused && (3.5..7.0).contains(&stall.depth_m()));
        assert!(stall
            .log
            .iter()
            .all(|s| s.torque_knm <= RIG_10M.torque_knm && s.thrust_kn <= RIG_10M.push_kn));
        let shallow = drill(&[(f64::INFINITY, Material::Clay)], RIG_10M, 2.0, 1);
        assert!(!shallow.refused && shallow.depth_m() == 2.0);
    }

    #[test]
    fn a_stronger_rig_never_stops_shorter() {
        for seed in 0..30 {
            let weak = simulate(seed, RIG_10M, 10.0);
            let strong = simulate(
                seed,
                Rig {
                    torque_knm: 8.0,
                    ..RIG_10M
                },
                10.0,
            );
            assert!(strong.depth_m() >= weak.depth_m(), "seed {seed}");
        }
        let o = outlook(RIG_10M, 10.0, 100);
        assert!(
            o.refusal > 0.5 && o.depth_m < 10.0 && o.minutes > 1.0,
            "{o:?}"
        );
    }

    #[test]
    fn perko_k_agrees_in_both_published_unit_forms() {
        // K = 22.285 d^-0.9195 in 1/ft with d in inches (Hubbell, citing Perko).
        for mm in [38.0, 73.0, 89.0, 219.0] {
            let imperial = 22.285 * (mm / 25.4_f64).powf(-0.9195) / 0.3048;
            let k = kt_per_m(mm);
            assert!(
                (k - imperial).abs() < 0.01 * imperial,
                "{mm}: {k} {imperial}"
            );
        }
        assert!((torque_capacity_kn(2.0, 73.0) - 2.0 * kt_per_m(73.0)).abs() < 1e-12);
    }

    #[test]
    fn anchors_are_added_until_bearing_holds_the_pull() {
        // 250 mm helix, su 100 kPa: π/4 × 0.0625 × 900 = 44.18 kN.
        assert!((bearing_capacity_kn(250.0, 100.0) - 44.178_646).abs() < 1e-5);
        // 60 kN × 2 = 120 kN needs 3 helices, 40 kN each.
        let a = anchoring(60.0, 2.0, 2, 73.0, 250.0, 100.0).unwrap();
        assert_eq!(a.anchors, 3);
        assert!((a.each_kn - 40.0).abs() < 1e-9);
        assert!((a.torque_knm - 40.0 / kt_per_m(73.0)).abs() < 1e-9);
        assert!(a.each_kn <= a.bearing_kn);
        assert_eq!(
            anchoring(10.0, 2.0, 2, 73.0, 250.0, 100.0).unwrap().anchors,
            2
        );
        assert!(anchoring(60.0, 2.0, 2, 73.0, 250.0, 0.0).is_none());
    }
}
