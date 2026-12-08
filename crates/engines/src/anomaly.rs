//! E38 soil anomalies: level gold in soil by rock domain, flag samples above
//! a robust threshold, link them into anomalies, and ask whether the
//! strongest one beats what the same values give when shuffled among the
//! stations. The rules are frozen in the app's
//! `fixtures/soil_signal/preregistration.json`.
//!
//! Reference: Reimann, Filzmoser and Garrett (2005), "Background and
//! threshold: critical comparison of methods of determination", *Science of
//! the Total Environment* 346, 1–16 (the median ± 2 MAD rule on log data).

use std::collections::HashMap;

use mine_deck_platform::SplitMix64;

/// A domain needs this many samples for its own median and MAD.
pub const MIN_DOMAIN: usize = 20;
/// A sample is anomalous above this levelled score.
pub const Z_ANOMALOUS: f64 = 2.0;
/// Anomalous samples this close (m) belong to one anomaly.
// shortcut: fixed for 50 m stations on 150 m lines; derive it from the survey's spacing when other grids arrive.
pub const LINK_M: f64 = 200.0;
/// Shuffles in the significance test.
pub const SHUFFLES: u32 = 999;
/// The strongest anomaly is a signal at or below this p.
pub const ALPHA: f64 = 0.05;
/// The shuffle seed.
pub const SEED: u64 = 38;

/// One soil sample. `au` must be positive.
pub struct Sample<'a> {
    /// East, m.
    pub x: f64,
    /// North, m.
    pub y: f64,
    /// Gold, ppb.
    pub au: f64,
    /// The rock domain it is levelled in.
    pub domain: &'a str,
}

/// Linked anomalous samples.
#[derive(Debug, Clone, PartialEq)]
pub struct Anomaly {
    /// Indices into the samples.
    pub members: Vec<usize>,
    /// Sum of the members' levelled scores.
    pub score: f64,
    /// The member with the highest levelled score.
    pub peak: usize,
    /// Share of shuffles whose strongest anomaly scores at least as high.
    pub p: f64,
}

/// What E38 finds in one soil table.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// Each sample's levelled score.
    pub z: Vec<f64>,
    /// Strongest first.
    pub anomalies: Vec<Anomaly>,
}

