[Eddie](../README.md) / [Workflow](../workflow/README.md)

# Compatibility

Every guide has a local path. Some produce a script, plan or prompt that needs a separate editor or renderer to become a media file. The Rust router recommends guides without running them.

## Open a skill

Open this checkout as the workspace in **Claude Code**, **Codex** or **Antigravity**. Ask the agent to read [the router](../skills/eddie-router/SKILL.md) or a specific `skills/<id>/SKILL.md` from the repository root. Keep the surrounding folders intact so relative links work. This path uses file access and plain Markdown. Automatic discovery, shell access and model availability depend on the host.

## Tool requirements

| Job | Local requirements |
| --- | --- |
| Browse or follow a guide | Markdown reader or a file-capable agent and the inputs specified in the guide |
| Run Eddie | Current stable Rust and Cargo. The first build may need network access to download crates. |
| [Mine hooks](../skills/eddie-ootto-hook-mining/SKILL.md) | Eddie and a CSV with separate opening and metric columns |
| [Cut a timeline](../skills/eddie-ffmpeg-timeline/SKILL.md) or [export files](../skills/eddie-platform-export/SKILL.md) | FFprobe and FFmpeg with libx264 and AAC encoders |
| [Check the render](../skills/eddie-rendered-video-qc/SKILL.md) | FFprobe, FFmpeg with the ebur128 filter, local playback, human review and a destination preview for safe zones |

Run `ffprobe -version`, `ffmpeg -encoders` and `ffmpeg -filters` to check your build. Media tools are separate from Eddie. If one is missing, report the unverified step and hand off the plan.

## Skill matrix

`local` uses supplied material and the tools specified by the guide. `optional-mcp` adds an optional Model Context Protocol connection. The `--local` flag still includes these guides because their instructions are on disk. A local guide says nothing about where your agent processes data. Confirm permission, rights and costs before sending anything to a service.

### [Research](../workflow/01-research/README.md)

**`local`** · [`eddie-ootto-agent-reach`](../skills/eddie-ootto-agent-reach/SKILL.md) · [`eddie-ootto-audience-personas`](../skills/eddie-ootto-audience-personas/SKILL.md) · [`eddie-ootto-comment-mining`](../skills/eddie-ootto-comment-mining/SKILL.md) · [`eddie-ootto-competitor-positioning`](../skills/eddie-ootto-competitor-positioning/SKILL.md) · [`eddie-ootto-competitor-teardown`](../skills/eddie-ootto-competitor-teardown/SKILL.md) · [`eddie-ootto-content-research`](../skills/eddie-ootto-content-research/SKILL.md) · [`eddie-ootto-hashtag-keyword-research`](../skills/eddie-ootto-hashtag-keyword-research/SKILL.md) · [`eddie-ootto-reel-analyzer`](../skills/eddie-ootto-reel-analyzer/SKILL.md) · [`eddie-ootto-social-listening`](../skills/eddie-ootto-social-listening/SKILL.md) · [`eddie-ootto-social-proof-mining`](../skills/eddie-ootto-social-proof-mining/SKILL.md) · [`eddie-ootto-trend-spotter`](../skills/eddie-ootto-trend-spotter/SKILL.md)

### [Ideation](../workflow/02-ideation/README.md)

**`local`** · [`eddie-ootto-content-pillar-builder`](../skills/eddie-ootto-content-pillar-builder/SKILL.md) · [`eddie-ootto-content-repurposer`](../skills/eddie-ootto-content-repurposer/SKILL.md) · [`eddie-ootto-going-viral`](../skills/eddie-ootto-going-viral/SKILL.md) · [`eddie-ootto-series-planner`](../skills/eddie-ootto-series-planner/SKILL.md) · [`eddie-ootto-story-sequencer`](../skills/eddie-ootto-story-sequencer/SKILL.md) · [`eddie-ootto-viral-carousel`](../skills/eddie-ootto-viral-carousel/SKILL.md) · [`eddie-ootto-viral-hook-writer`](../skills/eddie-ootto-viral-hook-writer/SKILL.md)

### [Scripting and planning](../workflow/03-planning/README.md)

