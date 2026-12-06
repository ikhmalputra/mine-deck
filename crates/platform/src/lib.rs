//! Domain-neutral core of the mine deck.
//!
//! Written fresh for mine-deck in Rust. Nothing here is copied from
//! subsurface-workbench; the ideas (provenance on every value, one seed per
//! realisation, content hashes on every artifact) come from `docs/PLAN.md`.

pub mod known;
pub mod realisation;
pub mod revision;

pub use known::{Basis, EngineStamp, Evidence, Known, Source};
pub use realisation::{Realisation, SplitMix64};
pub use revision::{canonical_json, fnv1a_64, RevisionHash};
