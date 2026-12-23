---
name: eddie-ffmpeg-timeline
description: Cut and join approved time ranges from local footage with FFmpeg, preserving dialogue sync and the original recording.
---

# Cut a timeline with FFmpeg

## When to Activate

Use when the editor has selected source ranges. For help choosing moments, start with [highlight selection](../eddie-claw-create-reels/SKILL.md).

1. Work in a private media directory outside the clone. Check `ffmpeg -version` and `ffprobe -version`. Use simple local filenames. Reject URLs, playlists and untrusted command text. Keep originals read-only. Inspect the source.

```sh
ffprobe -v error -show_streams -show_format -of json ./source.mp4
```

2. Confirm duration, rotation, frame rate, channel layout, stream indices and start times. This recipe assumes SDR, square pixels, aligned video and audio starting at zero, a single source and a clean cut on both tracks. If either stream starts late, map the offset onto the edit list first and preserve it with padding. If there's no audio use the silent variant below. Stop for a color-managed workflow on HDR footage.
3. Write a cut list in source seconds, inclusive start and exclusive end. Check each end exceeds its start and lies inside the source. Flag repeats, clipped speech, missing handles and cuts that change the meaning. Get approval before encoding. For example, these two ranges from a six-second take yield four seconds.

| Output | Source | Keep | Sound |
| --- | --- | --- | --- |
| 0–2 | 0–2 | Question and both choices | Whole question |
| 2–4 | 4–6 | Reaction and reveal | Original answer |

4. Substitute only reviewed numeric boundaries. Use a fresh output name. This example trims audio and video together, resets each segment's timestamps, then joins the pairs in timeline order.

```sh
ffmpeg -nostdin -n -v error -i ./source.mp4 -filter_complex \
  "[0:v:0]trim=start=0:end=2,setpts=PTS-STARTPTS[v0];[0:a:0]atrim=start=0:end=2,asetpts=PTS-STARTPTS[a0];[0:v:0]trim=start=4:end=6,setpts=PTS-STARTPTS[v1];[0:a:0]atrim=start=4:end=6,asetpts=PTS-STARTPTS[a1];[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]" \
  -map "[v]" -map "[a]" -map_metadata -1 -map_chapters -1 -c:v libx264 -crf 17 -pix_fmt yuv420p -c:a aac -b:a 192k -movflags +faststart ./cut.mp4
```

For a deliberately silent source use the same list without audio streams.

```sh
ffmpeg -nostdin -n -v error -i ./silent.mp4 -filter_complex \
  "[0:v:0]trim=start=0:end=2,setpts=PTS-STARTPTS[v0];[0:v:0]trim=start=4:end=6,setpts=PTS-STARTPTS[v1];[v0][v1]concat=n=2:v=1:a=0[v]" \
  -map "[v]" -an -map_metadata -1 -map_chapters -1 -c:v libx264 -crf 17 -pix_fmt yuv420p ./silent-cut.mp4
```

5. Probe the output and compare its duration with the sum of the ranges to within one output frame. Check both sides of every join by ear and frame by frame. Watch the entire result with sound when present. Return the edit list, output name, measured duration, any limitations and [render QC](../eddie-rendered-video-qc/SKILL.md) notes.

## Anti-Patterns

Avoid stream copying for frame-specific cuts. Never overwrite a source, silently drop dialogue or pass a failed encode on to packaging. If the tools are missing, deliver the approved cut list and mark rendering pending. See [FFmpeg filter reference](https://ffmpeg.org/ffmpeg-filters.html).
