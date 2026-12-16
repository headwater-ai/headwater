---
id: HW-PD-0020
status: current
status_since: 2026-09-27
summary: "The integrator hands each ruled pull request to the GitHub merge queue. The queue tests up to five at once on the group tip, and lands one squash commit per pull request."
last_verified: 2026-12-16
title: "Merges go through the GitHub merge queue, one squash commit per pull request"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:448e7b19eefa7fd0d2922e47904568474492759fa04e2e10dbd53b843b42eba8
    - to: tools/run/queue-done.sh
      verified_revision: sha256:8f78819c2ec10471c380efa02b1804325f7b91f1ae43c486f7117a6277183858
    - to: tools/run/queue-done-fixtures.sh
      verified_revision: sha256:9459b2ec8d08c14798a30e70b1a9a1bf85a32eaf3d2ee2a11dcc3c692cd56ada
---

# Merges go through the GitHub merge queue, one squash commit per pull request

## Context

On 2026-09-27 the owner gave this direction: "Make the necessary config changes then implement merge queue." The direction has three parts. Merges go through GitHub's merge queue. Each pull request lands as one squash commit. No commit carries several issues.

Before this record, the integrator merged one pull request at a time. The `Protect main` ruleset sets `strict_required_status_checks_policy` to `true`, so a pull request whose head did not contain the tip of `main` could not merge. Each merge therefore put every other ruled pull request behind `main`. The integrator merged `origin/main` into each branch by hand, rebuilt, regenerated, pushed, and waited for a full CI run again. With four rulings in the queue, the last one waited for four CI runs that tested nothing new about it.

Earlier in run `20260927-0443`, pull request #1211 tried a batch branch. It merged four ruled pull requests into one branch, regenerated once at the tip, and landed the four as one squash commit. That saved the CI runs. It also put four issues into one commit on `main`, and the owner ruled against that.

## Decision

**Every merge goes through the merge queue.** The integrator takes every pull request that the parent ruled MERGE. For each one, it runs `gh pr merge <PR> --squash --match-head-commit <sha>`, which adds the pull request to the queue. Then it waits with `sh tools/run/wait-for.sh 'sh tools/run/queue-done.sh <PR>'` until the pull request lands or the queue ejects it.

**The queue tests a group on the group tip, and it lands one squash commit for each pull request.** GitHub builds a temporary branch under `gh-readonly-queue/main/` from `main` and the queued pull requests, in queue order. CI runs on the `merge_group` event against the tip of that branch. When the two required checks pass, each pull request in the group lands as its own squash commit.

**An ejection is reported, and nothing enqueues it again.** The integrator reports an ejected pull request with the reason that `queue-done.sh` prints, which names the failing check or the conflict. A new attempt is a new ruling, and the parent makes it.

**A branch that is only behind `main` is not brought current by hand.** The queue tests the composition, so the strict up-to-date rule has no work left to do. The ruleset drops it. The integrator merges `origin/main` into a branch only when the queue reports a conflict. GitHub merges with no custom merge driver, so it can write a derived artifact wrong. That artifact fails the projection step of the `headwater` job on the group tip, and the queue ejects the pull request.

**The integrator enqueues every ruled pull request together, and the queue groups them.** Until #1273 every pull request that added a document moved the measured figures on three pages under `site/`, and each page was declared `-merge`. So each queue entry conflicted with the entry before it, and a parent ruled that the integrator enqueue one at a time. [HW-DR-0097](../../decisions/0097-a-figure-on-a-hand-built-page-is-measured-when-the-site-is-published-and-the-committed-page-carries-none.md) moved the figures out of the committed pages, so no shared derived file moves between two such pull requests.

**The batch branch of #1211 is retired.** No integrator merges several pull requests into one branch again.

**The parent applies the ruleset after this record merges.** This record states the settings, and nothing in this change applies them. The `Protect main` ruleset gets one new rule, `merge_queue`, with these parameters:

| parameter | value |
|---|---|
| `merge_method` | `SQUASH` |
| `grouping_strategy` | `ALLGREEN` |
| `max_entries_to_build` | 5 |
| `min_entries_to_merge` | 1 |
| `min_entries_to_merge_wait_minutes` | 5 |
| `max_entries_to_merge` | 5 |
| `check_response_timeout_minutes` | 90 |

The `required_status_checks` rule stays as it is, with one change: `strict_required_status_checks_policy` becomes `false`. The two required contexts stay `Engine tests` and `headwater check (advisory)`.

## Consequences

`.github/workflows/ci.yml` runs on `merge_group` with the type `checks_requested`. Both required jobs run on that event under the same names, so the queue always gets the two checks that it waits for. A `merge_group` ref is built from branches of this repository that a person with write access queued. So the workflow trusts it as it trusts a `push`, and the job can use the self-hosted runner. The `route` job runs on `merge_group` too, and it measures the pool as it does for a `push`. Two jobs that are not required checks do not always run on that event. The `deploy` job runs only on a push to `main`. The `recorder` job runs only when `CI_RUNNER` opts the run in and `route` did not move the run to a hosted runner. So the queue waits on no job that the event skips. The queue branches are excluded from the `push` trigger, so one queued commit starts one run.

**Amended 2026-12-07: a `push` keeps one self-hosted slot for merge groups, and a `merge_group` run keeps none.** The owner ruled on [#2313](https://github.com/headwater-ai/headwater/issues/2313) to keep one self-hosted slot free for merge groups. A `push` now routes self-hosted only when its two jobs plus that slot fit the pool, and a `merge_group` run keeps no slot ([HW-PD-0018](0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md)). The paragraph above states the rule before that ruling. The record is not superseded, and the other clauses do not change.

**Amended 2026-12-16: the `recorder` job runs on every merge group ([#2447](https://github.com/headwater-ai/headwater/issues/2447)).** The recorder's and the campaign's cases left the `headwater` job. The `recorder` job now runs them on a hosted runner, whatever `route` measures. It runs in every `push`, `merge_group` and `pull_request` run, of any origin. The owner ruled on 2026-12-16 to make `Recorder confinement (hosted)` a required check. When the `Protect main` ruleset names it, the required contexts are three, not the two that the section above names. The queue then waits for it on every merge group, and it always gets that check. The first paragraph of this section states the rule before this change. It says that the `recorder` job runs only when `CI_RUNNER` opts the run in.

This record amends four others on one point each, and each of them now says so. [HW-PD-0013](0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md) and [HW-PD-0016](0016-ci-runner-is-an-opt-in-that-only-a-push-or-a-merge-group-reads-and-an-unset-value-falls-back-to-ubuntu-latest.md) named `push` as the only eligible event. [HW-PD-0018](0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md) measured the pool only for a `push`. [HW-PD-0017](0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md) called the run on `main` the only composition check.

The concurrency group is keyed on the ref. Each queue entry has its own ref, so the run of one entry never cancels the run of another entry.

Before the parent applies the ruleset, `gh pr merge --squash` merges at once, as it did before. Then `queue-done.sh` reports `merged` on its first call. So the integrator procedure is correct on both sides of the ruleset change, and a pull request merged the old way still lands.

The squash message comes from the repository's squash-merge settings when the queue merges, and not from flags on `gh pr merge`. The parent sets the squash title to the pull request title and the message to the pull request body when it applies the ruleset.

This record is reversible. To reverse it, delete the `merge_queue` rule, set `strict_required_status_checks_policy` to `true` again, and restore the procedure that brings a branch current by hand. This record opens again when the queue ejects more than one group in a week for a reason that is not in the change itself.
