//! E18 ion-adsorption clay front end and E19 solvent-extraction (SX) design.
//!
//! E18 is an element-by-element mass balance of ammonium-sulfate desorption,
//! aluminium removal and mixed rare-earth carbonate (MREC) precipitation. The
//! default REE loss at aluminium removal is the published 23.27% at pH 5.4
//! (Minerals 12(5):554, 2022). Every tonne of TREO in the feed leaves in the
//! MREC or in a named loss.
//!
//! E19 sizes a binary split three ways: Fenske minimum stages at total
//! reflux, Kremser countercurrent extraction, and McCabe–Thiele stepping by
//! analogy with distillation (constant β, constant flows, feed as aqueous).
//! It is screening grade: it ranks splits and sizes stage counts; it is not a
//! detailed SX design, which needs distribution data for the actual organic.

/// Engine name for the front end.
pub const ENGINE_FRONT: &str = "E18 REE front end";
/// Engine name for SX design.
pub const ENGINE_SX: &str = "E19 SX design";

/// The rare earths, in order.
pub const ELEMENTS: [&str; 15] = [
    "La", "Ce", "Pr", "Nd", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Y",
];

/// An illustrative ion-adsorption distribution, % of TREO. A scenario input:
/// no public Pahang distribution exists.
pub const DEFAULT_DIST: [f64; 15] = [
    25.0, 8.0, 6.0, 22.0, 4.0, 0.8, 4.5, 0.7, 4.0, 0.8, 2.3, 0.3, 1.9, 0.3, 19.4,
];

/// Published REE loss at aluminium removal: 23.27% at pH 5.4 (Minerals 12(5):554).
pub const AL_REMOVAL_REE_LOSS: f64 = 0.2327;
/// Same study: aluminium removed at pH 5.4.
pub const AL_REMOVAL_AL: f64 = 0.9103;
/// Same study: iron removed at pH 5.4.
pub const AL_REMOVAL_FE: f64 = 0.9253;

/// Thorium in ppm that gives 1 Bq/g of Th-232 activity (specific activity
/// 4.06 kBq/g), the IAEA exemption level that makes a product regulated.
pub const TH_PPM_PER_BQ_G: f64 = 1e6 / 4060.0;

/// Front-end inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrontEnd {
    /// Ore treated per year, t.
    pub tonnes: f64,
    /// Total rare-earth oxide in the clay, ppm.
    pub treo_ppm: f64,
    /// Share of the TREO on exchange sites (0–1).
    pub leachable: f64,
    /// Share of the exchangeable REE the desorption leach recovers (0–1).
    pub leach_eff: f64,
    /// REE lost with the aluminium precipitate (0–1).
    pub impurity_loss: f64,
    /// Precipitation efficiency (0–1).
    pub precip_eff: f64,
    /// TREO in the MREC by mass (0–1).
    pub mrec_purity: f64,
    /// Distribution, % of TREO, in [`ELEMENTS`] order.
    pub dist: [f64; 15],
    /// Thorium in the clay, ppm.
    pub th_ppm: f64,
    /// Share of the thorium that reports to the MREC (0–1).
    pub th_to_mrec: f64,
}

impl Default for FrontEnd {
    fn default() -> Self {
        FrontEnd {
            tonnes: 1_500_000.0,
            treo_ppm: 900.0,
            leachable: 0.5,
            leach_eff: 0.9,
            impurity_loss: AL_REMOVAL_REE_LOSS,
            precip_eff: 0.98,
            mrec_purity: 0.92,
            dist: DEFAULT_DIST,
            th_ppm: 25.0,
            th_to_mrec: 0.005,
        }
    }
}

/// One element through the front end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementFlow {
    /// Symbol.
    pub el: &'static str,
    /// Share of TREO (0–1).
    pub share: f64,
    /// Oxide in the feed, t/yr.
    pub feed: f64,
    /// Oxide in the MREC, t/yr.
    pub mrec: f64,
}

