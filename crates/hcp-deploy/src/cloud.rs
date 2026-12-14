//! Cloud object storage replica (F01, G4). Placeholder: refuses every call.

use crate::store::{BlobKey, BlobStore, Ciphertext};
use crate::{DeployError, Result};

pub struct CloudObjectStore;

const GATE: DeployError = DeployError::NotYetGated {
    backend: "cloud-object-store",
    gate: "G4/F01",
};

impl BlobStore for CloudObjectStore {
    fn name(&self) -> &'static str {
        "cloud-object-store"
    }
    fn put(&self, _: &BlobKey, _: &Ciphertext) -> Result<()> {
        Err(GATE)
    }
    fn get(&self, _: &BlobKey) -> Result<Ciphertext> {
        Err(GATE)
    }
    fn delete(&self, _: &BlobKey) -> Result<()> {
        Err(GATE)
    }
    fn list(&self) -> Result<Vec<BlobKey>> {
        Err(GATE)
    }
}
