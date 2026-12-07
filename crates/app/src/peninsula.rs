//! Peninsular Malaysia: E5 learned from real gold sites on public data.
//!
//! Unlike the demo tenement, nothing here is invented. The cells, the layers
//! and the sites come from `tools/peninsula/build.py` (sources in
//! `crates/app/data/SOURCES.md`). The engine (`learn`) fits a logistic
//! regression to where gold is known and is tested by hiding each group of
//! sites in turn.

use std::sync::OnceLock;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::learn::{self, Fit, HeldOut, Problem};

use crate::layout::{badge, stat};
use crate::store::parse_csv;

/// Grid of the build: west and north edges, cell size (degrees), size.
pub const LON0: f64 = 100.25;
pub const LAT1: f64 = 6.75;
pub const CELL: f64 = 0.025;
pub const NX: usize = 170;
pub const NY: usize = 220;
/// Sites closer than this (km) form one group, hidden together.
pub const LINK_KM: f64 = 25.0;
/// Ground this close (km) to a hidden group is left out of the refit.
pub const BUFFER_KM: f64 = 25.0;
/// L2 penalty on the feature weights.
pub const L2: f64 = 10.0;
/// Bootstrap refits for the spread.
pub const BOOT: u32 = 40;

/// What each feature is, as the page names it.
pub const FEATURES: [(&str, &str); 7] = [
    (
        "Elevation",
        "mean height of the cell, log of metres (Copernicus GLO-90)",
    ),
    (
        "Slope",
        "mean slope in the cell, degrees (Copernicus GLO-90)",
    ),
    (
        "Relief",
        "spread of heights inside the cell, log of metres (Copernicus GLO-90)",
    ),
    (
        "Distance to granite",
        "to the nearest mapped granite or other intrusion, log of km (world geology map)",
    ),
    (
        "Palaeozoic sediments",
        "cell on Palaeozoic sedimentary rocks (world geology map)",
    ),
    (
        "Mesozoic granite",
        "cell on Mesozoic intrusive rocks (world geology map)",
    ),
    (
        "Mesozoic sediments",
        "cell on Mesozoic sedimentary rocks (world geology map)",
    ),
];
const UNITS: [&str; 3] = [
    "Paleozoic sedimentary rocks",
    "Mesozoic intrusive rocks",
    "Mesozoic sedimentary rocks",
];

/// One land cell.
pub struct Cell {
    pub i: usize,
    pub j: usize,
    pub lon: f64,
    pub lat: f64,
    pub x: Vec<f64>,
    pub mag_missing: bool,
}

/// One known gold site.
pub struct Site {
    pub name: String,
    pub lon: f64,
    pub lat: f64,
    pub status: String,
    pub source: String,
    pub cell: usize,
}

/// A place the model ranks high that no listed site is near.
pub struct Lead {
    pub lon: f64,
    pub lat: f64,
    pub rank: f64,
    pub sd: f64,
    pub near: String,
    pub near_km: f64,
}

/// Everything the page shows, computed once.
pub struct Model {
    pub cells: Vec<Cell>,
    pub sites: Vec<Site>,
    pub fit: Fit,
    pub held: HeldOut,
    pub rank: Vec<f64>,
    pub boot_sd: Vec<f64>,
    pub leads: Vec<Lead>,
}

pub(crate) fn km(lon: f64, lat: f64) -> (f64, f64) {
    (
        (lon - 102.0) * 111.32 * 4.0f64.to_radians().cos(),
        lat * 110.57,
    )
}

