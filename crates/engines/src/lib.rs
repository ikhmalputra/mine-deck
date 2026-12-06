//! The mine deck's engines.
//!
//! Each engine reproduces a published reference to a stated tolerance, runs
//! on real public data where it exists, and says what it does not do
//! (`docs/PLAN.md`, "The standard every engine meets"). Milestone 1 holds the
//! engines that need no external dataset: E1, E2, E16, E20 and E24.

pub mod comminution;
pub mod drillhole;
pub mod economics;
pub mod ledger;
pub mod metal;
pub mod reference;
pub mod royalty;
