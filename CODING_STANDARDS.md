# Coding standards

Mechanical checks (formatting, Clippy, tests, link integrity, license hashes, routing fixtures and generated directory freshness) run in CI and `cargo run -q -- check`. This file covers judgement calls for code review.

## Module seams and CLI contract

- Keep `src/main.rs` a thin CLI adapter: argument parsing and exit codes belong there; catalog invariants, routing policy, rendering and file-safety checks belong inside their domain modules.
- Preserve public CLI flags, JSON output fields, exit codes and `eddie check` summary lines unless a spec explicitly calls for a breaking change.
- Keep `src/route.rs` free of benchmark fixtures and filesystem writes, and keep `src/directory.rs` rendering pure of write-path symlink checks.

## Routing policy and preferences

- Add a rule to `src/policy.rs` only for genuine routing ambiguity, paired with both a positive case and a nearby counterexample in `evals/routing.json`.
- Keep creative taste (**preference** votes) strictly separate from posted performance outcomes per [ADR 0003](docs/adr/0003-preferences.md).

## Public repository hygiene

- Never commit private footage, raw analytics, personal emails, local paths, credentials or customer data into examples, fixtures or tests.
- Keep new tooling in Rust per [ADR 0001](docs/adr/0001-rust.md) and preserve upstream attribution per [ADR 0002](docs/adr/0002-native-guides.md).