impl Report {
    /// Whether the strongest anomaly is a real signal.
    pub fn signal(&self) -> bool {
        self.anomalies.first().is_some_and(|a| a.p <= ALPHA)
    }
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// Median and 1.4826 × MAD of values.
fn centre_spread(v: &[f64]) -> (f64, f64) {
    let m = median(&mut v.to_vec());
    let mut dev: Vec<f64> = v.iter().map(|x| (x - m).abs()).collect();
    (m, 1.4826 * median(&mut dev))
}

/// The samples of each domain, in first-seen order.
fn domains(samples: &[Sample]) -> Vec<Vec<usize>> {
    let mut at: HashMap<&str, usize> = HashMap::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (k, s) in samples.iter().enumerate() {
        let d = *at.entry(s.domain).or_insert_with(|| {
            out.push(Vec::new());
            out.len() - 1
        });
        out[d].push(k);
    }
    out
}

/// Each sample's levelled score: ln au against its domain's median and MAD,
/// or the whole table's where the domain is small or flat.
pub fn levelled(samples: &[Sample]) -> Vec<f64> {
    let ln: Vec<f64> = samples.iter().map(|s| s.au.ln()).collect();
    let pooled = match centre_spread(&ln) {
        // Not in version 1's frozen rules (the 200 districts never reach it): over
        // half the values tied, as at a detection limit, gives MAD 0. Fall back
        // to the mean absolute deviation, scaled to the same normal spread.
        (m, 0.0) => {
            let mean_ad = ln.iter().map(|v| (v - m).abs()).sum::<f64>() / ln.len() as f64;
            (m, 1.2533 * mean_ad)
        }
        c => c,
    };
    let mut z = vec![f64::NAN; samples.len()];
    for d in domains(samples) {
        let own = centre_spread(&d.iter().map(|&k| ln[k]).collect::<Vec<_>>());
        let (m, s) = if d.len() >= MIN_DOMAIN && own.1 > 0.0 {
            own
        } else {
            pooled
        };
        for &k in &d {
            // Every value equal: nothing stands out.
            z[k] = if s > 0.0 { (ln[k] - m) / s } else { 0.0 };
        }
    }
    z
}

/// Anomalous samples grouped by single linkage within `link_m`, with scores.
fn anomalies(xy: &[(f64, f64)], z: &[f64], link_m: f64) -> Vec<(Vec<usize>, f64)> {
    let hot: Vec<usize> = (0..z.len()).filter(|&k| z[k] > Z_ANOMALOUS).collect();
    let mut root: Vec<usize> = (0..hot.len()).collect();
    fn find(root: &mut [usize], mut a: usize) -> usize {
        while root[a] != a {
            root[a] = root[root[a]];
            a = root[a];
        }
        a
    }
    for a in 0..hot.len() {
        for b in a + 1..hot.len() {
            let (p, q) = (xy[hot[a]], xy[hot[b]]);
            if (p.0 - q.0).hypot(p.1 - q.1) <= link_m {
                let (ra, rb) = (find(&mut root, a), find(&mut root, b));
                root[ra] = rb;
            }
        }
    }
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for (a, &k) in hot.iter().enumerate() {
        let r = find(&mut root, a);
        groups.entry(r).or_default().push(k);
    }
    groups
        .into_values()
        .map(|m| {
            // Summed in sorted order, so the same values give the same score after a shuffle.
            let mut v: Vec<f64> = m.iter().map(|&k| z[k]).collect();
            v.sort_by(f64::total_cmp);
            let score = v.iter().sum();
            (m, score)
        })
        .collect()
}

/// E38 on one soil table.
pub fn find(samples: &[Sample], link_m: f64, shuffles: u32, seed: u64) -> Report {
    let z = levelled(samples);
    let xy: Vec<(f64, f64)> = samples.iter().map(|s| (s.x, s.y)).collect();
    let groups = domains(samples);
    let mut rng = SplitMix64::new(seed);
    let mut zs = z.clone();
    let null: Vec<f64> = (0..shuffles)
        .map(|_| {
            for d in &groups {
                for i in (1..d.len()).rev() {
                    let j = (rng.next_u64() % (i as u64 + 1)) as usize;
                    zs.swap(d[i], d[j]);
                }
            }
            anomalies(&xy, &zs, link_m)
                .iter()
                .map(|a| a.1)
                .fold(0.0, f64::max)
        })
        .collect();
    let mut found: Vec<Anomaly> = anomalies(&xy, &z, link_m)
        .into_iter()
        .map(|(mut members, score)| {
            members.sort_unstable();
            let peak = *members
                .iter()
                .max_by(|&&a, &&b| z[a].total_cmp(&z[b]))
                .expect("an anomaly has a member");
            let beaten = null.iter().filter(|&&n| n >= score).count();
            Anomaly {
                members,
                score,
                peak,
                p: (1 + beaten) as f64 / (f64::from(shuffles) + 1.0),
            }
        })
        .collect();
    found.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.peak.cmp(&b.peak)));
    Report {
        z,
        anomalies: found,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stations every 50 m on lines 150 m apart, background lognormal 0.5
    /// around 2 ppb, the domain from `dom`, plus `extra` ppb.
    fn grid<'a>(
        nx: usize,
        ny: usize,
        seed: u64,
        dom: impl Fn(f64, f64) -> &'a str,
        extra: impl Fn(f64, f64) -> f64,
    ) -> Vec<Sample<'a>> {
        let mut r = SplitMix64::new(seed);
        let mut out = Vec::new();
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = (i as f64 * 50.0, j as f64 * 150.0);
                let au = 2.0 * (0.5 * r.next_normal()).exp() + extra(x, y);
                out.push(Sample {
                    x,
                    y,
                    au,
                    domain: dom(x, y),
                });
            }
        }
        out
    }

    #[test]
    fn each_rock_is_levelled_against_its_own_median() {
        // Alluvium carries a third of the gold; a small granite stock has 10 samples.
        let s = grid(
            30,
            10,
            1,
            |x, y| {
                if x < 500.0 {
                    "Alluvium"
                } else if x >= 1000.0 && y == 0.0 {
                    "Granite"
                } else {
                    "Metasediment"
                }
            },
            |_, _| 0.0,
        );
        let s: Vec<Sample> = s
            .into_iter()
            .map(|mut s| {
                if s.domain == "Alluvium" {
                    s.au /= 3.0;
                }
                s
            })
            .collect();
        let z = levelled(&s);
        let med = |d: &str| {
            let mut v: Vec<f64> = (0..s.len())
                .filter(|&k| s[k].domain == d)
                .map(|k| z[k])
                .collect();
            median(&mut v)
        };
        assert!(med("Alluvium").abs() < 1e-9 && med("Metasediment").abs() < 1e-9);
        // Too few granite samples for their own median: they use the whole table's.
        let all = centre_spread(&s.iter().map(|s| s.au.ln()).collect::<Vec<_>>());
        let g = (0..s.len()).find(|&k| s[k].domain == "Granite").unwrap();
        assert!((z[g] - (s[g].au.ln() - all.0) / all.1).abs() < 1e-12);
    }

    /// Over half the values at the detection limit: MAD is 0, but a hotspot
    /// must still stand out, and nothing may score infinite.
    #[test]
    fn a_flat_background_still_shows_its_hotspot() {
        let s = grid(30, 10, 5, |_, _| "Metasediment", |_, _| 0.0);
        let s: Vec<Sample> = s
            .into_iter()
            .map(|mut s| {
                s.au = if (s.x - 700.0).hypot(s.y - 600.0) < 160.0 {
                    400.0
                } else {
                    3.0
                };
                s
            })
            .collect();
        let r = find(&s, LINK_M, 99, SEED);
        assert!(
            r.z.iter().all(|z| z.is_finite()),
            "{:?}",
            r.z.iter().find(|z| !z.is_finite())
        );
        assert!(r.signal(), "{:?}", r.anomalies.first());
        // All equal: nothing stands out.
        let flat: Vec<Sample> = (0..40)
            .map(|k| Sample {
                x: f64::from(k) * 50.0,
                y: 0.0,
                au: 3.0,
                domain: "A",
            })
            .collect();
        let r = find(&flat, LINK_M, 99, SEED);
        assert!(r.z.iter().all(|&z| z == 0.0) && r.anomalies.is_empty());
    }

    #[test]
    fn anomalous_samples_link_within_the_distance_only() {
        let xy = [
            (0.0, 0.0),
            (50.0, 0.0),
            (50.0, 150.0),
            (600.0, 0.0),
            (900.0, 0.0),
        ];
        let z = [3.0, 2.5, 2.1, 4.0, 1.9];
        let mut a = anomalies(&xy, &z, LINK_M);
        a.sort_by_key(|g| g.0.len());
        let sets: Vec<Vec<usize>> = a
            .iter()
            .map(|g| {
                let mut m = g.0.clone();
                m.sort_unstable();
                m
            })
            .collect();
        assert_eq!(sets, vec![vec![3], vec![0, 1, 2]]);
        assert!((a[1].1 - 7.6).abs() < 1e-12);
    }

    #[test]
    fn a_planted_halo_is_a_signal_and_its_peak_sits_on_it() {
        // A halo along x = 1000 m, the whole grid deep.
        let s = grid(
            40,
            12,
            7,
            |_, _| "Metasediment",
            |x, _| 30.0 * (-((x - 1000.0) / 70.0).powi(2)).exp(),
        );
        let r = find(&s, LINK_M, 199, SEED);
        assert!(r.signal(), "{:?}", r.anomalies.first());
        let top = &r.anomalies[0];
        assert!(
            (s[top.peak].x - 1000.0).abs() <= 100.0,
            "peak at {}",
            s[top.peak].x
        );
        assert!(top.p <= 1.0 / 200.0 + 1e-12);
    }

    /// On pure background the test calls a signal about one time in twenty.
    #[test]
    fn background_alone_is_rarely_a_signal() {
        let alarms = (1..=40)
            .filter(|&seed| {
                find(
                    &grid(20, 10, seed, |_, _| "Metasediment", |_, _| 0.0),
                    LINK_M,
                    99,
                    seed,
                )
                .signal()
            })
            .count();
        // Expected 2 of 40; 7 or more has a chance near 0.3%.
        assert!(alarms <= 6, "{alarms} of 40");
    }

    #[test]
    fn shuffles_stay_inside_their_domain() {
        // Four high stations, 50 m apart, are their own domain: shuffled among
        // themselves they stay one anomaly with the same score, so p is 1.
        // Shuffled with the background they would scatter, and p would be small.
        let mut r = SplitMix64::new(3);
        let mut s: Vec<Sample> = (0..4)
            .map(|k| Sample {
                x: f64::from(k) * 50.0,
                y: 0.0,
                au: 40.0 + f64::from(k),
                domain: "Vein",
            })
            .collect();
        s.extend((0..80).map(|k| Sample {
            x: f64::from(k % 40) * 50.0,
            y: 600.0 + f64::from(k / 40) * 150.0,
            au: 2.0 * (0.5 * r.next_normal()).exp(),
            domain: "Metasediment",
        }));
        let rep = find(&s, LINK_M, 99, SEED);
        let vein = rep
            .anomalies
            .iter()
            .find(|a| a.members.contains(&0))
            .expect("the vein");
        assert_eq!(vein.members, vec![0, 1, 2, 3]);
        assert!((vein.p - 1.0).abs() < 1e-12, "p {}", vein.p);
    }
}
