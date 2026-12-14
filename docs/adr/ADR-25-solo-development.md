# ADR-25: Solo development without independent review through G2

- **Status:** Accepted by the project owner for G0–G2, 2026-12-14 ("solo, no need review").
- **Spec context:** §10 (CR-23), §15 (CR-22), ADR-17, T28, T29.

## Decision
The owner develops alone, with AI assistance, through G0, G1 and G2. No independent reviewer is required for those gates. As the spec requires for this mode, all G0–G2 evidence is labeled **non-independent review**.

## Conflict with the spec (not silently overridden)
The v3.2 baseline also says:
- public beta (G3) requires independent security review (§13, §18), and
- a founder-unavailable drill (T28) must run before G3.

This ADR does **not** remove those G3 requirements. If the owner later wants to skip independent review for G3 too, that is a change to normative text. It needs its own ADR and spec edit, and the residual risk must be disclosed to pilot users.

## Guard rails that still apply
- AI agents may propose code but cannot merge, sign releases or approve their own candidates (§16, I15).
- Synthetic data only. No live credentials in CI.

## Rollback
Adding a reviewer at any time is compatible with this decision.
