//! Proof A: the Selinsing replay.
//!
//! Monument Mining's public drill releases for the Selinsing mine are run in
//! release-date order. After each release (a batch), every intercept
//! released so far goes through E9 (bootstrap tonnes and grade), E17 (route)
//! and E24 (NPV), and the batch gets a go call and a route. The replay
//! reports the batch from which each call never changes again.
//!
//! The pre-registration (priors, thresholds, price deck, engine versions)
//! was frozen and hashed before any drill data was loaded. Its hash is fixed
//! here, so a later edit to it fails the build. Every prior is read from
//! that file, so the code cannot drift from it.
//!
//! Version 2 adds the metallurgical test-work releases as batches: each one
//! turns its measured recoveries into a fresh-rock sulphide share through
//! E17's own recovery model, and the batch uses the mean so far.
//!
//! What it does not do: it has no geometry (no collars, no block model), so
//! tonnes come from a fixed area of influence per intercept; and drill
//! releases carry no metallurgy, so between test-work releases the route
//! moves only with depth.

use mine_deck_platform::{Realisation, RevisionHash};
use serde_json::Value;

use crate::economics::{after_tax_cash, npv, percentile, Year};
use crate::gold_plant::GRAMS_PER_TROY_OZ;
use crate::route::{self, OreProfile, RouteKey};

/// The frozen pre-registration, as committed before the data.
pub const PREREGISTRATION: &str = include_str!("../fixtures/selinsing/preregistration.json");

/// Its revision hash at freezing.
pub const FROZEN_HASH: &str = "4069931224be1fcb";

/// Version 2, frozen before any test-work figure was read: adds test-work
/// batches and a neutral fresh-rock prior.
pub const PREREGISTRATION_V2: &str = include_str!("../fixtures/selinsing/preregistration_v2.json");

/// Version 2's revision hash at freezing.
pub const FROZEN_HASH_V2: &str = "644b1a976779f966";

/// Version 3, a sensitivity version frozen after versions 1 and 2 were
/// seen: sourced plant and mine costs with a fixed part.
pub const PREREGISTRATION_V3: &str = include_str!("../fixtures/selinsing/preregistration_v3.json");

/// Version 3's revision hash at freezing.
pub const FROZEN_HASH_V3: &str = "51f3ce8b3a7b1a3e";

const RELEASES: &str = include_str!("../fixtures/selinsing/releases.csv");
const INTERCEPTS: &str = include_str!("../fixtures/selinsing/intercepts.csv");
const TESTWORK: &str = include_str!("../fixtures/selinsing/testwork.csv");

/// The revision hash of a pre-registration as it stands.
pub fn preregistration_hash(text: &str) -> String {
    RevisionHash::of(&parse(text))
        .expect("JSON value serialises")
        .to_string()
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("pre-registration is valid JSON")
}

/// One release: a drill release or a test-work release.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    /// Batch id, e.g. `2013b`.
    pub batch: String,
    /// Release date, ISO 8601.
    pub date: String,
    /// The release's URL.
    pub url: String,
    /// How the table was read.
    pub how_read: String,
}

/// One primary intercept.
#[derive(Debug, Clone, PartialEq)]
pub struct Intercept {
    /// Batch id.
    pub batch: String,
    /// Hole id.
    pub hole: String,
    /// Downhole from, m.
    pub from: f64,
    /// Downhole to, m.
    pub to: f64,
    /// Downhole width as published, m.
    pub width: f64,
    /// Gold, g/t.
    pub au: f64,
    /// Dip as published, degrees.
    pub dip: Option<f64>,
}

/// The release index.
pub fn releases() -> Vec<Release> {
    csv_rows(RELEASES)
        .map(|c| Release {
            batch: c[0].into(),
            date: c[1].into(),
            url: c[2].into(),
            how_read: c[3..].join(","),
        })
        .collect()
}

fn csv_rows(csv: &str) -> impl Iterator<Item = Vec<&str>> {
    csv.lines().skip(1).map(|l| l.split(',').collect())
}

/// Every row as published: `(batch, hole, intercept)`; the intercept is
/// `None` for a hole with no significant result.
fn rows() -> Vec<(String, String, Option<Intercept>)> {
    csv_rows(INTERCEPTS)
        .map(|c| {
            let num = |i: usize| c[i].parse::<f64>().ok();
            let i = num(2).map(|from| Intercept {
                batch: c[0].into(),
                hole: c[1].into(),
                from,
                to: num(3).expect("to"),
                width: num(4).expect("width"),
                au: num(5).expect("grade"),
                dip: num(6),
            });
            (c[0].to_string(), c[1].to_string(), i)
        })
        .collect()
}