/// The front-end balance.
#[derive(Debug, Clone, PartialEq)]
pub struct FrontEndResult {
    /// TREO in the feed, t/yr.
    pub feed_treo: f64,
    /// TREO in the pregnant leach solution, t/yr.
    pub leached: f64,
    /// TREO after aluminium removal, t/yr.
    pub after_impurity: f64,
    /// TREO in the MREC, t/yr.
    pub mrec_treo: f64,
    /// MREC mass, t/yr.
    pub mrec_mass: f64,
    /// Overall recovery (0–1).
    pub overall: f64,
    /// By element.
    pub by_element: Vec<ElementFlow>,
    /// Thorium in the MREC, t/yr.
    pub th_mrec: f64,
    /// Thorium in the MREC, ppm.
    pub th_ppm_mrec: f64,
    /// Th-232 activity of the MREC, Bq/g.
    pub th_bq_g: f64,
    /// Each loss, t/yr TREO.
    pub losses: Vec<(&'static str, f64)>,
}

impl FrontEndResult {
    /// TREO in minus TREO out (MREC plus losses), t/yr. Zero to rounding.
    pub fn closure(&self) -> f64 {
        self.feed_treo - self.mrec_treo - self.losses.iter().map(|l| l.1).sum::<f64>()
    }
}

/// Run the front end.
pub fn front_end(p: &FrontEnd) -> FrontEndResult {
    let sum: f64 = p.dist.iter().sum::<f64>().max(1e-12);
    let feed_treo = p.tonnes * p.treo_ppm / 1e6;
    let leached = feed_treo * p.leachable * p.leach_eff;
    let after_impurity = leached * (1.0 - p.impurity_loss);
    let mrec_treo = after_impurity * p.precip_eff;
    let mrec_mass = mrec_treo / p.mrec_purity.max(1e-9);
    let by_element = ELEMENTS
        .iter()
        .zip(p.dist)
        .map(|(el, d)| ElementFlow {
            el,
            share: d / sum,
            feed: feed_treo * d / sum,
            mrec: mrec_treo * d / sum,
        })
        .collect();
    let th_mrec = p.tonnes * p.th_ppm / 1e6 * p.th_to_mrec;
    let th_ppm_mrec = if mrec_mass > 0.0 {
        th_mrec / mrec_mass * 1e6
    } else {
        0.0
    };
    let losses = vec![
        (
            "Not leachable (stays in the clay)",
            feed_treo * (1.0 - p.leachable),
        ),
        (
            "Exchangeable REE left unleached",
            feed_treo * p.leachable * (1.0 - p.leach_eff),
        ),
        ("Lost with the Al precipitate", leached * p.impurity_loss),
        (
            "Lost at MREC precipitation",
            after_impurity * (1.0 - p.precip_eff),
        ),
    ];
    FrontEndResult {
        feed_treo,
        leached,
        after_impurity,
        mrec_treo,
        mrec_mass,
        overall: if feed_treo > 0.0 {
            mrec_treo / feed_treo
        } else {
            0.0
        },
        by_element,
        th_mrec,
        th_ppm_mrec,
        th_bq_g: th_ppm_mrec / TH_PPM_PER_BQ_G,
        losses,
    }
}

/// The share of the clay's thorium that may report to the MREC before the
/// MREC reaches 1 Bq/g, holding everything else.
pub fn th_share_at_limit(p: &FrontEnd) -> Option<f64> {
    let r = front_end(&FrontEnd {
        th_to_mrec: 1.0,
        ..*p
    });
    if r.th_ppm_mrec <= 0.0 {
        return None;
    }
    Some(TH_PPM_PER_BQ_G / r.th_ppm_mrec)
}

/// One auger or drill interval of clay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClayInterval {
    /// Top, m below surface.
    pub from: f64,
    /// Bottom, m.
    pub to: f64,
    /// Each element as oxide, ppm, in [`ELEMENTS`] order.
    pub reo_ppm: [f64; 15],
    /// Share of the TREO that ammonium-sulfate desorption leaches (0–1).
    pub leachable: f64,
    /// Thorium, ppm.
    pub th_ppm: f64,
}

impl ClayInterval {
    /// Total rare-earth oxide, ppm.
    pub fn treo(&self) -> f64 {
        self.reo_ppm.iter().sum()
    }
}

/// An in-situ clay resource above a TREO cut-off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clay {
    /// Holes with at least one interval above cut-off.
    pub holes: usize,
    /// Tonnes of clay.
    pub tonnes: f64,
    /// Mean TREO, ppm (length-weighted).
    pub treo_ppm: f64,
    /// Mean leachable share (TREO-weighted).
    pub leachable: f64,
    /// Distribution, % of TREO.
    pub dist: [f64; 15],
    /// Mean thorium, ppm.
    pub th_ppm: f64,
    /// Mean mineralised thickness per hole, m.
    pub thickness: f64,
}

