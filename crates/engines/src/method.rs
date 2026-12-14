//! E13 mining and processing method screens and ranking.
//!
//! Hard screens run first, as data rows with sources. AHP (Saaty) turns
//! pairwise judgements into weights, accepted when the consistency ratio is
//! under 0.10. TOPSIS (Hwang and Yoon 1981) ranks the survivors inside every
//! Monte Carlo run.
//!
//! What it does not do: compare open pit with underground (no underground
//! costs), or know PMC's weights. The rare-earth method figures are
//! assumptions.

use mine_deck_platform::SplitMix64;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E13 method ranking";

/// Saaty's (1980) random consistency index for 1 to 10 criteria.
const RANDOM_INDEX: [f64; 10] = [0.0, 0.0, 0.58, 0.90, 1.12, 1.24, 1.32, 1.41, 1.45, 1.49];

/// The largest consistency ratio the weights are accepted at (exclusive).
pub const MAX_CR: f64 = 0.10;

/// Weights from one pairwise comparison matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct Ahp {
    /// Weights, summing to 1.
    pub weights: Vec<f64>,
    /// Principal eigenvalue.
    pub lambda_max: f64,
    /// Consistency ratio.
    pub cr: f64,
}

impl Ahp {
    /// Whether the judgements are consistent enough to use.
    pub fn accepted(&self) -> bool {
        self.cr < MAX_CR
    }
}

/// The principal eigenvector of a pairwise comparison matrix, by power
/// iteration. `None` unless the matrix is square (1 to 10), positive and
/// reciprocal.
pub fn ahp(a: &[Vec<f64>]) -> Option<Ahp> {
    let n = a.len();
    if !(1..=RANDOM_INDEX.len()).contains(&n) || a.iter().any(|r| r.len() != n) {
        return None;
    }
    let reciprocal =
        (0..n).all(|i| (0..n).all(|j| a[i][j] > 0.0 && (a[i][j] * a[j][i] - 1.0).abs() < 1e-3));
    if !reciprocal {
        return None;
    }
    let mut w = vec![1.0 / n as f64; n];
    let mut lambda_max = n as f64;
    for _ in 0..200 {
        let next: Vec<f64> = a
            .iter()
            .map(|row| row.iter().zip(&w).map(|(x, y)| x * y).sum())
            .collect();
        // The weights sum to 1, so the sum of A·w is the eigenvalue.
        lambda_max = next.iter().sum();
        w = next.iter().map(|x| x / lambda_max).collect();
    }
    let cr = if n < 3 {
        0.0
    } else {
        (lambda_max - n as f64) / (n as f64 - 1.0) / RANDOM_INDEX[n - 1]
    };
    Some(Ahp {
        weights: w,
        lambda_max,
        cr: cr.max(0.0),
    })
}

/// A full reciprocal matrix from its upper triangle, row by row.
pub fn pairwise(n: usize, upper: &[f64]) -> Vec<Vec<f64>> {
    let mut a = vec![vec![1.0; n]; n];
    let mut k = upper.iter();
    for i in 0..n {
        for j in i + 1..n {
            let v = k.next().copied().unwrap_or(1.0);
            a[i][j] = v;
            a[j][i] = 1.0 / v;
        }
    }
    a
}

