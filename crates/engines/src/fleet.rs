//! E8: which crew or rig does which job, and when.
//!
//! The first unit to be free takes the job worth the most per minute of
//! walking and working. With no walking this is Smith's rule, which is the
//! exact optimum for value-weighted finish time (Smith 1956). With walking it
//! is a heuristic. The bid is the distance-over-variance idea of
//! Roberts-Elliott, Das and Cielniak (Robotics 14: 77, 2025) with time for
//! distance and E7's value for variance.

use mine_deck_platform::SplitMix64;

/// Engine name in reports and checks.
pub const ENGINE: &str = "E8 fleet planner";

/// One place to work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Job {
    /// Metres east.
    pub x: f64,
    /// Metres north.
    pub y: f64,
    /// What knowing it is worth, in any one unit.
    pub value: f64,
    /// Work on site.
    pub minutes: f64,
    /// Needs a drill rig, not a sampling crew.
    pub rig: bool,
}

/// A crew or a rig, where it starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unit {
    /// Metres east.
    pub x: f64,
    /// Metres north.
    pub y: f64,
    /// Straight-line progress over the ground.
    pub m_per_min: f64,
    /// A drill rig.
    pub rig: bool,
}

/// One job given to one unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Visit {
    /// Index into the jobs.
    pub job: usize,
    /// Index into the units.
    pub unit: usize,
    /// Work starts, in working minutes from the first morning.
    pub start_min: f64,
    /// Straight-line distance from the unit's last place.
    pub travel_m: f64,
}

/// One unit's day from where it stands: when work on `q` starts, how far it
/// travels, and where and when the unit is free again.
fn step(q: Job, u: Unit, at: (f64, f64, f64), shift_min: f64) -> (f64, f64, (f64, f64, f64)) {
    let (x, y, mut t) = at;
    let walk = (q.x - x).hypot(q.y - y);
    let cost = walk / u.m_per_min + q.minutes;
    if cost <= shift_min && shift_min.is_finite() {
        let day_end = ((t / shift_min).floor() + 1.0) * shift_min;
        if t + cost > day_end {
            t = day_end;
        }
    }
    (t + walk / u.m_per_min, walk, (q.x, q.y, t + cost))
}

fn timeline(jobs: &[Job], units: &[Unit], queues: &[Vec<usize>], shift_min: f64) -> Vec<Visit> {
    let mut out = Vec::new();
    for ((unit, u), queue) in units.iter().enumerate().zip(queues) {
        let mut at = (u.x, u.y, 0.0);
        for &job in queue {
            let (start_min, travel_m, next) = step(jobs[job], *u, at, shift_min);
            out.push(Visit {
                job,
                unit,
                start_min,
                travel_m,
            });
            at = next;
        }
    }
    out
}

/// The first unit free takes the best value per minute.
fn greedy(jobs: &[Job], units: &[Unit], shift_min: f64) -> Vec<Vec<usize>> {
    let mut at: Vec<(f64, f64, f64)> = units.iter().map(|u| (u.x, u.y, 0.0)).collect();
    let mut queues = vec![Vec::new(); units.len()];
    let mut open: Vec<usize> = (0..jobs.len()).collect();
    loop {
        let free = (0..units.len())
            .filter(|&u| open.iter().any(|&j| jobs[j].rig == units[u].rig))
            .min_by(|&a, &b| at[a].2.total_cmp(&at[b].2));
        let Some(u) = free else {
            return queues;
        };
        let (x, y, _) = at[u];
        let bid = |j: usize| {
            let q = jobs[j];
            let cost = (q.x - x).hypot(q.y - y) / units[u].m_per_min + q.minutes;
            q.value / cost.max(1e-9)
        };
        let Some(k) = (0..open.len())
            .filter(|&k| jobs[open[k]].rig == units[u].rig)
            .max_by(|&a, &b| bid(open[a]).total_cmp(&bid(open[b])))
        else {
            return queues;
        };
        let j = open.remove(k);
        queues[u].push(j);
        at[u] = step(jobs[j], units[u], at[u], shift_min).2;
    }
}

/// Visits by unit, each in the order done. A job no unit can do is left out.
/// A job that does not fit in what is left of a `shift_min` day, but fits in
/// a whole one, starts the next morning.
///
/// The greedy hand-out is then improved by moving one job at a time, to
/// anywhere in any queue that can do it, while the weighted finish falls.
pub fn plan(jobs: &[Job], units: &[Unit], shift_min: f64) -> Vec<Visit> {
    let mut queues = greedy(jobs, units, shift_min);
    let score = |q: &[Vec<usize>]| weighted_finish(jobs, &timeline(jobs, units, q, shift_min));
    let mut best = score(&queues);
    // shortcut: moves cost n³, fine for a batch; keep the greedy order for a grid of hundreds.
    let mut improving = true;
    while improving {
        improving = false;
        for a in 0..units.len() {
            for i in 0..queues[a].len() {
                for b in 0..units.len() {
                    if units[a].rig != units[b].rig {
                        continue;
                    }
                    for to in 0..=queues[b].len() {
                        if improving || to > queues[b].len() - usize::from(a == b) {
                            continue;
                        }
                        let mut trial = queues.clone();
                        let j = trial[a].remove(i);
                        trial[b].insert(to, j);
                        let s = score(&trial);
                        if s < best - 1e-9 {
                            (queues, best, improving) = (trial, s, true);
                        }
                    }
                }
                if improving {
                    break;
                }
            }
            if improving {
                break;
            }
        }
    }
    timeline(jobs, units, &queues, shift_min)
}

