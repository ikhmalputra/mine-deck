//! E40: where to collar a hole so it cuts a planar target at a chosen depth,
//! and how wide an intercept really is.
//!
//! - **Aim:** the hole is drilled from the dip side, square to strike, towards
//!   the trace. It meets the plane `depth` metres below its collar.
//! - **True width:** an intercept's length times |hole direction · plane
//!   normal|. Square to strike this is sin(plane dip + hole plunge).
//! - **Reference:** exact geometry. The planned hole, desurveyed by E2, meets
//!   the plane at the aimed depth.
//! - **Limits:** flat ground at the collar's height, and a planar target.
//!
//! Coordinates as E2: x east, y north, z up; azimuth clockwise from north;
//! dip negative down. A plane dips to the side at strike + 90°.

use crate::drillhole::direction;

/// Engine name in reports and checks.
pub const ENGINE: &str = "E40 drill planner";

/// A planned hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Planned {
    /// Collar easting, m.
    pub x: f64,
    /// Collar northing, m.
    pub y: f64,
    /// Azimuth, degrees.
    pub azimuth: f64,
    /// Dip, degrees (negative down).
    pub dip: f64,
    /// Planned length, m: to the plane plus the tail, up to the next 10 m.
    pub length: f64,
    /// Measured depth where the hole meets the plane, m.
    pub cut_at: f64,
    /// True width over intercept length.
    pub true_ratio: f64,
}

/// The upward unit normal of a plane.
pub fn normal(strike: f64, dip: f64) -> [f64; 3] {
    let (dd, d) = ((strike + 90.0).to_radians(), dip.to_radians());
    [dd.sin() * d.sin(), dd.cos() * d.sin(), d.cos()]
}

/// True width of an intercept `length` m long down a straight hole.
pub fn true_width(length: f64, azimuth: f64, dip: f64, strike: f64, plane_dip: f64) -> f64 {
    let (h, n) = (direction(azimuth, dip), normal(strike, plane_dip));
    length * (h[0] * n[0] + h[1] * n[1] + h[2] * n[2]).abs()
}

/// A hole from the dip side of the trace point `(x, y)`, square to strike,
/// plunging `plunge` degrees, that meets the plane `depth` m below its collar,
/// then runs `tail` m on. `None` when the hole runs within 3° of the plane or
/// an angle is outside 0–90°.
pub fn aim(
    (x, y): (f64, f64),
    strike: f64,
    plane_dip: f64,
    plunge: f64,
    depth: f64,
    tail: f64,
) -> Option<Planned> {
    let square = |a: f64| a > 0.0 && a <= 90.0;
    if !square(plane_dip)
        || !square(plunge)
        || (plane_dip + plunge).to_radians().sin() < 3f64.to_radians().sin()
    {
        return None;
    }
    let (a, b) = (plane_dip.to_radians(), plunge.to_radians());
    let cut_at = depth / b.sin();
    // The plane is depth / tan(dip) to the dip side at that depth; the hole
    // covers cut_at · cos(plunge) of ground to get there.
    let back = depth / a.tan() + cut_at * b.cos();
    let dd = (strike + 90.0).to_radians();
    let azimuth = (strike + 270.0).rem_euclid(360.0);
    Some(Planned {
        x: x + back * dd.sin(),
        y: y + back * dd.cos(),
        azimuth,
        dip: -plunge,
        length: ((cut_at + tail) / 10.0).ceil() * 10.0,
        cut_at,
        true_ratio: true_width(1.0, azimuth, -plunge, strike, plane_dip),
    })
}

