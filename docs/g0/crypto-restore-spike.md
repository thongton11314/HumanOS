# G0 spike: crypto hierarchy and quarantined restore

- **Code:** `experiments/g0-crypto-restore`
- **Review:** non-independent (ADR-25). Synthetic data only.
- **Status:** first run done on a Linux CI container. A Windows run on reference hardware is still to do.

## What it exercises
The suite proposed in §05: a random 256-bit root key, an Argon2id passphrase KEK, an independent recovery secret whose KEK comes from HKDF, HKDF-SHA-256 sub-keys with versioned labels, per-object DEKs, XChaCha20-Poly1305 for objects and key wraps, AAD binding (object ID, archive ID, schema, suite, kind), an Ed25519 device signature over the canonical manifest digest, and restore into a new device with `QUARANTINED` authority.

Archive layout: `header.json` (clear, minimal, authenticated as AAD), `keyslots.json` (passphrase and recovery wraps of the root key), `manifest.json` (sealed and signed) and ciphertext blobs in a `BlobStore` (ADR-22).

## Acceptance tests (all pass)
| Test | Spec mapping |
|---|---|
| Restore with passphrase gives a new device, epoch+1, QUARANTINED, cannot execute | T10, T11, I05 |
| Restore with recovery secret after a text round trip (recovery kit) | M01, T10 |
| Wrong passphrase or recovery secret denied | T01 |
| Flipped ciphertext bit detected (inventory digest) | T10 integrity |
| Swapped blobs refused | AAD binding, §05 |
| Header downgrade (lower KDF iterations) breaks unlock | §05, §11 |
| Forged manifest signature rejected | T12 |
| Unsupported major format refused before unlock | §11 |
| No plaintext or subject ID anywhere in archive files | §11 manifest privacy |

## First timings (not reference hardware)
Linux x86_64 container, 4 vCPU, 15 GiB RAM. Argon2id m=256 MiB, t=3, p=4. Release build.

| Workload | Export | Restore (passphrase) | Restore (recovery) |
|---|---|---|---|
| 1,000 objects, 15.6 MiB | 0.74 s | 0.56 s | 0.04 s |
| 4,096 objects, 1 GiB | 4.1 s | 2.8 s | 2.3 s |

The §09 proposed target is RTO under 30 minutes for 1 GiB on reference hardware. On this machine, decrypt and verify take a few seconds, so the target looks very achievable for the crypto part. Download, indexing and reconnect are not measured here.

## Findings and follow-ups
1. **Argon2id cost** (256 MiB, t=3, p=4) takes about 0.5 s here. Calibrate on Windows reference hardware with a target of 0.5–1 s, and record the parameters in the header (already done).
2. **Header as AAD** works well. Any header edit (including KDF downgrade) fails closed.
3. **The recovery secret** uses HKDF rather than Argon2id because it is 256-bit random. Keep it that way.
4. **Not covered yet:** root-key-signed device enrollment (key lineage `issuer`), deletion markers and rollback warning (T11), SQLCipher, and plaintext temp/WAL/crash-dump checks on Windows (T01).
5. **Zeroization:** keys use `zeroize`. OS swap and crash dumps are not controlled. That is part of the Windows platform spike.
