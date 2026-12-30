---
id: HW-PD-0034
status: current
status_since: 2026-12-30
summary: "A script, tools/run/iterate.sh, owns build, verify and rework for one issue. It starts the builder and each verifier as processes, routes each verdict and stops at the third FAIL. A model answers two one-word questions, and the parent keeps the veto of a PASS."
last_verified: 2026-12-30
title: "The loop for one issue becomes a script, and a model rules only the verdicts a script cannot read"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "The definitions under .claude/agents/ and tools/run/supervise.sh as they stood at fb2a963e2, the ledger of run 20261122-0114, the owner's ruling of 2026-12-22 that the redivision is staged, in the session that reviewed HW-SPEC-orchestration-architecture, the owner's ruling of 2026-12-29 on #2592, HW-EVAL-one-headless-builder-resumed-three-times, and tools/run/iterate.sh as it stood at e2850f318"
relations:
  traces_to:
    - HW-EVAL-the-build-order-as-a-multi-agent-system
    - HW-PD-0031
    - HW-PD-0033
  governs:
    - to: .claude/commands/next-run.md
      verified_revision: sha256:710b59ae77486c1f3e1ab9cbe58a8b181a9c11327bf3605a746abdadcfe5c5b8
    - to: .claude/commands/next.md
      verified_revision: sha256:c9cf183c8fb6f3423b2440aebdbf9aae441320f8217d8e6086563e919ec49077
    - to: tools/run/iterate-fixtures.sh
      verified_revision: sha256:a85571036c26b15b5653da40f634c8627915716b252cba8905fb015b41a7cfa9
    - to: tools/run/iterate.sh
      verified_revision: sha256:3b6916235580fd14244cd74fa3c88b44adbaf5174eb4a158cae149866d7d19be
  supersedes:
    - HW-PD-0022
---

# The loop for one issue becomes a script, and a model rules only the verdicts a script cannot read

## Context

The owner ruled on 2026-12-22 that the redivision of the stages is staged. The integrator came first ([HW-PD-0033](0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md)). This record is the second step.

[HW-PD-0022](0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md) took the loop for one issue away from the parent and gave it to an agent, `hw-iterate`. That agent dispatched the builder, wrote a checkpoint, read the disk, and dispatched a verifier. It sent each `FAIL` back to the builder, and it stopped at the third one.

**Most of those acts have one right answer.** [HW-PD-0031](0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md) made the verdict a field that says who acts next. A `FAIL` goes to the builder. A `PASS` with a `CASES` line goes to the builder once, and `tools/run/cases-only.sh` decides if a verify follows. A `BLOCKED` waits on `main`. The count to three is a count.

**The agent died with its parent.** A subagent does not outlive the process that dispatched it. So each restart of the parent stopped every loop, and a fresh builder took the rework of the old one.

**The owner accepted this record before the run that it asked for.** The draft waited for one measured run of 20 merges or more. On 2026-12-29 the owner told the session to build the scripted loop, and [the ruling on #2592](https://github.com/headwater-ai/headwater/issues/2592) states what was known then. The rounds for each issue were measured. The veto rate was not read. **The share of the turns of `hw-iterate` that a field of the verdict decided is still not measured.** No figure in this record stands in for it.

## Decision

**A script, `tools/run/iterate.sh`, owns build, verify and rework for one issue.** It starts the builder and each verifier as its own `claude -p` process, the way `tools/run/supervise.sh` starts a parent. It runs the gate, pushes the branch and opens the pull request. It waits for CI, reads each verdict block, and writes each checkpoint through `run-dir.sh stage`. Then it does the one act that the verdict has. Its header states each act and each limit.

**One builder and a fresh verifier for each round.** A finding goes back to the session of the same builder with `claude -p --resume`, because a second builder throws away a settled design. The builder never starts its own verifier. That verifier would not be independent of the agent whose work it checks. The loop stops at the third `FAIL` of one slice of an issue, and a veto of the parent counts toward the three.

**Two readings stay with a model.** The first is the choice to add an attack after the first build, when the change grew. The second is the choice between a builder and a verifier when the build note already answers a finding. The script asks each one as one question with one file, and it acts on a one-word answer.

**The parent keeps the merge ruling and the veto of a `PASS`.** It rules from the report of the loop, from `build.md` and from `verify-report.md`. It never runs `git show` or `git diff` against a build branch. The script never merges, never adds to the integrator queue, and never moves a card of the board.

**A person sets the permission mode of a loop.** The script has no default, and it refuses a bypass of every check. No definition and no document of this repository gives the mode a value. A refusal that the harness reports stops the loop, and the owner rules on it. A refusal by a hook of this repository does not, because it tells the agent to correct its call.

**This record supersedes HW-PD-0022.** The definition of `hw-iterate` is removed.

## Consequences

A restart of the parent stops no loop, because no loop is a child of the parent. A loop writes no `HANDOVER`, and a drain does not wait for the loop of an issue. It waits for the loop of the run lessons, because no checkpoint names that one.

[One experiment](../evaluations/one-headless-builder-resumed-three-times.md) answers two questions that the draft left open. It resumed one headless builder three times, and each resume read its whole context from a one-hour cache. The harness refused that builder nothing. It was one session on a toy, and that evaluation states what it does not show.

**No loop had run against the real board when this record came into force.** The fixtures of the script use a stub for `claude`, for `gh` and for the push. The first live run is the act of the parent, with a mode that the owner chooses.

**Two costs stay.** The script makes two worktrees for each slice of an issue, and nothing retires them ([HW-OBL-0248](../obligations/0248-nothing-retires-a-merged-agent-worktree-and-the-disk-floor-reads-only-the-cargo-pool.md)). A headless process reads `.claude/` from its own worktree, and a subagent of the parent reads it from the main checkout. So a run has two sources of definitions when the main checkout is behind `main`.

HW-PD-0022 set a target of three parent wakes or fewer for each merged issue, and that target stands. This record is reopened when a run of 20 merges or more misses that target. It is also reopened when such a run has more rounds for each issue than the runs with `hw-iterate` had.
