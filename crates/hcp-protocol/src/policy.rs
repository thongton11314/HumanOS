//! HCP-04 Authority subset (§07, §11): grants and portable policy templates.
//!
//! A [`PolicyTemplate`] is what an archive may carry: recommendations and
//! constraints that a human must re-activate after review. A [`Grant`] is live
//! local authority and is never exported.

use crate::classification::Classification;
use crate::envelope::Capability;
use crate::ids::{AgentId, GrantId, TaskId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub max_tool_proposals: u32,
    pub max_retrieved_items: u32,
    pub max_seconds: u32,
    pub max_connector_calls: u32,
    pub max_cost_microusd: u64,
}

impl Budget {
    /// Default task budget proposed in §07: 20 proposals, 50 items, 5 minutes.
    pub fn mvp_default() -> Self {
        Budget {
            max_tool_proposals: 20,
            max_retrieved_items: 50,
            max_seconds: 300,
            max_connector_calls: 20,
            max_cost_microusd: 0,
        }
    }
}

/// Live, local, non-exportable authority. Deliberately not `Serialize` so
/// that it cannot be written into an archive by accident.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub id: GrantId,
    pub actor: AgentId,
    pub task: TaskId,
    pub capability: Capability,
    pub resource_selectors: Vec<String>,
    pub destination: String,
    pub purpose: String,
    pub max_classification: Classification,
    pub not_before_unix: i64,
    pub expires_unix: i64,
    pub budget: Budget,
    /// Epoch and revision at issue time; a later revision invalidates it.
    pub epoch: u64,
    pub policy_revision: u64,
}

/// Portable template (HCP-04). No IDs of live actors, no credentials, no
/// approval tokens. Import requires explicit human review to become grants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyTemplate {
    pub name: String,
    pub capability: Capability,
    pub resource_selectors: Vec<String>,
    pub destination: String,
    pub purpose: String,
    pub max_classification: Classification,
    pub max_validity_seconds: u32,
    pub budget: Budget,
}

impl Grant {
    pub fn to_template(&self, name: impl Into<String>) -> PolicyTemplate {
        PolicyTemplate {
            name: name.into(),
            capability: self.capability,
            resource_selectors: self.resource_selectors.clone(),
            destination: self.destination.clone(),
            purpose: self.purpose.clone(),
            max_classification: self.max_classification,
            max_validity_seconds: (self.expires_unix - self.not_before_unix)
                .clamp(0, u32::MAX as i64) as u32,
            budget: self.budget.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_carries_no_live_identity() {
        let g = Grant {
            id: GrantId::from_bytes([1; 16]),
            actor: AgentId::from_bytes([2; 16]),
            task: TaskId::from_bytes([3; 16]),
            capability: Capability::CalendarCreate,
            resource_selectors: vec!["calendar:primary".into()],
            destination: "fake-calendar:primary".into(),
            purpose: "meeting prep".into(),
            max_classification: Classification::D1,
            not_before_unix: 0,
            expires_unix: 300,
            budget: Budget::mvp_default(),
            epoch: 1,
            policy_revision: 1,
        };
        let j = serde_json::to_string(&g.to_template("t")).unwrap();
        for forbidden in ["grt_", "agt_", "tsk_", "epoch", "policy_revision"] {
            assert!(!j.contains(forbidden), "template leaked {forbidden}: {j}");
        }
    }
}
