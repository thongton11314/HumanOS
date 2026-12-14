//! # G0 spike: crypto hierarchy, encrypted export and quarantined restore
//!
//! Exercises the proposed suite from `HumanOS_Design_v3.2.md` §05 end to end
//! with **synthetic data only**:
//!
//! * random 256-bit vault root key;
//! * passphrase KEK via Argon2id (salted, calibrated params) and an independent
//!   high-entropy recovery secret whose KEK comes from HKDF-SHA-256;
//! * HKDF-SHA-256 with versioned domain labels for every sub-key;
//! * per-object random DEKs; XChaCha20-Poly1305 for objects and key wraps;
//! * authenticated metadata (AAD) binding object ID, archive ID, schema and suite;
//! * Ed25519 device signature over the canonical manifest digest;
//! * restore into a new device with authority `QUARANTINED` (I05).
//!
//! This is evidence-gathering code, not the vault crate. Findings feed an ADR
//! and the `crates/vault` / `crates/hcp-archive` design in G1.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hcp_deploy::{BlobKey, BlobStore, Ciphertext};
use hcp_protocol::archive::{self, ClearHeader, InventoryEntry, KdfParams, Manifest, ObjectKind};
use hcp_protocol::canonical::{self, digest_bytes, Digest, Domain};
use hcp_protocol::identity::{
    AuthorityState, AuthorityStatus, KeyPurpose, KeyRecord, RevocationStatus, SuiteId,
};
use hcp_protocol::ids::{ArchiveId, DeviceId, KeyId, SubjectId};
use hkdf::Hkdf;
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::fs;
use std::path::Path;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Debug, thiserror::Error)]
pub enum SpikeError {
    #[error("wrong passphrase or recovery secret, or key slot tampered")]
    Unlock,
    #[error("authentication failed for {0}")]
    Auth(String),
    #[error("integrity check failed for {0}")]
    Integrity(String),
    #[error("manifest signature invalid")]
    Signature,
    #[error("archive incompatible: {0}")]
    Incompatible(String),
    #[error("kdf: {0}")]
    Kdf(String),
    #[error(transparent)]
    Deploy(#[from] hcp_deploy::DeployError),
    #[error(transparent)]
    Canonical(#[from] canonical::CanonicalError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, SpikeError>;

// ---------------------------------------------------------------- keys

/// HKDF labels. Versioned so a future suite can never collide with this one.
mod label {
    pub const DEK_WRAP: &[u8] = b"hcp-suite-2026a/dek-wrap/v1";
    pub const MANIFEST: &[u8] = b"hcp-suite-2026a/manifest/v1";
    pub const RECOVERY_KEK: &[u8] = b"hcp-suite-2026a/recovery-kek/v1";
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct RootKey([u8; 32]);

impl RootKey {
    pub fn generate() -> Self {
        let mut k = [0u8; 32];
        OsRng.fill_bytes(&mut k);
        RootKey(k)
    }

    fn derive(&self, label: &[u8]) -> Zeroizing<[u8; 32]> {
        hkdf32(&self.0, label)
    }
}

fn hkdf32(ikm: &[u8], label: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(None, ikm)
        .expand(label, out.as_mut())
        .expect("32 bytes is a valid HKDF length");
    out
}

/// Argon2id parameters. `reference()` is the proposed desktop setting to be
/// calibrated on G0 reference hardware; `fast_for_tests()` is for CI only.
#[derive(Debug, Clone, Copy)]
pub struct KdfCost {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfCost {
    pub const fn reference() -> Self {
        KdfCost {
            memory_kib: 256 * 1024,
            iterations: 3,
            parallelism: 4,
        }
    }
    pub const fn fast_for_tests() -> Self {
        KdfCost {
            memory_kib: 1024,
            iterations: 1,
            parallelism: 1,
        }
    }
}

fn argon2_kek(passphrase: &[u8], salt: &[u8], cost: KdfCost) -> Result<Zeroizing<[u8; 32]>> {
    let params = Params::new(cost.memory_kib, cost.iterations, cost.parallelism, Some(32))
        .map_err(|e| SpikeError::Kdf(e.to_string()))?;
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(passphrase, salt, out.as_mut())
        .map_err(|e| SpikeError::Kdf(e.to_string()))?;
    Ok(out)
}

/// High-entropy recovery secret shown once to the user (recovery kit).
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct RecoverySecret([u8; 32]);

impl RecoverySecret {
    pub fn generate() -> Self {
        let mut k = [0u8; 32];
        OsRng.fill_bytes(&mut k);
        RecoverySecret(k)
    }
    pub fn to_hex(&self) -> Zeroizing<String> {
        Zeroizing::new(hex::encode(self.0))
    }
    pub fn from_hex(s: &str) -> Option<Self> {
        let mut k = [0u8; 32];
        hex::decode_to_slice(s.trim(), &mut k).ok()?;
        Some(RecoverySecret(k))
    }
}

// ---------------------------------------------------------------- AEAD helpers

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Sealed {
    nonce_hex: String,
    ct_hex: String,
}

fn seal(key: &[u8; 32], aad: &[u8], plaintext: &[u8]) -> (Vec<u8>, [u8; 24]) {
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    let ct = XChaCha20Poly1305::new(key.into())
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .expect("encryption cannot fail for in-memory buffers");
    (ct, nonce)
}

fn open(key: &[u8; 32], nonce: &[u8; 24], aad: &[u8], ct: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    XChaCha20Poly1305::new(key.into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: ct, aad })
        .ok()
        .map(Zeroizing::new)
}

fn seal_hex(key: &[u8; 32], aad: &[u8], pt: &[u8]) -> Sealed {
    let (ct, n) = seal(key, aad, pt);
    Sealed {
        nonce_hex: hex::encode(n),
        ct_hex: hex::encode(ct),
    }
}

fn open_hex(key: &[u8; 32], aad: &[u8], s: &Sealed) -> Option<Zeroizing<Vec<u8>>> {
    let mut n = [0u8; 24];
    hex::decode_to_slice(&s.nonce_hex, &mut n).ok()?;
    open(key, &n, aad, &hex::decode(&s.ct_hex).ok()?)
}

// ---------------------------------------------------------------- object encryption

/// Authenticated metadata bound into every object's AEAD (§05).
#[derive(Serialize)]
struct ObjectAad<'a> {
    object_id: &'a str,
    archive_id: ArchiveId,
    schema: &'a str,
    suite: SuiteId,
    kind: ObjectKind,
}

/// Blob layout: `nonce(24) || len(wrapped_dek)(2, BE) || wrapped_dek || nonce(24) || content_ct`.
fn encrypt_object(root: &RootKey, aad: &[u8], plaintext: &[u8]) -> Vec<u8> {
    let mut dek = Zeroizing::new([0u8; 32]);
    OsRng.fill_bytes(dek.as_mut());
    let wrap_key = root.derive(label::DEK_WRAP);
    let (wrapped, n1) = seal(&wrap_key, aad, dek.as_ref());
    let (ct, n2) = seal(&dek, aad, plaintext);
    let mut out = Vec::with_capacity(24 + 2 + wrapped.len() + 24 + ct.len());
    out.extend_from_slice(&n1);
    out.extend_from_slice(&(wrapped.len() as u16).to_be_bytes());
    out.extend_from_slice(&wrapped);
    out.extend_from_slice(&n2);
    out.extend_from_slice(&ct);
    out
}

fn decrypt_object(
    root: &RootKey,
    aad: &[u8],
    blob: &[u8],
    label_for_err: &str,
) -> Result<Zeroizing<Vec<u8>>> {
    let err = || SpikeError::Auth(label_for_err.to_string());
    if blob.len() < 26 {
        return Err(err());
    }
    let n1: [u8; 24] = blob[..24].try_into().unwrap();
    let wl = u16::from_be_bytes([blob[24], blob[25]]) as usize;
    let rest = &blob[26..];
    if rest.len() < wl + 24 {
        return Err(err());
    }
    let wrapped = &rest[..wl];
    let n2: [u8; 24] = rest[wl..wl + 24].try_into().unwrap();
    let ct = &rest[wl + 24..];
    let wrap_key = root.derive(label::DEK_WRAP);
    let dek = open(&wrap_key, &n1, aad, wrapped).ok_or_else(err)?;
    let dek: [u8; 32] = dek.as_slice().try_into().map_err(|_| err())?;
    let dek = Zeroizing::new(dek);
    open(&dek, &n2, aad, ct).ok_or_else(err)
}

// ---------------------------------------------------------------- archive

/// Key slots stored next to the clear header. Both wrap the same root key.
#[derive(Serialize, Deserialize)]
struct KeySlots {
    passphrase: Sealed,
    recovery: Sealed,
}

#[derive(Serialize, Deserialize)]
struct SignedManifest {
    sealed: Sealed,
    signer_public_key_hex: String,
    signature_hex: String,
}

/// One synthetic object to export.
pub struct ExportObject {
    pub id: String,
    pub kind: ObjectKind,
    pub schema: String,
    pub plaintext: Vec<u8>,
}

/// Source device state needed to write an archive.
pub struct SourceVault {
    pub subject: SubjectId,
    pub device: DeviceId,
    pub device_key: SigningKey,
    pub device_key_record: KeyRecord,
    pub authority: AuthorityState,
    pub root: RootKey,
}

impl SourceVault {
    /// Fresh synthetic enrollment.
    pub fn enroll() -> Self {
        let subject = SubjectId::generate();
        let device = DeviceId::generate();
        let device_key = SigningKey::generate(&mut OsRng);
        let device_key_record = KeyRecord {
            key_id: KeyId::generate(),
            suite: SuiteId::Hcp2026a,
            purpose: KeyPurpose::DeviceSigning,
            public_key: hex::encode(device_key.verifying_key().as_bytes()),
            issuer: None, // G0 spike: root-signed enrollment is out of scope here
            subject,
            device: Some(device),
            valid_from_unix: 0,
            valid_until_unix: None,
            version: 1,
            predecessor: None,
            status: RevocationStatus::Active,
        };
        SourceVault {
            subject,
            device,
            device_key,
            device_key_record,
            authority: AuthorityState {
                subject,
                device,
                epoch: 1,
                policy_revision: 1,
                status: AuthorityStatus::Active,
            },
            root: RootKey::generate(),
        }
    }
}

fn header_aad(h: &ClearHeader) -> Result<Vec<u8>> {
    Ok(digest_bytes(
        Domain::ARCHIVE_MANIFEST_V1,
        &canonical::to_canonical_bytes(h)?,
    )
    .0
    .to_vec())
}

/// Write an encrypted archive: `header.json`, `keyslots.json`,
/// `manifest.json` (sealed + signed) and ciphertext blobs in `store`.
pub fn export(
    vault: &SourceVault,
    objects: &[ExportObject],
    passphrase: &[u8],
    recovery: &RecoverySecret,
    cost: KdfCost,
    dir: &Path,
    store: &dyn BlobStore,
) -> Result<ArchiveId> {
    fs::create_dir_all(dir)?;
    let archive_id = ArchiveId::generate();
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    let header = ClearHeader {
        magic: archive::MAGIC.into(),
        format_major: archive::FORMAT_MAJOR,
        format_minor: archive::FORMAT_MINOR,
        suite: SuiteId::Hcp2026a,
        kdf: KdfParams {
            algorithm: "argon2id-v19".into(),
            memory_kib: cost.memory_kib,
            iterations: cost.iterations,
            parallelism: cost.parallelism,
            salt_hex: hex::encode(salt),
        },
    };
    let haad = header_aad(&header)?;

    // Key slots: same root key, two independent KEKs.
    let pkek = argon2_kek(passphrase, &salt, cost)?;
    let rkek = hkdf32(&recovery.0, label::RECOVERY_KEK);
    let slots = KeySlots {
        passphrase: seal_hex(&pkek, &haad, &vault.root.0),
        recovery: seal_hex(&rkek, &haad, &vault.root.0),
    };

    // Objects.
    let mut inventory = Vec::with_capacity(objects.len());
    for o in objects {
        let aad = canonical::to_canonical_bytes(&ObjectAad {
            object_id: &o.id,
            archive_id,
            schema: &o.schema,
            suite: SuiteId::Hcp2026a,
            kind: o.kind,
        })?;
        let blob = encrypt_object(&vault.root, &aad, &o.plaintext);
        let key = BlobKey::new(o.id.clone())?;
        inventory.push(InventoryEntry {
            object_id: o.id.clone(),
            kind: o.kind,
            schema: o.schema.clone(),
            ciphertext_len: blob.len() as u64,
            ciphertext_digest: digest_bytes(Domain("HCP-BLOB/v1"), &blob),
        });
        store.put(&key, &Ciphertext(blob))?;
    }

    let manifest = Manifest {
        archive_id,
        subject: vault.subject,
        schema_set: hcp_protocol::SCHEMA_SET.into(),
        created_unix: 0,
        creation_context: "g0-spike-synthetic".into(),
        inventory,
        key_lineage: vec![vault.device_key_record.clone()],
        feature_flags: vec![],
        required_reader_capabilities: vec!["records".into()],
    };
    let mdigest = manifest.digest()?;
    let sig = vault.device_key.sign(&mdigest.0);
    let mkey = vault.root.derive(label::MANIFEST);
    let signed = SignedManifest {
        sealed: seal_hex(&mkey, &haad, &canonical::to_canonical_bytes(&manifest)?),
        signer_public_key_hex: hex::encode(vault.device_key.verifying_key().as_bytes()),
        signature_hex: hex::encode(sig.to_bytes()),
    };

    fs::write(dir.join("header.json"), serde_json::to_vec_pretty(&header)?)?;
    fs::write(
        dir.join("keyslots.json"),
        serde_json::to_vec_pretty(&slots)?,
    )?;
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_vec_pretty(&signed)?,
    )?;
    Ok(archive_id)
}

/// How to unlock an archive.
pub enum Unlock<'a> {
    Passphrase(&'a [u8]),
    Recovery(&'a RecoverySecret),
}

/// Result of a restore: decrypted objects plus quarantined authority.
pub struct Restored {
    pub manifest: Manifest,
    pub manifest_digest: Digest,
    pub objects: Vec<(InventoryEntry, Zeroizing<Vec<u8>>)>,
    pub authority: AuthorityState,
}

/// Restore an archive into a *new* device in quarantine. Verifies header
/// compatibility, unlocks the root key, decrypts and signature-checks the
/// manifest, checks every blob digest, then decrypts objects with AAD binding.
pub fn restore(
    dir: &Path,
    store: &dyn BlobStore,
    unlock: Unlock<'_>,
    prev_epoch: u64,
) -> Result<Restored> {
    let header: ClearHeader = serde_json::from_slice(&fs::read(dir.join("header.json"))?)?;
    let reader = archive::ReaderCapabilities {
        format_major: archive::FORMAT_MAJOR,
        max_format_minor: archive::FORMAT_MINOR,
        suites: vec![SuiteId::Hcp2026a],
        capabilities: ["records".to_string()].into(),
        feature_flags: Default::default(),
    };
    if let archive::Compatibility::Incompatible { reason } =
        archive::inspect(&header, None, &reader)
    {
        return Err(SpikeError::Incompatible(reason));
    }
    let haad = header_aad(&header)?;
    let slots: KeySlots = serde_json::from_slice(&fs::read(dir.join("keyslots.json"))?)?;

    let root_bytes = match unlock {
        Unlock::Passphrase(p) => {
            let mut salt = vec![];
            salt.extend(hex::decode(&header.kdf.salt_hex).map_err(|_| SpikeError::Unlock)?);
            let cost = KdfCost {
                memory_kib: header.kdf.memory_kib,
                iterations: header.kdf.iterations,
                parallelism: header.kdf.parallelism,
            };
            let kek = argon2_kek(p, &salt, cost)?;
            open_hex(&kek, &haad, &slots.passphrase)
        }
        Unlock::Recovery(r) => open_hex(&hkdf32(&r.0, label::RECOVERY_KEK), &haad, &slots.recovery),
    }
    .ok_or(SpikeError::Unlock)?;
    let root = RootKey(
        root_bytes
            .as_slice()
            .try_into()
            .map_err(|_| SpikeError::Unlock)?,
    );

    let signed: SignedManifest = serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)?;
    let mkey = root.derive(label::MANIFEST);
    let mbytes = open_hex(&mkey, &haad, &signed.sealed)
        .ok_or_else(|| SpikeError::Auth("manifest".into()))?;
    let manifest: Manifest = serde_json::from_slice(&mbytes)?;
    let mdigest = manifest.digest()?;

    // Signature must verify AND the signer must be an active device key in
    // the archive's own lineage.
    let signer_hex = &signed.signer_public_key_hex;
    let in_lineage = manifest.key_lineage.iter().any(|k| {
        &k.public_key == signer_hex
            && k.purpose == KeyPurpose::DeviceSigning
            && k.status == RevocationStatus::Active
    });
    let pk_bytes: [u8; 32] = hex::decode(signer_hex)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or(SpikeError::Signature)?;
    let sig_bytes: [u8; 64] = hex::decode(&signed.signature_hex)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or(SpikeError::Signature)?;
    let vk = VerifyingKey::from_bytes(&pk_bytes).map_err(|_| SpikeError::Signature)?;
    if !in_lineage
        || vk
            .verify(&mdigest.0, &Signature::from_bytes(&sig_bytes))
            .is_err()
    {
        return Err(SpikeError::Signature);
    }

    let mut objects = Vec::with_capacity(manifest.inventory.len());
    for entry in &manifest.inventory {
        let blob = store.get(&BlobKey::new(entry.object_id.clone())?)?.0;
        if blob.len() as u64 != entry.ciphertext_len
            || digest_bytes(Domain("HCP-BLOB/v1"), &blob) != entry.ciphertext_digest
        {
            return Err(SpikeError::Integrity(entry.object_id.clone()));
        }
        let aad = canonical::to_canonical_bytes(&ObjectAad {
            object_id: &entry.object_id,
            archive_id: manifest.archive_id,
            schema: &entry.schema,
            suite: header.suite,
            kind: entry.kind,
        })?;
        let pt = decrypt_object(&root, &aad, &blob, &entry.object_id)?;
        objects.push((entry.clone(), pt));
    }

    let prev = AuthorityState {
        subject: manifest.subject,
        device: DeviceId::from_bytes([0; 16]), // placeholder for "some other device"
        epoch: prev_epoch,
        policy_revision: 0,
        status: AuthorityStatus::Active,
    };
    let authority = AuthorityState::after_restore(&prev, DeviceId::generate());
    Ok(Restored {
        manifest,
        manifest_digest: mdigest,
        objects,
        authority,
    })
}
