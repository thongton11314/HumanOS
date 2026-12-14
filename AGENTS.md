# HumanOS architecture instructions

## Read before planning or changing the project

- Read `docs/design-baseline.md` (normative engineering Sections 01–19) and `HumanOS_Design_v3.2.md` (complete generated reading edition, including the architecture atlas).
- Use `specification/architecture-index.json` to locate requirements and diagrams; inspect `specification/traceability.json` for typed links. Consult exact prose before treating a relationship as mandatory.
- Use `specification/graphs.json` for diagram topology and `docs/architecture/V01.mmd` through `V18.mmd` for individual Mermaid definitions. PNG/SVG files are visual projections. `state-machines.json` describes selected flows; it is not an executable policy engine.

## Change discipline

1. Identify affected stable IDs, sections, applicable release gates, residual risks and acceptance tests. Preserve existing IDs; never silently repurpose them.
2. If changing engineering decisions, obtain human review and record an ADR and evidence. Only G0 and synthetic G1 prototyping are presently approved. No future capability is an implicit MVP dependency.
3. Edit the normative baseline and, when affected, `specification/graphs.json`. Do not hand-edit generated catalogs, Mermaid files or the generated reading edition. Treat prose/graph disagreement as a blocker for that change.
4. Run `python tools/build_spec.py`; if graph topology or labels changed, run `python tools/render_graphs.py` (Graphviz `dot` required). Run `python tools/build_spec.py --check`. Review visual and semantic differences, then run the applicable implementation tests in the actual implementation repository.
5. Report exact evidence, commands, known limitations and unresolved risks. A documentation check does not pass implementation, security, model, science or release tests. Do not manufacture evidence or authorize release from diagrams.

Do not put credentials, private memory, or personal data into these public design artifacts. Human authority, explicit consent, independent safety and reviewed release gates remain controlling; an AI agent cannot grant itself permissions or promotion.