/// The reference: four planned holes, desurveyed by E2, against the plane
/// they were aimed at. The largest miss, m, in height or off the plane.
pub fn reference_miss() -> f64 {
    use crate::drillhole::{Collar, Hole, Xyz};
    [
        (40.0, 65.0, 55.0, 80.0),
        (300.0, 45.0, 60.0, 50.0),
        (0.0, 90.0, 50.0, 120.0),
        (135.0, 30.0, 90.0, 40.0),
    ]
    .iter()
    .map(|&(strike, dip, plunge, depth)| {
        let Some(p) = aim((1000.0, 2000.0), strike, dip, plunge, depth, 40.0) else {
            return f64::INFINITY;
        };
        let at = Xyz {
            x: p.x,
            y: p.y,
            z: 0.0,
        };
        let cut = Hole::desurvey(
            Collar {
                at,
                azimuth: p.azimuth,
                dip: p.dip,
            },
            &[],
        )
        .at(p.cut_at);
        let n = normal(strike, dip);
        let off = (cut.x - 1000.0) * n[0] + (cut.y - 2000.0) * n[1] + cut.z * n[2];
        off.abs().max((cut.z + depth).abs())
    })
    .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drillhole::{Collar, Hole, Xyz};

    /// Signed distance of a point from the plane through `(x0, y0, z0)`.
    fn off_plane(p: Xyz, at: (f64, f64, f64), strike: f64, dip: f64) -> f64 {
        let n = normal(strike, dip);
        (p.x - at.0) * n[0] + (p.y - at.1) * n[1] + (p.z - at.2) * n[2]
    }

    #[test]
    fn the_reference_holes_meet_their_plane() {
        assert!(reference_miss() < 1e-9, "{}", reference_miss());
    }

    #[test]
    fn the_planned_hole_meets_the_plane_at_the_aimed_depth() {
        for (strike, dip, plunge, depth) in [
            // 73.2 m to the plane plus the tail: rounded up, not to nearest.
            (40.0, 65.0, 55.0, 60.0),
            (40.0, 65.0, 55.0, 80.0),
            (300.0, 45.0, 60.0, 50.0),
            (0.0, 90.0, 50.0, 120.0),
            (135.0, 30.0, 90.0, 40.0),
        ] {
            let p = aim((1000.0, 2000.0), strike, dip, plunge, depth, 40.0).expect("a hole");
            let h = Hole::desurvey(
                Collar {
                    at: Xyz {
                        x: p.x,
                        y: p.y,
                        z: 0.0,
                    },
                    azimuth: p.azimuth,
                    dip: p.dip,
                },
                &[],
            );
            let cut = h.at(p.cut_at);
            assert!((cut.z + depth).abs() < 1e-9, "{strike} {dip}: {}", cut.z);
            let miss = off_plane(cut, (1000.0, 2000.0, 0.0), strike, dip);
            assert!(miss.abs() < 1e-9, "{strike} {dip}: {miss}");
            assert!(p.length >= p.cut_at + 40.0 && p.length < p.cut_at + 50.0);
            assert_eq!(p.length % 10.0, 0.0);
        }
    }

    #[test]
    fn the_hole_points_at_the_trace_from_the_dip_side() {
        let p = aim((0.0, 0.0), 90.0, 60.0, 55.0, 80.0, 40.0).unwrap();
        // Strike east, dip south: the collar is south, the hole looks north.
        assert!(p.x.abs() < 1e-9 && p.y < 0.0);
        assert!((p.azimuth - 0.0).abs() < 1e-9 || (p.azimuth - 360.0).abs() < 1e-9);
        assert_eq!(p.dip, -55.0);
    }

    #[test]
    fn true_width_is_exact_in_the_simple_cases() {
        // A vertical hole through a flat bed.
        assert!((true_width(10.0, 0.0, -90.0, 0.0, 0.0) - 10.0).abs() < 1e-12);
        // A flat hole square through a vertical vein.
        assert!((true_width(10.0, 90.0, 0.0, 0.0, 90.0) - 10.0).abs() < 1e-12);
        // Square to strike: sin(dip + plunge).
        let w = true_width(10.0, 40.0 + 270.0, -55.0, 40.0, 65.0);
        assert!((w - 10.0 * 120f64.to_radians().sin()).abs() < 1e-12);
        let p = aim((0.0, 0.0), 40.0, 65.0, 55.0, 80.0, 40.0).unwrap();
        assert!((p.true_ratio - 120f64.to_radians().sin()).abs() < 1e-12);
    }

    #[test]
    fn a_hole_along_the_plane_is_refused() {
        assert!(aim((0.0, 0.0), 0.0, 90.0, 89.0, 80.0, 40.0).is_none());
        assert!(aim((0.0, 0.0), 0.0, 60.0, 0.0, 80.0, 40.0).is_none());
        assert!(aim((0.0, 0.0), 0.0, 60.0, 95.0, 80.0, 40.0).is_none());
    }
}
