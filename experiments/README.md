# Experiments (G0 feasibility spikes)

These are isolated spikes from `HumanOS_Design_v3.2.md` §18 G0. Each one records its evidence under `docs/g0/`. Spike code is not production code. It informs the G1 crates.

| Spike | Status | Evidence |
|---|---|---|
| `g0-crypto-restore` — key hierarchy, encrypted export, quarantined restore | First run done (Linux) | [docs/g0/crypto-restore-spike.md](../docs/g0/crypto-restore-spike.md) |
| Windows worker isolation (AppContainer, Job Objects, no network) | Not started; needs a Windows machine (ADR-23) | — |
| Trusted confirmation surface (Tauri + WebView2, no remote scripts) | Not started | — |
| Local inference benchmark (llama.cpp / Ollama in sandbox) | Not started (ADR-24) | — |
| Provider scope and reconciliation (Google Calendar docs, test account) | Not started; docs only, no real data | — |
| Threat model | Not started | — |

Run everything with `cargo test --workspace --all-features`. Run the crypto benchmark with `cargo run --release -p g0-crypto-restore -- <objects> <bytes_per_object>`.
