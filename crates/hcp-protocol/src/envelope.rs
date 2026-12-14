//! Action envelope and MVP capability set (§07).

use crate::canonical::{self, CanonicalError, Digest, Domain};
use crate::classification::Classification;
use crate::ids::{AgentId, DeviceId, SessionId, SubjectId, TaskId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The complete MVP capability vocabulary (§07 table). Anything not listed is
/// denied by default; there is deliberately no generic "other" variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    #[serde(rename = "vault.read")]
    VaultRead,
    #[serde(rename = "vault.search")]
    VaultSearch,
    #[serde(rename = "gmail.read")]
    GmailRead,
    #[serde(rename = "calendar.read")]
    CalendarRead,
    #[serde(rename = "model.infer.local")]
    ModelInferLocal,
    #[serde(rename = "model.infer.remote")]
    ModelInferRemote,
    #[serde(rename = "email.draft.local")]
    EmailDraftLocal,
    #[serde(rename = "calendar.create")]
    CalendarCreate,
}

impl Capability {
    /// Requires exact, single-use approval on the trusted confirmation surface.
    pub fn requires_exact_approval(self) -> bool {
        matches!(self, Capability::CalendarCreate)
    }

    /// Produces an external side effect handled by the broker (§08).
    pub fn is_external_write(self) -> bool {
        matches!(self, Capability::CalendarCreate)
    }

    /// Operations that are never agent capabilities: backup/export/delete and
    /// policy/key/update changes (§07) are human-only workflows and therefore
    /// have no `Capability` variant at all. This function documents that fact
    /// for readers and tests.
    pub const HUMAN_ONLY_OPERATIONS: &'static [&'static str] = &[
        "backup",
        "export",
        "delete",
        "policy.change",
        "key.change",
        "update.install",
    ];
}

/// Canonical action envelope. Its digest is what the user approves and what
/// the broker re-checks just before dispatch. Any material edit changes the
/// digest and invalidates the approval.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionEnvelope {
    pub schema: String,
    pub subject: SubjectId,
    pub device: DeviceId,
    pub authority_epoch: u64,
    pub session: SessionId,
    pub task: TaskId,
    pub agent: AgentId,
    pub capability: Capability,
    /// Exact typed payload for the connector (e.g. calendar event body).
    pub payload: Value,
    pub account: String,
    pub destination: String,
    pub resource_ids: Vec<String>,
    pub classification: Classification,
    pub policy_revision: u64,
    pub connector_schema_version: String,
    /// 128-bit random nonce, hex.
    pub nonce: String,
    pub deadline_unix: i64,
}

pub const ENVELOPE_SCHEMA_V1: &str = "hcp.action-envelope/1";

impl ActionEnvelope {
    pub fn digest(&self) -> Result<Digest, CanonicalError> {
        canonical::digest(Domain::ACTION_ENVELOPE_V1, self)
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;
    use serde_json::json;

    /// Synthetic calendar-create envelope. No real account data.
    pub fn calendar_create() -> ActionEnvelope {
        ActionEnvelope {
            schema: ENVELOPE_SCHEMA_V1.into(),
            subject: SubjectId::from_bytes([1; 16]),
            device: DeviceId::from_bytes([2; 16]),
            authority_epoch: 1,
            session: SessionId::from_bytes([3; 16]),
            task: TaskId::from_bytes([4; 16]),
            agent: AgentId::from_bytes([5; 16]),
            capability: Capability::CalendarCreate,
            payload: json!({
                "summary": "Synthetic planning session",
                "start": "2027-01-04T15:00:00Z",
                "end": "2027-01-04T15:30:00Z",
                "timezone": "UTC",
                "client_event_id": "fixture-0001"
            }),
            account: "fake-provider:test-account".into(),
            destination: "fake-calendar:primary".into(),
            resource_ids: vec![],
            classification: Classification::D1,
            policy_revision: 7,
            connector_schema_version: "fake-calendar/1".into(),
            nonce: "00112233445566778899aabbccddeeff".into(),
            deadline_unix: 1_798_000_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::calendar_create;
    use super::*;
    use serde_json::json;

    #[test]
    fn digest_is_stable_across_serde_round_trip() {
        let e = calendar_create();
        let j = serde_json::to_string_pretty(&e).unwrap();
        let back: ActionEnvelope = serde_json::from_str(&j).unwrap();
        assert_eq!(e.digest().unwrap(), back.digest().unwrap());
    }

    #[test]
    fn any_material_edit_changes_digest() {
        let base = calendar_create().digest().unwrap();
        type Edit = Box<dyn Fn(&mut ActionEnvelope)>;
        let edits: Vec<Edit> = vec![
            Box::new(|e| e.payload["summary"] = json!("Edited")),
            Box::new(|e| e.payload["end"] = json!("2027-01-04T16:30:00Z")),
            Box::new(|e| e.nonce = "ffeeddccbbaa99887766554433221100".into()),
            Box::new(|e| e.authority_epoch += 1),
            Box::new(|e| e.policy_revision += 1),
            Box::new(|e| e.destination = "fake-calendar:other".into()),
            Box::new(|e| e.account = "fake-provider:other".into()),
            Box::new(|e| e.classification = Classification::D0),
        ];
        for edit in edits {
            let mut e = calendar_create();
            edit(&mut e);
            assert_ne!(e.digest().unwrap(), base);
        }
    }

    #[test]
    fn unknown_fields_rejected() {
        let mut v = serde_json::to_value(calendar_create()).unwrap();
        v["attendees"] = json!(["someone@example.invalid"]);
        assert!(serde_json::from_value::<ActionEnvelope>(v).is_err());
    }

    #[test]
    fn unknown_capability_rejected() {
        let mut v = serde_json::to_value(calendar_create()).unwrap();
        v["capability"] = json!("email.send");
        assert!(serde_json::from_value::<ActionEnvelope>(v).is_err());
    }

    #[test]
    fn floats_in_payload_rejected_by_digest() {
        let mut e = calendar_create();
        e.payload["duration_hours"] = json!(0.5);
        assert!(e.digest().is_err());
    }
}
