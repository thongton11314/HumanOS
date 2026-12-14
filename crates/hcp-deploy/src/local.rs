//! Local filesystem backends (MVP profile).

use crate::anchor::{Checkpoint, CheckpointAnchor};
use crate::store::{BlobKey, BlobStore, Ciphertext};
use crate::{DeployError, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Ciphertext blobs as files. Writes go to a temp file, are fsynced, then
/// renamed so a crash never leaves a half-written blob under the real name.
pub struct FsBlobStore {
    dir: PathBuf,
}

impl FsBlobStore {
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(FsBlobStore { dir })
    }

    fn path(&self, key: &BlobKey) -> PathBuf {
        self.dir.join(format!("{}.blob", key.as_str()))
    }
}

impl BlobStore for FsBlobStore {
    fn name(&self) -> &'static str {
        "local-fs"
    }

    fn put(&self, key: &BlobKey, data: &Ciphertext) -> Result<()> {
        let final_path = self.path(key);
        let tmp = self.dir.join(format!(".{}.tmp", key.as_str()));
        {
            let mut f = File::create(&tmp)?;
            f.write_all(&data.0)?;
            f.sync_all()?;
        }
        fs::rename(&tmp, &final_path)?;
        Ok(())
    }

    fn get(&self, key: &BlobKey) -> Result<Ciphertext> {
        match fs::read(self.path(key)) {
            Ok(b) => Ok(Ciphertext(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(DeployError::NotFound(key.to_string()))
            }
            Err(e) => Err(e.into()),
        }
    }

    fn delete(&self, key: &BlobKey) -> Result<()> {
        match fs::remove_file(self.path(key)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn list(&self) -> Result<Vec<BlobKey>> {
        let mut out = vec![];
        for entry in fs::read_dir(&self.dir)? {
            let name = entry?.file_name();
            let name = name.to_string_lossy();
            if let Some(stem) = name.strip_suffix(".blob") {
                if let Ok(k) = BlobKey::new(stem) {
                    out.push(k);
                }
            }
        }
        out.sort();
        Ok(out)
    }
}

/// Append-only JSON-lines checkpoint log with monotonic sequence and parent
/// root checks. Tamper evidence for the local chain only.
pub struct FileAnchor {
    path: PathBuf,
    lock: Mutex<()>,
}

impl FileAnchor {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if let Some(p) = path.parent() {
            fs::create_dir_all(p)?;
        }
        OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(FileAnchor {
            path,
            lock: Mutex::new(()),
        })
    }

    fn read_all(path: &Path) -> Result<Vec<Checkpoint>> {
        let f = File::open(path)?;
        let mut out = vec![];
        for line in BufReader::new(f).lines() {
            let line = line?;
            if !line.trim().is_empty() {
                out.push(serde_json::from_str(&line)?);
            }
        }
        Ok(out)
    }
}

impl CheckpointAnchor for FileAnchor {
    fn name(&self) -> &'static str {
        "local-file"
    }

    fn submit(&self, cp: &Checkpoint) -> Result<()> {
        let _g = self.lock.lock().expect("anchor lock poisoned");
        let last = Self::read_all(&self.path)?
            .into_iter()
            .rfind(|c| c.stream_id == cp.stream_id);
        match (&last, cp.sequence, &cp.prior_root) {
            (None, 0, None) => {}
            (Some(l), s, Some(prior)) if s == l.sequence + 1 && *prior == l.root => {}
            (Some(l), s, _) if s == l.sequence && l == cp => return Ok(()), // idempotent retry
            _ => {
                return Err(DeployError::CheckpointRejected(format!(
                    "stream {} expected sequence {} with matching prior root",
                    cp.stream_id,
                    last.map(|l| l.sequence + 1).unwrap_or(0)
                )))
            }
        }
        let mut f = OpenOptions::new().append(true).open(&self.path)?;
        writeln!(f, "{}", serde_json::to_string(cp)?)?;
        f.sync_all()?;
        Ok(())
    }

    fn latest(&self, stream_id: &str) -> Result<Option<Checkpoint>> {
        Ok(Self::read_all(&self.path)?
            .into_iter()
            .rfind(|c| c.stream_id == stream_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hcp_protocol::canonical::Digest;

    #[test]
    fn blob_round_trip_list_delete() {
        let dir = tempfile::tempdir().unwrap();
        let s = FsBlobStore::open(dir.path()).unwrap();
        let a = BlobKey::new("a").unwrap();
        let b = BlobKey::new("b").unwrap();
        s.put(&b, &Ciphertext(vec![2])).unwrap();
        s.put(&a, &Ciphertext(vec![1])).unwrap();
        s.put(&a, &Ciphertext(vec![1, 1])).unwrap();
        assert_eq!(s.list().unwrap(), vec![a.clone(), b.clone()]);
        assert_eq!(s.get(&a).unwrap().0, vec![1, 1]);
        s.delete(&a).unwrap();
        s.delete(&a).unwrap();
        assert!(matches!(s.get(&a), Err(DeployError::NotFound(_))));
    }

    fn cp(seq: u64, root: u8, prior: Option<u8>) -> Checkpoint {
        Checkpoint {
            stream_id: "stream-x".into(),
            sequence: seq,
            root: Digest([root; 32]),
            prior_root: prior.map(|p| Digest([p; 32])),
        }
    }

    #[test]
    fn anchor_enforces_sequence_and_parent() {
        let dir = tempfile::tempdir().unwrap();
        let a = FileAnchor::open(dir.path().join("a.log")).unwrap();
        assert!(a.submit(&cp(1, 1, None)).is_err(), "must start at 0");
        a.submit(&cp(0, 1, None)).unwrap();
        a.submit(&cp(0, 1, None)).unwrap(); // idempotent retry
        assert!(a.submit(&cp(0, 9, None)).is_err(), "conflicting sequence");
        assert!(a.submit(&cp(1, 2, Some(7))).is_err(), "wrong parent");
        assert!(a.submit(&cp(2, 2, Some(1))).is_err(), "gap");
        a.submit(&cp(1, 2, Some(1))).unwrap();
        assert_eq!(a.latest("stream-x").unwrap().unwrap().sequence, 1);
        assert_eq!(a.latest("other").unwrap(), None);
    }
}