/// The intercepts the replay uses, in batch order. Two rules keep any metre
/// from counting twice: a row inside another row of the same hole in the
/// same release is an unlabelled "including" row and is dropped; a row
/// whose hole and from-depth came out in an earlier release is a repeat and
/// is dropped.
pub fn intercepts(order: &[Release]) -> Vec<Intercept> {
    let all: Vec<Intercept> = rows().into_iter().filter_map(|r| r.2).collect();
    let mut kept: Vec<Intercept> = Vec::new();
    for rel in order {
        let here: Vec<&Intercept> = all.iter().filter(|i| i.batch == rel.batch).collect();
        for i in &here {
            let inside = here.iter().any(|o| {
                !std::ptr::eq(*o, *i)
                    && o.hole == i.hole
                    && o.from <= i.from
                    && i.to <= o.to
                    && (o.to - o.from) > (i.to - i.from)
            });
            let repeat = kept
                .iter()
                .any(|k| k.hole == i.hole && (k.from - i.from).abs() < 1e-9);
            if !inside && !repeat {
                kept.push((*i).clone());
            }
        }
    }
    kept
}

/// The share of an interval's length above the oxide base, by vertical depth.
pub fn oxide_share(i: &Intercept, default_dip: f64, base: f64) -> f64 {
    let s = i.dip.unwrap_or(default_dip).to_radians().sin().abs();
    let limit = if s > 0.0 { base / s } else { f64::INFINITY };
    let len = i.to - i.from;
    if len <= 0.0 {
        return if i.from < limit { 1.0 } else { 0.0 };
    }
    ((limit.min(i.to) - i.from) / len).clamp(0.0, 1.0)
}

/// The fresh-rock sulphide-hosted share implied by one measured recovery
/// `r` (0–1), by inverting E17's model on fresh ore: CIL recovers
/// 0.93 × free + 0.25 × sulphide-hosted; flotation 0.93 × sulphide-hosted
/// + 0.5 × free.
pub fn implied_share(method: &str, r: f64) -> f64 {
    let s = match method {
        "cyanidation" => (0.93 - r) / 0.68,
        "flotation" => (r - 0.5) / 0.43,
        m => panic!("unknown test-work method {m}"),
    };
    s.clamp(0.0, 1.0)
}

/// The test-work releases in file order, each with its one implied share:
/// that of the mean of its cyanidation figures if it has any, else of the
/// mean of its flotation figures. Rows with no method are listed but not used.
pub fn testwork() -> Vec<(Release, f64)> {
    let mut out: Vec<(Release, Vec<(String, f64)>)> = Vec::new();
    for c in csv_rows(TESTWORK) {
        let Ok(pct) = c[4].parse::<f64>() else {
            continue;
        };
        if out.last().is_none_or(|(r, _)| r.batch != c[0]) {
            let rel = Release {
                batch: c[0].into(),
                date: c[1].into(),
                url: c[2].into(),
                how_read: String::new(),
            };
            out.push((rel, Vec::new()));
        }
        out.last_mut().unwrap().1.push((c[3].into(), pct / 100.0));
    }
    out.into_iter()
        .map(|(mut rel, figs)| {
            let pick = if figs.iter().any(|f| f.0 == "cyanidation") {
                "cyanidation"
            } else {
                "flotation"
            };
            let used: Vec<f64> = figs.iter().filter(|f| f.0 == pick).map(|f| f.1).collect();
            let list: Vec<String> = used.iter().map(|r| format!("{:.1}%", r * 100.0)).collect();
            rel.how_read = format!("test work: {pick} recovery {}", list.join(", "));
            let mean = used.iter().sum::<f64>() / used.len() as f64;
            (rel, implied_share(pick, mean))
        })
        .collect()
}

/// The first index from which every later call equals the last one.
pub fn settle<T: PartialEq>(calls: &[T]) -> Option<usize> {
    let last = calls.last()?;
    Some(calls.iter().rposition(|c| c != last).map_or(0, |i| i + 1))
}

