//! J5.5: the first planned hole, drilled by the E32 rig simulator and read
//! by E34 as it streams. The ground is hidden until the debrief.

use crate::fleet_page;
use crate::project::Project;
use maud::Markup;
use mine_deck_engines::mwd;
use mine_deck_engines::rig::{self, Hole, Material};

/// One hole as it streamed, and what E34 read.
pub struct Stream {
    pub id: String,
    pub hole: Hole,
    pub calls: Vec<Material>,
    /// Share of samples E34 named as the debrief does.
    pub agree: f64,
}

pub fn stream(p: &Project) -> Option<Stream> {
    let id = fleet_page::first_hole(p)?;
    let seed = mine_deck_platform::fnv1a_64(id.as_bytes());
    let hole = rig::simulate(seed, rig::RIG_10M, fleet_page::HOLE_M);
    let forest = mwd::trained()?;
    let calls: Vec<Material> = hole.log.iter().map(|s| forest.classify(s)).collect();
    let same = calls
        .iter()
        .zip(hole.debrief())
        .filter(|(a, b)| a == b)
        .count();
    let agree = same as f64 / calls.len().max(1) as f64;
    Some(Stream {
        id,
        hole,
        calls,
        agree,
    })
}

fn name(m: Material) -> &'static str {
    match m {
        Material::Clay => "Clay",
        Material::Saprolite => "Saprolite",
        Material::Saprock => "Saprock",
        Material::Rock => "Rock",
    }
}

fn colour(m: Material) -> &'static str {
    match m {
        Material::Clay => "#c9a26b",
        Material::Saprolite => "#a8683a",
        Material::Saprock => "#7d6b8f",
        Material::Rock => "#5b6475",
    }
}

/// Seconds the replay takes, whatever the hole took.
const REPLAY_S: f64 = 12.0;
const TOP: f64 = 34.0;
const LOG_H: f64 = 520.0;

