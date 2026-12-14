//! # hcp-protocol
//!
//! Backlog item **B01** from `HumanOS_Design_v3.2.md` §18: protocol schemas and
//! invariants for the MVP subsets of HCP-01 Archive, HCP-02 Identity,
//! HCP-03 Memory and HCP-04 Authority (§11), plus the action envelope and
//! canonical digest from §07 and the broker job state machine from §08.
//!
//! Everything here is a *proposed* G0/G1 schema, not a finalized wire format.
//! Types are designed so that several spec invariants hold by construction:
//!
//! * **I05 Restore does not restore execution** — [`archive::ObjectKind`] has no
//!   variant for credentials, permits, sessions or executable jobs, so an
//!   archive cannot carry them.
//! * **I06 Uncertain side effects are not blindly retried** — the
//!   [`job::JobState`] transition table has no edge from `Unknown` back to
//!   `Dispatching`.
//! * **D3 never enters model context (§06)** — [`classification::Classification`]
//!   denies D3 for every model destination.
//!
//! Only synthetic fixtures may be used with this crate (AGENTS.md).

pub mod archive;
pub mod canonical;
pub mod classification;
pub mod envelope;
pub mod identity;
pub mod ids;
pub mod job;
pub mod memory;
pub mod policy;

/// Version of this schema set. Bumped on any incompatible change.
pub const SCHEMA_SET: &str = "hcp-g1-draft-0";
