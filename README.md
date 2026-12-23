# Eddie

**Video editing and content skills for AI agents.** Turn viewer questions into a shoot plan, cut footage with FFmpeg, then check what viewers will see and hear on a phone.

[Find a skill](#find-a-skill-by-task) · [Quick start](#quick-start) · [Example workflows](docs/workflows.md) · [Compatibility](docs/compatibility.md) · [Contribute](CONTRIBUTING.md)

## Find a skill by task

Choose a [workflow stage](workflow/README.md) to see every deliverable, or open a skill directly. The [Eddie router](skills/eddie-router/SKILL.md) can also assemble a sequence from a brief.

<!-- workflow:start -->
**104 task skills** · `local` uses supplied inputs · `optional-mcp` also supports a connector

| Stage | Try this first | Eddie skill | Mode |
| --- | --- | --- | --- |
| [01 · Research](workflow/01-research/README.md) (11) | Turn comments into ideas | [`eddie-ootto-comment-mining`](skills/eddie-ootto-comment-mining/SKILL.md) | `local` |
| [02 · Ideation](workflow/02-ideation/README.md) (7) | Write new hooks | [`eddie-ootto-viral-hook-writer`](skills/eddie-ootto-viral-hook-writer/SKILL.md) | `local` |
| [03 · Scripting and planning](workflow/03-planning/README.md) (14) | Plan scenes and shots | [`eddie-claw-plan-video`](skills/eddie-claw-plan-video/SKILL.md) | `optional-mcp` |
| [04 · Production](workflow/04-production/README.md) (19) | Stage product stills | [`eddie-claw-product-photoshoot`](skills/eddie-claw-product-photoshoot/SKILL.md) | `optional-mcp` |
| [05 · Editing](workflow/05-editing/README.md) (14) | Cut a local timeline | [`eddie-ffmpeg-timeline`](skills/eddie-ffmpeg-timeline/SKILL.md) | `local` |
| [06 · Review](workflow/06-review/README.md) (6) | Check a rendered video | [`eddie-rendered-video-qc`](skills/eddie-rendered-video-qc/SKILL.md) | `local` |
| [07 · Publishing and community](workflow/07-publishing/README.md) (15) | Package vertical exports | [`eddie-platform-export`](skills/eddie-platform-export/SKILL.md) | `local` |
| [08 · Performance and testing](workflow/08-performance/README.md) (10) | Analyze past opening lines | [`eddie-ootto-hook-mining`](skills/eddie-ootto-hook-mining/SKILL.md) | `local` |
| [09 · Operations](workflow/09-operations/README.md) (8) | Define brand assets | [`eddie-claw-brand-kit`](skills/eddie-claw-brand-kit/SKILL.md) | `optional-mcp` |
<!-- workflow:end -->

## Quick start

Open the repository in Claude Code, Codex or Antigravity and give the agent a file to start from.

> Read `skills/eddie-router/SKILL.md`. From these anonymized comments, find three recurring questions. Turn the strongest one into a 15-second storyboard. Leave the reveal until the last shot.

For a deterministic lookup, use [Rust and Cargo](https://www.rust-lang.org/tools/install) from your terminal.

```sh
git clone https://github.com/deserteaglemj/eddie.git
cd eddie
cargo run -q -- route "mine comments then write a game hook then storyboard the cut"
cargo run -q -- route --browse editing
cargo run -q -- route eddie-ffmpeg-timeline --deps
cargo run -q -- check
```

`route` prints instructions to open. It leaves files, accounts and budgets alone. Use an exact ID to pick one guide, `--json` for structured results or `--deps` to include requirements. No match returns exit code 1. For ambiguous requests, try one deliverable at a time.

## From first cut to delivery

```mermaid
flowchart LR
    A[Footage] --> B[Timeline] --> C[Review]
    C -->|Fix a cut| B
    C -->|Approved| D[Export]
    D --> E[Final playback]
    E -->|Issue found| B
```

1. **Build the cut.** Bring a timecoded plan and approved footage to the [FFmpeg timeline](skills/eddie-ffmpeg-timeline/SKILL.md). Add [dialogue captions](skills/eddie-claw-captions/SKILL.md) and [editorial cues](skills/eddie-ootto-on-screen-text-writer/SKILL.md) separately.
2. **Check the file.** Watch the [rendered video](skills/eddie-rendered-video-qc/SKILL.md) with sound and muted. Fix issues before [packaging for TikTok, Reels or Shorts](skills/eddie-platform-export/SKILL.md). Recheck every delivery file.
3. **Learn from the post.** After publication, compare [retention](skills/eddie-ootto-analytics-readout/SKILL.md) with the intended payoff. Use [one controlled test](skills/eddie-claw-creative-test-planner/SKILL.md) for the next cut. [Routing preferences](docs/audit.md) describe creative taste. Measure actual outcomes separately.

## Project guide

| Explore | Read |
| --- | --- |
| How Eddie works | [Project brief](PROJECT-BRIEF.md) · [Glossary](GLOSSARY.md) · [Architecture decisions](docs/adr/README.md) |
| Browse by source | [Ootto](docs/ootto.md) · [Creative Claw](docs/creative-claw.md) · [Catalog](catalog.json) |
| Maintain the collection | [Agent instructions](AGENTS.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) |
| Reuse and attribution | [License](LICENSE) · [Sources and changes](docs/sources.md) |
