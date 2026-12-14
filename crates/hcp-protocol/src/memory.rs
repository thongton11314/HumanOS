//! HCP-03 Memory subset (§06): sources, records, claims, preferences,
//! derivations and tombstones.

use crate::canonical::Digest;
use crate::classification::Classification;
use crate::ids::{ClaimId, RecordId, RepresentationId, SourceId, SubjectId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: SourceId,
    /// e.g. "file-import", "fake-calendar". Synthetic only in G1.
    pub origin: String,
    pub account_ref: Option<String>,
    pub acquired_unix: i64,
    pub permission: String,
    pub retention_days: Option<u32>,
    pub classification: Classification,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeletionState {
    Active,
    Suppressed,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: RecordId,
    pub version: u32,
    pub owner: SubjectId,
    pub source: SourceId,
    /// Reference to encrypted content object, not content itself.
    pub content_ref: String,
    pub content_hash: Digest,
    pub classification: Classification,
    pub deletion: DeletionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    /// Explicitly stated by the person.
    Asserted,
    /// Directly observed in a source.
    Observed,
    /// Machine hypothesis. Never consent (I03, CR-25).
    Inferred,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub id: ClaimId,
    pub statement: String,
    pub supporting_sources: Vec<SourceId>,
    pub status: ClaimStatus,
    /// Basis points (0–10000) to keep canonical encoding integer-only.
    pub confidence_bp: Option<u16>,
    pub valid_from_unix: Option<i64>,
    pub valid_until_unix: Option<i64>,
    pub recorded_unix: i64,
    pub supersedes: Option<ClaimId>,
}

impl Claim {
    /// Only explicit statements may steer current tasks without confirmation.
    pub fn is_explicit(&self) -> bool {
        self.status == ClaimStatus::Asserted
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preference {
    pub key: String,
    pub value: String,
    pub explicit: bool,
    pub scope: String,
    pub last_confirmed_unix: Option<i64>,
    pub expires_unix: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Derivation {
    pub output: RecordId,
    pub depends_on: Vec<RecordId>,
    pub model: Option<String>,
    pub transformation: String,
    pub classification: Classification,
    pub produced_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Representation {
    pub id: RepresentationId,
    pub source_records: Vec<RecordId>,
    pub authorized_uses: Vec<String>,
    pub expires_unix: Option<i64>,
    /// Must always be true; a representation is visibly synthetic.
    pub synthetic_label: bool,
}

/// Minimal scoped deletion marker. Holds no plaintext of deleted content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tombstone {
    pub record: RecordId,
    /// Stable external reference used to suppress reimport, if any.
    pub suppress_external_ref: Option<String>,
    pub deleted_unix: i64,
}

/// Compute every record that must be invalidated when `root` is corrected or
/// deleted: the transitive closure over derivations (§06 dependency walk).
pub fn invalidation_closure(root: RecordId, derivations: &[Derivation]) -> Vec<RecordId> {
    let mut out = vec![root];
    let mut i = 0;
    while i < out.len() {
        let cur = out[i];
        for d in derivations {
            if d.depends_on.contains(&cur) && !out.contains(&d.output) {
                out.push(d.output);
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rid(n: u8) -> RecordId {
        RecordId::from_bytes([n; 16])
    }

    fn deriv(out: u8, deps: &[u8]) -> Derivation {
        Derivation {
            output: rid(out),
            depends_on: deps.iter().map(|&d| rid(d)).collect(),
            model: None,
            transformation: "summary".into(),
            classification: Classification::D1,
            produced_unix: 0,
        }
    }

    #[test]
    fn closure_follows_transitive_derivations_and_cycles() {
        // 1 -> 2 (chunk) -> 3 (summary); 4 depends on 1 and 9; 5 is unrelated.
        let ds = vec![
            deriv(2, &[1]),
            deriv(3, &[2]),
            deriv(4, &[1, 9]),
            deriv(5, &[8]),
            deriv(1, &[3]),
        ];
        let mut c = invalidation_closure(rid(1), &ds);
        c.sort();
        assert_eq!(c, vec![rid(1), rid(2), rid(3), rid(4)]);
    }

    #[test]
    fn tombstone_has_no_content_field() {
        let t = Tombstone {
            record: rid(1),
            suppress_external_ref: None,
            deleted_unix: 0,
        };
        let v = serde_json::to_value(&t).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 3);
    }
}