/// Σ value × finish time: lower means the worth-knowing arrives sooner.
pub fn weighted_finish(jobs: &[Job], visits: &[Visit]) -> f64 {
    visits
        .iter()
        .map(|v| jobs[v.job].value * (v.start_min + jobs[v.job].minutes))
        .sum()
}

/// The lowest `weighted_finish` over every order, for one unit and no day
/// limit. Only for a handful of jobs.
fn exhaustive(jobs: &[Job], unit: Unit) -> f64 {
    fn go(jobs: &[Job], open: u32, at: (f64, f64, f64), m_per_min: f64) -> f64 {
        if open == 0 {
            return 0.0;
        }
        (0..jobs.len())
            .filter(|j| open & (1 << j) != 0)
            .map(|j| {
                let q = jobs[j];
                let done = at.2 + (q.x - at.0).hypot(q.y - at.1) / m_per_min + q.minutes;
                q.value * done + go(jobs, open & !(1 << j), (q.x, q.y, done), m_per_min)
            })
            .fold(f64::INFINITY, f64::min)
    }
    go(
        jobs,
        (1u32 << jobs.len()) - 1,
        (unit.x, unit.y, 0.0),
        unit.m_per_min,
    )
}

/// Six seeded jobs at one place for one crew: the planner's weighted finish
/// and the best over all 720 orders.
pub fn smith_case(seed: u64) -> (f64, f64) {
    let mut rng = SplitMix64::new(seed);
    let jobs: Vec<Job> = (0..6)
        .map(|_| Job {
            x: 0.0,
            y: 0.0,
            value: 0.1 + rng.next_f64(),
            minutes: 5.0 + 60.0 * rng.next_f64(),
            rig: false,
        })
        .collect();
    let unit = Unit {
        x: 0.0,
        y: 0.0,
        m_per_min: 30.0,
        rig: false,
    };
    (
        weighted_finish(&jobs, &plan(&jobs, &[unit], f64::INFINITY)),
        exhaustive(&jobs, unit),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(x: f64, y: f64, value: f64, minutes: f64) -> Job {
        Job {
            x,
            y,
            value,
            minutes,
            rig: false,
        }
    }

    fn crew() -> Unit {
        Unit {
            x: 0.0,
            y: 0.0,
            m_per_min: 30.0,
            rig: false,
        }
    }

    #[test]
    fn with_no_tramming_the_order_is_smiths_optimum() {
        for seed in 0..40 {
            let (planned, best) = smith_case(seed);
            assert!(
                (planned - best).abs() < 1e-9,
                "seed {seed}: {planned} {best}"
            );
        }
    }

    #[test]
    fn with_tramming_it_stays_within_ten_percent_of_the_best_order() {
        let mut rng = SplitMix64::new(99);
        let mut worst: f64 = 1.0;
        for _ in 0..40 {
            let jobs: Vec<Job> = (0..7)
                .map(|_| {
                    job(
                        rng.next_f64() * 2000.0,
                        rng.next_f64() * 2000.0,
                        0.1 + rng.next_f64(),
                        10.0 + 50.0 * rng.next_f64(),
                    )
                })
                .collect();
            let units = [crew()];
            let got = weighted_finish(&jobs, &plan(&jobs, &units, f64::INFINITY));
            let best = exhaustive(&jobs, units[0]);
            worst = worst.max(got / best);
        }
        assert!(worst <= 1.10, "{worst}");
    }

    #[test]
    fn rigs_drill_crews_sample_and_every_job_is_done_once() {
        let mut jobs: Vec<Job> = (0..9)
            .map(|i| job(f64::from(i) * 100.0, 0.0, 1.0, 20.0))
            .collect();
        jobs[4].rig = true;
        let units = [
            crew(),
            crew(),
            Unit {
                rig: true,
                ..crew()
            },
        ];
        let v = plan(&jobs, &units, 480.0);
        let mut done: Vec<usize> = v.iter().map(|v| v.job).collect();
        done.sort_unstable();
        assert_eq!(done, (0..9).collect::<Vec<_>>());
        for visit in &v {
            assert_eq!(jobs[visit.job].rig, units[visit.unit].rig);
        }
        assert!(v.iter().any(|v| v.unit == 0) && v.iter().any(|v| v.unit == 1));
        // With no rig, the hole is left out rather than given to a crew.
        let without = plan(&jobs, &units[..2], 480.0);
        assert_eq!(without.len(), 8);
        assert!(without.iter().all(|v| v.job != 4));
    }

    #[test]
    fn a_job_that_does_not_fit_the_day_starts_the_next_one() {
        let jobs = [job(0.0, 0.0, 2.0, 300.0), job(0.0, 0.0, 1.0, 300.0)];
        let v = plan(&jobs, &[crew()], 480.0);
        assert_eq!((v[0].job, v[0].start_min), (0, 0.0));
        assert_eq!((v[1].job, v[1].start_min), (1, 480.0));
        // Longer than a day: it runs on rather than never starting.
        let long = plan(&[job(0.0, 0.0, 1.0, 1000.0)], &[crew()], 480.0);
        assert_eq!(long[0].start_min, 0.0);
    }

    #[test]
    fn nearer_work_goes_first_when_values_match() {
        let jobs = [job(900.0, 0.0, 1.0, 10.0), job(30.0, 0.0, 1.0, 10.0)];
        let v = plan(&jobs, &[crew()], 480.0);
        assert_eq!(v[0].job, 1);
        assert!((v[0].travel_m - 30.0).abs() < 1e-9);
        assert!((v[1].travel_m - 870.0).abs() < 1e-9);
        // The start is when work at the station begins, after the walk.
        assert!((v[0].start_min - 1.0).abs() < 1e-9);
    }
}
