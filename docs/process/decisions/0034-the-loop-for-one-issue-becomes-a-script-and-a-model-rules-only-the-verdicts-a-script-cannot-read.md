---
id: HW-PD-0034
status: draft
status_since: 2026-12-23
summary: "A draft, and not in force. It proposes a script that owns build, verify and rework for one issue in place of hw-iterate. It names the two readings that stay with a model, and the measured run that it waits for."
last_verified: 2026-12-23
title: "The loop for one issue becomes a script, and a model rules only the verdicts a script cannot read"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "The definitions under .claude/agents/ and tools/run/supervise.sh as they stood at fb2a963e2, the ledger of run 20261122-0114, and the owner's ruling of 2026-12-22 that the redivision is staged, in the session that reviewed HW-SPEC-orchestration-architecture"
relations:
  traces_to:
    - HW-PD-0022
    - HW-PD-0031
    - HW-PD-0033
---

# The loop for one issue becomes a script, and a model rules only the verdicts a script cannot read

## Context

**This record is a draft, and nothing obeys it.** The owner ruled on 2026-12-22 that the redivision of the stages is staged. The integrator came first ([HW-PD-0033](0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md)). This record states the second step, and the measurement that it waits for.

[HW-PD-0022](0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md) gives the loop for one issue to an agent, `hw-iterate`. That agent dispatches the builder, writes a checkpoint, reads the disk, dispatches a verifier, and sends each `FAIL` back to the builder. It stops at the third `FAIL`.

**Most of those acts have one right answer.** [HW-PD-0031](0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md) made the verdict a field that says who acts next. A `FAIL` goes to the builder. A `PASS` with a `CASES` line goes to the builder once, and `tools/run/cases-only.sh` decides if a verify follows. A `BLOCKED` waits on `main`. The count to three is a count.

**The agent dies with its parent.** A subagent does not outlive the process that dispatched it. The checkpoints under `handover/`, the drain and the `HANDOVER` verdict exist for that one reason.

## Decision

**The proposal is a script, `tools/run/iterate.sh <run> <issue>`, that owns the loop.** It starts the builder and each verifier as its own `claude -p` process, the way `tools/run/supervise.sh` starts a parent. It reads each verdict block, writes each checkpoint through `run-dir.sh stage`, and routes by the verdict.

**Two readings stay with a model.** The first is the choice to add an attack when the build note shows that the change grew. The second is the choice between a builder and a verifier when the build note already answers a finding. The script asks a model each of those as one question with one file, and acts on a one-word answer.

**This record supersedes HW-PD-0022 when it is accepted, and not before.**

**The gate is one measured run.** A run of 20 merges or more, on the code of HW-PD-0031 to HW-PD-0033, reports three numbers. The first is the rounds for each issue. The second is the share of `hw-iterate` turns that a field of the verdict block decided. The third is the veto rate. The owner rules on this record with those numbers.

## Consequences

A restart of the parent stops no loop, because no loop is a child of the parent. The `HANDOVER` verdict and the drain have no work left for this stage.

A finding goes back to the same builder by `claude -p --resume` with the session of that builder, and not by `SendMessage`. Nothing in this repository has measured a builder that is resumed that way three times.

**Three things this record does not know.** It does not know the share of turns that are mechanical, which is why the gate asks for it. It does not know what a headless builder is refused that a subagent is allowed. It does not know the cost of a model call that starts cold for each of the two readings.
