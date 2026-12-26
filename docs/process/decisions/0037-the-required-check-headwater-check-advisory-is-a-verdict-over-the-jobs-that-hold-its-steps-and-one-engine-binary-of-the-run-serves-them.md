---
id: HW-PD-0037
status: current
status_since: 2026-12-24
summary: "The verdict job carries the required name headwater check (advisory) and starts with the run, so its check run is pending. It is green only when build, headwater and site each ended in success. The build job alone can use the pool, and the other two download its binary on hosted runners."
last_verified: 2026-12-25
title: "The required check headwater check (advisory) is a verdict over the jobs that hold its steps, and one engine binary of the run serves them"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the jobs API of the workflow runs that the Context names, issue #2680, and `.github/workflows/ci.yml`"
relations:
  traces_to:
    - HW-PD-0029
    - HW-PD-0019
    - HW-PD-0030
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:e131ea05a52bfc5fd9b628f9cd7543cb3f55ecda498cccc07542200e0972128d
    - to: tools/ci/verdict.sh
      verified_revision: sha256:d6d6106ae6c3a50f79beea6594b2def38cd456a343f31df1a0985dfd7c6c463b
    - to: tools/ci/verdict-fixtures.sh
      verified_revision: sha256:e98f6e79cf9910e52d08deafd2e7b6ec958969be20626fbe7d38bc927fbc23a8
    - to: tools/ci/verdict-wait.sh
      verified_revision: sha256:5ae65a72fffbd91c7c0c0808d99499f656b4ff77d1dd30b8b99d69e04388ca3f
---

# The required check headwater check (advisory) is a verdict over the jobs that hold its steps, and one engine binary of the run serves them

## Context

