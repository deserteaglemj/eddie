---
name: eddie-claw-budget-projects
description: Reconcile production charges for one project against supplied records.
---

# Production costs

## When to Activate

Reconcile production charges for one project against supplied records.

Request a sanitized cost export, scope, period, currency or credit unit and approved ceiling. Separate estimates, pending charges, settled charges and refunds.

## Local workflow

Match receipts to unique job IDs and flag retries or unassigned charges. Sum settled items less recorded refunds in each unit using exact minor units. Reconcile each subtotal to the corresponding source statement.

Return a ledger with date, project alias, job ID, status, units and variance. Show unmatched entries separately and report remaining budget only for reconciled like units.

## Optional MCP

With permission, look up the `budget-projects` workflow on a connected Creative Claw server. Verify rights, settings and cost. Get explicit approval before uploads, paid work, saves or exports. Report only verified results.

## Anti-Patterns

Do not treat a quote as a payment, combine currencies or reassign jobs. Never modify accounts or approve spend.

Modified by Eddie from [Creative Claw](../../docs/sources.md) under Apache 2.0.
