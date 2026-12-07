//! Revision hashes: canonical JSON hashed with FNV-1a-64.
//!
//! Every artifact records the revision hashes of its inputs, so a result can be
//! traced and replayed. FNV-1a-64 is a fast content address, not a security
//! hash; the custody ledger (E1) uses SHA-256 for tamper evidence.

use serde::{Deserialize, Serialize};

/// FNV-1a 64-bit hash of a byte string.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    bytes
        .iter()
        .fold(OFFSET, |h, &b| (h ^ u64::from(b)).wrapping_mul(PRIME))
}

/// Canonical JSON: object keys sorted, no insignificant whitespace.
pub fn canonical_json<T: Serialize>(value: &T) -> serde_json::Result<String> {
    // serde_json's default `Map` is a BTreeMap, so going through `Value`
    // sorts every object's keys.
    let v = serde_json::to_value(value)?;
    serde_json::to_string(&v)
}

/// The revision hash of an artifact, printed as 16 hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RevisionHash(pub u64);

impl RevisionHash {
    /// Hash any serialisable artifact through its canonical JSON.
    pub fn of<T: Serialize>(value: &T) -> serde_json::Result<Self> {
        Ok(RevisionHash(fnv1a_64(canonical_json(value)?.as_bytes())))
    }
}

impl std::fmt::Display for RevisionHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_64_matches_published_vectors() {
        // Test vectors from the FNV reference (Fowler, Noll, Vo).
        assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn key_order_does_not_change_the_hash() {
        let a = serde_json::json!({"b": 1, "a": [1, 2], "c": {"y": 2, "x": 1}});
        let b = serde_json::json!({"c": {"x": 1, "y": 2}, "a": [1, 2], "b": 1});
        assert_eq!(
            canonical_json(&a).unwrap(),
            r#"{"a":[1,2],"b":1,"c":{"x":1,"y":2}}"#
        );
        assert_eq!(RevisionHash::of(&a).unwrap(), RevisionHash::of(&b).unwrap());
    }
}
