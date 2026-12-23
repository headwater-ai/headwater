---
id: HW-PD-0030
status: current
status_since: 2026-12-17
summary: "There is no merge queue. The integrator squash-merges a ruled head once each required check of the ruleset has a success on that commit. A skip or a pending run is not a success. A red main is fixed forward."
last_verified: 2026-12-23
title: "Merges are direct squash merges of a head whose required checks passed, with no merge queue"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  supersedes:
    - HW-PD-0020
  governs:
    - tools/run/integrate.sh
    - tools/run/integrate-fixtures.sh
    - tools/run/ci-done.sh
    - tools/run/ci-done-fixtures.sh
    - .github/workflows/ci.yml
---

# Merges are direct squash merges of a head whose required checks passed, with no merge queue

## Context

[HW-PD-0020](0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md) sent every merge through the GitHub merge queue. The queue tested a group of up to five pull requests on a temporary branch, and it landed one squash commit for each pull request.

On the night of 2026-12-16 to 2026-12-17, the queue ejected six times. It caught no real interaction between two pull requests. These were the causes:

- two 90-minute check timeouts, from contention for the runners.
- one `sccache` startup failure.
- two 5-second test timeouts in the VS Code client.
- one conflict on a derived file.

Nothing merged from 03:08 to 05:48 UTC+10. On 2026-12-17 the owner wrote, in reply to the question whether the merge queue is still necessary: "I'm happy to risk occasional breaks. Do it now, the current throughout is abysmal". The parent removed the `merge_queue` rule from the ruleset at about 05:55 UTC+10 on that day, and it then squash-merged six pull requests directly. [#2478](https://github.com/headwater-ai/headwater/issues/2478) records the ruling and the evidence. [HW-PD-0029](0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md) removed the `merge_group` trigger from CI and the merge group from the router.

A direct merge has a gap that the queue did not have. A required job whose `if:` skips it reports a success to GitHub. For a branch of this repository, the `pull_request` run skips `Engine tests` and `headwater check (advisory)`, because the `push` run of the same commit gives the verdict. On 2026-12-17, `tools/run/ci-done.sh` counted a skipped check as a pass. So a reading of `ci-done.sh` alone could be green before the `push` run had tested the head.

## Decision

**There is no merge queue.** The `Protect main` ruleset (id 20627391) has these rules on 2026-12-17:

| rule | parameters |
|---|---|
| `deletion` | none |
| `non_fast_forward` | none |
| `pull_request` | squash is the only merge method, and no review is required |
| `required_status_checks` | the contexts `Engine tests`, `headwater check (advisory)` and `Recorder confinement (hosted)`, with `strict_required_status_checks_policy` set to `false` |
| `required_linear_history` | none |

**The integrator merges each ruled pull request itself, once its head is ready.** It runs `sh tools/run/integrate.sh ready <PR> <sha>` on the head that the parent ruled. A head is ready when `ci-done.sh` reads it green. Each context that the ruleset requires must also have a completed check run concluded `success` on that commit. The script reads the contexts from the ruleset each time, and no list of them is written in the script. A required context that is pending, that has only skipped runs, or that has no run yet is not ready. Then the integrator runs `gh pr merge <PR> --squash --match-head-commit <sha>`. After that, `sh tools/run/integrate.sh settle` waits until GitHub reads the pull request merged. The integrator merges in the order of the footprints.

**A conflicting or red head goes back.** When GitHub reads the pull request as not mergeable, `ready` prints `CONFLICTING`, and the pull request goes back to its builder. The builder merges `origin/main` into the branch and pushes. When CI on the head is red, `ready` prints `RED`. In both cases the parent rules again. No integrator merges `origin/main` into a branch.

**A red `main` is fixed forward by a pull request.** The integrator reports a red `main` on its `MAIN:` line. The parent then dispatches the next iteration with the fix first. The builder of that iteration opens a separate fix-forward pull request from `origin/main`, apart from the branch of its issue. The parent rules that pull request ahead of all other merges. The parent can also open the fix itself. Nothing tests two pull requests together before they merge, so a break of this kind is the risk that the owner accepted.

**To turn the queue on again, the owner rules each of these steps:**

1. Add a `merge_queue` rule to the `Protect main` ruleset with these parameters: `merge_method` `SQUASH`, `grouping_strategy` `ALLGREEN`, `max_entries_to_build` 5, `min_entries_to_merge` 1, `min_entries_to_merge_wait_minutes` 5, `max_entries_to_merge` 5, `check_response_timeout_minutes` 90.
2. In `.github/workflows/ci.yml`, add `merge_group: types: [checks_requested]` to the `on:` block again, and add `'!gh-readonly-queue/**'` to the branches of the `push` trigger again. The `if:` and `runs-on:` expressions of the jobs still name `merge_group`, so they need no change.
3. Restore `tools/run/queue-done.sh` and `tools/run/queue-done-fixtures.sh` from the parent of the commit that merged this record. Put the queue wait back into `integrate.sh settle`, and put the fixtures back into the suite lists that named them.
4. Write a process decision that supersedes this one, and restore the router's merge-group case that [HW-PD-0029](0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md) removed.

## Consequences

`tools/run/queue-done.sh` and its fixtures are deleted. `integrate.sh` has a `ready` verb, and `settle` waits on the merge. `tools/run/integrate-fixtures.sh` holds the case that this record exists for. A head whose required jobs have only skipped runs is not ready. Since 2026-12-22, `ci-done.sh` also refuses to read such a head as finished, because the default run of `tools/run/pre-pr.sh` leaves the workspace suite to CI.

The `if:` and `runs-on:` expressions in `ci.yml` keep the term `merge_group`. With no trigger they have no effect, and they keep the path back short. A fixture of the recorder job holds one of those expressions as an exact string.

Nothing now tests the composition of two pull requests before a merge. The `push` run on `main` is the first test of the merged tree. A derived file that two branches change can merge wrong without a conflict, and the `headwater` job on `main` then fails its projection step. A red `main` is the signal, and the fix-forward rule above is the remedy.

**Amended 2026-12-22: the ruleset requires two checks.** The owner took the recorder and campaign suites out of CI, as [HW-DR-0112](../../decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) records. The job `Recorder confinement (hosted)` ran those two suites and nothing else, so it is deleted. The table above states the ruleset of 2026-12-17. The change that deletes the job merges only after the owner's session removes that context from the ruleset. The required contexts are then `Engine tests` and `headwater check (advisory)`. `integrate.sh` and `ci-done.sh` read the contexts from the ruleset, so they need no change. The fixture that held an expression of the recorder job as an exact string is deleted with the job.

**Amended 2026-12-23: `ready` waits on what the ruleset requires and on nothing else.** On PR #2606, both required checks were green and `ready` waited 7 more minutes for `Engine tests (Windows)`, which no rule requires. The owner ordered a shorter wait before a merge ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). `integrate.sh ready` now reads CI with `ci-done.sh --required`. In that mode, a workflow run in progress holds a head only in these cases:

- A required context has no completed check run, or has only skipped runs.
- The run is a run of a workflow that owns a check run that a required context names. A workflow owns a check run through the check suite of one of its runs on the commit.
- The run has no check suite that the script can read.

The script prints each run and each check that it does not wait on. A run or a check that has completed red is still `RED`, required or not. Each required context still needs a completed check run concluded `success` on the commit. `ci-done.sh` without the flag is unchanged, so a verifier and the `MAIN:` line still wait on every run. A merge can thus land before the Windows tests of its head finish. [HW-PD-0036](0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) states what a release requires of the runs that a merge does not wait on.

**Amended 2026-12-23: the `push` run on `main` is the first run of four suites.** `tools/ci/merge-gate.sh` skips four suites of the `headwater` job on a branch push and on a pull request, as [HW-PD-0015](0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md) records. So the run on `main` is more than the first test of the merged tree. It is also the first run of those suites on the change. One pull request alone can thus turn `main` red, on a suite that its own checks never ran. The fix-forward rule above is the remedy. The two required contexts and their names do not change.

**Amended 2026-12-23: a green required check can mean that the merge gate found no path of its run set.** The gate now reads the paths of a change, as [HW-PD-0015](0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md) records. A branch push can name no path of the engine run set. Every step of `Engine tests` after its gate step then skips, and the check is a success. The job is not skipped, so the rule above still holds: a skipped check is not a success. The step summary of the gate says that no engine test ran. The `push` run on `main` is then the first run of the engine tests on that change. A change to a document alone can thus turn `main` red on an engine test that reads the corpus. The fix-forward rule above is the remedy.

This record opens again when two merged pull requests interact and turn `main` red more than once in a week. It also opens again when the owner rules that the queue comes back.
