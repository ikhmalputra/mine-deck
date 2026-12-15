//! The mine deck's engines.
//!
//! Each engine reproduces a published reference to a stated tolerance, runs
//! on real public data where it exists, and says what it does not do
//! (`docs/PLAN.md`, "The standard every engine meets"). Milestone 1 holds the
//! engines that need no external dataset: E1, E2, E16, E20 and E24. The four
//! centres add E3, E5 (with E7's screening rule), E9 and E17, each labelled with
//! how far it can be trusted until its published reference is added.

pub mod anomaly;
mod assure_checks;
pub mod beneficiation;
pub mod cascade;
pub mod catchment;
pub mod cil;
pub mod claims;
pub mod classification;
pub mod closure;
pub mod comminution;
pub mod datums;
pub mod discovery_test;
pub mod district;
pub mod drill_plan;
pub mod drillhole;
pub mod economics;
pub mod estimate;
pub mod fleet;
pub mod gold_plant;
pub mod hvsr;
pub mod imagery;
pub mod intake;
pub mod kriging;
pub mod learn;
pub mod ledger;
pub mod liability;
pub mod lots;
pub mod makuutu;
pub mod metal;
pub mod method;
pub mod monazite;
pub mod mwd;
pub mod pit;
pub mod prospectivity;
pub mod qaqc;
pub mod reconcile;
pub mod ree;
pub mod ree_region;
pub mod reference;
pub mod replay;
pub mod rig;
pub mod route;
pub mod royalty;
pub mod royalty_audit;
pub mod study;
pub mod sx_proof;
mod table;
pub mod twins;
pub mod voi;
pub mod volumes;
pub mod watch;