/// One batch of the replay, on all intercepts released so far.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// The release.
    pub release: Release,
    /// A test-work release: no new holes or intercepts.
    pub testwork: bool,
    /// The fresh-rock sulphide-hosted share the batch used.
    pub fresh_sulphide: f64,
    /// Holes reported so far, with or without an intercept.
    pub holes: usize,
    /// Intercepts used so far.
    pub intercepts: usize,
    /// Intercept metres so far (downhole).
    pub metres: f64,
    /// Length-weighted grade, g/t.
    pub grade: f64,
    /// Share of intercept metres above the oxide base.
    pub oxide: f64,
    /// Contained ounces exceeded in 90% of realisations.
    pub oz_p90: f64,
    /// Median contained ounces.
    pub oz_p50: f64,
    /// Contained ounces exceeded in 10% of realisations.
    pub oz_p10: f64,
    /// Median NPV, US$.
    pub npv_p50: f64,
    /// Share of realisations with NPV above zero.
    pub p_npv_positive: f64,
    /// The go call.
    pub go: bool,
    /// The top route from E17.
    pub route: RouteKey,
    /// Its short name.
    pub route_name: &'static str,
}

/// The whole replay.
#[derive(Debug, Clone, PartialEq)]
pub struct Replay {
    /// One per release, in date order.
    pub batches: Vec<Batch>,
    /// Index of the batch from which the go call never changes.
    pub go_settles: Option<usize>,
    /// Index of the batch from which the route never changes.
    pub route_settles: Option<usize>,
    /// Go and flotation each settle before the last batch.
    pub passes: bool,
    /// The pre-registration hash the run used.
    pub preregistration: String,
}

impl Replay {
    /// A plain-text summary for the test log and the command line.
    pub fn summary(&self) -> String {
        let at = |i: Option<usize>| {
            i.map_or("never".into(), |i| {
                let b = &self.batches[i];
                format!("batch {} ({}, {} holes)", i + 1, b.release.date, b.holes)
            })
        };
        format!(
            "Selinsing replay ({} batches, pre-registration {}): go settles at {}; route settles at {} on {}; pass mark {}",
            self.batches.len(),
            self.preregistration,
            at(self.go_settles),
            at(self.route_settles),
            self.batches.last().map_or("-", |b| b.route_name),
            if self.passes { "met" } else { "missed" },
        )
    }
}

/// One Camm cost equation: `a × max(X, min)^b`, X in short tons per day.
struct Camm {
    a: f64,
    b: f64,
    min: f64,
}

impl Camm {
    fn read(v: &Value) -> Camm {
        let f = |k: &str| v[k].as_f64().expect(k);
        Camm {
            a: f("a"),
            b: f("b"),
            min: f("min"),
        }
    }

    fn cost(&self, x: f64, escalation: f64) -> f64 {
        self.a * x.max(self.min).powf(self.b) * escalation
    }
}

/// Version 3's sourced costs (Camm 1991).
struct Costs {
    short_tons_per_tonne: f64,
    escalation: f64,
    mill_days: f64,
    mills: Vec<(String, Camm)>,
    mine_days: f64,
    strip: f64,
    mine_capital: Camm,
    mine_operating: Camm,
}

impl Costs {
    fn read(c: &Value) -> Costs {
        let mills = c["mill_capital"]["models"]
            .as_object()
            .expect("mill models")
            .iter()
            .map(|(k, v)| (k.clone(), Camm::read(v)))
            .collect();
        let m = &c["mine"];
        Costs {
            short_tons_per_tonne: c["short_tons_per_tonne"].as_f64().expect("st/t"),
            escalation: c["escalation"]["value"].as_f64().expect("escalation"),
            mill_days: c["mill_capital"]["days_per_year"].as_f64().expect("days"),
            mills,
            mine_days: m["days_per_year"].as_f64().expect("days"),
            strip: m["strip_ratio"].as_f64().expect("strip"),
            mine_capital: Camm::read(&m["capital"]),
            mine_operating: Camm::read(&m["operating_per_short_ton_moved"]),
        }
    }

    fn mill(&self, key: RouteKey) -> &Camm {
        let name = format!("{key:?}");
        let m = self.mills.iter().find(|(k, _)| *k == name);
        &m.unwrap_or_else(|| panic!("no Camm mill for {name}")).1
    }

    /// Short tons of ore and waste moved for `ore` tonnes.
    fn moved(&self, ore: f64) -> f64 {
        ore * (1.0 + self.strip) * self.short_tons_per_tonne
    }

