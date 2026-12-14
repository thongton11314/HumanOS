//! # hcp-deploy
//!
//! The "three versions, easy to lift and shift" requirement (ADR-22) expressed
//! as two small traits plus a profile:
//!
//! * [`BlobStore`] stores **ciphertext only** (encrypted vault objects and
//!   archive chunks). Local filesystem today; user-chosen cloud object storage
//!   later (F01).
//! * [`CheckpointAnchor`] records receipt-chain checkpoints (salted roots, no
//!   personal data). Local append-only log today; ICP canister later (F04).
//!
//! A [`Deployment`] **always** owns a local store and anchor. Cloud and
//! blockchain are *additional* replicas/anchors, never replacements, so losing
//! a provider or chain can never make owned data unrecoverable (I12) and the
//! kernel never waits on a network to authorize a local read (I08).
//!
//! What is deliberately *not* swappable: the kernel, policy evaluation and
//! keys. Those stay on the device in every profile (§04, §12). "Running on a
//! blockchain" therefore means verifiable checkpoints (and possibly encrypted
//! replicas), not running the authority or storing plaintext on chain.

pub mod anchor;
pub mod local;
pub mod store;

#[cfg(feature = "cloud")]
pub mod cloud;
#[cfg(feature = "icp")]
pub mod icp;

pub use anchor::{Checkpoint, CheckpointAnchor};
pub use store::{BlobKey, BlobStore, Ciphertext};

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum DeployError {
    #[error("backend `{backend}` is not available until gate {gate} (see ADR-22)")]
    NotYetGated {
        backend: &'static str,
        gate: &'static str,
    },
    #[error("blob not found: {0}")]
    NotFound(String),
    #[error("invalid blob key: {0}")]
    InvalidKey(String),
    #[error("checkpoint rejected: {0}")]
    CheckpointRejected(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("encoding: {0}")]
    Encoding(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, DeployError>;

/// Deployment variant chosen by the user. Each later profile *adds* to Local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    /// MVP: everything on this device.
    Local,
    /// Local + encrypted replicas to user-chosen object storage (F01, G4).
    LocalPlusCloud,
    /// Local + ICP checkpoint anchoring (F04 pilot, G4).
    LocalPlusBlockchain,
}

/// The composed set of backends for a profile.
pub struct Deployment {
    pub profile: Profile,
    pub local_store: Box<dyn BlobStore>,
    pub local_anchor: Box<dyn CheckpointAnchor>,
    pub replicas: Vec<Box<dyn BlobStore>>,
    pub external_anchors: Vec<Box<dyn CheckpointAnchor>>,
}

impl Deployment {
    /// Build the local-only deployment rooted at `dir`.
    pub fn local(dir: impl Into<std::path::PathBuf>) -> Result<Self> {
        let dir = dir.into();
        Ok(Deployment {
            profile: Profile::Local,
            local_store: Box::new(local::FsBlobStore::open(dir.join("blobs"))?),
            local_anchor: Box::new(local::FileAnchor::open(dir.join("anchor.log"))?),
            replicas: vec![],
            external_anchors: vec![],
        })
    }

    /// Write to the local store first; replicas are best-effort and reported
    /// separately so a replica failure never blocks local operation.
    pub fn put(&self, key: &BlobKey, data: &Ciphertext) -> Result<Vec<DeployError>> {
        self.local_store.put(key, data)?;
        Ok(self
            .replicas
            .iter()
            .filter_map(|r| r.put(key, data).err())
            .collect())
    }

    /// Reads always come from the local store.
    pub fn get(&self, key: &BlobKey) -> Result<Ciphertext> {
        self.local_store.get(key)
    }

    /// Anchor locally (must succeed) and to any external anchors (best-effort).
    pub fn checkpoint(&self, cp: &Checkpoint) -> Result<Vec<DeployError>> {
        self.local_anchor.submit(cp)?;
        Ok(self
            .external_anchors
            .iter()
            .filter_map(|a| a.submit(cp).err())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Down;
    impl BlobStore for Down {
        fn name(&self) -> &'static str {
            "down"
        }
        fn put(&self, _: &BlobKey, _: &Ciphertext) -> Result<()> {
            Err(DeployError::NotYetGated {
                backend: "down",
                gate: "test",
            })
        }
        fn get(&self, k: &BlobKey) -> Result<Ciphertext> {
            Err(DeployError::NotFound(k.to_string()))
        }
        fn delete(&self, _: &BlobKey) -> Result<()> {
            Ok(())
        }
        fn list(&self) -> Result<Vec<BlobKey>> {
            Ok(vec![])
        }
    }

    #[test]
    fn replica_failure_never_blocks_local() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = Deployment::local(dir.path()).unwrap();
        d.replicas.push(Box::new(Down));
        let k = BlobKey::new("obj-1").unwrap();
        let errs = d.put(&k, &Ciphertext(vec![1, 2, 3])).unwrap();
        assert_eq!(errs.len(), 1);
        assert_eq!(d.get(&k).unwrap().0, vec![1, 2, 3]);
    }
}
