use crate::{DeployError, Result};
use std::fmt;

/// Opaque encrypted bytes. Backends only ever see this type; the vault does
/// all encryption before a blob leaves it.
#[derive(Clone, PartialEq, Eq)]
pub struct Ciphertext(pub Vec<u8>);

impl fmt::Debug for Ciphertext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ciphertext({} bytes)", self.0.len())
    }
}

/// Storage key: `[a-z0-9._-]{1,128}`, no path separators. Keys are object IDs,
/// never names derived from personal content.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlobKey(String);

impl BlobKey {
    pub fn new(s: impl Into<String>) -> Result<Self> {
        let s = s.into();
        let ok = !s.is_empty()
            && s.len() <= 128
            && !s.starts_with('.')
            && s.bytes()
                .all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'));
        if ok {
            Ok(BlobKey(s))
        } else {
            Err(DeployError::InvalidKey(s))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BlobKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A place to keep ciphertext. Implementations: local filesystem (MVP),
/// cloud object storage (F01), possibly distributed archive (conditional pilot).
pub trait BlobStore: Send + Sync {
    fn name(&self) -> &'static str;
    fn put(&self, key: &BlobKey, data: &Ciphertext) -> Result<()>;
    fn get(&self, key: &BlobKey) -> Result<Ciphertext>;
    fn delete(&self, key: &BlobKey) -> Result<()>;
    fn list(&self) -> Result<Vec<BlobKey>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_reject_paths_and_hidden_names() {
        for bad in [
            "",
            "../x",
            "a/b",
            "a\\b",
            ".hidden",
            "UPPER",
            &"x".repeat(129),
        ] {
            assert!(BlobKey::new(bad).is_err(), "{bad}");
        }
        assert!(BlobKey::new("rec_0011.v2-chunk_3").is_ok());
    }
}