**`local`** · [`eddie-claw-ad-copy`](../skills/eddie-claw-ad-copy/SKILL.md) · [`eddie-claw-content-calendar`](../skills/eddie-claw-content-calendar/SKILL.md) · [`eddie-ootto-b-roll-shot-list`](../skills/eddie-ootto-b-roll-shot-list/SKILL.md) · [`eddie-ootto-campaign-brief`](../skills/eddie-ootto-campaign-brief/SKILL.md) · [`eddie-ootto-carousel-builder`](../skills/eddie-ootto-carousel-builder/SKILL.md) · [`eddie-ootto-content-calendar`](../skills/eddie-ootto-content-calendar/SKILL.md) · [`eddie-ootto-cover-thumbnail-brief`](../skills/eddie-ootto-cover-thumbnail-brief/SKILL.md) · [`eddie-ootto-cta-writer`](../skills/eddie-ootto-cta-writer/SKILL.md) · [`eddie-ootto-paid-social-brief`](../skills/eddie-ootto-paid-social-brief/SKILL.md) · [`eddie-ootto-reel-builder`](../skills/eddie-ootto-reel-builder/SKILL.md) · [`eddie-ootto-reel-scripter`](../skills/eddie-ootto-reel-scripter/SKILL.md) · [`eddie-ootto-ugc-creator-brief`](../skills/eddie-ootto-ugc-creator-brief/SKILL.md)

**`optional-mcp`** · [`eddie-claw-adapt-ad`](../skills/eddie-claw-adapt-ad/SKILL.md) · [`eddie-claw-plan-video`](../skills/eddie-claw-plan-video/SKILL.md)

### [Production](../workflow/04-production/README.md)

**`optional-mcp`** · [`eddie-claw-build-film`](../skills/eddie-claw-build-film/SKILL.md) · [`eddie-claw-clone-voice`](../skills/eddie-claw-clone-voice/SKILL.md) · [`eddie-claw-create-3d-model`](../skills/eddie-claw-create-3d-model/SKILL.md) · [`eddie-claw-create-avatar`](../skills/eddie-claw-create-avatar/SKILL.md) · [`eddie-claw-create-character`](../skills/eddie-claw-create-character/SKILL.md) · [`eddie-claw-create-ugc-ad`](../skills/eddie-claw-create-ugc-ad/SKILL.md) · [`eddie-claw-faceless-video`](../skills/eddie-claw-faceless-video/SKILL.md) · [`eddie-claw-generate-image`](../skills/eddie-claw-generate-image/SKILL.md) · [`eddie-claw-generate-music`](../skills/eddie-claw-generate-music/SKILL.md) · [`eddie-claw-generate-sound-effects`](../skills/eddie-claw-generate-sound-effects/SKILL.md) · [`eddie-claw-generate-video`](../skills/eddie-claw-generate-video/SKILL.md) · [`eddie-claw-generate-voiceover`](../skills/eddie-claw-generate-voiceover/SKILL.md) · [`eddie-claw-music-video`](../skills/eddie-claw-music-video/SKILL.md) · [`eddie-claw-product-photoshoot`](../skills/eddie-claw-product-photoshoot/SKILL.md) · [`eddie-claw-product-video`](../skills/eddie-claw-product-video/SKILL.md) · [`eddie-claw-render-html`](../skills/eddie-claw-render-html/SKILL.md) · [`eddie-claw-static-ads`](../skills/eddie-claw-static-ads/SKILL.md) · [`eddie-claw-talking-head-reel`](../skills/eddie-claw-talking-head-reel/SKILL.md) · [`eddie-claw-thumbnail`](../skills/eddie-claw-thumbnail/SKILL.md)

### [Editing](../workflow/05-editing/README.md)

**`local`** · [`eddie-claw-video-box`](../skills/eddie-claw-video-box/SKILL.md) · [`eddie-ootto-cross-platform-reformatter`](../skills/eddie-ootto-cross-platform-reformatter/SKILL.md) · [`eddie-ootto-on-screen-text-writer`](../skills/eddie-ootto-on-screen-text-writer/SKILL.md) · [`eddie-ffmpeg-timeline`](../skills/eddie-ffmpeg-timeline/SKILL.md)

**`optional-mcp`** · [`eddie-claw-captions`](../skills/eddie-claw-captions/SKILL.md) · [`eddie-claw-create-reels`](../skills/eddie-claw-create-reels/SKILL.md) · [`eddie-claw-depth-graphics`](../skills/eddie-claw-depth-graphics/SKILL.md) · [`eddie-claw-dub-video`](../skills/eddie-claw-dub-video/SKILL.md) · [`eddie-claw-edit-media`](../skills/eddie-claw-edit-media/SKILL.md) · [`eddie-claw-motion-transfer`](../skills/eddie-claw-motion-transfer/SKILL.md) · [`eddie-claw-photo-effects`](../skills/eddie-claw-photo-effects/SKILL.md) · [`eddie-claw-restyle-video`](../skills/eddie-claw-restyle-video/SKILL.md) · [`eddie-claw-swap-characters`](../skills/eddie-claw-swap-characters/SKILL.md) · [`eddie-claw-talking-head-effects`](../skills/eddie-claw-talking-head-effects/SKILL.md)

### [Review](../workflow/06-review/README.md)