fn load() -> Model {
    let (head, rows) = parse_csv(include_str!("../data/peninsula.csv")).expect("peninsula.csv");
    let col = |n: &str| head.iter().position(|h| h == n).expect("column");
    let (ci, cj, ce, cs, cr, cm, cg, cgeo) = (
        col("i"),
        col("j"),
        col("elev_m"),
        col("slope_deg"),
        col("relief_m"),
        col("mag_nt"),
        col("granite_km"),
        col("geology"),
    );
    let f = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    let mut cells = Vec::with_capacity(rows.len());
    for r in &rows {
        let (i, j): (usize, usize) = (r[ci].parse().expect("i"), r[cj].parse().expect("j"));
        let geology = r[cgeo].clone();
        let mut x = vec![
            f(&r[ce]).max(1.0).ln(),
            f(&r[cs]),
            f(&r[cr]).ln_1p(),
            f(&r[cg]).ln_1p(),
        ];
        x.extend(UNITS.iter().map(|u| if geology == *u { 1.0 } else { 0.0 }));
        if x.iter().any(|v| !v.is_finite()) {
            continue;
        }
        cells.push(Cell {
            i,
            j,
            lon: LON0 + (i as f64 + 0.5) * CELL,
            lat: LAT1 - (j as f64 + 0.5) * CELL,
            x,
            mag_missing: !f(&r[cm]).is_finite(),
        });
    }
    let mut at = vec![None; NX * NY];
    for (k, c) in cells.iter().enumerate() {
        at[c.j * NX + c.i] = Some(k);
    }
    let (sh, srows) = parse_csv(include_str!("../data/peninsula_sites.csv")).expect("sites");
    let sc = |n: &str| sh.iter().position(|h| h == n).expect("column");
    let sites: Vec<Site> = srows
        .iter()
        .filter_map(|r| {
            let (lon, lat) = (f(&r[sc("lon")]), f(&r[sc("lat")]));
            let (i, j) = (
                ((lon - LON0) / CELL) as usize,
                ((LAT1 - lat) / CELL) as usize,
            );
            let cell = (i < NX && j < NY).then(|| at[j * NX + i]).flatten()?;
            Some(Site {
                name: r[sc("name")].trim().to_string(),
                lon,
                lat,
                status: r[sc("status")].trim().to_string(),
                source: r[sc("source")].clone(),
                cell,
            })
        })
        .collect();
    let pb = Problem {
        x: cells.iter().map(|c| c.x.clone()).collect(),
        xy: cells.iter().map(|c| km(c.lon, c.lat)).collect(),
        sites: sites.iter().map(|s| s.cell).collect(),
        l2: L2,
    };
    let fit = pb.fit_all().expect("fit");
    let held = learn::held_out(&pb, LINK_KM, BUFFER_KM).expect("held out");
    let rank = learn::ranks(&pb.x.iter().map(|r| fit.score(r)).collect::<Vec<_>>());
    let (_, boot_sd) = learn::bootstrap(&pb, LINK_KM, BOOT, 20_261_206).expect("bootstrap");
    // Leads: best ground at least 20 km from any listed site and 25 km apart.
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by(|&a, &b| rank[a].total_cmp(&rank[b]));
    let mut leads: Vec<Lead> = Vec::new();
    for k in order {
        if rank[k] > 0.10 || leads.len() == 8 {
            break;
        }
        let p = km(cells[k].lon, cells[k].lat);
        let d = |q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1);
        let (near, near_km) = sites
            .iter()
            .map(|s| (s, d(km(s.lon, s.lat))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or((String::new(), f64::INFINITY), |(s, x)| (s.name.clone(), x));
        let square = |lon: f64, lat: f64| (lon.floor() as i32, lat.floor() as i32);
        let crowded = leads
            .iter()
            .filter(|l| square(l.lon, l.lat) == square(cells[k].lon, cells[k].lat))
            .count()
            >= 2;
        if near_km < 20.0 || crowded || leads.iter().any(|l| d(km(l.lon, l.lat)) < 25.0) {
            continue;
        }
        leads.push(Lead {
            lon: cells[k].lon,
            lat: cells[k].lat,
            rank: rank[k],
            sd: boot_sd[k],
            near,
            near_km,
        });
    }
    Model {
        cells,
        sites,
        fit,
        held,
        rank,
        boot_sd,
        leads,
    }
}

/// The model, built on first use.
pub fn model() -> &'static Model {
    static M: OnceLock<Model> = OnceLock::new();
    M.get_or_init(load)
}

fn band(rank: f64) -> [u8; 3] {
    match rank {
        r if r < 0.02 => [242, 122, 58],
        r if r < 0.05 => [226, 180, 74],
        r if r < 0.10 => [140, 178, 86],
        r if r < 0.20 => [47, 122, 116],
        r if r < 0.40 => [38, 74, 92],
        _ => [29, 39, 53],
    }
}

