//! E3 QA/QC: certified reference materials, blanks and duplicates.
//!
//! The rules are the ones in common use across the industry: a standard
//! within two standard deviations of its certified value passes, between two
//! and three warns, beyond three fails; a blank above a set multiple of the
//! detection limit fails; a duplicate pair is judged by its half absolute
//! relative difference (HARD). Every limit is a parameter, because labs and
//! Competent Persons set their own. The plan's E3 reference (a published
//! worked example) is still to be chosen, so the deck labels these results
//! "rule check" rather than "reference-checked".

/// Engine name, as recorded in artifacts.
pub const ENGINE: &str = "E3 QA/QC";

/// A verdict on one control sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    /// Within limits.
    Pass,
    /// Outside the warning limit, inside the failure limit.
    Warn,
    /// Outside the failure limit.
    Fail,
}

impl Verdict {
    /// Lower-case label.
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::Warn => "warn",
            Verdict::Fail => "fail",
        }
    }
}

/// Limits for every check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Warning limit, in standard deviations (usually 2).
    pub crm_warn_sd: f64,
    /// Failure limit, in standard deviations (usually 3).
    pub crm_fail_sd: f64,
    /// A blank fails above this multiple of the detection limit.
    pub blank_multiple: f64,
    /// A duplicate pair fails above this HARD, percent.
    pub dup_hard_pct: f64,
    /// The duplicate set passes when at least this share of pairs pass.
    pub dup_pass_share: f64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            crm_warn_sd: 2.0,
            crm_fail_sd: 3.0,
            blank_multiple: 5.0,
            dup_hard_pct: 20.0,
            dup_pass_share: 0.9,
        }
    }
}

/// Z-score and verdict for a standard.
pub fn crm(value: f64, certified: f64, sd: f64, lim: &Limits) -> (f64, Verdict) {
    let z = (value - certified) / sd;
    let v = if z.abs() > lim.crm_fail_sd {
        Verdict::Fail
    } else if z.abs() > lim.crm_warn_sd {
        Verdict::Warn
    } else {
        Verdict::Pass
    };
    (z, v)
}

/// Verdict for a blank.
pub fn blank(value: f64, detection_limit: f64, lim: &Limits) -> Verdict {
    if value > lim.blank_multiple * detection_limit {
        Verdict::Fail
    } else {
        Verdict::Pass
    }
}

/// Half absolute relative difference of a pair, percent:
/// `|a − b| / (a + b) × 100`. Zero for a pair of zeros.
pub fn hard_pct(a: f64, b: f64) -> f64 {
    if a + b == 0.0 {
        0.0
    } else {
        (a - b).abs() / (a + b) * 100.0
    }
}

/// Verdict for a duplicate pair.
pub fn duplicate(a: f64, b: f64, lim: &Limits) -> (f64, Verdict) {
    let h = hard_pct(a, b);
    (
        h,
        if h > lim.dup_hard_pct {
            Verdict::Fail
        } else {
            Verdict::Pass
        },
    )
}

/// Mean bias of a run of standards, in standard deviations, and whether the
/// run shows drift: `run` or more consecutive results on one side of the
/// certified value.
pub fn bias_and_drift(z_scores: &[f64], run: usize) -> (f64, bool) {
    if z_scores.is_empty() {
        return (0.0, false);
    }
    let bias = z_scores.iter().sum::<f64>() / z_scores.len() as f64;
    let mut longest = 0;
    let mut current = 0;
    let mut sign = 0.0f64;
    for &z in z_scores {
        let s = z.signum();
        if s != 0.0 && s == sign {
            current += 1;
        } else {
            current = usize::from(s != 0.0);
            sign = s;
        }
        longest = longest.max(current);
    }
    (bias, run > 0 && longest >= run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crm_limits() {
        let l = Limits::default();
        assert_eq!(crm(1.00, 1.0, 0.05, &l).1, Verdict::Pass);
        assert_eq!(crm(1.12, 1.0, 0.05, &l).1, Verdict::Warn);
        assert_eq!(crm(0.80, 1.0, 0.05, &l).1, Verdict::Fail);
        assert!((crm(1.1, 1.0, 0.05, &l).0 - 2.0).abs() < 1e-12);
    }

    #[test]
    fn hard_of_a_known_pair() {
        // 1.2 and 0.8: |0.4| / 2.0 = 20%.
        assert!((hard_pct(1.2, 0.8) - 20.0).abs() < 1e-12);
        assert_eq!(hard_pct(0.0, 0.0), 0.0);
    }

    #[test]
    fn blank_multiple() {
        let l = Limits::default();
        assert_eq!(blank(0.02, 0.005, &l), Verdict::Pass);
        assert_eq!(blank(0.03, 0.005, &l), Verdict::Fail);
    }

    #[test]
    fn drift_is_a_run_on_one_side() {
        let (_, drift) = bias_and_drift(&[0.5, 0.2, 0.9, 1.1, 0.3, 0.7, 0.4], 7);
        assert!(drift);
        let (_, drift) = bias_and_drift(&[0.5, -0.2, 0.9, 1.1, 0.3, 0.7, 0.4], 7);
        assert!(!drift);
    }
}
