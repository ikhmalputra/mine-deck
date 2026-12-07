//! Proof E: SX batteries against published batteries and plants.
//!
//! E-1 predicts CETEM's 10-stage P507 extraction battery (Hydroprocess 2016)
//! from Turgeon et al. (2023)'s P507 equilibrium constants: one D scale is
//! fitted to the measured Nd extraction, then La and Pr are predicted.
//! E-2 sizes each circuit of Turgeon's 9-product plant as a multiple of the
//! Fenske minimum and compares it with the paper's stages, then does the same
//! for Aclara's two product slates.
//!
//! Every input and pass mark is read from the frozen pre-registration, whose
//! hash is pinned here. What it does not do: the stage-to-stage pH drift in
//! the CETEM battery, and any pH, loading or reflux detail in the designer.

use serde_json::Value;

use crate::cascade::{self, Battery};
use crate::ree::{self, ELEMENTS};

/// The frozen pre-registration.
pub const PREREGISTRATION: &str = include_str!("../fixtures/sx/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "a420e27a1fd0f3ce";

fn pre() -> Value {
    serde_json::from_str(PREREGISTRATION).expect("pre-registration is valid JSON")
}

fn idx(el: &str) -> usize {
    ELEMENTS
        .iter()
        .position(|e| *e == el)
        .unwrap_or_else(|| panic!("unknown element {el}"))
}

/// The frozen P507 equilibrium constants, in [`ELEMENTS`] order.
pub fn p507_k() -> [f64; 15] {
    let p = pre();
    std::array::from_fn(|i| {
        p["p507_k"][ELEMENTS[i]]
            .as_f64()
            .expect("K for every element")
    })
}

/// Whether `got` is within a factor `f` of `expected`.
pub fn within(got: f64, expected: f64, f: f64) -> bool {
    got > 0.0 && expected > 0.0 && (got / expected).ln().abs() <= f.ln() + 1e-12
}

/// Share of each element extracted by a battery with no scrub section.
fn extracted(stages: usize, o_f: f64, d: [f64; 15]) -> [f64; 15] {
    let p = cascade::solve(&Battery {
        extract: stages,
        scrub: 0,
        o_f,
        s_f: 0.0,
        feed: [1.0; 15],
        d,
    });
    std::array::from_fn(|i| 1.0 - p.raffinate[i])
}

/// One predicted element of E-1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Predicted {
    /// Element symbol.
    pub element: &'static str,
    /// Measured extraction, %.
    pub measured: f64,
    /// Predicted extraction, %.
    pub predicted: f64,
    /// Within the frozen factor.
    pub passes: bool,
}

/// E-1's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Bench {
    /// The fitted D scale (D = scale × K).
    pub scale: f64,
    /// The fitted element's extraction at that scale, %.
    pub fitted: f64,
    /// La and Pr.
    pub predicted: Vec<Predicted>,
}

/// E-1: fit the D scale to Nd, predict La and Pr.
pub fn bench() -> Bench {
    let p = pre();
    let e = &p["e1"];
    let stages = e["stages"].as_u64().expect("stages") as usize;
    let o_f = e["organic_over_feed"].as_f64().expect("O/F");
    let factor = e["factor"].as_f64().expect("factor");
    let k = p507_k();
    let measured = |el: &str| e["measured_extraction_pct"][el].as_f64().expect("measured");
    let at = |s: f64| extracted(stages, o_f, std::array::from_fn(|i| s * k[i]));
    let nd = idx("Nd");
    let target = measured("Nd") / 100.0;
    let (mut lo, mut hi) = ((1e-3 / k[nd]).ln(), (1e3 / k[nd]).ln());
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if at(mid.exp())[nd] < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let scale = (0.5 * (lo + hi)).exp();
    let x = at(scale);
    let predicted = ["La", "Pr"]
        .iter()
        .map(|&el| {
            let m = measured(el);
            let got = 100.0 * x[idx(el)];
            Predicted {
                element: ELEMENTS[idx(el)],
                measured: m,
                predicted: got,
                passes: within(got, m, factor),
            }
        })
        .collect();
    Bench {
        scale,
        fitted: 100.0 * x[nd],
        predicted,
    }
}

/// Stages the shortcut designer gives: ceil(multiple × Fenske minimum).
pub fn designed(beta: f64, purity: f64, multiple: f64) -> usize {
    (multiple * ree::fenske(beta, purity, purity)).ceil() as usize
}

