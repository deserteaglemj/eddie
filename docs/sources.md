[Eddie](../README.md) / Sources

# Origins and changes

Eddie ships native guides. Their IDs keep the original family and lookup names so existing briefs can still select them. The [catalog](../catalog.json) maps each ID to its source key and current file.

| Source | What changed | License retained |
| --- | --- | --- |
| [Ootto snapshot 691875a](https://github.com/Ootto-AI/claude-content-skills/tree/691875ac3eafaf84ec0bdb0283728c85d2cb3413) | [55 guides](ootto.md) adapted for supplied inputs, portable headers, local handoffs and explicit permission. The Rust hooks command replaces the original helper. | [Ootto MIT](../vendor/ootto/LICENSE), [Agent Eyes MIT](../vendor/ootto/AGENT-EYES-LICENSE) for agent reach, [Humanizer MIT](../vendor/ootto/skills/humanizer/LICENSE) for humanizer |
| [Creative Claw snapshot d29303e](https://github.com/CreativeClawCo/creative-claw-marketplace/tree/d29303e9918d403a9bdee0b1a9472af3fc5cbff2/plugins/creative-claw) | The 37 [Creative Claw guides](creative-claw.md) marked `optional-mcp` are modified by Eddie. Local steps, validation and handoffs replace mandatory connected workflows. | [Apache License 2.0](../vendor/creative-claw/LICENSE) |

The nine `local` Creative Claw entries are original Eddie worksheets for ad copy, post copy, client production, production calendars, content review, test planning, Meta analysis, weekly optimization and layered video editing. They implement the catalog jobs independently. No private plugin instructions, access rights or hosted services are included.

Eddie's original work is covered by the [root MIT license](../LICENSE). Keep third-party notices with redistributions. The [checksum manifest](../vendor.sha256) covers the four unmodified license texts. Before adopting upstream changes, compare the pinned files, license and notices and document modifications.

[Marketing Skills](https://github.com/coreyhaines31/marketingskills) inspired the task directory. See [compatibility](compatibility.md) for what each guide produces locally.
