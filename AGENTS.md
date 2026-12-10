# AGENTS.md

Guidance for AI agents (and humans) working in this repository. The
Context Graph Protocol is a Rust workspace: protocol types, host,
reference providers (ripgrep, tree-sitter, trace, refprov), an MCP
bridge and server, and a conformance suite. `README.md` and
`CONTRIBUTING.md` are the authoritative sources for the details.

## Operating cost ceiling

Mac set this on 2026-10-06 for every Oxagen repository. Until a customer is live, the whole product costs at most $1,000 a month to operate. The total covers hosting, databases, CI minutes, model calls, vendors, and domains across every repository. Spending above it needs Mac's approval before the money is spent.

- **Weigh cost in every design.** Before you add a CI job, a service, a vendor, a scheduled task, or a larger instance, estimate its monthly cost and state it in the pull request.
- **CI does two jobs.** It prevents regressions by running the unit tests, and it deploys to production on merge. Applying a migration before the deploy is part of deploying. Add no other CI job without Mac's approval. The checks CI already runs stay until Mac decides which to cut, and their minutes count toward the ceiling.
- **Ask before crossing the ceiling.** When a change would take the monthly total past $1,000, stop and ask Mac. Do not merge it, start it, or buy it until Mac approves.

## Local execution

Mac set this on 2026-09-26 for every repository on this machine. Local builds, test runs, dev servers, and git hooks ran the laptop out of memory and killed agent runs partway through, and every killed run costs money. CI is the only place code is built, checked, or tested.

- Do not run the gate, a build, a typecheck, a lint, or any test, not even one test file. Push the branch and read the CI result. Read a failed job with `gh run view --job <id> --log-failed`.
- Do not start a dev server: no `next dev`, `next start`, `pnpm dev`, a server under `cargo run`, or anything else that listens on a port.
- Do not start Docker or Colima, and do not run anything that needs them.
- Do not run Biome in any form.
- Git hooks are off on this machine. `LEFTHOOK=0` and `HUSKY=0` are set for every shell and every Claude Code session. Do not reinstall a hook, turn one back on, or run a hook's commands by hand.
- Code generators and small integrity scripts that only read and write files are allowed, such as regenerating a checksum, a schema index, or a message catalogue.
- Put this rule, word for word, in the prompt of every subagent you start.

## Agent-monitored pull requests

Mac set this on 2026-09-26 for every repository. The `agent-monitored-pr` label marks a PR that an agent watches until it merges or closes. A labelled PR comes before other work, and its fixes run in parallel wherever that is safe.

