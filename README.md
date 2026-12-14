# HumanOS

**Sovereign Human Continuity — Machine-Readable Architecture v3.2**

An evolving open-protocol and personal intelligence project for preserving human agency, portable identity, memory and authorized continuity across technological generations. HumanOS is not a promise of consciousness transfer or immortality.

**Status:** Design baseline plus early G0/G1 code (synthetic data only). No production implementation is claimed. Review is non-independent (ADR-25).

## Start here

- [Complete design specification](HumanOS_Design_v3.2.md) — 20 chapters, 18 Mermaid diagrams.
- [Normative baseline](docs/design-baseline.md) — Sections 01–19; authoritative engineering requirements.
- [AI agent instructions](AGENTS.md) — discovery, governance and change discipline.
- [Architecture index](specification/architecture-index.json) and [traceability](specification/traceability.json) — structured identifiers and references.
- [Architecture diagram sources](docs/architecture/) — V01–V18 Mermaid.
- [Requirements](specification/requirements.json), [invariants](specification/invariants.json), [tests](specification/tests.json), [decisions](specification/decisions.json), [release gates](specification/release-gates.json).

## Code (G0/G1, Rust workspace)

| Path | What it is |
|---|---|
| `crates/hcp-protocol` | B01: HCP schemas (archive, identity, memory, authority), RFC 8785 canonical digest, action envelope, job state machine, invariants as tests |
| `crates/hcp-deploy` | Swappable deployment backends (ADR-22): local now; cloud (F01) and ICP (F04) stubs behind features |
| `experiments/g0-crypto-restore` | G0 spike: key hierarchy, encrypted export, quarantined restore ([results](docs/g0/crypto-restore-spike.md)) |
| `docs/adr/` | ADR-21+ decisions (license, deployment variants, Windows first, models, solo review) |

Run `cargo test --workspace --all-features` and `python3 tools/check_snapshot.py`. CI runs both on Windows and Linux.

## Repository import status

This initial commit publishes the Markdown design, extracted Mermaid and structured reference catalogs from v3.2. The separately supplied full architecture ZIP contains additional rendered images, original generation/render scripts and manifest; those are not imported in this initial text-only snapshot. The original document's commands referring to those scripts apply to that full package. Licensed under MIT OR Apache-2.0 (ADR-21). No application or deployment exists yet.

## Development principles

Human authority first. Local-first, cloud-optional and blockchain-assisted. Explicit consent, bounded agent permissions, independent recovery, evidence-gated AI evolution, and safe exit. Never store private personal data or credentials in this public repository.

## Next steps

Complete the package import; then execute G0/G1 as specified in Section 18. Preserve stable IDs and require evidence-backed architectural decisions. Later capabilities require independent gates.
