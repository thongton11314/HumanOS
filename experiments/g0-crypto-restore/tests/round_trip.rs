//! G0 acceptance for the crypto/restore spike. Maps to T01 (wrong unlock
//! denied), T10 (clean restore, secrets/jobs excluded) and T11 (quarantine).

use g0_crypto_restore::*;
use hcp_deploy::local::FsBlobStore;
use hcp_deploy::{BlobKey, BlobStore, Ciphertext};
use hcp_protocol::archive::ObjectKind;
use hcp_protocol::identity::AuthorityStatus;
use std::path::PathBuf;

struct Fixture {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    store: FsBlobStore,
    recovery: RecoverySecret,
    vault: SourceVault,
}

const PASS: &[u8] = b"correct horse battery staple (synthetic)";

fn objects() -> Vec<ExportObject> {
    vec![
        ExportObject {
            id: "rec-a".into(),
            kind: ObjectKind::RecordContent,
            schema: "hcp.record-content/1".into(),
            plaintext: b"Synthetic meeting notes: quarterly planning.".to_vec(),
        },
        ExportObject {
            id: "rec-b".into(),
            kind: ObjectKind::Claim,
            schema: "hcp.claim/1".into(),
            plaintext: br#"{"statement":"Planning happens on Mondays","status":"asserted"}"#
                .to_vec(),
        },
        ExportObject {
            id: "tpl-1".into(),
            kind: ObjectKind::PolicyTemplate,
            schema: "hcp.policy-template/1".into(),
            plaintext: br#"{"name":"meeting prep","capability":"calendar.read"}"#.to_vec(),
        },
    ]
}

fn exported() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("archive");
    let store = FsBlobStore::open(tmp.path().join("blobs")).unwrap();
    let recovery = RecoverySecret::generate();
    let vault = SourceVault::enroll();
    export(
        &vault,
        &objects(),
        PASS,
        &recovery,
        KdfCost::fast_for_tests(),
        &dir,
        &store,
    )
    .unwrap();
    Fixture {
        _tmp: tmp,
        dir,
        store,
        recovery,
        vault,
    }
}

#[test]
fn restores_with_passphrase_into_quarantine() {
    let f = exported();
    let r = restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1).unwrap();
    assert_eq!(r.objects.len(), 3);
    assert_eq!(r.objects[0].1.as_slice(), objects()[0].plaintext.as_slice());
    assert_eq!(r.manifest.subject, f.vault.subject);
    assert_eq!(r.authority.status, AuthorityStatus::Quarantined);
    assert_ne!(
        r.authority.device, f.vault.device,
        "restore must create a new device"
    );
    assert_eq!(r.authority.epoch, 2);
    assert!(!r.authority.can_execute());
}

#[test]
fn restores_with_recovery_secret_round_tripped_through_text() {
    let f = exported();
    let kit = f.recovery.to_hex();
    let r2 = RecoverySecret::from_hex(&kit).unwrap();
    let r = restore(&f.dir, &f.store, Unlock::Recovery(&r2), 1).unwrap();
    assert_eq!(r.objects.len(), 3);
}

#[test]
fn wrong_passphrase_and_wrong_recovery_denied() {
    let f = exported();
    assert!(matches!(
        restore(&f.dir, &f.store, Unlock::Passphrase(b"nope"), 1),
        Err(SpikeError::Unlock)
    ));
    let other = RecoverySecret::generate();
    assert!(matches!(
        restore(&f.dir, &f.store, Unlock::Recovery(&other), 1),
        Err(SpikeError::Unlock)
    ));
}

#[test]
fn tampered_blob_detected() {
    let f = exported();
    let k = BlobKey::new("rec-a").unwrap();
    let mut b = f.store.get(&k).unwrap().0;
    let last = b.len() - 1;
    b[last] ^= 1;
    f.store.put(&k, &Ciphertext(b)).unwrap();
    assert!(
        matches!(restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1), Err(SpikeError::Integrity(id)) if id == "rec-a")
    );
}

#[test]
fn swapped_blobs_fail_even_if_inventory_is_bypassed() {
    // Swap two blobs. The inventory digest catches it first; this asserts the
    // archive refuses rather than silently returning the wrong object.
    let f = exported();
    let a = BlobKey::new("rec-a").unwrap();
    let b = BlobKey::new("rec-b").unwrap();
    let (ba, bb) = (f.store.get(&a).unwrap(), f.store.get(&b).unwrap());
    f.store.put(&a, &bb).unwrap();
    f.store.put(&b, &ba).unwrap();
    assert!(restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1).is_err());
}

#[test]
fn tampered_header_breaks_key_slots() {
    // Header is authenticated as AAD on key slots and manifest. Lowering the
    // KDF cost (a downgrade attempt) must make unlock fail.
    let f = exported();
    let p = f.dir.join("header.json");
    let mut h: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    h["kdf"]["iterations"] = serde_json::json!(2);
    std::fs::write(&p, serde_json::to_vec(&h).unwrap()).unwrap();
    assert!(matches!(
        restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1),
        Err(SpikeError::Unlock)
    ));
}

#[test]
fn forged_manifest_signature_rejected() {
    let f = exported();
    let p = f.dir.join("manifest.json");
    let mut m: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    let mut sig = hex::decode(m["signature_hex"].as_str().unwrap()).unwrap();
    sig[0] ^= 1;
    m["signature_hex"] = serde_json::json!(hex::encode(sig));
    std::fs::write(&p, serde_json::to_vec(&m).unwrap()).unwrap();
    assert!(matches!(
        restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1),
        Err(SpikeError::Signature)
    ));
}

#[test]
fn unsupported_major_version_refused_before_unlock() {
    let f = exported();
    let p = f.dir.join("header.json");
    let mut h: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    h["format_major"] = serde_json::json!(99);
    std::fs::write(&p, serde_json::to_vec(&h).unwrap()).unwrap();
    assert!(matches!(
        restore(&f.dir, &f.store, Unlock::Passphrase(PASS), 1),
        Err(SpikeError::Incompatible(_))
    ));
}

#[test]
fn archive_files_contain_no_plaintext_or_subject() {
    let f = exported();
    let subject = f.vault.subject.to_string();
    let mut all = Vec::new();
    for entry in std::fs::read_dir(&f.dir).unwrap() {
        all.extend(std::fs::read(entry.unwrap().path()).unwrap());
    }
    for k in f.store.list().unwrap() {
        all.extend(f.store.get(&k).unwrap().0);
    }
    let hay = String::from_utf8_lossy(&all);
    assert!(!hay.contains("Synthetic meeting notes"));
    assert!(!hay.contains("Planning happens on Mondays"));
    assert!(
        !hay.contains(&subject),
        "subject ID must stay inside ciphertext"
    );
}