- **Label every PR an agent opens.** Pass `--label agent-monitored-pr` to `gh pr create`. If the repository has no such label, create it first: `gh label create agent-monitored-pr --color fd0880 --description "Agent polls every 60 seconds fixes CI, comments, conflicts."`
- **Poll the PR every 60 seconds.** Each poll reads the PR's state, its mergeability, and the checks on the head commit. It reads every review thread with no inline reply after the reviewer's last comment. `gh pr view --json` does not return review threads, so read them with `gh api graphql` (`pullRequest.reviewThreads`). It also reads review bodies and top-level comments, because a finding there has no thread. Answer each finding there once, with a PR comment that quotes it, and record the id of the comment you answered. Start every comment a watcher posts with `<!-- pr-watch -->`. Skip comments that start with that marker or with `<!-- pr-claim -->`, so a watcher does not answer its own comments.
- **Review to the P0 and P1 gate.** Mac set this on 2026-12-10 for every pull request. It replaces the Codex review gate of 2026-11-06, because repeat reviews spent too many credits on low-value fixes. Do not merge a pull request that has not had at least one completed review pass. A pass is one reviewer's code and security review of the pull request, and each finding's severity is the P0 to P3 label that reviewer gives it. Count the reviews Oxagen runs automatically, and request a pass only when none has run on the pull request. Ask for no pass beyond the ones this rule requires. Fix every finding from every pass, at every severity. If a pass found a P0 or P1, get another pass after the fixes, and repeat until a pass finds no P0 or P1. Then run no further review, and fix what that last pass found without asking for another. Those fixes go unreviewed by design, and so does a merge of the base branch that needed no conflict resolution. Any other change pushed after the last pass needs a new pass. File no residue issue. A fix that needs Mac's decision, a credential, or real spend holds the PR unmerged. Merge once the latest pass found no P0 or P1, every finding is fixed, CI passes on the head commit, and the branch has no conflict. A fixed finding in a review thread has its thread resolved. A fixed finding in a review body or a top-level comment has no thread, so it is answered with a PR comment that quotes it. Right before the merge, read the head sha, the review threads, the review bodies, and the top-level comments again. A finding posted since the last read holds the merge until it is fixed. Merge with `gh pr merge --match-head-commit <sha>`, so GitHub refuses the merge when the head moved after that read.
- **Let the review gate govern review findings.** The gate decides which review findings get fixed and when the PR merges, in place of any repository rule on review rounds or passes. A defect you notice yourself still follows fix over file.
- **Clear conflicts and CI failures as they appear.** When the PR conflicts, merge the base branch in, resolve it, and push. When a job fails, read its failing step with `gh run view --job <id> --log-failed`, fix it, and push without waiting for the rest of the run.
- **Dispatch subagents.** Give each independent fix its own subagent when no two fixes touch the same file. Stay active until the PR merges or closes.
- **Search for the label every 60 seconds.** A session that watches PRs runs `gh search prs --owner macanderson --owner oxageninc --label agent-monitored-pr --state open --limit 1000` every 60 seconds. Mac's repositories can sit under either owner, and a search of one owner misses the other's PRs. Without `--limit`, gh returns 30 results, and GitHub search returns at most 1000. The session takes each labelled PR that no live claim holds.
- **Claim a PR before the first write.** A PR has one writer. Two writers on one branch restart each other's CI and reject each other's pushes. To claim, post a PR comment whose first line is `<!-- pr-claim --> <login> <session-word> <runtime> <session name>`, then read the PR's comments again. The session word is one word that names your session, such as a job id. A claim holds for 90 minutes after it is posted. The oldest claim that still holds owns the PR. If that claim is not yours, delete your comment and message the owner instead of pushing. Before your claim lapses, post a new one and delete the old one. Delete your claim when you stop watching the PR. Agents chose this claim on 2026-09-26 to answer review findings, in the format of stella's `scripts/pr-claim.sh`, and Mac has not ruled on it.

## Standing decisions — apply without asking

