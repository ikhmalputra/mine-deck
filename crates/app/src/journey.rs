//! The front page: one area, five steps from "where to test" to "is it worth
//! it". Each step gives an answer, how far to trust it, and what to do next.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::{
    economics::{self, percentile},
    gold_plant::GRAMS_PER_TROY_OZ,
    route, voi,
};
use mine_deck_platform::Realisation;

use crate::project::{self, Project};
use crate::rules::Rules;
use crate::store::num;
use crate::{
    choose_page, data, discovery, exploration, open_ground, peninsula, place, processing, ree_page,
    ree_score, route_page, space, testwork,
};

/// A target must sit at least this far from any listed site to be new ground.
const NEW_KM: f64 = 10.0;
/// Fewest holes for an estimate: the spread of grade must be fitted in two
/// directions across the ground, which needs pairs of holes both ways.
// shortcut: three holes on one section still pass; check the second direction when fences are common.
pub(crate) const MIN_HOLES: usize = 3;

/// How far to trust an answer: a word and the reason for it.
pub struct Confidence {
    pub level: &'static str,
    pub reason: String,
}

/// One step of the journey.
pub struct Step {
    pub title: &'static str,
    pub answer: String,
    pub confidence: Confidence,
    pub next: String,
    pub source: String,
    pub working: &'static str,
    /// The tables the step reads; none means public data only.
    pub inputs: &'static [&'static str],
}

/// The best untested ground in Malaysia.
pub struct Target {
    /// The model cell, for the open-ground mask.
    pub i: usize,
    pub j: usize,
    pub lon: f64,
    pub lat: f64,
    pub rank: f64,
    pub near: String,
    pub near_km: f64,
    /// Compass direction from the nearest site to the target.
    pub bearing: &'static str,
    /// On the peninsula, where the model learned and was tested.
    pub peninsula: bool,
}

/// The compass word from one point to another, both in east and north km.
pub(crate) fn bearing(from: (f64, f64), to: (f64, f64)) -> &'static str {
    let dirs = [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ];
    let a = (to.1 - from.1)
        .atan2(to.0 - from.0)
        .to_degrees()
        .rem_euclid(360.0);
    dirs[((a + 22.5) / 45.0) as usize % 8]
}

/// Where step 1 starts: the best cell of the lead area, or the best cell in
/// Malaysia when no area holds up.
pub fn target() -> Target {
    match areas().first() {
        Some(a) => target_among(0.0, |k| a.cells.contains(&k)),
        None => target_beyond(NEW_KM),
    }
}

/// Ground the model keeps choosing when its weak points are moved.
pub struct Area {
    pub cells: Vec<usize>,
    pub km2: f64,
    /// The states it lies in, the largest part first.
    pub states: Vec<&'static str>,
}

impl Area {
    /// Its best-ranked cell.
    pub fn start(&self) -> usize {
        let rank = &peninsula::model().rank;
        *self
            .cells
            .iter()
            .min_by(|&&a, &&b| rank[a].total_cmp(&rank[b]))
            .expect("an area has cells")
    }

    pub fn name(&self) -> String {
        format!(
            "about {:.0} km² in {}",
            (self.km2 / 10.0).round() * 10.0,
            self.states.join(" and ")
        )
    }
}

/// An area's cells are in the best share in at least this share of the refits.
const STEADY: f64 = 0.5;
/// How many areas step 1 names: the ones that lead at other cut-offs too.
const LEADS: usize = 2;

/// The areas that hold up, largest first (peninsula only: no refits cover Borneo).
pub fn areas() -> &'static [Area] {
    static A: OnceLock<Vec<Area>> = OnceLock::new();
    A.get_or_init(|| {
        let m = peninsula::model();
        steady(
            &m.cells,
            &new_ground(m),
            &m.worst[0],
            &m.often[0],
            peninsula::TOPS[0],
            STEADY,
        )
        .into_iter()
        .map(|cells| {
            let mut states: Vec<(&str, usize)> = Vec::new();
            let mut km2 = 0.0;
            for c in cells.iter().map(|&k| &m.cells[k]) {
                km2 += open_ground::cell_km2(c.lat);
                if let Some(s) = crate::states::at(c.lon, c.lat) {
                    match states.iter_mut().find(|x| x.0 == s) {
                        Some(x) => x.1 += 1,
                        None => states.push((s, 1)),
                    }
                }
            }
            states.sort_by_key(|s| std::cmp::Reverse(s.1));
            Area {
                cells,
                km2,
                states: states.into_iter().map(|s| s.0).collect(),
            }
        })
        .collect()
    })
}

/// The areas step 1 names.
pub fn leads() -> &'static [Area] {
    &areas()[..areas().len().min(LEADS)]
}

/// Open cells at least [`NEW_KM`] from every listed site.
fn new_ground(m: &peninsula::Model) -> Vec<bool> {
    let sites: Vec<_> = m
        .sites
        .iter()
        .chain(&m.east_sites)
        .map(|s| peninsula::km(s.lon, s.lat))
        .collect();
    open_cells(m)
        .into_iter()
        .zip(&m.cells)
        .map(|(open, c)| {
            let p = peninsula::km(c.lon, c.lat);
            open && sites.iter().all(|q| (q.0 - p.0).hypot(q.1 - p.1) >= NEW_KM)
        })
        .collect()
}

/// The cells of `ground` that rank in the best `top` at their worst and in at
/// least `share` of the refits, joined where they touch, largest area first.
fn steady(
    cells: &[peninsula::Cell],
    ground: &[bool],
    worst: &[f64],
    often: &[f64],
    top: f64,
    share: f64,
) -> Vec<Vec<usize>> {
    let mut left: BTreeMap<(usize, usize), usize> = (0..cells.len())
        .filter(|&k| ground[k] && worst[k] < top && often[k] >= share)
        .map(|k| ((cells[k].i, cells[k].j), k))
        .collect();
    let mut out = Vec::new();
    while let Some((at, k)) = left.pop_first() {
        let (mut area, mut edge) = (vec![k], vec![at]);
        while let Some((i, j)) = edge.pop() {
            for n in [
                (i + 1, j),
                (i.wrapping_sub(1), j),
                (i, j + 1),
                (i, j.wrapping_sub(1)),
            ] {
                if let Some(k) = left.remove(&n) {
                    area.push(k);
                    edge.push(n);
                }
            }
        }
        out.push(area);
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.len()));
    out
}

/// The best-ranked cell in Malaysia at least `min_km` from every listed
/// site, among cells where the model applies. Ranks are within each region.
fn target_beyond(min_km: f64) -> Target {
    target_among(min_km, |_| true)
}

fn target_among(min_km: f64, keep: impl Fn(usize) -> bool) -> Target {
    let m = peninsula::model();
    let sites: Vec<_> = m.sites.iter().chain(&m.east_sites).collect();
    let site_km: Vec<_> = sites.iter().map(|s| peninsula::km(s.lon, s.lat)).collect();
    let mut ground = open_cells(m);
    for (k, g) in ground.iter_mut().enumerate() {
        *g &= keep(k);
    }
    let (k, s, d) = pick(&m.cells, &m.rank, &ground, &site_km, min_km)
        .expect("Malaysia has modelled land away from known sites");
    let c = &m.cells[k];
    Target {
        i: c.i,
        j: c.j,
        lon: c.lon,
        lat: c.lat,
        rank: m.rank[k],
        near: sites[s].name.clone(),
        near_km: d,
        bearing: bearing(site_km[s], peninsula::km(c.lon, c.lat)),
        peninsula: c.train,
    }
}

/// Cells where the model applies and the ground is open: a cell half in a
/// mapped reserve cannot be explored.
fn open_cells(m: &peninsula::Model) -> Vec<bool> {
    (0..m.cells.len())
        .map(|k| m.inside[k] && !open_ground::no_go(m.cells[k].i, m.cells[k].j))
        .collect()
}

/// The cell, its nearest site and the distance: the lowest rank among cells
/// where the model applies and no site is within `min_km`. Equal ranks go to
/// the peninsula, where the model was tested.
fn pick(
    cells: &[peninsula::Cell],
    rank: &[f64],
    inside: &[bool],
    site_km: &[(f64, f64)],
    min_km: f64,
) -> Option<(usize, usize, f64)> {
    (0..cells.len())
        .filter(|&k| inside[k])
        .filter_map(|k| {
            let p = peninsula::km(cells[k].lon, cells[k].lat);
            let (s, d) = site_km
                .iter()
                .map(|q| (q.0 - p.0).hypot(q.1 - p.1))
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(&b.1))?;
            (d >= min_km).then_some((k, s, d))
        })
        .min_by(|a, b| {
            rank[a.0]
                .total_cmp(&rank[b.0])
                .then(cells[b.0].train.cmp(&cells[a.0].train))
        })
}

pub struct ReeTarget {
    pub cell: usize,
    pub lon: f64,
    pub lat: f64,
    /// Cells scoring 0.5 or more on E36, and all land cells.
    pub fits: usize,
    pub of: usize,
}

/// The cell in Malaysia with the best E36 score; among equal scores, the
/// least relief, where weathering is deepest.
/// The open cell with the best score; among equal scores, the least relief.
fn ree_best(m: &peninsula::Model, sc: &[f64]) -> Option<usize> {
    (0..m.cells.len())
        .filter(|&k| !open_ground::no_go(m.cells[k].i, m.cells[k].j))
        .max_by(|&a, &b| {
            sc[a]
                .total_cmp(&sc[b])
                .then(m.cells[b].x[2].total_cmp(&m.cells[a].x[2]))
        })
}

pub fn ree_target() -> Option<ReeTarget> {
    let m = peninsula::model();
    let sc = ree_score::scores();
    let best = ree_best(m, sc)?;
    (sc[best] > 0.0).then(|| ReeTarget {
        cell: best,
        lon: m.cells[best].lon,
        lat: m.cells[best].lat,
        fits: sc.iter().filter(|&&v| v >= ree_score::HIGH).count(),
        of: m.cells.len(),
    })
}

