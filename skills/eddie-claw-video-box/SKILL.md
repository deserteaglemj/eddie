---
name: eddie-claw-video-box
description: Plan an editable multitrack sequence from existing media without a hosted editor.
---

# Layered timeline

## When to Activate

Plan an editable multitrack sequence from existing media without a hosted editor.

Collect local clip IDs, durations, frame rates, audio tracks, graphics, target canvas and approved sequence. Choose one project frame rate. Define each interval by the first included and first excluded frame.

## Local workflow

Create lanes for picture, cutaways, titles, captions, dialogue, music and effects. Place dialogue first, align picture to source sync and cover trims with motivated cutaways. Give every overlay a start, end, position and layer order.

Record a row per event with lane, source in/out, timeline in/out, transform, gain and transition. Check bounds, unintended gaps, hidden text and audio overlaps. Rebuild in a local editor or pass approved simple cuts to [FFmpeg](../eddie-ffmpeg-timeline/SKILL.md).

Return the edit sheet and missing assets. Example at 30 fps — picture A frames 30–120 occupies 0–90, with title B on 15–60 and continuous dialogue on 0–90. Preview joins and [review](../eddie-rendered-video-qc/SKILL.md) any authorized export.

## Anti-Patterns

A cut list alone cannot reproduce layered effects. Preserve source media, get approval before export and distinguish an edit sheet from a saved project.

Original [Eddie worksheet](../../docs/sources.md).
