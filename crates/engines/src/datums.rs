//! E4 Malaysian datums: Cassini–Soldner (EPSG method 9806), the projection of
//! every Malaysian state cadastral grid, and EPSG packed DMS (unit 9110).
//!
//! References: IOGP Guidance Note 7-2, the Trinidad 1903 / Trinidad Grid worked
//! example; EPSG v12.029 parameters of GDM2000 / Pahang Grid (EPSG:3379),
//! checked against the PROJ regression value at 102.30° E, 3.80° N.
//!
//! What it does not do: the inverse projection, datum shifts between
//! Kertau/MRT and GDM2000, or RSO. Coordinates are taken as already on the
//! grid's datum.

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E4 Malaysian datums";

/// An ellipsoid by semi-major axis and inverse flattening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipsoid {
    /// Semi-major axis, in the grid's length unit.
    pub a: f64,
    /// Inverse flattening.
    pub inv_f: f64,
}

/// GRS80, the ellipsoid of GDM2000.
pub const GRS80: Ellipsoid = Ellipsoid {
    a: 6_378_137.0,
    inv_f: 298.257_222_101,
};

/// A Cassini–Soldner grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cassini {
    /// Grid name.
    pub name: &'static str,
    /// EPSG code, where there is one.
    pub epsg: Option<u32>,
    /// Ellipsoid.
    pub ellipsoid: Ellipsoid,
    /// Latitude of natural origin, degrees.
    pub lat0: f64,
    /// Longitude of natural origin, degrees.
    pub lon0: f64,
    /// False easting.
    pub fe: f64,
    /// False northing.
    pub fn_: f64,
}

/// Degrees, minutes and seconds to decimal degrees.
pub fn dms(d: f64, m: f64, s: f64) -> f64 {
    let sign = if d < 0.0 { -1.0 } else { 1.0 };
    sign * (d.abs() + m / 60.0 + s / 3600.0)
}

/// GDM2000 / Pahang Grid. Origin 3°46'09.79712" N, 102°22'05.87634" E;
/// FE −7368.228 m, FN 6485.858 m.
pub fn pahang_grid() -> Cassini {
    Cassini {
        name: "GDM2000 / Pahang Grid",
        epsg: Some(3379),
        ellipsoid: GRS80,
        lat0: dms(3.0, 46.0, 9.797_12),
        lon0: dms(102.0, 22.0, 5.876_34),
        fe: -7368.228,
        fn_: 6485.858,
    }
}

/// EPSG packed DMS (unit 9110, DDD.MMSSsss) to decimal degrees: 102.15 → 102.25.
pub fn packed_dms(v: f64) -> f64 {
    let sign = if v < 0.0 { -1.0 } else { 1.0 };
    let s = format!("{:.10}", v.abs());
    let (d, frac) = s.split_once('.').unwrap_or((&s, ""));
    let f = format!("{frac:0<10}");
    let deg: f64 = d.parse().unwrap_or(0.0);
    let mm: f64 = f[0..2].parse().unwrap_or(0.0);
    let ss: f64 = format!("{}.{}", &f[2..4], &f[4..]).parse().unwrap_or(0.0);
    sign * (deg + mm / 60.0 + ss / 3600.0)
}

fn meridional(a: f64, e2: f64, phi: f64) -> f64 {
    let e4 = e2 * e2;
    let e6 = e4 * e2;
    a * ((1.0 - e2 / 4.0 - 3.0 * e4 / 64.0 - 5.0 * e6 / 256.0) * phi
        - (3.0 * e2 / 8.0 + 3.0 * e4 / 32.0 + 45.0 * e6 / 1024.0) * (2.0 * phi).sin()
        + (15.0 * e4 / 256.0 + 45.0 * e6 / 1024.0) * (4.0 * phi).sin()
        - (35.0 * e6 / 3072.0) * (6.0 * phi).sin())
}

/// Forward Cassini–Soldner: latitude and longitude in degrees to grid
/// (easting, northing) in the ellipsoid's length unit.
pub fn cassini_forward(p: &Cassini, lat: f64, lon: f64) -> (f64, f64) {
    let r = std::f64::consts::PI / 180.0;
    let f = 1.0 / p.ellipsoid.inv_f;
    let a = p.ellipsoid.a;
    let e2 = 2.0 * f - f * f;
    let phi = lat * r;
    let big_a = (lon - p.lon0) * r * phi.cos();
    let t = phi.tan().powi(2);
    let c = e2 * phi.cos().powi(2) / (1.0 - e2);
    let nu = a / (1.0 - e2 * phi.sin().powi(2)).sqrt();
    let x = meridional(a, e2, phi) - meridional(a, e2, p.lat0 * r)
        + nu * phi.tan() * (big_a * big_a / 2.0 + (5.0 - t + 6.0 * c) * big_a.powi(4) / 24.0);
    let e = p.fe
        + nu * (big_a - t * big_a.powi(3) / 6.0 - (8.0 - t + 8.0 * c) * t * big_a.powi(5) / 120.0);
    (e, p.fn_ + x)
}

/// The IOGP GN7-2 Trinidad grid (Clarke 1858, in links).
pub fn trinidad() -> Cassini {
    Cassini {
        name: "Trinidad 1903 / Trinidad Grid",
        epsg: Some(30200),
        ellipsoid: Ellipsoid {
            a: 31_706_587.88,
            inv_f: 294.260_676_4,
        },
        lat0: dms(10.0, 26.0, 30.0),
        lon0: -dms(61.0, 20.0, 0.0),
        fe: 430_000.0,
        fn_: 325_000.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gn7_2_trinidad_to_the_printed_link() {
        let (e, n) = cassini_forward(&trinidad(), 10.0, -62.0);
        assert!((e - 66_644.94).abs() < 0.01, "{e}");
        assert!((n - 82_536.22).abs() < 0.01, "{n}");
    }

    #[test]
    fn pahang_grid_matches_proj_to_1_mm() {
        let (e, n) = cassini_forward(&pahang_grid(), 3.8, 102.3);
        assert!((e + 14_954.6321).abs() < 0.001, "{e}");
        assert!((n - 9871.1957).abs() < 0.001, "{n}");
    }

    #[test]
    fn origin_maps_to_false_origin() {
        let g = pahang_grid();
        let (e, n) = cassini_forward(&g, g.lat0, g.lon0);
        assert!((e - g.fe).abs() < 1e-6 && (n - g.fn_).abs() < 1e-6);
    }

    #[test]
    fn packed_dms_decodes() {
        assert!((packed_dms(102.15) - 102.25).abs() < 1e-12);
        assert!((packed_dms(3.460_979_712) - 3.769_388_088_889).abs() < 1e-9);
        assert!((packed_dms(53.185_691_582) - 53.315_809_95).abs() < 1e-8);
        assert!((packed_dms(-61.2) + dms(61.0, 20.0, 0.0)).abs() < 1e-12);
    }
}