/// The intervals of a hole that lie in runs above a TREO cut-off at least
/// `min_m` thick. A run is intervals in hole order, each at or above the
/// cut-off, each starting where the last one ended.
pub fn runs(hole: &[ClayInterval], cutoff_ppm: f64, min_m: f64) -> Vec<ClayInterval> {
    let mut out = Vec::new();
    let mut run: Vec<ClayInterval> = Vec::new();
    let mut close = |run: &mut Vec<ClayInterval>| {
        let len: f64 = run.iter().map(|i| (i.to - i.from).max(0.0)).sum();
        if len >= min_m {
            out.append(run);
        }
        run.clear();
    };
    for iv in hole {
        let joins = run.last().is_some_and(|l| (iv.from - l.to).abs() < 1e-6);
        if !joins {
            close(&mut run);
        }
        if iv.treo() >= cutoff_ppm {
            run.push(*iv);
        } else {
            close(&mut run);
        }
    }
    close(&mut run);
    out
}

/// Summarise holes (each a list of intervals) in runs above a TREO cut-off
/// at least `min_m` thick. Each hole stands for `area` m² of ground (its
/// share of the auger grid).
pub fn clay(
    holes: &[&[ClayInterval]],
    cutoff_ppm: f64,
    min_m: f64,
    area: f64,
    density: f64,
) -> Clay {
    let (mut len, mut treo_l, mut leach_t, mut th_l) = (0.0, 0.0, 0.0, 0.0);
    let mut el = [0.0; 15];
    let mut used = 0;
    for h in holes {
        let mut any = false;
        for iv in &runs(h, cutoff_ppm, min_m) {
            let l = (iv.to - iv.from).max(0.0);
            let t = iv.treo();
            len += l;
            treo_l += t * l;
            leach_t += iv.leachable * t * l;
            th_l += iv.th_ppm * l;
            for (e, v) in el.iter_mut().zip(iv.reo_ppm) {
                *e += v * l;
            }
            any = true;
        }
        used += usize::from(any);
    }
    let total: f64 = el.iter().sum();
    let mut dist = [0.0; 15];
    if total > 0.0 {
        for k in 0..15 {
            dist[k] = el[k] / total * 100.0;
        }
    }
    Clay {
        holes: used,
        tonnes: len * area * density,
        treo_ppm: if len > 0.0 { treo_l / len } else { 0.0 },
        leachable: if treo_l > 0.0 { leach_t / treo_l } else { 0.0 },
        dist,
        th_ppm: if len > 0.0 { th_l / len } else { 0.0 },
        thickness: if used > 0 { len / used as f64 } else { 0.0 },
    }
}

/// Realisations of the resource by resampling holes with replacement (the
/// bootstrap): the spread says how much the answer depends on which holes
/// happened to be drilled.
pub fn clay_realisations(
    holes: &[&[ClayInterval]],
    cutoff_ppm: f64,
    min_m: f64,
    area: f64,
    density: f64,
    n: u32,
    seed: u64,
) -> Vec<Clay> {
    let mut rng = mine_deck_platform::SplitMix64::new(seed);
    let k = holes.len();
    (0..n)
        .map(|_| {
            let pick: Vec<&[ClayInterval]> = (0..k)
                .map(|_| holes[((rng.next_f64() * k as f64) as usize).min(k.saturating_sub(1))])
                .collect();
            clay(&pick, cutoff_ppm, min_m, area, density)
        })
        .collect()
}

/// Fenske minimum stages at total reflux for a binary split, given the purity
/// of the more-extracted element in the extract and of the other in the
/// raffinate.
pub fn fenske(beta: f64, purity_extract: f64, purity_raffinate: f64) -> f64 {
    let xd = purity_extract;
    let xb = 1.0 - purity_raffinate;
    ((xd / (1.0 - xd)) * ((1.0 - xb) / xb)).ln() / beta.ln()
}

/// Kremser: share of an element left in the raffinate after `n` countercurrent
/// stages at extraction factor `e`.
pub fn kremser_unextracted(e: f64, n: f64) -> f64 {
    if (e - 1.0).abs() < 1e-9 {
        return 1.0 / (n + 1.0);
    }
    (e - 1.0) / (e.powf(n + 1.0) - 1.0)
}

/// Inverse Kremser: stages needed to leave `unextracted` in the raffinate.
pub fn kremser_stages(e: f64, unextracted: f64) -> f64 {
    if (e - 1.0).abs() < 1e-9 {
        return 1.0 / unextracted - 1.0;
    }
    ((e - 1.0) / unextracted + 1.0).ln() / e.ln() - 1.0
}

