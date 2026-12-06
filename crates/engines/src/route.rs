//! E17 gold route selection, back-tested on the four Pahang gold operations.
//!
//! Hard screens first (no cyanide on site, heap leach needs oxide, carbon
//! loses gold to preg-robbing ore, recovery below 60%), then a score on net
//! revenue per tonne less an annualised capital charge, with an optional
//! weight for routes that keep cyanide off site (Pahang's social licence;
//! PMC sets it).
//!
//! The recovery models are screening grade. The preg-robbing response
//! follows the cited study (recovery falls from over 85% to under 40% as the
//! preg-robbing index reaches 1.3–1.6). Unit costs are scenario inputs.
//!
//! The back-test: given ore profiles read from each mine's public
//! description, the selector must choose the route that mine actually built.
//! The profiles are our reading of those descriptions, not measured values.

use crate::gold_plant::GRAMS_PER_TROY_OZ;

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E17 gold route selection";

/// What the selector knows about the ore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OreProfile {
    /// Name.
    pub name: &'static str,
    /// Share of the feed that is oxide (0–1).
    pub oxide: f64,
    /// Share of the gold locked in sulphides (0–1).
    pub sulphide_hosted: f64,
    /// Preg-robbing index.
    pub pri: f64,
    /// Gravity-recoverable gold share (0–1).
    pub grg: f64,
    /// Head grade, g/t.
    pub grade: f64,
    /// The owner or licence allows no cyanide on site.
    pub no_cyanide: bool,
}

/// The processing routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RouteKey {
    /// Heap leach.
    Heap,
    /// Grind and carbon-in-leach.
    Cil,
    /// Gravity, intensive leach and CIL.
    Gcil,
    /// Gravity, intensive leach and resin-in-leach.
    Ril,
    /// Flotation to a saleable concentrate.
    Flot,
    /// Flotation, oxidation and CIL.
    FlotOx,
}

/// A route and its scenario costs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    /// Key.
    pub key: RouteKey,
    /// Full name.
    pub name: &'static str,
    /// Short name.
    pub short: &'static str,
    /// Uses cyanide on site.
    pub cyanide: bool,
    /// Capital, US$ per t/yr of capacity (scenario input).
    pub capex_per_tpa: f64,
    /// Operating cost, US$/t (scenario input).
    pub opex: f64,
    /// Share of the recovered gold that is paid for.
    pub payability: f64,
}

/// The six routes. Unit costs are scenario inputs: replace them with PMC's
/// or a study's numbers.
pub const ROUTES: [Route; 6] = [
    Route {
        key: RouteKey::Heap,
        name: "Heap leach (crush, stack, cyanide, ADR)",
        short: "Heap leach",
        cyanide: true,
        capex_per_tpa: 45.0,
        opex: 9.0,
        payability: 0.999,
    },
    Route {
        key: RouteKey::Cil,
        name: "Grind + carbon-in-leach",
        short: "CIL",
        cyanide: true,
        capex_per_tpa: 110.0,
        opex: 17.0,
        payability: 0.999,
    },
    Route {
        key: RouteKey::Gcil,
        name: "Gravity + intensive leach + CIL",
        short: "Gravity + CIL",
        cyanide: true,
        capex_per_tpa: 125.0,
        opex: 18.0,
        payability: 0.999,
    },
    Route {
        key: RouteKey::Ril,
        name: "Gravity + intensive leach + resin-in-leach",
        short: "Gravity + RIL",
        cyanide: true,
        capex_per_tpa: 140.0,
        opex: 21.0,
        payability: 0.999,
    },
    Route {
        key: RouteKey::Flot,
        name: "Flotation to a saleable concentrate",
        short: "Flotation conc.",
        cyanide: false,
        capex_per_tpa: 85.0,
        opex: 14.0,
        payability: 0.9,
    },
    Route {
        key: RouteKey::FlotOx,
        name: "Flotation + oxidation (POX/BIOX) + CIL",
        short: "Flot. + oxidation",
        cyanide: true,
        capex_per_tpa: 260.0,
        opex: 34.0,
        payability: 0.999,
    },
];

