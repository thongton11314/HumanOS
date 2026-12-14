use crate::Result;
use hcp_protocol::canonical::Digest;
use serde::{Deserialize, Serialize};

/// One checkpoint of a receipt chain (§08, §12). Contains only an opaque
/// stream ID, a sequence number and salted roots: no content, credentials,
/// embeddings, personal IDs or policy bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    /// Opaque per-stream identifier, unlinkable to the subject ID.
    pub stream_id: String,
    pub sequence: u64,
    pub root: Digest,
    pub prior_root: Option<Digest>,
}

/// Something that can witness checkpoints. Local append-only log (MVP) or an
/// external verifier such as an ICP canister (F04). A verified checkpoint
/// authenticates a committed prefix only; it does not prove completeness or
/// factual truth (I09).
pub trait CheckpointAnchor: Send + Sync {
    fn name(&self) -> &'static str;
    /// Must reject a sequence that is not exactly `last + 1` or whose
    /// `prior_root` does not match the last accepted root.
    fn submit(&self, cp: &Checkpoint) -> Result<()>;
    fn latest(&self, stream_id: &str) -> Result<Option<Checkpoint>>;
}