The `Protect main` ruleset requires two checks on a pull request: `Engine tests` and `headwater check (advisory)`. Until [#2680](https://github.com/headwater-ai/headwater/issues/2680), the second check was one job of 105 steps in series. After [#2675](https://github.com/headwater-ai/headwater/pull/2675) made the engine tests faster, that job was the longer of the two on 7 of 9 paired green push runs. So it set the wait for a merge.

The jobs API gave these times for two push runs of 2026-12-24. Each run is of a branch that names a tools path.

| run | runner | sum of the steps | `Build the engine` | the 33 site steps | every other step |
|---|---|---|---|---|---|
| 51522104653 | pool | 1040 s | 236 s | 406 s | 398 s |
| 51519443395 | hosted | 1404 s | 524 s | 565 s | 315 s |

`Engine tests` had a median of 838 s on the five pool-routed branch runs of the same day. A check that ends before about 840 s does not shorten the wait further.

Two facts set the shape of the cut. The first fact is that the site steps need the engine. `tools/site/export-site-src.sh` runs `headwater export --into` before `mkdocs build`, and four more site steps measure figures with the engine. So a site job with no engine cannot build the site. A site job that builds its own engine on a hosted runner takes 524 s and then 565 s. That is longer than the whole job was on the pool.

The second fact is the pool. It has three runners. Of 59 advisory jobs that ran on the pool, 33 started while two other pool jobs ran. A second job on the pool does not fit on most starts, and [HW-PD-0029](0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md) gives a push run one slot.

Run 51661766282 tested the one unknown. A release binary that the pool built against glibc 2.36 ran on `ubuntu-latest` with glibc 2.43. It passed `taxonomy resolve --check` and `generate --check` there, and it built, assembled and measured the site.

## Decision

**The name belongs to a verdict job.** Exactly one job of `ci.yml` is named `headwater check (advisory)`: the job `verdict`. It runs no check of its own. Its one step runs `tools/ci/verdict-wait.sh` and names every job that holds a step of the check, each by its key and its name. That script reads the jobs of the run until each named job is complete, and then it runs `tools/ci/verdict.sh`. The verdict exits 0 only when the result of each job is the literal `success` and each named job has a result. `failure`, `cancelled` and `skipped` are each red. A job that did not complete in 100 minutes is red, and so is a run whose jobs the script cannot read.

**The verdict job has no `needs`, and it starts with the run.** A job that waits in `needs` has no check run until the jobs it needs end. Until then, the one check run of the required name on the commit is the skipped one of the `pull_request` run. A skipped job reports success to a required check, as [HW-PD-0030](0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md) records. So a pull request was able to merge while `site` or `headwater` still ran, or after one of them failed. The first form of this decision had that defect. The verifier of pull request #2711 measured it on the head `3b7890f27`: `Engine tests` passed 291 s before the check run of the verdict existed. The verdict job now starts in the first seconds of the run, so its check run is pending while the three jobs run. Its `if:` is the `if:` of `engine`. So the `pull_request` run of a branch of this repository skips the verdict, as it skips every job. A cancelled run cancels the verdict job while it waits, and a cancelled check is not a success.

**A re-run of one work job alone does not change the verdict.** GitHub re-runs the job that a person selects and each job that needs it. The verdict job has no `needs`, so it does not run again, and the new attempt keeps its earlier conclusion. Workflow run 51748585160 gave the measurement on 2026-12-25. `Site` was green and was re-run alone, and the re-run was cancelled. In attempt 2, `Site` ended in `cancelled` and `headwater check (advisory)` still read `success`, with the start and end times of attempt 1. So a green `Site` that is re-run and fails cannot turn the required check red. The check run of `Site` and the conclusion of the run show the failure, and the ruleset reads neither. The release gate reads the conclusion of the run, so it refuses such a commit on `main`.

The same rule applies in the other direction. When `Site` is red and is re-run alone, the required check stays red after `Site` passes. Use **Re-run failed jobs**, which includes the red verdict job, or re-run the whole run. This paragraph follows from the measurement above, and no run has shown it yet.

**Three jobs hold the steps.** `build` builds the release binary and uploads it as the artifact `engine-binary`. `headwater` holds each step that reads the corpus, the tools or the integrations. `site` builds the site and holds each step that reads the built or the assembled site. `headwater` and `site` download the binary into `engine/target/release`, set its executable bit, and print its version.

**`build` is the one job that the router can send to the pool.** It keeps `needs: route` and the `runs-on` expression of HW-PD-0029. `headwater`, `site` and `verdict` run on the literal `ubuntu-latest`. So a push run asks the pool for one slot, and it holds that slot for the build alone.

**A job that needs the binary skips when `build` did not succeed.** The `if:` of `headwater` and of `site` opens with `!cancelled()`, so a failed `route` does not skip them. It then requires `needs.build.result == 'success'`. The verdict reads the skip as red.

**The binary is not carried build state.** [HW-PD-0019](0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md) forbids `engine/target` from an earlier job on a self-hosted runner. The artifact is one file. It belongs to one run, and a run reads one commit. No job compiles against it, so no stale build product can reach a compiler. Each job that downloads it runs on a hosted runner. `actions/upload-artifact` and `actions/download-artifact` are actions of the `actions` organization.

**The deploy waits for each of them.** The `deploy` job of `ci.yml` needs `engine`, `build`, `headwater`, `site` and `verdict`.

**Each of the three jobs reports its time since the route.** The first step of `build`, `headwater` and `site` writes the start time of the job, and the last step runs `sh tools/ci/route.sh report`. The 90 minute alarm of HW-PD-0029 reads the time since the route, so it stays correct in the two jobs that end a run.

## Consequences

A job with steps that the verdict step does not name can fail under a green required check. `tools/ci/merge-gate-fixtures.sh` refuses that workflow. It also refuses a verdict job with `needs`, a verdict job with another condition, and a second job with the required name. It refuses a job of the check that runs on the pool, and a job with `continue-on-error`. It refuses a verdict step that names a job by a name that the job does not have. `tools/ci/verdict-fixtures.sh` holds the two scripts. A change that adds a job to the check adds it in two places. They are the arguments of the verdict step and the `needs` of `deploy`.

The verdict job holds one hosted runner for the length of the check, and it does no work there but the wait. Pull request #2711 records the measured runs, and the check took 815 to 1139 s in them. The repository is public, so the runner has no charge. The step reads the jobs API one time in 30 s with the token of the run. The job needs the permission `actions: read` for that read.

The wait cannot go below the build and then the site steps in series. The build took 236 s on the pool, and the site steps took 565 s on a hosted runner. Their sum is near the 838 s of `Engine tests`. The pull request of #2680 records the times after the change. [#2631](https://github.com/headwater-ai/headwater/issues/2631) holds the next cut, which is in the engine test step.

A pool-routed run uses three hosted jobs for the check. The `headwater` job downloads the crate registry for the three suites that run `cargo metadata`, because only `build` restores the cargo cache.

This decision opens again on each of three conditions. The first is a pool on which two jobs of one run fit on most starts. The second is a measurement of a target directory that lives in memory and ends with its container. HW-PD-0019 names that as the condition for a warm build. The third is a step other than the build that a pool slot shortens most.
