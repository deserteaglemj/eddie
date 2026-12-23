---
name: eddie-rendered-video-qc
description: Review an actual rendered video for audio levels, dialogue sync, caption contrast, safe zones and the first two seconds.
---

# Check a rendered video

## When to Activate

Use the exact delivery file, approved edit list, transcript, placement and intended audio mix. For drafts without a render use [content review](../eddie-claw-content-review/SKILL.md). Work locally outside the clone. Record which version you examined.

```sh
ffprobe -v error -show_streams -show_format -of json ./cut.mp4
ffmpeg -nostdin -v error -xerror -i ./cut.mp4 -map 0:v:0 -map '0:a:0?' -f null -
```

Check both exit codes, codec, orientation, duration, frame rate and expected tracks. Stop on decode errors. For each intended mix measure integrated loudness (I) and true peak from the final summary. For a deliberately silent cut record audio as inapplicable. Missing expected speech blocks delivery.

```sh
ffmpeg -nostdin -hide_banner -nostats -i ./cut.mp4 -map 0:a:0 -af ebur128=peak=true -f null -
```

| Pass | How to check | What to record |
| --- | --- | --- |
| Opening | Play 0–2 seconds once muted at phone size. Describe the promise and visible subject before looking at the brief. Repeat with sound. | Flag a blank lead, hidden product, early reveal, clipped word or mismatch with the intended question. |
| Dialogue | Watch the entire file at normal speed with sound. Replay transitions and inspect lips at the start, middle and end. | Flag drift, clicks and masking. Compare with the agreed target. Without one, flag outside −16 to −12 LUFS integrated or above −1 dBTP for review as house guidance. A non-finite meter reading needs investigation. |
| Subtitles | Check each cue against the recording, including names and numbers. Step through cue entry and exit. | Flag offsets over two frames unless intentional, unreadable holds, collisions, transcription errors and cues that spoil a reveal. |
| Contrast | Watch muted throughout. Sample the weakest background behind each cue, including scene changes. | Aim for 4.5:1 foreground to background using a contrast meter. Add a solid backplate if needed. Mark unmeasured contrast explicitly. |
| Mobile | Compare the hook, faces, subtitles, disclosures and end card to [placement guides](../eddie-platform-export/SKILL.md). Preview with actual UI and caption length when authorized. | Flag cropped text and controls covering key material. Record device or simulation. |

Return a table with time range, expected, observed, severity, fix and retest. Mark **blocked** for failed checks, **pending** for unavailable checks, **pass** only after all applicable checks. Supply the final meter values and opening description. After corrections repeat the entire check on the new file.

## Anti-Patterns

A successful decode alone cannot verify playback. Never infer audio quality from a waveform, claim physical device testing from a simulation or post a file to inspect it.
