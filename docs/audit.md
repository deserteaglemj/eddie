[Eddie](../README.md) / Routing audit · December 23, 2026

# How Eddie chooses

The reviewed benchmark log contained 15 reviews, 11 routing categories and no posted outcomes at audit time. Reviews were joined to keys and experiments by experiment ID. A duplicate hybrid brief with one review and one key contributes one vote. No unvoted examples count.

The [snapshot](../preferences.json) stores the decision, margin and alternatives without private media, comments or anonymous labels. Eddie reads it at lookup. Each vote counts once within its task. Margin is descriptive. A tied count falls back to task fit. The split below is a routing judgment based on evaluated pairs. The same model and shared context informed the ten comparisons. These are preferences, not independent performance estimates.

| Deliverable | Preferred source | Evidence | Limits |
| --- | --- | --- | --- |
| Five opening titles | Creative Claw ad copy | LAB-001, LAB-29ce3b67, LAB-R03 | Same product brief, including one hybrid opponent. Sales emphasis comes from the first review. |
| One guessing-game hook | Ootto viral hook writer | TEN-02 | Slight preference. LAB-001 also rated Ootto higher on attention. |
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


## Applying these results

These December 2026 reviews compared the original workflows. Eddie maps them to native guides for similar deliverables. None of the rewritten guides has a measured performance advantage. The decision table records the initial comparison, while [current votes](../preferences.json) determine live preferences.

An editorial calendar covers topics and cadence. A production calendar tracks assets, reviews and delivery dates. Use a carousel outline for words, design for layouts and the viral carousel guide for adapting a reference. A rendered-file check needs playback, while a draft review uses the brief. For more examples see the [routing fixtures](../evals/README.md).

## Reproduce

```sh
cargo run -q -- check
cargo run -q -- route "write five opening titles" --deps
cargo run -q -- route "write a TikTok caption" --local
cargo run -q -- hooks ../hooks.csv --text Opening --metric Views
```

Use a private UTF-8 CSV up to 32 MiB with distinct headers. The [Rust adapter](../src/hooks.rs) ranks nonnegative numeric metrics high to low, including grouped thousands and K or M suffixes. Supply a metric where higher is better. Verify the opening text and denominator. Output includes verbatim text on standard output, so keep it out of shared logs.