/// One circuit of E-2.
#[derive(Debug, Clone, PartialEq)]
pub struct Circuit {
    /// Circuit name, e.g. "SX-9".
    pub name: String,
    /// Products, e.g. "La-Ce/Pr-Nd".
    pub split: String,
    /// Key pair β, K_heavy ÷ K_light.
    pub beta: f64,
    /// The paper's extraction + scrub stages.
    pub published: usize,
    /// The paper's strip stages.
    pub strip: usize,
    /// The designer's stages.
    pub designed: usize,
    /// Within the frozen factor.
    pub passes: bool,
}

/// E-2's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Plant {
    /// Each circuit.
    pub circuits: Vec<Circuit>,
    /// Sum of the paper's extraction + scrub stages.
    pub published: usize,
    /// Sum of the designer's stages.
    pub designed: usize,
    /// Every circuit and the sum within the factor.
    pub passes: bool,
}

/// E-2: size every Turgeon circuit.
pub fn plant() -> Plant {
    let p = pre();
    let e = &p["e2"];
    let purity = e["purity"].as_f64().expect("purity");
    let multiple = e["multiple"].as_f64().expect("multiple");
    let factor = e["factor"].as_f64().expect("factor");
    let k = p507_k();
    let n = |c: &Value, f: &str| c[f].as_u64().expect("stage count") as usize;
    let s = |c: &Value, f: &str| c[f].as_str().expect("text").to_string();
    let circuits: Vec<Circuit> = e["circuits"]
        .as_array()
        .expect("circuits")
        .iter()
        .map(|c| {
            let beta = k[idx(&s(c, "heavy"))] / k[idx(&s(c, "light"))];
            let published = n(c, "extract") + n(c, "scrub");
            let d = designed(beta, purity, multiple);
            Circuit {
                name: s(c, "name"),
                split: s(c, "split"),
                beta,
                published,
                strip: n(c, "strip"),
                designed: d,
                passes: within(d as f64, published as f64, factor),
            }
        })
        .collect();
    let published = circuits.iter().map(|c| c.published).sum();
    let designed = circuits.iter().map(|c| c.designed).sum();
    let passes =
        circuits.iter().all(|c| c.passes) && within(designed as f64, published as f64, factor);
    Plant {
        circuits,
        published,
        designed,
        passes,
    }
}

/// One Aclara slate.
#[derive(Debug, Clone, PartialEq)]
pub struct Slate {
    /// Products sold.
    pub name: String,
    /// Published mixer-settlers.
    pub published: usize,
    /// Designed stages plus Turgeon's strip stages over the slate's circuits.
    pub designed: usize,
    /// Within the frozen factor.
    pub passes: bool,
}

