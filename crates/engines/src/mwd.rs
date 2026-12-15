//! E34: which material is the bit in, from measurement while drilling.

use std::sync::OnceLock;

use crate::rig::{self, Hole, Material, Rig, Sample};
use mine_deck_platform::SplitMix64;

/// Engine name in reports and checks.
pub const ENGINE: &str = "E34 MWD lithology and refusal";

/// The 30 m rig of the fleet programme, which gets deep enough to learn from.
pub const SURVEY_RIG: Rig = Rig {
    torque_knm: 16.0,
    push_kn: 120.0,
    pull_kn: 200.0,
};

const CLASSES: [Material; 4] = [
    Material::Clay,
    Material::Saprolite,
    Material::Saprock,
    Material::Rock,
];
const TREES: usize = 15;
const DEPTH: usize = 8;
/// Rows drawn for each tree.
const BAG: usize = 3000;

type Row = ([f64; 6], usize);

fn features(s: &Sample) -> [f64; 6] {
    [
        s.rop_m_min,
        s.torque_knm,
        s.thrust_kn,
        s.rpm,
        s.vib_g,
        s.depth_m,
    ]
}

/// Every fifth second of each hole: neighbours say almost the same thing.
fn rows(holes: &[Hole]) -> Vec<Row> {
    holes
        .iter()
        .flat_map(|h| h.log.iter().zip(h.debrief()).step_by(5))
        .map(|(s, m)| {
            let class = CLASSES.iter().position(|c| c == m).unwrap_or(0);
            (features(s), class)
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Leaf(usize),
    /// Left when feature `f` is below `at`.
    Split {
        f: usize,
        at: f64,
        left: Box<Node>,
        right: Box<Node>,
    },
}

fn counts(rows: &[Row]) -> [f64; 4] {
    let mut n = [0.0; 4];
    for r in rows {
        n[r.1] += 1.0;
    }
    n
}

/// Gini impurity times the count, so two sides can be added.
fn gini(n: [f64; 4]) -> f64 {
    let total: f64 = n.iter().sum();
    if total == 0.0 {
        return 0.0;
    }
    total - n.iter().map(|k| k * k).sum::<f64>() / total
}

fn commonest(n: [f64; 4]) -> usize {
    (0..4).max_by(|&a, &b| n[a].total_cmp(&n[b])).unwrap_or(0)
}

/// CART with three random features and twelve random thresholds a node.
fn grow(rows: &mut [Row], depth: usize, rng: &mut SplitMix64) -> Node {
    let n = counts(rows);
    if depth == 0 || rows.len() < 5 || gini(n) == 0.0 {
        return Node::Leaf(commonest(n));
    }
    let mut best: Option<(f64, usize, f64)> = None;
    for _ in 0..3 {
        let f = (rng.next_u64() % 6) as usize;
        for _ in 0..12 {
            let at = rows[(rng.next_u64() % rows.len() as u64) as usize].0[f];
            let mut left = [0.0; 4];
            for r in rows.iter().filter(|r| r.0[f] < at) {
                left[r.1] += 1.0;
            }
            let right = [0, 1, 2, 3].map(|c| n[c] - left[c]);
            if left.iter().sum::<f64>() == 0.0 {
                continue;
            }
            let score = gini(left) + gini(right);
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, f, at));
            }
        }
    }
    let Some((_, f, at)) = best else {
        return Node::Leaf(commonest(n));
    };
    rows.sort_by(|a, b| a.0[f].total_cmp(&b.0[f]));
    let cut = rows.partition_point(|r| r.0[f] < at);
    let (l, r) = rows.split_at_mut(cut);
    Node::Split {
        f,
        at,
        left: Box::new(grow(l, depth - 1, rng)),
        right: Box::new(grow(r, depth - 1, rng)),
    }
}

/// A random forest (Breiman 2001) over the sensor channels and depth.
#[derive(Debug, Clone, PartialEq)]
pub struct Forest(Vec<Node>);

impl Forest {
    /// Learn from debriefed holes. `None` with nothing to learn from.
    pub fn train(holes: &[Hole], seed: u64) -> Option<Forest> {
        let data = rows(holes);
        if data.is_empty() {
            return None;
        }
        let mut rng = SplitMix64::new(seed);
        let trees = (0..TREES)
            .map(|_| {
                let mut bag: Vec<Row> = (0..BAG)
                    .map(|_| data[(rng.next_u64() % data.len() as u64) as usize])
                    .collect();
                grow(&mut bag, DEPTH, &mut rng)
            })
            .collect();
        Some(Forest(trees))
    }

    fn vote(&self, x: &[f64; 6]) -> usize {
        let mut votes = [0.0; 4];
        for mut node in &self.0 {
            loop {
                match node {
                    Node::Leaf(c) => {
                        votes[*c] += 1.0;
                        break;
                    }
                    Node::Split { f, at, left, right } => {
                        node = if x[*f] < *at { left } else { right };
                    }
                }
            }
        }
        commonest(votes)
    }

    /// The material the forest reads at this sample.
    pub fn classify(&self, s: &Sample) -> Material {
        CLASSES[self.vote(&features(s))]
    }
}

/// How the forest does on holes it never saw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score {
    /// Share of samples named right.
    pub accuracy: f64,
    /// What always naming the commonest material would score.
    pub commonest: f64,
    /// Share named right of each material: clay, saprolite, saprock, rock.
    pub recall: [f64; 4],
}

/// The forest the deck uses: trained on simulated holes 0–59 of the survey
/// rig, debriefed. Grown once.
pub fn trained() -> Option<&'static Forest> {
    static FOREST: OnceLock<Option<Forest>> = OnceLock::new();
    FOREST
        .get_or_init(|| {
            let holes: Vec<Hole> = (0..60)
                .map(|s| rig::simulate(s, SURVEY_RIG, 25.0))
                .collect();
            Forest::train(&holes, 1)
        })
        .as_ref()
}

/// Trained on holes 0–59, scored on 30 other holes (split by whole hole, so
/// no neighbouring sample leaks across). Computed once.
pub fn held_out() -> Score {
    static SCORE: OnceLock<Score> = OnceLock::new();
    *SCORE.get_or_init(|| {
        let drill = |seeds: std::ops::Range<u64>| -> Vec<Hole> {
            seeds.map(|s| rig::simulate(s, SURVEY_RIG, 25.0)).collect()
        };
        let test = rows(&drill(10_000..10_030));
        let mut hit = [0.0; 4];
        if let Some(forest) = trained() {
            for (x, c) in &test {
                if forest.vote(x) == *c {
                    hit[*c] += 1.0;
                }
            }
        }
        let n = counts(&test);
        let total = test.len().max(1) as f64;
        Score {
            accuracy: hit.iter().sum::<f64>() / total,
            commonest: n[commonest(n)] / total,
            recall: [0, 1, 2, 3].map(|c| hit[c] / n[c].max(1.0)),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_material_on_holes_it_never_saw() {
        let s = held_out();
        assert!(s.accuracy >= 0.85, "{s:?}");
        assert!(s.accuracy > s.commonest, "{s:?}");
        assert!(s.recall.iter().all(|r| *r > 0.0), "{s:?}");
    }

    #[test]
    fn the_same_seed_grows_the_same_forest() {
        let holes: Vec<Hole> = (0..4).map(|s| rig::simulate(s, SURVEY_RIG, 25.0)).collect();
        assert_eq!(Forest::train(&holes, 3), Forest::train(&holes, 3));
        assert_ne!(Forest::train(&holes, 3), Forest::train(&holes, 4));
        assert!(Forest::train(&[], 3).is_none());
    }
}
