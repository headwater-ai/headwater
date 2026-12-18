---
id: HW-PD-0016
status: current
status_since: 2026-09-27
summary: "The self-hosted labels reach runs-on only when the CI_RUNNER variable names them and the event is a push or a merge group. The default is a hosted runner."
last_verified: 2026-12-16
title: "CI_RUNNER is an opt-in that only a push or a merge group reads, and an unset value falls back to ubuntu-latest"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "comments of `.github/workflows/ci.yml`: on the `runs-on` of the `engine` job and at the end of the header"
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:fe387a6fa610ec6a02362fac798765fe8cc052ca3a1d7b683c6a5302c26d9603
---

# CI_RUNNER is an opt-in that only a push or a merge group reads, and an unset value falls back to ubuntu-latest

## Context

Before this record, the reasons lived in comments of `.github/workflows/ci.yml` on 2026-09-27. The comments were on the `runs-on` of the `engine` job (lines 213 to 222) and at the end of the header (lines 73 to 77). On that day the `runs-on` expressions were at lines 223 and 493. On 2026-10-02 they are at lines 202 and 494. [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#the-only-boundary-is-the-event-and-it-is-the-only-one-that-can-be) holds the argument.

The variable lives in the repository settings and not in the tree. So a reader of the tree cannot see its value, and a document that states the value goes stale when a person changes it.

## Decision

**An opt-in.** `runs-on` reads `vars.CI_RUNNER` only when the event is a `push` and the router did not report overflow ([HW-PD-0018](0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md)). Since [HW-PD-0020](0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md), a `merge_group` run reads it in the same way as a `push`. When the variable is unset, the expression falls back to `["ubuntu-latest"]`. The self-hosted labels reach a job only when the variable names them, with `gh variable set CI_RUNNER --body '["self-hosted", "headwater"]'`.

**A pull request never reads it.** A `pull_request` run takes the last branch of the expression, `ubuntu-latest`, whatever the variable holds.

**Read the live value.** Run `gh variable list` before you state which runner a push uses.

## Consequences

`gh variable delete CI_RUNNER` sends every run to a hosted runner, with no commit. A statement that the self-hosted labels are the default is wrong.

A pull request that is `CONFLICTING` against a moved `main` gets no check suite on either runner. From outside, that looks the same as a dead runner. So read `mergeable` before you read a missing check suite as a runner fault.

**Amended 2026-12-16: `Engine tests` never reads `CI_RUNNER` (#2447).** Its `runs-on` is the literal `ubuntu-latest` ([HW-PD-0029](0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md)). Only the `runs-on` of `headwater` reads the variable, by the rule above. The router of HW-PD-0029 decides the overflow in place of the router of [HW-PD-0018](0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md).

**Amended 2026-12-17: no merge group reads `CI_RUNNER` any more ([#2478](https://github.com/headwater-ai/headwater/issues/2478)).** [HW-PD-0030](0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md) retired the merge queue, and no trigger starts a `merge_group` run. So only a `push` reads the variable. The title and the summary name a merge group because they state the rule as it was accepted. The `runs-on` expression still names `merge_group`, so a queue that comes back gets the same rule.
