---
name: eddie-ootto-utm-campaign-plan
description: Define attribution links and a tracking register for approved placements.
---

# Plan attribution links

## When to Activate

Create a small, consistent link taxonomy that answers real reporting questions without turning every URL into ungoverned tracking noise.

## 1. Start with the reporting question

Ask what decision the data should support, which destinations are approved, which channels and partners are involved, what analytics system consumes the links, and what naming convention already exists. If no reporting owner or system is known, document that limitation before issuing links.

## 2. Define the controlled vocabulary

Set clear allowed values for source, medium, campaign, content, and term only when each has a decision use. Use human-readable, stable naming. Separate owned social, paid social, creators, partners, and experiments so later reporting does not blend unlike traffic.

## 3. Issue a link register

For every link, provide the destination, intended placement, UTM values, owner, start and end context, and approval status. Include examples and invalid examples. Reserve a process for changes so a creator or operator does not silently alter the taxonomy.

## 4. Validate before use and review after

With supplied redirect evidence, check that URLs resolve to the approved destination, parameters are encoded correctly, and the same source is not represented by several names. Leave unverified redirects pending. After the campaign, compare link usage against the register and record any taxonomy correction for the next brief.

## Anti-Patterns

- Do not create tracking links for unapproved destinations or campaigns.
- Never put personal data, sensitive information, customer names, or private identifiers in UTM values.
- Do not treat UTM tags as proof of conversion or causation.
- Preserve existing analytics conventions unless an authorised owner approves a change.
- Keep affiliate, paid, organic, creator, and partner traffic distinguishable.

## Failure modes

| Failure | Do this instead |
| --- | --- |
| Every team member invents names | Publish one controlled vocabulary and a shared register. |
| Parameters contain personal or sensitive data | Use a non-identifying campaign label and keep sensitive data out of URLs. |
| A short link hides an unverified destination | Validate the final redirect and approved landing page before sharing. |
| Reports blend creator and paid traffic | Assign separate medium/source values and preserve them in the register. |

## Related skills

Use [campaign-brief](../eddie-ootto-campaign-brief/SKILL.md) to establish the campaign and [paid-social-brief](../eddie-ootto-paid-social-brief/SKILL.md) or [influencer-partnerships](../eddie-ootto-influencer-partnerships/SKILL.md) to identify placements. Use this skill before [cross-platform-distribution](../eddie-ootto-cross-platform-distribution/SKILL.md) goes live. Use [social-analytics-report](../eddie-ootto-social-analytics-report/SKILL.md) and [launch-retrospective](../eddie-ootto-launch-retrospective/SKILL.md) to interpret the resulting labelled traffic honestly.

Work from supplied, redacted evidence. Return a draft for review. This guide authorizes no external actions.

[Adapted from Ootto · Sources and license](../../docs/sources.md)