/// TOPSIS relative closeness of each option (a row of `x`): 1 is the ideal.
/// `benefit[j]` is true where more of criterion `j` is better.
pub fn topsis(x: &[Vec<f64>], weights: &[f64], benefit: &[bool]) -> Vec<f64> {
    let norm: Vec<f64> = (0..weights.len())
        .map(|j| x.iter().map(|r| r[j] * r[j]).sum::<f64>().sqrt())
        .collect();
    let v: Vec<Vec<f64>> = x
        .iter()
        .map(|r| {
            (0..weights.len())
                .map(|j| {
                    if norm[j] > 0.0 {
                        weights[j] * r[j] / norm[j]
                    } else {
                        0.0
                    }
                })
                .collect()
        })
        .collect();
    let extreme = |j: usize, max: bool| {
        let col = v.iter().map(|r| r[j]);
        if max {
            col.fold(f64::NEG_INFINITY, f64::max)
        } else {
            col.fold(f64::INFINITY, f64::min)
        }
    };
    let best: Vec<f64> = (0..weights.len()).map(|j| extreme(j, benefit[j])).collect();
    let worst: Vec<f64> = (0..weights.len())
        .map(|j| extreme(j, !benefit[j]))
        .collect();
    let dist = |r: &[f64], to: &[f64]| {
        r.iter()
            .zip(to)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    v.iter()
        .map(|r| {
            let (to_best, to_worst) = (dist(r, &best), dist(r, &worst));
            // One option, or all alike: each is both ideal and worst.
            if to_best + to_worst > 0.0 {
                to_worst / (to_best + to_worst)
            } else {
                1.0
            }
        })
        .collect()
}

/// The index of the highest closeness.
fn winner(c: &[f64]) -> usize {
    (1..c.len()).fold(0, |best, i| if c[i] > c[best] { i } else { best })
}

/// The share of Monte Carlo runs in which each option ranks first, drawing
/// every score uniformly between its low and high.
pub fn p_first(
    options: &[Vec<(f64, f64)>],
    weights: &[f64],
    benefit: &[bool],
    runs: u32,
    seed: u64,
) -> Vec<f64> {
    let mut wins = vec![0.0; options.len()];
    if options.is_empty() {
        return wins;
    }
    let mut rng = SplitMix64::new(seed);
    for _ in 0..runs {
        let x: Vec<Vec<f64>> = options
            .iter()
            .map(|o| {
                o.iter()
                    .map(|(lo, hi)| lo + (hi - lo) * rng.next_f64())
                    .collect()
            })
            .collect();
        wins[winner(&topsis(&x, weights, benefit))] += 1.0;
    }
    wins.iter().map(|w| w / f64::from(runs.max(1))).collect()
}

/// Who ranks first (at the middle scores) when each criterion in turn counts
/// twice as much: how far the choice rests on the weights.
pub fn if_doubled(options: &[Vec<(f64, f64)>], weights: &[f64], benefit: &[bool]) -> Vec<usize> {
    let mid: Vec<Vec<f64>> = options
        .iter()
        .map(|o| o.iter().map(|(lo, hi)| (lo + hi) / 2.0).collect())
        .collect();
    (0..weights.len())
        .map(|j| {
            let mut w = weights.to_vec();
            w[j] *= 2.0;
            let sum: f64 = w.iter().sum();
            w.iter_mut().for_each(|x| *x /= sum);
            winner(&topsis(&mid, &w, benefit))
        })
        .collect()
}

/// What is known about a rare-earth site. `None` means nobody has checked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Site {
    /// The ground is in a permanent forest reserve.
    pub forest_reserve: Option<bool>,
    /// A confining low-permeability floor under the ore is proven.
    pub false_floor: Option<bool>,
    /// The slopes are shown to stay stable when saturated.
    pub stable_slopes: Option<bool>,
    /// The clay is shown to lie above the groundwater level.
    pub above_groundwater: Option<bool>,
}

/// One hard screen.
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    /// The method it rules on; `None` rules on every method.
    pub method: Option<&'static str>,
    /// Whether the site fails it.
    pub fails: fn(&Site) -> bool,
    /// Why the method is out.
    pub why: &'static str,
    /// Where the rule comes from.
    pub source: &'static str,
}

/// The rare-earth screens.
pub const REE_SCREENS: [Screen; 4] = [
    Screen {
        method: None,
        fails: |s| s.forest_reserve == Some(true),
        why: "the ground is in a permanent forest reserve, where rare-earth mining is not allowed",
        source: "Natural Resources Minister in the Dewan Rakyat, The Star, 25 November 2026",
    },
    Screen {
        method: Some("isl"),
        fails: |s| s.false_floor != Some(true),
        why: "no confining floor is proven, so the leach solution could reach groundwater",
        source: "Reviews of ion-adsorption clay leaching (Frontiers in Earth Science 2023; Springer GGGR 2023)",
    },
    Screen {
        method: Some("isl"),
        fails: |s| s.stable_slopes != Some(true),
        why: "the slopes are not shown to be stable when saturated",
        source: "Reviews naming landslides as a chief hazard of in-situ leaching (Journal of Rare Earths)",
    },
    Screen {
        method: Some("isl"),
        fails: |s| s.above_groundwater != Some(true),
        why: "the clay is not shown to lie above the groundwater, and JMG allows in-situ leaching only above it",
        source: "JMG on the Hulu Perak pilot, Free Malaysia Today, 14 October 2023",
    },
];

