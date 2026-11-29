# Ideas

**Ideas now live in GitHub issues**, labelled `idea`:
[open ideas](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aidea).
This folder only keeps `done/`, the ideas implemented before the move
(29 Nov 2026), each with its `## Outcome`. Don't add files here.

To add an idea, open an issue with the **Idea** form
([new idea](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues/new?template=idea.yml)), or with `gh issue create`
/ the GitHub MCP tools, using the format below.

## Format

- **Title:** short and imperative ("Make election night a moment").
- **Labels:** `idea`, exactly one priority (`P0` do next .. `P3` someday)
  and one area (`sim`, `ui`, `content`, `balance`). `parked` keeps it
  away from automated builds. Labels are defined in `.github/labels.yml`.
- **Body:**

```markdown
Depends on: #12, #34        <- optional; issues that must be closed first

## Why
What problem this solves or what experience it adds (cite signals, e.g.
"greedy bot picks drought option 1 100% of the time").

## What
Concrete changes: dilemma ids, effects, flags, schema additions.

## Files
What it touches and which other ideas it overlaps.

## Done when
Checkable acceptance criteria, e.g. "drought no longer in dominant_options",
"polsim validate has no new warnings", "check.sh passes".
```

Ideas migrated from `ideas/proposed/` start with a line like
`> Idea 0055 · P0 · mechanic · size M · source: playtest` and end with an
`<!-- idea-id: 0055 -->` marker, so the old numbers stay searchable.

## Which idea gets built next

Open `idea` issues that are not `parked` or `in-progress`, whose `Depends on:` issues are
all closed, and that no open PR closes or links. The highest priority wins,
then the lowest issue number (the migrated ideas were created in the old
backlog order). `scripts/auto/next-idea.sh --all` prints the queue.

## Working on an idea

1. **Pick it up:** add the `in-progress` label to the issue and comment with
   the branch name (`Working on this in feat/<slug>`).
2. **Open the PR:** its body says `Closes #N` (required; CI fails a `feat:`
   or `fix:` PR without one) and has an `## Outcome` section. A partly built
   idea (one step of several) says `Part of #N` instead, and a comment on
   the issue says which step the PR delivers and what's left.
3. **Merge:** GitHub closes the issue. If the PR is closed without merging,
   remove `in-progress` so the idea goes back in the queue (the morning
   tidy-up does this too). For `Part of #N`, remove `in-progress` once the
   step merges so the next step can be picked.