**`local`** · [`eddie-claw-content-review`](../skills/eddie-claw-content-review/SKILL.md) · [`eddie-ootto-humanizer`](../skills/eddie-ootto-humanizer/SKILL.md) · [`eddie-ootto-positioning-audit`](../skills/eddie-ootto-positioning-audit/SKILL.md) · [`eddie-ootto-profile-conversion-audit`](../skills/eddie-ootto-profile-conversion-audit/SKILL.md) · [`eddie-ootto-virality`](../skills/eddie-ootto-virality/SKILL.md) · [`eddie-rendered-video-qc`](../skills/eddie-rendered-video-qc/SKILL.md)

### [Publishing and community](../workflow/07-publishing/README.md)

**`local`** · [`eddie-claw-post-copy`](../skills/eddie-claw-post-copy/SKILL.md) · [`eddie-ootto-best-time-scheduler`](../skills/eddie-ootto-best-time-scheduler/SKILL.md) · [`eddie-ootto-bio-profile-optimizer`](../skills/eddie-ootto-bio-profile-optimizer/SKILL.md) · [`eddie-ootto-caption-and-hashtags`](../skills/eddie-ootto-caption-and-hashtags/SKILL.md) · [`eddie-ootto-collab-outreach`](../skills/eddie-ootto-collab-outreach/SKILL.md) · [`eddie-ootto-comment-responder`](../skills/eddie-ootto-comment-responder/SKILL.md) · [`eddie-ootto-community-engagement-plan`](../skills/eddie-ootto-community-engagement-plan/SKILL.md) · [`eddie-ootto-creator-outreach`](../skills/eddie-ootto-creator-outreach/SKILL.md) · [`eddie-ootto-cross-platform-distribution`](../skills/eddie-ootto-cross-platform-distribution/SKILL.md) · [`eddie-ootto-dm-script-writer`](../skills/eddie-ootto-dm-script-writer/SKILL.md) · [`eddie-ootto-influencer-partnerships`](../skills/eddie-ootto-influencer-partnerships/SKILL.md) · [`eddie-ootto-linkedin-thought-leadership`](../skills/eddie-ootto-linkedin-thought-leadership/SKILL.md) · [`eddie-ootto-utm-campaign-plan`](../skills/eddie-ootto-utm-campaign-plan/SKILL.md) · [`eddie-ootto-x-thread-strategy`](../skills/eddie-ootto-x-thread-strategy/SKILL.md) · [`eddie-platform-export`](../skills/eddie-platform-export/SKILL.md)

### [Performance and testing](../workflow/08-performance/README.md)

**`local`** · [`eddie-claw-creative-test-planner`](../skills/eddie-claw-creative-test-planner/SKILL.md) · [`eddie-claw-meta-ads-analyst`](../skills/eddie-claw-meta-ads-analyst/SKILL.md) · [`eddie-claw-weekly-ad-optimizer`](../skills/eddie-claw-weekly-ad-optimizer/SKILL.md) · [`eddie-ootto-ab-hook-tester`](../skills/eddie-ootto-ab-hook-tester/SKILL.md) · [`eddie-ootto-analytics-readout`](../skills/eddie-ootto-analytics-readout/SKILL.md) · [`eddie-ootto-content-audit`](../skills/eddie-ootto-content-audit/SKILL.md) · [`eddie-ootto-hook-mining`](../skills/eddie-ootto-hook-mining/SKILL.md) · [`eddie-ootto-launch-retrospective`](../skills/eddie-ootto-launch-retrospective/SKILL.md) · [`eddie-ootto-social-analytics-report`](../skills/eddie-ootto-social-analytics-report/SKILL.md)

**`optional-mcp`** · [`eddie-claw-ad-variations`](../skills/eddie-claw-ad-variations/SKILL.md)

### [Operations](../workflow/09-operations/README.md)

**`local`** · [`eddie-claw-client-production`](../skills/eddie-claw-client-production/SKILL.md) · [`eddie-ootto-ai-brain`](../skills/eddie-ootto-ai-brain/SKILL.md) · [`eddie-ootto-content-factory`](../skills/eddie-ootto-content-factory/SKILL.md)

**`optional-mcp`** · [`eddie-claw-creativeclaw`](../skills/eddie-claw-creativeclaw/SKILL.md) · [`eddie-claw-brand-kit`](../skills/eddie-claw-brand-kit/SKILL.md) · [`eddie-claw-budget-projects`](../skills/eddie-claw-budget-projects/SKILL.md) · [`eddie-claw-setup`](../skills/eddie-claw-setup/SKILL.md) · [`eddie-claw-submit-feedback`](../skills/eddie-claw-submit-feedback/SKILL.md)
