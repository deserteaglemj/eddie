# Contributing to Eddie

Use current stable Rust and Cargo. Start in the repository root. No account, media library or paid connector is needed for tests. Keep private data out of issues, examples, fixtures and commits. See [Security](SECURITY.md) for reporting.

## Change a route

1. Check the [workflow](workflow/README.md) for an existing deliverable. Edit the canonical `skills/<id>/SKILL.md` with a matching lowercase hyphenated name and one-line YAML-safe description. Include activation, inputs, actionable local steps, output checks, limits and anti-patterns. Link handoffs with relative Markdown paths. Check [source obligations](docs/sources.md) before adapting work.
2. Keep existing IDs and stage order. Set the job, search terms, stage, group, contiguous zero-based order and mode in [catalog.json](catalog.json). Add the source key and required inputs to [dependencies.json](dependencies.json). Edit [stages.json](stages.json) for stage copy. Every optional connector needs a useful local path.
3. Update [routing policy](src/policy.rs) only for actual ambiguity. Add a positive case and a nearby counterexample to the [evaluation set](evals/README.md). Add a preference only for a reviewed comparison. Keep raw inputs and posted results separate.
4. Regenerate and inspect the README router, workflow pages, compatibility matrix and source indexes. Avoid editing generated sections by hand.

```sh
cargo fmt --check
cargo run -q -- directory
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -q -- check
git diff --check
```

Open a focused pull request describing the user-visible change, failure case, checks run and any unverified host or media behavior. Use synthetic data for reproduction. Include license and modification notices in any reuse.
