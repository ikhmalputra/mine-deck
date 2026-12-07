//! E6: depth to fresh rock from passive seismic (HVSR) resonance.
//!
//! A soft layer over stiff rock resonates at about f0 = Vs / (4 h). Shear
//! velocity grows with depth, so practice fits a power law h = a · f0^b to
//! stations whose depth a hole has proved, then applies it to the rest. A
//! law fitted elsewhere is a starting point only: the research for this deck
//! found no HVSR law for Malaysian granite or ion-adsorption clay.

/// A power law h = a · f0^b (h in metres, f0 in hertz).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Law {
    /// Depth at 1 Hz, m.
    pub a: f64,
    /// Exponent (negative: higher frequency, shallower rock).
    pub b: f64,
    /// Stations the law was fitted on; 0 for a published law.
    pub n: usize,
    /// Root-mean-square error of ln h on those stations (NaN if published).
    pub rmse_ln: f64,
}

/// Ibs-von Seht and Wohlenberg (1999), Bulletin of the Seismological Society
/// of America 89(1): 250–259, fitted on sediments of the Lower Rhine
/// Embayment. Use it only until local holes calibrate a law.
pub const IBS_VON_SEHT: Law = Law {
    a: 96.0,
    b: -1.388,
    n: 0,
    rmse_ln: f64::NAN,
};

impl Law {
    /// Depth to fresh rock, m, at resonance frequency `f0` (Hz).
    pub fn depth(&self, f0: f64) -> f64 {
        self.a * f0.powf(self.b)
    }
}

/// Least-squares fit of ln h on ln f0 to `(f0, h)` stations. `None` with
/// fewer than three usable stations or no spread in frequency.
pub fn fit(stations: &[(f64, f64)]) -> Option<Law> {
    let pts: Vec<(f64, f64)> = stations
        .iter()
        .filter(|(f, h)| f.is_finite() && h.is_finite() && *f > 0.0 && *h > 0.0)
        .map(|(f, h)| (f.ln(), h.ln()))
        .collect();
    let n = pts.len();
    if n < 3 {
        return None;
    }
    let (mx, my) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| {
        (a + x / n as f64, b + y / n as f64)
    });
    let sxx: f64 = pts.iter().map(|(x, _)| (x - mx).powi(2)).sum();
    if sxx < 1e-12 {
        return None;
    }
    let b = pts.iter().map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / sxx;
    let ln_a = my - b * mx;
    let rmse_ln = (pts
        .iter()
        .map(|(x, y)| (y - ln_a - b * x).powi(2))
        .sum::<f64>()
        / n as f64)
        .sqrt();
    Some(Law {
        a: ln_a.exp(),
        b,
        n,
        rmse_ln,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_published_law_gives_its_own_depths() {
        assert!((IBS_VON_SEHT.depth(1.0) - 96.0).abs() < 1e-12);
        // 96 · 2^-1.388 = 96 · e^-0.9621 = 36.68 m.
        assert!((IBS_VON_SEHT.depth(2.0) - 36.68).abs() < 0.01);
    }

    #[test]
    fn a_fit_recovers_the_law_its_stations_came_from() {
        let truth = Law {
            a: 110.0,
            b: -1.3,
            n: 0,
            rmse_ln: 0.0,
        };
        let st: Vec<_> = [0.8, 1.5, 3.0, 6.0, 12.0]
            .iter()
            .map(|&f| (f, truth.depth(f)))
            .collect();
        let law = fit(&st).expect("five stations");
        assert!((law.a - 110.0).abs() < 1e-9 && (law.b + 1.3).abs() < 1e-12);
        assert_eq!(law.n, 5);
        assert!(law.rmse_ln < 1e-12);
    }

    #[test]
    fn too_few_or_flat_stations_give_no_law() {
        assert!(fit(&[(1.0, 50.0), (2.0, 20.0)]).is_none());
        assert!(fit(&[(2.0, 50.0), (2.0, 20.0), (2.0, 30.0)]).is_none());
        // A bad reading (zero frequency) is dropped, not fitted.
        assert!(fit(&[(0.0, 50.0), (1.0, 50.0), (2.0, 20.0)]).is_none());
    }
}