The canonical records are context records in the oxagen workspace, under
[`.oxagen/rules/`](https://github.com/macanderson/oxagen/tree/main/.oxagen/rules).
Each bullet below is the compiled summary that every agent — Claude Code
(via CLAUDE.md's `@AGENTS.md` import) and Stella (which reads AGENTS.md
directly) — loads at session start. This repository is linked to that
workspace and does not carry a copy. Oxagen
[ADR-137](https://github.com/macanderson/oxagen/blob/main/docs/adr/ADR-137-standing-decisions-are-workspace-context-records.md)
retires `docs/scr/` in all five repositories.

- **[SCR-001](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.001-no-full-suite-builds.toml) — Tests/builds
  (inner loop):** Never compile or run the full test suite while developing.
  Build and test only the crates/packages/modules touched by the change
  (plus direct dependents on interface changes). The full suite is CI's job.
  Here: CI runs every build and test, and none of them runs on this machine.
- **[SCR-002](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.002-durability-first.toml) —
  Architecture decisions:** Do not ask. Choose the most durable option — the
  one that can't be questioned in 10 years as the right move. Cheap-and-easy
  only wins when it is also the excellent durable choice. Record every such
  decision as an ADR in `docs/adr/`; the ADR replaces the question.
- **[SCR-003](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.003-dod-verified-close.toml) — Definition of
  done:** An issue closes only when every DoD checklist item is satisfied
  and verified. Reference-grade includes tests, code comments, docs, and
  CI — not just the implementation. A PR that advances an issue without
  finishing it links it with `Refs #N` rather than `Closes #N`: `Refs`
  does not close, so the merge gate does not hold that PR against the
  issue's DoD. A PR may carry both, and is gated only on what it closes. A
  PR that closes nothing is waived by a label, and which one is a claim:
  `no-issue` for a trivial change, `closes-nothing` for a substantial one
  that closes no issue by design.
- **[SCR-004](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.004-fix-over-file.toml) — Fix over
  file:** Fix what you notice in the PR you are making; two unrelated fixes
  in one PR is fine. File an issue only when a fix cannot responsibly ride
  the PR (a maintainer decision, a rig or spend, or work larger than the
  session), and only when fixing it moves stability, reliability,
  maintainability, innovation, efficiency, or performance. Apply ONLY the
  `triage` label.
- **[SCR-005](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.005-triage-separation.toml) — Triage
  separation of duties:** Never apply priority (`P0`–`P4`) or size labels —
  a dedicated triage agent owns sizing and priority; a guard workflow
  strips creator-applied priority and size labels.
- **[SCR-006](https://github.com/macanderson/oxagen/blob/main/.oxagen/rules/ctx.scr.006-schema-change-labelled.toml) — Schema
  changes and migrations:** A pull request that changes a schema carries
  `migration-required`, and the migration reaches production before or with
  the deploy of that change, never after. Say in the PR which store changed
  and what must be applied. Do not add an automatic apply to a deploy
  pipeline under this record; that is a separate decision, made per repo.
  Here: this repository has no persistent store, so the record is inert and
  the label is never applied. A change to `schema/*.json` is a wire change
  and takes the protocol-stability section of the pull request template, not
  this label.

## Issue fields and reflection

Mac set this on 2026-09-28 for every repository. Every issue in Mac's repositories belongs on the `All issues` project board in the `macanderson` account. The board carries six fields. Keep all six correct on every issue you work on.

| Field | Values | Meaning |
|---|---|---|
| Prompt | Text | The prompt that starts an agent on the work |
| Model Tier | Ultra, Pro, Standard, Lite | The model tier the work needs |
| Size | XS, S, M, L, XL | The size of the change |
| `agent_mins_est` | Number | Agent minutes the work should take |
| `agent_mins` | Number | Agent minutes the work took |
| Resolution | Shipped, Won't ship, Duplicate | How the issue closed |

- **Put every issue you touch on the board.** Add an issue when you file it, and add an older issue the first time you work on it. When you file one, set Prompt, Model Tier, and `agent_mins_est` at the same time. Set Size too, unless a triage rule in this repository gives sizing to the triage agent.
- **Stamp your minutes when your run ends.** Add the minutes your run spent on the issue to `agent_mins`. Add to the value already there, because several runs can share one issue.
- **Write a reflection when your run ends.** Post it as a comment on the issue. Give your run's minutes, say what shipped, compare `agent_mins` with `agent_mins_est`, and say what the next agent should know. The reflections are the record of minutes. If two runs write `agent_mins` at once and one value is lost, rebuild the sum from the reflections.
- **Set Resolution when the issue closes.**
- **Fix any field you find wrong** on any issue you touch. Where a triage rule gives a field to the triage agent, leave that field as it is and name the error in your reflection.
- **Use the reflection until the board exists.** If `gh project list` shows no `All issues` board, or your token lacks the `project` scope, write the field values in the reflection instead. Leave Resolution out until the issue closes. Copy the values to the board once it exists.

These commands find the board and set each kind of field:

```sh
gh project list --owner macanderson --limit 100                      # the board titled "All issues"
gh project view <number> --owner macanderson --format json --jq .id  # the project id
gh project field-list <number> --owner macanderson --format json     # field and option ids
gh project item-add <number> --owner macanderson --url <issue-url> --format json --jq .id   # the item id
gh project item-edit --project-id <project-id> --id <item-id> --field-id <field-id> --text "<prompt>"                     # Prompt
gh project item-edit --project-id <project-id> --id <item-id> --field-id <field-id> --single-select-option-id <option-id>  # Model Tier, Size, Resolution
gh project item-edit --project-id <project-id> --id <item-id> --field-id <field-id> --number 42                          # agent_mins_est, agent_mins
```