/// The screens a method fails at a site.
pub fn failed(method: &str, site: &Site) -> Vec<&'static Screen> {
    REE_SCREENS
        .iter()
        .filter(|s| s.method.is_none_or(|m| m == method) && (s.fails)(site))
        .collect()
}

/// The criteria every method is scored on, in order.
pub const CRITERIA: [&str; 4] = [
    "Money per tonne",
    "Capital",
    "Recovery",
    "Environmental harm",
];

/// A method and its scores, low and high, in [`CRITERIA`] order.
#[derive(Debug, Clone, PartialEq)]
pub struct Method {
    /// Key.
    pub key: &'static str,
    /// Name.
    pub name: &'static str,
    /// Scores.
    pub scores: Vec<(f64, f64)>,
}

/// For rare earths, money is operating cost, so less is better.
pub const REE_BENEFIT: [bool; 4] = [false, false, true, false];

/// For gold, money is margin after operating cost, so more is better.
pub const GOLD_BENEFIT: [bool; 4] = [true, false, true, false];

/// The three ionic-clay methods: operating US$/t, capital US$ per t/yr,
/// recovery of the leachable rare earths, and harm on a 1 to 9 scale. The
/// heap and tank operating costs centre on cited all-in costs a tonne of
/// clay (heap US$12.40, Makuutu Stage 1 DFS 2023; tank US$28.9, Aclara Penco
/// updated PEA 2026), with the old ranges' relative spread. Every other
/// figure, and in-situ leaching's cost (no public study), is assumed, to be
/// replaced by PMC's testwork and quotes.
pub fn ree_methods() -> Vec<Method> {
    let m = |key, name, scores: [(f64, f64); 4]| Method {
        key,
        name,
        scores: scores.to_vec(),
    };
    vec![
        m(
            "isl",
            "In-situ leaching",
            [(3.0, 7.0), (5.0, 15.0), (0.5, 0.8), (5.0, 9.0)],
        ),
        m(
            "heap",
            "Heap leaching",
            [(9.14, 15.66), (15.0, 30.0), (0.65, 0.85), (4.0, 6.0)],
        ),
        m(
            "tank",
            "Tank leaching",
            [(20.4, 37.4), (40.0, 80.0), (0.8, 0.92), (3.0, 5.0)],
        ),
    ]
}

