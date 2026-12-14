//! G0 benchmark: run with `cargo run --release -p g0-crypto-restore`.
//! Prints timings for the reference Argon2id cost and a synthetic export /
//! restore. Record results with hardware details in docs/g0/.

use g0_crypto_restore::*;
use hcp_deploy::local::FsBlobStore;
use hcp_protocol::archive::ObjectKind;
use std::time::Instant;

fn main() -> Result<()> {
    let objects_n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1000);
    let object_size: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(16 * 1024);
    let cost = KdfCost::reference();
    let tmp = std::env::temp_dir().join(format!("hcp-g0-{}", std::process::id()));
    let store = FsBlobStore::open(tmp.join("blobs"))?;
    let vault = SourceVault::enroll();
    let recovery = RecoverySecret::generate();
    let objects: Vec<_> = (0..objects_n)
        .map(|i| ExportObject {
            id: format!("rec-{i:06}"),
            kind: ObjectKind::RecordContent,
            schema: "hcp.record-content/1".into(),
            plaintext: vec![(i % 251) as u8; object_size],
        })
        .collect();
    let total_mib = (objects_n * object_size) as f64 / (1024.0 * 1024.0);

    println!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "argon2id cost: m={} KiB t={} p={}",
        cost.memory_kib, cost.iterations, cost.parallelism
    );
    let t = Instant::now();
    export(
        &vault,
        &objects,
        b"synthetic passphrase",
        &recovery,
        cost,
        &tmp,
        &store,
    )?;
    println!(
        "export  {objects_n} objects / {total_mib:.1} MiB: {:?}",
        t.elapsed()
    );
    let t = Instant::now();
    let r = restore(&tmp, &store, Unlock::Passphrase(b"synthetic passphrase"), 1)?;
    println!(
        "restore (passphrase): {:?}  authority={:?}",
        t.elapsed(),
        r.authority.status
    );
    let t = Instant::now();
    restore(&tmp, &store, Unlock::Recovery(&recovery), 1)?;
    println!("restore (recovery secret): {:?}", t.elapsed());
    std::fs::remove_dir_all(&tmp)?;
    Ok(())
}
