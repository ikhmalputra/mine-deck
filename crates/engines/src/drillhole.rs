//! E2 Drillhole desurvey and compositing.
//!
//! - **Desurvey:** minimum curvature between survey stations. Within an
//!   interval the direction is interpolated along the arc, so a point is exact
//!   for a hole that follows a circular arc.
//! - **Compositing:** fixed length within each domain run, length-weighted,
//!   never across a domain boundary. Metal (grade × length) is conserved.
//! - **References:** a vertical hole and a straight inclined hole are exact; a
//!   quarter-circle build is exact at its end and midpoint (1e-9 m); composite
//!   grade equals the length-weighted mean to 1e-12; metal is conserved.
//! - **Limits:** holes with no downhole survey are drawn straight from the
//!   collar's azimuth and dip and flagged "collar azimuth and dip only".
//!
//! Coordinates: x east, y north, z elevation (up). Azimuth in degrees clockwise
//! from north; dip in degrees, negative downwards (−90 is vertical down).

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E2 desurvey and compositing";

/// A point in a projected CRS, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xyz {
    /// Easting.
    pub x: f64,
    /// Northing.
    pub y: f64,
    /// Elevation.
    pub z: f64,
}

/// The top of a hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collar {
    /// Position.
    pub at: Xyz,
    /// Planned azimuth, degrees.
    pub azimuth: f64,
    /// Planned dip, degrees (negative down).
    pub dip: f64,
}

/// One downhole survey station.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Measured depth along the hole, m.
    pub depth: f64,
    /// Azimuth, degrees.
    pub azimuth: f64,
    /// Dip, degrees (negative down).
    pub dip: f64,
}

/// A desurveyed hole.
#[derive(Debug, Clone, PartialEq)]
pub struct Hole {
    collar: Xyz,
    /// Stations with depth, unit direction and position, from the collar down.
    nodes: Vec<(f64, [f64; 3], Xyz)>,
    /// True if no downhole survey was given.
    pub collar_only: bool,
}

/// Unit vector down a straight hole (east, north, up).
pub fn direction(azimuth: f64, dip: f64) -> [f64; 3] {
    let (a, d) = (azimuth.to_radians(), dip.to_radians());
    [d.cos() * a.sin(), d.cos() * a.cos(), d.sin()]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn slerp(t1: [f64; 3], t2: [f64; 3], beta: f64, f: f64) -> [f64; 3] {
    if beta < 1e-12 {
        return t1;
    }
    let (s, a, b) = (beta.sin(), ((1.0 - f) * beta).sin(), (f * beta).sin());
    [0, 1, 2].map(|i| (a * t1[i] + b * t2[i]) / s)
}

fn arc_step(from: Xyz, t1: [f64; 3], t2: [f64; 3], length: f64) -> Xyz {
    let beta = dot(t1, t2).clamp(-1.0, 1.0).acos();
    let rf = if beta < 1e-9 {
        1.0 + beta * beta / 12.0
    } else {
        2.0 / beta * (beta / 2.0).tan()
    };
    let k = length / 2.0 * rf;
    Xyz {
        x: from.x + k * (t1[0] + t2[0]),
        y: from.y + k * (t1[1] + t2[1]),
        z: from.z + k * (t1[2] + t2[2]),
    }
}

impl Hole {
    /// Desurvey a hole by minimum curvature. Stations need not include depth
    /// 0; the first station's direction is used from the collar down to it.
    pub fn desurvey(collar: Collar, stations: &[Station]) -> Hole {
        let mut st: Vec<Station> = stations.to_vec();
        st.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        let collar_only = st.is_empty();
        if collar_only {
            st.push(Station {
                depth: 0.0,
                azimuth: collar.azimuth,
                dip: collar.dip,
            });
        }
        if st[0].depth > 0.0 {
            st.insert(
                0,
                Station {
                    depth: 0.0,
                    ..st[0]
                },
            );
        }
        let mut nodes = Vec::with_capacity(st.len());
        let mut pos = collar.at;
        let mut prev: Option<(f64, [f64; 3])> = None;
        for s in &st {
            let t = direction(s.azimuth, s.dip);
            if let Some((d0, t0)) = prev {
                pos = arc_step(pos, t0, t, s.depth - d0);
            }
            nodes.push((s.depth, t, pos));
            prev = Some((s.depth, t));
        }
        Hole {
            collar: collar.at,
            nodes,
            collar_only,
        }
    }

    /// Position at measured depth `md` (m). Beyond the last station the hole
    /// runs straight on.
    pub fn at(&self, md: f64) -> Xyz {
        if md <= 0.0 {
            return self.collar;
        }
        let i = self.nodes.partition_point(|n| n.0 <= md);
        let (d1, t1, p1) = self.nodes[i - 1];
        match self.nodes.get(i) {
            None => arc_step(p1, t1, t1, md - d1),
            Some(&(d2, t2, _)) => {
                let beta = dot(t1, t2).clamp(-1.0, 1.0).acos();
                let f = (md - d1) / (d2 - d1);
                arc_step(p1, t1, slerp(t1, t2, beta, f), md - d1)
            }
        }
    }
}

/// A sampled interval.
#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    /// From depth, m.
    pub from: f64,
    /// To depth, m.
    pub to: f64,
    /// Grade, any unit.
    pub grade: f64,
    /// Domain code.
    pub domain: String,
}