/// The gold routes E17 leaves in, scored: margin ±30% of operating cost,
/// capital ±30%, recovery ±5 points, and harm high where cyanide is on site.
pub fn gold_methods(ranked: &[crate::route::Verdict]) -> Vec<Method> {
    ranked
        .iter()
        .filter(|v| v.excluded.is_none())
        .map(|v| {
            let spread = 0.3 * v.route.opex;
            let capex = v.route.capex_per_tpa;
            Method {
                key: v.route.short,
                name: v.route.name,
                scores: vec![
                    (v.net_per_tonne - spread, v.net_per_tonne + spread),
                    (0.7 * capex, 1.3 * capex),
                    ((v.recovery - 0.05).max(0.0), (v.recovery + 0.05).min(1.0)),
                    if v.route.cyanide {
                        (6.0, 8.0)
                    } else {
                        (3.0, 5.0)
                    },
                ],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn judgements_that_go_round_in_a_circle_are_rejected() {
        let a = ahp(&pairwise(3, &[9.0, 1.0 / 9.0, 9.0])).unwrap();
        assert!(!a.accepted(), "{a:?}");
    }

    #[test]
    fn consistent_judgements_give_their_own_ratios() {
        let a = ahp(&pairwise(3, &[2.0, 4.0, 2.0])).unwrap();
        assert!(a.accepted() && a.cr < 1e-9);
        assert!((a.weights[0] - 4.0 / 7.0).abs() < 1e-9, "{a:?}");
    }

    #[test]
    fn a_matrix_that_is_not_reciprocal_is_refused() {
        assert!(ahp(&[vec![1.0, 2.0], vec![2.0, 1.0]]).is_none());
        assert!(ahp(&[vec![1.0, 0.0], vec![0.0, 1.0]]).is_none());
        assert!(ahp(&[]).is_none());
    }

    #[test]
    fn in_situ_leaching_needs_every_proof() {
        let proven = Site {
            forest_reserve: Some(false),
            false_floor: Some(true),
            stable_slopes: Some(true),
            above_groundwater: Some(true),
        };
        assert!(failed("isl", &proven).is_empty());
        for site in [
            Site {
                false_floor: None,
                ..proven
            },
            Site {
                false_floor: Some(false),
                ..proven
            },
            Site {
                stable_slopes: None,
                ..proven
            },
            // JMG: in-situ leaching only on clay above the groundwater.
            Site {
                above_groundwater: None,
                ..proven
            },
            Site {
                above_groundwater: Some(false),
                ..proven
            },
        ] {
            assert_eq!(failed("isl", &site).len(), 1, "{site:?}");
            assert!(failed("heap", &site).is_empty());
        }
    }

    #[test]
    fn heap_and_tank_costs_centre_on_their_cited_figures() {
        let mid = |key| {
            let m = ree_methods().into_iter().find(|m| m.key == key).unwrap();
            (m.scores[0].0 + m.scores[0].1) / 2.0
        };
        assert!((mid("heap") - 12.40).abs() < 0.05, "Makuutu DFS 2023");
        assert!((mid("tank") - 28.9).abs() < 0.05, "Aclara Penco PEA 2026");
    }

    #[test]
    fn a_forest_reserve_rules_out_every_method() {
        let site = Site {
            forest_reserve: Some(true),
            ..Site::default()
        };
        assert!(ree_methods()
            .iter()
            .all(|m| !failed(m.key, &site).is_empty()));
        // Not yet checked is not the same as inside one.
        assert!(failed("heap", &Site::default()).is_empty());
    }

    #[test]
    fn an_option_better_on_everything_always_ranks_first() {
        let options = vec![vec![(1.0, 2.0), (9.0, 10.0)], vec![(5.0, 6.0), (1.0, 2.0)]];
        let p = p_first(&options, &[0.5, 0.5], &[true, false], 200, 1);
        assert_eq!(p, vec![0.0, 1.0]);
    }

    #[test]
    fn overlapping_options_share_the_wins_and_repeat_by_seed() {
        let options = vec![vec![(1.0, 3.0)], vec![(1.0, 3.0)]];
        let p = p_first(&options, &[1.0], &[true], 1000, 7);
        assert!((p[0] + p[1] - 1.0).abs() < 1e-12 && (p[0] - 0.5).abs() < 0.1);
        assert_eq!(p, p_first(&options, &[1.0], &[true], 1000, 7));
        assert!(p_first(&[], &[1.0], &[true], 10, 1).is_empty());
    }

    #[test]
    fn doubling_a_weight_can_change_the_winner() {
        // One option is cheap, the other recovers more.
        let options = vec![
            vec![(1.0, 1.0), (50.0, 50.0)],
            vec![(2.0, 2.0), (90.0, 90.0)],
        ];
        assert_eq!(
            if_doubled(&options, &[0.5, 0.5], &[false, true]),
            vec![0, 1]
        );
    }

    #[test]
    fn a_lone_option_is_its_own_ideal() {
        assert_eq!(
            topsis(&[vec![3.0, 4.0]], &[0.5, 0.5], &[true, false]),
            vec![1.0]
        );
    }

    #[test]
    fn a_route_e17_screens_out_is_never_ranked() {
        let ore = crate::route::PAHANG_CASES[0].profile;
        let ore = crate::route::OreProfile {
            no_cyanide: true,
            ..ore
        };
        let ranked = crate::route::select(&ore, 3600.0, 0.15);
        let out = ranked.iter().filter(|v| v.excluded.is_some()).count();
        assert!(out > 0);
        assert_eq!(gold_methods(&ranked).len(), ranked.len() - out);
    }
}
