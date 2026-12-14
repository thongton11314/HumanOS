//! HCP-02 Identity subset (§05): key records, lineage and authority state.

use crate::ids::{DeviceId, KeyId, SubjectId};
use serde::{Deserialize, Serialize};

/// Algorithm suites allowed for new writes in G0/G1 (§05). Unknown or
/// deprecated suites are rejected for new writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SuiteId {
    /// Argon2id KEK, HKDF-SHA-256, XChaCha20-Poly1305 objects, Ed25519 signatures.
    #[serde(rename = "hcp-suite-2026a")]
    Hcp2026a,
}

impl SuiteId {
    pub const ALLOWED_FOR_NEW_WRITES: &'static [SuiteId] = &[SuiteId::Hcp2026a];

    pub fn allowed_for_new_writes(self) -> bool {
        Self::ALLOWED_FOR_NEW_WRITES.contains(&self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyPurpose {
    /// Offline, recovery-protected; device enrollment and rotation only.
    RootSigning,
    /// Routine receipts and session signing for one enrolled device.
    DeviceSigning,
    /// Signs release artifacts. Never a user key (CR-22).
    ReleaseSigning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevocationStatus {
    Active,
    Rotated,
    Revoked,
}

/// One entry in a key lineage (§05 "Key records include ...").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyRecord {
    pub key_id: KeyId,
    pub suite: SuiteId,
    pub purpose: KeyPurpose,
    /// Raw public key, hex encoded.
    pub public_key: String,
    /// Key that signed this record's transition (None only for a root genesis).
    pub issuer: Option<KeyId>,
    pub subject: SubjectId,
    pub device: Option<DeviceId>,
    pub valid_from_unix: i64,
    pub valid_until_unix: Option<i64>,
    pub version: u32,
    pub predecessor: Option<KeyId>,
    pub status: RevocationStatus,
}

/// Lifecycle state of local authority after enrollment or restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuthorityStatus {
    /// Normal enrolled device.
    Active,
    /// Restored: data readable, no execution until reviewed (§05, I05).
    Quarantined,
    /// User pressed pause: grants suspended, approvals invalidated (§07).
    Paused,
}

/// Local authority domain state checked by the kernel on every request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorityState {
    pub subject: SubjectId,
    pub device: DeviceId,
    /// Enrollment/recovery generation; not globally ordered offline.
    pub epoch: u64,
    /// Monotonic within an epoch; bumps on revoke, pause or policy change.
    pub policy_revision: u64,
    pub status: AuthorityStatus,
}

impl AuthorityState {
    /// State for a freshly restored archive on a new device: new epoch,
    /// revision reset, quarantined. Never reuses the old device ID.
    pub fn after_restore(prev: &AuthorityState, new_device: DeviceId) -> Self {
        assert_ne!(
            prev.device, new_device,
            "restore must create a new device ID (§05)"
        );
        AuthorityState {
            subject: prev.subject,
            device: new_device,
            epoch: prev.epoch + 1,
            policy_revision: 0,
            status: AuthorityStatus::Quarantined,
        }
    }

    /// Pause increments the policy revision so outstanding approvals go stale.
    pub fn pause(&mut self) {
        self.policy_revision += 1;
        self.status = AuthorityStatus::Paused;
    }

    /// Any policy change or revocation increments the revision.
    pub fn bump_revision(&mut self) {
        self.policy_revision += 1;
    }

    pub fn can_execute(&self) -> bool {
        self.status == AuthorityStatus::Active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active() -> AuthorityState {
        AuthorityState {
            subject: SubjectId::from_bytes([1; 16]),
            device: DeviceId::from_bytes([2; 16]),
            epoch: 1,
            policy_revision: 7,
            status: AuthorityStatus::Active,
        }
    }

    #[test]
    fn restore_quarantines_with_new_epoch_and_device() {
        let a = active();
        let r = AuthorityState::after_restore(&a, DeviceId::from_bytes([3; 16]));
        assert_eq!(r.status, AuthorityStatus::Quarantined);
        assert_eq!(r.epoch, 2);
        assert_eq!(r.subject, a.subject);
        assert!(!r.can_execute());
    }

    #[test]
    #[should_panic]
    fn restore_cannot_reuse_device() {
        let a = active();
        AuthorityState::after_restore(&a, a.device);
    }

    #[test]
    fn pause_bumps_revision_and_stops_execution() {
        let mut a = active();
        a.pause();
        assert_eq!(a.policy_revision, 8);
        assert!(!a.can_execute());
    }

    #[test]
    fn suite_serializes_stably() {
        assert_eq!(
            serde_json::to_string(&SuiteId::Hcp2026a).unwrap(),
            "\"hcp-suite-2026a\""
        );
        assert!(serde_json::from_str::<SuiteId>("\"hcp-suite-legacy\"").is_err());
    }
}
