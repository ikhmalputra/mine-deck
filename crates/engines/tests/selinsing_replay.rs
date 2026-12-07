//! Proof A: the Selinsing replay runs every release in date order and
//! reports the batch at which the go call and the route stop changing.
//!
//! Whether the proof passes is reported, not asserted: the pre-registration
//! says a miss is shown in the deck and does not fail the build.

use mine_deck_engines::replay::{
    self, Replay, PREREGISTRATION, PREREGISTRATION_V2, PREREGISTRATION_V3,
};
use mine_deck_engines::route::RouteKey;

fn check_report(r: &Replay) {
    for w in r.batches.windows(2) {
        assert!(w[0].release.date < w[1].release.date, "release-date order");
        assert!(w[0].holes <= w[1].holes, "holes accumulate");
        assert!(w[0].intercepts <= w[1].intercepts, "intercepts accumulate");
    }
    for b in &r.batches {
        assert!(b.release.url.starts_with("https://monumentmining.com/"));
        assert!((0.0..=1.0).contains(&b.p_npv_positive));
        assert!(b.oz_p90 <= b.oz_p50 && b.oz_p50 <= b.oz_p10);
    }
    let n = r.batches.len();
    let go = r.go_settles.expect("the go call settle batch is reported");
    let route = r.route_settles.expect("the route settle batch is reported");
    assert!(go < n && route < n);
    assert_eq!(
        r.passes,
        go < n - 1
            && r.batches[n - 1].go
            && route < n - 1
            && r.batches[n - 1].route == RouteKey::Flot
    );
    println!("{}", r.summary());
}

#[test]
fn version_1_replays_the_drill_releases_and_reports_the_settle_batches() {
    let r = replay::run(PREREGISTRATION);
    assert_eq!(r.batches.len(), 13, "one batch per drill release");
    assert!(r.batches.iter().all(|b| !b.testwork));
    assert!(r.batches.iter().all(|b| b.fresh_sulphide == 0.85));
    check_report(&r);
}

#[test]
fn version_2_adds_the_test_work_releases_and_reports_the_settle_batches() {
    let r = replay::run(PREREGISTRATION_V2);
    assert_eq!(r.batches.len(), 17, "13 drill and 4 test-work releases");
    check_report(&r);

    let mut first_seen = false;
    for (i, b) in r.batches.iter().enumerate() {
        if b.testwork {
            // A test-work batch adds no holes and no intercepts.
            let prev = &r.batches[i - 1];
            assert_eq!((b.holes, b.intercepts), (prev.holes, prev.intercepts));
            assert_eq!(b.oz_p50, prev.oz_p50, "same intercepts, same ounces");
            first_seen = true;
        }
        if !first_seen {
            assert_eq!(b.fresh_sulphide, 0.5, "neutral prior before test work");
        }
    }
    // After all four: mean of 1.0 (Feb 2016, clamped), 0.30/0.43, 0.41/0.43
    // and 1.0 (Jul 2021, clamped).
    let want = (1.0 + 0.30 / 0.43 + 0.41 / 0.43 + 1.0) / 4.0;
    let last = r.batches.last().unwrap().fresh_sulphide;
    assert!((last - want).abs() < 1e-9, "{last} vs {want}");
}

#[test]
fn version_3_changes_only_the_costs_and_reports_the_settle_batches() {
    let v2 = replay::run(PREREGISTRATION_V2);
    let v3 = replay::run(PREREGISTRATION_V3);
    assert_eq!(v3.batches.len(), 17);
    check_report(&v3);
    for (a, b) in v2.batches.iter().zip(&v3.batches) {
        assert_eq!(a.release, b.release);
        assert_eq!(a.oz_p50, b.oz_p50, "costs do not change the ounces");
        assert_eq!(a.route, b.route, "costs do not change E17's ranking");
        assert!(b.npv_p50 < a.npv_p50, "mining cost and a floor cost more");
    }
}

#[test]
fn replay_is_reproducible() {
    assert_eq!(
        replay::run(PREREGISTRATION_V2),
        replay::run(PREREGISTRATION_V2)
    );
}
