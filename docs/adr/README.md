# Architecture decision records

ADR-01 to ADR-20 are defined in `HumanOS_Design_v3.2.md` §19 and remain normative. ADR-21 onward are recorded here, starting with the owner decisions of 2026-12-14 for G0/G1. Each ADR lists alternatives, consequences, evidence, rollback and owner role (§16). None of them changes a stable spec ID. Where one departs from the spec, the ADR says so explicitly.

| ADR | Decision | Status |
|---|---|---|
| [ADR-21](ADR-21-license.md) | Dual license MIT OR Apache-2.0 | Accepted (owner) |
| [ADR-22](ADR-22-deployment-variants.md) | Three swappable deployment variants: local now, cloud and blockchain later | Accepted (owner) |
| [ADR-23](ADR-23-windows-first.md) | Windows is the first supported OS | Accepted (owner), pending G0 isolation evidence |
| [ADR-24](ADR-24-model-adapters.md) | Local open model via llama.cpp/Ollama; Claude as opt-in cloud model | Accepted (owner) |
| [ADR-25](ADR-25-solo-development.md) | Solo development without independent review through G2 | Accepted (owner); conflicts with the spec's G3 gate, see ADR |