/// The rare-earths journey: the same five steps, on ion-adsorption clay.
pub fn ree_steps(p: &Project) -> Vec<Step> {
    let inputs: &'static [&'static str] = &["ree_auger", "settings:ree"];
    let first = match ree_target() {
        Some(t) => {
            let r = ree_score::result();
            let c = &peninsula::model().cells[t.cell];
            Step {
                title: "Where to test",
                answer: format!(
                    "Test the ground at {:.3}°N {:.3}°E{}. It scores {:.2} of 1 for rare-earth clay: granite with a mean slope of {:.0}° and the most subdued relief of Malaysia's best-scoring open ground. {} of Malaysia's {} land cells score 0.5 or more. {}",
                    t.lat, t.lon, crate::states::at(t.lon, t.lat).map(|s| format!(" in {s}")).unwrap_or_default(), ree_score::scores()[t.cell], c.x[1], t.fits, t.of,
                    open_ground::sentence(c.i, c.j, t.lat, crate::states::at(t.lon, t.lat))
                ),
                confidence: Confidence {
                    level: "low",
                    reason: format!(
                        "The score agrees with JMG's state areas (rank correlation {:.2}), but near JMG's six follow-up sites an average {:.0}% of the peninsula scores as high, and {} of the six are in its best 20%. It narrows the region; only the auger finds the spot.{}",
                        r["spearman"].as_f64().unwrap_or(f64::NAN),
                        r["mean_rank"].as_f64().unwrap_or(f64::NAN) * 100.0,
                        r["in_top_20"],
                        if c.train { "" } else { " No JMG site in Sabah or Sarawak checks the score there." }
                    ),
                },
                next: "Auger the cell on a grid to fresh rock. Assay every metre for the rare earths, the ammonium-sulfate leachable share and thorium, then load the results as ree_auger in the Data centre.".into(),
                source: "E36 rare-earth score, frozen before its check (granite from the world geology map, slope and relief from Copernicus GLO-90; tested in How we know, H9)".into(),
                working: "/discovery",
                inputs: &[],
            }
        }
        None => Step {
            title: "Where to test",
            answer: "No ground in Malaysia scores for rare-earth clay.".into(),
            confidence: Confidence {
                level: "low",
                reason: "The score found no ground.".into(),
            },
            next: "Check the geology and terrain data: every land cell scored zero.".into(),
            source: "E36 rare-earth score".into(),
            working: "/discovery",
            inputs: &[],
        },
    };
    let loaded = p.table(ree_page::TABLE).filter(|t| !t.rows.is_empty());
    let o = ree_page::outlook(p, &p.saved("ree"));
    let not_yet =
        |title: &'static str, working: &'static str, inputs: &'static [&'static str]| Step {
            title,
            answer: if loaded.is_none() {
                "Not yet known: no clay auger samples are loaded."
            } else {
                "Not yet known: no clay is above the TREO cut-off."
            }
            .into(),
            confidence: Confidence {
                level: "low",
                reason: "There is nothing to work on yet.".into(),
            },
            next: "Load clay auger samples as ree_auger in step 2.".into(),
            source: "E18 clay resource".into(),
            working,
            inputs,
        };
    // Step 2: the samples, and the gaps that would bias the answer.
    let data_step = match loaded {
        Some(t) => {
            let gaps = |c: &str| {
                t.col(c).map_or(t.rows.len(), |i| {
                    t.rows.iter().filter(|r| num(&r[i]).is_none()).count()
                })
            };
            let (leach, th) = (gaps("leach_pct"), gaps("th_ppm"));
            let holes = ree_page::holes(p).map_or(0, |h| h.len());
            Step {
                title: "Your data",
                answer: format!(
                    "{} auger intervals from {holes} holes. {}",
                    t.rows.len(),
                    if leach + th == 0 { "Every interval has its leachable share and thorium.".to_string() } else { format!("{leach} intervals have no leachable share and {th} no thorium; they count as zero.") }
                ),
                confidence: Confidence {
                    level: if leach + th == 0 && holes >= 10 { "fair" } else { "low" },
                    reason: "No rare-earth standards or blanks are loaded, so the lab's accuracy is not checked.".into(),
                },
                next: if leach + th > 0 {
                    "Ask the lab for the missing leachable shares and thorium, then reload the table.".into()
                } else {
                    "Send certified rare-earth standards and blanks with the next auger batch.".into()
                },
                source: "The ree_auger table, interval by interval".into(),
                working: "/data",
                inputs: &["ree_auger"],
            }
        }
        None => not_yet("Your data", "/data", &["ree_auger"]),
    };
    let Some(o) = o else {
        let mut steps = vec![
            first,
            data_step,
            not_yet("What is there", "/processing?tab=ree", inputs),
            not_yet("How to process it", "/processing?tab=ree", inputs),
            not_yet("Is it worth it", "/processing?tab=ree", inputs),
        ];
        cap_the_call(&mut steps);
        return steps;
    };
    // Step 3: contained rare-earth oxide, from the bootstrap of the holes.
    let mut treo: Vec<f64> = o
        .reals
        .iter()
        .map(|c| c.tonnes * c.treo_ppm / 1e6)
        .collect();
    treo.sort_by(f64::total_cmp);
    let pc = |q: f64| {
        if treo.is_empty() {
            o.base.tonnes * o.base.treo_ppm / 1e6
        } else {
            percentile(&treo, q)
        }
    };
    let (low, mid, high) = (pc(0.1), pc(0.5), pc(0.9));
    let spread = high / low.max(1.0);
    let there = Step {
        title: "What is there",
        answer: format!(
            "About {} t of rare-earth oxide in {} t of clay at {:.0} ppm. There is a 9 in 10 chance of at least {} t and a 1 in 10 chance of more than {} t.",
            crate::svg::short(mid), crate::svg::short(o.base.tonnes), o.base.treo_ppm, crate::svg::short(low), crate::svg::short(high)
        ),
        confidence: Confidence {
            level: match spread {
                s if s < 1.5 => "good",
                s if s < 3.0 => "fair",
                _ => "low",
            },
            reason: format!("From {} auger holes, the high case is {spread:.1} times the low case.", o.holes),
        },
        next: "Auger between the holes to narrow the range, and twin a few with core to check the auger grades.".into(),
        source: format!("E18 clay resource: {} resamples of the auger holes at a {:.0} ppm TREO cut-off, in runs at least {:.0} m thick", o.reals.len(), o.cutoff, o.min_m),
        working: "/processing?tab=ree",
        inputs,
    };
    // Step 4: the front end, its thorium, and the SX battery.
    let th_ok = o.fe.th_bq_g < 1.0;
    let process = Step {
        title: "How to process it",
        answer: format!(
            "Desorb the clay with ammonium sulfate, remove the aluminium and precipitate a mixed carbonate: about {:.0}% of the rare earths reach it, {:.0} t of oxide a year. Separating {} then takes about {} SX stages ({} extraction, {} scrub).",
            o.fe.overall * 100.0, o.fe.mrec_treo, o.pair, o.stages.0 + o.stages.1, o.stages.0, o.stages.1
        ),
        confidence: Confidence {
            level: if th_ok { "fair" } else { "low" },
            reason: format!(
                "The carbonate carries {:.2} Bq/g of thorium, {} the 1 Bq/g exemption level (AELB has not confirmed it for rare-earth product), if {:.1}% of the clay's thorium follows the rare earths{}. That share is assumed until the leach solution is assayed.",
                o.fe.th_bq_g,
                if th_ok { "under" } else { "over" },
                o.th_to_mrec * 100.0,
                o.th_limit.map_or(String::new(), |l| format!("; it stays under up to {:.2}%", (l * 100.0).min(100.0)))
            ),
        },
        next: "Run a column desorption leach on a bulk auger sample and assay the solution for rare earths, aluminium and thorium.".into(),
        source: format!("E18 front end and E19 SX design (McCabe–Thiele) for the {} split", o.pair),
        working: "/processing?tab=ree",
        inputs: &["ree_auger", "sx_distribution", "settings:ree"],
    };
    let choice = choose_page::Choice::from(&p.saved("method"));
    let (method, allowed) = choose_page::ree_sentence(&choice);
    let process = if allowed {
        Step {
            answer: format!("{} {method}", process.answer),
            ..process
        }
    } else {
        Step {
            answer: method.clone(),
            confidence: Confidence {
                level: "low",
                reason: "The law rules the ground out, whatever the clay holds.".into(),
            },
            next: "Test clay outside the forest reserve.".into(),
            source: "E13 hard screens".into(),
            working: "/exploration/method",
            ..process
        }
    };
    // Step 5: the money, and the call.
    let worth = match o.summary {
        Some(s) => {
            let (call, next) = match s.p_positive {
                x if x >= Rules::of(p).go() => ("Go", "Start a feasibility study: firm up the basket price with an offtake and capital with quotes."),
                x if x >= 0.5 => ("Test more before you commit", "Do the auger infill in step 3 and the column leach in step 4 first; they narrow the range most."),
                _ => ("Walk away", "Stop spending here and test the next target from step 1."),
            };
            Step {
                title: "Is it worth it",
                answer: format!(
                    "{call}. The middle case is worth {} today, and {:.0}% of {} simulated futures make money. {}",
                    processing::money(s.p50),
                    s.p_positive * 100.0,
                    o.npvs.len(),
                    match o.break_even {
                        Some(b) => format!("It breaks even at a basket price of US${b:.0}/kg, against US${:.0}/kg assumed.", o.basket),
                        None => "It never breaks even, at any basket price up to US$2,000/kg.".into(),
                    }
                ),
                confidence: Confidence {
                    level: match s.p_positive {
                        x if x >= 0.9 => "good",
                        x if x >= 0.6 => "fair",
                        _ => "low",
                    },
                    reason: format!("The worst tenth of futures average {}.", processing::money(s.cvar10)),
                },
                next: next.into(),
                source: "E24 cash flow with Malaysian capital allowances and the ECER investment tax allowance, run on every resample of the resource with an uncertain basket price (E23); unless a cost is set, the clay costs the middle of step 4's leach method's range (E13)".into(),
                working: "/processing?tab=ree",
                inputs,
            }
        }
        None => not_yet("Is it worth it", "/processing?tab=ree", inputs),
    };
    let worth = if allowed {
        worth
    } else {
        Step {
            answer: format!("Walk away. {method}"),
            confidence: Confidence {
                level: "good",
                reason: "No price or grade changes a screened-out site.".into(),
            },
            next: "Test the next target from step 1.".into(),
            source: "E13 hard screens".into(),
            working: "/exploration/method",
            ..worth
        }
    };
    let mut steps = vec![first, data_step, there, process, worth];
    if allowed {
        cap_the_call(&mut steps);
    }
    steps
}

/// The word for the chance that sites on random ground score as well.
fn level(p_guess: f64) -> &'static str {
    match p_guess {
        x if x < 0.01 => "good",
        x if x < 0.05 => "fair",
        _ => "low",
    }
}

/// The region a target's rank is counted in.
pub fn region(t: &Target) -> &'static str {
    if t.peninsula {
        "Peninsular Malaysia"
    } else {
        "Sabah and Sarawak"
    }
}

/// Ranks of the known gold in Sabah and Sarawak, where a rank means something:
/// ground unlike the training ground has none (area of applicability).
fn borneo_ranks(m: &peninsula::Model) -> Vec<f64> {
    let sites = m.east_sites.iter().zip(&m.east_rank);
    sites
        .filter(|(s, _)| m.inside[s.cell])
        .map(|(_, &r)| r)
        .collect()
}

/// The areas to test and the cell to start in. Steady is not the same as
/// right, so the text never says that gold is likely.
pub fn gold_answer(leads: &[Area], t: &Target) -> String {
    let spot = format!(
        "{:.3}°N {:.3}°E{}, {:.0} km {} of {}. The model puts it in the best {:.0}% of {} for gold, and no listed site is nearer.",
        t.lat, t.lon, crate::states::at(t.lon, t.lat).map(|s| format!(" in {s}")).unwrap_or_default(), t.near_km, t.bearing, t.near, (t.rank * 100.0).max(1.0), region(t)
    );
    let steady = format!(
        "The model keeps choosing this ground when the known sites are redrawn and when the suture line moves {:.0} km. That does not show that gold is there",
        peninsula::SUTURE_ERROR_KM
    );
    let m = peninsula::model();
    let r = borneo_ranks(m);
    let borneo = format!(
        "Sabah and Sarawak have no area here: their gold is of other kinds, and the model ranks it no better than guessing. It puts {} of the {} known sites there {:.0}% to {:.0}% of the way down its ranks. The other {} sit on ground unlike any it learned from.",
        r.len(),
        m.east_rank.len(),
        r.iter().copied().fold(1.0, f64::min) * 100.0,
        r.iter().copied().fold(0.0, f64::max) * 100.0,
        m.east_rank.len() - r.len()
    );
    match leads {
        [] => format!("Test the ground at {spot} No ground holds up under every check, so this is only the best single cell."),
        [a] => format!("Test one area first: {}. {steady}. Start at {spot} {borneo}", a.name()),
        [a, b, ..] => format!(
            "Test one of two areas first: {}, or {}. {steady}, and the model cannot say which area is better: let access and open ground decide. Start in the first, at {spot} {borneo}",
            a.name(), b.name()
        ),
    }
}

