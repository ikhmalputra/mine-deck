//! Small SVG builders: maps, heat grids, histograms, line and scatter charts.
//! Everything is drawn on the server; the browser only displays it.

use std::fmt::Write;

/// A sequential ramp for scores (dark to light).
pub const RAMP: [&str; 9] = [
    "#13233f", "#1b3a63", "#1f5582", "#22719b", "#2f8fa8", "#52aaa8", "#8cc29d", "#c9d88f",
    "#f4e98a",
];

/// Colour for `t` in 0–1 from the ramp.
pub fn ramp(t: f64) -> &'static str {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    RAMP[((t * (RAMP.len() - 1) as f64).round()) as usize]
}

/// Grade classes for gold, g/t, with their colours.
pub const GRADE_CLASSES: [(f64, &str, &str); 6] = [
    (0.0, "#55606e", "< 0.1"),
    (0.1, "#3f7fbf", "0.1–0.3"),
    (0.3, "#3fae8f", "0.3–0.5"),
    (0.5, "#d9c24a", "0.5–1"),
    (1.0, "#e8833a", "1–3"),
    (3.0, "#d6453d", "≥ 3"),
];

pub fn grade_colour(g: f64) -> &'static str {
    let mut c = GRADE_CLASSES[0].1;
    for (lo, col, _) in GRADE_CLASSES {
        if g >= lo {
            c = col;
        }
    }
    c
}

/// Escape text for HTML or SVG: names can come from imported files.
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn grade_legend() -> String {
    let mut s = String::from("<div class=legend>");
    for (_, c, l) in GRADE_CLASSES {
        let _ = write!(s, "<span><i style=\"background:{c}\"></i>{l} g/t</span>");
    }
    s.push_str("</div>");
    s
}

pub fn ramp_legend(lo: &str, hi: &str) -> String {
    let stops: Vec<String> = RAMP
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{c} {}%", i * 100 / (RAMP.len() - 1)))
        .collect();
    format!(
        "<div class=legend><span>{lo}</span><b class=bar style=\"background:linear-gradient(90deg,{})\"></b><span>{hi}</span></div>",
        stops.join(",")
    )
}

/// Maps world coordinates onto an SVG viewport (y up in the world).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub w: f64,
    pub h: f64,
    pub pad: f64,
}

impl Frame {
    /// A frame that keeps the world's aspect ratio for a given width.
    pub fn fit(x0: f64, x1: f64, y0: f64, y1: f64, w: f64, pad: f64) -> Frame {
        let inner = w - 2.0 * pad;
        let h = inner * (y1 - y0) / (x1 - x0) + 2.0 * pad;
        Frame {
            x0,
            x1,
            y0,
            y1,
            w,
            h,
            pad,
        }
    }

    pub fn px(&self, x: f64) -> f64 {
        self.pad + (x - self.x0) / (self.x1 - self.x0) * (self.w - 2.0 * self.pad)
    }

    pub fn py(&self, y: f64) -> f64 {
        self.h - self.pad - (y - self.y0) / (self.y1 - self.y0) * (self.h - 2.0 * self.pad)
    }

    pub fn open(&self, class: &str) -> String {
        format!(
            "<svg class=\"{class}\" viewBox=\"0 0 {:.0} {:.0}\" xmlns=\"http://www.w3.org/2000/svg\">",
            self.w, self.h
        )
    }

