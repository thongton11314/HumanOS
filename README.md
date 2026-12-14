# HumanOS v3.2 — AI-readable architecture package

Documentation revision of v3.1, preserving its normative engineering decisions and release boundaries. This package is a design specification, not a deployed implementation.

## Start here

| File | Purpose |
|---|---|
| `HumanOS_Design_v3.2.md` | Complete reading edition, original Sections 01–19 plus 18 Mermaid diagrams in Section 20. |
| `docs/design-baseline.md` | Editable normative prose and tables. |
| `AGENTS.md` | Discovery and change instructions for AI development agents. |
| `specification/architecture-index.json` | Stable IDs, counts, source and diagram paths. |
| `specification/traceability.json` | Typed cross-references and reviewed, non-normative retrieval links. |
| `specification/graphs.json` | Editable graph definitions; common source for Mermaid and visual projections. |
| `specification/state-machines.json` | Selected descriptive state-transition graphs, not runtime code. |
| `specification/*.json` | Generated constitutional, requirements, invariant, acceptance-test, ADR, criticism, gate, HCP, evolution and horizon catalogs. |
| `docs/architecture/` | V01–V18 Mermaid, Graphviz DOT, scalable SVG and PNG. |
| `tools/` | Offline generation and consistency validation. |

The Word reading edition is supplied separately and is a release snapshot, not an authoring source. Update it when publishing a new documentation release.

## Code (G0/G1, Rust workspace)

Early G0/G1 code using synthetic data only. Review is non-independent (ADR-25). Licensed under MIT OR Apache-2.0 (ADR-21).

| Path | What it is |
|---|---|
| `crates/hcp-protocol` | B01: HCP schemas (archive, identity, memory, authority), RFC 8785 canonical digest, action envelope, job state machine, invariants as tests |
| `crates/hcp-deploy` | Swappable deployment backends (ADR-22): local now; cloud (F01) and ICP (F04) stubs behind features |
| `experiments/g0-crypto-restore` | G0 spike: key hierarchy, encrypted export, quarantined restore ([results](docs/g0/crypto-restore-spike.md)) |
| `docs/adr/` | ADR-21+ decisions (license, deployment variants, Windows first, models, solo review) |

Run `cargo test --workspace --all-features`. CI runs fmt, clippy and tests on Windows and Linux.

## Validate or update

From this directory with Python 3.9+:

```sh
python tools/build_spec.py --check
```

After an approved change, regenerate and review:

```sh
python tools/build_spec.py
# If graphs changed, install Graphviz and run:
python tools/render_graphs.py
python tools/build_spec.py --check
```

The check validates expected ID counts, uniqueness, resolvable catalog references, diagram node endpoints, selected forbidden transitions, generated output freshness and render-manifest hashes. It is not a comprehensive semantic verifier, formal security proof, or runtime acceptance suite. Rendered figures use Graphviz; Mermaid source is supplied for GitHub rendering, which has not been independently executed in this environment. Review diagram changes against the baseline and run the actual implementation's acceptance tests before release.

## Authority and status

Normative Sections 01–19 prevail; the atlas and catalogs are retrieval projections. All implementation/research acceptance criteria remain unexecuted by this package. G0 feasibility and synthetic G1 prototyping are the approved scope; later stages require their own evidence and approvals. No wire ABI or token requirement is introduced. No private data or live credentials belong in this package.
