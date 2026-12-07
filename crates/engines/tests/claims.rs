//! Proof F: each public claim gets the verdict frozen in the pre-registration.

use mine_deck_engines::claims::{self, Verdict, PREREGISTRATION};

#[test]
fn each_public_claim_gets_its_pre_registered_verdict() {
    let f = claims::check(PREREGISTRATION);
    let verdict = |id: &str| f.iter().find(|c| c.claim == id).map(|c| c.verdict);
    assert_eq!(verdict("selinsing_q4_fy2026"), Some(Verdict::Passes));
    assert_eq!(verdict("bukit_ibam_tailings"), Some(Verdict::Inconsistent));
    assert_eq!(
        verdict("pahang_gold_output"),
        Some(Verdict::NeedsYearAndScope)
    );
    assert_eq!(verdict("perak_ree_royalty"), Some(Verdict::Passes));
    assert_eq!(f.len(), 4);
    assert!(claims::meets_pass_mark(PREREGISTRATION, &f));
    for c in &f {
        assert!(!c.lines.is_empty(), "{} shows its arithmetic", c.claim);
        println!("{}: {:?}", c.claim, c.verdict);
        for l in &c.lines {
            println!("  {l}");
        }
    }
}

#[test]
fn every_figure_carries_its_source() {
    for r in claims::rows() {
        assert!(r.url.starts_with("https://"), "{}", r.quantity);
        assert_eq!(r.published.len(), 10, "{}", r.quantity);
        assert_eq!(r.read_on, "2026-12-07");
        assert!(!r.quote.is_empty());
    }
}