/// A McCabe–Thiele design.
#[derive(Debug, Clone, PartialEq)]
pub struct McCabe {
    /// Separation factor.
    pub beta: f64,
    /// Heavy-element fraction in the extract product.
    pub xd: f64,
    /// Heavy-element fraction in the raffinate product.
    pub xb: f64,
    /// Heavy-element fraction in the feed.
    pub zf: f64,
    /// Minimum reflux ratio.
    pub rmin: f64,
    /// Reflux ratio used.
    pub r: f64,
    /// Staircase vertices (x, y).
    pub steps: Vec<(f64, f64)>,
    /// Theoretical stages.
    pub stages: usize,
    /// Feed stage, counted from the extract end.
    pub feed_stage: usize,
    /// Scrub stages.
    pub scrub: usize,
    /// Extraction stages.
    pub extract: usize,
    /// Whether the staircase reached the raffinate purity.
    pub ok: bool,
}

impl McCabe {
    /// Equilibrium y for x.
    pub fn equilibrium(&self, x: f64) -> f64 {
        self.beta * x / (1.0 + (self.beta - 1.0) * x)
    }
}

/// McCabe–Thiele stepping for a binary REE split. `x` is the heavy (more
/// extracted) element's fraction in the aqueous, `y` in the organic;
/// equilibrium y = βx / (1 + (β−1)x). The reflux is `reflux_multiple` × Rmin.
pub fn mccabe_thiele(beta: f64, xd: f64, xb: f64, zf: f64, reflux_multiple: f64) -> McCabe {
    let eq = |x: f64| beta * x / (1.0 + (beta - 1.0) * x);
    let inv = |y: f64| y / (beta - (beta - 1.0) * y);
    let y_star = eq(zf);
    let rmin = (xd - y_star) / (y_star - zf);
    let r = (rmin * reflux_multiple).max(1e-6);
    let top = |x: f64| r / (r + 1.0) * x + xd / (r + 1.0);
    let yq = top(zf);
    let slope = (yq - xb) / (zf - xb);
    let bottom = |x: f64| xb + slope * (x - xb);
    let mut steps = vec![(xd, xd)];
    let (mut x, mut y) = (xd, xd);
    let mut n = 0;
    let mut feed_stage = 0;
    while x > xb && n < 400 {
        let xn = inv(y);
        steps.push((xn, y));
        n += 1;
        if feed_stage == 0 && xn <= zf {
            feed_stage = n;
        }
        x = xn;
        if xn <= xb {
            break;
        }
        y = if xn > zf { top(xn) } else { bottom(xn) };
        steps.push((xn, y));
    }
    McCabe {
        beta,
        xd,
        xb,
        zf,
        rmin,
        r,
        steps,
        stages: n,
        feed_stage,
        scrub: feed_stage.saturating_sub(1),
        extract: if feed_stage > 0 {
            n - feed_stage + 1
        } else {
            0
        },
        ok: x <= xb,
    }
}

/// A binary split and where its separation factor comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    /// Pair label.
    pub pair: &'static str,
    /// More-extracted element.
    pub heavy: &'static str,
    /// Less-extracted element.
    pub light: &'static str,
    /// Separation factor.
    pub beta: f64,
    /// Source.
    pub source: &'static str,
    /// Whether the value is from a publication (else a scenario input).
    pub sourced: bool,
}

