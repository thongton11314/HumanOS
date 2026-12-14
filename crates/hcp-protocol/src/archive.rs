//! HCP-01 Archive subset (§09, §11): manifest schema and reader compatibility.
//!
//! The clear header carries only what a reader needs to start decrypting.
//! Everything else, including the subject ID, lives in the authenticated,
//! encrypted manifest.

use crate::canonical::{self, CanonicalError, Digest, Domain};
use crate::identity::{KeyRecord, SuiteId};
use crate::ids::{ArchiveId, SubjectId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const FORMAT_MAJOR: u16 = 0;
pub const FORMAT_MINOR: u16 = 1;

/// Plaintext header. Keep minimal (§11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClearHeader {
    pub magic: String,
    pub format_major: u16,
    pub format_minor: u16,
    pub suite: SuiteId,
    /// Argon2id parameters and salt for the passphrase/recovery KEK, hex salt.
    pub kdf: KdfParams,
}

pub const MAGIC: &str = "HCP-ARCHIVE";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KdfParams {
    pub algorithm: String,
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
    pub salt_hex: String,
}

/// What an archive may contain. There is intentionally **no** variant for
/// OAuth tokens, API keys, sessions, permits, approvals or executable jobs:
/// I05 "restore does not restore execution" holds by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    Source,
    Record,
    RecordContent,
    Claim,
    Preference,
    Derivation,
    PolicyTemplate,
    DeletionMarker,
    /// Non-executable record of an unresolved (UNKNOWN) external effect.
    ReconciliationRecord,
    Receipt,
    AnchorProof,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InventoryEntry {
    pub object_id: String,
    pub kind: ObjectKind,
    pub schema: String,
    pub ciphertext_len: u64,
    /// Digest of the ciphertext blob (integrity check before decrypting).
    pub ciphertext_digest: Digest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureFlag {
    pub name: String,
    /// A reader that does not understand a required flag must not execute;
    /// it may still read supported subsets with a warning.
    pub required: bool,
}

/// Encrypted, authenticated manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub archive_id: ArchiveId,
    pub subject: SubjectId,
    pub schema_set: String,
    pub created_unix: i64,
    pub creation_context: String,
    pub inventory: Vec<InventoryEntry>,
    pub key_lineage: Vec<KeyRecord>,
    pub feature_flags: Vec<FeatureFlag>,
    pub required_reader_capabilities: Vec<String>,
}

impl Manifest {
    pub fn digest(&self) -> Result<Digest, CanonicalError> {
        canonical::digest(Domain::ARCHIVE_MANIFEST_V1, self)
    }
}

/// What a given reader can do with an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compatibility {
    /// Everything understood.
    Full,
    /// Data readable, but some required features are unknown: export/read the
    /// supported subset with an explicit warning; never execute.
    ReadOnlySubset { unsupported: Vec<String> },
    /// Cannot be read safely (unknown major version or suite).
    Incompatible { reason: String },
}

/// Capabilities a reader declares.
#[derive(Debug, Clone, Default)]
pub struct ReaderCapabilities {
    pub format_major: u16,
    pub max_format_minor: u16,
    pub suites: Vec<SuiteId>,
    pub capabilities: BTreeSet<String>,
    pub feature_flags: BTreeSet<String>,
}