/// The strip log: four sensor tracks and E34's reading, revealed top to
/// bottom as the hole streams, then the debrief column.
fn strip(s: &Stream) -> String {
    use std::fmt::Write;
    let log = &s.hole.log;
    let y = |d: f64| TOP + d / fleet_page::HOLE_M * LOG_H;
    let tracks: [(&str, &str, f64, fn(&rig::Sample) -> f64); 4] = [
        ("Penetration", "m/min", 0.0, |s| s.rop_m_min),
        ("Torque", "kN·m", rig::RIG_10M.torque_knm, |s| s.torque_knm),
        ("Thrust", "kN", rig::RIG_10M.push_kn, |s| s.thrust_kn),
        ("Vibration", "g", 0.0, |s| s.vib_g),
    ];
    let (tw, gap, x0) = (180.0, 16.0, 56.0);
    let band_x = x0 + 4.0 * (tw + gap);
    let width = band_x + 2.0 * 96.0;
    let height = TOP + LOG_H + 24.0;
    let mut o = format!(
        r#"<svg viewBox="0 0 {width} {height}" width="100%" role="img" aria-label="Strip log of hole {id}: sensor channels and E34's reading by depth, then the debrief" style="font:12px system-ui,sans-serif;max-width:{width}px"><style>.cur{{animation:mwd-down {REPLAY_S}s linear forwards;transform-box:fill-box;transform-origin:50% 100%}}.deb{{opacity:0;animation:mwd-in .6s ease-out {REPLAY_S}s forwards}}@keyframes mwd-down{{to{{transform:scaleY(0)}}}}@keyframes mwd-in{{to{{opacity:1}}}}@media (prefers-reduced-motion:reduce){{.cur{{display:none}}.deb{{opacity:1;animation:none}}}}</style>"#,
        id = crate::svg::esc(&s.id)
    );
    let step = (log.len() / 1500).max(1);
    for (k, (label, unit, limit, f)) in tracks.iter().enumerate() {
        let x = x0 + k as f64 * (tw + gap);
        let top = log.iter().map(f).fold(*limit, f64::max).max(1e-9) * 1.08;
        let _ = write!(
            o,
            r##"<text x="{x}" y="16" style="fill:#e6ebf3" font-weight="600">{label}</text><text x="{x}" y="29" style="fill:#93a0b5">0 to {top:.1} {unit}</text>"##
        );
        if *limit > 0.0 {
            let lx = x + limit / top * tw;
            let _ = write!(
                o,
                r##"<line x1="{lx:.1}" x2="{lx:.1}" y1="{TOP}" y2="{}" stroke="#e0604f" stroke-dasharray="4 3"/><text x="{:.1}" y="{}" style="fill:#e0604f" text-anchor="end">rig limit</text>"##,
                TOP + LOG_H,
                lx - 3.0,
                TOP + LOG_H + 16.0
            );
        }
        let pts: String = log
            .iter()
            .step_by(step)
            .map(|s| format!("{:.1},{:.1} ", x + f(s) / top * tw, y(s.depth_m)))
            .collect();
        let _ = write!(
            o,
            r##"<polyline points="{pts}" fill="none" stroke="#4fb3a9" stroke-width="1.2"/>"##
        );
    }
    let bands = |o: &mut String, x: f64, of: &[Material]| {
        let mut i = 0;
        while i < of.len() {
            let j = (i..of.len()).find(|&j| of[j] != of[i]).unwrap_or(of.len());
            let (a, b) = (
                y(log[i].depth_m),
                y(log[j - 1].depth_m).max(y(log[i].depth_m) + 2.0),
            );
            let _ = write!(
                o,
                r##"<rect x="{x}" y="{a:.1}" width="88" height="{:.1}" fill="{}"/>"##,
                b - a,
                colour(of[i])
            );
            if b - a > 16.0 {
                let _ = write!(
                    o,
                    r##"<text x="{}" y="{:.1}" style="fill:#0e1420" font-weight="600">{}</text>"##,
                    x + 6.0,
                    a + 13.0,
                    name(of[i])
                );
            }
            i = j;
        }
    };
    let _ = write!(
        o,
        r##"<text x="{band_x}" y="16" style="fill:#e6ebf3" font-weight="600">E34 reads</text><text x="{band_x}" y="29" style="fill:#93a0b5">live</text>"##
    );
    bands(&mut o, band_x, &s.calls);
    let _ = write!(
        o,
        r##"<rect class="cur" x="{x0}" y="{TOP}" width="{}" height="{}" fill="#151d2c"/>"##,
        band_x + 90.0 - x0,
        LOG_H + 8.0
    );
    for m in 0..=fleet_page::HOLE_M as usize {
        let yy = y(m as f64);
        let _ = write!(
            o,
            r##"<line x1="{x0}" x2="{}" y1="{yy:.1}" y2="{yy:.1}" stroke="#28344a"/><text x="{}" y="{:.1}" text-anchor="end" style="fill:#93a0b5">{m} m</text>"##,
            band_x + 192.0,
            x0 - 8.0,
            yy + 4.0
        );
    }
    let dx = band_x + 96.0;
    let _ = write!(
        o,
        r##"<g class="deb"><text x="{dx}" y="16" style="fill:#e6ebf3" font-weight="600">Debrief</text><text x="{dx}" y="29" style="fill:#93a0b5">the hidden ground</text>"##
    );
    bands(&mut o, dx, s.hole.debrief());
    o.push_str("</g></svg>");
    o
}

/// Why the hole ended, in the crew's words.
fn why(h: &Hole) -> String {
    let at = h.debrief().last().copied();
    match (h.refused, at) {
        (false, _) => format!("It reached the {} m target.", fleet_page::HOLE_M),
        (true, Some(Material::Rock)) => format!("The rotary head stalled at the rig's {} kN·m limit on rock: a corestone or the rockhead. The torque jumped in one second, so no reading could warn first.", rig::RIG_10M.torque_knm),
        (true, m) => format!("The rotary head stalled at the rig's {} kN·m limit in {}. Friction on the auger flights grows with every metre, and it reached the limit before the ground got hard.", rig::RIG_10M.torque_knm, m.map_or("the ground", |m| name(m)).to_lowercase()),
    }
}