/// Screening recovery of a route on an ore.
pub fn recovery(key: RouteKey, o: &OreProfile) -> f64 {
    let free = 1.0 - o.sulphide_hosted;
    let pri_loss = ((o.pri - 0.3) * 0.46).clamp(0.0, 0.55);
    let r = match key {
        RouteKey::Heap => 0.72 * (o.oxide + 0.3 * (1.0 - o.oxide)) * free,
        RouteKey::Cil => (0.93 * free + 0.25 * o.sulphide_hosted) * (1.0 - pri_loss),
        RouteKey::Gcil => {
            o.grg * 0.97
                + (1.0 - o.grg) * (0.93 * free + 0.25 * o.sulphide_hosted) * (1.0 - pri_loss)
        }
        RouteKey::Ril => {
            o.grg * 0.97
                + (1.0 - o.grg) * (0.91 * free + 0.25 * o.sulphide_hosted) * (1.0 - 0.15 * pri_loss)
        }
        RouteKey::Flot => 0.93 * o.sulphide_hosted + 0.5 * free * (1.0 - 0.6 * o.oxide),
        RouteKey::FlotOx => (0.92 * o.sulphide_hosted + 0.6 * free) * (1.0 - 0.3 * pri_loss),
    };
    r.max(0.0)
}

/// The selector's verdict on one route.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// The route.
    pub route: Route,
    /// Screening recovery (0–1).
    pub recovery: f64,
    /// Why it was screened out, if it was.
    pub excluded: Option<String>,
    /// The reasoning, in order.
    pub reasons: Vec<String>,
    /// Score (higher is better).
    pub score: f64,
    /// Net revenue less operating cost, US$/t.
    pub net_per_tonne: f64,
}

/// A diagnostic (sequential) leach: where the head gold sits, as shares
/// that sum to 1. Each stage leaches what the one before could not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Diagnostic {
    /// Leached by direct cyanidation: free and exposed gold.
    pub direct: f64,
    /// Recovered only with carbon present (CIL minus direct): preg-robbed.
    pub preg_robbed: f64,
    /// Released by a hydrochloric acid leach: in carbonates.
    pub carbonate: f64,
    /// Released by a nitric acid leach: in sulphides.
    pub sulphide: f64,
    /// Left in the residue: locked in silicates.
    pub locked: f64,
}

impl Diagnostic {
    /// The same deportment scaled to sum to 1.
    pub fn normalised(&self) -> Diagnostic {
        let t = (self.direct + self.preg_robbed + self.carbonate + self.sulphide + self.locked)
            .max(1e-12);
        Diagnostic {
            direct: self.direct / t,
            preg_robbed: self.preg_robbed / t,
            carbonate: self.carbonate / t,
            sulphide: self.sulphide / t,
            locked: self.locked / t,
        }
    }

    /// The most a route can recover on this deportment: what its leach can
    /// reach once the stages it has (carbon, oxidation) have released it.
    pub fn ceiling(&self, key: RouteKey) -> f64 {
        let d = self.normalised();
        match key {
            RouteKey::Heap => d.direct,
            RouteKey::Cil | RouteKey::Gcil | RouteKey::Ril => d.direct + d.preg_robbed,
            RouteKey::Flot | RouteKey::FlotOx => 1.0 - d.locked,
        }
    }

    /// The ore profile with the gold deportment measured: sulphide- and
    /// carbonate-hosted gold is what cyanide alone cannot reach.
    pub fn apply(&self, o: &OreProfile) -> OreProfile {
        let d = self.normalised();
        OreProfile {
            sulphide_hosted: d.sulphide + d.carbonate,
            ..*o
        }
    }
}

/// Rank every route for an ore at a gold price (US$/oz). Excluded routes sort last.
pub fn select(o: &OreProfile, price: f64, social_bonus: f64) -> Vec<Verdict> {
    select_measured(o, None, price, social_bonus)
}

