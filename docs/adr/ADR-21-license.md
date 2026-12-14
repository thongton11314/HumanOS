# ADR-21: Dual license MIT OR Apache-2.0

- **Status:** Accepted by the project owner, 2026-12-14 ("whatever license").
- **Owner role:** Project steward.
- **Spec context:** §15 asks for a permissive license chosen after legal review. Until now no license was chosen.

## Decision
License all code and the specification text under `MIT OR Apache-2.0`, which is the Rust ecosystem convention. Files: `LICENSE-MIT`, `LICENSE-APACHE`. Every crate's `Cargo.toml` uses `license.workspace = true`.

## Alternatives
- MIT only: simplest, but has no explicit patent grant.
- Apache-2.0 only: has a patent grant, but is incompatible with GPLv2 projects.
- A copyleft license (MPL/GPL): would conflict with §15's aim that independent implementations need no publisher permission.

## Consequences
- Permissive terms satisfy §11 ("publish specification under permissive terms") and §15.
- No formal legal review has happened. Revisit this before G3 public beta.

## Rollback
Relicensing later requires every contributor's consent. While the project has a single maintainer, that is cheap.