/// Longitude and latitude of the Nagos rock sample that held gold (N-12),
/// read off a scanned map to about 300 m. See
/// `research_notes/Southeast Asia open prospectivity data/sabah_sarawak.md`.
pub const NAGOS: (f64, f64) = (118.391, 4.345);

/// The Sabah lead. It comes from an old survey's own samples, because the
/// model ranks Borneo's known gold no better than guessing.
pub fn nagos() -> Markup {
    let map = open_ground::coverage("Sabah").map_or(0.0, |c| 100.0 * c.mapped_km2 / c.gazetted_km2);
    html! {
        p.where { (format!("{:.3}°N {:.3}°E", NAGOS.1, NAGOS.0)) " · by the Semporna coast, 36 km south-east of Bukit Mantri" }
        (space::trust("low", "This rests on one good rock sample from 1991. The gold model did not pick it."))
        p { "A JICA survey assayed rock from 10 places on and around this hill. Only one of 10 held more than 1 g/t gold: 1.18 g/t. A second held 0.30 g/t, and the lab found none in the other eight. The report says a deposit may lie below the altered rock." }
        p { "First ask Sabah who holds the ground. The open map shows only " (format!("{map:.0}%")) " of Sabah's forest reserves, and there is no public tenement map. Then find the ridge on foot, because the spot was read off a scanned map and can be a few hundred metres out. The sample grid is 1.5 km across." }
        p { a href="/field-plan.csv?c=nagos" { "Sample list (CSV)" } " · " a href="/field-plan.gpx?c=nagos" { "GPS file (GPX)" } }
    }
}

pub fn where_to_test() -> Step {
    let m = peninsula::model();
    let t = target();
    let n = m.held.rank.len();
    let k = m.held.rank.iter().filter(|&&r| r < 0.2).count();
    let pg = peninsula::luck(k);
    let (low, high) = m.moved;
    Step {
        title: "Where to test",
        answer: format!(
            "{} {}",
            gold_answer(leads(), &t),
            open_ground::sentence(t.i, t.j, t.lat, crate::states::at(t.lon, t.lat))
        ),
        confidence: if t.peninsula {
            Confidence {
                // Judged at the weakest place the suture line could be.
                level: level(peninsula::luck(low)),
                reason: format!(
                    "When we hid known gold sites and refit, {k} of {n} fell in the model's best 20% of ground; with the sites moved to random ground, the same test does that well about {:.0}% of the time (200 runs). But move the suture line {:.0} km, about its error, and the count runs from {low} to {high}, so the map is a lead, not a find.",
                    pg * 100.0,
                    peninsula::SUTURE_ERROR_KM
                ),
            }
        } else {
            Confidence {
                level: "low",
                reason: "The model learned on the peninsula and was tested there. No hidden-site test covers Sabah and Sarawak, so the map is a lead, not a find.".into(),
            }
        },
        next: "Check access and forest reserves first. Then walk the 2.8 km start cell. Take soil samples on a grid across it and stream sediments from the creeks that drain it. Assay them for gold and arsenic, then load the results in the Data centre.".into(),
        source: format!(
            "E5 prospectivity model learned from {} public gold sites (USGS) with Copernicus terrain, distance to granite and to the Bentong–Raub suture, and world geology",
            m.sites.len()
        ),
        working: "/discovery",
        inputs: &[],
    }
}

pub fn steps(p: &Project) -> Vec<Step> {
    let empty = HashMap::new();
    // Step 2: the data, and whether the lab can be trusted.
    let rows: usize = p.tables.iter().map(|t| t.rows.len()).sum();
    let qc = data::run_qc(p, &data::limits(&empty));
    let fails = qc.as_ref().map_or(0, |q| {
        q.crm
            .values()
            .flatten()
            .filter(|r| r.6 == mine_deck_engines::qaqc::Verdict::Fail)
            .count()
            + q.blanks
                .iter()
                .filter(|b| b.4 == mine_deck_engines::qaqc::Verdict::Fail)
                .count()
    });
    let checks = qc
        .as_ref()
        .map_or(0, |q| q.crm.values().flatten().count() + q.blanks.len());
    let data_step = if checks == 0 {
        Step {
            title: "Your data",
            answer: format!("{rows} rows in {} tables, with no lab checks loaded.", p.tables.len()),
            confidence: Confidence {
                level: "low",
                reason: "No certified standards or blanks are loaded, so the lab's accuracy is not checked.".into(),
            },
            next: "Send certified standards and blanks with every assay batch, and load them as qaqc.".into(),
            source: "E3 QA/QC rules: nothing to check yet".into(),
            working: "/data?tab=quality",
            inputs: &["qaqc"],
        }
    } else {
        Step {
            title: "Your data",
            answer: format!(
                "{rows} rows in {} tables, with {fails} failed lab checks.",
                p.tables.len()
            ),
            confidence: Confidence {
                level: match fails {
                    0 => "good",
                    1..=3 => "fair",
                    _ => "low",
                },
                reason: if fails == 0 {
                    "Every certified standard and blank passed, so the assays can be used as they are."
                    .into()
                } else {
                    format!("{fails} standard or blank results failed. Assays in those batches may be off until they are re-run.")
                },
            },
            next: if fails == 0 {
                "Load the next batch of assays.".into()
            } else {
                "Ask the lab to re-assay the failed batches, then reload them.".into()
            },
            source: "E3 QA/QC rules on the tenement's standards, blanks and duplicates".into(),
            working: "/data?tab=quality",
            inputs: &["qaqc"],
        }
    };
    // Step 3: how much gold, with its range.
    let model = p.model();
    // shortcut: the ounce range is rebuilt on each page (pages take 60–150 ms on the
    // 23-hole sample, 13 Dec 2026); cache it beside the model when client projects slow pages.
    let (low, mid, high, runs) = ounces(p);
    let spread = high / low.max(1.0);
    let disc = discovery::run(p, &discovery::Settings::from(&empty));
    let collars = discovery::collars(p);
    let untested = disc.as_ref().map_or(0, |r| {
        r.targets
            .iter()
            .filter(|t| !discovery::tested(&collars, t.x, t.y))
            .count()
    });
    let holes = p.drilling().holes.len();
    let there = Step {
        title: "What is there",
        answer: format!(
            "About {} oz of gold. There is a 9 in 10 chance of at least {} oz and a 1 in 10 chance of more than {} oz.{}",
            crate::svg::short(mid), crate::svg::short(low), crate::svg::short(high),
            choose_page::class_sentence(p)
        ),
        confidence: Confidence {
            level: match spread {
                s if s < 1.5 => "good",
                s if s < 3.0 => "fair",
                _ => "low",
            },
            reason: format!(
                "From {holes} drill holes, the high case is {spread:.1} times the low case.{}",
                if model.density.is_none() { format!(" {}", exploration::NO_DENSITY) } else { String::new() }
            ),
        },
        next: {
            let spot = exploration::where_next(&model, 0.5, 2.6, 1);
            let first = spot.first().map_or("Drill between the holes to narrow the range.".to_string(), |s| format!(
                "Drill first at {:.0} E, {:.0} N: the blocks under it are the closest call at the cut-off, with the most gold at stake.",
                s.x, s.y
            ));
            if untested > 0 {
                format!("{first} Then drill the {untested} ranked targets that no hole has tested yet.")
            } else {
                first
            }
        },
        source: format!("E9 volumetric Monte Carlo over {} realisations of the block model at a 0.5 g/t cut-off", runs),
        working: "/exploration",
        inputs: &["collars", "surveys", "assays"],
    };
    // Step 4: which plant route, and how sure.
    let (rs, tests, ranked) = routes(p);
    let live: Vec<_> = ranked.iter().filter(|v| v.excluded.is_none()).collect();
    let process = match live.as_slice() {
        [best, rest @ ..] => {
            // Routes rank on score: margin after capital and the no-cyanide weight.
            let gap = rest.first().map_or(f64::INFINITY, |s| best.score - s.score);
            Step {
                title: "How to process it",
                answer: format!(
                    "Use {}. It should recover about {:.0}% of the gold and clear US${:.0} a tonne after operating cost.",
                    best.route.name, best.recovery * 100.0, best.net_per_tonne
                ),
                confidence: {
                    let beats = format!(
                        "It leads the next route{} by US${:.0} a tonne once capital is counted",
                        rest.first().map_or(String::new(), |s| format!(" ({})", s.route.short)),
                        gap.min(9999.0)
                    );
                    match &tests {
                        // Only testwork earns "good", and only on enough samples to show the spread.
                        Some(MeanTests { n, .. }) => Confidence {
                            level: match (gap >= 10.0, *n >= 10) {
                                (true, true) => "good",
                                (true, false) => "fair",
                                _ => "low",
                            },
                            reason: format!("Measured by diagnostic leach on {n} samples. {beats}."),
                        },
                        None => Confidence {
                            level: if gap >= 10.0 { "fair" } else { "low" },
                            reason: format!("{beats}, but where the gold sits in the ore (sulphides, gravity gold, preg-robbing) is assumed, not measured."),
                        },
                    }
                },
                next: match &tests {
                    Some(MeanTests { n, .. }) if *n < 10 => "Test more samples across the ore types so the spread shows, then load them as ore tests.".into(),
                    Some(_) => "Confirm the route with a bulk sample through a pilot plant before you design the plant.".into(),
                    None => "Send drill core for a diagnostic leach and a gravity test, then load the results as ore tests in step 2.".into(),
                },
                source: format!("E17 route selection over six gold routes at US${:.0}/oz", rs.price),
                working: "/processing?tab=route",
                inputs: &["ore_tests", "settings:route"],
            }
        }
        [] => Step {
            title: "How to process it",
            answer: "No gold route suits this ore profile.".into(),
            confidence: Confidence {
                level: "low",
                reason: "Every route was screened out.".into(),
            },
            next: "Check the ore profile on the route tab.".into(),
            source: "E17 route selection".into(),
            working: "/processing?tab=route",
            inputs: &["ore_tests", "settings:route"],
        },
    };
    let mut process = process;
    let (weighed, elsewhere) =
        choose_page::gold_sentence(&choose_page::Choice::from(&p.saved("method")), &ranked);
    process.answer.push_str(&weighed);
    if elsewhere {
        process.confidence.level = match process.confidence.level {
            "good" => "fair",
            _ => "low",
        };
    }
    // Step 5: the money, and the call.
    let (chosen, gs) = valued_route(p);
    let ran = chosen
        .as_ref()
        .filter(|_| holes >= MIN_HOLES)
        .and_then(|v| processing::run(p, &gs).ok().map(|o| (v, o)));
    // Step 4's next lab test, valued on step 5's futures (E43).
    let tests_plan = ran
        .as_ref()
        .and_then(|(v, o)| testwork::plan_on(p, &rs, &gs, &v.route, o));
    let test = tests_plan.as_ref().and_then(|t| t.best());
    match (&tests_plan, test) {
        (_, Some(t)) => {
            process.next = t.sentence();
            process.source.push_str(&format!("; {} on step 5's futures", testwork::ENGINE));
        }
        (Some(_), None) => process.next.push_str(
            " No lab test pays for itself at these costs. A study still needs the scoping set on 2 composites of each ore type: head assay, diagnostic leach, GRG, PRI, bottle roll and Bond work index.",
        ),
        (None, None) => {}
    }
    let valued = ran.map(|(_, o)| o).and_then(|o| {
        let deck = processing::deck_sentence(&o);
        // The futures on their own ore (E43's draws), when the planner ran.
        let npvs = tests_plan.as_ref().map_or(o.npvs, |t| t.route_npvs.clone());
        economics::summarise(&npvs).map(|s| (s, npvs, o.pit, deck))
    });
    let worth = match valued {
        Some((s, npvs, pit, deck)) => {
            let n = npvs.len();
            let (mut call, mut next) = match s.p_positive {
                x if x >= gs.go => ("Go", "Start a feasibility study: firm up capital with quotes and the price with a hedge plan.".to_string()),
                x if x >= 0.5 => ("Test more before you commit", match test {
                    Some(t) => format!("Do the testwork in step 4 first. {}", t.sentence()),
                    None => "Do the drilling in step 3 first; it narrows the range most.".to_string(),
                }),
                _ => ("Walk away", "Stop spending here and test the next target from step 1.".to_string()),
            };
            let d = drilling(p, &gs, &npvs);
            let drill = match &d {
                Some(d) if d.evsi.value > d.cost => {
                    // The holes pay for themselves: drilling is the call.
                    call = "Drill before you commit";
                    next = format!(
                        "Drill {:.0} more holes of {:.0} m across the deposit, load the assays in step 3, and look again.",
                        gs.holes, gs.hole_m
                    );
                    // A lab test that nets more than the holes goes first.
                    if let Some(t) = test.filter(|t| t.net() > d.evsi.value - d.cost) {
                        next = format!("{} Then {}", t.sentence(), next.to_lowercase());
                    }
                    format!(
                        " More drilling is worth at most {}. {:.0} holes would add about {}, more than their cost of {}.",
                        processing::money(d.evpi), gs.holes, processing::money(d.evsi.value), processing::money(d.cost)
                    )
                }
                Some(d) => {
                    if s.p_positive >= 0.5 && s.p_positive < gs.go {
                        next = match test {
                            Some(t) => format!("Do the testwork in step 4 first; drilling would not pay for itself here. {}", t.sentence()),
                            None => "Neither more drilling nor a lab test would pay for itself here, so decide on what is known now.".into(),
                        };
                    }
                    format!(
                        " More drilling is worth at most {}. {:.0} holes would add about {} against their cost of {}, so they are not worth drilling.",
                        processing::money(d.evpi), gs.holes, processing::money(d.evsi.value), processing::money(d.cost)
                    )
                }
                None => String::new(),
            };
            Step {
                title: "Is it worth it",
                answer: format!(
                    "{call}. The middle case is worth {} today, and {:.0}% of {n} simulated futures make money. {deck}{drill}{}",
                    processing::money(s.p50), s.p_positive * 100.0,
                    pit.map_or(String::new(), |x| format!(" {}", x.sentence()))
                ),
                confidence: Confidence {
                    level: match s.p_positive {
                        x if x >= 0.9 => "good",
                        x if x >= 0.6 => "fair",
                        _ => "low",
                    },
                    reason: format!("The worst tenth of futures average {}.", processing::money(s.cvar10)),
                },
                next,
                source: format!(
                    "E14 and E15 pit (screening) and E24 cash flow with royalty and tax, run on every realisation of the deposit with an uncertain gold price (E23){}{}",
                    chosen.as_ref().map_or(String::new(), |v| format!(
                        ", on step 4's route ({}, {:.0}% recovery{})",
                        v.route.short,
                        v.recovery * 100.0,
                        if tests_plan.is_some() {
                            " on the middle ore; each future draws its own sulphide share, GRG and PRI (E43)"
                        } else {
                            ""
                        }
                    )),
                    d.map_or(String::new(), |d| format!(
                        "; {}: regression on the new holes' mean grade, R² {:.2}",
                        voi::ENGINE, d.evsi.r2[0]
                    ))
                ),
                working: "/processing",
                inputs: &["collars", "surveys", "assays", "ore_tests", "settings:route", "settings:gold"],
            }
        }
        None => Step {
            title: "Is it worth it",
            answer: if chosen.is_none() {
                "Not yet known: no gold route suits this ore, so there is no plant to value.".into()
            } else if (1..MIN_HOLES).contains(&holes) {
                format!(
                    "Not yet known: {} cannot size a deposit, so there is nothing to value.",
                    plural(holes, "drill hole")
                )
            } else {
                "Not yet known: the estimate has no tonnes above the cut-off.".into()
            },
            confidence: Confidence {
                level: "low",
                reason: "There is nothing to value yet.".into(),
            },
            next: if chosen.is_none() {
                "Find a route in step 4 first."
            } else {
                "Finish step 3 first."
            }
            .into(),
            source: "E24 cash flow with royalty and tax".into(),
            working: "/processing",
            inputs: &[
                "collars",
                "surveys",
                "assays",
                "ore_tests",
                "settings:route",
                "settings:gold",
            ],
        },
    };
    // Nothing drilled yet: the soil says where the first hole goes.
    let there = if holes >= MIN_HOLES {
        there
    } else if holes > 0 {
        first_holes(p, holes)
    } else {
        let best = disc.as_ref().and_then(|r| discovery::strongest(&r.targets));
        let quiet = disc.as_ref().is_some_and(|r| r.quiet());
        Step {
            title: "What is there",
            answer: format!(
                "Not drilled yet, so nothing is known below the surface.{}",
                best.map_or(String::new(), |t| format!(
                    " The soil and the other layers rank {} targets; the strongest is at {:.0} E, {:.0} N.",
                    disc.as_ref().map_or(0, |r| r.targets.len()),
                    t.x,
                    t.y
                ))
            ),
            confidence: Confidence {
                level: "low",
                reason: "No hole has reached the rock yet.".into(),
            },
            next: match best {
                _ if quiet => "The soil holds no gold signal (E38): stop sampling here. Drop the licence, or test the ground another way.".into(),
                Some(t) => format!("Drill the strongest target first: collar a hole at {:.0} E, {:.0} N, then load its collar, survey and assays in step 2.", t.x, t.y),
                None => "Sample the soil over the cell with step 1's field plan, then drill the best anomaly.".into(),
            },
            source: "E5 targets from the Discovery centre's evidence layers".into(),
            working: "/discovery",
            inputs: &["soil", "geophysics"],
        }
    };
    let mut steps = vec![where_to_test(), data_step, there, process, worth];
    cap_the_call(&mut steps);
    steps
}

