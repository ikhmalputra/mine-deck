//! E1 Custody ledger: an append-only, hash-chained log of sample custody.
//!
//! - **Method:** each entry's hash is SHA-256 over the previous hash and the
//!   canonical JSON of the event. Altering any event breaks every later hash.
//! - **Reference:** chain integrity under fuzzing. Integrity is all-or-nothing.
//! - **Limits:** this is not a blockchain. It is a signed, append-only log
//!   (signing lands with the server), which gives the same audit property with
//!   less overhead.

use mine_deck_platform::canonical_json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E1 custody ledger";

/// One custody event for one sample.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustodyEvent {
    /// Sample ID.
    pub sample_id: String,
    /// Hole ID.
    pub hole_id: String,
    /// Interval from, m.
    pub from: f64,
    /// Interval to, m.
    pub to: f64,
    /// What happened: collected, bagged, dispatched, received, assayed…
    pub kind: String,
    /// When, as an RFC 3339 timestamp.
    pub at: String,
    /// Person or robot.
    pub actor: String,
    /// Hash of the photo taken, if any.
    pub photo_hash: Option<String>,
}

/// A chained entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry<E = CustodyEvent> {
    /// The event. Project files saved before the app's change log used this
    /// ledger name it `change`.
    #[serde(alias = "change")]
    pub event: E,
    /// Hash of the previous entry (all zeros for the first), hex.
    pub prev: String,
    /// Hash of this entry, hex.
    pub hash: String,
}

const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn entry_hash<E: Serialize>(prev: &str, event: &E) -> String {
    let mut h = Sha256::new();
    h.update(prev.as_bytes());
    h.update(
        canonical_json(event)
            .expect("custody events always serialise")
            .as_bytes(),
    );
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// An append-only custody ledger, of sample events unless told otherwise
/// (E29 chains lots through it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ledger<E = CustodyEvent> {
    entries: Vec<Entry<E>>,
}

impl<E> Default for Ledger<E> {
    fn default() -> Self {
        Ledger {
            entries: Vec::new(),
        }
    }
}

impl<E: Serialize> Ledger<E> {
    /// An empty ledger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an event and return its hash.
    pub fn append(&mut self, event: E) -> &str {
        let prev = self
            .entries
            .last()
            .map_or(GENESIS.to_string(), |e| e.hash.clone());
        let hash = entry_hash(&prev, &event);
        self.entries.push(Entry { event, prev, hash });
        &self.entries.last().expect("just pushed").hash
    }

    /// The entries, oldest first.
    pub fn entries(&self) -> &[Entry<E>] {
        &self.entries
    }

    /// Mutable access, for tests that tamper with history.
    #[doc(hidden)]
    pub fn entries_mut(&mut self) -> &mut [Entry<E>] {
        &mut self.entries
    }

    /// Check the chain. `Err(i)` names the first entry that does not verify.
    pub fn verify(&self) -> Result<(), usize> {
        let mut prev = GENESIS.to_string();
        for (i, e) in self.entries.iter().enumerate() {
            if e.prev != prev || e.hash != entry_hash(&prev, &e.event) {
                return Err(i);
            }
            prev = e.hash.clone();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mine_deck_platform::SplitMix64;

    fn event(i: usize) -> CustodyEvent {
        CustodyEvent {
            sample_id: format!("S{i:05}"),
            hole_id: "LPS-001".into(),
            from: i as f64,
            to: i as f64 + 1.0,
            kind: "collected".into(),
            at: "2026-12-07T08:00:00+08:00".into(),
            actor: "rig-1".into(),
            photo_hash: None,
        }
    }

    #[test]
    fn untouched_chain_verifies() {
        let mut l = Ledger::new();
        for i in 0..50 {
            l.append(event(i));
        }
        assert_eq!(l.verify(), Ok(()));
    }

    #[test]
    fn any_tamper_is_caught_at_that_entry() {
        let mut g = SplitMix64::new(2026);
        for _ in 0..200 {
            let mut l = Ledger::new();
            let n = 1 + (g.next_u64() % 40) as usize;
            for i in 0..n {
                l.append(event(i));
            }
            let k = (g.next_u64() % n as u64) as usize;
            match g.next_u64() % 3 {
                0 => l.entries_mut()[k].event.to += 0.01,
                1 => l.entries_mut()[k].event.actor.push('x'),
                _ => {
                    let prev = &mut l.entries_mut()[k].prev;
                    let flipped = if prev.starts_with('f') { "0" } else { "f" };
                    prev.replace_range(0..1, flipped);
                }
            }
            assert_eq!(l.verify(), Err(k));
        }
    }
}