/// The map as a PNG, one pixel per cell: `rank` (bands of the best ground)
/// or `sd` (how much a cell's rank moves when the sites are resampled).
pub fn png(view: &str) -> Vec<u8> {
    let m = model();
    let hi = m.boot_sd.iter().copied().fold(0.0, f64::max).max(1e-9);
    let mut px = vec![0u8; NX * NY * 4];
    for (k, c) in m.cells.iter().enumerate() {
        let rgb = if view == "sd" {
            let t = (m.boot_sd[k] / hi).clamp(0.0, 1.0);
            [
                (30.0 + 215.0 * t) as u8,
                (40.0 + 120.0 * t) as u8,
                (60.0 + 20.0 * (1.0 - t)) as u8,
            ]
        } else {
            band(m.rank[k])
        };
        let o = (c.j * NX + c.i) * 4;
        px[o..o + 3].copy_from_slice(&rgb);
        px[o + 3] = 255;
    }
    encode_png(NX, NY, &px)
}

/// A minimal PNG encoder (RGBA, stored deflate blocks).
fn encode_png(w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for &b in data {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if c & 1 == 1 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend_from_slice(&u32::try_from(data.len()).expect("chunk").to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc(&body).to_be_bytes());
    }
    let mut raw = Vec::with_capacity((w * 4 + 1) * h);
    for row in rgba.chunks(w * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (n, b) in blocks.iter().enumerate() {
        z.push(u8::from(n + 1 == blocks.len()));
        let len = u16::try_from(b.len()).expect("block");
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&u32::try_from(w).expect("w").to_be_bytes());
    ihdr.extend_from_slice(&u32::try_from(h).expect("h").to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn pct(r: f64) -> String {
    if r < 0.01 {
        "top 1%".into()
    } else {
        format!("top {:.0}%", (r * 100.0).ceil())
    }
}

fn map_svg(m: &Model, view: &str) -> String {
    let x = |lon: f64, lat: f64| ((lon - LON0) / CELL, (LAT1 - lat) / CELL);
    let mut s = format!(
        r##"<svg viewBox="0 0 {NX} {NY}" class="pmap" role="img" aria-label="Peninsular Malaysia gold prospectivity"><image href="/discovery/peninsula.png?v={view}" x="0" y="0" width="{NX}" height="{NY}" style="image-rendering:pixelated"/>"##
    );
    for lat in [2, 3, 4, 5, 6] {
        let py = (LAT1 - f64::from(lat)) / CELL;
        s += &format!(
            r##"<line x1="0" x2="{NX}" y1="{py}" y2="{py}" stroke="#ffffff14" stroke-width=".3"/><text x="1.5" y="{:.1}" >{lat}°N</text>"##,
            py - 1.0
        );
    }
    for lon in [101, 102, 103, 104] {
        let px = (f64::from(lon) - LON0) / CELL;
        s += &format!(
            r##"<line y1="0" y2="{NY}" x1="{px}" x2="{px}" stroke="#ffffff14" stroke-width=".3"/><text x="{:.1}" y="{}" >{lon}°E</text>"##,
            px + 1.0,
            NY - 2
        );
    }
    for (i, l) in m.leads.iter().enumerate() {
        let (a, b) = x(l.lon, l.lat);
        s += &format!(
            r##"<circle cx="{a:.1}" cy="{b:.1}" r="4.2" fill="none" stroke="#4fb3a9" stroke-width="1"/><text class="lead" x="{:.1}" y="{:.1}">{}</text>"##,
            a + 4.6,
            b - 3.0,
            i + 1
        );
    }
    for (k, st) in m.sites.iter().enumerate() {
        let (a, b) = x(st.lon, st.lat);
        let r = m.held.rank[k];
        s += &format!(
            r##"<path d="M{a:.1} {:.1}l2 3.4h-4z" fill="#fff" stroke="#000" stroke-width=".4"><title>{} · {} · hidden, it ranked in the {}</title></path>"##,
            b - 2.2,
            esc(&st.name),
            esc(&st.status),
            pct(r)
        );
    }
    s + "</svg>"
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Share of hidden sites found against share of ground searched.
fn capture_svg(h: &HeldOut) -> String {
    let (w, ht, pad) = (300.0, 200.0, 40.0);
    let px = |a: f64| pad + a * (w - pad - 8.0);
    let py = |b: f64| ht - pad + 4.0 - b * (ht - pad - 10.0);
    let mut r = h.rank.clone();
    r.sort_by(f64::total_cmp);
    let n = r.len() as f64;
    let mut d = format!("M{:.1} {:.1}", px(0.0), py(0.0));
    for (k, v) in r.iter().enumerate() {
        d += &format!(
            " L{:.1} {:.1} L{:.1} {:.1}",
            px(*v),
            py(k as f64 / n),
            px(*v),
            py((k + 1) as f64 / n)
        );
    }
    d += &format!(" L{:.1} {:.1}", px(1.0), py(1.0));
    let mut s = format!(
        r##"<svg viewBox="0 0 {w} {ht}" class="cap"><path d="M{:.1} {:.1}L{:.1} {:.1}" stroke="#8b97a8" stroke-dasharray="3 3" fill="none"/><path d="{d}" stroke="#e2b44a" stroke-width="2" fill="none"/>"##,
        px(0.0),
        py(0.0),
        px(1.0),
        py(1.0)
    );
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        s += &format!(
            r##"<text x="{:.1}" y="{:.1}" text-anchor="middle">{:.0}%</text><text x="{:.1}" y="{:.1}" text-anchor="end">{:.0}%</text>"##,
            px(t),
            ht - pad + 16.0,
            t * 100.0,
            pad - 4.0,
            py(t) + 3.0,
            t * 100.0
        );
    }
    s += &format!(
        r##"<text x="{:.1}" y="{}" text-anchor="middle">share of the ground searched, best first</text><text x="10" y="{:.1}" transform="rotate(-90 10 {:.1})" text-anchor="middle">hidden sites found</text></svg>"##,
        px(0.5),
        ht - 2.0,
        py(0.5),
        py(0.5)
    );
    s
}

/// The Peninsula section of the Discovery page.
pub fn section(view: &str) -> Markup {
    let m = model();
    let h = &m.held;
    let n = m.sites.len();
    let found10 = (h.captured(0.10) * n as f64).round();
    let mag_gap = m.cells.iter().filter(|c| c.mag_missing).count() as f64 / m.cells.len() as f64;
    // Effects: odds multiplier for one standard deviation (continuous) or for
    // being on the unit (geology), from the fit on every site.
    let effects: Vec<(&str, &str, f64)> = FEATURES
        .iter()
        .enumerate()
        .map(|(k, (name, about))| {
            let e = if k >= 4 {
                m.fit.weights[k] / m.fit.sd[k]
            } else {
                m.fit.weights[k]
            };
            (*name, *about, e.exp())
        })
        .collect();
    let view = if view == "sd" { "sd" } else { "rank" };
    html! {
        section.card.real {
            div.row style="justify-content:space-between;align-items:baseline" {
                h2 style="margin:0" { "Peninsular Malaysia: a gold model learned from real sites" }
                span.small.muted { (learn::ENGINE) (badge("screen")) }
            }
            p.small {
                "Real public data, nothing invented: " (n) " known gold mines and prospects (USGS), terrain from the Copernicus 90 m elevation model and the world geology map, on "
                (m.cells.len()) " cells of 2.8 km. The engine learns which ground the known gold sits on, then ranks all of Malaysia's peninsula. "
                "To test it honestly, each group of nearby sites is hidden in turn (" (h.groups()) " groups), the model is retrained without it, and we see where the hidden sites land."
            }
            div.stats {
                (stat("Hidden sites in the best 10% of ground", &format!("{found10:.0} of {n}"), &format!("guessing finds about {:.0}", n as f64 * 0.1)))
                (stat("Hidden sites in the best 20%", &format!("{:.0} of {n}", h.captured(0.20) * n as f64), &format!("guessing finds about {:.0}", n as f64 * 0.2)))
                (stat("Median rank of a hidden site", &pct(h.median()), "guessing gives top 50%"))
                (stat("New leads", &m.leads.len().to_string(), "best 10% of ground, 20 km from any listed site, at most 2 per degree square"))
            }
            div.grid.g2e style="margin-top:12px" {
                div {
                    form.row method="get" action="/discovery" style="gap:8px;margin-bottom:6px" {
                        label.pick { input type="radio" name="pv" value="rank" checked[view == "rank"] onchange="this.form.submit()"; span { "Where gold is likely" } }
                        label.pick { input type="radio" name="pv" value="sd" checked[view == "sd"] onchange="this.form.submit()"; span { "How sure (spread)" } }
                    }
                    (PreEscaped(map_svg(m, view)))
                    @if view == "rank" {
                        div.legend {
                            @for (lab, r) in [("best 2%", 0.01), ("2–5%", 0.03), ("5–10%", 0.07), ("10–20%", 0.15), ("20–40%", 0.3), ("rest", 0.8)] {
                                @let c = band(r);
                                span { i style=(format!("background:rgb({},{},{})", c[0], c[1], c[2])) {} (lab) }
                            }
                            span { "△ known gold site" } span { i style="border:1px solid #4fb3a9;border-radius:50%;background:none" {} "new lead" }
                        }
                    } @else {
                        p.small.muted { "Brighter: the cell's rank moves more when the " (BOOT) " refits draw the site groups afresh. Bright ground is ranked on thin evidence." }
                    }
                }
                div {
                    h3 { "Does it work? Hidden sites against guessing" }
                    (PreEscaped(capture_svg(h)))
                    p.small.muted { "Gold line above the dashed line means the model finds hidden gold faster than searching at random. Each step is one hidden site." }
                    h3 { "What it learned" }
                    table.t {
                        thead { tr { th { "Evidence" } th.num { "Effect on the odds" } } }
                        tbody {
                            @for (name, about, x) in &effects {
                                tr title=(about) { td { (name) } td.num { @if *x >= 1.0 { (format!("×{x:.2}")) } @else { (format!("÷{:.2}", 1.0 / x)) } } }
                            }
                        }
                    }
                    p.small.muted { "Per standard deviation for terrain and distance; for a geology unit, being on it against the rest. Hover a row for the source." }
                }
            }
            div.grid.g2e style="margin-top:12px" {
                div {
                    h3 { "New leads: high-ranked ground with no listed site" }
                    table.t {
                        thead { tr { th { "#" } th { "Where" } th.num { "Rank" } th.num { "Spread" } th { "Nearest known site" } } }
                        tbody {
                            @for (i, l) in m.leads.iter().enumerate() {
                                tr { td { (i + 1) } td { (format!("{:.3}°N {:.3}°E", l.lat, l.lon)) } td.num { (pct(l.rank)) } td.num { (format!("±{:.0}%", l.sd * 100.0)) } td { (l.near) " (" (format!("{:.0} km", l.near_km)) ")" } }
                            }
                        }
                    }
                    p.small.muted { "A lead is a reason to look, not a deposit: send a geologist and a stream-sediment or soil crew before anything else. With so few sites and a world-scale geology map, the model leans on whichever rock and terrain the largest clusters of sites sit on, so leads are capped at two per degree square. Read the held-out table before trusting any of them." }
                }
                div {
                    h3 { "Each site, hidden" }
                    div style="max-height:300px;overflow:auto" {
                        table.t {
                            thead { tr { th { "Site" } th { "Status" } th.num { "Group" } th.num { "Ranked in" } } }
                            tbody {
                                @for (k, s) in m.sites.iter().enumerate() {
                                    tr title=(s.source) { td { (s.name) } td { (s.status) } td.num { (h.group[k] + 1) } td.num { (pct(h.rank[k])) } }
                                }
                            }
                        }
                    }
                }
            }
            details.deep style="margin-top:12px" {
                summary { "What limits it, and the data that would lift it" }
                ul.small {
                    li { "The geology is a world map (Chorlton 2007), a few units for the whole peninsula. JMG's 1:500,000 geological map of Peninsular Malaysia, with its faults and the Bentong–Raub suture, is the single biggest lift." }
                    li { (format!("{:.0}%", mag_gap * 100.0)) " of the cells have no value in the global magnetic grid (EMAG2v3), and the gaps fall over the Central Belt where the gold is. Filling them would invent data, and flagging them would teach the model that missing means gold, so magnetics is left out. Airborne magnetics and radiometrics (JMG or a new survey) would add structure and alteration." }
                    li { "No geochemistry is public. Stream-sediment gold and arsenic from JMG's regional surveys are what the soil layer does on the tenement, at the scale of the peninsula." }
                    li { "The site list is what USGS compiled, cleaned: five Mersing land parcels from one licence deal, a tin field, a copper skarn and a point 93 km from its mine are dropped, and records within 6 km count as one centre (" code { "tools/peninsula/build.py" } "). Many sites are located only to about 1 km. JMG's mineral occurrence records would add the many small workings and make the background less often wrong." }
                    li { "Rare earths: no ion-adsorption clay deposit is in any open list for Malaysia, so there is nothing to learn from yet. With JMG's REE occurrences, the same engine learns on granite, weathering depth, slope and radiometric thorium." }
                    li { "Background ground is treated as barren, so the scores rank ground; they are not the chance a cell holds a deposit." }
                }
                p.small { "Sources and licences: " a href="https://doi.org/10.5066/P13YRCDU" { "USGS Indo-Pacific mineral industries GIS (2024)" } ", USGS MRDS, Copernicus DEM GLO-90 (© DLR e.V. 2010–2014 and © Airbus 2014–2018, provided under COPERNICUS by the European Union and ESA), EMAG2v3 (NOAA NCEI), Generalized Geology of the World (GSC Open File 5529) via Macrostrat (CC-BY 4.0). Built by " code { "tools/peninsula/build.py" } "." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sites closer than this (km) are one centre and one label (`build.py` MERGE_KM).
    const MERGE_KM: f64 = 6.0;

    #[test]
    fn real_data_loads_and_model_beats_guessing() {
        let m = model();
        assert!(m.cells.len() > 15_000);
        assert!(m.sites.len() >= 18, "{} sites", m.sites.len());
        assert_eq!(m.held.rank.len(), m.sites.len());
        // Hidden sites rank better than halfway: the model has learned something.
        assert!(m.held.median() < 0.5, "median {}", m.held.median());
        let p = png("rank");
        assert_eq!(&p[1..4], b"PNG");
    }

    /// The label faults found in `reports/Gold and REE prospectivity models.md`.
    #[test]
    fn gold_labels_hold_no_known_faults() {
        let m = model();
        let names: Vec<&str> = m.sites.iter().map(|s| s.name.as_str()).collect();
        // Tenure parcels of one licence deal, a tin field, a copper skarn, a misplaced point.
        for bad in [
            "Land in Padang Endau",
            "Land in Penyabong",
            "Land in Tenglu",
            "Mersing",
            "Tenggaroh Prospect",
            "Jelebu Tin Field",
            "Fortress Mengapur",
        ] {
            assert!(!names.contains(&bad), "{bad} is not a gold occurrence");
        }
        assert!(
            !m.sites
                .iter()
                .any(|s| s.name == "Mine in Lubuk Mandi" && (s.lat - 4.41).abs() < 0.05),
            "Lubuk Mandi sits 93 km from the mine"
        );
        assert!(names.contains(&"Selinsing"), "Selinsing is missing");
        assert!(names.contains(&"Tersang"), "Tersang is missing");
        // A merge keeps the precisely located record (USGS location E) over a rough one.
        assert!(names.contains(&"Penjom Mine"), "Penjom is missing");
        // One label per centre: no two sites closer than the merge distance.
        for (a, s) in m.sites.iter().enumerate() {
            for t in &m.sites[a + 1..] {
                let (p, q) = (km(s.lon, s.lat), km(t.lon, t.lat));
                let d = (p.0 - q.0).hypot(p.1 - q.1);
                assert!(
                    d > MERGE_KM,
                    "{} and {} are {d:.1} km apart",
                    s.name,
                    t.name
                );
            }
        }
    }
}
