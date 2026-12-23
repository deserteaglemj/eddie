# GitHub Issues

Track Eddie's issues and specs in [deserteaglemj/eddie](https://github.com/deserteaglemj/eddie/issues). Before writing, run `gh repo view --json nameWithOwner` and verify the target. In a fork, specify `-R deserteaglemj/eddie` for Eddie work. Keep private data out of public tickets. Follow [Security](../../SECURITY.md) for sensitive reports.

**PRs as a request surface: no.** Triage issues only. GitHub shares numbers between issues and pull requests, so check the type of a bare reference before acting.

## Working with tickets

| Task | Command |
| --- | --- |
| Fetch a ticket and its discussion | `gh issue view <number> --json number,title,body,labels,comments` |
| List open tickets by [triage state](triage-labels.md) | `gh issue list --state open --label <label>` |
| Publish an approved spec or ticket | `gh issue create --title "<title>" --body-file <file>` |
| Change state | `gh issue edit <number> --remove-label <old> --add-label <new>` |
| Add a comment | `gh issue comment <number> --body-file <file>` |
| Close after posting the explanation | `gh issue close <number>` |

## Parent tickets and blockers

Use a parent issue for the spec or decision map. Link a new ticket with `--parent <parent>` at creation, or attach an existing one with `gh issue edit <parent> --add-sub-issue <child>`. If sub-issues are unavailable, put `Part of #<parent>` at the top of the child and link it in the parent's task list.

Record dependencies with `gh issue edit <child> --add-blocked-by <blocker>`. If dependencies are unavailable, list `Blocked by: #<number>` in the child. Inspect `gh issue view <child> --json blockedBy` or the linked issues. A ticket is unblocked when all blockers are closed.

For a decision map, take the first open, unassigned, unblocked child in map order. Assign it to the person doing the work. Record the answer on the child and link the decision from the parent when closing it.
