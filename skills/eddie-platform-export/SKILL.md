---
name: eddie-platform-export
description: Package an approved local master for TikTok, Instagram Reels and YouTube Shorts with FFmpeg, per-placement safe zones and delivery checks.
---

# Package vertical exports

## When to Activate

Start with the approved master, placements, caption file, cover, audio rights and disclosure requirements. Confirm whether the delivery is organic or paid. Use the actual upload route's current specification before handoff.

Eddie's common SDR delivery preset is 1080 × 1920 (9:16), constant 30 fps, square pixels, H.264 video with 4:2:0 color and stereo AAC at 48 kHz in a fast-start MP4. Preserve a different supported source cadence when conversion would introduce judder. For one short cross-platform version, aim for 3–60 seconds unless the brief requires more.

| Placement | Format check | Where to check for collisions |
| --- | --- | --- |
| [TikTok in-feed ads](https://ads.tiktok.com/resources/help/article/tiktok-auction-in-feed-ads?lang=en) | Use vertical MP4. Check the chosen ad type's duration and file limits separately from organic uploads. | Load the matching safe-zone template for caption length, text direction and anchors. Check the right rail and bottom CTA. |
| [Instagram Reels](https://www.postman.com/meta/instagram/documentation/6yqw8pt/instagram-api) | Use vertical MP4. For API delivery check 23–60 fps, H.264 or HEVC and AAC at 48 kHz. | Keep headlines below the top bar and subtitles above the bottom description. Preview the feed crop, cover crop and right controls. |
| [YouTube Shorts](https://support.google.com/youtube/answer/15424877) | Square or vertical, up to three minutes. Check music rights and active Content ID claims especially over one minute. | Inspect the right action stack, bottom title and channel strip, including expanded text. |

For a conservative first layout keep key text inside **x = 108–864, y = 288–1248** measured from the upper left at 1080 × 1920. Scale proportionally. This is a working margin. Only the placement preview can confirm clearance. Recheck with the final copy, controls and disclosures visible.

1. Probe `cut.mp4` with FFprobe. Confirm square pixels, orientation, SDR, intended audio, cadence and duration. Resolve any crop or padding choice with the editor. For a square-pixel source this example fits the whole frame with padding and requires an audio track. For approved silence omit the audio map and encoding options and use `-an`. Work outside the clone.
2. After approval, encode from the master to a fresh name per distinct version. This example targets a 30 fps timeline.

```sh
ffmpeg -nostdin -n -v error -i ./cut.mp4 -map 0:v:0 -map 0:a:0 -map_metadata -1 -map_chapters -1 \
  -vf "scale=1080:1920:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=1080:1920:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30" \
  -c:v libx264 -crf 18 -pix_fmt yuv420p -c:a aac -ar 48000 -ac 2 -b:a 128k -movflags +faststart ./vertical-v1.mp4
ffprobe -v error -show_format -show_streams -of json ./vertical-v1.mp4
```

3. Compare measured properties and file size with the brief, including whether captions are burned in or delivered separately. Run [render QC](../eddie-rendered-video-qc/SKILL.md) on every deliverable with its real filename. Supply a manifest with placement, filename, duration, dimensions, frame rate, audio, subtitle and cover versions, rights, preview evidence and pending approvals. Keep posting separate.

## Anti-Patterns

Never upscale to claim recovered detail, crop out a disclosure, double-burn captions or overwrite the master. If tools or previews are unavailable, deliver the specification and mark the corresponding checks pending.
