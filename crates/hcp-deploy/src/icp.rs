//! ICP checkpoint anchor (F04 pilot, G4). Placeholder: refuses every call.
//!
//! When implemented it must follow §12: batch salted, domain-separated receipt
//! commitments; stream-specific signing key; opaque stream ID, sequence, root
//! and prior-root link only; certified response verification; operator-paid
//! cycles, no user token.

use crate::anchor::{Checkpoint, CheckpointAnchor};
use crate::{DeployError, Result};

pub struct IcpAnchor;

const GATE: DeployError = DeployError::NotYetGated {
    backend: "icp-anchor",
    gate: "G4/F04",
};

impl CheckpointAnchor for IcpAnchor {
    fn name(&self) -> &'static str {
        "icp-anchor"
    }
    fn submit(&self, _: &Checkpoint) -> Result<()> {
        Err(GATE)
    }
    fn latest(&self, _: &str) -> Result<Option<Checkpoint>> {
        Err(GATE)
    }
}
