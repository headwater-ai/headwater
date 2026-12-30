---
id: HW-PD-0035
status: draft
status_since: 2026-12-23
summary: "A draft, and not in force. It proposes a script that owns the loop of a run and calls a model once for each ruling, with no session that lasts. It waits for HW-PD-0034 and for the veto rate."
last_verified: 2026-12-23
title: "The parent becomes a judge that holds no run state, and each stage is its own process"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "The definitions under .claude/agents/ and tools/run/supervise.sh as they stood at fb2a963e2, the ledger of run 20261122-0114, and the owner's ruling of 2026-12-22 that the redivision is staged, in the session that reviewed HW-SPEC-orchestration-architecture"
relations:
  traces_to:
    - HW-PD-0023
    - HW-PD-0004
    - HW-PD-0006
    - HW-PD-0031
    - HW-PD-0034
---

# The parent becomes a judge that holds no run state, and each stage is its own process

## Context

**This record is a draft, and nothing obeys it.** It states the third step of the staged redivision that the owner ruled on 2026-12-22. It waits for the step before it, HW-PD-0034.

**Added 2026-12-30: the owner accepted the direction and not this record.** The ruling of 2026-12-29 on [#2593](https://github.com/headwater-ai/headwater/issues/2593) accepts a parent that a script calls only for rulings. It does not accept the record as drafted. HW-PD-0034 is in force. The measurement of the scripted loop, which this record waits for, does not exist yet. No issue builds the stateless parent.

**The parent is one long session.** It reads its whole context again on every call. [HW-PD-0023](0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) restarts it when a call passes 130k tokens or the session reaches four merges. Each restart drains the run to zero first, because every child dies with the parent.

**Most turns of the parent are not rulings.** The parent fills slots, runs `run-dir.sh accept`, and dispatches the stage that a report names. `tools/run/run-dir.sh` already prints the next act for each of those. The rulings are few: a merge or a veto on a `PASS`, the kind of a refusal, a stop, and a stale note.

Run `20261122-0114` merged 46 pull requests, and the weekly plan usage rose from 5% to 75% over it. No reading separates the parent's share of that from the share of its stages.

## Decision

**The proposal is a script that owns the loop of a run.** It fills the slots with `run-dir.sh pick` and `run-dir.sh next`, and it starts each stage as its own process. It runs `tools/run/integrate.sh next` in the background. [HW-PD-0004](0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) keeps the claims as they are.

**A model rules, and holds nothing between rulings.** For each ruling, the script starts one `claude -p` call. The call gets the doctrine, the verdict block, the notes that the block names, and the last five lines of the ledger. It answers in a fixed block, and the script acts on it. The value rule and the veto stay with that call.

**This record supersedes HW-PD-0023 when it is accepted, and it amends [HW-PD-0006](0006-the-entrypoint-keeps-its-name-and-becomes-a-resumable-run.md).** `/next-run` stays the name that the owner types.

**The gate is two readings.** The first is a measured run of HW-PD-0034, with the cost of the parent read apart from the cost of its stages. The second is the veto rate that HW-PD-0031 counts. A rate under the threshold of that record opens a different question first: if a model rules a `PASS` at all.

## Consequences

No session of the parent grows, so nothing restarts and nothing drains. `tools/run/supervise.sh` has no work left.

**The cost is what a long session knows that no file holds.** A parent that reads forty reports sees that three of them failed the same way. A call that reads one report and five ledger lines does not. The lessons file and the product owner's pass are what remain of that, and this record does not show that they are enough.

**The owner's seat changes.** An interactive session of the owner watches a run and answers its questions. It is not the process that the run lives in. A question for the owner then needs a place to wait, and the run's `decisions.md` is the one that exists.
