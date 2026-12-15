//! Discovery's field plan: which crew and which rig goes where, and when.

use std::collections::HashMap;
use std::fmt::Write;

use maud::{html, Markup};
use mine_deck_engines::fleet::{self, Job, Unit, Visit};
use mine_deck_engines::rig;

use crate::layout::{badge, foot, panel};
use crate::project::Project;
use crate::{data, discovery, field};

/// Holes planned at once: a geologist approves each batch.
const HOLES: usize = 4;
/// Assumed field rates, printed on the page.
const CREW_M_MIN: f64 = 30.0;
const RIG_M_MIN: f64 = 15.0;
const SAMPLE_MIN: f64 = 20.0;
const SETUP_MIN: f64 = 90.0;
pub(crate) const HOLE_M: f64 = 10.0;
const SHIFT_MIN: f64 = 480.0;

struct Batch {
    ids: Vec<String>,
    jobs: Vec<Job>,
    /// Origin latitude and longitude, and metres in a degree of longitude.
    geo: Option<(f64, f64, f64)>,
    hole: rig::Outlook,
}

/// E7's next soil samples, and holes on the ranked targets not yet drilled.
/// Discovery's map has already closed the sample's forest reserve.
fn batch(p: &Project) -> Option<Batch> {
    let r = discovery::run(p, &discovery::Settings::from(&HashMap::new()))?;
    // The same IDs as the CSV the lab gets, when the soil is on the map.
    let named = field::next(p);
    let mut ids: Vec<String> = (0..r.next.len())
        .map(|i| match &named {
            Some(plan) => plan.stations[i].id.clone(),
            None => format!("IN{:04}", i + 1),
        })
        .collect();
    let mut jobs: Vec<Job> = r
        .next
        .iter()
        .map(|n| Job {
            x: n.x,
            y: n.y,
            value: n.value,
            minutes: SAMPLE_MIN,
            rig: false,
        })
        .collect();
    let hole = rig::outlook(rig::RIG_10M, HOLE_M, 200);
    let drilled = discovery::collars(p);
    let mut targets: Vec<_> = r
        .targets
        .iter()
        .filter(|t| !discovery::tested(&drilled, t.x, t.y))
        .collect();
    targets.sort_by(|a, b| b.score.total_cmp(&a.score));
    for (i, t) in targets.iter().take(HOLES).enumerate() {
        ids.push(format!("DH{:04}", drilled.len() + i + 1));
        jobs.push(Job {
            x: t.x,
            y: t.y,
            value: t.p_top * t.score,
            minutes: SETUP_MIN + hole.minutes,
            rig: true,
        });
    }
    Some(Batch {
        ids,
        jobs,
        geo: field::origin(p),
        hole,
    })
}

/// The top-ranked hole in the plan, which the first rig drills first.
pub(crate) fn first_hole(p: &Project) -> Option<String> {
    let b = batch(p)?;
    b.jobs.iter().position(|j| j.rig).map(|i| b.ids[i].clone())
}

struct Settings {
    crews: usize,
    rigs: usize,
    permit: String,
    by: String,
}

/// Letters, digits and a little punctuation, starting with a letter or digit,
/// so typed text cannot add a CSV column or start a spreadsheet formula.
fn clean(v: Option<&String>) -> String {
    v.map_or("", String::as_str)
        .chars()
        .filter(|c| c.is_alphanumeric() || " -/._()".contains(*c))
        .skip_while(|c| !c.is_alphanumeric())
        .take(60)
        .collect::<String>()
        .trim()
        .to_string()
}

impl Settings {
    fn from(q: &HashMap<String, String>) -> Self {
        let count = |k: &str, d: usize| q.get(k).and_then(|v| v.parse().ok()).unwrap_or(d).min(6);
        Settings {
            crews: count("crews", 2),
            rigs: count("rigs", 1),
            permit: clean(q.get("permit")),
            by: clean(q.get("by")),
        }
    }

    /// The permit gate: no file for the field without both.
    fn released(&self) -> bool {
        !self.permit.is_empty() && !self.by.is_empty()
    }

    fn query(&self, unit: Option<&str>) -> String {
        let mut o = format!(
            "crews={}&rigs={}&permit={}&by={}",
            self.crews,
            self.rigs,
            data::enc(&self.permit),
            data::enc(&self.by)
        );
        if let Some(u) = unit {
            let _ = write!(o, "&u={u}");
        }
        o
    }
}

