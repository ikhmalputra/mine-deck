//! Provenance on every value: `reported`, `derived` or `absent`.
//!
//! Every number the deck shows carries one of five evidence labels
//! (`docs/PLAN.md`, "The standard every engine meets"). Each label maps onto a
//! state of [`Known`].

use serde::{Deserialize, Serialize};

use crate::revision::RevisionHash;

/// A cited document a value was read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// Short citation, e.g. "Monument Mining Q4 FY2026 release".
    pub citation: String,
    /// Page or table reference inside the document.
    pub page: Option<String>,
    /// Content hash of the document as fetched.
    pub document_hash: Option<String>,
}

/// The engine and seed that produced a derived value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineStamp {
    /// Engine ID and name, e.g. "E16 comminution".
    pub engine: String,
    /// Engine version.
    pub version: String,
    /// Seed of the realisation, if the engine is stochastic.
    pub seed: Option<u64>,
}

/// How a derived value came to be, beyond its inputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Basis {
    /// Computed from public records.
    BackTest,
    /// Computed on a simulated deposit or rig whose truth is known.
    Synthetic,
    /// An editable assumption, with the name of whoever set it.
    Scenario {
        /// Name of the person who set the assumption.
        editor: String,
    },
}

/// A value with its provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Known<T> {
    /// Read from a cited document.
    Reported {
        /// The value.
        value: T,
        /// Where it was read.
        source: Source,
    },
    /// Computed by an engine.
    Derived {
        /// The value.
        value: T,
        /// Revision hashes of the input artifacts.
        inputs: Vec<RevisionHash>,
        /// The engine, version and seed.
        stamp: EngineStamp,
        /// Back-test, synthetic or scenario.
        basis: Basis,
    },
    /// Cannot be computed without data that is not held.
    Absent {
        /// Why the value is absent, e.g. "needs PMC data".
        reason: String,
    },
}

/// The five evidence labels shown on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Evidence {
    /// Read from a cited document, with page and hash.
    PublicRecord,
    /// Computed by an engine from public records.
    BackTest,
    /// Computed on a simulated deposit or rig whose truth is known.
    SyntheticTest,
    /// An editable assumption set by a user or a prior.
    ScenarioInput,
    /// Cannot be computed without data PMC holds.
    NeedsPmcData,
}

impl Evidence {
    /// The label as the deck prints it.
    pub fn label(self) -> &'static str {
        match self {
            Evidence::PublicRecord => "Public record",
            Evidence::BackTest => "Back-test",
            Evidence::SyntheticTest => "Synthetic test",
            Evidence::ScenarioInput => "Scenario input",
            Evidence::NeedsPmcData => "Needs PMC data",
        }
    }
}

impl<T> Known<T> {
    /// The value, if there is one.
    pub fn value(&self) -> Option<&T> {
        match self {
            Known::Reported { value, .. } | Known::Derived { value, .. } => Some(value),
            Known::Absent { .. } => None,
        }
    }

    /// The evidence label this value carries.
    pub fn evidence(&self) -> Evidence {
        match self {
            Known::Reported { .. } => Evidence::PublicRecord,
            Known::Derived { basis, .. } => match basis {
                Basis::BackTest => Evidence::BackTest,
                Basis::Synthetic => Evidence::SyntheticTest,
                Basis::Scenario { .. } => Evidence::ScenarioInput,
            },
            Known::Absent { .. } => Evidence::NeedsPmcData,
        }
    }

    /// Apply a function to the value, keeping the provenance.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Known<U> {
        match self {
            Known::Reported { value, source } => Known::Reported {
                value: f(value),
                source,
            },
            Known::Derived {
                value,
                inputs,
                stamp,
                basis,
            } => Known::Derived {
                value: f(value),
                inputs,
                stamp,
                basis,
            },
            Known::Absent { reason } => Known::Absent { reason },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_maps_to_its_label() {
        let reported = Known::Reported {
            value: 1.0,
            source: Source {
                citation: "x".into(),
                page: None,
                document_hash: None,
            },
        };
        let absent: Known<f64> = Known::Absent {
            reason: "needs PMC data".into(),
        };
        let scenario = Known::Derived {
            value: 2.0,
            inputs: vec![],
            stamp: EngineStamp {
                engine: "E24".into(),
                version: "0.1.0".into(),
                seed: None,
            },
            basis: Basis::Scenario {
                editor: "geologist".into(),
            },
        };
        assert_eq!(reported.evidence(), Evidence::PublicRecord);
        assert_eq!(absent.evidence(), Evidence::NeedsPmcData);
        assert_eq!(absent.value(), None);
        assert_eq!(scenario.evidence().label(), "Scenario input");
        assert_eq!(scenario.map(|v| v * 2.0).value(), Some(&4.0));
    }
}
