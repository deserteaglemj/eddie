[Eddie](../README.md) / Routing audit · December 23, 2026

# How Eddie chooses

The reviewed benchmark log contained 15 reviews, 11 routing categories and no posted outcomes at audit time. Reviews were joined to keys and experiments by experiment ID. A duplicate hybrid brief with one review and one key contributes one vote. No unvoted examples count.

The [snapshot](../preferences.json) stores the decision, margin and alternatives without private media, comments or anonymous labels. Eddie reads it at lookup. Each vote counts once within its task. Margin is descriptive. A tied count falls back to task fit. The split below is a routing judgment based on evaluated pairs. The same model and shared context informed the ten comparisons. These are preferences, not independent performance estimates.

| Deliverable | Preferred source | Evidence | Limits |
| --- | --- | --- | --- |
| Five opening options | Creative Claw ad copy | LAB-001, LAB-29ce3b67, LAB-R03 | Same product brief, including one hybrid opponent. Sales emphasis comes from the first review. |
| One guessing-game opening | Ootto viral hook writer | TEN-02 | Slight preference. LAB-001 also rated Ootto higher on attention. |
| Cover concept and headline | Ootto cover brief | LAB-PLAY-01, TEN-01 | Use Creative Claw for the finished image. |
| Readable dialogue on mute | Creative Claw captions | LAB-PLAY-02, TEN-03 | Use Ootto for new editorial cues. |
| Carousel design | Creative Claw static ads | TEN-04 | Use Ootto for outlines. No paid distribution implied. |
| Tap-through Story | Ootto story sequencer | TEN-05 | Keep a hook and introductory scene. |
| TikTok post copy | Creative Claw post copy | TEN-06 | Ootto can additionally supply tags. |
| Pinned engagement prompt | Ootto CTA writer | TEN-07 | Keep comment mining and replies separate. |
| Storyboard | Creative Claw plan video | TEN-08 | Pair an Ootto guessing hook with the Claw close when appropriate. The combined version remains untested. |
| Creator shoot script | Creative Claw UGC ad | TEN-09 | Draft only. Leave reactions unscripted. |
| Next experiment | Creative Claw test planner | TEN-10 | Read organic results with Ootto first. This comparison tested a decision about the next post. |

For other overlaps, choose by deliverable and available inputs. Match editorial calendars to Ootto, production calendars to Claw, existing footage to Claw editing and supplied historical performance to Ootto. No vote supports a universal system ranking. Labels in the CLI show whether a preference, task fit or override was used. The matcher uses English phrases and can miss paraphrases. Split complex requests into stages and check the selected skill before proceeding.

## Dependency audit

[Per-skill manifest](../dependencies.json) · [Source boundaries](sources.md) · [Checks](../src/check.rs)

- All 92 local guides and their bundled files match the original checksums. All 55 Ootto entries resolve, including 171 related-skill links. These are optional handoffs, not a chain to execute. The upstream competitor teardown splits the agent-reach link across lines. Use [this target](../vendor/ootto/skills/agent-reach/SKILL.md).
- All 46 connected Creative Claw entries and their actual companion documents were readable. The feedback guide's example workflow-basics filename is illustrative. All 92 distinct referenced tool names were available. The 38 named workflows including conditional singing voice and 204 unique guide paths were checked through read-only retrieval. Tool discovery proves availability of instructions, not authorization or successful rendering.
- Eight connected skills use worksheets. For ad copy, client production, content calendar, content review and post copy, the service returns a directory instead of a named workflow. Use the plugin worksheet directly. For Meta analysis, weekly optimization and test planning, an additional named workflow exists. Video Box needs its hosted editor. The connected and public guides can differ.
- External CLIs such as FFmpeg, FFprobe, Node, Agent Reach, yt-dlp or a local Remotion package are host-dependent and not bundled. Supply sources, screenshots, transcripts or exports for manual analysis. The full content factory additionally needs the selected vault, retrieval provider, renderer, Instagram connection, schedule and action approvals. No external account, schedule, auto-response monitor, paid model, production render or publication is activated or tested by Eddie.
- The upstream hook helper can select a long post ID when it cannot find opening text. The Rust [hooks adapter](../src/hooks.rs) requires explicit columns, rejects suspect text and missing metrics, and prints JSON without writing a sidecar file. Inspect source lines, reporting windows and metric direction. It sorts numeric values high to low.

## Reproduce and maintain

```sh
cargo run -q -- check
cargo run -q -- route "write five opening titles" --deps
cargo run -q -- route "write a game hook then storyboard the cut"
cargo run -q -- route "write a TikTok caption" --local
cargo run -q -- hooks /path/to/export.csv --text "Opening line" --metric "Views"
```

The tests are deterministic regression cases written with knowledge of the reviews. They check routing, files and evidence without running historical prompts through production tools. For new reviews, join the evaluation log by ID, verify the actual deliverable, exclude unvoted or ambiguous rows, and update `preferences.json` and the expected fixtures together. No automatic tracker sync runs. Recheck connected dependencies whenever versions change.