    /// Mill and mine capital for `tpa` tonnes of ore a year through `key`.
    fn capital(&self, key: RouteKey, tpa: f64) -> f64 {
        let mill = self.mill(key).cost(
            tpa * self.short_tons_per_tonne / self.mill_days,
            self.escalation,
        );
        mill + self
            .mine_capital
            .cost(self.moved(tpa) / self.mine_days, self.escalation)
    }

    /// Mining cost for `t` tonnes of ore in a year at `tpa` capacity.
    fn mining(&self, tpa: f64, t: f64) -> f64 {
        let per_st = self
            .mine_operating
            .cost(self.moved(tpa) / self.mine_days, self.escalation);
        per_st * self.moved(t)
    }
}

struct Priors {
    price: f64,
    density: (f64, f64),
    area: f64,
    true_width: f64,
    default_dip: f64,
    oxide_base: f64,
    fresh_sulphide: f64,
    oxide_sulphide: f64,
    pri: f64,
    grg: f64,
    no_cyanide: bool,
    social_bonus: f64,
    royalty: f64,
    tax: f64,
    discount: f64,
    realisations: u32,
    seed: u64,
    go_threshold: f64,
    /// Version 3 only; earlier versions cost capital per t/yr of capacity.
    costs: Option<Costs>,
}

impl Priors {
    fn read(p: &Value) -> Priors {
        let v = |k: &str| p["priors"][k]["value"].as_f64().expect(k);
        Priors {
            price: v("gold_price_usd_per_oz"),
            density: (
                p["priors"]["density_t_per_m3"]["mean"]
                    .as_f64()
                    .expect("density"),
                p["priors"]["density_t_per_m3"]["sd"]
                    .as_f64()
                    .expect("density sd"),
            ),
            area: v("influence_area_m2_per_intercept"),
            true_width: v("true_width_factor"),
            default_dip: v("default_dip_deg"),
            oxide_base: v("oxide_base_vertical_m"),
            fresh_sulphide: v("fresh_rock_sulphide_hosted_share"),
            oxide_sulphide: v("oxide_sulphide_hosted_share"),
            pri: v("pri"),
            grg: v("grg"),
            no_cyanide: p["priors"]["no_cyanide"]["value"]
                .as_bool()
                .expect("cyanide"),
            social_bonus: v("social_bonus"),
            royalty: v("royalty_share_of_revenue"),
            tax: v("tax_rate"),
            discount: v("discount_rate_real"),
            realisations: p["method"]["realisations"].as_u64().expect("n") as u32,
            seed: p["method"]["seed"].as_u64().expect("seed"),
            // The go rule is "P(NPV > 0) >= 0.8"; the number is read from it.
            go_threshold: p["decision"]["go"]
                .as_str()
                .and_then(|s| s.rsplit(">=").next())
                .and_then(|s| s.trim().parse().ok())
                .expect("go threshold"),
            costs: p["priors"].get("costs").map(Costs::read),
        }
    }
}

/// After-tax NPV of mining `tonnes` at `grade` through one route.
fn project_npv(tonnes: f64, grade: f64, recovery: f64, r: &route::Route, p: &Priors) -> f64 {
    if tonnes <= 0.0 {
        return 0.0;
    }
    let life = 0.2 * tonnes.powf(0.25); // Taylor's rule
    let tpa = tonnes / life;
    let years = life.ceil() as usize;
    let capex = match &p.costs {
        Some(c) => c.capital(r.key, tpa),
        None => r.capex_per_tpa * tpa,
    };
    let mut rows = vec![Year {
        capex,
        ..Year::default()
    }];
    let mut left = tonnes;
    for _ in 0..years {
        let t = tpa.min(left);
        left -= t;
        let revenue = t * grade * recovery * r.payability * p.price / GRAMS_PER_TROY_OZ;
        rows.push(Year {
            revenue,
            royalty: p.royalty * revenue,
            opex: r.opex * t + p.costs.as_ref().map_or(0.0, |c| c.mining(tpa, t)),
            depreciation: capex / years as f64,
            ..Year::default()
        });
    }
    let flows: Vec<f64> = after_tax_cash(&rows, p.tax)
        .iter()
        .map(|c| c.cash)
        .collect();
    npv(p.discount, &flows)
}

