[Eddie](../../README.md) / [All sections](../README.md)

# Performance and testing

**What worked and what should I test next?**

Separate organic and paid traffic. Match reporting windows and compare retention, clicks and orders separately. Change one variable at a time.

## Experiment design and variants

| Task | System | Primary use | Eddie ID |
| --- | --- | --- | --- |
| Plan a controlled ad test · plugin | Creative Claw | Paid ads | `eddie-claw-creative-test-planner` |
| [Compare two reel openings](../../vendor/ootto/skills/ab-hook-tester/SKILL.md) | Ootto | Organic | `eddie-ootto-ab-hook-tester` |
| [Make ad variants](../../vendor/creative-claw/skills/creativeclaw-ad-variations/SKILL.md) | Creative Claw | Paid ads | `eddie-claw-ad-variations` |

## Paid performance

| Task | System | Primary use | Eddie ID |
| --- | --- | --- | --- |
| Diagnose Meta ad results · plugin | Creative Claw | Paid ads | `eddie-claw-meta-ads-analyst` |
| Review weekly ad results and priorities · plugin | Creative Claw | Paid ads | `eddie-claw-weekly-ad-optimizer` |

## Organic results and historical hooks

| Task | System | Primary use | Eddie ID |
| --- | --- | --- | --- |
| [Read individual reel insights](../../vendor/ootto/skills/analytics-readout/SKILL.md) | Ootto | Organic | `eddie-ootto-analytics-readout` |
| [Report across posts](../../vendor/ootto/skills/social-analytics-report/SKILL.md) | Ootto | Organic | `eddie-ootto-social-analytics-report` |
| [Analyze past opening lines](../../vendor/ootto/skills/hook-mining/SKILL.md) | Ootto | Organic | `eddie-ootto-hook-mining` |
| [Audit the back catalog](../../vendor/ootto/skills/content-audit/SKILL.md) | Ootto | Organic | `eddie-ootto-content-audit` |
| [Review a campaign launch](../../vendor/ootto/skills/launch-retrospective/SKILL.md) | Ootto | Shared creative | `eddie-ootto-launch-retrospective` |

## Handoff

Use actual opening text for hook analysis. See the [CSV safeguards](../../docs/audit.md). Feed observations into [Ideation](../02-ideation/README.md) and keep creative preferences separate from sales outcomes.

Use the exact ID to select a guide. Plugin entries require a connected installation. For a recommendation, describe the task to the [router](../../skills/eddie-router/SKILL.md).