    /// Ticks and labels on all four sides of the plot area.
    pub fn axes(&self, xlabel: &str, ylabel: &str) -> String {
        let mut s = String::new();
        let (l, r, t, b) = (self.pad, self.w - self.pad, self.pad, self.h - self.pad);
        let _ = write!(
            s,
            "<rect x=\"{l:.1}\" y=\"{t:.1}\" width=\"{:.1}\" height=\"{:.1}\" class=frame />",
            r - l,
            b - t
        );
        for v in nice_ticks(self.x0, self.x1, 6) {
            let x = self.px(v);
            let _ = write!(
                s,
                "<line x1=\"{x:.1}\" y1=\"{b:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" class=tick /><text x=\"{x:.1}\" y=\"{:.1}\" class=tl text-anchor=middle>{}</text>",
                b + 4.0,
                b + 16.0,
                short(v)
            );
        }
        for v in nice_ticks(self.y0, self.y1, 5) {
            let y = self.py(v);
            let _ = write!(
                s,
                "<line x1=\"{:.1}\" y1=\"{y:.1}\" x2=\"{l:.1}\" y2=\"{y:.1}\" class=tick /><text x=\"{:.1}\" y=\"{:.1}\" class=tl text-anchor=end>{}</text>",
                l - 4.0,
                l - 6.0,
                y + 4.0,
                short(v)
            );
        }
        if !xlabel.is_empty() {
            let _ = write!(
                s,
                "<text x=\"{:.1}\" y=\"{:.1}\" class=al text-anchor=middle>{}</text>",
                (l + r) / 2.0,
                self.h - 4.0,
                esc(xlabel)
            );
        }
        if !ylabel.is_empty() {
            let _ = write!(
                s,
                "<text x=\"12\" y=\"{:.1}\" class=al text-anchor=middle transform=\"rotate(-90 12 {:.1})\">{}</text>",
                (t + b) / 2.0,
                (t + b) / 2.0,
                esc(ylabel)
            );
        }
        s
    }
}

/// Round tick values across a range.
pub fn nice_ticks(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) {
        return vec![lo];
    }
    let raw = (hi - lo) / n as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * mag)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * mag);
    let mut v = (lo / step).ceil() * step;
    let mut out = Vec::new();
    while v <= hi + step * 1e-9 {
        out.push(if v.abs() < step * 1e-9 { 0.0 } else { v });
        v += step;
    }
    out
}

