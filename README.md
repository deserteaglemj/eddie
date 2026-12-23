# Eddie

**A content and video editing skill router for finding the next idea, making the cut and learning from the result.**

[Start here](#quick-start) · [Ootto](docs/ootto.md) · [Creative Claw](docs/creative-claw.md) · [Workflows](docs/workflows.md) · [Router](skills/eddie-router/SKILL.md) · [Sources](docs/sources.md)

## Find a skill by task

Start at the section that matches what you need today. Each skill has one home. The [system comparison](#choose-a-system) keeps organic, paid and shared use visible across the workflow.

<!-- workflow:start -->
| Section | Start here when you’re asking… | Skills |
| --- | --- | ---: |
| [01 · Research](workflow/01-research/README.md) | What are viewers asking for? | 11 |
| [02 · Ideation](workflow/02-ideation/README.md) | What is the idea and why would someone watch? | 7 |
| [03 · Scripting and planning](workflow/03-planning/README.md) | What do I say, shoot and prepare? | 14 |
| [04 · Production](workflow/04-production/README.md) | What assets do I need to create? | 19 |
| [05 · Editing](workflow/05-editing/README.md) | How do I turn existing footage into a finished cut? | 13 |
| [06 · Review](workflow/06-review/README.md) | Is the draft ready to post? | 5 |
| [07 · Publishing and community](workflow/07-publishing/README.md) | How do I package the post and engage viewers? | 14 |
| [08 · Performance and testing](workflow/08-performance/README.md) | What worked and what should I test next? | 10 |
| [Operations](workflow/09-operations/README.md) | How do I set up and maintain the system? | 8 |
<!-- workflow:end -->

**Working on your next cut?** Start with [Editing](workflow/05-editing/README.md) for the timeline and captions. Use [Review](workflow/06-review/README.md) to check the exported video. After posting, use [Performance and testing](workflow/08-performance/README.md) to decide which opening to try next.

## Benchmark Lab picks

[See all 15 decisions](docs/audit.md) · [Dependency checks](dependencies.json) · [Preference data](preferences.json)

For short-form taste-test or product-demo clips, use **Creative Claw** for a set of five openings and **Ootto** for a single guessing-game line. For a storyboard, try Ootto’s opening with Creative Claw’s close. The combined cut still needs a test.

```sh
cargo run -q -- route "mine comments then write a game hook then storyboard the cut"
cargo run -q -- route "write a TikTok caption" --deps
```

The router reads a reviewed snapshot dated December 23, 2026. It shows experiment IDs for measured preferences and marks unscored tasks. Use `--local` to restrict instruction sources or an exact Eddie ID to override a preference. Connected services may still be needed.

## Choose a system

| System | Organic | Paid ads | Shared creative | Specialized | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Ootto](docs/ootto.md) | [31](docs/ootto.md#organic) | [1](docs/ootto.md#paid-ads) | [15](docs/ootto.md#shared-creative) | [8](docs/ootto.md#specialized) | **55** |
| [Creative Claw](docs/creative-claw.md) | [4](docs/creative-claw.md#organic) | [8](docs/creative-claw.md#paid-ads) | [15](docs/creative-claw.md#shared-creative) | [19](docs/creative-claw.md#specialized) | **46** |

Each entry has one primary use. Shared creative covers work that travels between organic and paid, including scripts, briefings, production and measurement. Specialized covers workflows such as dubbing, 3D, outreach and tool setup. Counts describe the catalog. They do not measure quality or sales lift.

## Quick start

Open the repository in your agent and ask **“Use Eddie to mine my comments for three new video ideas, then give me a shot plan for the strongest one.”** Supply anonymized comments separately. Agents can follow [AGENTS.md](AGENTS.md) or open the [router](skills/eddie-router/SKILL.md) directly.

The CLI is built in Rust (`cargo`).

```sh
git clone https://github.com/deserteaglemj/eddie.git
cd eddie
cargo run -q -- route --browse editing
cargo run -q -- route --browse performance --system ootto
cargo run -q -- route "mine comments and analyze historical hooks"
cargo run -q -- route "edit existing footage and add subtitles"
cargo run -q -- route "meta ads" --system creative-claw --json
cargo run -q -- check
```

Lookup matches task rules, phrases and exact IDs. It prints candidate instructions without running them. Use one request per stage for complex briefs. An empty match exits with status 1. For a precise choice, use the ID in either index.

## Start with a job

| I want to… | Start here | Next deliverable |
| --- | --- | --- |
| Turn questions into episodes | [Mine comments](vendor/ootto/skills/comment-mining/SKILL.md) | [Series plan](vendor/ootto/skills/series-planner/SKILL.md) |
| Learn which openings worked | [Mine hooks](vendor/ootto/skills/hook-mining/SKILL.md) | [Two new variants](vendor/ootto/skills/ab-hook-tester/SKILL.md) |
| Edit a short-form product clip | [Plan on-screen cues](vendor/ootto/skills/on-screen-text-writer/SKILL.md) | [Edit footage](vendor/creative-claw/skills/creativeclaw-edit-media/SKILL.md) and [caption speech](vendor/creative-claw/skills/creativeclaw-captions/SKILL.md) |
| Decide what to film again | [Read a reel](vendor/ootto/skills/analytics-readout/SKILL.md) | [Compare posts](vendor/ootto/skills/social-analytics-report/SKILL.md) |
| Prepare a paid test | [Paid brief](vendor/ootto/skills/paid-social-brief/SKILL.md) | [Ad variations](vendor/creative-claw/skills/creativeclaw-ad-variations/SKILL.md) and [paid review](docs/creative-claw.md#paid-ads) |

## What ships

**101 routes** · 92 local skill guides · 9 plugin references · 1 Eddie router · Rust CLI

[Catalog](catalog.json) holds the aliases and targets. The original names and instructions stay intact. Connected tools, paid credits, hosted editors and live account access are separate. See [sources and limits](docs/sources.md) before producing media.