/// (code, name) for each unit, and the units, all starting mid-batch.
fn units(s: &Settings, jobs: &[Job]) -> (Vec<(String, String)>, Vec<Unit>) {
    let n = jobs.len().max(1) as f64;
    let (x, y) = (
        jobs.iter().map(|j| j.x).sum::<f64>() / n,
        jobs.iter().map(|j| j.y).sum::<f64>() / n,
    );
    let kind = |rig: bool, i: usize| {
        let (c, name) = if rig { ("R", "Rig") } else { ("C", "Crew") };
        (
            (format!("{c}{i}"), format!("{name} {i}")),
            Unit {
                x,
                y,
                m_per_min: if rig { RIG_M_MIN } else { CREW_M_MIN },
                rig,
            },
        )
    };
    (1..=s.crews)
        .map(|i| kind(false, i))
        .chain((1..=s.rigs).map(|i| kind(true, i)))
        .unzip()
}

fn day(v: &Visit) -> usize {
    (v.start_min / SHIFT_MIN) as usize + 1
}

/// Clock time on a day that starts at 08:00.
fn clock(v: &Visit) -> String {
    let m = (v.start_min % SHIFT_MIN).round() as usize + 8 * 60;
    format!("{:02}:{:02}", m / 60, m % 60)
}

fn lat_lon(geo: (f64, f64, f64), j: &Job) -> (f64, f64) {
    let (lat0, lon0, m_lon) = geo;
    (lat0 + j.y / field::M_LAT, lon0 + j.x / m_lon)
}

/// The released plan as `csv` or `gpx`, for every unit or just `u`: file
/// name, content type and body.
pub fn file(
    p: &Project,
    q: &HashMap<String, String>,
    kind: &str,
) -> Result<(String, &'static str, String), &'static str> {
    let s = Settings::from(q);
    if !s.released() {
        return Err("Not released: give the permit number and the approving geologist.");
    }
    let b = batch(p).ok_or("no batch to plan")?;
    let (names, units) = units(&s, &b.jobs);
    let only = q.get("u").filter(|u| names.iter().any(|n| &n.0 == *u));
    let visits = fleet::plan(&b.jobs, &units, SHIFT_MIN);
    let mut order = vec![0; units.len()];
    let mut rows = Vec::new();
    for v in &visits {
        order[v.unit] += 1;
        if only.is_none_or(|u| u == &names[v.unit].0) {
            rows.push((&names[v.unit].0, order[v.unit], v));
        }
    }
    let name = match only {
        Some(u) => format!("fleet-plan-{u}.{kind}"),
        None => format!("fleet-plan.{kind}"),
    };
    match kind {
        "csv" => {
            let mut o = String::from(
                "unit,order,id,day,start,x,y,lat,lon,walk_m,minutes,permit,approved_by\n",
            );
            for (unit, n, v) in rows {
                let j = &b.jobs[v.job];
                let (lat, lon) = b.geo.map_or((String::new(), String::new()), |g| {
                    let (lat, lon) = lat_lon(g, j);
                    (format!("{lat:.6}"), format!("{lon:.6}"))
                });
                let _ = writeln!(
                    o,
                    "{unit},{n},{},{},{},{:.0},{:.0},{lat},{lon},{:.0},{:.0},{},{}",
                    b.ids[v.job],
                    day(v),
                    clock(v),
                    j.x,
                    j.y,
                    v.travel_m,
                    j.minutes,
                    s.permit,
                    s.by
                );
            }
            Ok((name, "text/csv; charset=utf-8", o))
        }
        "gpx" => {
            let geo = b.geo.ok_or("no coordinates: load soil with lat and lon")?;
            let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<gpx version=\"1.1\" creator=\"mine-deck\" xmlns=\"http://www.topografix.com/GPX/1/1\">\n");
            for (unit, n, v) in rows {
                let (lat, lon) = lat_lon(geo, &b.jobs[v.job]);
                let _ = writeln!(
                    o,
                    "<wpt lat=\"{lat:.6}\" lon=\"{lon:.6}\"><name>{unit}-{n} {}</name></wpt>",
                    b.ids[v.job]
                );
            }
            o.push_str("</gpx>\n");
            Ok((name, "application/gpx+xml", o))
        }
        _ => Err("csv or gpx"),
    }
}