/// `inspect_archive(reader_capabilities) -> compatibility` (§16).
pub fn inspect(
    header: &ClearHeader,
    manifest: Option<&Manifest>,
    reader: &ReaderCapabilities,
) -> Compatibility {
    if header.magic != MAGIC {
        return Compatibility::Incompatible {
            reason: "not an HCP archive".into(),
        };
    }
    if header.format_major != reader.format_major {
        return Compatibility::Incompatible {
            reason: format!(
                "format major {} not supported (reader {})",
                header.format_major, reader.format_major
            ),
        };
    }
    if !reader.suites.contains(&header.suite) {
        return Compatibility::Incompatible {
            reason: format!("suite {:?} not supported", header.suite),
        };
    }
    let Some(m) = manifest else {
        // Header-only inspection: decryptable, contents not yet checked.
        return Compatibility::Full;
    };
    let mut unsupported: Vec<String> = m
        .required_reader_capabilities
        .iter()
        .filter(|c| !reader.capabilities.contains(*c))
        .cloned()
        .collect();
    unsupported.extend(
        m.feature_flags
            .iter()
            .filter(|f| f.required && !reader.feature_flags.contains(&f.name))
            .map(|f| format!("feature:{}", f.name)),
    );
    if header.format_minor > reader.max_format_minor {
        unsupported.push(format!("format_minor:{}", header.format_minor));
    }
    if unsupported.is_empty() {
        Compatibility::Full
    } else {
        Compatibility::ReadOnlySubset { unsupported }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> ClearHeader {
        ClearHeader {
            magic: MAGIC.into(),
            format_major: FORMAT_MAJOR,
            format_minor: FORMAT_MINOR,
            suite: SuiteId::Hcp2026a,
            kdf: KdfParams {
                algorithm: "argon2id".into(),
                memory_kib: 65536,
                iterations: 3,
                parallelism: 1,
                salt_hex: "00".repeat(16),
            },
        }
    }

    fn manifest() -> Manifest {
        Manifest {
            archive_id: ArchiveId::from_bytes([9; 16]),
            subject: SubjectId::from_bytes([1; 16]),
            schema_set: crate::SCHEMA_SET.into(),
            created_unix: 0,
            creation_context: "synthetic-fixture".into(),
            inventory: vec![],
            key_lineage: vec![],
            feature_flags: vec![FeatureFlag {
                name: "receipts".into(),
                required: true,
            }],
            required_reader_capabilities: vec!["records".into()],
        }
    }

    fn reader() -> ReaderCapabilities {
        ReaderCapabilities {
            format_major: FORMAT_MAJOR,
            max_format_minor: FORMAT_MINOR,
            suites: vec![SuiteId::Hcp2026a],
            capabilities: ["records".to_string()].into(),
            feature_flags: ["receipts".to_string()].into(),
        }
    }

    #[test]
    fn full_when_everything_known() {
        assert_eq!(
            inspect(&header(), Some(&manifest()), &reader()),
            Compatibility::Full
        );
    }

    #[test]
    fn unknown_required_feature_is_read_only() {
        let mut m = manifest();
        m.feature_flags.push(FeatureFlag {
            name: "future-sync".into(),
            required: true,
        });
        m.feature_flags.push(FeatureFlag {
            name: "optional-thing".into(),
            required: false,
        });
        assert_eq!(
            inspect(&header(), Some(&m), &reader()),
            Compatibility::ReadOnlySubset {
                unsupported: vec!["feature:future-sync".into()]
            }
        );
    }

    #[test]
    fn newer_minor_is_read_only_newer_major_incompatible() {
        let mut h = header();
        h.format_minor += 1;
        assert!(matches!(
            inspect(&h, Some(&manifest()), &reader()),
            Compatibility::ReadOnlySubset { .. }
        ));
        h.format_major += 1;
        assert!(matches!(
            inspect(&h, None, &reader()),
            Compatibility::Incompatible { .. }
        ));
    }

    #[test]
    fn object_kinds_exclude_live_authority() {
        for bad in [
            "oauth_token",
            "api_key",
            "session",
            "permit",
            "approval",
            "job",
            "grant",
        ] {
            assert!(
                serde_json::from_str::<ObjectKind>(&format!("\"{bad}\"")).is_err(),
                "archive must not accept object kind {bad}"
            );
        }
    }

    #[test]
    fn header_has_no_subject() {
        let j = serde_json::to_string(&header()).unwrap();
        assert!(!j.contains("sub_") && !j.contains("subject"));
    }
}