fn batch(
    rel: &Release,
    k: usize,
    used: &[Intercept],
    holes: usize,
    fresh: f64,
    p: &Priors,
) -> Batch {
    let metres: f64 = used.iter().map(|i| i.width).sum();
    let grade = used.iter().map(|i| i.width * i.au).sum::<f64>() / metres;
    let oxide = used
        .iter()
        .map(|i| i.width * oxide_share(i, p.default_dip, p.oxide_base))
        .sum::<f64>()
        / metres;
    let profile = OreProfile {
        name: "Selinsing replay",
        oxide,
        sulphide_hosted: (1.0 - oxide) * fresh + oxide * p.oxide_sulphide,
        pri: p.pri,
        grg: p.grg,
        grade,
        no_cyanide: p.no_cyanide,
    };
    let top = route::select(&profile, p.price, p.social_bonus).remove(0);

    let mut oz = Vec::with_capacity(p.realisations as usize);
    let mut npvs = Vec::with_capacity(p.realisations as usize);
    for index in 0..p.realisations {
        let mut rng = Realisation {
            index,
            seed: p.seed,
        }
        .stream(&format!("selinsing replay batch {k}"));
        let density = p.density.0 + p.density.1 * rng.next_normal();
        let (mut w, mut wg) = (0.0, 0.0);
        for _ in 0..used.len() {
            let i = &used[(rng.next_f64() * used.len() as f64) as usize];
            w += i.width;
            wg += i.width * i.au;
        }
        let tonnes = w * p.true_width * p.area * density;
        let g = wg / w;
        oz.push(tonnes * g / GRAMS_PER_TROY_OZ);
        npvs.push(project_npv(tonnes, g, top.recovery, &top.route, p));
    }
    oz.sort_by(f64::total_cmp);
    npvs.sort_by(f64::total_cmp);
    let p_pos = npvs.iter().filter(|&&v| v > 0.0).count() as f64 / npvs.len() as f64;
    Batch {
        release: rel.clone(),
        testwork: false,
        fresh_sulphide: fresh,
        holes,
        intercepts: used.len(),
        metres,
        grade,
        oxide,
        oz_p90: percentile(&oz, 0.10),
        oz_p50: percentile(&oz, 0.50),
        oz_p10: percentile(&oz, 0.90),
        npv_p50: percentile(&npvs, 0.50),
        p_npv_positive: p_pos,
        go: p_pos >= p.go_threshold,
        route: top.route.key,
        route_name: top.route.short,
    }
}

/// Run the replay under a pre-registration ([`PREREGISTRATION`] or
/// [`PREREGISTRATION_V2`]) over every release, in release-date order. Test
/// work joins only when the pre-registration has a `testwork` section.
pub fn run(preregistration: &str) -> Replay {
    let pre = parse(preregistration);
    let p = Priors::read(&pre);
    let mut order = releases();
    order.sort_by(|a, b| a.date.cmp(&b.date));
    let used = intercepts(&order);
    let all_rows = rows();
    let mut tests = if pre.get("testwork").is_some() {
        testwork()
    } else {
        Vec::new()
    };
    tests.sort_by(|a, b| a.0.date.cmp(&b.0.date));

    let mut seen_holes: Vec<String> = Vec::new();
    let mut shares: Vec<f64> = Vec::new();
    let mut batches: Vec<Batch> = Vec::new();
    let mut t = tests.iter().peekable();
    for (k, rel) in order.iter().enumerate() {
        for (b, hole, _) in &all_rows {
            if *b == rel.batch && !seen_holes.contains(hole) {
                seen_holes.push(hole.clone());
            }
        }
        let upto = order[..=k]
            .iter()
            .map(|r| r.batch.as_str())
            .collect::<Vec<_>>();
        let so_far: Vec<Intercept> = used
            .iter()
            .filter(|i| upto.contains(&i.batch.as_str()))
            .cloned()
            .collect();
        let fresh = |s: &[f64]| {
            if s.is_empty() {
                p.fresh_sulphide
            } else {
                s.iter().sum::<f64>() / s.len() as f64
            }
        };
        batches.push(batch(rel, k, &so_far, seen_holes.len(), fresh(&shares), &p));
        // Test work released before the next drill release sees these same
        // intercepts; the RNG stream is keyed by `k`, so the ounces match.
        let next = order.get(k + 1).map(|r| r.date.as_str());
        while let Some((trel, share)) = t.next_if(|(r, _)| next.is_none_or(|d| r.date.as_str() < d))
        {
            shares.push(*share);
            let mut b = batch(trel, k, &so_far, seen_holes.len(), fresh(&shares), &p);
            b.testwork = true;
            batches.push(b);
        }
    }

    let go: Vec<bool> = batches.iter().map(|b| b.go).collect();
    let rt: Vec<RouteKey> = batches.iter().map(|b| b.route).collect();
    Replay {
        batches,
        go_settles: settle(&go),
        route_settles: settle(&rt),
        passes: passes(&go, &rt),
        preregistration: preregistration_hash(preregistration),
    }
}