/// [`select`] with a diagnostic leach: the profile takes the measured
/// deportment and no route's recovery may exceed its measured ceiling.
pub fn select_measured(
    o: &OreProfile,
    diag: Option<&Diagnostic>,
    price: f64,
    social_bonus: f64,
) -> Vec<Verdict> {
    let measured = diag.map(|d| d.apply(o));
    let o = measured.as_ref().unwrap_or(o);
    let mut out: Vec<Verdict> = ROUTES
        .iter()
        .map(|route| {
            let mut reasons = Vec::new();
            let mut excluded: Option<String> = None;
            let model = recovery(route.key, o);
            let rec = match diag {
                Some(d) => model.min(d.ceiling(route.key)),
                None => model,
            };
            if rec < model {
                reasons.push(format!(
                    "Capped at the diagnostic leach ceiling {:.0}% (model {:.0}%)",
                    rec * 100.0,
                    model * 100.0
                ));
            }
            let mut exclude = |why: String| {
                if excluded.is_none() {
                    excluded = Some(why);
                }
            };
            if route.cyanide && o.no_cyanide {
                exclude("No cyanide allowed on site".into());
            }
            if route.key == RouteKey::Heap && o.oxide < 0.6 {
                exclude("Heap leach needs mostly oxide ore".into());
            }
            if matches!(route.key, RouteKey::Cil | RouteKey::Gcil) && o.pri >= 1.0 {
                exclude(format!(
                    "PRI {:.2}: carbon loses gold to preg-robbing",
                    o.pri
                ));
            }
            if rec < 0.6 {
                exclude(format!("Recovery only {:.0}%", rec * 100.0));
            }
            match route.key {
                RouteKey::Heap if o.grade > 2.5 => {
                    reasons.push("Grade is high enough to justify milling".into())
                }
                RouteKey::Gcil if o.grg < 0.3 => {
                    reasons.push("GRG under 30%: gravity adds little".into())
                }
                RouteKey::Ril => reasons.push(if o.pri >= 0.8 {
                    "Resin resists preg-robbing (Penjom since 1999)".into()
                } else {
                    "Resin not needed at this PRI".into()
                }),
                RouteKey::Flot => {
                    reasons.push(if o.sulphide_hosted > 0.6 {
                        "Gold is mostly in sulphides: flotation captures it".into()
                    } else {
                        "Free gold floats poorly".into()
                    });
                    if !o.no_cyanide {
                        reasons.push(
                            "Gives up refining margin; concentrate payability applies".into(),
                        );
                    }
                }
                RouteKey::FlotOx => reasons.push(
                    "Oxidation plant rarely pays under 1 Mt/yr (inference; costs are placeholders)"
                        .into(),
                ),
                _ => {}
            }
            let net = o.grade * rec * route.payability * price / GRAMS_PER_TROY_OZ - route.opex;
            let bonus = if route.cyanide { 0.0 } else { social_bonus };
            reasons.insert(
                0,
                format!("Recovery {:.0}%, net US${net:.0}/t", rec * 100.0),
            );
            if bonus > 0.0 {
                reasons.push(format!(
                    "No cyanide on site: social-licence weight +{:.0}% (PMC sets this)",
                    bonus * 100.0
                ));
            }
            Verdict {
                route: *route,
                recovery: rec,
                excluded,
                reasons,
                score: net * (1.0 + bonus) - route.capex_per_tpa * 0.12,
                net_per_tonne: net,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        a.excluded
            .is_some()
            .cmp(&b.excluded.is_some())
            .then(b.score.total_cmp(&a.score))
    });
    out
}

/// A Pahang gold operation: the profile we read from its public description,
/// and the route it built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Case {
    /// Ore profile (our reading, not measured values).
    pub profile: OreProfile,
    /// Routes that count as a match.
    pub actual: &'static [RouteKey],
    /// What the public record says.
    pub described: &'static str,
}

/// The four Pahang gold operations.
pub const PAHANG_CASES: [Case; 4] = [
    Case {
        profile: OreProfile {
            name: "Selinsing",
            oxide: 0.1,
            sulphide_hosted: 0.85,
            pri: 0.2,
            grg: 0.1,
            grade: 1.5,
            no_cyanide: true,
        },
        actual: &[RouteKey::Flot],
        described: "Sulphide flotation to a saleable concentrate; no cyanide on site",
    },
    Case {
        profile: OreProfile {
            name: "Penjom",
            oxide: 0.2,
            sulphide_hosted: 0.35,
            pri: 1.4,
            grg: 0.5,
            grade: 2.5,
            no_cyanide: false,
        },
        actual: &[RouteKey::Ril],
        described:
            "Carbonaceous, strongly preg-robbing; gravity + intensive leach + RIL since 1999",
    },
    Case {
        profile: OreProfile {
            name: "Raub (Bukit Koman)",
            oxide: 0.5,
            sulphide_hosted: 0.15,
            pri: 0.1,
            grg: 0.2,
            grade: 1.2,
            no_cyanide: false,
        },
        actual: &[RouteKey::Cil, RouteKey::Gcil],
        described: "Conventional CIL plant from 2007",
    },
    Case {
        profile: OreProfile {
            name: "Bukit Ibam",
            oxide: 0.6,
            sulphide_hosted: 0.15,
            pri: 0.1,
            grg: 0.15,
            grade: 1.6,
            no_cyanide: false,
        },
        actual: &[RouteKey::Cil, RouteKey::Gcil],
        described: "Pilot CIL complete; full-scale CIL approved",
    },
];