/// E-2's Aclara check, from the circuits [`plant`] sized.
pub fn aclara(plant: &Plant) -> Vec<Slate> {
    let p = pre();
    let e = &p["e2_aclara"];
    let factor = e["factor"].as_f64().expect("factor");
    e["slates"]
        .as_array()
        .expect("slates")
        .iter()
        .map(|sl| {
            let designed = sl["circuits"]
                .as_array()
                .expect("circuits")
                .iter()
                .map(|name| {
                    let c = plant
                        .circuits
                        .iter()
                        .find(|c| Some(c.name.as_str()) == name.as_str())
                        .expect("slate names a sized circuit");
                    c.designed + c.strip
                })
                .sum();
            let published = sl["published"].as_u64().expect("published") as usize;
            Slate {
                name: sl["name"].as_str().expect("name").to_string(),
                published,
                designed,
                passes: within(designed as f64, published as f64, factor),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preregistration_is_the_frozen_one() {
        assert_eq!(
            crate::replay::preregistration_hash(PREREGISTRATION),
            FROZEN_HASH
        );
    }

    #[test]
    fn beta_is_the_k_ratio() {
        let k = p507_k();
        assert!((k[idx("Pr")] / k[idx("Ce")] - 4.28 / 2.86).abs() < 1e-12);
        assert_eq!(k[idx("Y")], 12.4);
    }

    #[test]
    fn within_a_factor() {
        assert!(within(15.0, 10.0, 1.5));
        assert!(within(10.0, 15.0, 1.5));
        assert!(!within(15.1, 10.0, 1.5));
        assert!(!within(6.6, 10.0, 1.5));
        assert!(!within(0.0, 10.0, 1.5));
    }

    #[test]
    fn the_fit_hits_nd_and_keeps_the_k_order() {
        let b = bench();
        assert!((b.fitted - 30.3).abs() < 1e-6);
        let la = b.predicted[0].predicted;
        let pr = b.predicted[1].predicted;
        assert!(la > 0.0 && la < pr && pr < b.fitted);
    }

    #[test]
    fn one_stage_extracts_e_over_one_plus_e() {
        let x = extracted(1, 2.0, [0.5; 15]);
        assert!((x[0] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn designed_is_twice_fenske_rounded_up() {
        // β 1.5 at 99.5%/99.5%: Fenske ln(199²)/ln 1.5 = 26.10 → 52.2 → 53.
        assert_eq!(designed(1.5, 0.995, 2.0), 53);
        assert_eq!(designed(1.5, 0.995, 1.0), 27);
    }

    #[test]
    fn the_plant_reads_every_circuit() {
        let p = plant();
        assert_eq!(p.circuits.len(), 10);
        assert_eq!(p.published, 197 + 209);
        assert_eq!(p.circuits.iter().map(|c| c.strip).sum::<usize>(), 130);
        let sx9 = &p.circuits[8];
        assert_eq!(sx9.name, "SX-9");
        assert!((sx9.beta - 4.28 / 2.86).abs() < 1e-12);
        assert_eq!(sx9.designed, designed(4.28 / 2.86, 0.995, 2.0));
        assert_eq!(
            p.passes,
            p.circuits.iter().all(|c| c.passes)
                && within(p.designed as f64, p.published as f64, 1.5)
        );
    }

    #[test]
    fn a_slate_adds_strip_stages() {
        let p = plant();
        let s = aclara(&p);
        assert_eq!(s.len(), 2);
        let sum = |names: &[&str]| -> usize {
            names
                .iter()
                .map(|n| {
                    let c = p.circuits.iter().find(|c| c.name == *n).unwrap();
                    c.designed + c.strip
                })
                .sum()
        };
        assert_eq!(
            s[0].designed,
            sum(&["SX-1", "SX-9", "SX-2", "SX-5", "SX-6"])
        );
        assert_eq!(s[1].published, 478);
        assert!(s[1].designed > s[0].designed);
    }

    #[test]
    fn the_ladder_uses_the_frozen_k_ratios() {
        use crate::cascade::{ADJACENT_BETA, LADDER};
        let k = p507_k();
        for pos in 2..15 {
            if pos == 3 {
                continue; // Nd/Pr keeps its measured 1.47
            }
            let want = k[LADDER[pos]] / k[LADDER[pos - 1]];
            assert!(
                (ADJACENT_BETA[pos].0 - want).abs() < 1e-12,
                "ladder position {pos}"
            );
            assert!(ADJACENT_BETA[pos].1);
        }
        for sp in ree::SPLITS.iter().filter(|s| s.source.contains("Turgeon")) {
            let want = k[idx(sp.heavy)] / k[idx(sp.light)];
            assert!((sp.beta - want).abs() < 1e-12, "{}", sp.pair);
        }
        assert_eq!(ree::SPLITS.iter().filter(|s| !s.sourced).count(), 0);
    }

    /// The result seen at the first run after the freeze, pinned.
    #[test]
    fn the_first_result_is_pinned() {
        let b = bench();
        let r = |v: f64| (v * 10.0).round() / 10.0;
        assert_eq!(
            b.predicted
                .iter()
                .map(|p| (p.element, r(p.predicted), p.passes))
                .collect::<Vec<_>>(),
            vec![("La", 11.1, false), ("Pr", 24.3, true)]
        );
        let p = plant();
        assert_eq!(
            p.circuits.iter().map(|c| c.designed).collect::<Vec<_>>(),
            vec![18, 31, 33, 60, 13, 21, 53, 11, 53, 56]
        );
        let failed: Vec<&str> = p
            .circuits
            .iter()
            .filter(|c| !c.passes)
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(failed, vec!["SX-5"]);
        assert_eq!((p.designed, p.passes), (349, false));
        let a = aclara(&p);
        assert_eq!(
            a.iter().map(|s| (s.designed, s.passes)).collect::<Vec<_>>(),
            vec![(214, false), (419, true)]
        );
    }
}
