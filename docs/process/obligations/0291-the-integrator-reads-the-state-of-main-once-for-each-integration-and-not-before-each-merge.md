---
id: HW-OBL-0291
status: current
status_since: 2026-12-26
summary: "A product-owner APPLY line asks integrate.sh to read CI on main before every merge and to stop on red. HW-PD-0033 rules one read for each integration, so the line waits on a ruling."
last_verified: 2026-12-26
title: "The integrator reads the state of main once for each integration and not before each merge"
waiting_on: ruling
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  traces_to: [HW-PD-0030, HW-PD-0033]
---

# The integrator reads the state of main once for each integration and not before each merge

## Context

Run `20261223-0201` ended with 35 intake lines that the product owner ruled `APPLY`. This record holds the one line that the run-lessons build could not apply, because its remedy changes a decision record.

The line is about the merge of two pull requests that each passed CI alone. #2452 and #2485 merged in turn, and `main` then failed at `26fdd3f80`. No merge queue tests two heads together ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)). The push run on `main` tests each merge, and its result comes after the merge.

The remedy in the line is that the integrator runs `integrate.sh main` before every merge, and that a red `MAIN:` line stops the merges after it. [HW-PD-0033](../decisions/0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md) rules that `integrate.sh next` reads CI on `main` once. The function `next_step` in `tools/run/integrate.sh` does that. It writes the reading to its state directory at the first call, and no later call of the same integration reads `main` again. Checked at `d44763638`.

## Obligation

Rule whether the integrator reads `main` before each merge. A builder needs three answers:

1. **Which merge can pass a red `main`.** The pull request that repairs `main` must merge while `main` is red. A stop with no exception blocks the repair.
2. **What an unfinished run on `main` means.** Each merge starts a new run on `main`. A merge that waits for that run to end adds the length of a CI run to each integration.
3. **What a stop leaves behind.** `next` answers a merge call before it takes the next ruling. A stop inside that answer must leave no `pending` file, because the next integrator waits on the pull request that the file names.

## Discharge

One of two events discharges this record. In the first, a decision record supersedes the ruling of HW-PD-0033 on this point, and `tools/run/integrate.sh` and `.claude/agents/hw-integrate.md` do what it states. In the second, a ruling keeps one read for each integration, and a dated note here names that ruling.
