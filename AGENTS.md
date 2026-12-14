# HumanOS — AI engineering instructions

Read `docs/design-baseline.md` and `HumanOS_Design_v3.2.md` before proposing implementation. Sections 01–19 are normative; the atlas and JSON catalogs are descriptive projections, not runtime authority. Use `specification/architecture-index.json` and `specification/traceability.json` to locate stable IDs and consult exact source prose.

- Scope: G0 feasibility and synthetic G1 prototyping only; do not implicitly expand the MVP.
- Preserve constitutional principles, stable IDs, authorization boundaries, privacy and independent exit. No agent may grant itself privileges, approve its own release or manufacture evidence.
- Identify affected requirements, invariants, tests, risks and gates. Record reviewed ADRs for material changes. Never silently repurpose IDs or override discrepancies.
- Keep the normative source, complete reading edition, Mermaid definitions and JSON catalogs synchronized. This initial text import does not include the original full package generator or render manifest; restore those before treating the full v3.2 consistency workflow as available.
- Run `python3 tools/check_snapshot.py` for basic snapshot checks. This is not a substitute for the full package generator, semantic review, implementation tests or independent security verification.
- Do not publish personal data, credentials, private memories or live test accounts. Use synthetic fixtures.
- Report evidence and unresolved risks; no production release based solely on documentation checks.
