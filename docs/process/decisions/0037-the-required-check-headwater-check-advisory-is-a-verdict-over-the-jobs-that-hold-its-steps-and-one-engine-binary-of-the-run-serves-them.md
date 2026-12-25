---
id: HW-PD-0037
status: current
status_since: 2026-12-24
summary: "The verdict job carries the required name headwater check (advisory) and is green only when build, headwater and site each ended in success. The build job alone can use the pool, and the other two download its binary on hosted runners."
last_verified: 2026-12-24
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
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:2020f803a3696ec4b08e23d90bbba8ce66f6aacdaaac8079609b5b51224f4841
    - to: tools/ci/verdict.sh
      verified_revision: sha256:69a07cf2b1035960cf499ef28f4cd2b830954a722f0c16bd023e1fd5b397b4e5
    - to: tools/ci/verdict-fixtures.sh
      verified_revision: sha256:d4cc5085cb593efa20316ba085e0ee15bfda2f7766df3e2302d746916f3b513b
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

**The name belongs to a verdict job.** Exactly one job of `ci.yml` is named `headwater check (advisory)`: the job `verdict`. It runs one script, `tools/ci/verdict.sh`, and no check of its own. Its `needs` lists every job that holds a step of the check, and its step names the same jobs to the script. The script exits 0 only when the result of each job is the literal `success` and each named job has a result. `failure`, `cancelled` and `skipped` are each red. A `needs` context that the script cannot read is red.

**The verdict job runs on `always()`.** A job with a failed or skipped `needs` skips by default. A job on `!cancelled()` skips when the run is cancelled. A skipped job reports success to a required check, as HW-PD-0029 records. With `always()` the job runs in each of those cases and reads the result that makes it red. The `if:` keeps the event term of `engine`. So the `pull_request` run of a branch of this repository skips the verdict, as it skips every job.

**Three jobs hold the steps.** `build` builds the release binary and uploads it as the artifact `engine-binary`. `headwater` holds each step that reads the corpus, the tools or the integrations. `site` builds the site and holds each step that reads the built or the assembled site. `headwater` and `site` download the binary into `engine/target/release`, set its executable bit, and print its version.

**`build` is the one job that the router can send to the pool.** It keeps `needs: route` and the `runs-on` expression of HW-PD-0029. `headwater`, `site` and `verdict` run on the literal `ubuntu-latest`. So a push run asks the pool for one slot, and it holds that slot for the build alone.

**A job that needs the binary skips when `build` did not succeed.** The `if:` of `headwater` and of `site` opens with `!cancelled()`, so a failed `route` does not skip them. It then requires `needs.build.result == 'success'`. The verdict reads the skip as red.

**The binary is not carried build state.** [HW-PD-0019](0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md) forbids `engine/target` from an earlier job on a self-hosted runner. The artifact is one file. It belongs to one run, and a run reads one commit. No job compiles against it, so no stale build product can reach a compiler. Each job that downloads it runs on a hosted runner. `actions/upload-artifact` and `actions/download-artifact` are actions of the `actions` organization.

**The deploy waits for each of them.** The `deploy` job of `ci.yml` needs `engine`, `build`, `headwater`, `site` and `verdict`.

**Each of the three jobs reports its time since the route.** The first step of `build`, `headwater` and `site` writes the start time of the job, and the last step runs `sh tools/ci/route.sh report`. The 90 minute alarm of HW-PD-0029 reads the time since the route, so it stays correct in the two jobs that end a run.

## Consequences

A job with steps that is absent from the `needs` of `verdict` can fail under a green required check. `tools/ci/merge-gate-fixtures.sh` refuses that workflow. It also refuses a verdict job with another condition and a second job with the required name. It refuses a job of the check that runs on the pool, and a job with `continue-on-error`. `tools/ci/verdict-fixtures.sh` holds the script. A change that adds a job to the check adds it in three places. They are the `needs` of `verdict`, the arguments of the verdict step, and the `needs` of `deploy`.

The verdict job runs on a cancelled run and ends red there. That costs one short hosted job for each superseded push. The alternative is a cancelled run that leaves a skipped required check, which the ruleset reads as a success.

The wait cannot go below the build and then the site steps in series. The build took 236 s on the pool, and the site steps took 565 s on a hosted runner. Their sum is near the 838 s of `Engine tests`. The pull request of #2680 records the times after the change. [#2631](https://github.com/headwater-ai/headwater/issues/2631) holds the next cut, which is in the engine test step.

A pool-routed run uses three hosted jobs for the check. The `headwater` job downloads the crate registry for the three suites that run `cargo metadata`, because only `build` restores the cargo cache.

This decision opens again on each of three conditions. The first is a pool on which two jobs of one run fit on most starts. The second is a measurement of a target directory that lives in memory and ends with its container. HW-PD-0019 names that as the condition for a warm build. The third is a step other than the build that a pool slot shortens most.
