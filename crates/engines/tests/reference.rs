//! Every engine reproduces its published reference within its stated tolerance.

#[test]
fn every_reference_check_passes() {
    let checks = mine_deck_engines::reference::checks();
    assert!(!checks.is_empty());
    let failed: Vec<_> = checks.iter().filter(|c| !c.passes()).collect();
    assert!(failed.is_empty(), "failed reference checks: {failed:#?}");
}
