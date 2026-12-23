---
name: eddie-claw-captions
description: Create timed subtitles from actual dialogue for sound-off viewing.
---

# Speech captions

## When to Activate

Create timed subtitles from actual dialogue for sound-off viewing.

Use the final cut, verified spellings, language and any timed transcript. Listen to the recording. Mark unclear words and speaker changes for review. Use [editorial cues](../eddie-ootto-on-screen-text-writer/SKILL.md) for additional messaging.

## Local workflow

Write a numbered SRT cue per phrase, with start and end in hours:minutes:seconds,milliseconds. Match speech onset and release, keep related words together and break at natural pauses. Keep cues within the cut and avoid accidental overlap.

Example cue for the corresponding spoken line only:

```text
1
00:00:00,200 --> 00:00:01,800
Which one wins?
```

Return SRT text and style notes. Preview with a contrasting backing inside the mobile safe area. For approved burn-in use the editor’s subtitle track and export a new copy. [Check the render](../eddie-rendered-video-qc/SKILL.md) with sound for timing and muted for readability, clipping and UI overlap.

## Optional MCP

With permission, look up the `captions` workflow on a connected Creative Claw server. Verify rights, settings and cost. Get explicit approval before uploads, paid work, saves or exports. Report only verified results.

## Anti-Patterns

Do not paraphrase speech, guess names, caption over an existing track or certify timing from an untimed script.

Modified by Eddie from [Creative Claw](../../docs/sources.md) under Apache 2.0.