/// The plan on the tenement grid: drilled collars, each unit's route from
/// the middle of the batch, and the holes numbered in the rig's order.
fn route_map(b: &Batch, units: &[Unit], visits: &[Visit], drilled: &[(f64, f64)]) -> Markup {
    const W: f64 = 620.0;
    let pts: Vec<(f64, f64)> = b
        .jobs
        .iter()
        .map(|j| (j.x, j.y))
        .chain(drilled.iter().copied())
        .chain(units.iter().map(|u| (u.x, u.y)))
        .collect();
    let lo = |f: fn(&(f64, f64)) -> f64| pts.iter().map(f).fold(f64::MAX, f64::min);
    let hi = |f: fn(&(f64, f64)) -> f64| pts.iter().map(f).fold(f64::MIN, f64::max);
    let (x0, x1, y0, y1) = (lo(|p| p.0), hi(|p| p.0), lo(|p| p.1), hi(|p| p.1));
    let k = ((W - 80.0) / (x1 - x0).max(1.0)).min(380.0 / (y1 - y0).max(1.0));
    // As tall as the plan needs: a sample line on flat ground is a strip.
    let h = ((y1 - y0) * k + 70.0).max(150.0);
    let sx = |x: f64| 40.0 + (x - x0) * k;
    let sy = |y: f64| h / 2.0 + 6.0 - ((y - y0) - (y1 - y0) / 2.0) * k;
    let step = if (x1 - x0).max(y1 - y0) < 4000.0 {
        200.0
    } else {
        1000.0
    };
    let colour = |u: usize| {
        if units[u].rig {
            "var(--acc2)"
        } else {
            "var(--acc)"
        }
    };
    html! {
        svg viewBox=(format!("0 0 {W} {h:.0}")) role="img" aria-label="The plan on the tenement grid" style="width:100%;display:block" {
            @for i in 0..=((x1 - x0) / step) as usize { line x1=(format!("{:.1}", sx(x0 + i as f64 * step))) x2=(format!("{:.1}", sx(x0 + i as f64 * step))) y1="0" y2=(format!("{h:.0}")) style="stroke:var(--line)" {} }
            @for i in 0..=((y1 - y0) / step) as usize { line y1=(format!("{:.1}", sy(y0 + i as f64 * step))) y2=(format!("{:.1}", sy(y0 + i as f64 * step))) x1="0" x2=(W) style="stroke:var(--line)" {} }
            text x="6" y="14" style="fill:var(--muted);font-size:11px" { "Tenement grid · " (step) " m squares" }
            @for (x, y) in drilled { circle cx=(format!("{:.1}", sx(*x))) cy=(format!("{:.1}", sy(*y))) r="2" style="fill:var(--faint)" {} }
            @for (u, unit) in units.iter().enumerate() {
                @let mine: Vec<&Visit> = visits.iter().filter(|v| v.unit == u).collect();
                @let mut path = format!("M{:.1} {:.1}", sx(unit.x), sy(unit.y));
                @for v in &mine { @let _ = write!(path, "L{:.1} {:.1}", sx(b.jobs[v.job].x), sy(b.jobs[v.job].y)); }
                path d=(path) fill="none" style={"stroke:" (colour(u)) ";stroke-width:1.5;opacity:.85"} {}
                @if unit.rig {
                    @for (k, v) in mine.iter().enumerate() {
                        @let from = if k == 0 { (unit.x, unit.y) } else { (b.jobs[mine[k - 1].job].x, b.jobs[mine[k - 1].job].y) };
                        @let j = &b.jobs[v.job];
                        text x=(format!("{:.1}", (sx(from.0) + sx(j.x)) / 2.0 + 6.0)) y=(format!("{:.1}", (sy(from.1) + sy(j.y)) / 2.0 - 4.0)) style="fill:var(--muted);font:10px var(--mono)" { (format!("{:.0} m", v.travel_m)) }
                    }
                }
            }
            @let (mx, my) = (units.first().map_or(0.0, |u| u.x), units.first().map_or(0.0, |u| u.y));
            rect x=(format!("{:.1}", sx(mx) - 5.0)) y=(format!("{:.1}", sy(my) - 5.0)) width="10" height="10" style="fill:var(--bg);stroke:var(--ink)" {}
            text x=(format!("{:.1}", sx(mx) - 8.0)) y=(format!("{:.1}", sy(my) + 18.0)) style="fill:var(--muted);font-size:10px" { "start" }
            @for v in visits {
                @let j = &b.jobs[v.job];
                @if j.rig {
                    @let n = visits.iter().filter(|w| w.unit == v.unit && w.start_min <= v.start_min).count();
                    circle cx=(format!("{:.1}", sx(j.x))) cy=(format!("{:.1}", sy(j.y))) r="9" style="fill:var(--acc2);stroke:var(--bg);stroke-width:2" {}
                    text x=(format!("{:.1}", sx(j.x))) y=(format!("{:.1}", sy(j.y) + 4.0)) text-anchor="middle" style="fill:#0a0e14;font:700 10px var(--mono)" { (n) }
                    text x=(format!("{:.1}", sx(j.x) + 13.0)) y=(format!("{:.1}", sy(j.y) + 4.0)) style="fill:var(--ink);font:600 10.5px var(--mono)" { (b.ids[v.job]) }
                } @else {
                    circle cx=(format!("{:.1}", sx(j.x))) cy=(format!("{:.1}", sy(j.y))) r="3.5" style={"fill:" (colour(v.unit))} {}
                }
            }
        }
        div.legend {
            span { i style="background:var(--faint)" {} (drilled.len()) " holes drilled" }
            span { i style="background:var(--acc)" {} "soil samples, crew routes" }
            span { i style="background:var(--acc2)" {} "planned holes, in the rig's order" }
        }
    }
}

