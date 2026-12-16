---
id: HW-PD-0018
status: superseded
status_since: 2026-12-16
summary: "The route job counts the jobs on the self-hosted label and outputs overflow, and a push keeps one slot free for merge groups. A failure in it gives an empty output and changes no routing."
last_verified: 2026-12-07
title: "A router sends a push or merge group run to a hosted runner when the self-hosted pool is full, and it can only take work away"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:148eccf1a83ac324be1d0ec8407c9ec42c1e2e2d0e3193209e10b8633e5dc4cc
    - to: tools/ci/route.sh
      verified_revision: sha256:b596d2e3dbf3cb75a53ede4d5624352bd95ad586826b06f6951967e91125e4dd
    - to: tools/ci/route-fixtures.sh
      verified_revision: sha256:ff1ba9c16be21ccfff50c8324794955a37426c860b35a46ff45c43744bafd22f
  superseded_by:
    - HW-PD-0029
---

# A router sends a push or merge group run to a hosted runner when the self-hosted pool is full, and it can only take work away

## Context

Before this record, the reasons lived in comments of `.github/workflows/ci.yml` on 2026-09-27. The comments were header rule 6 (lines 55 to 66), the comments on the `route` job (lines 116 to 194), and the `CI_SELF_HOSTED_SLOTS` commands (lines 76 and 77). [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#a-full-pool-sends-a-push-run-to-a-hosted-runner-and-the-router-can-only-take-work-away) holds the measurements.

The comment on the router recorded them in short. A self-hosted job is faster than a hosted job by about 2.5 minutes for each of the two jobs. A queued job waits 3 to 7 minutes for a slot to free. So a run that cannot start both jobs at once finishes sooner on a hosted runner.

On 2026-12-07 the merge queue ejected #2307 and #2310. Push runs of the build-order loops filled the pool, so each merge group went to a hosted runner. The queue waits 90 minutes for a check (`check_response_timeout_minutes`). The jobs API gave these times for the green push runs of that day. On the self-hosted pool, 2 of 2 runs took 7.6 and 19.0 minutes for `Engine tests`, and 35.5 and 28.9 minutes for `headwater check (advisory)`. On hosted runners, 7 of 7 runs took 30.1 to 51.2 minutes for `Engine tests`, and 46.4 to 93.1 minutes for `headwater check (advisory)`. One hosted `headwater check (advisory)` job of the 7 took longer than the 90-minute timeout.

## Decision

**What the router does.** The script is `tools/ci/route.sh`, and the `route` job checks out that one file. The job runs on `ubuntu-latest`, because it cannot wait in the queue of the pool that it measures. For a `push`, it counts the queued and running jobs that ask for the `headwater` label. When no job waits, and the running jobs plus the two jobs of this run fit in `CI_SELF_HOSTED_SLOTS`, it outputs `overflow=false`. Otherwise it outputs `overflow=true`, and `runs-on` sends both jobs to `ubuntu-latest`. The default pool size is 3.

**A `push` keeps one slot free for merge groups.** Since [HW-PD-0020](0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md), the router also measures a `merge_group` run. The owner ruled on 2026-12-07 to reserve a slot for merge groups (#2313). So a `push` routes self-hosted only when no job waits and the running jobs, plus its two jobs, plus one slot, fit in `CI_SELF_HOSTED_SLOTS`. A `merge_group` run keeps no slot. At the default size of 3, a `push` starts self-hosted only on an empty pool, and a `merge_group` run starts self-hosted while one job runs. The key is `github.event_name`, so [HW-PD-0013](0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md) still holds. The reserve only sends more push runs to a hosted runner, so the router still only takes work away. `tools/ci/route-fixtures.sh` holds the rule.

**One word and one comparison.** The router outputs one word. `runs-on` compares it with the literal `'true'`. So a job can get only `vars.CI_RUNNER` or `ubuntu-latest` ([HW-PD-0016](0016-ci-runner-is-an-opt-in-that-only-a-push-or-a-merge-group-reads-and-an-unset-value-falls-back-to-ubuntu-latest.md)). The router can take the self-hosted pool away from a job, and it never grants the pool ([HW-PD-0015](0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md)).

**The router never fails a run.** Its step continues on an error and stops after two minutes, so an error gives an empty output. The `if:` of `engine` and `headwater` opens with `!cancelled()`, so both jobs run when `route` fails as a job. An empty output routes the run by `CI_RUNNER` alone. `route` has no `if:` of its own.

## Consequences

A failed or skipped `needs:` skips a job by default, and a skipped job reports success to a required check. So removing `!cancelled()`, or giving `route` an `if:`, can turn a failure into a green check. Both are defects under this record.

Two routers that read the pool at the same moment can both choose it. That costs one wait for a slot.

`gh variable set CI_SELF_HOSTED_SLOTS --body 0` sends every push run to a hosted runner, with no commit.

The kept slot is half of a merge group's two jobs. So a merge group still overflows to a hosted runner while one push run holds two slots. On the figures of 2026-12-07, that is the first 8 to 19 minutes of a self-hosted push run, until its `Engine tests` job ends. Open this decision again when a merge group overflows for that reason and the queue ejects it. Two other options are then available. One is a reserve of two slots. At a pool of 3 that sends every push run to a hosted runner, so it needs a fourth slot. The other is to send every push from a build-order loop branch to a hosted runner.
