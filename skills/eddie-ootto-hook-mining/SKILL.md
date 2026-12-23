---
name: eddie-ootto-hook-mining
description: Rank historical opening lines from a private CSV and remix their strongest patterns.
---

# Analyze past opening lines

## When to Activate

Use for measured openings. Ask for real opening text, one higher-is-better metric, comparable windows and distribution type. Confirm the text is the opening rather than a post ID or caption unrelated to speech.

## Workflow

1. Prepare a redacted CSV of at most 32 MiB outside the checkout. Inspect the header and choose two distinct, unique columns. Use nonnegative numbers such as 800, 1.2K or 3M. Separate paid and organic cohorts before ranking.
2. From the repository root run `cargo run -q -- hooks hooks.csv --text Opening --metric Views`. Replace `hooks.csv` with the quoted path to the private file and use its exact column names. On a rejected row, inspect the original and correct the export before rerunning.
3. Read the descending JSON array. Check each `hook` and `value` against the source. Group rows by `pattern` and tally `power_words` within the strongest comparable rows. The classifier is a heuristic. Inspect plain statements and small groups manually.
4. Return the evidence table and three to five original alternatives per chosen pattern. Preserve point of view, rhythm, tension and reveal. For “Which shell keeps water out?” try “Which weave stops the leak?” only if that is the actual test.

## Anti-Patterns

Do not copy a line, import another creator’s numbers, infer causality or save analytics in the repository. Stop if the opening or metric cannot be verified.

## Related skills

[viral-hook-writer](../eddie-ootto-viral-hook-writer/SKILL.md) · [ab-hook-tester](../eddie-ootto-ab-hook-tester/SKILL.md) · [reel-scripter](../eddie-ootto-reel-scripter/SKILL.md)

[Adapted from Ootto · Sources and license](../../docs/sources.md)