/// One unit's days from 08:00 to 16:00, each job a block numbered in order.
fn timeline(mine: &[&Visit], jobs: &[Job]) -> Markup {
    let days = mine.last().map_or(1, |v| day(v));
    let x = |m: f64| 46.0 + m / SHIFT_MIN * 300.0;
    html! {
        svg viewBox=(format!("0 0 350 {}", 18 + days * 22)) style="width:100%;display:block" role="img" aria-label="Day plan" {
            @for (m, t) in [(0.0, "08:00"), (240.0, "12:00"), (480.0, "16:00")] {
                text x=(format!("{:.1}", x(m))) y="10" text-anchor=(if m > 400.0 { "end" } else if m < 1.0 { "start" } else { "middle" }) style="fill:var(--faint);font:10px var(--mono)" { (t) }
            }
            @for d in 1..=days {
                @let y = 16 + (d - 1) * 22;
                text x="0" y=(y + 13) style="fill:var(--muted);font-size:11px" { "Day " (d) }
                rect x=(x(0.0)) y=(y) width="300" height="16" style="fill:var(--panel2)" {}
            }
            @for (i, v) in mine.iter().enumerate() {
                @let y = 16 + (day(v) - 1) * 22;
                @let s = v.start_min % SHIFT_MIN;
                @let w = (x((s + jobs[v.job].minutes).min(SHIFT_MIN)) - x(s)).max(2.0);
                rect x=(format!("{:.1}", x(s))) y=(y + 1) width=(format!("{:.1}", w - 1.0)) height="14" rx="2" style=(if jobs[v.job].rig { "fill:var(--acc2)" } else { "fill:var(--acc)" }) {}
                @if w > 14.0 { text x=(format!("{:.1}", x(s) + w / 2.0)) y=(y + 12) text-anchor="middle" style="fill:#0a0e14;font:600 10px var(--mono)" { (i + 1) } }
            }
        }
    }
}