/// Separation factors the research found (P507/PC88A unless noted).
pub const SPLITS: [Split; 6] = [
    Split {
        pair: "Nd / Pr",
        heavy: "Nd",
        light: "Pr",
        beta: 1.47,
        source: "P507, Hydrometallurgy 2019 (β 1.4–1.6 reported)",
        sourced: true,
    },
    Split {
        pair: "Ce / La",
        heavy: "Ce",
        light: "La",
        beta: 3.0,
        source: "PC88A, US 10227676 (one patent)",
        sourced: true,
    },
    Split {
        pair: "Pr / Ce",
        heavy: "Pr",
        light: "Ce",
        beta: 4.28 / 2.86,
        source: "P507 K ratio, Turgeon et al. 2023, Minerals 13:714, Table 1",
        sourced: true,
    },
    Split {
        pair: "Sm / Nd",
        heavy: "Sm",
        light: "Nd",
        beta: 18.1 / 5.33,
        source: "P507 K ratio, Turgeon et al. 2023, Minerals 13:714, Table 1",
        sourced: true,
    },
    Split {
        pair: "Dy / Tb",
        heavy: "Dy",
        light: "Tb",
        beta: 3.24 / 1.15,
        source: "P507 K ratio, Turgeon et al. 2023, Minerals 13:714, Table 1",
        sourced: true,
    },
    Split {
        pair: "Ho / Y",
        heavy: "Ho",
        light: "Y",
        beta: 2.2,
        source: "Naphthenic acid + EDTA, OSTI 4054805 (old work)",
        sourced: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenske_34_07() {
        assert!((fenske(1.5, 0.999, 0.999) - 34.07).abs() < 0.005);
    }

    #[test]
    fn kremser_and_inverse() {
        assert!((kremser_unextracted(2.0, 3.0) - 1.0 / 15.0).abs() < 1e-12);
        assert!((kremser_stages(2.0, 1.0 / 15.0) - 3.0).abs() < 1e-9);
        assert!((kremser_unextracted(1.0, 4.0) - 0.2).abs() < 1e-12);
    }

    #[test]
    fn mccabe_at_total_reflux_steps_fenske() {
        let nmin = fenske(1.5, 0.99, 0.99);
        let mt = mccabe_thiele(1.5, 0.99, 0.01, 0.5, 1e6);
        assert_eq!(mt.stages, nmin.ceil() as usize);
        assert!(mt.ok);
    }

    #[test]
    fn more_reflux_never_needs_more_stages() {
        let a = mccabe_thiele(1.47, 0.995, 0.01, 0.786, 1.3).stages;
        let b = mccabe_thiele(1.47, 0.995, 0.01, 0.786, 2.5).stages;
        assert!(b <= a);
    }

    #[test]
    fn front_end_closes() {
        let f = front_end(&FrontEnd::default());
        assert!(f.closure().abs() < 1e-9);
        let by: f64 = f.by_element.iter().map(|e| e.mrec).sum();
        assert!((by - f.mrec_treo).abs() < 1e-9);
    }

    #[test]
    fn th_limit_share_gives_one_bq_per_g() {
        let p = FrontEnd::default();
        let share = th_share_at_limit(&p).unwrap();
        let r = front_end(&FrontEnd {
            th_to_mrec: share,
            ..p
        });
        assert!((r.th_bq_g - 1.0).abs() < 1e-9);
    }

    #[test]
    fn clay_summary_weights_by_length() {
        let mut a = [0.0; 15];
        a[0] = 1000.0;
        let mut b = [0.0; 15];
        b[0] = 400.0;
        let h1 = [
            ClayInterval {
                from: 0.0,
                to: 1.0,
                reo_ppm: a,
                leachable: 0.5,
                th_ppm: 20.0,
            },
            ClayInterval {
                from: 1.0,
                to: 4.0,
                reo_ppm: b,
                leachable: 0.5,
                th_ppm: 20.0,
            },
        ];
        let c = clay(&[&h1], 0.0, 0.0, 100.0, 1.5);
        assert!((c.treo_ppm - 550.0).abs() < 1e-9);
        assert!((c.tonnes - 600.0).abs() < 1e-9);
        let c = clay(&[&h1], 500.0, 0.0, 100.0, 1.5);
        assert!((c.treo_ppm - 1000.0).abs() < 1e-9 && (c.tonnes - 150.0).abs() < 1e-9);
    }

    /// One noisy metre above cut-off is not clay; three in a row are.
    #[test]
    fn clay_counts_only_runs_of_the_minimum_thickness() {
        let iv = |from: f64, treo: f64| {
            let mut r = [0.0; 15];
            r[0] = treo;
            ClayInterval {
                from,
                to: from + 1.0,
                reo_ppm: r,
                leachable: 0.5,
                th_ppm: 20.0,
            }
        };
        // 0–1 m alone, 3–6 m in a run, 8–10 and 11–12 m split by a gap in the hole.
        let h = [
            iv(0.0, 900.0),
            iv(1.0, 300.0),
            iv(2.0, 300.0),
            iv(3.0, 800.0),
            iv(4.0, 800.0),
            iv(5.0, 800.0),
            iv(6.0, 300.0),
            iv(8.0, 700.0),
            iv(9.0, 700.0),
            iv(11.0, 700.0),
        ];
        let kept = runs(&h, 500.0, 3.0);
        assert_eq!(
            kept.iter().map(|i| i.from).collect::<Vec<_>>(),
            [3.0, 4.0, 5.0]
        );
        let c = clay(&[&h], 500.0, 3.0, 100.0, 1.0);
        assert!((c.tonnes - 300.0).abs() < 1e-9 && (c.treo_ppm - 800.0).abs() < 1e-9);
        assert_eq!(runs(&h, 500.0, 0.0).len(), 7);
        assert_eq!(clay(&[&h[..3]], 500.0, 3.0, 100.0, 1.0).holes, 0);
    }

    #[test]
    fn one_bq_per_g_is_246_ppm_th() {
        assert_eq!(TH_PPM_PER_BQ_G.round(), 246.0);
    }
}
