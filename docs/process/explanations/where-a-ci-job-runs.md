---
id: HW-PEXP-where-a-ci-job-runs
status: current
status_since: 2026-09-27
summary: "The build job of a push can use the self-hosted pool when CI_RUNNER opts in and the pool has room. Engine tests always runs hosted. A pull request from a fork runs on a hosted runner, and one from a branch here is skipped."
last_verified: 2026-12-16
title: "Where a CI job runs"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the eight process decisions it draws on, and `ci.yml`"
relations:
  draws_on:
    - to: HW-PD-0013
    - to: HW-PD-0014
    - to: HW-PD-0015
    - to: HW-PD-0016
    - to: HW-PD-0017
    - to: HW-PD-0029
    - to: HW-PD-0019
    - to: HW-PD-0030
    - to: HW-PD-0037
---

# Where a CI job runs

## Scope

This page states how `.github/workflows/ci.yml` chooses a runner for each job of one run, and which runs it cancels. It is for a contributor who reads a CI result and wants to know where the job ran and why. It states no new rule. Each fact comes from one of the eight process decisions that it draws on, or from `ci.yml` itself. Where this page and `ci.yml` disagree, `ci.yml` is correct and this page is stale.

The runner containers are out of scope. They are provisioned outside this repository ([HW-PD-0019](../decisions/0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md)).

## How it works

A run has six jobs: `route`, `engine`, `build`, `headwater`, `site` and `verdict`. `build`, `headwater` and `site` hold the steps of the check `headwater check (advisory)`, and `verdict` carries its name ([HW-PD-0037](../decisions/0037-the-required-check-headwater-check-advisory-is-a-verdict-over-the-jobs-that-hold-its-steps-and-one-engine-binary-of-the-run-serves-them.md)). The workflow starts on a push to any branch and on a pull request. The merge queue and its `merge_group` trigger were removed on 2026-12-17 ([HW-PD-0029](../decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md), [HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)).

1. **`route` measures the pool.** It always runs on `ubuntu-latest`. For any event other than a push, it outputs `overflow=true`. For a push, it counts the queued and running jobs that ask for the `headwater` label. When no job waits, and the running jobs plus the one `build` job of this run fit in `CI_SELF_HOSTED_SLOTS`, it outputs `overflow=false`. Otherwise it outputs `overflow=true`. It keeps no slot free. The default pool size is 3, so a push starts self-hosted while two jobs run. It also outputs `routed_at`, the time of the route, and the last step of `build`, of `headwater` and of `site` reports the time since then. Two errors are possible. When the script sees an error, it outputs `overflow=false`. A failed API call and a `CI_SELF_HOSTED_SLOTS` that is not a count are errors of this type. When the step fails in a way that the script cannot see, or passes its limit of two minutes, the output is empty. In both cases the run routes by `CI_RUNNER` alone. The router never fails the run ([HW-PD-0029](../decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md)).
2. **The job-level `if:` removes a duplicate run.** `engine` and the four jobs of the advisory check skip the `pull_request` run for a branch of this repository, because the `push` run on the same commit already gives the result. A pull request from a fork keeps its run ([HW-PD-0015](../decisions/0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md)).
3. **`runs-on` chooses the runner.** `engine`, `headwater`, `site` and `verdict` always run on `ubuntu-latest`. For `build`, the expression reads the event. The job gets the labels in `vars.CI_RUNNER` only when three conditions are true. The event is a `push`, the router did not output `overflow=true`, and `CI_RUNNER` is set. In every other case the job gets `ubuntu-latest` ([HW-PD-0013](../decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md), [HW-PD-0016](../decisions/0016-ci-runner-is-an-opt-in-that-only-a-push-or-a-merge-group-reads-and-an-unset-value-falls-back-to-ubuntu-latest.md)).
4. **A newer run cancels an older one on the same ref.** The concurrency group is the workflow and `github.ref`. A newer run cancels the older run on every ref except `refs/heads/main`. On `main`, every run completes ([HW-PD-0017](../decisions/0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md)).

The table gives the result for each case.

| event | `CI_RUNNER` | router output | runner of `build` (every other job is always `ubuntu-latest`) |
|---|---|---|---|
| push to any branch | set | `overflow=false` or empty | the labels in `CI_RUNNER` |
| push to any branch | set | `overflow=true` | `ubuntu-latest` |
| push to any branch | not set | any | `ubuntu-latest` |
| pull request from a branch of this repository | any | any | skipped, and the push run answers |
| pull request from a fork | any | any | `ubuntu-latest`, after a maintainer approves the run |

A step that must act differently on the two runners reads `runner.environment`. No self-hosted job gets `engine/target` from an earlier job ([HW-PD-0019](../decisions/0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md)).

To find which runner a push uses today, run `gh variable list` and read `CI_RUNNER`.

## Why it is this way

Each record below holds the reasons for one part of the design. This page does not repeat them.

- Only the event decides eligibility, so no field that the author of a pull request can change reaches `runs-on` ([HW-PD-0013](../decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md)).
- The approval setting for outside contributors is the boundary against a fork, and no expression in `ci.yml` is ([HW-PD-0014](../decisions/0014-the-boundary-against-a-fork-is-the-approval-of-outside-runs-and-a-person-reads-a-github-diff-before-approving-one.md)).
- A condition may take work away and never grant it ([HW-PD-0015](../decisions/0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md)).
- The self-hosted pool is an opt-in, and the default is a hosted runner ([HW-PD-0016](../decisions/0016-ci-runner-is-an-opt-in-that-only-a-push-or-a-merge-group-reads-and-an-unset-value-falls-back-to-ubuntu-latest.md)).
- Runs on `main` never cancel, because each merge needs its own result ([HW-PD-0017](../decisions/0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md)).
- `Engine tests` always runs hosted, and the router can send the `build` job away from a full pool and never fails a run ([HW-PD-0029](../decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md)).
- Only actions from the `actions` organization run, and no job carries build state to the next ([HW-PD-0019](../decisions/0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md)).
- There is no merge queue. A pull request merges once each required check has a success on its head. The run on `main` is the first test of the merged tree ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)).

When one of these records is superseded or withdrawn, `headwater check` reports this page through its `draws_on` edge, and this page must change with it.
