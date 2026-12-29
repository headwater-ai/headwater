---
id: HW-PD-0032
status: current
status_since: 2026-12-22
summary: "The parent adjudicates two issues before a slot is free, and takes the one whose footprint is unclaimed. The verify slot of an issue stays in the pool until its loop reports, which measured 41 s against 212 s."
last_verified: 2026-12-22
title: "Two issues are adjudicated ahead of a slot, and a verify slot is kept for the life of its loop"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "Two builds through tools/hw-cargo in one slot on 2026-12-23, timed by the session that wrote this record, the header of tools/hw-cargo, and the plan the owner approved on 2026-12-22 in the session that reviewed HW-SPEC-orchestration-architecture"
relations:
  governs:
    - to: tools/run/run-dir.sh
      verified_revision: sha256:629619b664c1fc1e8c383fcc1e91b528d69a59130f909ed54f7dfeef47dcfb0b
    - to: tools/run/verify-setup.sh
      verified_revision: sha256:8d5b35ec17a9e6ae44207f91676bf8af90f2dfd3becb99d7aaaaf8653ca52dba
    - to: .claude/agents/hw-verify.md
      verified_revision: sha256:883fb875228af0e9c818436ce7b544d5218c824aa797f399a0ccbb5d9adb6f59
  traces_to:
    - HW-PD-0002
    - HW-PD-0004
    - HW-PD-0022
---

# Two issues are adjudicated ahead of a slot, and a verify slot is kept for the life of its loop

## Context

Two waits in a build-order run buy nothing.

**A slot stands empty for the length of an adjudication.** The parent dispatched `hw-adjudicate` only when a slot was free. So each merge left one slot with no builder until the next adjudication reported. No run has measured that wait.

**Each verifier built from nothing.** A verifier removed `target-verify-<N>` when it reported, because one such target is 10-13 GB. So the verifier of each later round compiled every third-party crate again. On 2026-12-23, the engine and the tests of one crate took 212 s in an empty slot. The same two builds took 41 s in a slot that another worktree had built in. `tools/hw-cargo` rebuilds each workspace crate when the worktree of a slot changes, and it keeps the third-party crates.

The parent also took issues in queue order alone. An issue whose footprint another issue holds starts a builder that waits on that claim.

## Decision

**The parent keeps two adjudicated issues ahead of its slots, and no more.** `run-dir.sh hold` records a `BUILD` report that no slot is free for. It writes the `adjudicated` checkpoint, it claims nothing, and it records the commit of `main` at that moment. Two is the limit because a note goes stale as `main` moves.

**A free slot takes the held issue that collides with nothing.** `run-dir.sh pick` prints the first held issue, in queue order, whose footprint no live claim holds. When each held issue touches a claimed artifact, it prints the first in the queue and a `WAITS:` line.

**A note that `main` moved under is not built from.** `run-dir.sh accept` reads the commits that `origin/main` took under the footprint after the hold. When there is one, it prints `STALE-NOTE` and dispatches nothing. The parent then dispatches `hw-adjudicate` for the issue again, with the old note.

**The verify slot of an issue is removed once, by `hw-iterate`, before it reports.** No verifier removes it.

Since 2026-12-30, `tools/run/iterate.sh` is the actor that removes the slot, and no `hw-iterate` exists ([HW-PD-0034](0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md)). A loop that is killed before it ends leaves its slot, as the third limit below says of the agent.

## Consequences

A slot that a merge frees starts a builder in the same turn of the parent.

A rework round costs about three minutes less of build. A live issue holds one verify target in the pool from its first verify to its report. At a width of three that is three targets, 30-39 GB at the stated size. The 40G floor and the trim of `tools/hw-cargo` are unchanged, so a full pool still stops a verify and never fills the volume.

**Three limits.** `pick` matches a claim by the name of the artifact, as `claim` does, so a directory and a file inside it read as disjoint. `accept` reads `origin/main` as the main checkout last fetched it, so a commit that no fetch has seen is not counted. An `hw-iterate` that dies before it reports leaves its slot, and the trim removes it when the volume is under the prune threshold.

A held issue is a checkpoint with no claim. `run-dir.sh resume` prints it as `held`, and `next` hands it to nobody else.

**The number this decision answers to is the time from a merge to the next builder dispatch.** The next run that merges 20 issues or more reports it, with the count of `STALE-NOTE` lines beside it.