/// The back-test: for each case, the top route and whether it matches.
pub fn back_test(price: f64, social_bonus: f64) -> Vec<(Case, Verdict, bool)> {
    PAHANG_CASES
        .iter()
        .map(|c| {
            let top = select(&c.profile, price, social_bonus).remove(0);
            let hit = c.actual.contains(&top.route.key);
            (*c, top, hit)
        })
        .collect()
}

/// How much each profile input may be off, for the robustness test: oxide,
/// sulphide share and GRG ± 0.15 absolute, PRI ± 30%, grade ± 25%, and
/// operating and capital costs ± 30%. Uniform, independent.
pub const PROFILE_SPREAD: &str =
    "oxide, sulphide share and GRG ±15 points; PRI ±30%; grade ±25%; costs ±30%";

/// Share of plausible profiles around a case for which the selector still
/// picks a route the mine actually built.
pub fn robustness(c: &Case, price: f64, social_bonus: f64, draws: u32, seed: u64) -> f64 {
    let mut rng = mine_deck_platform::SplitMix64::new(seed);
    let mut hits = 0u32;
    for _ in 0..draws {
        let mut u = |w: f64| (2.0 * rng.next_f64() - 1.0) * w;
        let p = c.profile;
        let o = OreProfile {
            oxide: (p.oxide + u(0.15)).clamp(0.0, 1.0),
            sulphide_hosted: (p.sulphide_hosted + u(0.15)).clamp(0.0, 1.0),
            pri: (p.pri * (1.0 + u(0.3))).max(0.0),
            grg: (p.grg + u(0.15)).clamp(0.0, 1.0),
            grade: (p.grade * (1.0 + u(0.25))).max(0.05),
            ..p
        };
        let cost = 1.0 + u(0.3);
        let top = select_with_costs(&o, price, social_bonus, cost, cost).remove(0);
        if c.actual.contains(&top.route.key) {
            hits += 1;
        }
    }
    f64::from(hits) / f64::from(draws.max(1))
}

/// [`select`] with operating and capital costs scaled.
pub fn select_with_costs(
    o: &OreProfile,
    price: f64,
    social_bonus: f64,
    opex_x: f64,
    capex_x: f64,
) -> Vec<Verdict> {
    let mut v = select(o, price, social_bonus);
    for x in v.iter_mut() {
        let bonus = if x.route.cyanide { 0.0 } else { social_bonus };
        let net = x.net_per_tonne + x.route.opex * (1.0 - opex_x);
        x.net_per_tonne = net;
        x.score = net * (1.0 + bonus) - x.route.capex_per_tpa * capex_x * 0.12;
    }
    v.sort_by(|a, b| {
        a.excluded
            .is_some()
            .cmp(&b.excluded.is_some())
            .then(b.score.total_cmp(&a.score))
    });
    v
}

/// One input's tipping point.
#[derive(Debug, Clone, PartialEq)]
pub struct Tipping {
    /// Input name.
    pub input: &'static str,
    /// Its current value.
    pub now: f64,
    /// The nearest value (within the input's range) at which the top route
    /// changes, if any.
    pub at: Option<f64>,
    /// The route chosen beyond it.
    pub becomes: Option<&'static str>,
}

