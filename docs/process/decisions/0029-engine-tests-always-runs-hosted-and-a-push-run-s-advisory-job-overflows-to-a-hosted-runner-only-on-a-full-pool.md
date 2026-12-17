---
id: HW-PD-0029
status: current
status_since: 2026-12-16
summary: "Engine tests always runs hosted, so a push run asks the self-hosted pool for one slot and keeps none. The router knows a push and nothing else, writes routed_at, and the advisory job reports its time since the route."
last_verified: 2026-12-16
title: "Engine tests always runs hosted, and a push run's advisory job overflows to a hosted runner only on a full pool"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  supersedes:
    - HW-PD-0018
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:fe387a6fa610ec6a02362fac798765fe8cc052ca3a1d7b683c6a5302c26d9603
    - to: tools/ci/route.sh
      verified_revision: sha256:24f1206dfbf67e9e976f7de36ec75663c807fd0c562804a4e2232f45f980129a
    - to: tools/ci/route-fixtures.sh
      verified_revision: sha256:957056a749447b18bd5b17379747e9c491fa17a9d699daf883154e5d1357a8ee
---

# Engine tests always runs hosted, and a push run's advisory job overflows to a hosted runner only on a full pool

## Context

[HW-PD-0018](0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md) sent the two jobs of a run to the pool together. It rested on a figure of 2026-09: a hosted runner cost each job about 2.5 minutes. It also kept one slot free for merge groups.

The figure is stale. The jobs API gave these medians for the `push` runs of 2026-12-15 and 2026-12-16:

| job | self-hosted | hosted | penalty on a hosted runner |
|---|---|---|---|
| `headwater check (advisory)` | 42.7 minutes (n=18) | 77.0 minutes (n=53) | 34 minutes |
| `Engine tests` | 13.8 minutes (n=20) | 16.7 minutes (n=71) | 2.9 minutes |

So a slot is worth 34 minutes to the advisory job and 3 minutes to `Engine tests`. Under the old rule, 53 of the 71 measured advisory jobs of push runs went hosted. A push needed its two jobs plus the kept slot to fit. A slot now stays busy for about 43 minutes, not the 3 to 7 minutes that HW-PD-0018 states.

HW-PD-0018 stated its own reopen condition: a merge group that overflows to a hosted runner, and that the queue ejects. On 2026-12-16 the merge group of #2421 ran 104.9 minutes on a hosted runner, and the 90-minute timeout of the queue ejected it.

On 2026-12-17 at about 05:55 UTC+10, which is 2026-12-16 in UTC, the owner removed the merge queue: "I'm happy to risk occasional breaks. Do it now, the current throughout is abysmal". The product owner then ruled on #2447 that the router drops `merge_group` and knows a `push` and a fork `pull_request` only.

## Decision

**`Engine tests` always runs on `ubuntu-latest`.** Its `runs-on` is the literal, and it has no `needs: route`, because it reads no output of the router.

**The router measures a `push` and nothing else.** The script is `tools/ci/route.sh`. Every other event outputs `overflow=true`, and the `runs-on` of `headwater` sends a `pull_request` run to `ubuntu-latest` whatever the router says. A push to `main` routes like a push to any other branch.

**A push run asks the pool for one slot, and the router keeps none.** The router counts the queued and running jobs that ask for the `headwater` label. When no job waits, and the running jobs plus one fit in `CI_SELF_HOSTED_SLOTS`, it outputs `overflow=false`. Otherwise it outputs `overflow=true`. `CI_SELF_HOSTED_SLOTS=0` still sends every push run to a hosted runner, with no commit.

**The router writes the time of the route, and the advisory job reports its time since the route.** The router writes `routed_at=<epoch seconds>` on every path, the fallback too. The first step of `headwater` writes the start time of the job. Its last step runs `sh tools/ci/route.sh report` on every run that was not cancelled. That step writes one line to the step summary: the wait for a runner, the time on the runner, and the total since the route. From 90 minutes since the route, it adds a warning annotation. The owner ruled on 2026-12-16 that a slow run stays visible rather than absorbed. The 90 minutes were the timeout of the merge queue, and they stay the alarm without the queue.

These rules of HW-PD-0018 hold without change. The router outputs one word, and `runs-on` compares it with the literal `'true'`, so the router can only take the pool away ([HW-PD-0015](0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md), [HW-PD-0016](0016-ci-runner-is-an-opt-in-that-only-a-push-or-a-merge-group-reads-and-an-unset-value-falls-back-to-ubuntu-latest.md)). The router never fails a run: its step continues on an error and stops after two minutes. The `if:` of `headwater` opens with `!cancelled()`, and `route` has no `if:` of its own. The event alone decides eligibility ([HW-PD-0013](0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md)). `tools/ci/route-fixtures.sh` holds the rule and the report.

## Consequences

A failed or skipped `needs:` skips a job by default, and a skipped job reports success to a required check. So removing `!cancelled()` from `headwater`, or giving `route` an `if:`, can turn a failure into a green check. Both are defects under this record. `Engine tests` has no `needs:`, so a failed router cannot skip it.

At the default pool of 3, three push runs can run their advisory jobs self-hosted at once. Two routers that read the pool at the same moment can both choose it, and that costs one wait for a slot. The report step makes that wait visible on the run.

`Engine tests` has no step for the mount point of the self-hosted container, because that job runs only on a hosted runner. The runner provisioning, outside this repository, can still give each container a tmpfs at `/home/runner/hw-mount`, and no job reads it now.

The `merge_group` trigger is gone from `.github/workflows/ci.yml`, so no run reaches the router as a merge group. The text of `ci.yml` and of the process records that still describes the merge queue is the subject of #2478.

Open this decision again in two cases. The first is an advisory job that waits for a slot for longer than a hosted runner takes. The second is a warning past 90 minutes on a run that waited for a runner.