/// A composite.
#[derive(Debug, Clone, PartialEq)]
pub struct Composite {
    /// From depth, m.
    pub from: f64,
    /// To depth, m.
    pub to: f64,
    /// Domain code.
    pub domain: String,
    /// Length-weighted grade over the sampled length.
    pub grade: f64,
    /// Sampled length inside the composite, m (less than to − from where
    /// there are gaps or at a run's end).
    pub sampled: f64,
}

/// Errors from compositing.
#[derive(Debug, Clone, PartialEq)]
pub enum CompositeError {
    /// Composite length must be positive.
    BadLength,
    /// Interval `n` has to ≤ from, or overlaps the one before.
    BadInterval(usize),
}

/// Composite to fixed `length` within each run of one domain.
///
/// Intervals must be sorted and must not overlap; gaps are allowed and are
/// left unsampled.
pub fn composite(intervals: &[Interval], length: f64) -> Result<Vec<Composite>, CompositeError> {
    if !(length.is_finite() && length > 0.0) {
        return Err(CompositeError::BadLength);
    }
    for (i, iv) in intervals.iter().enumerate() {
        if iv.to <= iv.from || (i > 0 && iv.from < intervals[i - 1].to) {
            return Err(CompositeError::BadInterval(i));
        }
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < intervals.len() {
        let domain = &intervals[start].domain;
        let mut end = start;
        while end + 1 < intervals.len() && intervals[end + 1].domain == *domain {
            end += 1;
        }
        let run = &intervals[start..=end];
        let (s, e) = (run[0].from, run[run.len() - 1].to);
        let n = ((e - s) / length).ceil() as usize;
        for k in 0..n {
            let a = s + k as f64 * length;
            let b = (a + length).min(e);
            let (mut metal, mut sampled) = (0.0, 0.0);
            for iv in run {
                let overlap = iv.to.min(b) - iv.from.max(a);
                if overlap > 0.0 {
                    metal += iv.grade * overlap;
                    sampled += overlap;
                }
            }
            if sampled > 0.0 {
                out.push(Composite {
                    from: a,
                    to: b,
                    domain: domain.clone(),
                    grade: metal / sampled,
                    sampled,
                });
            }
        }
        start = end + 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const ORIGIN: Xyz = Xyz {
        x: 1000.0,
        y: 2000.0,
        z: 300.0,
    };

    fn close(a: Xyz, b: Xyz, tol: f64) -> bool {
        (a.x - b.x).abs() < tol && (a.y - b.y).abs() < tol && (a.z - b.z).abs() < tol
    }

    #[test]
    fn vertical_hole_is_exact() {
        let h = Hole::desurvey(
            Collar {
                at: ORIGIN,
                azimuth: 0.0,
                dip: -90.0,
            },
            &[],
        );
        assert!(h.collar_only);
        let p = h.at(123.4);
        assert!(close(
            p,
            Xyz {
                x: 1000.0,
                y: 2000.0,
                z: 300.0 - 123.4
            },
            1e-9
        ));
    }

    #[test]
    fn straight_inclined_hole_is_exact() {
        let st = [
            Station {
                depth: 0.0,
                azimuth: 90.0,
                dip: -60.0,
            },
            Station {
                depth: 200.0,
                azimuth: 90.0,
                dip: -60.0,
            },
        ];
        let h = Hole::desurvey(
            Collar {
                at: ORIGIN,
                azimuth: 90.0,
                dip: -60.0,
            },
            &st,
        );
        let p = h.at(100.0);
        let want = Xyz {
            x: 1000.0 + 50.0,
            y: 2000.0,
            z: 300.0 - 100.0 * 60f64.to_radians().sin(),
        };
        assert!(close(p, want, 1e-9), "{p:?}");
    }

    #[test]
    fn quarter_circle_build_is_exact_at_end_and_midpoint() {
        // From vertical to horizontal (east) on a radius of 100 m.
        let r = 100.0;
        let md = PI * r / 2.0;
        let st = [
            Station {
                depth: 0.0,
                azimuth: 90.0,
                dip: -90.0,
            },
            Station {
                depth: md,
                azimuth: 90.0,
                dip: 0.0,
            },
        ];
        let h = Hole::desurvey(
            Collar {
                at: ORIGIN,
                azimuth: 90.0,
                dip: -90.0,
            },
            &st,
        );
        assert!(close(
            h.at(md),
            Xyz {
                x: 1000.0 + r,
                y: 2000.0,
                z: 300.0 - r
            },
            1e-9
        ));
        let half = PI / 4.0;
        let mid = Xyz {
            x: 1000.0 + r * (1.0 - half.cos()),
            y: 2000.0,
            z: 300.0 - r * half.sin(),
        };
        assert!(close(h.at(md / 2.0), mid, 1e-9), "{:?}", h.at(md / 2.0));
    }

    fn iv(from: f64, to: f64, grade: f64, domain: &str) -> Interval {
        Interval {
            from,
            to,
            grade,
            domain: domain.into(),
        }
    }

    #[test]
    fn composites_honour_domains_and_conserve_metal() {
        let ivs = [
            iv(0.0, 0.7, 1.2, "ox"),
            iv(0.7, 1.9, 0.4, "ox"),
            iv(1.9, 2.5, 3.1, "fr"),
            iv(2.8, 4.1, 2.2, "fr"), // gap 2.5–2.8
        ];
        let c = composite(&ivs, 1.0).unwrap();
        assert!(c
            .iter()
            .all(|c| c.domain == "ox" && c.to <= 1.9 || c.domain == "fr" && c.from >= 1.9));
        let metal_in: f64 = ivs.iter().map(|i| i.grade * (i.to - i.from)).sum();
        let metal_out: f64 = c.iter().map(|c| c.grade * c.sampled).sum();
        assert!((metal_in - metal_out).abs() < 1e-12 * metal_in);
        // First composite: 0.7 m at 1.2 and 0.3 m at 0.4.
        assert!((c[0].grade - (0.7 * 1.2 + 0.3 * 0.4) / 1.0).abs() < 1e-12);
    }

    #[test]
    fn overlapping_intervals_are_refused() {
        let ivs = [iv(0.0, 1.0, 1.0, "a"), iv(0.5, 2.0, 1.0, "a")];
        assert_eq!(composite(&ivs, 1.0), Err(CompositeError::BadInterval(1)));
    }
}