/// For each input, the nearest value at which the recommended route changes,
/// scanning the input across its range with the others held.
pub fn tipping_points(o: &OreProfile, price: f64, social_bonus: f64) -> Vec<Tipping> {
    let base = select(o, price, social_bonus)[0].route.key;
    type Set = fn(&mut OreProfile, f64);
    let inputs: [(&'static str, f64, f64, f64, Set); 5] = [
        ("Oxide share", o.oxide, 0.0, 1.0, |p, v| p.oxide = v),
        ("Gold in sulphides", o.sulphide_hosted, 0.0, 1.0, |p, v| {
            p.sulphide_hosted = v
        }),
        ("Preg-robbing index", o.pri, 0.0, 2.0, |p, v| p.pri = v),
        ("Gravity-recoverable gold", o.grg, 0.0, 0.8, |p, v| {
            p.grg = v
        }),
        ("Head grade, g/t", o.grade, 0.3, 8.0, |p, v| p.grade = v),
    ];
    inputs
        .iter()
        .map(|&(name, now, lo, hi, set)| {
            let mut best: Option<(f64, &'static str)> = None;
            for i in 0..=400 {
                let v = lo + (hi - lo) * i as f64 / 400.0;
                let mut p = *o;
                set(&mut p, v);
                let top = select(&p, price, social_bonus).remove(0);
                if top.route.key != base
                    && best.is_none_or(|(b, _)| (v - now).abs() < (b - now).abs())
                {
                    best = Some((v, top.route.short));
                }
            }
            Tipping {
                input: name,
                now,
                at: best.map(|b| b.0),
                becomes: best.map(|b| b.1),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diagnostic_leach_caps_recovery_and_can_change_the_pick() {
        let o = PAHANG_CASES[2].profile; // Raub: free-milling, CIL
                                         // Free-milling deportment: nothing changes much.
        let free = Diagnostic {
            direct: 0.9,
            preg_robbed: 0.03,
            carbonate: 0.02,
            sulphide: 0.03,
            locked: 0.02,
        };
        let v = select_measured(&o, Some(&free), 3600.0, 0.15);
        assert!(v
            .iter()
            .all(|r| r.recovery <= free.ceiling(r.route.key) + 1e-12));
        assert!(matches!(v[0].route.key, RouteKey::Cil | RouteKey::Gcil));
        // The same ore measured as refractory: half the gold in sulphides.
        let refr = Diagnostic {
            direct: 0.35,
            preg_robbed: 0.05,
            carbonate: 0.05,
            sulphide: 0.5,
            locked: 0.05,
        };
        let w = select_measured(&o, Some(&refr), 3600.0, 0.15);
        assert!(
            !matches!(
                w[0].route.key,
                RouteKey::Cil | RouteKey::Gcil | RouteKey::Heap
            ),
            "{:?}",
            w[0].route.key
        );
    }

    #[test]
    fn picks_the_real_route_at_all_four_pahang_mines() {
        for (c, top, hit) in back_test(3600.0, 0.15) {
            assert!(hit, "{} picked {}", c.profile.name, top.route.short);
        }
    }

    #[test]
    fn picks_hold_for_most_plausible_profiles() {
        for c in &PAHANG_CASES {
            let r = robustness(c, 3600.0, 0.15, 400, 7);
            assert!(r > 0.6, "{}: {r}", c.profile.name);
        }
    }

    #[test]
    fn unit_cost_scaling_is_neutral() {
        let o = PAHANG_CASES[2].profile;
        let a = select(&o, 3600.0, 0.15);
        let b = select_with_costs(&o, 3600.0, 0.15, 1.0, 1.0);
        assert_eq!(a[0].route.key, b[0].route.key);
        assert!((a[0].score - b[0].score).abs() < 1e-9);
    }

    #[test]
    fn penjom_tips_away_from_resin_when_preg_robbing_falls() {
        let t = tipping_points(&PAHANG_CASES[1].profile, 3600.0, 0.15);
        let pri = t.iter().find(|t| t.input == "Preg-robbing index").unwrap();
        assert!(pri.at.is_some_and(|v| v < 1.4), "{pri:?}");
    }

    #[test]
    fn excluded_routes_sort_last() {
        let v = select(&PAHANG_CASES[0].profile, 3600.0, 0.15);
        let first_excluded = v.iter().position(|x| x.excluded.is_some()).unwrap();
        assert!(v[first_excluded..].iter().all(|x| x.excluded.is_some()));
    }
}