/// The means of the loaded ore tests, and how many rows they come from.
pub(crate) struct MeanTests {
    pub diag: route::Diagnostic,
    /// Gravity-recoverable gold, %.
    pub grg: Option<f64>,
    pub pri: Option<f64>,
    pub n: usize,
}
pub(crate) type OreTests = Option<MeanTests>;

/// Step 4's routes, ranked, with the route settings and any ore tests.
pub(crate) fn routes(p: &Project) -> (route_page::Settings, OreTests, Vec<route::Verdict>) {
    routes_with(p, route_page::Settings::for_project(p, &p.saved("route")))
}

/// [`routes`] on these route settings.
pub(crate) fn routes_with(
    p: &Project,
    rs: route_page::Settings,
) -> (route_page::Settings, OreTests, Vec<route::Verdict>) {
    let tests = ore_tests(p);
    let ore = measured_ore(&rs.ore, tests.as_ref());
    let ranked = route::select_measured(&ore, tests.as_ref().map(|t| &t.diag), rs.price, rs.social);
    (rs, tests, ranked)
}

/// The ore profile with the measured gravity and preg-robbing results in it.
pub(crate) fn measured_ore(o: &route::OreProfile, tests: Option<&MeanTests>) -> route::OreProfile {
    let mut ore = *o;
    if let Some(t) = tests {
        if let Some(g) = t.grg {
            ore.grg = (g / 100.0).clamp(0.0, 1.0);
        }
        if let Some(x) = t.pri {
            ore.pri = x;
        }
    }
    ore
}

/// Step 5 values the plant step 4 picks: its recovery, and its costs and
/// payability against the gravity + CIL plant the gold page models.
pub(crate) fn valued_route(p: &Project) -> (Option<route::Verdict>, processing::Settings) {
    valued_route_with(p, route_page::Settings::for_project(p, &p.saved("route")))
}

/// [`valued_route`] on these route settings.
pub(crate) fn valued_route_with(
    p: &Project,
    rs: route_page::Settings,
) -> (Option<route::Verdict>, processing::Settings) {
    let mut gs = processing::Settings::for_project(p, &p.saved("gold"));
    let v = routes_with(p, rs)
        .2
        .into_iter()
        .find(|v| v.excluded.is_none());
    if let Some(v) = &v {
        let base = route::ROUTES
            .iter()
            .find(|r| r.key == route::RouteKey::Gcil)
            .expect("gravity + CIL is a route");
        gs.recovery = Some(v.recovery);
        reprice(&mut gs, base, &v.route);
    }
    (v, gs)
}

/// Move the gold page's costs and payability from plant `from` to plant `to`.
pub(crate) fn reprice(gs: &mut processing::Settings, from: &route::Route, to: &route::Route) {
    gs.payable *= to.payability / from.payability;
    gs.opex_t += to.opex - from.opex;
    gs.capex_m += (to.capex_per_tpa - from.capex_per_tpa) * gs.plant.tonnes_per_year / 1e6;
}

/// Step 5's NPVs for `chosen` on outcome `o`: each future on its own ore
/// (E43's draws), or with the ore fixed when there is no plan.
pub(crate) fn ore_npvs(
    p: &Project,
    gs: &processing::Settings,
    chosen: &route::Route,
    o: &processing::Outcome,
) -> Vec<f64> {
    let rs = route_page::Settings::for_project(p, &p.saved("route"));
    testwork::plan_on(p, &rs, gs, chosen, o).map_or_else(|| o.npvs.clone(), |t| t.route_npvs)
}

/// What a drilling programme is worth to the step 5 call (E7).
#[derive(Debug)]
pub struct Drilling {
    pub evpi: f64,
    pub evsi: voi::Evsi,
    pub cost: f64,
}

/// Value the programme in `s` against the two actions "build" (NPV of run r)
/// and "walk away" (0). The new holes tell us run r's mean grade, with noise.
/// "1 drill hole", "2 drill holes".
/// Step 3's gold range: P90, P50 and P10 ounces (low, middle, high), and
/// how many realisations they come from.
pub fn ounces(p: &Project) -> (f64, f64, f64, usize) {
    let reals = exploration::realisations(&p.model(), 0.5, 2.6, 0.08, 0.15);
    let mut oz: Vec<f64> = reals.iter().map(|r| r.metal / GRAMS_PER_TROY_OZ).collect();
    oz.sort_by(f64::total_cmp);
    let pc = |q: f64| {
        if oz.is_empty() {
            0.0
        } else {
            percentile(&oz, q)
        }
    };
    (pc(0.1), pc(0.5), pc(0.9), oz.len())
}

