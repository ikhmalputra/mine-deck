//! Proof A: the Selinsing replay runs every drill release in date order and
//! reports the batch at which the go call and the route stop changing.
//!
//! Whether the proof passes is reported, not asserted: the pre-registration
//! says a miss is shown in the deck and does not fail the build.

use mine_deck_engines::replay;

#[test]
fn replay_runs_every_release_in_date_order_and_reports_the_settle_batches() {
    let r = replay::run();

    assert_eq!(r.batches.len(), 13, "one batch per drill release");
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
            && r.batches[n - 1].route == mine_deck_engines::route::RouteKey::Flot
    );
    println!("{}", r.summary());
}

#[test]
fn replay_is_reproducible() {
    assert_eq!(replay::run(), replay::run());
}