/// A compact number label.
pub fn short(v: f64) -> String {
    let a = v.abs();
    if a >= 1e9 {
        format!("{:.1}b", v / 1e9)
    } else if a >= 1e6 {
        format!("{:.1}m", v / 1e6)
    } else if a >= 1e4 {
        format!("{:.0}k", v / 1e3)
    } else if a >= 100.0 || v == v.trunc() {
        format!("{v:.0}")
    } else if a >= 1.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// A grid of cells as one path per colour, so large grids stay small.
pub fn heat_grid(
    f: &Frame,
    nx: usize,
    ny: usize,
    x0: f64,
    y0: f64,
    cell: f64,
    colour: impl Fn(usize) -> Option<&'static str>,
) -> String {
    let mut paths: Vec<(&'static str, String)> = Vec::new();
    let cw = f.px(x0 + cell) - f.px(x0);
    let ch = f.py(y0) - f.py(y0 + cell);
    for j in 0..ny {
        for i in 0..nx {
            let Some(c) = colour(j * nx + i) else {
                continue;
            };
            let x = f.px(x0 + i as f64 * cell);
            let y = f.py(y0 + (j + 1) as f64 * cell);
            let d = match paths.iter_mut().find(|(k, _)| *k == c) {
                Some((_, d)) => d,
                None => {
                    paths.push((c, String::new()));
                    &mut paths.last_mut().expect("pushed").1
                }
            };
            let _ = write!(
                d,
                "M{x:.1} {y:.1}h{:.2}v{:.2}h{:.2}z",
                cw + 0.3,
                ch + 0.3,
                -(cw + 0.3)
            );
        }
    }
    paths
        .into_iter()
        .map(|(c, d)| format!("<path fill=\"{c}\" d=\"{d}\"/>"))
        .collect()
}

/// A histogram with optional labelled markers (e.g. P90, P50, P10).
pub fn histogram(values: &[f64], bins: usize, xlabel: &str, markers: &[(&str, f64)]) -> String {
    let w = 520.0;
    let h = 220.0;
    if values.is_empty() {
        return "<p class=muted>No values to plot.</p>".into();
    }
    let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (lo, hi) = if hi > lo {
        (lo, hi)
    } else {
        (lo - 0.5, hi + 0.5)
    };
    let mut counts = vec![0usize; bins];
    for v in values {
        let k = (((v - lo) / (hi - lo)) * bins as f64).floor() as usize;
        counts[k.min(bins - 1)] += 1;
    }
    let max = *counts.iter().max().unwrap_or(&1) as f64;
    let f = Frame {
        x0: lo,
        x1: hi,
        y0: 0.0,
        y1: max * 1.1,
        w,
        h,
        pad: 38.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes(xlabel, "count"));
    let bw = (hi - lo) / bins as f64;
    for (k, c) in counts.iter().enumerate() {
        let x = f.px(lo + k as f64 * bw);
        let x2 = f.px(lo + (k + 1) as f64 * bw);
        let y = f.py(*c as f64);
        let _ = write!(
            s,
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" class=bar />",
            (x2 - x - 1.0).max(0.5),
            f.py(0.0) - y
        );
    }
    for (i, (label, v)) in markers.iter().enumerate() {
        let x = f.px(*v);
        let _ = write!(
            s,
            "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" class=marker /><text x=\"{x:.1}\" y=\"{:.1}\" class=ml text-anchor=middle>{}</text>",
            f.pad,
            f.h - f.pad,
            f.pad - 6.0 + (i % 2) as f64 * 0.0,
            esc(label)
        );
    }
    s.push_str("</svg>");
    s
}

/// [`lines`] at a chosen size.
pub fn lines_w(
    series: &[(&str, &str, Vec<(f64, f64)>)],
    xlabel: &str,
    ylabel: &str,
    zero_line: bool,
    w: f64,
    h: f64,
) -> String {
    let pts: Vec<(f64, f64)> = series.iter().flat_map(|s| s.2.iter().copied()).collect();
    if pts.is_empty() {
        return "<p class=muted>No values to plot.</p>".into();
    }
    let (mut x0, mut x1, mut y0, mut y1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (x, y) in &pts {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    if zero_line {
        y0 = y0.min(0.0);
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    if y1 <= y0 {
        y1 = y0 + 1.0;
    }
    let pad = (y1 - y0) * 0.06;
    let f = Frame {
        x0,
        x1,
        y0: y0 - pad,
        y1: y1 + pad,
        w,
        h,
        pad: 42.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes(xlabel, ylabel));
    if zero_line && f.y0 < 0.0 {
        let y = f.py(0.0);
        let _ = write!(
            s,
            "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" class=zero />",
            f.pad,
            f.w - f.pad
        );
    }
    for (name, colour, p) in series {
        let d: Vec<String> = p
            .iter()
            .enumerate()
            .map(|(i, (x, y))| {
                format!(
                    "{}{:.1} {:.1}",
                    if i == 0 { "M" } else { "L" },
                    f.px(*x),
                    f.py(*y)
                )
            })
            .collect();
        let _ = write!(s, "<path d=\"{}\" fill=none stroke=\"{colour}\" stroke-width=2.2><title>{}</title></path>", d.join(""), esc(name));
        for (x, y) in p {
            let _ = write!(
                s,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=2.6 fill=\"{colour}\" />",
                f.px(*x),
                f.py(*y)
            );
        }
    }
    s.push_str("</svg>");
    if series.len() > 1 {
        s.push_str("<div class=legend>");
        for (name, colour, _) in series {
            let _ = write!(
                s,
                "<span><i style=\"background:{colour}\"></i>{}</span>",
                esc(name)
            );
        }
        s.push_str("</div>");
    }
    s
}

/// A scatter plot.
pub fn scatter(pts: &[(f64, f64)], xlabel: &str, ylabel: &str, log: bool) -> String {
    let tr = |v: f64| if log { v.max(1e-6).log10() } else { v };
    let p: Vec<(f64, f64)> = pts.iter().map(|(x, y)| (tr(*x), tr(*y))).collect();
    if p.is_empty() {
        return "<p class=muted>No pairs to plot.</p>".into();
    }
    let (mut x0, mut x1, mut y0, mut y1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (x, y) in &p {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    if y1 <= y0 {
        y1 = y0 + 1.0;
    }
    let f = Frame {
        x0,
        x1,
        y0,
        y1,
        w: 520.0,
        h: 260.0,
        pad: 42.0,
    };
    let mut s = f.open("chart");
    let suffix = if log { " (log₁₀)" } else { "" };
    s.push_str(&f.axes(&format!("{xlabel}{suffix}"), &format!("{ylabel}{suffix}")));
    for (x, y) in &p {
        let _ = write!(
            s,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=2.2 class=dot />",
            f.px(*x),
            f.py(*y)
        );
    }
    s.push_str("</svg>");
    s
}
