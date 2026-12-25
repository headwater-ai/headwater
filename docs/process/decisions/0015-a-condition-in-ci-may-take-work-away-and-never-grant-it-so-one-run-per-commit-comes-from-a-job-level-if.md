---
id: HW-PD-0015
status: current
status_since: 2026-09-27
summary: "The job-level if skips a duplicate pull_request run and grants nothing. No trigger filter replaces it, and each job name stays a literal."
last_verified: 2026-12-25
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
      verified_revision: sha256:e131ea05a52bfc5fd9b628f9cd7543cb3f55ecda498cccc07542200e0972128d
    - to: tools/ci/probe-gate.sh
      verified_revision: sha256:45642b1f4ea6e540eaaf37590d5348c6c456237f3e073608082d94867daa3c23
    - to: tools/ci/merge-gate.sh
      verified_revision: sha256:4b314038ff646f48690caea8264fc6b584e20dbbb47e28d05281cb4a6560e912
    - to: tools/ci/merge-gate-fixtures.sh
      verified_revision: sha256:347f3f89fe525b3982bbf40b9735b047f8926e3bcd8b80a08f9369d54e7d2825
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

**Amended 2026-12-23: the merge gate reads the paths of a change.** The same script writes one more output, `tools` ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). It is `true` on a push to `main`, on every event but `push` and `pull_request`, and on every value that the gate cannot read. On a branch push and on a pull request, the gate reads the paths from the merge base with `origin/main` to the head. The output is `false` only when that diff succeeds and names no path of the tools run set, which is `tools/`, `.githooks/`, `.claude/` and `.github/`. When `tools` is `false`, fourteen script suites of the `headwater` job skip. Each condition is on a step, so both jobs still run and both names still report. Each step skips on the literal `false` alone. No trigger has a filter.

No path rule skips a step of the `engine` job, so the clause of #2630 on path filters is met for the script suites alone. An `engine` output was built and removed on 2026-12-24. The engine tests read this repository by name and by walk in many places outside `engine/`, and four lists of those paths each missed a read. The rule that failed closed skipped the engine steps on 1 of the 150 commits on `main` to `1a96b3922`, and that commit names no path. A condition that skips on no real change takes nothing away, and each of its 17 step conditions is one more place that can fail. The engine half waits on a job of their own for the tests that read the live repository ([#2631](https://github.com/headwater-ai/headwater/issues/2631)). [HW-PD-0036](0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) keeps the release safe, because the push run on `main` runs every step. `tools/ci/merge-gate-fixtures.sh` holds each output of the gate. It declares each step of `ci.yml` that may read one, and it refuses a step of the `engine` job that does.

**Amended 2026-12-25: a third output skips the JDK and the JetBrains suite.** The owner said yes to the skip on [#2680](https://github.com/headwater-ai/headwater/issues/2680), and [#2714](https://github.com/headwater-ai/headwater/issues/2714) built it. The JDK is a download of 232 MB for a suite of 4 seconds. A download that fails turns the required check red on a change that has no part in it. The merge gate writes `jetbrains` from the same diff and under the same rules as `tools`. The two steps skip together on the literal `false`, and a push to `main` runs both. The output is `false` only when the diff succeeds and names no path of the JetBrains run set. That set is `integrations/jetbrains/`, `engine/crates/query/src/`, `engine/crates/api/src/` and `.github/workflows/ci.yml`.

The set is the code that the plugin talks to. The plugin starts `headwater mcp` and calls `route` and `governing_docs_for_path`. The server, both tools and the shape of their answers are in the `query` crate. The walk that they answer from is in the `api` crate. Of the 150 first-parent commits of `main` to `a601d3025`, 34 name a path of the set, so the two steps skip on 116. The set that holds every crate that `query` depends on runs them on 102 of the 150, so it saves little.

This set accepts a risk. A change in one of those other crates, in `engine/crates/cli/src/main.rs`, or in a document that governs `engine/crates/query/src/mcp.rs` can merge with the JetBrains suite unrun. The VS Code suite asserts the same three governing documents through the same tool. It needs no JDK, it has no condition, and it runs before every merge. The push run on `main` runs the JetBrains suite, and [HW-PD-0036](0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) stops a release from a red one. `tools/ci/merge-gate-fixtures.sh` holds the output. It refuses a workflow where one of the two steps has no condition or has another condition. It also refuses one where the suite runs before the JDK step.

A new condition that grants work, a filter on a trigger, or an expression in a job name is a defect under this record.
