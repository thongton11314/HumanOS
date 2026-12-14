# ADR-22: Three swappable deployment variants (local, cloud, blockchain)

- **Status:** Accepted by the project owner, 2026-12-14.
- **Owner request:** "3 different versions, easy to lift and shift, but for now just local first, then blockchain and cloud server later."
- **Spec context:** §12 deployment modes, ADR-08 (optional ICP), ADR-09, I08, I12, F01, F04.

## Decision
Express deployment as two narrow traits in `crates/hcp-deploy`:

- `BlobStore` holds **ciphertext only**. It has a local filesystem implementation now and a cloud object storage implementation later (F01).
- `CheckpointAnchor` records receipt-chain checkpoints (salted roots, no personal data). It has a local append-only log now and an ICP canister later (F04).

A `Profile` selects `Local`, `LocalPlusCloud` or `LocalPlusBlockchain`. Every profile **includes** local storage and a local anchor. Cloud and blockchain only add replicas or external anchors, so they can be swapped in or out without touching the kernel, vault or keys. The cloud and ICP adapters exist behind cargo features `cloud` and `icp`. They refuse every call with `NotYetGated` until their G4 gates pass.

## What "running on blockchain" means here
The kernel, policy evaluation and keys stay on the user's device in every profile (§04). The blockchain variant provides verifiable checkpoints and possibly encrypted replicas. It never stores plaintext personal data on chain, and it never runs the authority on chain. §12 forbids sensitive data on public replicated infrastructure. A public checkpoint also cannot make a disconnected device obey revocation (I08, I09).

## Alternatives
- One backend per build with no local fallback: this would violate I12 (a provider failure must not make owned data unrecoverable).
- Running the vault or kernel in a canister: rejected because of the confidentiality limits of replicated state (§12) and because a network dependency would sit in the authorization path.

## Consequences
- Local reads never wait on a network.
- Replica and anchor failures are reported but never block local operation (tested in `hcp-deploy`).

## Evidence
Unit tests in `crates/hcp-deploy`: atomic blob writes, blob key validation, monotonic checkpoint sequence with prior-root check, idempotent retry, and a replica failure that does not block a local write.

## Rollback
The traits are internal. Changing them affects only `hcp-deploy` and its callers.