pub fn page(p: &Project, q: &HashMap<String, String>) -> Markup {
    let s = Settings::from(q);
    let Some(b) = batch(p) else {
        return html! { h1 { "Field plan: crews and rigs" } p.flash.err { "No samples to plan yet. Open the Discovery centre first." } };
    };
    let (names, units) = units(&s, &b.jobs);
    let visits = fleet::plan(&b.jobs, &units, SHIFT_MIN);
    let holes = b.jobs.iter().filter(|j| j.rig).count();
    let drilled = discovery::collars(p);
    // Rig set-up: 10 m rig pull-back, safety factor 2, 73 mm shaft, 250 mm
    // helix, 100 kPa clay.
    let anchors = rig::anchoring(rig::RIG_10M.pull_kn, 2.0, 2, 73.0, 250.0, 100.0);
    html! {
        div.w3 style="grid-template-columns:320px minmax(0,1fr) 380px" {
            form.pn action="/discovery/fleet" {
                div.ph {
                    span.eb { "Field plan" }
                    @if s.released() { span.vd.ok { "Released" } } @else { span.vd.acc { "Draft, not released" } }
                }
                h1.big style="margin:0" { "Who goes where, and when" }
                p.small.muted style="margin:0" { "The next soil samples and drill holes, shared out so the most telling ground is answered first. " a href="/discovery" { "← Discovery" } }
                div.inputs2 {
                    label { span.eb { "Sampling crews" } input type="number" name="crews" min="0" max="6" value=(s.crews); }
                    label { span.eb { "Drill rigs" } input type="number" name="rigs" min="0" max="6" value=(s.rigs); }
                }
                span.eb style="margin-top:6px" { "To release the plan" }
                label { span.small.muted { "Permit number" } input type="text" name="permit" value=(s.permit) placeholder="empty"; }
                label { span.small.muted { "Approving geologist" } input type="text" name="by" value=(s.by) placeholder="empty"; }
                button { "Make the plan" }
                @if s.released() {
                    p.small style="margin:0" { "Permit " (s.permit) ", approved by " (s.by) ". "
                        a href={ "/discovery/fleet.csv?" (s.query(None)) } { "All jobs as CSV" }
                        @if b.geo.is_some() { " · " a href={ "/discovery/fleet.gpx?" (s.query(None)) } { "All as GPX for a handheld GPS" } }
                    }
                } @else {
                    p.small.muted style="margin:0" { "Then the crew files download as CSV and GPX." }
                }
                @if b.geo.is_none() { p.small.muted style="margin:0" { "No GPS file: these samples have no latitude and longitude. East and north are metres in the tenement grid." } }
                p.callout { "No layer here marks water catchments or Orang Asli land. Check both before you give a permit number." }
                @if holes > 0 && s.rigs == 0 { p.flash.err { (holes) " holes are waiting and there is no rig to drill them." } }
                @if s.crews == 0 { p.flash.err { "Soil samples are waiting and there is no crew to take them." } }
                (foot("E8 fleet planner · rule check"))
            }
            div.col {
                section.pn { (route_map(&b, &units, &visits, &drilled)) }
                details.pn {
                    summary { "Each crew's list: station, day, start time and position" }
                    @for (u, (code, name)) in names.iter().enumerate() {
                        @let mine: Vec<&Visit> = visits.iter().filter(|v| v.unit == u).collect();
                        @if !mine.is_empty() {
                            h2 style="margin:10px 0 0;font-size:14px" { (name) }
                            div style="overflow-x:auto" {
                                table.t {
                                    thead { tr { th { "#" } th { "Station" } th { "When" } th { "Start" } th.n { "East" } th.n { "North" } @if b.geo.is_some() { th.n { "Lat" } th.n { "Lon" } } th.n { "Walk m" } th.n { "Minutes" } } }
                                    tbody {
                                        @for (i, v) in mine.iter().enumerate() {
                                            @let j = &b.jobs[v.job];
                                            tr {
                                                td { (i + 1) } td { b { (b.ids[v.job]) } } td { "Day " (day(v)) } td { (clock(v)) }
                                                td.n { (format!("{:.0}", j.x)) } td.n { (format!("{:.0}", j.y)) }
                                                @if let Some(g) = b.geo { @let (lat, lon) = lat_lon(g, j); td.n { (format!("{lat:.5}")) } td.n { (format!("{lon:.5}")) } }
                                                td.n { (format!("{:.0}", v.travel_m)) } td.n { (format!("{:.0}", j.minutes)) }
                                            }
                                        }
                                    }
                                }
                            }
                            @if s.released() {
                                p.small { a href={ "/discovery/fleet.csv?" (s.query(Some(code))) } { (name) " CSV" }
                                    @if b.geo.is_some() { " · " a href={ "/discovery/fleet.gpx?" (s.query(Some(code))) } { (name) " GPX" } }
                                }
                            }
                        }
                    }
                }
            }
            div.col {
                section.pn {
                    @for (u, (_, name)) in names.iter().enumerate() {
                        @let mine: Vec<&Visit> = visits.iter().filter(|v| v.unit == u).collect();
                        div.ph {
                            span.eb { (name) " · " @match mine.last() { Some(v) => { (mine.len()) " jobs, done on day " (day(v)) } None => { "nothing to do" } } }
                        }
                        @if !mine.is_empty() { (timeline(&mine, &b.jobs)) }
                    }
                }
                @if s.rigs > 0 && holes > 0 {
                    @if let Some(a) = anchors {
                        (panel("Before drilling", html! { span.small.muted { "E33 reference-checked" } }, html! {
                            p style="margin:0" { "Set " b { (a.anchors) " anchors" } ". Screw each one in until the torque reads at least " b.mono { (format!("{:.1} kN·m", a.torque_knm)) } ". If one cannot reach it, do not pull on the rig: move or add an anchor." }
                        }))
                    }
                    (panel(&format!("Do not expect {HOLE_M} m"), badge("assume"), html! {
                        svg viewBox="0 0 350 30" style="width:100%;display:block" role="img" aria-label="Median depth reached against the depth planned" {
                            rect x="0" y="4" width="350" height="12" style="fill:var(--panel2)" {}
                            rect x="0" y="4" width=(format!("{:.1}", 350.0 * (b.hole.depth_m / HOLE_M).min(1.0))) height="12" style="fill:var(--bad)" {}
                            text x="346" y="28" text-anchor="end" style="fill:var(--faint);font:10px var(--mono)" { (HOLE_M) " m planned" }
                            text x="0" y="28" style="fill:var(--ink);font:600 10px var(--mono)" { "half stop by " (format!("{:.1} m", b.hole.depth_m)) }
                        }
                        p.small style="margin:0" { "In simulated ground this rig stops short in " (format!("{:.0}%", b.hole.refusal * 100.0)) " of holes (E32). Drill one contractor hole to measure the ground before relying on this. " a href="/discovery/mwd" { "Watch the first hole stream →" } }
                    }))
                }
                section.pn {
                    span.eb { "What this plan assumes" }
                    ul.small style="margin:0;padding-left:18px" {
                        li { "Straight lines at " (format!("{:.1}", CREW_M_MIN * 0.06)) " km/h on foot and " (format!("{:.1}", RIG_M_MIN * 0.06)) " km/h for a rig, from the middle of the batch. No terrain yet." }
                        li { (SAMPLE_MIN) " minutes a soil sample; " (SETUP_MIN) " minutes to set up and anchor a hole, plus simulated drilling. Eight-hour days from 08:00." }
                        li { "No radio link is assumed: each crew carries its whole list." }
                    }
                    @if b.geo.is_some() { p.small style="margin:0" { "Record the lab results in the " a href="/field-plan.csv?c=next" { "sample CSV" } ", which loads back into the Data centre." } }
                    p.small.muted style="margin:0" { "E8 fleet planner " (badge("rule")) " · E32 rig simulator " (badge("assume")) " · E33 anchor torque " (badge("ref")) }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    const OK: &[(&str, &str)] = &[("permit", "PL 12/2026"), ("by", "A. Geologist")];

    /// The field plan's soil back from the lab, with a hotspot.
    fn mapped() -> Project {
        let csv = field::gold().csv();
        let mut rows = csv.lines();
        let mut text = vec![rows.next().unwrap().to_string()];
        for (l, st) in rows.zip(&field::gold().stations) {
            let hot = (st.x - 2600.0).hypot(st.y - 1000.0) < 150.0;
            text.push(format!(
                "{},{},{}",
                l.trim_end_matches(','),
                if hot { 400 } else { 3 },
                if hot { 90 } else { 8 }
            ));
        }
        let mut p = Project::demo();
        p.tables
            .retain(|t| !["collars", "surveys", "assays", "qaqc"].contains(&t.name.as_str()));
        data::import(&mut p, "soil", "replace", &text.join("\n")).unwrap();
        p
    }

    #[test]
    fn the_batch_is_e7s_samples_and_holes_on_undrilled_targets() {
        let p = Project::demo();
        let b = batch(&p).expect("a batch");
        let r = discovery::run(&p, &discovery::Settings::from(&HashMap::new())).unwrap();
        let soil: Vec<_> = b.jobs.iter().filter(|j| !j.rig).collect();
        assert_eq!(soil.len(), r.next.len());
        for (j, n) in soil.iter().zip(&r.next) {
            assert_eq!((j.x, j.y, j.value), (n.x, n.y, n.value));
        }
        let drilled = discovery::collars(&p);
        let holes: Vec<_> = b.jobs.iter().filter(|j| j.rig).collect();
        assert!(!holes.is_empty() && holes.len() <= HOLES);
        for h in &holes {
            assert!(!discovery::tested(&drilled, h.x, h.y));
        }
        let d = p.district.as_ref().expect("the sample's district");
        for j in &b.jobs {
            assert!(!d.in_reserve(j.x, j.y), "in the reserve");
        }
        assert!(b.geo.is_none(), "the demo has no coordinates");
        // Mapped soil keeps the IDs of the CSV the lab gets.
        let m = mapped();
        let b = batch(&m).unwrap();
        let plan = field::next(&m).unwrap();
        for (id, s) in b.ids.iter().zip(&plan.stations) {
            assert_eq!(id, &s.id);
        }
        assert!(b.ids.contains(&"DH0001".to_string()) && b.geo.is_some());
    }

    #[test]
    fn nothing_leaves_without_a_permit_and_a_geologist() {
        let p = mapped();
        for half in [
            vec![],
            vec![("permit", "PL 1")],
            vec![("by", "A")],
            vec![("permit", "  "), ("by", "A")],
        ] {
            for kind in ["csv", "gpx"] {
                assert!(file(&p, &q(&half), kind).is_err(), "{half:?}");
            }
            let h = page(&p, &q(&half)).into_string();
            assert!(h.contains("Draft, not released") && !h.contains("/discovery/fleet.csv"));
        }
        let h = page(&p, &q(OK)).into_string();
        assert!(h.contains("/discovery/fleet.csv?") && h.contains("/discovery/fleet.gpx?"));
        assert!(!h.contains("Draft, not released"));
    }

    #[test]
    fn the_crew_files_hold_each_job_once_with_its_approval() {
        let p = mapped();
        let n = batch(&p).unwrap().jobs.len();
        let (name, _, csv) = file(&p, &q(OK), "csv").unwrap();
        assert_eq!(name, "fleet-plan.csv");
        assert!(csv.starts_with(
            "unit,order,id,day,start,x,y,lat,lon,walk_m,minutes,permit,approved_by\n"
        ));
        assert_eq!(csv.lines().count(), n + 1);
        assert!(csv
            .lines()
            .skip(1)
            .all(|l| l.ends_with(",PL 12/2026,A. Geologist")));
        assert_eq!(
            file(&p, &q(OK), "gpx").unwrap().2.matches("<wpt ").count(),
            n
        );
        // One rig's file holds only its holes.
        let mut one = q(OK);
        one.insert("u".into(), "R1".into());
        let (name, _, csv) = file(&p, &one, "csv").unwrap();
        assert_eq!(name, "fleet-plan-R1.csv");
        assert!(csv.lines().count() > 1);
        assert!(csv
            .lines()
            .skip(1)
            .all(|l| l.starts_with("R1,") && l.contains(",DH")));
        // No coordinates, no GPS file; the CSV still gives metres.
        let demo = Project::demo();
        assert!(file(&demo, &q(OK), "gpx").is_err());
        assert!(file(&demo, &q(OK), "csv").is_ok());
        assert!(file(&p, &q(OK), "exe").is_err());
        // A typed permit cannot add a column or start a spreadsheet formula.
        let bad = q(&[("permit", "=1,2\n3"), ("by", "@x")]);
        let (_, _, csv) = file(&p, &bad, "csv").unwrap();
        assert!(csv.lines().skip(1).all(|l| l.ends_with(",123,x")), "{csv}");
    }

    #[test]
    fn the_page_tells_the_crew_the_order_and_the_anchors() {
        let h = page(&Project::demo(), &q(&[])).into_string();
        for want in ["Crew 1", "Crew 2", "Rig 1", "Day 1", "anchors", "kN·m"] {
            assert!(h.contains(want), "{want}");
        }
        let h = page(&Project::demo(), &q(&[("crews", "3"), ("rigs", "0")])).into_string();
        assert!(h.contains("Crew 3") && !h.contains("Rig 1"));
        assert!(h.contains("no rig to drill them"));
        assert!(crate::discovery::page(&Project::demo(), &q(&[]))
            .into_string()
            .contains("href=\"/discovery/fleet\""));
    }
}
