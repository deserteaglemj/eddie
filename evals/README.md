# Routing regressions

[Eddie](../README.md) · [Policy](../src/policy.rs) · [Decision history](../docs/audit.md)

Run `cargo run -q -- check` from the checkout. The Rust grader runs [routing.json](routing.json) through the same planner as the CLI. Every case must pass. This measures deterministic lookup behavior on known examples. It cannot estimate video quality or lift.

## Add a case

Start with one plain request, then add the closest request that needs a different deliverable. Use synthetic inputs and stable catalog **source** keys. A multi-step request must return exactly the listed sources in order. Use an empty array for a request that should find nothing.

```json
{"query":"write a post caption and tags","expected":["caption-and-hashtags"]}
```

Optional fields are `system`, `area` and `local` for CLI filters, `reason` for the first match and `evidence` for the exact ordered comparison IDs across the matches. A selected path must always equal the native catalog target.

## Add a reviewed comparison

1. Check the actual deliverable, use a unique case ID of ASCII letters, digits and hyphens, and record one decision in [preferences.json](../preferences.json). Keep the original media, identities, labels and performance data private.
2. Use an existing policy task and its source pair. Describe the scope, name the winner and the other source, and record a margin of `slightly` or `significantly`. Separate hybrid opponents with ` + `. A new task needs a policy rule with the default source first and a neighboring counterexample.
3. Add the case ID to the matching evidence array in vote order. Each vote counts once regardless of margin. A tied lead uses the first source by task fit and retains the comparison IDs. If the winning source changes, review every affected expectation and update the decision history.
4. Run `cargo test` and `cargo run -q -- check`. A missing comparison, unexpected extra route or wrong filter result blocks the change.