/// The pass mark: go and flotation each settle before the last batch.
pub fn passes(go: &[bool], route: &[RouteKey]) -> bool {
    let n = go.len();
    matches!((settle(go), settle(route)), (Some(g), Some(r))
        if g + 1 < n && r + 1 < n && go[n - 1] && route[n - 1] == RouteKey::Flot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preregistration_is_unchanged_since_freezing() {
        assert_eq!(preregistration_hash(PREREGISTRATION), FROZEN_HASH);
        assert_eq!(preregistration_hash(PREREGISTRATION_V2), FROZEN_HASH_V2);
        assert_eq!(preregistration_hash(PREREGISTRATION_V3), FROZEN_HASH_V3);
    }

    #[test]
    fn settle_finds_the_first_batch_of_the_final_run() {
        assert_eq!(settle::<bool>(&[]), None);
        assert_eq!(settle(&[true]), Some(0));
        assert_eq!(settle(&[false, true, true]), Some(1));
        assert_eq!(settle(&[true, false, true]), Some(2));
        assert_eq!(settle(&[true, true, false]), Some(2));
    }

    #[test]
    fn the_pass_mark_needs_go_and_flotation_settled_before_the_last_batch() {
        use RouteKey::{Cil, Flot};
        assert!(passes(&[false, true, true], &[Cil, Flot, Flot]));
        assert!(!passes(&[false, false, true], &[Flot, Flot, Flot]));
        assert!(!passes(&[true, true, true], &[Cil, Cil, Flot]));
        assert!(!passes(&[true, true, false], &[Flot, Flot, Flot]));
        assert!(!passes(&[true, true, true], &[Flot, Cil, Cil]));
    }

    #[test]
    fn oxide_share_uses_vertical_depth() {
        let i = |from, to, dip| Intercept {
            batch: "x".into(),
            hole: "h".into(),
            from,
            to,
            width: to - from,
            au: 1.0,
            dip,
        };
        // At −30° a 40 m vertical base sits 80 m down the hole.
        assert!((oxide_share(&i(70.0, 90.0, Some(-30.0)), -60.0, 40.0) - 0.5).abs() < 1e-12);
        assert_eq!(oxide_share(&i(0.0, 10.0, Some(-90.0)), -60.0, 40.0), 1.0);
        assert_eq!(oxide_share(&i(50.0, 60.0, Some(-90.0)), -60.0, 40.0), 0.0);
        // An upward-signed dip is read by its size.
        assert_eq!(oxide_share(&i(0.0, 10.0, Some(90.0)), -60.0, 40.0), 1.0);
    }

    #[test]
    fn including_rows_and_repeats_are_not_counted_twice() {
        let order = releases();
        let used = intercepts(&order);
        // 2013b lists MSMDD024 187.9–190.9 inside 172.9–196.9.
        assert!(!used
            .iter()
            .any(|i| i.hole == "MSMDD024" && (i.from - 187.9).abs() < 1e-9));
        // 2013b repeats MSMDD050 from 2012; it is kept once, under 2012.
        let rows: Vec<_> = used
            .iter()
            .filter(|i| i.hole == "MSMDD050" && i.from == 0.0)
            .collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].batch, "2012");
    }

    #[test]
    fn implied_share_inverts_e17_recovery_on_fresh_ore() {
        let ore = |s| OreProfile {
            name: "t",
            oxide: 0.0,
            sulphide_hosted: s,
            pri: 0.0,
            grg: 0.1,
            grade: 1.0,
            no_cyanide: false,
        };
        for s in [0.0, 0.3, 0.7, 1.0] {
            for (m, k) in [
                ("cyanidation", RouteKey::Cil),
                ("flotation", RouteKey::Flot),
            ] {
                let r = route::recovery(k, &ore(s));
                assert!((implied_share(m, r) - s).abs() < 1e-9, "{m} {s}");
            }
        }
        // Out-of-model recoveries clamp.
        assert_eq!(implied_share("flotation", 0.9787), 1.0);
        assert_eq!(implied_share("cyanidation", 0.95), 0.0);
    }

    #[test]
    fn each_used_test_work_release_gives_one_share_from_its_mean_recovery() {
        let tw = testwork();
        let ids: Vec<&str> = tw.iter().map(|t| t.0.batch.as_str()).collect();
        assert_eq!(ids, ["tw2016a", "tw2016b", "tw2018a", "tw2021"]);
        assert!((tw[1].1 - 0.30 / 0.43).abs() < 1e-12);
        // 87% and 95%: the mean recovery, 91%, gives the share.
        assert!((tw[2].1 - 0.41 / 0.43).abs() < 1e-12);
    }

    #[test]
    fn camm_costs_follow_the_power_law_with_a_floor() {
        let c = Priors::read(&parse(PREREGISTRATION_V3))
            .costs
            .expect("v3 has costs");
        let cil = c.mill(RouteKey::Cil);
        // Table 19: 50,000 X^0.745 (1989 US$), times CPI-U 255.657 / 124.0.
        let want = 50_000.0 * 1000f64.powf(0.745) * 255.657 / 124.0;
        assert!((cil.cost(1000.0, c.escalation) / want - 1.0).abs() < 1e-5);
        // Below the smallest plant, the cost is the smallest plant's.
        assert_eq!(cil.cost(100.0, 1.0), cil.cost(500.0, 1.0));
        assert!(cil.cost(600.0, 1.0) > cil.cost(500.0, 1.0));
        assert_eq!(c.mill(RouteKey::Flot).a, 92_600.0);
        assert_eq!(c.mill(RouteKey::Heap).min, 1000.0);
    }

    #[test]
    fn mine_capital_and_mining_cost_follow_camm_table_6_at_a_1_to_1_strip() {
        let c = Priors::read(&parse(PREREGISTRATION_V3))
            .costs
            .expect("v3 has costs");
        let esc = 255.657 / 124.0;
        let tpa: f64 = 400_000.0;
        // Ore plus an equal tonnage of waste, in short tons a day.
        let mine_x = tpa * 2.0 * 1.10231 / 260.0;
        let mill_x = tpa * 1.10231 / 350.0;
        let want = (50_000.0 * mill_x.powf(0.745) + 160_000.0 * mine_x.powf(0.515)) * esc;
        assert!((c.capital(RouteKey::Cil, tpa) / want - 1.0).abs() < 1e-5);
        // A part year at full capacity: unit cost at capacity, on tonnes moved.
        let want = 71.0 * mine_x.powf(-0.414) * esc * 1e5 * 2.0 * 1.10231;
        assert!((c.mining(tpa, 1e5) / want - 1.0).abs() < 1e-5);

        // The mining cost reaches the NPV.
        let p = Priors::read(&parse(PREREGISTRATION_V3));
        let mut free = Priors::read(&parse(PREREGISTRATION_V3));
        free.costs.as_mut().expect("costs").mine_operating.a = 0.0;
        let r = &route::ROUTES[1];
        assert!(project_npv(2e6, 3.0, 0.9, r, &free) > project_npv(2e6, 3.0, 0.9, r, &p));
    }

    #[test]
    fn a_fixed_part_makes_small_deposits_worth_less_per_tonne() {
        let r = &route::ROUTES[1];
        let per_t = |p: &Priors, t: f64| project_npv(t, 3.0, 0.9, r, p) / t;
        let v2 = Priors::read(&parse(PREREGISTRATION_V2));
        let v3 = Priors::read(&parse(PREREGISTRATION_V3));
        let gain = |p: &Priors| per_t(p, 5e6) - per_t(p, 5e4);
        assert!(
            gain(&v3) > gain(&v2) + 10.0,
            "{} vs {}",
            gain(&v3),
            gain(&v2)
        );
        assert!(project_npv(2e4, 3.0, 0.9, r, &v3) < 0.0);
    }

    #[test]
    fn a_richer_ore_body_is_worth_more() {
        let p = Priors::read(&parse(PREREGISTRATION));
        let r = &route::ROUTES[4];
        assert!(project_npv(2e6, 3.0, 0.9, r, &p) > project_npv(2e6, 1.0, 0.9, r, &p));
        assert!(project_npv(2e6, 0.2, 0.9, r, &p) < 0.0);
    }
}