pub fn page(p: &Project) -> Markup {
    let Some(s) = stream(p) else {
        return maud::html! {
            h1 { "A rig hole streams" }
            p.flash.err { "No hole is planned yet. Open the Discovery centre, then the " a href="/discovery/fleet" { "field plan" } "." }
        };
    };
    let end = s.hole.log.last().map_or(0.0, |l| l.t_s);
    let score = mwd::held_out();
    let outlook = rig::outlook(rig::RIG_10M, fleet_page::HOLE_M, 200);
    let kpi = |label: &str, value: String| {
        maud::html! {
            div { div.small.muted { (label) } div style="font-size:22px;font-weight:600;font-variant-numeric:tabular-nums" { (value) } }
        }
    };
    maud::html! {
        h1 { "A rig hole streams: " (s.id) }
        p.lede { "Rig 1 drills the top-ranked hole of the " a href="/discovery/fleet" { "field plan" } ". Its sensors send penetration, torque, thrust and vibration once a second. E34 reads which material the bit is in as the numbers arrive, before anyone sees the ground. Then the debrief shows the ground the simulator hid." }
        div.card {
            div.row style="gap:32px;flex-wrap:wrap" {
                (kpi("Rig stopped at", format!("{:.1} m", s.hole.depth_m())))
                (kpi("Drilling time", format!("{:.0} min", end / 60.0)))
                (kpi("E34 right on this hole", format!("{:.0}% of seconds", s.agree * 100.0)))
                (kpi("Holes this rig stops short", format!("{:.0}% of 200 simulated", outlook.refusal * 100.0)))
            }
            p { b { "Why it stopped: " } (why(&s.hole)) }
            p.small.muted { "The replay runs " (REPLAY_S) " seconds for " (format!("{:.0}", end / 60.0)) " minutes of drilling. " a href="/discovery/mwd" { "Replay" } }
            (maud::PreEscaped(strip(&s)))
        }
        div.card style="margin-top:14px" {
            h2 { "What this shows, and what it does not" }
            ul.small {
                li { "E34 is a random forest trained on 60 simulated holes of the 30 m survey rig. On 30 holes it never saw, it names " (format!("{:.0}%", score.accuracy * 100.0)) " of seconds right; always naming the commonest material would score " (format!("{:.0}%", score.commonest * 100.0)) "." }
                li { "This 10 m rig stops on torque, not on depth. Its readings stop at the 4 kN·m limit, so E34 can name the material but cannot see a corestone coming." }
                li { "The ground, the sensors and the hole are simulated (E32). No auger log in this ground is published, so every coefficient is an assumption until contractor holes calibrate it." }
            }
            p.small.muted { "E32 rig simulator " (crate::layout::badge("assume")) " · E34 MWD lithology " (crate::layout::badge("screen")) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_planned_hole_streams_and_e34_reads_it() {
        let p = Project::demo();
        let s = stream(&p).expect("the sample plans holes");
        assert_eq!(Some(s.id.clone()), fleet_page::first_hole(&p));
        assert_eq!(
            stream(&p).unwrap().hole,
            s.hole,
            "the same plan drills the same hole"
        );
        let truth = s.hole.debrief();
        assert_eq!(s.calls.len(), truth.len());
        let same = s.calls.iter().zip(truth).filter(|(a, b)| a == b).count();
        assert!((s.agree - same as f64 / truth.len() as f64).abs() < 1e-12);
        assert!(s.agree > 0.5, "E34 reads this hole: {}", s.agree);
        assert!(
            why(&s.hole).contains("kN·m") || !s.hole.refused,
            "{}",
            why(&s.hole)
        );
    }

    #[test]
    fn the_page_streams_the_log_then_the_debrief() {
        let h = page(&Project::demo()).into_string();
        for words in ["Why it stopped", "E34", "Debrief", "Torque", "<svg"] {
            assert!(h.contains(words), "{words}");
        }
        let new = Project::from_parts("new".into(), false, Vec::new(), Default::default());
        let h = page(&new).into_string();
        assert!(
            h.contains("Why it stopped"),
            "a new company's plan has holes too"
        );
    }
}