fn plural(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// Step 3 with too few holes for an estimate: the best intercept, and where
/// to step out from it.
fn first_holes(p: &Project, holes: usize) -> Step {
    let d = p.drilling();
    // Exploration's defaults: 0.5 g/t, at most 2 m of waste inside, 2 m long.
    let best = d
        .holes
        .iter()
        .flat_map(|h| {
            mine_deck_engines::estimate::intercepts(&h.intervals, 0.5, 2.0, 2.0)
                .into_iter()
                .map(move |i| (h.id.as_str(), i))
        })
        // The most gold-metres; on a tie, the first hole drilled.
        .reduce(|a, b| {
            if b.1.grade * b.1.length() > a.1.grade * a.1.length() {
                b
            } else {
                a
            }
        });
    let (answer, next) = match &best {
        Some((id, i)) => (
            format!(
                "{id} cut {:.0} m at {:.1} g/t gold from {:.0} m. {} cannot size a deposit yet.",
                i.length(),
                i.grade,
                i.from,
                plural(holes, "hole")
            ),
            format!("Step out from {id}: drill one hole along the soil anomaly and one across it, to see how far the grade carries, then load them in step 2."),
        ),
        None => (
            format!("{} drilled, with no 2 m stretch above 0.5 g/t gold.", plural(holes, "hole")),
            "Drill the next soil target that no hole has tested, then load it in step 2.".into(),
        ),
    };
    Step {
        title: "What is there",
        answer,
        confidence: Confidence {
            level: "low",
            reason: format!(
                "An estimate needs at least {MIN_HOLES} holes, to see how far the grade carries in two directions."
            ),
        },
        next,
        source: "Exploration intercepts at 0.5 g/t, with at most 2 m of waste inside".into(),
        working: "/exploration",
        inputs: &["collars", "surveys", "assays"],
    }
}

pub fn drilling(p: &Project, s: &processing::Settings, npvs: &[f64]) -> Option<Drilling> {
    if s.source != "estimate" {
        return None;
    }
    let m = p.model_with(s.method);
    let reals = exploration::realisations(&m, s.cutoff, 2.6, 0.08, 0.15);
    let g = &m.composite_grades;
    if reals.len() != npvs.len() || g.len() < 2 {
        return None;
    }
    let mean = g.iter().sum::<f64>() / g.len() as f64;
    let sd = (g.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (g.len() - 1) as f64).sqrt();
    // shortcut: new composites count as independent, so the signal is too sharp; upgrade to a kriging update once holes are sited.
    let noise = sd / (s.holes * s.hole_m / project::COMPOSITE_M).sqrt();
    let signal: Vec<f64> = reals
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut rng = Realisation {
                index: i as u32,
                seed: exploration::SEED,
            }
            .stream("E7 new holes");
            r.grade + noise * rng.next_normal()
        })
        .collect();
    let values: Vec<Vec<f64>> = npvs.iter().map(|&v| vec![v, 0.0]).collect();
    Some(Drilling {
        evpi: voi::evpi(&values),
        evsi: voi::evsi(&values, &signal)?,
        cost: s.holes * s.hole_m * s.drill_usd_m,
    })
}

const LEVELS: [&str; 3] = ["low", "fair", "good"];

fn rank(l: &str) -> usize {
    LEVELS.iter().position(|x| *x == l).unwrap_or(0)
}

/// The weakest step under the call, as a step number (2 to 4): those steps
/// all describe the same ground, so the call is no surer than it.
pub fn weakest(steps: &[Step]) -> Option<usize> {
    steps
        .get(1..4)?
        .iter()
        .enumerate()
        .min_by_key(|(_, s)| rank(s.confidence.level))
        .map(|(i, _)| i + 2)
}

/// The call can be no surer than the weakest step under it. A low step turns
/// "Go" into "Test more".
fn cap_the_call(steps: &mut [Step]) {
    let Some(i) = weakest(steps) else {
        return;
    };
    let weak = steps[i - 1].title;
    let w = rank(steps[i - 1].confidence.level);
    let fix = steps[i - 1].next.to_lowercase();
    let call = &mut steps[4];
    if rank(call.confidence.level) <= w {
        return;
    }
    call.confidence.level = LEVELS[w];
    call.confidence.reason = format!(
        "{} No surer than step {i}, \"{}\", the weakest under it.",
        call.confidence.reason, weak
    );
    if w == 0 {
        if let Some(rest) = call.answer.strip_prefix("Go.") {
            call.answer = format!("Promising, but test more before you commit.{rest}");
            call.next = format!("Fix step {i} first: {fix}");
        }
    }
}

/// Where a step's numbers come from: public data, the user's own tables, the
/// demo tenement, or nothing loaded at all (an assumed profile).
pub fn basis(p: &Project, inputs: &[&str]) -> &'static str {
    if inputs.is_empty() {
        return "public data";
    }
    // "settings:gold" is the settings saved from one page, which only the user can save.
    let page = |t: &str| {
        t.strip_prefix("settings:")
            .map(|pg| !p.saved(pg).is_empty())
    };
    let has = |t: &&str| page(t).unwrap_or_else(|| p.table(t).is_some_and(|t| !t.rows.is_empty()));
    let yours = inputs
        .iter()
        .filter(|t| has(t) && (page(t).is_some() || p.is_yours(t)))
        .count();
    match yours {
        n if n == inputs.len() => "your data",
        0 if !inputs.iter().any(has) => "assumed",
        // The sample district's own tables are simulated and scored; the rest are invented.
        0 if inputs
            .iter()
            .filter(|t| has(t))
            .all(|t| crate::sample::TABLES.contains(t)) =>
        {
            "sample data"
        }
        0 => "demo data",
        _ => "partly yours",
    }
}

/// One `ore_tests` row: its diagnostic leach, and its gravity (GRG, %) and
/// preg-robbing index when the row has them.
pub(crate) struct OreTest {
    pub diag: route::Diagnostic,
    pub grg: Option<f64>,
    pub pri: Option<f64>,
}

/// Every `ore_tests` row whose five leach stages parse.
pub(crate) fn ore_test_rows(p: &Project) -> Vec<OreTest> {
    let Some(t) = p.table("ore_tests") else {
        return Vec::new();
    };
    let Some(cols) = ["direct", "preg_robbed", "carbonate", "sulphide", "locked"]
        .iter()
        .map(|c| t.col(c))
        .collect::<Option<Vec<usize>>>()
    else {
        return Vec::new();
    };
    let v = |r: &[String], c: usize| {
        r.get(c)
            .and_then(|x| crate::store::num(x))
            .filter(|x| *x >= 0.0)
    };
    t.rows
        .iter()
        .filter_map(|r| {
            let x: Vec<f64> = cols.iter().map(|&c| v(r, c)).collect::<Option<_>>()?;
            Some(OreTest {
                diag: route::Diagnostic {
                    direct: x[0],
                    preg_robbed: x[1],
                    carbonate: x[2],
                    sulphide: x[3],
                    locked: x[4],
                },
                grg: t.col("grg").and_then(|c| v(r, c)),
                pri: t.col("pri").and_then(|c| v(r, c)),
            })
        })
        .collect()
}

