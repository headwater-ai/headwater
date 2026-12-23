---
id: HW-PD-0015
status: current
status_since: 2026-09-27
summary: "The job-level if skips a duplicate pull_request run and grants nothing. No trigger filter replaces it, and each job name stays a literal."
last_verified: 2026-12-23
title: "A condition in CI may take work away and never grant it, so one run per commit comes from a job-level if"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "comments of `.github/workflows/ci.yml`: header rules 3 and 4 and the comments on the `if:` of the `engine` job"
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:11a1cfe571e93e59e08ba84042a40179c0493a371bec2d0e00b9e217d4d05834
    - to: tools/ci/probe-gate.sh
      verified_revision: sha256:45642b1f4ea6e540eaaf37590d5348c6c456237f3e073608082d94867daa3c23
    - to: tools/ci/merge-gate.sh
      verified_revision: sha256:3a78000e3315cb1941465e317ed9057c227f374b5f6689a51bca3a7094f8508c
    - to: tools/ci/merge-gate-fixtures.sh
      verified_revision: sha256:8a67bdef3a74be389e41eaec20a911f993800b89a01983497dddb48d8f948bd7
    - to: tools/ci/probe-gate-fixtures.sh
      verified_revision: sha256:2528224ae697152cb5b9ce330107d2ae1a997966988731b2ecf3b5693bcc2a47
---

# A condition in CI may take work away and never grant it, so one run per commit comes from a job-level if

## Context

Before this record, the reasons lived in comments of `.github/workflows/ci.yml` on 2026-09-27. The comments were header rules 3 and 4 (lines 44 to 50) and the comments on the `if:` of the `engine` job (lines 196 to 207). [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#a-condition-that-only-takes-work-away-is-safe-and-that-is-why-one-run-per-commit-is-safe) holds the argument, and [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#two-check-runs-of-one-name-and-what-settles-between-them) holds the measurement of two check runs on one commit.

A push to a branch of this repository that has an open pull request starts two runs on one commit. One is the `push` run and one is the `pull_request` run.

## Decision

**Take away, never grant.** A condition in `ci.yml` may skip work. It never gives a job a runner or an event that the job does not have without the condition.

**One run per commit.** The job-level `if:` of `engine` and `headwater` skips the `pull_request` run for a branch of this repository. The `push` run on the same commit already answers. A pull request from a fork keeps its run. When the `if:` is deleted, a fork gets the run that it had before. That is why the `if:` may read a field of a pull request and `runs-on` may not ([HW-PD-0013](0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md)).

**No trigger filter.** The `pull_request` trigger stays without a filter. A skipped workflow leaves a required check pending forever.

**Literal job names.** Each job `name:` is a literal. GitHub does not evaluate an expression in the name of a job that it skips, and it shows the source text instead.

## Consequences

A pull request from a branch of this repository shows two check runs of each required name on one commit. GitHub reads the pair together, so a skipped run never hides a failed one.

**Amended 2026-12-22: `tools/ci/probe-gate.sh` decides one suite.** The gate skipped three probe suites on a branch that changes no probe path. The owner took two of them, `tools/probe/oracle-fixtures.sh` and `tools/probe/probe-oracle-fixtures.sh`, out of CI. They now run before a paid run, as [HW-DR-0112](../../decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) records. The gate still decides `tools/probe/try-fixtures.sh`.

**Amended 2026-12-23: `tools/ci/merge-gate.sh` decides four suites.** The owner ordered a shorter wait before a merge ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). The gate writes `after_merge=false` on a push to a branch other than `main` and on a `pull_request` event. Four suites of the `headwater` job then skip: `.githooks/fixtures.sh`, `tools/engine/color-fixtures.sh`, `.claude/hooks/fixtures.sh` and `tools/site/figures-fixtures.sh`. A push to `main` runs each one, and so does every other event and every value that the gate cannot read. The condition is on a step, so the job still runs and its name still reports. Each step skips on the literal `false` alone, so a gate that wrote nothing takes no work away. The `pull_request` arm is a deliberate difference from the probe gate. A pull request from a fork has no `push` run in this repository. Without that arm, an outside contributor keeps the whole wait. `tools/ci/merge-gate-fixtures.sh` holds the gate, and it refuses a sixth place in `ci.yml` that reads the output.

A new condition that grants work, a filter on a trigger, or an expression in a job name is a defect under this record.
