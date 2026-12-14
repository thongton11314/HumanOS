# ADR-24: Model adapters: local open model plus Claude as opt-in cloud

- **Status:** Accepted by the project owner, 2026-12-14.
- **Spec context:** M05, §10 "Update safety and adaptability", ADR-06, T05.

## Decision
- **Local adapter:** a small open-weight model served by llama.cpp or Ollama inside the isolated inference worker. The specific model and runtime are picked during the G0 local-inference benchmark on Windows reference hardware.
- **Cloud adapter (opt-in):** Claude via the Anthropic API. It is disabled by default. Calls need a destination- and purpose-scoped grant. D2/D3 data is never sent (§06).

Both sit behind the same versioned `describe / infer / cancel / usage` contract (planned `crates/runtime-contract`), so either can be replaced without reimporting memory.

## Constraints carried from the spec
- An unisolated loopback server is not approved private inference (§10). Ollama's default local HTTP server must therefore run inside the worker sandbox with no external network, or llama.cpp must be embedded in the worker directly. G0 decides which.
- Hosted model IDs are mutable and must be tagged as such and re-evaluated (§10).
- Routing between local and cloud follows explicit user policy only, with no silent fallback (T05).

## Rollback
Adapters are replaceable by design. Changing the model or runtime is a configuration and adapter change.