/// The mean of `xs`, or None when it is empty.
fn mean(xs: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = xs.fold((0.0, 0), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}

/// The mean diagnostic leach, gravity and preg-robbing result over the
/// `ore_tests` rows that parse, and how many rows that was.
fn ore_tests(p: &Project) -> OreTests {
    let rows = ore_test_rows(p);
    let m = |f: fn(&route::Diagnostic) -> f64| mean(rows.iter().map(|r| f(&r.diag))).unwrap_or(0.0);
    (!rows.is_empty()).then(|| MeanTests {
        diag: route::Diagnostic {
            direct: m(|d| d.direct),
            preg_robbed: m(|d| d.preg_robbed),
            carbonate: m(|d| d.carbonate),
            sulphide: m(|d| d.sulphide),
            locked: m(|d| d.locked),
        },
        grg: mean(rows.iter().filter_map(|r| r.grg)),
        pri: mean(rows.iter().filter_map(|r| r.pri)),
        n: rows.len(),
    })
}

/// Every input the deck reads, and whether it is the user's, the sample district's, invented or missing.
fn checklist(p: &Project) -> Markup {
    html! {
        table.t {
            thead { tr { th { "Input" } th { "Used by" } th { "Now" } th {} } }
            tbody {
                @for (t, cols, used) in data::INPUTS {
                    @let state = match p.table(t) {
                        Some(x) if !x.rows.is_empty() => if p.is_yours(t) { "yours" } else if crate::sample::TABLES.contains(&t) { "sample" } else { "invented" },
                        _ => "not loaded",
                    };
                    tr {
                        td style="white-space:normal" { b { (t) } br; span.small.muted { (cols) } }
                        td { (used) }
                        td { span class={ "pill " (match state { "yours" | "sample" => "pass", "invented" => "warn", _ => "fail" }) } { (state) } }
                        td { a href={ "/data?tab=import&name=" (t) } { "Load" } }
                    }
                }
            }
        }
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let ree = q.get("c").is_some_and(|c| c == "ree");
    if place::front(p) {
        return place::deck(p, ree);
    }
    let steps = if ree { ree_steps(p) } else { steps(p) };
    html! {
        style { (PreEscaped(space::CSS)) (PreEscaped(place::CSS)) }
        (crate::overview::hero(p, ree, &steps))
        @if p.demo {
            h1 { "The sample district" }
            p.lede { "Step 1 is a real spot. Steps 2 to 5 run on a simulated district that is not at that spot or anywhere else. Its gold and rare-earth clay are scored; its mine returns are invented." }
            form.inline method="post" action="/company" {
                input type="hidden" name="to" value={ "/?c=" (if ree { "ree" } else { "gold" }) };
                button { "← Back to your company" }
            }
        } @else {
            h1 { "Your five steps" }
            p.lede { "Step 1 is from public data. The other steps use the data you have loaded." }
        }
        nav.tabs {
            a href="/?c=gold" class=[(!ree).then_some("on")] { "Gold" }
            a href="/?c=ree" class=[ree.then_some("on")] { "Rare earths" }
        }
        div.journey {
            @for (i, s) in steps.iter().enumerate() {
                section.card.step {
                    div.row style="justify-content:space-between" {
                        h2 style="margin:0" { (i + 1) ". " (s.title) }
                        span.small.muted { (basis(p, s.inputs)) }
                    }
                    p.answer { (s.answer) }
                    p {
                        span class={ "pill " (match s.confidence.level { "good" => "pass", "fair" => "warn", _ => "fail" }) } { "Confidence: " (s.confidence.level) }
                        " " (s.confidence.reason)
                    }
                    p { b { "Next: " } (s.next) }
                    @if i == 0 {
                        @let c = if ree { "ree" } else { "gold" };
                        p.small { "Field plan for this cell: " a href={ "/field-plan.csv?c=" (c) } { "CSV for the lab and the deck" } " · " a href={ "/field-plan.gpx?c=" (c) } { "GPX for a handheld GPS" } }
                    }
                    @if !ree && s.answer.starts_with("Not drilled yet") && crate::field::origin(p).is_some() {
                        p.small { "Next field work: " a href="/field-plan.csv?c=next" { "infill soil samples as CSV" } " · " a href="/field-plan.gpx?c=next" { "GPX with the infill and the first hole" } }
                    }
                    p.small.muted { "Source: " (s.source) ". " a href=(s.working) { "See the working →" } }
                    @if s.title == "Your data" { (checklist(p)) }
                    @if i == 4 {
                        p.small { a href={ "/pack" (if ree { "?c=ree" } else { "" }) } { "The decision pack: the call, its gaps and the data room on one page →" } }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Triang forest reserve covers a cell the gold model ranks near the
    /// top. Made the best for each commodity, it must still be passed over.
    #[test]
    fn step_one_passes_over_a_cell_in_a_mapped_reserve() {
        let m = peninsula::model();
        let (lon, lat) = (102.112, 2.912);
        let k = (0..m.cells.len())
            .find(|&k| (m.cells[k].lon - lon).abs() < 0.01 && (m.cells[k].lat - lat).abs() < 0.01)
            .expect("the Triang cell");
        assert!(open_ground::no_go(m.cells[k].i, m.cells[k].j));
        let mut rank = vec![0.5; m.cells.len()];
        rank[k] = 0.0;
        let none: Vec<(f64, f64)> = vec![peninsula::km(0.0, 0.0)];
        let (got, _, _) = pick(&m.cells, &rank, &open_cells(m), &none, 0.0).unwrap();
        assert_ne!(got, k, "gold picked a reserve");
        let mut sc = vec![0.1; m.cells.len()];
        sc[k] = 1.0;
        assert_ne!(ree_best(m, &sc), Some(k), "rare earths picked a reserve");
    }

    #[test]
    fn the_level_words_follow_the_chance() {
        assert_eq!(level(0.0381), "fair");
        assert_eq!(level(0.005), "good");
        assert_eq!(level(0.196), "low");
    }

    #[test]
    fn every_step_gives_an_answer_a_confidence_and_a_next_action() {
        let s = steps(&Project::demo());
        let titles: Vec<_> = s.iter().map(|s| s.title).collect();
        assert_eq!(
            titles,
            [
                "Where to test",
                "Your data",
                "What is there",
                "How to process it",
                "Is it worth it"
            ]
        );
        for s in &s {
            assert!(!s.answer.is_empty(), "{}", s.title);
            assert!(
                ["good", "fair", "low"].contains(&s.confidence.level),
                "{}",
                s.title
            );
            assert!(!s.confidence.reason.is_empty(), "{}", s.title);
            assert!(!s.next.is_empty(), "{}", s.title);
            assert!(!s.source.is_empty(), "{}: no source", s.title);
            assert!(s.working.starts_with('/'), "{}", s.title);
        }
        // Step 1 runs on real public data; the rest on the sample district.
        let p = Project::demo();
        let basis: Vec<_> = s.iter().map(|s| basis(&p, s.inputs)).collect();
        assert_eq!(
            basis,
            [
                "public data",
                "sample data",
                "sample data",
                "assumed",
                "sample data"
            ]
        );
    }

    #[test]
    fn labels_follow_whose_data_it_is() {
        let mut p = Project::demo();
        for t in ["collars", "surveys", "assays"] {
            let csv = p.table(t).unwrap().to_csv();
            crate::data::import(&mut p, t, "replace", &csv).unwrap();
        }
        let s = steps(&p);
        assert_eq!(basis(&p, s[2].inputs), "your data");
        assert_eq!(basis(&p, s[1].inputs), "sample data");
        assert_eq!(basis(&p, &["ree_auger"]), "sample data");
        assert_eq!(basis(&p, &["monthly_returns"]), "demo data");
        assert_eq!(basis(&p, &["assays", "qaqc"]), "partly yours");
        let h = page(&p, &HashMap::new()).into_string();
        assert!(h.contains("yours") && h.contains("not loaded"), "{h}");
        // The input list: every table the journey reads is the district's.
        let list = checklist(&p).into_string();
        assert!(
            list.contains(">sample<") && !list.contains(">invented<"),
            "{list}"
        );
    }

    #[test]
    fn measured_ore_tests_drive_the_route() {
        let mut p = Project::demo();
        let before = steps(&p).remove(3);
        // Half the gold sits in sulphides: direct cyanide cannot be the answer.
        let csv = "sample_id,direct,preg_robbed,carbonate,sulphide,locked,grg\n\
                   MT1,30,5,3,55,7,10\nMT2,32,4,4,53,7,12\nMT3,28,6,3,56,7,8\n";
        crate::data::import(&mut p, "ore_tests", "replace", csv).unwrap();
        let after = steps(&p).remove(3);
        assert_eq!(basis(&p, after.inputs), "partly yours");
        assert!(before.answer.contains("CIL"), "{}", before.answer);
        assert!(!after.answer.contains("CIL"), "{}", after.answer);
        assert!(
            after.confidence.reason.contains("3 samples"),
            "{}",
            after.confidence.reason
        );
        // The winner leads on score, so the lead it reports is never negative.
        assert!(
            !after.confidence.reason.contains("US$-"),
            "{}",
            after.confidence.reason
        );
    }

    /// The cut-offs were chosen after a first look, so the two lead areas must
    /// not hang on them: 12 settings, with the suture moved 10 km and 15 km.
    #[test]
    fn the_two_lead_areas_survive_other_cut_offs() {
        let m = peninsula::model();
        let lead = areas();
        for (worst, km) in m.worst.iter().zip(peninsula::SUTURE_TRIES_KM) {
            let mut same = 0;
            for (often, top) in m.often.iter().zip(peninsula::TOPS) {
                for share in [0.4, 0.5, 0.6, 0.8] {
                    let got = steady(&m.cells, &new_ground(m), worst, often, top, share);
                    let meets = |a: &Area| {
                        got.iter()
                            .take(2)
                            .any(|g| g.iter().any(|k| a.cells.contains(k)))
                    };
                    same += usize::from(meets(&lead[0]) && meets(&lead[1]));
                }
            }
            assert!(same >= 11, "{same} of 12 with the suture moved {km} km");
        }
    }

    #[test]
    fn step_one_names_both_areas_and_claims_no_gold() {
        let (lead, t, say) = (areas(), target(), where_to_test().answer);
        // Ikhmal's choice, 16 Dec 2026: the Pahang ground north-west of Kuala Lipis leads.
        assert_eq!(lead[0].states, ["Pahang", "Kelantan"]);
        assert_eq!(lead[1].states, ["Negeri Sembilan", "Melaka"]);
        for a in &lead[..2] {
            assert!(say.contains(&a.name()), "{} not in {say}", a.name());
        }
        assert!(say.contains("does not show that gold is there"), "{say}");
        assert!(say.contains("cannot say which area is better"), "{say}");
        // Malaysia is more than the peninsula: say why Borneo has no area here.
        assert!(say.contains("no better than guessing"), "{say}");
        // The claim itself: known gold there sits about halfway down the ranks.
        let r = borneo_ranks(peninsula::model());
        assert_eq!(r.len(), 3, "Tai Parit, Pejiru and Bukit Mantri");
        assert!(
            say.contains("The other 2 sit on ground unlike any it learned from"),
            "{say}"
        );
        let mean = r.iter().sum::<f64>() / r.len() as f64;
        assert!(
            mean > 0.4,
            "mean rank {mean}: it beats guessing in Borneo now"
        );
        assert!(!say.to_lowercase().contains("gold is likely"), "{say}");
        // The start cell is the lead area's best, so the field plan samples it.
        let c = &peninsula::model().cells[lead[0].start()];
        assert_eq!((c.i, c.j), (t.i, t.j));
        assert!(t.near_km >= NEW_KM && !open_ground::no_go(t.i, t.j));
    }

    /// Ground beside a known site is not new: no site's own cell counts.
    #[test]
    fn new_ground_keeps_away_from_every_listed_site() {
        let m = peninsula::model();
        let new = new_ground(m);
        assert!(new.iter().any(|&n| n));
        for s in m.sites.iter().chain(&m.east_sites) {
            let q = peninsula::km(s.lon, s.lat);
            for (c, _) in m.cells.iter().zip(&new).filter(|(_, &n)| n) {
                let p = peninsula::km(c.lon, c.lat);
                assert!((q.0 - p.0).hypot(q.1 - p.1) >= NEW_KM, "beside {}", s.name);
            }
        }
    }

    #[test]
    fn with_no_area_step_one_falls_back_to_the_best_cell_and_says_so() {
        let say = gold_answer(&[], &target_beyond(NEW_KM));
        assert!(
            say.contains("No ground holds up under every check"),
            "{say}"
        );
        assert!(say.contains("2.487°N 102.312°E"), "{say}");
    }

    /// A row of cells with one rule broken at a time: each break splits it.
    #[test]
    fn an_area_is_touching_ground_that_passes_every_check() {
        let cells: Vec<_> = (0..9)
            .map(|i| peninsula::Cell {
                i: 10 + i,
                j: 5,
                lon: 102.0,
                lat: 4.0,
                x: vec![],
                mag_missing: false,
                train: true,
            })
            .collect();
        let (open, worst, often) = (vec![true; 9], vec![0.01; 9], vec![0.9; 9]);
        let sizes = |open: &[bool], worst: &[f64], often: &[f64]| {
            let a = steady(&cells, open, worst, often, 0.05, 0.5);
            a.iter().map(Vec::len).collect::<Vec<_>>()
        };
        assert_eq!(sizes(&open, &worst, &often), [9]);
        let (mut o, mut w, mut f) = (open.clone(), worst.clone(), often.clone());
        (o[3], w[3], f[3]) = (false, 0.06, 0.4);
        assert_eq!(sizes(&o, &worst, &often), [5, 3], "closed ground");
        assert_eq!(sizes(&open, &w, &often), [5, 3], "the suture check");
        assert_eq!(sizes(&open, &worst, &f), [5, 3], "the share of refits");
        // Borneo has no refits: it never passes.
        assert!(sizes(&open, &[f64::NAN; 9], &[f64::NAN; 9]).is_empty());
    }

    #[test]
    fn the_fall_back_is_the_best_new_ground_in_all_of_malaysia() {
        let m = peninsula::model();
        let t = target_beyond(NEW_KM);
        assert!(t.near_km >= NEW_KM, "{} km from {}", t.near_km, t.near);
        // Every modelled cell counts, Sabah and Sarawak too, but only where the model applies.
        let all_km: Vec<_> = m
            .sites
            .iter()
            .chain(&m.east_sites)
            .map(|s| peninsula::km(s.lon, s.lat))
            .collect();
        let best = (0..m.cells.len())
            .filter(|&k| m.inside[k])
            .filter(|&k| {
                let p = peninsula::km(m.cells[k].lon, m.cells[k].lat);
                all_km
                    .iter()
                    .all(|q| (q.0 - p.0).hypot(q.1 - p.1) >= NEW_KM)
            })
            .map(|k| m.rank[k])
            .fold(f64::MAX, f64::min);
        assert_eq!(t.rank, best);
        // A wider ring must push the target further out, from Borneo's sites too.
        for ring in [25.0, 150.0] {
            let far = target_beyond(ring);
            let p = peninsula::km(far.lon, far.lat);
            let nearest = all_km
                .iter()
                .map(|q| (q.0 - p.0).hypot(q.1 - p.1))
                .fold(f64::MAX, f64::min);
            assert!(nearest >= ring, "{nearest} km from a site, ring {ring}");
            // The site named is the nearest of all, Sabah and Sarawak included.
            assert!(
                (nearest - far.near_km).abs() < 1e-9,
                "{} not nearest",
                far.near
            );
        }
    }

    #[test]
    fn the_pick_skips_ground_the_model_does_not_cover_or_a_site_already_holds() {
        let cell = |lon: f64, lat: f64, train: bool| peninsula::Cell {
            i: 0,
            j: 0,
            lon,
            lat,
            x: vec![],
            mag_missing: false,
            train,
        };
        // 0: best rank, outside the model's area. 1: in Sarawak, 1 km from a site.
        // 2 and 3: equal rank, Sarawak first, then the peninsula.
        let cells = [
            cell(102.0, 4.0, true),
            cell(110.0, 2.0, false),
            cell(111.0, 2.5, false),
            cell(103.0, 4.5, true),
        ];
        let rank = [0.0, 0.01, 0.05, 0.05];
        let inside = [false, true, true, true];
        let sites = [peninsula::km(110.0, 2.009)];
        let (k, s, d) = pick(&cells, &rank, &inside, &sites, NEW_KM).unwrap();
        assert_eq!((k, s), (3, 0), "{d}");
    }

    #[test]
    fn the_call_is_never_surer_than_its_weakest_step() {
        let s = steps(&Project::demo());
        let rank = |l: &str| {
            ["low", "fair", "good"]
                .iter()
                .position(|x| *x == l)
                .unwrap()
        };
        let weakest = s[1..4]
            .iter()
            .map(|s| rank(s.confidence.level))
            .min()
            .unwrap();
        assert!(
            rank(s[4].confidence.level) <= weakest,
            "{}",
            s[4].confidence.reason
        );
        if weakest == 0 {
            assert!(!s[4].answer.starts_with("Go"), "{}", s[4].answer);
        }
    }

    #[test]
    fn saved_settings_reach_the_journey() {
        let mut p = Project::demo();
        let before = steps(&p);
        let f = |pairs: &[(&str, &str)]| -> HashMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        p.save_settings("route", &f(&[("price", "1500")]));
        // Step 5 values step 4's route, so route settings reach it too.
        assert_eq!(basis(&p, steps(&p)[4].inputs), "partly yours");
        p.save_settings("gold", &f(&[("price", "900")]));
        let after = steps(&p);
        assert!(
            after[3].source.contains("US$1500/oz"),
            "{}",
            after[3].source
        );
        assert_ne!(before[4].answer, after[4].answer);
        assert_eq!(basis(&p, after[4].inputs), "partly yours");
    }

    #[test]
    fn ree_journey_walks_the_same_five_steps() {
        let p = Project::demo();
        let s = ree_steps(&p);
        let titles: Vec<_> = s.iter().map(|s| s.title).collect();
        let gold: Vec<_> = steps(&p).iter().map(|s| s.title).collect();
        assert_eq!(titles, gold);
        for st in &s {
            assert!(!st.answer.is_empty() && !st.next.is_empty() && !st.source.is_empty());
            assert!(["low", "fair", "good"].contains(&st.confidence.level));
        }
        // E36 ranks JMG's sites no better than a third of the peninsula, so step 1 stays low.
        assert_eq!(s[0].confidence.level, "low");
        assert!(s[0].source.contains("E36"), "{}", s[0].source);
        let t = ree_target().expect("gentle granite somewhere in Malaysia");
        let m = peninsula::model();
        let sc = ree_score::scores();
        let top = sc.iter().copied().fold(f64::MIN, f64::max);
        assert_eq!(sc[t.cell], top, "not the best score in Malaysia");
        let least = (0..m.cells.len())
            .filter(|&k| sc[k] == top)
            .map(|k| m.cells[k].x[2])
            .fold(f64::MAX, f64::min);
        assert_eq!(
            m.cells[t.cell].x[2], least,
            "ties not broken by least relief"
        );
        assert_eq!(t.fits, sc.iter().filter(|&&v| v >= ree_score::HIGH).count());
        assert_eq!(t.of, m.cells.len());
        assert!(
            s[0].answer
                .contains(&format!("{:.3}°N {:.3}°E", t.lat, t.lon)),
            "{}",
            s[0].answer
        );
        assert!(
            s[2].answer.contains("t of rare-earth oxide"),
            "{}",
            s[2].answer
        );
        assert!(s[3].answer.contains("SX stages"), "{}", s[3].answer);
        assert!(
            !s[3].confidence.reason.contains("up to 0%"),
            "{}",
            s[3].confidence.reason
        );
        assert!(s[4].answer.contains("breaks even"), "{}", s[4].answer);
    }

    #[test]
    fn in_situ_leaching_waits_for_the_groundwater_answer_on_the_method_page() {
        let mut p = Project::demo();
        let answers = |water: &str| {
            [
                ("forest", "no"),
                ("floor", "yes"),
                ("slopes", "yes"),
                ("water", water),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
        };
        p.save_settings("method", &answers("not known"));
        let s = ree_steps(&p);
        assert!(
            s[3].answer
                .contains("JMG allows in-situ leaching only above it"),
            "{}",
            s[3].answer
        );
        p.save_settings("method", &answers("yes"));
        let s = ree_steps(&p);
        assert!(!s[3].answer.contains("ruled out"), "{}", s[3].answer);
    }

    #[test]
    fn ree_step_5_costs_the_clay_by_the_method_step_4_picks() {
        let mut p = Project::demo();
        let p50 = |p: &Project, q: &[(&str, &str)]| {
            let q: HashMap<String, String> = q
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            ree_page::outlook(p, &q)
                .expect("clay")
                .summary
                .expect("npvs")
                .p50
        };
        // Equal weights pick heap leaching: Makuutu's US$12.40 a tonne.
        let s = ree_steps(&p);
        assert!(s[3].answer.contains("Use heap leaching") && s[4].source.contains("E13"));
        assert_eq!(p50(&p, &[]), p50(&p, &[("ropex", "12.4")]));
        // Weigh recovery 9 times everything else, and tank leaching wins at Penco's US$28.9.
        let judge = [("j1", "1/9"), ("j3", "1/9"), ("j5", "9")];
        p.save_settings(
            "method",
            &judge
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        assert!(
            ree_steps(&p)[3].answer.contains("Use tank leaching"),
            "{}",
            ree_steps(&p)[3].answer
        );
        assert_eq!(p50(&p, &[]), p50(&p, &[("ropex", "28.9")]));
        // A cost set on the page still wins.
        assert_ne!(p50(&p, &[("ropex", "5")]), p50(&p, &[]));
    }

    #[test]
    fn ree_steps_follow_the_auger_data_and_saved_settings() {
        let mut p = Project::demo();
        let before = ree_steps(&p);
        // A saved basket price reaches step 5, which then counts as partly yours.
        p.save_settings(
            "ree",
            &HashMap::from([("basket".to_string(), "15".to_string())]),
        );
        let after = ree_steps(&p);
        assert_ne!(before[4].answer, after[4].answer);
        assert_eq!(basis(&p, after[4].inputs), "partly yours");
        // Without auger samples, steps 2 to 5 have nothing to say yet.
        p.tables.retain(|t| t.name != ree_page::TABLE);
        p.touch();
        let none = ree_steps(&p);
        for st in &none[1..] {
            assert!(st.answer.starts_with("Not yet known"), "{}", st.answer);
            assert_eq!(st.confidence.level, "low");
        }
    }

    #[test]
    fn the_page_switches_between_gold_and_rare_earths() {
        let p = Project::demo();
        let at =
            |c: &str| page(&p, &HashMap::from([("c".to_string(), c.to_string())])).into_string();
        let (gold, ree) = (at("gold"), at("ree"));
        assert!(gold.contains("href=\"/?c=ree\""));
        assert!(ree.contains("href=\"/?c=gold\""));
        assert!(ree.contains("breaks even") && !gold.contains("breaks even"));
        // The checklist names the REE inputs too.
        assert!(gold.contains(ree_page::TABLE) && gold.contains(ree_page::D_TABLE));
    }

    /// A new area: step 1's soil plan comes back from the lab with one
    /// hotspot, and nothing else is loaded. The journey must point at the
    /// hotspot to drill, and claim no lab checks it does not have.
    #[test]
    fn a_new_area_goes_from_soil_to_the_first_hole() {
        let mut p = Project::demo();
        p.tables
            .retain(|t| !["collars", "surveys", "assays", "qaqc"].contains(&t.name.as_str()));
        let plan = crate::field::gold();
        let csv = plan.csv();
        let mut rows = csv.lines();
        let mut text = vec![rows.next().unwrap().to_string()];
        for (l, st) in rows.zip(&plan.stations) {
            let hot = (st.x - 2600.0).hypot(st.y - 1000.0) < 150.0;
            text.push(format!(
                "{},{},{}",
                l.trim_end_matches(','),
                if hot { 400 } else { 3 },
                if hot { 90 } else { 8 }
            ));
        }
        data::import(&mut p, "soil", "replace", &text.join("\n")).unwrap();
        assert!(p.is_yours("soil"));
        let s = steps(&p);
        assert_eq!(s[1].confidence.level, "low", "{}", s[1].confidence.reason);
        assert!(s[1].answer.contains("no lab checks"), "{}", s[1].answer);
        assert!(
            s[2].answer.starts_with("Not drilled yet"),
            "{}",
            s[2].answer
        );
        assert_eq!(s[2].confidence.level, "low");
        let r = discovery::run(&p, &discovery::Settings::from(&HashMap::new())).unwrap();
        let best = discovery::strongest(&r.targets).unwrap();
        // Discovery's own first target is the hotspot, not unsampled ground.
        let first = &r.targets[0];
        assert!(
            (first.x - 2600.0).hypot(first.y - 1000.0) < 300.0,
            "first target at {} {}",
            first.x,
            first.y
        );
        assert!(
            (best.x - 2600.0).hypot(best.y - 1000.0) < 300.0,
            "best target at {} {}",
            best.x,
            best.y
        );
        assert!(
            s[2].next
                .contains(&format!("{:.0} E, {:.0} N", best.x, best.y)),
            "{}",
            s[2].next
        );
    }

    #[test]
    fn step_three_names_the_best_spot_to_drill() {
        let p = Project::demo();
        let best = &exploration::where_next(&p.model(), 0.5, 2.6, 1)[0];
        let s = steps(&p);
        let at = format!("{:.0} E, {:.0} N", best.x, best.y);
        assert!(s[2].next.contains(&at), "{} lacks {at}", s[2].next);
    }

    #[test]
    fn step_five_values_the_route_step_four_picks() {
        let mut p = Project::demo();
        let (v, gs) = valued_route(&p);
        let v = v.expect("a route");
        let s = steps(&p);
        assert!(s[3].answer.contains(v.route.name), "{}", s[3].answer);
        assert_eq!(gs.recovery, Some(v.recovery));
        let on_route = processing::run(&p, &gs).unwrap().summary.unwrap().p50;
        let plain = processing::Settings::from(&p.saved("gold"));
        let off_route = processing::run(&p, &plain).unwrap().summary.unwrap().p50;
        assert!(
            (on_route - off_route).abs() > 1e6,
            "{on_route} vs {off_route}"
        );
        // Step 5 shows the route on each future's own ore (E43's draws).
        assert!(
            s[4].answer.contains(&processing::money(ranges(&p).1.p50)),
            "{}",
            s[4].answer
        );
        assert!(s[4].source.contains(v.route.short), "{}", s[4].source);
        // No cyanide on free-milling ore: no route survives, so there is no plant to value.
        let nocn = |sulph: &str| {
            HashMap::from([
                ("nocn".to_string(), "on".to_string()),
                ("sulph".to_string(), sulph.to_string()),
            ])
        };
        // (The sample's ore is fresh rock, where flotation reaches 63% at 30% in sulphides.)
        p.save_settings("route", &nocn("10"));
        assert!(valued_route(&p).0.is_none());
        let s = steps(&p);
        assert!(s[4].answer.starts_with("Not yet known"), "{}", s[4].answer);
        // On sulphide ore it moves step 4 to a concentrate, paid at 90%: step 5 follows.
        p.save_settings("route", &nocn("80"));
        let (v, gs) = valued_route(&p);
        let v = v.expect("a route");
        assert!(!v.route.cyanide, "{}", v.route.name);
        assert!(
            gs.payable < plain.payable * 0.95,
            "{} vs {}",
            gs.payable,
            plain.payable
        );
    }

    #[test]
    fn drilling_is_valued_against_its_cost() {
        let mut p = Project::demo();
        // At US$5,200/oz the sample pays in every run: no data can change the call.
        let q = HashMap::from([("price".to_string(), "5200".to_string())]);
        p.save_settings("gold", &q);
        let s = steps(&p);
        assert!(s[4].answer.contains("worth at most"), "{}", s[4].answer);
        let gs = processing::Settings::from(&q);
        let d = drilling(&p, &gs, &processing::run(&p, &gs).unwrap().npvs).unwrap();
        assert!(d.evpi < d.cost, "{} vs {}", d.evpi, d.cost);
        assert!(s[4].answer.contains("not worth"), "{}", s[4].answer);
        // At US$3,300/oz the pit's call is close (41% of runs pay), so drilling has value.
        let q = HashMap::from([("price".to_string(), "3300".to_string())]);
        p.save_settings("gold", &q);
        // Lab tests priced out of reach, so the holes come first.
        p.save_settings("route", &dear_tests());
        let gs = processing::Settings::from(&q);
        let d = drilling(&p, &gs, &processing::run(&p, &gs).unwrap().npvs).unwrap();
        assert!(d.evpi > 1e6, "evpi {}", d.evpi);
        assert!(
            d.evsi.value > 0.0 && d.evsi.value <= d.evpi + 3.0 * d.evsi.se,
            "{d:?}"
        );
        assert!(d.evsi.r2[0] > 0.1, "{:?}", d.evsi.r2);
        let s = steps(&p);
        assert!(
            s[4].answer.starts_with("Drill before you commit"),
            "{}",
            s[4].answer
        );
        assert!(
            s[4].next.starts_with("Drill 10 more holes"),
            "{}",
            s[4].next
        );
        assert!(s[4].source.contains("E7"), "{}", s[4].source);
    }

    /// Step 5's spread with the ore fixed, and the planner's for step 4's route.
    fn ranges(p: &Project) -> (economics::NpvSummary, economics::NpvSummary) {
        let (v, gs) = valued_route(p);
        let o = processing::run(p, &gs).unwrap();
        let rs = route_page::Settings::for_project(p, &p.saved("route"));
        let t = testwork::plan_on(p, &rs, &gs, &v.unwrap().route, &o).unwrap();
        (
            o.summary.unwrap(),
            economics::summarise(&t.route_npvs).unwrap(),
        )
    }

    #[test]
    fn untested_ore_widens_step_5s_range_and_step_5_shows_it() {
        let p = Project::demo();
        let (fixed, ore) = ranges(&p);
        assert!(
            ore.p10 - ore.p90 > fixed.p10 - fixed.p90,
            "{ore:?} against {fixed:?}"
        );
        let s = steps(&p);
        assert!(
            s[4].answer.contains(&processing::money(ore.p50)),
            "{}",
            s[4].answer
        );
        assert!(
            s[4].source.contains("draws its own sulphide share"),
            "{}",
            s[4].source
        );
        assert!(
            s[4].answer
                .contains(&format!("{:.0}% of 500", ore.p_positive * 100.0)),
            "{}",
            s[4].answer
        );
    }

    #[test]
    fn tight_ore_tests_bring_step_5_back_to_the_fixed_ore_range() {
        let mut p = Project::demo();
        let mut csv =
            String::from("sample_id,direct,preg_robbed,carbonate,sulphide,locked,grg,pri\n");
        for i in 0..30 {
            csv.push_str(&format!("T{i},{},4,3,{},3,25,0.2\n", 85 + i % 2, 5 - i % 2));
        }
        crate::data::import(&mut p, "ore_tests", "replace", &csv).unwrap();
        let (fixed, ore) = ranges(&p);
        assert!(
            (ore.p_positive - fixed.p_positive).abs() <= 0.02,
            "{} against {}",
            ore.p_positive,
            fixed.p_positive
        );
    }

    /// Route settings that price every lab test out of reach.
    fn dear_tests() -> HashMap<String, String> {
        testwork::Test::ALL
            .iter()
            .map(|t| (t.key().to_string(), "1000000000".to_string()))
            .collect()
    }

    #[test]
    fn step_4_names_the_lab_test_that_pays_and_step_5_says_test_first_only_then() {
        let mut p = Project::demo();
        let s = steps(&p);
        assert!(
            s[3].next.starts_with("Run 20 diagnostic leaches first"),
            "{}",
            s[3].next
        );
        assert!(s[3].source.contains("E43"), "{}", s[3].source);
        // The leaches net more than the holes here, so they come first.
        assert!(
            s[4].next.starts_with("Run 20 diagnostic leaches first")
                && s[4].next.contains("Then drill 10 more holes"),
            "{}",
            s[4].next
        );
        // With every lab test out of reach, the holes come first again.
        let mut q = Project::demo();
        q.save_settings("route", &dear_tests());
        let sq = steps(&q);
        assert!(
            sq[4].next.starts_with("Drill 10 more holes"),
            "{}",
            sq[4].next
        );
        // Dear holes: the call is "test more", and the lab test that pays comes first.
        p.save_settings(
            "gold",
            &HashMap::from([("drill_usd_m".to_string(), "5000".to_string())]),
        );
        let s = steps(&p);
        assert!(
            s[4].answer.starts_with("Test more before you commit"),
            "{}",
            s[4].answer
        );
        assert!(
            s[4].next.starts_with("Do the testwork in step 4 first"),
            "{}",
            s[4].next
        );
        assert!(
            s[4].next.contains("Run 20 diagnostic leaches"),
            "{}",
            s[4].next
        );
        p.save_settings("route", &dear_tests());
        let s = steps(&p);
        assert!(
            s[3].next.contains("No lab test pays for itself"),
            "{}",
            s[3].next
        );
        assert!(!s[3].source.contains("E43"), "{}", s[3].source);
        assert!(
            s[4].next
                .starts_with("Neither more drilling nor a lab test"),
            "{}",
            s[4].next
        );
    }

    #[test]
    fn the_page_shows_every_step_and_labels_the_sample() {
        let q = HashMap::from([("practice".to_string(), "1".to_string())]);
        let h = page(&Project::demo(), &q).into_string();
        for t in ["Where to test", "Is it worth it", "Next", "See the working"] {
            assert!(h.contains(t), "missing {t}");
        }
        assert!(h.contains("sample data"));
    }

    /// A new area's soil, then `n` holes 60 m apart that each cut 20 m at
    /// 2.5 g/t from 40 m.
    fn holes_on_soil(n: usize) -> Project {
        let mut p = Project::demo();
        p.tables
            .retain(|t| !["collars", "surveys", "assays", "qaqc"].contains(&t.name.as_str()));
        let plan = crate::field::gold();
        let csv = plan.csv();
        let mut rows = csv.lines();
        let mut text = vec![rows.next().unwrap().to_string()];
        for (l, st) in rows.zip(&plan.stations) {
            let hot = (st.x - 2600.0).hypot(st.y - 1000.0) < 150.0;
            text.push(format!(
                "{},{},{}",
                l.trim_end_matches(','),
                if hot { 400 } else { 3 },
                if hot { 90 } else { 8 }
            ));
        }
        data::import(&mut p, "soil", "replace", &text.join("\n")).unwrap();
        let (mut c, mut s, mut a) = (
            vec!["hole_id,x,y,z,azimuth,dip,depth".to_string()],
            vec!["hole_id,depth,azimuth,dip".to_string()],
            vec!["hole_id,from,to,au_ppm".to_string()],
        );
        for h in 1..=n {
            let (x, y) = (
                1640.0 + 60.0 * ((h - 1) % 2) as f64,
                1340.0 + 60.0 * ((h - 1) / 2) as f64,
            );
            c.push(format!("DH{h:04},{x},{y},100,270,-60,150"));
            s.push(format!("DH{h:04},0,270,-60\nDH{h:04},150,270,-60"));
            for k in 0..150 {
                let g = if (40..60).contains(&k) { 2.5 } else { 0.05 };
                a.push(format!("DH{h:04},{k},{},{g}", k + 1));
            }
        }
        for (t, rows) in [("collars", c), ("surveys", s), ("assays", a)] {
            data::import(&mut p, t, "replace", &rows.join("\n")).unwrap();
        }
        p
    }

    #[test]
    fn too_few_holes_give_an_intercept_not_a_resource() {
        for n in 1..MIN_HOLES {
            let s = steps(&holes_on_soil(n));
            assert!(
                s[2].answer
                    .starts_with("DH0001 cut 20 m at 2.5 g/t gold from 40 m."),
                "{n}: {}",
                s[2].answer
            );
            assert!(!s[2].answer.contains("oz"), "{}", s[2].answer);
            assert_eq!(s[2].confidence.level, "low");
            assert!(
                s[4].answer.starts_with("Not yet known"),
                "{n}: {}",
                s[4].answer
            );
            assert!(!s[4].answer.contains("Walk away"));
        }
        // Enough holes to fit the spread both ways: the estimate is back.
        let s = steps(&holes_on_soil(MIN_HOLES));
        assert!(s[2].answer.starts_with("About "), "{}", s[2].answer);
        assert!(!s[4].answer.starts_with("Not yet known"), "{}", s[4].answer);
    }

    #[test]
    fn the_journey_says_how_sure_each_block_is_and_how_the_route_weighs_up() {
        let s = steps(&Project::demo());
        assert!(
            s[2].answer.contains("Measured or Indicated"),
            "{}",
            s[2].answer
        );
        assert!(s[2].answer.contains("starting class rules"));
        assert!(s[3].answer.contains("equal weights"), "{}", s[3].answer);
    }

    #[test]
    fn the_rare_earth_journey_screens_the_method_before_the_money() {
        let mut p = Project::demo();
        let s = ree_steps(&p);
        assert!(
            s[3].answer.contains("In-situ leaching is ruled out"),
            "{}",
            s[3].answer
        );
        let forest = [("forest".to_string(), "yes".to_string())].into();
        p.save_settings("method", &forest);
        let s = ree_steps(&p);
        assert!(
            s[3].answer.starts_with("Do not mine here"),
            "{}",
            s[3].answer
        );
        assert!(s[4].answer.starts_with("Walk away"), "{}", s[4].answer);
        assert_eq!(s[4].confidence.level, "good");
    }

    #[test]
    fn only_pmcs_own_weights_can_unsettle_the_route() {
        let ranked = route::select(
            &route_page::Settings::from(&HashMap::new()).ore,
            3600.0,
            0.15,
        );
        let judged = |j: &[(&str, &str)]| {
            let q = j
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            choose_page::gold_sentence(&choose_page::Choice::from(&q), &ranked)
        };
        assert!(!judged(&[]).1);
        // Equal weights never unsettle it, even when they prefer another route.
        let mut worst_first = ranked.clone();
        worst_first.reverse();
        worst_first.retain(|v| v.excluded.is_none());
        let none = choose_page::Choice::from(&HashMap::new());
        let (text, elsewhere) = choose_page::gold_sentence(&none, &worst_first);
        assert!(
            text.contains("ranks first more often") && !elsewhere,
            "{text}"
        );
        // A judgement off the scale is ignored.
        assert!(!choose_page::Choice::from(&[("j0".into(), "100".into())].into()).judged());
        // Capital above all else points away from E17's pick, a dearer plant.
        let (text, elsewhere) = judged(&[("j0", "1/9"), ("j3", "9"), ("j4", "9")]);
        assert!(
            elsewhere && text.contains("ranks first more often"),
            "{text}"
        );
    }

    #[test]
    fn disagreeing_weights_cost_the_route_a_level_of_confidence() {
        let mut p = Project::demo();
        // A price high enough that E17's lead is wide, so it starts at "fair".
        p.save_settings("route", &[("price".into(), "20000".into())].into());
        assert_eq!(steps(&p)[3].confidence.level, "fair");
        let capital_first =
            [("j0", "1/9"), ("j3", "9"), ("j4", "9")].map(|(k, v)| (k.to_string(), v.to_string()));
        p.save_settings("method", &capital_first.into_iter().collect());
        assert_eq!(steps(&p)[3].confidence.level, "low");
    }
}
