---
id: HW-PD-0033
status: current
status_since: 2026-12-23
summary: "`integrate.sh next` runs every step of integration and stops at the merge call. That call stays with the agent, because a refusal there is the owner's to lift. The adjudicator names the verifier's attacks on an ATTACKS line."
last_verified: 2026-12-23
title: "Integration is one verb that stops at the merge call, and the adjudicator names the attacks"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "The definition of hw-integrate and the header of tools/run/integrate.sh as they stood at fb2a963e2, and the plan the owner approved on 2026-12-22 in the session that reviewed HW-SPEC-orchestration-architecture"
relations:
  governs:
    - to: tools/run/integrate.sh
      verified_revision: sha256:67b5116d31749b55e8ffe42cffcd7c1d6ee9520fcb93149f047384b11e27b34e
    - to: .claude/agents/hw-integrate.md
      verified_revision: sha256:4eacf61d18730a1fb409a4e1da13871dc0cdbd3be0f4626750507f9e8e4fa89d
    - to: .claude/agents/hw-adjudicate.md
      verified_revision: sha256:65e3160aa18f1f8e30afcd4f188c10ad119ea27ac13c9fa7ce9122a8d325d356
  traces_to:
    - HW-PD-0003
    - HW-PD-0030
    - HW-PD-0002
---

# Integration is one verb that stops at the merge call, and the adjudicator names the attacks

## Context

**The integrator typed a fixed sequence.** For each pull request, `hw-integrate` ran `check`, `ready`, the merge call and `settle` of `tools/run/integrate.sh`, and then composed one ledger line by hand. It ordered the pull requests by footprint and read the claims to do it. Each of those steps has one right answer, and the definition spent 11,268 bytes on telling a model how to reach it. [HW-PD-0003](0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) keeps the stage below the parent, and nothing in that ruling needs the stage to be a judgment.

**One step is not a script's to take.** The harness's permission classifier reads `gh pr merge` by its text. The header of `integrate.sh` states that a refusal there is the owner's to lift and never a script's to route around. The owner has not ruled on an allow rule for that command.

**The stage that chose the attacks was not the stage that knew the change.** `hw-iterate` chose the verifier's attacks from the adjudication note. `hw-adjudicate` had just read the issue, the contract and the decisive fixture, and it named none.

## Decision

**Integration is one verb, called again.** `tools/run/integrate.sh next <run>` reads CI on `main` once. It then takes each ruling of `run-dir.sh integrations`, with the widest footprint first, and never a pull request whose footprint another issue still claims. It checks the head and the clauses, waits until the head is ready, and stops.

**It stops at the merge call, and the agent makes that call.** The verb prints the command on a `MERGE:` line and makes no merge call of its own. `hw-integrate` runs that line once and calls the verb again. The verb then settles the merge, writes the ledger line and goes on to the next ruling. When no ruling is left, it prints the block that is the report.

**A refusal ends the merging of that integrator.** `next <run> refused` records the command for the owner on a `LEFT:` line. Each ruling after it is a `LEFT:` line that says it was not tried.

**The verb reads the queue at every call.** A ruling that the parent appends while an integrator is live needs no message.

**The four verbs that the old definition named stay as they are.** `main`, `check`, `ready` and `settle` print what they printed, and `next` runs them.

**The adjudicator names the attacks.** The block of `hw-adjudicate` gains an `ATTACKS:` line, and `run-dir.sh accept` carries it into the dispatch of `hw-iterate`. `hw-iterate` adds an attack when the build note shows that the change grew. It chooses them all when its dispatch names none.

**The builder comments on an issue that the work found wrong.** The integrator did that before, from notes that it does not read now.

## Consequences

The definition of `hw-integrate` is 6,232 bytes. Its turns for one pull request are one call of the verb, the merge call, and one more call of the verb. A wait that reaches its cap adds one call.

The rules that the old definition asked a model to keep are cases of `tools/run/integrate-fixtures.sh`. They are the order, a head that moved, and a body that accounts for no clause. They are also a `merge-refs` title that closes an issue, and a merge call that did not take.

**The stage is still an agent, for one reason.** With an owner's allow rule for `gh pr merge <PR> --squash --match-head-commit <sha>`, the verb could make the call, and the parent could run it in the background with no dispatch. This record does not decide that. It leaves the verb one line short of it.

**Two limits.** The verb keeps its state in `<run>/integrating/`. An integrator that dies leaves that directory, and the next one resumes from it. It starts again when the directory is an hour old and holds no merge call. A verifier now runs attacks that were chosen before the code existed, so the attacks that `hw-iterate` adds from the build note are the correction.

**The number this decision answers to is the turns of an integrator for each merge.** The next run that merges 20 issues or more reports it from the session logs.
